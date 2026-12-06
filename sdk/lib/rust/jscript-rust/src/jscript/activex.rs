// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_EB9C5A9FBA04: [u16; 14] = [
    0x0041u16, 0x0063, 0x0074, 0x0069, 0x0076, 0x0065, 0x0058, 0x004F, 0x0062, 0x006A,
    0x0065, 0x0063, 0x0074, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut GUID_CUSTOM_CONFIRMOBJECTSAFETY: GUID = _GUID {
    Data1: 0x10200490 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfa38 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};
unsafe extern "C" fn get_sec_mgr(ctx: *mut script_ctx_t) -> *mut IInternetHostSecurityManager {
    let mut secmgr: *mut IInternetHostSecurityManager = core::ptr::null_mut();
    let mut sp: *mut IServiceProvider = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*ctx).site.is_null() {
        return core::ptr::null_mut();
    }

    if !(*ctx).secmgr.is_null() {
        return (*ctx).secmgr;
    }

    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        &raw const IID_IServiceProvider,
        &raw mut sp as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IServiceProvider_QueryService(
        sp,
        &raw const SID_SInternetHostSecurityManager,
        &raw const IID_IInternetHostSecurityManager,
        &raw mut secmgr as *mut *mut core::ffi::c_void,
    );
    IServiceProvider_Release(sp);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    (*ctx).secmgr = secmgr;
    (*ctx).secmgr
}
unsafe extern "C" fn create_activex_object(ctx: *mut script_ctx_t, progid: *const WCHAR) -> *mut IUnknown {
    let mut secmgr: *mut IInternetHostSecurityManager = core::ptr::null_mut();
    let mut obj_site: *mut IObjectWithSite = core::ptr::null_mut();
    let mut cs: CONFIRMSAFETY = core::mem::zeroed();
    let mut cfex: *mut IClassFactoryEx = core::ptr::null_mut();
    let mut cf: *mut IClassFactory = core::ptr::null_mut();
    let mut policy_size: DWORD = 0;
    let mut bpolicy: *mut BYTE = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut policy: DWORD = 0;
    let mut guid: GUID = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = CLSIDFromProgID(progid, core::ptr::addr_of_mut!(guid));
    if hres < 0 {
        return core::ptr::null_mut();
    }

    if (*ctx).safeopt & (INTERFACE_USES_SECURITY_MANAGER as DWORD) != 0 {
        secmgr = get_sec_mgr(ctx);
        if secmgr.is_null() {
            return core::ptr::null_mut();
        }

        policy = 0 as DWORD;
        hres = IInternetHostSecurityManager_ProcessUrlAction(
            secmgr,
            URLACTION_ACTIVEX_RUN as DWORD,
            core::ptr::addr_of_mut!(policy) as *mut BYTE,
            ::core::mem::size_of::<DWORD>() as DWORD,
            core::ptr::addr_of_mut!(guid) as *mut BYTE,
            ::core::mem::size_of::<GUID>() as DWORD,
            0 as DWORD,
            0 as DWORD,
        );
        if hres < 0 || policy != URLPOLICY_ALLOW as DWORD {
            return core::ptr::null_mut();
        }
    }

    hres = CoGetClassObject(
        core::ptr::addr_of_mut!(guid),
        (CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER) as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IClassFactory),
        core::ptr::addr_of_mut!(cf) as *mut LPVOID,
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IClassFactory_QueryInterface(
        cf,
        core::ptr::addr_of!(IID_IClassFactoryEx),
        core::ptr::addr_of_mut!(cfex) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        WINE_FIXME!("Use IClassFactoryEx\n");
        IClassFactoryEx_Release(cfex);
    }

    hres = IClassFactory_CreateInstance(
        cf,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!(obj) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }

    if !secmgr.is_null() {
        cs.clsid = guid;
        cs.pUnk = obj;
        cs.dwFlags = 0 as DWORD;
        hres = IInternetHostSecurityManager_QueryCustomPolicy(
            secmgr,
            core::ptr::addr_of!(GUID_CUSTOM_CONFIRMOBJECTSAFETY),
            core::ptr::addr_of_mut!(bpolicy),
            core::ptr::addr_of_mut!(policy_size),
            core::ptr::addr_of_mut!(cs) as *mut BYTE,
            ::core::mem::size_of::<CONFIRMSAFETY>() as DWORD,
            0 as DWORD,
        );
        if hres >= 0 {
            policy = if policy_size as usize >= ::core::mem::size_of::<DWORD>() {
                *(bpolicy as *mut DWORD)
            } else {
                URLPOLICY_DISALLOW as DWORD
            };
            CoTaskMemFree(bpolicy as LPVOID);
        }

        if hres < 0 || policy != URLPOLICY_ALLOW as DWORD {
            IUnknown_Release(obj);
            return core::ptr::null_mut();
        }
    }

    hres = IUnknown_QueryInterface(
        obj,
        core::ptr::addr_of!(IID_IObjectWithSite),
        core::ptr::addr_of_mut!(obj_site) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut ax_site: *mut IUnknown;

        ax_site = create_ax_site(ctx);
        if !ax_site.is_null() {
            hres = IObjectWithSite_SetSite(obj_site, ax_site);
            IUnknown_Release(ax_site);
        }
        IObjectWithSite_Release(obj_site);
        if ax_site.is_null() || hres < 0 {
            IUnknown_Release(obj);
            return core::ptr::null_mut();
        }
    }

    obj
}
unsafe extern "C" fn ActiveXObject_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: u32,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut progid_str: *mut jsstr_t = core::ptr::null_mut();
    let mut progid: *const WCHAR = core::ptr::null();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    if flags != (DISPATCH_CONSTRUCT as WORD) {
        WINE_FIXME!("unsupported flags %x\n", flags as ::core::ffi::c_int);
        return E_NOTIMPL;
    }

    if (*ctx).safeopt != (INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_DISPEX | INTERFACE_USES_SECURITY_MANAGER) as DWORD
        && (*ctx).safeopt != INTERFACE_USES_DISPEX as DWORD
    {
        WINE_FIXME!("Unsupported safeopt %lx\n", (*ctx).safeopt as u32);
        return E_NOTIMPL;
    }

    if argc != 1 {
        WINE_FIXME!("unsupported argc %d\n", argc as ::core::ffi::c_int);
        return E_NOTIMPL;
    }

    hres = to_flat_string(
        ctx,
        *argv.offset(0 as isize),
        &mut progid_str,
        &mut progid,
    );
    if hres < 0 {
        return hres;
    }

    obj = create_activex_object(ctx, progid);
    jsstr_release(progid_str);
    if obj.is_null() {
        return JS_E_CANNOT_CREATE_OBJ;
    }

    hres = IUnknown_QueryInterface(
        obj,
        &IID_IDispatch,
        &mut disp as *mut *mut IDispatch as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(obj);
    if hres < 0 {
        WINE_FIXME!("Object does not support IDispatch\n");
        return E_NOTIMPL;
    }

    if !r.is_null() {
        *r = jsval_disp(disp);
    } else {
        IDispatch_Release(disp);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_activex_constr(ctx: *mut script_ctx_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut prototype: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_object(ctx, core::ptr::null_mut(), &mut prototype);
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_function(ctx, Some(ActiveXObject_value), RUSTCONV_WSTR_EB9C5A9FBA04.as_ptr(), core::ptr::null_mut(),
            PROPF_CONSTR | 1, prototype, ret);

    jsdisp_release(prototype);
    hres
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2009 Jacek Caban for CodeWeavers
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
//
// #include "jscript.h"
// #include "objsafe.h"
// #include "mshtmhst.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// /* Defined as extern in urlmon.idl, but not exported by uuid.lib */
// const GUID GUID_CUSTOM_CONFIRMOBJECTSAFETY =
//     {0x10200490,0xfa38,0x11d0,{0xac,0x0e,0x00,0xa0,0xc9,0xf,0xff,0xc0}};
//
// static IInternetHostSecurityManager *get_sec_mgr(script_ctx_t *ctx)
// {
//     IInternetHostSecurityManager *secmgr;
//     IServiceProvider *sp;
//     HRESULT hres;
//
//     if(!ctx->site)
//         return NULL;
//
//     if(ctx->secmgr)
//         return ctx->secmgr;
//
//     hres = IActiveScriptSite_QueryInterface(ctx->site, &IID_IServiceProvider, (void**)&sp);
//     if(FAILED(hres))
//         return NULL;
//
//     hres = IServiceProvider_QueryService(sp, &SID_SInternetHostSecurityManager, &IID_IInternetHostSecurityManager,
//             (void**)&secmgr);
//     IServiceProvider_Release(sp);
//     if(FAILED(hres))
//         return NULL;
//
//     return ctx->secmgr = secmgr;
// }
//
// static IUnknown *create_activex_object(script_ctx_t *ctx, const WCHAR *progid)
// {
//     IInternetHostSecurityManager *secmgr = NULL;
//     IObjectWithSite *obj_site;
//     struct CONFIRMSAFETY cs;
//     IClassFactoryEx *cfex;
//     IClassFactory *cf;
//     DWORD policy_size;
//     BYTE *bpolicy;
//     IUnknown *obj;
//     DWORD policy;
//     GUID guid;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_w(progid));
//
//     hres = CLSIDFromProgID(progid, &guid);
//     if(FAILED(hres))
//         return NULL;
//
//     TRACE("GUID %s\n", debugstr_guid(&guid));
//
//     if(ctx->safeopt & INTERFACE_USES_SECURITY_MANAGER) {
//         secmgr = get_sec_mgr(ctx);
//         if(!secmgr)
//             return NULL;
//
//         policy = 0;
//         hres = IInternetHostSecurityManager_ProcessUrlAction(secmgr, URLACTION_ACTIVEX_RUN,
//                 (BYTE*)&policy, sizeof(policy), (BYTE*)&guid, sizeof(GUID), 0, 0);
//         if(FAILED(hres) || policy != URLPOLICY_ALLOW)
//             return NULL;
//     }
//
//     hres = CoGetClassObject(&guid, CLSCTX_INPROC_SERVER|CLSCTX_LOCAL_SERVER, NULL, &IID_IClassFactory, (void**)&cf);
//     if(FAILED(hres))
//         return NULL;
//
//     hres = IClassFactory_QueryInterface(cf, &IID_IClassFactoryEx, (void**)&cfex);
//     if(SUCCEEDED(hres)) {
//         FIXME("Use IClassFactoryEx\n");
//         IClassFactoryEx_Release(cfex);
//     }
//
//     hres = IClassFactory_CreateInstance(cf, NULL, &IID_IUnknown, (void**)&obj);
//     if(FAILED(hres))
//         return NULL;
//
//     if(secmgr) {
//         cs.clsid = guid;
//         cs.pUnk = obj;
//         cs.dwFlags = 0;
//         hres = IInternetHostSecurityManager_QueryCustomPolicy(secmgr, &GUID_CUSTOM_CONFIRMOBJECTSAFETY,
//                 &bpolicy, &policy_size, (BYTE*)&cs, sizeof(cs), 0);
//         if(SUCCEEDED(hres)) {
//             policy = policy_size >= sizeof(DWORD) ? *(DWORD*)bpolicy : URLPOLICY_DISALLOW;
//             CoTaskMemFree(bpolicy);
//         }
//
//         if(FAILED(hres) || policy != URLPOLICY_ALLOW) {
//             IUnknown_Release(obj);
//             return NULL;
//         }
//     }
//
//     hres = IUnknown_QueryInterface(obj, &IID_IObjectWithSite, (void**)&obj_site);
//     if(SUCCEEDED(hres)) {
//         IUnknown *ax_site;
//
//         ax_site = create_ax_site(ctx);
//         if(ax_site) {
//             hres = IObjectWithSite_SetSite(obj_site, ax_site);
//             IUnknown_Release(ax_site);
//         }
//         IObjectWithSite_Release(obj_site);
//         if(!ax_site || FAILED(hres)) {
//             IUnknown_Release(obj);
//             return NULL;
//         }
//     }
//
//     return obj;
// }
//
// static HRESULT ActiveXObject_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t * progid_str;
//     const WCHAR *progid;
//     IDispatch *disp;
//     IUnknown *obj;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(flags != DISPATCH_CONSTRUCT) {
//         FIXME("unsupported flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     if(ctx->safeopt != (INTERFACESAFE_FOR_UNTRUSTED_DATA|INTERFACE_USES_DISPEX|INTERFACE_USES_SECURITY_MANAGER)
//         && ctx->safeopt != INTERFACE_USES_DISPEX) {
//         FIXME("Unsupported safeopt %lx\n", ctx->safeopt);
//         return E_NOTIMPL;
//     }
//
//     if(argc != 1) {
//         FIXME("unsupported argc %d\n", argc);
//         return E_NOTIMPL;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &progid_str, &progid);
//     if(FAILED(hres))
//         return hres;
//
//     obj = create_activex_object(ctx, progid);
//     jsstr_release(progid_str);
//     if(!obj)
//         return JS_E_CANNOT_CREATE_OBJ;
//
//     hres = IUnknown_QueryInterface(obj, &IID_IDispatch, (void**)&disp);
//     IUnknown_Release(obj);
//     if(FAILED(hres)) {
//         FIXME("Object does not support IDispatch\n");
//         return E_NOTIMPL;
//     }
//
//     if(r) *r = jsval_disp(disp);
//     else  IDispatch_Release(disp);
//     return S_OK;
// }
//
// HRESULT create_activex_constr(script_ctx_t *ctx, jsdisp_t **ret)
// {
//     jsdisp_t *prototype;
//     HRESULT hres;
//
//     hres = create_object(ctx, NULL, &prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_function(ctx, ActiveXObject_value, L"ActiveXObject", NULL,
//             PROPF_CONSTR|1, prototype, ret);
//
//     jsdisp_release(prototype);
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
