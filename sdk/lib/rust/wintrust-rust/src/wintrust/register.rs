use crate::wintrust::asn::BOOL;
use crate::wintrust::asn::BYTE;
use crate::wintrust::crypt::CryptSIPCreateIndirectData;
use crate::wintrust::crypt::CryptSIPGetSignedDataMsg;
use crate::wintrust::crypt::CryptSIPPutSignedDataMsg;
use crate::wintrust::crypt::CryptSIPRemoveSignedDataMsg;
use crate::wintrust::crypt::CryptSIPVerifyIndirectData;
use crate::wintrust::asn::DWORD;
use crate::wintrust::asn::DWORD_PTR;
use crate::wintrust::asn::WVTAsn1CatMemberInfoDecode;
use crate::wintrust::asn::WVTAsn1CatMemberInfoEncode;
use crate::wintrust::asn::WVTAsn1CatNameValueDecode;
use crate::wintrust::asn::WVTAsn1CatNameValueEncode;
use crate::wintrust::asn::WVTAsn1SpcFinancialCriteriaInfoDecode;
use crate::wintrust::asn::WVTAsn1SpcFinancialCriteriaInfoEncode;
use crate::wintrust::asn::WVTAsn1SpcIndirectDataContentDecode;
use crate::wintrust::asn::WVTAsn1SpcIndirectDataContentEncode;
use crate::wintrust::asn::WVTAsn1SpcLinkDecode;
use crate::wintrust::asn::WVTAsn1SpcLinkEncode;
use crate::wintrust::asn::WVTAsn1SpcPeImageDataDecode;
use crate::wintrust::asn::WVTAsn1SpcPeImageDataEncode;
use crate::wintrust::asn::WVTAsn1SpcSpOpusInfoDecode;
use crate::wintrust::asn::WVTAsn1SpcSpOpusInfoEncode;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn wcsdup(s: *const WCHAR) -> *mut WCHAR;
}
extern "system" {
    fn CryptRegisterOIDFunction( dwEncodingType: DWORD, pszFuncName: LPCSTR, pszOID: LPCSTR, pwszDll: LPCWSTR, pszOverrideFuncName: LPCSTR, ) -> BOOL;
    fn CertOpenSystemStoreA(hProv: usize, szSubSystemProtocol: LPCSTR) -> *mut c_void;
}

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

pub const CRYPT_OID_ENCODE_OBJECT_FUNC: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"CryptDllEncodeObject\0")
};

pub const CRYPT_OID_DECODE_OBJECT_FUNC: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"CryptDllDecodeObject\0")
};

pub static szOID_SERVER_GATED_CRYPTO: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.10.3.3\0")
};

pub static szOID_SGC_NETSCAPE: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"2.16.840.1.113730.4.1\0")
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

pub static SP_POLICY_PROVIDER_DLL_NAME: [WCHAR; 13] = [
    'W' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut SoftpubInitialization: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubMessage: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubSignature: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubCertificate: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubCertCheck: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubFinalPolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubCleanup: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubDefCertInit: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut SoftpubDumpStructure: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut HTTPSCertificateTrust: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut HTTPSFinalProv: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut OfficeInitializePolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut OfficeCleanupPolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut DriverInitializePolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut DriverFinalPolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut DriverCleanupPolicy: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut GenericChainCertificateTrust: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut GenericChainFinalProv: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut NullCTRE: CRYPT_TRUST_REG_ENTRY = _CRYPT_TRUST_REG_ENTRY {
    cbStruct: 0 as DWORD,
    pwszDLLName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
    pwszFunctionName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
};

static mut Trust: [WCHAR; 49] = [
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Initialization: [WCHAR; 16] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Message: [WCHAR; 9] = [
    'M' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Signature: [WCHAR; 11] = [
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Certificate: [WCHAR; 13] = [
    'C' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut CertCheck: [WCHAR; 11] = [
    'C' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FinalPolicy: [WCHAR; 13] = [
    'F' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut DiagnosticPolicy: [WCHAR; 18] = [
    'D' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Cleanup: [WCHAR; 9] = [
    'C' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut DefaultId: [WCHAR; 10] = [
    'D' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut Dll: [WCHAR; 5] = [
    '$' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cache_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cache_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cache_cs_debug.ProcessLocksList,
            Blink: &raw mut cache_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cache_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cache_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut provider_cache: *mut provider_cache_entry =
    ::core::ptr::null::<provider_cache_entry>() as *mut provider_cache_entry;

static mut provider_cache_size: ::core::ffi::c_uint = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(wintrust): debug channel is provided by the crate's DPRINT macros; no declaration emitted here.

pub const WIN_SPUB_ACTION_PUBLISHED_SOFTWARE_NOBADUI: GUID = GUID {
    Data1: 0xc6b2e8d0,
    Data2: 0xe005,
    Data3: 0x11cf,
    Data4: [0xa1, 0x34, 0x00, 0xc0, 0x4f, 0xd7, 0xbf, 0x43],
};

#[repr(C)]
pub struct provider_cache_entry {
    pub guid: GUID,
    pub provider_functions: CRYPT_PROVIDER_FUNCTIONS,
}

unsafe extern "C" fn WINTRUST_InitRegStructs() {
    SoftpubInitialization.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubInitialization.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubInitialization.pwszFunctionName = wcsdup(SP_INIT_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubMessage.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubMessage.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubMessage.pwszFunctionName = wcsdup(SP_OBJTRUST_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubSignature.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubSignature.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubSignature.pwszFunctionName = wcsdup(SP_SIGTRUST_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubCertificate.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubCertificate.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubCertificate.pwszFunctionName = wcsdup(WT_PROVIDER_CERTTRUST_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubCertCheck.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubCertCheck.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubCertCheck.pwszFunctionName = wcsdup(SP_CHKCERT_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubFinalPolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubFinalPolicy.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubFinalPolicy.pwszFunctionName = wcsdup(SP_FINALPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubCleanup.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubCleanup.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubCleanup.pwszFunctionName = wcsdup(SP_CLEANUPPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubDefCertInit.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubDefCertInit.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubDefCertInit.pwszFunctionName = wcsdup(SP_GENERIC_CERT_INIT_FUNCTION.as_ptr()) as *mut WCHAR;

    SoftpubDumpStructure.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    SoftpubDumpStructure.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    SoftpubDumpStructure.pwszFunctionName = wcsdup(SP_TESTDUMPPOLICY_FUNCTION_TEST.as_ptr()) as *mut WCHAR;

    HTTPSCertificateTrust.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    HTTPSCertificateTrust.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    HTTPSCertificateTrust.pwszFunctionName = wcsdup(HTTPS_CERTTRUST_FUNCTION.as_ptr()) as *mut WCHAR;

    HTTPSFinalProv.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    HTTPSFinalProv.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    HTTPSFinalProv.pwszFunctionName = wcsdup(HTTPS_FINALPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;

    OfficeInitializePolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    OfficeInitializePolicy.pwszDLLName = wcsdup(OFFICE_POLICY_PROVIDER_DLL_NAME.as_ptr()) as *mut WCHAR;
    OfficeInitializePolicy.pwszFunctionName = wcsdup(OFFICE_INITPROV_FUNCTION.as_ptr()) as *mut WCHAR;

    OfficeCleanupPolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    OfficeCleanupPolicy.pwszDLLName = wcsdup(OFFICE_POLICY_PROVIDER_DLL_NAME.as_ptr()) as *mut WCHAR;
    OfficeCleanupPolicy.pwszFunctionName = wcsdup(OFFICE_CLEANUPPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;

    DriverInitializePolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    DriverInitializePolicy.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    DriverInitializePolicy.pwszFunctionName = wcsdup(DRIVER_INITPROV_FUNCTION.as_ptr()) as *mut WCHAR;

    DriverFinalPolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    DriverFinalPolicy.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    DriverFinalPolicy.pwszFunctionName = wcsdup(DRIVER_FINALPOLPROV_FUNCTION.as_ptr()) as *mut WCHAR;

    DriverCleanupPolicy.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    DriverCleanupPolicy.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    DriverCleanupPolicy.pwszFunctionName = wcsdup(DRIVER_CLEANUPPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;

    GenericChainCertificateTrust.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    GenericChainCertificateTrust.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    GenericChainCertificateTrust.pwszFunctionName = wcsdup(GENERIC_CHAIN_CERTTRUST_FUNCTION.as_ptr()) as *mut WCHAR;

    GenericChainFinalProv.cbStruct = ::core::mem::size_of::<CRYPT_TRUST_REG_ENTRY>() as DWORD;
    GenericChainFinalProv.pwszDLLName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;
    GenericChainFinalProv.pwszFunctionName = wcsdup(GENERIC_CHAIN_FINALPOLICY_FUNCTION.as_ptr()) as *mut WCHAR;
}
unsafe extern "C" fn WINTRUST_FreeRegStructs() {
    free(SoftpubInitialization.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubInitialization.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubMessage.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubMessage.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubSignature.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubSignature.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubCertificate.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubCertificate.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubCertCheck.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubCertCheck.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubFinalPolicy.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubFinalPolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubCleanup.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubCleanup.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubDefCertInit.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubDefCertInit.pwszFunctionName as *mut core::ffi::c_void);
    free(SoftpubDumpStructure.pwszDLLName as *mut core::ffi::c_void);
    free(SoftpubDumpStructure.pwszFunctionName as *mut core::ffi::c_void);
    free(HTTPSCertificateTrust.pwszDLLName as *mut core::ffi::c_void);
    free(HTTPSCertificateTrust.pwszFunctionName as *mut core::ffi::c_void);
    free(HTTPSFinalProv.pwszDLLName as *mut core::ffi::c_void);
    free(HTTPSFinalProv.pwszFunctionName as *mut core::ffi::c_void);
    free(OfficeInitializePolicy.pwszDLLName as *mut core::ffi::c_void);
    free(OfficeInitializePolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(OfficeCleanupPolicy.pwszDLLName as *mut core::ffi::c_void);
    free(OfficeCleanupPolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(DriverInitializePolicy.pwszDLLName as *mut core::ffi::c_void);
    free(DriverInitializePolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(DriverFinalPolicy.pwszDLLName as *mut core::ffi::c_void);
    free(DriverFinalPolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(DriverCleanupPolicy.pwszDLLName as *mut core::ffi::c_void);
    free(DriverCleanupPolicy.pwszFunctionName as *mut core::ffi::c_void);
    free(GenericChainCertificateTrust.pwszDLLName as *mut core::ffi::c_void);
    free(GenericChainCertificateTrust.pwszFunctionName as *mut core::ffi::c_void);
    free(GenericChainFinalProv.pwszDLLName as *mut core::ffi::c_void);
    free(GenericChainFinalProv.pwszFunctionName as *mut core::ffi::c_void);
}

unsafe extern "C" fn WINTRUST_Guid2Wstr(pgActionID: *const GUID, GuidString: *mut WCHAR) {
    static wszFormat: [u16; 52] = [
    0x007Bu16, 0x0025, 0x0030, 0x0038, 0x006C, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034,
    0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032,
    0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058,
    0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030,
    0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058,
    0x007D, 0x0000,
];

    wsprintfW(
        GuidString,
        wszFormat.as_ptr(),
        (*pgActionID).Data1,
        (*pgActionID).Data2 as core::ffi::c_uint,
        (*pgActionID).Data3 as core::ffi::c_uint,
        (*pgActionID).Data4[0 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[1 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[2 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[3 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[4 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[5 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[6 as usize] as core::ffi::c_uint,
        (*pgActionID).Data4[7 as usize] as core::ffi::c_uint,
    );
}

unsafe extern "C" fn WINTRUST_WriteProviderToReg(
    mut GuidString: *mut WCHAR,
    mut FunctionType: *const WCHAR,
    mut RegEntry: CRYPT_TRUST_REG_ENTRY,
) -> LONG {
    static Function: [u16; 10] = [0x0024u16, 0x0046, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
    let mut ProvKey: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut Key: HKEY = core::ptr::null_mut();
    let mut Res: LONG = (ERROR_SUCCESS) as LONG;

    /* Create the needed key string */
    ProvKey[0] = '\0' as u16;
    lstrcatW(core::ptr::addr_of_mut!(ProvKey) as *mut WCHAR, core::ptr::addr_of!(Trust) as *const WCHAR);
    lstrcatW(core::ptr::addr_of_mut!(ProvKey) as *mut WCHAR, FunctionType);
    lstrcatW(core::ptr::addr_of_mut!(ProvKey) as *mut WCHAR, GuidString);

    if RegEntry.pwszDLLName.is_null() || RegEntry.pwszFunctionName.is_null() {
        return ERROR_INVALID_PARAMETER as LONG;
    }

    'error_close_key: {
        Res = RegCreateKeyExW(
            HKEY_LOCAL_MACHINE as HKEY,
            core::ptr::addr_of_mut!(ProvKey) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            KEY_WRITE as REGSAM,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Key),
            core::ptr::null_mut(),
        ) as LONG;
        if Res != ERROR_SUCCESS as LONG {
            break 'error_close_key;
        }

        /* Create the $DLL entry */
        Res = RegSetValueExW(
            Key,
            core::ptr::addr_of!(Dll) as *const WCHAR,
            0 as DWORD,
            REG_SZ as DWORD,
            RegEntry.pwszDLLName as *mut BYTE,
            ((lstrlenW(RegEntry.pwszDLLName as LPCWSTR) + 1 as i32) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        ) as LONG;
        if Res != ERROR_SUCCESS as LONG {
            break 'error_close_key;
        }

        /* Create the $Function entry */
        Res = RegSetValueExW(
            Key,
            core::ptr::addr_of!(Function) as *const WCHAR,
            0 as DWORD,
            REG_SZ as DWORD,
            RegEntry.pwszFunctionName as *mut BYTE,
            ((lstrlenW(RegEntry.pwszFunctionName as LPCWSTR) + 1 as i32) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        ) as LONG;
    }

    RegCloseKey(Key);

    return Res;
}

#[no_mangle]
pub unsafe extern "system" fn WintrustAddActionID(
    pgActionID: *mut GUID,
    fdwFlags: DWORD,
    psProvInfo: *mut CRYPT_REGISTER_ACTIONID,
) -> BOOL {
    let mut GuidString: [WCHAR; 39] = [0; 39];
    let mut Res: LONG = 0;
    let mut WriteActionError: LONG = (ERROR_SUCCESS) as LONG;

    /* Some sanity checks.
     * We use the W2K3 last error as it makes more sense (W2K leaves the last error
     * as is).
     */
    if pgActionID.is_null()
        || psProvInfo.is_null()
        || ((*psProvInfo).cbStruct as usize != core::mem::size_of::<CRYPT_REGISTER_ACTIONID>())
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }

    /* Create this string only once, instead of in the helper function */
    WINTRUST_Guid2Wstr(pgActionID, core::ptr::addr_of_mut!(GuidString) as *mut WCHAR);

    /* Write the information to the registry */
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(Initialization) as *const WCHAR,
        (*psProvInfo).sInitProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(Message) as *const WCHAR,
        (*psProvInfo).sObjectProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(Signature) as *const WCHAR,
        (*psProvInfo).sSignatureProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(Certificate) as *const WCHAR,
        (*psProvInfo).sCertificateProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(CertCheck) as *const WCHAR,
        (*psProvInfo).sCertificatePolicyProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(FinalPolicy) as *const WCHAR,
        (*psProvInfo).sFinalPolicyProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(DiagnosticPolicy) as *const WCHAR,
        (*psProvInfo).sTestPolicyProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }
    Res = WINTRUST_WriteProviderToReg(
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
        core::ptr::addr_of!(Cleanup) as *const WCHAR,
        (*psProvInfo).sCleanupProvider,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteActionError = Res;
    }

    /* Testing (by restricting access to the registry for some keys) shows that the last failing function
     * will be used for last error.
     * If the flag WT_ADD_ACTION_ID_RET_RESULT_FLAG is set and there are errors when adding the action
     * we have to return FALSE. Errors includes both invalid entries as well as registry errors.
     * Testing also showed that one error doesn't stop the registry writes. Every action will be dealt with.
     */

    if WriteActionError != (ERROR_SUCCESS as LONG) {
        SetLastError(WriteActionError as DWORD);

        if fdwFlags == WT_ADD_ACTION_ID_RET_RESULT_FLAG as DWORD {
            return FALSE as BOOL;
        }
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn WINTRUST_RemoveProviderFromReg(
    GuidString: *mut WCHAR,
    FunctionType: *const WCHAR,
) {
    let mut ProvKey: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    /* Create the needed key string */
    ProvKey[0] = '\0' as WCHAR;
    lstrcatW(ProvKey.as_mut_ptr(), core::ptr::addr_of!(Trust) as *const WCHAR);
    lstrcatW(ProvKey.as_mut_ptr(), FunctionType);
    lstrcatW(ProvKey.as_mut_ptr(), GuidString);

    /* We don't care about success or failure */
    RegDeleteKeyW(
        HKEY_LOCAL_MACHINE,
        ProvKey.as_mut_ptr() as *mut WCHAR as LPCWSTR,
    );
}

#[no_mangle]
pub unsafe extern "system" fn WintrustRemoveActionID(mut pgActionID: *mut GUID) -> BOOL {
    let mut GuidString: [WCHAR; 39] = [0; 39];
    WINE_TRACE!("(%s)\n", debugstr_guid(pgActionID));
    if pgActionID.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (TRUE) as BOOL;
    }
    WINTRUST_Guid2Wstr(pgActionID, &raw mut GuidString as *mut WCHAR);
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const Initialization as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const Message as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const Signature as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const Certificate as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const CertCheck as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const FinalPolicy as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const DiagnosticPolicy as *const WCHAR,
    );
    WINTRUST_RemoveProviderFromReg(
        &raw mut GuidString as *mut WCHAR,
        &raw const Cleanup as *const WCHAR,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_WriteSingleUsageEntry(
    OID: LPCSTR,
    Value: *const WCHAR,
    Data: *mut WCHAR,
) -> LONG {
    static Usages: [WCHAR; 8] = [0x0055u16, 0x0073, 0x0061, 0x0067, 0x0065, 0x0073, 0x005C, 0x0000];
    let mut UsageKey: *mut WCHAR = core::ptr::null_mut();
    let mut Key: HKEY = core::ptr::null_mut();
    let mut Res: LONG = (ERROR_SUCCESS) as LONG;
    let mut OIDW: *mut WCHAR = core::ptr::null_mut();
    let mut Len: DWORD = 0;

    /* Turn OID into a wide-character string */
    Len = MultiByteToWideChar(
        CP_ACP,
        0,
        OID,
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;
    OIDW = malloc(
        (Len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP,
        0,
        OID,
        -1,
        OIDW,
        Len as core::ffi::c_int,
    );

    /* Allocate the needed space for UsageKey */
    UsageKey = malloc(
        ((wcslen(core::ptr::addr_of!(Trust) as *const WCHAR) as usize)
            .wrapping_add(wcslen(core::ptr::addr_of!(Usages) as *const WCHAR) as usize)
            .wrapping_add(Len as usize))
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    /* Create the key string */
    lstrcpyW(UsageKey as LPWSTR, core::ptr::addr_of!(Trust) as LPCWSTR);
    lstrcatW(UsageKey as LPWSTR, core::ptr::addr_of!(Usages) as LPCWSTR);
    lstrcatW(UsageKey as LPWSTR, OIDW as LPCWSTR);

    Res = RegCreateKeyExW(
        HKEY_LOCAL_MACHINE,
        UsageKey as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Key),
        core::ptr::null_mut(),
    ) as LONG;
    if Res == (ERROR_SUCCESS as LONG) {
        /* Create the Value entry */
        Res = RegSetValueExW(
            Key,
            Value as LPCWSTR,
            0,
            REG_SZ,
            Data as *mut BYTE,
            ((lstrlenW(Data as LPCWSTR) + 1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        ) as LONG;
    }
    RegCloseKey(Key);

    free(OIDW as *mut core::ffi::c_void);
    free(UsageKey as *mut core::ffi::c_void);

    return Res;
}

unsafe extern "C" fn WINTRUST_RegisterGenVerifyV2() -> BOOL {
    let mut RegisteredOK: BOOL = (TRUE) as BOOL;
    static mut ProvGUID: GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();
    let mut DefUsage: CRYPT_PROVIDER_REGDEFUSAGE = CRYPT_PROVIDER_REGDEFUSAGE {
        cbStruct: ::core::mem::size_of::<CRYPT_PROVIDER_REGDEFUSAGE>() as DWORD,
        pgActionID: core::ptr::addr_of_mut!(ProvGUID),
        pwszDllName: core::ptr::null_mut(),
        pwszLoadCallbackDataFunctionName: core::ptr::null_mut(),
        pwszFreeCallbackDataFunctionName: core::ptr::null_mut(),
    };

    ProvInfo.cbStruct = ::core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE;
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddDefaultForUsage(szOID_PKIX_KP_CODE_SIGNING.as_ptr(), core::ptr::addr_of_mut!(DefUsage)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }

    if WintrustAddActionID(core::ptr::addr_of_mut!(ProvGUID), 0, core::ptr::addr_of_mut!(ProvInfo)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }

    return RegisteredOK;
}

unsafe extern "C" fn WINTRUST_RegisterPublishedSoftware() -> BOOL {
    static mut ProvGUID: GUID = WIN_SPUB_ACTION_PUBLISHED_SOFTWARE;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE; // No diagnostic policy
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterPublishedSoftwareNoBadUi() -> BOOL {
    static mut ProvGUID: GUID = WIN_SPUB_ACTION_PUBLISHED_SOFTWARE_NOBADUI;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE; /* No diagnostic policy */
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterGenCertVerify() -> BOOL {
    static mut ProvGUID: GUID = WINTRUST_ACTION_GENERIC_CERT_VERIFY;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = ::core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubDefCertInit;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE; // No diagnostic policy
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterTrustProviderTest() -> BOOL {
    static mut ProvGUID: GUID = WINTRUST_ACTION_TRUSTPROVIDER_TEST;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = SoftpubDumpStructure;
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterHttpsProv() -> BOOL {
    let mut RegisteredOK: BOOL = TRUE as BOOL;
    static mut SoftpubLoadUsage: [CHAR; 28] = unsafe {
        ::core::mem::transmute::<[u8; 28], [CHAR; 28]>(*b"SoftpubLoadDefUsageCallData\0")
    };
    static mut SoftpubFreeUsage: [CHAR; 28] = unsafe {
        ::core::mem::transmute::<[u8; 28], [CHAR; 28]>(*b"SoftpubFreeDefUsageCallData\0")
    };
    static mut ProvGUID: GUID = HTTPSPROV_ACTION;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = _CRYPT_REGISTER_ACTIONID {
        cbStruct: 0,
        sInitProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sObjectProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sSignatureProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sCertificateProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sCertificatePolicyProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sFinalPolicyProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sTestPolicyProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
        sCleanupProvider: _CRYPT_TRUST_REG_ENTRY {
            cbStruct: 0,
            pwszDLLName: ::core::ptr::null_mut::<WCHAR>(),
            pwszFunctionName: ::core::ptr::null_mut::<WCHAR>(),
        },
    };
    let mut DefUsage: CRYPT_PROVIDER_REGDEFUSAGE = _CRYPT_PROVIDER_REGDEFUSAGE {
        cbStruct: core::mem::size_of::<CRYPT_PROVIDER_REGDEFUSAGE>() as DWORD,
        pgActionID: core::ptr::addr_of_mut!(ProvGUID),
        pwszDllName: ::core::ptr::null_mut::<WCHAR>(),
        pwszLoadCallbackDataFunctionName: core::ptr::addr_of_mut!(SoftpubLoadUsage) as *mut CHAR,
        pwszFreeCallbackDataFunctionName: core::ptr::addr_of_mut!(SoftpubFreeUsage) as *mut CHAR,
    };

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = HTTPSCertificateTrust;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = HTTPSFinalProv;
    ProvInfo.sTestPolicyProvider = NullCTRE; /* No diagnostic policy */
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    DefUsage.pwszDllName = wcsdup((SP_POLICY_PROVIDER_DLL_NAME).as_ptr()) as *mut WCHAR;

    if WintrustAddDefaultForUsage(szOID_PKIX_KP_SERVER_AUTH.as_ptr(), core::ptr::addr_of_mut!(DefUsage)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }
    if WintrustAddDefaultForUsage(szOID_PKIX_KP_CLIENT_AUTH.as_ptr(), core::ptr::addr_of_mut!(DefUsage)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }
    if WintrustAddDefaultForUsage(szOID_SERVER_GATED_CRYPTO.as_ptr(), core::ptr::addr_of_mut!(DefUsage)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }
    if WintrustAddDefaultForUsage(szOID_SGC_NETSCAPE.as_ptr(), core::ptr::addr_of_mut!(DefUsage)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }

    free(DefUsage.pwszDllName as *mut ::core::ffi::c_void);

    if WintrustAddActionID(core::ptr::addr_of_mut!(ProvGUID), 0 as DWORD, core::ptr::addr_of_mut!(ProvInfo)) == 0 {
        RegisteredOK = (FALSE) as BOOL;
    }

    return RegisteredOK;
}

unsafe extern "C" fn WINTRUST_RegisterOfficeSignVerify() -> BOOL {
    static mut ProvGUID: GUID = OFFICESIGN_ACTION_VERIFY;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = OfficeInitializePolicy;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = SoftpubFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE;
    ProvInfo.sCleanupProvider = OfficeCleanupPolicy;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterDriverVerify() -> BOOL {
    static mut ProvGUID: GUID = DRIVER_ACTION_VERIFY;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = DriverInitializePolicy;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = SoftpubCertificate;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = DriverFinalPolicy;
    ProvInfo.sTestPolicyProvider = NullCTRE;
    ProvInfo.sCleanupProvider = DriverCleanupPolicy;

    if WintrustAddActionID(
        core::ptr::addr_of_mut!(ProvGUID),
        0,
        core::ptr::addr_of_mut!(ProvInfo),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_RegisterGenChainVerify() -> BOOL {
    static mut ProvGUID: GUID = WINTRUST_ACTION_GENERIC_CHAIN_VERIFY;
    let mut ProvInfo: CRYPT_REGISTER_ACTIONID = core::mem::zeroed();

    ProvInfo.cbStruct = core::mem::size_of::<CRYPT_REGISTER_ACTIONID>() as DWORD;
    ProvInfo.sInitProvider = SoftpubInitialization;
    ProvInfo.sObjectProvider = SoftpubMessage;
    ProvInfo.sSignatureProvider = SoftpubSignature;
    ProvInfo.sCertificateProvider = GenericChainCertificateTrust;
    ProvInfo.sCertificatePolicyProvider = SoftpubCertCheck;
    ProvInfo.sFinalPolicyProvider = GenericChainFinalProv;
    ProvInfo.sTestPolicyProvider = NullCTRE; /* No diagnostic policy */
    ProvInfo.sCleanupProvider = SoftpubCleanup;

    if WintrustAddActionID(core::ptr::addr_of_mut!(ProvGUID), 0, core::ptr::addr_of_mut!(ProvInfo)) == 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WintrustAddDefaultForUsage(
    pszUsageOID: *const ::core::ffi::c_char,
    psDefUsage: *mut CRYPT_PROVIDER_REGDEFUSAGE,
) -> BOOL {
    static CBAlloc: [WCHAR; 22] = [
    0x0043u16, 0x0061, 0x006C, 0x006C, 0x0062, 0x0061, 0x0063, 0x006B, 0x0041, 0x006C,
    0x006C, 0x006F, 0x0063, 0x0046, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
    static CBFree: [WCHAR; 21] = [
    0x0043u16, 0x0061, 0x006C, 0x006C, 0x0062, 0x0061, 0x0063, 0x006B, 0x0046, 0x0072,
    0x0065, 0x0065, 0x0046, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0000,
];
    let mut Res: LONG = (ERROR_SUCCESS) as LONG;
    let mut WriteUsageError: LONG = (ERROR_SUCCESS) as LONG;
    let mut Len: DWORD;
    let mut GuidString: [WCHAR; 39] = [0; 39];

    /* Some sanity checks. */
    if pszUsageOID.is_null()
        || psDefUsage.is_null()
        || (*psDefUsage).pgActionID.is_null()
        || ((*psDefUsage).cbStruct as usize != core::mem::size_of::<CRYPT_PROVIDER_REGDEFUSAGE>() as usize)
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if !(*psDefUsage).pwszDllName.is_null() {
        Res = WINTRUST_WriteSingleUsageEntry(
            pszUsageOID as LPCSTR,
            core::ptr::addr_of!(Dll) as *const WCHAR,
            (*psDefUsage).pwszDllName,
        );
        if Res != (ERROR_SUCCESS as LONG) {
            WriteUsageError = Res;
        }
    }
    if !(*psDefUsage).pwszLoadCallbackDataFunctionName.is_null() {
        let mut CallbackW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        Len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*psDefUsage).pwszLoadCallbackDataFunctionName as LPCSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as DWORD;
        CallbackW = malloc(
            (Len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        ) as *mut WCHAR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*psDefUsage).pwszLoadCallbackDataFunctionName as LPCSTR,
            -(1 as ::core::ffi::c_int),
            CallbackW as LPWSTR,
            Len as ::core::ffi::c_int,
        );

        Res = WINTRUST_WriteSingleUsageEntry(
            pszUsageOID as LPCSTR,
            core::ptr::addr_of!(CBAlloc) as *const WCHAR,
            CallbackW,
        );
        if Res != (ERROR_SUCCESS as LONG) {
            WriteUsageError = Res;
        }

        free(CallbackW as *mut ::core::ffi::c_void);
    }
    if !(*psDefUsage).pwszFreeCallbackDataFunctionName.is_null() {
        let mut CallbackW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        Len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*psDefUsage).pwszFreeCallbackDataFunctionName as LPCSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as DWORD;
        CallbackW = malloc(
            (Len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        ) as *mut WCHAR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*psDefUsage).pwszFreeCallbackDataFunctionName as LPCSTR,
            -(1 as ::core::ffi::c_int),
            CallbackW as LPWSTR,
            Len as ::core::ffi::c_int,
        );

        Res = WINTRUST_WriteSingleUsageEntry(
            pszUsageOID as LPCSTR,
            core::ptr::addr_of!(CBFree) as *const WCHAR,
            CallbackW,
        );
        if Res != (ERROR_SUCCESS as LONG) {
            WriteUsageError = Res;
        }

        free(CallbackW as *mut ::core::ffi::c_void);
    }

    WINTRUST_Guid2Wstr(
        (*psDefUsage).pgActionID,
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
    );
    Res = WINTRUST_WriteSingleUsageEntry(
        pszUsageOID as LPCSTR,
        core::ptr::addr_of!(DefaultId) as *const WCHAR,
        core::ptr::addr_of_mut!(GuidString) as *mut WCHAR,
    );
    if Res != (ERROR_SUCCESS as LONG) {
        WriteUsageError = Res;
    }

    if WriteUsageError != (ERROR_SUCCESS as LONG) {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_ReadProviderFromReg(
    mut GuidString: *mut WCHAR,
    mut FunctionType: *const WCHAR,
) -> FARPROC {
    let mut ProvKey: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut DllName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut FunctionName: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut Key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut Res: LONG = ERROR_SUCCESS as LONG;
    let mut Size: DWORD = 0;
    let mut Lib: HMODULE = ::core::ptr::null_mut::<HINSTANCE__>();
    let mut Func: FARPROC = None;

    /* Create the needed key string */
    ProvKey[0 as usize] = '\0' as WCHAR;
    lstrcatW(&raw mut ProvKey as LPWSTR, &raw const Trust as LPCWSTR);
    lstrcatW(&raw mut ProvKey as LPWSTR, FunctionType as LPCWSTR);
    lstrcatW(&raw mut ProvKey as LPWSTR, GuidString as LPCWSTR);

    Res = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        &raw mut ProvKey as *mut WCHAR as LPCWSTR,
        0,
        KEY_READ,
        &raw mut Key,
    ) as LONG;
    if Res != ERROR_SUCCESS as LONG {
        return None;
    }

    /* Read the $DLL entry */
    Size = ::core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    Res = RegQueryValueExW(
        Key,
        &raw const Dll as LPCWSTR,
        ::core::ptr::null_mut::<DWORD>(),
        ::core::ptr::null_mut::<DWORD>(),
        &raw mut DllName as *mut WCHAR as LPBYTE,
        &raw mut Size,
    ) as LONG;
    'error_close_key: {
        if Res != ERROR_SUCCESS as LONG {
            break 'error_close_key;
        }

        /* Read the $Function entry */
        Size = ::core::mem::size_of::<[::core::ffi::c_char; (MAX_PATH) as _]>() as DWORD;
        Res = RegQueryValueExA(
            Key,
            b"$Function\0" as *const u8 as LPCSTR,
            ::core::ptr::null_mut::<DWORD>(),
            ::core::ptr::null_mut::<DWORD>(),
            &raw mut FunctionName as *mut ::core::ffi::c_char as LPBYTE,
            &raw mut Size,
        ) as LONG;
        if Res != ERROR_SUCCESS as LONG {
            break 'error_close_key;
        }

        /* Load the library - there appears to be no way to close a provider, so
         * just leak the module handle.
         */
        Lib = LoadLibraryW(&raw mut DllName as *mut WCHAR as LPCWSTR) as HMODULE;
        Func = GetProcAddress(
            Lib as HINSTANCE,
            &raw mut FunctionName as *mut ::core::ffi::c_char as LPCSTR,
        );
    }

    RegCloseKey(Key);

    return Func;
}
unsafe extern "system" fn WINTRUST_Alloc(cb: DWORD) -> *mut core::ffi::c_void {
    return calloc(1 as usize, cb as usize) as *mut core::ffi::c_void;
}
unsafe extern "system" fn WINTRUST_Free(p: *mut core::ffi::c_void) {
    free(p);
}

#[no_mangle]
pub unsafe extern "system" fn WintrustLoadFunctionPointers(
    mut pgActionID: *mut GUID,
    mut pPfns: *mut CRYPT_PROVIDER_FUNCTIONS,
) -> BOOL {
    let mut GuidString: [WCHAR; 39] = [0; 39];
    let mut cached: BOOL = (FALSE) as BOOL;
    let mut i: ::core::ffi::c_uint;

    TRACE!("(%s %p)\n", debugstr_guid(pgActionID), pPfns);

    if pPfns.is_null() {
        return (FALSE) as BOOL;
    }
    if pgActionID.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    if (*pPfns).cbStruct as usize != ::core::mem::size_of::<CRYPT_PROVIDER_FUNCTIONS>() as usize {
        return (FALSE) as BOOL;
    }

    EnterCriticalSection(&raw mut cache_cs);
    i = 0 as ::core::ffi::c_uint;
    while i < provider_cache_size {
        if IsEqualGUID!(
            &raw const (*provider_cache.offset(i as isize)).guid,
            pgActionID as *const GUID,
        ) != false
        {
            TRACE!("Using cached data.\n");
            *pPfns = (*provider_cache.offset(i as isize)).provider_functions;
            cached = (TRUE) as BOOL;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    LeaveCriticalSection(&raw mut cache_cs);
    if cached != 0 {
        return (TRUE) as BOOL;
    }

    /* Create this string only once, instead of in the helper function */
    WINTRUST_Guid2Wstr(pgActionID, &raw mut GuidString as *mut WCHAR);

    /* Get the function pointers from the registry, where applicable */
    (*pPfns).pfnAlloc = Some(WINTRUST_Alloc);
    (*pPfns).pfnFree = Some(WINTRUST_Free);
    (*pPfns).pfnAddStore2Chain = Some(WINTRUST_AddStore);
    (*pPfns).pfnAddSgnr2Chain = Some(WINTRUST_AddSgnr);
    (*pPfns).pfnAddCert2Chain = Some(WINTRUST_AddCert);
    (*pPfns).pfnAddPrivData2Chain = Some(WINTRUST_AddPrivData);
    (*pPfns).psUIpfns = ::core::ptr::null_mut::<_CRYPT_PROVUI_FUNCS>();
    (*pPfns).pfnInitialize = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_INIT_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const Initialization as *const WCHAR,
        ),
    );
    (*pPfns).pfnObjectTrust = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_OBJTRUST_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const Message as *const WCHAR,
        ),
    );
    (*pPfns).pfnSignatureTrust = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_SIGTRUST_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const Signature as *const WCHAR,
        ),
    );
    (*pPfns).pfnCertificateTrust = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_CERTTRUST_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const Certificate as *const WCHAR,
        ),
    );
    (*pPfns).pfnCertCheckPolicy = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_CERTCHKPOLICY_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const CertCheck as *const WCHAR,
        ),
    );
    (*pPfns).pfnFinalPolicy = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_FINALPOLICY_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const FinalPolicy as *const WCHAR,
        ),
    );
    (*pPfns).pfnTestFinalPolicy = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_TESTFINALPOLICY_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const DiagnosticPolicy as *const WCHAR,
        ),
    );
    (*pPfns).pfnCleanupPolicy = ::core::mem::transmute::<FARPROC, PFN_PROVIDER_CLEANUP_CALL>(
        WINTRUST_ReadProviderFromReg(
            &raw mut GuidString as *mut WCHAR,
            &raw const Cleanup as *const WCHAR,
        ),
    );

    EnterCriticalSection(&raw mut cache_cs);
    i = 0 as ::core::ffi::c_uint;
    while i < provider_cache_size {
        if IsEqualGUID!(
            &raw const (*provider_cache.offset(i as isize)).guid,
            pgActionID as *const GUID,
        ) != false
        {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i == provider_cache_size {
        let mut new: *mut provider_cache_entry = ::core::ptr::null_mut::<provider_cache_entry>();

        new = realloc(
            provider_cache as *mut ::core::ffi::c_void,
            (provider_cache_size.wrapping_add(1) as size_t)
                .wrapping_mul(::core::mem::size_of::<provider_cache_entry>() as size_t),
        ) as *mut provider_cache_entry;
        if !new.is_null() {
            provider_cache = new as *mut provider_cache_entry;
            (*provider_cache.offset(provider_cache_size as isize)).guid = *pgActionID;
            (*provider_cache.offset(provider_cache_size as isize)).provider_functions = *pPfns;
            provider_cache_size = provider_cache_size.wrapping_add(1);
        }
    }
    LeaveCriticalSection(&raw mut cache_cs);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn WINTRUST_SIPPAddProvider(Subject: *mut GUID, MagicNumber: *mut WCHAR) -> BOOL {
    static mut CryptSIPGetSignedDataMsg: [u16; 25] = [
    0x0043u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0053, 0x0049, 0x0050, 0x0047, 0x0065,
    0x0074, 0x0053, 0x0069, 0x0067, 0x006E, 0x0065, 0x0064, 0x0044, 0x0061, 0x0074,
    0x0061, 0x004D, 0x0073, 0x0067, 0x0000,
];
    static mut CryptSIPPutSignedDataMsg: [u16; 25] = [
    0x0043u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0053, 0x0049, 0x0050, 0x0050, 0x0075,
    0x0074, 0x0053, 0x0069, 0x0067, 0x006E, 0x0065, 0x0064, 0x0044, 0x0061, 0x0074,
    0x0061, 0x004D, 0x0073, 0x0067, 0x0000,
];
    static mut CryptSIPCreateIndirectData: [u16; 27] = [
    0x0043u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0053, 0x0049, 0x0050, 0x0043, 0x0072,
    0x0065, 0x0061, 0x0074, 0x0065, 0x0049, 0x006E, 0x0064, 0x0069, 0x0072, 0x0065,
    0x0063, 0x0074, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
    static mut CryptSIPVerifyIndirectData: [u16; 27] = [
    0x0043u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0053, 0x0049, 0x0050, 0x0056, 0x0065,
    0x0072, 0x0069, 0x0066, 0x0079, 0x0049, 0x006E, 0x0064, 0x0069, 0x0072, 0x0065,
    0x0063, 0x0074, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
    static mut CryptSIPRemoveSignedDataMsg: [u16; 28] = [
    0x0043u16, 0x0072, 0x0079, 0x0070, 0x0074, 0x0053, 0x0049, 0x0050, 0x0052, 0x0065,
    0x006D, 0x006F, 0x0076, 0x0065, 0x0053, 0x0069, 0x0067, 0x006E, 0x0065, 0x0064,
    0x0044, 0x0061, 0x0074, 0x0061, 0x004D, 0x0073, 0x0067, 0x0000,
];
    let mut NewProv: SIP_ADD_NEWPROVIDER = SIP_ADD_NEWPROVIDER_ {
        cbStruct: 0,
        pgSubject: core::ptr::null_mut::<GUID>(),
        pwszDLLFileName: core::ptr::null_mut::<WCHAR>(),
        pwszMagicNumber: core::ptr::null_mut::<WCHAR>(),
        pwszIsFunctionName: core::ptr::null_mut::<WCHAR>(),
        pwszGetFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszPutFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszCreateFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszVerifyFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszRemoveFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszIsFunctionNameFmt2: core::ptr::null_mut::<WCHAR>(),
        pwszGetCapFuncName: core::ptr::null_mut::<WCHAR>(),
    };
    let mut Ret: BOOL = 0;

    /* Clear and initialize the structure */
    memset(
        core::ptr::addr_of_mut!(NewProv) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SIP_ADD_NEWPROVIDER>() as usize,
    );
    NewProv.cbStruct = core::mem::size_of::<SIP_ADD_NEWPROVIDER>() as DWORD;
    NewProv.pwszDLLFileName =
        wcsdup(SP_POLICY_PROVIDER_DLL_NAME.as_ptr() as *const WCHAR) as *mut WCHAR;
    /* Fill the structure */
    NewProv.pgSubject = Subject;
    NewProv.pwszMagicNumber = MagicNumber;
    NewProv.pwszIsFunctionName = core::ptr::null_mut::<WCHAR>();
    NewProv.pwszGetFuncName = core::ptr::addr_of_mut!(CryptSIPGetSignedDataMsg) as *mut WCHAR;
    NewProv.pwszPutFuncName = core::ptr::addr_of_mut!(CryptSIPPutSignedDataMsg) as *mut WCHAR;
    NewProv.pwszCreateFuncName = core::ptr::addr_of_mut!(CryptSIPCreateIndirectData) as *mut WCHAR;
    NewProv.pwszVerifyFuncName = core::ptr::addr_of_mut!(CryptSIPVerifyIndirectData) as *mut WCHAR;
    NewProv.pwszRemoveFuncName = core::ptr::addr_of_mut!(CryptSIPRemoveSignedDataMsg) as *mut WCHAR;
    NewProv.pwszIsFunctionNameFmt2 = core::ptr::null_mut::<WCHAR>();
    NewProv.pwszGetCapFuncName = core::ptr::null_mut::<WCHAR>();

    Ret = CryptSIPAddProvider(core::ptr::addr_of_mut!(NewProv));

    free(NewProv.pwszDLLFileName as *mut core::ffi::c_void);

    return Ret;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    static mut Unknown1: GUID = GUID {
        Data1: 0xDE351A42,
        Data2: 0x8E59,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut Unknown2: GUID = GUID {
        Data1: 0xC689AABA,
        Data2: 0x8E78,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut Unknown3: GUID = GUID {
        Data1: 0xC689AAB8,
        Data2: 0x8E78,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut Unknown4: GUID = GUID {
        Data1: 0xC689AAB9,
        Data2: 0x8E78,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut Unknown5: GUID = GUID {
        Data1: 0xDE351A43,
        Data2: 0x8E59,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0x47,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut Unknown6: GUID = GUID {
        Data1: 0x9BA61D3F,
        Data2: 0xE73A,
        Data3: 0x11D0,
        Data4: [
            0x8C,
            0xD2,
            0x00,
            0xC0,
            0x4F,
            0xC2,
            0x95,
            0xEE,
        ],
    };
    static mut MagicNumber2: [WCHAR; 5] = [0x004Du16, 0x0053, 0x0043, 0x0046, 0x0000];
    static mut MagicNumber3: [WCHAR; 11] = [
    0x0030u16, 0x0078, 0x0030, 0x0030, 0x0030, 0x0030, 0x0034, 0x0035, 0x0035, 0x0030,
    0x0000,
];
    static mut CafeBabe: [WCHAR; 11] = [
    0x0030u16, 0x0078, 0x0063, 0x0061, 0x0066, 0x0065, 0x0062, 0x0061, 0x0062, 0x0065,
    0x0000,
];

    let mut CryptRegisterRes: HRESULT = S_OK;
    let mut TrustProviderRes: HRESULT = S_OK;
    let mut SIPAddProviderRes: HRESULT = S_OK;
    let mut crypt_provider: HCRYPTPROV = 0;
    let mut ret: BOOL;

    'add_trust_providers: {
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_PE_IMAGE_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcPeImageDataEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_PE_IMAGE_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcPeImageDataDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_PE_IMAGE_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcPeImageDataEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_PE_IMAGE_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcPeImageDataDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_CAB_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_CAB_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_CAB_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_CAB_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_JAVA_CLASS_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_JAVA_CLASS_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_JAVA_CLASS_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_JAVA_CLASS_DATA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_LINK_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_LINK_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_LINK_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_LINK_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcLinkDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SIGINFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSigInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SIGINFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSigInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SIGINFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSigInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SIGINFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSigInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_INDIRECT_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcIndirectDataContentEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_INDIRECT_DATA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcIndirectDataContentDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_INDIRECT_DATA_CONTENT_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcIndirectDataContentEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_INDIRECT_DATA_CONTENT_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcIndirectDataContentDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SP_AGENCY_INFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpAgencyInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SP_AGENCY_INFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpAgencyInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SP_AGENCY_INFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpAgencyInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SP_AGENCY_INFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpAgencyInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_MINIMAL_CRITERIA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcMinimalCriteriaInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_MINIMAL_CRITERIA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcMinimalCriteriaInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_MINIMAL_CRITERIA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcMinimalCriteriaInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_MINIMAL_CRITERIA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcMinimalCriteriaInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_FINANCIAL_CRITERIA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcFinancialCriteriaInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_FINANCIAL_CRITERIA_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcFinancialCriteriaInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_FINANCIAL_CRITERIA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcFinancialCriteriaInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_FINANCIAL_CRITERIA_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcFinancialCriteriaInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_STATEMENT_TYPE_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcStatementTypeEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_STATEMENT_TYPE_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcStatementTypeDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_STATEMENT_TYPE_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcStatementTypeEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_STATEMENT_TYPE_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcStatementTypeDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), CAT_NAMEVALUE_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatNameValueEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), CAT_NAMEVALUE_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatNameValueDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), CAT_NAMEVALUE_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatNameValueEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), CAT_NAMEVALUE_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatNameValueDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), CAT_MEMBERINFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatMemberInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), CAT_MEMBERINFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatMemberInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), CAT_MEMBERINFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatMemberInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), CAT_MEMBERINFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1CatMemberInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SP_OPUS_INFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpOpusInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SP_OPUS_INFO_OBJID.as_ptr() as LPCSTR, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpOpusInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
        loop {
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_ENCODE_OBJECT_FUNC).as_ptr(), SPC_SP_OPUS_INFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpOpusInfoEncode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if CryptRegisterOIDFunction(X509_ASN_ENCODING, (CRYPT_OID_DECODE_OBJECT_FUNC).as_ptr(), SPC_SP_OPUS_INFO_STRUCT, (SP_POLICY_PROVIDER_DLL_NAME).as_ptr(), b"WVTAsn1SpcSpOpusInfoDecode\0".as_ptr() as LPCSTR) == 0 {
                CryptRegisterRes = HRESULT_FROM_WIN32!(GetLastError());
                break 'add_trust_providers;
            }
            if (0) == 0 { break; }
        }
    }

    /* Create the necessary action registry structures */
    WINTRUST_InitRegStructs();

    /* Register several Trust Provider actions */
    if WINTRUST_RegisterGenVerifyV2() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterPublishedSoftware() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterPublishedSoftwareNoBadUi() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterGenCertVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterTrustProviderTest() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterHttpsProv() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterOfficeSignVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterDriverVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterGenChainVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }

    /* Free the registry structures */
    WINTRUST_FreeRegStructs();

    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown1), core::ptr::null_mut()) == 0 {
        SIPAddProviderRes = S_FALSE;
    }
    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown2), core::ptr::addr_of_mut!(MagicNumber2) as *mut WCHAR) == 0 {
        SIPAddProviderRes = S_FALSE;
    }
    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown3), core::ptr::addr_of_mut!(MagicNumber3) as *mut WCHAR) == 0 {
        SIPAddProviderRes = S_FALSE;
    }
    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown4), core::ptr::addr_of_mut!(CafeBabe) as *mut WCHAR) == 0 {
        SIPAddProviderRes = S_FALSE;
    }
    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown5), core::ptr::addr_of_mut!(CafeBabe) as *mut WCHAR) == 0 {
        SIPAddProviderRes = S_FALSE;
    }
    if WINTRUST_SIPPAddProvider(core::ptr::addr_of_mut!(Unknown6), core::ptr::addr_of_mut!(CafeBabe) as *mut WCHAR) == 0 {
        SIPAddProviderRes = S_FALSE;
    }

    /* Create a dummy context to force creation of the MachineGuid registry key. */
    ret = CryptAcquireContextW(core::ptr::addr_of_mut!(crypt_provider), core::ptr::null(), core::ptr::null(), PROV_RSA_FULL, CRYPT_VERIFYCONTEXT);
    if ret != 0 {
        CryptReleaseContext(crypt_provider, 0);
    } else {
        ERR!("Failed to acquire cryptographic context: %lu\n", GetLastError());
    }

    /* The first look into the machine's root store fills it with the certificates that come with the
     * system. Setup, which may write there, does that here: an ordinary user could not. */
    let roots = CertOpenSystemStoreA(0, c"Root".as_ptr() as LPCSTR);
    if roots.is_null() {
        ERR!("Failed to open the root store: %lu\n", GetLastError());
    } else {
        CertCloseStore(roots, 0);
    }

    /* If CryptRegisterRes is not S_OK it will always overrule the return value. */
    if CryptRegisterRes != S_OK {
        return CryptRegisterRes;
    } else if SIPAddProviderRes == S_OK {
        return TrustProviderRes;
    } else {
        return SIPAddProviderRes;
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubDllRegisterServer() -> HRESULT {
    let mut TrustProviderRes: HRESULT = S_OK;

    /* Create the necessary action registry structures */
    WINTRUST_InitRegStructs();

    /* Register several Trust Provider actions */
    if WINTRUST_RegisterGenVerifyV2() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterPublishedSoftware() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterPublishedSoftwareNoBadUi() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterGenCertVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterTrustProviderTest() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterHttpsProv() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterOfficeSignVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterDriverVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }
    if WINTRUST_RegisterGenChainVerify() == 0 {
        TrustProviderRes = S_FALSE;
    }

    /* Free the registry structures */
    WINTRUST_FreeRegStructs();

    return TrustProviderRes;
}

#[no_mangle]
pub unsafe extern "system" fn SoftpubDllUnregisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn mscat32DllRegisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn mscat32DllUnregisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn mssip32DllRegisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn mssip32DllUnregisterServer() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}
