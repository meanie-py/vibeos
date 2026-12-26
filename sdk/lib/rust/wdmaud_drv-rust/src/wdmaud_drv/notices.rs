//! Mixer changes made by other processes.
//!
//! A mixer here is the sound card's, so every process reads and changes the same volume. The
//! library runs in each process and tells only the mixers opened there about a change. So a
//! process that has a mixer open listens here, and one that changes a mixer passes it on.
//! (On Windows 11 each process has its own mixer volume, and hears of its own changes only.)
//!
//! The session has one small table: the last changes, and the processes that listen. A listener
//! has an event, named after its process, and one thread while it has a mixer open. The table
//! exists only while somebody listens; without it a change is not passed on. Anything in the
//! table may have been written by another program, so nothing read from it is trusted: a change
//! names a mixer by number, and only makes this process's clients read that mixer again.
use crate::prelude::*;
use crate::wdmaud_drv::mmixer::{MixerContext, MixerEventListAcquire, MixerEventListRelease};
use core::mem::{size_of, zeroed};
use core::ptr::{addr_of, addr_of_mut, null_mut};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};

const CHANGES: usize = 64;
const LISTENERS: usize = 64;
const LOCK_WAIT_MS: DWORD = 1000;

const PAGE_READWRITE: DWORD = 4;
const FILE_MAP_WRITE: DWORD = 2;
const EVENT_MODIFY_STATE: DWORD = 2;
const SYNCHRONIZE: DWORD = 0x0010_0000;
const FROM_ADDRESS: DWORD = 4;
const WAIT_ABANDONED: DWORD = 0x80;
const WAIT_OBJECT: DWORD = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct Change {
    from: u32,
    mixer: u32,
    kind: u32,
    value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Listener {
    process: u32,
    generation: u32,
}

/// Zeroed when new. One layout for 32 and 64-bit processes.
#[repr(C)]
struct Table {
    /// How many changes there have been; change n is at n % CHANGES.
    count: u32,
    listeners: [Listener; LISTENERS],
    changes: [Change; CHANGES],
}
const _: () = assert!(size_of::<Table>() == 4 + LISTENERS * 8 + CHANGES * 16);

extern "system" {
    fn CreateMutexW(Attributes: LPSECURITY_ATTRIBUTES, Owner: BOOL, Name: LPCWSTR) -> HANDLE;
    fn CreateFileMappingW(
        File: HANDLE,
        Attributes: LPSECURITY_ATTRIBUTES,
        Protect: DWORD,
        SizeHigh: DWORD,
        SizeLow: DWORD,
        Name: LPCWSTR,
    ) -> HANDLE;
    fn OpenFileMappingW(Access: DWORD, Inherit: BOOL, Name: LPCWSTR) -> HANDLE;
    fn MapViewOfFile(Map: HANDLE, Access: DWORD, High: DWORD, Low: DWORD, Size: SIZE_T) -> LPVOID;
    fn UnmapViewOfFile(Base: LPCVOID) -> BOOL;
    fn OpenEventW(Access: DWORD, Inherit: BOOL, Name: LPCWSTR) -> HANDLE;
    fn ReleaseMutex(Mutex: HANDLE) -> BOOL;
    fn WaitForSingleObject(Object: HANDLE, Milliseconds: DWORD) -> DWORD;
    fn GetCurrentProcessId() -> DWORD;
    fn GetModuleHandleExW(Flags: DWORD, Name: LPCWSTR, Module: *mut HMODULE) -> BOOL;
    fn FreeLibrary(Module: HMODULE) -> BOOL;
    fn FreeLibraryAndExitThread(Module: HMODULE, Code: DWORD) -> !;
}
extern "C" {
    fn MMixerGetMixerInfoByIndex(Context: PMIXER_CONTEXT, Index: ULONG) -> HANDLE;
    fn MMixerNotifyControlChange(Context: PMIXER_CONTEXT, Mixer: HANDLE, Kind: ULONG, Value: ULONG);
}

/// The mixers this process has open.
static OPEN: AtomicU32 = AtomicU32::new(0);
/// Changes when the listening thread is to end; each thread keeps the number it began with.
static GENERATION: AtomicU32 = AtomicU32::new(0);
/// Set while this process's clients are told about somebody else's change. The library calls
/// `report` with its event lock held, and this only changes under that lock.
static RELAYING: AtomicBool = AtomicBool::new(false);

/// A null-terminated name in the session's namespace, with up to two numbers behind it.
struct Name([u16; 64]);

impl Name {
    fn new(text: &str, numbers: &[u32]) -> Self {
        let mut name = Name([0; 64]);
        let mut at = 0;
        let mut put = |c: u8| {
            // The last element stays the terminator.
            if at < 63 {
                name.0[at] = u16::from(c);
                at += 1;
            }
        };
        "Local\\WdmAudMixer"
            .bytes()
            .chain(text.bytes())
            .for_each(&mut put);
        for &n in numbers {
            put(b'.');
            for shift in (0..8).rev() {
                put(b"0123456789abcdef"[(n >> (shift * 4)) as usize & 15]);
            }
        }
        name
    }

    fn ptr(&self) -> LPCWSTR {
        self.0.as_ptr()
    }
}

/// The table, mapped, and the mutex that guards it. Closed when dropped.
struct Shared {
    mutex: HANDLE,
    map: HANDLE,
    table: *mut Table,
}

impl Shared {
    /// `create` is for a listener; a process that only reports a change uses what is there.
    fn open(create: bool) -> Option<Shared> {
        let size = size_of::<Table>();
        let mut shared = Shared {
            mutex: null_mut(),
            map: null_mut(),
            table: null_mut(),
        };
        // SAFETY: plain calls with names that outlive them; every result is checked, and what
        // was opened is closed by Drop.
        unsafe {
            let name = Name::new("Changes", &[]);
            shared.map = if create {
                let any: HANDLE = usize::MAX as HANDLE;
                CreateFileMappingW(
                    any,
                    null_mut(),
                    PAGE_READWRITE,
                    0,
                    size as DWORD,
                    name.ptr(),
                )
            } else {
                OpenFileMappingW(FILE_MAP_WRITE, 0, name.ptr())
            };
            if shared.map.is_null() {
                return None;
            }
            // A section of that name that is smaller than the table fails here.
            shared.table = MapViewOfFile(shared.map, FILE_MAP_WRITE, 0, 0, size as SIZE_T).cast();
            shared.mutex = CreateMutexW(null_mut(), 0, Name::new("Lock", &[]).ptr());
        }
        (!shared.table.is_null() && !shared.mutex.is_null()).then_some(shared)
    }

    /// Run `f` on the table, with the mutex held.
    fn with<R>(&self, f: impl FnOnce(*mut Table) -> R) -> Option<R> {
        // SAFETY: the mutex handle is open for as long as self is.
        unsafe {
            let got = WaitForSingleObject(self.mutex, LOCK_WAIT_MS);
            // Abandoned: its owner ended while it held the mutex. The table stays usable, as
            // any content is.
            if got != WAIT_OBJECT && got != WAIT_ABANDONED {
                return None;
            }
            let result = f(self.table);
            ReleaseMutex(self.mutex);
            Some(result)
        }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: each is closed once, and only if it was opened.
        unsafe {
            if !self.table.is_null() {
                UnmapViewOfFile(self.table as LPCVOID);
            }
            for handle in [self.map, self.mutex] {
                if !handle.is_null() {
                    CloseHandle(handle);
                }
            }
        }
    }
}

/// Wake one listener. False if it is gone.
fn wake(listener: Listener) -> bool {
    let name = Name::new("Listener", &[listener.process, listener.generation]);
    // SAFETY: the name outlives the call; the handle is checked and closed here.
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE | SYNCHRONIZE, 0, name.ptr());
        if event.is_null() {
            return false;
        }
        SetEvent(event);
        CloseHandle(event);
    }
    true
}

/// The library calls this for every change this process makes; the context is the mixer's number.
unsafe extern "system" fn report(context: PVOID, _mixer: HANDLE, kind: ULONG, value: ULONG) {
    // A change that came from another process is not passed on again.
    if RELAYING.load(SeqCst) {
        return;
    }
    let Some(shared) = Shared::open(false) else {
        return;
    };
    let from = GetCurrentProcessId();
    let change = Change {
        from,
        mixer: context as usize as u32,
        kind,
        value,
    };
    shared.with(|table| {
        // SAFETY: the table is mapped, and both indexes are inside it.
        unsafe {
            let count = addr_of!((*table).count).read_volatile();
            let slot = addr_of_mut!((*table).changes)
                .cast::<Change>()
                .add(count as usize % CHANGES);
            slot.write_volatile(change);
            addr_of_mut!((*table).count).write_volatile(count.wrapping_add(1));
            for i in 0..LISTENERS {
                let slot = addr_of_mut!((*table).listeners).cast::<Listener>().add(i);
                let listener = slot.read_volatile();
                if listener.process != 0 && listener.process != from && !wake(listener) {
                    slot.write_volatile(zeroed());
                }
            }
        }
    });
}

/// Have the library report this process's changes on every mixer. Called once, after it is set up.
pub unsafe fn report_changes(context: PMIXER_CONTEXT) {
    for i in 0..MMixerGetCount(context) {
        let mut mixer: HANDLE = null_mut();
        MMixerOpen(context, i, i as usize as PVOID, Some(report), &mut mixer);
    }
}

/// What a listening thread owns.
struct Listening {
    shared: Shared,
    event: HANDLE,
    me: Listener,
    /// The table's count up to which this process has seen the changes.
    seen: u32,
    /// Keeps this DLL loaded while the thread runs.
    module: HMODULE,
}

/// This process opened a mixer.
pub unsafe fn mixer_opened() {
    if OPEN.fetch_add(1, SeqCst) != 0 {
        return;
    }
    let me = Listener {
        process: GetCurrentProcessId(),
        generation: GENERATION.load(SeqCst),
    };
    // Without the table this process hears of its own changes only.
    let Some(shared) = Shared::open(true) else {
        return;
    };
    let name = Name::new("Listener", &[me.process, me.generation]);
    let event = CreateEventW(null_mut(), 0, 0, name.ptr());
    if event.is_null() {
        return;
    }
    let mut module: HMODULE = null_mut();
    let here = mixer_opened as unsafe fn() as usize as LPCWSTR;
    let memory =
        HeapAlloc(GetProcessHeap(), 0, size_of::<Listening>() as SIZE_T).cast::<Listening>();
    if memory.is_null() || GetModuleHandleExW(FROM_ADDRESS, here, &mut module) == 0 {
        if !memory.is_null() {
            HeapFree(GetProcessHeap(), 0, memory.cast());
        }
        CloseHandle(event);
        return;
    }
    // Registered before mixerOpen returns, so no change after it is missed.
    let seen = shared.with(|table| {
        // SAFETY: the table is mapped, and the index is inside it.
        unsafe {
            for i in 0..LISTENERS {
                let slot = addr_of_mut!((*table).listeners).cast::<Listener>().add(i);
                if slot.read_volatile().process == 0 {
                    slot.write_volatile(me);
                    break;
                }
            }
            addr_of!((*table).count).read_volatile()
        }
    });
    memory.write(Listening {
        shared,
        event,
        me,
        seen: seen.unwrap_or(0),
        module,
    });
    let thread = CreateThread(null_mut(), 0, Some(listen), memory.cast(), 0, null_mut());
    if thread.is_null() {
        end(memory);
        FreeLibrary(module);
        return;
    }
    CloseHandle(thread);
}

/// This process closed a mixer. After the last one its thread ends.
pub unsafe fn mixer_closed() {
    if OPEN.fetch_sub(1, SeqCst) != 1 {
        return;
    }
    let generation = GENERATION.fetch_add(1, SeqCst);
    wake(Listener {
        process: GetCurrentProcessId(),
        generation,
    });
}

/// Take the listener off the table and free what it owns.
unsafe fn end(memory: *mut Listening) {
    let listening = memory.read();
    HeapFree(GetProcessHeap(), 0, memory.cast());
    let me = listening.me;
    listening.shared.with(|table| {
        // SAFETY: the table is mapped, and the index is inside it.
        unsafe {
            for i in 0..LISTENERS {
                let slot = addr_of_mut!((*table).listeners).cast::<Listener>().add(i);
                let listener = slot.read_volatile();
                if (listener.process, listener.generation) == (me.process, me.generation) {
                    slot.write_volatile(zeroed());
                }
            }
        }
    });
    CloseHandle(listening.event);
}

unsafe extern "system" fn listen(parameter: LPVOID) -> DWORD {
    let memory = parameter.cast::<Listening>();
    let module = (*memory).module;
    loop {
        WaitForSingleObject((*memory).event, INFINITE);
        if GENERATION.load(SeqCst) != (*memory).me.generation {
            break;
        }
        relay(&mut *memory);
    }
    end(memory);
    FreeLibraryAndExitThread(module, 0)
}

/// Tell this process's clients about every change they have not seen.
unsafe fn relay(listening: &mut Listening) {
    let mut changes: [Change; CHANGES] = zeroed();
    let seen = listening.seen;
    let news = listening.shared.with(|table| {
        // SAFETY: the table is mapped, and every index is inside it.
        unsafe {
            let count = addr_of!((*table).count).read_volatile();
            // Of more changes than the table holds, the oldest are gone.
            let new = (count.wrapping_sub(seen) as usize).min(CHANGES);
            for (i, change) in changes.iter_mut().take(new).enumerate() {
                let at = count.wrapping_sub((new - i) as u32) as usize % CHANGES;
                *change = addr_of!((*table).changes)
                    .cast::<Change>()
                    .add(at)
                    .read_volatile();
            }
            (count, new)
        }
    });
    let Some((count, new)) = news else {
        return;
    };
    listening.seen = count;
    // The clients run with the table free: they may change a mixer themselves.
    let context = addr_of_mut!(MixerContext);
    for change in changes.iter().take(new) {
        let known = change.kind == MM_MIXM_LINE_CHANGE || change.kind == MM_MIXM_CONTROL_CHANGE;
        if change.from == listening.me.process || !known {
            continue;
        }
        let mixer = MMixerGetMixerInfoByIndex(context, change.mixer);
        if !mixer.is_null() {
            MixerEventListAcquire();
            RELAYING.store(true, SeqCst);
            MMixerNotifyControlChange(context, mixer, change.kind, change.value);
            RELAYING.store(false, SeqCst);
            MixerEventListRelease();
        }
    }
}
