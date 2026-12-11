use crate::dpnet::address::DPNET_CreateDirectPlay8Address;
use crate::dpnet::client::DPNET_CreateDirectPlay8Client;
use crate::dpnet::client::DPNET_CreateDirectPlay8LobbyClient;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut winsock_loaded: BOOL = (FALSE as i32);

static mut DPNET_CFS: [IClassFactoryImpl; 8] = unsafe {
    [
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8Client,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8Client
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8Server,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8Server
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8Peer,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8Peer
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8Address,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8Address
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8LobbiedApplication,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8LobbiedApp
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8LobbyClient,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8LobbyClient
                    as unsafe extern "C" fn(
                        *mut IClassFactory,
                        *mut IUnknown,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: &raw const DICF_Vtbl,
            },
            ref_: 1 as LONG,
            rclsid: &raw const CLSID_DirectPlay8ThreadPool,
            pfnCreateInstanceFactory: Some(
                DPNET_CreateDirectPlay8ThreadPool
                    as unsafe extern "C" fn(
                        LPCLASSFACTORY,
                        LPUNKNOWN,
                        *const IID,
                        *mut LPVOID,
                    ) -> HRESULT,
            ),
        },
        IClassFactoryImpl {
            IClassFactory_iface: IClassFactory {
                lpVtbl: ::core::ptr::null::<IClassFactoryVtbl>(),
            },
            ref_: 0 as LONG,
            rclsid: ::core::ptr::null::<CLSID>(),
            pfnCreateInstanceFactory: None,
        },
    ]
};

// WINE_DEFAULT_DEBUG_CHANNEL(dpnet): debug channel is provided by the crate's ERR!/WARN!/DPRINT1! macros.

#[repr(C)]
pub struct IClassFactoryImpl {
    /* IUnknown fields */
    pub IClassFactory_iface: IClassFactory,
    pub ref_: i32,
    pub rclsid: REFCLSID,
    // Option: DPNET_CFS ends in a `{ { NULL }, 0, NULL, NULL }` sentinel. "C", not "system":
    // the C declares it (and the DPNET_Create* it holds) without WINAPI -- cdecl on i386.
    pub pfnCreateInstanceFactory: Option<unsafe extern "C" fn(
        iface: LPCLASSFACTORY,
        punkOuter: LPUNKNOWN,
        riid: REFIID,
        ppobj: *mut LPVOID,
    ) -> HRESULT>,
}

// static const IClassFactoryVtbl DICF_Vtbl: skipped (generated by vtbl_gen.py)
// winsock_loaded and DPNET_CFS: defined by c2rust file-scope data, not emitted here.

unsafe extern "system" fn winsock_startup(once: *mut INIT_ONCE, param: *mut c_void, context: *mut *mut c_void) -> BOOL {
    let mut wsa_data: WSADATA = core::mem::zeroed();
    let mut res: DWORD;

    res = WSAStartup(MAKEWORD!(1, 1), core::ptr::addr_of_mut!(wsa_data)) as DWORD;
    if res == ERROR_SUCCESS {
        winsock_loaded = (TRUE as i32);
    } else {
        ERR!("WSAStartup failed: %lu\n", res);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn init_winsock() {
    static mut init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;
    InitOnceExecuteOnce(
        core::ptr::addr_of_mut!(init_once),
        Some(
            winsock_startup,
        ),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hInstDLL as HMODULE);
    } else if fdwReason == DLL_PROCESS_DETACH {
        if !lpvReserved.is_null() {
        } else if winsock_loaded != 0 {
            WSACleanup();
        }
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlay8Create(
    lpGUID: *const GUID,
    ppvInt: *mut LPVOID,
    punkOuter: LPUNKNOWN,
) -> HRESULT {
    // TRACE("(%s, %p, %p): stub\n", debugstr_guid(lpGUID), ppvInt, punkOuter);
    S_OK
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)) as *mut IClassFactoryImpl;
}

unsafe extern "system" fn DICF_QueryInterface(
    mut iface: LPCLASSFACTORY,
    riid: REFIID,
    mut ppobj: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    WINE_FIXME!("(%p)->(%s,%p),stub!\n", This, debugstr_guid(riid as *const GUID), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn DICF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn DICF_Release(iface: LPCLASSFACTORY) -> ULONG {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    /* static class, won't be  freed */
    return InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
}

unsafe extern "system" fn DICF_CreateInstance(
    mut iface: LPCLASSFACTORY,
    mut pOuter: LPUNKNOWN,
    riid: REFIID,
    mut ppobj: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    WINE_TRACE!("(%p)->(%p,%s,%p)\n", This, pOuter, debugstr_guid(riid as *const _GUID), ppobj);
    return (*This)
        .pfnCreateInstanceFactory
        .unwrap_unchecked()(iface, pOuter, riid, ppobj);
}

unsafe extern "system" fn DICF_LockServer(iface: LPCLASSFACTORY, dolock: BOOL) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    WINE_FIXME!("(%p)->(%d),stub!\n", This, dolock);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut i: i32 = 0;

    while !DPNET_CFS[i as usize].rclsid.is_null() {
        if IsEqualGUID!(rclsid, DPNET_CFS[i as usize].rclsid) != false {
            DICF_AddRef(core::ptr::addr_of_mut!(DPNET_CFS[i as usize].IClassFactory_iface));
            *ppv = core::ptr::addr_of_mut!(DPNET_CFS[i as usize]) as LPVOID;
            return S_OK;
        }
        i += 1;
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from dpnet_main.c by vtbl_gen.py
/// dpnet_main.c:142 `static const IClassFactoryVtbl DICF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DICF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(DICF_QueryInterface),
    AddRef: Some(DICF_AddRef),
    Release: Some(DICF_Release),
    CreateInstance: Some(DICF_CreateInstance),
    LockServer: Some(DICF_LockServer),
};
