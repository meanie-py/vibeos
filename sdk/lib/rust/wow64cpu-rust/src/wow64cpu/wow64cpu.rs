use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut Wow64CpuBopPage: PVOID =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

pub const WOW64_CURRENT_PROCESS: HANDLE = (-1isize) as HANDLE;

pub const WOW64_ZEROBITS_BELOW_2G: usize = 0x7FFF_FFFF;

pub const CTX_COPY_LO: u32 = 0x8C;

pub const CTX_COPY_HI: u32 = 0xC8;

/// i386 `CONTEXT` (the CPU area's WOW64_CONTEXT) field offsets, SegGs..SegSs: after
/// ContextFlags (4), Dr0..Dr7 (0x18) and FLOATING_SAVE_AREA (0x70). The C writes these as bare
/// hex in BTCpuResetToConsistentState; the island has no WOW64_CONTEXT to take offset_of from.
pub const WCTX_SEGGS: isize = 0x8C;
pub const WCTX_SEGFS: isize = 0x90;
pub const WCTX_SEGES: isize = 0x94;
pub const WCTX_SEGDS: isize = 0x98;
pub const WCTX_EDI: isize = 0x9C;
pub const WCTX_ESI: isize = 0xA0;
pub const WCTX_EBX: isize = 0xA4;
pub const WCTX_EDX: isize = 0xA8;
pub const WCTX_ECX: isize = 0xAC;
pub const WCTX_EAX: isize = 0xB0;
pub const WCTX_EBP: isize = 0xB4;
pub const WCTX_EIP: isize = 0xB8;
pub const WCTX_SEGCS: isize = 0xBC;
pub const WCTX_EFLAGS: isize = 0xC0;
pub const WCTX_ESP: isize = 0xC4;
pub const WCTX_SEGSS: isize = 0xC8;
/// `ExtendedRegisters`: the 32-bit FXSAVE image (xmm8-15 are reserved bytes in it).
pub const WCTX_EXT: usize = 0xCC;

/// CPU area +4, what the next guest entry has to do (`EnterGuest` in wow64cpu.S clears it).
/// REPLACED: resume the context as it stands instead of returning from the service.
pub const CPU_CTX_REPLACED_FLAG: u32 = 1;
/// LOAD_FP: load the FPU and SSE registers from `ExtendedRegisters`.
pub const CPU_CTX_LOAD_FP: u32 = 2;

pub const WCTX_CONTEXT_EXTENDED_REGISTERS: u32 = 0x0001_0020;

/// An FXSAVE image. The C keeps none: it took the floating-point state for "live silicon state a
/// native guest never round-trips through the CPU layer". An exception handler does round-trip
/// it: it runs in the guest between the fault and the return, and may use every register.
#[repr(C, align(16))]
struct FxImage([u8; 512]);

const FX_MXCSR: usize = 24;
const FX_MXCSR_MASK: usize = 28;
const FX_XMM: usize = 160;
/// Where xmm8 starts: a 32-bit image holds nothing from here on.
const FX_XMM8: usize = FX_XMM + 8 * 16;

impl FxImage {
    /// The registers of the running thread, as a 32-bit program sees them.
    unsafe fn live() -> Self {
        let mut image = FxImage([0; 512]);
        core::arch::asm!("fxsave [{}]", in(reg) image.0.as_mut_ptr(), options(nostack, preserves_flags));
        image.0[FX_XMM8..].fill(0);
        image
    }
    fn word(&self, at: usize) -> u32 {
        let mut bytes = [0; 4];
        bytes.copy_from_slice(&self.0[at..at + 4]);
        u32::from_ne_bytes(bytes)
    }
}

pub const WOW64_TEB_TLSSLOTS_OFFSET: usize = 0x1480;

pub const WOW64_TLS_CPURESERVED: u32 = 1;

unsafe extern "C" fn Wow64CpuArea() -> PBYTE {
    let offset: usize = (WOW64_TEB_TLSSLOTS_OFFSET as usize)
        + (WOW64_TLS_CPURESERVED as usize) * core::mem::size_of::<PVOID>();
    return *((NtCurrentTeb() as PBYTE).add(offset) as *mut PVOID) as PBYTE;
}

#[no_mangle]
pub unsafe extern "system" fn Wow64CpuDispatch(Ctx: PVOID, GuestEsp: ULONG) {
    let Service: ULONG = ::core::ptr::read_volatile(&(CTX_EAX!(Ctx)));
    let Arguments: PULONG = GuestEsp.wrapping_add(8) as ULONG_PTR as PULONG;
    let Result: ULONG = (Wow64SystemServiceEx(Service, Arguments)) as ULONG;

    /* A guest NtContinue routed through BTCpuSetContext during this service:
     * the CPU-area context now IS the state to resume (new Eip/Esp/Eax) —
     * the normal return-to-stub fixup below would clobber it. */
    if ::core::ptr::read_volatile(&(CPU_CTX_REPLACED!(Ctx))) & CPU_CTX_REPLACED_FLAG != 0 {
        return; /* EnterGuest clears the flag, once it has seen whether to load the FP state */
    }

    /* Return to the guest: EAX = result, pop the stub return address. */
    ::core::ptr::write_volatile(core::ptr::addr_of_mut!(CTX_EAX!(Ctx)), Result);
    ::core::ptr::write_volatile(
        core::ptr::addr_of_mut!(CTX_EIP!(Ctx)),
        ::core::ptr::read_volatile(GuestEsp as ULONG_PTR as *const ULONG),
    ); /* return-into-stub */
    ::core::ptr::write_volatile(core::ptr::addr_of_mut!(CTX_ESP!(Ctx)), GuestEsp.wrapping_add(4));
}

#[no_mangle]
pub unsafe extern "system" fn BTCpuProcessInit() {
    let mut Page: PVOID = core::ptr::null_mut();
    let mut Size: SIZE_T = 0x1000;
    let mut Status: LONG = NtAllocateVirtualMemory(
        WOW64_CURRENT_PROCESS,
        core::ptr::addr_of_mut!(Page),
        (WOW64_ZEROBITS_BELOW_2G) as ULONG_PTR,
        core::ptr::addr_of_mut!(Size),
        MEM_RESERVE | MEM_COMMIT,
        PAGE_EXECUTE_READWRITE,
    );
    let mut P: PBYTE;

    if Status < 0 || Page.is_null() || (Page as ULONG_PTR) >= 0x80000000 {
        DbgPrint(
            b"[WOW64CPU] FAIL: below-2GB trampoline alloc %08lx base=%p\n\0".as_ptr() as PCSTR,
            Status,
            Page,
        );
        return;
    }

    P = Page as PBYTE;
    /* +0  (32-bit, compat mode): far-jump CS 0x33 to the 64-bit landing @ +7.
     *     EA <off32> <sel16>  =  jmp far 0x33:(Page+7) */
    *P.add(0) = 0xEA;
    *(P.add(1) as *mut ULONG) =
        ((Page as ULONG_PTR) as ULONG).wrapping_add(7);
    *(P.add(5) as *mut USHORT) = 0x0033;
    /* +7  (64-bit): stash guest EAX, then jump to the real 64-bit dispatcher.
     *     41 89 C2              mov  r10d, eax
     *     48 B8 <imm64>         movabs rax, Wow64CpuSyscall64
     *     FF E0                 jmp  rax */
    *P.add(7) = 0x41;
    *P.add(8) = 0x89;
    *P.add(9) = 0xC2;
    *P.add(10) = 0x48;
    *P.add(11) = 0xB8;
    *(P.add(12) as *mut ULONGLONG) =
        ((core::ptr::addr_of_mut!(Wow64CpuSyscall64) as *mut BYTE).add(0) as ULONG_PTR)
            as ULONGLONG;
    *P.add(20) = 0xFF;
    *P.add(21) = 0xE0;

    Wow64CpuBopPage = Page;
    DbgPrint(
        b"[WOW64CPU] BTCpuProcessInit: heaven's-gate trampoline @ %p (64-bit landing %p)\n\0".as_ptr() as PCSTR,
        Page,
        (core::ptr::addr_of_mut!(Wow64CpuSyscall64) as *mut BYTE).add(0),
    );
}

#[no_mangle]
pub unsafe extern "system" fn BTCpuGetBopCode() -> PVOID {
    return Wow64CpuBopPage;
}

#[no_mangle]
pub unsafe extern "system" fn BTCpuThreadInit() {}

#[no_mangle]
// `Unknown` is renamed: the island has a `const Unknown`, which would make it a pattern.
pub unsafe extern "system" fn BTCpuSetContext(Thread: HANDLE, Process: HANDLE, Unknown_: PVOID, Context32: PVOID) -> LONG {
    let mut CpuArea: PBYTE = Wow64CpuArea();
    let mut Ctx: PBYTE;
    let mut Src: PBYTE = Context32 as PBYTE;
    let mut i: ULONG;

    let _ = Thread;
    let _ = Process;
    let _ = Unknown_;
    if Src.is_null() || CpuArea.is_null() {
        return 0xC000000D as ULONG as LONG; /* STATUS_INVALID_PARAMETER */
    }
    Ctx = CpuArea.add(16 as usize);

    /* Segments + integer + control state (SegGs..SegSs). Segments in the
     * source are ignored on entry — EnterGuest hardcodes 0x23/0x2B/0x53 — but
     * copying them keeps the CPU-area a faithful CONTEXT32 for a later
     * GetContext. EFlags gets IF + the reserved bit 1 forced on. */
    i = CTX_COPY_LO as ULONG;
    while i <= CTX_COPY_HI as ULONG {
        core::ptr::write_volatile(
            Ctx.add(i as usize) as *mut ULONG,
            core::ptr::read(Src.add(i as usize) as *const ULONG),
        );
        i = i.wrapping_add(4 as ULONG);
    }
    // The CTX_* lvalues are `volatile ULONG`: a volatile read-modify-write, then a volatile store.
    let efl = core::ptr::addr_of_mut!(CTX_EFL!(Ctx));
    core::ptr::write_volatile(efl, core::ptr::read_volatile(efl) | 0x202);
    let mut Entry = CPU_CTX_REPLACED_FLAG; /* dispatcher must resume THIS state, not fixup */
    let SrcFlags = core::ptr::read(Src as *const ULONG);
    if SrcFlags & WCTX_CONTEXT_EXTENDED_REGISTERS == WCTX_CONTEXT_EXTENDED_REGISTERS {
        let mut Image = FxImage([0; 512]);
        core::ptr::copy_nonoverlapping(Src.add(WCTX_EXT), Image.0.as_mut_ptr(), FX_XMM8);
        // Only the MXCSR bits this processor defines, as the kernel does for a 64-bit CONTEXT.
        // Windows 11 does the same for SetThreadContext. For NtContinue it is stricter: a 32-bit
        // program that continues with any other bit gets an access violation.
        let Live = FxImage::live();
        let Mask = match Live.word(FX_MXCSR_MASK) {
            0 => 0xFFBF,
            mask => mask,
        };
        let MxCsr = Image.word(FX_MXCSR) & Mask;
        Image.0[FX_MXCSR..FX_MXCSR + 4].copy_from_slice(&MxCsr.to_ne_bytes());
        core::ptr::copy_nonoverlapping(Image.0.as_ptr(), Ctx.add(WCTX_EXT), Image.0.len());
        Entry |= CPU_CTX_LOAD_FP;
    }
    core::ptr::write_volatile(core::ptr::addr_of_mut!(CPU_CTX_REPLACED!(Ctx)), Entry);
    return 0 as ULONG as LONG; /* STATUS_SUCCESS */
}

#[no_mangle]
pub unsafe extern "system" fn BTCpuGetContext(
    Thread: HANDLE,
    Process: HANDLE,
    Unknown_: PVOID, // renamed: the island's `const Unknown` would make it a pattern
    Context32: PVOID,
) -> LONG {
    let CpuArea: PBYTE = Wow64CpuArea();
    let mut Ctx: PBYTE = core::ptr::null_mut();
    let Dst: PBYTE = Context32 as PBYTE;
    let mut i: ULONG = 0;
    let mut Flags: ULONG = 0;

    let _ = Thread;
    let _ = Process;
    let _ = Unknown_;
    if Dst.is_null() || CpuArea.is_null() {
        return (0xC000000D as u32) as LONG;
    }
    Ctx = CpuArea.offset(16 as isize);

    Flags = *(Dst as *mut ULONG);
    i = CTX_COPY_LO as ULONG;
    while i <= CTX_COPY_HI as ULONG {
        core::ptr::write_volatile(
            Dst.offset(i as isize) as *mut ULONG,
            *(Ctx.offset(i as isize) as *mut ULONG),
        );
        i = i.wrapping_add(4 as ULONG);
    }
    if Flags & WCTX_CONTEXT_EXTENDED_REGISTERS == WCTX_CONTEXT_EXTENDED_REGISTERS {
        if core::ptr::read_volatile(&(CPU_CTX_REPLACED!(Ctx))) & CPU_CTX_LOAD_FP != 0 {
            /* Already set for the next entry: the live registers are a callback's leftovers. */
            core::ptr::copy_nonoverlapping(Ctx.add(WCTX_EXT), Dst.add(WCTX_EXT), 512);
        } else {
            /* 64-bit code keeps the control words and leaves the x87 registers alone; xmm0-7
             * are whatever this system service left in them, as after any call. */
            let Image = FxImage::live();
            core::ptr::copy_nonoverlapping(Image.0.as_ptr(), Dst.add(WCTX_EXT), Image.0.len());
        }
    }
    *(Dst as *mut ULONG) = Flags;
    return 0 as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn BTCpuResetToConsistentState(Info: *mut EXCEPTION_POINTERS) -> LONG {
    let H: *mut CONTEXT = (*Info).ContextRecord as *mut CONTEXT;
    let CpuArea: PBYTE = Wow64CpuArea();
    let mut Ctx: PBYTE = core::ptr::null_mut();

    if CpuArea.is_null() || (*H).SegCs as ULONG != 0x23 {
        return 0; // fault was in host 64-bit code — nothing of the guest's to flush
    }
    Ctx = CpuArea.offset(16 as isize);

    core::ptr::write_volatile(Ctx.offset(WCTX_SEGGS) as *mut ULONG, (*H).SegGs as ULONG); // SegGs
    core::ptr::write_volatile(Ctx.offset(WCTX_SEGFS) as *mut ULONG, (*H).SegFs as ULONG); // SegFs
    core::ptr::write_volatile(Ctx.offset(WCTX_SEGES) as *mut ULONG, (*H).SegEs as ULONG); // SegEs
    core::ptr::write_volatile(Ctx.offset(WCTX_SEGDS) as *mut ULONG, (*H).SegDs as ULONG); // SegDs
    core::ptr::write_volatile(Ctx.offset(WCTX_EDI) as *mut ULONG, (*H).Rdi as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_ESI) as *mut ULONG, (*H).Rsi as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_EBX) as *mut ULONG, (*H).Rbx as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_EDX) as *mut ULONG, (*H).Rdx as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_ECX) as *mut ULONG, (*H).Rcx as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_EAX) as *mut ULONG, (*H).Rax as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_EBP) as *mut ULONG, (*H).Rbp as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_EIP) as *mut ULONG, (*H).Rip as ULONG); // Eip
    core::ptr::write_volatile(Ctx.offset(WCTX_SEGCS) as *mut ULONG, (*H).SegCs as ULONG); // SegCs
    core::ptr::write_volatile(Ctx.offset(WCTX_EFLAGS) as *mut ULONG, (*H).EFlags as ULONG);
    core::ptr::write_volatile(Ctx.offset(WCTX_ESP) as *mut ULONG, (*H).Rsp as ULONG); // Esp
    core::ptr::write_volatile(Ctx.offset(WCTX_SEGSS) as *mut ULONG, (*H).SegSs as ULONG); // SegSs

    // The x87 registers are still the guest's. The SSE ones are in the kernel's context: the
    // 64-bit code since the fault has used them.
    let mut Image = FxImage::live();
    let Sse = &(*H).__bindgen_anon_1.__bindgen_anon_1;
    Image.0[FX_MXCSR..FX_MXCSR + 4].copy_from_slice(&(*H).MxCsr.to_ne_bytes());
    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(Sse.Xmm0) as *const u8,
        Image.0.as_mut_ptr().add(FX_XMM),
        FX_XMM8 - FX_XMM,
    );
    core::ptr::copy_nonoverlapping(Image.0.as_ptr(), Ctx.add(WCTX_EXT), Image.0.len());
    return 0;
}
#[no_mangle]
pub extern "system" fn BTCpuNotifyMapViewOfSection(
    a: PVOID,
    Base: PVOID,
    c: PVOID,
    d: SIZE_T,
    e: ULONG,
    f: ULONG,
) -> LONG {
    let _ = (a, Base, c, d, e, f);
    return 0; /* STATUS_SUCCESS */
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hDll: HINSTANCE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
    let _ = hDll;
    let _ = dwReason;
    let _ = lpReserved;
    return (TRUE) as BOOL;
}
