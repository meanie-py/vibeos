// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B2EE0077E5A: [u16; 3] = [0x0049u16, 0x006E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut renderer_ops: strmbase_renderer_ops = unsafe {
    strmbase_renderer_ops {
        renderer_query_accept: Some(
            null_renderer_query_accept
                as unsafe extern "C" fn(*mut strmbase_renderer, *const AM_MEDIA_TYPE) -> HRESULT,
        ),
        renderer_render: Some(
            null_renderer_render
                as unsafe extern "C" fn(*mut strmbase_renderer, *mut IMediaSample) -> HRESULT,
        ),
        renderer_init_stream: None,
        renderer_start_stream: None,
        renderer_stop_stream: None,
        renderer_connect: None,
        renderer_disconnect: None,
        renderer_destroy: Some(
            null_renderer_destroy as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_query_interface: None,
        renderer_pin_query_interface: None,
    }
};

// #define COBJMACROS: object-like macro with no value, no Rust declaration emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug channel name for this translation unit.
pub static __WINE_DBCH_DEFAULT: [u8; 7] = *b"quartz\0";

#[repr(C)]
pub struct null_renderer {
    pub renderer: strmbase_renderer,
}

unsafe extern "C" fn impl_from_strmbase_renderer(iface: *mut strmbase_renderer) -> *mut null_renderer {
    return CONTAINING_RECORD!(iface, null_renderer, renderer);
}

unsafe extern "C" fn null_renderer_render(
    iface: *mut strmbase_renderer,
    sample: *mut IMediaSample,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn null_renderer_query_accept(
    iface: *mut strmbase_renderer,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn null_renderer_destroy(iface: *mut strmbase_renderer) {
    let filter: *mut null_renderer = impl_from_strmbase_renderer(iface);

    strmbase_renderer_cleanup(core::ptr::addr_of_mut!((*filter).renderer));
    free(filter as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn null_renderer_create(mut outer: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut null_renderer = core::ptr::null_mut::<null_renderer>();

    object = calloc(
        1 as usize,
        core::mem::size_of::<null_renderer>(),
    ) as *mut null_renderer;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_renderer_init(
        &raw mut (*object).renderer,
        outer,
        &raw const CLSID_NullRenderer,
        RUSTCONV_WSTR_1B2EE0077E5A.as_ptr(),
        &raw const renderer_ops,
    );

    WINE_TRACE!("Created null renderer %p.\n", object);

    *out = &raw mut (*object).renderer.filter.IUnknown_inner;
    return S_OK;
}
