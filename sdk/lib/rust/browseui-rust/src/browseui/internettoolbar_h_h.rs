use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]
#[allow(non_upper_case_globals)]



impl CMenuCallback {
    pub unsafe fn SetSite(&mut self, pNewSite: *mut IUnknown,
    ) {
        let this_: *mut Self = self;
        (*this_).pSite = pNewSite;
    }
}
