//! shellutils.h `CComCreatorCentralInstance`, which `DECLARE_CENTRAL_INSTANCE_NOT_AGGREGATABLE`
//! gives CDesktopFolder and CDrivesFolder: ONE object per process, made on the first request and
//! handed out (QueryInterface'd) to every later one. SHGetDesktopFolder, CoCreateInstance and
//! the namespace all meet the same object, so callers may compare the pointers.
use crate::island::HRESULT;
use crate::shellcom::{IUnknown, REFIID};
use crate::win32::IID_IUnknown;
use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, Ordering};

const CLASS_E_NOAGGREGATION: HRESULT = 0x8004_0110_u32 as HRESULT;
const E_POINTER: HRESULT = 0x8000_4003_u32 as HRESULT;

pub struct SharedInstance(AtomicPtr<c_void>);

impl SharedInstance {
    pub const fn new() -> Self {
        Self(AtomicPtr::new(core::ptr::null_mut()))
    }

    /// `CComCreatorCentralInstance::CreateInstance`; `create` is `CComCreator<T>::CreateInstance`.
    pub unsafe fn get(
        &self,
        create: unsafe fn(REFIID, *mut *mut c_void) -> HRESULT,
        outer: *mut c_void,
        riid: REFIID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = core::ptr::null_mut();
        if !outer.is_null() {
            return CLASS_E_NOAGGREGATION;
        }
        let mut shared = self.0.load(Ordering::Acquire);
        if shared.is_null() {
            let mut made: *mut c_void = core::ptr::null_mut();
            let hr = create(core::ptr::addr_of!(IID_IUnknown).cast(), &mut made);
            if hr < 0 {
                return hr;
            }
            shared = match self.0.compare_exchange(
                core::ptr::null_mut(),
                made,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => made,
                Err(first) => {
                    (*made.cast::<IUnknown>()).Release(); // another thread got there first
                    first
                }
            };
        }
        (*shared.cast::<IUnknown>()).QueryInterface(riid, ppv)
    }

    /// `CComCreatorCentralInstance::Term`, from shell32's DLL_PROCESS_DETACH.
    pub unsafe fn term(&self) {
        let shared = self.0.swap(core::ptr::null_mut(), Ordering::AcqRel);
        if !shared.is_null() {
            (*shared.cast::<IUnknown>()).Release();
        }
    }
}

pub static DESKTOP_FOLDER: SharedInstance = SharedInstance::new();
pub static DRIVES_FOLDER: SharedInstance = SharedInstance::new();
