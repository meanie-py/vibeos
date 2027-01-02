use crate::shim::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{EXCEPTION_RECORD, RtlRaiseException, KD_SYMBOLS_INFO, NtQueryDebugFilterState, NtSetDebugFilterState, PCCH, PCH, PSTRING, PTEB_ACTIVE_FRAME, RtlImageNtHeader, STRING, va_list};

extern "C" {
    fn strlen(s: PCCH) -> usize;
    fn strncpy(dst: PCH, src: PCCH, n: usize) -> PCH;
    // ntoskrnl's formatter (ntoskrnl/ntprintf_trampoline.c). The C referenced it WEAK:
    // ntoskrnl has it, ntdll and the other rtl consumers do not and fell back to
    // _vsnprintf. Stable Rust cannot declare a weak extern; the `-alternatename` directive
    // below is the COFF form of the same thing: a link that ends with the name still
    // undefined resolves it to `rtldiag_vsnprintf_fallback` (until 2026-12-21 this dispatch
    // was `rtldiag_format_va` in the C shim dbgprint_variadic.c).
    fn ntprintf_va_format_a(dst: PCH, cap: usize, fmt: PCCH, ap: va_list) -> usize;
    fn _vsnprintf(dst: PCH, cap: usize, fmt: PCCH, ap: va_list) -> core::ffi::c_int;
}

// In this module so it lands in the object holding vDbgPrintExWithPrefixInternal, the
// reference it serves: a directive in an object the link never pulls does nothing.
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".section .drectve,\"yni\"",
    ".ascii \" -alternatename:_ntprintf_va_format_a=_rtldiag_vsnprintf_fallback \"",
    ".text",
);
#[cfg(not(target_arch = "x86"))]
core::arch::global_asm!(
    ".section .drectve,\"yni\"",
    ".ascii \" -alternatename:ntprintf_va_format_a=rtldiag_vsnprintf_fallback \"",
    ".text",
);

/// `ntprintf_va_format_a` where ntoskrnl's is absent: the CRT's `_vsnprintf`, its `int`
/// widened as the C's `(size_t)` cast did (sign-extending, so -1 on truncation stays -1).
#[no_mangle]
pub unsafe extern "C" fn rtldiag_vsnprintf_fallback(dst: PCH, cap: usize, fmt: PCCH, ap: va_list) -> usize {
    _vsnprintf(dst, cap, fmt, ap) as usize
}
extern "system" {
    // DebugService2 is NTAPI (asm: _DebugService2@12), not cdecl.
    fn DebugService2(Arg1: PVOID, Arg2: PVOID, Service: ULONG) -> ULONG;
}

// ---- file-scope preamble (translated) ----
pub const DBG_PRINTEXCEPTION_C: u32 = 0x40010006;
pub const DBG_STATUS_CONTROL_C: u32 = 1;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn _DbgPortRead(Port: USHORT) -> UCHAR {
    let Value: UCHAR;
    core::arch::asm!(
        "in al, dx",
        out("al") Value,
        in("dx") Port,
        options(nomem, nostack, preserves_flags)
    );
    Value
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn _DbgPortWrite(Port: USHORT, Value: UCHAR) {
    core::arch::asm!(
        "out dx, al",
        in("dx") Port,
        in("al") Value,
        options(nomem, nostack, preserves_flags),
    );
}

/// The UART kernel-mode DebugPrint writes to: COM1 unless kd64's KdInitSystem
/// moved it (DEBUGPORT=COM:0x<port>, an ACPI SPCR UART the loader found on a PC
/// without a legacy COM1). Defined here, in rtl, because every image that links
/// DebugPrint must resolve it; kd64's KdpStub prints to the same port.
#[no_mangle]
pub static mut RtlpDebugConsolePort: u16 = 0x3F8;

/// One writer at a time on the debug UART. Kernel-mode DebugPrint below writes the port
/// itself, and kd's serial print (kd-rust `KdpSerialPrint`, which takes this too) writes
/// it for user-mode prints; with no shared lock a print preempted mid-string came out
/// interleaved byte by byte with the other path. QEMU drains its UART instantly, so the
/// window is tiny there; the OptiPlex's real 16550 at 115200 made late-boot logs
/// unreadable. Taken with interrupts off; the spin is bounded, so a holder parked by a
/// bugcheck's freeze (or an NMI print on the holder's own CPU) costs garbled output,
/// never a hang.
#[no_mangle]
pub static RtlpDebugPortLock: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// Somebody has waited the whole time already. A parked holder never lets go, so the prints
/// after that wait only briefly, until the lock is taken again.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
static HOLDER_PARKED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Interrupts off, then the port lock (bounded). Stores the flags to restore in `*Flags`
/// and returns whether the lock was taken; pass both to RtlpReleaseDebugPort.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[no_mangle]
pub unsafe extern "C" fn RtlpAcquireDebugPort(Flags: *mut usize) -> u8 {
    use core::sync::atomic::Ordering;
    let flags: usize;
    #[cfg(target_arch = "x86_64")]
    core::arch::asm!("pushfq", "pop {0}", "cli", out(reg) flags);
    #[cfg(target_arch = "x86")]
    core::arch::asm!("pushfd", "pop {0}", "cli", out(reg) flags);
    // ~ a few hundred ms: far longer than any one print takes at 115200.
    let most = if HOLDER_PARKED.load(Ordering::Relaxed) { 1_000 } else { 50_000_000 };
    let mut spins = 0u32;
    while RtlpDebugPortLock
        .compare_exchange_weak(0, 1, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        spins += 1;
        if spins > most {
            HOLDER_PARKED.store(true, Ordering::Relaxed);
            *Flags = flags;
            return 0;
        }
        core::hint::spin_loop();
    }
    HOLDER_PARKED.store(false, Ordering::Relaxed);
    *Flags = flags;
    1
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[no_mangle]
pub unsafe extern "C" fn RtlpReleaseDebugPort(flags: usize, held: u8) {
    if held != 0 {
        RtlpDebugPortLock.store(0, core::sync::atomic::Ordering::Release);
    }
    if flags & 0x200 != 0 {
        core::arch::asm!("sti");
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
unsafe fn console_port() -> USHORT {
    core::ptr::read_volatile(core::ptr::addr_of!(RtlpDebugConsolePort))
}

#[no_mangle]
pub unsafe extern "system" fn DebugPrint(
    DebugString: PSTRING,
    ComponentId: ULONG,
    Level: ULONG,
) -> ULONG {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        let cs: USHORT;
        core::arch::asm!("mov {0:x}, cs", out(reg) cs);
        if (cs & 3) == 0 {
            let port = console_port();
            let mut flags = 0usize;
            let held = RtlpAcquireDebugPort(&mut flags);
            let lcr = _DbgPortRead(port + 3);
            if lcr & 0x80 != 0 {
                _DbgPortWrite(port + 3, lcr & 0x7F);
            }
            let mut i: USHORT = 0;
            while i < (*DebugString).Length {
                while _DbgPortRead(port + 5) & 0x20 == 0 {}
                _DbgPortWrite(port, *(*DebugString).Buffer.offset(i as isize) as UCHAR);
                i += 1;
            }
            RtlpReleaseDebugPort(flags, held);
            return STATUS_SUCCESS as ULONG;
        }
    }

    DebugService(
        BREAKPOINT_PRINT,
        (*DebugString).Buffer as *mut core::ffi::c_void,
        UlongToPtr((*DebugString).Length as ULONG),
        UlongToPtr(ComponentId),
        UlongToPtr(Level),
    )
}

#[no_mangle]
pub unsafe extern "system" fn DebugPrompt(Output: PSTRING, Input: PSTRING) -> ULONG {
    DebugService(
        BREAKPOINT_PROMPT,
        (*Output).Buffer as *mut core::ffi::c_void,
        UlongToPtr((*Output).Length as ULONG),
        (*Input).Buffer as *mut core::ffi::c_void,
        UlongToPtr((*Input).MaximumLength as ULONG),
    )
}

#[no_mangle]
pub unsafe extern "system" fn vDbgPrintExWithPrefixInternal(
    Prefix: PCCH,
    ComponentId: ULONG,
    Level: ULONG,
    Format: PCCH,
    ap: va_list,
    HandleBreakpoint: BOOLEAN,
) -> ULONG {

    let Status: NTSTATUS;
    let mut DebugString: STRING = core::mem::zeroed();
    let mut Length: SIZE_T;
    let PrefixLength: SIZE_T;

    if (ComponentId != MAXULONG)
        && (NtQueryDebugFilterState(ComponentId, Level)) != (1i32 as NTSTATUS)
    {
        return STATUS_SUCCESS as ULONG;
    }

    if RtlpSetInDbgPrint() != 0 {
        return STATUS_SUCCESS as ULONG;
    }

    // The C is `CHAR Buffer[512];` -- uninitialised, free. The translation
    // wrote `[0; 512]`, which is a 512-byte memset, and declared it at the top
    // so it ran on EVERY DbgPrint -- including the filtered and re-entrant
    // calls that return two lines above without ever touching the buffer. This
    // is one of the hottest paths in the system.
    //
    // It also distorted stack diagnostics: the memset was the first thing to
    // TOUCH the new frame, so a thread crossing a guard page anywhere under a
    // DbgPrint reported the fault against this function instead of against
    // whatever actually consumed the stack. That cost a probe today.
    //
    // NOTE the 512-byte FRAME is faithful to the C and is not the issue --
    // tracing costs the same stack in ReactOS as it does here. Only the memset
    // was ours, and MaybeUninit removes it outright: the C never writes a byte
    // it does not then fill, and neither does this. Only the first `Length`
    // bytes are ever read back, exactly as in the C.
    const DBG_BUFFER_LEN: usize = 512;
    let mut Buffer = core::mem::MaybeUninit::<[CHAR; DBG_BUFFER_LEN]>::uninit();
    let BufferPtr = Buffer.as_mut_ptr() as *mut CHAR;

    // Guard against incorrect pointers: the prefix, the format and every %s
    // argument are the caller's. A bad one fails the print with the fault's
    // code instead of taking the caller (or, in kernel mode, the machine) down.
    let formatted = ntkrnl_sys::seh::try_except_all(|| {
        let mut prefix_len = strlen(Prefix);
        if prefix_len > DBG_BUFFER_LEN {
            prefix_len = DBG_BUFFER_LEN;
        }
        strncpy(BufferPtr, Prefix, prefix_len);
        let len = ntprintf_va_format_a(
            BufferPtr.add(prefix_len),
            DBG_BUFFER_LEN - prefix_len,
            Format,
            ap,
        );
        (prefix_len, len)
    });
    match formatted {
        Ok((p, l)) => {
            PrefixLength = p;
            Length = l;
        }
        Err(code) => {
            RtlpClearInDbgPrint();
            return code as ULONG;
        }
    }

    if Length == MAXULONG as SIZE_T {
        *BufferPtr.add(DBG_BUFFER_LEN - 2) = b'\n' as CHAR;
        *BufferPtr.add(DBG_BUFFER_LEN - 1) = b'\0' as CHAR;

        Length = (DBG_BUFFER_LEN - 1) as SIZE_T;
    } else {
        Length += PrefixLength;
    }

    DebugString.Length = Length as USHORT;
    DebugString.Buffer = BufferPtr;

    // First, let a user-mode debugger see it, as DBG_PRINTEXCEPTION_C. If none
    // handles the raise it comes back to our own frame; the C catches it there
    // and falls through to DebugPrint, so a process without a willing debugger
    // is not killed by its own DbgPrint. RtlpCheckForActiveDebugger is FALSE in
    // kernel mode, so this is ntdll's path only. (The C compiled the block out
    // under _USE_DUMMY_PSEH; with a real catch it is live, as upstream intends.)
    if RtlpCheckForActiveDebugger() != 0 {
        let mut ExceptionRecord: EXCEPTION_RECORD = core::mem::zeroed();
        ExceptionRecord.ExceptionCode = DBG_PRINTEXCEPTION_C as _;
        ExceptionRecord.ExceptionRecord = core::ptr::null_mut();
        ExceptionRecord.NumberParameters = 2;
        ExceptionRecord.ExceptionFlags = 0;
        ExceptionRecord.ExceptionInformation[0] = DebugString.Length as ntkrnl_sys::ddk::ULONG_PTR + 1;
        ExceptionRecord.ExceptionInformation[1] = DebugString.Buffer as ntkrnl_sys::ddk::ULONG_PTR;
        let record = core::ptr::addr_of_mut!(ExceptionRecord);
        if ntkrnl_sys::seh::try_except_all(|| RtlRaiseException(record)).is_ok() {
            RtlpClearInDbgPrint();
            return STATUS_SUCCESS as ULONG;
        }
    }

    Status = DebugPrint(&mut DebugString, ComponentId, Level) as NTSTATUS;

    if HandleBreakpoint != 0 {
        if Status == STATUS_BREAKPOINT {
            DbgBreakPointWithStatus(DBG_STATUS_CONTROL_C);
        }
    }

    RtlpClearInDbgPrint();
    Status as ULONG
}

#[no_mangle]
pub unsafe extern "system" fn DbgPrintEmitPreformatted(
    Body: PCCH,
    BodyLength: USHORT,
    ComponentId: ULONG,
    Level: ULONG,
) -> ULONG {
    let Status: NTSTATUS;
    let mut DebugString: STRING = core::mem::zeroed();

    if (ComponentId != MAXULONG)
        && (NtQueryDebugFilterState(ComponentId, Level)) != (1i32 as NTSTATUS)
    {
        return STATUS_SUCCESS as ULONG;
    }

    if RtlpSetInDbgPrint() != 0 {
        return STATUS_SUCCESS as ULONG;
    }

    DebugString.Length = BodyLength;
    DebugString.Buffer = Body as PCHAR;

    Status = DebugPrint(&mut DebugString, ComponentId, Level) as NTSTATUS;

    RtlpClearInDbgPrint();
    Status as ULONG
}

#[no_mangle]
pub unsafe extern "system" fn vDbgPrintExWithPrefix(
    Prefix: PCCH,
    ComponentId: ULONG,
    Level: ULONG,
    Format: PCCH,
    ap: va_list,
) -> ULONG {
    vDbgPrintExWithPrefixInternal(Prefix, ComponentId, Level, Format, ap, 1u8)
}

#[no_mangle]
pub unsafe extern "system" fn vDbgPrintEx(
    ComponentId: ULONG,
    Level: ULONG,
    Format: PCCH,
    ap: va_list,
) -> ULONG {
    vDbgPrintExWithPrefixInternal(
        b"\0".as_ptr() as PCCH,
        ComponentId,
        Level,
        Format,
        ap,
        1u8,
    )
}

// DbgPrint / DbgPrintEx / DbgPrintReturnControlC are C-variadic (`...`) entry
// points. rtl-rust builds on the *stable* toolchain, which cannot DEFINE a
// C-variadic fn (`#![feature(c_variadic)]` is nightly-only). The thin
// `va_start` trampolines therefore live in C (sdk/lib/rtl/dbgprint_variadic.c)
// and forward into the Rust worker `vDbgPrintExWithPrefixInternal` above.
// (Same language-limitation pattern as "i386 SList Pop must be global_asm!".)

#[no_mangle]
pub unsafe extern "system" fn DbgPrompt(
    Prompt: PCCH,
    Response: PCH,
    MaximumResponseLength: ULONG,
) -> ULONG {
    let mut Output: STRING = core::mem::zeroed();
    let mut Input: STRING = core::mem::zeroed();

    Input.MaximumLength = MaximumResponseLength as USHORT;
    Input.Buffer = Response;

    Output.Length = strlen(Prompt) as USHORT;
    Output.Buffer = Prompt as PCHAR;

    DebugPrompt(
        core::ptr::addr_of_mut!(Output),
        core::ptr::addr_of_mut!(Input),
    )
}

#[no_mangle]
pub unsafe extern "system" fn DbgQueryDebugFilterState(
    ComponentId: ULONG,
    Level: ULONG,
) -> NTSTATUS {
    NtQueryDebugFilterState(ComponentId, Level)
}

#[no_mangle]
pub unsafe extern "system" fn DbgSetDebugFilterState(
    ComponentId: ULONG,
    Level: ULONG,
    State: BOOLEAN,
) -> NTSTATUS {
    NtSetDebugFilterState(ComponentId, Level, State)
}

#[no_mangle]
pub unsafe extern "system" fn DbgLoadImageSymbols(
    Name: PSTRING,
    Base: *mut core::ffi::c_void,
    ProcessId: usize,
) {
    let mut SymbolInfo: KD_SYMBOLS_INFO = core::mem::zeroed();

    SymbolInfo.BaseOfDll = Base;
    SymbolInfo.ProcessId = ProcessId as _;

    let NtHeader = RtlImageNtHeader(Base);
    if !NtHeader.is_null() {
        SymbolInfo.CheckSum = (*NtHeader).OptionalHeader.CheckSum;
        SymbolInfo.SizeOfImage = (*NtHeader).OptionalHeader.SizeOfImage;
    } else {
        SymbolInfo.SizeOfImage = 0;
        SymbolInfo.CheckSum = 0;
    }

    DebugService2(
        Name as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(SymbolInfo) as *mut core::ffi::c_void,
        BREAKPOINT_LOAD_SYMBOLS,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DbgUnLoadImageSymbols(
    Name: PSTRING,
    Base: PVOID,
    ProcessId: ULONG_PTR,
) {
    let mut SymbolInfo: KD_SYMBOLS_INFO = core::mem::zeroed();

    SymbolInfo.BaseOfDll = Base;
    SymbolInfo.ProcessId = ProcessId as _;
    SymbolInfo.SizeOfImage = 0;
    SymbolInfo.CheckSum = 0;

    DebugService2(
        Name as PVOID,
        core::ptr::addr_of_mut!(SymbolInfo) as PVOID,
        BREAKPOINT_UNLOAD_SYMBOLS,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DbgCommandString(Name: PCCH, Command: PCH) {

    let mut NameString: STRING = core::mem::zeroed();
    let mut CommandString: STRING = core::mem::zeroed();

    NameString.Buffer = Name as PCH;
    NameString.Length = strlen(Name) as USHORT;
    CommandString.Buffer = Command as PCH;
    CommandString.Length = strlen(Command as PCCH) as USHORT;

    DebugService2(
        core::ptr::addr_of_mut!(NameString) as PVOID,
        core::ptr::addr_of_mut!(CommandString) as PVOID,
        BREAKPOINT_COMMAND_STRING,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RtlPopFrame(Frame: PTEB_ACTIVE_FRAME) {
    (*NtCurrentTeb()).ActiveFrame = (*Frame).Previous;
}

#[no_mangle]
pub unsafe extern "system" fn RtlPushFrame(Frame: PTEB_ACTIVE_FRAME) {
    (*Frame).Previous = (*NtCurrentTeb()).ActiveFrame;
    (*NtCurrentTeb()).ActiveFrame = Frame;
}

#[no_mangle]
pub unsafe extern "system" fn RtlGetFrame() -> PTEB_ACTIVE_FRAME {
    (*NtCurrentTeb()).ActiveFrame
}
