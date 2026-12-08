use crate::prelude::*;
use ntkrnl_sys::ddk::{KeCancelTimer, KeInitializeDpc, KeInitializeTimer, KeSetTimer, LARGE_INTEGER, LIST_ENTRY};
use core::ffi::c_void;










#[no_mangle]
pub unsafe extern "C" fn cxx_operator_new(Size: usize, Where: PVOID) -> PVOID {
    UNREFERENCED_PARAMETER!(Size);
    return Where;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete(Memory: PVOID, Where: PVOID) {
    UNREFERENCED_PARAMETER!(Memory);
    UNREFERENCED_PARAMETER!(Where);
}

#[no_mangle]
pub unsafe extern "system" fn HubClearListEntry(Entry: PLIST_ENTRY) {
    (*Entry).Flink = core::ptr::null_mut();
    (*Entry).Blink = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn HubIsListEntryLinked(Entry: *const LIST_ENTRY) -> BOOLEAN {
    return ((*Entry).Flink != core::ptr::null_mut()) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubDereferenceDeferred(Object: WDFOBJECT) {
    let mut Irql: KIRQL = 0;

    KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(Irql));
    WdfObjectDereference(Object);
    KeLowerIrql(Irql);
}
#[no_mangle]
pub unsafe extern "system" fn HubDeleteDeferred(Object: WDFOBJECT) {
    let mut Irql: KIRQL = 0;

    KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(Irql));
    WdfObjectDelete(Object);
    KeLowerIrql(Irql);
}

impl HubSpinLockGuard {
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

impl HubWaitLockGuard {
    pub unsafe fn __ctor_0(&mut self, Lock: WDFWAITLOCK) {
        let this_: *mut Self = self;
        (*this_).m_Lock = Lock;
        {
            WdfWaitLockAcquire((*this_).m_Lock, core::ptr::null_mut());
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        WdfWaitLockRelease((*this_).m_Lock);
    }
}

impl HubTimer {
    pub unsafe fn Initialize(&mut self, Fired: Option<unsafe extern "system" fn(PVOID)>, Context: PVOID) {
        let this_: *mut Self = self;
        (*this_).m_Fired = Fired;
        (*this_).m_Context = Context;
        KeInitializeTimer(core::ptr::addr_of_mut!((*this_).m_Timer));
        KeInitializeDpc(core::ptr::addr_of_mut!((*this_).m_Dpc), Some(HubTimer::DpcRoutine), this_ as PVOID);
    }
    pub unsafe fn Start(&mut self, Milliseconds: ULONG) {
        let this_: *mut Self = self;
        let mut DueTime: LARGE_INTEGER = core::mem::zeroed();

        (*DueTime.QuadPart_mut()) = -10000 * (Milliseconds as i64);
        KeSetTimer(core::ptr::addr_of_mut!((*this_).m_Timer), DueTime, core::ptr::addr_of_mut!((*this_).m_Dpc));
    }
    pub unsafe fn Cancel(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return KeCancelTimer(core::ptr::addr_of_mut!((*this_).m_Timer));
    }
    pub unsafe extern "system" fn DpcRoutine(Dpc: PKDPC, Context: PVOID, Argument1: PVOID, Argument2: PVOID) {
            let Self_: *mut HubTimer = Context as *mut HubTimer;

            UNREFERENCED_PARAMETER!(Dpc);
            UNREFERENCED_PARAMETER!(Argument1);
            UNREFERENCED_PARAMETER!(Argument2);

            ((*Self_).m_Fired.unwrap_unchecked())((*Self_).m_Context);
        }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
