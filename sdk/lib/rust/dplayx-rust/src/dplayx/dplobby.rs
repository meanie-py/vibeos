use crate::dplayx::dplayx_messages::CreateLobbyMessageReceptionThread;
use crate::dplayx::dplayx_global::DPLAYX_AnyLobbiesWaitingForConnSettings;
use crate::dplayx::dplayx_global::DPLAYX_CreateLobbyApplication;
use crate::dplayx::dplayx_global::DPLAYX_GetConnectionSettingsA;
use crate::dplayx::dplayx_global::DPLAYX_GetConnectionSettingsW;
use crate::dplayx::dplayx_global::DPLAYX_HresultToString;
use crate::dplayx::dplayx_global::DPLAYX_SetConnectionSettingsA;
use crate::dplayx::dplayx_global::DPLAYX_SetConnectionSettingsW;
use crate::dplayx::dplayx_global::DPLAYX_SetLobbyHandles;
use crate::dplayx::dplayx_global::DPLAYX_SetLobbyMsgThreadId;
use crate::dplayx::dplayx_global::DPLAYX_WaitForConnectionSettings;
use crate::dplayx::dplay::dplay_create;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct DPQ_ENTRY_DPLMSG {
    // dplayx_queue.h DPQ_ENTRY: field names and types as the C declares them.
    pub lpQNext: *mut DPLMSG,
    pub lpQPrev: *mut *mut DPLMSG,
}

#[repr(C)]
pub struct DPQ_HEAD_DPLMSG {
    // dplayx_queue.h DPQ_HEAD: field names and types as the C declares them.
    pub lpQHFirst: *mut DPLMSG,
    pub lpQHLast: *mut *mut DPLMSG,
}

#[repr(C)]
pub struct DPLMSG {
    pub msgs: DPQ_ENTRY_DPLMSG,
}

pub type LPDPLMSG = *mut DPLMSG;

#[repr(C)]
pub struct IDirectPlayLobbyImpl {
    pub IDirectPlayLobby3_iface: IDirectPlayLobby3,
    pub IDirectPlayLobby3A_iface: IDirectPlayLobby3A,
    pub ref_: LONG,
    pub lock: CRITICAL_SECTION,
    pub cbkeyhack: HKEY,
    pub msgtid: DWORD,
    pub msgs: DPQ_HEAD_DPLMSG,
}

#[repr(C)]
pub struct RunApplicationEnumStruct {
    pub This: *mut IDirectPlayLobbyImpl,
    pub appGUID: GUID,
    pub lpszPath: LPSTR,
    pub lpszFileName: LPSTR,
    pub lpszCommandLine: LPSTR,
    pub lpszCurrentDirectory: LPSTR,
}

pub type lpRunApplicationEnumStruct = *mut RunApplicationEnumStruct;

unsafe extern "C" fn impl_from_IDirectPlayLobby3(
    mut iface: *mut IDirectPlayLobby3,
) -> *mut IDirectPlayLobbyImpl {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectPlayLobbyImpl, IDirectPlayLobby3_iface),
    ) as *mut IDirectPlayLobbyImpl;
}

unsafe extern "C" fn impl_from_IDirectPlayLobby3A(
    mut iface: *mut IDirectPlayLobby3A,
) -> *mut IDirectPlayLobbyImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectPlayLobbyImpl, IDirectPlayLobby3A_iface),
    ) as *mut IDirectPlayLobbyImpl;
}

unsafe extern "C" fn dplobby_destroy(obj: *mut IDirectPlayLobbyImpl) {
    if (*obj).msgtid != 0 {
        FIXME!("Should kill the msg thread\n");
    }
    while !(*obj).msgs.lpQHFirst.is_null() {
        let mut holder: LPDPLMSG = (*obj).msgs.lpQHFirst as LPDPLMSG;
        if !(*holder).msgs.lpQNext.is_null() {
            (*(*holder).msgs.lpQNext).msgs.lpQPrev = (*holder).msgs.lpQPrev;
        } else {
            (*obj).msgs.lpQHLast = (*holder).msgs.lpQPrev;
        }
        *(*holder).msgs.lpQPrev = (*holder).msgs.lpQNext;
        cbDeleteElemFromHeap(holder as LPVOID);
    }
    (*(*obj).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*obj).lock));
    free(obj as *mut core::ffi::c_void);
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_QueryInterface(
    iface: *mut IDirectPlayLobby3A,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    return IDirectPlayLobby_QueryInterface(
        (core::ptr::addr_of_mut!((*This).IDirectPlayLobby3_iface)).cast(),
        riid,
        ppv,
    );
}

unsafe extern "system" fn IDirectPlayLobby3Impl_QueryInterface(
    iface: *mut IDirectPlayLobby3,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobby), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobby2), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobby3), riid) != false
    {
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlayLobby3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobbyA), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobby2A), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlayLobby3A), riid) != false
    {
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlayLobby3A_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_guid(riid),
            ppv
        );
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_AddRef(iface: *mut IDirectPlayLobby3A) -> ULONG {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    let mut ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_AddRef(iface: *mut IDirectPlayLobby3) -> ULONG {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_Release(mut iface: *mut IDirectPlayLobby3A) -> ULONG {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        dplobby_destroy(This);
    }
    return ref_0;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_Release(iface: *mut IDirectPlayLobby3) -> ULONG {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        dplobby_destroy(This);
    }

    return ref_0;
}
unsafe extern "C" fn DPL_ConnectEx(This: *mut IDirectPlayLobbyImpl, mut dwFlags: DWORD, riid: *const IID, lplpDP: *mut *mut core::ffi::c_void, pUnk: *mut IUnknown) -> HRESULT {
    let mut hr: HRESULT;
    let mut dwOpenFlags: DWORD = 0;
    let mut dwConnSize: DWORD = 0;
    let mut lpConn: LPDPLCONNECTION;

    if !pUnk.is_null() {
        return DPERR_INVALIDPARAMS;
    }

    /* Backwards compatibility */
    if dwFlags == 0 {
        dwFlags = DPCONNECT_RETURNSTATUS;
    }

    hr = dplay_create(riid, lplpDP);
    if hr != DP_OK {
        ERR!(
            "error creating interface for %s:%s.\n",
            debugstr_guid(riid as *const _GUID),
            DPLAYX_HresultToString(hr)
        );
        return hr;
    }

    /* FIXME: Is it safe/correct to use appID of 0? */
    hr = IDirectPlayLobby_GetConnectionSettings(
        (core::ptr::addr_of_mut!((*This).IDirectPlayLobby3_iface)).cast(),
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(dwConnSize),
    );
    if hr != DPERR_BUFFERTOOSMALL {
        return hr;
    }

    lpConn = calloc((1 as usize) as _, (dwConnSize as usize) as _) as LPDPLCONNECTION;

    if lpConn.is_null() {
        return DPERR_NOMEMORY;
    }

    /* FIXME: Is it safe/correct to use appID of 0? */
    hr = IDirectPlayLobby_GetConnectionSettings(
        (core::ptr::addr_of_mut!((*This).IDirectPlayLobby3_iface)).cast(),
        0,
        lpConn as LPVOID,
        core::ptr::addr_of_mut!(dwConnSize),
    );
    if hr < 0 {
        free(lpConn as *mut core::ffi::c_void);
        return hr;
    }

    /* Setup flags to pass into DirectPlay::Open */
    if (dwFlags & DPCONNECT_RETURNSTATUS) != 0 {
        dwOpenFlags |= (DPOPEN_RETURNSTATUS as u32);
    }
    dwOpenFlags |= (*lpConn).dwFlags;

    hr = IDirectPlayX_Open!(
        *(lplpDP as *mut LPDIRECTPLAY2),
        (*lpConn).lpSessionDesc,
        dwOpenFlags,
    );

    free(lpConn as *mut core::ffi::c_void);

    return hr;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_Connect(
    iface: *mut IDirectPlayLobby3A,
    flags: DWORD,
    dp: *mut *mut IDirectPlay2A,
    unk: *mut IUnknown,
) -> HRESULT {
    return IDirectPlayLobby_ConnectEx!(
        iface,
        flags,
        core::ptr::addr_of!(IID_IDirectPlay2A),
        dp as *mut LPVOID,
        unk,
    );
}

unsafe extern "system" fn IDirectPlayLobby3Impl_Connect(
    iface: *mut IDirectPlayLobby3,
    flags: DWORD,
    dp: *mut *mut IDirectPlay2,
    unk: *mut IUnknown,
) -> HRESULT {
    return IDirectPlayLobby_ConnectEx!(
        iface,
        flags,
        core::ptr::addr_of!(IID_IDirectPlay2A),
        dp as *mut LPVOID,
        unk,
    );
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_CreateAddress(
    iface: *mut IDirectPlayLobby3A,
    guidSP: *const GUID,
    guidDataType: *const GUID,
    lpData: *const ::core::ffi::c_void,
    dwDataSize: DWORD,
    lpAddress: *mut ::core::ffi::c_void,
    lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    return DPL_CreateAddress(
        guidSP,
        guidDataType,
        lpData as LPCVOID,
        dwDataSize,
        lpAddress as LPVOID,
        lpdwAddressSize as LPDWORD,
        (TRUE) as BOOL,
    );
}

unsafe extern "system" fn IDirectPlayLobby3Impl_CreateAddress(
    iface: *mut IDirectPlayLobby3,
    guidSP: *const GUID,
    guidDataType: *const GUID,
    lpData: *const core::ffi::c_void,
    dwDataSize: DWORD,
    lpAddress: *mut core::ffi::c_void,
    lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    return DPL_CreateAddress(
        guidSP,
        guidDataType,
        lpData as LPCVOID,
        dwDataSize,
        lpAddress as LPVOID,
        lpdwAddressSize as LPDWORD,
        (FALSE) as BOOL,
    );
}

unsafe extern "C" fn DPL_CreateAddress(
    guidSP: *const GUID,
    guidDataType: *const GUID,
    mut lpData: LPCVOID,
    mut dwDataSize: DWORD,
    mut lpAddress: LPVOID,
    mut lpdwAddressSize: LPDWORD,
    mut bAnsiInterface: BOOL,
) -> HRESULT {
    let dwNumAddElements: DWORD = 2 as DWORD;
    let mut addressElements: [DPCOMPOUNDADDRESSELEMENT; 2 as usize] =
        core::mem::zeroed();
    WINE_TRACE!("(%p)->(%p,%p,0x%08lx,%p,%p,%d)\n", guidSP, guidDataType, lpData, dwDataSize, lpAddress, lpdwAddressSize, bAnsiInterface);
    addressElements[0 as usize].guidDataType = DPAID_ServiceProvider;
    addressElements[0 as usize].dwDataSize =
        core::mem::size_of::<GUID>() as DWORD;
    addressElements[0 as usize].lpData = guidSP as LPVOID;

    addressElements[1 as usize].guidDataType = *guidDataType;
    addressElements[1 as usize].dwDataSize = dwDataSize;
    addressElements[1 as usize].lpData = lpData as LPVOID;

    return DPL_CreateCompoundAddress(
        core::ptr::addr_of_mut!(addressElements) as *mut DPCOMPOUNDADDRESSELEMENT
            as LPCDPCOMPOUNDADDRESSELEMENT,
        dwNumAddElements,
        lpAddress,
        lpdwAddressSize,
        bAnsiInterface,
    );
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_EnumAddress(
    iface: *mut IDirectPlayLobby3A,
    lpEnumAddressCallback: LPDPENUMADDRESSCALLBACK,
    lpAddress: *const core::ffi::c_void,
    dwAddressSize: DWORD,
    lpContext: *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);

    TRACE!(
        "(%p)->(%p,%p,0x%08lx,%p)\n",
        This,
        lpEnumAddressCallback,
        lpAddress,
        dwAddressSize,
        lpContext
    );

    return DPL_EnumAddress(
        lpEnumAddressCallback,
        lpAddress as LPCVOID,
        dwAddressSize,
        lpContext as LPVOID,
    );
}

unsafe extern "system" fn IDirectPlayLobby3Impl_EnumAddress(
    iface: *mut IDirectPlayLobby3,
    lpEnumAddressCallback: LPDPENUMADDRESSCALLBACK,
    lpAddress: *const ::core::ffi::c_void,
    dwAddressSize: DWORD,
    lpContext: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    WINE_TRACE!("(%p)->(%p,%p,0x%08lx,%p)\n", This, lpEnumAddressCallback, lpAddress, dwAddressSize, lpContext);
    return DPL_EnumAddress(
        lpEnumAddressCallback,
        lpAddress as LPCVOID,
        dwAddressSize,
        lpContext as LPVOID,
    );
}

#[no_mangle]
pub unsafe extern "C" fn DPL_EnumAddress(
    lpEnumAddressCallback: LPDPENUMADDRESSCALLBACK,
    lpAddress: LPCVOID,
    dwAddressSize: DWORD,
    lpContext: LPVOID,
) -> HRESULT {
    let mut lpAddress = lpAddress;
    let mut dwTotalSizeEnumerated: DWORD = 0;

    // Diverges from the C, which calls a NULL callback and faults (modrun dplayx `invalid`).
    if lpEnumAddressCallback.is_none() {
        return DPERR_INVALIDPARAMS;
    }

    /* FIXME: First chunk is always the total size chunk - Should we report it? */

    while dwTotalSizeEnumerated < dwAddressSize {
        let lpElements: *const DPADDRESS = lpAddress as *const DPADDRESS;
        let mut dwSizeThisEnumeration: DWORD = 0;

        /* Invoke the enum method. If false is returned, stop enumeration */
        if (lpEnumAddressCallback.unwrap_unchecked())(
            core::ptr::addr_of!((*lpElements).guidDataType),
            (*lpElements).dwDataSize,
            (lpElements as *const BYTE)
                .add(core::mem::size_of::<DPADDRESS>()) as LPCVOID,
            lpContext,
        ) == 0
        {
            break;
        }

        dwSizeThisEnumeration = (core::mem::size_of::<DPADDRESS>() as DWORD)
            .wrapping_add((*lpElements).dwDataSize);
        lpAddress = (lpAddress as *const BYTE).add(dwSizeThisEnumeration as usize) as LPCVOID;
        dwTotalSizeEnumerated = dwTotalSizeEnumerated.wrapping_add(dwSizeThisEnumeration);
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_EnumAddressTypes(
    iface: *mut IDirectPlayLobby3A,
    lpEnumAddressTypeCallback: LPDPLENUMADDRESSTYPESCALLBACK,
    guidSP: *const GUID,
    lpContext: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);

    let mut hkResult: HKEY = core::ptr::null_mut();
    let searchSubKey: LPCSTR = b"SOFTWARE\\Microsoft\\DirectPlay\\Service Providers\0".as_ptr() as LPCSTR;
    let mut dwIndex: DWORD = 0;
    let mut sizeOfSubKeyName: DWORD = 50;
    let mut subKeyName: [core::ffi::c_char; 51] = [0; 51];
    let mut filetime: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };

    TRACE!(
        " (%p)->(%p,%p,%p,0x%08lx)\n",
        This,
        lpEnumAddressTypeCallback,
        guidSP,
        lpContext,
        dwFlags
    );

    if dwFlags != 0 {
        return DPERR_INVALIDPARAMS;
    }

    if lpEnumAddressTypeCallback.is_none() {
        return DPERR_INVALIDPARAMS;
    }

    if guidSP.is_null() {
        return DPERR_INVALIDOBJECT;
    }

    /* Need to loop over the service providers in the registry */
    if RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        searchSubKey,
        0,
        KEY_READ,
        core::ptr::addr_of_mut!(hkResult),
    ) != (ERROR_SUCCESS as i32)
    {
        /* Hmmm. Does this mean that there are no service providers? */
        ERR!(": no service providers?\n");
        return DP_OK;
    }

    /* Traverse all the service providers we have available */
    dwIndex = 0;
    'enum_sp: loop {
        if RegEnumKeyExA(
            hkResult,
            dwIndex,
            core::ptr::addr_of_mut!(subKeyName) as LPSTR,
            core::ptr::addr_of_mut!(sizeOfSubKeyName),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<CHAR>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(filetime),
        ) == (ERROR_NO_MORE_ITEMS as i32)
        {
            break 'enum_sp;
        }

        'sp_body: {
            let mut hkServiceProvider: HKEY = core::ptr::null_mut();
            let mut hkServiceProviderAt: HKEY = core::ptr::null_mut();
            let mut serviceProviderGUID: GUID = GUID {
                Data1: 0,
                Data2: 0,
                Data3: 0,
                Data4: [0; 8],
            };
            let mut returnTypeGUID: DWORD = 0;
            let mut sizeOfReturnBuffer: DWORD = 50;
            let mut atSubKey: [core::ffi::c_char; 51] = [0; 51];
            let mut returnBuffer: [core::ffi::c_char; 51] = [0; 51];
            let mut buff: [WCHAR; 51] = [0; 51];
            let mut dwAtIndex: DWORD = 0;
            let atKey: LPCSTR = b"Address Types\0".as_ptr() as LPCSTR;
            let guidDataSubKey: LPCSTR = b"Guid\0".as_ptr() as LPCSTR;

            TRACE!(
                " this time through: %s\n",
                core::ptr::addr_of_mut!(subKeyName) as *mut core::ffi::c_char
            );

            /* Get a handle for this particular service provider */
            if RegOpenKeyExA(
                hkResult,
                core::ptr::addr_of_mut!(subKeyName) as *mut core::ffi::c_char as LPCSTR,
                0,
                KEY_READ,
                core::ptr::addr_of_mut!(hkServiceProvider),
            ) != (ERROR_SUCCESS as i32)
            {
                ERR!(": what the heck is going on?\n");
                break 'sp_body;
            }

            if RegQueryValueExA(
                hkServiceProvider,
                guidDataSubKey,
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!(returnTypeGUID),
                core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPBYTE,
                core::ptr::addr_of_mut!(sizeOfReturnBuffer),
            ) != (ERROR_SUCCESS as i32)
            {
                ERR!(": missing GUID registry data members\n");
                break 'sp_body;
            }

            /* FIXME: Check return types to ensure we're interpreting data right */
            MultiByteToWideChar(
                CP_ACP,
                0,
                core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPCSTR,
                -1,
                core::ptr::addr_of_mut!(buff) as LPWSTR,
                ARRAY_SIZE!(buff) as core::ffi::c_int,
            );
            CLSIDFromString(
                core::ptr::addr_of_mut!(buff) as LPCOLESTR,
                core::ptr::addr_of_mut!(serviceProviderGUID),
            );
            /* FIXME: Have I got a memory leak on the serviceProviderGUID? */

            /* Determine if this is the Service Provider that the user asked for */
            if !IsEqualGUID!(core::ptr::addr_of_mut!(serviceProviderGUID), guidSP) {
                break 'sp_body;
            }

            /* Get a handle for this particular service provider */
            if RegOpenKeyExA(
                hkServiceProvider,
                atKey,
                0,
                KEY_READ,
                core::ptr::addr_of_mut!(hkServiceProviderAt),
            ) != (ERROR_SUCCESS as i32)
            {
                break 'enum_sp;
            }

            /* Traverse all the address type we have available */
            dwAtIndex = 0;
            while RegEnumKeyExA(
                hkServiceProviderAt,
                dwAtIndex,
                core::ptr::addr_of_mut!(atSubKey) as LPSTR,
                core::ptr::addr_of_mut!(sizeOfSubKeyName),
                core::ptr::null_mut::<DWORD>(),
                core::ptr::null_mut::<CHAR>(),
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!(filetime),
            ) != (ERROR_NO_MORE_ITEMS as i32)
            {
                TRACE!(
                    "Found Address Type GUID %s\n",
                    core::ptr::addr_of_mut!(atSubKey) as *mut core::ffi::c_char
                );

                /* FIXME: Check return types to ensure we're interpreting data right */
                MultiByteToWideChar(
                    CP_ACP,
                    0,
                    core::ptr::addr_of_mut!(atSubKey) as *mut core::ffi::c_char as LPCSTR,
                    -1,
                    core::ptr::addr_of_mut!(buff) as LPWSTR,
                    ARRAY_SIZE!(buff) as core::ffi::c_int,
                );
                CLSIDFromString(
                    core::ptr::addr_of_mut!(buff) as LPCOLESTR,
                    core::ptr::addr_of_mut!(serviceProviderGUID),
                );
                /* FIXME: Have I got a memory leak on the serviceProviderGUID? */

                /* The enumeration will return FALSE if we are not to continue */
                if lpEnumAddressTypeCallback.unwrap_unchecked()(
                    core::ptr::addr_of_mut!(serviceProviderGUID),
                    lpContext as LPVOID,
                    0,
                ) == 0
                {
                    WARN!("lpEnumCallback returning FALSE\n");
                    break; /* FIXME: This most likely has to break from the procedure...*/
                } else {
                    dwAtIndex = dwAtIndex.wrapping_add(1);
                    sizeOfSubKeyName = 50;
                }
            }

            /* We only enumerate address types for 1 GUID. We've found it, so quit looking */
            break 'enum_sp;
        }

        dwIndex = dwIndex.wrapping_add(1);
        sizeOfSubKeyName = 50;
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_EnumAddressTypes(iface: *mut IDirectPlayLobby3, enumaddrtypecb: LPDPLENUMADDRESSTYPESCALLBACK, sp: *const GUID, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    return IDirectPlayLobby_EnumAddressTypes((core::ptr::addr_of_mut!((*This).IDirectPlayLobby3A_iface)).cast(), enumaddrtypecb, sp, context, flags);
}

unsafe extern "system" fn IDirectPlayLobby3Impl_EnumLocalApplications(
    iface: *mut IDirectPlayLobby3,
    lpEnumLocalAppCallback: LPDPLENUMLOCALAPPLICATIONSCALLBACK,
    lpContext: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);

    FIXME!(
        "(%p)->(%p,%p,0x%08lx):stub\n",
        This,
        lpEnumLocalAppCallback,
        lpContext,
        dwFlags
    );

    return DPERR_OUTOFMEMORY;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_EnumLocalApplications(
    iface: *mut IDirectPlayLobby3A,
    lpEnumLocalAppCallback: LPDPLENUMLOCALAPPLICATIONSCALLBACK,
    lpContext: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);

    let mut hkResult: HKEY = core::ptr::null_mut();
    let searchSubKey: LPCSTR = b"SOFTWARE\\Microsoft\\DirectPlay\\Applications\0".as_ptr() as LPCSTR;
    let guidDataSubKey: LPCSTR = b"Guid\0".as_ptr() as LPCSTR;
    let mut dwIndex: DWORD;
    let mut sizeOfSubKeyName: DWORD = 50;
    let mut subKeyName: [core::ffi::c_char; 51] = [0; 51];
    let mut filetime: FILETIME = core::mem::zeroed();

    if dwFlags != 0 {
        return DPERR_INVALIDPARAMS;
    }

    if lpEnumLocalAppCallback.is_none() {
        return DPERR_INVALIDPARAMS;
    }

    /* Need to loop over the service providers in the registry */
    if RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        searchSubKey,
        0,
        KEY_READ,
        core::ptr::addr_of_mut!(hkResult),
    ) != (ERROR_SUCCESS as i32)
    {
        /* Hmmm. Does this mean that there are no service providers? */
        ERR!(": no service providers?\n");
        return DP_OK;
    }

    /* Traverse all registered applications */
    'outer: {
        dwIndex = 0;
        while RegEnumKeyExA(
            hkResult,
            dwIndex,
            subKeyName.as_mut_ptr(),
            core::ptr::addr_of_mut!(sizeOfSubKeyName),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(filetime),
        ) != (ERROR_NO_MORE_ITEMS as i32)
        {
            'body: {
                let mut hkServiceProvider: HKEY = core::ptr::null_mut();
                let mut serviceProviderGUID: GUID = core::mem::zeroed();
                let mut returnTypeGUID: DWORD = 0;
                let mut sizeOfReturnBuffer: DWORD = 50;
                let mut returnBuffer: [core::ffi::c_char; 51] =
                    [0; 51];
                let mut buff: [WCHAR; 51] = [0; 51];
                let mut dplAppInfo: DPLAPPINFO = core::mem::zeroed();

                /* Get a handle for this particular service provider */
                if RegOpenKeyExA(
                    hkResult,
                    subKeyName.as_mut_ptr(),
                    0,
                    KEY_READ,
                    core::ptr::addr_of_mut!(hkServiceProvider),
                ) != (ERROR_SUCCESS as i32)
                {
                    ERR!(": what the heck is going on?\n");
                    break 'body;
                }

                if RegQueryValueExA(
                    hkServiceProvider,
                    guidDataSubKey,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(returnTypeGUID),
                    addr_of_mut!(returnBuffer) as LPBYTE,
                    core::ptr::addr_of_mut!(sizeOfReturnBuffer),
                ) != (ERROR_SUCCESS as i32)
                {
                    ERR!(": missing GUID registry data members\n");
                    break 'body;
                }

                /* FIXME: Check return types to ensure we're interpreting data right */
                MultiByteToWideChar(
                    CP_ACP,
                    0,
                    addr_of_mut!(returnBuffer) as LPCSTR,
                    -1,
                    addr_of_mut!(buff) as LPWSTR,
                    ARRAY_SIZE!(buff) as core::ffi::c_int,
                );
                CLSIDFromString(
                    addr_of_mut!(buff) as LPCOLESTR,
                    core::ptr::addr_of_mut!(serviceProviderGUID),
                );
                /* FIXME: Have I got a memory leak on the serviceProviderGUID? */

                dplAppInfo.dwSize = core::mem::size_of::<DPLAPPINFO>() as DWORD;
                dplAppInfo.guidApplication = serviceProviderGUID;
                dplAppInfo.__bindgen_anon_1.lpszAppNameA = addr_of_mut!(subKeyName) as LPSTR;

                EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

                memcpy(
                    core::ptr::addr_of_mut!((*This).cbkeyhack) as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!(hkServiceProvider) as *const core::ffi::c_void,
                    core::mem::size_of::<HKEY__>() as size_t,
                );

                if lpEnumLocalAppCallback.unwrap_unchecked()(
                    core::ptr::addr_of_mut!(dplAppInfo) as LPCDPLAPPINFO,
                    lpContext as LPVOID,
                    dwFlags,
                ) == 0
                {
                    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                    break 'outer;
                }

                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
            }
            dwIndex = dwIndex.wrapping_add(1);
            sizeOfSubKeyName = 50;
        }
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_GetConnectionSettings(
    iface: *mut IDirectPlayLobby3A,
    dwAppID: DWORD,
    lpData: *mut ::core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*This).lock);

    hr = DPLAYX_GetConnectionSettingsA(dwAppID, lpData as LPVOID, lpdwDataSize as LPDWORD);

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_GetConnectionSettings(
    iface: *mut IDirectPlayLobby3,
    dwAppID: DWORD,
    lpData: *mut ::core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*This).lock);

    hr = DPLAYX_GetConnectionSettingsW(dwAppID, lpData as LPVOID, lpdwDataSize as LPDWORD);

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_ReceiveLobbyMessage(
    mut iface: *mut IDirectPlayLobby3A,
    mut dwFlags: DWORD,
    mut dwAppID: DWORD,
    mut lpdwMessageFlags: *mut DWORD,
    mut lpData: *mut ::core::ffi::c_void,
    mut lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    WINE_FIXME!(":stub %p %08lx %08lx %p %p %p\n", This, dwFlags, dwAppID, lpdwMessageFlags, lpData, lpdwDataSize);
    return DPERR_OUTOFMEMORY;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_ReceiveLobbyMessage(
    iface: *mut IDirectPlayLobby3,
    dwFlags: DWORD,
    dwAppID: DWORD,
    lpdwMessageFlags: *mut DWORD,
    lpData: *mut core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    WINE_FIXME!(":stub %p %08lx %08lx %p %p %p\n", This, dwFlags, dwAppID, lpdwMessageFlags, lpData, lpdwDataSize);
    return DPERR_OUTOFMEMORY;
}

unsafe extern "system" fn RunApplicationA_EnumLocalApplications(
    lpAppInfo: LPCDPLAPPINFO,
    lpContext: LPVOID,
    dwFlags: DWORD,
) -> BOOL {
    let lpData: lpRunApplicationEnumStruct = lpContext as lpRunApplicationEnumStruct;

    if IsEqualGUID!(
        core::ptr::addr_of!((*lpAppInfo).guidApplication),
        core::ptr::addr_of_mut!((*lpData).appGUID),
    ) != false
    {
        let mut returnBuffer: [core::ffi::c_char; 200] = [0 as core::ffi::c_char; 200];
        let mut returnType: DWORD = core::mem::zeroed();
        let mut sizeOfReturnBuffer: DWORD;
        let clSubKey: LPCSTR = b"CommandLine\0" as *const u8 as LPCSTR;
        let cdSubKey: LPCSTR = b"CurrentDirectory\0" as *const u8 as LPCSTR;
        let fileSubKey: LPCSTR = b"File\0" as *const u8 as LPCSTR;
        let pathSubKey: LPCSTR = b"Path\0" as *const u8 as LPCSTR;

        /* FIXME: Lazy man hack - dplay struct has the present reg key saved */

        sizeOfReturnBuffer = 200;

        /* Get all the appropriate data from the registry */
        if RegQueryValueExA(
            (*(*lpData).This).cbkeyhack,
            clSubKey,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(returnType),
            core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPBYTE,
            core::ptr::addr_of_mut!(sizeOfReturnBuffer),
        ) != (ERROR_SUCCESS as i32)
        {
            ERR!(": missing CommandLine registry data member\n");
        } else {
            (*lpData).lpszCommandLine =
                strdup(core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char) as LPSTR;
        }

        sizeOfReturnBuffer = 200;

        if RegQueryValueExA(
            (*(*lpData).This).cbkeyhack,
            cdSubKey,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(returnType),
            core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPBYTE,
            core::ptr::addr_of_mut!(sizeOfReturnBuffer),
        ) != (ERROR_SUCCESS as i32)
        {
            ERR!(": missing CurrentDirectory registry data member\n");
        } else {
            (*lpData).lpszCurrentDirectory =
                strdup(core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char) as LPSTR;
        }

        sizeOfReturnBuffer = 200;

        if RegQueryValueExA(
            (*(*lpData).This).cbkeyhack,
            fileSubKey,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(returnType),
            core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPBYTE,
            core::ptr::addr_of_mut!(sizeOfReturnBuffer),
        ) != (ERROR_SUCCESS as i32)
        {
            ERR!(": missing File registry data member\n");
        } else {
            (*lpData).lpszFileName =
                strdup(core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char) as LPSTR;
        }

        sizeOfReturnBuffer = 200;

        if RegQueryValueExA(
            (*(*lpData).This).cbkeyhack,
            pathSubKey,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(returnType),
            core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char as LPBYTE,
            core::ptr::addr_of_mut!(sizeOfReturnBuffer),
        ) != (ERROR_SUCCESS as i32)
        {
            ERR!(": missing Path registry data member\n");
        } else {
            (*lpData).lpszPath =
                strdup(core::ptr::addr_of_mut!(returnBuffer) as *mut core::ffi::c_char) as LPSTR;
        }

        return (FALSE) as BOOL; /* No need to keep going as we found what we wanted */
    }

    return (TRUE) as BOOL; /* Keep enumerating, haven't found the application yet */
}

unsafe extern "C" fn DPL_CreateAndSetLobbyHandles(dwDestProcessId: DWORD, hDestProcess: HANDLE, lphStart: LPHANDLE, lphDeath: LPHANDLE, lphRead: LPHANDLE) -> BOOL {
    /* These are the handles for the created process */
    let mut hAppStart: HANDLE = core::ptr::null_mut();
    let mut hAppDeath: HANDLE = core::ptr::null_mut();
    let mut hAppRead: HANDLE = core::ptr::null_mut();
    let mut s_attrib: SECURITY_ATTRIBUTES = core::mem::zeroed();

    s_attrib.nLength = core::mem::size_of::<SECURITY_ATTRIBUTES>() as DWORD;
    s_attrib.lpSecurityDescriptor = core::ptr::null_mut();
    s_attrib.bInheritHandle = (TRUE as i32);

    *lphStart = CreateEventW(core::ptr::addr_of_mut!(s_attrib), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    *lphDeath = CreateEventW(core::ptr::addr_of_mut!(s_attrib), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    *lphRead = CreateEventW(core::ptr::addr_of_mut!(s_attrib), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());

    if (DuplicateHandle(GetCurrentProcess(), *lphStart,
                          hDestProcess, core::ptr::addr_of_mut!(hAppStart),
                          0, (FALSE) as BOOL, DUPLICATE_SAME_ACCESS) == 0) ||
       (DuplicateHandle(GetCurrentProcess(), *lphDeath,
                          hDestProcess, core::ptr::addr_of_mut!(hAppDeath),
                          0, (FALSE) as BOOL, DUPLICATE_SAME_ACCESS) == 0) ||
       (DuplicateHandle(GetCurrentProcess(), *lphRead,
                          hDestProcess, core::ptr::addr_of_mut!(hAppRead),
                          0, (FALSE) as BOOL, DUPLICATE_SAME_ACCESS) == 0)
    {
        if !(*lphStart).is_null() {
            CloseHandle(*lphStart);
            *lphStart = core::ptr::null_mut();
        }
        if !(*lphDeath).is_null() {
            CloseHandle(*lphDeath);
            *lphDeath = core::ptr::null_mut();
        }
        if !(*lphRead).is_null() {
            CloseHandle(*lphRead);
            *lphRead = core::ptr::null_mut();
        }
        /* FIXME: Handle leak... */
        ERR!("Unable to dup handles\n");
        return (FALSE) as BOOL;
    }

    if DPLAYX_SetLobbyHandles(dwDestProcessId,
                               hAppStart, hAppDeath, hAppRead) == 0
    {
        /* FIXME: Handle leak... */
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_RunApplication(
    iface: *mut IDirectPlayLobby3A,
    dwFlags: DWORD,
    lpdwAppID: *mut DWORD,
    lpConn: *mut DPLCONNECTION,
    hReceiveEvent: HANDLE,
) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    let mut hr: HRESULT;
    let mut enumData: RunApplicationEnumStruct = core::mem::zeroed();
    let mut temp: [::core::ffi::c_char; 200] = core::mem::zeroed();
    let mut startupInfo: STARTUPINFOA = core::mem::zeroed();
    let mut newProcessInfo: PROCESS_INFORMATION = core::mem::zeroed();
    let mut appName: LPSTR;
    let mut dwSuspendCount: DWORD;
    let mut hStart: HANDLE = core::mem::zeroed();
    let mut hDeath: HANDLE = core::mem::zeroed();
    let mut hSettingRead: HANDLE = core::mem::zeroed();

    TRACE!(
        "(%p)->(0x%08lx,%p,%p,%p)\n",
        This,
        dwFlags,
        lpdwAppID,
        lpConn,
        hReceiveEvent
    );

    if dwFlags != 0 {
        return DPERR_INVALIDPARAMS;
    }

    if DPLAYX_AnyLobbiesWaitingForConnSettings() != 0 {
        FIXME!("Waiting lobby not being handled correctly\n");
    }

    EnterCriticalSection(&raw mut (*This).lock);

    ZeroMemory!(
        &raw mut enumData as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<RunApplicationEnumStruct>(),
    );
    enumData.This = This;
    enumData.appGUID = (*(*lpConn).lpSessionDesc).guidApplication;

    /* Our callback function will fill up the enumData structure with all the information
       required to start a new process */
    IDirectPlayLobby_EnumLocalApplications(
        (iface).cast(),
        Some(RunApplicationA_EnumLocalApplications),
        &raw mut enumData as LPVOID,
        0,
    );

    /* First the application name */
    strcpy(
        &raw mut temp as *mut ::core::ffi::c_char,
        enumData.lpszPath as *const ::core::ffi::c_char,
    );
    strcat(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"\\\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcat(
        &raw mut temp as *mut ::core::ffi::c_char,
        enumData.lpszFileName as *const ::core::ffi::c_char,
    );
    free(enumData.lpszPath as *mut ::core::ffi::c_void);
    free(enumData.lpszFileName as *mut ::core::ffi::c_void);
    appName = strdup(&raw mut temp as *mut ::core::ffi::c_char) as LPSTR;

    /* Now the command line */
    strcat(
        &raw mut temp as *mut ::core::ffi::c_char,
        b" \0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcat(
        &raw mut temp as *mut ::core::ffi::c_char,
        enumData.lpszCommandLine as *const ::core::ffi::c_char,
    );
    free(enumData.lpszCommandLine as *mut ::core::ffi::c_void);
    enumData.lpszCommandLine =
        strdup(&raw mut temp as *mut ::core::ffi::c_char) as LPSTR;

    ZeroMemory!(
        &raw mut startupInfo as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<STARTUPINFOA>(),
    );
    startupInfo.cb = ::core::mem::size_of::<STARTUPINFOA>() as DWORD;
    /* FIXME: Should any fields be filled in? */

    ZeroMemory!(
        &raw mut newProcessInfo as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<PROCESS_INFORMATION>(),
    );

    if CreateProcessA(
        appName as LPCSTR,
        enumData.lpszCommandLine,
        ::core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        ::core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        (FALSE) as BOOL,
        CREATE_DEFAULT_ERROR_MODE | CREATE_NEW_CONSOLE | CREATE_SUSPENDED, /* Creation Flags */
        core::ptr::null_mut(),
        enumData.lpszCurrentDirectory as LPCSTR,
        &raw mut startupInfo,
        &raw mut newProcessInfo,
    ) == 0
    {
        ERR!("Failed to create process for app %s\n", appName);

        free(appName as *mut ::core::ffi::c_void);
        free(enumData.lpszCommandLine as *mut ::core::ffi::c_void);
        free(enumData.lpszCurrentDirectory as *mut ::core::ffi::c_void);

        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_CANTCREATEPROCESS;
    }

    free(appName as *mut ::core::ffi::c_void);
    free(enumData.lpszCommandLine as *mut ::core::ffi::c_void);
    free(enumData.lpszCurrentDirectory as *mut ::core::ffi::c_void);

    /* Reserve this global application id! */
    if DPLAYX_CreateLobbyApplication(newProcessInfo.dwProcessId) == 0 {
        ERR!(
            "Unable to create global application data for 0x%08lx\n",
            newProcessInfo.dwProcessId
        );
    }

    hr = IDirectPlayLobby_SetConnectionSettings(
        (iface as *mut IDirectPlayLobby3).cast(),
        0,
        newProcessInfo.dwProcessId,
        lpConn as LPDPLCONNECTION,
    );

    if hr != DP_OK {
        ERR!(
            "SetConnectionSettings failure %s\n",
            DPLAYX_HresultToString(hr)
        );
        LeaveCriticalSection(&raw mut (*This).lock);
        return hr;
    }

    /* Setup the handles for application notification */
    DPL_CreateAndSetLobbyHandles(
        newProcessInfo.dwProcessId,
        newProcessInfo.hProcess,
        &raw mut hStart,
        &raw mut hDeath,
        &raw mut hSettingRead,
    );

    /* Setup the message thread ID */
    (*This).msgtid = CreateLobbyMessageReceptionThread(hReceiveEvent, hStart, hDeath, hSettingRead);

    DPLAYX_SetLobbyMsgThreadId(newProcessInfo.dwProcessId, (*This).msgtid);

    LeaveCriticalSection(&raw mut (*This).lock);

    /* Everything seems to have been set correctly, update the dwAppID */
    *lpdwAppID = newProcessInfo.dwProcessId;

    /* Unsuspend the process - should return the prev suspension count */
    dwSuspendCount = ResumeThread(newProcessInfo.hThread);
    if dwSuspendCount != 1 {
        ERR!("ResumeThread failed with 0x%08lx\n", dwSuspendCount);
    }

    return DP_OK;
}
unsafe extern "system" fn IDirectPlayLobby3Impl_RunApplication(
    mut iface: *mut IDirectPlayLobby3,
    mut dwFlags: DWORD,
    mut lpdwAppID: *mut DWORD,
    mut lpConn: *mut DPLCONNECTION,
    mut hReceiveEvent: HANDLE,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,%p):stub\n", This, dwFlags, lpdwAppID, lpConn, hReceiveEvent);
    return DPERR_OUTOFMEMORY;
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_SendLobbyMessage(
    iface: *mut IDirectPlayLobby3A,
    flags: DWORD,
    appid: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    // FIXME(":stub\n");
    DPERR_OUTOFMEMORY
}
unsafe extern "system" fn IDirectPlayLobby3Impl_SendLobbyMessage(
    iface: *mut IDirectPlayLobby3,
    flags: DWORD,
    appid: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    // FIXME(":stub\n");
    DPERR_OUTOFMEMORY
}

unsafe extern "system" fn IDirectPlayLobby3Impl_SetConnectionSettings(iface: *mut IDirectPlayLobby3, dwFlags: DWORD, mut dwAppID: DWORD, lpConn: *mut DPLCONNECTION) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = DPLAYX_SetConnectionSettingsW(dwFlags, dwAppID, lpConn);

    if hr == DPERR_NOTLOBBIED {
        if dwAppID == 0 {
            dwAppID = GetCurrentProcessId();
        }
        DPLAYX_CreateLobbyApplication(dwAppID);
        hr = DPLAYX_SetConnectionSettingsW(dwFlags, dwAppID, lpConn);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_SetConnectionSettings(
    iface: *mut IDirectPlayLobby3A,
    mut dwFlags: DWORD,
    mut dwAppID: DWORD,
    lpConn: *mut DPLCONNECTION,
) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = DPLAYX_SetConnectionSettingsA(dwFlags, dwAppID, lpConn);

    /* FIXME: Don't think that this is supposed to fail, but the documentation
              is somewhat sketchy. I'll try creating a lobby application
              for this... */
    if hr == DPERR_NOTLOBBIED {
        dwAppID = GetCurrentProcessId();
        DPLAYX_CreateLobbyApplication(dwAppID);
        hr = DPLAYX_SetConnectionSettingsA(dwFlags, dwAppID, lpConn);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_SetLobbyMessageEvent(
    iface: *mut IDirectPlayLobby3A,
    flags: DWORD,
    appid: DWORD,
    event: HANDLE,
) -> HRESULT {
    // FIXME(":stub\n");
    DPERR_OUTOFMEMORY
}
unsafe extern "system" fn IDirectPlayLobby3Impl_SetLobbyMessageEvent(
    iface: *mut IDirectPlayLobby3,
    flags: DWORD,
    appid: DWORD,
    event: HANDLE,
) -> HRESULT {
    // FIXME(":stub\n");
    DPERR_OUTOFMEMORY
}

unsafe extern "system" fn IDirectPlayLobby3Impl_CreateCompoundAddress(
    mut iface: *mut IDirectPlayLobby3,
    mut lpElements: *const DPCOMPOUNDADDRESSELEMENT,
    mut dwElementCount: DWORD,
    mut lpAddress: *mut core::ffi::c_void,
    mut lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    return DPL_CreateCompoundAddress(
        lpElements as LPCDPCOMPOUNDADDRESSELEMENT,
        dwElementCount,
        lpAddress as LPVOID,
        lpdwAddressSize as LPDWORD,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_CreateCompoundAddress(
    iface: *mut IDirectPlayLobby3A,
    lpElements: *const DPCOMPOUNDADDRESSELEMENT,
    dwElementCount: DWORD,
    lpAddress: *mut core::ffi::c_void,
    lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    return DPL_CreateCompoundAddress(
        lpElements as LPCDPCOMPOUNDADDRESSELEMENT,
        dwElementCount,
        lpAddress as LPVOID,
        lpdwAddressSize as LPDWORD,
        (TRUE) as BOOL,
    );
}
#[no_mangle]
pub unsafe extern "C" fn DPL_CreateCompoundAddress(
    mut lpElements: LPCDPCOMPOUNDADDRESSELEMENT,
    mut dwElementCount: DWORD,
    mut lpAddress: LPVOID,
    mut lpdwAddressSize: LPDWORD,
    mut bAnsiInterface: BOOL,
) -> HRESULT {
    let mut dwSizeRequired: DWORD = 0;
    let mut dwElements: DWORD;
    let mut lpOrigElements: LPCDPCOMPOUNDADDRESSELEMENT = lpElements;

    /* Parameter check */
    if lpElements.is_null() || dwElementCount == 0 {
        return DPERR_INVALIDPARAMS;
    }
    // Diverges from the C, which reads and writes through a NULL `lpdwAddressSize` and faults
    // (modrun dplayx `invalid`); the same refusal as the elements check above.
    if lpdwAddressSize.is_null() {
        return DPERR_INVALIDPARAMS;
    }

    /* Add the total size chunk */
    dwSizeRequired = dwSizeRequired.wrapping_add(
        (core::mem::size_of::<DPADDRESS>()
            + core::mem::size_of::<DWORD>()) as DWORD,
    );

    /* Calculate the size of the buffer required */
    dwElements = dwElementCount;
    while dwElements > 0 {
        if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_ServiceProvider),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_LobbyProvider),
            ) != false)
        {
            dwSizeRequired = dwSizeRequired.wrapping_add(
                (core::mem::size_of::<DPADDRESS>()
                    + core::mem::size_of::<GUID>()) as DWORD,
            );
        } else if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_Phone),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_Modem),
            ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_INet),
            ) != false)
        {
            if bAnsiInterface == 0 {
                ERR!("Ansi GUIDs used for unicode interface\n");
                return DPERR_INVALIDFLAGS;
            }

            dwSizeRequired = dwSizeRequired.wrapping_add(
                (core::mem::size_of::<DPADDRESS>()
                    + (*lpElements).dwDataSize as usize) as DWORD,
            );
        } else if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_PhoneW),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_ModemW),
            ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_INetW),
            ) != false)
        {
            if bAnsiInterface != 0 {
                ERR!("Unicode GUIDs used for ansi interface\n");
                return DPERR_INVALIDFLAGS;
            }

            dwSizeRequired = dwSizeRequired.wrapping_add(
                (core::mem::size_of::<DPADDRESS>()
                    + ((*lpElements).dwDataSize as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()))
                    as DWORD,
            );
        } else if IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_INetPort),
        ) != false
        {
            dwSizeRequired = dwSizeRequired.wrapping_add(
                (core::mem::size_of::<DPADDRESS>()
                    + core::mem::size_of::<WORD>()) as DWORD,
            );
        } else if IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_ComPort),
        ) != false
        {
            /* FIXME: Right size? */
            dwSizeRequired = dwSizeRequired.wrapping_add(
                (core::mem::size_of::<DPADDRESS>()
                    + core::mem::size_of::<DPCOMPORTADDRESS>()) as DWORD,
            );
        } else {
            WARN!(
                "Skipping Unknown GUID %s\n",
                debugstr_guid(core::ptr::addr_of!((*lpElements).guidDataType))
            );
        }
        dwElements = dwElements.wrapping_sub(1);
        lpElements = lpElements.offset(1);
    }

    /* The user wants to know how big a buffer to allocate for us */
    if lpAddress.is_null() || *lpdwAddressSize < dwSizeRequired {
        *lpdwAddressSize = dwSizeRequired;
        return DPERR_BUFFERTOOSMALL;
    }

    /* Add the total size chunk */
    {
        let mut lpdpAddress: LPDPADDRESS = lpAddress as LPDPADDRESS;

        (*lpdpAddress).guidDataType = DPAID_TotalSize;
        (*lpdpAddress).dwDataSize = core::mem::size_of::<DWORD>() as DWORD;
        lpAddress = (lpAddress as *mut u8)
            .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

        *(lpAddress as LPDWORD) = dwSizeRequired;
        lpAddress = (lpAddress as *mut u8).add(core::mem::size_of::<DWORD>()) as LPVOID;
    }

    /* Calculate the size of the buffer required */
    dwElements = dwElementCount;
    lpElements = lpOrigElements;
    while dwElements > 0 {
        if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_ServiceProvider),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_LobbyProvider),
            ) != false)
        {
            let mut lpdpAddress_0: LPDPADDRESS = lpAddress as LPDPADDRESS;

            (*lpdpAddress_0).guidDataType = (*lpElements).guidDataType;
            (*lpdpAddress_0).dwDataSize = core::mem::size_of::<GUID>() as DWORD;
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

            CopyMemory!(
                lpAddress,
                (*lpElements).lpData,
                core::mem::size_of::<GUID>(),
            );
            lpAddress = (lpAddress as *mut u8).add(core::mem::size_of::<GUID>()) as LPVOID;
        } else if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_Phone),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_Modem),
            ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_INet),
            ) != false)
        {
            let mut lpdpAddress_1: LPDPADDRESS = lpAddress as LPDPADDRESS;

            (*lpdpAddress_1).guidDataType = (*lpElements).guidDataType;
            (*lpdpAddress_1).dwDataSize = (*lpElements).dwDataSize;
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

            lstrcpynA(
                lpAddress as LPSTR,
                (*lpElements).lpData as LPCSTR,
                (*lpElements).dwDataSize as i32,
            );
            lpAddress = (lpAddress as *mut u8).add((*lpElements).dwDataSize as usize) as LPVOID;
        } else if (IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_PhoneW),
        ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_ModemW),
            ) != false)
            || (IsEqualGUID!(
                core::ptr::addr_of!((*lpElements).guidDataType),
                core::ptr::addr_of!(DPAID_INetW),
            ) != false)
        {
            let mut lpdpAddress_2: LPDPADDRESS = lpAddress as LPDPADDRESS;

            (*lpdpAddress_2).guidDataType = (*lpElements).guidDataType;
            (*lpdpAddress_2).dwDataSize = (*lpElements).dwDataSize;
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

            lstrcpynW(
                lpAddress as LPWSTR,
                (*lpElements).lpData as LPCWSTR,
                (*lpElements).dwDataSize as i32,
            );
            lpAddress = (lpAddress as *mut u8).add(
                ((*lpElements).dwDataSize as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPVOID;
        } else if IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_INetPort),
        ) != false
        {
            let mut lpdpAddress_3: LPDPADDRESS = lpAddress as LPDPADDRESS;

            (*lpdpAddress_3).guidDataType = (*lpElements).guidDataType;
            (*lpdpAddress_3).dwDataSize = (*lpElements).dwDataSize;
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

            *(lpAddress as LPWORD) = *((*lpElements).lpData as LPWORD);
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<WORD>()) as LPVOID;
        } else if IsEqualGUID!(
            core::ptr::addr_of!((*lpElements).guidDataType),
            core::ptr::addr_of!(DPAID_ComPort),
        ) != false
        {
            let mut lpdpAddress_4: LPDPADDRESS = lpAddress as LPDPADDRESS;

            (*lpdpAddress_4).guidDataType = (*lpElements).guidDataType;
            (*lpdpAddress_4).dwDataSize = (*lpElements).dwDataSize;
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;

            CopyMemory!(
                lpAddress,
                (*lpElements).lpData,
                core::mem::size_of::<DPADDRESS>(),
            );
            lpAddress = (lpAddress as *mut u8)
                .add(core::mem::size_of::<DPADDRESS>()) as LPVOID;
        }
        dwElements = dwElements.wrapping_sub(1);
        lpElements = lpElements.offset(1);
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlayLobby3Impl_ConnectEx(
    iface: *mut IDirectPlayLobby3,
    dwFlags: DWORD,
    riid: REFIID,
    lplpDP: *mut LPVOID,
    pUnk: *mut IUnknown,
) -> HRESULT {
    let mut This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3(iface);
    return DPL_ConnectEx(This, dwFlags, riid, lplpDP as *mut *mut ::core::ffi::c_void, pUnk);
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_ConnectEx(
    iface: *mut IDirectPlayLobby3A,
    dwFlags: DWORD,
    riid: *const GUID,
    lplpDP: *mut *mut core::ffi::c_void,
    pUnk: *mut IUnknown,
) -> HRESULT {
    let This: *mut IDirectPlayLobbyImpl = impl_from_IDirectPlayLobby3A(iface);
    return DPL_ConnectEx(This, dwFlags, riid, lplpDP, pUnk);
}
unsafe extern "system" fn IDirectPlayLobby3Impl_RegisterApplication(
    iface: *mut IDirectPlayLobby3,
    flags: DWORD,
    appdesc: *mut DPAPPLICATIONDESC,
) -> HRESULT {
    // FIXME(":stub\n");
    DP_OK
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_RegisterApplication(
    iface: *mut IDirectPlayLobby3A,
    flags: DWORD,
    appdesc: *mut DPAPPLICATIONDESC,
) -> HRESULT {
    // FIXME(":stub\n");
    DP_OK
}
unsafe extern "system" fn IDirectPlayLobby3Impl_UnregisterApplication(
    iface: *mut IDirectPlayLobby3,
    flags: DWORD,
    appdesc: REFGUID,
) -> HRESULT {
    // FIXME(":stub\n");
    DP_OK
}
unsafe extern "system" fn IDirectPlayLobby3AImpl_UnregisterApplication(
    iface: *mut IDirectPlayLobby3A,
    flags: DWORD,
    appdesc: REFGUID,
) -> HRESULT {
    // FIXME(":stub\n");
    DP_OK
}
unsafe extern "system" fn IDirectPlayLobby3Impl_WaitForConnectionSettings(
    iface: *mut IDirectPlayLobby3,
    dwFlags: DWORD,
) -> HRESULT {
    let mut hr: HRESULT = DP_OK;
    let mut bStartWait: BOOL = ((dwFlags & DPLWAIT_CANCEL) == 0) as BOOL;

    if DPLAYX_WaitForConnectionSettings(bStartWait) != 0 {
        /* FIXME: What is the correct error return code? */
        hr = DPERR_NOTLOBBIED;
    }

    return hr;
}

unsafe extern "system" fn IDirectPlayLobby3AImpl_WaitForConnectionSettings(
    iface: *mut IDirectPlayLobby3A,
    dwFlags: DWORD,
) -> HRESULT {
    let mut hr: HRESULT = DP_OK;
    let mut bStartWait: BOOL = ((dwFlags & DPLWAIT_CANCEL) == 0) as BOOL;

    TRACE!("(%p)->(0x%08lx)\n", iface, dwFlags);

    if DPLAYX_WaitForConnectionSettings(bStartWait) != 0 {
        /* FIXME: What is the correct error return code? */
        hr = DPERR_NOTLOBBIED;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn dplobby_create(riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut IDirectPlayLobbyImpl = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();
    obj = malloc(core::mem::size_of::<IDirectPlayLobbyImpl>() as usize) as *mut IDirectPlayLobbyImpl;
    if obj.is_null() {
        return DPERR_OUTOFMEMORY;
    }

    (*obj).IDirectPlayLobby3_iface.lpVtbl = &raw const dpl3_vt as *const IDirectPlayLobby3Vtbl;
    (*obj).IDirectPlayLobby3A_iface.lpVtbl = &raw const dpl3A_vt as *const IDirectPlayLobby3Vtbl;
    (*obj).msgtid = 0;
    (*obj).ref_ = 1;

    InitializeCriticalSectionEx(
        &raw mut (*obj).lock,
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );
    (*(*obj).lock.DebugInfo).__bindgen_anon_1.Spare[0] =
        concat!(file!(), ": IDirectPlayLobbyImpl.lock\0").as_ptr() as *const core::ffi::c_char as DWORD_PTR;
    DPQ_INIT!((*obj).msgs);

    hr = IDirectPlayLobby_QueryInterface((&raw mut (*obj).IDirectPlayLobby3_iface).cast(), riid, ppv);
    IDirectPlayLobby_Release((&raw mut (*obj).IDirectPlayLobby3_iface).cast());

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlayLobbyCreateA(
    lpGUIDDSP: *mut GUID,
    lplpDPL: *mut *mut IDirectPlayLobbyA,
    lpUnk: *mut IUnknown,
    lpData: *mut core::ffi::c_void,
    dwDataSize: DWORD,
) -> HRESULT {
    /* Parameter Check: lpGUIDSP, lpUnk & lpData must be NULL. dwDataSize must
     * equal 0. These fields are mostly for future expansion.
     */
    if !lpGUIDDSP.is_null() || !lpData.is_null() || dwDataSize != 0 {
        *lplpDPL = core::ptr::null_mut();
        return DPERR_INVALIDPARAMS;
    }

    if !lpUnk.is_null() {
        *lplpDPL = core::ptr::null_mut();
        ERR!("Bad parameters!\n");
        return CLASS_E_NOAGGREGATION;
    }

    return dplobby_create(
        core::ptr::addr_of!(IID_IDirectPlayLobbyA),
        lplpDPL as *mut *mut core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlayLobbyCreateW(
    lpGUIDDSP: *mut GUID,
    lplpDPL: *mut *mut IDirectPlayLobby,
    lpUnk: *mut IUnknown,
    lpData: LPVOID,
    dwDataSize: DWORD,
) -> HRESULT {
    if !lpGUIDDSP.is_null() || !lpData.is_null() || dwDataSize != 0 {
        *lplpDPL = core::ptr::null_mut();
        ERR!("Bad parameters!\n");
        return DPERR_INVALIDPARAMS;
    }

    if !lpUnk.is_null() {
        *lplpDPL = core::ptr::null_mut();
        ERR!("Bad parameters!\n");
        return CLASS_E_NOAGGREGATION;
    }

    return dplobby_create(
        core::ptr::addr_of!(IID_IDirectPlayLobby) as REFIID,
        lplpDPL as *mut *mut core::ffi::c_void,
    );
}

// COM vtable tables — generated from dplobby.c by vtbl_gen.py
/// dplobby.c:1355 `static const IDirectPlayLobby3Vtbl dpl3A_vt`  (slot order: rust:types_amd64.rs)
pub static dpl3A_vt: IDirectPlayLobby3Vtbl = IDirectPlayLobby3Vtbl {
    QueryInterface: Some(IDirectPlayLobby3AImpl_QueryInterface),
    AddRef: Some(IDirectPlayLobby3AImpl_AddRef),
    Release: Some(IDirectPlayLobby3AImpl_Release),
    Connect: Some(IDirectPlayLobby3AImpl_Connect),
    CreateAddress: Some(IDirectPlayLobby3AImpl_CreateAddress),
    EnumAddress: Some(IDirectPlayLobby3AImpl_EnumAddress),
    EnumAddressTypes: Some(IDirectPlayLobby3AImpl_EnumAddressTypes),
    EnumLocalApplications: Some(IDirectPlayLobby3AImpl_EnumLocalApplications),
    GetConnectionSettings: Some(IDirectPlayLobby3AImpl_GetConnectionSettings),
    ReceiveLobbyMessage: Some(IDirectPlayLobby3AImpl_ReceiveLobbyMessage),
    RunApplication: Some(IDirectPlayLobby3AImpl_RunApplication),
    SendLobbyMessage: Some(IDirectPlayLobby3AImpl_SendLobbyMessage),
    SetConnectionSettings: Some(IDirectPlayLobby3AImpl_SetConnectionSettings),
    SetLobbyMessageEvent: Some(IDirectPlayLobby3AImpl_SetLobbyMessageEvent),
    CreateCompoundAddress: Some(IDirectPlayLobby3AImpl_CreateCompoundAddress),
    ConnectEx: Some(IDirectPlayLobby3AImpl_ConnectEx),
    RegisterApplication: Some(IDirectPlayLobby3AImpl_RegisterApplication),
    UnregisterApplication: Some(IDirectPlayLobby3AImpl_UnregisterApplication),
    WaitForConnectionSettings: Some(IDirectPlayLobby3AImpl_WaitForConnectionSettings),
};

/// dplobby.c:1378 `static const IDirectPlayLobby3Vtbl dpl3_vt`  (slot order: rust:types_amd64.rs)
pub static dpl3_vt: IDirectPlayLobby3Vtbl = IDirectPlayLobby3Vtbl {
    QueryInterface: Some(IDirectPlayLobby3Impl_QueryInterface),
    AddRef: Some(IDirectPlayLobby3Impl_AddRef),
    Release: Some(IDirectPlayLobby3Impl_Release),
    Connect: Some(IDirectPlayLobby3Impl_Connect),
    CreateAddress: Some(IDirectPlayLobby3Impl_CreateAddress),
    EnumAddress: Some(IDirectPlayLobby3Impl_EnumAddress),
    EnumAddressTypes: Some(IDirectPlayLobby3Impl_EnumAddressTypes),
    EnumLocalApplications: Some(IDirectPlayLobby3Impl_EnumLocalApplications),
    GetConnectionSettings: Some(IDirectPlayLobby3Impl_GetConnectionSettings),
    ReceiveLobbyMessage: Some(IDirectPlayLobby3Impl_ReceiveLobbyMessage),
    RunApplication: Some(IDirectPlayLobby3Impl_RunApplication),
    SendLobbyMessage: Some(IDirectPlayLobby3Impl_SendLobbyMessage),
    SetConnectionSettings: Some(IDirectPlayLobby3Impl_SetConnectionSettings),
    SetLobbyMessageEvent: Some(IDirectPlayLobby3Impl_SetLobbyMessageEvent),
    CreateCompoundAddress: Some(IDirectPlayLobby3Impl_CreateCompoundAddress),
    ConnectEx: Some(IDirectPlayLobby3Impl_ConnectEx),
    RegisterApplication: Some(IDirectPlayLobby3Impl_RegisterApplication),
    UnregisterApplication: Some(IDirectPlayLobby3Impl_UnregisterApplication),
    WaitForConnectionSettings: Some(IDirectPlayLobby3Impl_WaitForConnectionSettings),
};
