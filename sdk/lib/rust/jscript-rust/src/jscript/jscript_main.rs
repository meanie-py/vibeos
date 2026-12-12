// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_JScript: GUID = _GUID {
    Data1: 0xf414c260 as ::core::ffi::c_uint,
    Data2: 0x6ac0 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_JScriptEncode: GUID = _GUID {
    Data1: 0xf414c262 as ::core::ffi::c_uint,
    Data2: 0x6ac0 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut module_ref: LONG = 0 as LONG;

#[no_mangle]
pub static mut jscript_hinstance: HINSTANCE =
    ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut jscript_tls: DWORD = 0;

static mut dispatch_typeinfo: *mut ITypeInfo = ::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo;

static mut JScriptFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const JScriptFactoryVtbl,
    }
};

static mut JScriptEncodeFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const JScriptEncodeFactoryVtbl,
    }
};
unsafe extern "C" fn weak_refs_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let weak_refs_entry: *const weak_refs_entry = RB_ENTRY_VALUE!(entry, weak_refs_entry, entry);
    let a: ULONG_PTR = key as ULONG_PTR;
    let b: ULONG_PTR = (*LIST_ENTRY!((*weak_refs_entry).list.next, weakmap_entry, weak_refs_entry)).key as ULONG_PTR;
    (a > b) as core::ffi::c_int - (a < b) as core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn get_thread_data() -> *mut thread_data {
    let mut thread_data: *mut thread_data = TlsGetValue(jscript_tls) as *mut thread_data;
    if thread_data.is_null() {
        thread_data = calloc((1 as size_t) as _, (core::mem::size_of::<thread_data>() as size_t) as _) as *mut thread_data;
        if thread_data.is_null() {
            return core::ptr::null_mut::<thread_data>();
        }
        (*thread_data).thread_id = GetCurrentThreadId() as LONG;
        list_init(core::ptr::addr_of_mut!((*thread_data).objects));
        rb_init(
            core::ptr::addr_of_mut!((*thread_data).weak_refs),
            Some(weak_refs_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
        );
        TlsSetValue(jscript_tls, thread_data as PVOID);
    }
    (*thread_data).ref_ += 1;
    thread_data
}
#[no_mangle]
pub unsafe extern "C" fn release_thread_data(thread_data: *mut thread_data) {
    (*thread_data).ref_ -= 1;
    if (*thread_data).ref_ != 0 {
        return;
    }
    free(thread_data as *mut core::ffi::c_void);
    TlsSetValue(jscript_tls, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn get_dispatch_typeinfo(out: *mut *mut ITypeInfo) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut typelib: *mut ITypeLib = core::ptr::null_mut::<ITypeLib>();
    let mut hr: HRESULT = 0;
    if dispatch_typeinfo.is_null() {
        hr = LoadRegTypeLib(
            &raw const IID_StdOle,
            STDOLE_MAJORVERNUM as WORD,
            STDOLE_MINORVERNUM as WORD,
            STDOLE_LCID as LCID,
            &raw mut typelib,
        );
        if hr < 0 as HRESULT {
            return hr;
        }
        hr = ITypeLib_GetTypeInfoOfGuid(typelib, &raw const IID_IDispatch, &raw mut typeinfo);
        ITypeLib_Release(typelib);
        if hr < 0 as HRESULT {
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            &raw mut dispatch_typeinfo as *mut *mut ::core::ffi::c_void
                as *mut *mut ::core::ffi::c_void,
            typeinfo as *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(typeinfo);
        }
    }
    *out = dispatch_typeinfo;
    return S_OK as HRESULT;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IClassFactory, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WINE_FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
    E_NOINTERFACE
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IClassFactory, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WINE_FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
    E_NOINTERFACE
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn ClassFactory_LockServer(iface: *mut IClassFactory, fLock: BOOL) -> HRESULT {
    let _ = iface;
    if fLock != 0 {
        lock_module();
    } else {
        unlock_module();
    }
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn ClassFactory_LockServer(iface: *mut IClassFactory, fLock: BOOL) -> HRESULT {
    let _ = iface;
    if fLock != 0 {
        lock_module();
    } else {
        unlock_module();
    }
    return S_OK;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JScriptFactory_CreateInstance(iface: *mut IClassFactory, outer: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if !outer.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return create_jscript_object((FALSE) as BOOL, riid, ppv);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JScriptFactory_CreateInstance(iface: *mut IClassFactory, outer: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if !outer.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return create_jscript_object((FALSE) as BOOL, riid, ppv);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JScriptEncodeFactory_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if !outer.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return create_jscript_object((TRUE) as BOOL, riid, ppv);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JScriptEncodeFactory_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if !outer.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return create_jscript_object((TRUE) as BOOL, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpv: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            jscript_hinstance = hInstDLL;
            jscript_tls = TlsAlloc();
            if jscript_tls == TLS_OUT_OF_INDEXES || init_strings() == 0 {
                return (FALSE) as BOOL;
            }
        }
        DLL_PROCESS_DETACH => {
            if !lpv.is_null() {
                return (TRUE) as BOOL;
            }
            if !dispatch_typeinfo.is_null() {
                ITypeInfo_Release(dispatch_typeinfo);
            }
            if jscript_tls != TLS_OUT_OF_INDEXES {
                TlsFree(jscript_tls);
            }
            free_strings();
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(&CLSID_JScript, rclsid) != false {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(JScriptFactory) as *mut IClassFactory, riid, ppv);
    }

    if IsEqualGUID!(&CLSID_JScriptEncode, rclsid) != false {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(JScriptEncodeFactory) as *mut IClassFactory, riid, ppv);
    }

    WINE_FIXME!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if module_ref != 0 { S_FALSE } else { S_OK }
}

// COM vtable tables — generated from jscript_main.c by vtbl_gen.py
/// jscript_main.c:159 `static const IClassFactoryVtbl JScriptFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static JScriptFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(JScriptFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// jscript_main.c:182 `static const IClassFactoryVtbl JScriptEncodeFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static JScriptEncodeFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(JScriptEncodeFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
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
// #include "initguid.h"
//
// #include "jscript.h"
//
// #include "winreg.h"
// #include "advpub.h"
// #include "activaut.h"
// #include "objsafe.h"
// #include "mshtmhst.h"
// #include "rpcproxy.h"
// #include "jscript_classes.h"
// #include "jsdisp.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// LONG module_ref = 0;
//
// DEFINE_GUID(GUID_NULL,0,0,0,0,0,0,0,0,0,0,0);
//
// HINSTANCE jscript_hinstance;
// static DWORD jscript_tls;
// static ITypeInfo *dispatch_typeinfo;
//
// static int weak_refs_compare(const void *key, const struct rb_entry *entry)
// {
//     const struct weak_refs_entry *weak_refs_entry = RB_ENTRY_VALUE(entry, const struct weak_refs_entry, entry);
//     ULONG_PTR a = (ULONG_PTR)key, b = (ULONG_PTR)LIST_ENTRY!(weak_refs_entry->list.next, struct weakmap_entry, weak_refs_entry)->key;
//     return (a > b) - (a < b);
// }
//
// struct thread_data *get_thread_data(void)
// {
//     struct thread_data *thread_data = TlsGetValue(jscript_tls);
//
//     if(!thread_data) {
//         thread_data = calloc(1, sizeof(struct thread_data));
//         if(!thread_data)
//             return NULL;
//         thread_data->thread_id = GetCurrentThreadId();
//         list_init(&thread_data->objects);
//         rb_init(&thread_data->weak_refs, weak_refs_compare);
//         TlsSetValue(jscript_tls, thread_data);
//     }
//
//     thread_data->ref++;
//     return thread_data;
// }
//
// void release_thread_data(struct thread_data *thread_data)
// {
//     if(--thread_data->ref)
//         return;
//
//     free(thread_data);
//     TlsSetValue(jscript_tls, NULL);
// }
//
// HRESULT get_dispatch_typeinfo(ITypeInfo **out)
// {
//     ITypeInfo *typeinfo;
//     ITypeLib *typelib;
//     HRESULT hr;
//
//     if (!dispatch_typeinfo)
//     {
//         hr = LoadRegTypeLib(&IID_StdOle, STDOLE_MAJORVERNUM, STDOLE_MINORVERNUM, STDOLE_LCID, &typelib);
//         if (FAILED(hr)) return hr;
//
//         hr = ITypeLib_GetTypeInfoOfGuid(typelib, &IID_IDispatch, &typeinfo);
//         ITypeLib_Release(typelib);
//         if (FAILED(hr)) return hr;
//
//         if (InterlockedCompareExchangePointer((void**)&dispatch_typeinfo, typeinfo, NULL))
//             ITypeInfo_Release(typeinfo);
//     }
//
//     *out = dispatch_typeinfo;
//     return S_OK;
// }
//
// static HRESULT WINAPI ClassFactory_QueryInterface(IClassFactory *iface, REFIID riid, void **ppv)
// {
//     *ppv = NULL;
//
//     if(IsEqualGUID(&IID_IUnknown, riid)) {
//         TRACE("(%p)->(IID_IUnknown %p)\n", iface, ppv);
//         *ppv = iface;
//     }else if(IsEqualGUID(&IID_IClassFactory, riid)) {
//         TRACE("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
//         *ppv = iface;
//     }
//
//     if(*ppv) {
//         IUnknown_AddRef((IUnknown*)*ppv);
//         return S_OK;
//     }
//
//     FIXME("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI ClassFactory_AddRef(IClassFactory *iface)
// {
//     TRACE("(%p)\n", iface);
//     return 2;
// }
//
// static ULONG WINAPI ClassFactory_Release(IClassFactory *iface)
// {
//     TRACE("(%p)\n", iface);
//     return 1;
// }
//
// static HRESULT WINAPI ClassFactory_LockServer(IClassFactory *iface, BOOL fLock)
// {
//     TRACE("(%p)->(%x)\n", iface, fLock);
//
//     if(fLock)
//         lock_module();
//     else
//         unlock_module();
//
//     return S_OK;
// }
//
// static HRESULT WINAPI JScriptFactory_CreateInstance(IClassFactory *iface, IUnknown *outer,
//         REFIID riid, void **ppv)
// {
//     TRACE("(%p %s %p)\n", outer, debugstr_guid(riid), ppv);
//
//     if(outer) {
//         *ppv = NULL;
//         return CLASS_E_NOAGGREGATION;
//     }
//
//     return create_jscript_object(FALSE, riid, ppv);
// }
//
// static const IClassFactoryVtbl JScriptFactoryVtbl = {
//     ClassFactory_QueryInterface,
//     ClassFactory_AddRef,
//     ClassFactory_Release,
//     JScriptFactory_CreateInstance,
//     ClassFactory_LockServer
// };
//
// static IClassFactory JScriptFactory = { &JScriptFactoryVtbl };
//
// static HRESULT WINAPI JScriptEncodeFactory_CreateInstance(IClassFactory *iface, IUnknown *outer,
//         REFIID riid, void **ppv)
// {
//     TRACE("(%p %s %p)\n", outer, debugstr_guid(riid), ppv);
//
//     if(outer) {
//         *ppv = NULL;
//         return CLASS_E_NOAGGREGATION;
//     }
//
//     return create_jscript_object(TRUE, riid, ppv);
// }
//
// static const IClassFactoryVtbl JScriptEncodeFactoryVtbl = {
//     ClassFactory_QueryInterface,
//     ClassFactory_AddRef,
//     ClassFactory_Release,
//     JScriptEncodeFactory_CreateInstance,
//     ClassFactory_LockServer
// };
//
// static IClassFactory JScriptEncodeFactory = { &JScriptEncodeFactoryVtbl };
//
// /******************************************************************
//  *              DllMain (jscript.@)
//  */
// BOOL WINAPI DllMain(HINSTANCE hInstDLL, DWORD fdwReason, LPVOID lpv)
// {
//     TRACE("(%p %ld %p)\n", hInstDLL, fdwReason, lpv);
//
//     switch(fdwReason) {
//     case DLL_PROCESS_ATTACH:
//         DisableThreadLibraryCalls(hInstDLL);
//         jscript_hinstance = hInstDLL;
//         jscript_tls = TlsAlloc();
//         if(jscript_tls == TLS_OUT_OF_INDEXES || !init_strings())
//             return FALSE;
//         break;
//     case DLL_PROCESS_DETACH:
//         if (lpv) break;
//         if (dispatch_typeinfo) ITypeInfo_Release(dispatch_typeinfo);
//         if(jscript_tls != TLS_OUT_OF_INDEXES) TlsFree(jscript_tls);
//         free_strings();
//         break;
//     }
//
//     return TRUE;
// }
//
// /***********************************************************************
//  *		DllGetClassObject	(jscript.@)
//  */
// HRESULT WINAPI DllGetClassObject(REFCLSID rclsid, REFIID riid, LPVOID *ppv)
// {
//     if(IsEqualGUID(&CLSID_JScript, rclsid)) {
//         TRACE("(CLSID_JScript %s %p)\n", debugstr_guid(riid), ppv);
//         return IClassFactory_QueryInterface(&JScriptFactory, riid, ppv);
//     }
//
//     if(IsEqualGUID(&CLSID_JScriptEncode, rclsid)) {
//         TRACE("(CLSID_JScriptEncode %s %p)\n", debugstr_guid(riid), ppv);
//         return IClassFactory_QueryInterface(&JScriptEncodeFactory, riid, ppv);
//     }
//
//     FIXME("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
//     return CLASS_E_CLASSNOTAVAILABLE;
// }
//
// /***********************************************************************
//  *          DllCanUnloadNow (jscript.@)
//  */
// HRESULT WINAPI DllCanUnloadNow(void)
// {
//     TRACE("() ref=%ld\n", module_ref);
//
//     return module_ref ? S_FALSE : S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
