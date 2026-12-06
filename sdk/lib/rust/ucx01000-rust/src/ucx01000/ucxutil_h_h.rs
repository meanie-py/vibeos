use crate::prelude::*;
use ntkrnl_sys::ddk::LIST_ENTRY;
use core::ffi::c_void;







#[no_mangle]
pub unsafe extern "C" fn cxx_operator_new(Size: usize, Where: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let _ = Size; // UNREFERENCED_PARAMETER(Size)
    return Where;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete(Memory: PVOID, Where: PVOID) {
    UNREFERENCED_PARAMETER!(Memory);
    UNREFERENCED_PARAMETER!(Where);
}
#[no_mangle]
pub unsafe extern "system" fn UcxClearListEntry(Entry: PLIST_ENTRY) {
    (*Entry).Flink = core::ptr::null_mut();
    (*Entry).Blink = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn UcxIsListEntryLinked(Entry: *const LIST_ENTRY) -> BOOLEAN {
    return ((*Entry).Flink != core::ptr::null_mut()) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn UcxVerifierBreak(Verifying: BOOLEAN) {
    if Verifying != 0 && KdRefreshDebuggerNotPresent() == 0 {
        DbgBreakPoint();
    }
}

impl SpinLockGuard {
    pub unsafe fn __ctor_0(&mut self, Lock: PKSPIN_LOCK) {
        let this_: *mut Self = self;
        (*this_).m_Lock = Lock;
        {
            KeAcquireSpinLock((*this_).m_Lock, core::ptr::addr_of_mut!((*this_).m_OldIrql));
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        KeReleaseSpinLock((*this_).m_Lock, (*this_).m_OldIrql);
    }
}

impl DispatchLevelGuard {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        {
            KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!((*this_).m_OldIrql));
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        KeLowerIrql((*this_).m_OldIrql);
    }
}

impl UcxRequestArgs {
    pub unsafe fn __ctor_0(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        {
            let mut Params: WDF_REQUEST_PARAMETERS = core::mem::zeroed();

            WDF_REQUEST_PARAMETERS_INIT(core::ptr::addr_of_mut!(Params));
            WdfRequestGetParameters(Request, core::ptr::addr_of_mut!(Params));

            (*this_).Arg1 = Params.Parameters.Others.as_ref().Arg1;
            (*this_).Arg2 = Params.Parameters.Others.as_ref().Arg2;
            (*this_).Arg4 = Params.Parameters.Others.as_ref().Arg4;
        }
    }
}

impl UcxDriverState {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
