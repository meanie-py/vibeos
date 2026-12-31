//! BADCLOSE=1 (tripwire): who closes a handle that isn't open. The number of a closed handle is
//! soon in use again, so a second close can take somebody else's handle away. Prints the process
//! and, as module+offset, the return addresses on the caller's stack: every value that points
//! just behind a call instruction of a loaded module. That needs no unwind data, and a few of
//! them can be left over from earlier calls. For a 32-bit program it is the 32-bit stack.
use core::mem::{offset_of, size_of, MaybeUninit};

use ntkrnl_sys::ddk::{
    KeIsAttachedProcess, PsGetCurrentThread, RtlCaptureStackBackTrace, HANDLE, KPROCESSOR_MODE,
    PVOID, UNICODE_STRING, _EPROCESS, _LDR_DATA_TABLE_ENTRY, _PEB, _PEB_LDR_DATA, _TEB,
};
use ntkrnl_sys::inline::ke::KeGetTrapFrame;
use ntkrnl_sys::probe::safe_copy_from_user;
use ntkrnl_sys::ps::PsGetCurrentProcess;

extern "C" {
    static VibeBadCloseArmed: u8;
    fn DbgPrint(format: *const u8, ...) -> u32;
}
extern "system" {
    fn KeRosDumpStackFrames(Frame: *mut usize, FrameCount: u32);
}

const MODULES: usize = 96;
const SCANNED_WORDS: usize = 512;
const FRAMES: usize = 12;

/// Types whose every bit pattern is a value.
trait Plain: Copy {}
impl Plain for u32 {}
impl Plain for usize {}
impl Plain for [u8; 7] {}
impl Plain for [u16; 32] {}

/// Reads from the current process; `None` where there is nothing to read.
fn read<T: Plain>(address: usize) -> Option<T> {
    let mut value = MaybeUninit::<T>::uninit();
    // SAFETY: the copy checks the range and survives a fault; T is valid with any bits.
    unsafe {
        safe_copy_from_user(
            value.as_mut_ptr().cast(),
            address as *const _,
            size_of::<T>(),
            1,
            1,
        )
        .ok()?;
        Some(value.assume_init())
    }
}

#[derive(Clone, Copy, Default)]
struct Module {
    base: usize,
    size: usize,
    name: usize,
    name_bytes: usize,
}

/// Where the fields of the loader's list are, in a process of each word size.
struct Layout {
    word: usize,
    list_head: usize,
    base: usize,
    size: usize,
    name: usize,
}

const NATIVE: Layout = Layout {
    word: size_of::<usize>(),
    list_head: offset_of!(_PEB_LDR_DATA, InLoadOrderModuleList),
    base: offset_of!(_LDR_DATA_TABLE_ENTRY, DllBase),
    size: offset_of!(_LDR_DATA_TABLE_ENTRY, SizeOfImage),
    name: offset_of!(_LDR_DATA_TABLE_ENTRY, BaseDllName),
};
#[cfg(target_pointer_width = "64")]
const WOW64: Layout = Layout {
    word: 4,
    list_head: 0x0C,
    base: 0x18,
    size: 0x20,
    name: 0x2C,
};

impl Layout {
    fn word_at(&self, address: usize) -> Option<usize> {
        if self.word == 4 {
            read::<u32>(address).map(|v| v as usize)
        } else {
            read::<usize>(address)
        }
    }

    fn modules(&self, ldr: usize, found: &mut [Module; MODULES]) -> usize {
        let head = ldr + self.list_head;
        let mut entry = self.word_at(head).unwrap_or(0);
        let mut count = 0;
        while entry != 0 && entry != head && count < MODULES {
            let name = entry + self.name;
            let (Some(base), Some(size), Some(length), Some(buffer), Some(next)) = (
                self.word_at(entry + self.base),
                read::<u32>(entry + self.size),
                read::<u32>(name),
                self.word_at(name + self.word),
                self.word_at(entry),
            ) else {
                break;
            };
            found[count] = Module {
                base,
                size: size as usize,
                name: buffer,
                name_bytes: (length & 0xFFFF) as usize,
            };
            count += 1;
            entry = next;
        }
        count
    }

    fn behind_a_call(&self, address: usize) -> bool {
        if cfg!(target_arch = "aarch64") && self.word == 8 {
            // BL, BLR
            return read::<u32>(address - 4)
                .is_some_and(|i| i >> 26 == 0x25 || i & 0xFFFF_FC1F == 0xD63F_0000);
        }
        let Some(code) = read::<[u8; 7]>(address - 7) else {
            return false;
        };
        // CALL rel32, or FF /2 with 0 to 5 bytes behind its ModRM byte
        code[2] == 0xE8
            || code
                .windows(2)
                .any(|c| c[0] == 0xFF && (c[1] >> 3) & 7 == 2)
    }

    fn print_stack(&self, pid: HANDLE, first: usize, stack: usize, ldr: usize) {
        let mut modules = [Module::default(); MODULES];
        let count = self.modules(ldr, &mut modules);
        let words = (0..SCANNED_WORDS).map_while(|i| self.word_at(stack + i * self.word));
        let frames = core::iter::once(first).chain(words).filter_map(|address| {
            let module = modules[..count]
                .iter()
                .find(|m| address > m.base + 7 && address - m.base < m.size)?;
            self.behind_a_call(address).then_some((address, module))
        });
        for (address, module) in frames.take(FRAMES) {
            let mut name: [u16; 32] = read(module.name).unwrap_or([b'?' as u16; 32]);
            let bytes = module.name_bytes.min(size_of::<[u16; 32]>()) as u16;
            let mut text = UNICODE_STRING {
                Length: bytes,
                MaximumLength: bytes,
                Buffer: name.as_mut_ptr(),
            };
            // SAFETY: `text` describes `name`, both on this stack.
            unsafe {
                DbgPrint(
                    c"[BADCLOSE]   %p %wZ+0x%x\n".as_ptr().cast(),
                    pid,
                    core::ptr::addr_of_mut!(text),
                    (address - module.base) as u32,
                );
            }
        }
    }
}

/// `ObpCloseHandle` found nothing open at `handle`.
#[inline]
pub(crate) fn report(handle: HANDLE, mode: KPROCESSOR_MODE) {
    // SAFETY: only written while the system starts, by one processor.
    if unsafe { VibeBadCloseArmed } != 0 {
        print(handle, mode);
    }
}

#[cold]
#[inline(never)]
fn print(handle: HANDLE, mode: KPROCESSOR_MODE) {
    // SAFETY: the current process and thread stay while they run; the user addresses taken from
    // them are only read through `read`.
    unsafe {
        let process = PsGetCurrentProcess() as *mut _EPROCESS;
        let pid = (*process).UniqueProcessId;
        DbgPrint(
            c"[BADCLOSE] %p %.15s closes 0x%p from %s mode\n"
                .as_ptr()
                .cast(),
            pid,
            (*process).ImageFileName.as_ptr(),
            handle,
            if mode == 0 {
                c"kernel".as_ptr()
            } else {
                c"user".as_ptr()
            },
        );
        if mode == 0 {
            let mut frames = [0usize; FRAMES + 1];
            RtlCaptureStackBackTrace(
                2,
                FRAMES as u32,
                frames.as_mut_ptr().cast::<PVOID>(),
                core::ptr::null_mut(),
            );
            KeRosDumpStackFrames(frames.as_mut_ptr(), FRAMES as u32);
            return;
        }
        let thread = PsGetCurrentThread();
        let teb: *mut _TEB = (*thread).Tcb.Teb.cast();
        if teb.is_null() || KeIsAttachedProcess() != 0 {
            return;
        }
        #[cfg(target_pointer_width = "64")]
        if !(*process).Wow64Process.is_null() {
            // The 32-bit CONTEXT is in the CPU area, TLS slot 1, behind its 16-byte header
            const CONTEXT_ESP: usize = 0xC4;
            let area = read::<usize>(core::ptr::addr_of!((*teb).TlsSlots[1]) as usize).unwrap_or(0);
            let stack = read::<u32>(area + 16 + CONTEXT_ESP);
            let ldr = read::<u32>(
                (*process).Wow64Process as usize + offset_of!(ntkrnl_sys::ddk::_PEB32, Ldr),
            );
            if let (true, Some(stack), Some(ldr)) = (area != 0, stack, ldr) {
                WOW64.print_stack(pid, 0, stack as usize, ldr as usize);
            }
            return;
        }
        let trap = KeGetTrapFrame(core::ptr::addr_of_mut!((*thread).Tcb));
        #[cfg(target_arch = "x86_64")]
        let (first, stack) = (0, (*trap).Rsp as usize);
        #[cfg(target_arch = "aarch64")]
        let (first, stack) = ((*trap).Lr as usize, (*trap).Sp as usize);
        #[cfg(target_arch = "x86")]
        let (first, stack) = (0, (*trap).HardwareEsp as usize);
        if let Some(ldr) = read::<usize>((*process).Peb as usize + offset_of!(_PEB, Ldr)) {
            NATIVE.print_stack(pid, first, stack, ldr);
        }
    }
}
