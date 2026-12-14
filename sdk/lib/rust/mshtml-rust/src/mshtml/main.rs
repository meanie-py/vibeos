use crate::mshtml::htmldoc::HTMLDocument_Create;
use crate::mshtml::protocol::ProtocolFactory_Create;
use crate::mshtml::task::get_thread_data;
use crate::mshtml::dispex::release_typelib;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hInst: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut mshtml_tls: DWORD = TLS_OUT_OF_INDEXES;

#[no_mangle]
pub static mut ccp_init: Option<
    unsafe extern "C" fn(*mut ExternalCycleCollectionParticipant, *const CCObjCallback) -> (),
> = None;

#[no_mangle]
pub static mut ccref_incr: Option<
    unsafe extern "C" fn(*mut nsCycleCollectingAutoRefCnt, *mut nsISupports) -> nsrefcnt,
> = None;

#[no_mangle]
pub static mut ccref_decr: Option<
    unsafe extern "C" fn(
        *mut nsCycleCollectingAutoRefCnt,
        *mut nsISupports,
        *mut ExternalCycleCollectionParticipant,
    ) -> nsrefcnt,
> = None;

#[no_mangle]
pub static mut ccref_init: Option<
    unsafe extern "C" fn(*mut nsCycleCollectingAutoRefCnt, nsrefcnt) -> (),
> = None;

#[no_mangle]
pub static mut describe_cc_node: Option<
    unsafe extern "C" fn(
        *mut nsCycleCollectingAutoRefCnt,
        *const ::core::ffi::c_char,
        *mut nsCycleCollectionTraversalCallback,
    ) -> (),
> = None;

#[no_mangle]
pub static mut note_cc_edge: Option<
    unsafe extern "C" fn(
        *mut nsISupports,
        *const ::core::ffi::c_char,
        *mut nsCycleCollectionTraversalCallback,
    ) -> (),
> = None;

static mut shdoclc: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut display_dc: HDC = ::core::ptr::null::<HDC__>() as *mut HDC__;

static mut status_strings: [*mut WCHAR; 2] = [::core::ptr::null::<WCHAR>() as *mut WCHAR; 2];

static mut mlang: *mut IMultiLanguage2 =
    ::core::ptr::null::<IMultiLanguage2>() as *mut IMultiLanguage2;

#[no_mangle]
pub static mut CLSID_CBackgroundPropertyPage: GUID = _GUID {
    Data1: 0x3050f232 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CCDAnchorPropertyPage: GUID = _GUID {
    Data1: 0x3050f1fc as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CCDGenericPropertyPage: GUID = _GUID {
    Data1: 0x3050f17f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CDwnBindInfo: GUID = _GUID {
    Data1: 0x3050f3c2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CHiFiUses: GUID = _GUID {
    Data1: 0x5aaf51b3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb1f0 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CHtmlComponentConstructor: GUID = _GUID {
    Data1: 0x3050f4f8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CInlineStylePropertyPage: GUID = _GUID {
    Data1: 0x3050f296 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CPeerHandler: GUID = _GUID {
    Data1: 0x5aaf51b2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb1f0 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CRecalcEngine: GUID = _GUID {
    Data1: 0x3050f499 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CSvrOMUses: GUID = _GUID {
    Data1: 0x3050f4f0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_CrSource: GUID = _GUID {
    Data1: 0x65014010 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9f62 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ExternalFrameworkSite: GUID = _GUID {
    Data1: 0x3050f163 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_HTADocument: GUID = _GUID {
    Data1: 0x3050f5c8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_HTMLPluginDocument: GUID = _GUID {
    Data1: 0x25336921 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3f9 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_HTMLPopup: GUID = _GUID {
    Data1: 0x3050f667 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_HTMLPopupDoc: GUID = _GUID {
    Data1: 0x3050f67d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_HTMLServerDoc: GUID = _GUID {
    Data1: 0x3050f4e7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IImageDecodeFilter: GUID = _GUID {
    Data1: 0x607fd4e8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa03 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IImgCtx: GUID = _GUID {
    Data1: 0x3050f3d6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IntDitherer: GUID = _GUID {
    Data1: 0x5f6fe1a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xecef as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MHTMLDocument: GUID = _GUID {
    Data1: 0x3050f3d9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x98b5 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_TridentAPI: GUID = _GUID {
    Data1: 0x429af92c as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa51f as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

pub type CreateInstanceFunc = Option<unsafe extern "C" fn(*mut IUnknown, REFIID, *mut LPVOID) -> HRESULT>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ClassFactory {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub fnCreateInstance: CreateInstanceFunc,
}
#[no_mangle]
pub unsafe extern "C" fn cp_from_charset_string(charset: BSTR) -> UINT {
    let mut info: MIMECSETINFO = core::mem::zeroed();
    let mut hres: HRESULT;

    if mlang.is_null() {
        let mut new_mlang: *mut IMultiLanguage2 = core::ptr::null_mut();

        hres = CoCreateInstance(
            &raw const CLSID_CMultiLanguage,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            &raw const IID_IMultiLanguage2,
            &raw mut new_mlang as *mut LPVOID,
        );
        if hres < 0 {
            ERR!(b"Could not create CMultiLanguage instance\n\0".as_ptr() as PCHAR);
            return CP_UTF8 as UINT;
        }

        if !InterlockedCompareExchangePointer(
            &raw mut mlang as *mut *mut core::ffi::c_void,
            new_mlang as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            IMultiLanguage2_Release(new_mlang);
        }
    }

    hres = IMultiLanguage2_GetCharsetInfo(mlang, charset, &raw mut info);
    if hres < 0 {
        return CP_UTF8 as UINT;
    }

    info.uiInternetEncoding
}
unsafe extern "C" fn thread_detach() {
    let mut thread_data: *mut thread_data_t = core::ptr::null_mut::<thread_data_t>();
    thread_data = get_thread_data((FALSE) as BOOL);
    if thread_data.is_null() {
        return;
    }
    if !(*thread_data).thread_hwnd.is_null() {
        DestroyWindow((*thread_data).thread_hwnd);
    }
    heap_free(thread_data as *mut core::ffi::c_void);
}
unsafe extern "C" fn free_strings() {
    let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;
    while (i as usize)
        < core::mem::size_of_val(&*core::ptr::addr_of!(status_strings))
            / core::mem::size_of::<*mut WCHAR>()
    {
        heap_free(status_strings[i as usize] as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn process_detach() {
    close_gecko();
    release_typelib();

    if !shdoclc.is_null() {
        FreeLibrary(shdoclc as HMODULE);
    }
    if mshtml_tls != TLS_OUT_OF_INDEXES {
        TlsFree(mshtml_tls);
    }
    if !display_dc.is_null() {
        DeleteObject(display_dc as HGDIOBJ);
    }
    if !mlang.is_null() {
        IMultiLanguage2_Release(mlang);
    }

    free_strings();
}
#[no_mangle]
pub unsafe extern "C" fn set_statustext(doc: *mut HTMLDocumentObj, id: INT, arg: LPCWSTR) {
    let index = id - (IDS_STATUS_FIRST as INT);
    let mut p: *mut WCHAR = status_strings[index as usize];
    let mut len: DWORD;

    if (*doc).frame.is_null() {
        return;
    }

    if p.is_null() {
        len = 255;
        p = heap_alloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        len = (LoadStringW(hInst, id as UINT, p as LPWSTR, len as core::ffi::c_int)
            + 1) as DWORD;
        p = heap_realloc(
            p as *mut core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(status_strings[index as usize]) as *mut *mut core::ffi::c_void,
            p as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            heap_free(p as *mut core::ffi::c_void);
            p = status_strings[index as usize];
        }
    }

    if !arg.is_null() {
        let mut buf: *mut WCHAR = core::ptr::null_mut();
        len = (lstrlenW(p as LPCWSTR) + lstrlenW(arg)
            - 1) as DWORD;
        buf = heap_alloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;

        snprintfW(buf, len as usize, p, arg);

        p = buf;
    }

    IOleInPlaceFrame_SetStatusText((*doc).frame, p as LPCWSTR);

    if !arg.is_null() {
        heap_free(p as *mut core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn do_query_service(unk: *mut IUnknown, guid_service: *const GUID, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut sp: *mut IServiceProvider = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(unk, &IID_IServiceProvider, core::ptr::addr_of_mut!(sp) as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    hres = IServiceProvider_QueryService(sp, guid_service, riid, ppv);
    IServiceProvider_Release(sp);
    hres
}
#[no_mangle]
pub unsafe extern "C" fn get_shdoclc() -> HINSTANCE {
    static wszShdoclc: [u16; 12] = [
    0x0073u16, 0x0068, 0x0064, 0x006F, 0x0063, 0x006C, 0x0063, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];

    if !shdoclc.is_null() {
        return shdoclc;
    }

    shdoclc = LoadLibraryExW(wszShdoclc.as_ptr() as LPCWSTR, core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE as DWORD);
    shdoclc
}
#[no_mangle]
pub unsafe extern "C" fn get_display_dc() -> HDC {
    static mut displayW: [u16; 8] = [0x0044u16, 0x0049, 0x0053, 0x0050, 0x004C, 0x0041, 0x0059, 0x0000];

    if display_dc.is_null() {
        let mut hdc: HDC = core::ptr::null_mut();

        hdc = CreateICW(
            core::ptr::addr_of!(displayW) as *const u16 as LPCWSTR,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
        );
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(display_dc) as *mut *mut core::ffi::c_void,
            hdc as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            DeleteObject(hdc as HGDIOBJ);
        }
    }

    display_dc
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, reserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            hInst = hInstDLL;
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
            } else {
                process_detach();
            }
        }
        DLL_THREAD_DETACH => {
            thread_detach();
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IClassFactory(
    iface: *mut IClassFactory,
) -> *mut ClassFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(ClassFactory, IClassFactory_iface)) as *mut ClassFactory
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const GUID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(&IID_IClassFactory, riid) != false || IsEqualGUID!(&IID_IUnknown, riid) != false {
        IClassFactory_AddRef(iface);
        *ppvObject = iface as *mut ::core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"not supported iid %s\n\0".as_ptr() as *const ::core::ffi::c_char, debugstr_mshtml_guid(riid));
    *ppvObject = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    let This: *mut ClassFactory = impl_from_IClassFactory(iface);
    let ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut core::ffi::c_long) as ULONG;
    return ref_0;
}

unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    let This: *mut ClassFactory = impl_from_IClassFactory(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: *mut IUnknown,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ClassFactory = impl_from_IClassFactory(iface);
    return ((*This).fnCreateInstance.unwrap_unchecked())(pUnkOuter, riid, ppvObject);
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, dolock);
    S_OK
}
unsafe extern "C" fn ClassFactory_Create(
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
    fnCreateInstance: CreateInstanceFunc,
) -> HRESULT {
    let ret: *mut ClassFactory =
        heap_alloc(core::mem::size_of::<ClassFactory>() as size_t) as *mut ClassFactory;
    let mut hres: HRESULT;

    (*ret).IClassFactory_iface.lpVtbl = &raw const HTMLClassFactoryVtbl;
    (*ret).ref_ = 0 as LONG;
    (*ret).fnCreateInstance = fnCreateInstance;

    hres = IClassFactory_QueryInterface(&raw mut (*ret).IClassFactory_iface, riid, ppv);
    if hres < 0 {
        heap_free(ret as *mut core::ffi::c_void);
        *ppv = core::ptr::null_mut();
    }
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const GUID,
    ppv: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(&raw const CLSID_HTMLDocument, rclsid) {
        WINE_TRACE!("(CLSID_HTMLDocument %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ClassFactory_Create(
            riid,
            ppv as *mut *mut ::core::ffi::c_void,
            Some(
                HTMLDocument_Create
                    as unsafe extern "C" fn(
                        *mut IUnknown,
                        *const GUID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        );
    } else if IsEqualGUID!(&raw const CLSID_AboutProtocol, rclsid) {
        WINE_TRACE!("(CLSID_AboutProtocol %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ProtocolFactory_Create(rclsid, riid, ppv as *mut *mut ::core::ffi::c_void);
    } else if IsEqualGUID!(&raw const CLSID_JSProtocol, rclsid) {
        WINE_TRACE!("(CLSID_JSProtocol %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ProtocolFactory_Create(rclsid, riid, ppv as *mut *mut ::core::ffi::c_void);
    } else if IsEqualGUID!(&raw const CLSID_MailtoProtocol, rclsid) {
        WINE_TRACE!("(CLSID_MailtoProtocol %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ProtocolFactory_Create(rclsid, riid, ppv as *mut *mut ::core::ffi::c_void);
    } else if IsEqualGUID!(&raw const CLSID_ResProtocol, rclsid) {
        WINE_TRACE!("(CLSID_ResProtocol %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ProtocolFactory_Create(rclsid, riid, ppv as *mut *mut ::core::ffi::c_void);
    } else if IsEqualGUID!(&raw const CLSID_SysimageProtocol, rclsid) {
        WINE_TRACE!("(CLSID_SysimageProtocol %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ProtocolFactory_Create(rclsid, riid, ppv as *mut *mut ::core::ffi::c_void);
    } else if IsEqualGUID!(&raw const CLSID_HTMLLoadOptions, rclsid) {
        WINE_TRACE!("(CLSID_HTMLLoadOptions %s %p)\n", debugstr_mshtml_guid(riid), ppv);
        return ClassFactory_Create(
            riid,
            ppv as *mut *mut ::core::ffi::c_void,
            Some(
                HTMLLoadOptions_Create
                    as unsafe extern "C" fn(
                        *mut IUnknown,
                        *const GUID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        );
    }
    WINE_FIXME!("Unknown class %s\n", debugstr_guid(rclsid as *const _GUID));
    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    // TRACE("()\n");
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn RunHTMLApplication(
    hinst: HINSTANCE,
    hPrevInst: HINSTANCE,
    szCmdLine: LPSTR,
    nCmdShow: INT,
) -> HRESULT {
    // FIXME("%p %p %s %d\n", hinst, hPrevInst, debugstr_a(szCmdLine), nCmdShow );
    0
}

#[no_mangle]
pub unsafe extern "system" fn RNIGetCompatibleVersion() -> DWORD {
    // TRACE("()\n");
    0x20000
}

#[no_mangle]
pub unsafe extern "system" fn DllInstall(bInstall: BOOL, cmdline: LPCWSTR) -> HRESULT {
    // FIXME("stub %d %s: returning S_OK\n", bInstall, debugstr_w(cmdline));
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn ShowHTMLDialog(
    hwndParent: HWND,
    pMk: *mut IMoniker,
    pvarArgIn: *mut VARIANT,
    pchOptions: *mut WCHAR,
    pvarArgOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p %p %p %s %p)\n", hwndParent, pMk, pvarArgIn, debugstr_w(pchOptions), pvarArgOut);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn PrintHTML(
    hwnd: HWND,
    handle: HINSTANCE,
    cmdline: LPCSTR,
    show: INT,
) {
    // FIXME("(%p %p %s %x)\n", hwnd, handle, debugstr_a(cmdline), show);
}
unsafe extern "C" fn register_server(do_register: BOOL) -> HRESULT {
    let mut hres: HRESULT;
    let mut hAdvpack: HMODULE;
    let mut pRegInstall: Option<
        unsafe extern "system" fn(HMODULE, LPCSTR, *const STRTABLEA) -> HRESULT,
    >;
    let mut strtable: _StrTableA = _StrTableA {
        cEntries: 0,
        pse: core::ptr::null_mut(),
    };
    let mut pse: [STRENTRYA; 35] = core::mem::zeroed();
    static mut clsids: [*const CLSID; 35] = [core::ptr::null(); 35];
    let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;

    static wszAdvpack: [WCHAR; 12] = [
    0x0061u16, 0x0064, 0x0076, 0x0070, 0x0061, 0x0063, 0x006B, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];

    {
        static NAME: &[u8] = b"CLSID_AboutProtocol\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_AboutProtocol;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CAnchorBrowsePropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CAnchorBrowsePropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CBackgroundPropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CBackgroundPropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CCDAnchorPropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CCDAnchorPropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CCDGenericPropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CCDGenericPropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CDocBrowsePropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CDocBrowsePropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CDwnBindInfo\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CDwnBindInfo;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CHiFiUses\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CHiFiUses;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CHtmlComponentConstructor\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CHtmlComponentConstructor;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CImageBrowsePropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CImageBrowsePropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CInlineStylePropertyPage\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CInlineStylePropertyPage;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CPeerHandler\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CPeerHandler;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CRecalcEngine\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CRecalcEngine;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CSvrOMUses\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CSvrOMUses;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_CrSource\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_CrSource;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_ExternalFrameworkSite\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_ExternalFrameworkSite;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTADocument\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTADocument;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLDocument\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLDocument;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLLoadOptions\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLLoadOptions;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLPluginDocument\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLPluginDocument;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLPopup\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLPopup;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLPopupDoc\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLPopupDoc;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLServerDoc\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLServerDoc;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_HTMLWindowProxy\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_HTMLWindowProxy;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_IImageDecodeFilter\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_IImageDecodeFilter;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_IImgCtx\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_IImgCtx;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_IntDitherer\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_IntDitherer;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_JSProtocol\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_JSProtocol;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_MHTMLDocument\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_MHTMLDocument;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_MailtoProtocol\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_MailtoProtocol;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_ResProtocol\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_ResProtocol;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_Scriptlet\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_Scriptlet;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_SysimageProtocol\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_SysimageProtocol;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"CLSID_TridentAPI\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const CLSID_TridentAPI;
        i = i.wrapping_add(1);
    }
    {
        static NAME: &[u8] = b"LIBID_MSHTML\0";
        pse[i as usize].pszName = NAME.as_ptr() as *mut CHAR;
        clsids[i as usize] = &raw const LIBID_MSHTML;
        i = i.wrapping_add(1);
    }

    i = 0 as core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of_val(&pse) / ::core::mem::size_of_val(&pse[0]))
    {
        pse[i as usize].pszValue = heap_alloc(39 as size_t) as LPSTR;
        sprintf(
            pse[i as usize].pszValue as PCHAR,
            b"{%08X-%04X-%04X-%02X%02X-%02X%02X%02X%02X%02X%02X}\0".as_ptr() as PCHAR,
            (*clsids[i as usize]).Data1,
            (*clsids[i as usize]).Data2 as core::ffi::c_int,
            (*clsids[i as usize]).Data3 as core::ffi::c_int,
            (*clsids[i as usize]).Data4[0 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[1 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[2 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[3 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[4 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[5 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[6 as usize] as core::ffi::c_int,
            (*clsids[i as usize]).Data4[7 as usize] as core::ffi::c_int,
        );
        i = i.wrapping_add(1);
    }

    strtable.cEntries = (::core::mem::size_of_val(&pse)
        / ::core::mem::size_of_val(&pse[0])) as DWORD;
    strtable.pse = &raw mut pse as *mut STRENTRYA;

    hAdvpack = LoadLibraryW(&raw const wszAdvpack as LPCWSTR) as HMODULE;
    pRegInstall = core::mem::transmute::<
        FARPROC,
        Option<unsafe extern "system" fn(HMODULE, LPCSTR, *const STRTABLEA) -> HRESULT>,
    >(GetProcAddress(
        hAdvpack as HINSTANCE,
        b"RegInstall\0".as_ptr() as LPCSTR,
    ));

    hres = (pRegInstall.unwrap_unchecked())(
        hInst as HMODULE,
        if do_register != 0 {
            b"RegisterDll\0".as_ptr() as LPCSTR
        } else {
            b"UnregisterDll\0".as_ptr() as LPCSTR
        },
        &raw mut strtable,
    );

    FreeLibrary(hAdvpack);

    i = 0 as core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of_val(&pse) / ::core::mem::size_of_val(&pse[0]))
    {
        heap_free(pse[i as usize].pszValue as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }

    if hres < 0 {
        ERR!(
            b"RegInstall failed: %08x\n\0".as_ptr() as PCHAR,
            hres,
        );
        return hres;
    }

    if do_register != 0 {
        let mut typelib: *mut ITypeLib = core::ptr::null_mut();

        static wszMSHTML: [WCHAR; 11] = [
    0x006Du16, 0x0073, 0x0068, 0x0074, 0x006D, 0x006C, 0x002E, 0x0074, 0x006C, 0x0062,
    0x0000,
];

        hres = LoadTypeLibEx(
            &raw const wszMSHTML as LPCOLESTR,
            REGKIND_REGISTER,
            &raw mut typelib,
        );
        if hres >= 0 {
            ITypeLib_Release(typelib);
        }
    } else {
        hres = UnRegisterTypeLib(
            &raw const LIBID_MSHTML,
            4 as WORD,
            0 as WORD,
            LOCALE_SYSTEM_DEFAULT,
            SYS_WIN32,
        );
    }

    if hres < 0 {
        ERR!(
            b"typelib registration failed: %08x\n\0".as_ptr() as PCHAR,
            hres,
        );
    }

    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let mut hres: HRESULT;
    hres = __wine_register_resources(hInst);
    if hres >= 0 {
        hres = register_server((TRUE) as BOOL);
    }
    if hres >= 0 {
        load_gecko();
    }
    hres
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut hres: HRESULT = __wine_unregister_resources(hInst);
    if hres >= 0 {
        hres = register_server((FALSE) as BOOL);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_mshtml_guid(iid: *const GUID) -> *const ::core::ffi::c_char {
    if IsEqualGUID!(iid, &raw const DIID_HTMLDocumentEvents) {
        return b"DIID_HTMLDocumentEvents\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_HTMLDocumentEvents2) {
        return b"DIID_HTMLDocumentEvents2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_HTMLTableEvents) {
        return b"DIID_HTMLTableEvents\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_HTMLTextContainerEvents) {
        return b"DIID_HTMLTextContainerEvents\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_HTMLPluginContainer) {
        return b"IID_HTMLPluginContainer\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IConnectionPoint) {
        return b"IID_IConnectionPoint\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IConnectionPointContainer) {
        return b"IID_IConnectionPointContainer\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_ICustomDoc) {
        return b"IID_ICustomDoc\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IDispatch) {
        return b"IID_IDispatch\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IDispatchEx) {
        return b"IID_IDispatchEx\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IDispatchJS) {
        return b"IID_IDispatchJS\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_UndocumentedScriptIface) {
        return b"IID_UndocumentedScriptIface\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IEnumConnections) {
        return b"IID_IEnumConnections\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IEnumVARIANT) {
        return b"IID_IEnumVARIANT\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHlinkTarget) {
        return b"IID_IHlinkTarget\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument6) {
        return b"IID_IHTMLDocument6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument7) {
        return b"IID_IHTMLDocument7\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLEditServices) {
        return b"IID_IHTMLEditServices\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFramesCollection2) {
        return b"IID_IHTMLFramesCollection2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLPrivateWindow) {
        return b"IID_IHTMLPrivateWindow\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHtmlLoadOptions) {
        return b"IID_IHtmlLoadOptions\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IInternetHostSecurityManager) {
        return b"IID_IInternetHostSecurityManager\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IMonikerProp) {
        return b"IID_IMonikerProp\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IObjectIdentity) {
        return b"IID_IObjectIdentity\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IObjectSafety) {
        return b"IID_IObjectSafety\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IObjectWithSite) {
        return b"IID_IObjectWithSite\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleContainer) {
        return b"IID_IOleContainer\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleCommandTarget) {
        return b"IID_IOleCommandTarget\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleControl) {
        return b"IID_IOleControl\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleDocument) {
        return b"IID_IOleDocument\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleDocumentView) {
        return b"IID_IOleDocumentView\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleInPlaceActiveObject) {
        return b"IID_IOleInPlaceActiveObject\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleInPlaceFrame) {
        return b"IID_IOleInPlaceFrame\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleInPlaceObject) {
        return b"IID_IOleInPlaceObject\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleInPlaceObjectWindowless) {
        return b"IID_IOleInPlaceObjectWindowless\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleInPlaceUIWindow) {
        return b"IID_IOleInPlaceUIWindow\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleObject) {
        return b"IID_IOleObject\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOleWindow) {
        return b"IID_IOleWindow\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOptionArray) {
        return b"IID_IOptionArray\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPersist) {
        return b"IID_IPersist\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPersistFile) {
        return b"IID_IPersistFile\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPersistHistory) {
        return b"IID_IPersistHistory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPersistMoniker) {
        return b"IID_IPersistMoniker\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPersistStreamInit) {
        return b"IID_IPersistStreamInit\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IPropertyNotifySink) {
        return b"IID_IPropertyNotifySink\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IProvideClassInfo) {
        return b"IID_IProvideClassInfo\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IServiceProvider) {
        return b"IID_IServiceProvider\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_ISupportErrorInfo) {
        return b"IID_ISupportErrorInfo\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_ITargetContainer) {
        return b"IID_ITargetContainer\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_ITravelLogClient) {
        return b"IID_ITravelLogClient\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IUnknown) {
        return b"IID_IUnknown\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IViewObject) {
        return b"IID_IViewObject\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IViewObject2) {
        return b"IID_IViewObject2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IViewObjectEx) {
        return b"IID_IViewObjectEx\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_nsCycleCollectionISupports) {
        return b"IID_nsCycleCollectionISupports\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_nsXPCOMCycleCollectionParticipant) {
        return b"IID_nsXPCOMCycleCollectionParticipant\0" as *const u8 as *const ::core::ffi::c_char;
    }
    // mshtml_private.h TID_LIST, expanded through main.c's `#define XIID(x) X(IID_##x);`
    // / `#define XDIID(x) X(DIID_##x);`, in the header's order.
    if IsEqualGUID!(iid, &raw const IID_NULL) {
        return b"IID_NULL\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispCEventObj) {
        return b"DIID_DispCEventObj\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispCPlugins) {
        return b"DIID_DispCPlugins\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispDOMChildrenCollection) {
        return b"DIID_DispDOMChildrenCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLAnchorElement) {
        return b"DIID_DispHTMLAnchorElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLAreaElement) {
        return b"DIID_DispHTMLAreaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLAttributeCollection) {
        return b"DIID_DispHTMLAttributeCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLBody) {
        return b"DIID_DispHTMLBody\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLButtonElement) {
        return b"DIID_DispHTMLButtonElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLCommentElement) {
        return b"DIID_DispHTMLCommentElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLCurrentStyle) {
        return b"DIID_DispHTMLCurrentStyle\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLDocument) {
        return b"DIID_DispHTMLDocument\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLDOMAttribute) {
        return b"DIID_DispHTMLDOMAttribute\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLDOMTextNode) {
        return b"DIID_DispHTMLDOMTextNode\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLElementCollection) {
        return b"DIID_DispHTMLElementCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLEmbed) {
        return b"DIID_DispHTMLEmbed\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLFormElement) {
        return b"DIID_DispHTMLFormElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLGenericElement) {
        return b"DIID_DispHTMLGenericElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLFrameElement) {
        return b"DIID_DispHTMLFrameElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLHeadElement) {
        return b"DIID_DispHTMLHeadElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLHistory) {
        return b"DIID_DispHTMLHistory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLIFrame) {
        return b"DIID_DispHTMLIFrame\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLImg) {
        return b"DIID_DispHTMLImg\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLInputElement) {
        return b"DIID_DispHTMLInputElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLLabelElement) {
        return b"DIID_DispHTMLLabelElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLLinkElement) {
        return b"DIID_DispHTMLLinkElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLLocation) {
        return b"DIID_DispHTMLLocation\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLMetaElement) {
        return b"DIID_DispHTMLMetaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLNavigator) {
        return b"DIID_DispHTMLNavigator\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLObjectElement) {
        return b"DIID_DispHTMLObjectElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLOptionElement) {
        return b"DIID_DispHTMLOptionElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLScreen) {
        return b"DIID_DispHTMLScreen\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLScriptElement) {
        return b"DIID_DispHTMLScriptElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLSelectElement) {
        return b"DIID_DispHTMLSelectElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLStyle) {
        return b"DIID_DispHTMLStyle\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLStyleElement) {
        return b"DIID_DispHTMLStyleElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLStyleSheet) {
        return b"DIID_DispHTMLStyleSheet\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLStyleSheetRulesCollection) {
        return b"DIID_DispHTMLStyleSheetRulesCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLStyleSheetsCollection) {
        return b"DIID_DispHTMLStyleSheetsCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLTable) {
        return b"DIID_DispHTMLTable\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLTableCell) {
        return b"DIID_DispHTMLTableCell\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLTableRow) {
        return b"DIID_DispHTMLTableRow\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLTextAreaElement) {
        return b"DIID_DispHTMLTextAreaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLTitleElement) {
        return b"DIID_DispHTMLTitleElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLUnknownElement) {
        return b"DIID_DispHTMLUnknownElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLWindow2) {
        return b"DIID_DispHTMLWindow2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_DispHTMLXMLHttpRequest) {
        return b"DIID_DispHTMLXMLHttpRequest\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_HTMLDocumentEvents) {
        return b"DIID_HTMLDocumentEvents\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const DIID_HTMLElementEvents2) {
        return b"DIID_HTMLElementEvents2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLAnchorElement) {
        return b"IID_IHTMLAnchorElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLAreaElement) {
        return b"IID_IHTMLAreaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLAttributeCollection) {
        return b"IID_IHTMLAttributeCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLAttributeCollection2) {
        return b"IID_IHTMLAttributeCollection2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLAttributeCollection3) {
        return b"IID_IHTMLAttributeCollection3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLBodyElement) {
        return b"IID_IHTMLBodyElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLBodyElement2) {
        return b"IID_IHTMLBodyElement2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLButtonElement) {
        return b"IID_IHTMLButtonElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLCommentElement) {
        return b"IID_IHTMLCommentElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLCurrentStyle) {
        return b"IID_IHTMLCurrentStyle\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLCurrentStyle2) {
        return b"IID_IHTMLCurrentStyle2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLCurrentStyle3) {
        return b"IID_IHTMLCurrentStyle3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLCurrentStyle4) {
        return b"IID_IHTMLCurrentStyle4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument2) {
        return b"IID_IHTMLDocument2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument3) {
        return b"IID_IHTMLDocument3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument4) {
        return b"IID_IHTMLDocument4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDocument5) {
        return b"IID_IHTMLDocument5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMAttribute) {
        return b"IID_IHTMLDOMAttribute\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMAttribute2) {
        return b"IID_IHTMLDOMAttribute2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMChildrenCollection) {
        return b"IID_IHTMLDOMChildrenCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMImplementation) {
        return b"IID_IHTMLDOMImplementation\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMNode) {
        return b"IID_IHTMLDOMNode\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMNode2) {
        return b"IID_IHTMLDOMNode2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMTextNode) {
        return b"IID_IHTMLDOMTextNode\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLDOMTextNode2) {
        return b"IID_IHTMLDOMTextNode2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLElement) {
        return b"IID_IHTMLElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLElement2) {
        return b"IID_IHTMLElement2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLElement3) {
        return b"IID_IHTMLElement3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLElement4) {
        return b"IID_IHTMLElement4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLElementCollection) {
        return b"IID_IHTMLElementCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLEmbedElement) {
        return b"IID_IHTMLEmbedElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLEventObj) {
        return b"IID_IHTMLEventObj\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFiltersCollection) {
        return b"IID_IHTMLFiltersCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFormElement) {
        return b"IID_IHTMLFormElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFrameBase) {
        return b"IID_IHTMLFrameBase\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFrameBase2) {
        return b"IID_IHTMLFrameBase2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLFrameElement3) {
        return b"IID_IHTMLFrameElement3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLGenericElement) {
        return b"IID_IHTMLGenericElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLHeadElement) {
        return b"IID_IHTMLHeadElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLIFrameElement) {
        return b"IID_IHTMLIFrameElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLIFrameElement2) {
        return b"IID_IHTMLIFrameElement2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLIFrameElement3) {
        return b"IID_IHTMLIFrameElement3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLImageElementFactory) {
        return b"IID_IHTMLImageElementFactory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLImgElement) {
        return b"IID_IHTMLImgElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLInputElement) {
        return b"IID_IHTMLInputElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLLabelElement) {
        return b"IID_IHTMLLabelElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLLinkElement) {
        return b"IID_IHTMLLinkElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLLocation) {
        return b"IID_IHTMLLocation\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLMetaElement) {
        return b"IID_IHTMLMetaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLMimeTypesCollection) {
        return b"IID_IHTMLMimeTypesCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLObjectElement) {
        return b"IID_IHTMLObjectElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLObjectElement2) {
        return b"IID_IHTMLObjectElement2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLOptionElement) {
        return b"IID_IHTMLOptionElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLOptionElementFactory) {
        return b"IID_IHTMLOptionElementFactory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLPluginsCollection) {
        return b"IID_IHTMLPluginsCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLRect) {
        return b"IID_IHTMLRect\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLScreen) {
        return b"IID_IHTMLScreen\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLScriptElement) {
        return b"IID_IHTMLScriptElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLSelectElement) {
        return b"IID_IHTMLSelectElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLSelectionObject) {
        return b"IID_IHTMLSelectionObject\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLSelectionObject2) {
        return b"IID_IHTMLSelectionObject2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStorage) {
        return b"IID_IHTMLStorage\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle) {
        return b"IID_IHTMLStyle\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle2) {
        return b"IID_IHTMLStyle2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle3) {
        return b"IID_IHTMLStyle3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle4) {
        return b"IID_IHTMLStyle4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle5) {
        return b"IID_IHTMLStyle5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyle6) {
        return b"IID_IHTMLStyle6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyleElement) {
        return b"IID_IHTMLStyleElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyleSheet) {
        return b"IID_IHTMLStyleSheet\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyleSheetRulesCollection) {
        return b"IID_IHTMLStyleSheetRulesCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLStyleSheetsCollection) {
        return b"IID_IHTMLStyleSheetsCollection\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTable) {
        return b"IID_IHTMLTable\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTable2) {
        return b"IID_IHTMLTable2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTable3) {
        return b"IID_IHTMLTable3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTableCell) {
        return b"IID_IHTMLTableCell\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTableRow) {
        return b"IID_IHTMLTableRow\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTextAreaElement) {
        return b"IID_IHTMLTextAreaElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTextContainer) {
        return b"IID_IHTMLTextContainer\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTitleElement) {
        return b"IID_IHTMLTitleElement\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLTxtRange) {
        return b"IID_IHTMLTxtRange\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLUniqueName) {
        return b"IID_IHTMLUniqueName\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLWindow2) {
        return b"IID_IHTMLWindow2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLWindow3) {
        return b"IID_IHTMLWindow3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLWindow4) {
        return b"IID_IHTMLWindow4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLWindow5) {
        return b"IID_IHTMLWindow5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLWindow6) {
        return b"IID_IHTMLWindow6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLXMLHttpRequest) {
        return b"IID_IHTMLXMLHttpRequest\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IHTMLXMLHttpRequestFactory) {
        return b"IID_IHTMLXMLHttpRequestFactory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOmHistory) {
        return b"IID_IOmHistory\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if IsEqualGUID!(iid, &raw const IID_IOmNavigator) {
        return b"IID_IOmNavigator\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return debugstr_guid(iid);
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:270 `static const IClassFactoryVtbl HTMLClassFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HTMLClassFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
