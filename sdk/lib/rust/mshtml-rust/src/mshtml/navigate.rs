use crate::mshtml::oleobj::call_docview_84;
use crate::mshtml::nsio::create_doc_uri;
use crate::mshtml::nsio::create_redirect_nschannel;
use crate::mshtml::nsembed::get_nscategory_entry;
use crate::mshtml::nsio::get_uri_nofrag;
use crate::mshtml::nsio::load_nsuri;
use crate::mshtml::nsembed::map_nsresult;
use crate::mshtml::nsembed::nsACString_Finish;
use crate::mshtml::nsembed::nsACString_InitDepend;
use crate::mshtml::nsio::nsuri_get_uri;
use crate::mshtml::persist::prepare_for_binding;
use crate::mshtml::task::push_task;
use crate::mshtml::persist::set_current_uri;
use crate::mshtml::oleobj::set_document_navigation;
use crate::mshtml::nsio::set_http_header;
use crate::mshtml::persist::set_moniker;
use crate::mshtml::htmlwindow::update_window_doc;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const UTF8_STR: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"utf-8\0") };

pub const UTF16_STR: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"utf-16\0") };

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut text_htmlW: [WCHAR; 10] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const CONTENT_LENGTH: *const i8 = b"Content-Length\0".as_ptr() as *const i8;

#[repr(C)]
pub struct nsProtocolStream {
    pub nsIInputStream_iface: nsIInputStream,
    pub ref_: LONG,
    pub buf: [i8; 1024],
    pub buf_size: DWORD,
}
pub type PnsProtocolStream = *mut nsProtocolStream;

#[repr(C)]
pub struct nsRedirectCallback {
    pub nsIAsyncVerifyRedirectCallback_iface: nsIAsyncVerifyRedirectCallback,
    pub ref_: LONG,
    pub nschannel: *mut nsChannel,
    pub bsc: *mut nsChannelBSC,
}
pub type PnsRedirectCallback = *mut nsRedirectCallback;

#[repr(C)]
pub struct stop_request_task_t {
    pub header: task_t,
    pub bsc: *mut nsChannelBSC,
}
pub type Pstop_request_task_t = *mut stop_request_task_t;

#[repr(C)]
pub struct start_doc_binding_task_t {
    pub header: task_t,
    pub window: *mut HTMLOuterWindow,
    pub pending_window: *mut HTMLInnerWindow,
}
pub type Pstart_doc_binding_task_t = *mut start_doc_binding_task_t;

#[repr(C)]
pub struct navigate_javascript_task_t {
    pub header: task_t,
    pub window: *mut HTMLOuterWindow,
    pub uri: *mut IUri,
}
pub type Pnavigate_javascript_task_t = *mut navigate_javascript_task_t;

#[repr(C)]
pub struct navigate_task_t {
    pub header: task_t,
    pub window: *mut HTMLOuterWindow,
    pub bscallback: *mut nsChannelBSC,
    pub flags: DWORD,
    pub mon: *mut IMoniker,
    pub uri: *mut IUri,
}
pub type Pnavigate_task_t = *mut navigate_task_t;
unsafe extern "C" fn nsInputStream_QueryInterface(
    iface: *mut nsIInputStream,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);

    *result = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_nsISupports), riid) != 0 {
        TRACE!("(%p)->(IID_nsISupports %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIInputStream_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_nsIInputStream), riid) != 0 {
        TRACE!("(%p)->(IID_nsIInputStream %p)\n", This, result);
        *result = core::ptr::addr_of_mut!((*This).nsIInputStream_iface) as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsIInputStream_AddRef(core::ptr::addr_of_mut!((*This).nsIInputStream_iface));
        return NS_OK;
    }

    WARN!("unsupported interface %s\n", debugstr_guid(riid));
    return NS_NOINTERFACE;
}

unsafe extern "C" fn nsInputStream_AddRef(mut iface: *mut nsIInputStream) -> nsrefcnt {
    let mut This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"nsInputStream_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            74 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as nsrefcnt;
}
unsafe extern "C" fn nsInputStream_Release(iface: *mut nsIInputStream) -> nsrefcnt {
    let This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                .as_ptr() as *const i8,
            b"nsInputStream_Release\0".as_ptr() as *const i8,
            85i32,
            b"(%p) ref=%d\n\0".as_ptr() as *const i8,
            This,
            ref_0,
        );
    }

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "C" fn nsInputStream_Close(mut iface: *mut nsIInputStream) -> nsresult {
    let mut This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"nsInputStream_Close\0" as *const u8 as *const ::core::ffi::c_char,
            96 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn nsInputStream_Available(iface: *mut nsIInputStream, _retval: *mut UINT64) -> nsresult {
    let This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn nsInputStream_Read(
    iface: *mut nsIInputStream,
    aBuf: *mut core::ffi::c_char,
    aCount: UINT32,
    _retval: *mut UINT32,
) -> nsresult {
    let This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    let mut read: DWORD = aCount as DWORD;

    if read > (*This).buf_size {
        read = (*This).buf_size;
    }

    if read != 0 {
        memcpy(
            aBuf as *mut core::ffi::c_void,
            core::ptr::addr_of!((*This).buf) as *mut core::ffi::c_char as *const core::ffi::c_void,
            read as usize,
        );
        if read < (*This).buf_size {
            memmove(
                core::ptr::addr_of_mut!((*This).buf) as *mut core::ffi::c_char as *mut core::ffi::c_void,
                (core::ptr::addr_of_mut!((*This).buf) as *mut core::ffi::c_char).add(read as usize)
                    as *const core::ffi::c_void,
                (*This).buf_size.wrapping_sub(read) as usize,
            );
        }
        (*This).buf_size = (*This).buf_size.wrapping_sub(read);
    }

    *_retval = read as UINT32;
    return NS_OK;
}

unsafe extern "C" fn nsInputStream_ReadSegments(
    iface: *mut nsIInputStream,
    aWriter: Option<
        unsafe extern "C" fn(
            *mut nsIInputStream,
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            UINT32,
            UINT32,
            *mut UINT32,
        ) -> nsresult,
    >,
    aClousure: *mut ::core::ffi::c_void,
    mut aCount: UINT32,
    _retval: *mut UINT32,
) -> nsresult {
    let This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    let mut written: UINT32 = 0;
    let mut nsres: nsresult;

    if (*This).buf_size == 0 {
        return S_OK;
    }

    if aCount > (*This).buf_size {
        aCount = (*This).buf_size;
    }

    nsres = aWriter(
        &raw mut (*This).nsIInputStream_iface,
        aClousure,
        &raw mut (*This).buf as *mut ::core::ffi::c_char,
        0,
        aCount,
        &raw mut written,
    );
    if NS_FAILED(nsres) {
        TRACE!("aWriter failed: %08x\n", nsres);
    } else if written != (*This).buf_size {
        FIXME!("written %d != buf_size %d\n", written, (*This).buf_size);
    }

    (*This).buf_size = (*This).buf_size.wrapping_sub(written);

    *_retval = written;
    return nsres;
}

unsafe extern "C" fn nsInputStream_IsNonBlocking(iface: *mut nsIInputStream, _retval: *mut cpp_bool) -> nsresult {
    let mut This: *mut nsProtocolStream = impl_from_nsIInputStream(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn create_nsprotocol_stream() -> *mut nsProtocolStream {
    let mut ret: *mut nsProtocolStream = core::ptr::null_mut();
    ret = heap_alloc(core::mem::size_of::<nsProtocolStream>() as size_t) as *mut nsProtocolStream;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*ret).nsIInputStream_iface.lpVtbl = core::ptr::addr_of!(nsInputStreamVtbl);
    (*ret).ref_ = 1;
    (*ret).buf_size = 0;

    return ret;
}

unsafe extern "C" fn release_request_data(request_data: *mut request_data_t) {
    if !(*request_data).post_stream.is_null() {
        nsIInputStream_Release((*request_data).post_stream);
    }
    heap_free((*request_data).headers as *mut ::core::ffi::c_void);
    if !(*request_data).post_data.is_null() {
        GlobalFree((*request_data).post_data);
    }
}

unsafe extern "C" fn impl_from_IBindStatusCallback(
    iface: *mut IBindStatusCallback,
) -> *mut BSCallback {
    (iface as *mut u8).sub(core::mem::offset_of!(BSCallback, IBindStatusCallback_iface)) as *mut BSCallback
}
unsafe extern "system" fn BindStatusCallback_QueryInterface(
    mut iface: *mut IBindStatusCallback,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    *ppv = core::ptr::null_mut();
    if IsEqualGUID(&raw const IID_IUnknown as *const ::core::ffi::c_void, riid as *const ::core::ffi::c_void) != 0 {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                211 as ::core::ffi::c_int,
                b"(%p)->(IID_IUnknown, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(
        &raw const IID_IBindStatusCallback as *const ::core::ffi::c_void,
        riid as *const ::core::ffi::c_void,
    ) != 0
    {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                214 as ::core::ffi::c_int,
                b"(%p)->(IID_IBindStatusCallback, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(
        &raw const IID_IServiceProvider as *const ::core::ffi::c_void,
        riid as *const ::core::ffi::c_void,
    ) != 0
    {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                217 as ::core::ffi::c_int,
                b"(%p)->(IID_IServiceProvider %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(
        &raw const IID_IHttpNegotiate as *const ::core::ffi::c_void,
        riid as *const ::core::ffi::c_void,
    ) != 0
    {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_2,
                __dbch_2,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                220 as ::core::ffi::c_int,
                b"(%p)->(IID_IHttpNegotiate %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHttpNegotiate2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(
        &raw const IID_IHttpNegotiate2 as *const ::core::ffi::c_void,
        riid as *const ::core::ffi::c_void,
    ) != 0
    {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_3: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_3,
                __dbch_3,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                223 as ::core::ffi::c_int,
                b"(%p)->(IID_IHttpNegotiate2 %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHttpNegotiate2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(
        &raw const IID_IInternetBindInfo as *const ::core::ffi::c_void,
        riid as *const ::core::ffi::c_void,
    ) != 0
    {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
            != 0
        {
            let __dbch_4: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_4: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_4,
                __dbch_4,
                b"dll/win32/mshtml/navigate.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
                226 as ::core::ffi::c_int,
                b"(%p)->(IID_IInternetBindInfo %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IInternetBindInfo_iface) as *mut ::core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
        return S_OK;
    }

    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch_5: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_5: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_5,
            __dbch_5,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"BindStatusCallback_QueryInterface\0" as *const u8 as *const ::core::ffi::c_char,
            235 as ::core::ffi::c_int,
            b"Unsupported riid = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_guid(riid as *const _GUID),
        );
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn BindStatusCallback_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref = %d\n", This, ref_0);

    if ref_0 == 0 {
        release_request_data(core::ptr::addr_of_mut!((*This).request_data));
        if !(*This).mon.is_null() {
            IMoniker_Release((*This).mon);
        }
        if !(*This).binding.is_null() {
            IBinding_Release((*This).binding);
        }
        list_remove(core::ptr::addr_of_mut!((*This).entry));
        list_init(core::ptr::addr_of_mut!((*This).entry));

        (*(*This).vtbl).destroy.expect("non-null function pointer")(This);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn BindStatusCallback_OnStartBinding(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
    pbind: *mut IBinding,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const i8,
            b"BindStatusCallback_OnStartBinding\0" as *const u8 as *const i8,
            276i32,
            b"(%p)->(%d %p)\n\0" as *const u8 as *const i8,
            This,
            dwReserved,
            pbind,
        );
    }
    IBinding_AddRef(pbind);
    (*This).binding = pbind;

    if !(*This).window.is_null() {
        list_add_head(
            core::ptr::addr_of_mut!((*(*This).window).bindings),
            core::ptr::addr_of_mut!((*This).entry),
        );
    }

    return (*(*This).vtbl)
        .start_binding
        .expect("non-null function pointer")(This);
}

unsafe extern "system" fn BindStatusCallback_GetPriority(iface: *mut IBindStatusCallback, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn BindStatusCallback_OnLowResource(iface: *mut IBindStatusCallback, reserved: DWORD) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0".as_ptr() as *const i8,
            b"BindStatusCallback_OnLowResource\0".as_ptr() as *const i8,
            297 as i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            reserved,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn BindStatusCallback_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                .as_ptr() as *const i8,
            b"BindStatusCallback_OnProgress\0".as_ptr() as *const i8,
            307i32,
            b"%p)->(%u %u %u %s)\n\0".as_ptr() as *const i8,
            This,
            ulProgress,
            ulProgressMax,
            ulStatusCode,
            debugstr_w(szStatusText as *const WCHAR),
        );
    }
    return ((*(*This).vtbl).on_progress)
        .expect("non-null function pointer")(This, ulStatusCode, szStatusText);
}

unsafe extern "system" fn BindStatusCallback_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hresult: HRESULT,
    szError: LPCWSTR,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    let mut hres: HRESULT;

    hres = ((*(*This).vtbl).stop_binding).expect("non-null function pointer")(This, hresult);

    if !(*This).binding.is_null() {
        IBinding_Release((*This).binding);
        (*This).binding = core::ptr::null_mut();
    }

    if !(*This).mon.is_null() {
        IMoniker_Release((*This).mon);
        (*This).mon = core::ptr::null_mut();
    }

    list_remove(core::ptr::addr_of_mut!((*This).entry));
    list_init(core::ptr::addr_of_mut!((*This).entry));
    (*This).window = core::ptr::null_mut();

    return hres;
}

unsafe extern "system" fn BindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    let mut size: DWORD;

    if (*This).bindinfo_ready == 0 {
        let mut hres: HRESULT;

        hres = ((*(*This).vtbl).init_bindinfo.expect("non-null function pointer"))(This);
        if hres < 0 {
            return hres;
        }

        (*This).bindinfo_ready = TRUE;
    }

    *grfBINDF = (*This).bindf;

    size = (*pbindinfo).cbSize as DWORD;
    memset(
        pbindinfo as *mut core::ffi::c_void,
        0,
        size as usize,
    );
    (*pbindinfo).cbSize = size as ULONG;

    (*pbindinfo).cbstgmedData = (*This).request_data.post_data_len as DWORD;
    (*pbindinfo).dwCodePage = CP_UTF8 as DWORD;
    (*pbindinfo).dwOptions = 0x80000 as DWORD;

    if (*This).request_data.post_data_len != 0 {
        (*pbindinfo).dwBindVerb = BINDVERB_POST as DWORD;

        (*pbindinfo).stgmedData.tymed = TYMED_HGLOBAL as DWORD;
        (*pbindinfo).stgmedData.u.hGlobal = (*This).request_data.post_data;
        (*pbindinfo).stgmedData.pUnkForRelease =
            core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface) as *mut IUnknown;
        IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
    }

    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_OnDataAvailable(iface: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT {
    let This: *mut BSCallback = impl_from_IBindStatusCallback(iface);

    return ((*(*This).vtbl).read_data)(This, (*pstgmed).u.pstm);
}

unsafe extern "system" fn BindStatusCallback_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: *const IID, punk: *mut IUnknown) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), punk);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHttpNegotiate2(
    iface: *mut IHttpNegotiate2,
) -> *mut BSCallback {
    (iface as *mut u8).sub(core::mem::offset_of!(BSCallback, IHttpNegotiate2_iface)) as *mut BSCallback
}

unsafe extern "system" fn HttpNegotiate_QueryInterface(
    iface: *mut IHttpNegotiate2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    return IBindStatusCallback_QueryInterface(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface), riid, ppv);
}

unsafe extern "system" fn HttpNegotiate_AddRef(iface: *mut IHttpNegotiate2) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpNegotiate_Release(iface: *mut IHttpNegotiate2) -> ULONG {
    let This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn HttpNegotiate_BeginningTransaction(
    iface: *mut IHttpNegotiate2,
    szURL: LPCWSTR,
    szHeaders: LPCWSTR,
    dwReserved: DWORD,
    pszAdditionalHeaders: *mut LPWSTR,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    let mut hres: HRESULT;

    *pszAdditionalHeaders = core::ptr::null_mut();

    hres = ((*(*This).vtbl).beginning_transaction.expect("non-null function pointer"))(
        This,
        pszAdditionalHeaders,
    );
    if hres != S_FALSE {
        return hres;
    }

    if !(*This).request_data.headers.is_null() {
        let size: DWORD = ((strlenW((*This).request_data.headers) as DWORD)
            + 1)
            * (core::mem::size_of::<WCHAR>() as DWORD);

        *pszAdditionalHeaders = CoTaskMemAlloc(size as usize) as LPWSTR;
        if (*pszAdditionalHeaders).is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            *pszAdditionalHeaders as *mut core::ffi::c_void,
            (*This).request_data.headers as *const core::ffi::c_void,
            size as usize,
        );
    }

    return S_OK;
}
unsafe extern "system" fn HttpNegotiate_OnResponse(
    mut iface: *mut IHttpNegotiate2,
    mut dwResponseCode: DWORD,
    mut szResponseHeaders: LPCWSTR,
    mut szRequestHeaders: LPCWSTR,
    mut pszAdditionalRequestHeaders: *mut LPWSTR,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HttpNegotiate_OnResponse\0" as *const u8 as *const ::core::ffi::c_char,
            471 as ::core::ffi::c_int,
            b"(%p)->(%d %s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            dwResponseCode,
            debugstr_w(szResponseHeaders as *const WCHAR),
            debugstr_w(szRequestHeaders as *const WCHAR),
            pszAdditionalRequestHeaders,
        );
    }
    return (*(*This).vtbl)
        .on_response
        .expect("non-null function pointer")(This, dwResponseCode, szResponseHeaders);
}

unsafe extern "system" fn HttpNegotiate_GetRootSecurityId(
    mut iface: *mut IHttpNegotiate2,
    mut pbSecurityId: *mut BYTE,
    mut pcbSecurityId: *mut DWORD,
    mut dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IHttpNegotiate2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HttpNegotiate_GetRootSecurityId\0" as *const u8 as *const ::core::ffi::c_char,
            480 as ::core::ffi::c_int,
            b"(%p)->(%p %p %ld)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pbSecurityId,
            pcbSecurityId,
            dwReserved,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IInternetBindInfo(
    iface: *mut IInternetBindInfo,
) -> *mut BSCallback {
    (iface as *mut u8).sub(core::mem::offset_of!(BSCallback, IInternetBindInfo_iface)) as *mut BSCallback
}

unsafe extern "system" fn InternetBindInfo_QueryInterface(
    iface: *mut IInternetBindInfo,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IInternetBindInfo(iface);
    return IBindStatusCallback_QueryInterface(
        core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface),
        riid,
        ppv,
    );
}
unsafe extern "system" fn InternetBindInfo_AddRef(iface: *mut IInternetBindInfo) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IInternetBindInfo(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn InternetBindInfo_Release(iface: *mut IInternetBindInfo) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IInternetBindInfo(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn InternetBindInfo_GetBindInfo(
    iface: *mut IInternetBindInfo,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IInternetBindInfo(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"InternetBindInfo_GetBindInfo\0" as *const u8 as *const core::ffi::c_char,
            521 as core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            grfBINDF,
            pbindinfo,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn InternetBindInfo_GetBindString(
    iface: *mut IInternetBindInfo,
    ulStringType: ULONG,
    ppwzStr: *mut LPOLESTR,
    cEl: ULONG,
    pcElFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut BSCallback = impl_from_IInternetBindInfo(iface);
    DPRINT1!(
        "(%p)->(%u %p %u %p)\n",
        This,
        ulStringType,
        ppwzStr,
        cEl,
        pcElFetched
    );
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IServiceProvider(
    iface: *mut IServiceProvider,
) -> *mut BSCallback {
    (iface as *mut u8).sub(core::mem::offset_of!(BSCallback, IServiceProvider_iface)) as *mut BSCallback
}

unsafe extern "system" fn BSCServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_QueryInterface(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface), riid, ppv);
}
unsafe extern "system" fn BSCServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}
unsafe extern "system" fn BSCServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut BSCallback = impl_from_IServiceProvider(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn BSCServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: *const GUID,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut BSCallback = impl_from_IServiceProvider(iface);

    if !(*This).window.is_null()
        && IsEqualGUID(guidService, core::ptr::addr_of!(IID_IWindowForBindingUI)) != 0
    {
        return IServiceProvider_QueryService(
            core::ptr::addr_of_mut!((*(*This).window).base.IServiceProvider_iface),
            guidService,
            riid,
            ppv,
        );
    }
    return E_NOINTERFACE;
}
#[no_mangle]
pub unsafe extern "C" fn init_bscallback(
    mut This: *mut BSCallback,
    mut vtbl: *const BSCallbackVtbl,
    mut mon: *mut IMoniker,
    mut bindf: DWORD,
) {
    (*This).IBindStatusCallback_iface.lpVtbl = core::ptr::addr_of!(BindStatusCallbackVtbl);
    (*This).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(ServiceProviderVtbl);
    (*This).IHttpNegotiate2_iface.lpVtbl = core::ptr::addr_of!(HttpNegotiate2Vtbl);
    (*This).IInternetBindInfo_iface.lpVtbl = core::ptr::addr_of!(InternetBindInfoVtbl);
    (*This).vtbl = vtbl;
    (*This).ref_ = 1 as LONG;
    (*This).bindf = bindf;
    (*This).bom = BOM_NONE;

    list_init(core::ptr::addr_of_mut!((*This).entry));

    if !mon.is_null() {
        IMoniker_AddRef(mon);
    }
    (*This).mon = mon;
}
#[no_mangle]
pub unsafe extern "C" fn read_stream(
    This: *mut BSCallback,
    stream: *mut IStream,
    buf: *mut core::ffi::c_void,
    size: DWORD,
    ret_size: *mut DWORD,
) -> HRESULT {
    let mut read_size: DWORD = 0;
    let mut skip: DWORD = 0;
    let mut data: *mut BYTE = buf as *mut BYTE;
    let mut hres: HRESULT = 0;

    hres = IStream_Read(stream, buf, size as ULONG, core::ptr::addr_of_mut!(read_size));

    if (*This).readed == 0
        && (*This).bom as ::core::ffi::c_uint == BOM_NONE
    {
        if read_size >= 2
            && (*data.add(0 as usize)) as DWORD == 0xff
            && (*data.add(1 as usize)) as DWORD == 0xfe
        {
            (*This).bom = BOM_UTF16;
            skip = 2;
        } else if read_size >= 3
            && (*data.add(0 as usize)) as DWORD == 0xef
            && (*data.add(1 as usize)) as DWORD == 0xbb
            && (*data.add(2 as usize)) as DWORD == 0xbf
        {
            (*This).bom = BOM_UTF8;
            skip = 3;
        }
        if skip != 0 {
            read_size = read_size.wrapping_sub(skip);
            if read_size != 0 {
                memmove(
                    data as *mut core::ffi::c_void,
                    data.add(skip as usize) as *const core::ffi::c_void,
                    read_size as usize,
                );
            }
        }
    }

    (*This).readed = (*This).readed.wrapping_add(read_size as _);
    *ret_size = read_size;
    return hres;
}

unsafe extern "C" fn parse_content_type(This: *mut nsChannelBSC, value: *const WCHAR) {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut len: usize = 0;

    static charsetW: [WCHAR; 8] = [0x0063u16, 0x0068, 0x0061, 0x0072, 0x0073, 0x0065, 0x0074, 0x003D];

    ptr = strchrW(value, ';' as WCHAR);
    if ptr.is_null() {
        return;
    }

    ptr = ptr.add(1);
    while *ptr != 0 && isspaceW(*ptr) != 0 {
        ptr = ptr.add(1);
    }

    len = strlenW(value);
    if ptr.add(core::mem::size_of::<[WCHAR; 8]>() / core::mem::size_of::<WCHAR>()) < value.add(len)
        && memicmpW(
            ptr,
            core::ptr::addr_of!(charsetW) as *const WCHAR,
            core::mem::size_of::<[WCHAR; 8]>() / core::mem::size_of::<WCHAR>(),
        ) == 0
    {
        let mut charset_len: usize = 0;
        let mut lena: usize = 0;
        let mut charset_str: nsACString = core::mem::zeroed();
        let mut charset: *const WCHAR = core::ptr::null();
        let mut charseta: *mut core::ffi::c_char = core::ptr::null_mut();

        ptr = ptr.add(core::mem::size_of::<[WCHAR; 8]>() / core::mem::size_of::<WCHAR>());

        if *ptr == '\'' as WCHAR {
            DPRINT1!("Quoted value\n");
            return;
        } else {
            charset = ptr;
            while *ptr != 0 && *ptr != ',' as WCHAR {
                ptr = ptr.add(1);
            }
            charset_len = ptr.offset_from(charset) as usize;
        }

        lena = WideCharToMultiByte(
            CP_ACP,
            0,
            charset,
            charset_len as i32,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as usize;
        charseta = heap_alloc(lena + 1) as *mut core::ffi::c_char;
        if charseta.is_null() {
            return;
        }

        WideCharToMultiByte(
            CP_ACP,
            0,
            charset,
            charset_len as i32,
            charseta,
            lena as i32,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        *charseta.add(lena) = 0;

        nsACString_InitDepend(core::ptr::addr_of_mut!(charset_str), charseta);
        nsIHttpChannel_SetContentCharset(
            core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface),
            core::ptr::addr_of_mut!(charset_str),
        );
        nsACString_Finish(core::ptr::addr_of_mut!(charset_str));
        heap_free(charseta as *mut core::ffi::c_void);
    } else {
        DPRINT1!(
            "unhandled: %s\n",
            debugstr_wn(
                ptr,
                len.wrapping_sub(ptr.offset_from(value) as usize) as i32,
            )
        );
    }
}

unsafe extern "C" fn parse_headers(headers: *const u16, headers_list: *mut list) -> HRESULT {
    let mut header: *const u16 = core::ptr::null();
    let mut header_end: *const u16 = core::ptr::null();
    let mut colon: *const u16 = core::ptr::null();
    let mut value: *const u16 = core::ptr::null();
    let mut hres: HRESULT;

    header = headers;
    while *header != 0 {
        if *header.offset(0 as isize) == '\r' as u16
            && *header.offset(1 as isize) == '\n' as u16
            && *header.offset(2 as isize) == 0
        {
            break;
        }
        colon = header;
        while *colon != 0 && *colon != ':' as u16 && *colon != '\r' as u16 {
            colon = colon.offset(1);
        }
        if *colon != ':' as u16 {
            return E_FAIL;
        }

        value = colon.offset(1 as isize);
        while *value == ' ' as u16 {
            value = value.offset(1);
        }
        if *value == 0 {
            return E_FAIL;
        }

        header_end = value.offset(1 as isize);
        while *header_end != 0 && *header_end != '\r' as u16 {
            header_end = header_end.offset(1);
        }

        hres = set_http_header(
            headers_list,
            header,
            colon.offset_from(header) as i32,
            value,
            header_end.offset_from(value) as i32,
        );
        if hres < 0 {
            return hres;
        }

        header = header_end;
        if *header.offset(0 as isize) == '\r' as u16
            && *header.offset(1 as isize) == '\n' as u16
        {
            header = header.offset(2 as isize);
        }
    }

    return S_OK;
}

unsafe extern "C" fn process_response_headers(This: *mut nsChannelBSC, headers: *const WCHAR) -> HRESULT {
    let mut iter: *mut http_header_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    static content_typeW: [u16; 13] = [
    0x0063u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0074, 0x0079,
    0x0070, 0x0065, 0x0000,
];

    hres = parse_headers(headers, core::ptr::addr_of_mut!((*(*This).nschannel).response_headers));
    if (hres < 0) {
        return hres;
    }

    let head: *mut list = core::ptr::addr_of_mut!((*(*This).nschannel).response_headers);
    iter = ((*(*This).nschannel).response_headers.next as *mut u8)
        .sub(core::mem::offset_of!(http_header_t, entry)) as *mut http_header_t;
    while core::ptr::addr_of_mut!((*iter).entry) != head {
        if strcmpiW((*iter).header, core::ptr::addr_of!(content_typeW) as *const WCHAR) == 0 {
            parse_content_type(This, (*iter).data);
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(http_header_t, entry)) as *mut http_header_t;
    }

    return S_OK;
}

unsafe extern "C" fn query_http_info(This: *mut nsChannelBSC, wininet_info: *mut IWinInetHttpInfo) {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut len: DWORD = 0;
    let mut buf: *mut WCHAR = core::ptr::null_mut();

    IWinInetHttpInfo_QueryInfo(
        wininet_info,
        HTTP_QUERY_RAW_HEADERS_CRLF as DWORD,
        core::ptr::null_mut(),
        &raw mut len,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if len == 0 {
        return;
    }

    buf = heap_alloc(len as usize) as *mut WCHAR;
    if buf.is_null() {
        return;
    }

    IWinInetHttpInfo_QueryInfo(
        wininet_info,
        HTTP_QUERY_RAW_HEADERS_CRLF as DWORD,
        buf as LPVOID,
        &raw mut len,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if len == 0 {
        heap_free(buf as *mut core::ffi::c_void);
        return;
    }

    ptr = strchrW(buf, '\r' as u16);
    if !ptr.is_null() && *ptr.offset(1 as isize) == '\n' as u16 {
        ptr = ptr.offset(2 as isize);
        process_response_headers(This, ptr);
    }

    heap_free(buf as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn start_binding(
    inner_window: *mut HTMLInnerWindow,
    bscallback: *mut BSCallback,
    mut bctx: *mut IBindCtx,
) -> HRESULT {
    let mut str: *mut IStream = core::ptr::null_mut();
    let mut hres: HRESULT;

    (*bscallback).window = inner_window;

    /* NOTE: IE7 calls IsSystemMoniker here*/

    if !bctx.is_null() {
        hres = RegisterBindStatusCallback(
            bctx,
            core::ptr::addr_of_mut!((*bscallback).IBindStatusCallback_iface),
            core::ptr::null_mut(),
            0,
        );
        if hres >= 0 {
            IBindCtx_AddRef(bctx);
        }
    } else {
        hres = CreateAsyncBindCtx(
            0,
            core::ptr::addr_of_mut!((*bscallback).IBindStatusCallback_iface),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(bctx),
        );
    }

    if hres < 0 {
        (*bscallback).window = core::ptr::null_mut();
        return hres;
    }

    hres = IMoniker_BindToStorage(
        (*bscallback).mon,
        bctx,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IStream),
        core::ptr::addr_of_mut!(str) as *mut *mut core::ffi::c_void,
    );
    IBindCtx_Release(bctx);
    if hres < 0 {
        WARN!("BindToStorage failed: %08x\n", hres);
        (*bscallback).window = core::ptr::null_mut();
        return hres;
    }

    if !str.is_null() {
        IStream_Release(str);
    }

    return S_OK;
}

unsafe extern "C" fn read_post_data_stream(
    stream: *mut nsIInputStream,
    contains_headers: BOOL,
    headers_list: *mut list,
    request_data: *mut request_data_t,
) -> HRESULT {
    let mut seekable_stream: *mut nsISeekableStream = core::ptr::null_mut();
    let mut available: UINT64 = 0;
    let mut data_len: UINT32 = 0;
    let mut data: *mut c_char = core::ptr::null_mut();
    let mut post_data: *mut c_char = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = S_OK;

    if stream.is_null() {
        return S_OK;
    }

    nsres = nsIInputStream_Available(stream, &mut available);
    if NS_FAILED(nsres) != 0 {
        return E_FAIL;
    }

    data = GlobalAlloc(0 as UINT, (available + 1 as UINT64) as SIZE_T) as *mut c_char;
    post_data = data;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }

    nsres = nsIInputStream_Read(stream, data, available as UINT32, &mut data_len);
    if NS_FAILED(nsres) != 0 {
        GlobalFree(data as HGLOBAL);
        return E_FAIL;
    }

    if contains_headers != 0 {
        if data_len >= 2 as UINT32
            && *data.offset(0 as isize) == b'\r' as c_char
            && *data.offset(1 as isize) == b'\n' as c_char
        {
            post_data = data.offset(2 as isize);
            data_len = data_len.wrapping_sub(2 as UINT32);
        } else {
            let mut headers: *mut WCHAR = core::ptr::null_mut();
            let mut size: DWORD = 0;
            let mut ptr: *mut c_char = core::ptr::null_mut();

            post_data = post_data.offset(data_len as isize);
            ptr = data;
            while ptr.offset(4 as isize) < data.offset(data_len as isize) {
                if memcmp(
                    ptr as *const c_void,
                    b"\r\n\r\n\0".as_ptr() as *const c_void,
                    4 as size_t,
                ) == 0
                {
                    ptr = ptr.offset(2 as isize);
                    post_data = ptr.offset(2 as isize);
                    break;
                }
                ptr = ptr.offset(1);
            }

            data_len = data_len.wrapping_sub(post_data.offset_from(data) as UINT32);

            size = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                data as LPCSTR,
                ptr.offset_from(data) as c_int,
                core::ptr::null_mut(),
                0 as c_int,
            ) as DWORD;
            headers = heap_alloc(
                (size.wrapping_add(1 as DWORD) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if !headers.is_null() {
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    data as LPCSTR,
                    ptr.offset_from(data) as c_int,
                    headers as LPWSTR,
                    size as c_int,
                );
                *headers.offset(size as isize) = 0 as WCHAR;
                if !headers_list.is_null() {
                    hres = parse_headers(headers, headers_list);
                }
                if hres >= 0 {
                    (*request_data).headers = headers;
                } else {
                    heap_free(headers as *mut c_void);
                }
            } else {
                hres = E_OUTOFMEMORY;
            }
        }
    }

    if hres < 0 {
        GlobalFree(data as HGLOBAL);
        return hres;
    }

    if data_len == 0 {
        GlobalFree(data as HGLOBAL);
        post_data = core::ptr::null_mut();
    } else if post_data != data {
        let mut new_data: *mut c_char = core::ptr::null_mut();

        new_data = GlobalAlloc(
            0 as UINT,
            data_len.wrapping_add(1 as UINT32) as SIZE_T,
        ) as *mut c_char;
        if !new_data.is_null() {
            memcpy(
                new_data as *mut c_void,
                post_data as *const c_void,
                data_len as size_t,
            );
        }
        GlobalFree(data as HGLOBAL);
        if new_data.is_null() {
            return E_OUTOFMEMORY;
        }
        post_data = new_data;
    }

    if !post_data.is_null() {
        *post_data.offset(data_len as isize) = 0 as c_char;
    }
    (*request_data).post_data = post_data as HGLOBAL;
    (*request_data).post_data_len = data_len as ULONG;

    nsres = nsIInputStream_QueryInterface(
        stream,
        core::ptr::addr_of!(IID_nsISeekableStream),
        core::ptr::addr_of_mut!(seekable_stream) as *mut *mut c_void,
    );
    assert(nsres == NS_OK as nsresult);

    nsres = nsISeekableStream_Seek(
        seekable_stream,
        NS_SEEK_SET as LONG,
        0 as INT64,
    );
    assert(nsres == NS_OK as nsresult);

    nsISeekableStream_Release(seekable_stream);

    nsIInputStream_AddRef(stream);
    (*request_data).post_stream = stream;

    return S_OK;
}

unsafe extern "C" fn on_start_nsrequest(This: *mut nsChannelBSC) -> HRESULT {
    let mut nsres: nsresult;

    /* FIXME: it's needed for http connections from BindToObject. */
    if (*(*This).nschannel).response_status == 0 {
        (*(*This).nschannel).response_status = 200;
    }

    nsres = nsIStreamListener_OnStartRequest(
        (*This).nslistener,
        &raw mut (*(*This).nschannel).nsIHttpChannel_iface as *mut nsIRequest,
        (*This).nscontext,
    );
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    if (*This).is_doc_channel != 0 {
        if (*This).bsc.window.is_null() {
            return E_ABORT; /* Binding aborted in OnStartRequest call. */
        }
        update_window_doc((*This).bsc.window);
        if (*(*(*This).bsc.window).base.outer_window).readystate != READYSTATE_LOADING {
            set_ready_state((*(*This).bsc.window).base.outer_window, READYSTATE_LOADING);
        }
    }

    return S_OK;
}

unsafe extern "C" fn on_stop_nsrequest(This: *mut nsChannelBSC, result: HRESULT) {
    let mut nsres: nsresult = 0;
    let mut request_result: nsresult = 0;

    match result {
        S_OK => {
            request_result = NS_OK;
        }
        E_ABORT => {
            request_result = NS_BINDING_ABORTED;
        }
        _ => {
            request_result = NS_ERROR_FAILURE;
        }
    }

    if !(*This).nslistener.is_null() {
        nsres = nsIStreamListener_OnStopRequest(
            (*This).nslistener,
            core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface) as *mut nsIRequest,
            (*This).nscontext,
            request_result,
        );
        if NS_FAILED(nsres) != 0 {
            WARN!("OnStopRequest failed: %08x\n", nsres);
        }
    }

    if !(*This).nschannel.is_null() && !(*(*This).nschannel).load_group.is_null() {
        nsres = nsILoadGroup_RemoveRequest(
            (*(*This).nschannel).load_group,
            core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface) as *mut nsIRequest,
            core::ptr::null_mut(),
            request_result,
        );
        if NS_FAILED(nsres) != 0 {
            ERR!("RemoveRequest failed: %08x\n", nsres);
        }
    }
}

unsafe extern "C" fn read_stream_data(This: *mut nsChannelBSC, stream: *mut IStream) -> HRESULT {
    let mut read: DWORD = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*This).response_processed == 0 {
        let mut wininet_info: *mut IWinInetHttpInfo = core::ptr::null_mut();

        (*This).response_processed = TRUE;
        if !(*This).bsc.binding.is_null() {
            hres = IBinding_QueryInterface(
                (*This).bsc.binding,
                &raw const IID_IWinInetHttpInfo,
                &raw mut wininet_info as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                query_http_info(This, wininet_info);
                IWinInetHttpInfo_Release(wininet_info);
            }
        }
    }

    if (*This).nschannel.is_null() {
        return S_OK;
    }

    if (*This).nslistener.is_null() {
        let mut buf: [BYTE; 1024] = [0; 1024];

        loop {
            hres = read_stream(
                &raw mut (*This).bsc,
                stream,
                &raw mut buf as *mut BYTE as *mut core::ffi::c_void,
                core::mem::size_of::<[BYTE; 1024]>() as DWORD,
                &raw mut read,
            );
            if !(hres == S_OK && read != 0) {
                break;
            }
        }

        return S_OK;
    }

    if (*This).nsstream.is_null() {
        (*This).nsstream = create_nsprotocol_stream();
        if (*This).nsstream.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    loop {
        let first_read: BOOL = ((*This).bsc.readed == 0) as BOOL;

        hres = read_stream(
            &raw mut (*This).bsc,
            stream,
            (&raw mut (*(*This).nsstream).buf as *mut core::ffi::c_char)
                .offset((*(*This).nsstream).buf_size as isize) as *mut core::ffi::c_void,
            (core::mem::size_of::<[core::ffi::c_char; 1024]>() as usize)
                .wrapping_sub((*(*This).nsstream).buf_size as usize) as DWORD,
            &raw mut read,
        );
        if read == 0 {
            break;
        }

        (*(*This).nsstream).buf_size = (*(*This).nsstream).buf_size.wrapping_add(read);

        if first_read != 0 {
            let bom = (*This).bsc.bom;
            if bom == BOM_UTF8 {
                (*(*This).nschannel).charset = heap_strdupA(UTF8_STR);
            } else if bom == BOM_UTF16 {
                (*(*This).nschannel).charset = heap_strdupA(UTF16_STR);
            } else if bom == BOM_NONE {
                /* FIXME: Get charset from HTTP headers */
            }

            if (*(*This).nschannel).content_type.is_null() {
                let mut mime: *mut WCHAR = core::ptr::null_mut();

                hres = FindMimeFromData(
                    core::ptr::null_mut(),
                    core::ptr::null(),
                    &raw mut (*(*This).nsstream).buf as *mut core::ffi::c_char as LPVOID,
                    (*(*This).nsstream).buf_size,
                    if (*This).is_doc_channel != 0 {
                        &raw const text_htmlW as LPCWSTR
                    } else {
                        core::ptr::null()
                    },
                    0,
                    &raw mut mime,
                    0,
                );
                if hres < 0 {
                    return hres;
                }

                (*(*This).nschannel).content_type = heap_strdupWtoA(mime as LPCWSTR);
                CoTaskMemFree(mime as LPVOID);
                if (*(*This).nschannel).content_type.is_null() {
                    return E_OUTOFMEMORY;
                }
            }

            hres = on_start_nsrequest(This);
            if hres < 0 {
                return hres;
            }
        }

        nsres = nsIStreamListener_OnDataAvailable(
            (*This).nslistener,
            &raw mut (*(*This).nschannel).nsIHttpChannel_iface as *mut nsIRequest,
            (*This).nscontext,
            &raw mut (*(*This).nsstream).nsIInputStream_iface,
            ((*This).bsc.readed as DWORD).wrapping_sub((*(*This).nsstream).buf_size) as UINT64,
            (*(*This).nsstream).buf_size as UINT32,
        );
        if NS_FAILED(nsres) {
            WARN!("OnDataAvailable failed: %08lx\n", nsres);
            return map_nsresult(nsres);
        }

        if (*(*This).nsstream).buf_size as usize
            == core::mem::size_of::<[core::ffi::c_char; 1024]>() as usize
        {
            ERR!("buffer is full\n");
            break;
        }

        if !(hres == S_OK) {
            break;
        }
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_nsIAsyncVerifyRedirectCallback(
    iface: *mut nsIAsyncVerifyRedirectCallback,
) -> *mut nsRedirectCallback {
    (iface as *mut u8).sub(core::mem::offset_of!(nsRedirectCallback, nsIAsyncVerifyRedirectCallback_iface)) as *mut nsRedirectCallback
}

unsafe extern "C" fn nsAsyncVerifyRedirectCallback_QueryInterface(
    iface: *mut nsIAsyncVerifyRedirectCallback,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsRedirectCallback = impl_from_nsIAsyncVerifyRedirectCallback(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_nsISupports), riid) != 0 {
        *result = core::ptr::addr_of_mut!((*This).nsIAsyncVerifyRedirectCallback_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_nsIAsyncVerifyRedirectCallback), riid) != 0 {
        *result = core::ptr::addr_of_mut!((*This).nsIAsyncVerifyRedirectCallback_iface) as *mut core::ffi::c_void;
    } else {
        *result = core::ptr::null_mut();
        WARN!("unimplemented iface %s\n", debugstr_guid(riid));
        return NS_NOINTERFACE;
    }

    nsISupports_AddRef(*result as *mut nsISupports);
    return NS_OK;
}

unsafe extern "C" fn nsAsyncVerifyRedirectCallback_AddRef(iface: *mut nsIAsyncVerifyRedirectCallback) -> nsrefcnt {
    let mut This: *mut nsRedirectCallback = impl_from_nsIAsyncVerifyRedirectCallback(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as nsrefcnt;
}

unsafe extern "C" fn nsAsyncVerifyRedirectCallback_Release(
    mut iface: *mut nsIAsyncVerifyRedirectCallback,
) -> nsrefcnt {
    let mut This: *mut nsRedirectCallback = impl_from_nsIAsyncVerifyRedirectCallback(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*(*This).bsc).bsc.IBindStatusCallback_iface));
        nsIHttpChannel_Release(core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface));
        heap_free(This as LPVOID);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "C" fn nsAsyncVerifyRedirectCallback_OnRedirectVerifyCallback(
    mut iface: *mut nsIAsyncVerifyRedirectCallback,
    mut result: nsresult,
) -> nsresult {
    let mut This: *mut nsRedirectCallback = impl_from_nsIAsyncVerifyRedirectCallback(iface);
    let mut old_nschannel: *mut nsChannel = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    old_nschannel = (*(*This).bsc).nschannel;
    nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface));
    (*(*This).bsc).nschannel = (*This).nschannel;

    if !(*(*This).nschannel).load_group.is_null() {
        nsres = nsILoadGroup_AddRequest(
            (*(*This).nschannel).load_group,
            core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface) as *mut nsIRequest,
            core::ptr::null_mut(),
        );
        if NS_FAILED(nsres) {
            ERR!("AddRequest failed: %08x\n", nsres);
        }
    }

    if (*(*This).bsc).is_doc_channel != 0 {
        let mut uri: *mut IUri = nsuri_get_uri((*(*This).nschannel).uri);

        if !uri.is_null() {
            set_current_uri((*(*(*This).bsc).bsc.window).base.outer_window, uri);
            IUri_Release(uri);
        } else {
            WARN!("Could not get IUri from nsWineURI\n");
        }
    }

    if !old_nschannel.is_null() {
        if !(*old_nschannel).load_group.is_null() {
            nsres = nsILoadGroup_RemoveRequest(
                (*old_nschannel).load_group,
                core::ptr::addr_of_mut!((*old_nschannel).nsIHttpChannel_iface) as *mut nsIRequest,
                core::ptr::null_mut(),
                NS_OK,
            );
            if NS_FAILED(nsres) {
                ERR!("RemoveRequest failed: %08x\n", nsres);
            }
        }
        nsIHttpChannel_Release(core::ptr::addr_of_mut!((*old_nschannel).nsIHttpChannel_iface));
    }

    return NS_OK;
}

unsafe extern "C" fn create_redirect_callback(
    nschannel: *mut nsChannel,
    bsc: *mut nsChannelBSC,
    ret: *mut *mut nsRedirectCallback,
) -> HRESULT {
    let mut callback: *mut nsRedirectCallback;

    callback = heap_alloc(core::mem::size_of::<nsRedirectCallback>()) as *mut nsRedirectCallback;
    if callback.is_null() {
        return E_OUTOFMEMORY;
    }

    (*callback).nsIAsyncVerifyRedirectCallback_iface.lpVtbl = core::ptr::addr_of!(nsAsyncVerifyRedirectCallbackVtbl);
    (*callback).ref_ = 1 as LONG;

    nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*nschannel).nsIHttpChannel_iface));
    (*callback).nschannel = nschannel;

    IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*bsc).bsc.IBindStatusCallback_iface));
    (*callback).bsc = bsc;

    *ret = callback;
    return S_OK;
}

unsafe extern "C" fn nsChannelBSC_from_BSCallback(iface: *mut BSCallback) -> *mut nsChannelBSC {
    (iface as *mut u8).sub(core::mem::offset_of!(nsChannelBSC, bsc)) as *mut nsChannelBSC
}

unsafe extern "C" fn nsChannelBSC_destroy(bsc: *mut BSCallback) {
    let This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);

    if !(*This).nschannel.is_null() {
        nsIHttpChannel_Release(core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface));
    }
    if !(*This).nslistener.is_null() {
        nsIStreamListener_Release((*This).nslistener);
    }
    if !(*This).nscontext.is_null() {
        nsISupports_Release((*This).nscontext);
    }
    if !(*This).nsstream.is_null() {
        nsIInputStream_Release(core::ptr::addr_of_mut!((*(*This).nsstream).nsIInputStream_iface));
    }
    heap_free(This as *mut core::ffi::c_void);
}

unsafe extern "C" fn nsChannelBSC_start_binding(mut bsc: *mut BSCallback) -> HRESULT {
    let mut This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);

    if (*This).is_doc_channel != 0 {
        (*(*(*(*(*This).bsc.window).base.outer_window).base.inner_window).doc)
            .skip_mutation_notif = FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn nsChannelBSC_init_bindinfo(bsc: *mut BSCallback) -> HRESULT {
    let This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);
    let nschannel: *mut nsChannel = (*This).nschannel;
    let mut hres: HRESULT;

    if !nschannel.is_null() && !(*nschannel).post_data_stream.is_null() {
        hres = read_post_data_stream(
            (*nschannel).post_data_stream,
            (*nschannel).post_data_contains_headers,
            core::ptr::addr_of_mut!((*nschannel).request_headers),
            core::ptr::addr_of_mut!((*This).bsc.request_data),
        );
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}

unsafe extern "C" fn stop_request_proc(_task: *mut task_t) {
    let task: *mut stop_request_task_t = _task as *mut stop_request_task_t;

    list_remove(core::ptr::addr_of_mut!((*(*task).bsc).bsc.entry));
    list_init(core::ptr::addr_of_mut!((*(*task).bsc).bsc.entry));
    on_stop_nsrequest((*task).bsc, S_OK);
}

unsafe extern "C" fn stop_request_task_destr(_task: *mut task_t) {
    let task: *mut stop_request_task_t = _task as *mut stop_request_task_t;
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*(*task).bsc).bsc.IBindStatusCallback_iface));
    heap_free(task as *mut core::ffi::c_void);
}

unsafe extern "C" fn async_stop_request(This: *mut nsChannelBSC) -> HRESULT {
    let mut task: *mut stop_request_task_t = core::ptr::null_mut::<stop_request_task_t>();
    if (*This).bsc.readed == 0 {
        TRACE!("No data read, calling OnStartRequest\n");
        on_start_nsrequest(This);
    }
    task = heap_alloc(core::mem::size_of::<stop_request_task_t>() as usize)
        as *mut stop_request_task_t;
    if task.is_null() {
        return E_OUTOFMEMORY;
    }
    IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).bsc.IBindStatusCallback_iface));
    (*task).bsc = This;

    return push_task(
        core::ptr::addr_of_mut!((*task).header),
        Some(stop_request_proc as unsafe extern "C" fn(*mut task_t) -> ()),
        Some(stop_request_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
        (*(*This).bsc.window).task_magic,
    );
}

unsafe extern "C" fn handle_navigation_error(This: *mut nsChannelBSC, result: DWORD) {
    let mut outer_window: *mut HTMLOuterWindow = core::ptr::null_mut::<HTMLOuterWindow>();
    let mut doc: *mut HTMLDocumentObj = core::ptr::null_mut::<HTMLDocumentObj>();
    let mut is_error_url: BOOL = 0;
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut bound: SAFEARRAYBOUND = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut varOut: VARIANT = core::mem::zeroed();
    let mut ind: LONG = 0;
    let mut unk: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    if (*This).is_doc_channel == 0 || (*This).bsc.window.is_null() {
        return;
    }

    outer_window = (*(*This).bsc.window).base.outer_window;

    doc = (*outer_window).doc_obj;
    if doc.is_null() || (*doc).doc_object_service.is_null() || (*doc).client.is_null() {
        return;
    }

    hres = IDocObjectService_IsErrorUrl(
        (*doc).doc_object_service,
        (*outer_window).url as LPCWSTR,
        core::ptr::addr_of_mut!(is_error_url),
    );
    if (hres < 0) || is_error_url != 0 {
        return;
    }

    if (*doc).client_cmdtrg.is_null() {
        return;
    }

    bound.lLbound = 0 as LONG;
    bound.cElements = 8 as ULONG;
    sa = SafeArrayCreate(
        VT_VARIANT as VARTYPE,
        1 as UINT,
        core::ptr::addr_of_mut!(bound),
    );
    if sa.is_null() {
        return;
    }

    ind = 0 as LONG;
    var.n1.n2.vt = VT_I4 as VARTYPE;
    var.n1.n2.n3.lVal = result as LONG;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 1 as LONG;
    var.n1.n2.vt = VT_BSTR as VARTYPE;
    var.n1.n2.n3.bstrVal = (*outer_window).url;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 3 as LONG;
    var.n1.n2.vt = VT_UNKNOWN as VARTYPE;
    var.n1.n2.n3.punkVal = core::ptr::addr_of_mut!((*outer_window).base.IHTMLWindow2_iface) as *mut IUnknown;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    /* FIXME: what are the following fields for? */
    ind = 2 as LONG;
    var.n1.n2.vt = VT_UNKNOWN as VARTYPE;
    var.n1.n2.n3.punkVal = core::ptr::null_mut::<IUnknown>();
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 4 as LONG;
    var.n1.n2.vt = VT_BOOL as VARTYPE;
    var.n1.n2.n3.boolVal = FALSE as VARIANT_BOOL;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 5 as LONG;
    var.n1.n2.vt = VT_BOOL as VARTYPE;
    var.n1.n2.n3.boolVal = FALSE as VARIANT_BOOL;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 6 as LONG;
    var.n1.n2.vt = VT_BSTR as VARTYPE;
    unk = SysAllocString(core::ptr::null::<OLECHAR>());
    var.n1.n2.n3.bstrVal = unk;
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    ind = 7 as LONG;
    var.n1.n2.vt = VT_UNKNOWN as VARTYPE;
    var.n1.n2.n3.punkVal = core::ptr::null_mut::<IUnknown>();
    SafeArrayPutElement(
        sa,
        core::ptr::addr_of_mut!(ind),
        core::ptr::addr_of_mut!(var) as *mut core::ffi::c_void,
    );

    var.n1.n2.vt = VT_ARRAY as VARTYPE;
    var.n1.n2.n3.parray = sa;
    varOut.n1.n2.vt = VT_BOOL as VARTYPE;
    varOut.n1.n2.n3.boolVal = VARIANT_TRUE as VARIANT_BOOL;
    IOleCommandTarget_Exec(
        (*doc).client_cmdtrg,
        core::ptr::addr_of!(CGID_DocHostCmdPriv),
        1 as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(var),
        if hres < 0 {
            core::ptr::null_mut::<VARIANT>()
        } else {
            core::ptr::addr_of_mut!(varOut)
        },
    );

    SysFreeString(unk);
    SafeArrayDestroy(sa);
}

unsafe extern "C" fn nsChannelBSC_stop_binding(bsc: *mut BSCallback, mut result: HRESULT) -> HRESULT {
    let mut This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);
    if result != E_ABORT {
        if result < 0 {
            handle_navigation_error(This, result as DWORD);
        } else if (*This).is_doc_channel != 0 && !(*This).nschannel.is_null() {
            result = async_stop_request(This);
            if result >= 0 {
                return S_OK;
            }
        }
    }
    on_stop_nsrequest(This, result);
    return S_OK;
}

unsafe extern "C" fn nsChannelBSC_read_data(bsc: *mut BSCallback, stream: *mut IStream) -> HRESULT {
    let mut This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);

    return read_stream_data(This, stream);
}

unsafe extern "C" fn handle_redirect(This: *mut nsChannelBSC, new_url: *const WCHAR) -> HRESULT {
    let mut callback: *mut nsRedirectCallback = core::ptr::null_mut();
    let mut sink: *mut nsIChannelEventSink = core::ptr::null_mut();
    let mut new_channel: *mut nsChannel = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(new_url));

    if (*This).nschannel.is_null() || (*(*This).nschannel).notif_callback.is_null() {
        return S_OK;
    }

    nsres = nsIInterfaceRequestor_GetInterface(
        (*(*This).nschannel).notif_callback,
        core::ptr::addr_of!(IID_nsIChannelEventSink),
        core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        return S_OK;
    }

    hres = create_redirect_nschannel(new_url, (*This).nschannel, core::ptr::addr_of_mut!(new_channel));
    if hres >= 0 {
        TRACE!("%p %p->%p\n", This, (*This).nschannel, new_channel);

        hres = create_redirect_callback(new_channel, This, core::ptr::addr_of_mut!(callback));
        nsIHttpChannel_Release(core::ptr::addr_of_mut!((*new_channel).nsIHttpChannel_iface));
    }

    if hres >= 0 {
        nsres = nsIChannelEventSink_AsyncOnChannelRedirect(
            sink,
            core::ptr::addr_of_mut!((*(*This).nschannel).nsIHttpChannel_iface) as *mut nsIChannel,
            core::ptr::addr_of_mut!((*(*callback).nschannel).nsIHttpChannel_iface) as *mut nsIChannel,
            REDIRECT_TEMPORARY, /* FIXME */
            core::ptr::addr_of_mut!((*callback).nsIAsyncVerifyRedirectCallback_iface),
        );

        if NS_FAILED(nsres) {
            FIXME!("AsyncOnChannelRedirect failed: %08x\n", hres);
        } else if (*This).nschannel != (*callback).nschannel {
            FIXME!("nschannel not updated\n");
        }

        nsIAsyncVerifyRedirectCallback_Release(core::ptr::addr_of_mut!((*callback).nsIAsyncVerifyRedirectCallback_iface));
    }

    nsIChannelEventSink_Release(sink);
    return hres;
}

unsafe extern "C" fn is_supported_doc_mime(mime: *const WCHAR) -> BOOL {
    let mut nscat: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut mimea: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    mimea = heap_strdupWtoA(mime as LPCWSTR);
    if mimea.is_null() {
        return (FALSE) as BOOL;
    }
    nscat = get_nscategory_entry(
        b"Gecko-Content-Viewers\0".as_ptr() as *const core::ffi::c_char,
        mimea,
    );
    ret = (!nscat.is_null()
        && strcmp(
            nscat,
            b"@mozilla.org/content/document-loader-factory;1\0".as_ptr() as *const core::ffi::c_char,
        ) == 0) as core::ffi::c_int as BOOL;
    heap_free(mimea as *mut core::ffi::c_void);
    nsfree(nscat as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn get_moniker_uri(mut mon: *mut IMoniker) -> *mut IUri {
    let mut uri_container: *mut IUriContainer = ::core::ptr::null_mut::<IUriContainer>();
    let mut ret: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    hres = IMoniker_QueryInterface(
        mon,
        &raw const IID_IUriContainer,
        &raw mut uri_container as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IUriContainer_GetIUri(uri_container, &raw mut ret);
        IUriContainer_Release(uri_container);
        if hres < 0 {
            return ::core::ptr::null_mut::<IUri>();
        }
    } else if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"get_moniker_uri\0" as *const u8 as *const ::core::ffi::c_char,
            1469 as ::core::ffi::c_int,
            b"No IUriContainer\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return ret;
}

unsafe extern "C" fn handle_extern_mime_navigation(mut This: *mut nsChannelBSC) {
    let mut webbrowser_priv: *mut IWebBrowserPriv2IE9 = ::core::ptr::null_mut::<IWebBrowserPriv2IE9>();
    let mut cmdtrg: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
    let mut doc_obj: *mut HTMLDocumentObj = ::core::ptr::null_mut::<HTMLDocumentObj>();
    let mut bind_ctx: *mut IBindCtx = ::core::ptr::null_mut::<IBindCtx>();
    let mut uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut flags: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hres: HRESULT = 0;

    if (*This).bsc.window.is_null()
        || (*(*This).bsc.window).base.outer_window.is_null()
        || (*(*(*This).bsc.window).base.outer_window).doc_obj.is_null()
    {
        return;
    }

    doc_obj = (*(*(*This).bsc.window).base.outer_window).doc_obj;

    hres = IOleClientSite_QueryInterface(
        (*doc_obj).client,
        &raw const IID_IOleCommandTarget,
        &raw mut cmdtrg as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        IOleCommandTarget_Exec(
            cmdtrg,
            &raw const CGID_ShellDocView,
            62 as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<VARIANT>(),
            ::core::ptr::null_mut::<VARIANT>(),
        );
        IOleCommandTarget_Release(cmdtrg);
    }

    set_document_navigation(doc_obj, (FALSE) as BOOL);

    if (*doc_obj).webbrowser.is_null() {
        return;
    }

    uri = get_moniker_uri((*This).bsc.mon);
    if uri.is_null() {
        return;
    }

    hres = CreateBindCtx(0 as DWORD, &raw mut bind_ctx);
    if hres < 0 {
        IUri_Release(uri);
        return;
    }

    flags.n1.n2.vt = VT_I4 as VARTYPE;
    flags.n1.n2.n3.lVal = navHyperlink as LONG;

    hres = IUnknown_QueryInterface(
        (*doc_obj).webbrowser,
        &raw const IID_IWebBrowserPriv2IE8,
        &raw mut webbrowser_priv as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IWebBrowserPriv2IE9_NavigateWithBindCtx2(
            webbrowser_priv,
            uri,
            &raw mut flags,
            ::core::ptr::null_mut::<VARIANT>(),
            ::core::ptr::null_mut::<VARIANT>(),
            ::core::ptr::null_mut::<VARIANT>(),
            bind_ctx,
            ::core::ptr::null_mut::<OLECHAR>(),
            0 as DWORD,
        );
        IWebBrowserPriv2IE9_Release(webbrowser_priv);
    } else {
        let mut webbrowser_priv_old: *mut IWebBrowserPriv = ::core::ptr::null_mut::<IWebBrowserPriv>();
        let mut uriv: VARIANT = core::mem::zeroed::<VARIANT>();

        hres = IUnknown_QueryInterface(
            (*doc_obj).webbrowser,
            &raw const IID_IWebBrowserPriv,
            &raw mut webbrowser_priv_old as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 {
            uriv.n1.n2.vt = VT_BSTR as VARTYPE;
            IUri_GetDisplayUri(uri, &raw mut uriv.n1.n2.n3.bstrVal);

            hres = IWebBrowserPriv_NavigateWithBindCtx(
                webbrowser_priv_old,
                &raw mut uriv,
                &raw mut flags,
                ::core::ptr::null_mut::<VARIANT>(),
                ::core::ptr::null_mut::<VARIANT>(),
                ::core::ptr::null_mut::<VARIANT>(),
                bind_ctx,
                ::core::ptr::null_mut::<OLECHAR>(),
            );

            SysFreeString(uriv.n1.n2.n3.bstrVal);
            IWebBrowserPriv_Release(webbrowser_priv_old);
        }
    }

    IUri_Release(uri);
}

unsafe extern "C" fn nsChannelBSC_on_progress(bsc: *mut BSCallback, status_code: ULONG, status_text: LPCWSTR) -> HRESULT {
    let mut This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);

    'sw: {
        if status_code == BINDSTATUS_MIMETYPEAVAILABLE {
            if (*This).is_doc_channel != 0 && is_supported_doc_mime(status_text) == 0 {
                handle_extern_mime_navigation(This);

                (*This).nschannel = core::ptr::null_mut();
            }

            if (*This).nschannel.is_null() {
                return S_OK;
            }

            heap_free((*(*This).nschannel).content_type as *mut core::ffi::c_void);
            (*(*This).nschannel).content_type = heap_strdupWtoA(status_text);
            break 'sw;
        } else if status_code == BINDSTATUS_REDIRECTING {
            return handle_redirect(This, status_text);
        } else if status_code == BINDSTATUS_BEGINDOWNLOADDATA {
            let mut http_info: *mut IWinInetHttpInfo = core::ptr::null_mut();
            let mut status: DWORD = 0;
            let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
            let mut hres: HRESULT;

            if (*This).bsc.binding.is_null() {
                break 'sw;
            }

            hres = IBinding_QueryInterface(
                (*This).bsc.binding,
                &raw const IID_IWinInetHttpInfo,
                &raw mut http_info as *mut *mut core::ffi::c_void,
            );
            if hres < 0 {
                break 'sw;
            }

            hres = IWinInetHttpInfo_QueryInfo(
                http_info,
                (HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER) as DWORD,
                &raw mut status as LPVOID,
                &raw mut size,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            IWinInetHttpInfo_Release(http_info);
            if hres < 0 || status == HTTP_STATUS_OK {
                break 'sw;
            }

            handle_navigation_error(This, status);
        }
    }

    return S_OK;
}

unsafe extern "C" fn process_response_status_text(
    mut header: *const WCHAR,
    header_end: *const WCHAR,
    status_text: *mut *mut core::ffi::c_char,
) -> HRESULT {
    header = strchrW(header.offset(1 as isize), ' ' as WCHAR);
    if header.is_null() || header >= header_end {
        return E_FAIL;
    }
    header = strchrW(header.offset(1 as isize), ' ' as WCHAR);
    if header.is_null() || header >= header_end {
        return E_FAIL;
    }
    header = header.offset(1);

    *status_text = heap_strndupWtoU(
        header,
        header_end.offset_from(header) as core::ffi::c_uint,
    );

    if (*status_text).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn nsChannelBSC_on_response(
    mut bsc: *mut BSCallback,
    mut response_code: DWORD,
    mut response_headers: LPCWSTR,
) -> HRESULT {
    let mut This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hres: HRESULT = 0;
    (*This).response_processed = TRUE;
    (*(*This).nschannel).response_status = response_code as UINT32;
    if !response_headers.is_null() {
        let mut headers: *const WCHAR = ::core::ptr::null::<WCHAR>();
        headers = strchrW(response_headers as *const WCHAR, '\r' as WCHAR);
        hres = process_response_status_text(response_headers as *const WCHAR, headers, &raw mut str);
        if hres < 0 {
            WARN!("parsing headers failed: %08x\n", hres);
            return hres;
        }
        heap_free((*(*This).nschannel).response_status_text as *mut ::core::ffi::c_void);
        (*(*This).nschannel).response_status_text = str;
        if !headers.is_null()
            && *headers.offset(1 as isize) == '\n' as WCHAR
        {
            headers = headers.offset(2 as isize);
            hres = process_response_headers(This, headers);
            if hres < 0 {
                WARN!("parsing headers failed: %08x\n", hres);
                return hres;
            }
        }
    }
    return S_OK;
}

unsafe extern "C" fn nsChannelBSC_beginning_transaction(bsc: *mut BSCallback, additional_headers: *mut *mut WCHAR) -> HRESULT {
    let This: *mut nsChannelBSC = nsChannelBSC_from_BSCallback(bsc);
    let mut iter: *mut http_header_t = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut ptr: *mut WCHAR = core::ptr::null_mut();

    static content_lengthW: [WCHAR; 15] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0065,
    0x006E, 0x0067, 0x0074, 0x0068, 0x0000,
];

    if (*This).nschannel.is_null() {
        return S_FALSE;
    }

    iter = ((*(*This).nschannel).request_headers.next as *mut i8).offset(
        -(core::mem::offset_of!(http_header_t, entry) as isize),
    ) as *mut http_header_t;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*(*This).nschannel).request_headers) {
        'body: {
            if strcmpW((*iter).header, core::ptr::addr_of!(content_lengthW) as *const WCHAR) != 0 {
                len += strlenW((*iter).header) + 2 + strlenW((*iter).data) + 2;
            }
            let _ = 0;
        }
        iter = ((*iter).entry.next as *mut i8).offset(
            -(core::mem::offset_of!(http_header_t, entry) as isize),
        ) as *mut http_header_t;
    }

    if len == 0 {
        return S_OK;
    }

    ptr = CoTaskMemAlloc(
        ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    *additional_headers = ptr;
    if ptr.is_null() {
        return E_OUTOFMEMORY;
    }

    iter = ((*(*This).nschannel).request_headers.next as *mut i8).offset(
        -(core::mem::offset_of!(http_header_t, entry) as isize),
    ) as *mut http_header_t;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*(*This).nschannel).request_headers) {
        'body: {
            if !(strcmpW((*iter).header, core::ptr::addr_of!(content_lengthW) as *const WCHAR) == 0) {
                // fall through to copy body
            } else {
                break 'body;
            }

            len = strlenW((*iter).header);
            memcpy(
                ptr as *mut core::ffi::c_void,
                (*iter).header as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            ptr = ptr.offset(len as isize);

            *ptr = ':' as WCHAR;
            ptr = ptr.offset(1);
            *ptr = ' ' as WCHAR;
            ptr = ptr.offset(1);

            len = strlenW((*iter).data);
            memcpy(
                ptr as *mut core::ffi::c_void,
                (*iter).data as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            ptr = ptr.offset(len as isize);

            *ptr = '\r' as WCHAR;
            ptr = ptr.offset(1);
            *ptr = '\n' as WCHAR;
            ptr = ptr.offset(1);
        }
        iter = ((*iter).entry.next as *mut i8).offset(
            -(core::mem::offset_of!(http_header_t, entry) as isize),
        ) as *mut http_header_t;
    }

    *ptr = 0;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_channelbsc(
    mut mon: *mut IMoniker,
    mut headers: *const WCHAR,
    mut post_data: *mut BYTE,
    mut post_data_size: DWORD,
    mut is_doc_binding: BOOL,
    mut retval: *mut *mut nsChannelBSC,
) -> HRESULT {
    let mut ret: *mut nsChannelBSC = core::ptr::null_mut();
    let mut bindf: DWORD = 0;

    ret = heap_alloc_zero(core::mem::size_of::<nsChannelBSC>()) as *mut nsChannelBSC;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    bindf = (BINDF_ASYNCHRONOUS | BINDF_ASYNCSTORAGE | BINDF_PULLDATA) as DWORD;
    if post_data_size != 0 {
        bindf |= (BINDF_FORMS_SUBMIT | BINDF_PRAGMA_NO_CACHE | BINDF_HYPERLINK | BINDF_GETNEWESTVERSION) as DWORD;
    }

    init_bscallback(
        core::ptr::addr_of_mut!((*ret).bsc),
        core::ptr::addr_of!(nsChannelBSCVtbl),
        mon,
        bindf,
    );
    (*ret).is_doc_channel = is_doc_binding;

    if !headers.is_null() {
        (*ret).bsc.request_data.headers =
            heap_strdupW(headers as LPCWSTR) as *mut WCHAR;
        if (*ret).bsc.request_data.headers.is_null() {
            IBindStatusCallback_Release(core::ptr::addr_of_mut!((*ret).bsc.IBindStatusCallback_iface));
            return E_OUTOFMEMORY;
        }
    }

    if !post_data.is_null() {
        (*ret).bsc.request_data.post_data = GlobalAlloc(
            0 as UINT,
            post_data_size.wrapping_add(1) as SIZE_T,
        );
        if (*ret).bsc.request_data.post_data.is_null() {
            release_request_data(core::ptr::addr_of_mut!((*ret).bsc.request_data));
            IBindStatusCallback_Release(core::ptr::addr_of_mut!((*ret).bsc.IBindStatusCallback_iface));
            return E_OUTOFMEMORY;
        }

        memcpy(
            (*ret).bsc.request_data.post_data as *mut core::ffi::c_void,
            post_data as *const core::ffi::c_void,
            post_data_size as usize,
        );
        *((*ret).bsc.request_data.post_data as *mut BYTE).offset(post_data_size as isize) =
            0 as BYTE;
        (*ret).bsc.request_data.post_data_len = post_data_size as ULONG;
    }

    *retval = ret;
    return S_OK;
}

unsafe extern "C" fn start_doc_binding_proc(_task: *mut task_t) {
    let task: *mut start_doc_binding_task_t = _task as *mut start_doc_binding_task_t;

    set_current_mon((*task).window, (*(*(*task).pending_window).bscallback).bsc.mon, BINDING_NAVIGATED);
    start_binding((*task).pending_window, core::ptr::addr_of_mut!((*(*(*task).pending_window).bscallback).bsc), core::ptr::null_mut::<IBindCtx>());
}

unsafe extern "C" fn start_doc_binding_task_destr(_task: *mut task_t) {
    let task: *mut start_doc_binding_task_t = _task as *mut start_doc_binding_task_t;
    IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*task).pending_window).base.IHTMLWindow2_iface));
    heap_free(task);
}
#[no_mangle]
pub unsafe extern "C" fn async_start_doc_binding(
    mut window: *mut HTMLOuterWindow,
    mut pending_window: *mut HTMLInnerWindow,
) -> HRESULT {
    let mut task: *mut start_doc_binding_task_t =
        ::core::ptr::null_mut::<start_doc_binding_task_t>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/navigate.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"async_start_doc_binding\0" as *const u8 as *const ::core::ffi::c_char,
            1769 as ::core::ffi::c_int,
            b"%p\n\0" as *const u8 as *const ::core::ffi::c_char,
            pending_window,
        );
    }
    task = heap_alloc(::core::mem::size_of::<start_doc_binding_task_t>() as size_t)
        as *mut start_doc_binding_task_t;
    if task.is_null() {
        return E_OUTOFMEMORY;
    }
    (*task).window = window;
    (*task).pending_window = pending_window;
    IHTMLWindow2_AddRef(&raw mut (*pending_window).base.IHTMLWindow2_iface);
    return push_task(
        &raw mut (*task).header,
        Some(start_doc_binding_proc as unsafe extern "C" fn(*mut task_t) -> ()),
        Some(start_doc_binding_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
        (*pending_window).task_magic,
    );
}
#[no_mangle]
pub unsafe extern "C" fn abort_window_bindings(window: *mut HTMLInnerWindow) {
    let mut iter: *mut BSCallback = core::ptr::null_mut::<BSCallback>();

    remove_target_tasks((*window).task_magic);

    while list_empty(core::ptr::addr_of_mut!((*window).bindings)) == 0 {
        iter = ((*window).bindings.next as *mut u8)
            .sub(core::mem::offset_of!(BSCallback, entry)) as *mut BSCallback;

        IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*iter).IBindStatusCallback_iface));

        if !(*iter).binding.is_null() {
            IBinding_Abort((*iter).binding);
        } else {
            (*(*iter).vtbl).stop_binding.expect("non-null function pointer")(
                iter,
                E_ABORT,
            );
        }

        (*iter).window = core::ptr::null_mut::<HTMLInnerWindow>();
        list_remove(core::ptr::addr_of_mut!((*iter).entry));
        list_init(core::ptr::addr_of_mut!((*iter).entry));

        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*iter).IBindStatusCallback_iface));
    }

    if !(*window).bscallback.is_null() {
        IBindStatusCallback_Release(core::ptr::addr_of_mut!(
            (*(*window).bscallback).bsc.IBindStatusCallback_iface
        ));
        (*window).bscallback = core::ptr::null_mut::<nsChannelBSC>();
    }

    if !(*window).mon.is_null() {
        IMoniker_Release((*window).mon);
        (*window).mon = core::ptr::null_mut::<IMoniker>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn channelbsc_load_stream(
    pending_window: *mut HTMLInnerWindow,
    mon: *mut IMoniker,
    stream: *mut IStream,
) -> HRESULT {
    let bscallback: *mut nsChannelBSC = (*pending_window).bscallback;
    let mut hres: HRESULT = S_OK;

    if (*bscallback).nschannel.is_null() {
        ERR!("NULL nschannel\n");
        return E_FAIL;
    }

    (*(*bscallback).nschannel).content_type =
        heap_strdupA(b"text/html\0" as *const u8 as *const i8);
    if (*(*bscallback).nschannel).content_type.is_null() {
        return E_OUTOFMEMORY;
    }

    set_current_mon((*pending_window).base.outer_window, mon, 0);

    (*bscallback).bsc.window = pending_window;
    if !stream.is_null() {
        hres = read_stream_data(bscallback, stream);
    }
    if hres >= 0 {
        hres = async_stop_request(bscallback);
    }
    if hres < 0 {
        IBindStatusCallback_OnStopBinding(
            core::ptr::addr_of_mut!((*bscallback).bsc.IBindStatusCallback_iface),
            hres,
            ERROR_SUCCESS,
        );
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn channelbsc_set_channel(This: *mut nsChannelBSC, channel: *mut nsChannel, listener: *mut nsIStreamListener, context: *mut nsISupports) {
    nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*channel).nsIHttpChannel_iface));
    (*This).nschannel = channel;

    nsIStreamListener_AddRef(listener);
    (*This).nslistener = listener;

    if !context.is_null() {
        nsISupports_AddRef(context);
        (*This).nscontext = context;
    }

    if !(*This).bsc.request_data.headers.is_null() {
        let mut hres: HRESULT;

        hres = parse_headers((*This).bsc.request_data.headers, core::ptr::addr_of_mut!((*channel).request_headers));
        heap_free((*This).bsc.request_data.headers as *mut core::ffi::c_void);
        (*This).bsc.request_data.headers = core::ptr::null_mut();
        if hres < 0 {
            WARN!("parse_headers failed: %08x\n", hres);
        }
    }
}

unsafe extern "C" fn navigate_javascript_proc(_task: *mut task_t) {
    let task: *mut navigate_javascript_task_t = _task as *mut navigate_javascript_task_t;
    let window: *mut HTMLOuterWindow = (*task).window;
    let mut v: VARIANT = core::mem::zeroed();
    let mut code: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    static jscriptW: [u16; 8] = [0x006Au16, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000];

    (*(*task).window).readystate = READYSTATE_COMPLETE;

    hres = IUri_GetPath((*task).uri, core::ptr::addr_of_mut!(code));
    if hres < 0 {
        return;
    }

    hres = UrlUnescapeW(
        code,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        URL_UNESCAPE_INPLACE,
    );
    if hres < 0 {
        SysFreeString(code);
        return;
    }

    set_download_state((*window).doc_obj, 1);

    *V_VT(core::ptr::addr_of_mut!(v)) = VT_EMPTY;
    hres = exec_script(
        (*window).base.inner_window,
        code,
        jscriptW.as_ptr(),
        core::ptr::addr_of_mut!(v),
    );
    SysFreeString(code);
    if hres >= 0 && *V_VT(core::ptr::addr_of_mut!(v)) != VT_EMPTY {
        VariantClear(core::ptr::addr_of_mut!(v));
    }

    if !(*(*window).doc_obj).view_sink.is_null() {
        IAdviseSink_OnViewChange(
            (*(*window).doc_obj).view_sink,
            DVASPECT_CONTENT,
            -1,
        );
    }

    set_download_state((*window).doc_obj, 0);
}

unsafe extern "C" fn navigate_javascript_task_destr(_task: *mut task_t) {
    let task: *mut navigate_javascript_task_t = _task as *mut navigate_javascript_task_t;
    IUri_Release((*task).uri);
    heap_free(task as *mut core::ffi::c_void);
}

unsafe extern "C" fn navigate_proc(_task: *mut task_t) {
    let task: *mut navigate_task_t = _task as *mut navigate_task_t;
    let mut hres: HRESULT = 0;

    hres = set_moniker((*task).window, (*task).mon, (*task).uri, core::ptr::null_mut(), (*task).bscallback, (TRUE) as BOOL);
    if hres >= 0 {
        set_current_mon((*task).window, (*(*task).bscallback).bsc.mon, (*task).flags);
        set_current_uri((*task).window, (*task).uri);
        start_binding((*(*task).window).pending_window, core::ptr::addr_of_mut!((*(*task).bscallback).bsc), core::ptr::null_mut());
    }
}

unsafe extern "C" fn navigate_task_destr(_task: *mut task_t) {
    let task: *mut navigate_task_t = _task as *mut navigate_task_t;
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*(*task).bscallback).bsc.IBindStatusCallback_iface));
    IMoniker_Release((*task).mon);
    IUri_Release((*task).uri);
    heap_free(task);
}

unsafe extern "C" fn navigate_fragment(window: *mut HTMLOuterWindow, uri: *mut IUri) -> HRESULT {
    let mut nslocation: *mut nsIDOMLocation = core::ptr::null_mut();
    let mut nsfrag_str: nsAString = core::mem::zeroed();
    let mut selector: *mut WCHAR = core::ptr::null_mut();
    let mut frag: BSTR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    let selector_formatW: [u16; 11] = [
    0x0061u16, 0x005B, 0x0069, 0x0064, 0x003D, 0x0022, 0x0025, 0x0073, 0x0022, 0x005D,
    0x0000,
];

    set_current_uri(window, uri);

    nsres = nsIDOMWindow_GetLocation((*window).nswindow, &mut nslocation);
    if nsres < 0 || nslocation.is_null() {
        return E_FAIL;
    }

    hres = IUri_GetFragment(uri, &mut frag);
    if hres < 0 {
        nsIDOMLocation_Release(nslocation);
        return hres;
    }

    nsAString_InitDepend(&mut nsfrag_str, frag);
    nsres = nsIDOMLocation_SetHash(nslocation, &mut nsfrag_str);
    nsAString_Finish(&mut nsfrag_str);
    nsIDOMLocation_Release(nslocation);
    if NS_FAILED(nsres) {
        ERR!("SetHash failed: %08x\n", nsres);
    }

    /*
     * IE supports scrolling to anchor elements with "#hash" ids (note that '#' is part of the id),
     * while Gecko scrolls only to elements with "hash" ids. We scroll the page ourselves if
     * a[id="#hash"] element can be found.
     */
    selector = heap_alloc(
        core::mem::size_of::<[u16; 11]>()
            + (SysStringLen(frag) as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if !selector.is_null() {
        let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
        let mut selector_str: nsAString = core::mem::zeroed();

        sprintfW(selector, selector_formatW.as_ptr(), frag);
        nsAString_InitDepend(&mut selector_str, selector);
        /* NOTE: Gecko doesn't set result to NULL if there is no match, so nselem must be initialized */
        nsres = nsIDOMHTMLDocument_QuerySelector(
            (*(*(*window).base.inner_window).doc).nsdoc,
            &mut selector_str,
            &mut nselem,
        );
        nsAString_Finish(&mut selector_str);
        heap_free(selector);
        if NS_SUCCEEDED(nsres) && !nselem.is_null() {
            let mut html_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();

            nsres = nsIDOMElement_QueryInterface(
                nselem,
                &IID_nsIDOMHTMLElement,
                &mut html_elem as *mut *mut nsIDOMHTMLElement as *mut *mut core::ffi::c_void,
            );
            nsIDOMElement_Release(nselem);
            if NS_SUCCEEDED(nsres) {
                nsIDOMHTMLElement_ScrollIntoView(html_elem, TRUE, 1);
                nsIDOMHTMLElement_Release(html_elem);
            }
        }
    }

    SysFreeString(frag);

    if !(*(*window).doc_obj).doc_object_service.is_null() {
        IDocObjectService_FireNavigateComplete2(
            (*(*window).doc_obj).doc_object_service,
            core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface),
            0x10,
        );
        IDocObjectService_FireDocumentComplete(
            (*(*window).doc_obj).doc_object_service,
            core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface),
            0,
        );
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn super_navigate(
    mut window: *mut HTMLOuterWindow,
    mut uri: *mut IUri,
    mut flags: DWORD,
    mut headers: *const WCHAR,
    mut post_data: *mut BYTE,
    mut post_data_size: DWORD,
) -> HRESULT {
    let mut bsc: *mut nsChannelBSC = core::ptr::null_mut::<nsChannelBSC>();
    let mut uri_nofrag: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut mon: *mut IMoniker = core::ptr::null_mut::<IMoniker>();
    let mut scheme: DWORD = 0;
    let mut hres: HRESULT = 0;

    uri_nofrag = get_uri_nofrag(uri);
    if uri_nofrag.is_null() {
        return E_FAIL;
    }

    if !(*(*window).doc_obj).client.is_null() && (flags & BINDING_REFRESH) == 0 {
        let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();

        hres = IOleClientSite_QueryInterface(
            (*(*window).doc_obj).client,
            core::ptr::addr_of!(IID_IOleCommandTarget),
            core::ptr::addr_of_mut!(cmdtrg) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            let mut in_: VARIANT = tagVARIANT {
                n1: C2RustUnnamed_11 {
                    n2: __tagVARIANT {
                        vt: 0,
                        wReserved1: 0,
                        wReserved2: 0,
                        wReserved3: 0,
                        n3: C2RustUnnamed_12 { cVal: 0 },
                    },
                },
            };
            let mut out: VARIANT = tagVARIANT {
                n1: C2RustUnnamed_11 {
                    n2: __tagVARIANT {
                        vt: 0,
                        wReserved1: 0,
                        wReserved2: 0,
                        wReserved3: 0,
                        n3: C2RustUnnamed_12 { cVal: 0 },
                    },
                },
            };
            let mut url_str: BSTR = core::ptr::null_mut::<OLECHAR>();

            hres = IUri_GetDisplayUri(uri_nofrag, core::ptr::addr_of_mut!(url_str));
            if hres >= 0 {
                in_.n1.n2.vt = VT_BSTR as VARTYPE;
                in_.n1.n2.n3.bstrVal = url_str;
                out.n1.n2.vt = VT_BOOL as VARTYPE;
                out.n1.n2.n3.boolVal = VARIANT_TRUE;

                hres = IOleCommandTarget_Exec(
                    cmdtrg,
                    core::ptr::addr_of!(CGID_ShellDocView),
                    67 as DWORD,
                    0 as DWORD,
                    core::ptr::addr_of_mut!(in_),
                    core::ptr::addr_of_mut!(out),
                );
                IOleCommandTarget_Release(cmdtrg);
                if hres >= 0 {
                    VariantClear(core::ptr::addr_of_mut!(out));
                }
                SysFreeString(url_str);
            }
        }
    }

    if (flags & BINDING_NOFRAG) == 0
        && !(*window).uri_nofrag.is_null()
        && post_data_size == 0 as DWORD
    {
        let mut eq: BOOL = 0;

        hres = IUri_IsEqual(
            uri_nofrag,
            (*window).uri_nofrag,
            core::ptr::addr_of_mut!(eq),
        );
        if hres >= 0 && eq != 0 {
            IUri_Release(uri_nofrag);
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/navigate.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"super_navigate\0" as *const u8 as *const core::ffi::c_char,
                    2064 as core::ffi::c_int,
                    b"fragment navigate\n\0" as *const u8 as *const core::ffi::c_char,
                );
            }
            return navigate_fragment(window, uri);
        }
    }

    hres = CreateURLMonikerEx2(
        core::ptr::null_mut::<IMoniker>(),
        uri_nofrag,
        core::ptr::addr_of_mut!(mon),
        URL_MK_UNIFORM as DWORD,
    );
    IUri_Release(uri_nofrag);
    if hres < 0 {
        return hres;
    }

    /* FIXME: Why not set_ready_state? */
    (*window).readystate = READYSTATE_UNINITIALIZED;

    hres = create_channelbsc(
        mon,
        headers,
        post_data,
        post_data_size,
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!(bsc),
    );
    if hres < 0 {
        IMoniker_Release(mon);
        return hres;
    }

    prepare_for_binding(
        core::ptr::addr_of_mut!((*(*window).doc_obj).basedoc),
        mon,
        flags,
    );

    hres = IUri_GetScheme(uri, core::ptr::addr_of_mut!(scheme));
    if hres >= 0 && scheme == URL_SCHEME_JAVASCRIPT as DWORD {
        let mut task: *mut navigate_javascript_task_t =
            core::ptr::null_mut::<navigate_javascript_task_t>();

        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bsc).bsc.IBindStatusCallback_iface));
        IMoniker_Release(mon);

        task = heap_alloc(core::mem::size_of::<navigate_javascript_task_t>() as size_t)
            as *mut navigate_javascript_task_t;
        if task.is_null() {
            return E_OUTOFMEMORY;
        }

        /* Why silently? */
        (*window).readystate = READYSTATE_COMPLETE;
        if (flags & BINDING_FROMHIST) == 0 {
            call_docview_84((*window).doc_obj);
        }

        IUri_AddRef(uri);
        (*task).window = window;
        (*task).uri = uri;
        hres = push_task(
            core::ptr::addr_of_mut!((*task).header),
            Some(navigate_javascript_proc as unsafe extern "C" fn(*mut task_t) -> ()),
            Some(navigate_javascript_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
            (*window).task_magic,
        );
    } else if (flags & BINDING_SUBMIT) != 0 {
        hres = set_moniker(
            window,
            mon,
            uri,
            core::ptr::null_mut::<IBindCtx>(),
            bsc,
            (TRUE) as BOOL,
        );
        if hres >= 0 {
            hres = start_binding(
                (*window).pending_window,
                core::ptr::addr_of_mut!((*bsc).bsc),
                core::ptr::null_mut::<IBindCtx>(),
            );
        }
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bsc).bsc.IBindStatusCallback_iface));
        IMoniker_Release(mon);
    } else {
        let mut task_0: *mut navigate_task_t = core::ptr::null_mut::<navigate_task_t>();

        task_0 = heap_alloc(core::mem::size_of::<navigate_task_t>() as size_t)
            as *mut navigate_task_t;
        if task_0.is_null() {
            IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bsc).bsc.IBindStatusCallback_iface));
            IMoniker_Release(mon);
            return E_OUTOFMEMORY;
        }

        /* Silently and repeated when real loading starts? */
        (*window).readystate = READYSTATE_LOADING;
        if (flags & (BINDING_FROMHIST | BINDING_REFRESH)) == 0 {
            call_docview_84((*window).doc_obj);
        }

        (*task_0).window = window;
        (*task_0).bscallback = bsc;
        (*task_0).flags = flags;
        (*task_0).mon = mon;

        IUri_AddRef(uri);
        (*task_0).uri = uri;
        hres = push_task(
            core::ptr::addr_of_mut!((*task_0).header),
            Some(navigate_proc as unsafe extern "C" fn(*mut task_t) -> ()),
            Some(navigate_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
            (*window).task_magic,
        );
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn navigate_new_window(
    window: *mut HTMLOuterWindow,
    uri: *mut IUri,
    name: *const WCHAR,
    request_data: *mut request_data_t,
    ret: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut web_browser: *mut IWebBrowser2 = core::ptr::null_mut();
    let mut new_window: *mut IHTMLWindow2 = core::ptr::null_mut();
    let mut bind_ctx: *mut IBindCtx = core::ptr::null_mut();
    let mut bsc: *mut nsChannelBSC = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !request_data.is_null() {
        hres = create_channelbsc(
            core::ptr::null_mut::<IMoniker>(),
            (*request_data).headers,
            (*request_data).post_data as *mut BYTE,
            (*request_data).post_data_len as DWORD,
            FALSE as BOOL,
            &raw mut bsc,
        );
    } else {
        hres = create_channelbsc(
            core::ptr::null_mut::<IMoniker>(),
            core::ptr::null::<WCHAR>(),
            core::ptr::null_mut::<BYTE>(),
            0 as DWORD,
            FALSE as BOOL,
            &raw mut bsc,
        );
    }
    if hres < 0 {
        return hres;
    }

    hres = CreateAsyncBindCtx(
        0 as DWORD,
        &raw mut (*bsc).bsc.IBindStatusCallback_iface,
        core::ptr::null_mut::<IEnumFORMATETC>(),
        &raw mut bind_ctx,
    );
    if hres < 0 {
        IBindStatusCallback_Release(&raw mut (*bsc).bsc.IBindStatusCallback_iface);
        return hres;
    }

    hres = CoCreateInstance(
        &raw const CLSID_InternetExplorer,
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_LOCAL_SERVER as DWORD,
        &raw const IID_IWebBrowser2,
        &raw mut web_browser as *mut LPVOID,
    );
    if hres >= 0 {
        let mut target_frame_priv: *mut ITargetFramePriv2 =
            core::ptr::null_mut::<ITargetFramePriv2>();

        hres = IWebBrowser2_QueryInterface(
            web_browser,
            &raw const IID_ITargetFramePriv2,
            &raw mut target_frame_priv as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = ITargetFramePriv2_AggregatedNavigation2(
                target_frame_priv,
                (HLNF_DISABLEWINDOWRESTRICTIONS | HLNF_OPENINNEWWINDOW) as DWORD,
                bind_ctx as LPBC,
                &raw mut (*bsc).bsc.IBindStatusCallback_iface,
                name as LPCWSTR,
                uri,
                &raw const emptyW as LPCWSTR,
            );
            ITargetFramePriv2_Release(target_frame_priv);

            if hres >= 0 {
                hres = do_query_service(
                    web_browser as *mut IUnknown,
                    &raw const SID_SHTMLWindow,
                    &raw const IID_IHTMLWindow2,
                    &raw mut new_window as *mut *mut core::ffi::c_void,
                );
            }
        }
        if hres < 0 {
            IWebBrowser2_Quit(web_browser);
            IWebBrowser2_Release(web_browser);
        }
    } else {
        WARN!("Could not create InternetExplorer instance: %08x\n", hres);
    }

    IBindStatusCallback_Release(&raw mut (*bsc).bsc.IBindStatusCallback_iface);
    IBindCtx_Release(bind_ctx);
    if hres < 0 {
        return hres;
    }

    IWebBrowser2_put_Visible(web_browser, VARIANT_TRUE);
    IWebBrowser2_Release(web_browser);

    if !ret.is_null() {
        *ret = new_window;
    } else {
        IHTMLWindow2_Release(new_window);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn hlink_frame_navigate(doc: *mut HTMLDocument, url: LPCWSTR, nschannel: *mut nsChannel, hlnf: DWORD, cancel: *mut BOOL) -> HRESULT {
    let mut hlink_frame: *mut IHlinkFrame = core::ptr::null_mut::<IHlinkFrame>();
    let mut callback: *mut nsChannelBSC = core::ptr::null_mut::<nsChannelBSC>();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut::<IBindCtx>();
    let mut mon: *mut IMoniker = core::ptr::null_mut::<IMoniker>();
    let mut hlink: *mut IHlink = core::ptr::null_mut::<IHlink>();
    let mut hres: HRESULT;

    *cancel = (FALSE as i32);

    hres = do_query_service(
        (*(*doc).doc_obj).client as *mut IUnknown,
        &raw const IID_IHlinkFrame,
        &raw const IID_IHlinkFrame,
        &raw mut hlink_frame as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return S_OK;
    }

    hres = create_channelbsc(
        core::ptr::null_mut::<IMoniker>(),
        core::ptr::null::<WCHAR>(),
        core::ptr::null_mut::<BYTE>(),
        0,
        (FALSE) as BOOL,
        &raw mut callback,
    );
    if hres < 0 {
        IHlinkFrame_Release(hlink_frame);
        return hres;
    }

    if !nschannel.is_null() {
        read_post_data_stream(
            (*nschannel).post_data_stream,
            (*nschannel).post_data_contains_headers,
            &raw mut (*nschannel).request_headers,
            &raw mut (*callback).bsc.request_data,
        );
    }

    hres = CreateAsyncBindCtx(
        0,
        &raw mut (*callback).bsc.IBindStatusCallback_iface,
        core::ptr::null_mut::<IEnumFORMATETC>(),
        &raw mut bindctx,
    );
    if hres >= 0 {
        hres = CoCreateInstance(
            &raw const CLSID_StdHlink,
            core::ptr::null_mut::<IUnknown>(),
            CLSCTX_INPROC_SERVER,
            &raw const IID_IHlink,
            &raw mut hlink as *mut LPVOID,
        );
    }

    if hres >= 0 {
        hres = CreateURLMoniker(core::ptr::null_mut::<IMoniker>(), url, &raw mut mon);
    }

    if hres >= 0 {
        IHlink_SetMonikerReference(
            hlink,
            HLINKSETF_TARGET,
            mon,
            core::ptr::null::<WCHAR>(),
        );

        if (hlnf & HLNF_OPENINNEWWINDOW) != 0 {
            static wszBlank: [u16; 7] = [0x005Fu16, 0x0062, 0x006C, 0x0061, 0x006E, 0x006B, 0x0000];
            IHlink_SetTargetFrameName(hlink, &raw const wszBlank as LPCWSTR); /* FIXME */
        }

        hres = IHlinkFrame_Navigate(
            hlink_frame,
            hlnf,
            bindctx as LPBC,
            &raw mut (*callback).bsc.IBindStatusCallback_iface,
            hlink,
        );
        IMoniker_Release(mon);
        *cancel = (hres == S_OK) as BOOL;
        hres = S_OK;
    }

    IHlinkFrame_Release(hlink_frame);
    IBindCtx_Release(bindctx);
    IBindStatusCallback_Release(&raw mut (*callback).bsc.IBindStatusCallback_iface);
    return hres;
}

unsafe extern "C" fn navigate_uri(window: *mut HTMLOuterWindow, uri: *mut IUri, display_uri: *const WCHAR, request_data: *const request_data_t, flags: DWORD) -> HRESULT {
    let mut nsuri: *mut nsWineURI = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !(*window).doc_obj.is_null() && !(*(*window).doc_obj).webbrowser.is_null() {
        let mut post_data_len: DWORD = if !request_data.is_null() {
            (*request_data).post_data_len as DWORD
        } else {
            0
        };
        let mut post_data: *mut core::ffi::c_void = if post_data_len != 0 {
            (*request_data).post_data as *mut core::ffi::c_void
        } else {
            core::ptr::null_mut()
        };
        let mut headers: *const WCHAR = if !request_data.is_null() {
            (*request_data).headers
        } else {
            core::ptr::null_mut()
        };

        if flags & BINDING_REFRESH == 0 {
            let mut frame_name: BSTR = core::ptr::null_mut();
            let mut cancel: BOOL = (FALSE) as BOOL;

            if window != (*(*window).doc_obj).basedoc.window {
                hres = IHTMLWindow2_get_name(
                    core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface),
                    core::ptr::addr_of_mut!(frame_name),
                );
                if hres < 0 {
                    return hres;
                }
            }

            hres = IDocObjectService_FireBeforeNavigate2(
                (*(*window).doc_obj).doc_object_service,
                core::ptr::null_mut(),
                display_uri as LPCWSTR,
                0x40,
                frame_name as LPCWSTR,
                post_data as *mut BYTE,
                if post_data_len != 0 {
                    post_data_len.wrapping_add(1)
                } else {
                    0
                },
                headers as LPCWSTR,
                TRUE,
                core::ptr::addr_of_mut!(cancel),
            );
            SysFreeString(frame_name);
            if hres >= 0 && cancel != 0 {
                return S_OK;
            }
        }

        if window == (*(*window).doc_obj).basedoc.window {
            return super_navigate(
                window,
                uri,
                flags,
                headers,
                post_data as *mut BYTE,
                post_data_len,
            );
        }
    }

    if !(*window).doc_obj.is_null() && window == (*(*window).doc_obj).basedoc.window {
        let mut cancel: BOOL = 0;

        hres = hlink_frame_navigate(
            core::ptr::addr_of_mut!((*(*(*window).base.inner_window).doc).basedoc),
            display_uri as LPCWSTR,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(cancel),
        );
        if hres < 0 {
            return hres;
        }

        if cancel != 0 {
            return S_OK;
        }
    }

    hres = create_doc_uri(window, uri, core::ptr::addr_of_mut!(nsuri));
    if hres < 0 {
        return hres;
    }

    hres = load_nsuri(
        window,
        nsuri,
        if !request_data.is_null() {
            (*request_data).post_stream
        } else {
            core::ptr::null_mut()
        },
        core::ptr::null_mut(),
        LOAD_FLAGS_NONE,
    );
    nsISupports_Release(nsuri as *mut nsISupports);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn load_uri(window: *mut HTMLOuterWindow, uri: *mut IUri, flags: DWORD) -> HRESULT {
    let mut display_uri: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUri_GetDisplayUri(uri, core::ptr::addr_of_mut!(display_uri));
    if hres < 0 {
        return hres;
    }

    hres = navigate_uri(window, uri, display_uri as *const WCHAR, core::ptr::null(), flags);
    SysFreeString(display_uri);
    return hres;
}

unsafe extern "C" fn translate_uri(window: *mut HTMLOuterWindow, orig_uri: *mut IUri, ret_display_uri: *mut BSTR, ret_uri: *mut *mut IUri) -> HRESULT {
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut display_uri: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = IUri_GetDisplayUri(orig_uri, core::ptr::addr_of_mut!(display_uri));
    if hres < 0 {
        return hres;
    }
    if !(*window).doc_obj.is_null() && !(*(*window).doc_obj).hostui.is_null() {
        let mut translated_url: *mut OLECHAR = core::ptr::null_mut();
        hres = IDocHostUIHandler_TranslateUrl(
            (*(*window).doc_obj).hostui,
            0,
            display_uri as *mut OLECHAR,
            core::ptr::addr_of_mut!(translated_url),
        );
        if hres == S_OK && !translated_url.is_null() {
            SysFreeString(display_uri);
            hres = create_uri(translated_url, 0, core::ptr::addr_of_mut!(uri));
            CoTaskMemFree(translated_url as LPVOID);
            if hres < 0 {
                return hres;
            }

            hres = IUri_GetDisplayUri(uri, core::ptr::addr_of_mut!(display_uri));
            if hres < 0 {
                IUri_Release(uri);
                return hres;
            }
        }
    }

    if uri.is_null() {
        IUri_AddRef(orig_uri);
        uri = orig_uri;
    }

    *ret_display_uri = display_uri;
    *ret_uri = uri;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn submit_form(
    mut window: *mut HTMLOuterWindow,
    mut target: *const WCHAR,
    mut submit_uri: *mut IUri,
    mut post_stream: *mut nsIInputStream,
) -> HRESULT {
    let mut request_data: request_data_t = request_data_t {
        post_stream: core::ptr::null_mut::<nsIInputStream>(),
        headers: core::ptr::null_mut::<WCHAR>(),
        post_data: core::ptr::null_mut::<core::ffi::c_void>(),
        post_data_len: 0,
    };
    let mut hres: HRESULT = 0;
    hres = read_post_data_stream(
        post_stream,
        (TRUE) as BOOL,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(request_data),
    );
    if hres < 0 {
        return hres;
    }
    if !window.is_null() {
        let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
        let mut display_uri: BSTR = core::ptr::null_mut::<OLECHAR>();
        (*window).readystate_locked += 1;
        hres = translate_uri(
            window,
            submit_uri,
            core::ptr::addr_of_mut!(display_uri),
            core::ptr::addr_of_mut!(uri),
        );
        if hres >= 0 {
            hres = navigate_uri(
                window,
                uri,
                display_uri as *const WCHAR,
                core::ptr::addr_of_mut!(request_data),
                (BINDING_NAVIGATED | BINDING_SUBMIT) as DWORD,
            );
            IUri_Release(uri);
            SysFreeString(display_uri);
        }
        (*window).readystate_locked -= 1;
    } else {
        hres = navigate_new_window(
            window,
            submit_uri,
            target,
            core::ptr::addr_of_mut!(request_data),
            core::ptr::null_mut(),
        );
    }
    release_request_data(core::ptr::addr_of_mut!(request_data));
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn navigate_url(
    window: *mut HTMLOuterWindow,
    new_url: *const WCHAR,
    base_uri: *mut IUri,
    flags: DWORD,
) -> HRESULT {
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut nav_uri: *mut IUri = core::ptr::null_mut();
    let mut display_uri: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !new_url.is_null() && !base_uri.is_null() {
        hres = CoInternetCombineUrlEx(
            base_uri,
            new_url as LPCWSTR,
            (URL_ESCAPE_SPACES_ONLY | URL_DONT_ESCAPE_EXTRA_INFO) as DWORD,
            &raw mut nav_uri,
            0 as DWORD_PTR,
        );
    } else {
        hres = create_uri(new_url, 0 as DWORD, &raw mut nav_uri);
    }
    if hres < 0 {
        return hres;
    }

    hres = translate_uri(window, nav_uri, &raw mut display_uri, &raw mut uri);
    IUri_Release(nav_uri);
    if hres < 0 {
        return hres;
    }

    hres = navigate_uri(
        window,
        uri,
        display_uri as *const WCHAR,
        core::ptr::null::<request_data_t>(),
        flags,
    );
    IUri_Release(uri);
    SysFreeString(display_uri);
    return hres;
}

// COM vtable tables — generated from navigate.c by vtbl_gen.py
/// navigate.c:164 `static const nsIInputStreamVtbl nsInputStreamVtbl`  (slot order: rust:types_amd64.rs)
pub static nsInputStreamVtbl: nsIInputStreamVtbl = nsIInputStreamVtbl {
    QueryInterface: Some(nsInputStream_QueryInterface),
    AddRef: Some(nsInputStream_AddRef),
    Release: Some(nsInputStream_Release),
    Close: Some(nsInputStream_Close),
    Available: Some(nsInputStream_Available),
    Read: Some(nsInputStream_Read),
    ReadSegments: Some(nsInputStream_ReadSegments),
    IsNonBlocking: Some(nsInputStream_IsNonBlocking),
};

/// navigate.c:399 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(BindStatusCallback_QueryInterface),
    AddRef: Some(BindStatusCallback_AddRef),
    Release: Some(BindStatusCallback_Release),
    OnStartBinding: Some(BindStatusCallback_OnStartBinding),
    GetPriority: Some(BindStatusCallback_GetPriority),
    OnLowResource: Some(BindStatusCallback_OnLowResource),
    OnProgress: Some(BindStatusCallback_OnProgress),
    OnStopBinding: Some(BindStatusCallback_OnStopBinding),
    GetBindInfo: Some(BindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(BindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(BindStatusCallback_OnObjectAvailable),
};

/// navigate.c:484 `static const IHttpNegotiate2Vtbl HttpNegotiate2Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpNegotiate2Vtbl: IHttpNegotiate2Vtbl = IHttpNegotiate2Vtbl {
    QueryInterface: Some(HttpNegotiate_QueryInterface),
    AddRef: Some(HttpNegotiate_AddRef),
    Release: Some(HttpNegotiate_Release),
    BeginningTransaction: Some(HttpNegotiate_BeginningTransaction),
    OnResponse: Some(HttpNegotiate_OnResponse),
    GetRootSecurityId: Some(HttpNegotiate_GetRootSecurityId),
};

/// navigate.c:533 `static const IInternetBindInfoVtbl InternetBindInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetBindInfoVtbl: IInternetBindInfoVtbl = IInternetBindInfoVtbl {
    QueryInterface: Some(InternetBindInfo_QueryInterface),
    AddRef: Some(InternetBindInfo_AddRef),
    Release: Some(InternetBindInfo_Release),
    GetBindInfo: Some(InternetBindInfo_GetBindInfo),
    GetBindString: Some(InternetBindInfo_GetBindString),
};

/// navigate.c:577 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(BSCServiceProvider_QueryInterface),
    AddRef: Some(BSCServiceProvider_AddRef),
    Release: Some(BSCServiceProvider_Release),
    QueryService: Some(BSCServiceProvider_QueryService),
};

/// navigate.c:1167 `static const nsIAsyncVerifyRedirectCallbackVtbl nsAsyncVerifyRedirectCallbackVtbl`  (slot order: rust:types_amd64.rs)
pub static nsAsyncVerifyRedirectCallbackVtbl: nsIAsyncVerifyRedirectCallbackVtbl = nsIAsyncVerifyRedirectCallbackVtbl {
    QueryInterface: Some(nsAsyncVerifyRedirectCallback_QueryInterface),
    AddRef: Some(nsAsyncVerifyRedirectCallback_AddRef),
    Release: Some(nsAsyncVerifyRedirectCallback_Release),
    OnRedirectVerifyCallback: Some(nsAsyncVerifyRedirectCallback_OnRedirectVerifyCallback),
};

/// navigate.c:1689 `static const BSCallbackVtbl nsChannelBSCVtbl`  (slot order: rust:types_amd64.rs)
pub static nsChannelBSCVtbl: BSCallbackVtbl = BSCallbackVtbl {
    destroy: Some(nsChannelBSC_destroy),
    init_bindinfo: Some(nsChannelBSC_init_bindinfo),
    start_binding: Some(nsChannelBSC_start_binding),
    stop_binding: Some(nsChannelBSC_stop_binding),
    read_data: Some(nsChannelBSC_read_data),
    on_progress: Some(nsChannelBSC_on_progress),
    on_response: Some(nsChannelBSC_on_response),
    beginning_transaction: Some(nsChannelBSC_beginning_transaction),
};

unsafe fn impl_from_nsIInputStream(iface: *mut nsIInputStream) -> *mut nsProtocolStream {
    (iface as *mut u8).sub(core::mem::offset_of!(nsProtocolStream, nsIInputStream_iface)) as *mut nsProtocolStream
}
