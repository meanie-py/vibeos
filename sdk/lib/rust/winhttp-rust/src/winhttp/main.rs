// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winhttp::net::netconn_unload;
use crate::winhttp::request::{release_typelib, WinHttpRequest_create};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut winhttp_instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut request_cf: winhttp_cf = unsafe {
    winhttp_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const winhttp_cf_vtbl,
        },
        pfnCreateInstance: Some(WinHttpRequest_create),
    }
};

pub type fnCreateInstance = Option<unsafe extern "C" fn(obj: *mut PVOID) -> HRESULT>;

#[repr(C)]
pub struct winhttp_cf {
    pub IClassFactory_iface: IClassFactory,
    pub pfnCreateInstance: fnCreateInstance,
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpv: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        winhttp_instance = hInstDLL;
        DisableThreadLibraryCalls(hInstDLL as HMODULE);
    } else if fdwReason == DLL_PROCESS_DETACH {
        if lpv.is_null() {
            netconn_unload();
            release_typelib();
        }
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut winhttp_cf {
    CONTAINING_RECORD!(iface, winhttp_cf, IClassFactory_iface)
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn requestcf_QueryInterface(
    iface: *mut IClassFactory,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) != false || IsEqualGUID!(riid, &IID_IClassFactory) != false {
        IClassFactory_AddRef(iface);
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    FIXME!(b"interface %s not implemented\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    E_NOINTERFACE
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn requestcf_QueryInterface(
    iface: *mut IClassFactory,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) != false || IsEqualGUID!(riid, &IID_IClassFactory) != false {
        IClassFactory_AddRef(iface);
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    FIXME!(b"interface %s not implemented\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    E_NOINTERFACE
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn requestcf_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn requestcf_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn requestcf_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn requestcf_Release(iface: *mut IClassFactory) -> ULONG {
    1
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn requestcf_CreateInstance(
    iface: *mut IClassFactory,
    outer: LPUNKNOWN,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let cf: *mut winhttp_cf = impl_from_IClassFactory(iface);
    let mut unknown: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = ((*cf).pfnCreateInstance.unwrap_unchecked())(
        &mut unknown as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IUnknown_QueryInterface(unknown, riid, obj);
    IUnknown_Release(unknown);
    return hr;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn requestcf_CreateInstance(
    iface: *mut IClassFactory,
    outer: LPUNKNOWN,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let cf: *mut winhttp_cf = impl_from_IClassFactory(iface);
    let mut unknown: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = ((*cf).pfnCreateInstance.unwrap_unchecked())(
        &mut unknown as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IUnknown_QueryInterface(unknown, riid, obj);
    IUnknown_Release(unknown);
    return hr;
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn requestcf_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    FIXME!(b"%p, %d\n\0".as_ptr() as PCHAR, iface as *const c_void, dolock as c_int);
    S_OK
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn requestcf_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    FIXME!(b"%p, %d\n\0".as_ptr() as PCHAR, iface as *const c_void, dolock as c_int);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut cf: *mut IClassFactory = core::ptr::null_mut();

    if IsEqualGUID!(rclsid, &CLSID_WinHttpRequest) != false {
        cf = core::ptr::addr_of_mut!(request_cf.IClassFactory_iface);
    }
    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    IClassFactory_QueryInterface(cf, riid, ppv)
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return __wine_register_resources(winhttp_instance);
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return __wine_unregister_resources(winhttp_instance);
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:132 `static const IClassFactoryVtbl winhttp_cf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static winhttp_cf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(requestcf_QueryInterface),
    AddRef: Some(requestcf_AddRef),
    Release: Some(requestcf_Release),
    CreateInstance: Some(requestcf_CreateInstance),
    LockServer: Some(requestcf_LockServer),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2007 Jacek Caban for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #define COBJMACROS
// #include "config.h"
// #include "ws2tcpip.h"
// #include <stdarg.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "objbase.h"
// #include "rpcproxy.h"
// #include "httprequest.h"
// #include "winhttp.h"
//
// #include "wine/debug.h"
// #include "winhttp_private.h"
//
// HINSTANCE winhttp_instance;
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// /******************************************************************
//  *              DllMain (winhttp.@)
//  */
// BOOL WINAPI DllMain(HINSTANCE hInstDLL, DWORD fdwReason, LPVOID lpv)
// {
//     switch(fdwReason)
//     {
//     case DLL_PROCESS_ATTACH:
//         winhttp_instance = hInstDLL;
//         DisableThreadLibraryCalls(hInstDLL);
//         break;
//     case DLL_PROCESS_DETACH:
//         if (lpv) break;
//         netconn_unload();
//         release_typelib();
//         break;
//     }
//     return TRUE;
// }
//
// typedef HRESULT (*fnCreateInstance)( void **obj );
//
// struct winhttp_cf
// {
//     IClassFactory IClassFactory_iface;
//     fnCreateInstance pfnCreateInstance;
// };
//
// static inline struct winhttp_cf *impl_from_IClassFactory( IClassFactory *iface )
// {
//     return CONTAINING_RECORD( iface, struct winhttp_cf, IClassFactory_iface );
// }
//
// static HRESULT WINAPI requestcf_QueryInterface(
//     IClassFactory *iface,
//     REFIID riid,
//     void **obj )
// {
//     if (IsEqualGUID( riid, &IID_IUnknown ) ||
//         IsEqualGUID( riid, &IID_IClassFactory ))
//     {
//         IClassFactory_AddRef( iface );
//         *obj = iface;
//         return S_OK;
//     }
//     FIXME("interface %s not implemented\n", debugstr_guid(riid));
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI requestcf_AddRef(
//     IClassFactory *iface )
// {
//     return 2;
// }
//
// static ULONG WINAPI requestcf_Release(
//     IClassFactory *iface )
// {
//     return 1;
// }
//
// static HRESULT WINAPI requestcf_CreateInstance(
//     IClassFactory *iface,
//     LPUNKNOWN outer,
//     REFIID riid,
//     void **obj )
// {
//     struct winhttp_cf *cf = impl_from_IClassFactory( iface );
//     IUnknown *unknown;
//     HRESULT hr;
//
//     TRACE("%p, %s, %p\n", outer, debugstr_guid(riid), obj);
//
//     *obj = NULL;
//     if (outer)
//         return CLASS_E_NOAGGREGATION;
//
//     hr = cf->pfnCreateInstance( (void **)&unknown );
//     if (FAILED(hr))
//         return hr;
//
//     hr = IUnknown_QueryInterface( unknown, riid, obj );
//     IUnknown_Release( unknown );
//     return hr;
// }
//
// static HRESULT WINAPI requestcf_LockServer(
//     IClassFactory *iface,
//     BOOL dolock )
// {
//     FIXME("%p, %d\n", iface, dolock);
//     return S_OK;
// }
//
// static const struct IClassFactoryVtbl winhttp_cf_vtbl =
// {
//     requestcf_QueryInterface,
//     requestcf_AddRef,
//     requestcf_Release,
//     requestcf_CreateInstance,
//     requestcf_LockServer
// };
//
// static struct winhttp_cf request_cf = { { &winhttp_cf_vtbl }, WinHttpRequest_create };
//
// /******************************************************************
//  *		DllGetClassObject (winhttp.@)
//  */
// HRESULT WINAPI DllGetClassObject(REFCLSID rclsid, REFIID riid, LPVOID *ppv)
// {
//     IClassFactory *cf = NULL;
//
//     TRACE("%s, %s, %p\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
//
//     if (IsEqualGUID( rclsid, &CLSID_WinHttpRequest ))
//     {
//        cf = &request_cf.IClassFactory_iface;
//     }
//     if (!cf) return CLASS_E_CLASSNOTAVAILABLE;
//     return IClassFactory_QueryInterface( cf, riid, ppv );
// }
//
// /******************************************************************
//  *              DllCanUnloadNow (winhttp.@)
//  */
// HRESULT WINAPI DllCanUnloadNow(void)
// {
//     return S_FALSE;
// }
//
// /***********************************************************************
//  *          DllRegisterServer (winhttp.@)
//  */
// HRESULT WINAPI DllRegisterServer(void)
// {
//     return __wine_register_resources( winhttp_instance );
// }
//
// /***********************************************************************
//  *          DllUnregisterServer (winhttp.@)
//  */
// HRESULT WINAPI DllUnregisterServer(void)
// {
//     return __wine_unregister_resources( winhttp_instance );
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
