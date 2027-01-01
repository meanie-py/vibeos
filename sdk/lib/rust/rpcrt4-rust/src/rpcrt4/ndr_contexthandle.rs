use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

static mut context_handle_list: list =
    list {
        next: &raw const context_handle_list as *mut list,
        prev: &raw const context_handle_list as *mut list,
    };

static mut ndr_context_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut ndr_context_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut ndr_context_debug.ProcessLocksList,
            Blink: &raw mut ndr_context_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut ndr_context_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const ndr_context_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

// WINE_DEFAULT_DEBUG_CHANNEL(ole);

pub const NDR_CONTEXT_HANDLE_MAGIC: u32 = 0x4352444e;

pub type Pndr_context_handle = *mut ndr_context_handle;

#[repr(C)]
pub struct context_handle_entry {
    pub entry: list,
    pub magic: DWORD,
    pub handle: RPC_BINDING_HANDLE,
    pub wire_data: ndr_context_handle,
}
pub type Pcontext_handle_entry = *mut context_handle_entry;

// static CRITICAL_SECTION ndr_context_cs;  -- defined by c2rust file-scope data, not emitted here
// context_handle_list, ndr_context_debug: defined by c2rust file-scope data, not emitted here

/// The entry behind a client's context handle, or null when the list doesn't hold it. The caller
/// holds `ndr_context_cs`. DIVERGES from the C, which read the entry's magic through the handle.
unsafe extern "C" fn get_context_entry(CContext: NDR_CCONTEXT) -> *mut context_handle_entry {
    let head = &raw mut context_handle_list;
    let mut entry = (*head).next;
    while entry != head {
        let che = entry.byte_sub(core::mem::offset_of!(context_handle_entry, entry))
            as *mut context_handle_entry;
        if che as NDR_CCONTEXT == CContext {
            return che;
        }
        entry = (*entry).next;
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn context_entry_from_guid(uuid: LPCGUID) -> *mut context_handle_entry {
    let mut che: *mut context_handle_entry = core::ptr::null_mut::<context_handle_entry>();
    che = ((*core::ptr::addr_of_mut!(context_handle_list)).next as *mut u8).offset(
        -(core::mem::offset_of!(context_handle_entry, entry) as isize),
    ) as *mut context_handle_entry;
    while core::ptr::addr_of_mut!((*che).entry) != core::ptr::addr_of_mut!(context_handle_list) {
        if IsEqualGUID!(core::ptr::addr_of!((*che).wire_data.uuid), uuid) != false {
            return che;
        }
        che = (((*che).entry.next) as *mut u8).offset(
            -(core::mem::offset_of!(context_handle_entry, entry) as isize),
        ) as *mut context_handle_entry;
    }
    return core::ptr::null_mut::<context_handle_entry>();
}

#[no_mangle]
pub unsafe extern "system" fn NDRCContextBinding(CContext: NDR_CCONTEXT) -> RPC_BINDING_HANDLE {
    let mut che: *mut context_handle_entry = core::ptr::null_mut();
    let mut handle: RPC_BINDING_HANDLE = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));
    che = get_context_entry(CContext);
    if !che.is_null() {
        handle = (*che).handle;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));

    if handle.is_null() {
        ERR!("invalid handle %p\n", CContext);
        RpcRaiseException((RPC_X_SS_CONTEXT_MISMATCH) as RPC_STATUS);
    }
    return handle;
}

#[no_mangle]
pub unsafe extern "system" fn NDRCContextMarshall(CContext: NDR_CCONTEXT, pBuff: *mut core::ffi::c_void) {
    let mut che: *mut context_handle_entry = core::ptr::null_mut();

    TRACE!("%p %p\n", CContext, pBuff);
    if !CContext.is_null() {
        EnterCriticalSection(&raw mut ndr_context_cs);
        che = get_context_entry(CContext);
        if !che.is_null() {
            memcpy(
                pBuff,
                &raw mut (*che).wire_data as *const core::ffi::c_void,
                core::mem::size_of::<ndr_context_handle>() as usize,
            );
        }
        LeaveCriticalSection(&raw mut ndr_context_cs);
        if che.is_null() {
            RpcRaiseException((RPC_X_SS_CONTEXT_MISMATCH) as RPC_STATUS);
        }
    } else {
        let wire_data: *mut ndr_context_handle = pBuff as *mut ndr_context_handle;
        (*wire_data).attributes = 0;
        (*wire_data).uuid = GUID_NULL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcSmDestroyClientContext(ContextHandle: *mut *mut core::ffi::c_void) -> RPC_STATUS {
    let mut status: RPC_STATUS = (RPC_X_SS_CONTEXT_MISMATCH) as RPC_STATUS;
    let mut che: *mut context_handle_entry = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));
    che = get_context_entry(*ContextHandle);
    *ContextHandle = core::ptr::null_mut();
    if !che.is_null() {
        status = RPC_S_OK;
        list_remove(core::ptr::addr_of_mut!((*che).entry));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));

    if !che.is_null() {
        RpcBindingFree(core::ptr::addr_of_mut!((*che).handle));
        free(che as *mut core::ffi::c_void);
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcSsDestroyClientContext(ContextHandle: *mut *mut core::ffi::c_void) {
    let status: RPC_STATUS = RpcSmDestroyClientContext(ContextHandle);
    if status != RPC_S_OK as RPC_STATUS {
        RpcRaiseException(status);
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcSsDontSerializeContext() {
    // FIXME("stub\n");
}

unsafe extern "C" fn ndr_update_context_handle(
    CContext: *mut NDR_CCONTEXT,
    hBinding: RPC_BINDING_HANDLE,
    chi: *const ndr_context_handle,
) -> RPC_STATUS {
    let mut che: *mut context_handle_entry = core::ptr::null_mut::<context_handle_entry>();

    /* a null UUID means we should free the context handle */
    if IsEqualGUID!(&raw const (*chi).uuid, &raw const GUID_NULL) != false {
        if !(*CContext).is_null() {
            che = get_context_entry(*CContext);
            if che.is_null() {
                return RPC_X_SS_CONTEXT_MISMATCH as RPC_STATUS;
            }
            list_remove(&raw mut (*che).entry);
            RpcBindingFree(&raw mut (*che).handle);
            free(che as *mut ::core::ffi::c_void);
            che = core::ptr::null_mut::<context_handle_entry>();
        }
    }
    /* if there's no existing entry matching the GUID, allocate one */
    else {
        che = context_entry_from_guid(&raw const (*chi).uuid);
        if che.is_null() {
            che = malloc(core::mem::size_of::<context_handle_entry>() as size_t)
                as *mut context_handle_entry;
            if che.is_null() {
                return RPC_X_NO_MEMORY as RPC_STATUS;
            }
            (*che).magic = NDR_CONTEXT_HANDLE_MAGIC as DWORD;
            RpcBindingCopy(hBinding, &raw mut (*che).handle);
            list_add_tail(&raw mut context_handle_list, &raw mut (*che).entry);
            (*che).wire_data = *chi;
        }
    }

    *CContext = che as NDR_CCONTEXT;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NDRCContextUnmarshall(
    CContext: *mut NDR_CCONTEXT,
    hBinding: RPC_BINDING_HANDLE,
    pBuff: *mut core::ffi::c_void,
    DataRepresentation: ULONG,
) {
    let mut status: RPC_STATUS;

    EnterCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));
    status = ndr_update_context_handle(CContext, hBinding, pBuff as *const ndr_context_handle);
    LeaveCriticalSection(core::ptr::addr_of_mut!(ndr_context_cs));
    if status != 0 {
        RpcRaiseException(status);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextMarshall(
    SContext: NDR_SCONTEXT,
    pBuff: *mut core::ffi::c_void,
    userRunDownIn: NDR_RUNDOWN,
) {
    NDRSContextMarshall2(
        I_RpcGetCurrentCallHandle(),
        SContext,
        pBuff,
        userRunDownIn,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextMarshallEx(
    hBinding: RPC_BINDING_HANDLE,
    SContext: NDR_SCONTEXT,
    pBuff: *mut core::ffi::c_void,
    userRunDownIn: NDR_RUNDOWN,
) {
    // WINE_TRACE("(%p %p %p %p)\n", hBinding, SContext, pBuff, userRunDownIn) is omitted: no TRACE! macro is defined in this crate.
    NDRSContextMarshall2(
        hBinding,
        SContext,
        pBuff,
        userRunDownIn,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS as ULONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextMarshall2(
    hBinding: RPC_BINDING_HANDLE,
    SContext: NDR_SCONTEXT,
    pBuff: *mut core::ffi::c_void,
    userRunDownIn: NDR_RUNDOWN,
    CtxGuard: *mut core::ffi::c_void,
    Flags: ULONG,
) {
    let binding: *mut RpcBinding = hBinding as *mut RpcBinding;
    let mut status: RPC_STATUS = 0;
    let ndr: *mut ndr_context_handle = pBuff as *mut ndr_context_handle;

    if (*binding).server == 0 || (*binding).Assoc.is_null() {
        RpcRaiseException((RPC_S_INVALID_BINDING) as RPC_STATUS);
    }

    if !(*SContext).userContext.is_null() {
        status = RpcServerAssoc_UpdateContextHandle(
            (*binding).Assoc as *mut RpcAssoc,
            SContext,
            CtxGuard,
            userRunDownIn,
        );
        if status != RPC_S_OK {
            RpcRaiseException(status);
        }
        (*ndr).attributes = 0;
        RpcContextHandle_GetUuid(SContext, core::ptr::addr_of_mut!((*ndr).uuid));

        RPCRT4_RemoveThreadContextHandle(SContext);
        RpcServerAssoc_ReleaseContextHandle((*binding).Assoc as *mut RpcAssoc, SContext, (TRUE) as BOOL);
    } else {
        if RpcContextHandle_IsGuardCorrect(SContext, CtxGuard) == 0 {
            RpcRaiseException((RPC_X_SS_CONTEXT_MISMATCH) as RPC_STATUS);
        }
        memset(
            ndr as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<ndr_context_handle>(),
        );

        RPCRT4_RemoveThreadContextHandle(SContext);
        /* Note: release the context handle twice in this case to release
         * one ref being kept around for the data and one ref for the
         * unmarshall/marshall sequence */
        if RpcServerAssoc_ReleaseContextHandle((*binding).Assoc as *mut RpcAssoc, SContext, (TRUE) as BOOL) == 0 {
            /* this is to cope with the case of the data not being valid
             * before and so not having a further reference */
            return;
        }
        RpcServerAssoc_ReleaseContextHandle((*binding).Assoc as *mut RpcAssoc, SContext, (FALSE) as BOOL);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextUnmarshall(
    pBuff: *mut ::core::ffi::c_void,
    DataRepresentation: ULONG,
) -> NDR_SCONTEXT {
    return NDRSContextUnmarshall2(
        I_RpcGetCurrentCallHandle(),
        pBuff,
        DataRepresentation,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS as ULONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextUnmarshallEx(
    hBinding: RPC_BINDING_HANDLE,
    pBuff: *mut core::ffi::c_void,
    DataRepresentation: ULONG,
) -> NDR_SCONTEXT {
    return NDRSContextUnmarshall2(
        hBinding,
        pBuff,
        DataRepresentation,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS as ULONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NDRSContextUnmarshall2(
    hBinding: RPC_BINDING_HANDLE,
    pBuff: *mut core::ffi::c_void,
    DataRepresentation: ULONG,
    CtxGuard: *mut core::ffi::c_void,
    Flags: ULONG,
) -> NDR_SCONTEXT {
    let binding: *mut RpcBinding = hBinding as *mut RpcBinding;
    let mut SContext: NDR_SCONTEXT = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;
    let context_ndr: *const ndr_context_handle = pBuff as *const ndr_context_handle;

    if (*binding).server == 0 || (*binding).Assoc.is_null() {
        RpcRaiseException((RPC_S_INVALID_BINDING) as RPC_STATUS);
    }

    if pBuff.is_null()
        || ((*context_ndr).attributes == 0
            && UuidIsNil(&raw const (*context_ndr).uuid as *mut UUID, &raw mut status) != 0)
    {
        status = RpcServerAssoc_AllocateContextHandle(
            (*binding).Assoc as *mut RpcAssoc,
            CtxGuard,
            &raw mut SContext,
        );
    } else {
        if (*context_ndr).attributes != 0 {
            ERR!("non-null attributes 0x%lx\n", (*context_ndr).attributes);
            status = (RPC_X_SS_CONTEXT_MISMATCH) as RPC_STATUS;
        } else {
            status = RpcServerAssoc_FindContextHandle(
                (*binding).Assoc as *mut RpcAssoc,
                &raw const (*context_ndr).uuid,
                CtxGuard,
                Flags,
                &raw mut SContext,
            );
        }
    }

    if status != RPC_S_OK {
        RpcRaiseException(status);
    }

    RPCRT4_PushThreadContextHandle(SContext);
    return SContext;
}
