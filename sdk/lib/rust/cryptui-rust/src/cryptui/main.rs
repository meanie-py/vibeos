use crate::prelude::*;
use core::ffi::c_void;

// CLSID_NULL is `#define CLSID_NULL GUID_NULL` (guiddef.h); GUID_NULL is data in the uuid
// static lib this cell links (`engine:uuid`).
extern "C" {
    static GUID_NULL: IID;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_39 {
    pub id: ::core::ffi::c_int,
    pub allowFlags: DWORD,
    pub filter: LPCWSTR,
}

pub static szOID_BASIC_CONSTRAINTS: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"2.5.29.10\0") };

pub static szOID_BASIC_CONSTRAINTS2: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"2.5.29.19\0") };

pub static szOID_CERT_POLICIES: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"2.5.29.32\0") };

pub static szOID_ANY_CERT_POLICY: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"2.5.29.32.0\0") };

pub static szOID_KP_CTL_USAGE_SIGNING: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.1\0")
};

pub static szOID_KP_EFS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.4\0")
};

pub static szOID_EFS_RECOVERY: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"1.3.6.1.4.1.311.10.3.4.1\0")
};

pub static szOID_WHQL_CRYPTO: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.5\0")
};

pub static szOID_NT5_CRYPTO: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.6\0")
};

pub static szOID_OEM_WHQL_CRYPTO: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.7\0")
};

pub static szOID_EMBEDDED_NT_CRYPTO: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.8\0")
};

pub static szOID_ROOT_LIST_SIGNER: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.9\0")
};

pub static szOID_KP_QUALIFIED_SUBORDINATION: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"1.3.6.1.4.1.311.10.3.10\0")
};

pub static szOID_KP_KEY_RECOVERY: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"1.3.6.1.4.1.311.10.3.11\0")
};

pub static szOID_KP_DOCUMENT_SIGNING: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"1.3.6.1.4.1.311.10.3.12\0")
};

pub static szOID_KP_LIFETIME_SIGNING: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"1.3.6.1.4.1.311.10.3.13\0")
};

pub static szOID_DRM: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.5.1\0")
};

pub static szOID_LICENSES: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.6.1\0")
};

pub static szOID_LICENSE_SERVER: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.6.2\0")
};

pub static szOID_ANY_APPLICATION_POLICY: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"1.3.6.1.4.1.311.10.12.1\0")
};

pub static szOID_ENROLLMENT_AGENT: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.20.2.1\0")
};

pub static szOID_KP_SMARTCARD_LOGON: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.20.2.2\0")
};

pub static szOID_KP_CA_EXCHANGE: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"1.3.6.1.4.1.311.21.5\0")
};

pub static szOID_KP_KEY_RECOVERY_AGENT: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"1.3.6.1.4.1.311.21.6\0")
};

pub static szOID_APPLICATION_CERT_POLICIES: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"1.3.6.1.4.1.311.21.10\0")
};

pub static szOID_DS_EMAIL_REPLICATION: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"1.3.6.1.4.1.311.21.19\0")
};

pub static szOID_PKIX_POLICY_QUALIFIER_CPS: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.2.1\0")
};

pub static szOID_PKIX_POLICY_QUALIFIER_USERNOTICE: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.2.2\0")
};

pub static szOID_PKIX_KP_SERVER_AUTH: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.1\0")
};

pub static szOID_PKIX_KP_CLIENT_AUTH: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.2\0")
};

pub static szOID_PKIX_KP_CODE_SIGNING: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.3\0")
};

pub static szOID_PKIX_KP_EMAIL_PROTECTION: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.4\0")
};

pub static szOID_PKIX_KP_IPSEC_END_SYSTEM: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.5\0")
};

pub static szOID_PKIX_KP_IPSEC_TUNNEL: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.6\0")
};

pub static szOID_PKIX_KP_IPSEC_USER: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.7\0")
};

pub static szOID_PKIX_KP_TIMESTAMP_SIGNING: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.8\0")
};

static mut hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut empty: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut my: [WCHAR; 3] = [
    'M' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut addressBook: [WCHAR; 12] = [
    'A' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ca: [WCHAR; 3] = [
    'C' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut root: [WCHAR; 5] = [
    'R' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut trustedPublisher: [WCHAR; 17] = [
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut disallowed: [WCHAR; 11] = [
    'D' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut defaultStoreList: [CertMgrStoreInfo; 6] = unsafe {
    [
        CertMgrStoreInfo {
            name: &raw const my as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_MY as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_MY as i32),
        },
        CertMgrStoreInfo {
            name: &raw const addressBook as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_ADDRESSBOOK as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_ADDRESSBOOK as i32),
        },
        CertMgrStoreInfo {
            name: &raw const ca as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_CA as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_CA as i32),
        },
        CertMgrStoreInfo {
            name: &raw const root as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_ROOT as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_ROOT as i32),
        },
        CertMgrStoreInfo {
            name: &raw const trustedPublisher as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_TRUSTEDPUBLISHER as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_TRUSTEDPUBLISHER as i32),
        },
        CertMgrStoreInfo {
            name: &raw const disallowed as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_DEFAULT as i32),
            removePluralWarning: 0,
        },
    ]
};

static mut publisherStoreList: [CertMgrStoreInfo; 3] = unsafe {
    [
        CertMgrStoreInfo {
            name: &raw const root as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_ROOT as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_ROOT as i32),
        },
        CertMgrStoreInfo {
            name: &raw const trustedPublisher as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_TRUSTEDPUBLISHER as i32),
            removePluralWarning: (IDS_WARN_REMOVE_PLURAL_TRUSTEDPUBLISHER as i32),
        },
        CertMgrStoreInfo {
            name: &raw const disallowed as LPCWSTR,
            removeWarning: (IDS_WARN_REMOVE_PLURAL_DEFAULT as i32),
            removePluralWarning: 0,
        },
    ]
};

static mut oidMap: [OIDToString; 28] = [
    OIDToString {
        oid: szOID_KP_CTL_USAGE_SIGNING.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_CTL_USAGE_SIGNING as i32),
    },
    OIDToString {
        oid: szOID_KP_EFS.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_EFS as i32),
    },
    OIDToString {
        oid: szOID_EFS_RECOVERY.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_EFS_RECOVERY as i32),
    },
    OIDToString {
        oid: szOID_WHQL_CRYPTO.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_WHQL as i32),
    },
    OIDToString {
        oid: szOID_NT5_CRYPTO.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_NT5 as i32),
    },
    OIDToString {
        oid: szOID_OEM_WHQL_CRYPTO.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_OEM_WHQL as i32),
    },
    OIDToString {
        oid: szOID_EMBEDDED_NT_CRYPTO.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_EMBEDDED_NT as i32),
    },
    OIDToString {
        oid: szOID_ROOT_LIST_SIGNER.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_ROOT_LIST_SIGNER as i32),
    },
    OIDToString {
        oid: szOID_KP_QUALIFIED_SUBORDINATION.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_QUALIFIED_SUBORDINATION as i32),
    },
    OIDToString {
        oid: szOID_KP_KEY_RECOVERY.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_KEY_RECOVERY as i32),
    },
    OIDToString {
        oid: szOID_KP_DOCUMENT_SIGNING.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_DOCUMENT_SIGNING as i32),
    },
    OIDToString {
        oid: szOID_KP_LIFETIME_SIGNING.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_LIFETIME_SIGNING as i32),
    },
    OIDToString {
        oid: szOID_DRM.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_DRM as i32),
    },
    OIDToString {
        oid: szOID_LICENSES.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_LICENSES as i32),
    },
    OIDToString {
        oid: szOID_LICENSE_SERVER.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_LICENSE_SERVER as i32),
    },
    OIDToString {
        oid: szOID_ENROLLMENT_AGENT.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_ENROLLMENT_AGENT as i32),
    },
    OIDToString {
        oid: szOID_KP_SMARTCARD_LOGON.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_SMARTCARD_LOGON as i32),
    },
    OIDToString {
        oid: szOID_KP_CA_EXCHANGE.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_CA_EXCHANGE as i32),
    },
    OIDToString {
        oid: szOID_KP_KEY_RECOVERY_AGENT.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_KEY_RECOVERY_AGENT as i32),
    },
    OIDToString {
        oid: szOID_DS_EMAIL_REPLICATION.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_DS_EMAIL_REPLICATION as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_SERVER_AUTH.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_SERVER_AUTH as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_CLIENT_AUTH.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_CLIENT_AUTH as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_CODE_SIGNING.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_CODE_SIGNING as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_EMAIL_PROTECTION.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_EMAIL_PROTECTION as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_IPSEC_END_SYSTEM.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_IPSEC as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_IPSEC_TUNNEL.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_IPSEC as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_IPSEC_USER.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_IPSEC as i32),
    },
    OIDToString {
        oid: szOID_PKIX_KP_TIMESTAMP_SIGNING.as_ptr() as LPCSTR,
        id: (IDS_PURPOSE_TIMESTAMP_SIGNING as i32),
    },
];

static mut v1_fields: [v1_field; 7] = unsafe {
    [
        v1_field {
            id: (IDS_FIELD_VERSION as i32),
            format: Some(
                field_format_version as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: None,
        },
        v1_field {
            id: (IDS_FIELD_SERIAL_NUMBER as i32),
            format: Some(
                field_format_serial_number as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: None,
        },
        v1_field {
            id: (IDS_FIELD_ISSUER as i32),
            format: Some(field_format_issuer as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR),
            create_detailed_value: Some(
                field_format_detailed_issuer
                    as unsafe extern "C" fn(PCCERT_CONTEXT, *mut ::core::ffi::c_void) -> *mut WCHAR,
            ),
        },
        v1_field {
            id: (IDS_FIELD_VALID_FROM as i32),
            format: Some(
                field_format_from_date as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: None,
        },
        v1_field {
            id: (IDS_FIELD_VALID_TO as i32),
            format: Some(
                field_format_to_date as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: None,
        },
        v1_field {
            id: (IDS_FIELD_SUBJECT as i32),
            format: Some(
                field_format_subject as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: Some(
                field_format_detailed_subject
                    as unsafe extern "C" fn(PCCERT_CONTEXT, *mut ::core::ffi::c_void) -> *mut WCHAR,
            ),
        },
        v1_field {
            id: (IDS_FIELD_PUBLIC_KEY as i32),
            format: Some(
                field_format_public_key as unsafe extern "C" fn(PCCERT_CONTEXT) -> *mut WCHAR,
            ),
            create_detailed_value: Some(
                field_format_detailed_public_key
                    as unsafe extern "C" fn(PCCERT_CONTEXT, *mut ::core::ffi::c_void) -> *mut WCHAR,
            ),
        },
    ]
};

static mut prop_id_map: [prop_id_to_string_id; 4] = unsafe {
    [
        prop_id_to_string_id {
            prop: CERT_HASH_PROP_ID as DWORD,
            id: (IDS_PROP_HASH as i32),
            prop_is_string: (FALSE as i32),
            prop_to_value: Some(
                format_hex_string
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, DWORD) -> *mut WCHAR,
            ),
        },
        prop_id_to_string_id {
            prop: CERT_FRIENDLY_NAME_PROP_ID as DWORD,
            id: (IDS_PROP_FRIENDLY_NAME as i32),
            prop_is_string: (TRUE as i32),
            prop_to_value: None,
        },
        prop_id_to_string_id {
            prop: CERT_DESCRIPTION_PROP_ID as DWORD,
            id: (IDS_PROP_DESCRIPTION as i32),
            prop_is_string: (TRUE as i32),
            prop_to_value: None,
        },
        prop_id_to_string_id {
            prop: CERT_ENHKEY_USAGE_PROP_ID as DWORD,
            id: (IDS_PROP_ENHKEY_USAGE as i32),
            prop_is_string: (FALSE as i32),
            prop_to_value: Some(
                format_enhanced_key_usage_value
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, DWORD) -> *mut WCHAR,
            ),
        },
    ]
};

static mut listItems: [selection_list_item; 5] = unsafe {
    [
        selection_list_item {
            id: (IDS_FIELDS_ALL as i32),
            add: Some(add_all_fields as unsafe extern "C" fn(HWND, *mut detail_data) -> ()),
        },
        selection_list_item {
            id: (IDS_FIELDS_V1 as i32),
            add: Some(add_v1_fields as unsafe extern "C" fn(HWND, *mut detail_data) -> ()),
        },
        selection_list_item {
            id: (IDS_FIELDS_EXTENSIONS as i32),
            add: Some(add_all_extensions as unsafe extern "C" fn(HWND, *mut detail_data) -> ()),
        },
        selection_list_item {
            id: (IDS_FIELDS_CRITICAL_EXTENSIONS as i32),
            add: Some(
                add_critical_extensions as unsafe extern "C" fn(HWND, *mut detail_data) -> (),
            ),
        },
        selection_list_item {
            id: (IDS_FIELDS_PROPERTIES as i32),
            add: Some(add_properties as unsafe extern "C" fn(HWND, *mut detail_data) -> ()),
        },
    ]
};

static mut filter_cert: [WCHAR; 12] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    ';' as i32 as WCHAR,
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_pfx: [WCHAR; 12] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    ';' as i32 as WCHAR,
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_crl: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_ctl: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_serialized_store: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_cms: [WCHAR; 12] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    ';' as i32 as WCHAR,
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '7' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut filter_all: [WCHAR; 4] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    '*' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut import_filters: [C2RustUnnamed_39; 7] = unsafe {
    [
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_CERT as i32),
            allowFlags: CRYPTUI_WIZ_IMPORT_ALLOW_CERT as DWORD,
            filter: &raw const filter_cert as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_PFX as i32),
            allowFlags: 0 as DWORD,
            filter: &raw const filter_pfx as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_CRL as i32),
            allowFlags: CRYPTUI_WIZ_IMPORT_ALLOW_CRL as DWORD,
            filter: &raw const filter_crl as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_CTL as i32),
            allowFlags: CRYPTUI_WIZ_IMPORT_ALLOW_CTL as DWORD,
            filter: &raw const filter_ctl as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_SERIALIZED_STORE as i32),
            allowFlags: 0 as DWORD,
            filter: &raw const filter_serialized_store as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_CMS as i32),
            allowFlags: 0 as DWORD,
            filter: &raw const filter_cms as LPCWSTR,
        },
        C2RustUnnamed_39 {
            id: (IDS_IMPORT_FILTER_ALL as i32),
            allowFlags: 0 as DWORD,
            filter: &raw const filter_all as LPCWSTR,
        },
    ]
};

static mut export_filter_cert: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut export_filter_crl: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut export_filter_ctl: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut export_filter_cms: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '7' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut export_filter_pfx: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut export_filter_sst: [WCHAR; 6] = [
    '*' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const MAX_STRING_LEN: i32 = 512;

pub const PurposeFilterShowAll: i32 = 0;
pub const PurposeFilterShowAdvanced: i32 = 1;
pub const PurposeFilterShowOID: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CertMgrStoreInfo {
    pub name: LPCWSTR,
    pub removeWarning: i32,
    pub removePluralWarning: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CertMgrData {
    pub imageList: HIMAGELIST,
    pub title: LPCWSTR,
    pub nStores: DWORD,
    pub stores: *const CertMgrStoreInfo,
}

pub const CheckBitmapIndexUnchecked: i32 = 1;
pub const CheckBitmapIndexChecked: i32 = 2;
pub const CheckBitmapIndexDisabledUnchecked: i32 = 3;
pub const CheckBitmapIndexDisabledChecked: i32 = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CRYPTUI_ENUM_SYSTEM_STORE_ARGS {
    pub dwFlags: DWORD,
    pub pvSystemStoreLocationPara: *mut core::ffi::c_void,
}
pub type CRYPTUI_ENUM_SYSTEM_STORE_ARGS = _CRYPTUI_ENUM_SYSTEM_STORE_ARGS;
pub type PCRYPTUI_ENUM_SYSTEM_STORE_ARGS = *mut _CRYPTUI_ENUM_SYSTEM_STORE_ARGS;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CRYPTUI_ENUM_DATA {
    pub cStores: DWORD,
    pub rghStore: *mut HCERTSTORE,
    pub cEnumArgs: DWORD,
    pub rgEnumArgs: PCRYPTUI_ENUM_SYSTEM_STORE_ARGS,
}
pub type CRYPTUI_ENUM_DATA = _CRYPTUI_ENUM_DATA;
pub type PCRYPTUI_ENUM_DATA = *mut _CRYPTUI_ENUM_DATA;

pub type PFN_SELECTED_STORE_CB = Option<
    unsafe extern "system" fn(store: HCERTSTORE, hwnd: HWND, pvArg: *mut core::ffi::c_void) -> BOOL,
>;

pub const CRYPTUI_ENABLE_SHOW_PHYSICAL_STORE: u32 = 0x00000001;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CRYPTUI_SELECTSTORE_INFO_A {
    pub dwSize: DWORD,
    pub parent: HWND,
    pub dwFlags: DWORD,
    pub pszTitle: LPSTR,
    pub pszText: LPSTR,
    pub pEnumData: *mut CRYPTUI_ENUM_DATA,
    pub pfnSelectedStoreCallback: PFN_SELECTED_STORE_CB,
    pub pvArg: *mut core::ffi::c_void,
}
pub type CRYPTUI_SELECTSTORE_INFO_A = _CRYPTUI_SELECTSTORE_INFO_A;
pub type PCRYPTUI_SELECTSTORE_INFO_A = *mut _CRYPTUI_SELECTSTORE_INFO_A;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _CRYPTUI_SELECTSTORE_INFO_W {
    pub dwSize: DWORD,
    pub parent: HWND,
    pub dwFlags: DWORD,
    pub pwszTitle: LPWSTR,
    pub pwszText: LPWSTR,
    pub pEnumData: *mut CRYPTUI_ENUM_DATA,
    pub pfnSelectedStoreCallback: PFN_SELECTED_STORE_CB,
    pub pvArg: *mut core::ffi::c_void,
}
pub type CRYPTUI_SELECTSTORE_INFO_W = _CRYPTUI_SELECTSTORE_INFO_W;
pub type PCRYPTUI_SELECTSTORE_INFO_W = *mut _CRYPTUI_SELECTSTORE_INFO_W;

pub const StoreHandle: i32 = 0;
pub const SystemStore: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub union StoreInfoUnion {
    pub store: HCERTSTORE,
    pub name: LPWSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct StoreInfo {
    pub type_: i32,
    pub DUMMYUNIONNAME: StoreInfoUnion,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectStoreInfo {
    pub info: PCRYPTUI_SELECTSTORE_INFO_W,
    pub store: HCERTSTORE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ReadStringStruct {
    pub buf: LPCWSTR,
    pub pos: LONG,
    pub len: LONG,
}

pub const MY_INDENT: i32 = 200;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct OIDToString {
    pub oid: LPCSTR,
    pub id: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IssuerStatement {
    pub cps: LPWSTR,
    pub userNotice: LPWSTR,
}

pub type field_format_func = Option<unsafe extern "C" fn(cert: PCCERT_CONTEXT) -> *mut WCHAR>;

pub type create_detailed_value_func =
    Option<unsafe extern "C" fn(cert: PCCERT_CONTEXT, param: *mut core::ffi::c_void) -> *mut WCHAR>;

#[repr(C)]
pub struct field_value_data {
    pub create: create_detailed_value_func,
    pub detailed_value: LPWSTR,
    pub param: *mut core::ffi::c_void,
}

pub type add_fields_func = Option<unsafe extern "C" fn(hwnd: HWND, data: *mut detail_data)>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct detail_data {
    pub pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    pub pfPropertiesChanged: *mut BOOL,
    pub cFields: i32,
    pub fields: *mut field_value_data,
}

#[repr(C)]
pub struct v1_field {
    pub id: i32,
    pub format: field_format_func,
    pub create_detailed_value: create_detailed_value_func,
}

pub type prop_to_value_func =
    Option<unsafe extern "C" fn(pb: *mut core::ffi::c_void, cb: DWORD) -> *mut WCHAR>;

#[repr(C)]
pub struct prop_id_to_string_id {
    pub prop: DWORD,
    pub id: i32,
    pub prop_is_string: BOOL,
    pub prop_to_value: prop_to_value_func,
}

#[repr(C)]
pub struct selection_list_item {
    pub id: i32,
    pub add: add_fields_func,
}

pub const MAX_PURPOSE: i32 = 255;

pub const PurposeEnableAll: i32 = 0;
pub const PurposeDisableAll: i32 = 1;
pub const PurposeEnableSelected: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct edit_cert_data {
    pub cert: PCCERT_CONTEXT,
    pub pfPropertiesChanged: *mut BOOL,
    pub imageList: HIMAGELIST,
}

pub const WM_REFRESH_VIEW: u32 = 0x0400 + 0; // WM_USER + 0

pub const MAX_FRIENDLY_NAME: i32 = 40;

pub const MAX_DESCRIPTION: i32 = 255;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hierarchy_data {
    pub pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    pub imageList: HIMAGELIST,
    pub selectedCert: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ImportWizData {
    pub titleFont: HFONT,
    pub dwFlags: DWORD,
    pub pwszWizardTitle: LPCWSTR,
    pub importSrc: CRYPTUI_WIZ_IMPORT_SRC_INFO,
    pub fileName: LPWSTR,
    pub contentType: DWORD,
    pub freeSource: BOOL,
    pub hDestCertStore: HCERTSTORE,
    pub freeDest: BOOL,
    pub autoDest: BOOL,
    pub success: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ImportFilter {
    pub id: i32,
    pub allowFlags: DWORD,
    pub filter: LPCWSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ExportWizData {
    pub titleFont: HFONT,
    pub dwFlags: DWORD,
    pub pwszWizardTitle: LPCWSTR,
    pub exportInfo: CRYPTUI_WIZ_EXPORT_INFO,
    pub contextInfo: CRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO,
    pub freePassword: BOOL,
    pub keyProvInfo: PCRYPT_KEY_PROV_INFO,
    pub deleteKeys: BOOL,
    pub fileName: LPWSTR,
    pub file: HANDLE,
    pub success: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectCertData {
    pub cert: *mut PCCERT_CONTEXT,
    pub dateColumn: DWORD,
    pub imageList: HIMAGELIST,
    pub title: LPCWSTR,
    pub cStores: DWORD,
    pub rghStores: *mut HCERTSTORE,
    pub cPropSheetPages: DWORD,
    pub rgPropSheetPages: LPCPROPSHEETPAGEW,
    pub displayProc: PFNCCERTDISPLAYPROC,
    pub callbackData: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SortData {
    pub hwnd: HWND,
    pub column: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectCertParam {
    pub pcsc: PCCRYPTUI_SELECTCERTIFICATE_STRUCTW,
    pub cert: PCCERT_CONTEXT,
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            hInstance = hinstDLL;
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn strdupAtoW(str: *const ::core::ffi::c_char) -> *mut WCHAR {
    let len: DWORD = MultiByteToWideChar(
        CP_ACP,
        0,
        str as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    let ret: *mut WCHAR =
        malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
            as *mut WCHAR;
    if !ret.is_null() {
        MultiByteToWideChar(
            CP_ACP,
            0,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ret as LPWSTR,
            len as ::core::ffi::c_int,
        );
    }
    return ret;
}

unsafe extern "C" fn add_cert_columns(hwnd: HWND) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
    let mut rc: RECT = core::mem::zeroed();
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut column: LVCOLUMNW = core::mem::zeroed();

    SendMessageW(
        lv,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        (LVS_EX_FULLROWSELECT) as LPARAM,
    );
    GetWindowRect(lv, &raw mut rc);
    LoadStringW(
        hInstance,
        IDS_SUBJECT_COLUMN,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as core::ffi::c_int,
    );
    column.mask = (LVCF_WIDTH | LVCF_TEXT) as UINT;
    column.cx = (((rc.right - rc.left) * 29 / 100) - 2) as core::ffi::c_int;
    column.pszText = buf.as_mut_ptr();
    SendMessageW(lv, LVM_INSERTCOLUMNW, 0, &raw mut column as LPARAM);
    LoadStringW(
        hInstance,
        IDS_ISSUER_COLUMN,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as core::ffi::c_int,
    );
    SendMessageW(lv, LVM_INSERTCOLUMNW, 1, &raw mut column as LPARAM);
    column.cx = (((rc.right - rc.left) * 16 / 100) - 2) as core::ffi::c_int;
    LoadStringW(
        hInstance,
        IDS_EXPIRATION_COLUMN,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as core::ffi::c_int,
    );
    SendMessageW(lv, LVM_INSERTCOLUMNW, 2, &raw mut column as LPARAM);
    column.cx = (((rc.right - rc.left) * 23 / 100) - 1) as core::ffi::c_int;
    LoadStringW(
        hInstance,
        IDS_FRIENDLY_NAME_COLUMN,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as core::ffi::c_int,
    );
    SendMessageW(lv, LVM_INSERTCOLUMNW, 3, &raw mut column as LPARAM);
}

unsafe extern "C" fn add_cert_to_view(
    mut lv: HWND,
    mut cert: PCCERT_CONTEXT,
    mut allocatedLen: *mut DWORD,
    mut str: *mut LPWSTR,
) {
    let mut len: DWORD = 0;
    let mut item: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    let mut dateFmt: [WCHAR; 80] = [0; 80];
    let mut date: [WCHAR; 80] = [0; 80];
    let mut sysTime: SYSTEMTIME = _SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    let mut none: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    item.mask = (LVIF_IMAGE | LVIF_PARAM | LVIF_TEXT) as UINT;
    item.iItem =
        SendMessageW(lv, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM) as ::core::ffi::c_int;
    item.iSubItem = 0 as ::core::ffi::c_int;
    item.iImage = 0 as ::core::ffi::c_int;
    item.lParam = CertDuplicateCertificateContext(cert) as LPARAM;
    len = CertGetNameStringW(
        cert,
        CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD,
        0 as DWORD,
        NULL,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
    );
    if len > *allocatedLen {
        free(*str as *mut ::core::ffi::c_void);
        *str = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
            as LPWSTR;
        if !(*str).is_null() {
            *allocatedLen = len;
        }
    }
    if !(*str).is_null() {
        CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD,
            0 as DWORD,
            NULL,
            *str,
            len,
        );
        item.pszText = *str;
        SendMessageW(
            lv,
            LVM_INSERTITEMW as UINT,
            0 as WPARAM,
            &raw mut item as LPARAM,
        );
    }

    item.mask = LVIF_TEXT as UINT;
    len = CertGetNameStringW(
        cert,
        CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD,
        CERT_NAME_ISSUER_FLAG as DWORD,
        NULL,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
    );
    if len > *allocatedLen {
        free(*str as *mut ::core::ffi::c_void);
        *str = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
            as LPWSTR;
        if !(*str).is_null() {
            *allocatedLen = len;
        }
    }
    if !(*str).is_null() {
        CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD,
            CERT_NAME_ISSUER_FLAG as DWORD,
            NULL,
            *str,
            len,
        );
        item.pszText = *str;
        item.iSubItem = 1 as ::core::ffi::c_int;
        SendMessageW(
            lv,
            LVM_SETITEMTEXTW as UINT,
            item.iItem as WPARAM,
            &raw mut item as LPARAM,
        );
    }

    GetLocaleInfoW(
        LOCALE_SYSTEM_DEFAULT as LCID,
        LOCALE_SSHORTDATE as LCTYPE,
        &raw mut dateFmt as LPWSTR,
        (::core::mem::size_of::<[WCHAR; 80]>() as usize)
            .wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as ::core::ffi::c_int,
    );
    FileTimeToSystemTime(&raw mut (*(*cert).pCertInfo).NotAfter, &raw mut sysTime);
    GetDateFormatW(
        LOCALE_SYSTEM_DEFAULT as LCID,
        0 as DWORD,
        &raw mut sysTime,
        &raw mut dateFmt as *mut WCHAR as LPCWSTR,
        &raw mut date as LPWSTR,
        (::core::mem::size_of::<[WCHAR; 80]>() as usize)
            .wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as ::core::ffi::c_int,
    );
    item.pszText = &raw mut date as *mut WCHAR as LPWSTR;
    item.iSubItem = 2 as ::core::ffi::c_int;
    SendMessageW(
        lv,
        LVM_SETITEMTEXTW as UINT,
        item.iItem as WPARAM,
        &raw mut item as LPARAM,
    );

    if CertGetCertificateContextProperty(
        cert,
        CERT_FRIENDLY_NAME_PROP_ID as DWORD,
        NULL,
        &raw mut len,
    ) == 0
    {
        len = LoadStringW(
            hInstance,
            IDS_FRIENDLY_NAME_NONE as UINT,
            &raw mut none as LPWSTR,
            0 as ::core::ffi::c_int,
        ) as DWORD;
    }
    if len > *allocatedLen {
        free(*str as *mut ::core::ffi::c_void);
        *str = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
            as LPWSTR;
        if !(*str).is_null() {
            *allocatedLen = len;
        }
    }
    if !(*str).is_null() {
        if CertGetCertificateContextProperty(
            cert,
            CERT_FRIENDLY_NAME_PROP_ID as DWORD,
            *str as *mut ::core::ffi::c_void,
            &raw mut len,
        ) == 0
        {
            item.pszText = none;
        } else {
            item.pszText = *str;
        }
        item.iSubItem = 3 as ::core::ffi::c_int;
        SendMessageW(
            lv,
            LVM_SETITEMTEXTW as UINT,
            item.iItem as WPARAM,
            &raw mut item as LPARAM,
        );
    }
}

unsafe extern "C" fn get_cert_mgr_usages() -> LPSTR {
    static mut keyName: [WCHAR; 51] = [
        0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069,
        0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0043, 0x0072, 0x0079,
        0x0070, 0x0074, 0x006F, 0x0067, 0x0072, 0x0061, 0x0070, 0x0068, 0x0079, 0x005C, 0x0055,
        0x0049, 0x005C, 0x0043, 0x0065, 0x0072, 0x0074, 0x006D, 0x0067, 0x0072, 0x005C, 0x0050,
        0x0075, 0x0072, 0x0070, 0x006F, 0x0073, 0x0065, 0x0000,
    ];
    let mut str: LPSTR = core::ptr::null_mut();
    let mut key: HKEY = core::ptr::null_mut();

    if RegCreateKeyExW(
        HKEY_CURRENT_USER as HKEY,
        &raw const keyName as LPCWSTR,
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::null_mut(),
        &raw mut key,
        core::ptr::null_mut(),
    ) == 0
    {
        let mut rc: LONG = 0;
        let mut type_0: DWORD = 0;
        let mut size: DWORD = 0;

        rc = RegQueryValueExA(
            key,
            b"Purpose\0".as_ptr() as LPCSTR,
            core::ptr::null_mut(),
            &raw mut type_0,
            core::ptr::null_mut(),
            &raw mut size,
        ) as LONG;
        if (rc == 0 || rc == ERROR_MORE_DATA as LONG) && type_0 == REG_SZ as DWORD {
            str = malloc(size as usize) as LPSTR;
            if !str.is_null() {
                rc = RegQueryValueExA(
                    key,
                    b"Purpose\0".as_ptr() as LPCSTR,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    str as LPBYTE,
                    &raw mut size,
                ) as LONG;
                if rc != 0 {
                    free(str as *mut core::ffi::c_void);
                    str = core::ptr::null_mut();
                }
            }
        }
        RegCloseKey(key);
    }
    return str;
}

unsafe extern "C" fn initialize_purpose_selection(hwnd: HWND) {
    let cb: HWND = GetDlgItem(hwnd, (IDC_MGR_PURPOSE_SELECTION as i32));
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut usages: LPSTR;
    let mut index: i32;

    LoadStringW(
        hInstance,
        IDS_PURPOSE_ALL,
        buf.as_mut_ptr(),
        (ARRAY_SIZE!(buf)) as i32,
    );
    index = SendMessageW(
        cb,
        CB_INSERTSTRING,
        (-1i32) as WPARAM,
        buf.as_mut_ptr() as LPARAM,
    ) as i32;
    SendMessageW(
        cb,
        CB_SETITEMDATA,
        index as WPARAM,
        PurposeFilterShowAll as LPARAM,
    );
    LoadStringW(
        hInstance,
        IDS_PURPOSE_ADVANCED,
        buf.as_mut_ptr(),
        (ARRAY_SIZE!(buf)) as i32,
    );
    index = SendMessageW(
        cb,
        CB_INSERTSTRING,
        (-1i32) as WPARAM,
        buf.as_mut_ptr() as LPARAM,
    ) as i32;
    SendMessageW(
        cb,
        CB_SETITEMDATA,
        index as WPARAM,
        PurposeFilterShowAdvanced as LPARAM,
    );
    SendMessageW(cb, CB_SETCURSEL, 0 as WPARAM, 0 as LPARAM);
    usages = get_cert_mgr_usages();
    if !usages.is_null() {
        let mut ptr: LPSTR;
        let mut comma: LPSTR;

        ptr = usages;
        comma = strchr(ptr as *const i8, ',' as i32) as LPSTR;
        while !ptr.is_null() && *ptr != 0 {
            let mut info: PCCRYPT_OID_INFO;

            if !comma.is_null() {
                *comma = 0 as i8;
            }
            info = CryptFindOIDInfo(
                CRYPT_OID_INFO_OID_KEY as DWORD,
                ptr as *mut core::ffi::c_void,
                0 as DWORD,
            );
            if !info.is_null() {
                index = SendMessageW(cb, CB_INSERTSTRING, 0 as WPARAM, (*info).pwszName as LPARAM)
                    as i32;
                SendMessageW(cb, CB_SETITEMDATA, index as WPARAM, info as LPARAM);
            }
            ptr = if !comma.is_null() {
                comma.add(1)
            } else {
                core::ptr::null_mut()
            };
            comma = if !ptr.is_null() {
                strchr(ptr as *const i8, ',' as i32) as LPSTR
            } else {
                core::ptr::null_mut()
            };
        }
        free(usages as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn add_oid_to_usage(
    mut usage: *mut CERT_ENHKEY_USAGE,
    mut oid: LPSTR,
) -> *mut CERT_ENHKEY_USAGE {
    (*usage).rgpszUsageIdentifier = realloc(
        (*usage).rgpszUsageIdentifier as *mut ::core::ffi::c_void,
        ((*usage).cUsageIdentifier.wrapping_add(1 as DWORD) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
    ) as *mut LPSTR;
    if !(*usage).rgpszUsageIdentifier.is_null() {
        let fresh42 = (*usage).cUsageIdentifier;
        (*usage).cUsageIdentifier = (*usage).cUsageIdentifier.wrapping_add(1);
        let ref mut fresh43 = *(*usage).rgpszUsageIdentifier.offset(fresh42 as isize);
        *fresh43 = oid;
    } else {
        free(usage as *mut ::core::ffi::c_void);
        usage = ::core::ptr::null_mut::<CERT_ENHKEY_USAGE>();
    }
    return usage;
}

unsafe extern "C" fn convert_usages_str_to_usage(usageStr: LPSTR) -> *mut CERT_ENHKEY_USAGE {
    let mut usage: *mut CERT_ENHKEY_USAGE = calloc(
        1 as size_t,
        core::mem::size_of::<CERT_ENHKEY_USAGE>() as size_t,
    ) as *mut CERT_ENHKEY_USAGE;

    if !usage.is_null() {
        let mut ptr: LPSTR = core::ptr::null_mut::<CHAR>();
        let mut comma: LPSTR = core::ptr::null_mut::<CHAR>();

        ptr = usageStr;
        comma = strchr(ptr as *const core::ffi::c_char, ',' as i32) as LPSTR;

        while !usage.is_null() && !ptr.is_null() && *ptr as core::ffi::c_int != 0 {
            if !comma.is_null() {
                *comma = 0 as CHAR;
            }
            usage = add_oid_to_usage(usage, ptr);
            ptr = if !comma.is_null() {
                comma.offset(1 as core::ffi::c_int as isize)
            } else {
                core::ptr::null_mut::<CHAR>()
            };
            comma = (if !ptr.is_null() {
                strchr(ptr as *const core::ffi::c_char, ',' as i32)
            } else {
                core::ptr::null_mut::<core::ffi::c_char>()
            }) as LPSTR;
        }
    }
    return usage;
}

unsafe extern "C" fn create_advanced_filter() -> *mut CERT_ENHKEY_USAGE {
    let mut advancedUsage: *mut CERT_ENHKEY_USAGE = calloc(
        1 as size_t,
        core::mem::size_of::<CERT_ENHKEY_USAGE>() as size_t,
    ) as *mut CERT_ENHKEY_USAGE;
    if !advancedUsage.is_null() {
        let mut usages: *mut PCCRYPT_OID_INFO = core::ptr::null_mut::<PCCRYPT_OID_INFO>();
        if WTHelperGetKnownUsages(1 as DWORD, core::ptr::addr_of_mut!(usages)) != 0 {
            let mut disabledUsagesStr: LPSTR = core::ptr::null_mut::<CHAR>();
            disabledUsagesStr = get_cert_mgr_usages();
            if !disabledUsagesStr.is_null() {
                let mut disabledUsages: *mut CERT_ENHKEY_USAGE =
                    convert_usages_str_to_usage(disabledUsagesStr);
                if !disabledUsages.is_null() {
                    let mut ptr: *mut PCCRYPT_OID_INFO = core::ptr::null_mut::<PCCRYPT_OID_INFO>();
                    ptr = usages;
                    while !advancedUsage.is_null() && !(*ptr).is_null() {
                        let mut i: DWORD = 0;
                        let mut disabled: BOOL = (FALSE) as BOOL;
                        i = 0 as DWORD;
                        while disabled == 0 && i < (*disabledUsages).cUsageIdentifier {
                            if strcmp(
                                *(*disabledUsages).rgpszUsageIdentifier.offset(i as isize)
                                    as *const ::core::ffi::c_char,
                                (**ptr).pszOID as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                disabled = (TRUE) as BOOL;
                            }
                            i = i.wrapping_add(1);
                        }
                        if disabled == 0 {
                            advancedUsage =
                                add_oid_to_usage(advancedUsage, (**ptr).pszOID as LPSTR);
                        }
                        ptr = ptr.offset(1);
                    }
                    free((*disabledUsages).rgpszUsageIdentifier as *mut ::core::ffi::c_void);
                    free(disabledUsages as *mut ::core::ffi::c_void);
                }
                free(disabledUsagesStr as *mut ::core::ffi::c_void);
            }
            WTHelperGetKnownUsages(2 as DWORD, core::ptr::addr_of_mut!(usages));
        }
    }
    return advancedUsage;
}

unsafe extern "C" fn show_store_certs(mut hwnd: HWND, mut store: HCERTSTORE) {
    let mut lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
    let mut cb: HWND = GetDlgItem(hwnd, (IDC_MGR_PURPOSE_SELECTION as i32));
    let mut cert: PCCERT_CONTEXT = core::ptr::null();
    let mut allocatedLen: DWORD = 0;
    let mut str: LPWSTR = core::ptr::null_mut();
    let mut index: ::core::ffi::c_int;
    let mut filter: PurposeFilter = (PurposeFilterShowAll) as PurposeFilter;
    let mut oid: LPCSTR = core::ptr::null();
    let mut advanced: *mut CERT_ENHKEY_USAGE = core::ptr::null_mut();

    index = SendMessageW(cb, CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM) as ::core::ffi::c_int;
    if index >= 0 {
        let mut data: INT_PTR =
            SendMessageW(cb, CB_GETITEMDATA as UINT, index as WPARAM, 0 as LPARAM) as INT_PTR;

        if HIWORD!(data as DWORD) == 0 {
            filter = data as PurposeFilter;
        } else {
            let mut info: PCCRYPT_OID_INFO = data as PCCRYPT_OID_INFO;

            filter = (PurposeFilterShowOID) as PurposeFilter;
            oid = (*info).pszOID;
        }
    }
    if filter as ::core::ffi::c_uint
        == PurposeFilterShowAdvanced as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        advanced = create_advanced_filter();
    }
    loop {
        cert = CertEnumCertificatesInStore(store, cert);
        if !cert.is_null() {
            let mut show: BOOL = (FALSE) as BOOL;

            if filter as ::core::ffi::c_uint
                == PurposeFilterShowAll as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                show = (TRUE) as BOOL;
            } else {
                let mut numOIDs: ::core::ffi::c_int = 0;
                let mut cbOIDs: DWORD = 0;

                if CertGetValidUsages(
                    1,
                    core::ptr::addr_of_mut!(cert),
                    core::ptr::addr_of_mut!(numOIDs),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(cbOIDs),
                ) != 0
                {
                    if numOIDs == -1 {
                        /* -1 implies all usages are valid */
                        show = (TRUE) as BOOL;
                    } else {
                        let mut oids: *mut *mut ::core::ffi::c_char =
                            malloc(cbOIDs as size_t) as *mut *mut ::core::ffi::c_char;

                        if !oids.is_null() {
                            if CertGetValidUsages(
                                1,
                                core::ptr::addr_of_mut!(cert),
                                core::ptr::addr_of_mut!(numOIDs),
                                oids as *mut LPSTR,
                                core::ptr::addr_of_mut!(cbOIDs),
                            ) != 0
                            {
                                let mut i: ::core::ffi::c_int;

                                if filter as ::core::ffi::c_uint
                                    == PurposeFilterShowOID as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    i = 0;
                                    while show == 0 && i < numOIDs {
                                        if strcmp(
                                            *oids.offset(i as isize),
                                            oid as *const ::core::ffi::c_char,
                                        ) == 0
                                        {
                                            show = (TRUE) as BOOL;
                                        }
                                        i += 1;
                                    }
                                } else {
                                    i = 0;
                                    while show == 0 && i < numOIDs {
                                        let mut j: DWORD;

                                        j = 0;
                                        while show == 0 && j < (*advanced).cUsageIdentifier {
                                            if strcmp(
                                                *oids.offset(i as isize),
                                                *(*advanced).rgpszUsageIdentifier.offset(j as isize)
                                                    as *const ::core::ffi::c_char,
                                            ) == 0
                                            {
                                                show = (TRUE) as BOOL;
                                            }
                                            j = j.wrapping_add(1);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            free(oids as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if show != 0 {
                add_cert_to_view(
                    lv,
                    cert,
                    core::ptr::addr_of_mut!(allocatedLen),
                    core::ptr::addr_of_mut!(str),
                );
            }
        }
        if cert.is_null() {
            break;
        }
    }
    free(str as *mut ::core::ffi::c_void);
    if !advanced.is_null() {
        free((*advanced).rgpszUsageIdentifier as *mut ::core::ffi::c_void);
        free(advanced as *mut ::core::ffi::c_void);
    }
    SendMessageW(
        lv,
        LVM_SORTITEMSEX as UINT,
        lv as WPARAM,
        cert_mgr_sort_by_subject as usize as LPARAM,
    );
}

unsafe extern "C" fn show_cert_stores(hwnd: HWND, dwFlags: DWORD, data: *mut CertMgrData) {
    let mut storeList: *const CertMgrStoreInfo = core::ptr::null::<CertMgrStoreInfo>();
    let mut cStores: i32;
    let mut i: i32;
    let tab: HWND = GetDlgItem(hwnd, (IDC_MGR_STORES as i32));

    if dwFlags & CRYPTUI_CERT_MGR_PUBLISHER_TAB != 0 {
        storeList = core::ptr::addr_of!(publisherStoreList) as *const CertMgrStoreInfo;
        cStores = (core::mem::size_of::<[CertMgrStoreInfo; 3]>()
            / core::mem::size_of::<CertMgrStoreInfo>()) as i32;
    } else {
        storeList = core::ptr::addr_of!(defaultStoreList) as *const CertMgrStoreInfo;
        cStores = (core::mem::size_of::<[CertMgrStoreInfo; 6]>()
            / core::mem::size_of::<CertMgrStoreInfo>()) as i32;
    }
    if dwFlags & CRYPTUI_CERT_MGR_SINGLE_TAB_FLAG != 0 {
        cStores = 1;
    }
    (*data).nStores = cStores as DWORD;
    (*data).stores = storeList;
    i = 0;
    while i < cStores {
        let mut name: LPCWSTR;
        let mut item: TCITEMW = core::mem::zeroed();
        let mut store: HCERTSTORE;

        name = CryptFindLocalizedName((*storeList.offset(i as isize)).name);
        if name.is_null() {
            name = (*storeList.offset(i as isize)).name;
        }
        store = CertOpenStore(
            CERT_STORE_PROV_SYSTEM_W,
            0,
            0,
            CERT_SYSTEM_STORE_CURRENT_USER,
            ((*storeList.offset(i as isize)).name).cast(),
        );
        item.mask = TCIF_TEXT | TCIF_PARAM;
        item.pszText = name as LPWSTR;
        item.lParam = store as LPARAM;
        SendMessageW(
            tab,
            TCM_INSERTITEMW,
            i as WPARAM,
            &mut item as *mut TCITEMW as LPARAM,
        );
        // C: `for (..; i < cStores; i++)`. The step was lost, so the cert manager spun forever.
        i += 1;
    }
}

unsafe extern "C" fn free_certs(lv: HWND) {
    let mut item: LVITEMW = core::mem::zeroed();
    let items: i32 = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as i32;
    let mut i: i32;

    i = 0 as i32;
    while i < items {
        item.mask = LVIF_PARAM;
        item.iItem = i;
        item.iSubItem = 0 as i32;
        SendMessageW(lv, LVM_GETITEMW, 0, &raw mut item as LPARAM);
        CertFreeCertificateContext(item.lParam as PCCERT_CONTEXT);
        i += 1;
    }
}

unsafe extern "C" fn cert_mgr_index_to_store(tab: HWND, index: i32) -> HCERTSTORE {
    let mut item: TCITEMW = core::mem::zeroed();

    item.mask = TCIF_PARAM;
    SendMessageW(
        tab,
        TCM_GETITEMW,
        index as WPARAM,
        core::ptr::addr_of_mut!(item) as LPARAM,
    );
    return item.lParam as HCERTSTORE;
}

unsafe extern "C" fn cert_mgr_current_store(hwnd: HWND) -> HCERTSTORE {
    let tab: HWND = GetDlgItem(hwnd, (IDC_MGR_STORES as i32));

    return cert_mgr_index_to_store(
        tab,
        SendMessageW(tab, TCM_GETCURSEL, 0, 0) as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn close_stores(tab: HWND) {
    let mut i: ::core::ffi::c_int = 0;
    let mut tabs: ::core::ffi::c_int =
        SendMessageW(tab, TCM_GETITEMCOUNT, 0, 0) as ::core::ffi::c_int;

    i = 0;
    while i < tabs {
        CertCloseStore(cert_mgr_index_to_store(tab, i), 0);
        i += 1;
    }
}

unsafe extern "C" fn refresh_store_certs(hwnd: HWND) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));

    free_certs(lv);
    SendMessageW(lv, LVM_DELETEALLITEMS as UINT, 0 as WPARAM, 0 as LPARAM);
    show_store_certs(hwnd, cert_mgr_current_store(hwnd));
}

unsafe extern "C" fn add_known_usage(
    mut lv: HWND,
    mut info: PCCRYPT_OID_INFO,
    mut state: CheckBitmapIndex,
) {
    let mut item: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    item.mask = LVIF_TEXT | LVIF_STATE | LVIF_PARAM;
    item.state = INDEXTOSTATEIMAGEMASK!(state);
    item.stateMask = LVIS_STATEIMAGEMASK;
    item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as ::core::ffi::c_int;
    item.iSubItem = 0;
    item.lParam = info as LPARAM;
    item.pszText = (*info).pwszName as LPWSTR;
    SendMessageW(lv, LVM_INSERTITEMW, 0, &raw mut item as LPARAM);
}

unsafe extern "C" fn add_known_usages_to_list(mut lv: HWND, mut state: CheckBitmapIndex) {
    let mut usages: *mut PCCRYPT_OID_INFO = core::ptr::null_mut::<PCCRYPT_OID_INFO>();
    if WTHelperGetKnownUsages(1, &raw mut usages) != 0 {
        let mut ptr: *mut PCCRYPT_OID_INFO = core::ptr::null_mut::<PCCRYPT_OID_INFO>();
        ptr = usages;
        while !(*ptr).is_null() {
            add_known_usage(lv, *ptr, state);
            ptr = ptr.offset(1);
        }
        WTHelperGetKnownUsages(2, &raw mut usages);
    }
}
unsafe extern "C" fn toggle_usage(hwnd: HWND, iItem: ::core::ffi::c_int) {
    let mut item: LVITEMW = core::mem::zeroed();
    let mut res: ::core::ffi::c_int;
    let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));

    item.mask = LVIF_STATE;
    item.iItem = iItem;
    item.iSubItem = 0;
    item.stateMask = LVIS_STATEIMAGEMASK;
    res =
        SendMessageW(lv, LVM_GETITEMW, 0 as WPARAM, &raw mut item as LPARAM) as ::core::ffi::c_int;
    if res != 0 {
        let state: ::core::ffi::c_int = (item.state >> 12) as ::core::ffi::c_int;

        item.state =
            INDEXTOSTATEIMAGEMASK!(if state == CheckBitmapIndexChecked as ::core::ffi::c_int {
                CheckBitmapIndexUnchecked as ::core::ffi::c_int
            } else {
                CheckBitmapIndexChecked as ::core::ffi::c_int
            },) as UINT;
        SendMessageW(
            lv,
            LVM_SETITEMSTATE as UINT,
            iItem as WPARAM,
            &raw mut item as LPARAM,
        );
    }
}
unsafe extern "C" fn find_oid_in_list(lv: HWND, oid: LPCSTR) -> LONG_PTR {
    let oidInfo: PCCRYPT_OID_INFO = CryptFindOIDInfo(
        CRYPT_OID_INFO_OID_KEY as DWORD,
        oid as *mut ::core::ffi::c_void,
        CRYPT_ENHKEY_USAGE_OID_GROUP_ID as DWORD,
    );
    let mut ret: LONG_PTR;

    if !oidInfo.is_null() {
        let mut findInfo: LVFINDINFOW = core::mem::zeroed();

        findInfo.flags = LVFI_PARAM as UINT;
        findInfo.lParam = oidInfo as LPARAM;
        ret = SendMessageW(
            lv,
            LVM_FINDITEMW as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            &raw mut findInfo as LPARAM,
        ) as LONG_PTR;
    } else {
        let mut findInfo: LVFINDINFOA = core::mem::zeroed();

        findInfo.flags = LVFI_STRING as UINT;
        findInfo.psz = oid;
        ret = SendMessageW(
            lv,
            LVM_FINDITEMA as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            &raw mut findInfo as LPARAM,
        ) as LONG_PTR;
    }
    return ret;
}

unsafe extern "C" fn save_cert_mgr_usages(hwnd: HWND) {
    static keyName: [u16; 51] = [
        0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069,
        0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0043, 0x0072, 0x0079,
        0x0070, 0x0074, 0x006F, 0x0067, 0x0072, 0x0061, 0x0070, 0x0068, 0x0079, 0x005C, 0x0055,
        0x0049, 0x005C, 0x0043, 0x0065, 0x0072, 0x0074, 0x006D, 0x0067, 0x0072, 0x005C, 0x0050,
        0x0075, 0x0072, 0x0070, 0x006F, 0x0073, 0x0065, 0x0000,
    ];
    let mut key: HKEY = core::ptr::null_mut();
    let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));
    let purposes: i32 = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as i32;
    let mut i: i32;
    let mut item: LVITEMW = core::mem::zeroed();
    let mut str: LPSTR = core::ptr::null_mut();

    item.mask = (LVIF_STATE | LVIF_PARAM) as u32;
    item.iSubItem = 0 as i32;
    item.stateMask = LVIS_STATEIMAGEMASK as u32;
    i = 0 as i32;
    while i < purposes {
        item.iItem = i;
        if SendMessageW(lv, LVM_GETITEMW, 0, &mut item as *mut _ as LPARAM) != 0 {
            let state: i32 = (item.state >> 12) as i32;

            if state == CheckBitmapIndexUnchecked as i32 {
                let info: *mut CRYPT_OID_INFO = item.lParam as *mut CRYPT_OID_INFO;
                let mut firstString: BOOL = (TRUE) as BOOL;

                if str.is_null() {
                    str = malloc(strlen((*info).pszOID) + 1) as LPSTR;
                } else {
                    str = realloc(
                        str as *mut core::ffi::c_void,
                        strlen(str) + 1 + strlen((*info).pszOID) + 1,
                    ) as LPSTR;
                    firstString = (FALSE) as BOOL;
                }
                if !str.is_null() {
                    let mut ptr: LPSTR = if firstString != 0 {
                        str
                    } else {
                        str.offset(strlen(str) as isize)
                    };

                    if firstString == 0 {
                        let cur = ptr;
                        ptr = ptr.offset(1);
                        *cur = b',' as _;
                    }
                    strcpy(ptr, (*info).pszOID);
                }
            }
        }
        i += 1;
    }
    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        keyName.as_ptr(),
        0,
        core::ptr::null_mut(),
        0,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        &mut key,
        core::ptr::null_mut(),
    ) == 0
    {
        if !str.is_null() {
            RegSetValueExA(
                key,
                (b"Purpose\0".as_ptr()).cast(),
                0,
                REG_SZ,
                str as *const u8,
                (strlen(str) + 1) as DWORD,
            );
        } else {
            RegDeleteValueA(key, (b"Purpose\0".as_ptr()).cast());
        }
        RegCloseKey(key);
    }
    free(str as *mut core::ffi::c_void);
}

unsafe extern "system" fn cert_mgr_advanced_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    match msg {
        WM_INITDIALOG => {
            let mut rc: RECT = core::mem::zeroed();
            let mut column: LVCOLUMNW = core::mem::zeroed();
            let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));
            let mut imageList: HIMAGELIST = core::ptr::null_mut();
            let mut disabledUsages: LPSTR = core::ptr::null_mut();

            GetWindowRect(lv, &mut rc);
            column.mask = LVCF_WIDTH;
            column.cx = rc.right - rc.left;
            SendMessageW(lv, LVM_INSERTCOLUMNW, 0, &mut column as *mut _ as LPARAM);
            imageList = ImageList_Create(16, 16, ILC_COLOR4 | ILC_MASK, 4, 0);
            if !imageList.is_null() {
                let mut bmp: HBITMAP;
                let backColor: COLORREF = RGB!(255, 0, 255);

                bmp = LoadBitmapW(hInstance, MAKEINTRESOURCEW!(IDB_CHECKS));
                ImageList_AddMasked(imageList, bmp, backColor);
                DeleteObject((bmp).cast());
                ImageList_SetBkColor(imageList, CLR_NONE);
                SendMessageW(
                    lv,
                    LVM_SETIMAGELIST,
                    (LVSIL_STATE) as WPARAM,
                    imageList as LPARAM,
                );
                SetWindowLongPtrW(hwnd, DWLP_USER, imageList as LPARAM);
            }
            add_known_usages_to_list(lv, (CheckBitmapIndexChecked) as CheckBitmapIndex);
            disabledUsages = get_cert_mgr_usages();
            if !disabledUsages.is_null() {
                let mut ptr: LPSTR;
                let mut comma: LPSTR;

                ptr = disabledUsages;
                comma = strchr(ptr, ',' as _) as LPSTR;
                while !ptr.is_null() && *ptr != 0 {
                    let mut index: LONG_PTR;

                    if !comma.is_null() {
                        *comma = 0;
                    }
                    index = find_oid_in_list(lv, ptr);
                    if index != -1 {
                        toggle_usage(hwnd, (index) as i32);
                    }
                    ptr = if !comma.is_null() {
                        comma.offset(1)
                    } else {
                        core::ptr::null_mut()
                    };
                    comma = if !ptr.is_null() {
                        strchr(ptr, ',' as _) as LPSTR
                    } else {
                        core::ptr::null_mut()
                    };
                }
                free((disabledUsages).cast());
            }
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;
            let mut nm: *mut NMITEMACTIVATE;

            match (*hdr).code {
                NM_CLICK => {
                    nm = lp as *mut NMITEMACTIVATE;
                    toggle_usage(hwnd, (*nm).iItem);
                    SendMessageW(GetParent(hwnd), PSM_CHANGED, hwnd as WPARAM, 0);
                }
                _ => {}
            }
        }
        WM_COMMAND => {
            match wp {
                __c if __c == IDOK as _ => {
                    save_cert_mgr_usages(hwnd);
                    // C: ImageList_Destroy under `#ifndef __REACTOS__` -- compiled out here.
                    EndDialog(hwnd, (IDOK) as INT_PTR);
                }
                __c if __c == IDCANCEL as _ => {
                    // C: ImageList_Destroy under `#ifndef __REACTOS__` -- compiled out here.
                    EndDialog(hwnd, (IDCANCEL) as INT_PTR);
                }
                _ => {}
            }
        }
        _ => {}
    }
    0
}

unsafe extern "C" fn cert_mgr_clear_cert_selection(hwnd: HWND) {
    EnableWindow(GetDlgItem(hwnd, (IDC_MGR_EXPORT as i32)), (FALSE) as BOOL);
    EnableWindow(GetDlgItem(hwnd, (IDC_MGR_REMOVE as i32)), (FALSE) as BOOL);
    EnableWindow(GetDlgItem(hwnd, (IDC_MGR_VIEW as i32)), (FALSE) as BOOL);
    SendMessageW(
        GetDlgItem(hwnd, (IDC_MGR_PURPOSES as i32)),
        WM_SETTEXT as UINT,
        0 as WPARAM,
        core::ptr::addr_of!(empty) as *const WCHAR as LPARAM,
    );
    refresh_store_certs(hwnd);
}

unsafe extern "C" fn cert_mgr_index_to_cert(
    hwnd: HWND,
    index: ::core::ffi::c_int,
) -> PCCERT_CONTEXT {
    let mut cert: PCCERT_CONTEXT = core::ptr::null_mut();
    let mut item: LVITEMW = core::mem::zeroed();

    item.mask = LVIF_PARAM;
    item.iItem = index;
    item.iSubItem = 0;
    if SendMessageW(
        GetDlgItem(hwnd, (IDC_MGR_CERTS as i32)),
        LVM_GETITEMW,
        0,
        &mut item as *mut LVITEMW as LPARAM,
    ) != 0
    {
        cert = item.lParam as PCCERT_CONTEXT;
    }
    return cert;
}

unsafe extern "C" fn show_selected_cert(hwnd: HWND, index: ::core::ffi::c_int) {
    let cert: PCCERT_CONTEXT = cert_mgr_index_to_cert(hwnd, index);

    if !cert.is_null() {
        let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();

        memset(
            core::ptr::addr_of_mut!(viewInfo) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
        );
        viewInfo.dwSize = ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
        viewInfo.hwndParent = hwnd;
        viewInfo.pCertContext = cert;
        /* FIXME: this should be modal */
        CryptUIDlgViewCertificateW(
            core::ptr::addr_of_mut!(viewInfo) as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
            core::ptr::null_mut::<BOOL>(),
        );
    }
}

unsafe extern "C" fn get_cert_usages(mut cert: PCCERT_CONTEXT, mut str: *mut LPWSTR) {
    let mut usage: PCERT_ENHKEY_USAGE = ::core::ptr::null_mut::<_CTL_USAGE>();
    let mut size: DWORD = 0;
    if CertGetEnhancedKeyUsage(
        cert,
        CERT_FIND_PROP_ONLY_ENHKEY_USAGE_FLAG as DWORD,
        ::core::ptr::null_mut::<_CTL_USAGE>(),
        &raw mut size,
    ) != 0
    {
        usage = malloc(size as size_t) as PCERT_ENHKEY_USAGE;
        if CertGetEnhancedKeyUsage(
            cert,
            CERT_FIND_PROP_ONLY_ENHKEY_USAGE_FLAG as DWORD,
            usage,
            &raw mut size,
        ) == 0
        {
            free(usage as *mut ::core::ffi::c_void);
            usage = ::core::ptr::null_mut::<_CTL_USAGE>();
        }
    } else if CertGetEnhancedKeyUsage(
        cert,
        CERT_FIND_EXT_ONLY_ENHKEY_USAGE_FLAG as DWORD,
        ::core::ptr::null_mut::<_CTL_USAGE>(),
        &raw mut size,
    ) != 0
    {
        usage = malloc(size as size_t) as PCERT_ENHKEY_USAGE;
        if CertGetEnhancedKeyUsage(
            cert,
            CERT_FIND_EXT_ONLY_ENHKEY_USAGE_FLAG as DWORD,
            usage,
            &raw mut size,
        ) == 0
        {
            free(usage as *mut ::core::ffi::c_void);
            usage = ::core::ptr::null_mut::<_CTL_USAGE>();
        }
    } else {
        usage = ::core::ptr::null_mut::<_CTL_USAGE>();
    }
    if !usage.is_null() {
        if (*usage).cUsageIdentifier != 0 {
            static mut commaSpace: [WCHAR; 3] = [0x002Cu16, 0x0020, 0x0000];
            let mut i: DWORD = 0;
            let mut len: DWORD = 1 as DWORD;
            let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            i = 0 as DWORD;
            while i < (*usage).cUsageIdentifier {
                let mut info: PCCRYPT_OID_INFO = CryptFindOIDInfo(
                    CRYPT_OID_INFO_OID_KEY as DWORD,
                    *(*usage).rgpszUsageIdentifier.offset(i as isize) as *mut ::core::ffi::c_void,
                    CRYPT_ENHKEY_USAGE_OID_GROUP_ID as DWORD,
                );
                if !info.is_null() {
                    len = len.wrapping_add(lstrlenW((*info).pwszName) as DWORD);
                } else {
                    len = (len as size_t)
                        .wrapping_add(strlen(*(*usage).rgpszUsageIdentifier.offset(i as isize)
                            as *const ::core::ffi::c_char)) as DWORD;
                }
                if i < (*usage).cUsageIdentifier.wrapping_sub(1 as DWORD) {
                    len = len.wrapping_add(lstrlenW(&raw const commaSpace as LPCWSTR) as DWORD);
                }
                i = i.wrapping_add(1);
            }
            *str = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
                as LPWSTR;
            if !(*str).is_null() {
                i = 0 as DWORD;
                ptr = *str;
                while i < (*usage).cUsageIdentifier {
                    let mut info_0: PCCRYPT_OID_INFO = CryptFindOIDInfo(
                        CRYPT_OID_INFO_OID_KEY as DWORD,
                        *(*usage).rgpszUsageIdentifier.offset(i as isize)
                            as *mut ::core::ffi::c_void,
                        CRYPT_ENHKEY_USAGE_OID_GROUP_ID as DWORD,
                    );
                    if !info_0.is_null() {
                        lstrcpyW(ptr, (*info_0).pwszName);
                        ptr = ptr.offset(lstrlenW((*info_0).pwszName) as isize);
                    } else {
                        let mut src: LPCSTR =
                            *(*usage).rgpszUsageIdentifier.offset(i as isize) as LPCSTR;
                        while *src != 0 {
                            *ptr = *src as WCHAR;
                            ptr = ptr.offset(1);
                            src = src.offset(1);
                        }
                        *ptr = 0 as WCHAR;
                    }
                    if i < (*usage).cUsageIdentifier.wrapping_sub(1 as DWORD) {
                        lstrcpyW(ptr, &raw const commaSpace as LPCWSTR);
                        ptr = ptr.offset(lstrlenW(&raw const commaSpace as LPCWSTR) as isize);
                    }
                    i = i.wrapping_add(1);
                }
                *ptr = 0 as WCHAR;
            }
            free(usage as *mut ::core::ffi::c_void);
        } else {
            size = (MAX_STRING_LEN as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as DWORD;
            *str = malloc(size as size_t) as LPWSTR;
            if !(*str).is_null() {
                LoadStringW(
                    hInstance,
                    IDS_ALLOWED_PURPOSE_NONE as UINT,
                    *str,
                    MAX_STRING_LEN as ::core::ffi::c_int,
                );
            }
        }
    } else {
        size = (MAX_STRING_LEN as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
            as DWORD;
        *str = malloc(size as size_t) as LPWSTR;
        if !(*str).is_null() {
            LoadStringW(
                hInstance,
                IDS_ALLOWED_PURPOSE_ALL as UINT,
                *str,
                MAX_STRING_LEN as ::core::ffi::c_int,
            );
        }
    }
}

unsafe extern "C" fn cert_mgr_show_cert_usages(hwnd: HWND, index: ::core::ffi::c_int) {
    let text: HWND = GetDlgItem(hwnd, (IDC_MGR_PURPOSES as i32));
    let cert: PCCERT_CONTEXT = cert_mgr_index_to_cert(hwnd, index);
    let mut str: LPWSTR = core::ptr::null_mut();

    get_cert_usages(cert, &raw mut str);
    if !str.is_null() {
        SendMessageW(text, WM_SETTEXT, 0, str as LPARAM);
        free(str as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn cert_mgr_do_remove(mut hwnd: HWND) {
    let mut tabIndex: ::core::ffi::c_int = SendMessageW(
        GetDlgItem(hwnd, (IDC_MGR_STORES as i32)),
        TCM_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;
    let mut data: *mut CertMgrData =
        GetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int) as *mut CertMgrData;
    if (tabIndex as DWORD) < (*data).nStores {
        let mut lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
        let mut warning: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut pTitle: LPCWSTR = ::core::ptr::null::<WCHAR>();
        let mut warningID: ::core::ffi::c_int = 0;
        if SendMessageW(lv, LVM_GETSELECTEDCOUNT as UINT, 0 as WPARAM, 0 as LPARAM) > 1 as LRESULT {
            warningID = (*(*data).stores.offset(tabIndex as isize)).removePluralWarning;
        } else {
            warningID = (*(*data).stores.offset(tabIndex as isize)).removeWarning;
        }
        if !(*data).title.is_null() {
            pTitle = (*data).title;
        } else {
            LoadStringW(
                hInstance,
                IDS_CERT_MGR as UINT,
                &raw mut title as LPWSTR,
                (ARRAY_SIZE!(title)) as i32,
            );
            pTitle = &raw mut title as *mut WCHAR as LPCWSTR;
        }
        LoadStringW(
            hInstance,
            warningID as UINT,
            &raw mut warning as LPWSTR,
            (ARRAY_SIZE!(warning)) as i32,
        );
        if MessageBoxW(
            hwnd,
            &raw mut warning as *mut WCHAR as LPCWSTR,
            pTitle,
            MB_YESNO as UINT,
        ) == IDYES as ::core::ffi::c_int
        {
            let mut selection: ::core::ffi::c_int = -1;
            loop {
                selection = SendMessageW(
                    lv,
                    LVM_GETNEXTITEM as UINT,
                    selection as WPARAM,
                    LVNI_SELECTED as LPARAM,
                ) as ::core::ffi::c_int;
                if selection >= 0 as ::core::ffi::c_int {
                    let mut cert: PCCERT_CONTEXT = cert_mgr_index_to_cert(hwnd, selection);
                    CertDeleteCertificateFromStore(cert);
                }
                if !(selection >= 0 as ::core::ffi::c_int) {
                    break;
                }
            }
            cert_mgr_clear_cert_selection(hwnd);
        }
    }
}

unsafe extern "C" fn cert_mgr_do_export(hwnd: HWND) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
    let selectionCount: ::core::ffi::c_int =
        SendMessageW(lv, LVM_GETSELECTEDCOUNT, 0, 0) as ::core::ffi::c_int;

    if selectionCount == 1 {
        let selection: ::core::ffi::c_int = SendMessageW(
            lv,
            LVM_GETNEXTITEM,
            (-1i32) as WPARAM,
            (LVNI_SELECTED) as LPARAM,
        ) as ::core::ffi::c_int;

        if selection >= 0 {
            let cert: PCCERT_CONTEXT = cert_mgr_index_to_cert(hwnd, selection);

            if !cert.is_null() {
                let mut info: CRYPTUI_WIZ_EXPORT_INFO = core::mem::zeroed();

                info.dwSize = core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as DWORD;
                info.pwszExportFileName = core::ptr::null_mut();
                info.dwSubjectChoice = CRYPTUI_WIZ_EXPORT_CERT_CONTEXT;
                info.__bindgen_anon_1.pCertContext = cert;
                info.cStores = 0;
                CryptUIWizExport(
                    0,
                    hwnd,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(info) as PCCRYPTUI_WIZ_EXPORT_INFO,
                    core::ptr::null_mut(),
                );
            }
        }
    } else if selectionCount > 1 {
        let store: HCERTSTORE = CertOpenStore(
            CERT_STORE_PROV_MEMORY,
            0,
            0,
            CERT_STORE_CREATE_NEW_FLAG,
            core::ptr::null_mut(),
        );

        if !store.is_null() {
            let mut info_0: CRYPTUI_WIZ_EXPORT_INFO = core::mem::zeroed();
            let mut selection_0: ::core::ffi::c_int = -1;

            info_0.dwSize = core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as DWORD;
            info_0.pwszExportFileName = core::ptr::null_mut();
            info_0.dwSubjectChoice = CRYPTUI_WIZ_EXPORT_CERT_STORE_CERTIFICATES_ONLY;
            info_0.__bindgen_anon_1.hCertStore = store;
            info_0.cStores = 0;
            loop {
                selection_0 = SendMessageW(
                    lv,
                    LVM_GETNEXTITEM,
                    selection_0 as WPARAM,
                    (LVNI_SELECTED) as LPARAM,
                ) as ::core::ffi::c_int;
                if selection_0 >= 0 {
                    let cert_0: PCCERT_CONTEXT = cert_mgr_index_to_cert(hwnd, selection_0);

                    CertAddCertificateContextToStore(
                        store,
                        cert_0,
                        CERT_STORE_ADD_ALWAYS,
                        core::ptr::null_mut(),
                    );
                }
                if !(selection_0 >= 0) {
                    break;
                }
            }
            CryptUIWizExport(
                0,
                hwnd,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(info_0) as PCCRYPTUI_WIZ_EXPORT_INFO,
                core::ptr::null_mut(),
            );
            CertCloseStore(store, 0);
        }
    }
}

unsafe extern "C" fn cert_mgr_sort_by_text(lv: HWND, col: i32, index1: i32, index2: i32) -> i32 {
    let mut item: LVITEMW = core::mem::zeroed();
    let mut buf1: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut buf2: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];

    item.cchTextMax = ARRAY_SIZE!(buf1) as i32;
    item.mask = LVIF_TEXT as UINT;
    item.pszText = buf1.as_mut_ptr();
    item.iItem = index1;
    item.iSubItem = col;
    SendMessageW(
        lv,
        LVM_GETITEMW as UINT,
        0 as WPARAM,
        &mut item as *mut _ as LPARAM,
    );
    item.pszText = buf2.as_mut_ptr();
    item.iItem = index2;
    SendMessageW(
        lv,
        LVM_GETITEMW as UINT,
        0 as WPARAM,
        &mut item as *mut _ as LPARAM,
    );
    lstrcmpW(buf1.as_ptr(), buf2.as_ptr())
}

unsafe extern "system" fn cert_mgr_sort_by_subject(lp1: LPARAM, lp2: LPARAM, lp: LPARAM) -> i32 {
    return cert_mgr_sort_by_text(lp as HWND, 0, lp1 as i32, lp2 as i32);
}
unsafe extern "system" fn cert_mgr_sort_by_issuer(lp1: LPARAM, lp2: LPARAM, lp: LPARAM) -> i32 {
    return cert_mgr_sort_by_text(lp as HWND, 1, lp1 as i32, lp2 as i32);
}

unsafe extern "system" fn cert_mgr_sort_by_date(lp1: LPARAM, lp2: LPARAM, lp: LPARAM) -> i32 {
    let mut cert1: PCCERT_CONTEXT = lp1 as PCCERT_CONTEXT;
    let mut cert2: PCCERT_CONTEXT = lp2 as PCCERT_CONTEXT;
    return CompareFileTime(
        core::ptr::addr_of_mut!((*(*cert1).pCertInfo).NotAfter),
        core::ptr::addr_of_mut!((*(*cert2).pCertInfo).NotAfter),
    ) as i32;
}
unsafe extern "system" fn cert_mgr_sort_by_friendly_name(
    lp1: LPARAM,
    lp2: LPARAM,
    lp: LPARAM,
) -> core::ffi::c_int {
    return cert_mgr_sort_by_text(
        lp as HWND,
        3,
        lp1 as core::ffi::c_int,
        lp2 as core::ffi::c_int,
    );
}

unsafe extern "system" fn cert_mgr_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut data: *mut CertMgrData = ::core::ptr::null_mut::<CertMgrData>();

    match msg {
        WM_INITDIALOG => {
            let pCryptUICertMgr: PCCRYPTUI_CERT_MGR_STRUCT = lp as PCCRYPTUI_CERT_MGR_STRUCT;
            let tab: HWND = GetDlgItem(hwnd, (IDC_MGR_STORES as i32));

            data = malloc(::core::mem::size_of::<CertMgrData>() as size_t) as *mut CertMgrData;
            if data.is_null() {
                return 0 as INT_PTR;
            }
            (*data).imageList = ImageList_Create(
                16 as ::core::ffi::c_int,
                16 as ::core::ffi::c_int,
                (ILC_COLOR4 | ILC_MASK) as UINT,
                2 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if !(*data).imageList.is_null() {
                let mut bmp: HBITMAP = ::core::ptr::null_mut::<HBITMAP__>();
                let backColor: COLORREF = RGB!(255 as u8, 0 as u8, 255 as u8,);

                bmp = LoadBitmapW(
                    hInstance,
                    MAKEINTRESOURCEW!(IDB_SMALL_ICONS as WORD) as LPCWSTR,
                );
                ImageList_AddMasked((*data).imageList, bmp, backColor);
                DeleteObject(bmp as HGDIOBJ);
                ImageList_SetBkColor((*data).imageList, CLR_NONE as COLORREF);
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_MGR_CERTS as i32)),
                    LVM_SETIMAGELIST as UINT,
                    LVSIL_SMALL as WPARAM,
                    (*data).imageList as LPARAM,
                );
            }
            SetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int, data as LONG_PTR);
            (*data).title = (*pCryptUICertMgr).pwszTitle;

            initialize_purpose_selection(hwnd);
            add_cert_columns(hwnd);
            if !(*pCryptUICertMgr).pwszTitle.is_null() {
                SendMessageW(
                    hwnd,
                    WM_SETTEXT as UINT,
                    0 as WPARAM,
                    (*pCryptUICertMgr).pwszTitle as LPARAM,
                );
            }
            show_cert_stores(hwnd, (*pCryptUICertMgr).dwFlags, data);
            show_store_certs(hwnd, cert_mgr_index_to_store(tab, 0 as ::core::ffi::c_int));
        }
        #[cfg(any())]
        WM_DESTROY => {
            free_certs(GetDlgItem(hwnd, IDC_MGR_CERTS));
            close_stores(GetDlgItem(hwnd, IDC_MGR_STORES));
            data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut CertMgrData;
            HeapFree(GetProcessHeap(), 0, data);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                TCN_SELCHANGE => {
                    cert_mgr_clear_cert_selection(hwnd);
                }
                LVN_ITEMCHANGED => {
                    let nm: *mut NMITEMACTIVATE = lp as *mut NMITEMACTIVATE;
                    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
                    let numSelected: ::core::ffi::c_int =
                        SendMessageW(lv, LVM_GETSELECTEDCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
                            as ::core::ffi::c_int;

                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_MGR_EXPORT as i32)),
                        (numSelected > 0) as ::core::ffi::c_int,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_MGR_REMOVE as i32)),
                        (numSelected > 0) as ::core::ffi::c_int,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_MGR_VIEW as i32)),
                        (numSelected == 1) as ::core::ffi::c_int,
                    );
                    if numSelected == 1 {
                        cert_mgr_show_cert_usages(hwnd, (*nm).iItem);
                    } else {
                        SendMessageW(
                            GetDlgItem(hwnd, (IDC_MGR_PURPOSES as i32)),
                            WM_SETTEXT as UINT,
                            0 as WPARAM,
                            ::core::ptr::addr_of!(empty) as *const WCHAR as LPARAM,
                        );
                    }
                }
                x if x == NM_DBLCLK as i32 => {
                    show_selected_cert(hwnd, (*(lp as *mut NMITEMACTIVATE)).iItem);
                }
                LVN_KEYDOWN => {
                    let lvk: *mut NMLVKEYDOWN = lp as *mut NMLVKEYDOWN;

                    if (*lvk).wVKey as ::core::ffi::c_int == (VK_DELETE as i32) {
                        cert_mgr_do_remove(hwnd);
                    }
                }
                LVN_COLUMNCLICK => {
                    let nmlv: *mut NMLISTVIEW = lp as *mut NMLISTVIEW;
                    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));

                    match (*nmlv).iSubItem {
                        0 => {
                            SendMessageW(
                                lv,
                                LVM_SORTITEMSEX as UINT,
                                lv as WPARAM,
                                cert_mgr_sort_by_subject as usize as LPARAM,
                            );
                        }
                        1 => {
                            SendMessageW(
                                lv,
                                LVM_SORTITEMSEX as UINT,
                                lv as WPARAM,
                                cert_mgr_sort_by_issuer as usize as LPARAM,
                            );
                        }
                        2 => {
                            SendMessageW(
                                lv,
                                LVM_SORTITEMS as UINT,
                                0 as WPARAM,
                                cert_mgr_sort_by_date as usize as LPARAM,
                            );
                        }
                        3 => {
                            SendMessageW(
                                lv,
                                LVM_SORTITEMSEX as UINT,
                                lv as WPARAM,
                                cert_mgr_sort_by_friendly_name as usize as LPARAM,
                            );
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        WM_COMMAND => {
            match wp {
                _ if wp == ((CBN_SELCHANGE << 16) | IDC_MGR_PURPOSE_SELECTION) as WPARAM => {
                    cert_mgr_clear_cert_selection(hwnd);
                }
                __c if __c == IDC_MGR_IMPORT as _ => {
                    if CryptUIWizImport(
                        0 as DWORD,
                        hwnd,
                        ::core::ptr::null_mut(),
                        ::core::ptr::null_mut(),
                        cert_mgr_current_store(hwnd),
                    ) != 0
                    {
                        refresh_store_certs(hwnd);
                    }
                }
                __c if __c == IDC_MGR_ADVANCED as _ => {
                    if DialogBoxW!(
                        hInstance,
                        MAKEINTRESOURCEW!(IDD_CERT_MGR_ADVANCED as WORD) as LPCWSTR,
                        hwnd,
                        Some(cert_mgr_advanced_dlg_proc),
                    ) == IDOK as INT_PTR
                    {
                        let cb: HWND = GetDlgItem(hwnd, (IDC_MGR_PURPOSE_SELECTION as i32));
                        let mut index: ::core::ffi::c_int;
                        let mut len: ::core::ffi::c_int;
                        let mut curString: LPWSTR = ::core::ptr::null_mut::<WCHAR>();

                        index = SendMessageW(cb, CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                            as ::core::ffi::c_int;
                        if index >= 0 {
                            len = SendMessageW(
                                cb,
                                CB_GETLBTEXTLEN as UINT,
                                index as WPARAM,
                                0 as LPARAM,
                            ) as ::core::ffi::c_int;
                            curString =
                                malloc(((len + 1) as size_t).wrapping_mul(::core::mem::size_of::<
                                    WCHAR,
                                >(
                                )
                                    as size_t)) as LPWSTR;
                            SendMessageW(
                                cb,
                                CB_GETLBTEXT as UINT,
                                index as WPARAM,
                                curString as LPARAM,
                            );
                        }
                        SendMessageW(cb, CB_RESETCONTENT as UINT, 0 as WPARAM, 0 as LPARAM);
                        initialize_purpose_selection(hwnd);
                        if !curString.is_null() {
                            index = SendMessageW(
                                cb,
                                CB_FINDSTRINGEXACT as UINT,
                                (-(1 as ::core::ffi::c_int)) as WPARAM,
                                curString as LPARAM,
                            ) as ::core::ffi::c_int;
                            if index >= 0 {
                                SendMessageW(
                                    cb,
                                    CB_SETCURSEL as UINT,
                                    index as WPARAM,
                                    0 as LPARAM,
                                );
                            }
                            free(curString as *mut ::core::ffi::c_void);
                        }
                        refresh_store_certs(hwnd);
                    }
                }
                __c if __c == IDC_MGR_VIEW as _ => {
                    let lv: HWND = GetDlgItem(hwnd, (IDC_MGR_CERTS as i32));
                    let selection: ::core::ffi::c_int = SendMessageW(
                        lv,
                        LVM_GETNEXTITEM as UINT,
                        (-(1 as ::core::ffi::c_int)) as WPARAM,
                        LVNI_SELECTED as LPARAM,
                    ) as ::core::ffi::c_int;

                    if selection >= 0 {
                        show_selected_cert(hwnd, selection);
                    }
                }
                __c if __c == IDC_MGR_EXPORT as _ => {
                    cert_mgr_do_export(hwnd);
                }
                __c if __c == IDC_MGR_REMOVE as _ => {
                    cert_mgr_do_remove(hwnd);
                }
                __c if __c == IDCANCEL as _ => {
                    // C: the cleanup here is `#ifndef __REACTOS__`; ReactOS does it in
                    // WM_DESTROY (HeapFree). Translating both freed `data` twice.
                    EndDialog(hwnd, IDCANCEL as INT_PTR);
                }
                _ => {}
            }
        }
        _ => {}
    }
    return 0 as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgCertMgr(
    pCryptUICertMgr: PCCRYPTUI_CERT_MGR_STRUCT,
) -> BOOL {
    if (*pCryptUICertMgr).dwSize as usize != core::mem::size_of::<CRYPTUI_CERT_MGR_STRUCT>() {
        WARN!("unexpected size %ld\n", (*pCryptUICertMgr).dwSize);
        SetLastError((E_INVALIDARG) as DWORD);
        return (FALSE) as BOOL;
    }
    DialogBoxParamW(
        hInstance,
        MAKEINTRESOURCEW!(IDD_CERT_MGR),
        (*pCryptUICertMgr).hwndParent,
        Some(cert_mgr_dlg_proc),
        pCryptUICertMgr as LPARAM,
    );
    return (TRUE) as BOOL;
}

unsafe extern "system" fn enum_store_callback(
    pvSystemStore: *const core::ffi::c_void,
    dwFlags: DWORD,
    pStoreInfo: PCERT_SYSTEM_STORE_INFO,
    pvReserved: *mut core::ffi::c_void,
    pvArg: *mut core::ffi::c_void,
) -> BOOL {
    let tree: HWND = GetDlgItem(pvArg as HWND, (IDC_STORE_LIST as i32));
    let mut tvis: TVINSERTSTRUCTW = core::mem::zeroed();
    let mut localizedName: LPCWSTR;
    let mut ret: BOOL = (TRUE) as BOOL;

    tvis.hParent = core::ptr::null_mut();
    tvis.hInsertAfter = TVI_LAST;
    tvis.__bindgen_anon_1.item.mask = TVIF_TEXT;
    localizedName = CryptFindLocalizedName(pvSystemStore as LPCWSTR);
    if !localizedName.is_null() {
        let storeInfo: *mut StoreInfo =
            malloc(core::mem::size_of::<StoreInfo>() as size_t) as *mut StoreInfo;

        if !storeInfo.is_null() {
            (*storeInfo).type_ = SystemStore;
            (*storeInfo).DUMMYUNIONNAME.name = wcsdup(pvSystemStore as *const wchar_t) as LPWSTR;
            if !(*storeInfo).DUMMYUNIONNAME.name.is_null() {
                tvis.__bindgen_anon_1.item.mask |= TVIF_PARAM;
                tvis.__bindgen_anon_1.item.lParam = storeInfo as LPARAM;
            } else {
                free(storeInfo as *mut core::ffi::c_void);
                ret = (FALSE) as BOOL;
            }
        } else {
            ret = (FALSE) as BOOL;
        }
        tvis.__bindgen_anon_1.item.pszText = localizedName as LPWSTR;
    } else {
        tvis.__bindgen_anon_1.item.pszText = pvSystemStore as LPWSTR;
    }
    if ret != 0 {
        SendMessageW(tree, TVM_INSERTITEMW, 0, &mut tvis as *mut _ as LPARAM);
    }
    return ret;
}

unsafe extern "C" fn enumerate_stores(hwnd: HWND, pEnumData: *mut CRYPTUI_ENUM_DATA) {
    let mut i: DWORD;
    let tree: HWND = GetDlgItem(hwnd, (IDC_STORE_LIST as i32));

    i = 0;
    while i < (*pEnumData).cEnumArgs {
        CertEnumSystemStore(
            (*(*pEnumData).rgEnumArgs.offset(i as isize)).dwFlags,
            (*(*pEnumData).rgEnumArgs.offset(i as isize)).pvSystemStoreLocationPara,
            hwnd as *mut ::core::ffi::c_void,
            Some(enum_store_callback),
        );
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*pEnumData).cStores {
        let mut size: DWORD = 0;

        if CertGetStoreProperty(
            *(*pEnumData).rghStore.offset(i as isize),
            CERT_STORE_LOCALIZED_NAME_PROP_ID,
            NULL,
            &raw mut size,
        ) != 0
        {
            let name: *mut WCHAR = malloc(size as size_t) as *mut WCHAR;

            if !name.is_null() {
                if CertGetStoreProperty(
                    *(*pEnumData).rghStore.offset(i as isize),
                    CERT_STORE_LOCALIZED_NAME_PROP_ID,
                    name as *mut ::core::ffi::c_void,
                    &raw mut size,
                ) != 0
                {
                    let storeInfo: *mut StoreInfo =
                        malloc(::core::mem::size_of::<StoreInfo>() as size_t) as *mut StoreInfo;

                    if !storeInfo.is_null() {
                        let mut tvis: TVINSERTSTRUCTW = core::mem::zeroed();

                        (*storeInfo).type_ = StoreHandle;
                        (*storeInfo).DUMMYUNIONNAME.store =
                            *(*pEnumData).rghStore.offset(i as isize);
                        tvis.hParent = ::core::ptr::null_mut::<_TREEITEM>();
                        tvis.hInsertAfter = TVI_LAST;
                        tvis.__bindgen_anon_1.item.mask = (TVIF_TEXT | TVIF_PARAM) as UINT;
                        tvis.__bindgen_anon_1.item.pszText = name as LPWSTR;
                        tvis.__bindgen_anon_1.item.lParam = storeInfo as LPARAM;
                        SendMessageW(
                            tree,
                            TVM_INSERTITEMW as UINT,
                            0 as WPARAM,
                            &raw mut tvis as LPARAM,
                        );
                    }
                }
                free(name as *mut ::core::ffi::c_void);
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn free_store_info(tree: HWND) {
    let mut next: HTREEITEM = SendMessageW(
        tree,
        TVM_GETNEXTITEM as UINT,
        TVGN_CHILD as WPARAM,
        0 as LPARAM,
    ) as HTREEITEM;

    while !next.is_null() {
        let mut item: TVITEMW = core::mem::zeroed();
        memset(
            &raw mut item as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<TVITEMW>() as size_t,
        );
        item.mask = (TVIF_HANDLE | TVIF_PARAM) as UINT;
        item.hItem = next;
        SendMessageW(
            tree,
            TVM_GETITEMW as UINT,
            0 as WPARAM,
            &raw mut item as LPARAM,
        );
        if item.lParam != 0 {
            let storeInfo: *mut StoreInfo = item.lParam as *mut StoreInfo;

            if (*storeInfo).type_ as core::ffi::c_uint
                == SystemStore as core::ffi::c_int as core::ffi::c_uint
            {
                free((*storeInfo).DUMMYUNIONNAME.name as *mut core::ffi::c_void);
            }
            free(storeInfo as *mut core::ffi::c_void);
        }
        next = SendMessageW(
            tree,
            TVM_GETNEXTITEM as UINT,
            TVGN_NEXT as WPARAM,
            next as LPARAM,
        ) as HTREEITEM;
    }
}

unsafe extern "C" fn selected_item_to_store(tree: HWND, hItem: HTREEITEM) -> HCERTSTORE {
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut item: TVITEMW = core::mem::zeroed();
    let mut store: HCERTSTORE;

    memset(
        &mut item as *mut TVITEMW as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<TVITEMW>(),
    );
    item.mask = (TVIF_HANDLE | TVIF_PARAM | TVIF_TEXT) as UINT;
    item.hItem = hItem;
    item.cchTextMax = ARRAY_SIZE!(&buf) as core::ffi::c_int;
    item.pszText = buf.as_mut_ptr();
    SendMessageW(
        tree,
        TVM_GETITEMW as UINT,
        0 as WPARAM,
        &mut item as *mut TVITEMW as LPARAM,
    );
    if item.lParam != 0 {
        let storeInfo: *mut StoreInfo = item.lParam as *mut StoreInfo;

        if (*storeInfo).type_ as core::ffi::c_uint
            == StoreHandle as core::ffi::c_int as core::ffi::c_uint
        {
            store = (*storeInfo).DUMMYUNIONNAME.store;
        } else {
            store = CertOpenSystemStoreW(
                0 as HCRYPTPROV_LEGACY,
                (*storeInfo).DUMMYUNIONNAME.name as LPCWSTR,
            );
        }
    } else {
        /* It's implicitly a system store */
        store = CertOpenSystemStoreW(0 as HCRYPTPROV_LEGACY, buf.as_ptr() as LPCWSTR);
    }
    return store;
}

unsafe extern "system" fn select_store_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut selectInfo: *mut SelectStoreInfo = core::ptr::null_mut();
    let mut ret: INT_PTR = 0;

    match msg {
        WM_INITDIALOG => {
            selectInfo = lp as *mut SelectStoreInfo;
            SetWindowLongPtrW(hwnd, DWLP_USER, lp);
            if !(*(*selectInfo).info).pwszTitle.is_null() {
                SendMessageW(
                    hwnd,
                    WM_SETTEXT,
                    0,
                    (*(*selectInfo).info).pwszTitle as LPARAM,
                );
            }
            if !(*(*selectInfo).info).pwszText.is_null() {
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_STORE_TEXT as i32)),
                    WM_SETTEXT,
                    0,
                    (*(*selectInfo).info).pwszText as LPARAM,
                );
            }
            if (*(*selectInfo).info).dwFlags & CRYPTUI_ENABLE_SHOW_PHYSICAL_STORE == 0 {
                ShowWindow(
                    GetDlgItem(hwnd, (IDC_SHOW_PHYSICAL_STORES as i32)),
                    (FALSE as i32),
                );
            }
            enumerate_stores(hwnd, (*(*selectInfo).info).pEnumData);
        }
        WM_COMMAND => match wp {
            __c if __c == IDOK as _ => {
                let tree: HWND = GetDlgItem(hwnd, (IDC_STORE_LIST as i32));
                let selection: HTREEITEM =
                    SendMessageW(tree, TVM_GETNEXTITEM, (TVGN_CARET) as WPARAM, 0) as HTREEITEM;

                selectInfo = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectStoreInfo;
                if selection.is_null() {
                    let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];
                    let mut error: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];
                    let pTitle: *mut WCHAR;

                    if !(*(*selectInfo).info).pwszTitle.is_null() {
                        pTitle = (*(*selectInfo).info).pwszTitle;
                    } else {
                        LoadStringW(
                            hInstance,
                            IDS_SELECT_STORE_TITLE,
                            title.as_mut_ptr(),
                            (ARRAY_SIZE!(title)) as i32,
                        );
                        pTitle = title.as_mut_ptr();
                    }
                    LoadStringW(
                        hInstance,
                        IDS_SELECT_STORE,
                        error.as_mut_ptr(),
                        (ARRAY_SIZE!(error)) as i32,
                    );
                    MessageBoxW(hwnd, error.as_ptr(), pTitle, MB_ICONEXCLAMATION | MB_OK);
                } else {
                    let store: HCERTSTORE = selected_item_to_store(tree, selection);

                    if (*(*selectInfo).info).pfnSelectedStoreCallback.is_none()
                        || (*(*selectInfo).info)
                            .pfnSelectedStoreCallback
                            .unwrap_unchecked()(
                            store, hwnd, (*(*selectInfo).info).pvArg
                        ) != 0
                    {
                        (*selectInfo).store = store;
                        free_store_info(tree);
                        EndDialog(hwnd, (IDOK) as INT_PTR);
                    } else {
                        CertCloseStore(store, 0);
                    }
                }
                ret = (TRUE) as INT_PTR;
            }
            __c if __c == IDCANCEL as _ => {
                free_store_info(GetDlgItem(hwnd, (IDC_STORE_LIST as i32)));
                EndDialog(hwnd, (IDCANCEL) as INT_PTR);
                ret = (TRUE) as INT_PTR;
            }
            _ => {}
        },
        _ => {}
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgSelectStoreW(
    info: PCRYPTUI_SELECTSTORE_INFO_W,
) -> HCERTSTORE {
    let mut selectInfo = SelectStoreInfo {
        info,
        store: core::ptr::null_mut(),
    };

    if (*info).dwSize != core::mem::size_of::<CRYPTUI_SELECTSTORE_INFO_W>() as DWORD {
        WARN!("unexpected size %ld\n", (*info).dwSize);
        SetLastError((E_INVALIDARG) as DWORD);
        return core::ptr::null_mut();
    }
    DialogBoxParamW(
        hInstance,
        MAKEINTRESOURCEW!(IDD_SELECT_STORE),
        (*info).parent,
        Some(select_store_dlg_proc),
        &mut selectInfo as *mut SelectStoreInfo as LPARAM,
    );
    selectInfo.store
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgSelectStoreA(
    info: PCRYPTUI_SELECTSTORE_INFO_A,
) -> HCERTSTORE {
    let mut infoW: CRYPTUI_SELECTSTORE_INFO_W = core::mem::zeroed();
    let mut ret: HCERTSTORE = core::ptr::null_mut();
    let mut len: i32;

    if (*info).dwSize as usize != core::mem::size_of::<CRYPTUI_SELECTSTORE_INFO_A>() {
        WARN!("unexpected size %ld\n", (*info).dwSize);
        SetLastError((E_INVALIDARG) as DWORD);
        return core::ptr::null_mut();
    }
    memcpy(
        &mut infoW as *mut _ as *mut core::ffi::c_void,
        info as *const core::ffi::c_void,
        core::mem::size_of::<CRYPTUI_SELECTSTORE_INFO_A>(),
    );
    if !(*info).pszTitle.is_null() {
        len = MultiByteToWideChar(
            CP_ACP,
            0,
            (*info).pszTitle as LPCSTR,
            -(1 as i32),
            core::ptr::null_mut(),
            0 as i32,
        );
        infoW.pwszTitle = malloc(len as usize * core::mem::size_of::<u16>()) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP,
            0,
            (*info).pszTitle as LPCSTR,
            -(1 as i32),
            infoW.pwszTitle,
            len,
        );
    }
    if !(*info).pszText.is_null() {
        len = MultiByteToWideChar(
            CP_ACP,
            0,
            (*info).pszText as LPCSTR,
            -(1 as i32),
            core::ptr::null_mut(),
            0 as i32,
        );
        infoW.pwszText = malloc(len as usize * core::mem::size_of::<u16>()) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP,
            0,
            (*info).pszText as LPCSTR,
            -(1 as i32),
            infoW.pwszText,
            len,
        );
    }
    ret = CryptUIDlgSelectStoreW(&mut infoW);
    free(infoW.pwszText as *mut core::ffi::c_void);
    free(infoW.pwszTitle as *mut core::ffi::c_void);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgViewCertificateA(
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTA,
    pfPropertiesChanged: *mut BOOL,
) -> BOOL {
    let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
    let mut title: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    WINE_TRACE!("(%p, %p)\n", pCertViewInfo, pfPropertiesChanged);
    memcpy(
        core::ptr::addr_of_mut!(viewInfo) as *mut core::ffi::c_void,
        pCertViewInfo as *const core::ffi::c_void,
        core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
    );
    'error: {
        if !(*pCertViewInfo).szTitle.is_null() {
            let len: core::ffi::c_int = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pCertViewInfo).szTitle,
                -1,
                core::ptr::null_mut::<WCHAR>(),
                0 as core::ffi::c_int,
            );
            title = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
                as LPWSTR;
            if !title.is_null() {
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*pCertViewInfo).szTitle,
                    -1,
                    title,
                    len,
                );
                viewInfo.szTitle = title as LPCWSTR;
            } else {
                ret = FALSE as BOOL;
                break 'error;
            }
        }
        if (*pCertViewInfo).cPropSheetPages != 0 {
            WINE_FIXME!("ignoring additional prop sheet pages\n");
            viewInfo.cPropSheetPages = 0 as DWORD;
        }
        ret = CryptUIDlgViewCertificateW(core::ptr::addr_of_mut!(viewInfo), pfPropertiesChanged);
        free(title as *mut core::ffi::c_void);
    }
    return ret;
}
unsafe extern "system" fn read_text_callback(
    dwCookie: DWORD_PTR,
    buf: LPBYTE,
    cb: LONG,
    pcb: *mut LONG,
) -> DWORD {
    let string: *mut ReadStringStruct = dwCookie as *mut ReadStringStruct;
    let cch: LONG = min!(
        (cb as usize).wrapping_div(core::mem::size_of::<WCHAR>()) as LONG,
        (*string).len - (*string).pos,
    );
    memmove(
        buf as *mut core::ffi::c_void,
        (*string).buf.offset((*string).pos as isize) as *const core::ffi::c_void,
        (cch as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    (*string).pos += cch;
    *pcb = (cch as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as LONG;
    return 0;
}

unsafe extern "C" fn add_unformatted_text_to_control(hwnd: HWND, text: LPCWSTR, len: LONG) {
    let mut string: ReadStringStruct = ReadStringStruct {
        buf: core::ptr::null(),
        pos: 0,
        len: 0,
    };
    let mut editstream: EDITSTREAM = core::mem::zeroed();

    string.buf = text;
    string.pos = 0;
    string.len = len;
    editstream.dwCookie = core::ptr::addr_of_mut!(string) as DWORD_PTR;
    editstream.dwError = 0;
    editstream.pfnCallback = Some(read_text_callback);
    SendMessageW(
        hwnd,
        EM_STREAMIN,
        (SF_TEXT | SFF_SELECTION | SF_UNICODE) as WPARAM,
        core::ptr::addr_of_mut!(editstream) as LPARAM,
    );
}

unsafe extern "C" fn add_string_resource_to_control(mut hwnd: HWND, mut id: ::core::ffi::c_int) {
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: LONG = 0;
    len = LoadStringW(
        hInstance,
        id as UINT,
        &raw mut str as LPWSTR,
        0 as ::core::ffi::c_int,
    ) as LONG;
    add_unformatted_text_to_control(hwnd, str as LPCWSTR, len);
}

unsafe extern "C" fn add_text_with_paraformat_to_control(
    hwnd: HWND,
    text: LPCWSTR,
    len: LONG,
    fmt: *const PARAFORMAT2,
) {
    add_unformatted_text_to_control(hwnd, text, len);
    SendMessageW(hwnd, EM_SETPARAFORMAT, 0, fmt as LPARAM);
}

unsafe extern "C" fn add_string_resource_with_paraformat_to_control(
    hwnd: HWND,
    id: ::core::ffi::c_int,
    fmt: *const PARAFORMAT2,
) {
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: LONG = 0;
    len = LoadStringW(
        hInstance,
        id as UINT,
        core::ptr::addr_of_mut!(str) as LPWSTR,
        0,
    ) as LONG;
    add_text_with_paraformat_to_control(hwnd, str as LPCWSTR, len, fmt);
}

unsafe extern "C" fn get_cert_name_string(
    pCertContext: PCCERT_CONTEXT,
    dwType: DWORD,
    dwFlags: DWORD,
) -> LPWSTR {
    let mut buf: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD;

    len = CertGetNameStringW(
        pCertContext,
        dwType,
        dwFlags,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    );
    if len != 0 {
        buf = malloc(len as usize * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !buf.is_null() {
            CertGetNameStringW(
                pCertContext,
                dwType,
                dwFlags,
                core::ptr::null_mut(),
                buf,
                len,
            );
        }
    }
    buf
}

unsafe extern "C" fn add_cert_string_to_control(
    hwnd: HWND,
    pCertContext: PCCERT_CONTEXT,
    dwType: DWORD,
    dwFlags: DWORD,
) {
    let name: LPWSTR = get_cert_name_string(pCertContext, dwType, dwFlags);

    if !name.is_null() {
        /* Don't include NULL-terminator in output */
        let len: DWORD = lstrlenW(name as LPCWSTR) as DWORD;

        add_unformatted_text_to_control(hwnd, name as LPCWSTR, len as LONG);
        free(name as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn add_icon_to_control(hwnd: HWND, id: i32) {
    let mut hr: HRESULT;
    let mut richEditOle: *mut IRichEditOle = core::ptr::null_mut();
    let mut object: *mut IOleObject = core::ptr::null_mut();
    let mut clsid: CLSID = core::mem::zeroed();
    let mut oleCache: LPOLECACHE = core::ptr::null_mut();
    let mut formatEtc: FORMATETC = core::mem::zeroed();
    let mut conn: DWORD = 0;
    let mut dataObject: *mut IDataObject = core::ptr::null_mut();
    let mut bitmap: HBITMAP = core::ptr::null_mut();
    let mut stgm: STGMEDIUM = core::mem::zeroed();
    let mut clientSite: *mut IOleClientSite = core::ptr::null_mut();
    let mut reObject: REOBJECT = core::mem::zeroed();

    SendMessageW(
        hwnd,
        SendMessageW as UINT,
        EM_GETOLEINTERFACE as WPARAM,
        &mut richEditOle as *mut _ as LPARAM,
    );
    if richEditOle.is_null() {
        // goto end
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    hr = OleCreateDefaultHandler(
        &GUID_NULL,
        core::ptr::null_mut(),
        &IID_IOleObject,
        &mut object as *mut _ as *mut LPVOID,
    );
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    hr = IOleObject_GetUserClassID(object, &mut clsid);
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    hr = IOleObject_QueryInterface(
        object,
        &IID_IOleCache,
        &mut oleCache as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    formatEtc.cfFormat = (CF_BITMAP as u16);
    formatEtc.ptd = core::ptr::null_mut();
    formatEtc.dwAspect = DVASPECT_CONTENT;
    formatEtc.lindex = -1;
    formatEtc.tymed = TYMED_GDI;
    hr = IOleCache_Cache(oleCache, &mut formatEtc, 0, &mut conn);
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    hr = IOleObject_QueryInterface(
        object,
        &IID_IDataObject,
        &mut dataObject as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    hr = IRichEditOle_GetClientSite(richEditOle, &mut clientSite);
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    bitmap = LoadImageW(
        hInstance,
        MAKEINTRESOURCEW!(id as u16),
        IMAGE_BITMAP,
        0,
        0,
        LR_DEFAULTSIZE | LR_LOADTRANSPARENT,
    ) as HBITMAP;
    if bitmap.is_null() {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }
    stgm.tymed = TYMED_GDI;
    stgm.__bindgen_anon_1.hBitmap = bitmap;
    stgm.pUnkForRelease = core::ptr::null_mut();
    hr = IDataObject_SetData(dataObject, &mut formatEtc, &mut stgm, (TRUE) as BOOL);
    if hr < 0 {
        __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
        return;
    }

    reObject.cbStruct = core::mem::size_of::<REOBJECT>() as DWORD;
    reObject.cp = (REO_CP_SELECTION) as i32;
    reObject.clsid = clsid;
    reObject.poleobj = object;
    reObject.pstg = core::ptr::null_mut();
    reObject.polesite = clientSite;
    reObject.sizel.cx = 0;
    reObject.sizel.cy = reObject.sizel.cx;
    reObject.dvaspect = DVASPECT_CONTENT;
    reObject.dwFlags = 0;
    reObject.dwUser = 0;

    IRichEditOle_InsertObject(richEditOle, &mut reObject);

    __cleanup_add_icon(clientSite, dataObject, oleCache, object, richEditOle);
}

/// Shared `end:` tail of `add_icon_to_control`.
unsafe fn __cleanup_add_icon(
    clientSite: *mut IOleClientSite,
    dataObject: *mut IDataObject,
    oleCache: LPOLECACHE,
    object: *mut IOleObject,
    richEditOle: *mut IRichEditOle,
) {
    if !clientSite.is_null() {
        IOleClientSite_Release(clientSite);
    }
    if !dataObject.is_null() {
        IDataObject_Release(dataObject);
    }
    if !oleCache.is_null() {
        IOleCache_Release(oleCache);
    }
    if !object.is_null() {
        IOleObject_Release(object);
    }
    if !richEditOle.is_null() {
        IRichEditOle_Release(richEditOle);
    }
}

unsafe extern "C" fn add_oid_text_to_control(mut hwnd: HWND, mut oid: *mut ::core::ffi::c_char) {
    let mut nl: WCHAR = '\n' as WCHAR;
    let mut oidInfo: PCCRYPT_OID_INFO = CryptFindOIDInfo(
        CRYPT_OID_INFO_OID_KEY as DWORD,
        oid as *mut ::core::ffi::c_void,
        0 as DWORD,
    );
    let mut parFmt: PARAFORMAT2 = _paraformat2 {
        cbSize: 0,
        dwMask: 0,
        wNumbering: 0,
        wEffects: 0,
        dxStartIndent: 0,
        dxRightIndent: 0,
        dxOffset: 0,
        wAlignment: 0,
        cTabCount: 0,
        rgxTabs: [0; 32],
        dySpaceBefore: 0,
        dySpaceAfter: 0,
        dyLineSpacing: 0,
        sStyle: 0,
        bLineSpacingRule: 0,
        bOutlineLevel: 0,
        wShadingWeight: 0,
        wShadingStyle: 0,
        wNumberingStart: 0,
        wNumberingStyle: 0,
        wNumberingTab: 0,
        wBorderSpace: 0,
        wBorderWidth: 0,
        wBorders: 0,
    };
    parFmt.cbSize = ::core::mem::size_of::<PARAFORMAT2>() as UINT;
    parFmt.dwMask = PFM_STARTINDENT as DWORD;
    parFmt.dxStartIndent = (MY_INDENT * 3) as LONG;
    if !oidInfo.is_null() {
        add_text_with_paraformat_to_control(
            hwnd,
            (*oidInfo).pwszName,
            lstrlenW((*oidInfo).pwszName) as LONG,
            &raw mut parFmt,
        );
        add_unformatted_text_to_control(hwnd, &raw mut nl as LPCWSTR, 1 as LONG);
    }
}
unsafe extern "C" fn findSupportedOID(oid: LPCSTR) -> *mut OIDToString {
    let mut indexHigh: i32 = ARRAY_SIZE!(oidMap) as i32 - 1;
    let mut indexLow: i32 = 0;

    while indexLow <= indexHigh {
        let mut cmp: i32;
        let i: i32 = (indexLow + indexHigh) / 2;
        cmp = strcmp(oid as *const i8, oidMap[i as usize].oid as *const i8);
        if cmp == 0 {
            return (&raw mut oidMap as *mut OIDToString).offset(i as isize);
        }
        if cmp > 0 {
            indexLow = i + 1;
        } else {
            indexHigh = i - 1;
        }
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn add_local_oid_text_to_control(text: HWND, oid: LPCSTR) {
    let mut entry: *mut OIDToString = core::ptr::null_mut::<OIDToString>();
    let mut nl: WCHAR = '\n' as i32 as WCHAR;
    let mut parFmt: PARAFORMAT2 = core::mem::zeroed();

    parFmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    parFmt.dwMask = PFM_STARTINDENT as DWORD;
    parFmt.dxStartIndent = (MY_INDENT * 3) as LONG;
    entry = findSupportedOID(oid);
    if !entry.is_null() {
        let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut linebreak: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut multiline: BOOL = FALSE as BOOL;
        let mut len: ::core::ffi::c_int = 0;

        len = LoadStringW(
            hInstance,
            (*entry).id as UINT,
            &raw mut str as LPWSTR,
            0 as ::core::ffi::c_int,
        );
        ptr = str;
        loop {
            linebreak = wmemchr(ptr, '\n' as i32 as WCHAR, len as size_t) as *mut WCHAR;
            if !linebreak.is_null() {
                let mut copy: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];

                multiline = TRUE as BOOL;
                /* The source string contains a newline, which the richedit
                 * control won't find since it's interpreted as a paragraph
                 * break.  Therefore copy up to the newline.  lstrcpynW always
                 * NULL-terminates, so pass one more than the length of the
                 * source line so the copy includes the entire line and the
                 * NULL-terminator.
                 */
                lstrcpynW(
                    &raw mut copy as LPWSTR,
                    ptr as LPCWSTR,
                    (linebreak.offset_from(ptr) as ::core::ffi::c_longlong
                        + 1 as ::core::ffi::c_longlong) as ::core::ffi::c_int,
                );
                add_text_with_paraformat_to_control(
                    text,
                    &raw mut copy as *mut WCHAR as LPCWSTR,
                    linebreak.offset_from(ptr) as ::core::ffi::c_longlong as LONG,
                    &raw mut parFmt,
                );
                ptr = linebreak.offset(1 as isize);
                add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
            } else if multiline != 0 && *ptr as ::core::ffi::c_int != 0 {
                /* Add the last line */
                add_text_with_paraformat_to_control(
                    text,
                    ptr as LPCWSTR,
                    (len as ::core::ffi::c_longlong
                        - ptr.offset_from(str) as ::core::ffi::c_longlong)
                        as LONG,
                    &raw mut parFmt,
                );
                add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
            }
            if linebreak.is_null() {
                break;
            }
        }
        if multiline == 0 {
            add_text_with_paraformat_to_control(text, str as LPCWSTR, len as LONG, &raw mut parFmt);
            add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
        }
    } else {
        let mut oidW: *mut WCHAR = malloc(
            (strlen(oid as *const ::core::ffi::c_char) as usize + 1 as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>()) as size_t,
        ) as *mut WCHAR;

        if !oidW.is_null() {
            let mut src: LPCSTR = core::ptr::null::<CHAR>();
            let mut dst: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

            src = oid;
            dst = oidW;
            while *src != 0 {
                *dst = *src as WCHAR;
                src = src.offset(1);
                dst = dst.offset(1);
            }
            *dst = 0 as WCHAR;
            add_text_with_paraformat_to_control(
                text,
                oidW as LPCWSTR,
                lstrlenW(oidW as LPCWSTR) as LONG,
                &raw mut parFmt,
            );
            add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
            free(oidW as *mut ::core::ffi::c_void);
        }
    }
}

unsafe extern "C" fn display_app_usages(
    text: HWND,
    cert: PCCERT_CONTEXT,
    anyUsageAdded: *mut BOOL,
) {
    static mut any_app_policy: [::core::ffi::c_char; 24] = szOID_ANY_APPLICATION_POLICY;
    let mut nl: WCHAR = '\n' as WCHAR;
    let mut charFmt: CHARFORMATW = core::mem::zeroed();
    let mut policyExt: PCERT_EXTENSION = core::ptr::null_mut();
    if *anyUsageAdded == 0 {
        let mut parFmt: PARAFORMAT2 = core::mem::zeroed();

        parFmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
        parFmt.dwMask = PFM_STARTINDENT as DWORD;
        parFmt.dxStartIndent = MY_INDENT as LONG;
        add_string_resource_with_paraformat_to_control(
            text,
            (IDS_CERT_INFO_PURPOSES as UINT) as i32,
            &raw mut parFmt,
        );
        add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
        *anyUsageAdded = TRUE as BOOL;
    }
    memset(
        &raw mut charFmt as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<CHARFORMATW>() as size_t,
    );
    charFmt.cbSize = core::mem::size_of::<CHARFORMATW>() as UINT;
    charFmt.dwMask = CFM_BOLD as DWORD;
    charFmt.dwEffects = 0 as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        &raw mut charFmt as LPARAM,
    );
    policyExt = CertFindExtension(
        szOID_APPLICATION_CERT_POLICIES.as_ptr() as LPCSTR,
        (*(*cert).pCertInfo).cExtension,
        (*(*cert).pCertInfo).rgExtension as *mut CERT_EXTENSION,
    );
    if !policyExt.is_null() {
        let mut policies: *mut CERT_POLICIES_INFO = core::ptr::null_mut();
        let mut size: DWORD = 0;

        if CryptDecodeObjectEx(
            X509_ASN_ENCODING as DWORD,
            X509_CERT_POLICIES,
            (*policyExt).Value.pbData,
            (*policyExt).Value.cbData,
            CRYPT_DECODE_ALLOC_FLAG as DWORD,
            core::ptr::null_mut(),
            &raw mut policies as *mut ::core::ffi::c_void,
            &raw mut size,
        ) != 0
        {
            let mut i: DWORD = 0;

            i = 0 as DWORD;
            while i < (*policies).cPolicyInfo {
                let mut j: DWORD = 0;

                j = 0 as DWORD;
                while j < (*(*policies).rgPolicyInfo.offset(i as isize)).cPolicyQualifier {
                    add_local_oid_text_to_control(
                        text,
                        (*(*(*policies).rgPolicyInfo.offset(i as isize))
                            .rgPolicyQualifier
                            .offset(j as isize))
                        .pszPolicyQualifierId as LPCSTR,
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            LocalFree(policies as HLOCAL);
        }
    } else {
        add_oid_text_to_control(text, &raw mut any_app_policy as *mut ::core::ffi::c_char);
    }
}

unsafe extern "C" fn display_cert_usages(
    mut text: HWND,
    mut cert: PCCERT_CONTEXT,
    mut anyUsageAdded: *mut BOOL,
) -> BOOL {
    let mut nl: WCHAR = '\n' as i32 as WCHAR;
    let mut size: DWORD = 0;
    let mut badUsages: BOOL = FALSE as BOOL;
    if CertGetEnhancedKeyUsage(cert, 0 as DWORD, ::core::ptr::null_mut(), &raw mut size) != 0 {
        let mut charFmt: CHARFORMATW = core::mem::zeroed();
        static mut any_cert_policy: [::core::ffi::c_char; 12] = szOID_ANY_CERT_POLICY;
        let mut usage: *mut CERT_ENHKEY_USAGE = malloc(size as size_t) as *mut CERT_ENHKEY_USAGE;
        if !usage.is_null() {
            if CertGetEnhancedKeyUsage(cert, 0 as DWORD, usage as PCERT_ENHKEY_USAGE, &raw mut size)
                != 0
            {
                let mut i: DWORD = 0;
                if *anyUsageAdded == 0 {
                    let mut parFmt: PARAFORMAT2 = core::mem::zeroed();
                    parFmt.cbSize = ::core::mem::size_of::<PARAFORMAT2>() as UINT;
                    parFmt.dwMask = PFM_STARTINDENT as DWORD;
                    parFmt.dxStartIndent = MY_INDENT as LONG;
                    add_string_resource_with_paraformat_to_control(
                        text,
                        IDS_CERT_INFO_PURPOSES as _,
                        &raw mut parFmt,
                    );
                    add_unformatted_text_to_control(text, &raw mut nl as LPCWSTR, 1 as LONG);
                    *anyUsageAdded = TRUE as BOOL;
                }
                memset(
                    &raw mut charFmt as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<CHARFORMATW>() as size_t,
                );
                charFmt.cbSize = ::core::mem::size_of::<CHARFORMATW>() as UINT;
                charFmt.dwMask = CFM_BOLD as DWORD;
                charFmt.dwEffects = 0 as DWORD;
                SendMessageW(
                    text,
                    EM_SETCHARFORMAT as UINT,
                    SCF_SELECTION as WPARAM,
                    &raw mut charFmt as LPARAM,
                );
                if (*usage).cUsageIdentifier == 0 {
                    add_oid_text_to_control(
                        text,
                        &raw mut any_cert_policy as *mut ::core::ffi::c_char,
                    );
                } else {
                    i = 0 as DWORD;
                    while i < (*usage).cUsageIdentifier {
                        add_local_oid_text_to_control(
                            text,
                            *(*usage).rgpszUsageIdentifier.offset(i as isize) as LPCSTR,
                        );
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                badUsages = TRUE as BOOL;
            }
            free(usage as *mut ::core::ffi::c_void);
        } else {
            badUsages = TRUE as BOOL;
        }
    } else {
        badUsages = TRUE as BOOL;
    }
    return badUsages;
}

unsafe extern "C" fn set_policy_text(
    mut text: HWND,
    mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
) {
    let mut includeCertUsages: BOOL = (FALSE) as BOOL;
    let mut includeAppUsages: BOOL = (FALSE) as BOOL;
    let mut badUsages: BOOL = (FALSE) as BOOL;
    let mut anyUsageAdded: BOOL = (FALSE) as BOOL;
    if (*pCertViewInfo).cPurposes != 0 {
        let mut i: DWORD = 0;
        i = 0 as DWORD;
        while i < (*pCertViewInfo).cPurposes {
            if strcmp(
                *(*pCertViewInfo).rgszPurposes.offset(i as isize) as *const ::core::ffi::c_char,
                szOID_ANY_CERT_POLICY.as_ptr(),
            ) == 0
            {
                includeCertUsages = (TRUE) as BOOL;
            } else if strcmp(
                *(*pCertViewInfo).rgszPurposes.offset(i as isize) as *const ::core::ffi::c_char,
                szOID_ANY_APPLICATION_POLICY.as_ptr(),
            ) == 0
            {
                includeAppUsages = (TRUE) as BOOL;
            } else {
                badUsages = (TRUE) as BOOL;
            }
            i = i.wrapping_add(1);
        }
    } else {
        includeAppUsages = (TRUE) as BOOL;
        includeCertUsages = includeAppUsages;
    }
    if includeAppUsages != 0 {
        display_app_usages(text, (*pCertViewInfo).pCertContext, &raw mut anyUsageAdded);
    }
    if includeCertUsages != 0 {
        badUsages =
            display_cert_usages(text, (*pCertViewInfo).pCertContext, &raw mut anyUsageAdded);
    }
    if badUsages != 0 {
        let mut parFmt: PARAFORMAT2 = core::mem::zeroed();

        parFmt.cbSize = ::core::mem::size_of::<PARAFORMAT2>() as UINT;
        parFmt.dwMask = PFM_STARTINDENT as DWORD;
        parFmt.dxStartIndent = MY_INDENT as LONG;
        add_string_resource_with_paraformat_to_control(
            text,
            IDS_CERT_INFO_BAD_PURPOSES as core::ffi::c_int,
            &raw mut parFmt,
        );
    }
}

unsafe extern "C" fn find_policy_qualifier(
    policies: *mut CERT_POLICIES_INFO,
    policyOid: LPCSTR,
) -> *mut CRYPT_OBJID_BLOB {
    let mut ret: *mut CRYPT_OBJID_BLOB = core::ptr::null_mut();
    let mut i: DWORD;
    i = 0;
    while ret.is_null() && i < (*policies).cPolicyInfo {
        let mut j: DWORD;
        j = 0;
        while ret.is_null() && j < (*(*policies).rgPolicyInfo.offset(i as isize)).cPolicyQualifier {
            if strcmp(
                (*(*(*policies).rgPolicyInfo.offset(i as isize))
                    .rgPolicyQualifier
                    .offset(j as isize))
                .pszPolicyQualifierId as *const i8,
                policyOid as *const i8,
            ) == 0
            {
                ret = core::ptr::addr_of_mut!(
                    (*(*(*policies).rgPolicyInfo.offset(i as isize))
                        .rgPolicyQualifier
                        .offset(j as isize))
                    .Qualifier
                );
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn get_cps_str_from_qualifier(qualifier: *const CRYPT_OBJID_BLOB) -> *mut WCHAR {
    let mut qualifierStr: LPWSTR = core::ptr::null_mut();
    let mut qualifierValue: *mut CERT_NAME_VALUE = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if CryptDecodeObjectEx(
        X509_ASN_ENCODING as DWORD,
        X509_NAME_VALUE,
        (*qualifier).pbData,
        (*qualifier).cbData,
        CRYPT_DECODE_ALLOC_FLAG as DWORD,
        core::ptr::null_mut(),
        &raw mut qualifierValue as *mut core::ffi::c_void,
        &raw mut size,
    ) != 0
    {
        size = CertRDNValueToStrW(
            (*qualifierValue).dwValueType,
            &raw mut (*qualifierValue).Value,
            core::ptr::null_mut(),
            0 as DWORD,
        );
        qualifierStr =
            malloc((size as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
                as LPWSTR;
        if !qualifierStr.is_null() {
            CertRDNValueToStrW(
                (*qualifierValue).dwValueType,
                &raw mut (*qualifierValue).Value,
                qualifierStr,
                size,
            );
        }
        LocalFree(qualifierValue as HLOCAL);
    }
    return qualifierStr as *mut WCHAR;
}

unsafe extern "C" fn get_user_notice_from_qualifier(
    qualifier: *const CRYPT_OBJID_BLOB,
) -> *mut WCHAR {
    let mut str: LPWSTR = core::ptr::null_mut();
    let mut qualifierValue: *mut CERT_POLICY_QUALIFIER_USER_NOTICE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    if CryptDecodeObjectEx(
        X509_ASN_ENCODING,
        X509_PKIX_POLICY_QUALIFIER_USERNOTICE,
        (*qualifier).pbData,
        (*qualifier).cbData,
        CRYPT_DECODE_ALLOC_FLAG,
        core::ptr::null_mut(),
        &raw mut qualifierValue as *mut ::core::ffi::c_void,
        &raw mut size,
    ) != 0
    {
        str = wcsdup((*qualifierValue).pszDisplayText);
        LocalFree(qualifierValue as HLOCAL);
    }
    str
}

unsafe extern "C" fn set_issuer_statement(
    mut hwnd: HWND,
    mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
) {
    let mut policyExt: PCERT_EXTENSION = ::core::ptr::null_mut::<_CERT_EXTENSION>();
    if (*pCertViewInfo).dwFlags & CRYPTUI_DISABLE_ISSUERSTATEMENT as DWORD == 0 && {
        policyExt = CertFindExtension(
            szOID_CERT_POLICIES.as_ptr() as LPCSTR,
            (*(*(*pCertViewInfo).pCertContext).pCertInfo).cExtension,
            (*(*(*pCertViewInfo).pCertContext).pCertInfo).rgExtension as *mut CERT_EXTENSION,
        );
        !policyExt.is_null()
    } {
        let mut policies: *mut CERT_POLICIES_INFO = ::core::ptr::null_mut::<CERT_POLICIES_INFO>();
        let mut size: DWORD = 0;
        if CryptDecodeObjectEx(
            X509_ASN_ENCODING as DWORD,
            (*policyExt).pszObjId as LPCSTR,
            (*policyExt).Value.pbData,
            (*policyExt).Value.cbData,
            CRYPT_DECODE_ALLOC_FLAG as DWORD,
            ::core::ptr::null_mut::<_CRYPT_DECODE_PARA>(),
            &raw mut policies as *mut ::core::ffi::c_void,
            &raw mut size,
        ) != 0
        {
            let mut qualifier: *mut CRYPT_OBJID_BLOB = ::core::ptr::null_mut::<CRYPT_OBJID_BLOB>();
            let mut cps: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            let mut userNotice: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            qualifier =
                find_policy_qualifier(policies, szOID_PKIX_POLICY_QUALIFIER_CPS.as_ptr() as LPCSTR);
            if !qualifier.is_null() {
                cps = get_cps_str_from_qualifier(qualifier) as LPWSTR;
            }
            qualifier = find_policy_qualifier(
                policies,
                szOID_PKIX_POLICY_QUALIFIER_USERNOTICE.as_ptr() as LPCSTR,
            );
            if !qualifier.is_null() {
                userNotice = get_user_notice_from_qualifier(qualifier) as LPWSTR;
            }
            if !cps.is_null() || !userNotice.is_null() {
                let mut issuerStatement: *mut IssuerStatement =
                    malloc(::core::mem::size_of::<IssuerStatement>() as size_t)
                        as *mut IssuerStatement;
                if !issuerStatement.is_null() {
                    (*issuerStatement).cps = cps;
                    (*issuerStatement).userNotice = userNotice;
                    EnableWindow(
                        GetDlgItem(hwnd, IDC_ISSUERSTATEMENT as ::core::ffi::c_int),
                        TRUE as BOOL,
                    );
                    SetWindowLongPtrW(
                        hwnd,
                        DWLP_USER as ::core::ffi::c_int,
                        issuerStatement as ULONG_PTR as LONG_PTR,
                    );
                }
            }
            LocalFree(policies as HLOCAL);
        }
    }
}

unsafe extern "C" fn set_cert_info(
    mut hwnd: HWND,
    mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
) {
    let mut charFmt: CHARFORMATW = core::mem::zeroed();
    let mut parFmt: PARAFORMAT2 = core::mem::zeroed();
    let mut icon: HWND = GetDlgItem(hwnd, IDC_CERTIFICATE_ICON as i32);
    let mut text: HWND = GetDlgItem(hwnd, IDC_CERTIFICATE_INFO as i32);
    let mut provSigner: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
        (*pCertViewInfo).__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
        (*pCertViewInfo).idxSigner,
        (*pCertViewInfo).fCounterSigner,
        (*pCertViewInfo).idxCounterSigner,
    );
    let mut root_local: *mut CRYPT_PROVIDER_CERT = (*provSigner)
        .pasCertChain
        .offset(((*provSigner).csCertChain.wrapping_sub(1 as DWORD)) as isize)
        as *mut CRYPT_PROVIDER_CERT;

    if (*provSigner).pChainContext.is_null()
        || ((*(*provSigner).pChainContext).TrustStatus.dwErrorStatus
            & (CERT_TRUST_IS_PARTIAL_CHAIN as DWORD))
            != 0
    {
        add_icon_to_control(icon, IDB_CERT_WARNING as i32);
    } else if (*root_local).fTrustedRoot == 0 {
        add_icon_to_control(icon, IDB_CERT_ERROR as i32);
    } else {
        add_icon_to_control(icon, IDB_CERT as i32);
    }

    memset(
        core::ptr::addr_of_mut!(charFmt) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<CHARFORMATW>() as usize,
    );
    charFmt.cbSize = core::mem::size_of::<CHARFORMATW>() as UINT;
    charFmt.dwMask = CFM_BOLD as DWORD;
    charFmt.dwEffects = CFE_BOLD as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    /* FIXME: vertically center text */
    parFmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    parFmt.dwMask = PFM_STARTINDENT as DWORD;
    parFmt.dxStartIndent = MY_INDENT as LONG;
    add_string_resource_with_paraformat_to_control(
        text,
        IDS_CERTIFICATEINFORMATION as core::ffi::c_int,
        core::ptr::addr_of_mut!(parFmt),
    );

    text = GetDlgItem(hwnd, IDC_CERTIFICATE_STATUS as i32);
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    if (*provSigner).dwError == TRUST_E_CERT_SIGNATURE as DWORD {
        add_string_resource_with_paraformat_to_control(
            text,
            IDS_CERT_INFO_BAD_SIG as core::ffi::c_int,
            core::ptr::addr_of_mut!(parFmt),
        );
    } else if (*provSigner).pChainContext.is_null()
        || ((*(*provSigner).pChainContext).TrustStatus.dwErrorStatus
            & (CERT_TRUST_IS_PARTIAL_CHAIN as DWORD))
            != 0
    {
        add_string_resource_with_paraformat_to_control(
            text,
            IDS_CERT_INFO_PARTIAL_CHAIN as core::ffi::c_int,
            core::ptr::addr_of_mut!(parFmt),
        );
    } else if (*root_local).fTrustedRoot == 0 {
        if (*provSigner).csCertChain == 1 as DWORD && (*root_local).fSelfSigned != 0 {
            add_string_resource_with_paraformat_to_control(
                text,
                IDS_CERT_INFO_UNTRUSTED_CA as core::ffi::c_int,
                core::ptr::addr_of_mut!(parFmt),
            );
        } else {
            add_string_resource_with_paraformat_to_control(
                text,
                IDS_CERT_INFO_UNTRUSTED_ROOT as core::ffi::c_int,
                core::ptr::addr_of_mut!(parFmt),
            );
        }
    } else {
        set_policy_text(text, pCertViewInfo);
        set_issuer_statement(hwnd, pCertViewInfo);
    }
}

unsafe extern "C" fn set_cert_name_string(
    hwnd: HWND,
    cert: PCCERT_CONTEXT,
    nameFlags: DWORD,
    heading: ::core::ffi::c_int,
) {
    let mut nl: WCHAR = '\n' as WCHAR;
    let text: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_NAMES as i32));
    let mut charFmt: CHARFORMATW = core::mem::zeroed();
    let mut parFmt: PARAFORMAT2 = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(charFmt) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<CHARFORMATW>() as size_t,
    );
    charFmt.cbSize = core::mem::size_of::<CHARFORMATW>() as UINT;
    charFmt.dwMask = CFM_BOLD as DWORD;
    charFmt.dwEffects = CFE_BOLD as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    parFmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    parFmt.dwMask = PFM_STARTINDENT as DWORD;
    parFmt.dxStartIndent = (MY_INDENT * 3) as LONG;
    add_string_resource_with_paraformat_to_control(text, heading, core::ptr::addr_of_mut!(parFmt));
    charFmt.dwEffects = 0 as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    add_cert_string_to_control(
        text,
        cert,
        CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD,
        nameFlags,
    );
    add_unformatted_text_to_control(text, core::ptr::addr_of_mut!(nl) as LPCWSTR, 1 as LONG);
    add_unformatted_text_to_control(text, core::ptr::addr_of_mut!(nl) as LPCWSTR, 1 as LONG);
    add_unformatted_text_to_control(text, core::ptr::addr_of_mut!(nl) as LPCWSTR, 1 as LONG);
}

unsafe extern "C" fn add_date_string_to_control(hwnd: HWND, fileTime: *const FILETIME) {
    let mut dateFmt: [WCHAR; 80] = [0; 80];
    let mut date: [WCHAR; 80] = [0; 80];
    let mut sysTime: SYSTEMTIME = core::mem::zeroed();

    GetLocaleInfoW(
        LOCALE_SYSTEM_DEFAULT,
        LOCALE_SSHORTDATE,
        dateFmt.as_mut_ptr(),
        ARRAY_SIZE!(dateFmt) as core::ffi::c_int,
    );
    FileTimeToSystemTime(fileTime, &mut sysTime);
    GetDateFormatW(
        LOCALE_SYSTEM_DEFAULT,
        0,
        &mut sysTime,
        dateFmt.as_ptr(),
        date.as_mut_ptr(),
        ARRAY_SIZE!(date) as core::ffi::c_int,
    );
    add_unformatted_text_to_control(hwnd, date.as_ptr(), lstrlenW(date.as_ptr()) as LONG);
}

unsafe extern "C" fn set_cert_validity_period(mut hwnd: HWND, mut cert: PCCERT_CONTEXT) {
    let mut nl: WCHAR = '\n' as WCHAR;
    let mut text: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_NAMES as i32));
    let mut charFmt: CHARFORMATW = core::mem::zeroed();
    let mut parFmt: PARAFORMAT2 = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(charFmt) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<CHARFORMATW>() as size_t,
    );
    charFmt.cbSize = core::mem::size_of::<CHARFORMATW>() as UINT;
    charFmt.dwMask = CFM_BOLD as DWORD;
    charFmt.dwEffects = CFE_BOLD as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    parFmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    parFmt.dwMask = PFM_STARTINDENT as DWORD;
    parFmt.dxStartIndent = (MY_INDENT * 3) as LONG;
    add_string_resource_with_paraformat_to_control(
        text,
        (IDS_VALID_FROM as i32),
        core::ptr::addr_of_mut!(parFmt),
    );
    charFmt.dwEffects = 0 as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    add_date_string_to_control(text, core::ptr::addr_of!((*(*cert).pCertInfo).NotBefore));
    charFmt.dwEffects = CFE_BOLD as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    add_string_resource_to_control(text, (IDS_VALID_TO as i32));
    charFmt.dwEffects = 0 as DWORD;
    SendMessageW(
        text,
        EM_SETCHARFORMAT as UINT,
        SCF_SELECTION as WPARAM,
        core::ptr::addr_of_mut!(charFmt) as LPARAM,
    );
    add_date_string_to_control(text, core::ptr::addr_of!((*(*cert).pCertInfo).NotAfter));
    add_unformatted_text_to_control(text, core::ptr::addr_of_mut!(nl) as LPCWSTR, 1 as LONG);
}

unsafe extern "C" fn set_general_info(
    hwnd: HWND,
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
) {
    set_cert_info(hwnd, pCertViewInfo);
    set_cert_name_string(
        hwnd,
        (*pCertViewInfo).pCertContext,
        0 as DWORD,
        (IDS_SUBJECT_HEADING as i32),
    );
    set_cert_name_string(
        hwnd,
        (*pCertViewInfo).pCertContext,
        CERT_NAME_ISSUER_FLAG as DWORD,
        (IDS_ISSUER_HEADING as i32),
    );
    set_cert_validity_period(hwnd, (*pCertViewInfo).pCertContext);
}

unsafe extern "system" fn user_notice_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut text: HWND;
    let mut issuerStatement: *mut IssuerStatement;

    match msg {
        WM_INITDIALOG => {
            text = GetDlgItem(hwnd, (IDC_USERNOTICE as i32));
            issuerStatement = lp as *mut IssuerStatement;
            add_unformatted_text_to_control(
                text,
                (*issuerStatement).userNotice as LPCWSTR,
                lstrlenW((*issuerStatement).userNotice as LPCWSTR) as LONG,
            );
            if !(*issuerStatement).cps.is_null() {
                SetWindowLongPtrW(hwnd, DWLP_USER, (*issuerStatement).cps as LPARAM);
            } else {
                EnableWindow(GetDlgItem(hwnd, (IDC_CPS as i32)), (FALSE) as BOOL);
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDOK as _ => {
                EndDialog(hwnd, (IDOK) as INT_PTR);
                ret = (TRUE) as INT_PTR;
            }
            __c if __c == IDC_CPS as _ => {
                let mut bctx: *mut IBindCtx = core::ptr::null_mut();
                let mut cps: LPWSTR;

                CreateBindCtx(0, &mut bctx);
                cps = GetWindowLongPtrW(hwnd, DWLP_USER) as LPWSTR;
                HlinkSimpleNavigateToString(
                    cps,
                    core::ptr::null(),
                    core::ptr::null(),
                    core::ptr::null_mut(),
                    bctx,
                    core::ptr::null_mut(),
                    HLNF_OPENINNEWWINDOW,
                    0,
                );
                IBindCtx_Release(bctx);
            }
            _ => {}
        },
        _ => {}
    }
    ret
}

unsafe extern "C" fn show_user_notice(hwnd: HWND, issuerStatement: *mut IssuerStatement) {
    DialogBoxParamW(
        hInstance,
        MAKEINTRESOURCEW!(IDD_USERNOTICE),
        hwnd,
        Some(user_notice_dlg_proc),
        issuerStatement as LPARAM,
    );
}
unsafe extern "system" fn general_dlg_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wp: WPARAM,
    mut lp: LPARAM,
) -> INT_PTR {
    let mut page: *mut PROPSHEETPAGEW = ::core::ptr::null_mut::<PROPSHEETPAGEW>();
    let mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW =
        ::core::ptr::null::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>();
    WINE_TRACE!("(%p, %08x, %08Ix, %08Ix)\n", hwnd, msg, wp, lp);
    match msg {
        WM_INITDIALOG => {
            page = lp as *mut PROPSHEETPAGEW;
            pCertViewInfo = (*page).lParam as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW;
            if (*pCertViewInfo).dwFlags & CRYPTUI_DISABLE_ADDTOSTORE as DWORD != 0 {
                ShowWindow(GetDlgItem(hwnd, (IDC_ADDTOSTORE as i32)), (FALSE as i32));
            }
            EnableWindow(
                GetDlgItem(hwnd, (IDC_ISSUERSTATEMENT as i32)),
                (FALSE) as BOOL,
            );
            set_general_info(hwnd, pCertViewInfo);
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_ADDTOSTORE as _ => {
                CryptUIWizImport(
                    0 as DWORD,
                    hwnd,
                    ::core::ptr::null::<WCHAR>(),
                    ::core::ptr::null::<CRYPTUI_WIZ_IMPORT_SRC_INFO>(),
                    NULL,
                );
            }
            __c if __c == IDC_ISSUERSTATEMENT as _ => {
                let mut issuerStatement: *mut IssuerStatement =
                    GetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int)
                        as *mut IssuerStatement;
                if !issuerStatement.is_null() {
                    if !(*issuerStatement).userNotice.is_null() {
                        show_user_notice(hwnd, issuerStatement);
                    } else if !(*issuerStatement).cps.is_null() {
                        let mut bctx: *mut IBindCtx = ::core::ptr::null_mut::<IBindCtx>();
                        CreateBindCtx(0 as DWORD, core::ptr::addr_of_mut!(bctx));
                        HlinkSimpleNavigateToString(
                            (*issuerStatement).cps as LPCWSTR,
                            ::core::ptr::null::<WCHAR>(),
                            ::core::ptr::null::<WCHAR>(),
                            ::core::ptr::null_mut::<IUnknown>(),
                            bctx,
                            ::core::ptr::null_mut::<IBindStatusCallback>(),
                            HLNF_OPENINNEWWINDOW as ::core::ffi::c_int as DWORD,
                            0 as DWORD,
                        );
                        IBindCtx_Release(bctx);
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }
    return 0 as INT_PTR;
}
unsafe extern "system" fn general_callback_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut page: *mut PROPSHEETPAGEW,
) -> UINT {
    let mut issuerStatement: *mut IssuerStatement = ::core::ptr::null_mut::<IssuerStatement>();
    match msg {
        PSPCB_RELEASE => {
            issuerStatement =
                GetWindowLongPtrW(hwnd, DWLP_USER as ::core::ffi::c_int) as *mut IssuerStatement;
            if !issuerStatement.is_null() {
                free((*issuerStatement).cps as *mut ::core::ffi::c_void);
                free((*issuerStatement).userNotice as *mut ::core::ffi::c_void);
                free(issuerStatement as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    return 1 as UINT;
}

unsafe extern "C" fn init_general_page(
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    page: *mut PROPSHEETPAGEW,
) {
    memset(
        page as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PROPSHEETPAGEW>() as usize,
    );
    (*page).dwSize = ::core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
    (*page).dwFlags = PSP_USECALLBACK as DWORD;
    (*page).pfnCallback = Some(general_callback_proc);
    (*page).hInstance = hInstance;
    (*page).__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_GENERAL);
    (*page).pfnDlgProc = Some(general_dlg_proc);
    (*page).lParam = pCertViewInfo as LPARAM;
}

unsafe extern "C" fn field_format_version(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    static fmt: [u16; 4] = [0x0056u16, 0x0025, 0x0064, 0x0000];
    let buf: *mut WCHAR = malloc(12 * core::mem::size_of::<WCHAR>()) as *mut WCHAR;

    if !buf.is_null() {
        swprintf(buf, 12, fmt.as_ptr(), (*(*cert).pCertInfo).dwVersion);
    }
    buf
}

unsafe extern "C" fn format_hex_string(pb: *mut core::ffi::c_void, cb: DWORD) -> *mut WCHAR {
    let buf: *mut WCHAR =
        malloc((cb as usize * 3 as usize + 1 as usize) * core::mem::size_of::<WCHAR>())
            as *mut WCHAR;

    if !buf.is_null() {
        static mut FMT: [u16; 6] = [0x0025u16, 0x0030, 0x0032, 0x0078, 0x0020, 0x0000];
        let mut i: DWORD;
        let mut ptr: *mut WCHAR;

        i = 0;
        ptr = buf;
        while i < cb {
            swprintf(
                ptr,
                4,
                core::ptr::addr_of!(FMT) as *const WCHAR,
                *(pb as *mut BYTE).offset(i as isize) as core::ffi::c_int,
            );
            i = i.wrapping_add(1);
            ptr = ptr.offset(3 as isize);
        }
    }
    buf
}

unsafe extern "C" fn field_format_serial_number(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    return format_hex_string(
        (*(*cert).pCertInfo).SerialNumber.pbData as *mut ::core::ffi::c_void,
        (*(*cert).pCertInfo).SerialNumber.cbData,
    );
}

unsafe extern "C" fn field_format_issuer(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    return get_cert_name_string(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_NAME_ISSUER_FLAG)
        as *mut WCHAR;
}

unsafe extern "C" fn field_format_detailed_cert_name(name: PCERT_NAME_BLOB) -> *mut WCHAR {
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let len: DWORD = CertNameToStrW(
        X509_ASN_ENCODING as DWORD,
        name,
        (CERT_X500_NAME_STR | CERT_NAME_STR_CRLF_FLAG | CERT_NAME_STR_NO_QUOTING_FLAG) as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
    );

    if len != 0 {
        str = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !str.is_null() {
            CertNameToStrW(
                X509_ASN_ENCODING as DWORD,
                name,
                (CERT_X500_NAME_STR | CERT_NAME_STR_CRLF_FLAG | CERT_NAME_STR_NO_QUOTING_FLAG)
                    as DWORD,
                str as LPWSTR,
                len,
            );
        }
    }
    str
}

unsafe extern "C" fn field_format_detailed_issuer(
    cert: PCCERT_CONTEXT,
    param: *mut core::ffi::c_void,
) -> *mut WCHAR {
    let _ = param;
    return field_format_detailed_cert_name(core::ptr::addr_of_mut!((*(*cert).pCertInfo).Issuer));
}

unsafe extern "C" fn field_format_subject(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    return get_cert_name_string(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0) as *mut WCHAR;
}

unsafe extern "C" fn field_format_detailed_subject(
    cert: PCCERT_CONTEXT,
    param: *mut core::ffi::c_void,
) -> *mut WCHAR {
    return field_format_detailed_cert_name(core::ptr::addr_of_mut!((*(*cert).pCertInfo).Subject));
}

unsafe extern "C" fn format_long_date(fileTime: *const FILETIME) -> *mut WCHAR {
    let mut dateFmt: [WCHAR; 80] = [0; 80];
    let mut len: DWORD;
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    let mut sysTime: SYSTEMTIME = core::mem::zeroed();

    GetLocaleInfoW(
        LOCALE_SYSTEM_DEFAULT,
        LOCALE_SLONGDATE,
        dateFmt.as_mut_ptr(),
        dateFmt.len() as i32,
    );
    FileTimeToSystemTime(fileTime, &mut sysTime);
    len = (GetDateFormatW(
        LOCALE_SYSTEM_DEFAULT,
        0,
        &sysTime,
        dateFmt.as_ptr(),
        core::ptr::null_mut(),
        0,
    )) as DWORD;
    if len != 0 {
        buf = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !buf.is_null() {
            GetDateFormatW(
                LOCALE_SYSTEM_DEFAULT,
                0,
                &sysTime,
                dateFmt.as_ptr(),
                buf,
                len as i32,
            );
        }
    }
    buf
}

unsafe extern "C" fn field_format_from_date(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    return format_long_date(core::ptr::addr_of_mut!((*(*cert).pCertInfo).NotBefore));
}

unsafe extern "C" fn field_format_to_date(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    return format_long_date(&raw mut (*(*cert).pCertInfo).NotAfter);
}

unsafe extern "C" fn field_format_public_key(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    let mut oidInfo: PCCRYPT_OID_INFO = core::ptr::null_mut();
    let mut buf: *mut WCHAR = core::ptr::null_mut();

    oidInfo = CryptFindOIDInfo(
        CRYPT_OID_INFO_OID_KEY,
        (*(*cert).pCertInfo).SubjectPublicKeyInfo.Algorithm.pszObjId as *mut core::ffi::c_void,
        0,
    );
    if !oidInfo.is_null() {
        let mut fmt: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];

        if LoadStringW(
            hInstance,
            IDS_FIELD_PUBLIC_KEY_FORMAT,
            fmt.as_mut_ptr(),
            ARRAY_SIZE!(fmt) as core::ffi::c_int,
        ) != 0
        {
            let mut len: DWORD;

            len = lstrlenW(fmt.as_ptr()) as DWORD
                + lstrlenW((*oidInfo).pwszName) as DWORD
                + (*(*cert).pCertInfo).SubjectPublicKeyInfo.PublicKey.cbData * 8;
            buf = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
            if !buf.is_null() {
                let mut args: [DWORD_PTR; 2] = [0; 2];
                args[0] = (*oidInfo).pwszName as DWORD_PTR;
                args[1] = CertGetPublicKeyLength(
                    X509_ASN_ENCODING,
                    &mut (*(*cert).pCertInfo).SubjectPublicKeyInfo,
                ) as DWORD_PTR;
                FormatMessageW(
                    FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY,
                    fmt.as_ptr() as LPCVOID,
                    0,
                    0,
                    buf as LPWSTR,
                    len,
                    args.as_mut_ptr() as *mut va_list,
                );
            }
        }
    }
    buf
}

unsafe extern "C" fn field_format_detailed_public_key(
    cert: PCCERT_CONTEXT,
    param: *mut ::core::ffi::c_void,
) -> *mut WCHAR {
    return format_hex_string(
        (*(*cert).pCertInfo).SubjectPublicKeyInfo.PublicKey.pbData as *mut ::core::ffi::c_void,
        (*(*cert).pCertInfo).SubjectPublicKeyInfo.PublicKey.cbData,
    );
}

unsafe extern "C" fn add_field_value_data(
    data: *mut detail_data,
    create: create_detailed_value_func,
    param: *mut core::ffi::c_void,
) {
    (*data).fields = realloc(
        (*data).fields as *mut core::ffi::c_void,
        (((*data).cFields + 1) as usize).wrapping_mul(core::mem::size_of::<field_value_data>()),
    ) as *mut field_value_data;
    if !(*data).fields.is_null() {
        (*(*data).fields.offset((*data).cFields as isize)).create = create;
        (*(*data).fields.offset((*data).cFields as isize)).detailed_value = core::ptr::null_mut();
        (*(*data).fields.offset((*data).cFields as isize)).param = param;
        (*data).cFields += 1;
    }
}

unsafe extern "C" fn add_field_and_value_to_list(
    mut hwnd: HWND,
    mut data: *mut detail_data,
    mut field: LPWSTR,
    mut value: LPWSTR,
    mut create: create_detailed_value_func,
    mut param: *mut ::core::ffi::c_void,
) {
    let mut item: LVITEMW = tagLVITEMW {
        mask: 0,
        iItem: 0,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
    };
    let mut iItem: ::core::ffi::c_int =
        SendMessageW(hwnd, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
            as ::core::ffi::c_int;
    item.mask = (LVIF_TEXT | LVIF_PARAM) as UINT;
    item.iItem = iItem;
    item.iSubItem = 0 as ::core::ffi::c_int;
    item.pszText = field;
    item.lParam = data as LPARAM;
    SendMessageW(
        hwnd,
        LVM_INSERTITEMW as UINT,
        0 as WPARAM,
        &raw mut item as LPARAM,
    );
    if !value.is_null() {
        item.pszText = value;
        item.iSubItem = 1 as ::core::ffi::c_int;
        SendMessageW(
            hwnd,
            LVM_SETITEMTEXTW as UINT,
            iItem as WPARAM,
            &raw mut item as LPARAM,
        );
    }
    add_field_value_data(data, create, param);
}

unsafe extern "C" fn add_string_id_and_value_to_list(
    mut hwnd: HWND,
    mut data: *mut detail_data,
    mut id: ::core::ffi::c_int,
    mut value: LPWSTR,
    mut create: create_detailed_value_func,
    mut param: *mut ::core::ffi::c_void,
) {
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    LoadStringW(
        hInstance,
        id as UINT,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        ARRAY_SIZE!(buf) as ::core::ffi::c_int,
    );
    add_field_and_value_to_list(
        hwnd,
        data,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        value,
        create,
        param,
    );
}

unsafe extern "C" fn add_v1_field(hwnd: HWND, data: *mut detail_data, field: *const v1_field) {
    let mut val: *mut WCHAR =
        ((*field).format.unwrap_unchecked())((*(*data).pCertViewInfo).pCertContext);
    if !val.is_null() {
        add_string_id_and_value_to_list(
            hwnd,
            data,
            (*field).id,
            val as LPWSTR,
            (*field).create_detailed_value,
            core::ptr::null_mut(),
        );
        free(val as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn add_v1_fields(hwnd: HWND, data: *mut detail_data) {
    let mut i: u32;
    let mut cert: PCCERT_CONTEXT = (*(*data).pCertViewInfo).pCertContext;
    i = 0 as u32;
    while (i as usize) < (ARRAY_SIZE!(v1_fields) as usize).wrapping_sub(1) {
        add_v1_field(
            hwnd,
            data,
            (&raw const v1_fields as *const v1_field).offset(i as isize) as *const v1_field,
        );
        i = i.wrapping_add(1);
    }
    if (*(*cert).pCertInfo).SubjectPublicKeyInfo.PublicKey.cbData != 0 {
        add_v1_field(
            hwnd,
            data,
            (&raw const v1_fields as *const v1_field).offset(i as isize) as *const v1_field,
        );
    }
}

unsafe extern "C" fn crypt_format_extension(
    ext: *const CERT_EXTENSION,
    formatStrType: DWORD,
) -> *mut WCHAR {
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if CryptFormatObject(
        X509_ASN_ENCODING as DWORD,
        0 as DWORD,
        formatStrType,
        core::ptr::null_mut(),
        (*ext).pszObjId as LPCSTR,
        (*ext).Value.pbData,
        (*ext).Value.cbData,
        core::ptr::null_mut(),
        &raw mut size,
    ) != 0
    {
        str = malloc(size as size_t) as *mut WCHAR;
        CryptFormatObject(
            X509_ASN_ENCODING as DWORD,
            0 as DWORD,
            formatStrType,
            core::ptr::null_mut(),
            (*ext).pszObjId as LPCSTR,
            (*ext).Value.pbData,
            (*ext).Value.cbData,
            str as *mut core::ffi::c_void,
            &raw mut size,
        );
    }
    return str;
}

unsafe extern "C" fn field_format_extension_hex_with_ascii(
    ext: *const CERT_EXTENSION,
) -> *mut WCHAR {
    let mut str: *mut WCHAR = core::ptr::null_mut();

    if (*ext).Value.cbData != 0 {
        let lines: DWORD = ((*ext).Value.cbData + 7) / 8;

        str = malloc(((lines * 8 * 4 + lines * 3 + 1) as usize) * core::mem::size_of::<WCHAR>())
            as *mut WCHAR;
        if !str.is_null() {
            static fmt: [u16; 6] = [0x0025u16, 0x0030, 0x0032, 0x0078, 0x0020, 0x0000];
            let mut i: DWORD;
            let mut j: DWORD;
            let mut ptr: *mut WCHAR;

            i = 0;
            ptr = str;
            while i < (*ext).Value.cbData {
                j = i;
                while j < core::cmp::min(i + 8, (*ext).Value.cbData) {
                    swprintf(
                        ptr,
                        4,
                        fmt.as_ptr(),
                        *(*ext).Value.pbData.add(j as usize) as DWORD,
                    );
                    j += 1;
                    ptr = ptr.add(3 as usize);
                }
                if j == (*ext).Value.cbData && j % 8 != 0 {
                    static pad: [u16; 3] = [0x0020u16, 0x0020, 0x0020];

                    while j % 8 != 0 {
                        memcpy(
                            (ptr).cast(),
                            (pad.as_ptr()).cast(),
                            core::mem::size_of_val(&pad),
                        );
                        j += 1;
                        ptr = ptr.add(pad.len());
                    }
                }
                *ptr = ' ' as WCHAR;
                ptr = ptr.add(1);

                j = i;
                while j < core::cmp::min(i + 8, (*ext).Value.cbData) {
                    if iswprint((*ext).Value.pbData.add(j as usize).read() as _) != 0
                        && iswspace((*ext).Value.pbData.add(j as usize).read() as _) == 0
                    {
                        *ptr = (*ext).Value.pbData.add(j as usize).read() as WCHAR;
                    } else {
                        *ptr = '.' as WCHAR;
                    }
                    j += 1;
                    ptr = ptr.add(1);
                }
                *ptr = '\n' as WCHAR;
                ptr = ptr.add(1);

                i += 8;
            }
            *ptr = 0;
            ptr = ptr.add(1);
            let _ = ptr;
        }
    }
    str
}

unsafe extern "C" fn field_format_detailed_extension(
    cert: PCCERT_CONTEXT,
    param: *mut ::core::ffi::c_void,
) -> *mut WCHAR {
    let ext: PCERT_EXTENSION = param as PCERT_EXTENSION;
    let mut str: LPWSTR = crypt_format_extension(
        ext as *const CERT_EXTENSION,
        CRYPT_FORMAT_STR_MULTI_LINE | CRYPT_FORMAT_STR_NO_HEX,
    ) as LPWSTR;
    if str.is_null() {
        str = field_format_extension_hex_with_ascii(ext as *const CERT_EXTENSION) as LPWSTR;
    }
    return str as *mut WCHAR;
}

unsafe extern "C" fn add_cert_extension_detail(
    mut hwnd: HWND,
    mut data: *mut detail_data,
    mut ext: PCERT_EXTENSION,
) {
    let mut oidInfo: PCCRYPT_OID_INFO = CryptFindOIDInfo(
        CRYPT_OID_INFO_OID_KEY as DWORD,
        (*ext).pszObjId as *mut ::core::ffi::c_void,
        0 as DWORD,
    );
    let mut val: LPWSTR =
        crypt_format_extension(ext as *const CERT_EXTENSION, 0 as DWORD) as LPWSTR;
    if !oidInfo.is_null() {
        add_field_and_value_to_list(
            hwnd,
            data,
            (*oidInfo).pwszName as LPWSTR,
            val,
            Some(
                field_format_detailed_extension
                    as unsafe extern "C" fn(PCCERT_CONTEXT, *mut ::core::ffi::c_void) -> *mut WCHAR,
            ),
            ext as *mut ::core::ffi::c_void,
        );
    } else {
        let mut len: DWORD = strlen((*ext).pszObjId as *const ::core::ffi::c_char) as DWORD;
        let mut oidW: *mut WCHAR = malloc(
            (len.wrapping_add(1 as DWORD) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if !oidW.is_null() {
            let mut i: DWORD = 0;
            i = 0 as DWORD;
            while i <= len {
                *oidW.offset(i as isize) = *(*ext).pszObjId.offset(i as isize) as WCHAR;
                i = i.wrapping_add(1);
            }
            add_field_and_value_to_list(
                hwnd,
                data,
                oidW as LPWSTR,
                val,
                Some(
                    field_format_detailed_extension
                        as unsafe extern "C" fn(
                            PCCERT_CONTEXT,
                            *mut ::core::ffi::c_void,
                        ) -> *mut WCHAR,
                ),
                ext as *mut ::core::ffi::c_void,
            );
            free(oidW as *mut ::core::ffi::c_void);
        }
    }
    free(val as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn add_all_extensions(hwnd: HWND, data: *mut detail_data) {
    let mut i: DWORD = 0;
    let mut cert: PCCERT_CONTEXT = (*(*data).pCertViewInfo).pCertContext;
    while i < (*(*cert).pCertInfo).cExtension {
        add_cert_extension_detail(
            hwnd,
            data,
            (*(*cert).pCertInfo).rgExtension.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn add_critical_extensions(hwnd: HWND, data: *mut detail_data) {
    let mut i: DWORD = 0;
    let cert: PCCERT_CONTEXT = (*(*data).pCertViewInfo).pCertContext;

    while i < (*(*cert).pCertInfo).cExtension {
        if (*(*(*cert).pCertInfo).rgExtension.offset(i as isize)).fCritical != 0 {
            add_cert_extension_detail(
                hwnd,
                data,
                (*(*cert).pCertInfo).rgExtension.offset(i as isize) as PCERT_EXTENSION,
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn format_enhanced_key_usage_value(
    mut pb: *mut core::ffi::c_void,
    mut cb: DWORD,
) -> *mut WCHAR {
    let mut ext: CERT_EXTENSION = CERT_EXTENSION {
        pszObjId: core::ptr::null_mut::<CHAR>(),
        fCritical: 0,
        Value: _CRYPTOAPI_BLOB {
            cbData: 0,
            pbData: core::ptr::null_mut::<BYTE>(),
        },
    };
    ext.pszObjId = X509_ENHANCED_KEY_USAGE as LPSTR;
    ext.fCritical = FALSE as BOOL;
    ext.Value.pbData = pb as *mut BYTE;
    ext.Value.cbData = cb;
    return crypt_format_extension(core::ptr::addr_of_mut!(ext), 0 as DWORD);
}

unsafe extern "C" fn add_properties(mut hwnd: HWND, mut data: *mut detail_data) {
    let mut i: DWORD = 0;
    let mut cert: PCCERT_CONTEXT = (*(*data).pCertViewInfo).pCertContext;
    while (i as usize) < ARRAY_SIZE!(prop_id_map) as usize {
        let mut cb: DWORD = 0;
        if CertGetCertificateContextProperty(
            cert,
            prop_id_map[i as usize].prop,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(cb),
        ) != 0
        {
            let mut pb: *mut BYTE = core::ptr::null_mut::<BYTE>();
            let mut val: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
            /* FIXME: MS adds a separate value for the signature hash
             * algorithm.
             */
            pb = malloc(cb as usize) as *mut BYTE;
            if !pb.is_null() {
                if CertGetCertificateContextProperty(
                    cert,
                    prop_id_map[i as usize].prop,
                    pb as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!(cb),
                ) != 0
                {
                    if prop_id_map[i as usize].prop_is_string != 0 {
                        val = pb as LPWSTR as *mut WCHAR;
                        /* Don't double-free pb */
                        pb = core::ptr::null_mut::<BYTE>();
                    } else {
                        val = prop_id_map[i as usize].prop_to_value.unwrap_unchecked()(
                            pb as *mut core::ffi::c_void,
                            cb,
                        );
                    }
                }
                free(pb as *mut core::ffi::c_void);
            }
            add_string_id_and_value_to_list(
                hwnd,
                data,
                prop_id_map[i as usize].id,
                val as LPWSTR,
                None,
                core::ptr::null_mut(),
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn add_all_fields(hwnd: HWND, data: *mut detail_data) {
    add_v1_fields(hwnd, data);
    add_all_extensions(hwnd, data);
    add_properties(hwnd, data);
}

unsafe extern "C" fn create_show_list(hwnd: HWND, data: *mut detail_data) {
    let cb: HWND = GetDlgItem(hwnd, (IDC_DETAIL_SELECT as i32));
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut i: core::ffi::c_int;
    i = 0 as core::ffi::c_int;
    while (i as usize)
        < (core::mem::size_of::<[selection_list_item; 5]>() as usize)
            .wrapping_div(core::mem::size_of::<selection_list_item>() as usize)
    {
        let index: core::ffi::c_int;
        LoadStringW(
            hInstance,
            listItems[i as usize].id as UINT,
            buf.as_mut_ptr() as LPWSTR,
            ((core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                .wrapping_div(core::mem::size_of::<WCHAR>() as usize))
                as core::ffi::c_int,
        );
        index = SendMessageW(
            cb,
            CB_INSERTSTRING as UINT,
            (-(1 as core::ffi::c_int)) as WPARAM,
            buf.as_mut_ptr() as LPARAM,
        ) as core::ffi::c_int;
        SendMessageW(cb, CB_SETITEMDATA as UINT, index as WPARAM, data as LPARAM);
        i += 1;
    }
    SendMessageW(cb, CB_SETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM);
}

unsafe extern "C" fn create_listview_columns(hwnd: HWND) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_DETAIL_LIST as i32));
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut column: LVCOLUMNW = core::mem::zeroed();

    SendMessageW(
        lv,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        (LVS_EX_FULLROWSELECT) as LPARAM,
    );
    GetWindowRect(lv, &mut rc);
    LoadStringW(
        hInstance,
        IDS_FIELD,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as i32,
    );
    column.mask = LVCF_WIDTH | LVCF_TEXT;
    column.cx = (rc.right - rc.left) / 2 - 2;
    column.pszText = buf.as_mut_ptr();
    SendMessageW(lv, LVM_INSERTCOLUMNW, 0, &mut column as *mut _ as LPARAM);
    LoadStringW(
        hInstance,
        IDS_VALUE,
        buf.as_mut_ptr(),
        ARRAY_SIZE!(buf) as i32,
    );
    SendMessageW(lv, LVM_INSERTCOLUMNW, 1, &mut column as *mut _ as LPARAM);
}

unsafe extern "C" fn set_fields_selection(hwnd: HWND, data: *mut detail_data, sel: i32) {
    let list: HWND = GetDlgItem(hwnd, (IDC_DETAIL_LIST as i32));

    if sel >= 0 && (sel as usize) < ARRAY_SIZE!(listItems) as usize {
        SendMessageW(list, LVM_DELETEALLITEMS, 0, 0);
        ((listItems[sel as usize].add).unwrap_unchecked())(list, data);
    }
}

unsafe extern "C" fn create_cert_details_list(hwnd: HWND, data: *mut detail_data) {
    create_show_list(hwnd, data);
    create_listview_columns(hwnd);
    set_fields_selection(hwnd, data, 0);
}

unsafe extern "C" fn add_purpose(hwnd: HWND, oid: LPCSTR) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));
    let info: *mut CRYPT_OID_INFO =
        calloc(1, core::mem::size_of::<CRYPT_OID_INFO>() as size_t) as *mut CRYPT_OID_INFO;

    if !info.is_null() {
        let oidCopy: *mut core::ffi::c_char = strdup(oid as *const core::ffi::c_char);

        if !oidCopy.is_null() {
            let mut item: LVITEMA = core::mem::zeroed();

            (*info).cbSize = core::mem::size_of::<CRYPT_OID_INFO>() as DWORD;
            (*info).pszOID = oidCopy as LPCSTR;
            item.mask = LVIF_TEXT | LVIF_STATE | LVIF_PARAM;
            item.state =
                INDEXTOSTATEIMAGEMASK!(CheckBitmapIndexChecked as ::core::ffi::c_int) as UINT;
            item.stateMask = LVIS_STATEIMAGEMASK;
            item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as ::core::ffi::c_int;
            item.iSubItem = 0;
            item.lParam = info as LPARAM;
            item.pszText = oidCopy as LPSTR;
            SendMessageA(lv, LVM_INSERTITEMA, 0, &mut item as *mut LVITEMA as LPARAM);
        } else {
            free(info as *mut core::ffi::c_void);
        }
    }
}

unsafe extern "C" fn is_valid_oid(oid: LPCSTR) -> BOOL {
    let mut ret: BOOL;

    if *oid.offset(0) as i32 != '0' as i32
        && *oid.offset(0) as i32 != '1' as i32
        && *oid.offset(0) as i32 != '2' as i32
    {
        ret = (FALSE) as BOOL;
    } else if *oid.offset(1) as i32 != '.' as i32 {
        ret = (FALSE) as BOOL;
    } else if *oid.offset(2) == 0 {
        ret = (FALSE) as BOOL;
    } else {
        let mut ptr: *const core::ffi::c_char;
        let mut expectNum: BOOL = (TRUE) as BOOL;

        ptr = oid.offset(2) as *const core::ffi::c_char;
        ret = (TRUE) as BOOL;
        while ret != 0 && *ptr != 0 {
            if expectNum != 0 {
                if isdigit(*ptr as core::ffi::c_int) == 0 {
                    ret = (FALSE) as BOOL;
                } else if *ptr.offset(1) as i32 == '.' as i32 {
                    expectNum = (FALSE) as BOOL;
                }
            } else if *ptr as i32 != '.' as i32 {
                ret = (FALSE) as BOOL;
            } else if *ptr.offset(1) == 0 {
                ret = (FALSE) as BOOL;
            } else {
                expectNum = (TRUE) as BOOL;
            }
            ptr = ptr.offset(1);
        }
    }
    ret
}
unsafe extern "C" fn is_oid_in_list(hwnd: HWND, oid: LPCSTR) -> BOOL {
    return (find_oid_in_list(GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32)), oid)
        != -1 as LONG_PTR) as BOOL;
}
unsafe extern "system" fn add_purpose_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut buf: [::core::ffi::c_char; (MAX_PURPOSE + 1) as usize] =
        [0; (MAX_PURPOSE + 1) as usize];

    match msg {
        WM_INITDIALOG => {
            SendMessageW(
                GetDlgItem(hwnd, (IDC_NEW_PURPOSE as i32)),
                EM_SETLIMITTEXT,
                (MAX_PURPOSE) as WPARAM,
                0,
            );
            ShowScrollBar(
                GetDlgItem(hwnd, (IDC_NEW_PURPOSE as i32)),
                (SB_VERT as i32),
                (FALSE) as BOOL,
            );
            SetWindowLongPtrW(hwnd, DWLP_USER, lp);
        }
        WM_COMMAND => match (HIWORD!(wp)) as u32 {
            EN_CHANGE => {
                if LOWORD!(wp) == (IDC_NEW_PURPOSE as u16) {
                    let description: HWND = GetDlgItem(hwnd, (IDC_NEW_PURPOSE as i32));
                    let lines: ::core::ffi::c_int =
                        (SendMessageW(description, EM_GETLINECOUNT, 0, 0)) as i32;
                    ShowScrollBar(
                        description,
                        (SB_VERT as i32),
                        (lines > 1) as ::core::ffi::c_int,
                    );
                }
            }
            BN_CLICKED => match (LOWORD!(wp)) as u32 {
                IDOK => {
                    SendMessageA(
                        GetDlgItem(hwnd, (IDC_NEW_PURPOSE as i32)),
                        WM_GETTEXT,
                        (ARRAY_SIZE!(buf)) as WPARAM,
                        buf.as_mut_ptr() as LPARAM,
                    );
                    if buf[0] == 0 {
                        EndDialog(hwnd, (IDCANCEL) as INT_PTR);
                        ret = (TRUE) as INT_PTR;
                    } else if is_valid_oid(buf.as_ptr()) == 0 {
                        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let mut error: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];

                        LoadStringW(
                            hInstance,
                            IDS_CERTIFICATE_PURPOSE_ERROR,
                            error.as_mut_ptr(),
                            (ARRAY_SIZE!(error)) as i32,
                        );
                        LoadStringW(
                            hInstance,
                            IDS_CERTIFICATE_PROPERTIES,
                            title.as_mut_ptr(),
                            (ARRAY_SIZE!(title)) as i32,
                        );
                        MessageBoxW(hwnd, error.as_ptr(), title.as_ptr(), MB_ICONERROR | MB_OK);
                    } else if is_oid_in_list(
                        GetWindowLongPtrW(hwnd, DWLP_USER) as HWND,
                        buf.as_ptr(),
                    ) != 0
                    {
                        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let mut error: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];

                        LoadStringW(
                            hInstance,
                            IDS_CERTIFICATE_PURPOSE_EXISTS,
                            error.as_mut_ptr(),
                            (ARRAY_SIZE!(error)) as i32,
                        );
                        LoadStringW(
                            hInstance,
                            IDS_CERTIFICATE_PROPERTIES,
                            title.as_mut_ptr(),
                            (ARRAY_SIZE!(title)) as i32,
                        );
                        MessageBoxW(
                            hwnd,
                            error.as_ptr(),
                            title.as_ptr(),
                            MB_ICONEXCLAMATION | MB_OK,
                        );
                    } else {
                        let parent: HWND = GetWindowLongPtrW(hwnd, DWLP_USER) as HWND;

                        add_purpose(parent, buf.as_ptr());
                        EndDialog(hwnd, (wp) as INT_PTR);
                        ret = (TRUE) as INT_PTR;
                    }
                }
                IDCANCEL => {
                    EndDialog(hwnd, (wp) as INT_PTR);
                    ret = (TRUE) as INT_PTR;
                }
                _ => {}
            },
            _ => {}
        },
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn get_cert_property_as_string(cert: PCCERT_CONTEXT, prop: DWORD) -> *mut WCHAR {
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut cb: DWORD = 0;
    if CertGetCertificateContextProperty(cert, prop, core::ptr::null_mut(), &mut cb) != 0 {
        name = malloc(cb as usize) as *mut WCHAR;
        if !name.is_null() {
            if CertGetCertificateContextProperty(
                cert,
                prop,
                name as *mut core::ffi::c_void,
                &mut cb,
            ) == 0
            {
                free(name as *mut core::ffi::c_void);
                name = core::ptr::null_mut();
            }
        }
    }
    name
}

unsafe extern "C" fn redraw_states(list: HWND, enabled: BOOL) {
    let items: i32 = SendMessageW(list, LVM_GETITEMCOUNT, 0, 0) as i32;
    let mut i: i32 = 0;

    while i < items {
        let mut change: BOOL = (FALSE) as BOOL;
        let mut state: i32;

        state = SendMessageW(
            list,
            LVM_GETITEMSTATE,
            i as WPARAM,
            (LVIS_STATEIMAGEMASK) as LPARAM,
        ) as i32;
        /* This reverses the INDEXTOSTATEIMAGEMASK shift.  There doesn't appear
         * to be a handy macro for it.
         */
        state >>= 12;
        if enabled != 0 {
            if state == CheckBitmapIndexDisabledChecked as i32 {
                state = CheckBitmapIndexChecked as i32;
                change = (TRUE) as BOOL;
            }
            if state == CheckBitmapIndexDisabledUnchecked as i32 {
                state = CheckBitmapIndexUnchecked as i32;
                change = (TRUE) as BOOL;
            }
        } else {
            if state == CheckBitmapIndexChecked as i32 {
                state = CheckBitmapIndexDisabledChecked as i32;
                change = (TRUE) as BOOL;
            }
            if state == CheckBitmapIndexUnchecked as i32 {
                state = CheckBitmapIndexDisabledUnchecked as i32;
                change = (TRUE) as BOOL;
            }
        }
        if change != 0 {
            let mut item: LVITEMW = core::mem::zeroed();

            item.state = INDEXTOSTATEIMAGEMASK!(state as u32);
            item.stateMask = LVIS_STATEIMAGEMASK;
            SendMessageW(list, LVM_SETITEMSTATE, i as WPARAM, &raw mut item as LPARAM);
        }
        i += 1;
    }
}

unsafe extern "C" fn select_purposes(hwnd: HWND, selection: PurposeSelection) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));

    match selection as ::core::ffi::c_uint {
        0 | 1 => {
            EnableWindow(lv, (FALSE) as BOOL);
            redraw_states(lv, (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hwnd, (IDC_ADD_PURPOSE as i32)), (FALSE) as BOOL);
        }
        2 => {
            EnableWindow(lv, (TRUE) as BOOL);
            redraw_states(lv, (TRUE) as BOOL);
            EnableWindow(GetDlgItem(hwnd, (IDC_ADD_PURPOSE as i32)), (TRUE) as BOOL);
        }
        _ => {}
    }
}

unsafe extern "C" fn show_cert_usages(mut hwnd: HWND, mut data: *mut edit_cert_data) {
    let mut cert: PCCERT_CONTEXT = (*data).cert;
    let mut lv: HWND = GetDlgItem(hwnd, IDC_CERTIFICATE_USAGES as ::core::ffi::c_int);
    let mut usage: PCERT_ENHKEY_USAGE = ::core::ptr::null_mut::<_CTL_USAGE>();
    let mut size: DWORD = 0;
    let mut rc: RECT = core::mem::zeroed();
    let mut column: LVCOLUMNW = core::mem::zeroed();
    let mut purposeSelection: PurposeSelection = (PurposeEnableAll) as PurposeSelection;

    GetWindowRect(lv, &raw mut rc);
    column.mask = LVCF_WIDTH as UINT;
    column.cx = (rc.right - rc.left) as ::core::ffi::c_int;
    SendMessageW(
        lv,
        LVM_INSERTCOLUMNW as UINT,
        0 as WPARAM,
        &raw mut column as LPARAM,
    );
    SendMessageW(
        lv,
        LVM_SETIMAGELIST as UINT,
        LVSIL_STATE as WPARAM,
        (*data).imageList as LPARAM,
    );

    /* Get enhanced key usage.  Have to check for a property and an extension
     * separately, because CertGetEnhancedKeyUsage will succeed and return an
     * empty usage if neither is set.  Unfortunately an empty usage implies
     * no usage is allowed, so we have to distinguish between the two cases.
     */
    if CertGetEnhancedKeyUsage(
        cert,
        CERT_FIND_PROP_ONLY_ENHKEY_USAGE_FLAG as DWORD,
        ::core::ptr::null_mut::<_CTL_USAGE>(),
        &raw mut size,
    ) != 0
    {
        usage = malloc(size as size_t) as PCERT_ENHKEY_USAGE;
        if CertGetEnhancedKeyUsage(
            cert,
            CERT_FIND_PROP_ONLY_ENHKEY_USAGE_FLAG as DWORD,
            usage,
            &raw mut size,
        ) == 0
        {
            free(usage as *mut ::core::ffi::c_void);
            usage = ::core::ptr::null_mut::<_CTL_USAGE>();
        } else if (*usage).cUsageIdentifier != 0 {
            purposeSelection = (PurposeEnableSelected) as PurposeSelection;
        } else {
            purposeSelection = (PurposeDisableAll) as PurposeSelection;
        }
    } else if CertGetEnhancedKeyUsage(
        cert,
        CERT_FIND_EXT_ONLY_ENHKEY_USAGE_FLAG as DWORD,
        ::core::ptr::null_mut::<_CTL_USAGE>(),
        &raw mut size,
    ) != 0
    {
        usage = malloc(size as size_t) as PCERT_ENHKEY_USAGE;
        if CertGetEnhancedKeyUsage(
            cert,
            CERT_FIND_EXT_ONLY_ENHKEY_USAGE_FLAG as DWORD,
            usage,
            &raw mut size,
        ) == 0
        {
            free(usage as *mut ::core::ffi::c_void);
            usage = ::core::ptr::null_mut::<_CTL_USAGE>();
        } else if (*usage).cUsageIdentifier != 0 {
            purposeSelection = (PurposeEnableAll) as PurposeSelection;
        } else {
            purposeSelection = (PurposeDisableAll) as PurposeSelection;
        }
    } else {
        purposeSelection = (PurposeEnableAll) as PurposeSelection;
        usage = ::core::ptr::null_mut::<_CTL_USAGE>();
    }
    if !usage.is_null() {
        let mut i: DWORD = 0;
        i = 0 as DWORD;
        while i < (*usage).cUsageIdentifier {
            let mut info: PCCRYPT_OID_INFO = CryptFindOIDInfo(
                CRYPT_OID_INFO_OID_KEY as DWORD,
                *(*usage).rgpszUsageIdentifier.offset(i as isize) as *mut ::core::ffi::c_void,
                CRYPT_ENHKEY_USAGE_OID_GROUP_ID as DWORD,
            );

            if !info.is_null() {
                add_known_usage(
                    lv,
                    info,
                    (CheckBitmapIndexDisabledChecked) as CheckBitmapIndex,
                );
            } else {
                add_purpose(
                    hwnd,
                    *(*usage).rgpszUsageIdentifier.offset(i as isize) as LPCSTR,
                );
            }
            i = i.wrapping_add(1);
        }
        free(usage as *mut ::core::ffi::c_void);
    } else {
        add_known_usages_to_list(lv, (CheckBitmapIndexDisabledChecked) as CheckBitmapIndex);
    }
    select_purposes(hwnd, purposeSelection);
    SendMessageW(
        GetDlgItem(
            hwnd,
            (IDC_ENABLE_ALL_PURPOSES as ::core::ffi::c_uint)
                .wrapping_add(purposeSelection as ::core::ffi::c_uint)
                as ::core::ffi::c_int,
        ),
        BM_CLICK as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
}

unsafe extern "C" fn set_general_cert_properties(hwnd: HWND, data: *mut edit_cert_data) {
    let cert: PCCERT_CONTEXT = (*data).cert;
    let mut str: *mut WCHAR = core::ptr::null_mut();

    str = get_cert_property_as_string(cert, CERT_FRIENDLY_NAME_PROP_ID);
    if !str.is_null() {
        SendMessageW(
            GetDlgItem(hwnd, (IDC_FRIENDLY_NAME as i32)),
            WM_SETTEXT,
            0,
            str as LPARAM,
        );
        free(str as *mut core::ffi::c_void);
    }
    str = get_cert_property_as_string(cert, CERT_DESCRIPTION_PROP_ID);
    if !str.is_null() {
        SendMessageW(
            GetDlgItem(hwnd, (IDC_DESCRIPTION as i32)),
            WM_SETTEXT,
            0,
            str as LPARAM,
        );
        free(str as *mut core::ffi::c_void);
    }
    show_cert_usages(hwnd, data);
}

unsafe extern "C" fn set_cert_string_property(cert: PCCERT_CONTEXT, prop: DWORD, str: LPWSTR) {
    if !str.is_null() && *str != 0 {
        let mut blob: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
            cbData: 0,
            pbData: core::ptr::null_mut(),
        };
        blob.pbData = str as *mut BYTE;
        blob.cbData = ((lstrlenW(str as LPCWSTR) + 1 as core::ffi::c_int) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD;
        CertSetCertificateContextProperty(
            cert,
            prop,
            0 as DWORD,
            &mut blob as *mut CRYPT_DATA_BLOB as *const core::ffi::c_void,
        );
    } else {
        CertSetCertificateContextProperty(cert, prop, 0 as DWORD, core::ptr::null());
    }
}

unsafe extern "system" fn refresh_propsheet_pages(hwnd: HWND, lParam: LPARAM) -> BOOL {
    if (GetClassLongW(hwnd, GCW_ATOM) == (WC_DIALOG as u32)) {
        SendMessageW(hwnd, WM_REFRESH_VIEW, 0, 0);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn apply_general_changes(hwnd: HWND) {
    let mut buf: [WCHAR; (MAX_DESCRIPTION + 1) as usize] = [0; (MAX_DESCRIPTION + 1) as usize];
    let data: *mut edit_cert_data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut edit_cert_data;

    SendMessageW(
        GetDlgItem(hwnd, (IDC_FRIENDLY_NAME as i32)),
        WM_GETTEXT,
        (ARRAY_SIZE!(buf)) as WPARAM,
        &raw mut buf as *mut WCHAR as LPARAM,
    );
    set_cert_string_property(
        (*data).cert,
        CERT_FRIENDLY_NAME_PROP_ID,
        &raw mut buf as LPWSTR,
    );
    SendMessageW(
        GetDlgItem(hwnd, (IDC_DESCRIPTION as i32)),
        WM_GETTEXT,
        (ARRAY_SIZE!(buf)) as WPARAM,
        &raw mut buf as *mut WCHAR as LPARAM,
    );
    set_cert_string_property(
        (*data).cert,
        CERT_DESCRIPTION_PROP_ID,
        &raw mut buf as LPWSTR,
    );
    if IsDlgButtonChecked(hwnd, (IDC_ENABLE_ALL_PURPOSES as i32)) != 0 {
        /* Setting a NULL usage removes the enhanced key usage property. */
        CertSetEnhancedKeyUsage((*data).cert, core::ptr::null_mut());
    } else if IsDlgButtonChecked(hwnd, (IDC_DISABLE_ALL_PURPOSES as i32)) != 0 {
        let mut usage: CERT_ENHKEY_USAGE = CERT_ENHKEY_USAGE {
            cUsageIdentifier: 0,
            rgpszUsageIdentifier: core::ptr::null_mut(),
        };

        CertSetEnhancedKeyUsage((*data).cert, &raw mut usage);
    } else if IsDlgButtonChecked(hwnd, (IDC_ENABLE_SELECTED_PURPOSES as i32)) != 0 {
        let lv: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));
        let mut usage: CERT_ENHKEY_USAGE = CERT_ENHKEY_USAGE {
            cUsageIdentifier: 0,
            rgpszUsageIdentifier: core::ptr::null_mut(),
        };
        let purposes: core::ffi::c_int =
            SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as core::ffi::c_int;
        let mut i: core::ffi::c_int;
        let mut item: LVITEMW = core::mem::zeroed();

        item.mask = LVIF_STATE | LVIF_PARAM;
        item.iSubItem = 0;
        item.stateMask = LVIS_STATEIMAGEMASK;
        i = 0;
        while i < purposes {
            item.iItem = i;
            if SendMessageW(lv, LVM_GETITEMW, 0, &raw mut item as LPARAM) != 0 {
                let state: core::ffi::c_int = (item.state >> 12) as core::ffi::c_int;

                if state == CheckBitmapIndexChecked as core::ffi::c_int {
                    let info: *mut CRYPT_OID_INFO = item.lParam as *mut CRYPT_OID_INFO;

                    usage.rgpszUsageIdentifier = realloc(
                        usage.rgpszUsageIdentifier as *mut core::ffi::c_void,
                        (usage.cUsageIdentifier + 1) as usize
                            * core::mem::size_of::<*mut core::ffi::c_char>(),
                    ) as *mut LPSTR;
                    if !usage.rgpszUsageIdentifier.is_null() {
                        let idx = usage.cUsageIdentifier as isize;
                        usage.cUsageIdentifier += 1;
                        *usage.rgpszUsageIdentifier.offset(idx) = (*info).pszOID as LPSTR;
                    }
                }
            }
            i += 1;
        }
        CertSetEnhancedKeyUsage((*data).cert, &raw mut usage);
        free(usage.rgpszUsageIdentifier as *mut core::ffi::c_void);
    }
    EnumChildWindows(GetParent(GetParent(hwnd)), Some(refresh_propsheet_pages), 0);
    if !(*data).pfPropertiesChanged.is_null() {
        *(*data).pfPropertiesChanged = (TRUE as i32);
    }
}

unsafe extern "system" fn cert_properties_general_dlg_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wp: WPARAM,
    mut lp: LPARAM,
) -> INT_PTR {
    let mut page: *mut PROPSHEETPAGEW = core::ptr::null_mut::<PROPSHEETPAGEW>();
    match msg {
        WM_INITDIALOG => {
            let mut description: HWND = GetDlgItem(hwnd, (IDC_DESCRIPTION as i32));
            let mut detailData: *mut detail_data = core::ptr::null_mut::<detail_data>();
            let mut editData: *mut edit_cert_data = core::ptr::null_mut::<edit_cert_data>();
            page = lp as *mut PROPSHEETPAGEW;
            detailData = (*page).lParam as *mut detail_data;
            SendMessageW(
                GetDlgItem(hwnd, (IDC_FRIENDLY_NAME as i32)),
                EM_SETLIMITTEXT as UINT,
                MAX_FRIENDLY_NAME as WPARAM,
                0 as LPARAM,
            );
            SendMessageW(
                description,
                EM_SETLIMITTEXT as UINT,
                MAX_DESCRIPTION as WPARAM,
                0 as LPARAM,
            );
            ShowScrollBar(description, (SB_VERT as i32), (FALSE) as BOOL);
            editData =
                malloc(core::mem::size_of::<edit_cert_data>() as usize) as *mut edit_cert_data;
            if !editData.is_null() {
                (*editData).imageList =
                    ImageList_Create(16, 16, (ILC_COLOR4 | ILC_MASK) as UINT, 4, 0);
                if !(*editData).imageList.is_null() {
                    let mut bmp: HBITMAP = core::ptr::null_mut();
                    let mut backColor: COLORREF = RGB!(255, 0, 255,);

                    bmp = LoadBitmapW(hInstance, MAKEINTRESOURCEW!(IDB_CHECKS));
                    ImageList_AddMasked((*editData).imageList, bmp, backColor);
                    DeleteObject((bmp).cast());
                    ImageList_SetBkColor((*editData).imageList, CLR_NONE);
                }
                (*editData).cert = (*(*detailData).pCertViewInfo).pCertContext;
                (*editData).pfPropertiesChanged = (*detailData).pfPropertiesChanged;
                SetWindowLongPtrW(hwnd, DWLP_USER, editData as LPARAM);
                set_general_cert_properties(hwnd, editData);
            }
        }
        WM_NOTIFY => {
            let mut hdr: *mut NMHDR = lp as *mut NMHDR;
            let mut nm: *mut NMITEMACTIVATE = core::ptr::null_mut::<NMITEMACTIVATE>();

            match ((*hdr).code) as i32 {
                x if x == NM_CLICK as i32 => {
                    nm = lp as *mut NMITEMACTIVATE;
                    toggle_usage(hwnd, (*nm).iItem);
                    SendMessageW(
                        GetParent(hwnd),
                        PSM_CHANGED as UINT,
                        hwnd as WPARAM,
                        0 as LPARAM,
                    );
                }
                PSN_APPLY => {
                    apply_general_changes(hwnd);
                }
                _ => {}
            }
        }
        WM_COMMAND => {
            match (HIWORD!(wp)) as u32 {
                EN_CHANGE => {
                    SendMessageW(
                        GetParent(hwnd),
                        PSM_CHANGED as UINT,
                        hwnd as WPARAM,
                        0 as LPARAM,
                    );
                    if LOWORD!(wp) == (IDC_DESCRIPTION as u16) {
                        // Show/hide scroll bar on description depending on how much
                        // text it has.
                        let mut description: HWND = GetDlgItem(hwnd, (IDC_DESCRIPTION as i32));
                        let mut lines: ::core::ffi::c_int =
                            (SendMessageW(description, EM_GETLINECOUNT, 0, 0)) as i32;

                        ShowScrollBar(
                            description,
                            (SB_VERT as i32),
                            (lines > 1) as ::core::ffi::c_int,
                        );
                    }
                }
                BN_CLICKED => match (LOWORD!(wp)) as u32 {
                    IDC_ADD_PURPOSE => {
                        if DialogBoxParamW(
                            hInstance,
                            MAKEINTRESOURCEW!(IDD_ADD_CERT_PURPOSE),
                            hwnd,
                            Some(add_purpose_dlg_proc),
                            hwnd as LPARAM,
                        ) == IDOK as INT_PTR
                        {
                            SendMessageW(
                                GetParent(hwnd),
                                PSM_CHANGED as UINT,
                                hwnd as WPARAM,
                                0 as LPARAM,
                            );
                        }
                    }
                    IDC_ENABLE_ALL_PURPOSES
                    | IDC_DISABLE_ALL_PURPOSES
                    | IDC_ENABLE_SELECTED_PURPOSES => {
                        SendMessageW(
                            GetParent(hwnd),
                            PSM_CHANGED as UINT,
                            hwnd as WPARAM,
                            0 as LPARAM,
                        );
                        select_purposes(
                            hwnd,
                            (LOWORD!(wp) as ::core::ffi::c_int - (IDC_ENABLE_ALL_PURPOSES as i32))
                                as PurposeSelection,
                        );
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        _ => {}
    }
    return 0 as INT_PTR;
}
unsafe extern "system" fn cert_properties_general_callback(
    mut hwnd: HWND,
    mut msg: UINT,
    mut page: *mut PROPSHEETPAGEW,
) -> UINT {
    let mut lv: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut cItem: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut data: *mut edit_cert_data = ::core::ptr::null_mut::<edit_cert_data>();
    match msg {
        PSPCB_RELEASE => {
            lv = GetDlgItem(hwnd, (IDC_CERTIFICATE_USAGES as i32));
            cItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < cItem {
                let mut item: LVITEMW = tagLVITEMW {
                    mask: 0,
                    iItem: 0,
                    iSubItem: 0,
                    state: 0,
                    stateMask: 0,
                    pszText: ::core::ptr::null_mut::<WCHAR>(),
                    cchTextMax: 0,
                    iImage: 0,
                    lParam: 0,
                    iIndent: 0,
                    iGroupId: 0,
                    cColumns: 0,
                    puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                };
                item.mask = LVIF_PARAM as UINT;
                item.iItem = i;
                item.iSubItem = 0 as ::core::ffi::c_int;
                if SendMessageW(
                    lv,
                    LVM_GETITEMW as UINT,
                    0 as WPARAM,
                    &raw mut item as LPARAM,
                ) != 0
                    && item.lParam != 0
                {
                    let mut info: PCRYPT_OID_INFO = item.lParam as PCRYPT_OID_INFO;
                    if (*info).cbSize as usize == ::core::mem::size_of::<CRYPT_OID_INFO>() as usize
                        && (*info).dwGroupId == 0
                    {
                        free(
                            (*info).pszOID as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        );
                        free(info as *mut ::core::ffi::c_void);
                    }
                }
                i += 1;
            }
            data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut edit_cert_data;
            if !data.is_null() {
                // C: ImageList_Destroy under `#ifndef __REACTOS__` -- compiled out here.
                free(data as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    return 1 as UINT;
}

unsafe extern "C" fn show_edit_cert_properties_dialog(parent: HWND, data: *mut detail_data) {
    let mut hdr: PROPSHEETHEADERW = core::mem::zeroed();
    let mut page: PROPSHEETPAGEW = core::mem::zeroed();

    memset(
        &raw mut page as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<PROPSHEETPAGEW>() as size_t,
    );
    page.dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
    page.dwFlags = PSP_USECALLBACK as DWORD;
    page.pfnCallback = Some(cert_properties_general_callback);
    page.hInstance = hInstance;
    page.__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_CERT_PROPERTIES_GENERAL);
    page.pfnDlgProc = Some(cert_properties_general_dlg_proc);
    page.lParam = data as LPARAM;

    memset(
        &raw mut hdr as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<PROPSHEETHEADERW>() as size_t,
    );
    hdr.dwSize = core::mem::size_of::<PROPSHEETHEADERW>() as DWORD;
    hdr.hwndParent = parent;
    hdr.dwFlags = PSH_PROPSHEETPAGE as DWORD;
    hdr.hInstance = hInstance;
    hdr.pszCaption = MAKEINTRESOURCEW!(IDS_CERTIFICATE_PROPERTIES);
    hdr.__bindgen_anon_3.ppsp = &raw mut page as LPCPROPSHEETPAGEW;
    hdr.nPages = 1 as UINT;
    PropertySheetW(&raw mut hdr as LPCPROPSHEETHEADERW);
}

unsafe extern "C" fn free_detail_fields(data: *mut detail_data) {
    let mut i: i32 = 0;
    while i < (*data).cFields {
        free((*(*data).fields.offset(i as isize)).detailed_value as *mut core::ffi::c_void);
        i += 1;
    }
    free((*data).fields as *mut core::ffi::c_void);
    (*data).fields = core::ptr::null_mut();
    (*data).cFields = 0;
}

unsafe extern "C" fn refresh_details_view(hwnd: HWND) {
    let cb: HWND = GetDlgItem(hwnd, (IDC_DETAIL_SELECT as i32));
    let mut curSel: ::core::ffi::c_int = 0;
    let mut data: *mut detail_data = ::core::ptr::null_mut::<detail_data>();

    curSel = SendMessageW(cb, CB_GETCURSEL, 0, 0) as ::core::ffi::c_int;
    /* Actually, any index will do, since they all store the same data value */
    data = SendMessageW(cb, CB_GETITEMDATA, curSel as WPARAM, 0) as *mut detail_data;
    free_detail_fields(data);
    set_fields_selection(hwnd, data, curSel);
}

unsafe extern "system" fn detail_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut page: *mut PROPSHEETPAGEW = ::core::ptr::null_mut::<PROPSHEETPAGEW>();
    let mut data: *mut detail_data = ::core::ptr::null_mut::<detail_data>();
    WINE_TRACE!("(%p, %08x, %08Ix, %08Ix)\n", hwnd, msg, wp, lp);
    match msg {
        WM_INITDIALOG => {
            page = lp as *mut PROPSHEETPAGEW;
            data = (*page).lParam as *mut detail_data;
            create_cert_details_list(hwnd, data);
            if !(((*(*data).pCertViewInfo).dwFlags & CRYPTUI_ENABLE_EDITPROPERTIES) != 0) {
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_EDITPROPERTIES as i32)),
                    (FALSE) as BOOL,
                );
            }
            if ((*(*data).pCertViewInfo).dwFlags & CRYPTUI_DISABLE_EXPORT) != 0 {
                EnableWindow(GetDlgItem(hwnd, (IDC_EXPORT as i32)), (FALSE) as BOOL);
            }
        }
        WM_NOTIFY => {
            let mut nm: *mut NMITEMACTIVATE = ::core::ptr::null_mut::<NMITEMACTIVATE>();
            let mut list: HWND = GetDlgItem(hwnd, (IDC_DETAIL_LIST as i32));
            nm = lp as *mut NMITEMACTIVATE;
            if (*nm).hdr.hwndFrom == list
                && ((*nm).uNewState & LVN_ITEMACTIVATE as UINT) != 0
                && (*nm).hdr.code == (LVN_ITEMCHANGED) as u32
            {
                data = (*nm).lParam as *mut detail_data;
                if (*nm).iItem >= 0 && !data.is_null() && (*nm).iItem < (*data).cFields {
                    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];
                    let mut val: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
                    let mut valueCtl: HWND = GetDlgItem(hwnd, (IDC_DETAIL_VALUE as i32));
                    if (*(*data).fields.offset((*nm).iItem as isize))
                        .create
                        .is_some()
                    {
                        val = (*(*data).fields.offset((*nm).iItem as isize))
                            .create
                            .unwrap_unchecked()(
                            (*(*data).pCertViewInfo).pCertContext,
                            (*(*data).fields.offset((*nm).iItem as isize)).param,
                        );
                    } else {
                        let mut item: LVITEMW = ::core::mem::zeroed();
                        let mut res: ::core::ffi::c_int = 0;
                        item.cchTextMax = ARRAY_SIZE!(buf) as ::core::ffi::c_int;
                        item.mask = LVIF_TEXT;
                        item.pszText = &raw mut buf as *mut WCHAR;
                        item.iItem = (*nm).iItem;
                        item.iSubItem = 1;
                        res = SendMessageW(list, LVM_GETITEMW, 0, &raw mut item as LPARAM)
                            as ::core::ffi::c_int;
                        if res != 0 {
                            val = &raw mut buf as *mut WCHAR;
                        }
                    }
                    /* Select all the text in the control, the next update will
                     * replace it
                     */
                    SendMessageW(valueCtl, EM_SETSEL, 0, -1);
                    add_unformatted_text_to_control(
                        valueCtl,
                        val as LPCWSTR,
                        (if !val.is_null() {
                            lstrlenW(val as LPCWSTR)
                        } else {
                            0
                        }) as LONG,
                    );
                    if val != &raw mut buf as *mut WCHAR {
                        free(val as *mut ::core::ffi::c_void);
                    }
                }
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_EXPORT as _ => {
                let mut cb: HWND = GetDlgItem(hwnd, (IDC_DETAIL_SELECT as i32));
                let mut info: CRYPTUI_WIZ_EXPORT_INFO = ::core::mem::zeroed();
                data = SendMessageW(cb, CB_GETITEMDATA, 0, 0) as *mut detail_data;
                info.dwSize = ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as DWORD;
                info.pwszExportFileName = ::core::ptr::null::<WCHAR>();
                info.dwSubjectChoice = CRYPTUI_WIZ_EXPORT_CERT_CONTEXT;
                info.__bindgen_anon_1.pCertContext = (*(*data).pCertViewInfo).pCertContext;
                info.cStores = 0;
                CryptUIWizExport(0, hwnd, (NULL).cast_const().cast(), &raw mut info, NULL);
            }
            __c if __c == IDC_EDITPROPERTIES as _ => {
                let mut cb_0: HWND = GetDlgItem(hwnd, (IDC_DETAIL_SELECT as i32));
                let mut curSel: ::core::ffi::c_int = 0;
                curSel = SendMessageW(cb_0, CB_GETCURSEL, 0, 0) as ::core::ffi::c_int;
                /* Actually, any index will do, since they all store the same
                 * data value
                 */
                data = SendMessageW(cb_0, CB_GETITEMDATA, curSel as WPARAM, 0) as *mut detail_data;
                show_edit_cert_properties_dialog(GetParent(hwnd), data);
            }
            v if v == ((CBN_SELCHANGE << 16) | IDC_DETAIL_SELECT) as WPARAM => {
                refresh_details_view(hwnd);
            }
            _ => {}
        },
        WM_REFRESH_VIEW => {
            refresh_details_view(hwnd);
        }
        _ => {}
    }
    return 0 as INT_PTR;
}
unsafe extern "system" fn detail_callback(
    hwnd: HWND,
    msg: UINT,
    page: *mut PROPSHEETPAGEW,
) -> UINT {
    let mut data: *mut detail_data;

    match msg {
        PSPCB_RELEASE => {
            data = (*page).lParam as *mut detail_data;
            free_detail_fields(data);
            free((data).cast());
        }
        _ => {}
    }
    return 0;
}

unsafe extern "C" fn init_detail_page(
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    pfPropertiesChanged: *mut BOOL,
    page: *mut PROPSHEETPAGEW,
) -> BOOL {
    let mut ret: BOOL;
    let data: *mut detail_data = malloc(core::mem::size_of::<detail_data>()) as *mut detail_data;

    if !data.is_null() {
        (*data).pCertViewInfo = pCertViewInfo;
        (*data).pfPropertiesChanged = pfPropertiesChanged;
        (*data).cFields = 0;
        (*data).fields = core::ptr::null_mut();
        memset(
            page as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<PROPSHEETPAGEW>(),
        );
        (*page).dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
        (*page).dwFlags = PSP_USECALLBACK;
        (*page).pfnCallback = Some(detail_callback);
        (*page).hInstance = hInstance;
        (*page).__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_DETAIL);
        (*page).pfnDlgProc = Some(detail_dlg_proc);
        (*page).lParam = data as LPARAM;
        ret = (TRUE) as BOOL;
    } else {
        ret = (FALSE) as BOOL;
    }
    return ret;
}

unsafe extern "C" fn index_to_lparam(data: *mut hierarchy_data, index: DWORD) -> LPARAM {
    let provSigner: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
        (*(*data).pCertViewInfo).__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
        (*(*data).pCertViewInfo).idxSigner,
        (*(*data).pCertViewInfo).fCounterSigner,
        (*(*data).pCertViewInfo).idxCounterSigner,
    );
    if index == (*provSigner).csCertChain - 1 {
        return data as LPARAM;
    }
    return (index << 1 | 1) as LPARAM;
}

unsafe extern "C" fn lparam_to_index(data: *mut hierarchy_data, lp: LPARAM) -> DWORD {
    let provSigner: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
        (*(*data).pCertViewInfo).__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
        (*(*data).pCertViewInfo).idxSigner,
        (*(*data).pCertViewInfo).fCounterSigner,
        (*(*data).pCertViewInfo).idxCounterSigner,
    );

    if lp & 1 == 0 {
        return (*provSigner).csCertChain.wrapping_sub(1);
    }
    return (lp >> 1) as DWORD;
}

unsafe extern "C" fn get_hierarchy_data_from_tree_item(
    tree: HWND,
    mut hItem: HTREEITEM,
) -> *mut hierarchy_data {
    let mut data: *mut hierarchy_data = core::ptr::null_mut();
    let mut root_local: HTREEITEM = core::ptr::null_mut();

    loop {
        let parent: HTREEITEM = SendMessageW(
            tree,
            TVM_GETNEXTITEM,
            (TVGN_PARENT) as WPARAM,
            hItem as LPARAM,
        ) as HTREEITEM;

        if parent.is_null() {
            root_local = hItem;
        }
        hItem = parent;
        if hItem.is_null() {
            break;
        }
    }
    if !root_local.is_null() {
        let mut item: TVITEMW = core::mem::zeroed();

        item.mask = TVIF_PARAM;
        item.hItem = root_local;
        SendMessageW(tree, TVM_GETITEMW, 0, &raw mut item as LPARAM);
        data = item.lParam as *mut hierarchy_data;
    }
    return data;
}

unsafe extern "C" fn get_cert_display_name(cert: PCCERT_CONTEXT) -> *mut WCHAR {
    let mut name: *mut WCHAR =
        get_cert_property_as_string(cert, CERT_FRIENDLY_NAME_PROP_ID as DWORD);
    if name.is_null() {
        name = get_cert_name_string(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE as DWORD, 0 as DWORD)
            as *mut WCHAR;
    }
    return name;
}

unsafe extern "C" fn show_cert_chain(hwnd: HWND, data: *mut hierarchy_data) {
    let tree: HWND = GetDlgItem(hwnd, (IDC_CERTPATH as i32));
    let provSigner: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
        (*(*data).pCertViewInfo).__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
        (*(*data).pCertViewInfo).idxSigner,
        (*(*data).pCertViewInfo).fCounterSigner,
        (*(*data).pCertViewInfo).idxCounterSigner,
    );
    let mut i: DWORD = 0;
    let mut parent: HTREEITEM = core::ptr::null_mut();

    SendMessageW(
        tree,
        TVM_SETIMAGELIST as UINT,
        TVSIL_NORMAL as WPARAM,
        (*data).imageList as LPARAM,
    );
    i = (*provSigner).csCertChain;
    while i != 0 {
        let mut name: LPWSTR = core::ptr::null_mut();

        name = get_cert_display_name(
            (*(*provSigner)
                .pasCertChain
                .offset(i.wrapping_sub(1 as DWORD) as isize))
            .pCert,
        ) as LPWSTR;
        if !name.is_null() {
            let mut tvis: TVINSERTSTRUCTW = core::mem::zeroed();

            tvis.hParent = parent;
            tvis.hInsertAfter = TVI_LAST;
            tvis.__bindgen_anon_1.item.mask =
                (TVIF_TEXT | TVIF_STATE | TVIF_IMAGE | TVIF_SELECTEDIMAGE | TVIF_PARAM) as UINT;
            tvis.__bindgen_anon_1.item.pszText = name;
            tvis.__bindgen_anon_1.item.state = TVIS_EXPANDED as UINT;
            tvis.__bindgen_anon_1.item.stateMask = TVIS_EXPANDED as UINT;
            if i == 1 as DWORD
                && ((*provSigner).pChainContext.is_null()
                    || (*(*provSigner).pChainContext).TrustStatus.dwErrorStatus
                        & CERT_TRUST_IS_PARTIAL_CHAIN as DWORD
                        != 0)
            {
                /* The root of the chain has a special case:  if the chain is
                 * a partial chain, the icon is a warning icon rather than an
                 * error icon.
                 */
                tvis.__bindgen_anon_1.item.iImage = 2;
            } else if (*(*(*provSigner)
                .pasCertChain
                .offset(i.wrapping_sub(1 as DWORD) as isize))
            .pChainElement)
                .TrustStatus
                .dwErrorStatus
                == 0 as DWORD
            {
                tvis.__bindgen_anon_1.item.iImage = 0;
            } else {
                tvis.__bindgen_anon_1.item.iImage = 1;
            }
            tvis.__bindgen_anon_1.item.iSelectedImage = tvis.__bindgen_anon_1.item.iImage;
            tvis.__bindgen_anon_1.item.lParam = index_to_lparam(data, i.wrapping_sub(1 as DWORD));
            parent = SendMessageW(
                tree,
                TVM_INSERTITEMW as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(tvis) as LPARAM,
            ) as HTREEITEM;
            free(name as *mut core::ffi::c_void);
        }
        i = i.wrapping_sub(1);
    }
}

unsafe extern "C" fn set_certificate_status(mut hwnd: HWND, mut cert: *const CRYPT_PROVIDER_CERT) {
    SendMessageW(hwnd, EM_SETSEL as UINT, 0 as WPARAM, -(1 as LPARAM));
    if (*cert).dwConfidence & CERT_CONFIDENCE_SIG as DWORD == 0 {
        add_string_resource_to_control(hwnd, (IDS_CERTIFICATE_BAD_SIGNATURE as i32));
    } else if (*cert).dwConfidence & CERT_CONFIDENCE_TIME as DWORD == 0 {
        add_string_resource_to_control(hwnd, (IDS_CERTIFICATE_BAD_TIME as i32));
    } else if (*cert).dwConfidence & CERT_CONFIDENCE_TIMENEST as DWORD == 0 {
        add_string_resource_to_control(hwnd, (IDS_CERTIFICATE_BAD_TIMENEST as i32));
    } else if (*cert).dwRevokedReason != 0 {
        add_string_resource_to_control(hwnd, (IDS_CERTIFICATE_REVOKED as i32));
    } else {
        add_string_resource_to_control(hwnd, (IDS_CERTIFICATE_VALID as i32));
    }
}

unsafe extern "C" fn set_certificate_status_for_end_cert(
    mut hwnd: HWND,
    mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
) {
    let mut status: HWND = GetDlgItem(hwnd, (IDC_CERTIFICATESTATUSTEXT as i32));
    let mut provSigner: *mut CRYPT_PROVIDER_SGNR = WTHelperGetProvSignerFromChain(
        (*pCertViewInfo).__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
        (*pCertViewInfo).idxSigner,
        (*pCertViewInfo).fCounterSigner,
        (*pCertViewInfo).idxCounterSigner,
    );
    let mut provCert: *mut CRYPT_PROVIDER_CERT =
        WTHelperGetProvCertFromChain(provSigner, (*pCertViewInfo).idxCert);
    set_certificate_status(status, provCert);
}

unsafe extern "C" fn show_cert_hierarchy(hwnd: HWND, data: *mut hierarchy_data) {
    /* Disable view certificate button until a certificate is selected */
    EnableWindow(
        GetDlgItem(hwnd, (IDC_VIEWCERTIFICATE as i32)),
        (FALSE) as BOOL,
    );
    show_cert_chain(hwnd, data);
    set_certificate_status_for_end_cert(hwnd, (*data).pCertViewInfo);
}

unsafe extern "C" fn show_dialog_for_selected_cert(hwnd: HWND) {
    let tree: HWND = GetDlgItem(hwnd, (IDC_CERTPATH as i32));
    let mut item: TVITEMW = core::mem::zeroed();
    let mut data: *mut hierarchy_data = core::ptr::null_mut();
    let mut selection: DWORD = 0;

    memset(
        core::ptr::addr_of_mut!(item) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<TVITEMW>() as size_t,
    );
    item.mask = (TVIF_HANDLE | TVIF_PARAM) as UINT;
    item.hItem = SendMessageW(
        tree,
        TVM_GETNEXTITEM as UINT,
        TVGN_CARET as WPARAM,
        0 as LPARAM,
    ) as HTREEITEM;
    SendMessageW(
        tree,
        TVM_GETITEMW as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(item) as LPARAM,
    );
    data = get_hierarchy_data_from_tree_item(tree, item.hItem);
    selection = lparam_to_index(data, item.lParam);
    if selection != 0 as DWORD {
        let mut provSigner: *mut CRYPT_PROVIDER_SGNR = core::ptr::null_mut();
        let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
        let mut changed: BOOL = (FALSE) as BOOL;

        provSigner = WTHelperGetProvSignerFromChain(
            (*(*data).pCertViewInfo).__bindgen_anon_1.pCryptProviderData
                as *mut CRYPT_PROVIDER_DATA,
            (*(*data).pCertViewInfo).idxSigner,
            (*(*data).pCertViewInfo).fCounterSigner,
            (*(*data).pCertViewInfo).idxCounterSigner,
        );
        memset(
            core::ptr::addr_of_mut!(viewInfo) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
        );
        viewInfo.dwSize = core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
        viewInfo.dwFlags = (*(*data).pCertViewInfo).dwFlags;
        viewInfo.szTitle = (*(*data).pCertViewInfo).szTitle;
        viewInfo.pCertContext = (*(*provSigner).pasCertChain.offset(selection as isize)).pCert;
        viewInfo.cStores = (*(*data).pCertViewInfo).cStores;
        viewInfo.rghStores = (*(*data).pCertViewInfo).rghStores;
        viewInfo.cPropSheetPages = (*(*data).pCertViewInfo).cPropSheetPages;
        viewInfo.rgPropSheetPages = (*(*data).pCertViewInfo).rgPropSheetPages;
        viewInfo.nStartPage = (*(*data).pCertViewInfo).nStartPage;
        CryptUIDlgViewCertificateW(
            core::ptr::addr_of_mut!(viewInfo),
            core::ptr::addr_of_mut!(changed),
        );
        if changed != 0 {
            /* Delete the contents of the tree */
            SendMessageW(
                tree,
                TVM_DELETEITEM as UINT,
                0 as WPARAM,
                TVI_ROOT as LPARAM,
            );
            /* Reinitialize the tree */
            show_cert_hierarchy(hwnd, data);
        }
    }
}

unsafe extern "system" fn hierarchy_dlg_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wp: WPARAM,
    mut lp: LPARAM,
) -> INT_PTR {
    let mut page: *mut PROPSHEETPAGEW = core::ptr::null_mut::<PROPSHEETPAGEW>();
    let mut data: *mut hierarchy_data = core::ptr::null_mut::<hierarchy_data>();
    let mut ret: INT_PTR = 0 as INT_PTR;
    let mut tree: HWND = GetDlgItem(hwnd, (IDC_CERTPATH as i32));
    WINE_TRACE!("(%p, %08x, %08Ix, %08Ix)\n", hwnd, msg, wp, lp);
    match msg {
        WM_INITDIALOG => {
            page = lp as *mut PROPSHEETPAGEW;
            data = (*page).lParam as *mut hierarchy_data;
            show_cert_hierarchy(hwnd, data);
        }
        WM_NOTIFY => {
            let mut hdr: *mut NMHDR = core::ptr::null_mut::<NMHDR>();
            hdr = lp as *mut NMHDR;
            match ((*hdr).code) as i32 {
                TVN_SELCHANGEDW => {
                    let mut nm: *mut NMTREEVIEWW = lp as *mut NMTREEVIEWW;
                    let mut selection: DWORD = 0;
                    let mut provSigner: *mut CRYPT_PROVIDER_SGNR =
                        core::ptr::null_mut::<CRYPT_PROVIDER_SGNR>();
                    data = get_hierarchy_data_from_tree_item(tree, (*nm).itemNew.hItem);
                    selection = lparam_to_index(data, (*nm).itemNew.lParam);
                    provSigner = WTHelperGetProvSignerFromChain(
                        (*(*data).pCertViewInfo).__bindgen_anon_1.pCryptProviderData
                            as *mut CRYPT_PROVIDER_DATA,
                        (*(*data).pCertViewInfo).idxSigner,
                        (*(*data).pCertViewInfo).fCounterSigner,
                        (*(*data).pCertViewInfo).idxCounterSigner,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_VIEWCERTIFICATE as i32)),
                        (selection != 0) as ::core::ffi::c_int,
                    );
                    set_certificate_status(
                        GetDlgItem(hwnd, (IDC_CERTIFICATESTATUSTEXT as i32)),
                        (*provSigner).pasCertChain.offset(selection as isize)
                            as *mut CRYPT_PROVIDER_CERT,
                    );
                }
                x if x == NM_DBLCLK as i32 => {
                    show_dialog_for_selected_cert(hwnd);
                    SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1 as LONG_PTR);
                    ret = 1 as INT_PTR;
                }
                _ => {}
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_VIEWCERTIFICATE as _ => {
                show_dialog_for_selected_cert(hwnd);
            }
            _ => {}
        },
        WM_REFRESH_VIEW => {
            let mut item: TVITEMW = core::mem::zeroed();
            memset(
                core::ptr::addr_of_mut!(item) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<TVITEMW>() as size_t,
            );
            item.mask = (TVIF_HANDLE | TVIF_PARAM) as UINT;
            item.hItem = SendMessageW(
                tree,
                TVM_GETNEXTITEM as UINT,
                TVGN_ROOT as WPARAM,
                0 as LPARAM,
            ) as HTREEITEM;
            data = get_hierarchy_data_from_tree_item(tree, item.hItem);
            SendMessageW(
                tree,
                TVM_DELETEITEM as UINT,
                0 as WPARAM,
                TVI_ROOT as LPARAM,
            );
            show_cert_hierarchy(hwnd, data);
        }
        _ => {}
    }
    return ret;
}

unsafe extern "system" fn hierarchy_callback(
    hwnd: HWND,
    msg: UINT,
    page: *mut PROPSHEETPAGEW,
) -> UINT {
    let mut data: *mut hierarchy_data = core::ptr::null_mut();
    match msg {
        PSPCB_RELEASE => {
            data = (*page).lParam as *mut hierarchy_data;
            // C: ImageList_Destroy(data->imageList) under `#ifndef __REACTOS__` -- compiled out.
            free(data as *mut core::ffi::c_void);
        }
        _ => {}
    }
    return 0;
}

unsafe extern "C" fn init_hierarchy_page(
    mut pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    mut page: *mut PROPSHEETPAGEW,
) -> BOOL {
    let mut data: *mut hierarchy_data =
        malloc(::core::mem::size_of::<hierarchy_data>() as size_t) as *mut hierarchy_data;
    let mut ret: BOOL = (FALSE) as BOOL;
    if !data.is_null() {
        (*data).imageList = ImageList_Create(
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            (ILC_COLOR4 | ILC_MASK) as UINT,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        if !(*data).imageList.is_null() {
            let mut bmp: HBITMAP = ::core::ptr::null_mut::<HBITMAP__>();
            let mut backColor: COLORREF = (255 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as DWORD
                | (255 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int;
            (*data).pCertViewInfo = pCertViewInfo;
            (*data).selectedCert = 0xffffffff as DWORD;
            bmp = LoadBitmapW(
                hInstance,
                (IDB_SMALL_ICONS as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ULONG_PTR as LPWSTR
                    as LPCWSTR,
            );
            ImageList_AddMasked((*data).imageList, bmp, backColor);
            DeleteObject(bmp as HGDIOBJ);
            ImageList_SetBkColor(
                (*data).imageList,
                (CLR_NONE as ::core::ffi::c_int) as COLORREF,
            );
            memset(
                page as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<PROPSHEETPAGEW>() as size_t,
            );
            (*page).dwSize = ::core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
            (*page).dwFlags = PSP_USECALLBACK as DWORD;
            (*page).hInstance = hInstance;
            (*page).__bindgen_anon_1.pszTemplate =
                (IDD_HIERARCHY as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ULONG_PTR as LPWSTR
                    as LPCWSTR;
            (*page).pfnDlgProc = Some(hierarchy_dlg_proc);
            (*page).lParam = data as LPARAM;
            (*page).pfnCallback = Some(hierarchy_callback);
            ret = TRUE as BOOL;
        } else {
            free(data as *mut ::core::ffi::c_void);
        }
    }
    return ret;
}

unsafe extern "system" fn cert_prop_sheet_proc(
    hwnd: HWND,
    msg: UINT,
    lp: LPARAM,
) -> core::ffi::c_int {
    let mut rc: RECT = core::mem::zeroed();

    match msg {
        PSCB_INITIALIZED => {
            /* Get cancel button's position.. */
            GetWindowRect(GetDlgItem(hwnd, (IDCANCEL as i32)), &mut rc);
            MapWindowPoints(
                core::ptr::null_mut(),
                hwnd,
                &mut rc as *mut RECT as *mut POINT,
                2,
            );
            /* hide the cancel button.. */
            ShowWindow(GetDlgItem(hwnd, (IDCANCEL as i32)), (FALSE as i32));
            /* and move the OK button to the cancel button's original position. */
            SetWindowPos(
                GetDlgItem(hwnd, (IDOK as i32)),
                core::ptr::null_mut(),
                rc.left,
                rc.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
            );
        }
        _ => {}
    }
    0
}

unsafe extern "C" fn show_cert_dialog(
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    provCert: *mut CRYPT_PROVIDER_CERT,
    pfPropertiesChanged: *mut BOOL,
) -> BOOL {
    static riched: [u16; 9] = [
        0x0072u16, 0x0069, 0x0063, 0x0068, 0x0065, 0x0064, 0x0032, 0x0030, 0x0000,
    ];
    let mut nPages: DWORD;
    let mut pages: *mut PROPSHEETPAGEW;
    let mut ret: BOOL = FALSE as BOOL;
    let lib: HMODULE = LoadLibraryW(core::ptr::addr_of!(riched) as LPCWSTR) as HMODULE;

    nPages = (*pCertViewInfo).cPropSheetPages.wrapping_add((1) as DWORD); /* one for the General tab */
    if ((*pCertViewInfo).dwFlags & (CRYPTUI_HIDE_DETAILPAGE) as DWORD) == 0 {
        nPages = nPages.wrapping_add(1);
    }
    if ((*pCertViewInfo).dwFlags & (CRYPTUI_HIDE_HIERARCHYPAGE) as DWORD) == 0 {
        nPages = nPages.wrapping_add(1);
    }
    pages =
        malloc((nPages as size_t).wrapping_mul((core::mem::size_of::<PROPSHEETPAGEW>()) as size_t))
            as *mut PROPSHEETPAGEW;
    if !pages.is_null() {
        let mut hdr: PROPSHEETHEADERW = core::mem::zeroed();
        let mut init: *mut CRYPTUI_INITDIALOG_STRUCT = core::ptr::null_mut();
        let mut i: DWORD;

        memset(
            core::ptr::addr_of_mut!(hdr) as *mut core::ffi::c_void,
            (0) as core::ffi::c_int,
            core::mem::size_of::<PROPSHEETHEADERW>() as size_t,
        );
        hdr.dwSize = core::mem::size_of::<PROPSHEETHEADERW>() as DWORD;
        hdr.dwFlags = ((PSH_NOAPPLYNOW) | (PSH_PROPSHEETPAGE) | (PSH_USECALLBACK)) as DWORD;
        hdr.hInstance = hInstance;
        if !(*pCertViewInfo).szTitle.is_null() {
            hdr.pszCaption = (*pCertViewInfo).szTitle;
        } else {
            hdr.pszCaption = MAKEINTRESOURCEW!((IDS_CERTIFICATE) as WORD) as LPCWSTR;
        }
        let fresh15 = hdr.nPages;
        hdr.nPages = hdr.nPages.wrapping_add(1);
        init_general_page(pCertViewInfo, pages.add(fresh15 as usize));
        if ((*pCertViewInfo).dwFlags & (CRYPTUI_HIDE_DETAILPAGE) as DWORD) == 0 {
            if init_detail_page(
                pCertViewInfo,
                pfPropertiesChanged,
                pages.add(hdr.nPages as usize),
            ) != 0
            {
                hdr.nPages = hdr.nPages.wrapping_add(1);
            }
        }
        if ((*pCertViewInfo).dwFlags & (CRYPTUI_HIDE_HIERARCHYPAGE) as DWORD) == 0 {
            if init_hierarchy_page(pCertViewInfo, pages.add(hdr.nPages as usize)) != 0 {
                hdr.nPages = hdr.nPages.wrapping_add(1);
            }
        }
        /* Copy each additional page, and create the init dialog struct for it
         */
        if (*pCertViewInfo).cPropSheetPages != 0 {
            init = malloc(
                ((*pCertViewInfo).cPropSheetPages as size_t)
                    .wrapping_mul((core::mem::size_of::<CRYPTUI_INITDIALOG_STRUCT>()) as size_t),
            ) as *mut CRYPTUI_INITDIALOG_STRUCT;
            if !init.is_null() {
                i = (0) as DWORD;
                while i < (*pCertViewInfo).cPropSheetPages {
                    memcpy(
                        pages.add((hdr.nPages as usize).wrapping_add(i as usize))
                            as *mut core::ffi::c_void,
                        (*pCertViewInfo).rgPropSheetPages.add(i as usize)
                            as *const core::ffi::c_void,
                        (core::mem::size_of::<PROPSHEETPAGEW>()) as size_t,
                    );
                    (*init.add(i as usize)).lParam =
                        (*(*pCertViewInfo).rgPropSheetPages.add(i as usize)).lParam;
                    (*init.add(i as usize)).pCertContext = (*pCertViewInfo).pCertContext;
                    (*pages.add((hdr.nPages as usize).wrapping_add(i as usize))).lParam =
                        init.add(i as usize) as LPARAM;
                    i = i.wrapping_add(1);
                }
                if ((*pCertViewInfo).nStartPage & (0x8000) as DWORD) != 0 {
                    /* Start page index is relative to the number of default
                     * pages
                     */
                    hdr.__bindgen_anon_2.nStartPage = (*pCertViewInfo)
                        .nStartPage
                        .wrapping_add(hdr.nPages as DWORD)
                        as UINT;
                } else {
                    hdr.__bindgen_anon_2.nStartPage = (*pCertViewInfo).nStartPage as UINT;
                }
                hdr.nPages = nPages as UINT;
                ret = (TRUE) as BOOL;
            } else {
                SetLastError((ERROR_OUTOFMEMORY) as DWORD);
            }
        } else {
            /* Ignore the relative flag if there aren't any additional pages */
            hdr.__bindgen_anon_2.nStartPage =
                ((*pCertViewInfo).nStartPage & (0x7fff) as DWORD) as UINT;
            ret = (TRUE) as BOOL;
        }
        if ret != 0 {
            let mut l: INT_PTR;

            hdr.__bindgen_anon_3.ppsp = pages as LPCPROPSHEETPAGEW;
            hdr.pfnCallback = Some(cert_prop_sheet_proc);
            l = PropertySheetW(core::ptr::addr_of_mut!(hdr) as LPCPROPSHEETHEADERW);
            if l == (0) as INT_PTR {
                SetLastError((ERROR_CANCELLED) as DWORD);
                ret = (FALSE) as BOOL;
            }
        }
        free(init as *mut core::ffi::c_void);
        free(pages as *mut core::ffi::c_void);
    } else {
        SetLastError((ERROR_OUTOFMEMORY) as DWORD);
    }
    FreeLibrary(lib);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgViewCertificateW(
    pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
    pfPropertiesChanged: *mut BOOL,
) -> BOOL {
    static mut generic_cert_verify: GUID = WINTRUST_ACTION_GENERIC_CERT_VERIFY;
    let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
    let mut wvt: WINTRUST_DATA = core::mem::zeroed();
    let mut cert: WINTRUST_CERT_INFO = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut signer: *mut CRYPT_PROVIDER_SGNR = core::ptr::null_mut();
    let mut provCert: *mut CRYPT_PROVIDER_CERT = core::ptr::null_mut();

    if (*pCertViewInfo).dwSize as usize
        != core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as usize
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    /* Make a local copy in case we have to call WinVerifyTrust ourselves */
    memcpy(
        &raw mut viewInfo as *mut core::ffi::c_void,
        pCertViewInfo as *const core::ffi::c_void,
        core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
    );
    if (*pCertViewInfo).__bindgen_anon_1.hWVTStateData.is_null() {
        memset(
            &raw mut wvt as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<WINTRUST_DATA>() as size_t,
        );
        wvt.cbStruct = core::mem::size_of::<WINTRUST_DATA>() as DWORD;
        wvt.dwUIChoice = WTD_UI_NONE as DWORD;
        if viewInfo.dwFlags & CRYPTUI_ENABLE_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT as DWORD != 0 {
            wvt.fdwRevocationChecks |= WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT as DWORD;
        }
        if viewInfo.dwFlags & CRYPTUI_ENABLE_REVOCATION_CHECK_END_CERT as DWORD != 0 {
            wvt.fdwRevocationChecks |= WTD_REVOCATION_CHECK_END_CERT as DWORD;
        }
        if viewInfo.dwFlags & CRYPTUI_ENABLE_REVOCATION_CHECK_CHAIN as DWORD != 0 {
            wvt.fdwRevocationChecks |= WTD_REVOCATION_CHECK_CHAIN as DWORD;
        }
        wvt.dwUnionChoice = WTD_CHOICE_CERT as DWORD;
        memset(
            &raw mut cert as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<WINTRUST_CERT_INFO>() as size_t,
        );
        cert.cbStruct = core::mem::size_of::<WINTRUST_CERT_INFO>() as DWORD;
        cert.psCertContext = viewInfo.pCertContext as *mut CERT_CONTEXT;
        cert.chStores = viewInfo.cStores;
        cert.pahStores = viewInfo.rghStores;
        wvt.__bindgen_anon_1.pCert = &raw mut cert as *mut WINTRUST_CERT_INFO_;
        wvt.dwStateAction = WTD_STATEACTION_VERIFY as DWORD;
        WinVerifyTrust(
            core::ptr::null_mut::<HWND__>(),
            &raw mut generic_cert_verify,
            &raw mut wvt as LPVOID,
        );
        viewInfo.__bindgen_anon_1.pCryptProviderData =
            WTHelperProvDataFromStateData(wvt.hWVTStateData);
        signer = WTHelperGetProvSignerFromChain(
            viewInfo.__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
            0 as DWORD,
            (FALSE) as BOOL,
            0 as DWORD,
        );
        provCert = WTHelperGetProvCertFromChain(signer, 0 as DWORD);
        ret = (TRUE) as BOOL;
    } else {
        viewInfo.__bindgen_anon_1.pCryptProviderData =
            WTHelperProvDataFromStateData(viewInfo.__bindgen_anon_1.hWVTStateData);
        signer = WTHelperGetProvSignerFromChain(
            viewInfo.__bindgen_anon_1.pCryptProviderData as *mut CRYPT_PROVIDER_DATA,
            viewInfo.idxSigner,
            viewInfo.fCounterSigner,
            viewInfo.idxCounterSigner,
        );
        provCert = WTHelperGetProvCertFromChain(signer, viewInfo.idxCert);
        ret = (TRUE) as BOOL;
    }
    if ret != 0 {
        ret = show_cert_dialog(
            &raw mut viewInfo as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
            provCert,
            pfPropertiesChanged,
        );
        if (*pCertViewInfo).__bindgen_anon_1.hWVTStateData.is_null() {
            wvt.dwStateAction = WTD_STATEACTION_CLOSE as DWORD;
            WinVerifyTrust(
                core::ptr::null_mut::<HWND__>(),
                &raw mut generic_cert_verify,
                &raw mut wvt as LPVOID,
            );
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgViewContext(
    dwContextType: DWORD,
    pvContext: LPVOID,
    hwnd: HWND,
    pwszTitle: LPCWSTR,
    dwFlags: DWORD,
    pvReserved: LPVOID,
) -> BOOL {
    let mut ret: BOOL = 0;
    WINE_TRACE!(
        "(%ld, %p, %p, %s, %08lx, %p)\n",
        dwContextType,
        pvContext,
        hwnd,
        debugstr_w(pwszTitle as *const WCHAR),
        dwFlags,
        pvReserved
    );
    match dwContextType {
        CERT_STORE_CERTIFICATE_CONTEXT => {
            let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
            memset(
                &raw mut viewInfo as *mut ::core::ffi::c_void,
                0,
                ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
            );
            viewInfo.dwSize = ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
            viewInfo.hwndParent = hwnd;
            viewInfo.szTitle = pwszTitle;
            viewInfo.pCertContext = pvContext as PCCERT_CONTEXT;
            ret = CryptUIDlgViewCertificateW(
                &raw mut viewInfo as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        _ => {
            WINE_FIXME!("unimplemented for context type %ld\n", dwContextType);
            SetLastError(E_INVALIDARG as DWORD);
            ret = FALSE as BOOL;
        }
    }
    return ret;
}

unsafe extern "C" fn is_ca_cert(cert: PCCERT_CONTEXT, defaultIfNotSpecified: BOOL) -> BOOL {
    let mut isCA: BOOL = defaultIfNotSpecified;
    let mut ext: PCERT_EXTENSION = CertFindExtension(
        szOID_BASIC_CONSTRAINTS.as_ptr() as LPCSTR,
        (*(*cert).pCertInfo).cExtension,
        (*(*cert).pCertInfo).rgExtension as *mut CERT_EXTENSION,
    );

    if !ext.is_null() {
        let mut info: *mut CERT_BASIC_CONSTRAINTS_INFO = core::ptr::null_mut();
        let mut size: DWORD = 0;

        if CryptDecodeObjectEx(
            X509_ASN_ENCODING as DWORD,
            szOID_BASIC_CONSTRAINTS.as_ptr() as LPCSTR,
            (*ext).Value.pbData,
            (*ext).Value.cbData,
            CRYPT_DECODE_ALLOC_FLAG as DWORD,
            core::ptr::null_mut(),
            &raw mut info as *mut core::ffi::c_void,
            &raw mut size,
        ) != 0
        {
            if (*info).SubjectType.cbData == 1 as DWORD {
                isCA = ((*(*info).SubjectType.pbData.offset(0 as isize)) as i32
                    & CERT_CA_SUBJECT_FLAG as i32) as BOOL;
            }
            LocalFree(info as HLOCAL);
        }
    } else {
        ext = CertFindExtension(
            szOID_BASIC_CONSTRAINTS2.as_ptr() as LPCSTR,
            (*(*cert).pCertInfo).cExtension,
            (*(*cert).pCertInfo).rgExtension as *mut CERT_EXTENSION,
        );
        if !ext.is_null() {
            let mut info: CERT_BASIC_CONSTRAINTS2_INFO = core::mem::zeroed();
            let mut size: DWORD = core::mem::size_of::<CERT_BASIC_CONSTRAINTS2_INFO>() as DWORD;

            if CryptDecodeObjectEx(
                X509_ASN_ENCODING as DWORD,
                szOID_BASIC_CONSTRAINTS2.as_ptr() as LPCSTR,
                (*ext).Value.pbData,
                (*ext).Value.cbData,
                0 as DWORD,
                core::ptr::null_mut(),
                &raw mut info as *mut core::ffi::c_void,
                &raw mut size,
            ) != 0
            {
                isCA = info.fCA;
            }
        }
    }
    isCA
}

unsafe extern "C" fn choose_store_for_cert(cert: PCCERT_CONTEXT) -> HCERTSTORE {
    let mut storeName: LPCWSTR = core::ptr::null::<WCHAR>();
    if is_ca_cert(cert, (TRUE) as BOOL) != 0 {
        storeName = core::ptr::addr_of!(ca) as *const WCHAR as LPCWSTR;
    } else {
        storeName = core::ptr::addr_of!(addressBook) as *const WCHAR as LPCWSTR;
    }
    return CertOpenStore(
        CERT_STORE_PROV_SYSTEM_W,
        0,
        0,
        CERT_SYSTEM_STORE_CURRENT_USER,
        storeName as *const core::ffi::c_void,
    );
}

unsafe extern "C" fn import_cert(mut cert: PCCERT_CONTEXT, mut hDestCertStore: HCERTSTORE) -> BOOL {
    let mut store: HCERTSTORE;
    let mut ret: BOOL;
    if cert.is_null() {
        SetLastError((E_INVALIDARG) as DWORD);
        return (FALSE) as BOOL;
    }
    if !hDestCertStore.is_null() {
        store = hDestCertStore;
    } else {
        store = choose_store_for_cert(cert);
        if store.is_null() {
            WARN!("unable to open certificate store\n");
            return (FALSE) as BOOL;
        }
    }
    ret = CertAddCertificateContextToStore(
        store,
        cert,
        CERT_STORE_ADD_REPLACE_EXISTING_INHERIT_PROPERTIES,
        core::ptr::null_mut(),
    );
    if hDestCertStore.is_null() {
        CertCloseStore(store, 0);
    }
    return ret;
}

unsafe extern "C" fn import_crl(crl: PCCRL_CONTEXT, hDestCertStore: HCERTSTORE) -> BOOL {
    let mut store: HCERTSTORE;
    let mut ret: BOOL;

    if crl.is_null() {
        SetLastError(E_INVALIDARG as DWORD);
        return (FALSE) as BOOL;
    }
    if !hDestCertStore.is_null() {
        store = hDestCertStore;
    } else {
        store = CertOpenStore(
            CERT_STORE_PROV_SYSTEM_W,
            0,
            0,
            CERT_SYSTEM_STORE_CURRENT_USER,
            ca.as_ptr() as *const core::ffi::c_void,
        );
        if store.is_null() {
            WARN!("unable to open certificate store\n");
            return (FALSE) as BOOL;
        }
    }
    ret = CertAddCRLContextToStore(
        store,
        crl,
        CERT_STORE_ADD_REPLACE_EXISTING_INHERIT_PROPERTIES,
        core::ptr::null_mut(),
    );
    if hDestCertStore.is_null() {
        CertCloseStore(store, 0);
    }
    ret
}

unsafe extern "C" fn import_ctl(ctl: PCCTL_CONTEXT, hDestCertStore: HCERTSTORE) -> BOOL {
    let mut store: HCERTSTORE;
    let mut ret: BOOL;

    if ctl.is_null() {
        SetLastError((E_INVALIDARG) as DWORD);
        return (FALSE) as BOOL;
    }
    if !hDestCertStore.is_null() {
        store = hDestCertStore;
    } else {
        static trust: [u16; 6] = [0x0054u16, 0x0072, 0x0075, 0x0073, 0x0074, 0x0000];

        store = CertOpenStore(
            CERT_STORE_PROV_SYSTEM_W,
            0,
            0,
            CERT_SYSTEM_STORE_CURRENT_USER,
            trust.as_ptr() as *const core::ffi::c_void,
        );
        if store.is_null() {
            WARN!("unable to open certificate store\n");
            return (FALSE) as BOOL;
        }
    }
    ret = CertAddCTLContextToStore(
        store,
        ctl,
        CERT_STORE_ADD_REPLACE_EXISTING_INHERIT_PROPERTIES,
        core::ptr::null_mut(),
    );
    if hDestCertStore.is_null() {
        CertCloseStore(store, 0);
    }
    return ret;
}

unsafe extern "C" fn check_context_type(dwFlags: DWORD, type_: DWORD) -> BOOL {
    let mut ret: BOOL;

    if dwFlags
        & (CRYPTUI_WIZ_IMPORT_ALLOW_CERT
            | CRYPTUI_WIZ_IMPORT_ALLOW_CRL
            | CRYPTUI_WIZ_IMPORT_ALLOW_CTL)
        != 0
    {
        match type_ {
            CERT_QUERY_CONTENT_CERT | CERT_QUERY_CONTENT_SERIALIZED_CERT => {
                ret = (dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CERT) as BOOL;
            }
            CERT_QUERY_CONTENT_CRL | CERT_QUERY_CONTENT_SERIALIZED_CRL => {
                ret = (dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CRL) as BOOL;
            }
            CERT_QUERY_CONTENT_CTL | CERT_QUERY_CONTENT_SERIALIZED_CTL => {
                ret = (dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CTL) as BOOL;
            }
            _ => {
                /* The remaining types contain more than one type, so allow
                 * any combination.
                 */
                ret = TRUE as BOOL;
            }
        }
    } else {
        /* No allowed types specified, so any type is allowed */
        ret = TRUE as BOOL;
    }
    if ret == 0 {
        SetLastError((E_INVALIDARG) as DWORD);
    }
    return ret;
}

unsafe extern "C" fn import_warning(dwFlags: DWORD, hwnd: HWND, szTitle: LPCWSTR, warningID: i32) {
    if dwFlags & CRYPTUI_WIZ_NO_UI == 0 {
        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut error: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut pTitle: LPCWSTR;

        if !szTitle.is_null() {
            pTitle = szTitle;
        } else {
            LoadStringW(
                hInstance,
                IDS_IMPORT_WIZARD,
                title.as_mut_ptr(),
                (ARRAY_SIZE!(title)) as i32,
            );
            pTitle = title.as_ptr();
        }
        LoadStringW(
            hInstance,
            warningID as UINT,
            error.as_mut_ptr(),
            (ARRAY_SIZE!(error)) as i32,
        );
        MessageBoxW(hwnd, error.as_ptr(), pTitle, MB_ICONERROR | MB_OK);
    }
}

unsafe extern "C" fn import_warn_type_mismatch(dwFlags: DWORD, hwnd: HWND, szTitle: LPCWSTR) {
    import_warning(dwFlags, hwnd, szTitle, (IDS_IMPORT_TYPE_MISMATCH as i32));
}

unsafe extern "C" fn check_store_context_type(dwFlags: DWORD, store: HCERTSTORE) -> BOOL {
    let mut ret: BOOL;

    if dwFlags
        & (CRYPTUI_WIZ_IMPORT_ALLOW_CERT
            | CRYPTUI_WIZ_IMPORT_ALLOW_CRL
            | CRYPTUI_WIZ_IMPORT_ALLOW_CTL)
        != 0
    {
        let mut cert: PCCERT_CONTEXT;
        let mut crl: PCCRL_CONTEXT;
        let mut ctl: PCCTL_CONTEXT;

        ret = (TRUE) as BOOL;
        cert = CertEnumCertificatesInStore(store, core::ptr::null());
        if !cert.is_null() {
            CertFreeCertificateContext(cert);
            if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CERT == 0 {
                ret = (FALSE) as BOOL;
            }
        }
        if ret != 0 {
            crl = CertEnumCRLsInStore(store, core::ptr::null());
            if !crl.is_null() {
                CertFreeCRLContext(crl);
                if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CRL == 0 {
                    ret = (FALSE) as BOOL;
                }
            }
        }
        if ret != 0 {
            ctl = CertEnumCTLsInStore(store, core::ptr::null());
            if !ctl.is_null() {
                CertFreeCTLContext(ctl);
                if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CTL == 0 {
                    ret = (FALSE) as BOOL;
                }
            }
        }
    } else {
        ret = (TRUE) as BOOL;
    }
    if ret == 0 {
        SetLastError((E_INVALIDARG) as DWORD);
    }
    ret
}

unsafe extern "C" fn import_store(
    dwFlags: DWORD,
    hwnd: HWND,
    szTitle: LPCWSTR,
    source: HCERTSTORE,
    dest: HCERTSTORE,
) -> BOOL {
    let mut ret: BOOL;
    ret = check_store_context_type(dwFlags, source);
    if ret != 0 {
        let mut cert: PCCERT_CONTEXT = core::ptr::null_mut();
        let mut crl: PCCRL_CONTEXT = core::ptr::null_mut();
        let mut ctl: PCCTL_CONTEXT = core::ptr::null_mut();
        loop {
            cert = CertEnumCertificatesInStore(source, cert);
            if !cert.is_null() {
                ret = import_cert(cert, dest);
            }
            if !(ret != 0 && !cert.is_null()) {
                break;
            }
        }
        loop {
            crl = CertEnumCRLsInStore(source, crl);
            if !crl.is_null() {
                ret = import_crl(crl, dest);
            }
            if !(ret != 0 && !crl.is_null()) {
                break;
            }
        }
        loop {
            ctl = CertEnumCTLsInStore(source, ctl);
            if !ctl.is_null() {
                ret = import_ctl(ctl, dest);
            }
            if !(ret != 0 && !ctl.is_null()) {
                break;
            }
        }
    } else {
        import_warn_type_mismatch(dwFlags, hwnd, szTitle);
    }
    return ret;
}

unsafe extern "C" fn open_store_from_file(
    dwFlags: DWORD,
    fileName: LPCWSTR,
    pContentType: *mut DWORD,
) -> HCERTSTORE {
    let mut store: HCERTSTORE = NULL;
    let mut contentType: DWORD = 0;
    let mut expectedContentTypeFlags: DWORD;

    if dwFlags
        & (CRYPTUI_WIZ_IMPORT_ALLOW_CERT
            | CRYPTUI_WIZ_IMPORT_ALLOW_CRL
            | CRYPTUI_WIZ_IMPORT_ALLOW_CTL)
        != 0
    {
        expectedContentTypeFlags = CERT_QUERY_CONTENT_FLAG_SERIALIZED_STORE
            | CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED
            | CERT_QUERY_CONTENT_FLAG_PFX;
        if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CERT != 0 {
            expectedContentTypeFlags |=
                CERT_QUERY_CONTENT_FLAG_CERT | CERT_QUERY_CONTENT_FLAG_SERIALIZED_CERT;
        }
        if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CRL != 0 {
            expectedContentTypeFlags |=
                CERT_QUERY_CONTENT_FLAG_SERIALIZED_CRL | CERT_QUERY_CONTENT_FLAG_CRL;
        }
        if dwFlags & CRYPTUI_WIZ_IMPORT_ALLOW_CTL != 0 {
            expectedContentTypeFlags |=
                CERT_QUERY_CONTENT_FLAG_CTL | CERT_QUERY_CONTENT_FLAG_SERIALIZED_CTL;
        }
    } else {
        expectedContentTypeFlags = CERT_QUERY_CONTENT_FLAG_CERT
            | CERT_QUERY_CONTENT_FLAG_CTL
            | CERT_QUERY_CONTENT_FLAG_CRL
            | CERT_QUERY_CONTENT_FLAG_SERIALIZED_STORE
            | CERT_QUERY_CONTENT_FLAG_SERIALIZED_CERT
            | CERT_QUERY_CONTENT_FLAG_SERIALIZED_CTL
            | CERT_QUERY_CONTENT_FLAG_SERIALIZED_CRL
            | CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED
            | CERT_QUERY_CONTENT_FLAG_PFX;
    }

    CryptQueryObject(
        CERT_QUERY_OBJECT_FILE,
        fileName as *const c_void,
        expectedContentTypeFlags,
        CERT_QUERY_FORMAT_FLAG_ALL,
        0,
        core::ptr::null_mut(),
        &mut contentType,
        core::ptr::null_mut(),
        &mut store,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if !pContentType.is_null() {
        *pContentType = contentType;
    }
    return store;
}

unsafe extern "C" fn import_file(
    dwFlags: DWORD,
    hwnd: HWND,
    szTitle: LPCWSTR,
    fileName: LPCWSTR,
    dest: HCERTSTORE,
) -> BOOL {
    let mut source: HCERTSTORE;
    let mut ret: BOOL;
    source = open_store_from_file(dwFlags, fileName, core::ptr::null_mut::<DWORD>());
    if !source.is_null() {
        ret = import_store(dwFlags, hwnd, szTitle, source, dest);
        CertCloseStore(source, 0);
    } else {
        ret = (FALSE) as BOOL;
    }
    return ret;
}
unsafe extern "system" fn import_welcome_dlg_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wp: WPARAM,
    mut lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0 as INT_PTR;

    match msg {
        WM_INITDIALOG => {
            let mut data: *mut ImportWizData = ::core::ptr::null_mut::<ImportWizData>();
            let mut page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;
            let mut fontFace: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
            let mut hDC: HDC = GetDC(hwnd);
            let mut height: ::core::ffi::c_int = 0;

            data = (*page).lParam as *mut ImportWizData;
            LoadStringW(
                hInstance,
                IDS_WIZARD_TITLE_FONT as UINT,
                &raw mut fontFace as LPWSTR,
                (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            );
            height = -MulDiv(
                12 as ::core::ffi::c_int,
                GetDeviceCaps(hDC, (LOGPIXELSY as i32)),
                72 as ::core::ffi::c_int,
            );
            (*data).titleFont = CreateFontW(
                height,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                FW_BOLD as ::core::ffi::c_int,
                0 as DWORD,
                0 as DWORD,
                0 as DWORD,
                DEFAULT_CHARSET as DWORD,
                OUT_DEFAULT_PRECIS as DWORD,
                CLIP_DEFAULT_PRECIS as DWORD,
                DEFAULT_QUALITY as DWORD,
                (DEFAULT_PITCH | FF_DONTCARE) as DWORD,
                &raw mut fontFace as *mut WCHAR as LPCWSTR,
            );
            SendMessageW(
                GetDlgItem(hwnd, (IDC_IMPORT_TITLE as i32)),
                WM_SETFONT as UINT,
                (*data).titleFont as WPARAM,
                TRUE as LPARAM,
            );
            ReleaseDC(hwnd, hDC);
        }
        WM_NOTIFY => {
            let mut hdr: *mut NMHDR = lp as *mut NMHDR;
            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS as UINT,
                        0 as WPARAM,
                        PSWIZB_NEXT as LPARAM,
                    );
                    ret = TRUE as INT_PTR;
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn make_import_file_filter(mut dwFlags: DWORD) -> *mut WCHAR {
    let mut i: DWORD;
    let mut len: ::core::ffi::c_int;
    let mut totalLen: ::core::ffi::c_int = 2;
    let mut filter: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();

    i = 0;
    while (i as usize) < (import_filters.len()) {
        if import_filters[i as usize].allowFlags == 0
            || dwFlags == 0
            || (dwFlags & import_filters[i as usize].allowFlags) != 0
        {
            len = LoadStringW(
                hInstance,
                import_filters[i as usize].id as UINT,
                &mut str as *mut LPWSTR as LPWSTR,
                0,
            );
            totalLen += len + lstrlenW(import_filters[i as usize].filter) + 2;
        }
        i = i.wrapping_add(1);
    }
    filter = malloc((totalLen as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
        as LPWSTR;
    if !filter.is_null() {
        let mut ptr: LPWSTR;

        ptr = filter;
        i = 0;
        while (i as usize) < (import_filters.len()) {
            if import_filters[i as usize].allowFlags == 0
                || dwFlags == 0
                || (dwFlags & import_filters[i as usize].allowFlags) != 0
            {
                len = LoadStringW(
                    hInstance,
                    import_filters[i as usize].id as UINT,
                    &mut str as *mut LPWSTR as LPWSTR,
                    0,
                );
                memcpy(
                    ptr as *mut ::core::ffi::c_void,
                    str as *const ::core::ffi::c_void,
                    (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                );
                ptr = ptr.offset(len as isize);
                let fresh30 = ptr;
                ptr = ptr.offset(1);
                *fresh30 = 0;
                lstrcpyW(ptr, import_filters[i as usize].filter);
                ptr = ptr.offset((lstrlenW(import_filters[i as usize].filter) + 1) as isize);
            }
            i = i.wrapping_add(1);
        }
        let fresh31 = ptr;
        ptr = ptr.offset(1);
        *fresh31 = 0;
    }
    return filter as *mut WCHAR;
}

unsafe extern "C" fn import_validate_filename(
    hwnd: HWND,
    data: *mut ImportWizData,
    fileName: LPCWSTR,
) -> BOOL {
    let mut file: HANDLE = core::ptr::null_mut();
    let mut ret: BOOL = (FALSE) as BOOL;

    file = CreateFileW(
        fileName,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if file != INVALID_HANDLE_VALUE {
        let source: HCERTSTORE = open_store_from_file(
            (*data).dwFlags,
            fileName,
            core::ptr::addr_of_mut!((*data).contentType),
        );
        let mut warningID: core::ffi::c_int = 0;

        if source.is_null() {
            warningID = (IDS_IMPORT_BAD_FORMAT as i32);
        } else if check_store_context_type((*data).dwFlags, source) == 0 {
            warningID = (IDS_IMPORT_TYPE_MISMATCH as i32);
        } else {
            (*data).importSrc.dwSubjectChoice = CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_STORE;
            (*data).importSrc.__bindgen_anon_1.hCertStore = source;
            (*data).freeSource = (TRUE as i32);
            ret = (TRUE) as BOOL;
        }
        if warningID != 0 {
            import_warning((*data).dwFlags, hwnd, (*data).pwszWizardTitle, warningID);
        }
        CloseHandle(file);
    } else {
        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut error: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut pTitle: LPCWSTR;
        let mut msgBuf: LPWSTR = core::ptr::null_mut();
        let mut fullError: LPWSTR;

        if !(*data).pwszWizardTitle.is_null() {
            pTitle = (*data).pwszWizardTitle;
        } else {
            LoadStringW(
                hInstance,
                IDS_IMPORT_WIZARD,
                title.as_mut_ptr(),
                (ARRAY_SIZE!(title)) as i32,
            );
            pTitle = title.as_ptr();
        }
        LoadStringW(
            hInstance,
            IDS_IMPORT_OPEN_FAILED,
            error.as_mut_ptr(),
            (ARRAY_SIZE!(error)) as i32,
        );
        FormatMessageW(
            FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM,
            core::ptr::null_mut(),
            GetLastError(),
            0,
            &mut msgBuf as *mut LPWSTR as LPWSTR,
            0,
            core::ptr::null_mut(),
        );
        fullError = malloc(
            (wcslen(error.as_ptr()) + wcslen(fileName) + wcslen(msgBuf) + 3)
                * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        if !fullError.is_null() {
            let mut ptr: LPWSTR = fullError;

            lstrcpyW(ptr, error.as_ptr());
            ptr = ptr.add((lstrlenW(error.as_ptr())) as usize);
            lstrcpyW(ptr, fileName);
            ptr = ptr.add((lstrlenW(fileName)) as usize);
            *ptr = ':' as WCHAR;
            ptr = ptr.add(1);
            *ptr = '\n' as WCHAR;
            ptr = ptr.add(1);
            lstrcpyW(ptr, msgBuf);
            MessageBoxW(hwnd, fullError, pTitle, MB_ICONERROR | MB_OK);
            free(fullError as *mut core::ffi::c_void);
        }
        LocalFree(msgBuf as *mut core::ffi::c_void);
    }
    ret
}

unsafe extern "system" fn import_file_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ImportWizData = ::core::ptr::null_mut::<ImportWizData>();

    match msg {
        WM_INITDIALOG => {
            let mut page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;

            data = (*page).lParam as *mut ImportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            if !(*data).fileName.is_null() {
                let mut fileNameEdit: HWND = GetDlgItem(hwnd, (IDC_IMPORT_FILENAME as i32));

                SendMessageW(
                    fileNameEdit,
                    WM_SETTEXT,
                    0 as WPARAM,
                    (*data).fileName as LPARAM,
                );
            }
            // break;
        }
        WM_NOTIFY => {
            let mut hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0 as WPARAM,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    ret = TRUE as INT_PTR;
                }
                PSN_WIZNEXT => {
                    let mut fileNameEdit_0: HWND = GetDlgItem(hwnd, (IDC_IMPORT_FILENAME as i32));
                    let mut len: DWORD =
                        SendMessageW(fileNameEdit_0, WM_GETTEXTLENGTH, 0 as WPARAM, 0 as LPARAM)
                            as DWORD;

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                    if len == 0 {
                        import_warning(
                            (*data).dwFlags,
                            hwnd,
                            (*data).pwszWizardTitle,
                            (IDS_IMPORT_EMPTY_FILE as i32),
                        );
                        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1 as LONG_PTR);
                        ret = 1 as INT_PTR;
                    } else {
                        let mut fileName: *mut WCHAR = malloc(
                            (len.wrapping_add(1 as DWORD) as size_t)
                                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                        ) as *mut WCHAR;

                        if !fileName.is_null() {
                            SendMessageW(
                                fileNameEdit_0,
                                WM_GETTEXT,
                                len.wrapping_add(1 as DWORD) as WPARAM,
                                fileName as LPARAM,
                            );
                            if import_validate_filename(hwnd, data, fileName as LPCWSTR) == 0 {
                                free(fileName as *mut ::core::ffi::c_void);
                                SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1 as LONG_PTR);
                                ret = 1 as INT_PTR;
                            } else {
                                (*data).fileName = fileName as LPWSTR;
                            }
                        }
                    }
                }
                _ => {}
            }
            // break;
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_IMPORT_BROWSE_FILE as _ => {
                let mut ofn: OPENFILENAMEW = ::core::mem::zeroed();
                let mut fileBuf: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];

                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                memset(
                    ::core::ptr::addr_of_mut!(ofn) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<OPENFILENAMEW>() as size_t,
                );
                ofn.lStructSize = ::core::mem::size_of::<OPENFILENAMEW>() as DWORD;
                ofn.hwndOwner = hwnd;
                ofn.lpstrFilter = make_import_file_filter((*data).dwFlags) as LPCWSTR;
                ofn.lpstrFile = ::core::ptr::addr_of_mut!(fileBuf) as *mut WCHAR as LPWSTR;
                ofn.nMaxFile = ARRAY_SIZE!(fileBuf) as DWORD;
                {
                    ofn.Flags = OFN_EXPLORER as DWORD;
                }
                fileBuf[0 as usize] = 0 as WCHAR;
                if GetOpenFileNameW(::core::ptr::addr_of_mut!(ofn)) != 0 {
                    SendMessageW(
                        GetDlgItem(hwnd, (IDC_IMPORT_FILENAME as i32)),
                        WM_SETTEXT,
                        0 as WPARAM,
                        ofn.lpstrFile as LPARAM,
                    );
                }
                free(ofn.lpstrFilter as *mut WCHAR as *mut ::core::ffi::c_void);
                // break;
            }
            _ => {}
        },
        _ => {}
    }
    return ret;
}

unsafe extern "system" fn import_store_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ImportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;

            data = (*page).lParam as *mut ImportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            if (*data).hDestCertStore.is_null() {
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_IMPORT_AUTO_STORE as i32)),
                    BM_CLICK,
                    0,
                    0,
                );
                EnableWindow(GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)), (FALSE) as BOOL);
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_BROWSE_STORE as i32)),
                    (FALSE) as BOOL,
                );
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_SPECIFY_STORE as i32)),
                    (FALSE) as BOOL,
                );
            } else {
                let mut storeTitle: [WCHAR; (MAX_STRING_LEN) as usize] =
                    [0; (MAX_STRING_LEN) as usize];

                SendMessageW(
                    GetDlgItem(hwnd, (IDC_IMPORT_SPECIFY_STORE as i32)),
                    BM_CLICK,
                    0,
                    0,
                );
                EnableWindow(GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)), (TRUE) as BOOL);
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_BROWSE_STORE as i32)),
                    (TRUE) as BOOL,
                );
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_SPECIFY_STORE as i32)),
                    !((*data).dwFlags & CRYPTUI_WIZ_IMPORT_NO_CHANGE_DEST_STORE != 0) as i32,
                );
                LoadStringW(
                    hInstance,
                    IDS_IMPORT_DEST_DETERMINED,
                    storeTitle.as_mut_ptr(),
                    ARRAY_SIZE!(storeTitle) as i32,
                );
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)),
                    WM_SETTEXT,
                    0,
                    storeTitle.as_mut_ptr() as LPARAM,
                );
            }
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                PSN_WIZNEXT => {
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                    if IsDlgButtonChecked(hwnd, (IDC_IMPORT_SPECIFY_STORE as i32)) != 0
                        && (*data).hDestCertStore.is_null()
                    {
                        import_warning(
                            (*data).dwFlags,
                            hwnd,
                            (*data).pwszWizardTitle,
                            (IDS_IMPORT_SELECT_STORE as i32),
                        );
                        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1);
                        ret = 1;
                    }
                }
                _ => {}
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_IMPORT_AUTO_STORE as _ => {
                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                (*data).autoDest = (TRUE as i32);
                EnableWindow(GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)), (FALSE) as BOOL);
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_BROWSE_STORE as i32)),
                    (FALSE) as BOOL,
                );
            }
            __c if __c == IDC_IMPORT_SPECIFY_STORE as _ => {
                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                (*data).autoDest = (FALSE as i32);
                EnableWindow(GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)), (TRUE) as BOOL);
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_IMPORT_BROWSE_STORE as i32)),
                    (TRUE) as BOOL,
                );
            }
            __c if __c == IDC_IMPORT_BROWSE_STORE as _ => {
                let mut enumArgs: CRYPTUI_ENUM_SYSTEM_STORE_ARGS = CRYPTUI_ENUM_SYSTEM_STORE_ARGS {
                    dwFlags: CERT_SYSTEM_STORE_CURRENT_USER,
                    pvSystemStoreLocationPara: core::ptr::null_mut(),
                };
                let mut enumData: CRYPTUI_ENUM_DATA = CRYPTUI_ENUM_DATA {
                    cStores: 0,
                    rghStore: core::ptr::null_mut(),
                    cEnumArgs: 1,
                    rgEnumArgs: core::ptr::addr_of_mut!(enumArgs),
                };
                let mut selectInfo: CRYPTUI_SELECTSTORE_INFO_W = core::mem::zeroed();
                let mut store: HCERTSTORE;

                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                selectInfo.dwSize = core::mem::size_of::<CRYPTUI_SELECTSTORE_INFO_W>() as DWORD;
                selectInfo.parent = hwnd;
                selectInfo.dwFlags = CRYPTUI_ENABLE_SHOW_PHYSICAL_STORE;
                selectInfo.pwszTitle = core::ptr::null_mut();
                selectInfo.pwszText = core::ptr::null_mut();
                selectInfo.pEnumData = core::ptr::addr_of_mut!(enumData);
                selectInfo.pfnSelectedStoreCallback = None;
                store = CryptUIDlgSelectStoreW(core::ptr::addr_of_mut!(selectInfo));
                if !store.is_null() {
                    let mut storeTitle: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];

                    LoadStringW(
                        hInstance,
                        IDS_IMPORT_DEST_DETERMINED,
                        storeTitle.as_mut_ptr(),
                        ARRAY_SIZE!(storeTitle) as i32,
                    );
                    SendMessageW(
                        GetDlgItem(hwnd, (IDC_IMPORT_STORE as i32)),
                        WM_SETTEXT,
                        0,
                        storeTitle.as_mut_ptr() as LPARAM,
                    );
                    (*data).hDestCertStore = store;
                    (*data).freeDest = (TRUE as i32);
                }
            }
            _ => {}
        },
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn show_import_details(lv: HWND, data: *mut ImportWizData) {
    let mut text: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut item: LVITEMW = core::mem::zeroed();
    let mut contentID: core::ffi::c_int;

    item.mask = LVIF_TEXT;
    item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as core::ffi::c_int;
    item.iSubItem = 0;
    LoadStringW(
        hInstance,
        IDS_IMPORT_STORE_SELECTION,
        text.as_mut_ptr(),
        ARRAY_SIZE!(text) as core::ffi::c_int,
    );
    item.pszText = text.as_mut_ptr();
    SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
    item.iSubItem = 1;
    if (*data).autoDest != 0 {
        LoadStringW(
            hInstance,
            IDS_IMPORT_DEST_AUTOMATIC,
            text.as_mut_ptr(),
            ARRAY_SIZE!(text) as core::ffi::c_int,
        );
    } else {
        LoadStringW(
            hInstance,
            IDS_IMPORT_DEST_DETERMINED,
            text.as_mut_ptr(),
            ARRAY_SIZE!(text) as core::ffi::c_int,
        );
    }
    SendMessageW(
        lv,
        LVM_SETITEMTEXTW,
        item.iItem as WPARAM,
        &mut item as *mut _ as LPARAM,
    );
    item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as core::ffi::c_int;
    item.iSubItem = 0;
    LoadStringW(
        hInstance,
        IDS_IMPORT_CONTENT,
        text.as_mut_ptr(),
        ARRAY_SIZE!(text) as core::ffi::c_int,
    );
    SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
    match (*data).contentType {
        CERT_QUERY_CONTENT_CERT | CERT_QUERY_CONTENT_SERIALIZED_CERT => {
            contentID = (IDS_IMPORT_CONTENT_CERT as i32);
        }
        CERT_QUERY_CONTENT_CRL | CERT_QUERY_CONTENT_SERIALIZED_CRL => {
            contentID = (IDS_IMPORT_CONTENT_CRL as i32);
        }
        CERT_QUERY_CONTENT_CTL | CERT_QUERY_CONTENT_SERIALIZED_CTL => {
            contentID = (IDS_IMPORT_CONTENT_CTL as i32);
        }
        CERT_QUERY_CONTENT_PKCS7_SIGNED => {
            contentID = (IDS_IMPORT_CONTENT_CMS as i32);
        }
        CERT_QUERY_CONTENT_FLAG_PFX => {
            contentID = (IDS_IMPORT_CONTENT_PFX as i32);
        }
        _ => {
            contentID = (IDS_IMPORT_CONTENT_STORE as i32);
        }
    }
    LoadStringW(
        hInstance,
        contentID as UINT,
        text.as_mut_ptr(),
        ARRAY_SIZE!(text) as core::ffi::c_int,
    );
    item.iSubItem = 1;
    SendMessageW(
        lv,
        LVM_SETITEMTEXTW,
        item.iItem as WPARAM,
        &mut item as *mut _ as LPARAM,
    );
    if !(*data).fileName.is_null() {
        item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as core::ffi::c_int;
        item.iSubItem = 0;
        LoadStringW(
            hInstance,
            IDS_IMPORT_FILE,
            text.as_mut_ptr(),
            ARRAY_SIZE!(text) as core::ffi::c_int,
        );
        SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
        item.iSubItem = 1;
        item.pszText = (*data).fileName;
        SendMessageW(
            lv,
            LVM_SETITEMTEXTW,
            item.iItem as WPARAM,
            &mut item as *mut _ as LPARAM,
        );
    }
}

unsafe extern "C" fn do_import(
    mut dwFlags: DWORD,
    mut hwndParent: HWND,
    mut pwszWizardTitle: LPCWSTR,
    mut pImportSrc: PCCRYPTUI_WIZ_IMPORT_SRC_INFO,
    mut hDestCertStore: HCERTSTORE,
) -> BOOL {
    let mut ret: BOOL = 0;
    match (*pImportSrc).dwSubjectChoice {
        CRYPTUI_WIZ_IMPORT_SUBJECT_FILE => {
            ret = import_file(
                dwFlags,
                hwndParent,
                pwszWizardTitle,
                (*pImportSrc).__bindgen_anon_1.pwszFileName,
                hDestCertStore,
            );
        }
        CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_CONTEXT => {
            ret = check_context_type(dwFlags, CERT_QUERY_CONTENT_CERT as DWORD);
            if ret != 0 {
                ret = import_cert((*pImportSrc).__bindgen_anon_1.pCertContext, hDestCertStore);
            } else {
                import_warn_type_mismatch(dwFlags, hwndParent, pwszWizardTitle);
            }
        }
        CRYPTUI_WIZ_IMPORT_SUBJECT_CRL_CONTEXT => {
            ret = check_context_type(dwFlags, CERT_QUERY_CONTENT_CRL as DWORD);
            if ret != 0 {
                ret = import_crl((*pImportSrc).__bindgen_anon_1.pCRLContext, hDestCertStore);
            } else {
                import_warn_type_mismatch(dwFlags, hwndParent, pwszWizardTitle);
            }
        }
        CRYPTUI_WIZ_IMPORT_SUBJECT_CTL_CONTEXT => {
            ret = check_context_type(dwFlags, CERT_QUERY_CONTENT_CTL as DWORD);
            if ret != 0 {
                ret = import_ctl((*pImportSrc).__bindgen_anon_1.pCTLContext, hDestCertStore);
            } else {
                import_warn_type_mismatch(dwFlags, hwndParent, pwszWizardTitle);
            }
        }
        CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_STORE => {
            ret = import_store(
                dwFlags,
                hwndParent,
                pwszWizardTitle,
                (*pImportSrc).__bindgen_anon_1.hCertStore,
                hDestCertStore,
            );
        }
        _ => {
            WARN!("unknown source type: %lu\n", (*pImportSrc).dwSubjectChoice);
            SetLastError(E_INVALIDARG as DWORD);
            ret = FALSE as BOOL;
        }
    }
    return ret;
}
unsafe extern "system" fn import_finish_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ImportWizData = core::ptr::null_mut();

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;
            let lv: HWND = GetDlgItem(hwnd, (IDC_IMPORT_SETTINGS as i32));
            let mut rc: RECT = core::mem::zeroed::<RECT>();
            let mut column: LVCOLUMNW = core::mem::zeroed::<LVCOLUMNW>();

            data = (*page).lParam as *mut ImportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            SendMessageW(
                GetDlgItem(hwnd, (IDC_IMPORT_TITLE as i32)),
                WM_SETFONT,
                (*data).titleFont as WPARAM,
                (TRUE) as LPARAM,
            );
            GetWindowRect(lv, core::ptr::addr_of_mut!(rc));
            column.mask = LVCF_WIDTH;
            column.cx = (rc.right - rc.left) / 2 - 2;
            SendMessageW(
                lv,
                LVM_INSERTCOLUMNW,
                0,
                core::ptr::addr_of_mut!(column) as LPARAM,
            );
            SendMessageW(
                lv,
                LVM_INSERTCOLUMNW,
                1,
                core::ptr::addr_of_mut!(column) as LPARAM,
            );
            show_import_details(lv, data);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    let lv: HWND = GetDlgItem(hwnd, (IDC_IMPORT_SETTINGS as i32));

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                    SendMessageW(lv, LVM_DELETEALLITEMS, 0, 0);
                    show_import_details(lv, data);
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0,
                        (PSWIZB_BACK | PSWIZB_FINISH) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                PSN_WIZFINISH => {
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ImportWizData;
                    (*data).success = do_import(
                        (*data).dwFlags,
                        hwnd,
                        (*data).pwszWizardTitle,
                        core::ptr::addr_of_mut!((*data).importSrc) as PCCRYPTUI_WIZ_IMPORT_SRC_INFO,
                        (*data).hDestCertStore,
                    );
                    if (*data).success != 0 {
                        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let mut message: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let mut pTitle: LPCWSTR;

                        if !(*data).pwszWizardTitle.is_null() {
                            pTitle = (*data).pwszWizardTitle;
                        } else {
                            LoadStringW(
                                hInstance,
                                IDS_IMPORT_WIZARD,
                                title.as_mut_ptr(),
                                (ARRAY_SIZE!(title)) as i32,
                            );
                            pTitle = title.as_ptr();
                        }
                        LoadStringW(
                            hInstance,
                            IDS_IMPORT_SUCCEEDED,
                            message.as_mut_ptr(),
                            (ARRAY_SIZE!(message)) as i32,
                        );
                        MessageBoxW(hwnd, message.as_ptr(), pTitle, MB_OK);
                    } else {
                        import_warning(
                            (*data).dwFlags,
                            hwnd,
                            (*data).pwszWizardTitle,
                            (IDS_IMPORT_FAILED as i32),
                        );
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn show_import_ui(
    mut dwFlags: DWORD,
    mut hwndParent: HWND,
    mut pwszWizardTitle: LPCWSTR,
    mut pImportSrc: PCCRYPTUI_WIZ_IMPORT_SRC_INFO,
    mut hDestCertStore: HCERTSTORE,
) -> BOOL {
    let mut hdr: PROPSHEETHEADERW = core::mem::zeroed();
    let mut pages: [PROPSHEETPAGEW; 4] = core::mem::zeroed();
    let mut data: ImportWizData = core::mem::zeroed();
    let mut nPages: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

    data.dwFlags = dwFlags;
    data.pwszWizardTitle = pwszWizardTitle;
    if !pImportSrc.is_null() {
        memcpy(
            core::ptr::addr_of_mut!(data.importSrc) as *mut ::core::ffi::c_void,
            pImportSrc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<CRYPTUI_WIZ_IMPORT_SRC_INFO>() as size_t,
        );
        data.fileName = (*pImportSrc).__bindgen_anon_1.pwszFileName as LPWSTR;
    } else {
        memset(
            core::ptr::addr_of_mut!(data.importSrc) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<CRYPTUI_WIZ_IMPORT_SRC_INFO>() as size_t,
        );
        data.fileName = core::ptr::null_mut::<WCHAR>();
    }
    data.freeSource = FALSE as BOOL;
    data.hDestCertStore = hDestCertStore;
    data.freeDest = FALSE as BOOL;
    data.autoDest = TRUE as BOOL;
    data.success = TRUE as BOOL;

    memset(
        core::ptr::addr_of_mut!(pages) as *mut PROPSHEETPAGEW as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<[PROPSHEETPAGEW; 4]>() as size_t,
    );

    pages[nPages as usize].dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate =
        MAKEINTRESOURCEW!(IDD_IMPORT_WELCOME) as LPCWSTR;
    pages[nPages as usize].pfnDlgProc = Some(import_welcome_dlg_proc);
    pages[nPages as usize].dwFlags = PSP_HIDEHEADER as DWORD;
    pages[nPages as usize].lParam = core::ptr::addr_of_mut!(data) as LPARAM;
    nPages += 1;

    if pImportSrc.is_null()
        || (*pImportSrc).dwSubjectChoice == CRYPTUI_WIZ_IMPORT_SUBJECT_FILE as DWORD
    {
        pages[nPages as usize].dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
        pages[nPages as usize].hInstance = hInstance;
        pages[nPages as usize].__bindgen_anon_1.pszTemplate =
            MAKEINTRESOURCEW!(IDD_IMPORT_FILE) as LPCWSTR;
        pages[nPages as usize].pfnDlgProc = Some(import_file_dlg_proc);
        pages[nPages as usize].dwFlags =
            (PSP_USEHEADERTITLE as DWORD | PSP_USEHEADERSUBTITLE as DWORD) as DWORD;
        pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_IMPORT_FILE_TITLE) as LPCWSTR;
        pages[nPages as usize].pszHeaderSubTitle =
            MAKEINTRESOURCEW!(IDS_IMPORT_FILE_SUBTITLE) as LPCWSTR;
        pages[nPages as usize].lParam = core::ptr::addr_of_mut!(data) as LPARAM;
        nPages += 1;
    } else {
        match (*pImportSrc).dwSubjectChoice {
            CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_CONTEXT => {
                data.contentType = CERT_QUERY_CONTENT_CERT as DWORD;
            }
            CRYPTUI_WIZ_IMPORT_SUBJECT_CRL_CONTEXT => {
                data.contentType = CERT_QUERY_CONTENT_CRL as DWORD;
            }
            CRYPTUI_WIZ_IMPORT_SUBJECT_CTL_CONTEXT => {
                data.contentType = CERT_QUERY_CONTENT_CTL as DWORD;
            }
            CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_STORE => {
                data.contentType = CERT_QUERY_CONTENT_SERIALIZED_STORE as DWORD;
            }
            _ => {}
        }
    }

    pages[nPages as usize].dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate =
        MAKEINTRESOURCEW!(IDD_IMPORT_STORE) as LPCWSTR;
    pages[nPages as usize].pfnDlgProc = Some(import_store_dlg_proc);
    pages[nPages as usize].dwFlags =
        (PSP_USEHEADERTITLE as DWORD | PSP_USEHEADERSUBTITLE as DWORD) as DWORD;
    pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_IMPORT_STORE_TITLE) as LPCWSTR;
    pages[nPages as usize].pszHeaderSubTitle =
        MAKEINTRESOURCEW!(IDS_IMPORT_STORE_SUBTITLE) as LPCWSTR;
    pages[nPages as usize].lParam = core::ptr::addr_of_mut!(data) as LPARAM;
    nPages += 1;

    pages[nPages as usize].dwSize = core::mem::size_of::<PROPSHEETPAGEW>() as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate =
        MAKEINTRESOURCEW!(IDD_IMPORT_FINISH) as LPCWSTR;
    pages[nPages as usize].pfnDlgProc = Some(import_finish_dlg_proc);
    pages[nPages as usize].dwFlags = PSP_HIDEHEADER as DWORD;
    pages[nPages as usize].lParam = core::ptr::addr_of_mut!(data) as LPARAM;
    nPages += 1;

    memset(
        core::ptr::addr_of_mut!(hdr) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PROPSHEETHEADERW>() as size_t,
    );
    hdr.dwSize = ::core::mem::size_of::<PROPSHEETHEADERW>() as DWORD;
    hdr.hwndParent = hwndParent;
    hdr.dwFlags = (PSH_PROPSHEETPAGE as DWORD
        | PSH_WIZARD97_NEW as DWORD
        | PSH_HEADER as DWORD
        | PSH_WATERMARK as DWORD) as DWORD;
    hdr.hInstance = hInstance;
    if !pwszWizardTitle.is_null() {
        hdr.pszCaption = pwszWizardTitle;
    } else {
        hdr.pszCaption = MAKEINTRESOURCEW!(IDS_IMPORT_WIZARD) as LPCWSTR;
    }
    hdr.__bindgen_anon_3.ppsp =
        core::ptr::addr_of_mut!(pages) as *mut PROPSHEETPAGEW as LPCPROPSHEETPAGEW;
    hdr.nPages = nPages as UINT;
    hdr.__bindgen_anon_4.pszbmWatermark = MAKEINTRESOURCEW!(IDB_CERT_WATERMARK) as LPCWSTR;
    hdr.__bindgen_anon_5.pszbmHeader = MAKEINTRESOURCEW!(IDB_CERT_HEADER) as LPCWSTR;
    PropertySheetW(core::ptr::addr_of_mut!(hdr) as LPCPROPSHEETHEADERW);
    if data.fileName != data.importSrc.__bindgen_anon_1.pwszFileName as LPWSTR {
        free(data.fileName as *mut ::core::ffi::c_void);
    }
    if data.freeSource != 0
        && data.importSrc.dwSubjectChoice == CRYPTUI_WIZ_IMPORT_SUBJECT_CERT_STORE as DWORD
    {
        CertCloseStore(data.importSrc.__bindgen_anon_1.hCertStore, 0 as DWORD);
    }
    DeleteObject(data.titleFont as HGDIOBJ);
    return data.success;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIWizImport(
    dwFlags: DWORD,
    hwndParent: HWND,
    pwszWizardTitle: LPCWSTR,
    pImportSrc: PCCRYPTUI_WIZ_IMPORT_SRC_INFO,
    hDestCertStore: HCERTSTORE,
) -> BOOL {
    let mut ret: BOOL;

    if !pImportSrc.is_null()
        && (*pImportSrc).dwSize as usize != core::mem::size_of::<CRYPTUI_WIZ_IMPORT_SRC_INFO>()
    {
        SetLastError(E_INVALIDARG as DWORD);
        return (FALSE) as BOOL;
    }

    if !((dwFlags & CRYPTUI_WIZ_NO_UI as DWORD) != 0) {
        ret = show_import_ui(
            dwFlags,
            hwndParent,
            pwszWizardTitle,
            pImportSrc,
            hDestCertStore,
        );
    } else if !pImportSrc.is_null() {
        ret = do_import(
            dwFlags,
            hwndParent,
            pwszWizardTitle,
            pImportSrc,
            hDestCertStore,
        );
    } else {
        /* Can't have no UI without specifying source */
        SetLastError(E_INVALIDARG as DWORD);
        ret = (FALSE) as BOOL;
    }

    return ret;
}

unsafe extern "system" fn export_welcome_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;

    match msg {
        WM_INITDIALOG => {
            let mut data: *mut ExportWizData;
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;
            let mut fontFace: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
            let hDC: HDC = GetDC(hwnd);
            let mut height: core::ffi::c_int;

            data = (*page).lParam as *mut ExportWizData;
            LoadStringW(
                hInstance,
                IDS_WIZARD_TITLE_FONT,
                fontFace.as_mut_ptr(),
                (ARRAY_SIZE!(fontFace)) as i32,
            );
            height = -MulDiv(12, GetDeviceCaps(hDC, (LOGPIXELSY as i32)), 72);
            (*data).titleFont = CreateFontW(
                height,
                0,
                0,
                0,
                (FW_BOLD as i32),
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                DEFAULT_QUALITY,
                DEFAULT_PITCH | FF_DONTCARE,
                fontFace.as_mut_ptr(),
            );
            SendMessageW(
                GetDlgItem(hwnd, (IDC_EXPORT_TITLE as i32)),
                WM_SETFONT,
                (*data).titleFont as WPARAM,
                (TRUE) as LPARAM,
            );
            ReleaseDC(hwnd, hDC);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0,
                        (PSWIZB_NEXT) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn export_get_private_key_info(cert: PCCERT_CONTEXT) -> PCRYPT_KEY_PROV_INFO {
    let mut info: PCRYPT_KEY_PROV_INFO = core::ptr::null_mut();
    let mut size: DWORD = 0;
    if CertGetCertificateContextProperty(
        cert,
        CERT_KEY_PROV_INFO_PROP_ID,
        core::ptr::null_mut(),
        &mut size,
    ) != 0
    {
        info = malloc(size as usize) as PCRYPT_KEY_PROV_INFO;
        if !info.is_null() {
            if CertGetCertificateContextProperty(
                cert,
                CERT_KEY_PROV_INFO_PROP_ID,
                info as LPVOID,
                &mut size,
            ) == 0
            {
                free(info as *mut core::ffi::c_void);
                info = core::ptr::null_mut();
            }
        }
    }
    info
}

unsafe extern "C" fn export_acquire_private_key(
    info: *const CRYPT_KEY_PROV_INFO,
    phProv: *mut HCRYPTPROV,
) -> BOOL {
    let mut ret: BOOL;

    ret = CryptAcquireContextW(
        phProv,
        (*info).pwszContainerName as LPCWSTR,
        (*info).pwszProvName as LPCWSTR,
        (*info).dwProvType,
        0 as DWORD,
    );
    if ret != 0 {
        let mut i: DWORD;

        i = 0 as DWORD;
        while i < (*info).cProvParam {
            CryptSetProvParam(
                *phProv,
                (*(*info).rgProvParam.offset(i as isize)).dwParam,
                (*(*info).rgProvParam.offset(i as isize)).pbData,
                (*(*info).rgProvParam.offset(i as isize)).dwFlags,
            );
            i = i.wrapping_add(1);
        }
    }
    return ret;
}

unsafe extern "C" fn export_is_key_exportable(mut hProv: HCRYPTPROV, mut keySpec: DWORD) -> BOOL {
    let mut ret: BOOL;
    let mut key: HCRYPTKEY = 0;

    ret = CryptGetUserKey(hProv, keySpec, &raw mut key);
    if ret != 0 {
        let mut permissions: DWORD = 0;
        let mut size: DWORD = ::core::mem::size_of::<DWORD>() as DWORD;

        ret = CryptGetKeyParam(
            key,
            KP_PERMISSIONS,
            &raw mut permissions as *mut BYTE,
            &raw mut size,
            0,
        );
        if ret != 0 && permissions & CRYPT_EXPORT == 0 {
            ret = (FALSE) as BOOL;
        }
        CryptDestroyKey(key);
    }
    return ret;
}
unsafe extern "system" fn export_private_key_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ExportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;
            let mut info: PCRYPT_KEY_PROV_INFO;
            let mut hProv: HCRYPTPROV = 0;
            let mut errorID: ::core::ffi::c_int = 0;

            data = (*page).lParam as *mut ExportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            /* Get enough information about a key to see whether it's exportable.
             */
            info = export_get_private_key_info((*data).exportInfo.__bindgen_anon_1.pCertContext);
            if info.is_null() {
                errorID = (IDS_EXPORT_PRIVATE_KEY_UNAVAILABLE as i32);
            } else if export_acquire_private_key(info as *const CRYPT_KEY_PROV_INFO, &raw mut hProv)
                == 0
            {
                errorID = (IDS_EXPORT_PRIVATE_KEY_UNAVAILABLE as i32);
            } else if export_is_key_exportable(hProv, (*info).dwKeySpec) == 0 {
                errorID = (IDS_EXPORT_PRIVATE_KEY_NON_EXPORTABLE as i32);
            }

            if errorID != 0 {
                let mut error: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];

                LoadStringW(
                    hInstance,
                    errorID as UINT,
                    &raw mut error as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_int,
                );
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_EXPORT_PRIVATE_KEY_UNAVAILABLE as i32)),
                    WM_SETTEXT,
                    0 as WPARAM,
                    &raw mut error as *mut WCHAR as LPARAM,
                );
                EnableWindow(
                    GetDlgItem(hwnd, (IDC_EXPORT_PRIVATE_KEY_YES as i32)),
                    (FALSE) as BOOL,
                );
            } else {
                (*data).keyProvInfo = info;
            }
            if hProv != 0 {
                CryptReleaseContext(hProv, 0);
            }
            SendMessageW(
                GetDlgItem(hwnd, (IDC_EXPORT_PRIVATE_KEY_NO as i32)),
                BM_CLICK,
                0 as WPARAM,
                0 as LPARAM,
            );
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0 as WPARAM,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                PSN_WIZNEXT => {
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    if IsDlgButtonChecked(hwnd, (IDC_EXPORT_PRIVATE_KEY_NO as i32)) != 0 {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_DER;
                        (*data).contextInfo.fExportPrivateKeys = (FALSE as i32);
                    } else {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_PFX;
                        (*data).contextInfo.fExportPrivateKeys = (TRUE as i32);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn export_info_has_private_key(
    mut pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    if (*pExportInfo).dwSubjectChoice == CRYPTUI_WIZ_EXPORT_CERT_CONTEXT {
        let mut size: DWORD = core::mem::zeroed();

        /* If there's a CRYPT_KEY_PROV_INFO set for this cert, assume the
         * cert has a private key.
         */
        if CertGetCertificateContextProperty(
            (*pExportInfo).__bindgen_anon_1.pCertContext,
            CERT_KEY_PROV_INFO_PROP_ID,
            core::ptr::null_mut(),
            &raw mut size,
        ) != 0
        {
            ret = (TRUE) as BOOL;
        }
    }
    return ret;
}

unsafe extern "C" fn export_format_enable_controls(hwnd: HWND, data: *const ExportWizData) {
    let mut defaultFormatID: core::ffi::c_int;
    match (*data).contextInfo.dwExportFormat {
        CRYPTUI_WIZ_EXPORT_FORMAT_BASE64 => {
            defaultFormatID = (IDC_EXPORT_FORMAT_BASE64 as i32);
        }
        CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 => {
            defaultFormatID = (IDC_EXPORT_FORMAT_CMS as i32);
        }
        CRYPTUI_WIZ_EXPORT_FORMAT_PFX => {
            defaultFormatID = (IDC_EXPORT_FORMAT_PFX as i32);
        }
        _ => {
            defaultFormatID = (IDC_EXPORT_FORMAT_DER as i32);
        }
    }
    SendMessageW(
        GetDlgItem(hwnd, defaultFormatID),
        BM_CLICK as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
    if defaultFormatID == IDC_EXPORT_FORMAT_PFX as i32 {
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_DER as i32)),
            (FALSE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_BASE64 as i32)),
            (FALSE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_CMS as i32)),
            (FALSE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_PFX as i32)),
            (TRUE) as BOOL,
        );
    } else {
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_DER as i32)),
            (TRUE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_BASE64 as i32)),
            (TRUE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_CMS as i32)),
            (TRUE) as BOOL,
        );
        EnableWindow(
            GetDlgItem(hwnd, (IDC_EXPORT_FORMAT_PFX as i32)),
            (FALSE) as BOOL,
        );
    }
}
unsafe extern "system" fn export_format_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ExportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;

            data = (*page).lParam as *mut ExportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            export_format_enable_controls(hwnd, data);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    export_format_enable_controls(hwnd, data);
                    ret = (TRUE) as INT_PTR;
                }
                PSN_WIZNEXT => {
                    let mut skipPasswordPage: BOOL = (TRUE) as BOOL;

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    if IsDlgButtonChecked(hwnd, (IDC_EXPORT_FORMAT_DER as i32)) != 0 {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_DER;
                    } else if IsDlgButtonChecked(hwnd, (IDC_EXPORT_FORMAT_BASE64 as i32)) != 0 {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_BASE64;
                    } else if IsDlgButtonChecked(hwnd, (IDC_EXPORT_FORMAT_CMS as i32)) != 0 {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7;
                        if IsDlgButtonChecked(hwnd, (IDC_EXPORT_CMS_INCLUDE_CHAIN as i32)) != 0 {
                            (*data).contextInfo.fExportChain =
                                (CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 as i32);
                        }
                    } else {
                        (*data).contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_PFX;
                        if IsDlgButtonChecked(hwnd, (IDC_EXPORT_PFX_INCLUDE_CHAIN as i32)) != 0 {
                            (*data).contextInfo.fExportChain = (TRUE as i32);
                        }
                        if IsDlgButtonChecked(hwnd, (IDC_EXPORT_PFX_STRONG_ENCRYPTION as i32)) != 0
                        {
                            (*data).contextInfo.fStrongEncryption = (TRUE as i32);
                        }
                        if IsDlgButtonChecked(hwnd, (IDC_EXPORT_PFX_DELETE_PRIVATE_KEY as i32)) != 0
                        {
                            (*data).deleteKeys = (TRUE as i32);
                        }
                        skipPasswordPage = (FALSE) as BOOL;
                    }
                    SetWindowLongPtrW(
                        hwnd,
                        DWLP_MSGRESULT,
                        if skipPasswordPage != 0 {
                            IDD_EXPORT_FILE as LONG_PTR
                        } else {
                            0
                        },
                    );
                    ret = 1;
                }
                _ => {}
            }
        }
        WM_COMMAND => match (HIWORD!(wp)) as u32 {
            BN_CLICKED => match (LOWORD!(wp)) as u32 {
                IDC_EXPORT_FORMAT_DER | IDC_EXPORT_FORMAT_BASE64 => {
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_CMS_INCLUDE_CHAIN as i32)),
                        (FALSE) as BOOL,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_INCLUDE_CHAIN as i32)),
                        (FALSE) as BOOL,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_STRONG_ENCRYPTION as i32)),
                        (FALSE) as BOOL,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_DELETE_PRIVATE_KEY as i32)),
                        (FALSE) as BOOL,
                    );
                }
                IDC_EXPORT_FORMAT_CMS => {
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_CMS_INCLUDE_CHAIN as i32)),
                        (TRUE) as BOOL,
                    );
                }
                IDC_EXPORT_FORMAT_PFX => {
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_INCLUDE_CHAIN as i32)),
                        (TRUE) as BOOL,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_STRONG_ENCRYPTION as i32)),
                        (TRUE) as BOOL,
                    );
                    EnableWindow(
                        GetDlgItem(hwnd, (IDC_EXPORT_PFX_DELETE_PRIVATE_KEY as i32)),
                        (TRUE) as BOOL,
                    );
                }
                _ => {}
            },
            _ => {}
        },
        _ => {}
    }
    ret
}

unsafe extern "C" fn export_password_mismatch(hwnd: HWND, data: *const ExportWizData) {
    let mut title: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut error: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut pTitle: LPCWSTR;

    if !(*data).pwszWizardTitle.is_null() {
        pTitle = (*data).pwszWizardTitle;
    } else {
        LoadStringW(
            hInstance,
            IDS_EXPORT_WIZARD,
            title.as_mut_ptr(),
            (ARRAY_SIZE!(title)) as i32,
        );
        pTitle = title.as_ptr();
    }
    LoadStringW(
        hInstance,
        IDS_EXPORT_PASSWORD_MISMATCH,
        error.as_mut_ptr(),
        (ARRAY_SIZE!(error)) as i32,
    );
    MessageBoxW(hwnd, error.as_ptr(), pTitle, MB_ICONERROR | MB_OK);
    SetFocus(GetDlgItem(hwnd, (IDC_EXPORT_PASSWORD as i32)));
}

unsafe extern "system" fn export_password_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ExportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;

            data = (*page).lParam as *mut ExportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0 as WPARAM,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                PSN_WIZNEXT => {
                    let passwordEdit: HWND = GetDlgItem(hwnd, (IDC_EXPORT_PASSWORD as i32));
                    let passwordConfirmEdit: HWND =
                        GetDlgItem(hwnd, (IDC_EXPORT_PASSWORD_CONFIRM as i32));
                    let passwordLen: DWORD =
                        SendMessageW(passwordEdit, WM_GETTEXTLENGTH, 0 as WPARAM, 0 as LPARAM)
                            as DWORD;
                    let passwordConfirmLen: DWORD = SendMessageW(
                        passwordConfirmEdit,
                        WM_GETTEXTLENGTH,
                        0 as WPARAM,
                        0 as LPARAM,
                    ) as DWORD;

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    if passwordLen == 0 && passwordConfirmLen == 0 {
                        (*data).contextInfo.pwszPassword = core::ptr::null_mut();
                    } else if passwordLen != passwordConfirmLen {
                        export_password_mismatch(hwnd, data);
                        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1 as LPARAM);
                        ret = 1;
                    } else {
                        let password: *mut WCHAR =
                            malloc((passwordLen as usize + 1) * core::mem::size_of::<WCHAR>())
                                as *mut WCHAR;
                        let passwordConfirm: *mut WCHAR = malloc(
                            (passwordConfirmLen as usize + 1) * core::mem::size_of::<WCHAR>(),
                        ) as *mut WCHAR;
                        let mut freePassword: BOOL = (TRUE) as BOOL;

                        if !password.is_null() && !passwordConfirm.is_null() {
                            SendMessageW(
                                passwordEdit,
                                WM_GETTEXT,
                                (passwordLen + 1) as WPARAM,
                                password as LPARAM,
                            );
                            SendMessageW(
                                passwordConfirmEdit,
                                WM_GETTEXT,
                                (passwordConfirmLen + 1) as WPARAM,
                                passwordConfirm as LPARAM,
                            );
                            if lstrcmpW(password, passwordConfirm) != 0 {
                                export_password_mismatch(hwnd, data);
                                SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1 as LPARAM);
                                ret = 1;
                            } else {
                                (*data).contextInfo.pwszPassword = password;
                                freePassword = (FALSE) as BOOL;
                                (*data).freePassword = (TRUE as i32);
                            }
                        }
                        if freePassword != 0 {
                            free(password as *mut core::ffi::c_void);
                        }
                        free(passwordConfirm as *mut core::ffi::c_void);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn export_append_extension(
    data: *const ExportWizData,
    mut fileName: LPWSTR,
) -> LPWSTR {
    static cer: [u16; 5] = [0x002Eu16, 0x0063, 0x0065, 0x0072, 0x0000];
    static crl: [u16; 5] = [0x002Eu16, 0x0063, 0x0072, 0x006C, 0x0000];
    static ctl: [u16; 5] = [0x002Eu16, 0x0063, 0x0074, 0x006C, 0x0000];
    static p7b: [u16; 5] = [0x002Eu16, 0x0070, 0x0037, 0x0062, 0x0000];
    static pfx: [u16; 5] = [0x002Eu16, 0x0070, 0x0066, 0x0078, 0x0000];
    static sst: [u16; 5] = [0x002Eu16, 0x0073, 0x0073, 0x0074, 0x0000];
    let mut extension: LPCWSTR = core::ptr::null();
    let mut dot: LPWSTR = core::ptr::null_mut();
    let mut appendExtension: BOOL;

    match (*data).contextInfo.dwExportFormat {
        CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 => {
            extension = p7b.as_ptr();
        }
        CRYPTUI_WIZ_EXPORT_FORMAT_PFX => {
            extension = pfx.as_ptr();
        }
        _ => match (*data).exportInfo.dwSubjectChoice {
            CRYPTUI_WIZ_EXPORT_CRL_CONTEXT => {
                extension = crl.as_ptr();
            }
            CRYPTUI_WIZ_EXPORT_CTL_CONTEXT => {
                extension = ctl.as_ptr();
            }
            CRYPTUI_WIZ_EXPORT_CERT_STORE => {
                extension = sst.as_ptr();
            }
            _ => {
                extension = cer.as_ptr();
            }
        },
    }
    dot = wcsrchr(fileName, '.' as u16) as *mut WCHAR;
    if !dot.is_null() {
        appendExtension = (wcsicmp(dot, extension) != 0) as BOOL;
    } else {
        appendExtension = TRUE as BOOL;
    }
    if appendExtension != 0 {
        fileName = realloc(
            fileName as *mut core::ffi::c_void,
            (wcslen(fileName) + wcslen(extension) + 1) * core::mem::size_of::<WCHAR>(),
        ) as LPWSTR;
        if !fileName.is_null() {
            lstrcatW(fileName, extension);
        }
    }
    return fileName;
}

unsafe extern "C" fn export_validate_filename(
    mut hwnd: HWND,
    mut data: *mut ExportWizData,
    mut fileName: LPCWSTR,
) -> BOOL {
    let mut file: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut tryCreate: BOOL = (TRUE) as BOOL;
    let mut forceCreate: BOOL = (FALSE) as BOOL;
    let mut ret: BOOL = (FALSE) as BOOL;

    file = CreateFileW(
        fileName,
        GENERIC_WRITE as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING as DWORD,
        0 as DWORD,
        NULL,
    );
    if file != INVALID_HANDLE_VALUE {
        let mut warning: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
        let mut pTitle: LPCWSTR = ::core::ptr::null::<WCHAR>();

        if !(*data).pwszWizardTitle.is_null() {
            pTitle = (*data).pwszWizardTitle;
        } else {
            LoadStringW(
                hInstance,
                IDS_EXPORT_WIZARD as UINT,
                &raw mut title as LPWSTR,
                (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            );
            pTitle = &raw mut title as *mut WCHAR as LPCWSTR;
        }
        LoadStringW(
            hInstance,
            IDS_EXPORT_FILE_EXISTS as UINT,
            &raw mut warning as LPWSTR,
            (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_int,
        );
        if MessageBoxW(
            hwnd,
            &raw mut warning as *mut WCHAR as LPCWSTR,
            pTitle,
            MB_YESNO as UINT,
        ) == (IDYES as i32)
        {
            forceCreate = TRUE as BOOL;
        } else {
            tryCreate = FALSE as BOOL;
        }
        CloseHandle(file);
    }
    if tryCreate != 0 {
        file = CreateFileW(
            fileName,
            GENERIC_WRITE as DWORD,
            (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            (if forceCreate != 0 {
                CREATE_ALWAYS
            } else {
                CREATE_NEW
            }) as DWORD,
            0 as DWORD,
            NULL,
        );
        if file != INVALID_HANDLE_VALUE {
            (*data).file = file;
            ret = TRUE as BOOL;
        } else {
            let mut title_0: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
            let mut error: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
            let mut pTitle_0: LPCWSTR = ::core::ptr::null::<WCHAR>();
            let mut msgBuf: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            let mut fullError: LPWSTR = ::core::ptr::null_mut::<WCHAR>();

            if !(*data).pwszWizardTitle.is_null() {
                pTitle_0 = (*data).pwszWizardTitle;
            } else {
                LoadStringW(
                    hInstance,
                    IDS_EXPORT_WIZARD as UINT,
                    &raw mut title_0 as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_int,
                );
                pTitle_0 = &raw mut title_0 as *mut WCHAR as LPCWSTR;
            }
            LoadStringW(
                hInstance,
                IDS_IMPORT_OPEN_FAILED as UINT,
                &raw mut error as LPWSTR,
                (::core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            );
            FormatMessageW(
                (FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM) as DWORD,
                ::core::ptr::null::<::core::ffi::c_void>(),
                GetLastError(),
                0 as DWORD,
                &raw mut msgBuf as LPWSTR,
                0 as DWORD,
                ::core::ptr::null_mut::<va_list>(),
            );
            fullError = malloc(
                ((wcslen(&raw mut error as *mut WCHAR) as size_t)
                    .wrapping_add(wcslen(fileName as *const wchar_t) as size_t)
                    .wrapping_add(wcslen(msgBuf as *const wchar_t) as size_t)
                    .wrapping_add(3 as size_t))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
            if !fullError.is_null() {
                let mut ptr: LPWSTR = fullError;

                lstrcpyW(ptr, &raw mut error as *mut WCHAR as LPCWSTR);
                ptr = ptr.offset(lstrlenW(&raw mut error as *mut WCHAR as LPCWSTR) as isize);
                lstrcpyW(ptr, fileName);
                ptr = ptr.offset(lstrlenW(fileName) as isize);
                let fresh28 = ptr;
                ptr = ptr.offset(1);
                *fresh28 = ':' as i32 as WCHAR;
                let fresh29 = ptr;
                ptr = ptr.offset(1);
                *fresh29 = '\n' as i32 as WCHAR;
                lstrcpyW(ptr, msgBuf as LPCWSTR);
                MessageBoxW(
                    hwnd,
                    fullError as LPCWSTR,
                    pTitle_0,
                    (MB_ICONERROR | MB_OK) as UINT,
                );
                free(fullError as *mut ::core::ffi::c_void);
            }
            LocalFree(msgBuf as HLOCAL);
        }
    }
    return ret;
}

unsafe extern "C" fn make_export_file_filter(
    exportFormat: DWORD,
    subjectChoice: DWORD,
) -> *mut WCHAR {
    let mut baseLen: c_int = 0;
    let mut allLen: c_int = 0;
    let mut totalLen: c_int = 2;
    let mut baseID: c_int = 0;
    let mut filter: LPWSTR = core::ptr::null_mut();
    let mut baseFilter: LPWSTR = core::ptr::null_mut();
    let mut all: LPWSTR = core::ptr::null_mut();
    let mut filterStr: LPCWSTR = core::ptr::null();

    match exportFormat {
        CRYPTUI_WIZ_EXPORT_FORMAT_BASE64 => {
            baseID = (IDS_EXPORT_FILTER_BASE64_CERT as i32);
            filterStr = core::ptr::addr_of!(export_filter_cert) as LPCWSTR;
        }
        CRYPTUI_WIZ_EXPORT_FORMAT_PFX => {
            baseID = (IDS_EXPORT_FILTER_PFX as i32);
            filterStr = core::ptr::addr_of!(export_filter_pfx) as LPCWSTR;
        }
        CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 => {
            baseID = (IDS_EXPORT_FILTER_CMS as i32);
            filterStr = core::ptr::addr_of!(export_filter_cms) as LPCWSTR;
        }
        _ => match subjectChoice {
            CRYPTUI_WIZ_EXPORT_CRL_CONTEXT => {
                baseID = (IDS_EXPORT_FILTER_CRL as i32);
                filterStr = core::ptr::addr_of!(export_filter_crl) as LPCWSTR;
            }
            CRYPTUI_WIZ_EXPORT_CTL_CONTEXT => {
                baseID = (IDS_EXPORT_FILTER_CTL as i32);
                filterStr = core::ptr::addr_of!(export_filter_ctl) as LPCWSTR;
            }
            CRYPTUI_WIZ_EXPORT_CERT_STORE => {
                baseID = (IDS_EXPORT_FILTER_SERIALIZED_CERT_STORE as i32);
                filterStr = core::ptr::addr_of!(export_filter_sst) as LPCWSTR;
            }
            _ => {
                baseID = (IDS_EXPORT_FILTER_CERT as i32);
                filterStr = core::ptr::addr_of!(export_filter_cert) as LPCWSTR;
            }
        },
    }

    baseLen = LoadStringW(
        hInstance,
        baseID as UINT,
        &mut baseFilter as *mut LPWSTR as LPWSTR,
        0,
    );
    totalLen += baseLen + lstrlenW(filterStr) + 2;
    allLen = LoadStringW(
        hInstance,
        IDS_IMPORT_FILTER_ALL as UINT,
        &mut all as *mut LPWSTR as LPWSTR,
        0,
    );
    totalLen += allLen + lstrlenW(core::ptr::addr_of!(filter_all) as LPCWSTR) + 2;

    filter = malloc((totalLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
        as LPWSTR;
    if !filter.is_null() {
        let mut ptr: LPWSTR;

        ptr = filter;
        memcpy(
            ptr as *mut c_void,
            baseFilter as *const c_void,
            (baseLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        ptr = ptr.offset(baseLen as isize);
        let fresh0 = ptr;
        ptr = ptr.offset(1);
        *fresh0 = 0 as WCHAR;
        lstrcpyW(ptr, filterStr);
        ptr = ptr.offset((lstrlenW(filterStr) + 1) as isize);
        memcpy(
            ptr as *mut c_void,
            all as *const c_void,
            (allLen as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        ptr = ptr.offset(allLen as isize);
        let fresh1 = ptr;
        ptr = ptr.offset(1);
        *fresh1 = 0 as WCHAR;
        lstrcpyW(ptr, core::ptr::addr_of!(filter_all) as LPCWSTR);
        ptr = ptr.offset((lstrlenW(core::ptr::addr_of!(filter_all) as LPCWSTR) + 1) as isize);
        let fresh2 = ptr;
        ptr = ptr.offset(1);
        *fresh2 = 0 as WCHAR;
    }
    filter
}
unsafe extern "system" fn export_file_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0;
    let mut data: *mut ExportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;

            data = (*page).lParam as *mut ExportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            if !(*data).exportInfo.pwszExportFileName.is_null() {
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_EXPORT_FILENAME as i32)),
                    WM_SETTEXT,
                    0,
                    (*data).exportInfo.pwszExportFileName as LPARAM,
                );
            }
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_WIZBACK => {
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    if (*data).contextInfo.dwExportFormat != CRYPTUI_WIZ_EXPORT_FORMAT_PFX {
                        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, (IDD_EXPORT_FORMAT) as LONG_PTR);
                        ret = 1;
                    }
                }
                PSN_WIZNEXT => {
                    let fileNameEdit: HWND = GetDlgItem(hwnd, (IDC_EXPORT_FILENAME as i32));
                    let len: DWORD = SendMessageW(fileNameEdit, WM_GETTEXTLENGTH, 0, 0) as DWORD;

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    if len == 0 {
                        let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let mut error: [WCHAR; (MAX_STRING_LEN) as usize] =
                            [0; (MAX_STRING_LEN) as usize];
                        let pTitle: LPCWSTR;

                        if !(*data).pwszWizardTitle.is_null() {
                            pTitle = (*data).pwszWizardTitle;
                        } else {
                            LoadStringW(
                                hInstance,
                                IDS_EXPORT_WIZARD,
                                title.as_mut_ptr(),
                                (ARRAY_SIZE!(title)) as i32,
                            );
                            pTitle = title.as_ptr();
                        }
                        LoadStringW(
                            hInstance,
                            IDS_IMPORT_EMPTY_FILE,
                            error.as_mut_ptr(),
                            (ARRAY_SIZE!(error)) as i32,
                        );
                        MessageBoxW(hwnd, error.as_ptr(), pTitle, MB_ICONERROR | MB_OK);
                        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1);
                        ret = 1;
                    } else {
                        let mut fileName: *mut WCHAR =
                            malloc((len + 1) as usize * core::mem::size_of::<WCHAR>())
                                as *mut WCHAR;

                        if !fileName.is_null() {
                            SendMessageW(
                                fileNameEdit,
                                WM_GETTEXT,
                                (len + 1) as WPARAM,
                                fileName as LPARAM,
                            );
                            fileName = export_append_extension(data, fileName) as *mut WCHAR;
                            if export_validate_filename(hwnd, data, fileName) == 0 {
                                free(fileName as *mut core::ffi::c_void);
                                SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, 1);
                                ret = 1;
                            } else {
                                (*data).fileName = fileName;
                            }
                        }
                    }
                }
                PSN_SETACTIVE => {
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS,
                        0,
                        (PSWIZB_BACK | PSWIZB_NEXT) as LPARAM,
                    );
                    ret = (TRUE) as INT_PTR;
                }
                _ => {}
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDC_EXPORT_BROWSE_FILE as _ => {
                let mut ofn: OPENFILENAMEW = core::mem::zeroed();
                let mut fileBuf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                memset(
                    &mut ofn as *mut _ as *mut core::ffi::c_void,
                    0,
                    core::mem::size_of::<OPENFILENAMEW>(),
                );
                ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as DWORD;
                ofn.hwndOwner = hwnd;
                ofn.lpstrFilter = make_export_file_filter(
                    (*data).contextInfo.dwExportFormat,
                    (*data).exportInfo.dwSubjectChoice,
                );
                ofn.lpstrFile = fileBuf.as_mut_ptr();
                ofn.nMaxFile = ARRAY_SIZE!(fileBuf) as DWORD;
                fileBuf[0] = 0;
                if GetSaveFileNameW(&mut ofn) != 0 {
                    SendMessageW(
                        GetDlgItem(hwnd, (IDC_EXPORT_FILENAME as i32)),
                        WM_SETTEXT,
                        0,
                        ofn.lpstrFile as LPARAM,
                    );
                }
                free(ofn.lpstrFilter as *mut WCHAR as *mut core::ffi::c_void);
            }
            _ => {}
        },
        _ => {}
    }
    ret
}

unsafe extern "C" fn show_export_details(lv: HWND, data: *const ExportWizData) {
    let mut text: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut item: LVITEMW = core::mem::zeroed();
    let mut contentID: core::ffi::c_int = 0;

    item.mask = LVIF_TEXT as UINT;
    if !(*data).fileName.is_null() {
        item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
            as core::ffi::c_int;
        item.iSubItem = 0 as core::ffi::c_int;
        LoadStringW(
            hInstance,
            IDS_IMPORT_FILE as UINT,
            &raw mut text as LPWSTR,
            ARRAY_SIZE!(text) as core::ffi::c_int,
        );
        item.pszText = &raw mut text as *mut WCHAR as LPWSTR;
        SendMessageW(
            lv,
            LVM_INSERTITEMW as UINT,
            0 as WPARAM,
            &raw mut item as LPARAM,
        );
        item.iSubItem = 1 as core::ffi::c_int;
        item.pszText = (*data).fileName;
        SendMessageW(
            lv,
            LVM_SETITEMTEXTW as UINT,
            item.iItem as WPARAM,
            &raw mut item as LPARAM,
        );
    }

    item.pszText = &raw mut text as *mut WCHAR as LPWSTR;
    match (*data).exportInfo.dwSubjectChoice {
        CRYPTUI_WIZ_EXPORT_CRL_CONTEXT
        | CRYPTUI_WIZ_EXPORT_CTL_CONTEXT
        | CRYPTUI_WIZ_EXPORT_CERT_STORE
        | CRYPTUI_WIZ_EXPORT_CERT_STORE_CERTIFICATES_ONLY => { /* do nothing */ }
        _ => {
            item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
                as core::ffi::c_int;
            item.iSubItem = 0 as core::ffi::c_int;
            LoadStringW(
                hInstance,
                IDS_EXPORT_INCLUDE_CHAIN as UINT,
                &raw mut text as LPWSTR,
                ARRAY_SIZE!(text) as core::ffi::c_int,
            );
            SendMessageW(
                lv,
                LVM_INSERTITEMW as UINT,
                item.iItem as WPARAM,
                &raw mut item as LPARAM,
            );
            item.iSubItem = 1 as core::ffi::c_int;
            LoadStringW(
                hInstance,
                (if (*data).contextInfo.fExportChain != 0 {
                    IDS_YES
                } else {
                    IDS_NO
                }) as UINT,
                &raw mut text as LPWSTR,
                ARRAY_SIZE!(text) as core::ffi::c_int,
            );
            SendMessageW(
                lv,
                LVM_SETITEMTEXTW as UINT,
                item.iItem as WPARAM,
                &raw mut item as LPARAM,
            );

            item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
                as core::ffi::c_int;
            item.iSubItem = 0 as core::ffi::c_int;
            LoadStringW(
                hInstance,
                IDS_EXPORT_KEYS as UINT,
                &raw mut text as LPWSTR,
                ARRAY_SIZE!(text) as core::ffi::c_int,
            );
            SendMessageW(
                lv,
                LVM_INSERTITEMW as UINT,
                item.iItem as WPARAM,
                &raw mut item as LPARAM,
            );
            item.iSubItem = 1 as core::ffi::c_int;
            LoadStringW(
                hInstance,
                (if (*data).contextInfo.fExportPrivateKeys != 0 {
                    IDS_YES
                } else {
                    IDS_NO
                }) as UINT,
                &raw mut text as LPWSTR,
                ARRAY_SIZE!(text) as core::ffi::c_int,
            );
            SendMessageW(
                lv,
                LVM_SETITEMTEXTW as UINT,
                item.iItem as WPARAM,
                &raw mut item as LPARAM,
            );
        }
    }

    item.iItem =
        SendMessageW(lv, LVM_GETITEMCOUNT as UINT, 0 as WPARAM, 0 as LPARAM) as core::ffi::c_int;
    item.iSubItem = 0 as core::ffi::c_int;
    LoadStringW(
        hInstance,
        IDS_EXPORT_FORMAT as UINT,
        &raw mut text as LPWSTR,
        ARRAY_SIZE!(text) as core::ffi::c_int,
    );
    SendMessageW(
        lv,
        LVM_INSERTITEMW as UINT,
        0 as WPARAM,
        &raw mut item as LPARAM,
    );

    item.iSubItem = 1 as core::ffi::c_int;
    match (*data).exportInfo.dwSubjectChoice {
        CRYPTUI_WIZ_EXPORT_CRL_CONTEXT => {
            contentID = (IDS_EXPORT_FILTER_CRL as i32);
        }
        CRYPTUI_WIZ_EXPORT_CTL_CONTEXT => {
            contentID = (IDS_EXPORT_FILTER_CTL as i32);
        }
        CRYPTUI_WIZ_EXPORT_CERT_STORE => {
            contentID = (IDS_EXPORT_FILTER_SERIALIZED_CERT_STORE as i32);
        }
        _ => match (*data).contextInfo.dwExportFormat {
            CRYPTUI_WIZ_EXPORT_FORMAT_BASE64 => {
                contentID = (IDS_EXPORT_FILTER_BASE64_CERT as i32);
            }
            CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 => {
                contentID = (IDS_EXPORT_FILTER_CMS as i32);
            }
            CRYPTUI_WIZ_EXPORT_FORMAT_PFX => {
                contentID = (IDS_EXPORT_FILTER_PFX as i32);
            }
            _ => {
                contentID = (IDS_EXPORT_FILTER_CERT as i32);
            }
        },
    }
    LoadStringW(
        hInstance,
        contentID as UINT,
        &raw mut text as LPWSTR,
        ARRAY_SIZE!(text) as core::ffi::c_int,
    );
    SendMessageW(
        lv,
        LVM_SETITEMTEXTW as UINT,
        item.iItem as WPARAM,
        &raw mut item as LPARAM,
    );
}

unsafe extern "C" fn save_der(file: HANDLE, pb: *const BYTE, cb: DWORD) -> BOOL {
    let mut bytesWritten: DWORD = 0;

    return WriteFile(
        file,
        pb as LPCVOID,
        cb,
        &raw mut bytesWritten,
        core::ptr::null_mut(),
    );
}

unsafe extern "C" fn save_base64(mut file: HANDLE, mut pb: *const BYTE, mut cb: DWORD) -> BOOL {
    let mut ret: BOOL;
    let mut size: DWORD = 0 as DWORD;

    ret = CryptBinaryToStringA(
        pb,
        cb,
        CRYPT_STRING_BASE64 as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
    ) as BOOL;
    if ret != 0 {
        let mut buf: *mut core::ffi::c_char = malloc(size as usize) as *mut core::ffi::c_char;

        if !buf.is_null() {
            ret = CryptBinaryToStringA(
                pb,
                cb,
                CRYPT_STRING_BASE64 as DWORD,
                buf as LPSTR,
                core::ptr::addr_of_mut!(size),
            ) as BOOL;
            if ret != 0 {
                ret = WriteFile(
                    file,
                    buf as LPCVOID,
                    size,
                    core::ptr::addr_of_mut!(size),
                    core::ptr::null_mut(),
                ) as BOOL;
            }
            free(buf as *mut core::ffi::c_void);
        } else {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
            ret = FALSE as BOOL;
        }
    }
    return ret;
}

unsafe extern "C" fn save_store_as_cms(file: HANDLE, store: HCERTSTORE) -> BOOL {
    return CertSaveStore(
        store,
        PKCS_7_ASN_ENCODING | X509_ASN_ENCODING,
        CERT_STORE_SAVE_AS_PKCS7,
        CERT_STORE_SAVE_TO_FILE,
        file as *mut core::ffi::c_void,
        0,
    );
}

unsafe extern "C" fn save_cert_as_cms(
    file: HANDLE,
    pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
    includeChain: BOOL,
) -> BOOL {
    let mut ret: BOOL;
    let store: HCERTSTORE = CertOpenStore(
        CERT_STORE_PROV_MEMORY,
        0,
        0,
        CERT_STORE_CREATE_NEW_FLAG,
        core::ptr::null_mut(),
    );

    if !store.is_null() {
        if includeChain != 0 {
            let addlStore: HCERTSTORE = CertOpenStore(
                CERT_STORE_PROV_COLLECTION,
                0,
                0,
                CERT_STORE_CREATE_NEW_FLAG,
                core::ptr::null_mut(),
            );

            if !addlStore.is_null() {
                let mut i: DWORD;

                ret = (TRUE) as BOOL;
                i = 0;
                while ret != 0 && i < (*pExportInfo).cStores {
                    ret = CertAddStoreToCollection(
                        addlStore,
                        ((*pExportInfo).rghStores).cast(),
                        0,
                        0,
                    );
                    i = i.wrapping_add(1);
                }
                if ret != 0 {
                    let mut chain: PCCERT_CHAIN_CONTEXT = core::ptr::null();

                    ret = CertGetCertificateChain(
                        core::ptr::null_mut(),
                        (*pExportInfo).__bindgen_anon_1.pCertContext,
                        core::ptr::null_mut(),
                        addlStore,
                        core::ptr::null_mut(),
                        0,
                        core::ptr::null_mut(),
                        &mut chain,
                    );
                    if ret != 0 {
                        let mut j: DWORD;

                        i = 0;
                        while ret != 0 && i < (*chain).cChain {
                            j = 0;
                            while ret != 0 && j < (**(*chain).rgpChain.add(i as usize)).cElement {
                                ret = CertAddCertificateContextToStore(
                                    store,
                                    (**(**(*chain).rgpChain.add(i as usize))
                                        .rgpElement
                                        .add(j as usize))
                                    .pCertContext,
                                    CERT_STORE_ADD_ALWAYS,
                                    core::ptr::null_mut(),
                                );
                                j = j.wrapping_add(1);
                            }
                            i = i.wrapping_add(1);
                        }
                        CertFreeCertificateChain(chain);
                    } else {
                        // No chain could be created, just add the individual
                        // cert to the message.
                        ret = CertAddCertificateContextToStore(
                            store,
                            (*pExportInfo).__bindgen_anon_1.pCertContext,
                            CERT_STORE_ADD_ALWAYS,
                            core::ptr::null_mut(),
                        );
                    }
                }
                CertCloseStore(addlStore, 0);
            } else {
                ret = (FALSE) as BOOL;
            }
        } else {
            ret = CertAddCertificateContextToStore(
                store,
                (*pExportInfo).__bindgen_anon_1.pCertContext,
                CERT_STORE_ADD_ALWAYS,
                core::ptr::null_mut(),
            );
        }
        if ret != 0 {
            ret = save_store_as_cms(file, store);
        }
        CertCloseStore(store, 0);
    } else {
        ret = (FALSE) as BOOL;
    }
    ret
}

unsafe extern "C" fn save_serialized_store(mut file: HANDLE, mut store: HCERTSTORE) -> BOOL {
    return CertSaveStore(
        store,
        PKCS_7_ASN_ENCODING | X509_ASN_ENCODING,
        CERT_STORE_SAVE_AS_STORE,
        CERT_STORE_SAVE_TO_FILE,
        file as *mut ::core::ffi::c_void,
        0,
    );
}

unsafe extern "C" fn save_pfx(
    file: HANDLE,
    pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
    pContextInfo: PCCRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO,
    mut keyProvInfo: PCRYPT_KEY_PROV_INFO,
    deleteKeys: BOOL,
) -> BOOL {
    let store: HCERTSTORE = CertOpenStore(
        CERT_STORE_PROV_MEMORY,
        X509_ASN_ENCODING,
        0,
        CERT_STORE_CREATE_NEW_FLAG,
        core::ptr::null(),
    );
    let mut ret: BOOL = (FALSE) as BOOL;

    if !store.is_null() {
        let mut pfxBlob: CRYPT_DATA_BLOB = CRYPT_DATA_BLOB {
            cbData: 0,
            pbData: core::ptr::null_mut(),
        };
        let mut cert: PCCERT_CONTEXT = core::ptr::null();
        let mut freeKeyProvInfo: BOOL = (FALSE) as BOOL;

        if (*pContextInfo).fExportChain != 0 {
            let mut engine: HCERTCHAINENGINE = core::ptr::null_mut();

            if (*pExportInfo).cStores != 0 {
                let mut config: CERT_CHAIN_ENGINE_CONFIG = core::mem::zeroed();

                memset(
                    &mut config as *mut _ as *mut core::ffi::c_void,
                    0,
                    core::mem::size_of::<CERT_CHAIN_ENGINE_CONFIG>(),
                );
                config.cbSize = core::mem::size_of::<CERT_CHAIN_ENGINE_CONFIG>() as DWORD;
                config.cAdditionalStore = (*pExportInfo).cStores;
                config.rghAdditionalStore = (*pExportInfo).rghStores;
                ret = CertCreateCertificateChainEngine(&mut config, &mut engine);
            } else {
                ret = (TRUE) as BOOL;
            }
            if ret != 0 {
                let mut chainPara: CERT_CHAIN_PARA = core::mem::zeroed();
                let mut chain: PCCERT_CHAIN_CONTEXT = core::ptr::null();

                memset(
                    &mut chainPara as *mut _ as *mut core::ffi::c_void,
                    0,
                    core::mem::size_of::<CERT_CHAIN_PARA>(),
                );
                chainPara.cbSize = core::mem::size_of::<CERT_CHAIN_PARA>() as DWORD;
                ret = CertGetCertificateChain(
                    engine,
                    (*pExportInfo).__bindgen_anon_1.pCertContext,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    &mut chainPara,
                    0,
                    core::ptr::null_mut(),
                    &mut chain,
                );
                if ret != 0 {
                    let mut i: DWORD;
                    let mut j: DWORD;

                    i = 0;
                    while ret != 0 && i < (*chain).cChain {
                        j = 0;
                        while ret != 0 && j < (**(*chain).rgpChain.add(i as usize)).cElement {
                            if i == 0 && j == 0 {
                                ret = CertAddCertificateContextToStore(
                                    store,
                                    (**(**(*chain).rgpChain.add(i as usize))
                                        .rgpElement
                                        .add(j as usize))
                                    .pCertContext,
                                    CERT_STORE_ADD_ALWAYS,
                                    &mut cert,
                                );
                            } else {
                                ret = CertAddCertificateContextToStore(
                                    store,
                                    (**(**(*chain).rgpChain.add(i as usize))
                                        .rgpElement
                                        .add(j as usize))
                                    .pCertContext,
                                    CERT_STORE_ADD_ALWAYS,
                                    core::ptr::null_mut(),
                                );
                            }
                            j = j.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                    CertFreeCertificateChain(chain);
                }
            }
            if !engine.is_null() {
                CertFreeCertificateChainEngine(engine);
            }
        } else {
            ret = CertAddCertificateContextToStore(
                store,
                (*pExportInfo).__bindgen_anon_1.pCertContext,
                CERT_STORE_ADD_ALWAYS,
                &mut cert,
            );
        }
        /* Copy private key info to newly created cert, so it'll get exported
         * along with the cert.
         */
        if ret != 0 && (*pContextInfo).fExportPrivateKeys != 0 {
            if !keyProvInfo.is_null() {
                ret = CertSetCertificateContextProperty(
                    cert,
                    CERT_KEY_PROV_INFO_PROP_ID,
                    0,
                    keyProvInfo as *const core::ffi::c_void,
                );
            } else {
                keyProvInfo = export_get_private_key_info(cert);
                if keyProvInfo.is_null() {
                    ret = (FALSE) as BOOL;
                } else {
                    ret = CertSetCertificateContextProperty(
                        cert,
                        CERT_KEY_PROV_INFO_PROP_ID,
                        0,
                        keyProvInfo as *const core::ffi::c_void,
                    );
                    freeKeyProvInfo = (TRUE) as BOOL;
                }
            }
        }
        if ret != 0 {
            let exportFlags: DWORD = REPORT_NOT_ABLE_TO_EXPORT_PRIVATE_KEY | EXPORT_PRIVATE_KEYS;

            ret = PFXExportCertStore(
                store,
                &mut pfxBlob,
                (*pContextInfo).pwszPassword,
                exportFlags,
            );
            if ret != 0 {
                pfxBlob.pbData = malloc(pfxBlob.cbData as usize) as *mut BYTE;
                if !pfxBlob.pbData.is_null() {
                    ret = PFXExportCertStore(
                        store,
                        &mut pfxBlob,
                        (*pContextInfo).pwszPassword,
                        exportFlags,
                    );
                    if ret != 0 {
                        let mut bytesWritten: DWORD = 0;

                        ret = WriteFile(
                            file,
                            pfxBlob.pbData as LPCVOID,
                            pfxBlob.cbData,
                            &mut bytesWritten,
                            core::ptr::null_mut(),
                        );
                    }
                } else {
                    SetLastError(ERROR_OUTOFMEMORY);
                    ret = (FALSE) as BOOL;
                }
            }
        }
        if ret != 0 && deleteKeys != 0 {
            let mut prov: HCRYPTPROV = 0;

            CryptAcquireContextW(
                &mut prov,
                (*keyProvInfo).pwszContainerName,
                (*keyProvInfo).pwszProvName,
                (*keyProvInfo).dwProvType,
                CRYPT_DELETEKEYSET,
            );
        }
        if freeKeyProvInfo != 0 {
            free(keyProvInfo as *mut core::ffi::c_void);
        }
        CertFreeCertificateContext(cert);
        CertCloseStore(store, 0);
    }
    ret
}

unsafe extern "C" fn do_export(
    mut file: HANDLE,
    mut pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
    mut pContextInfo: PCCRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO,
    mut keyProvInfo: PCRYPT_KEY_PROV_INFO,
    mut deleteKeys: BOOL,
) -> BOOL {
    let mut ret: BOOL = 0;
    if (*pContextInfo).dwSize as usize
        != ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO>() as usize
    {
        SetLastError(E_INVALIDARG as DWORD);
        return (FALSE) as BOOL;
    }
    match (*pExportInfo).dwSubjectChoice {
        CRYPTUI_WIZ_EXPORT_CRL_CONTEXT => {
            ret = save_der(
                file,
                (*(*pExportInfo).__bindgen_anon_1.pCRLContext).pbCrlEncoded,
                (*(*pExportInfo).__bindgen_anon_1.pCRLContext).cbCrlEncoded,
            );
        }
        CRYPTUI_WIZ_EXPORT_CTL_CONTEXT => {
            ret = save_der(
                file,
                (*(*pExportInfo).__bindgen_anon_1.pCTLContext).pbCtlEncoded,
                (*(*pExportInfo).__bindgen_anon_1.pCTLContext).cbCtlEncoded,
            );
        }
        CRYPTUI_WIZ_EXPORT_CERT_STORE => {
            ret = save_serialized_store(file, (*pExportInfo).__bindgen_anon_1.hCertStore);
        }
        CRYPTUI_WIZ_EXPORT_CERT_STORE_CERTIFICATES_ONLY => {
            ret = save_store_as_cms(file, (*pExportInfo).__bindgen_anon_1.hCertStore);
        }
        _ => match (*pContextInfo).dwExportFormat {
            CRYPTUI_WIZ_EXPORT_FORMAT_DER => {
                ret = save_der(
                    file,
                    (*(*pExportInfo).__bindgen_anon_1.pCertContext).pbCertEncoded,
                    (*(*pExportInfo).__bindgen_anon_1.pCertContext).cbCertEncoded,
                );
            }
            CRYPTUI_WIZ_EXPORT_FORMAT_BASE64 => {
                ret = save_base64(
                    file,
                    (*(*pExportInfo).__bindgen_anon_1.pCertContext).pbCertEncoded,
                    (*(*pExportInfo).__bindgen_anon_1.pCertContext).cbCertEncoded,
                );
            }
            CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 => {
                ret = save_cert_as_cms(file, pExportInfo, (*pContextInfo).fExportChain);
            }
            CRYPTUI_WIZ_EXPORT_FORMAT_PFX => {
                ret = save_pfx(file, pExportInfo, pContextInfo, keyProvInfo, deleteKeys);
            }
            _ => {
                SetLastError(E_FAIL as DWORD);
                ret = FALSE as BOOL;
            }
        },
    }
    return ret;
}

unsafe extern "system" fn export_finish_dlg_proc(
    hwnd: HWND,
    msg: UINT,
    wp: WPARAM,
    lp: LPARAM,
) -> INT_PTR {
    let mut ret: INT_PTR = 0 as INT_PTR;
    let mut data: *mut ExportWizData;

    match msg {
        WM_INITDIALOG => {
            let page: *mut PROPSHEETPAGEW = lp as *mut PROPSHEETPAGEW;
            let lv: HWND = GetDlgItem(hwnd, (IDC_EXPORT_SETTINGS as i32));
            let mut rc: RECT = core::mem::zeroed();
            let mut column: LVCOLUMNW = core::mem::zeroed();

            data = (*page).lParam as *mut ExportWizData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);
            SendMessageW(
                GetDlgItem(hwnd, (IDC_EXPORT_TITLE as i32)),
                WM_SETFONT,
                (*data).titleFont as WPARAM,
                TRUE as LPARAM,
            );
            GetWindowRect(lv, core::ptr::addr_of_mut!(rc));
            column.mask = LVCF_WIDTH as UINT;
            column.cx = ((rc.right - rc.left) / 2 as LONG - 2 as LONG) as core::ffi::c_int;
            SendMessageW(
                lv,
                LVM_INSERTCOLUMNW as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(column) as LPARAM,
            );
            SendMessageW(
                lv,
                LVM_INSERTCOLUMNW as UINT,
                1 as WPARAM,
                core::ptr::addr_of_mut!(column) as LPARAM,
            );
            show_export_details(lv, data);
        }
        WM_NOTIFY => {
            let hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                PSN_SETACTIVE => {
                    let lv: HWND = GetDlgItem(hwnd, (IDC_EXPORT_SETTINGS as i32));

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    SendMessageW(lv, LVM_DELETEALLITEMS as UINT, 0 as WPARAM, 0 as LPARAM);
                    show_export_details(lv, data);
                    PostMessageW(
                        GetParent(hwnd),
                        PSM_SETWIZBUTTONS as UINT,
                        0 as WPARAM,
                        (PSWIZB_BACK | PSWIZB_FINISH) as LPARAM,
                    );
                    ret = TRUE as INT_PTR;
                }
                PSN_WIZFINISH => {
                    let mut messageID: core::ffi::c_int;
                    let mut title: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];
                    let mut message: [WCHAR; (MAX_STRING_LEN) as usize] =
                        [0; (MAX_STRING_LEN) as usize];
                    let mut pTitle: LPCWSTR;
                    let mut mbFlags: DWORD;

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut ExportWizData;
                    (*data).success = do_export(
                        (*data).file,
                        core::ptr::addr_of_mut!((*data).exportInfo) as PCCRYPTUI_WIZ_EXPORT_INFO,
                        core::ptr::addr_of_mut!((*data).contextInfo)
                            as PCCRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO,
                        (*data).keyProvInfo,
                        (*data).deleteKeys,
                    );
                    if (*data).success != 0 {
                        messageID = IDS_EXPORT_SUCCEEDED as core::ffi::c_int;
                        mbFlags = MB_OK as DWORD;
                    } else {
                        messageID = IDS_EXPORT_FAILED as core::ffi::c_int;
                        mbFlags = (MB_OK | MB_ICONERROR) as DWORD;
                    }
                    if !(*data).pwszWizardTitle.is_null() {
                        pTitle = (*data).pwszWizardTitle;
                    } else {
                        LoadStringW(
                            hInstance,
                            IDS_EXPORT_WIZARD as UINT,
                            core::ptr::addr_of_mut!(title) as *mut WCHAR as LPWSTR,
                            (ARRAY_SIZE!(title)) as i32,
                        );
                        pTitle = core::ptr::addr_of_mut!(title) as *mut WCHAR as LPCWSTR;
                    }
                    LoadStringW(
                        hInstance,
                        messageID as UINT,
                        core::ptr::addr_of_mut!(message) as *mut WCHAR as LPWSTR,
                        (ARRAY_SIZE!(message)) as i32,
                    );
                    MessageBoxW(
                        hwnd,
                        core::ptr::addr_of_mut!(message) as *mut WCHAR as LPCWSTR,
                        pTitle,
                        mbFlags,
                    );
                }
                _ => {}
            }
        }
        _ => {}
    }
    return ret;
}

unsafe extern "C" fn show_export_ui(
    mut dwFlags: DWORD,
    mut hwndParent: HWND,
    mut pwszWizardTitle: LPCWSTR,
    mut pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
    mut pvoid: *const ::core::ffi::c_void,
) -> BOOL {
    let mut hdr: PROPSHEETHEADERW = _PROPSHEETHEADERW {
        dwSize: 0,
        dwFlags: 0,
        hwndParent: ::core::ptr::null_mut::<HWND__>(),
        hInstance: ::core::ptr::null_mut::<HINSTANCE__>(),
        __bindgen_anon_1: _PROPSHEETHEADERW__bindgen_ty_1 {
            hIcon: ::core::ptr::null_mut::<HICON__>(),
        },
        pszCaption: ::core::ptr::null::<WCHAR>(),
        nPages: 0,
        __bindgen_anon_2: _PROPSHEETHEADERW__bindgen_ty_2 { nStartPage: 0 },
        __bindgen_anon_3: _PROPSHEETHEADERW__bindgen_ty_3 {
            ppsp: ::core::ptr::null::<PROPSHEETPAGEW>(),
        },
        pfnCallback: None,
        __bindgen_anon_4: _PROPSHEETHEADERW__bindgen_ty_4 {
            hbmWatermark: ::core::ptr::null_mut::<HBITMAP__>(),
        },
        hplWatermark: ::core::ptr::null_mut::<HPALETTE__>(),
        __bindgen_anon_5: _PROPSHEETHEADERW__bindgen_ty_5 {
            hbmHeader: ::core::ptr::null_mut::<HBITMAP__>(),
        },
    };
    let mut pages: [PROPSHEETPAGEW; 6 as usize] = [_PROPSHEETPAGEW {
        dwSize: 0,
        dwFlags: 0,
        hInstance: ::core::ptr::null_mut::<HINSTANCE__>(),
        __bindgen_anon_1: _PROPSHEETPAGEW__bindgen_ty_1 {
            pszTemplate: ::core::ptr::null::<WCHAR>(),
        },
        __bindgen_anon_2: _PROPSHEETPAGEW__bindgen_ty_2 {
            hIcon: ::core::ptr::null_mut::<HICON__>(),
        },
        pszTitle: ::core::ptr::null::<WCHAR>(),
        pfnDlgProc: None,
        lParam: 0,
        pfnCallback: None,
        pcRefParent: ::core::ptr::null_mut::<UINT>(),
        pszHeaderTitle: ::core::ptr::null::<WCHAR>(),
        pszHeaderSubTitle: ::core::ptr::null::<WCHAR>(),
        hActCtx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        __bindgen_anon_3: _PROPSHEETPAGEW__bindgen_ty_3 {
            hbmHeader: ::core::ptr::null_mut::<HBITMAP__>(),
        },
    }; 6 as usize];
    let mut data: ExportWizData = ExportWizData {
        titleFont: ::core::ptr::null_mut::<HFONT__>(),
        dwFlags: 0,
        pwszWizardTitle: ::core::ptr::null::<WCHAR>(),
        exportInfo: _CRYPTUI_WIZ_EXPORT_INFO {
            dwSize: 0,
            pwszExportFileName: ::core::ptr::null::<WCHAR>(),
            dwSubjectChoice: 0,
            __bindgen_anon_1: _CRYPTUI_WIZ_EXPORT_INFO__bindgen_ty_1 {
                pCertContext: ::core::ptr::null::<CERT_CONTEXT>(),
            },
            cStores: 0,
            rghStores: ::core::ptr::null_mut::<HCERTSTORE>(),
        },
        contextInfo: _CRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO {
            dwSize: 0,
            dwExportFormat: 0,
            fExportChain: 0,
            fExportPrivateKeys: 0,
            pwszPassword: ::core::ptr::null::<WCHAR>(),
            fStrongEncryption: 0,
        },
        freePassword: 0,
        keyProvInfo: ::core::ptr::null_mut::<_CRYPT_KEY_PROV_INFO>(),
        deleteKeys: 0,
        fileName: ::core::ptr::null_mut::<WCHAR>(),
        file: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        success: 0,
    };
    let mut nPages: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut hasPrivateKey: BOOL = 0;
    let mut showFormatPage: BOOL = TRUE as BOOL;
    let mut l: INT_PTR = 0;

    data.dwFlags = dwFlags;
    data.pwszWizardTitle = pwszWizardTitle;
    memset(
        &raw mut data.exportInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as size_t,
    );
    memcpy(
        &raw mut data.exportInfo as *mut ::core::ffi::c_void,
        pExportInfo as *const ::core::ffi::c_void,
        min!(
            ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as size_t,
            (*pExportInfo).dwSize as size_t,
        ),
    );
    if (*pExportInfo).dwSize as usize > ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as usize {
        data.exportInfo.dwSize = ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_INFO>() as DWORD;
    }
    data.contextInfo.dwSize =
        ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO>() as DWORD;
    data.contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_DER as DWORD;
    data.contextInfo.fExportChain = FALSE as BOOL;
    data.contextInfo.fStrongEncryption = FALSE as BOOL;
    data.contextInfo.fExportPrivateKeys = FALSE as BOOL;
    data.contextInfo.pwszPassword = ::core::ptr::null::<WCHAR>();
    data.freePassword = FALSE as BOOL;
    if (*pExportInfo).dwSubjectChoice == CRYPTUI_WIZ_EXPORT_CERT_CONTEXT as DWORD
        && !pvoid.is_null()
    {
        memcpy(
            &raw mut data.contextInfo as *mut ::core::ffi::c_void,
            pvoid,
            min!(
                (*(pvoid as PCCRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO)).dwSize as size_t,
                ::core::mem::size_of::<CRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO>() as size_t,
            ),
        );
    }
    data.keyProvInfo = ::core::ptr::null_mut::<_CRYPT_KEY_PROV_INFO>();
    data.deleteKeys = FALSE as BOOL;
    data.fileName = ::core::ptr::null_mut::<WCHAR>();
    data.file = INVALID_HANDLE_VALUE;
    data.success = FALSE as BOOL;

    memset(
        &raw mut pages as *mut PROPSHEETPAGEW as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[PROPSHEETPAGEW; 6 as usize]>() as size_t,
    );

    pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_EXPORT_WELCOME);
    pages[nPages as usize].pfnDlgProc = Some(export_welcome_dlg_proc);
    pages[nPages as usize].dwFlags = PSP_HIDEHEADER as DWORD;
    pages[nPages as usize].lParam = &raw mut data as LPARAM;
    nPages += 1;

    hasPrivateKey = export_info_has_private_key(pExportInfo);
    match (*pExportInfo).dwSubjectChoice {
        CRYPTUI_WIZ_EXPORT_CRL_CONTEXT | CRYPTUI_WIZ_EXPORT_CTL_CONTEXT => {
            showFormatPage = FALSE as BOOL;
            data.contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_DER as DWORD;
        }
        CRYPTUI_WIZ_EXPORT_CERT_STORE => {
            showFormatPage = FALSE as BOOL;
            data.contextInfo.dwExportFormat =
                CRYPTUI_WIZ_EXPORT_FORMAT_SERIALIZED_CERT_STORE as DWORD;
        }
        CRYPTUI_WIZ_EXPORT_CERT_STORE_CERTIFICATES_ONLY => {
            showFormatPage = FALSE as BOOL;
            data.contextInfo.dwExportFormat = CRYPTUI_WIZ_EXPORT_FORMAT_PKCS7 as DWORD;
        }
        _ => {}
    }

    if hasPrivateKey != 0 && showFormatPage != 0 {
        pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
        pages[nPages as usize].hInstance = hInstance;
        pages[nPages as usize].__bindgen_anon_1.pszTemplate =
            MAKEINTRESOURCEW!(IDD_EXPORT_PRIVATE_KEY);
        pages[nPages as usize].pfnDlgProc = Some(export_private_key_dlg_proc);
        pages[nPages as usize].dwFlags = (PSP_USEHEADERTITLE | PSP_USEHEADERSUBTITLE) as DWORD;
        pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_EXPORT_PRIVATE_KEY_TITLE);
        pages[nPages as usize].pszHeaderSubTitle =
            MAKEINTRESOURCEW!(IDS_EXPORT_PRIVATE_KEY_SUBTITLE);
        pages[nPages as usize].lParam = &raw mut data as LPARAM;
        nPages += 1;
    }
    if showFormatPage != 0 {
        pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
        pages[nPages as usize].hInstance = hInstance;
        pages[nPages as usize].__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_EXPORT_FORMAT);
        pages[nPages as usize].pfnDlgProc = Some(export_format_dlg_proc);
        pages[nPages as usize].dwFlags = (PSP_USEHEADERTITLE | PSP_USEHEADERSUBTITLE) as DWORD;
        pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_EXPORT_FORMAT_TITLE);
        pages[nPages as usize].pszHeaderSubTitle = MAKEINTRESOURCEW!(IDS_EXPORT_FORMAT_SUBTITLE);
        pages[nPages as usize].lParam = &raw mut data as LPARAM;
        nPages += 1;
    }
    if hasPrivateKey != 0 && showFormatPage != 0 {
        pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
        pages[nPages as usize].hInstance = hInstance;
        pages[nPages as usize].__bindgen_anon_1.pszTemplate =
            MAKEINTRESOURCEW!(IDD_EXPORT_PASSWORD);
        pages[nPages as usize].pfnDlgProc = Some(export_password_dlg_proc);
        pages[nPages as usize].dwFlags = (PSP_USEHEADERTITLE | PSP_USEHEADERSUBTITLE) as DWORD;
        pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_EXPORT_PASSWORD_TITLE);
        pages[nPages as usize].pszHeaderSubTitle = MAKEINTRESOURCEW!(IDS_EXPORT_PASSWORD_SUBTITLE);
        pages[nPages as usize].lParam = &raw mut data as LPARAM;
        nPages += 1;
    }

    pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_EXPORT_FILE);
    pages[nPages as usize].pfnDlgProc = Some(export_file_dlg_proc);
    pages[nPages as usize].dwFlags = (PSP_USEHEADERTITLE | PSP_USEHEADERSUBTITLE) as DWORD;
    pages[nPages as usize].pszHeaderTitle = MAKEINTRESOURCEW!(IDS_EXPORT_FILE_TITLE);
    pages[nPages as usize].pszHeaderSubTitle = MAKEINTRESOURCEW!(IDS_EXPORT_FILE_SUBTITLE);
    pages[nPages as usize].lParam = &raw mut data as LPARAM;
    nPages += 1;

    pages[nPages as usize].dwSize = core::mem::size_of_val(&pages[0 as usize]) as DWORD;
    pages[nPages as usize].hInstance = hInstance;
    pages[nPages as usize].__bindgen_anon_1.pszTemplate = MAKEINTRESOURCEW!(IDD_EXPORT_FINISH);
    pages[nPages as usize].pfnDlgProc = Some(export_finish_dlg_proc);
    pages[nPages as usize].dwFlags = PSP_HIDEHEADER as DWORD;
    pages[nPages as usize].lParam = &raw mut data as LPARAM;
    nPages += 1;

    memset(
        &raw mut hdr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<PROPSHEETHEADERW>() as size_t,
    );
    hdr.dwSize = ::core::mem::size_of::<PROPSHEETHEADERW>() as DWORD;
    hdr.hwndParent = hwndParent;
    hdr.dwFlags = (PSH_PROPSHEETPAGE | PSH_WIZARD97_NEW | PSH_HEADER | PSH_WATERMARK) as DWORD;
    hdr.hInstance = hInstance;
    if !pwszWizardTitle.is_null() {
        hdr.pszCaption = pwszWizardTitle;
    } else {
        hdr.pszCaption = MAKEINTRESOURCEW!(IDS_EXPORT_WIZARD);
    }
    hdr.__bindgen_anon_3.ppsp = &raw mut pages as *mut PROPSHEETPAGEW as LPCPROPSHEETPAGEW;
    hdr.nPages = nPages as UINT;
    hdr.__bindgen_anon_4.pszbmWatermark = MAKEINTRESOURCEW!(IDB_CERT_WATERMARK);
    hdr.__bindgen_anon_5.pszbmHeader = MAKEINTRESOURCEW!(IDB_CERT_HEADER);
    l = PropertySheetW(&raw mut hdr as LPCPROPSHEETHEADERW);
    DeleteObject(data.titleFont as HGDIOBJ);
    if data.freePassword != 0 {
        free(data.contextInfo.pwszPassword as *mut WCHAR as *mut ::core::ffi::c_void);
    }
    free(data.keyProvInfo as *mut ::core::ffi::c_void);
    CloseHandle(data.file);
    free(data.fileName as *mut ::core::ffi::c_void);
    if l == 0 as INT_PTR {
        SetLastError(ERROR_CANCELLED as DWORD);
        return FALSE as BOOL;
    } else {
        return data.success;
    };
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIWizExport(
    dwFlags: DWORD,
    hwndParent: HWND,
    pwszWizardTitle: LPCWSTR,
    pExportInfo: PCCRYPTUI_WIZ_EXPORT_INFO,
    pvoid: *mut core::ffi::c_void,
) -> BOOL {
    let mut ret: BOOL;

    if (dwFlags & CRYPTUI_WIZ_NO_UI as DWORD) == 0 {
        ret = show_export_ui(dwFlags, hwndParent, pwszWizardTitle, pExportInfo, pvoid);
    } else {
        let file: HANDLE = CreateFileW(
            (*pExportInfo).pwszExportFileName,
            GENERIC_WRITE as DWORD,
            (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
            core::ptr::null_mut(),
            CREATE_ALWAYS as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
        );

        if file != INVALID_HANDLE_VALUE {
            ret = do_export(
                file,
                pExportInfo,
                pvoid as PCCRYPTUI_WIZ_EXPORT_CERTCONTEXT_INFO,
                core::ptr::null_mut(),
                FALSE as BOOL,
            );
            CloseHandle(file);
        } else {
            ret = FALSE as BOOL;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgViewSignerInfoA(
    pcvsi: *mut CRYPTUI_VIEWSIGNERINFO_STRUCTA,
) -> BOOL {
    // FIXME("%p: stub\n", pcvsi);
    (FALSE as i32)
}

unsafe extern "C" fn init_columns(lv: HWND, flags: DWORD) {
    let mut buf: [WCHAR; (MAX_STRING_LEN) as usize] = [0; (MAX_STRING_LEN) as usize];
    let mut column: LVCOLUMNW = core::mem::zeroed();
    let mut i: DWORD = 0;

    SendMessageW(
        lv,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0 as WPARAM,
        LVS_EX_FULLROWSELECT as LPARAM,
    );
    column.mask = (LVCF_WIDTH | LVCF_TEXT) as UINT;
    column.cx = 90 as ::core::ffi::c_int;
    column.pszText = &raw mut buf as *mut WCHAR as LPWSTR;
    if flags & CRYPTUI_SELECT_ISSUEDTO_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_SUBJECT_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh0 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh0 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
    if flags & CRYPTUI_SELECT_ISSUEDBY_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_ISSUER_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh1 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh1 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
    if flags & CRYPTUI_SELECT_INTENDEDUSE_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_INTENDED_USE_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh2 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh2 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
    if flags & CRYPTUI_SELECT_FRIENDLYNAME_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_FRIENDLY_NAME_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh3 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh3 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
    if flags & CRYPTUI_SELECT_EXPIRATION_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_EXPIRATION_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh4 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh4 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
    if flags & CRYPTUI_SELECT_LOCATION_COLUMN as DWORD == 0 {
        LoadStringW(
            hInstance,
            IDS_LOCATION_COLUMN as UINT,
            &raw mut buf as LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_STRING_LEN) as usize]>()
                / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
        );
        let fresh5 = i;
        i = i.wrapping_add(1);
        SendMessageW(
            lv,
            LVM_INSERTCOLUMNW as UINT,
            fresh5 as WPARAM,
            &raw mut column as LPARAM,
        );
    }
}

unsafe extern "C" fn add_cert_to_list(
    lv: HWND,
    cert: PCCERT_CONTEXT,
    flags: DWORD,
    allocatedLen: *mut DWORD,
    str: *mut LPWSTR,
) {
    let mut len: DWORD = core::mem::zeroed();
    let mut item: LVITEMW = core::mem::zeroed();
    let mut dateFmt: [WCHAR; 80] = [0; 80];
    let mut buf: [WCHAR; 80] = [0; 80];
    let mut sysTime: SYSTEMTIME = core::mem::zeroed();
    let mut none: LPWSTR = core::ptr::null_mut();
    let mut usages: LPWSTR = core::ptr::null_mut();

    item.mask = LVIF_IMAGE | LVIF_PARAM | LVIF_TEXT;
    item.iItem = SendMessageW(lv, LVM_GETITEMCOUNT, 0, 0) as _;
    item.iSubItem = 0;
    item.iImage = 0;
    item.lParam = CertDuplicateCertificateContext(cert) as LPARAM;
    if item.iItem == 0 {
        item.mask |= LVIF_STATE;
        item.state = LVIS_SELECTED;
        item.stateMask = (-(1 as i32)) as UINT;
    }
    if (flags & CRYPTUI_SELECT_ISSUEDTO_COLUMN) == 0 {
        len = CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
        if len > *allocatedLen {
            free(*str as *mut core::ffi::c_void);
            *str = malloc((len as usize * core::mem::size_of::<WCHAR>()) as usize) as LPWSTR;
            if !(*str).is_null() {
                *allocatedLen = len;
            }
        }
        if !(*str).is_null() {
            CertGetNameStringW(
                cert,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                0,
                core::ptr::null_mut(),
                *str,
                len,
            );
            item.pszText = *str;
            SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
        }
        item.mask = LVIF_TEXT;
        item.iSubItem += 1;
    }
    if (flags & CRYPTUI_SELECT_ISSUEDBY_COLUMN) == 0 {
        len = CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            CERT_NAME_ISSUER_FLAG,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
        if len > *allocatedLen {
            free(*str as *mut core::ffi::c_void);
            *str = malloc((len as usize * core::mem::size_of::<WCHAR>()) as usize) as LPWSTR;
            if !(*str).is_null() {
                *allocatedLen = len;
            }
        }
        if !(*str).is_null() {
            CertGetNameStringW(
                cert,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                CERT_NAME_ISSUER_FLAG,
                core::ptr::null_mut(),
                *str,
                len,
            );
            item.pszText = *str;
            if item.iSubItem == 0 {
                SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
            } else {
                SendMessageW(
                    lv,
                    LVM_SETITEMTEXTW,
                    item.iItem as WPARAM,
                    &mut item as *mut _ as LPARAM,
                );
            }
        }
        item.mask = LVIF_TEXT;
        item.iSubItem += 1;
    }
    if (flags & CRYPTUI_SELECT_INTENDEDUSE_COLUMN) == 0 {
        get_cert_usages(cert, &mut usages);
        if !usages.is_null() {
            item.pszText = usages;
            if item.iSubItem == 0 {
                SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
            } else {
                SendMessageW(
                    lv,
                    LVM_SETITEMTEXTW,
                    item.iItem as WPARAM,
                    &mut item as *mut _ as LPARAM,
                );
            }
            free(usages as *mut core::ffi::c_void);
        }
        item.mask = LVIF_TEXT;
        item.iSubItem += 1;
    }
    if (flags & CRYPTUI_SELECT_FRIENDLYNAME_COLUMN) == 0 {
        if CertGetCertificateContextProperty(
            cert,
            CERT_FRIENDLY_NAME_PROP_ID,
            core::ptr::null_mut(),
            &mut len,
        ) == 0
        {
            len = LoadStringW(
                hInstance,
                IDS_FRIENDLY_NAME_NONE,
                &mut none as *mut LPWSTR as LPWSTR,
                0,
            ) as DWORD;
        }
        if len > *allocatedLen {
            free(*str as *mut core::ffi::c_void);
            *str = malloc((len as usize * core::mem::size_of::<WCHAR>()) as usize) as LPWSTR;
            if !(*str).is_null() {
                *allocatedLen = len;
            }
        }
        if !(*str).is_null() {
            if CertGetCertificateContextProperty(
                cert,
                CERT_FRIENDLY_NAME_PROP_ID,
                *str as *mut core::ffi::c_void,
                &mut len,
            ) == 0
            {
                item.pszText = none;
            } else {
                item.pszText = *str;
            }
            if item.iSubItem == 0 {
                SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
            } else {
                SendMessageW(
                    lv,
                    LVM_SETITEMTEXTW,
                    item.iItem as WPARAM,
                    &mut item as *mut _ as LPARAM,
                );
            }
        }
        item.mask = LVIF_TEXT;
        item.iSubItem += 1;
    }
    if (flags & CRYPTUI_SELECT_EXPIRATION_COLUMN) == 0 {
        GetLocaleInfoW(
            LOCALE_SYSTEM_DEFAULT,
            LOCALE_SSHORTDATE,
            dateFmt.as_mut_ptr(),
            dateFmt.len() as _,
        );
        FileTimeToSystemTime(&mut (*(*cert).pCertInfo).NotAfter, &mut sysTime);
        GetDateFormatW(
            LOCALE_SYSTEM_DEFAULT,
            0,
            &mut sysTime,
            dateFmt.as_ptr(),
            buf.as_mut_ptr(),
            buf.len() as _,
        );
        item.pszText = buf.as_mut_ptr();
        if item.iSubItem == 0 {
            SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
        } else {
            SendMessageW(
                lv,
                LVM_SETITEMTEXTW,
                item.iItem as WPARAM,
                &mut item as *mut _ as LPARAM,
            );
        }
        item.mask = LVIF_TEXT;
        item.iSubItem += 1;
    }
    if (flags & CRYPTUI_SELECT_LOCATION_COLUMN) == 0 {
        static mut show_fixme: i32 = 0;
        let fresh = show_fixme;
        show_fixme += 1;
        if fresh == 0 {
            FIXME!("showing location is not implemented\n");
        }
        LoadStringW(hInstance, IDS_NO_IMPL, buf.as_mut_ptr(), buf.len() as _);
        if item.iSubItem == 0 {
            SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as LPARAM);
        } else {
            SendMessageW(
                lv,
                LVM_SETITEMTEXTW,
                item.iItem as WPARAM,
                &mut item as *mut _ as LPARAM,
            );
        }
    }
}

unsafe extern "C" fn add_store_certs(
    mut lv: HWND,
    mut store: HCERTSTORE,
    mut flags: DWORD,
    mut filter: PFNCFILTERPROC,
    mut callback_data: *mut ::core::ffi::c_void,
) {
    let mut cert: PCCERT_CONTEXT = ::core::ptr::null::<CERT_CONTEXT>();
    let mut select: BOOL = (FALSE) as BOOL;
    let mut allocatedLen: DWORD = 0;
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    loop {
        cert = CertEnumCertificatesInStore(store, cert);
        if !cert.is_null()
            && (filter.is_none()
                || filter.unwrap_unchecked()(cert, &raw mut select, callback_data) != 0)
        {
            add_cert_to_list(lv, cert, flags, &raw mut allocatedLen, &raw mut str);
        }
        if cert.is_null() {
            break;
        }
    }
    free(str as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn select_cert_get_selected(
    hwnd: HWND,
    mut selection: ::core::ffi::c_int,
) -> PCCERT_CONTEXT {
    let lv: HWND = GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32));
    let mut cert: PCCERT_CONTEXT = ::core::ptr::null::<CERT_CONTEXT>();
    let mut item: LVITEMW = core::mem::zeroed();

    if selection < 0 {
        selection = SendMessageW(
            lv,
            LVM_GETNEXTITEM,
            (-1i32) as WPARAM,
            LVNI_SELECTED as LPARAM,
        ) as ::core::ffi::c_int;
    }
    if selection < 0 {
        return ::core::ptr::null::<CERT_CONTEXT>();
    }
    item.mask = LVIF_PARAM;
    item.iItem = selection;
    item.iSubItem = 0;
    if SendMessageW(lv, LVM_GETITEMW, 0 as WPARAM, &raw mut item as LPARAM) != 0 {
        cert = item.lParam as PCCERT_CONTEXT;
    }
    return cert;
}

unsafe extern "C" fn select_cert_update_view_button(hwnd: HWND) {
    let lv: HWND = GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32));
    let numSelected: i32 = SendMessageW(lv, LVM_GETSELECTEDCOUNT, 0, 0) as i32;

    EnableWindow(
        GetDlgItem(hwnd, (IDC_SELECT_VIEW_CERT as i32)),
        (numSelected == 1) as i32,
    );
}

unsafe extern "C" fn select_cert_view(
    mut hwnd: HWND,
    mut cert: PCCERT_CONTEXT,
    mut data: *mut SelectCertData,
) {
    let mut viewInfo: CRYPTUI_VIEWCERTIFICATE_STRUCTW = core::mem::zeroed();
    if (*data).displayProc.is_some()
        && (*data).displayProc.unwrap_unchecked()(cert, hwnd, (*data).callbackData) != 0
    {
        return;
    }
    memset(
        &raw mut viewInfo as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as size_t,
    );
    viewInfo.dwSize = ::core::mem::size_of::<CRYPTUI_VIEWCERTIFICATE_STRUCTW>() as DWORD;
    viewInfo.hwndParent = hwnd;
    viewInfo.pCertContext = cert;
    viewInfo.cStores = (*data).cStores;
    viewInfo.rghStores = (*data).rghStores;
    viewInfo.cPropSheetPages = (*data).cPropSheetPages;
    viewInfo.rgPropSheetPages = (*data).rgPropSheetPages;
    /* FIXME: this should be modal */
    CryptUIDlgViewCertificateW(
        &raw mut viewInfo as PCCRYPTUI_VIEWCERTIFICATE_STRUCTW,
        core::ptr::null_mut::<BOOL>(),
    );
}
unsafe extern "system" fn select_cert_sort_by_text(lp1: LPARAM, lp2: LPARAM, lp: LPARAM) -> i32 {
    let data: *mut SortData = lp as *mut SortData;
    cert_mgr_sort_by_text((*data).hwnd, (*data).column, lp1 as i32, lp2 as i32)
}
unsafe extern "system" fn select_cert_dlg_proc(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wp: WPARAM,
    mut lp: LPARAM,
) -> INT_PTR {
    let mut data: *mut SelectCertData = core::ptr::null_mut::<SelectCertData>();
    match msg {
        WM_INITDIALOG => {
            let mut param: *mut SelectCertParam = lp as *mut SelectCertParam;
            let mut pcsc: PCCRYPTUI_SELECTCERTIFICATE_STRUCTW = (*param).pcsc;
            let mut lv: HWND = GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32));
            let mut i: DWORD = 0 as DWORD;

            data = malloc(core::mem::size_of::<SelectCertData>() as size_t) as *mut SelectCertData;
            if data.is_null() {
                return 0 as INT_PTR;
            }
            (*data).cert = core::ptr::addr_of_mut!((*param).cert);
            (*data).dateColumn = (4 as ::core::ffi::c_int
                - (if ((*pcsc).dwDontUseColumn & (CRYPTUI_SELECT_ISSUEDTO_COLUMN as DWORD)) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                - (if ((*pcsc).dwDontUseColumn & (CRYPTUI_SELECT_ISSUEDBY_COLUMN as DWORD)) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                - (if ((*pcsc).dwDontUseColumn & (CRYPTUI_SELECT_INTENDEDUSE_COLUMN as DWORD)) != 0
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                - (if ((*pcsc).dwDontUseColumn & (CRYPTUI_SELECT_FRIENDLYNAME_COLUMN as DWORD)) != 0
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as DWORD;
            (*data).imageList = ImageList_Create(16, 16, (ILC_COLOR4 | ILC_MASK) as UINT, 2, 0);
            if !(*data).imageList.is_null() {
                let mut bmp: HBITMAP = core::ptr::null_mut::<HBITMAP__>();
                let mut backColor: COLORREF = RGB!(255, 0, 255,);

                bmp = LoadBitmapW(hInstance, MAKEINTRESOURCEW!(IDB_SMALL_ICONS));
                ImageList_AddMasked((*data).imageList, bmp, backColor);
                DeleteObject((bmp).cast());
                ImageList_SetBkColor((*data).imageList, CLR_NONE);
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32)),
                    LVM_SETIMAGELIST,
                    (LVSIL_SMALL) as WPARAM,
                    (*data).imageList as LPARAM,
                );
            }
            (*data).title = (*pcsc).szTitle;
            (*data).cStores = (*pcsc).cStores;
            (*data).rghStores = (*pcsc).rghStores;
            (*data).cPropSheetPages = (*pcsc).cPropSheetPages;
            (*data).rgPropSheetPages = (*pcsc).rgPropSheetPages;
            (*data).displayProc = (*pcsc).pDisplayCallback;
            (*data).callbackData = (*pcsc).pvCallbackData;
            SetWindowLongPtrW(hwnd, DWLP_USER, data as LPARAM);

            if !(*pcsc).szTitle.is_null() {
                SendMessageW(hwnd, WM_SETTEXT, 0, (*pcsc).szTitle as LPARAM);
            }
            if !(*pcsc).szDisplayString.is_null() {
                SendMessageW(
                    GetDlgItem(hwnd, (IDC_SELECT_DISPLAY_STRING as i32)),
                    WM_SETTEXT,
                    0,
                    (*pcsc).szDisplayString as LPARAM,
                );
            }
            init_columns(lv, (*pcsc).dwDontUseColumn);
            while i < (*pcsc).cDisplayStores {
                let fresh34 = i;
                i = i.wrapping_add(1);
                add_store_certs(
                    lv,
                    *(*pcsc).rghDisplayStores.offset(fresh34 as isize),
                    (*pcsc).dwDontUseColumn,
                    (*pcsc).pFilterCallback,
                    (*pcsc).pvCallbackData,
                );
            }
            select_cert_update_view_button(hwnd);
        }
        WM_DESTROY => {
            free_certs(GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32)));
            data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
            HeapFree(GetProcessHeap(), 0, data as PVOID);
        }
        WM_NOTIFY => {
            let mut hdr: *mut NMHDR = lp as *mut NMHDR;

            match ((*hdr).code) as i32 {
                x if x == NM_DBLCLK as i32 => {
                    let mut cert: PCCERT_CONTEXT =
                        select_cert_get_selected(hwnd, (*(lp as *mut NMITEMACTIVATE)).iItem);

                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
                    if !cert.is_null() {
                        select_cert_view(hwnd, cert, data);
                    }
                }
                LVN_COLUMNCLICK => {
                    let mut nmlv: *mut NMLISTVIEW = lp as *mut NMLISTVIEW;
                    let mut lv: HWND = GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32));

                    /* FIXME: doesn't support swapping sort order between ascending and descending. */
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
                    if (*nmlv).iSubItem as DWORD == (*data).dateColumn {
                        SendMessageW(
                            lv,
                            LVM_SORTITEMS,
                            0,
                            cert_mgr_sort_by_date as *const () as LPARAM,
                        );
                    } else {
                        let mut sortData: SortData = SortData {
                            hwnd: core::ptr::null_mut::<HWND__>(),
                            column: 0,
                        };

                        sortData.hwnd = lv;
                        sortData.column = (*nmlv).iSubItem;
                        SendMessageW(
                            lv,
                            LVM_SORTITEMSEX,
                            core::ptr::addr_of_mut!(sortData) as WPARAM,
                            select_cert_sort_by_text as *const () as LPARAM,
                        );
                    }
                }
                _ => {}
            }
        }
        WM_COMMAND => match wp {
            __c if __c == IDOK as _ => {
                let mut cert: PCCERT_CONTEXT = select_cert_get_selected(hwnd, -1);

                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
                if cert.is_null() {
                    let mut buf: [WCHAR; 40] = [0; 40];
                    let mut title: [WCHAR; 40] = [0; 40];

                    LoadStringW(
                        hInstance,
                        IDS_SELECT_CERT,
                        core::ptr::addr_of_mut!(buf) as LPWSTR,
                        (ARRAY_SIZE!(buf)) as i32,
                    );
                    if (*data).title.is_null() {
                        LoadStringW(
                            hInstance,
                            IDS_SELECT_CERT_TITLE,
                            core::ptr::addr_of_mut!(title) as LPWSTR,
                            (ARRAY_SIZE!(title)) as i32,
                        );
                    }
                    MessageBoxW(
                        hwnd,
                        core::ptr::addr_of_mut!(buf) as LPCWSTR,
                        if !(*data).title.is_null() {
                            (*data).title
                        } else {
                            core::ptr::addr_of_mut!(title) as LPCWSTR
                        },
                        (MB_OK | MB_ICONWARNING) as UINT,
                    );
                } else {
                    *(*data).cert = CertDuplicateCertificateContext(cert);
                    if false {
                        free_certs(GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32)));
                        ImageList_Destroy((*data).imageList);
                        free((data).cast());
                    }
                    EndDialog(hwnd, (IDOK) as INT_PTR);
                }
            }
            __c if __c == IDCANCEL as _ => {
                if false {
                    data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
                    free_certs(GetDlgItem(hwnd, (IDC_SELECT_CERTS as i32)));
                    ImageList_Destroy((*data).imageList);
                    free((data).cast());
                }
                EndDialog(hwnd, (IDCANCEL) as INT_PTR);
            }
            __c if __c == IDC_SELECT_VIEW_CERT as _ => {
                let mut cert: PCCERT_CONTEXT = select_cert_get_selected(hwnd, -1);

                data = GetWindowLongPtrW(hwnd, DWLP_USER) as *mut SelectCertData;
                if !cert.is_null() {
                    select_cert_view(hwnd, cert, data);
                }
            }
            _ => {}
        },
        _ => {}
    }
    return 0 as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgSelectCertificateW(
    pcsc: PCCRYPTUI_SELECTCERTIFICATE_STRUCTW,
) -> PCCERT_CONTEXT {
    let mut param: SelectCertParam = SelectCertParam {
        pcsc: core::ptr::null_mut(),
        cert: core::ptr::null_mut(),
    };

    if (*pcsc).dwSize != core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTW>() as DWORD
        && (*pcsc).dwSize
            != (core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTW>()
                - core::mem::size_of::<HCERTSTORE>()) as DWORD
    {
        WARN!("unexpected size %ld\n", (*pcsc).dwSize);
        SetLastError((E_INVALIDARG) as DWORD);
        return core::ptr::null_mut();
    }
    if (*pcsc).dwFlags & CRYPTUI_SELECTCERT_MULTISELECT != 0 {
        FIXME!("ignoring CRYPTUI_SELECTCERT_MULTISELECT\n");
    }
    param.pcsc = pcsc;
    param.cert = core::ptr::null_mut();
    DialogBoxParamW(
        hInstance,
        MAKEINTRESOURCEW!(IDD_SELECT_CERT),
        (*pcsc).hwndParent,
        Some(select_cert_dlg_proc),
        &raw mut param as LPARAM,
    );
    param.cert
}

unsafe extern "C" fn free_prop_sheet_pages(pages: *mut PROPSHEETPAGEW, num: DWORD) {
    let mut i: DWORD;
    i = 0;
    while i < num {
        if !((*pages.offset(i as isize)).dwFlags & PSP_DLGINDIRECT != 0)
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_1.pszTemplate)
        {
            free(
                (*pages.offset(i as isize)).__bindgen_anon_1.pszTemplate
                    as *mut ::core::ffi::c_void,
            );
        }
        if ((*pages.offset(i as isize)).dwFlags & PSP_USEICONID != 0)
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_2.pszIcon)
        {
            free((*pages.offset(i as isize)).__bindgen_anon_2.pszIcon as *mut ::core::ffi::c_void);
        }
        if ((*pages.offset(i as isize)).dwFlags & PSP_USETITLE != 0)
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszTitle)
        {
            free((*pages.offset(i as isize)).pszTitle as *mut ::core::ffi::c_void);
        }
        if ((*pages.offset(i as isize)).dwFlags & PSP_USEHEADERTITLE != 0)
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderTitle)
        {
            free((*pages.offset(i as isize)).pszHeaderTitle as *mut ::core::ffi::c_void);
        }
        if ((*pages.offset(i as isize)).dwFlags & PSP_USEHEADERSUBTITLE != 0)
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderSubTitle)
        {
            free((*pages.offset(i as isize)).pszHeaderSubTitle as *mut ::core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }
    free(pages as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn prop_sheet_pages_AtoW(
    pages: LPCPROPSHEETPAGEA,
    num: DWORD,
) -> *mut PROPSHEETPAGEW {
    let mut psp: *mut PROPSHEETPAGEW = core::ptr::null_mut();
    let mut i: DWORD;
    let size: DWORD = (core::mem::size_of::<PROPSHEETPAGEW>() as DWORD).wrapping_mul(num);

    psp = malloc(size as size_t) as *mut PROPSHEETPAGEW;
    if psp.is_null() {
        return core::ptr::null_mut();
    }
    memcpy(
        psp as *mut core::ffi::c_void,
        pages as *const core::ffi::c_void,
        size as size_t,
    );
    i = 0;
    while i < num {
        if (*pages.offset(i as isize)).dwFlags & PSP_DLGINDIRECT == 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_1.pszTemplate)
        {
            (*psp.offset(i as isize)).__bindgen_anon_1.pszTemplate = core::ptr::null();
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEICONID != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_2.pszIcon)
        {
            (*psp.offset(i as isize)).__bindgen_anon_2.pszIcon = core::ptr::null();
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USETITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszTitle)
        {
            (*psp.offset(i as isize)).pszTitle = core::ptr::null();
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USECALLBACK != 0 {
            (*psp.offset(i as isize)).pfnCallback = None;
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEHEADERTITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderTitle)
        {
            (*psp.offset(i as isize)).pszHeaderTitle = core::ptr::null();
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEHEADERSUBTITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderSubTitle)
        {
            (*psp.offset(i as isize)).pszHeaderSubTitle = core::ptr::null();
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < num {
        if (*pages.offset(i as isize)).dwFlags & PSP_DLGINDIRECT == 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_1.pszTemplate)
        {
            (*psp.offset(i as isize)).__bindgen_anon_1.pszTemplate =
                strdupAtoW((*pages.offset(i as isize)).__bindgen_anon_1.pszTemplate);
            if (*psp.offset(i as isize))
                .__bindgen_anon_1
                .pszTemplate
                .is_null()
            {
                return error_path(psp, num);
            }
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEICONID != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).__bindgen_anon_2.pszIcon)
        {
            (*psp.offset(i as isize)).__bindgen_anon_2.pszIcon =
                strdupAtoW((*pages.offset(i as isize)).__bindgen_anon_2.pszIcon);
            if (*psp.offset(i as isize)).__bindgen_anon_2.pszIcon.is_null() {
                return error_path(psp, num);
            }
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USETITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszTitle)
        {
            (*psp.offset(i as isize)).pszTitle = strdupAtoW((*pages.offset(i as isize)).pszTitle);
            if (*psp.offset(i as isize)).pszTitle.is_null() {
                return error_path(psp, num);
            }
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USECALLBACK != 0 {
            FIXME!("ignoring pfnCallback\n");
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEHEADERTITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderTitle)
        {
            (*psp.offset(i as isize)).pszHeaderTitle =
                strdupAtoW((*pages.offset(i as isize)).pszHeaderTitle);
            if (*psp.offset(i as isize)).pszHeaderTitle.is_null() {
                return error_path(psp, num);
            }
        }
        if (*pages.offset(i as isize)).dwFlags & PSP_USEHEADERSUBTITLE != 0
            && !IS_INTRESOURCE!((*pages.offset(i as isize)).pszHeaderSubTitle)
        {
            (*psp.offset(i as isize)).pszHeaderSubTitle =
                strdupAtoW((*pages.offset(i as isize)).pszHeaderSubTitle);
            if (*psp.offset(i as isize)).pszHeaderSubTitle.is_null() {
                return error_path(psp, num);
            }
        }
        i = i.wrapping_add(1);
    }
    return psp;
}

unsafe fn error_path(psp: *mut PROPSHEETPAGEW, num: DWORD) -> *mut PROPSHEETPAGEW {
    free_prop_sheet_pages(
        (psp as *mut core::ffi::c_void).cast(),
        (num as size_t) as DWORD,
    );
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgSelectCertificateA(
    pcsc: PCCRYPTUI_SELECTCERTIFICATE_STRUCTA,
) -> PCCERT_CONTEXT {
    let mut cert: PCCERT_CONTEXT = core::ptr::null();
    let mut selCertInfo: CRYPTUI_SELECTCERTIFICATE_STRUCTW = core::mem::zeroed();
    let mut title: LPWSTR = core::ptr::null_mut();
    let mut display_str: LPWSTR = core::ptr::null_mut();
    let mut pages: *mut PROPSHEETPAGEW = core::ptr::null_mut();

    if (*pcsc).dwSize as usize != core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTA>()
        && (*pcsc).dwSize as usize
            != core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTA>()
                .wrapping_sub(core::mem::size_of::<HCERTSTORE>())
    {
        WARN!("unexpected size %ld\n", (*pcsc).dwSize);
        SetLastError(E_INVALIDARG as DWORD);
        return core::ptr::null_mut();
    }
    memcpy(
        core::ptr::addr_of_mut!(selCertInfo) as *mut core::ffi::c_void,
        pcsc as *const core::ffi::c_void,
        (*pcsc).dwSize as usize,
    );
    'error: {
        if !(*pcsc).szTitle.is_null() {
            title = strdupAtoW((*pcsc).szTitle as *const ::core::ffi::c_char);
            if title.is_null() {
                break 'error;
            }
            selCertInfo.szTitle = title as LPCWSTR;
        }
        if !(*pcsc).szDisplayString.is_null() {
            display_str = strdupAtoW((*pcsc).szDisplayString as *const ::core::ffi::c_char);
            if display_str.is_null() {
                break 'error;
            }
            selCertInfo.szDisplayString = display_str as LPCWSTR;
        }
        if (*pcsc).cPropSheetPages != 0 {
            pages = prop_sheet_pages_AtoW((*pcsc).rgPropSheetPages, (*pcsc).cPropSheetPages);
            if pages.is_null() {
                break 'error;
            }
            selCertInfo.rgPropSheetPages = pages as LPCPROPSHEETPAGEW;
        }
        cert = CryptUIDlgSelectCertificateW(core::ptr::addr_of_mut!(selCertInfo));
    }
    free(title as *mut core::ffi::c_void);
    free(display_str as *mut core::ffi::c_void);
    if (*pcsc).cPropSheetPages != 0 {
        free_prop_sheet_pages(pages, (*pcsc).cPropSheetPages);
    }
    return cert;
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIDlgSelectCertificateFromStore(
    mut hCertStore: HCERTSTORE,
    hwnd: HWND,
    pwszTitle: LPCWSTR,
    pwszDisplayString: LPCWSTR,
    dwDontUseColumn: DWORD,
    dwFlags: DWORD,
    pvReserved: *mut core::ffi::c_void,
) -> PCCERT_CONTEXT {
    let mut sc: CRYPTUI_SELECTCERTIFICATE_STRUCTW = core::mem::zeroed();

    memset(
        &raw mut sc as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTW>(),
    );

    sc.dwSize = core::mem::size_of::<CRYPTUI_SELECTCERTIFICATE_STRUCTW>() as DWORD;
    sc.hwndParent = hwnd;
    sc.dwFlags = dwFlags;
    sc.szTitle = pwszTitle;
    sc.szDisplayString = pwszDisplayString;
    sc.dwDontUseColumn = dwDontUseColumn;
    sc.cDisplayStores = 1;
    sc.rghDisplayStores = &raw mut hCertStore;
    return CryptUIDlgSelectCertificateW(&raw mut sc as PCCRYPTUI_SELECTCERTIFICATE_STRUCTW);
}

#[no_mangle]
pub unsafe extern "system" fn CryptUIWizDigitalSign(
    flags: DWORD,
    parent: HWND,
    title: LPCWSTR,
    info: PCCRYPTUI_WIZ_DIGITAL_SIGN_INFO,
    context: *mut PCCRYPTUI_WIZ_DIGITAL_SIGN_CONTEXT,
) -> BOOL {
    // FIXME("%ld %p %s %p %p: stub\n", flags, parent, debugstr_w(title), info, context);
    (FALSE as i32)
}
