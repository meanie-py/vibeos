use crate::prelude::*;
use ntkrnl_sys::ddk::{PDRIVER_OBJECT, PUNICODE_STRING};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut DebugTraceLevel: ULONG = MIN_TRACE as ULONG;

#[no_mangle]
pub static mut CancelId: LONG = 0;

/// FALSE: miniports read *FlowControl as 0 (upstream 554648714e7).
pub static mut NdisEnableTxRxFlowControl: ULONG = 1;

const fn ascii_w<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}

/// With a kernel debugger attached, turn TX/RX flow control off: stopped at a breakpoint the
/// NIC keeps receiving, runs out of buffers and can start spamming pause frames. The services
/// value NDIS\Parameters\AllowFlowControlUnderDebugger (REG_DWORD) keeps it on.
unsafe fn NdisReadRegistryEntries() {
    extern "C" {
        // a data export: the import slot holds its address (cf. aux_klib's KiBugCheckData)
        #[cfg_attr(target_arch = "x86", link_name = "_imp__KdDebuggerEnabled")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp_KdDebuggerEnabled")]
        static __imp_KdDebuggerEnabled: *const BOOLEAN;
    }
    static PATH: [u16; 16] = ascii_w(b"NDIS\\Parameters\0");
    static NAME: [u16; 30] = ascii_w(b"AllowFlowControlUnderDebugger\0");

    let mut AllowFlowControlUnderDebugger: ULONG = 0;
    let mut QueryTable: [ntkrnl_sys::ddk::RTL_QUERY_REGISTRY_TABLE; 2] = core::mem::zeroed();
    QueryTable[0].Flags = (RTL_QUERY_REGISTRY_DIRECT | RTL_QUERY_REGISTRY_TYPECHECK) as ULONG;
    QueryTable[0].Name = NAME.as_ptr() as _;
    QueryTable[0].EntryContext = &mut AllowFlowControlUnderDebugger as *mut ULONG as PVOID;
    QueryTable[0].DefaultType = ((REG_DWORD << RTL_QUERY_REGISTRY_TYPECHECK_SHIFT) | REG_DWORD) as ULONG;
    QueryTable[0].DefaultData = &mut AllowFlowControlUnderDebugger as *mut ULONG as PVOID;
    QueryTable[0].DefaultLength = core::mem::size_of::<ULONG>() as ULONG;
    ntkrnl_sys::ddk::RtlQueryRegistryValues(
        RTL_REGISTRY_SERVICES as ULONG,
        PATH.as_ptr() as _,
        QueryTable.as_mut_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    NdisEnableTxRxFlowControl = 1;
    if *__imp_KdDebuggerEnabled != 0 {
        NdisEnableTxRxFlowControl = AllowFlowControlUnderDebugger;
    }
}

#[no_mangle]
pub unsafe extern "system" fn MainUnload(DriverObject: PDRIVER_OBJECT) {
    NDIS_DbgPrint!(MAX_TRACE, b"Leaving.\n\0".as_ptr() as *const i8);
}

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(
    DriverObject: PDRIVER_OBJECT,
    RegistryPath: PUNICODE_STRING,
) -> NTSTATUS {
    NDIS_DbgPrint!(MAX_TRACE, b"Called.\n\0".as_ptr() as PCSTR);

    InitializeListHead(core::ptr::addr_of_mut!(ProtocolListHead));
    KeInitializeSpinLock(core::ptr::addr_of_mut!(ProtocolListLock));
    crate::ndis::protocol::init_binding_changes();

    InitializeListHead(core::ptr::addr_of_mut!(MiniportListHead));
    KeInitializeSpinLock(core::ptr::addr_of_mut!(MiniportListLock));

    InitializeListHead(core::ptr::addr_of_mut!(AdapterListHead));
    KeInitializeSpinLock(core::ptr::addr_of_mut!(AdapterListLock));

    (*DriverObject).DriverUnload =
        Some(MainUnload);

    CancelId = 0 as LONG;

    NdisReadRegistryEntries();

    return STATUS_SUCCESS;
}

/// C-variadic in the C (`_cdecl`, `...`), but the body reads only the three fixed arguments,
/// and on all three ABIs a cdecl caller's fixed integer arguments land where a 3-argument
/// callee reads them (i386: the caller pops). So the fixed-arity definition is the whole
/// function; stable Rust could not define the variadic one anyway.
#[no_mangle]
pub unsafe extern "C" fn NdisWriteErrorLogEntry(
    NdisAdapterHandle: NDIS_HANDLE,
    ErrorCode: NDIS_ERROR_CODE,
    NumberOfErrorValues: ULONG,
) {
    NDIS_DbgPrint!(MIN_TRACE, b"ERROR: ErrorCode 0x%x\n\0".as_ptr(), ErrorCode);
    /* ASSERT(0); */
}

#[no_mangle]
pub unsafe extern "system" fn NdisWriteEventLogEntry(
    LogHandle: PVOID,
    EventCode: NDIS_STATUS,
    UniqueEventValue: ULONG,
    NumStrings: USHORT,
    StringsList: PVOID,
    DataSize: ULONG,
    Data: PVOID,
) -> NDIS_STATUS {
    NDIS_DbgPrint!(MAX_TRACE, b"Called.\n\0".as_ptr() as PCSTR);
    return NDIS_STATUS_SUCCESS;
}
