// CQueryAssociations — IQueryAssociations over the HKCR association registry.
// Hand-stitched module: machine scaffold (interfaces/vtable/thunks/refcount/activation)
// kept from the cached translation; GetString hand-ported from
// dll/win32/shell32/CQueryAssociations.cpp:233-471 (the cached body was damaged);
// helper bodies repaired in place. See CQueryAssociations-stitch-report.md.
//
// Upstream 93f96e592b2 ("Implement IQueryAssociations::GetKey and more ASSOCSTR's") is
// hand-ported in on top of that: GetKey, the base-class chain (TryBaseClass/m_pBaseClass),
// the ClassesRegKey/OpenClassKey/OpenShellVerbKey registry helpers, the AssocCreateElement*
// helpers, ReturnRegData, Reset/DuplicateHKey, ASSOCSTR_INFOTIP and ASSOCDATA_
// NOACTIVATEHANDLER/QUERYCLASSSTORE/VALUE. Line refs below ("cpp:N") are to the CURRENT
// dll/win32/shell32/CQueryAssociations.cpp (== 93f96e592b2). Build configuration assumed,
// as in the C: DLL_EXPORT_VERSION = 0x502 (sdk/cmake/config.cmake:70) and
// SHELL32_CAssocElement_Version = _WIN32_WINNT_WINXP (evalcmd.h), so every
// `#if ... >= _WIN32_WINNT_VISTA` arm of the C is compiled out and is not ported.

use core::ffi::c_void;
// One declaration per external symbol: island.rs.
use crate::island::AssocCreate;
use crate::island::CLSIDFromString;
use crate::island::CLSID_AssocApplicationElement;
use crate::island::CLSID_AssocProgidElement;
use crate::island::GetLastError;
use crate::island::GetVersion;
use crate::island::HeapAlloc;
use crate::island::HKEY_LOCAL_MACHINE;
use crate::island::IID_IAssociationElementOld;
use crate::island::IID_IObjectWithQuerySource;
use crate::island::IID_IObjectWithRegistryKeyOld;
use crate::island::IID_IPersistString2;
use crate::island::IID_IQuerySourceOld;
use crate::island::LoadStringW;
use crate::island::PathGetArgsW;
use crate::island::PathRemoveExtensionW;
use crate::island::QuerySourceCreateFromKey;
use crate::island::RegCloseKey;
use crate::island::RegGetValueW;
use crate::island::RegOpenKeyExW;
use crate::island::SHQueryValueExW;
use crate::island::SHRegDuplicateHKey as SHRegDuplicateHKeyRaw;
use crate::island::SHRegGetValueW;
use crate::island::SRRF;
use crate::island::StrCmpNIW;
use crate::island::VerQueryValueW;
use crate::island::lstrlenW;
use crate::win32::PathFindFileNameW;
// utils.h / shellutils.h inlines, already ported once for the crate.
use crate::default_context_menu_support::{HResultFromWin32, IS_INTRESOURCE, RegKeyExists, RegValueExists};
use crate::wine::classes::HCR_GetDefaultVerbW;
use crate::wine::shellole::{SHAlloc, SHFree};
use crate::shellcom::*;
use crate::types::*;

// Deterministic from shlwapi.h
#[repr(C)]
pub struct IQueryAssociations {
    pub lpVtbl: *const IQueryAssociationsVtbl,
}
#[repr(C)]
pub struct IQueryAssociationsVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut IQueryAssociations, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IQueryAssociations) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IQueryAssociations) -> ULONG,
    pub Init: unsafe extern "system" fn(This: *mut IQueryAssociations, flags: ASSOCF, pszAssoc: LPCWSTR, hkProgid: HKEY, hwnd: HWND) -> HRESULT,
    pub GetString: unsafe extern "system" fn(This: *mut IQueryAssociations, flags: ASSOCF, str: ASSOCSTR, pszExtra: LPCWSTR, pszOut: LPWSTR, pcchOut: *mut DWORD) -> HRESULT,
    pub GetKey: unsafe extern "system" fn(This: *mut IQueryAssociations, flags: ASSOCF, key: ASSOCKEY, pszExtra: LPCWSTR, phkeyOut: *mut HKEY) -> HRESULT,
    pub GetData: unsafe extern "system" fn(This: *mut IQueryAssociations, flags: ASSOCF, data: ASSOCDATA, pszExtra: LPCWSTR, pvOut: LPVOID, pcbOut: *mut DWORD) -> HRESULT,
    pub GetEnum: unsafe extern "system" fn(This: *mut IQueryAssociations, flags: ASSOCF, assocenum: ASSOCENUM, pszExtra: LPCWSTR, riid: REFIID, ppvOut: *mut LPVOID) -> HRESULT,
}
extern "C" {
    pub static IID_IQueryAssociations: IID;
}

// Deterministic COM scaffold for CQueryAssociations; method bodies are generated separately.
extern "system" {
    fn GetProcessHeap() -> HANDLE;
    fn HeapFree(heap: HANDLE, flags: DWORD, memory: *mut core::ffi::c_void) -> BOOL;
    fn Shell32RustObjectLock();
    fn Shell32RustObjectUnlock();
}
extern "C" {
    pub static IID_IUnknown: IID;
}

// CQueryAssociations.h. Rust-owned layout: no C++ code reads these fields (shell32.cpp's
// CQueryAssociationsRustEntry only borrows the C++ class for its _CreatorClass, and every
// instance comes from CQueryAssociations_CreateInstance below).
#[repr(C)]
pub struct CQueryAssociations {
    pub IQueryAssociations_iface: IQueryAssociations,
    pub ref_count: core::sync::atomic::AtomicI32,
    pub hkeySource: HKEY,
    pub hkeyProgID: HKEY,
    /// `CComPtr<CQueryAssociations> m_pBaseClass` — owns one reference; released by the dtor
    /// (NOT by Reset(), exactly as in the C++: Init() keeps a previously found base class).
    pub m_pBaseClass: *mut CQueryAssociations,
    pub m_InitFlags: ASSOCF,
    pub m_InitType: BYTE,
    pub m_SkipBaseClass: bool,
}

unsafe extern "system" fn CQueryAssociations_IQueryAssociations_QueryInterface(This: *mut IQueryAssociations, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_AddRef(This: *mut IQueryAssociations) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_AddRef(this)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_Release(This: *mut IQueryAssociations) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_Release(this)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_Init(This: *mut IQueryAssociations, flags: ASSOCF, pszAssoc: LPCWSTR, hkProgid: HKEY, hwnd: HWND) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_Init_body(this, flags, pszAssoc, hkProgid, hwnd)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_GetString(This: *mut IQueryAssociations, flags: ASSOCF, str: ASSOCSTR, pszExtra: LPCWSTR, pszOut: LPWSTR, pcchOut: *mut DWORD) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_GetString_body(this, flags, str, pszExtra, pszOut, pcchOut)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_GetKey(This: *mut IQueryAssociations, flags: ASSOCF, key: ASSOCKEY, pszExtra: LPCWSTR, phkeyOut: *mut HKEY) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_GetKey_body(this, flags, key, pszExtra, phkeyOut)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_GetData(This: *mut IQueryAssociations, flags: ASSOCF, data: ASSOCDATA, pszExtra: LPCWSTR, pvOut: LPVOID, pcbOut: *mut DWORD) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_GetData_body(this, flags, data, pszExtra, pvOut, pcbOut)
}
unsafe extern "system" fn CQueryAssociations_IQueryAssociations_GetEnum(This: *mut IQueryAssociations, flags: ASSOCF, assocenum: ASSOCENUM, pszExtra: LPCWSTR, riid: REFIID, ppvOut: *mut LPVOID) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;
    CQueryAssociations_GetEnum_body(this, flags, assocenum, pszExtra, riid, ppvOut)
}

pub static CQUERYASSOCIATIONS_IQUERYASSOCIATIONS_VTBL: IQueryAssociationsVtbl = IQueryAssociationsVtbl {
    QueryInterface: CQueryAssociations_IQueryAssociations_QueryInterface,
    AddRef: CQueryAssociations_IQueryAssociations_AddRef,
    Release: CQueryAssociations_IQueryAssociations_Release,
    Init: CQueryAssociations_IQueryAssociations_Init,
    GetString: CQueryAssociations_IQueryAssociations_GetString,
    GetKey: CQueryAssociations_IQueryAssociations_GetKey,
    GetData: CQueryAssociations_IQueryAssociations_GetData,
    GetEnum: CQueryAssociations_IQueryAssociations_GetEnum,
};

unsafe fn CQueryAssociations_QueryInterface(
    this: *mut CQueryAssociations, riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IUnknown)) || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IQueryAssociations)) {
        *ppv = core::ptr::addr_of_mut!((*this).IQueryAssociations_iface) as *mut core::ffi::c_void;
    }
    else { return E_NOINTERFACE; }
    CQueryAssociations_AddRef(this);
    S_OK
}

unsafe fn CQueryAssociations_AddRef(this: *mut CQueryAssociations) -> ULONG {
    (*this).ref_count.fetch_add(1, core::sync::atomic::Ordering::SeqCst) as ULONG + 1
}

unsafe fn CQueryAssociations_Release(this: *mut CQueryAssociations) -> ULONG {
    let refs = (*this).ref_count.fetch_sub(1, core::sync::atomic::Ordering::SeqCst) - 1;
    if refs == 0 {
        CQueryAssociations_dtor_body(this);
        Shell32RustObjectUnlock();
        HeapFree(GetProcessHeap(), 0, this as *mut core::ffi::c_void);
    }
    refs as ULONG
}

#[inline]
unsafe fn cpp_com_iid_equal(left: REFIID, right: REFIID) -> bool {
    !left.is_null() && !right.is_null()
        && (*left).Data1 == (*right).Data1
        && (*left).Data2 == (*right).Data2
        && (*left).Data3 == (*right).Data3
        && (*left).Data4 == (*right).Data4
}

// Activation: CLSID_QueryAssociations currently maps to CQueryAssociations in shell32.cpp.
// The generated C++ adapter redirects ATL activation to this factory.
#[no_mangle] pub unsafe extern "system" fn CQueryAssociations_CreateInstance(
    outer: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    if !outer.is_null() { return CLASS_E_NOAGGREGATION; }
    let this = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (core::mem::size_of::<CQueryAssociations>()) as _) as *mut CQueryAssociations;
    if this.is_null() { return E_OUTOFMEMORY; }
    core::ptr::write(this, CQueryAssociations {
        IQueryAssociations_iface: IQueryAssociations { lpVtbl: core::ptr::addr_of!(CQUERYASSOCIATIONS_IQUERYASSOCIATIONS_VTBL) },
        ref_count: core::sync::atomic::AtomicI32::new(1),
        hkeySource: core::mem::zeroed(),
        hkeyProgID: core::mem::zeroed(),
        m_pBaseClass: core::ptr::null_mut(),
        m_InitFlags: 0,
        m_InitType: 0,
        m_SkipBaseClass: false,
    });
    Shell32RustObjectLock();
    CQueryAssociations_ctor_body(this);
    let hr = CQueryAssociations_QueryInterface(this, riid, ppv);
    CQueryAssociations_Release(this);
    hr
}

// ── Deterministic C++ support closure selected from source identifiers ──────────────────

// shlwapi.h enum types. ASSOCF is `typedef DWORD ASSOCF`; the ASSOCSTR/ASSOCKEY/
// ASSOCDATA/ASSOCENUM enums are 4-byte ints — DWORD aliases keep the vtable ABI exact.
pub type ASSOCF = DWORD;
pub type ASSOCSTR = DWORD;
pub type ASSOCKEY = DWORD;
pub type ASSOCDATA = DWORD;
pub type ASSOCENUM = DWORD;

// ASSOCF flags, sdk/include/psdk/shlwapi.h:858-878
pub const ASSOCF_INIT_NOREMAPCLSID: ASSOCF = 0x0000_0001; // shlwapi.h:859
pub const ASSOCF_INIT_BYEXENAME: ASSOCF = 0x0000_0002; // shlwapi.h:860
pub const ASSOCF_INIT_DEFAULTTOSTAR: ASSOCF = 0x0000_0004; // shlwapi.h:862
pub const ASSOCF_INIT_DEFAULTTOFOLDER: ASSOCF = 0x0000_0008; // shlwapi.h:863
pub const ASSOCF_NOTRUNCATE: ASSOCF = 0x0000_0020; // sdk/include/psdk/shlwapi.h:865
pub const ASSOCF_VERIFY: ASSOCF = 0x0000_0040; // shlwapi.h:866
pub const ASSOCF_NOFIXUPS: ASSOCF = 0x0000_0100; // shlwapi.h:868
pub const ASSOCF_IGNOREBASECLASS: ASSOCF = 0x0000_0200; // shlwapi.h:869
pub const ASSOCF_INIT_IGNOREUNKNOWN: ASSOCF = 0x0000_0400; // shlwapi.h:870
pub const ASSOCF_PER_MACHINE_ONLY: ASSOCF = 0x0000_8000; // shlwapi.h:878; CQueryAssociations.cpp:14
// ASSOCSTR enum, sdk/include/psdk/shlwapi.h:886-902 (_WIN32_IE >= IE60 members included)
pub const ASSOCSTR_COMMAND: ASSOCSTR = 1;
pub const ASSOCSTR_EXECUTABLE: ASSOCSTR = 2;
pub const ASSOCSTR_FRIENDLYDOCNAME: ASSOCSTR = 3;
pub const ASSOCSTR_FRIENDLYAPPNAME: ASSOCSTR = 4;
pub const ASSOCSTR_INFOTIP: ASSOCSTR = 11; // shlwapi.h:896
pub const ASSOCSTR_CONTENTTYPE: ASSOCSTR = 14;
pub const ASSOCSTR_DEFAULTICON: ASSOCSTR = 15;
pub const ASSOCSTR_SHELLEXTENSION: ASSOCSTR = 16;
// ASSOCKEY enum, sdk/include/psdk/shlwapi.h:919-923
pub const ASSOCKEY_SHELLEXECCLASS: ASSOCKEY = 1;
pub const ASSOCKEY_APP: ASSOCKEY = 2;
pub const ASSOCKEY_CLASS: ASSOCKEY = 3;
pub const ASSOCKEY_BASECLASS: ASSOCKEY = 4;
pub const ASSOCKEY_MAX: ASSOCKEY = 5;
// ASSOCDATA enum, sdk/include/psdk/shlwapi.h:925-935 (MSIDESCRIPTOR=1 … EDITFLAGS=5)
pub const ASSOCDATA_NOACTIVATEHANDLER: ASSOCDATA = 2;
pub const ASSOCDATA_QUERYCLASSSTORE: ASSOCDATA = 3;
pub const ASSOCDATA_EDITFLAGS: ASSOCDATA = 5;
pub const ASSOCDATA_VALUE: ASSOCDATA = 6;

// ASSOCQUERY (sdk/include/reactos/shlobj_undoc.h:34-46) and the composite
// dll/win32/shell32/evalcmd/elements.h:14,23: ASSOCQUERY_COMMAND == ASSOCQUERY_SDEEV ==
// STRING | DIRECT | EXISTS | EXTRA_VERB.
pub type ASSOCQUERY = DWORD;
const ASSOCQUERY_STRING: ASSOCQUERY = 0x0001_0000;
const ASSOCQUERY_EXISTS: ASSOCQUERY = 0x0002_0000;
const ASSOCQUERY_DIRECT: ASSOCQUERY = 0x0004_0000;
const ASSOCQUERY_EXTRA_VERB: ASSOCQUERY = 0x0200_0000;
const ASSOCQUERY_COMMAND: ASSOCQUERY =
    ASSOCQUERY_STRING | ASSOCQUERY_DIRECT | ASSOCQUERY_EXISTS | ASSOCQUERY_EXTRA_VERB;

pub const KEY_READ: REGSAM = 0x20019; // sdk/include/xdk/winnt_old.h:545
pub const E_UNEXPECTED: HRESULT = 0x8000_FFFFu32 as HRESULT;
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = 0x8004_0111u32 as HRESULT; // winerror.h:3785
// winerror.h values (typed LONG for HRESULT_FROM_WIN32)
pub const ERROR_FILE_NOT_FOUND: LONG = 2; // sdk/include/psdk/winerror.h:227
pub const ERROR_INSUFFICIENT_BUFFER: LONG = 122; // sdk/include/psdk/winerror.h:316
pub const ERROR_MORE_DATA: LONG = 234; // sdk/include/psdk/winerror.h:421
pub const ERROR_NO_ASSOCIATION: LONG = 1155; // sdk/include/psdk/winerror.h:1001
pub const ERROR_NOT_FOUND: LONG = 1168; // sdk/include/psdk/winerror.h:1027

pub const IDS_ANY_FILE: UINT = 299; // dll/win32/shell32/shresdef.h:184 (free-helper closure)
pub const IDS_DIRECTORY: UINT = 200; // dll/win32/shell32/shresdef.h:158 (free-helper closure)

extern "system" {
    // shlwapi
    fn StrChrW(text: LPCWSTR, ch: WCHAR) -> LPWSTR;
    fn PathFindExtensionW(pszPath: LPCWSTR) -> LPWSTR;
    fn PathStripPathW(pszPath: LPWSTR);
    // advapi32
    // kernel32
    fn ExpandEnvironmentStringsW(lpSrc: LPCWSTR, lpDst: LPWSTR, nSize: DWORD) -> DWORD;
    fn SearchPathW(
        lpPath: LPCWSTR,
        lpFileName: LPCWSTR,
        lpExtension: LPCWSTR,
        nBufferLength: DWORD,
        lpBuffer: LPWSTR,
        lpFilePart: *mut LPWSTR,
    ) -> DWORD;
    // version
    fn GetFileVersionInfoSizeW(lptstrFilename: LPCWSTR, lpdwHandle: LPDWORD) -> DWORD;
    fn GetFileVersionInfoW(lptstrFilename: LPCWSTR, dwHandle: DWORD, dwLen: DWORD, lpData: LPVOID) -> BOOL;
    fn LCMapStringW(locale: DWORD, flags: DWORD, source: LPCWSTR, source_len: INT, destination: LPWSTR, destination_len: INT) -> INT;
    fn StrTrimW(text: LPWSTR, trim_chars: LPCWSTR) -> BOOL;
    // ole32
}

extern "C" {
    fn memcpy(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, bytes: usize) -> *mut core::ffi::c_void;
    // msvcrt — swprintf is the legacy variadic form ReactOS shell32 uses (matches
    // shellole.rs; wine/unicode.h:64 maps sprintfW → _swprintf, the same export).
    fn swprintf(buffer: *mut WCHAR, format: *const WCHAR, ...) -> INT;
    fn wcscat(dst: LPWSTR, src: LPCWSTR) -> LPWSTR;
    static mut shell32_hInstance: HINSTANCE;
}

// windef.h LOWORD/HIWORD
#[inline]
fn LOWORD(value: DWORD) -> WORD {
    (value & 0xFFFF) as WORD
}
#[inline]
fn HIWORD(value: DWORD) -> WORD {
    ((value >> 16) & 0xFFFF) as WORD
}

// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_0C71B3CB5580: [WCHAR; 8] = [0x0063, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0000]; // L"command"
pub static CPP_COM_WSTR_3BE8B25B7ED1: [WCHAR; 12] = [0x0044, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0049, 0x0063, 0x006F, 0x006E, 0x0000]; // L"DefaultIcon"
pub static CPP_COM_WSTR_43CC49772B80: [WCHAR; 41] = [0x005C, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x005C, 0x0025, 0x0030, 0x0034, 0x0078, 0x0025, 0x0030, 0x0034, 0x0078, 0x005C, 0x0046, 0x0069, 0x006C, 0x0065, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000]; // L"\\StringFileInfo\\%04x%04x\\FileDescription"
pub static CPP_COM_WSTR_54E2098886DA: [WCHAR; 13] = [0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065, 0x0000]; // L"Content Type"
pub static CPP_COM_WSTR_6AC3419A3E2E: [WCHAR; 25] = [0x005C, 0x0056, 0x0061, 0x0072, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x005C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x006C, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000]; // L"\\VarFileInfo\\Translation"
pub static CPP_COM_WSTR_82DB442E7A60: [WCHAR; 5] = [0x006F, 0x0070, 0x0065, 0x006E, 0x0000]; // L"open"
pub static CPP_COM_WSTR_89E3C2C9E5FD: [WCHAR; 7] = [0x0050, 0x0072, 0x006F, 0x0067, 0x0049, 0x0044, 0x0000]; // L"ProgID"
pub static CPP_COM_WSTR_A2E2913C930F: [WCHAR; 10] = [0x0045, 0x0064, 0x0069, 0x0074, 0x0046, 0x006C, 0x0061, 0x0067, 0x0073, 0x0000]; // L"EditFlags"
pub static CPP_COM_WSTR_E01CFD69C238: [WCHAR; 9] = [0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0045, 0x0078, 0x005C, 0x0000]; // L"ShellEx\\"
pub static CPP_COM_WSTR_EE89605B31B0: [WCHAR; 6] = [0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x0000]; // L"shell"

static mut DIRECTORY_DESCRIPTION_CACHE: [WCHAR; 33] = [0; 33];
static mut ANY_FILE_FORMAT_CACHE: [WCHAR; 33] = [0; 33];
static W_FRIENDLY_TYPE_NAME: [WCHAR; 17] = [
    0x0046, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x0054, 0x0079,
    0x0070, 0x0065, 0x004E, 0x0061, 0x006D, 0x0065, 0,
];
static W_EMPTY: [WCHAR; 1] = [0];
static W_TRIM_EMPTY_EXTENSION: [WCHAR; 3] = [0x0020, 0x002D, 0]; // L" -"

const LOCALE_USER_DEFAULT: DWORD = 0x0400;
const LCMAP_UPPERCASE: DWORD = 0x0200;
const STRSAFE_E_INSUFFICIENT_BUFFER: HRESULT = 0x8007007Au32 as HRESULT;

// ── 93f96e592b2 UTF-16 literals ─────────────────────────────────────────────────────────
// ASCII → NUL-terminated UTF-16 at compile time. N must be len + 1; a wrong N is a const-eval
// error (the assert), never a silently truncated or unterminated string.
const fn wz<const N: usize>(s: &str) -> [WCHAR; N] {
    let b = s.as_bytes();
    assert!(b.len() + 1 == N);
    let mut out = [0 as WCHAR; N];
    let mut i = 0;
    while i < b.len() {
        out[i] = b[i] as WCHAR;
        i += 1;
    }
    out
}
static W_SHELL_PREFIX_FMT: [WCHAR; 9] = wz("shell\\%s"); // L"shell\\%s"
static W_CLSID_FMT: [WCHAR; 9] = wz("CLSID\\%s"); // L"CLSID\\%s"
static W_APPLICATIONS_FMT: [WCHAR; 8] = wz("%s\\%s%s"); // L"%s\\%s%s"
static W_APPLICATIONS: [WCHAR; 13] = wz("Applications");
static W_DOT_EXE: [WCHAR; 5] = wz(".exe");
static W_SOFTWARE_CLASSES: [WCHAR; 17] = wz("Software\\Classes");
static W_CURVER: [WCHAR; 7] = wz("CurVer");
static W_BASECLASS: [WCHAR; 10] = wz("BaseClass");
static W_FOLDER: [WCHAR; 7] = wz("Folder");
static W_STAR: [WCHAR; 2] = wz("*");
static W_DDEEXEC: [WCHAR; 8] = wz("ddeexec");
static W_INFOTIP: [WCHAR; 8] = wz("InfoTip");
static W_NOACTIVATEHANDLER: [WCHAR; 18] = wz("NoActivateHandler");
static W_QUERYCLASSSTORE: [WCHAR; 16] = wz("QueryClassStore");
static W_RUNDLL: [WCHAR; 7] = wz("rundll");

// ── shlobj_undoc.h COM shapes used by the AssocCreateElement helpers ────────────────────
// The island renders these interfaces opaque (`__bindgen_vtable`), so the slot layout lives
// here, transcribed from sdk/include/reactos/shlobj_undoc.h. Only the XP ("Old") variants
// are reachable with DLL_EXPORT_VERSION 0x502 (see the module header).

/// shlobj_undoc.h:983 IObjectWithQuerySource. Its IID is also IID_IObjectWithQuerySourceOld
/// (shlguid_undoc.h:244), which is what the C's C_ASSERT pins.
#[repr(C)]
struct IObjectWithQuerySource {
    lpVtbl: *const IObjectWithQuerySourceVtbl,
}
#[repr(C)]
struct IObjectWithQuerySourceVtbl {
    QueryInterface: unsafe extern "system" fn(This: *mut IObjectWithQuerySource, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT,
    AddRef: unsafe extern "system" fn(This: *mut IObjectWithQuerySource) -> ULONG,
    Release: unsafe extern "system" fn(This: *mut IObjectWithQuerySource) -> ULONG,
    SetSource: unsafe extern "system" fn(This: *mut IObjectWithQuerySource, pSource: *mut c_void /* IQuerySource* */) -> HRESULT,
    GetSource: unsafe extern "system" fn(This: *mut IObjectWithQuerySource, riid: REFIID, ppSource: *mut *mut c_void) -> HRESULT,
}

/// shlobj_undoc.h:1010 IAssociationElementOld
#[repr(C)]
struct IAssociationElementOld {
    lpVtbl: *const IAssociationElementOldVtbl,
}
#[repr(C)]
struct IAssociationElementOldVtbl {
    QueryInterface: unsafe extern "system" fn(This: *mut IAssociationElementOld, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT,
    AddRef: unsafe extern "system" fn(This: *mut IAssociationElementOld) -> ULONG,
    Release: unsafe extern "system" fn(This: *mut IAssociationElementOld) -> ULONG,
    QueryString: unsafe extern "system" fn(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT,
    QueryDword: unsafe extern "system" fn(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, pdwValue: *mut DWORD) -> HRESULT,
    QueryExists: unsafe extern "system" fn(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR) -> HRESULT,
    QueryDirect: unsafe extern "system" fn(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, ppBlob: *mut *mut c_void /* FLAGGED_BYTE_BLOB** */) -> HRESULT,
    QueryObject: unsafe extern "system" fn(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, riid: REFIID, ppvObj: *mut *mut c_void) -> HRESULT,
}

/// shlobj_undoc.h:1206 IPersistString2 (: IPersist)
#[repr(C)]
struct IPersistString2 {
    lpVtbl: *const IPersistString2Vtbl,
}
#[repr(C)]
struct IPersistString2Vtbl {
    QueryInterface: unsafe extern "system" fn(This: *mut IPersistString2, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT,
    AddRef: unsafe extern "system" fn(This: *mut IPersistString2) -> ULONG,
    Release: unsafe extern "system" fn(This: *mut IPersistString2) -> ULONG,
    GetClassID: unsafe extern "system" fn(This: *mut IPersistString2, pClassID: *mut CLSID) -> HRESULT,
    SetString: unsafe extern "system" fn(This: *mut IPersistString2, psz: PCWSTR) -> HRESULT,
    GetString: unsafe extern "system" fn(This: *mut IPersistString2, ppsz: *mut PWSTR) -> HRESULT,
}

/// shlobj_undoc.h:1235 IObjectWithRegistryKeyOld
#[repr(C)]
struct IObjectWithRegistryKeyOld {
    lpVtbl: *const IObjectWithRegistryKeyOldVtbl,
}
#[repr(C)]
struct IObjectWithRegistryKeyOldVtbl {
    QueryInterface: unsafe extern "system" fn(This: *mut IObjectWithRegistryKeyOld, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT,
    AddRef: unsafe extern "system" fn(This: *mut IObjectWithRegistryKeyOld) -> ULONG,
    Release: unsafe extern "system" fn(This: *mut IObjectWithRegistryKeyOld) -> ULONG,
    SetKey: unsafe extern "system" fn(This: *mut IObjectWithRegistryKeyOld, hKey: HKEY) -> HRESULT,
    GetKey: unsafe extern "system" fn(This: *mut IObjectWithRegistryKeyOld, phKey: *mut HKEY) -> HRESULT,
}

/// `CComPtr<T>` destructor: Release through the IUnknown slots every interface above starts with.
#[inline]
unsafe fn com_release<T>(p: *mut T) {
    if !p.is_null() {
        let unk = p as *mut IUnknown;
        ((*(*unk).lpVtbl).Release)(unk);
    }
}

// ── shellutils.h registry inlines (93f96e592b2 adds them; this file is their only user) ──

/// shellutils.h `SHELL_RegGetStringEx` / `SHELL_RegGetString` (SRRF = 1 << REG_SZ): on success
/// the HRESULT is the POSITIVE character count copied (terminator included), not S_OK.
unsafe fn SHELL_RegGetString(hKey: HKEY, pszPath: PCWSTR, pszName: PCWSTR, pszOut: PWSTR, cchMax: DWORD) -> HRESULT {
    let mut cb: DWORD = cchMax * core::mem::size_of::<WCHAR>() as DWORD;
    let err = SHRegGetValueW(hKey, pszPath, pszName, RRF_RT_REG_SZ as SRRF, core::ptr::null_mut(), pszOut.cast(), &mut cb);
    if err != 0 { HRESULT_FROM_WIN32(err) } else { (cb / core::mem::size_of::<WCHAR>() as DWORD) as HRESULT }
}

/// shellutils.h `SHELL_RegGetValueAlloc`: SHAlloc'd copy of the value in `*pOut` (free with
/// SHFree). On success the HRESULT is the POSITIVE byte count, not S_OK.
unsafe fn SHELL_RegGetValueAlloc(hKey: HKEY, pszPath: PCWSTR, pszName: PCWSTR, pOut: *mut LPVOID, srrf: SRRF, mut pType: *mut DWORD) -> HRESULT {
    *pOut = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut cb: DWORD = 0;
    if pType.is_null() {
        pType = &mut type_;
    }
    let mut err = SHRegGetValueW(hKey, pszPath, pszName, srrf, pType, core::ptr::null_mut(), &mut cb);
    if err != ERROR_SUCCESS {
        return HRESULT_FROM_WIN32(err);
    }
    loop {
        let pAlloc = SHAlloc(cb as _);
        if pAlloc.is_null() {
            return E_OUTOFMEMORY;
        }
        err = SHRegGetValueW(hKey, pszPath, pszName, srrf, pType, pAlloc, &mut cb);
        if err == ERROR_SUCCESS {
            *pOut = pAlloc;
            return cb as HRESULT;
        }
        SHFree(pAlloc);
        if err != ERROR_MORE_DATA {
            break;
        }
    }
    HRESULT_FROM_WIN32(err)
}

/// shellutils.h `SHELL_RegGetStringAlloc` (SRRF = 1 << REG_SZ, pType = NULL).
#[inline]
unsafe fn SHELL_RegGetStringAlloc(hKey: HKEY, pszPath: PCWSTR, pszName: PCWSTR, pszOut: *mut PWSTR) -> HRESULT {
    SHELL_RegGetValueAlloc(hKey, pszPath, pszName, pszOut as *mut LPVOID, RRF_RT_REG_SZ as SRRF, core::ptr::null_mut())
}

// ── cpp:19-98 — static helpers ──────────────────────────────────────────────────────────

/// cpp:19-23 — HRESULT-returning wrapper over shlwapi's SHRegDuplicateHKey.
#[inline]
unsafe fn SHRegDuplicateHKey(hKey: HKEY, phKey: *mut HKEY) -> HRESULT {
    let hDup = SHRegDuplicateHKeyRaw(hKey);
    *phKey = hDup;
    if !hDup.is_null() { S_OK } else { HResultFromWin32(GetLastError()) }
}

/// cpp:25-32. DLL_EXPORT_VERSION 0x502 → shlwapi's AssocCreate (the Vista+ arm would call
/// AssocCreateElement).
#[inline]
unsafe fn SH32_AssocCreateElement(rclsid: REFCLSID, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    AssocCreate(*rclsid, riid, ppv)
}

/// cpp:34-42
unsafe fn AssocCreateElementInternal(rclsid: REFCLSID, pQS: *mut c_void, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    let mut pOWQS: *mut IObjectWithQuerySource = core::ptr::null_mut();
    let mut hr = SH32_AssocCreateElement(
        rclsid,
        core::ptr::addr_of!(IID_IObjectWithQuerySource),
        &mut pOWQS as *mut *mut IObjectWithQuerySource as *mut PVOID,
    );
    if hr < 0 {
        return hr;
    }
    hr = ((*(*pOWQS).lpVtbl).SetSource)(pOWQS, pQS);
    if hr >= 0 {
        hr = ((*(*pOWQS).lpVtbl).QueryInterface)(pOWQS, riid, ppv);
    }
    com_release(pOWQS);
    hr
}

/// cpp:44-53. Only `Major == 5` is reachable (see SH32_AssocCreateElementOnKey), so the query
/// source is always IID_IQuerySourceOld; the `Major > 5` IID_IQuerySource arm is kept for
/// shape.
unsafe fn AssocCreateElementOnKeyInternal(rclsid: REFCLSID, hKey: HKEY, pszSubKey: PCWSTR, riid: REFIID, ppv: *mut PVOID, Major: BYTE) -> HRESULT {
    let riidQS: REFIID = if Major > 5 {
        core::ptr::addr_of!(crate::island::IID_IQuerySource)
    } else {
        core::ptr::addr_of!(IID_IQuerySourceOld)
    };
    let mut pQSO: *mut c_void = core::ptr::null_mut();
    let hr = QuerySourceCreateFromKey(hKey, pszSubKey, FALSE, riidQS, &mut pQSO);
    if hr < 0 {
        return hr;
    }
    let hr = AssocCreateElementInternal(rclsid, pQSO, riid, ppv);
    com_release(pQSO as *mut IUnknown);
    hr
}

/// cpp:55-64 — DLL_EXPORT_VERSION 0x502: only the NT5 (Major 5) attempt.
#[inline]
unsafe fn SH32_AssocCreateElementOnKey(rclsid: REFCLSID, hKey: HKEY, pszSubKey: PCWSTR, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    AssocCreateElementOnKeyInternal(rclsid, hKey, pszSubKey, riid, ppv, 5)
}

/// cpp:66-80 — SHELL32_CAssocElement_Version is WinXP → IAssociationElementOld.
/// `*ppszValue` is allocated by the element (CoTaskMem): the caller SHFree()s it.
unsafe fn SH32_QueryAssocElementString(rclsid: REFCLSID, Query: UINT, hKey: HKEY, pszSubKey: PCWSTR, pszExtra: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    let mut pAE: *mut IAssociationElementOld = core::ptr::null_mut();
    let hr = SH32_AssocCreateElementOnKey(
        rclsid,
        hKey,
        pszSubKey,
        core::ptr::addr_of!(IID_IAssociationElementOld),
        &mut pAE as *mut *mut IAssociationElementOld as *mut PVOID,
    );
    if hr < 0 {
        return hr;
    }
    let hr = ((*(*pAE).lpVtbl).QueryString)(pAE, Query, pszExtra, ppszValue);
    com_release(pAE);
    hr
}

/// cpp:82-98 (the template is only ever instantiated with IPersistString2). The Vista+
/// IObjectWithRegistryKey arm is compiled out at DLL_EXPORT_VERSION 0x502.
unsafe fn GetKeyFromObjectWithQuerySource(Obj: *mut IPersistString2, phKey: *mut HKEY) -> HRESULT {
    let mut pOWQS: *mut IObjectWithQuerySource = core::ptr::null_mut();
    let mut hr = ((*(*Obj).lpVtbl).QueryInterface)(
        Obj,
        core::ptr::addr_of!(IID_IObjectWithQuerySource),
        &mut pOWQS as *mut *mut IObjectWithQuerySource as *mut *mut c_void,
    );
    if hr < 0 {
        return hr;
    }
    let mut pOWRKO: *mut IObjectWithRegistryKeyOld = core::ptr::null_mut();
    hr = ((*(*pOWQS).lpVtbl).GetSource)(
        pOWQS,
        core::ptr::addr_of!(IID_IObjectWithRegistryKeyOld),
        &mut pOWRKO as *mut *mut IObjectWithRegistryKeyOld as *mut *mut c_void,
    );
    if hr >= 0 {
        hr = ((*(*pOWRKO).lpVtbl).GetKey)(pOWRKO, phKey);
    }
    com_release(pOWRKO);
    com_release(pOWQS);
    hr
}

unsafe fn string_cch_copy_w(destination: LPWSTR, capacity: usize, source: LPCWSTR) -> HRESULT {
    if destination.is_null() || source.is_null() || capacity == 0 {
        return E_INVALIDARG;
    }
    let mut index = 0usize;
    while *source.add(index) != 0 && index + 1 < capacity {
        *destination.add(index) = *source.add(index);
        index += 1;
    }
    *destination.add(index) = 0;
    if *source.add(index) == 0 { S_OK } else { STRSAFE_E_INSUFFICIENT_BUFFER }
}

unsafe fn string_cch_format_one_w(
    destination: LPWSTR,
    capacity: usize,
    format: LPCWSTR,
    argument: LPCWSTR,
) -> HRESULT {
    if destination.is_null() || format.is_null() || capacity == 0 {
        return E_INVALIDARG;
    }
    let mut out = 0usize;
    let mut input = 0usize;
    let mut status = S_OK;
    while *format.add(input) != 0 {
        let mut replacement = core::ptr::null();
        if *format.add(input) == b'%' as WCHAR {
            if *format.add(input + 1) == b's' as WCHAR {
                replacement = argument;
                input += 2;
            } else if *format.add(input + 1) == b'l' as WCHAR
                && *format.add(input + 2) == b's' as WCHAR
            {
                replacement = argument;
                input += 3;
            }
        }
        if !replacement.is_null() {
            let mut at = 0usize;
            while *replacement.add(at) != 0 {
                if out + 1 >= capacity {
                    status = STRSAFE_E_INSUFFICIENT_BUFFER;
                    break;
                }
                *destination.add(out) = *replacement.add(at);
                out += 1;
                at += 1;
            }
            if status < 0 { break; }
            continue;
        }
        if out + 1 >= capacity {
            status = STRSAFE_E_INSUFFICIENT_BUFFER;
            break;
        }
        *destination.add(out) = *format.add(input);
        out += 1;
        input += 1;
    }
    *destination.add(out) = 0;
    status
}

#[no_mangle]
pub unsafe extern "C" fn SHELL32_AssocGetFSDirectoryDescription(
    buffer: PWSTR,
    capacity: UINT,
) -> HRESULT {
    if DIRECTORY_DESCRIPTION_CACHE[0] == 0 {
        LoadStringW(
            shell32_hInstance,
            IDS_DIRECTORY,
            DIRECTORY_DESCRIPTION_CACHE.as_mut_ptr(),
            DIRECTORY_DESCRIPTION_CACHE.len() as INT,
        );
    }
    string_cch_copy_w(buffer, capacity as usize, DIRECTORY_DESCRIPTION_CACHE.as_ptr())
}

unsafe fn get_extension_default_description(
    extension: PCWSTR,
    buffer: PWSTR,
    capacity: UINT,
) -> HRESULT {
    if ANY_FILE_FORMAT_CACHE[0] == 0 {
        LoadStringW(
            shell32_hInstance,
            IDS_ANY_FILE,
            ANY_FILE_FORMAT_CACHE.as_mut_ptr(),
            ANY_FILE_FORMAT_CACHE.len() as INT,
        );
    }
    string_cch_format_one_w(
        buffer,
        capacity as usize,
        ANY_FILE_FORMAT_CACHE.as_ptr(),
        extension,
    )
}

unsafe fn assoc_get_extension_description(
    mut extension: PCWSTR,
    buffer: PWSTR,
    capacity: UINT,
) -> HRESULT {
    if *extension == 0 || (*extension.add(1) == 0 && *extension == b'.' as WCHAR) {
        let result = get_extension_default_description(W_EMPTY.as_ptr(), buffer, capacity);
        if result >= 0 {
            StrTrimW(buffer, W_TRIM_EMPTY_EXTENSION.as_ptr());
        }
        return result;
    }

    let mut key: HKEY = core::ptr::null_mut();
    let mut result = crate::wine::classes::HCR_GetProgIdKeyOfExtension(extension, &mut key, TRUE);
    if result >= 0 {
        let mut error = crate::vista::RegLoadMUIStringW(
            key,
            W_FRIENDLY_TYPE_NAME.as_ptr(),
            buffer,
            capacity,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
        );
        if error != 0 && result == S_OK {
            let mut bytes = capacity * core::mem::size_of::<WCHAR>() as DWORD;
            error = RegGetValueW(
                key,
                core::ptr::null(),
                core::ptr::null(),
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                buffer.cast(),
                &mut bytes,
            );
        }
        RegCloseKey(key);
        if error == 0 {
            return error;
        }
    }

    let mut uppercase = [0u16; MAX_PATH + 33];
    extension = extension.add(1);
    if LCMapStringW(
        LOCALE_USER_DEFAULT,
        LCMAP_UPPERCASE,
        extension,
        -1,
        uppercase.as_mut_ptr(),
        uppercase.len() as INT,
    ) != 0
    {
        extension = uppercase.as_ptr();
    }
    get_extension_default_description(extension, buffer, capacity)
}

#[no_mangle]
pub unsafe extern "C" fn SHELL32_AssocGetFileDescription(
    name: PCWSTR,
    buffer: PWSTR,
    capacity: UINT,
) -> HRESULT {
    assoc_get_extension_description(PathFindExtensionW(name), buffer, capacity)
}

// ── CQueryAssociations.h:9-42 — CQueryAssociations::RegKeyRef ───────────────────────────
// `hKey` is the key to use; `hKeyClose` is what this ref owns (NULL for a borrowed key such
// as HKEY_CLASSES_ROOT). Drop == the C++ destructor.
pub struct RegKeyRef {
    pub hKey: HKEY,
    pub hKeyClose: HKEY,
}

impl RegKeyRef {
    pub const fn new() -> Self {
        RegKeyRef { hKey: core::ptr::null_mut(), hKeyClose: core::ptr::null_mut() }
    }

    pub unsafe fn Close(&mut self) {
        if !self.hKeyClose.is_null() {
            RegCloseKey(self.hKeyClose);
        }
        self.hKeyClose = core::ptr::null_mut();
    }

    pub unsafe fn Attach(&mut self, hNewKey: HKEY) {
        self.Close();
        self.hKey = hNewKey;
        self.hKeyClose = hNewKey;
    }

    pub fn Detach(&mut self) -> HKEY {
        let hRet = self.hKeyClose;
        self.hKey = core::ptr::null_mut();
        self.hKeyClose = core::ptr::null_mut();
        hRet
    }
}

impl Drop for RegKeyRef {
    fn drop(&mut self) {
        unsafe { self.Close() }
    }
}

// ── cpp:150-171 — ClassesRegKey (a RegKeyRef naming the classes root to resolve under) ──
//
// DEVIATION (the C is demonstrably wrong): with ASSOCF_PER_MACHINE_ONLY the C opens
// HKLM\Software\Classes\<pszSource> and makes THAT the classes root, while both callers use
// the root as a classes root: OpenClassKey(3-arg) then opens `pszSourcePath` (".txt",
// "CLSID\{...}") beneath it, and OpenClassKey(4-arg) opens the ProgID / CurVer names beneath
// it. So per-machine lookups could only ever find HKLM\Software\Classes\.txt\.txt. The root is
// HKLM\Software\Classes itself, which is what we keep open here. `_pszSource` stays in the
// signature to match the C call sites.
unsafe fn ClassesRegKey_Initialize(cr: &mut RegKeyRef, fA: ASSOCF, _pszSource: PCWSTR) -> HRESULT {
    if fA & ASSOCF_PER_MACHINE_ONLY == 0 {
        cr.hKey = HKEY_CLASSES_ROOT;
        return S_OK;
    }
    let mut hKeyClasses: HKEY = core::ptr::null_mut();
    let err: LONG = RegOpenKeyExW(HKEY_LOCAL_MACHINE, W_SOFTWARE_CLASSES.as_ptr(), 0, KEY_READ, &mut hKeyClasses);
    if err != 0 {
        return HResultFromWin32(err as DWORD);
    }
    cr.Attach(hKeyClasses);
    S_OK
}

/// cpp:173-184 — open `hClass\shell\<verb>`; NULL verb = the class's default verb.
unsafe fn OpenShellVerbKey_free(hClass: HKEY, pszVerb: LPCWSTR, phKey: *mut HKEY) -> HRESULT {
    const cchPrefix: usize = 6; // sizeof("shell\\") - 1
    let mut szPath: [WCHAR; cchPrefix + MAX_PATH] = [0; cchPrefix + MAX_PATH];
    let verb: LPCWSTR = if !pszVerb.is_null() { pszVerb } else { W_EMPTY.as_ptr() };
    if strsafe_rust::StringCchPrintfW!(szPath.as_mut_ptr(), szPath.len(), W_SHELL_PREFIX_FMT.as_ptr(), verb) < 0 {
        return E_FAIL;
    }

    if pszVerb.is_null()
        && HCR_GetDefaultVerbW(hClass, core::ptr::null(), szPath.as_mut_ptr().add(cchPrefix), (szPath.len() - cchPrefix) as DWORD) == 0
    {
        return HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION);
    }

    HResultFromWin32(RegOpenKeyExW(hClass, szPath.as_ptr(), 0, KEY_READ, phKey) as DWORD)
}

/// cpp:186-196
unsafe fn OpenClassWithShellExecKey(fA: ASSOCF, hClass: HKEY, pszVerb: LPCWSTR, phKey: *mut HKEY) -> HRESULT {
    if fA & ASSOCF_VERIFY != 0 {
        let hr = OpenShellVerbKey_free(hClass, pszVerb, phKey);
        if hr < 0 {
            return HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION);
        }
        RegCloseKey(*phKey);
    }
    SHRegDuplicateHKey(hClass, phKey)
}

/// cpp:198-202 — a CLSID key keeps its class name in its ProgID subkey; a .ext key in its
/// default value. Success is a positive char count (SHELL_RegGetString).
#[inline]
unsafe fn GetClassKeyName(_fA: ASSOCF, pszSource: PCWSTR, hSource: HKEY, pszClass: LPWSTR, cchMax: UINT) -> HRESULT {
    let pszSubKey: PCWSTR = if *pszSource == b'{' as WCHAR { CPP_COM_WSTR_89E3C2C9E5FD.as_ptr() /* L"ProgID" */ } else { core::ptr::null() };
    SHELL_RegGetString(hSource, pszSubKey, core::ptr::null(), pszClass, cchMax)
}

/// cpp:204-239 — resolve `hSource` (.ext / CLSID / ProgID key) to the class key, following
/// a CurVer redirection when its target looks like a real ProgID.
unsafe fn OpenClassKey_resolve(fA: ASSOCF, pszSource: PCWSTR, hCR: HKEY, hSource: HKEY, phKey: *mut HKEY) -> HRESULT {
    let mut szBuf: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut hr: HRESULT = E_FAIL;
    if *pszSource == b'.' as WCHAR || (*pszSource == b'{' as WCHAR && fA & ASSOCF_INIT_NOREMAPCLSID == 0) {
        hr = GetClassKeyName(fA, pszSource, hSource, szBuf.as_mut_ptr(), szBuf.len() as UINT);
        if hr < 0 && *pszSource == b'.' as WCHAR {
            return hr; // .ext can only have its ProgId in another location
        }
    }

    let mut hClassKey: HKEY = core::ptr::null_mut();
    if hr >= 0 {
        hr = HResultFromWin32(RegOpenKeyExW(hCR, szBuf.as_ptr(), 0, KEY_READ, &mut hClassKey) as DWORD);
    } else {
        hr = SHRegDuplicateHKey(hSource, &mut hClassKey);
    }

    if hr < 0 {
        return hr;
    }

    // Check for CurVer redirection
    if SHELL_RegGetString(hClassKey, W_CURVER.as_ptr(), core::ptr::null(), szBuf.as_mut_ptr(), szBuf.len() as DWORD) >= 0 {
        if RegOpenKeyExW(hCR, szBuf.as_ptr(), 0, KEY_READ, phKey) == ERROR_SUCCESS {
            if RegKeyExists(*phKey, CPP_COM_WSTR_EE89605B31B0.as_ptr() /* L"shell" */) {
                // Does it look like a valid ProgId?
                RegCloseKey(hClassKey);
                return S_OK;
            }
            RegCloseKey(*phKey);
        }
    }
    *phKey = hClassKey;
    hr
}

/// cpp:241-263
unsafe fn OpenClassKey(fA: ASSOCF, pszSource: PCWSTR, phKey: *mut HKEY) -> HRESULT {
    // TODO: Handle the FileExts key and ASSOCF_NOUSERSETTINGS?
    let mut pszSourcePath: PCWSTR = pszSource;
    let mut buf: [WCHAR; 100] = [0; 100];
    if *pszSource == b'{' as WCHAR {
        let hr = strsafe_rust::StringCchPrintfW!(buf.as_mut_ptr(), buf.len(), W_CLSID_FMT.as_ptr(), pszSource);
        if hr < 0 {
            return hr;
        }
        pszSourcePath = buf.as_ptr();
    }
    let mut cr = RegKeyRef::new();
    let hr = ClassesRegKey_Initialize(&mut cr, fA, pszSource);
    if hr != 0 {
        return hr;
    }
    let mut hSourceKey: HKEY = core::ptr::null_mut();
    let err: LONG = RegOpenKeyExW(cr.hKey, pszSourcePath, 0, KEY_READ, &mut hSourceKey);
    if err != 0 {
        return HResultFromWin32(err as DWORD);
    }
    let hr = OpenClassKey_resolve(fA, pszSource, cr.hKey, hSourceKey, phKey);
    RegCloseKey(hSourceKey);
    hr
}

// ── Method bodies ───────────────────────────────────────────────────────────────────────

/// CQueryAssociations.h `IsNT5()`: `LOBYTE(GetVersion()) < 6`.
#[inline]
unsafe fn IsNT5() -> bool {
    (GetVersion() & 0xFF) < 6
}

/// CQueryAssociations.h `EmulateWin2000()` — constant false in the C.
#[inline]
const fn EmulateWin2000() -> bool {
    false
}

/// CQueryAssociations.h `GetClassHandle()`: the ProgID/class key, else the source key.
#[inline]
unsafe fn GetClassHandle(this: *const CQueryAssociations) -> HKEY {
    if !(*this).hkeyProgID.is_null() { (*this).hkeyProgID } else { (*this).hkeySource }
}

// cpp:287-289 — members are zero-inited by CreateInstance (m_InitFlags/m_InitType = 0).
pub unsafe fn CQueryAssociations_ctor_body(this: *mut CQueryAssociations) -> () {
    let _ = this;
}

// cpp:291-294 — ~CQueryAssociations() { Reset(); } then the m_pBaseClass CComPtr member
// destructor releases the base class.
pub unsafe fn CQueryAssociations_dtor_body(this: *mut CQueryAssociations) -> () {
    CQueryAssociations_Reset(this);
    let base = (*this).m_pBaseClass;
    (*this).m_pBaseClass = core::ptr::null_mut();
    if !base.is_null() {
        CQueryAssociations_Release(base);
    }
}

// cpp:296-304. hkeySource and hkeyProgID may be the SAME handle (ProgID init, hkeyProgid
// init): close it once.
pub unsafe fn CQueryAssociations_Reset(this: *mut CQueryAssociations) {
    if !(*this).hkeySource.is_null() {
        RegCloseKey((*this).hkeySource);
    }
    if !(*this).hkeyProgID.is_null() && (*this).hkeyProgID != (*this).hkeySource {
        RegCloseKey((*this).hkeyProgID);
    }
    (*this).hkeySource = core::ptr::null_mut();
    (*this).hkeyProgID = core::ptr::null_mut();
    (*this).m_InitType = 0;
}

// cpp:306-311
pub unsafe fn CQueryAssociations_DuplicateHKey(this: *mut CQueryAssociations, hKey: HKEY, phKey: *mut HKEY) -> HRESULT {
    let _ = this;
    if hKey.is_null() {
        return HRESULT_FROM_WIN32(if IsNT5() { ERROR_FILE_NOT_FOUND } else { ERROR_NO_ASSOCIATION });
    }
    SHRegDuplicateHKey(hKey, phKey)
}

// cpp:313-342 — lazily build the base-class object ("Folder" / "*" per the Init flags) the
// public methods fall back to. Returns the (borrowed) base, or NULL.
pub unsafe fn CQueryAssociations_TryBaseClass(this: *mut CQueryAssociations, flags: ASSOCF) -> *mut CQueryAssociations {
    if (*this).m_SkipBaseClass || flags & ASSOCF_IGNOREBASECLASS != 0 {
        return core::ptr::null_mut();
    } else if !(*this).m_pBaseClass.is_null() {
        return (*this).m_pBaseClass;
    }

    // ShellObjectCreator(pQA): a fresh CQueryAssociations holding one reference.
    let mut pv: *mut c_void = core::ptr::null_mut();
    if CQueryAssociations_CreateInstance(core::ptr::null_mut(), core::ptr::addr_of!(IID_IQueryAssociations), &mut pv) < 0 {
        return core::ptr::null_mut();
    }
    let pQA = (pv as *mut u8).sub(core::mem::offset_of!(CQueryAssociations, IQueryAssociations_iface)) as *mut CQueryAssociations;

    let mut initflags: ASSOCF = (*this).m_InitFlags & (ASSOCF_INIT_DEFAULTTOFOLDER | ASSOCF_INIT_DEFAULTTOSTAR);
    // Note: Without dynamic array support we can only emulate Windows 2000 here
    let mut classes: [PWSTR; 3] = [core::ptr::null_mut(); 3];
    if EmulateWin2000() {
        // BaseClass is present in the registry but it does not seem to act like a base class on XP+
        SHELL_RegGetStringAlloc(GetClassHandle(this), core::ptr::null(), W_BASECLASS.as_ptr(), &mut classes[0]); // AudioCD/DVD etc.
    }
    if initflags & ASSOCF_INIT_DEFAULTTOFOLDER != 0 {
        classes[1] = W_FOLDER.as_ptr() as PWSTR;
    }
    if initflags & ASSOCF_INIT_DEFAULTTOSTAR != 0 {
        classes[2] = W_STAR.as_ptr() as PWSTR;
    }
    let mut i = 0usize;
    while i < classes.len() {
        if CQueryAssociations_Init_body(pQA, initflags, classes[i], core::ptr::null_mut(), core::ptr::null_mut()) >= 0 {
            // m_pBaseClass = pQA: the CComPtr AddRef and pQA's own Release cancel out, so the
            // reference CreateInstance handed us simply moves into the member.
            (*this).m_pBaseClass = pQA;
            break;
        }
        i += 1;
        initflags = 0;
    }
    SHFree(classes[0].cast());
    if (*this).m_pBaseClass.is_null() {
        CQueryAssociations_Release(pQA); // ~CComPtr pQA
    }
    (*this).m_SkipBaseClass = (*this).m_pBaseClass.is_null();
    (*this).m_pBaseClass
}

// cpp:344-364 (member OpenShellVerbKey; OpenDdeKey = this with pszSubKey L"ddeexec").
pub unsafe fn CQueryAssociations_OpenShellVerbKey(this: *mut CQueryAssociations, flags: ASSOCF, pszVerb: LPCWSTR, pszSubKey: LPCWSTR, KeyRef: &mut RegKeyRef) -> HRESULT {
    let _ = flags;
    let hClass = GetClassHandle(this);
    if hClass.is_null() {
        return HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION);
    }
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut hSubKey: HKEY = core::ptr::null_mut();
    let mut hr = OpenShellVerbKey_free(hClass, pszVerb, &mut hKey);
    if hr < 0 {
        return hr;
    }

    if !pszSubKey.is_null() {
        hr = HResultFromWin32(RegOpenKeyExW(hKey, pszSubKey, 0, KEY_READ, &mut hSubKey) as DWORD);
        RegCloseKey(hKey);
        if hr < 0 {
            return hr;
        }
        hKey = hSubKey;
    }
    KeyRef.Attach(hKey);
    hr
}

// CQueryAssociations.h `OpenDdeKey(flags, pszExtra, KeyRef)`.
#[inline]
pub unsafe fn CQueryAssociations_OpenDdeKey(this: *mut CQueryAssociations, flags: ASSOCF, pszExtra: LPCWSTR, KeyRef: &mut RegKeyRef) -> HRESULT {
    CQueryAssociations_OpenShellVerbKey(this, flags, pszExtra, W_DDEEXEC.as_ptr(), KeyRef)
}

// cpp:381-460
pub unsafe fn CQueryAssociations_Init_body(this: *mut CQueryAssociations, mut cfFlags: ASSOCF, mut pszAssoc: LPCWSTR, hkeyProgid: HKEY, hWnd: HWND) -> HRESULT {
    const HANDLEDINITFLAGS: ASSOCF = ASSOCF_INIT_BYEXENAME | ASSOCF_INIT_NOREMAPCLSID;
    let hr: HRESULT;
    CQueryAssociations_Reset(this);
    (*this).m_InitFlags = cfFlags;

    if !hWnd.is_null() {
        // FIXME("hwnd != NULL not supported\n");
    }

    if cfFlags & !HANDLEDINITFLAGS != 0 {
        // FIXME("unsupported flags: %#x\n", cfFlags & ~HANDLEDINITFLAGS);
    }

    if !pszAssoc.is_null() {
        // WCHAR buf[sizeof("Applications") + MAX_PATH]
        let mut buf: [WCHAR; 13 + MAX_PATH] = [0; 13 + MAX_PATH];
        (*this).m_InitType = if *pszAssoc <= 0xff { *pszAssoc as BYTE } else { b'P' };

        if cfFlags & ASSOCF_INIT_BYEXENAME != 0 {
            (*this).m_InitType = b'A';
            let pszAppFile: PCWSTR = PathFindFileNameW(pszAssoc);
            let pszDotExt: PCWSTR = if *PathFindExtensionW(pszAppFile) != 0 { W_EMPTY.as_ptr() } else { W_DOT_EXE.as_ptr() };
            hr = strsafe_rust::StringCchPrintfW!(buf.as_mut_ptr(), buf.len(), W_APPLICATIONS_FMT.as_ptr(), W_APPLICATIONS.as_ptr(), pszAppFile, pszDotExt);
            if hr < 0 {
                return hr;
            }
            pszAssoc = buf.as_ptr();
        } else if *pszAssoc == 0x7Bu16 /* '{' */ {
            if !EmulateWin2000() {
                cfFlags |= ASSOCF_INIT_NOREMAPCLSID;
            }
        } else if !StrChrW(pszAssoc, 0x005Cu16 /* L'\\' */).is_null() {
            pszAssoc = PathFindExtensionW(pszAssoc);
            (*this).m_InitType = *pszAssoc as BYTE;
        }

        if *pszAssoc == 0 {
            return E_INVALIDARG;
        }

        'done: {
            if (*this).m_InitType == b'.' {
                if RegOpenKeyExW(HKEY_CLASSES_ROOT, pszAssoc, 0, KEY_READ, &mut (*this).hkeySource) != 0 {
                    break 'done; // goto done
                }
            } else if (*this).m_InitType != b'{' && (*this).m_InitType != b'A' {
                (*this).m_InitType = b'P'; // ProgId
            }

            OpenClassKey(cfFlags, pszAssoc, &mut (*this).hkeyProgID);
            if (*this).hkeySource.is_null() {
                (*this).hkeySource = (*this).hkeyProgID;
            }
        }
        // done:
        if GetClassHandle(this).is_null() && IsNT5() { S_FALSE } else { S_OK }
    } else if !hkeyProgid.is_null() {
        /* reopen the key so we don't end up closing a key owned by the caller */
        RegOpenKeyExW(
            hkeyProgid,
            core::ptr::null(),
            0,
            KEY_READ,
            &mut (*this).hkeyProgID,
        );
        (*this).hkeySource = (*this).hkeyProgID;
        S_OK
    } else {
        E_INVALIDARG
    }
}

// cpp:478-674 — originally HAND-PORTED (cached body was damaged); 93f96e592b2 added the
// base-class fallback (`trybase:`), ASSOCSTR_INFOTIP, and the SHELL_RegGetStringAlloc forms of
// CONTENTTYPE / DEFAULTICON.
// pcchOut contract (via ReturnString, cpp:994-1037): pcchOut is IN buffer size /
// OUT required size in WCHARs INCLUDING the terminator; on a too-small buffer the
// data is truncated to *pcchOut chars WITHOUT forced NUL (ERROR_INSUFFICIENT_BUFFER),
// or with ASSOCF_NOTRUNCATE nothing but out[0]=0 is written (E_POINTER); pszOut==NULL
// probes: *pcchOut = required and S_FALSE.
// Control flow: an arm either `return`s (no base-class fallback, as in the C) or evaluates
// to `hr`, which is the C's `break` / `goto trybase`.
pub unsafe fn CQueryAssociations_GetString_body(this: *mut CQueryAssociations, flags: ASSOCF, str: ASSOCSTR, pszExtra: LPCWSTR, pszOut: LPWSTR, pcchOut: *mut DWORD) -> HRESULT {
    let unimplemented_flags: ASSOCF = !(ASSOCF_NOTRUNCATE | ASSOCF_IGNOREBASECLASS);
    let mut len: DWORD = 0;
    let mut hr: HRESULT = HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION);
    let mut path: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut pszResult: PWSTR = core::ptr::null_mut();

    if flags & unimplemented_flags != 0 {
        // FIXME("%08x: unimplemented flags\n", flags & unimplemented_flags);
    }

    if pcchOut.is_null() {
        return E_UNEXPECTED;
    }

    // `if (!GetClassHandle()) goto trybase;` — the match body is deliberately not re-indented,
    // to keep the diff against the pre-93f96e592b2 port readable.
    if !GetClassHandle(this).is_null() {
    hr = match str {
        ASSOCSTR_COMMAND => {
            // cpp:504-510 — GetCommand's string is SHAlloc'd (ReturnAndFreeString SHFree()s it).
            hr = CQueryAssociations_GetCommand_body(this, pszExtra, &mut pszResult);
            if hr >= 0 /* SUCCEEDED */ {
                return CQueryAssociations_ReturnAndFreeString(this, flags, pszOut, pcchOut, pszResult);
            }
            hr
        }
        ASSOCSTR_EXECUTABLE => {
            // cpp:511-517
            hr = CQueryAssociations_GetExecutable_body(this, pszExtra, path.as_mut_ptr(), MAX_PATH as DWORD, &mut len);
            if hr >= 0 {
                len += 1;
                return CQueryAssociations_ReturnString_body(this, flags, pszOut, pcchOut, path.as_ptr(), len);
            }
            hr
        }
        ASSOCSTR_FRIENDLYDOCNAME => 'friendly_doc: {
            // cpp:518-554
            let mut pszFileType: *mut WCHAR = core::ptr::null_mut();
            // FIXME: Needs to check "FriendlyTypeName" first
            hr = CQueryAssociations_GetValue_body(this, (*this).hkeySource, core::ptr::null(), &mut pszFileType as *mut *mut WCHAR as *mut *mut core::ffi::c_void, core::ptr::null_mut());
            if hr < 0 {
                break 'friendly_doc hr; // goto trybase
            }
            let mut size: DWORD = 0;
            let mut ret: LONG = RegGetValueW(
                HKEY_CLASSES_ROOT,
                pszFileType,
                core::ptr::null(),
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                &mut size,
            );
            if ret == ERROR_SUCCESS {
                let docName = HeapAlloc(GetProcessHeap(), 0, (size as usize) as _) as *mut WCHAR;
                if !docName.is_null() {
                    ret = RegGetValueW(
                        HKEY_CLASSES_ROOT,
                        pszFileType,
                        core::ptr::null(),
                        RRF_RT_REG_SZ,
                        core::ptr::null_mut(),
                        docName as PVOID,
                        &mut size,
                    );
                    if ret == ERROR_SUCCESS {
                        hr = CQueryAssociations_ReturnString_body(this, flags, pszOut, pcchOut, docName, (wcslen(docName) + 1) as DWORD);
                    } else {
                        hr = HRESULT_FROM_WIN32(ret);
                    }
                    HeapFree(GetProcessHeap(), 0, docName as *mut core::ffi::c_void);
                } else {
                    hr = E_OUTOFMEMORY;
                }
            } else {
                hr = HRESULT_FROM_WIN32(ret);
            }
            HeapFree(GetProcessHeap(), 0, pszFileType as *mut core::ffi::c_void);
            return hr;
        }
        ASSOCSTR_FRIENDLYAPPNAME => {
            // cpp:555-608 (unchanged by 93f96e592b2; returns without the base-class fallback)
            let mut verinfoW: PVOID = core::ptr::null_mut();
            let mut size: DWORD = 0;
            let mut retval: DWORD = 0;
            let mut flen: UINT = 0;
            let mut bufW: *mut WCHAR = core::ptr::null_mut();
            let mut fileDescW: [WCHAR; 41] = [0; 41];

            hr = CQueryAssociations_GetExecutable_body(this, pszExtra, path.as_mut_ptr(), MAX_PATH as DWORD, &mut len);
            if hr < 0 {
                return hr;
            }
            // C control flow: two `goto get_friendly_name_fail` sites plus fall-through
            // when no FileDescription matched → modeled as a labeled block whose exit
            // lands on the fail path below.
            'get_friendly_name: {
                retval = GetFileVersionInfoSizeW(path.as_ptr(), &mut size);
                if retval == 0 {
                    break 'get_friendly_name; // goto get_friendly_name_fail
                }
                verinfoW = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (retval as usize) as _);
                if verinfoW.is_null() {
                    return E_OUTOFMEMORY;
                }
                if GetFileVersionInfoW(path.as_ptr(), 0, retval, verinfoW) == 0 {
                    break 'get_friendly_name; // goto get_friendly_name_fail
                }
                if VerQueryValueW(
                    verinfoW,
                    CPP_COM_WSTR_6AC3419A3E2E.as_ptr(), // L"\\VarFileInfo\\Translation"
                    &mut bufW as *mut *mut WCHAR as *mut LPVOID,
                    &mut flen,
                ) != 0
                {
                    let langCodeDesc = bufW as *const DWORD;
                    // for (i = 0; i < flen / sizeof(DWORD); i++) — flen and bufW are
                    // clobbered by the inner VerQueryValueW, exactly as in the C.
                    let mut i: UINT = 0;
                    while (i as usize) < (flen as usize) / core::mem::size_of::<DWORD>() {
                        swprintf(
                            fileDescW.as_mut_ptr(),
                            CPP_COM_WSTR_43CC49772B80.as_ptr(), // L"\\StringFileInfo\\%04x%04x\\FileDescription"
                            LOWORD(*langCodeDesc.add(i as usize)) as UINT,
                            HIWORD(*langCodeDesc.add(i as usize)) as UINT,
                        );
                        if VerQueryValueW(
                            verinfoW,
                            fileDescW.as_ptr(),
                            &mut bufW as *mut *mut WCHAR as *mut LPVOID,
                            &mut flen,
                        ) != 0
                        {
                            /* Does strlenW(bufW) == 0 mean we use the filename? */
                            len = (wcslen(bufW) + 1) as DWORD;
                            hr = CQueryAssociations_ReturnString_body(this, flags, pszOut, pcchOut, bufW, len);
                            HeapFree(GetProcessHeap(), 0, verinfoW);
                            return hr;
                        }
                        i += 1;
                    }
                }
            }
            // get_friendly_name_fail: (cpp:601-607)
            PathRemoveExtensionW(path.as_mut_ptr());
            PathStripPathW(path.as_mut_ptr());
            hr = CQueryAssociations_ReturnString_body(this, flags, pszOut, pcchOut, path.as_ptr(), (wcslen(path.as_ptr()) + 1) as DWORD);
            HeapFree(GetProcessHeap(), 0, verinfoW);
            return hr;
        }
        ASSOCSTR_CONTENTTYPE => {
            // cpp:609-615 — success hr is the byte count (SHELL_RegGetStringAlloc).
            hr = SHELL_RegGetStringAlloc((*this).hkeySource, core::ptr::null(), CPP_COM_WSTR_54E2098886DA.as_ptr() /* L"Content Type" */, &mut pszResult);
            if hr >= 0 {
                return CQueryAssociations_ReturnAndFreeString_len(this, flags, pszOut, pcchOut, pszResult, (hr as DWORD) / core::mem::size_of::<WCHAR>() as DWORD);
            }
            hr
        }
        ASSOCSTR_DEFAULTICON => {
            // cpp:616-627 — the ProgID's DefaultIcon, then the .ext key's. An SHAlloc failure
            // surfaces as E_OUTOFMEMORY from SHELL_RegGetValueAlloc, which is where upstream
            // 7cba1c80a75's fix (alloc failure must not report S_OK) now lives.
            let mut hKey: HKEY = GetClassHandle(this);
            loop {
                // ProgId or .ext
                hr = SHELL_RegGetStringAlloc(hKey, CPP_COM_WSTR_3BE8B25B7ED1.as_ptr() /* L"DefaultIcon" */, core::ptr::null(), &mut pszResult);
                if hr >= 0 {
                    return CQueryAssociations_ReturnAndFreeString_len(this, flags, pszOut, pcchOut, pszResult, (hr as DWORD) / core::mem::size_of::<WCHAR>() as DWORD);
                } else if hKey == (*this).hkeySource {
                    break;
                }
                hKey = (*this).hkeySource;
            }
            hr
        }
        ASSOCSTR_INFOTIP => {
            // cpp:628-635
            hr = SHELL_RegGetStringAlloc(GetClassHandle(this), core::ptr::null(), W_INFOTIP.as_ptr(), &mut pszResult);
            if hr >= 0 {
                return CQueryAssociations_ReturnAndFreeString_len(this, flags, pszOut, pcchOut, pszResult, (hr as DWORD) / core::mem::size_of::<WCHAR>() as DWORD);
            }
            // TODO: On Vista+, if not even the base class nor "*" provides a tip, it returns a default?
            hr
        }
        ASSOCSTR_SHELLEXTENSION => {
            // cpp:636-662 (unchanged by 93f96e592b2; returns without the base-class fallback)
            // WCHAR keypath[ARRAY_SIZE(L"ShellEx\\") + 39] == [WCHAR; 9 + 39]
            let mut keypath: [WCHAR; 48] = [0; 48];
            let mut guid: [WCHAR; 39] = [0; 39];
            let mut clsid: CLSID = core::mem::zeroed();
            let mut hkey: HKEY = core::ptr::null_mut();

            hr = CLSIDFromString(pszExtra, &mut clsid);
            if hr < 0 {
                return hr;
            }
            wcscpy(keypath.as_mut_ptr(), CPP_COM_WSTR_E01CFD69C238.as_ptr()); // L"ShellEx\\"
            wcscat(keypath.as_mut_ptr(), pszExtra);
            let mut ret: LONG = RegOpenKeyExW((*this).hkeySource, keypath.as_ptr(), 0, KEY_READ, &mut hkey);
            if ret != 0 {
                return HRESULT_FROM_WIN32(ret);
            }
            let mut size: DWORD = core::mem::size_of_val(&guid) as DWORD;
            ret = RegGetValueW(
                hkey,
                core::ptr::null(),
                core::ptr::null(),
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                guid.as_mut_ptr() as PVOID,
                &mut size,
            );
            RegCloseKey(hkey);
            if ret != 0 {
                return HRESULT_FROM_WIN32(ret);
            }
            return CQueryAssociations_ReturnString_body(this, flags, pszOut, pcchOut, guid.as_ptr(), size / (core::mem::size_of::<WCHAR>() as DWORD));
        }
        _ => {
            // FIXME("assocstr %d unimplemented!\n", str);
            return E_NOTIMPL;
        }
    };
    }
    // trybase: (cpp:670-673)
    if hr < 0 {
        let base = CQueryAssociations_TryBaseClass(this, flags);
        if !base.is_null() {
            hr = CQueryAssociations_GetString_body(base, flags, str, pszExtra, pszOut, pcchOut);
        }
    }
    hr
}

// cpp:691-756 — was an E_NOTIMPL stub before 93f96e592b2.
pub unsafe fn CQueryAssociations_GetKey_body(this: *mut CQueryAssociations, mut cfFlags: ASSOCF, mut assockey: ASSOCKEY, mut pszExtra: LPCWSTR, phkeyOut: *mut HKEY) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;
    let hClass: HKEY = GetClassHandle(this);
    let mut pAssocElement: *const CLSID = core::ptr::null();
    let mut strInit: ASSOCSTR = 0;
    let mut buf: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut pszSetString: PCWSTR = core::ptr::null();
    *phkeyOut = core::ptr::null_mut(); // Note: Windows does not check if the pointer is valid

    match assockey {
        ASSOCKEY_SHELLEXECCLASS => {
            cfFlags |= ASSOCF_VERIFY;
            if !hClass.is_null() {
                hr = OpenClassWithShellExecKey(cfFlags, hClass, pszExtra, phkeyOut);
                if hr >= 0 {
                    return hr;
                }
            }
            // HResultFromWin32(E_FAIL) passes E_FAIL through unchanged (it is <= 0).
            hr = HRESULT_FROM_WIN32(if IsNT5() { if !hClass.is_null() { ERROR_FILE_NOT_FOUND } else { E_FAIL } } else { ERROR_NO_ASSOCIATION });
        }
        ASSOCKEY_APP => {
            if (*this).m_InitFlags & ASSOCF_INIT_BYEXENAME != 0 {
                pszExtra = core::ptr::null(); // Always ignored
                let _ = pszExtra;
                return CQueryAssociations_DuplicateHKey(this, (*this).hkeySource, phkeyOut);
            }
            pAssocElement = core::ptr::addr_of!(CLSID_AssocApplicationElement);
            strInit = ASSOCSTR_EXECUTABLE;
            hr = if IsNT5() { E_FAIL } else { HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION) };
        }
        ASSOCKEY_CLASS => {
            // "A ProgID or class key"
            if !hClass.is_null() {
                return CQueryAssociations_DuplicateHKey(this, hClass, phkeyOut);
            }
            hr = if IsNT5() { E_FAIL } else { HRESULT_FROM_WIN32(ERROR_NOT_FOUND) };
        }
        ASSOCKEY_BASECLASS => {
            assockey = ASSOCKEY_CLASS;
        }
        _ /* ASSOCKEY_MAX and anything else */ => {
            let _ = ASSOCKEY_MAX;
            // FIXME("(%p,0x%8x,0x%8x,%s,%p)\n", this, cfFlags, assockey, debugstr_w(pszExtra), phkeyOut);
        }
    }

    if strInit != 0 {
        let mut cch: DWORD = buf.len() as DWORD;
        if CQueryAssociations_GetString_body(this, ASSOCF_NOFIXUPS | ASSOCF_NOTRUNCATE | ASSOCF_INIT_IGNOREUNKNOWN, strInit, pszExtra, buf.as_mut_ptr(), &mut cch) >= 0 {
            pszSetString = buf.as_ptr();
        }
    }
    if !pAssocElement.is_null() && !pszSetString.is_null() {
        // NOTE: with DLL_EXPORT_VERSION 0x502 this goes through shlwapi's AssocCreate, which in
        // this tree only knows CLSID_QueryAssociations (dll/win32/shlwapi/assoc.c:223), so it
        // fails with CLASS_E_CLASSNOTAVAILABLE and GetKey(ASSOCKEY_APP) returns `hr` (without
        // trying the base class), exactly as the C does. See GetCommand for the full story.
        let mut pPS2: *mut IPersistString2 = core::ptr::null_mut();
        if SH32_AssocCreateElement(pAssocElement, core::ptr::addr_of!(IID_IPersistString2), &mut pPS2 as *mut *mut IPersistString2 as *mut PVOID) < 0 {
            return hr;
        }
        if ((*(*pPS2).lpVtbl).SetString)(pPS2, pszSetString) < 0 {
            com_release(pPS2);
            return hr;
        }
        hr = GetKeyFromObjectWithQuerySource(pPS2, phkeyOut);
        com_release(pPS2);
    }

    if hr < 0 {
        let base = CQueryAssociations_TryBaseClass(this, cfFlags);
        if !base.is_null() {
            hr = CQueryAssociations_GetKey_body(base, cfFlags, assockey, pszExtra, phkeyOut);
        }
    }
    hr
}

// cpp:774-814
pub unsafe fn CQueryAssociations_GetData_body(this: *mut CQueryAssociations, cfFlags: ASSOCF, assocdata: ASSOCDATA, pszExtra: LPCWSTR, pvOut: LPVOID, pcbOut: *mut DWORD) -> HRESULT {
    const HANDLEDFLAGS: ASSOCF = ASSOCF_IGNOREBASECLASS;
    let mut hr: HRESULT = HRESULT_FROM_WIN32(ERROR_NO_ASSOCIATION);
    let hClass: HKEY = GetClassHandle(this);
    let mut rkr = RegKeyRef::new();

    if cfFlags & !HANDLEDFLAGS != 0 {
        // FIXME("Unsupported flags: %x\n", cfFlags & ~HANDLEDFLAGS);
    }

    match assocdata {
        ASSOCDATA_NOACTIVATEHANDLER => {
            if CQueryAssociations_OpenDdeKey(this, cfFlags, pszExtra, &mut rkr) >= 0 {
                hr = CQueryAssociations_ReturnRegData(this, cfFlags, rkr.hKey, W_NOACTIVATEHANDLER.as_ptr(), pvOut, pcbOut);
            }
        }
        ASSOCDATA_QUERYCLASSSTORE => {
            if !hClass.is_null() {
                hr = CQueryAssociations_ReturnRegData(this, cfFlags, hClass, W_QUERYCLASSSTORE.as_ptr(), pvOut, pcbOut);
            }
        }
        ASSOCDATA_EDITFLAGS => {
            if !hClass.is_null() {
                hr = CQueryAssociations_ReturnRegData(this, cfFlags, hClass, CPP_COM_WSTR_A2E2913C930F.as_ptr() /* L"EditFlags" */, pvOut, pcbOut);
            }
        }
        ASSOCDATA_VALUE => {
            if !hClass.is_null() {
                hr = CQueryAssociations_ReturnRegData(this, cfFlags, hClass, pszExtra, pvOut, pcbOut);
            }
        }
        _ => {
            // FIXME("Unsupported ASSOCDATA value: %d\n", assocdata);
            return E_NOTIMPL;
        }
    }
    if hr < 0 {
        let base = CQueryAssociations_TryBaseClass(this, cfFlags);
        if !base.is_null() {
            hr = CQueryAssociations_GetData_body(base, cfFlags, assocdata, pszExtra, pvOut, pcbOut);
        }
    }
    hr // rkr closes the ddeexec key on drop
}

// cpp:816-829
pub unsafe fn CQueryAssociations_ReturnRegData(this: *mut CQueryAssociations, flags: ASSOCF, hKey: HKEY, pszName: PCWSTR, pvOut: *mut c_void, pcbOut: *mut DWORD) -> HRESULT {
    let _ = flags;
    if pcbOut.is_null() {
        // Asking if the data exists without returning it
        return if RegValueExists(hKey, pszName) { S_OK } else { S_FALSE };
    }

    let mut pData: *mut c_void = core::ptr::null_mut();
    let mut cbData: DWORD = 0;
    let mut hr = CQueryAssociations_GetValue_body(this, hKey, pszName, &mut pData, &mut cbData);
    if hr < 0 {
        return hr;
    }
    hr = CQueryAssociations_ReturnData_body(this, pvOut, pcbOut, pData, cbData);
    HeapFree(GetProcessHeap(), 0, pData);
    hr
}

// cpp:850-858 — E_NOTIMPL in the C++ too.
pub unsafe fn CQueryAssociations_GetEnum_body(this: *mut CQueryAssociations, cfFlags: ASSOCF, assocenum: ASSOCENUM, pszExtra: LPCWSTR, riid: REFIID, ppvOut: *mut LPVOID) -> HRESULT {
    let _ = (this, cfFlags, assocenum, pszExtra, riid, ppvOut);
    E_NOTIMPL
}

// cpp:860-887 (unchanged by 93f96e592b2). The buffer is HeapAlloc'd (HeapFree it).
pub unsafe fn CQueryAssociations_GetValue_body(this: *mut CQueryAssociations, hkey: HKEY, name: *const WCHAR, data: *mut *mut core::ffi::c_void, data_size: *mut DWORD) -> HRESULT {
    let _ = this;
    let mut size: DWORD = 0;

    let mut ret: LONG = (SHQueryValueExW(
        hkey,
        name,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &mut size,
    )) as i32;
    if ret != ERROR_SUCCESS {
        return HRESULT_FROM_WIN32(ret);
    }

    if size == 0 {
        return E_FAIL;
    }

    *data = HeapAlloc(GetProcessHeap(), 0, (size as usize) as _);
    if (*data).is_null() {
        return E_OUTOFMEMORY;
    }

    ret = (SHQueryValueExW(
        hkey,
        name,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        *data,
        &mut size,
    )) as i32;
    if ret != ERROR_SUCCESS {
        HeapFree(GetProcessHeap(), 0, *data);
        return HRESULT_FROM_WIN32(ret);
    }

    if !data_size.is_null() {
        *data_size = size;
    }

    S_OK
}

// cpp:889-895 — 93f96e592b2 replaced the Wine registry walk with a query on the ProgID
// association element. `*command` is SHAlloc'd: free it with SHFree.
//
// DEVIATION, flagged for review: with DLL_EXPORT_VERSION 0x502 SH32_AssocCreateElement is
// shlwapi's AssocCreate, and AssocCreate in this tree (dll/win32/shlwapi/assoc.c:223 and its
// Rust port shlwapi-rust/src/shlwapi/assoc.rs) only creates CLSID_QueryAssociations; every
// element CLSID gets CLASS_E_CLASSNOTAVAILABLE. The element classes live in shell32's
// evalcmd/elements.cpp, built with _SHLWAPI_ at 0x502 ("AssocCreateElement [SHLWAPI internal]
// (XP)") but linked into no DLL. So the C as written can never produce a command, which would
// break ASSOCSTR_COMMAND/EXECUTABLE/FRIENDLYAPPNAME that worked before this commit. When, and
// only when, the element cannot be created at all, we answer the same query directly: the
// default value of <class>\shell\<verb, or the default verb>\command — what the ProgID
// element's ASSOCQUERY_COMMAND resolves to (dll/win32/shell32/evalcmd/elements.cpp:54).
// RegGetValue expands REG_EXPAND_SZ here; GetExecutable's ExpandEnvironmentStrings on an
// already-expanded string is a no-op. Delete the fallback once AssocCreate can make elements.
pub unsafe fn CQueryAssociations_GetCommand_body(this: *mut CQueryAssociations, extra: *const WCHAR, command: *mut *mut WCHAR) -> HRESULT {
    let hClass = GetClassHandle(this);
    if hClass.is_null() {
        return E_UNEXPECTED;
    }
    let hr = SH32_QueryAssocElementString(
        core::ptr::addr_of!(CLSID_AssocProgidElement),
        ASSOCQUERY_COMMAND,
        hClass,
        core::ptr::null(),
        extra,
        command,
    );
    if hr != CLASS_E_CLASSNOTAVAILABLE {
        return hr;
    }
    let mut rkr = RegKeyRef::new();
    let hr = CQueryAssociations_OpenShellVerbKey(this, 0, extra, CPP_COM_WSTR_0C71B3CB5580.as_ptr() /* L"command" */, &mut rkr);
    if hr < 0 {
        return hr;
    }
    let hr = SHELL_RegGetStringAlloc(rkr.hKey, core::ptr::null(), core::ptr::null(), command);
    if hr < 0 { hr } else { S_OK }
}

// cpp:897-968 — *len = SearchPathW char count EXCLUDING the NUL. 93f96e592b2: the command is
// SHAlloc'd, a failed expansion buffer is E_OUTOFMEMORY, and rundll commands resolve to the
// DLL they load (ASSOCF_REMAPRUNDLL implied for ASSOCSTR_EXECUTABLE).
pub unsafe fn CQueryAssociations_GetExecutable_body(this: *mut CQueryAssociations, pszExtra: LPCWSTR, path: LPWSTR, pathlen: DWORD, len: *mut DWORD) -> HRESULT {
    let mut pszCommand: *mut WCHAR = core::ptr::null_mut();
    let mut pszStart: *mut WCHAR;
    let mut pszEnd: *mut WCHAR;

    let hr = CQueryAssociations_GetCommand_body(this, pszExtra, &mut pszCommand);
    if hr < 0 {
        return hr;
    }

    let mut expLen: DWORD = ExpandEnvironmentStringsW(pszCommand, core::ptr::null_mut(), 0);
    if expLen > 0 {
        expLen += 1;
        let pszBuf = SHAlloc(((expLen as usize) * core::mem::size_of::<WCHAR>()) as _) as *mut WCHAR;
        if pszBuf.is_null() {
            SHFree(pszCommand.cast());
            return E_OUTOFMEMORY;
        }
        ExpandEnvironmentStringsW(pszCommand, pszBuf, expLen);
        SHFree(pszCommand.cast());
        pszCommand = pszBuf;
    }
    let pszFree: *mut WCHAR = pszCommand;

    // ASSOCF_REMAPRUNDLL implied for ASSOCSTR_EXECUTABLE
    pszEnd = PathGetArgsW(pszCommand);
    let save: WCHAR = *pszEnd;
    *pszEnd = UNICODE_NULL;
    pszStart = PathFindFileNameW(pszCommand.add((*pszCommand == 0x0022u16 /* '"' */) as usize));
    *pszEnd = save;
    if StrCmpNIW(pszStart, W_RUNDLL.as_ptr(), (W_RUNDLL.len() - 1) as INT) == 0 {
        pszCommand = pszEnd;
        pszEnd = StrChrW(pszCommand, 0x002Cu16 /* ',' */);
        if !pszEnd.is_null() {
            *pszEnd = UNICODE_NULL; // Remove comma and function name
        }
    }

    /* cleanup pszCommand */
    if *pszCommand == 0x0022u16 /* '"' */ {
        pszStart = pszCommand.add(1);
        pszEnd = wcschr(pszStart, 0x0022u16);
        if !pszEnd.is_null() {
            *pszEnd = 0;
        }
        *len = SearchPathW(core::ptr::null(), pszStart, core::ptr::null(), pathlen, path, core::ptr::null_mut());
    } else {
        pszStart = pszCommand;
        // for (pszEnd = pszStart; (pszEnd = strchrW(pszEnd, ' ')); pszEnd++)
        pszEnd = pszStart;
        loop {
            pszEnd = wcschr(pszEnd, 0x0020u16 /* ' ' */);
            if pszEnd.is_null() {
                break;
            }
            let c: WCHAR = *pszEnd;
            *pszEnd = 0;
            *len = SearchPathW(core::ptr::null(), pszStart, core::ptr::null(), pathlen, path, core::ptr::null_mut());
            if *len != 0 {
                break;
            }
            *pszEnd = c;
            pszEnd = pszEnd.add(1);
        }
        if pszEnd.is_null() {
            *len = SearchPathW(core::ptr::null(), pszStart, core::ptr::null(), pathlen, path, core::ptr::null_mut());
        }
    }

    SHFree(pszFree.cast());
    if *len == 0 {
        return HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND);
    }
    S_OK
}

// cpp:970-992. 93f96e592b2: NT5 accepts the buffer size passed BY VALUE in the pointer
// argument (an IS_INTRESOURCE "pointer"); it is then only read, never written back.
pub unsafe fn CQueryAssociations_ReturnData_body(this: *mut CQueryAssociations, out: *mut core::ffi::c_void, mut outlen: *mut DWORD, data: *const core::ffi::c_void, datalen: DWORD) -> HRESULT {
    let _ = this;
    if !out.is_null() {
        let mut lenNoReturn: DWORD = outlen as usize as DWORD; // PtrToUlong
        if IS_INTRESOURCE(outlen as *const DWORD) && IsNT5() {
            outlen = &mut lenNoReturn;
        }

        if *outlen < datalen {
            *outlen = datalen;
            return E_POINTER;
        }
        *outlen = datalen;
        memcpy(out, data, datalen as usize);
        S_OK
    } else {
        *outlen = datalen;
        S_FALSE
    }
}

// cpp:994-1037 — datalen counts WCHARs INCLUDING the terminator. 93f96e592b2 added the same
// NT5 by-value outlen tolerance as ReturnData (after the out==NULL probe, as in the C).
pub unsafe fn CQueryAssociations_ReturnString_body(this: *mut CQueryAssociations, flags: ASSOCF, out: LPWSTR, mut outlen: *mut DWORD, data: LPCWSTR, datalen: DWORD) -> HRESULT {
    let _ = this;
    let mut hr: HRESULT = S_OK;
    let len: DWORD;

    if out.is_null() {
        *outlen = datalen;
        return S_FALSE;
    }

    let mut lenNoReturn: DWORD = outlen as usize as DWORD; // PtrToUlong
    if IS_INTRESOURCE(outlen as *const DWORD) && IsNT5() {
        outlen = &mut lenNoReturn;
    }

    if *outlen < datalen {
        if flags & ASSOCF_NOTRUNCATE != 0 {
            len = 0;
            if *outlen > 0 {
                *out = 0;
            }
            hr = E_POINTER;
        } else {
            len = core::cmp::min(*outlen, datalen);
            hr = HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
        }
        *outlen = datalen;
    } else {
        *outlen = datalen;
        len = datalen;
    }

    if len != 0 {
        // Truncation copies raw chars with NO forced terminator — exact C semantics.
        memcpy(
            out as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
    }

    hr
}

// CQueryAssociations.h:70-79 `ReturnAndFreeString(flags, out, outlen, data, datalen)`:
// ReturnString, then SHFree(data) whatever the outcome.
pub unsafe fn CQueryAssociations_ReturnAndFreeString_len(this: *mut CQueryAssociations, flags: ASSOCF, out: LPWSTR, outlen: *mut DWORD, data: LPWSTR, datalen: DWORD) -> HRESULT {
    let hr = CQueryAssociations_ReturnString_body(this, flags, out, outlen, data, datalen);
    SHFree(data.cast());
    hr
}

// CQueryAssociations.h:80-83 — the overload that measures `data` (lstrlenW + 1).
#[inline]
pub unsafe fn CQueryAssociations_ReturnAndFreeString(this: *mut CQueryAssociations, flags: ASSOCF, out: LPWSTR, outlen: *mut DWORD, data: LPWSTR) -> HRESULT {
    CQueryAssociations_ReturnAndFreeString_len(this, flags, out, outlen, data, (lstrlenW(data) + 1) as DWORD)
}
