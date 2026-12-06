use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct destroy_callback {
    pub entry: list,
    pub cb: D3DRMOBJECTCALLBACK,
    pub ctx: *mut core::ffi::c_void,
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    inst: HINSTANCE,
    reason: DWORD,
    reserved: *mut core::ffi::c_void,
) -> BOOL {
    // `case DLL_WINE_PREATTACH:` is #ifndef __REACTOS__ in the C: not compiled here.
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(inst as HMODULE);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_init(object: *mut d3drm_object, classname: *const ::core::ffi::c_char) {
    (*object).ref_ = 1;
    (*object).appdata = 0;
    list_init(core::ptr::addr_of_mut!((*object).destroy_callbacks));
    (*object).classname = classname;
    (*object).name = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_add_destroy_callback(mut object: *mut d3drm_object, mut cb: D3DRMOBJECTCALLBACK, mut ctx: *mut ::core::ffi::c_void) -> HRESULT {
    let mut callback: *mut destroy_callback = core::ptr::null_mut::<destroy_callback>();

    if cb.is_none() {
        return D3DRMERR_BADVALUE;
    }

    callback = malloc(core::mem::size_of::<destroy_callback>()) as *mut destroy_callback;
    if callback.is_null() {
        return E_OUTOFMEMORY;
    }

    (*callback).cb = cb;
    (*callback).ctx = ctx;

    list_add_head(
        core::ptr::addr_of_mut!((*object).destroy_callbacks),
        core::ptr::addr_of_mut!((*callback).entry),
    );
    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_delete_destroy_callback(mut object: *mut d3drm_object, mut cb: D3DRMOBJECTCALLBACK, mut ctx: *mut ::core::ffi::c_void) -> HRESULT {
    let mut callback: *mut destroy_callback = ::core::ptr::null_mut::<destroy_callback>();
    if cb.is_none() {
        return D3DRMERR_BADVALUE;
    }
    callback = ((*object).destroy_callbacks.next as *mut u8)
        .offset(-(core::mem::offset_of!(destroy_callback, entry) as isize))
        as *mut destroy_callback;
    while core::ptr::addr_of_mut!((*callback).entry) != core::ptr::addr_of_mut!((*object).destroy_callbacks) {
        if (*callback).cb == cb && (*callback).ctx == ctx {
            list_remove(core::ptr::addr_of_mut!((*callback).entry));
            free(callback as *mut ::core::ffi::c_void);
            break;
        } else {
            callback = ((*callback).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(destroy_callback, entry) as isize))
                as *mut destroy_callback;
        }
    }
    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_get_class_name(object: *mut d3drm_object, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut req_size: DWORD;

    if size.is_null() {
        return E_INVALIDARG;
    }

    req_size = (strlen((*object).classname).wrapping_add(1 as size_t)) as DWORD;
    if !name.is_null() && *size < req_size {
        return E_INVALIDARG;
    }

    *size = req_size;

    if !name.is_null() {
        memcpy(
            name as *mut core::ffi::c_void,
            (*object).classname as *const core::ffi::c_void,
            req_size as size_t,
        );
    }

    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_get_name(object: *mut d3drm_object, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut req_size: DWORD;

    if size.is_null() {
        return E_INVALIDARG;
    }

    req_size = if !(*object).name.is_null() {
        (strlen((*object).name as *const ::core::ffi::c_char) + 1 as size_t) as DWORD
    } else {
        0
    };
    if !name.is_null() && *size < req_size {
        return E_INVALIDARG;
    }

    if !name.is_null() {
        if !(*object).name.is_null() {
            memcpy(
                name as *mut ::core::ffi::c_void,
                (*object).name as *const ::core::ffi::c_void,
                req_size as size_t,
            );
        } else if *size != 0 {
            *name = 0;
        }
    }

    *size = req_size;

    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_set_name(object: *mut d3drm_object, name: *const ::core::ffi::c_char) -> HRESULT {
    let mut req_size: DWORD = 0;
    free((*object).name as *mut core::ffi::c_void);
    (*object).name = core::ptr::null_mut();

    if !name.is_null() {
        req_size = strlen(name).wrapping_add(1 as usize) as DWORD;
        (*object).name = malloc(req_size as usize) as *mut core::ffi::c_char;
        if (*object).name.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*object).name as *mut core::ffi::c_void,
            name as *const core::ffi::c_void,
            req_size as usize,
        );
    }

    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_object_cleanup(iface: *mut IDirect3DRMObject, object: *mut d3drm_object) {
    let mut callback: *mut destroy_callback = core::ptr::null_mut();
    let mut callback2: *mut destroy_callback = core::ptr::null_mut();
    callback = ((*object).destroy_callbacks.next as *mut u8)
        .wrapping_sub(core::mem::offset_of!(destroy_callback, entry)) as *mut destroy_callback;
    callback2 = ((*callback).entry.next as *mut u8)
        .wrapping_sub(core::mem::offset_of!(destroy_callback, entry)) as *mut destroy_callback;
    while &raw mut (*callback).entry != &raw mut (*object).destroy_callbacks {
        (*callback).cb.unwrap_unchecked()(iface, (*callback).ctx);
        list_remove(&raw mut (*callback).entry);
        free(callback as *mut core::ffi::c_void);
        callback = callback2;
        callback2 = ((*callback).entry.next as *mut u8)
            .wrapping_sub(core::mem::offset_of!(destroy_callback, entry)) as *mut destroy_callback;
    }
    free((*object).name as *mut core::ffi::c_void);
    (*object).name = core::ptr::null_mut();
}
