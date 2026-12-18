use crate::combase::malloc::CoTaskMemAlloc;
use crate::combase::malloc::CoTaskMemFree;
use crate::combase::apartment::apartment_findfromoxid;
use crate::combase::apartment::apartment_findfromtid;
use crate::combase::apartment::apartment_get_mta;
use crate::combase::apartment::apartment_release;
use crate::combase::marshal::marshal_object;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IRemUnknown: GUID = _GUID {
    Data1: 0x131 as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemUnknown {
    pub IRemUnknown_iface: IRemUnknown,
    pub refs: LONG,
}

pub type PRemUnknown = *mut RemUnknown;

unsafe extern "C" fn generate_ipid(m: *mut stub_manager, ipid: *mut IPID) -> HRESULT {
    let mut hr: HRESULT;
    hr = UuidCreate(ipid as *mut UUID) as HRESULT;
    if hr < 0 {
        ERR!("couldn't create IPID for stub manager %p\n", m);
        UuidCreateNil(ipid as *mut UUID);
        return hr;
    }

    (*ipid).Data1 = InterlockedIncrement(&raw mut (*(*m).apt).ipidc as *mut core::ffi::c_long) as core::ffi::c_uint;
    (*ipid).Data2 = if (*(*m).apt).multi_threaded == 0 {
        (*(*m).apt).tid as USHORT
    } else {
        0 as USHORT
    };
    (*ipid).Data3 = GetCurrentProcessId() as USHORT;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_new_ifstub(m: *mut stub_manager, sb: *mut IRpcStubBuffer, iid: *const IID, dest_context: DWORD, dest_context_data: *mut ::core::ffi::c_void, flags: MSHLFLAGS) -> *mut ifstub {
    let mut stub: *mut ifstub;
    let mut hr: HRESULT;

    stub = calloc(1, core::mem::size_of::<ifstub>()) as *mut ifstub;
    if stub.is_null() {
        return core::ptr::null_mut();
    }

    hr = IUnknown_QueryInterface((*m).object, iid, &raw mut (*stub).iface as *mut *mut core::ffi::c_void);
    if hr != S_OK {
        free(stub as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    hr = rpc_create_serverchannel(dest_context, dest_context_data, &raw mut (*stub).chan);
    if hr != S_OK {
        IUnknown_Release((*stub).iface);
        free(stub as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    (*stub).stubbuffer = sb;
    if !sb.is_null() {
        IRpcStubBuffer_AddRef(sb);
    }

    (*stub).flags = flags;
    (*stub).iid = *iid;

    if flags & MSHLFLAGSP_REMUNKNOWN != 0 {
        (*stub).ipid = (*m).oxid_info.ipidRemUnknown;
    } else {
        generate_ipid(m, &raw mut (*stub).ipid);
    }

    EnterCriticalSection(&raw mut (*m).lock);
    list_add_head(&raw mut (*m).ifstubs, &raw mut (*stub).entry);
    if flags & MSHLFLAGS_NORMAL != 0 {
        (*m).norm_refs = (*m).norm_refs.wrapping_add(1);
    }
    LeaveCriticalSection(&raw mut (*m).lock);

    return stub;
}

unsafe extern "C" fn stub_manager_delete_ifstub(m: *mut stub_manager, ifstub: *mut ifstub) {
    WINE_TRACE!("m=%p, m->oid=%s, ipid=%s\n", m, wine_dbgstr_longlong((*m).oid as ULONGLONG), debugstr_guid(&raw mut (*ifstub).ipid));
    list_remove(&raw mut (*ifstub).entry);
    if (*m).disconnected == 0 {
        rpc_unregister_interface(&raw mut (*ifstub).iid, (TRUE) as BOOL);
    }
    if !(*ifstub).stubbuffer.is_null() {
        IRpcStubBuffer_Release((*ifstub).stubbuffer);
    }
    (*(*(*ifstub).iface).lpVtbl)
        .Release
        .unwrap_unchecked()((*ifstub).iface);
    IRpcChannelBuffer_Release((*ifstub).chan);
    free(ifstub as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn stub_manager_ipid_to_ifstub(m: *mut stub_manager, ipid: *const IPID) -> *mut ifstub {
    let mut result: *mut ifstub = core::ptr::null_mut();
    let mut ifstub: *mut ifstub;
    EnterCriticalSection(core::ptr::addr_of_mut!((*m).lock));
    ifstub = ((*m).ifstubs.next as *mut u8).offset(
        -(core::mem::offset_of!(ifstub, entry) as isize),
    ) as *mut ifstub;
    while core::ptr::addr_of_mut!((*ifstub).entry) != core::ptr::addr_of_mut!((*m).ifstubs) {
        if IsEqualGUID!(ipid, core::ptr::addr_of!((*ifstub).ipid)) != false {
            result = ifstub;
            break;
        } else {
            ifstub = ((*ifstub).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(ifstub, entry) as isize),
            ) as *mut ifstub;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*m).lock));
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_find_ifstub(m: *mut stub_manager, iid: *const IID, flags: MSHLFLAGS) -> *mut ifstub {
    let mut result: *mut ifstub = core::ptr::null_mut();
    let mut ifstub: *mut ifstub = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*m).lock));
    ifstub = ((*m).ifstubs.next as *mut u8)
        .sub(core::mem::offset_of!(ifstub, entry)) as *mut ifstub;
    while core::ptr::addr_of_mut!((*ifstub).entry) != core::ptr::addr_of_mut!((*m).ifstubs) {
        if IsEqualIID!(iid, core::ptr::addr_of!((*ifstub).iid)) != 0
            && (*ifstub).flags == flags
        {
            result = ifstub;
            break;
        } else {
            ifstub = ((*ifstub).entry.next as *mut u8)
                .sub(core::mem::offset_of!(ifstub, entry)) as *mut ifstub;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*m).lock));

    return result;
}

unsafe extern "C" fn new_stub_manager(apt: *mut apartment, object: *mut IUnknown) -> *mut stub_manager {
    let mut sm: *mut stub_manager;
    let mut hres: HRESULT;

    if !(!apt.is_null()) {
        ASSERT!("apt");
    }

    sm = calloc(1, core::mem::size_of::<stub_manager>()) as *mut stub_manager;
    if sm.is_null() {
        return core::ptr::null_mut();
    }

    list_init(core::ptr::addr_of_mut!((*sm).ifstubs));

    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*sm).lock), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*sm).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    IUnknown_AddRef(object);
    (*sm).object = object;
    (*sm).apt = apt;

    // start off with 2 references because the stub is in the apartment
    // and the caller will also hold a reference
    (*sm).refs = 2;
    (*sm).weakrefs = 0;

    (*sm).oxid_info.dwPid = GetCurrentProcessId();
    (*sm).oxid_info.dwTid = GetCurrentThreadId();
    // FIXME: this is a hack for marshalling IRemUnknown. In real
    // DCOM, the IPID of the IRemUnknown interface is generated like
    // any other and passed to the OXID resolver which then returns it
    // when queried. We don't have an OXID resolver yet so instead we
    // use a magic IPID reserved for IRemUnknown.
    (*sm).oxid_info.ipidRemUnknown.Data1 = 0xffffffff;
    (*sm).oxid_info.ipidRemUnknown.Data2 = 0xffff;
    (*sm).oxid_info.ipidRemUnknown.Data3 = 0xffff;
    if !(core::mem::size_of_val(&(*sm).oxid_info.ipidRemUnknown.Data4) == core::mem::size_of_val(&(*apt).oxid)) {
        ASSERT!("sizeof(sm->oxid_info.ipidRemUnknown.Data4) == sizeof(apt->oxid)");
    }
    memcpy(((*sm).oxid_info.ipidRemUnknown.Data4.as_mut_ptr()).cast(), (core::ptr::addr_of_mut!((*apt).oxid)).cast_const().cast(), core::mem::size_of::<OXID>());
    (*sm).oxid_info.dwAuthnHint = RPC_C_AUTHN_LEVEL_NONE;
    (*sm).oxid_info.psa = core::ptr::null_mut(); // FIXME

    // Yes, that's right, this starts at zero. that's zero EXTERNAL
    // refs, i.e., nobody has unmarshalled anything yet. We can't have
    // negative refs because the stub manager cannot be explicitly
    // killed, it has to die by somebody unmarshalling then releasing
    // the marshalled ifptr.
    (*sm).extrefs = 0;
    (*sm).disconnected = (FALSE as i32);

    hres = IUnknown_QueryInterface(object, &IID_IExternalConnection, core::ptr::addr_of_mut!((*sm).extern_conn) as *mut *mut core::ffi::c_void);
    if ((hres) < 0) {
        (*sm).extern_conn = core::ptr::null_mut();
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    (*sm).oid = (*apt).oidc;
    (*apt).oidc += 1;
    list_add_head(core::ptr::addr_of_mut!((*apt).stubmgrs), core::ptr::addr_of_mut!((*sm).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));

    return sm;
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_disconnect(m: *mut stub_manager) {
    let mut ifstub: *mut ifstub = core::ptr::null_mut::<ifstub>();
    EnterCriticalSection(core::ptr::addr_of_mut!((*m).lock));
    if (*m).disconnected == 0 {
        ifstub = ((*m).ifstubs.next as *mut u8).offset(
            -(core::mem::offset_of!(ifstub, entry) as isize),
        ) as *mut ifstub;
        while core::ptr::addr_of_mut!((*ifstub).entry) != core::ptr::addr_of_mut!((*m).ifstubs) {
            rpc_unregister_interface(core::ptr::addr_of_mut!((*ifstub).iid), (FALSE) as BOOL);
            ifstub = ((*ifstub).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(ifstub, entry) as isize),
            ) as *mut ifstub;
        }
        (*m).disconnected = (TRUE as i32);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*m).lock));
}

unsafe extern "C" fn stub_manager_delete(m: *mut stub_manager) {
    let mut cursor: *mut list;

    /* release every ifstub */
    loop {
        cursor = list_head(&raw mut (*m).ifstubs);
        if cursor.is_null() {
            break;
        }
        let ifstub: *mut ifstub = (cursor as *mut u8).offset(
            -(core::mem::offset_of!(ifstub, entry) as isize),
        ) as *mut ifstub;
        stub_manager_delete_ifstub(m, ifstub);
    }

    if !(*m).extern_conn.is_null() {
        IExternalConnection_Release((*m).extern_conn);
    }

    CoTaskMemFree((*m).oxid_info.psa as LPVOID);

    /* Some broken apps crash in object destructors. We have a test showing
     * that on winxp+ those crashes are caught and ignored. */
    // C: __TRY { IUnknown_Release } __EXCEPT_PAGE_FAULT { ERR }. A real catch: the old
    // DUMMY_PSEH shape ran the release unguarded and the handler was dead.
    let object = (*m).object;
    if ntdll_sys::seh::page_fault_catch(|| {
        IUnknown_Release(object);
    }) {
        ERR!("Got page fault when releasing stub!\n");
    }

    (*(*m).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(&raw mut (*m).lock);

    free(m as *mut core::ffi::c_void);
}
unsafe extern "C" fn stub_manager_int_addref(m: *mut stub_manager) -> ULONG {
    let refs: ULONG;
    EnterCriticalSection(core::ptr::addr_of_mut!((*(*m).apt).cs));
    (*m).refs = (*m).refs.wrapping_add(1);
    refs = (*m).refs;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*m).apt).cs));

    refs
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_int_release(m: *mut stub_manager) -> ULONG {
    let mut refs: ULONG;
    let apt: *mut apartment = (*m).apt;

    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    (*m).refs = (*m).refs.wrapping_sub(1);
    refs = (*m).refs;

    /* remove from apartment so no other thread can access it... */
    if refs == 0 {
        list_remove(core::ptr::addr_of_mut!((*m).entry));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));

    /* ... so now we can delete it without being inside the apartment critsec */
    if refs == 0 {
        stub_manager_delete(m);
    }

    refs
}
#[no_mangle]
pub unsafe extern "C" fn get_stub_manager_from_object(apt: *mut apartment, obj: *mut IUnknown, alloc: BOOL) -> *mut stub_manager {
    let mut result: *mut stub_manager = core::ptr::null_mut();
    let mut m: *mut stub_manager;
    let mut object: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(obj, &raw const IID_IUnknown, &raw mut object as *mut *mut core::ffi::c_void);
    if hres < 0 {
        ERR!("QueryInterface(IID_IUnknown failed): %#lx\n", hres);
        return core::ptr::null_mut();
    }

    EnterCriticalSection(&raw mut (*apt).cs);
    m = CONTAINING_RECORD!((*apt).stubmgrs.next, stub_manager, entry);
    while &raw mut (*m).entry != &raw mut (*apt).stubmgrs {
        if (*m).object == object {
            result = m;
            stub_manager_int_addref(result);
            break;
        } else {
            m = CONTAINING_RECORD!((*m).entry.next, stub_manager, entry);
        }
    }
    LeaveCriticalSection(&raw mut (*apt).cs);

    if !result.is_null() {
    } else if alloc != 0 {
        result = new_stub_manager(apt, object);
    } else {
    }

    IUnknown_Release(object);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn get_stub_manager(apt: *mut apartment, oid: OID) -> *mut stub_manager {
    let mut result: *mut stub_manager = core::ptr::null_mut();
    let mut m: *mut stub_manager;

    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    m = ((*apt).stubmgrs.next as *mut u8).offset(
        -(core::mem::offset_of!(stub_manager, entry) as isize),
    ) as *mut stub_manager;
    while core::ptr::addr_of_mut!((*m).entry) != core::ptr::addr_of_mut!((*apt).stubmgrs) {
        if (*m).oid == oid {
            result = m;
            stub_manager_int_addref(result);
            break;
        }
        m = ((*m).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(stub_manager, entry) as isize),
        ) as *mut stub_manager;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));

    if !result.is_null() {
        TRACE!("found %p for oid %s\n", result, wine_dbgstr_longlong(oid));
    } else {
        TRACE!("not found for oid %s\n", wine_dbgstr_longlong(oid));
    }

    result
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_ext_addref(m: *mut stub_manager, mut refs: ULONG, tableweak: BOOL) -> ULONG {
    let first_extern_ref: BOOL;
    let mut rc: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!((*m).lock));

    first_extern_ref = (refs != 0 && (*m).extrefs == 0) as i32;

    /* make sure we don't overflow extrefs */
    refs = min!(refs, (ULONG_MAX - 1 - (*m).extrefs));
    (*m).extrefs = (*m).extrefs.wrapping_add(refs);
    rc = (*m).extrefs;

    if tableweak != 0 {
        (*m).weakrefs = (*m).weakrefs.wrapping_add(1);
        rc = rc.wrapping_add((*m).weakrefs);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*m).lock));

    /*
     * NOTE: According to tests, creating a stub causes two AddConnection calls followed by
     * one ReleaseConnection call (with fLastReleaseCloses=FALSE).
     */
    if first_extern_ref != 0 && !(*m).extern_conn.is_null() {
        IExternalConnection_AddConnection((*m).extern_conn, EXTCONN_STRONG, 0);
    }

    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_ext_release(m: *mut stub_manager, mut refs: ULONG, tableweak: BOOL, last_unlock_releases: BOOL) -> ULONG {
    let mut last_extern_ref: BOOL;
    let mut rc: ULONG;

    EnterCriticalSection(&raw mut (*m).lock);

    refs = if refs < (*m).extrefs { refs } else { (*m).extrefs };
    (*m).extrefs = (*m).extrefs.wrapping_sub(refs);
    rc = (*m).extrefs;

    if tableweak != 0 {
        (*m).weakrefs = (*m).weakrefs.wrapping_sub(1);
    }
    if last_unlock_releases == 0 {
        rc = rc.wrapping_add((*m).weakrefs);
    }

    last_extern_ref = (refs != 0 && (*m).extrefs == 0) as BOOL;

    LeaveCriticalSection(&raw mut (*m).lock);

    if last_extern_ref != 0 && !(*m).extern_conn.is_null() {
        IExternalConnection_ReleaseConnection(
            (*m).extern_conn,
            EXTCONN_STRONG,
            0,
            last_unlock_releases,
        );
    }

    if rc == 0 {
        if !((*m).extern_conn != core::ptr::null_mut() && last_unlock_releases != 0 && (*m).weakrefs != 0) {
            stub_manager_int_release(m);
        }
    }

    rc
}

unsafe extern "C" fn get_stub_manager_from_ipid(apt: *mut apartment, ipid: *const IPID, ifstub: *mut *mut ifstub) -> *mut stub_manager {
    let mut result: *mut stub_manager = core::ptr::null_mut();
    let mut m: *mut stub_manager;
    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    m = ((*apt).stubmgrs.next as *mut u8).offset(-(core::mem::offset_of!(stub_manager, entry) as isize)) as *mut stub_manager;
    while core::ptr::addr_of_mut!((*m).entry) != core::ptr::addr_of_mut!((*apt).stubmgrs) {
        *ifstub = stub_manager_ipid_to_ifstub(m, ipid);
        if !(*ifstub).is_null() {
            result = m;
            stub_manager_int_addref(result);
            break;
        } else {
            m = ((*m).entry.next as *mut u8).offset(-(core::mem::offset_of!(stub_manager, entry) as isize)) as *mut stub_manager;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    if !result.is_null() {
        TRACE!("found %p for ipid %s\n", result, debugstr_guid(ipid));
    } else {
        ERR!("not found for ipid %s\n", debugstr_guid(ipid));
    }
    return result;
}

unsafe extern "C" fn ipid_to_ifstub(
    ipid: *const IPID,
    stub_apt: *mut *mut apartment,
    stubmgr_ret: *mut *mut stub_manager,
    ifstub: *mut *mut ifstub,
) -> HRESULT {
    if (*ipid).Data2 as i32 == 0xffff {
        *stub_apt = apartment_findfromoxid(*((*ipid).Data4.as_ptr() as *const OXID));
    } else if (*ipid).Data2 == 0 && ((*ipid).Data3 as u16) == (GetCurrentProcessId() as u16) {
        *stub_apt = apartment_get_mta();
    } else {
        *stub_apt = apartment_findfromtid((*ipid).Data2 as DWORD);
    }
    if (*stub_apt).is_null() {
        WINE_TRACE!("Couldn't find apartment corresponding to TID 0x%04x, PID 0x%04x\n", (*ipid).Data2 as i32, (*ipid).Data3 as i32);
        return RPC_E_INVALID_OBJECT;
    }
    *stubmgr_ret = get_stub_manager_from_ipid(*stub_apt, ipid, ifstub);
    if (*stubmgr_ret).is_null() {
        apartment_release(*stub_apt);
        *stub_apt = core::ptr::null_mut();
        return RPC_E_INVALID_OBJECT;
    }
    S_OK
}

unsafe extern "C" fn ipid_to_stub_manager(
    ipid: *const IPID,
    stub_apt: *mut *mut apartment,
    stub: *mut *mut stub_manager,
) -> HRESULT {
    let mut ifstub: *mut ifstub = core::ptr::null_mut::<ifstub>();
    ipid_to_ifstub(ipid, stub_apt, stub, core::ptr::addr_of_mut!(ifstub))
}
#[no_mangle]
pub unsafe extern "C" fn ipid_get_dispatch_params(ipid: *const IPID, stub_apt: *mut *mut apartment, manager: *mut *mut stub_manager, stub: *mut *mut IRpcStubBuffer, chan: *mut *mut IRpcChannelBuffer, iid: *mut IID, iface: *mut *mut IUnknown) -> HRESULT {
    let mut stubmgr: *mut stub_manager = core::ptr::null_mut();
    let mut ifstub: *mut ifstub = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = ipid_to_ifstub(ipid, &mut apt, &mut stubmgr, &mut ifstub);
    if hr != S_OK {
        return RPC_E_DISCONNECTED;
    }

    *stub = (*ifstub).stubbuffer;
    IRpcStubBuffer_AddRef(*stub);
    *chan = (*ifstub).chan;
    IRpcChannelBuffer_AddRef(*chan);
    *stub_apt = apt;
    *iid = (*ifstub).iid;
    *iface = (*ifstub).iface;

    if !manager.is_null() {
        *manager = stubmgr;
    } else {
        stub_manager_int_release(stubmgr);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ipid_get_dest_context(ipid: *const IPID, dest_context: *mut MSHCTX, dest_context_data: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut stubmgr: *mut stub_manager = ::core::ptr::null_mut::<stub_manager>();
    let mut ifstub: *mut ifstub = ::core::ptr::null_mut::<ifstub>();
    let mut apt: *mut apartment = ::core::ptr::null_mut::<apartment>();
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut hr: HRESULT;
    let mut ctx: DWORD = 0;

    hr = ipid_to_ifstub(ipid, &raw mut apt, &raw mut stubmgr, &raw mut ifstub);
    if hr != S_OK {
        return RPC_E_DISCONNECTED;
    }

    hr = IRpcChannelBuffer_GetDestCtx((*ifstub).chan, &raw mut ctx, &raw mut data);
    if hr >= 0 {
        *dest_context = ctx as MSHCTX;
        *dest_context_data = data;
    }

    stub_manager_int_release(stubmgr);
    apartment_release(apt);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_notify_unmarshal(m: *mut stub_manager, ipid: *const IPID) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut ifstub: *mut ifstub;

    ifstub = stub_manager_ipid_to_ifstub(m, ipid);
    if ifstub.is_null() {
        ERR!("attempted unmarshal of unknown IPID %s\n", debugstr_guid(ipid));
        return (FALSE) as BOOL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*m).lock));

    /* track normal marshals so we can enforce rules whilst in-process */
    if (*ifstub).flags & MSHLFLAGS_NORMAL != 0 {
        if (*m).norm_refs != 0 {
            (*m).norm_refs -= 1;
        } else {
            ERR!("attempted invalid normal unmarshal, norm_refs is zero\n");
            ret = (FALSE) as BOOL;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*m).lock));

    ret
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_release_marshal_data(m: *mut stub_manager, mut refs: ULONG, ipid: *const IPID, tableweak: BOOL) {
    let mut ifstub: *mut ifstub;

    ifstub = stub_manager_ipid_to_ifstub(m, ipid);
    if ifstub.is_null() {
        return;
    }

    if (*ifstub).flags & MSHLFLAGS_TABLEWEAK != 0 {
        refs = 0;
    } else if (*ifstub).flags & MSHLFLAGS_TABLESTRONG != 0 {
        refs = 1;
    }

    stub_manager_ext_release(m, refs, tableweak, (tableweak == 0) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn stub_manager_is_table_marshaled(m: *mut stub_manager, ipid: *const IPID) -> BOOL {
    let ifstub: *mut ifstub = stub_manager_ipid_to_ifstub(m, ipid);

    if !(!ifstub.is_null()) {
        assert!(!ifstub.is_null());
    }

    return ((*ifstub).flags & (MSHLFLAGS_TABLESTRONG | MSHLFLAGS_TABLEWEAK)) as BOOL;
}

unsafe extern "C" fn impl_from_IRemUnknown(iface: *mut IRemUnknown) -> *mut RemUnknown {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(RemUnknown, IRemUnknown_iface) as ULONG_PTR,
    ) as *mut RemUnknown;
}

unsafe extern "C" fn RemUnknown_Construct(ppRemUnknown: *mut *mut IRemUnknown) -> HRESULT {
    let object: *mut RemUnknown = malloc(core::mem::size_of::<RemUnknown>()) as *mut RemUnknown;

    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IRemUnknown_iface.lpVtbl = &raw const RemUnknown_Vtbl;
    (*object).refs = 1;

    *ppRemUnknown = &raw mut (*object).IRemUnknown_iface;
    return S_OK;
}

unsafe extern "system" fn RemUnknown_QueryInterface(iface: *mut IRemUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IRemUnknown) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
        IRemUnknown_AddRef(iface);
        return S_OK;
    }

    if IsEqualIID!(riid, &raw const IID_IExternalConnection) == 0 {
        FIXME!("No interface for iid %s\n", debugstr_guid(riid));
    }

    *ppv = core::ptr::null_mut();
    E_NOINTERFACE
}

unsafe extern "system" fn RemUnknown_AddRef(iface: *mut IRemUnknown) -> ULONG {
    let mut refs: ULONG;
    let remunk: *mut RemUnknown = impl_from_IRemUnknown(iface);

    refs = InterlockedIncrement(core::ptr::addr_of_mut!((*remunk).refs) as *mut LONG) as ULONG;

    return refs;
}

unsafe extern "system" fn RemUnknown_Release(iface: *mut IRemUnknown) -> ULONG {
    let mut refs: ULONG;
    let remunk: *mut RemUnknown = impl_from_IRemUnknown(iface);

    refs = InterlockedDecrement(&raw mut (*remunk).refs) as ULONG;
    if refs == 0 {
        free(remunk as *mut core::ffi::c_void);
    }

    return refs;
}
unsafe extern "system" fn RemUnknown_RemQueryInterface(
    iface: *mut IRemUnknown,
    ripid: REFIPID,
    cRefs: ULONG,
    cIids: USHORT,
    iids: *mut IID,
    ppQIResults: *mut *mut REMQIRESULT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: USHORT;
    let mut successful_qis: USHORT = 0;
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut stubmgr: *mut stub_manager = core::ptr::null_mut();
    let mut ifstub: *mut ifstub = core::ptr::null_mut();
    let mut dest_context: DWORD = 0;
    let mut dest_context_data: *mut core::ffi::c_void = core::ptr::null_mut();

    hr = ipid_to_ifstub(
        ripid,
        &mut apt,
        &mut stubmgr,
        &mut ifstub,
    );
    if hr != S_OK {
        return hr;
    }

    IRpcChannelBuffer_GetDestCtx(
        (*ifstub).chan,
        &mut dest_context,
        &mut dest_context_data,
    );

    *ppQIResults = CoTaskMemAlloc(
        (core::mem::size_of::<REMQIRESULT>() as SIZE_T).wrapping_mul(cIids as SIZE_T),
    ) as *mut REMQIRESULT;

    i = 0;
    while i < cIids {
        let hrobj: HRESULT = marshal_object(
            apt,
            &mut (*(*ppQIResults).offset(i as isize)).std,
            iids.offset(i as isize),
            (*stubmgr).object,
            dest_context,
            dest_context_data,
            MSHLFLAGS_NORMAL,
        );
        if hrobj == S_OK {
            successful_qis = successful_qis.wrapping_add(1);
        }
        (*(*ppQIResults).offset(i as isize)).hResult = hrobj;
        i = i.wrapping_add(1);
    }

    stub_manager_int_release(stubmgr);
    apartment_release(apt);

    if successful_qis == cIids {
        return S_OK;
    } else if successful_qis == 0 {
        return E_NOINTERFACE;
    } else {
        return S_FALSE;
    }
}
unsafe extern "system" fn RemUnknown_RemAddRef(
    iface: *mut IRemUnknown,
    cInterfaceRefs: USHORT,
    InterfaceRefs: *mut REMINTERFACEREF,
    pResults: *mut HRESULT,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut i: USHORT;

    i = 0;
    while i < cInterfaceRefs {
        let mut apt: *mut apartment = core::ptr::null_mut();
        let mut stubmgr: *mut stub_manager = core::ptr::null_mut();

        *pResults.offset(i as isize) = ipid_to_stub_manager(
            core::ptr::addr_of!((*InterfaceRefs.offset(i as isize)).ipid),
            &mut apt,
            &mut stubmgr,
        );
        if *pResults.offset(i as isize) != S_OK {
            hr = S_FALSE;
            i = i.wrapping_add(1);
            continue;
        }

        stub_manager_ext_addref(
            stubmgr,
            (*InterfaceRefs.offset(i as isize)).cPublicRefs,
            (FALSE) as BOOL,
        );
        if (*InterfaceRefs.offset(i as isize)).cPrivateRefs != 0 {
            ERR!(
                "Adding %ld refs securely not implemented\n",
                (*InterfaceRefs.offset(i as isize)).cPrivateRefs
            );
        }

        stub_manager_int_release(stubmgr);
        apartment_release(apt);

        i = i.wrapping_add(1);
    }

    hr
}
unsafe extern "system" fn RemUnknown_RemRelease(
    iface: *mut IRemUnknown,
    cInterfaceRefs: USHORT,
    InterfaceRefs: *mut REMINTERFACEREF,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut i: USHORT;

    i = 0;
    while i < cInterfaceRefs {
        let mut apt: *mut apartment = core::ptr::null_mut();
        let mut stubmgr: *mut stub_manager = core::ptr::null_mut();

        hr = ipid_to_stub_manager(
            core::ptr::addr_of_mut!((*InterfaceRefs.offset(i as isize)).ipid),
            &mut apt,
            &mut stubmgr,
        );
        if hr != S_OK {
            hr = E_INVALIDARG;
            break;
        }

        stub_manager_ext_release(
            stubmgr,
            (*InterfaceRefs.offset(i as isize)).cPublicRefs,
            (FALSE) as BOOL,
            (TRUE) as BOOL,
        );
        if (*InterfaceRefs.offset(i as isize)).cPrivateRefs != 0 {
            FIXME!(
                "Releasing %ld refs securely not implemented\n",
                (*InterfaceRefs.offset(i as isize)).cPrivateRefs
            );
        }

        stub_manager_int_release(stubmgr);
        apartment_release(apt);

        i = i.wrapping_add(1);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn start_apartment_remote_unknown(apt: *mut apartment) -> HRESULT {
    let mut pRemUnknown: *mut IRemUnknown = core::ptr::null_mut::<IRemUnknown>();
    let mut hr: HRESULT = S_OK;
    EnterCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    if (*apt).remunk_exported == 0 {
        hr = RemUnknown_Construct(core::ptr::addr_of_mut!(pRemUnknown));
        if hr == S_OK {
            let mut stdobjref: STDOBJREF = core::mem::zeroed();
            hr = marshal_object(
                apt,
                core::ptr::addr_of_mut!(stdobjref),
                core::ptr::addr_of!(IID_IRemUnknown),
                pRemUnknown as *mut IUnknown,
                (MSHCTX_DIFFERENTMACHINE) as DWORD,
                core::ptr::null_mut(),
                MSHLFLAGS_NORMAL | MSHLFLAGSP_REMUNKNOWN,
            );
            IRemUnknown_Release(pRemUnknown);
            if hr == S_OK {
                (*apt).remunk_exported = (TRUE as i32);
            }
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*apt).cs));
    return hr;
}

// COM vtable tables — generated from stubmanager.c by vtbl_gen.py
/// stubmanager.c:827 `static const IRemUnknownVtbl RemUnknown_Vtbl`  (slot order: rust:types_amd64.rs)
pub static RemUnknown_Vtbl: IRemUnknownVtbl = IRemUnknownVtbl {
    QueryInterface: Some(RemUnknown_QueryInterface),
    AddRef: Some(RemUnknown_AddRef),
    Release: Some(RemUnknown_Release),
    RemQueryInterface: Some(RemUnknown_RemQueryInterface),
    RemAddRef: Some(RemUnknown_RemAddRef),
    RemRelease: Some(RemUnknown_RemRelease),
};
