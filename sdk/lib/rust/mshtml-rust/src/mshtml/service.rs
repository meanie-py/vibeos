use ntdll_sys::nt::*;
use crate::prelude::__WINE_DBCL_FIXME;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static __wine_dbch___default: *mut core::ffi::c_void;
    fn ros_dbg_log( dbcl: u32, dbch: *mut core::ffi::c_void, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: i32, fmt: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct UndoManager {
    pub IOleUndoManager_iface: IOleUndoManager,
    pub r#ref: LONG,
}

pub type PUndoManager = *mut UndoManager;

#[repr(C)]
pub struct editsvcs {
    pub IHTMLEditServices_iface: IHTMLEditServices,
    pub r#ref: LONG,
}


unsafe extern "system" fn OleUndoManager_QueryInterface(iface: *mut IOleUndoManager, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);

    if IsEqualGUID(riid, &raw const IID_IUnknown) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/service.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"OleUndoManager_QueryInterface\0" as *const u8 as *const core::ffi::c_char,
                37 as core::ffi::c_int,
                b"(%p)->(IID_IUnknown %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IOleUndoManager_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IOleUndoManager) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/service.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"OleUndoManager_QueryInterface\0" as *const u8 as *const core::ffi::c_char,
                40 as core::ffi::c_int,
                b"(%p)->(IID_IOleUndoManager %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IOleUndoManager_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/service.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"OleUndoManager_QueryInterface\0" as *const u8 as *const core::ffi::c_char,
                44 as core::ffi::c_int,
                b"(%p)->(%s %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                debugstr_guid(riid as *const _GUID),
                ppv,
            );
        }
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn OleUndoManager_AddRef(iface: *mut IOleUndoManager) -> ULONG {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_TRACE as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"OleUndoManager_AddRef\0" as *const u8 as *const core::ffi::c_char,
            57 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn OleUndoManager_Release(iface: *mut IOleUndoManager) -> ULONG {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn OleUndoManager_Open(iface: *mut IOleUndoManager, pPUU: *mut IOleParentUndoUnit) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    let _ = (This, pPUU);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_Close(
    mut iface: *mut IOleUndoManager,
    mut pPUU: *mut IOleParentUndoUnit,
    mut fCommit: BOOL,
) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_Add(iface: *mut IOleUndoManager, pUU: *mut IOleUndoUnit) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    if (*(__wine_dbch___default as *mut __wine_debug_channel)).flags as i32
        & (1i32 << __WINE_DBCL_FIXME as i32)
        != 0
    {
        let __dbch: *mut core::ffi::c_void = __wine_dbch___default;
        let __dbcl: u32 = (__WINE_DBCL_FIXME as u32);
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"OleUndoManager_Add\0".as_ptr() as *const core::ffi::c_char,
            93i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            pUU,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_GetOpenParentState(
    mut iface: *mut IOleUndoManager,
    mut pdwState: *mut DWORD,
) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    DPRINT1!("(%p)->(%p)\n", This, pdwState);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleUndoManager_DiscardFrom(
    mut iface: *mut IOleUndoManager,
    mut pUU: *mut IOleUndoUnit,
) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    DPRINT1!("(%p)->(%p)\n", This, pUU);
    return S_OK;
}

unsafe extern "system" fn OleUndoManager_UndoTo(iface: *mut IOleUndoManager, pUU: *mut IOleUndoUnit) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0".as_ptr() as *const i8,
            b"OleUndoManager_UndoTo\0".as_ptr() as *const i8,
            114 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            pUU,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_RedoTo(iface: *mut IOleUndoManager, pUU: *mut IOleUndoUnit) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"OleUndoManager_RedoTo\0" as *const u8 as *const ::core::ffi::c_char,
            121 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pUU,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_EnumUndoable(
    iface: *mut IOleUndoManager,
    ppEnum: *mut *mut IEnumOleUndoUnits,
) -> HRESULT {
    let This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_EnumRedoable(
    iface: *mut IOleUndoManager,
    ppEnum: *mut *mut IEnumOleUndoUnits,
) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_GetLastUndoDescription(iface: *mut IOleUndoManager, pBstr: *mut BSTR) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0".as_ptr() as *const i8,
            b"OleUndoManager_GetLastUndoDescription\0".as_ptr() as *const i8,
            144i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            pBstr,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn OleUndoManager_GetLastRedoDescription(iface: *mut IOleUndoManager, pBstr: *mut BSTR) -> HRESULT {
    let This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    DPRINT1!("(%p)->(%p)\n", This, pBstr);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleUndoManager_Enable(
    iface: *mut IOleUndoManager,
    fEnable: BOOL,
) -> HRESULT {
    let mut This: *mut UndoManager = impl_from_IOleUndoManager(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"OleUndoManager_Enable\0" as *const u8 as *const core::ffi::c_char,
            158i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            fEnable,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn create_undomgr() -> *mut IOleUndoManager {
    let mut ret: *mut UndoManager =
        heap_alloc(::core::mem::size_of::<UndoManager>() as usize) as *mut UndoManager;

    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IOleUndoManager_iface.lpVtbl = core::ptr::addr_of!(OleUndoManagerVtbl);
    (*ret).ref_ = 1;

    return core::ptr::addr_of_mut!((*ret).IOleUndoManager_iface);
}

unsafe extern "C" fn impl_from_IHTMLEditServices(
    iface: *mut IHTMLEditServices,
) -> *mut editsvcs {
    (iface as *mut u8).sub(core::mem::offset_of!(editsvcs, IHTMLEditServices_iface)) as *mut editsvcs
}

unsafe extern "system" fn editsvcs_QueryInterface(iface: *mut IHTMLEditServices, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
    if IsEqualGUID(riid, &raw const IID_IUnknown) != 0 {
        *ppv = &raw mut (*This).IHTMLEditServices_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IHTMLEditServices) != 0 {
        *ppv = &raw mut (*This).IHTMLEditServices_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        return E_NOINTERFACE;
    }
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn editsvcs_AddRef(iface: *mut IHTMLEditServices) -> ULONG {
    let This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << (3 as core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"editsvcs_AddRef\0" as *const u8 as *const core::ffi::c_char,
            227 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_,
        );
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn editsvcs_Release(iface: *mut IHTMLEditServices) -> ULONG {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"editsvcs_Release\0" as *const u8 as *const ::core::ffi::c_char,
            236 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn editsvcs_AddDesigner(
    iface: *mut IHTMLEditServices,
    pIDesigner: *mut IHTMLEditDesigner,
) -> HRESULT {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    DPRINT1!("(%p)->(%p)\n", This, pIDesigner);
    return E_NOTIMPL;
}

unsafe extern "system" fn editsvcs_RemoveDesigner(
    iface: *mut IHTMLEditServices,
    pIDesigner: *mut IHTMLEditDesigner,
) -> HRESULT {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    DPRINT1!("(%p)->(%p)\n", This, pIDesigner);
    return E_NOTIMPL;
}

unsafe extern "system" fn editsvcs_GetSelectionServices(
    mut iface: *mut IHTMLEditServices,
    mut pIContainer: *mut IMarkupContainer,
    mut ppSelSvc: *mut *mut ISelectionServices,
) -> HRESULT {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"editsvcs_GetSelectionServices\0" as *const u8 as *const ::core::ffi::c_char,
            264 as ::core::ffi::c_int,
            b"(%p)->(%p,%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pIContainer,
            ppSelSvc,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn editsvcs_MoveToSelectionAnchor(
    iface: *mut IHTMLEditServices,
    pIStartAnchor: *mut IMarkupPointer,
) -> HRESULT {
    let This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn editsvcs_MoveToSelectionEnd(
    mut iface: *mut IHTMLEditServices,
    mut pIEndAnchor: *mut IMarkupPointer,
) -> HRESULT {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"editsvcs_MoveToSelectionEnd\0" as *const u8 as *const ::core::ffi::c_char,
            280 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pIEndAnchor,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn editsvcs_SelectRange(
    iface: *mut IHTMLEditServices,
    pStart: *mut IMarkupPointer,
    pEnd: *mut IMarkupPointer,
    eType: SELECTION_TYPE,
) -> HRESULT {
    let mut This: *mut editsvcs = impl_from_IHTMLEditServices(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/service.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"editsvcs_SelectRange\0" as *const u8 as *const ::core::ffi::c_char,
            288 as ::core::ffi::c_int,
            b"(%p)->(%p,%p,%#x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pStart,
            pEnd,
            eType as ::core::ffi::c_uint,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn create_editsvcs() -> *mut IHTMLEditServices {
    let mut ret: *mut editsvcs = heap_alloc(::core::mem::size_of::<editsvcs>()) as *mut editsvcs;

    if !ret.is_null() {
        (*ret).IHTMLEditServices_iface.lpVtbl = &raw const editsvcsVtbl;
        (*ret).ref_ = 1;
        return core::ptr::addr_of_mut!((*ret).IHTMLEditServices_iface);
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn impl_from_IServiceProvider(
    iface: *mut IServiceProvider,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IServiceProvider_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn ServiceProvider_QueryInterface(iface: *mut IServiceProvider, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IServiceProvider(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn ServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IServiceProvider(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn ServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IServiceProvider(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn ServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IServiceProvider(iface);

    if IsEqualGUID(core::ptr::addr_of!(CLSID_CMarkup), guidService) != 0 {
        return E_NOINTERFACE;
    }

    if IsEqualGUID(core::ptr::addr_of!(SID_SOleUndoManager), guidService) != 0 {
        if (*(*This).doc_obj).undomgr.is_null() {
            (*(*This).doc_obj).undomgr = create_undomgr();
        }

        if (*(*This).doc_obj).undomgr.is_null() {
            return E_OUTOFMEMORY;
        }

        return IOleUndoManager_QueryInterface((*(*This).doc_obj).undomgr, riid, ppv);
    }

    if IsEqualGUID(core::ptr::addr_of!(SID_SContainerDispatch), guidService) != 0 {
        return IHTMLDocument2_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLDocument2_iface), riid, ppv);
    }

    if IsEqualGUID(core::ptr::addr_of!(IID_IWindowForBindingUI), guidService) != 0 {
        return IWindowForBindingUI_QueryInterface(
            core::ptr::addr_of_mut!((*(*This).doc_obj).IWindowForBindingUI_iface),
            riid,
            ppv,
        );
    }

    if IsEqualGUID(core::ptr::addr_of!(SID_SHTMLEditServices), guidService) != 0 {
        if (*(*This).doc_obj).editsvcs.is_null() {
            (*(*This).doc_obj).editsvcs = create_editsvcs();
        }

        if (*(*This).doc_obj).editsvcs.is_null() {
            return E_OUTOFMEMORY;
        }

        return IHTMLEditServices_QueryInterface((*(*This).doc_obj).editsvcs, riid, ppv);
    }

    if !(*(*This).doc_obj).client.is_null() {
        let mut hres: HRESULT = 0;

        hres = do_query_service(
            (*(*This).doc_obj).client as *mut IUnknown,
            guidService,
            riid,
            ppv,
        );
        if hres >= 0 {
            return hres;
        }
    }

    return E_NOINTERFACE;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_Service_Init(This: *mut HTMLDocument) {
    (*This).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ServiceProviderVtbl);
}

// COM vtable tables — generated from service.c by vtbl_gen.py
/// service.c:162 `static const IOleUndoManagerVtbl OleUndoManagerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleUndoManagerVtbl: IOleUndoManagerVtbl = IOleUndoManagerVtbl {
    QueryInterface: Some(OleUndoManager_QueryInterface),
    AddRef: Some(OleUndoManager_AddRef),
    Release: Some(OleUndoManager_Release),
    Open: Some(OleUndoManager_Open),
    Close: Some(OleUndoManager_Close),
    Add: Some(OleUndoManager_Add),
    GetOpenParentState: Some(OleUndoManager_GetOpenParentState),
    DiscardFrom: Some(OleUndoManager_DiscardFrom),
    UndoTo: Some(OleUndoManager_UndoTo),
    RedoTo: Some(OleUndoManager_RedoTo),
    EnumUndoable: Some(OleUndoManager_EnumUndoable),
    EnumRedoable: Some(OleUndoManager_EnumRedoable),
    GetLastUndoDescription: Some(OleUndoManager_GetLastUndoDescription),
    GetLastRedoDescription: Some(OleUndoManager_GetLastRedoDescription),
    Enable: Some(OleUndoManager_Enable),
};

/// service.c:292 `static const IHTMLEditServicesVtbl editsvcsVtbl`  (slot order: rust:types_amd64.rs)
pub static editsvcsVtbl: IHTMLEditServicesVtbl = IHTMLEditServicesVtbl {
    QueryInterface: Some(editsvcs_QueryInterface),
    AddRef: Some(editsvcs_AddRef),
    Release: Some(editsvcs_Release),
    AddDesigner: Some(editsvcs_AddDesigner),
    RemoveDesigner: Some(editsvcs_RemoveDesigner),
    GetSelectionServices: Some(editsvcs_GetSelectionServices),
    MoveToSelectionAnchor: Some(editsvcs_MoveToSelectionAnchor),
    MoveToSelectionEnd: Some(editsvcs_MoveToSelectionEnd),
    SelectRange: Some(editsvcs_SelectRange),
};

/// service.c:402 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(ServiceProvider_QueryInterface),
    AddRef: Some(ServiceProvider_AddRef),
    Release: Some(ServiceProvider_Release),
    QueryService: Some(ServiceProvider_QueryService),
};

unsafe fn impl_from_IOleUndoManager(iface: *mut IOleUndoManager) -> *mut UndoManager {
    (iface as *mut u8).sub(core::mem::offset_of!(UndoManager, IOleUndoManager_iface)) as *mut UndoManager
}
