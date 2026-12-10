use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// #define COBJMACROS: no Rust equivalent needed (C-only macro switch).
// WINE_DEFAULT_DEBUG_CHANNEL(dpvoice): debug channel declaration, no Rust equivalent emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IDirectPlayVoiceServerImpl {
    pub IDirectPlayVoiceServer_iface: IDirectPlayVoiceServer,
    pub ref_: LONG,
}

pub type PIDirectPlayVoiceServerImpl = *mut IDirectPlayVoiceServerImpl;
#[no_mangle]
pub unsafe extern "C" fn DPVOICE_GetCompressionTypes(pData: *mut DVCOMPRESSIONINFO, pdwDataSize: *mut DWORD, pdwNumElements: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    static mut pcm_type: DVCOMPRESSIONINFO = DVCOMPRESSIONINFO {
        dwSize: 80,
        guidType: _GUID {
            Data1: 0x8de12fd4,
            Data2: 0x7cb3,
            Data3: 0x48ce,
            Data4: [
                0xa7,
                0xe8,
                0x9c,
                0x47,
                0xa2,
                0x2e,
                0x8a,
                0xc5,
            ],
        },
        lpszName: core::ptr::null_mut(),
        lpszDescription: core::ptr::null_mut(),
        dwFlags: 0,
        dwMaxBitsPerSecond: 64000,
    };
    static mut pcm_name: [WCHAR; 17] = [
    0x004Du16, 0x0053, 0x002D, 0x0050, 0x0043, 0x004D, 0x0020, 0x0036, 0x0034, 0x0020,
    0x006B, 0x0062, 0x0069, 0x0074, 0x002F, 0x0073, 0x0000,
];

    let mut ret: HRESULT;
    let mut string_loc: LPWSTR;

    if pdwDataSize.is_null() || pdwNumElements.is_null() {
        return DVERR_INVALIDPOINTER;
    }

    if dwFlags != 0 {
        return DVERR_INVALIDFLAGS;
    }

    *pdwNumElements = 1;

    if ((*pdwDataSize) as usize)
        < (core::mem::size_of::<DVCOMPRESSIONINFO>() + core::mem::size_of::<[WCHAR; 17]>())
    {
        ret = DVERR_BUFFERTOOSMALL;
    } else if pData.is_null() {
        ret = DVERR_INVALIDPOINTER;
    } else {
        string_loc = (pData as *mut u8).add(core::mem::size_of::<DVCOMPRESSIONINFO>()) as LPWSTR;
        memcpy(
            pData as *mut core::ffi::c_void,
            core::ptr::addr_of!(pcm_type) as *const core::ffi::c_void,
            core::mem::size_of::<DVCOMPRESSIONINFO>(),
        );
        memcpy(
            string_loc as *mut core::ffi::c_void,
            core::ptr::addr_of!(pcm_name) as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 17]>(),
        );
        (*pData).lpszName = string_loc;
        ret = DV_OK;
    }

    *pdwDataSize = (core::mem::size_of::<DVCOMPRESSIONINFO>() + core::mem::size_of::<[WCHAR; 17]>()) as DWORD;
    return ret;
}

unsafe extern "C" fn impl_from_IDirectPlayVoiceServer(
    mut iface: *mut IDirectPlayVoiceServer,
) -> *mut IDirectPlayVoiceServerImpl {
    return (iface as *mut u8).sub(
        core::mem::offset_of!(IDirectPlayVoiceServerImpl, IDirectPlayVoiceServer_iface),
    ) as *mut IDirectPlayVoiceServerImpl;
}

unsafe extern "system" fn dpvserver_QueryInterface(iface: *mut IDirectPlayVoiceServer, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlayVoiceServer)) != false {
        IUnknown_AddRef((iface).cast());
        *ppv = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", iface, debugstr_guid(riid), ppv);
    return E_NOINTERFACE;
}

unsafe extern "system" fn dpvserver_AddRef(iface: *mut IDirectPlayVoiceServer) -> ULONG {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    TRACE!("(%p) ref=%lu\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn dpvserver_Release(iface: *mut IDirectPlayVoiceServer) -> ULONG {
    let This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        HeapFree(GetProcessHeap(), 0, This as PVOID);
    }
    return ref_;
}

unsafe extern "system" fn dpvserver_Initialize(iface: *mut IDirectPlayVoiceServer, lpVoid: *mut IUnknown, pMessageHandler: PDVMESSAGEHANDLER, pUserContext: *mut ::core::ffi::c_void, lpdwMessageMask: *mut DWORD, dwMessageMaskElements: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %p %p %p %p %ld\n", This, lpVoid, pMessageHandler, pUserContext, lpdwMessageMask, dwMessageMaskElements);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_StartSession(iface: *mut IDirectPlayVoiceServer, pSessionDesc: PDVSESSIONDESC, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    FIXME!("%p %p %ld\n", This, pSessionDesc, dwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_StopSession(
    iface: *mut IDirectPlayVoiceServer,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %ld\n", This, dwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_GetSessionDesc(iface: *mut IDirectPlayVoiceServer, pvSessionDesc: PDVSESSIONDESC) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %p\n", This, pvSessionDesc);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_SetSessionDesc(iface: *mut IDirectPlayVoiceServer, pSessionDesc: PDVSESSIONDESC) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %p\n", This, pSessionDesc);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_GetCaps(
    iface: *mut IDirectPlayVoiceServer,
    pDVCaps: PDVCAPS,
) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %p\n", This, pDVCaps);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_GetCompressionTypes(
    iface: *mut IDirectPlayVoiceServer,
    pData: *mut core::ffi::c_void,
    pdwDataSize: *mut DWORD,
    pdwNumElements: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %p %p %p %ld semi-stub\n", This, pData, pdwDataSize, pdwNumElements, dwFlags);
    return DPVOICE_GetCompressionTypes(
        pData as *mut DVCOMPRESSIONINFO,
        pdwDataSize,
        pdwNumElements,
        dwFlags,
    );
}

unsafe extern "system" fn dpvserver_SetTransmitTargets(iface: *mut IDirectPlayVoiceServer, dvSource: DVID, pdvIDTargets: PDVID, dwNumTargets: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    WINE_FIXME!("%p %ld %p %ld %ld\n", This, dvSource, pdvIDTargets, dwNumTargets, dwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_GetTransmitTargets(iface: *mut IDirectPlayVoiceServer, dvSource: DVID, pdvIDTargets: PDVID, pdwNumTargets: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn dpvserver_SetNotifyMask(iface: *mut IDirectPlayVoiceServer, pdwMessageMask: *mut DWORD, dwMessageMaskElements: DWORD) -> HRESULT {
    let This: *mut IDirectPlayVoiceServerImpl = impl_from_IDirectPlayVoiceServer(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn DPVOICE_CreateDirectPlayVoiceServer(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut server: *mut IDirectPlayVoiceServerImpl;
    let mut ret: HRESULT;

    *ppobj = core::ptr::null_mut();

    server = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<IDirectPlayVoiceServerImpl>() as SIZE_T,
    ) as *mut IDirectPlayVoiceServerImpl;
    if server.is_null() {
        return E_OUTOFMEMORY;
    }

    (*server).IDirectPlayVoiceServer_iface.lpVtbl =
        &raw const DirectPlayVoiceServer_Vtbl as *const IDirectPlayVoiceServerVtbl;
    (*server).ref_ = 1 as LONG;

    ret = IDirectPlayVoiceServer_QueryInterface(
        &raw mut (*server).IDirectPlayVoiceServer_iface,
        riid,
        ppobj as *mut LPVOID,
    );
    IDirectPlayVoiceServer_Release(&raw mut (*server).IDirectPlayVoiceServer_iface);

    return ret;
}

// COM vtable tables — generated from server.c by vtbl_gen.py
/// server.c:196 `static const IDirectPlayVoiceServerVtbl DirectPlayVoiceServer_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlayVoiceServer_Vtbl: IDirectPlayVoiceServerVtbl = IDirectPlayVoiceServerVtbl {
    QueryInterface: Some(dpvserver_QueryInterface),
    AddRef: Some(dpvserver_AddRef),
    Release: Some(dpvserver_Release),
    Initialize: Some(dpvserver_Initialize),
    StartSession: Some(dpvserver_StartSession),
    StopSession: Some(dpvserver_StopSession),
    GetSessionDesc: Some(dpvserver_GetSessionDesc),
    SetSessionDesc: Some(dpvserver_SetSessionDesc),
    GetCaps: Some(dpvserver_GetCaps),
    GetCompressionTypes: Some(dpvserver_GetCompressionTypes),
    SetTransmitTargets: Some(dpvserver_SetTransmitTargets),
    GetTransmitTargets: Some(dpvserver_GetTransmitTargets),
    SetNotifyMask: Some(dpvserver_SetNotifyMask),
};
