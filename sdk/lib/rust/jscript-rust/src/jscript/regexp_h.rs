use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----




pub type PRECapture = *mut RECapture;

pub type Pmatch_state_t = *mut match_state_t;

pub type Pregexp_t = *mut regexp_t;

pub unsafe extern "C" fn alloc_match_state(regexp: *mut regexp_t, pool: *mut heap_pool_t, pos: *const WCHAR) -> *mut match_state_t {
    let size: usize = core::mem::offset_of!(match_state_t, parens) + (*regexp).parenCount * core::mem::size_of::<RECapture>();
    let mut ret: *mut match_state_t;

    ret = if !pool.is_null() { heap_pool_alloc(pool, size as DWORD) as *mut match_state_t } else { malloc(size) as *mut match_state_t };
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).cp = pos;
    return ret;
}
