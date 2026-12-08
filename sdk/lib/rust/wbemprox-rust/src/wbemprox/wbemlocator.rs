use crate::wbemprox::services::WbemServices_create;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_5B9B535105CE: [u16; 5] = [0x0072u16, 0x006F, 0x006F, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_B3EC63A2C2D1: [u16; 10] = [0x006Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0068, 0x006F, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: flag-only macro, no Rust equivalent needed.

// WINE_DEFAULT_DEBUG_CHANNEL(wbemprox): per-file debug channel name.

#[repr(C)]
pub struct wbem_locator {
    pub IWbemLocator_iface: IWbemLocator,
    pub refs: LONG,
}
pub type Pwbem_locator = *mut wbem_locator;

unsafe extern "C" fn impl_from_IWbemLocator(iface: *mut IWbemLocator) -> *mut wbem_locator {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(wbem_locator, IWbemLocator_iface)) as *mut wbem_locator;
}

unsafe extern "system" fn wbem_locator_AddRef(iface: *mut IWbemLocator) -> ULONG {
    let wl: *mut wbem_locator = impl_from_IWbemLocator(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*wl).refs)) as ULONG;
}
unsafe extern "system" fn wbem_locator_Release(mut iface: *mut IWbemLocator) -> ULONG {
    let mut wl: *mut wbem_locator = impl_from_IWbemLocator(iface);
    let mut refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*wl).refs));
    if refs == 0 {
        free(wl as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn wbem_locator_QueryInterface(
    iface: *mut IWbemLocator,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut wbem_locator = impl_from_IWbemLocator(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWbemLocator)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IWbemLocator_AddRef(iface);
    return S_OK;
}

unsafe extern "C" fn is_local_machine(server: *const WCHAR) -> BOOL {
    let mut buffer: [WCHAR; (MAX_COMPUTERNAME_LENGTH + 1) as _] = [0; (MAX_COMPUTERNAME_LENGTH + 1) as _];
    let mut len: DWORD = ARRAY_SIZE!(buffer) as DWORD;

    if server.is_null()
        || wcscmp(server, RUSTCONV_WSTR_C245AFF91259.as_ptr()) == 0
        || wcsicmp(server, RUSTCONV_WSTR_B3EC63A2C2D1.as_ptr()) == 0
    {
        return (TRUE) as BOOL;
    }
    if GetComputerNameW(buffer.as_mut_ptr(), core::ptr::addr_of_mut!(len)) != 0
        && wcsicmp(server, buffer.as_ptr()) == 0
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn parse_resource(resource: *const WCHAR, server: *mut *mut WCHAR, namespace: *mut *mut WCHAR) -> HRESULT {
    let mut hr: HRESULT = (WBEM_E_INVALID_NAMESPACE) as i32;
    let mut p: *const WCHAR;
    let mut q: *const WCHAR;
    let mut len: core::ffi::c_uint;
    *server = core::ptr::null_mut();
    *namespace = core::ptr::null_mut();
    q = resource;
    p = q;
    'done: {
        if *p == '\\' as WCHAR || *p == '/' as WCHAR {
            p = p.add(1);
            if *p == '\\' as WCHAR || *p == '/' as WCHAR {
                p = p.add(1);
            }
            if *p == 0 {
                return (WBEM_E_INVALID_NAMESPACE) as HRESULT;
            }
            if *p == '\\' as WCHAR || *p == '/' as WCHAR {
                return (WBEM_E_INVALID_PARAMETER) as HRESULT;
            }
            q = p.offset(1 as isize);
            while *q != 0 && *q != '\\' as WCHAR && *q != '/' as WCHAR {
                q = q.add(1);
            }
            if *q == 0 {
                return (WBEM_E_INVALID_NAMESPACE) as HRESULT;
            }
            len = q.offset_from(p) as core::ffi::c_uint;
            *server = malloc(
                ((len.wrapping_add(1 as core::ffi::c_uint)) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
            if (*server).is_null() {
                hr = E_OUTOFMEMORY;
                break 'done;
            }
            memcpy(
                *server as *mut core::ffi::c_void,
                p as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *(*server).add(len as usize) = 0;
            q = q.add(1);
        }
        if *q == 0 {
            break 'done;
        }
        p = q;
        while *q != 0 && *q != '\\' as WCHAR && *q != '/' as WCHAR {
            q = q.add(1);
        }
        len = q.offset_from(p) as core::ffi::c_uint;
        if (len as usize)
            >= (ARRAY_SIZE!(RUSTCONV_WSTR_5B9B535105CE) as usize).wrapping_sub(1 as usize)
            && wcsnicmp(RUSTCONV_WSTR_5B9B535105CE.as_ptr(), p, len as usize) != 0
        {
            break 'done;
        }
        if *q == 0 {
            hr = S_OK;
            break 'done;
        }
        q = q.add(1);
        len = lstrlenW(q) as core::ffi::c_uint;
        *namespace = malloc(
            ((len.wrapping_add(1 as core::ffi::c_uint)) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if (*namespace).is_null() {
            hr = E_OUTOFMEMORY;
        } else {
            memcpy(
                *namespace as *mut core::ffi::c_void,
                q as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *(*namespace).add(len as usize) = 0;
            hr = S_OK;
        }
    }
    if hr != S_OK {
        free(*server as *mut core::ffi::c_void);
        free(*namespace as *mut core::ffi::c_void);
    }
    return hr;
}

unsafe extern "system" fn wbem_locator_ConnectServer(
    iface: *mut IWbemLocator,
    NetworkResource: BSTR,
    User: BSTR,
    Password: BSTR,
    Locale: BSTR,
    SecurityFlags: LONG,
    Authority: BSTR,
    context: *mut IWbemContext,
    ppNamespace: *mut *mut IWbemServices,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut server: *mut WCHAR = core::ptr::null_mut();
    let mut namespace: *mut WCHAR = core::ptr::null_mut();

    TRACE!(
        "%p, %s, %s, %s, %s, %#lx, %s, %p, %p)\n",
        iface,
        debugstr_w(NetworkResource as *const WCHAR),
        debugstr_w(User as *const WCHAR),
        debugstr_w(Password as *const WCHAR),
        debugstr_w(Locale as *const WCHAR),
        SecurityFlags,
        debugstr_w(Authority as *const WCHAR),
        context,
        ppNamespace
    );

    hr = parse_resource(
        NetworkResource as *const WCHAR,
        core::ptr::addr_of_mut!(server),
        core::ptr::addr_of_mut!(namespace),
    );
    if hr != S_OK {
        return hr;
    }

    if is_local_machine(server as *const WCHAR) == 0 {
        FIXME!("remote computer not supported\n");
        free(server as *mut core::ffi::c_void);
        free(namespace as *mut core::ffi::c_void);
        return (WBEM_E_TRANSPORT_FAILURE) as HRESULT;
    }
    if !User.is_null() || !Password.is_null() || !Authority.is_null() {
        FIXME!("authentication not supported\n");
    }
    if !Locale.is_null() {
        FIXME!("specific locale not supported\n");
    }
    if SecurityFlags != 0 {
        FIXME!("unsupported flags\n");
    }

    hr = WbemServices_create(namespace, context, ppNamespace as *mut LPVOID);
    free(namespace as *mut core::ffi::c_void);
    free(server as *mut core::ffi::c_void);
    if hr >= 0 {
        return (WBEM_NO_ERROR) as HRESULT;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn WbemLocator_create(ppObj: *mut LPVOID, riid: *const IID) -> HRESULT {
    let mut wl: *mut wbem_locator = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWbemLocator)) == false
        && IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) == false
    {
        return E_NOINTERFACE;
    }

    wl = malloc(core::mem::size_of::<wbem_locator>() as usize) as *mut wbem_locator;
    if wl.is_null() {
        return E_OUTOFMEMORY;
    }

    (*wl).IWbemLocator_iface.lpVtbl = core::ptr::addr_of!(wbem_locator_vtbl);
    (*wl).refs = 1;

    *ppObj = core::ptr::addr_of_mut!((*wl).IWbemLocator_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from wbemlocator.c by vtbl_gen.py
/// wbemlocator.c:197 `static const IWbemLocatorVtbl wbem_locator_vtbl`  (slot order: rust:types_amd64.rs)
pub static wbem_locator_vtbl: IWbemLocatorVtbl = IWbemLocatorVtbl {
    QueryInterface: Some(wbem_locator_QueryInterface),
    AddRef: Some(wbem_locator_AddRef),
    Release: Some(wbem_locator_Release),
    ConnectServer: Some(wbem_locator_ConnectServer),
};
