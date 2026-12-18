// crate-owned file-scope items of avifil32/factory (kept out of the generated unit)
use crate::prelude::*;
use core::ffi::c_void;

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub clsid: CLSID,
}

pub type PIClassFactoryImpl = *mut IClassFactoryImpl;
