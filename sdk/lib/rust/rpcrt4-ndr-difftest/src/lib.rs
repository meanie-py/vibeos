//! rpcrt4-rust's NDR engine (ndr_marshall.rs, compiled unmodified via #[path]) on the host, for
//! the differential harness in tests/diff.rs. Its crate context is restated here: the bindgen
//! types (build.rs), the debug macros as type-checked no-ops, and the few externals it calls.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_imports,
         unused_mut, unused_variables, unused_assignments, unused_unsafe, unused_parens,
         unused_macros, static_mut_refs, clippy::all)]

#[macro_use]
mod macros {
    // As rpcrt4-rust's prelude: the arguments are type-checked, nothing is printed.
    macro_rules! TRACE { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! WARN { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! ERR { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! FIXME { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! WINE_TRACE { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! WINE_WARN { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! WINE_ERR { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    macro_rules! WINE_FIXME { ($($a:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($a)*) }; }
    include!(concat!(env!("OUT_DIR"), "/macros.rs"));
}

pub mod types {
    include!(concat!(env!("OUT_DIR"), "/types.rs"));
}

pub mod prelude {
    pub use crate::types::*;
    pub use crate::externs::*;
    pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
    pub use core::ptr::{addr_of, addr_of_mut};
    // ntdll_sys's spelling (bindgen: `#define TRUE 1` is u32), which the bitfield setters want.
    pub const TRUE: u32 = 1;
    pub const FALSE: u32 = 0;
    pub use crate::rpcrt4::ndr_ole::*;
    pub use win32macros_rust::{LOBYTE, MAKELONG};
    // Named only inside the type-checked (never-called) trace arguments.
    pub use win32macros_rust::{debugstr_a, debugstr_an, debugstr_guid, debugstr_w, debugstr_wn,
                               wine_dbgstr_a, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_w};
    pub const NULL: *mut c_void = core::ptr::null_mut();
    pub const SHRT_MAX: i32 = 32767;
    pub type size_t = usize;
    include!(concat!(env!("OUT_DIR"), "/inlines.rs"));
}

/// What ndr_marshall.rs calls outside itself. Defined by the harness's C environment
/// (csrc/env.c), shared with the genuine C, so only the NDR engine under grade differs.
pub mod externs {
    use crate::types::*;
    use core::ffi::c_void;
    extern "C" {
        pub fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
        pub fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
        pub fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
        pub fn strlen(s: *const i8) -> usize;
    }
    extern "system" {
        pub fn lstrlenW(s: LPCWSTR) -> i32;
    }
    extern "system" {
        /// Shared with the C side (csrc/env.c): records the status and unwinds to the case.
        pub fn RpcRaiseException(exception: RPC_STATUS) -> !;
    }
}

/// Which FC_PP repeat step the mutant engine breaks (0 = none). Single-threaded test.
pub mod mutant {
    use core::sync::atomic::{AtomicU32, Ordering};
    static SITE: AtomicU32 = AtomicU32::new(0);
    /// Select the broken site (0 = none).
    pub fn select(k: u32) {
        SITE.store(k, Ordering::Relaxed);
    }
    #[inline(never)]
    pub fn step(k: u32) -> u32 {
        if SITE.load(Ordering::Relaxed) == k { 8 } else { 1 }
    }
}

/// A call the harness does not model: loud, never a guess.
pub fn unmodeled(name: &str) -> ! {
    eprintln!("rpcrt4-ndr-difftest: unmodeled call reached: {name}");
    std::process::abort()
}

// Rooted at rpcrt4-rust's own module dir, so `mod ndr_marshall;` is the shipping file.
#[path = "../../rpcrt4-rust/src/rpcrt4"]
pub mod rpcrt4 {
    // Context handles, full pointers and interface pointers are outside every case graded
    // here; reaching one aborts.
    pub mod ndr_contexthandle {
        use crate::types::*;
        use core::ffi::*;
        pub unsafe extern "system" fn NDRCContextMarshall(CContext: NDR_CCONTEXT, pBuff: *mut c_void) { crate::unmodeled("NDRCContextMarshall") }
        pub unsafe extern "system" fn NDRCContextUnmarshall(CContext: *mut NDR_CCONTEXT, hBinding: RPC_BINDING_HANDLE, pBuff: *mut c_void, DataRepresentation: ULONG) { crate::unmodeled("NDRCContextUnmarshall") }
        pub unsafe extern "system" fn NDRSContextMarshall2(hBinding: RPC_BINDING_HANDLE, SContext: NDR_SCONTEXT, pBuff: *mut c_void, userRunDownIn: NDR_RUNDOWN, CtxGuard: *mut c_void, Flags: ULONG) { crate::unmodeled("NDRSContextMarshall2") }
        pub unsafe extern "system" fn NDRSContextUnmarshall2(hBinding: RPC_BINDING_HANDLE, pBuff: *mut c_void, DataRepresentation: ULONG, CtxGuard: *mut c_void, Flags: ULONG) -> NDR_SCONTEXT { crate::unmodeled("NDRSContextUnmarshall2") }
    }
    pub mod ndr_fullpointer {
        use crate::types::*;
        use core::ffi::*;
        pub unsafe extern "system" fn NdrFullPointerFree(pXlatTables: PFULL_PTR_XLAT_TABLES, Pointer: *mut c_void) -> i32 { crate::unmodeled("NdrFullPointerFree") }
        pub unsafe extern "system" fn NdrFullPointerInsertRefId(pXlatTables: PFULL_PTR_XLAT_TABLES, RefId: ULONG, pPointer: *mut c_void) { crate::unmodeled("NdrFullPointerInsertRefId") }
        pub unsafe extern "system" fn NdrFullPointerQueryPointer(pXlatTables: PFULL_PTR_XLAT_TABLES, pPointer: *mut c_void, QueryType: c_uchar, pRefId: *mut ULONG) -> c_int { crate::unmodeled("NdrFullPointerQueryPointer") }
        pub unsafe extern "system" fn NdrFullPointerQueryRefId(pXlatTables: PFULL_PTR_XLAT_TABLES, RefId: ULONG, QueryType: c_uchar, ppPointer: *mut *mut c_void) -> c_int { crate::unmodeled("NdrFullPointerQueryRefId") }
    }
    pub mod ndr_ole {
        use crate::types::*;
        use core::ffi::*;
        pub unsafe extern "system" fn NdrInterfacePointerMarshall(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut c_uchar, pFormat: PFORMAT_STRING) -> *mut c_uchar { crate::unmodeled("NdrInterfacePointerMarshall") }
        pub unsafe extern "system" fn NdrInterfacePointerUnmarshall(pStubMsg: PMIDL_STUB_MESSAGE, ppMemory: *mut *mut c_uchar, pFormat: PFORMAT_STRING, fMustAlloc: c_uchar) -> *mut c_uchar { crate::unmodeled("NdrInterfacePointerUnmarshall") }
        pub unsafe extern "system" fn NdrInterfacePointerBufferSize(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut c_uchar, pFormat: PFORMAT_STRING) { crate::unmodeled("NdrInterfacePointerBufferSize") }
        pub unsafe extern "system" fn NdrInterfacePointerMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG { crate::unmodeled("NdrInterfacePointerMemorySize") }
        pub unsafe extern "system" fn NdrInterfacePointerFree(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut c_uchar, pFormat: PFORMAT_STRING) { crate::unmodeled("NdrInterfacePointerFree") }
    }
    /// ndr_marshall.rs with one FC_PP repeat step selectable as `+= 8` (build.rs `mutant`).
    pub mod ndr_marshall_mutant {
        include!(concat!(env!("OUT_DIR"), "/ndr_marshall_mutant.rs"));
    }
    pub mod ndr_marshall;
}

/// The unmarshal bounds guard on a size that wraps the address space. With the old
/// `Buffer.add(size) < Buffer` the wrapped end passed as in bounds in release builds;
/// `size_fits` compares addresses, so it must refuse.
#[cfg(test)]
mod bounds {
    use crate::rpcrt4::ndr_marshall::size_fits;
    use core::ffi::{c_ulong, c_void};

    extern "C" {
        fn ndr_try(f: unsafe extern "C" fn(*mut c_void), arg: *mut c_void) -> c_ulong;
    }

    fn fits(buffer: usize, end: usize, size: u32) -> bool {
        size_fits(buffer as *const u8, end as *const u8, size)
    }

    #[test]
    fn a_size_that_wraps_the_address_space_is_rejected() {
        // `top + 0x20` wraps to 0x10, below `end`: only an address compare catches it
        assert!(!fits(usize::MAX - 15, usize::MAX - 1, 0x20));
        assert!(!fits(0x1000, 0x1010, u32::MAX));
    }

    /// End to end: a conformant string whose wire counts say 0xFFFFFFF0 bytes, in a 16-byte
    /// buffer, through the shipping NdrConformantStringUnmarshall. On i686 that length wraps
    /// the buffer pointer; on x86_64 it runs far past the end. Either way the unmarshaller
    /// must raise RPC_X_BAD_STUB_DATA before touching memory, never read past the buffer.
    #[test]
    fn a_wrapping_wire_string_length_is_refused() {
        assert_eq!(unsafe { unmarshal_cstring(0xFFFF_FFF0) }, 1783); // RPC_X_BAD_STUB_DATA
        assert_eq!(unsafe { unmarshal_cstring(4) }, 0); // the same buffer, honest counts
    }

    /// Unmarshal `[max][offset=0][actual]` + "abc\0" as FC_C_CSTRING; the raised status, or 0.
    unsafe fn unmarshal_cstring(count: u32) -> c_ulong {
        use crate::rpcrt4::ndr_marshall::NdrConformantStringUnmarshall;
        use crate::types::{MIDL_STUB_MESSAGE, RPC_MESSAGE};
        struct Arg {
            msg: MIDL_STUB_MESSAGE,
            out: *mut u8,
        }
        unsafe extern "C" fn run(a: *mut c_void) {
            static FMT: [u8; 2] = [0x22, 0x5c]; // FC_C_CSTRING, FC_PAD
            let a = &mut *(a as *mut Arg);
            NdrConformantStringUnmarshall(&mut a.msg, &mut a.out, FMT.as_ptr(), 0);
        }
        let mut wire = [0u8; 16];
        wire[0..4].copy_from_slice(&count.to_le_bytes()); // MaxCount
        wire[8..12].copy_from_slice(&count.to_le_bytes()); // ActualCount
        wire[12..16].copy_from_slice(b"abc\0");
        let mut rpc: RPC_MESSAGE = core::mem::zeroed();
        rpc.Buffer = wire.as_mut_ptr() as *mut c_void;
        rpc.BufferLength = wire.len() as _;
        let mut arg = Arg { msg: core::mem::zeroed(), out: core::ptr::null_mut() };
        arg.msg.RpcMsg = &mut rpc;
        arg.msg.Buffer = wire.as_mut_ptr();
        arg.msg.BufferStart = wire.as_mut_ptr();
        arg.msg.BufferEnd = wire.as_mut_ptr().add(wire.len());
        arg.msg.IsClient = 1;
        let mut out = [0u8; 8];
        arg.out = out.as_mut_ptr();
        ndr_try(run, &mut arg as *mut Arg as *mut c_void)
    }

    #[test]
    fn sizes_up_to_the_end_pass_and_past_it_fail() {
        assert!(fits(0x1000, 0x1010, 0x10));
        assert!(fits(0x1000, 0x1010, 0));
        assert!(!fits(0x1000, 0x1010, 0x11));
    }
}
