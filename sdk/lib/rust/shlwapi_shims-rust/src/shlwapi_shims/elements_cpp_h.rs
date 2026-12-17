//! dll/win32/shell32/evalcmd/elements.cpp -- AssocCreateElement and the CAssoc*Element classes
//! (Vista+ shell32.764; XP shlwapi-internal, which is what we build: elements.cpp:25 asserts
//! SHELL32_CAssocElement_Version == _WIN32_WINNT_WINXP). Hand-ported.
//!
//! The C++ multiple-inheritance layout is kept by hand, so every interface pointer handed out is
//! the sub-object C++ would hand out:
//!
//! ```text
//! CAssocElement            : IObjectWithQuerySourceOld (primary, offset 0), IAssociationElementOld
//!   lpVtbl                   -> class vtable = IObjectWithQuerySourceOld slots + C++ virtuals
//!   lpVtblAssocElement       -> IAssociationElementOld vtable
//!   m_cRefs, m_pSource
//! CAssocShellElement       : CAssocElement, IPersistString2
//!   base: CAssocElement
//!   lpVtblPersistString2     -> IPersistString2 vtable
//!   m_pszName, m_szBuff[64]
//! CAssoc{Application,Progid,Clsid,SystemExt,Folder,Star,Perceived,Client}Element
//!   base: CAssocShellElement (+ the class's own fields)
//! CAssocShellVerbElement   : CAssocElement (+ m_bAppSource)
//! ```
//!
//! The class's own virtuals (the deleting destructor, _GetQueryKeyVal, and for the shell family
//! _UseEnumForDefaultVerb/_InitSource/_IsAppSource/_GetVerbDelegate) are appended to the primary
//! vtable, as C++ appends them to the primary base's vtable. A COM entry point adjusts `This`
//! back to the object (base at offset 0) and calls the implementation; a call the C++ makes
//! virtually goes through the object's vtables, and a qualified call (`CAssocElement::QueryString`)
//! calls the implementation directly.
use crate::prelude::*;
use core::mem::offset_of;
use core::ptr::{null, null_mut};

// ---- wide literals --------------------------------------------------------------------------
// C's L"..." for the ASCII literals this file uses: a NUL-terminated UTF-16 static built at
// compile time (a non-ASCII byte is a compile error, not a mis-encoded string).
const fn elements_ascii_w<const N: usize>(s: &str) -> [WCHAR; N] {
    let b = s.as_bytes();
    assert!(b.len() == N);
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        assert!(b[i] < 0x80);
        out[i] = b[i] as u16;
        i += 1;
    }
    out
}
macro_rules! L {
    ($s:literal) => {{
        const __S: &str = concat!($s, "\0");
        static __W: [WCHAR; __S.len()] = elements_ascii_w::<{ __S.len() }>(__S);
        __W.as_ptr()
    }};
}

macro_rules! SUCCEEDED { ($hr:expr) => { (($hr) as HRESULT) >= 0 }; }

// ---- constants the island lacks --------------------------------------------------------------
// windef.h FALSE/TRUE as the BOOL (int) the C compares and returns; the island spells them u32.
const FALSE: BOOL = 0;
const TRUE: BOOL = 1;
// winreg.h `#define HKEY_CLASSES_ROOT ((HKEY)(LONG_PTR)(LONG)0x80000000)`
const HKEY_CLASSES_ROOT: HKEY = (0x80000000u32 as LONG) as LONG_PTR as HKEY;
// winerror.h `#define CLASS_E_CLASSNOTAVAILABLE _HRESULT_TYPEDEF_(0x80040111)`
const CLASS_E_CLASSNOTAVAILABLE: HRESULT = 0x80040111u32 as HRESULT;
// pathcch.h:39 `PATHCCH_NONE = 0x00`
const PATHCCH_NONE: DWORD = 0x00;
// shlwapi.h:1006 `#define PERCEIVEDFLAG_NATIVESUPPORT 0x0004`
const PERCEIVEDFLAG_NATIVESUPPORT: INT = 0x0004;
// evalcmd/resource.h:5-7 (must match shlwapi's string table)
const IDS_ANY_FILE: UINT = 4864; // nolint: const-contradiction (shlwapi resource.h:40 / evalcmd resource.h:5, shlwapi's string table; shell32's shresdef.h IDS_ANY_FILE=299 is a different DLL's)
const IDS_FILE: UINT = 4865;
const IDS_FOLDER: UINT = 4866;
// windef.h MAX_PATH as an array length
const MAX_PATH_US: usize = MAX_PATH as usize;

// shlguid_undoc.h:244 `#define IID_IObjectWithQuerySourceOld IID_IObjectWithQuerySource`
#[inline(always)]
unsafe fn IID_IObjectWithQuerySourceOld() -> *const IID {
    &raw const IID_IObjectWithQuerySource
}

type REFCLSID = *const CLSID;
/// shtypes.idl `PERCEIVED`: a [v1_enum], so a 32-bit int.
type PERCEIVED = INT;

// ---- elements.h:10-34 -------------------------------------------------------------------------
const ASSOCQUERY_DE: ASSOCQUERY = ASSOCQUERY_DIRECT | ASSOCQUERY_EXISTS;
const ASSOCQUERY_SDE: ASSOCQUERY = ASSOCQUERY_STRING | ASSOCQUERY_DE;
const ASSOCQUERY_SDED: ASSOCQUERY = ASSOCQUERY_SDE | ASSOCQUERY_DWORD;
const ASSOCQUERY_SDEI: ASSOCQUERY = ASSOCQUERY_SDE | ASSOCQUERY_INDIRECT;
const ASSOCQUERY_SDEEV: ASSOCQUERY = ASSOCQUERY_SDE | ASSOCQUERY_EXTRA_VERB;

const ASSOCQUERY_DEFAULTICON: ASSOCQUERY = ASSOCQUERY_SDE | 0x1;
const ASSOCQUERY_CLSID: ASSOCQUERY = ASSOCQUERY_SDE | 0x3;
const ASSOCQUERY_PROGID: ASSOCQUERY = ASSOCQUERY_SDE | 0x4;
const ASSOCQUERY_SHELLEX: ASSOCQUERY = ASSOCQUERY_SDE | ASSOCQUERY_FALLBACK | ASSOCQUERY_EXTRA_NON_VERB | 0x2;
const ASSOCQUERY_NOACTIVATEHANDLER: ASSOCQUERY = ASSOCQUERY_DE | ASSOCQUERY_EXTRA_VERB | 0x5;
const ASSOCQUERY_COMMAND_COMMAND: ASSOCQUERY = ASSOCQUERY_DE | ASSOCQUERY_EXTRA_VERB | 0x6;
const ASSOCQUERY_FRIENDLYAPPNAME: ASSOCQUERY = ASSOCQUERY_SDEI;
const ASSOCQUERY_VERB_FRIENDLYAPPNAME: ASSOCQUERY = ASSOCQUERY_SDEI | ASSOCQUERY_EXTRA_VERB | 0x8;
const ASSOCQUERY_COMMAND: ASSOCQUERY = ASSOCQUERY_SDEEV;
const ASSOCQUERY_DDEEXEC: ASSOCQUERY = ASSOCQUERY_SDEEV | 0x1;
const ASSOCQUERY_DDEEXEC_IFEXEC: ASSOCQUERY = ASSOCQUERY_SDEEV | 0x2;
const ASSOCQUERY_DDEEXEC_APPLICATION: ASSOCQUERY = ASSOCQUERY_SDEEV | 0x3;
const ASSOCQUERY_DDEEXEC_TOPIC: ASSOCQUERY = ASSOCQUERY_SDEEV | 0x4;
const ASSOCQUERY_LOCALIZEDSTRING: ASSOCQUERY = ASSOCQUERY_SDEI | ASSOCQUERY_EXTRA_NON_VERB | 0x1;
const ASSOCQUERY_SEV_7: ASSOCQUERY = ASSOCQUERY_STRING | ASSOCQUERY_EXTRA_VERB | 0x7;
const ASSOCQUERY_APPKEY_FRIENDLYAPPNAME: ASSOCQUERY = ASSOCQUERY_SDEEV | ASSOCQUERY_INDIRECT | 0x8;
const ASSOCQUERY_CONTENT_TYPE: ASSOCQUERY = ASSOCQUERY_SDE | ASSOCQUERY_FALLBACK | 0x2;
const ASSOCQUERY_DELEGATE: ASSOCQUERY = ASSOCQUERY_STRING | ASSOCQUERY_EXTRA_VERB | 0x7;
const ASSOCQUERY_OBJECT_EV_1: ASSOCQUERY = ASSOCQUERY_OBJECT | ASSOCQUERY_EXTRA_VERB | 0x1;

// ---- externs the island lacks ----------------------------------------------------------------
extern "system" {
    // pathcch.h; defined in kernel32 (kernel32-rust/src/client/pathcch.rs).
    fn PathCchCombineEx(pszPathOut: PWSTR, cchPathOut: usize, pszPathIn: PCWSTR, pszMore: PCWSTR, dwFlags: DWORD) -> HRESULT;
    fn PathCchAddExtension(pszPath: PWSTR, cchPath: usize, pszExt: PCWSTR) -> HRESULT;
    // winuser.h / libloaderapi.h
    fn LoadStringW(hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: c_int) -> c_int;
    fn GetModuleHandleW(lpModuleName: LPCWSTR) -> HMODULE;
    fn CharUpperW(lpsz: LPWSTR) -> LPWSTR;
    // shlwapi.h:1017 (shlwapi-rust, the same DLL)
    fn AssocGetPerceivedType(lpszExt: LPCWSTR, lpType: *mut PERCEIVED, lpFlag: *mut INT, lppszType: *mut LPWSTR) -> HRESULT;
    // winver.h (version.dll; shlwapi-cargo delay-imports it)
    fn GetFileVersionInfoSizeW(lptstrFilename: LPCWSTR, lpdwHandle: LPDWORD) -> DWORD;
    fn GetFileVersionInfoW(lptstrFilename: LPCWSTR, dwHandle: DWORD, dwLen: DWORD, lpData: LPVOID) -> BOOL;
    fn VerQueryValueW(pBlock: LPCVOID, lpSubBlock: LPCWSTR, lplpBuffer: *mut LPVOID, puLen: PUINT) -> BOOL;
}

use crate::shlwapi_shims::evalcmd_cpp_h::SHEvaluateSystemCommandTemplate;
use crate::shlwapi_shims::querysrc_cpp_h::QuerySourceCreateFromKey;
use crate::shlwapi_shims::evalcmd_cpp_h::{_PathCopyExeAndTrimWhiteSpaces, _PathFindInSystem};

// ---- shlwapi_undoc.h static inlines ----------------------------------------------------------
// shlwapi_undoc.h:548
#[inline]
unsafe fn PathIsAbsolute(pszPath: PCWSTR) -> BOOL {
    ((PathGetDriveNumberW(pszPath) != -1 && *pszPath.add(2) == b'\\' as WCHAR) || PathIsUNCW(pszPath) != 0) as BOOL
}

/// shlwapi.348 SHGetFileDescriptionW (shlwapi_undoc.h:447). Our shlwapi.spec still has it as a
/// stub, so elements.cpp's one caller gets this private implementation of the Windows
/// behaviour: read the file's version resource, take its \VarFileInfo\Translation
/// (LANGANDCODEPAGE: WORD wLanguage, WORD wCodePage), and fetch
/// \StringFileInfo\<lang><cp>\<pszVerKey or "FileDescription">. Every listed translation is tried
/// in order (the first one that has the string wins). On success the string is copied to pszOut
/// (truncated to *pcchOut) and *pcchOut receives the length the full string needs, NUL included.
/// pszDisplayName (the "cut list" PrettifyFileDescriptionW takes) is NULL at our only call site
/// (elements.cpp:1195), so no prettifying is done.
unsafe fn SHGetFileDescriptionW(
    pszPath: PCWSTR,
    pszVerKey: PCWSTR,
    pszDisplayName: PCWSTR,
    pszOut: PWSTR,
    pcchOut: PUINT,
) -> BOOL {
    let mut ret: BOOL = FALSE;
    let mut dwHandle: DWORD = 0;
    let cbInfo = GetFileVersionInfoSizeW(pszPath, &mut dwHandle);
    if cbInfo == 0 {
        return FALSE;
    }

    let pInfo = LocalAlloc(LPTR, cbInfo as SIZE_T);
    if pInfo.is_null() {
        return FALSE;
    }

    let pszKey: PCWSTR = if pszVerKey.is_null() { L!("FileDescription") } else { pszVerKey };
    let mut pTrans: LPVOID = null_mut();
    let mut cbTrans: UINT = 0;
    if GetFileVersionInfoW(pszPath, dwHandle, cbInfo, pInfo) != 0
        && VerQueryValueW(pInfo, L!("\\VarFileInfo\\Translation"), &mut pTrans, &mut cbTrans) != 0
        && !pTrans.is_null()
    {
        let pLangCp = pTrans as *const WORD;
        let cTrans = cbTrans as usize / (2 * core::mem::size_of::<WORD>());
        let mut iTrans = 0;
        while iTrans < cTrans {
            let wLanguage = *pLangCp.add(iTrans * 2) as c_uint;
            let wCodePage = *pLangCp.add(iTrans * 2 + 1) as c_uint;
            let mut szSubBlock = [0 as WCHAR; 128];
            let hr: HRESULT = StringCchPrintfW!(szSubBlock.as_mut_ptr(), szSubBlock.len(),
                                                L!("\\StringFileInfo\\%04X%04X\\%s"),
                                                wLanguage, wCodePage, pszKey);
            let mut pValue: LPVOID = null_mut();
            let mut cchValue: UINT = 0;
            if SUCCEEDED!(hr)
                && VerQueryValueW(pInfo, szSubBlock.as_ptr(), &mut pValue, &mut cchValue) != 0
                && !pValue.is_null()
                && cchValue != 0
                && *(pValue as *const WCHAR) != 0
            {
                let pszValue = pValue as PCWSTR;
                if !pszOut.is_null() && *pcchOut != 0 {
                    StringCchCopyW(pszOut, *pcchOut as usize, pszValue);
                }
                *pcchOut = (lstrlenW(pszValue) + 1) as UINT;
                ret = TRUE;
                break;
            }
            iTrans += 1;
        }
    }

    LocalFree(pInfo);
    ret
}

// ---- elements.cpp:27-372 ----------------------------------------------------------------------

/// elements.cpp:27 `QUERY_CALLBACK` (CALLBACK = __stdcall)
type QUERY_CALLBACK = unsafe extern "system" fn(
    pSource: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    keyName: PCWSTR,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT;

/// elements.cpp:30
#[repr(C)]
#[derive(Copy, Clone)]
struct QUERYKEYVAL {
    query: ASSOCQUERY,
    key: PCWSTR,
    value: PCWSTR,
}
// The tables are read-only statics of pointers to read-only wide literals.
unsafe impl Sync for QUERYKEYVAL {}

static g_perceivedKeyVals: [QUERYKEYVAL; 2] = [
    QUERYKEYVAL { query: ASSOCQUERY_FRIENDLYAPPNAME, key: null(), value: L!("FriendlyTypeName") },
    QUERYKEYVAL { query: ASSOCQUERY_DEFAULTICON, key: L!("DefaultIcon"), value: null() },
];

static g_shellKeyVals: [QUERYKEYVAL; 5] = [
    QUERYKEYVAL { query: ASSOCQUERY_FRIENDLYAPPNAME, key: null(), value: L!("FriendlyTypeName") },
    QUERYKEYVAL { query: ASSOCQUERY_DEFAULTICON, key: L!("DefaultIcon"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_CLSID, key: L!("Clsid"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_PROGID, key: L!("Progid"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_SHELLEX, key: L!("ShellEx\\%s"), value: null() },
];

static g_shellVerbKeyVals: [QUERYKEYVAL; 8] = [
    QUERYKEYVAL { query: ASSOCQUERY_COMMAND, key: L!("command"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_DDEEXEC, key: L!("ddeexec"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_DDEEXEC_IFEXEC, key: L!("ddeexec\\ifexec"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_DDEEXEC_APPLICATION, key: L!("ddeexec\\application"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_DDEEXEC_TOPIC, key: L!("ddeexec\\topic"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_NOACTIVATEHANDLER, key: L!("ddeexec"), value: L!("NoActivateHandler") },
    QUERYKEYVAL { query: ASSOCQUERY_COMMAND_COMMAND, key: L!("command"), value: L!("command") },
    QUERYKEYVAL { query: ASSOCQUERY_VERB_FRIENDLYAPPNAME, key: null(), value: L!("FriendlyAppName") },
];

static g_shellAppKeyVals: [QUERYKEYVAL; 1] = [
    QUERYKEYVAL { query: ASSOCQUERY_APPKEY_FRIENDLYAPPNAME, key: null(), value: L!("FriendlyAppName") },
];

static g_progidKeyVals: [QUERYKEYVAL; 2] = [
    QUERYKEYVAL { query: ASSOCQUERY_SHELLEX, key: L!("ShellEx\\%s"), value: null() },
    QUERYKEYVAL { query: ASSOCQUERY_CONTENT_TYPE, key: null(), value: L!("Content Type") },
];

unsafe fn _FindKeyVal(query: ASSOCQUERY, pItems: *const QUERYKEYVAL, cItems: UINT) -> *const QUERYKEYVAL {
    let mut iItem: UINT = 0;
    while iItem < cItems {
        if (*pItems.add(iItem as usize)).query == query {
            return pItems.add(iItem as usize);
        }
        iItem += 1;
    }
    null()
}

unsafe fn SHAllocMUI(ppwsz: *mut PWSTR) -> HRESULT {
    let mut szOutBuf = [0 as WCHAR; 1024];
    let hr = SHLoadIndirectString(*ppwsz, szOutBuf.as_mut_ptr(), szOutBuf.len() as UINT, null_mut());
    CoTaskMemFree(*ppwsz as LPVOID);
    if FAILED_UNEXPECTEDLY!(hr) {
        *ppwsz = null_mut();
        return hr;
    }
    SHStrDupW(szOutBuf.as_ptr(), ppwsz)
}

#[inline]
unsafe fn _SHAllocLoadString(hInstance: HINSTANCE, uID: UINT, ppwsz: *mut PWSTR) -> HRESULT {
    let mut szBuff = [0 as WCHAR; MAX_PATH_US];
    LoadStringW(hInstance, uID, szBuff.as_mut_ptr(), szBuff.len() as c_int);
    SHStrDupW(szBuff.as_ptr(), ppwsz)
}

unsafe fn QSOpen2(
    pSource: *mut IQuerySourceOld,
    key: PCWSTR,
    pszSrc: PCWSTR,
    bCreate: BOOL,
    ppSource: *mut *mut IQuerySourceOld,
) -> HRESULT {
    let mut szDest = [0 as WCHAR; MAX_PATH_US];
    PathCchCombineEx(szDest.as_mut_ptr(), szDest.len(), key, pszSrc, PATHCCH_NONE);
    (*pSource).OpenSource(szDest.as_ptr(), bCreate, ppSource)
}

unsafe fn _GetFileTypeName(lpsz: PWSTR, ppwsz: *mut PWSTR) -> HRESULT {
    let mut szDest = [0 as WCHAR; MAX_PATH_US];
    let mut szBuff = [0 as WCHAR; 128];
    let hSHLWAPI: HINSTANCE = GetModuleHandleW(L!("shlwapi.dll"));

    if lpsz.is_null() || *lpsz != b'.' as WCHAR || *lpsz.add(1) == 0 {
        return _SHAllocLoadString(hSHLWAPI, IDS_FILE, ppwsz);
    }

    CharUpperW(lpsz);
    LoadStringW(hSHLWAPI, IDS_ANY_FILE, szBuff.as_mut_ptr(), szBuff.len() as c_int);
    let _: HRESULT = StringCchPrintfW!(szDest.as_mut_ptr(), szDest.len(), szBuff.as_ptr(), lpsz.add(1));
    SHStrDupW(szDest.as_ptr(), ppwsz)
}

#[inline]
unsafe fn _RegQueryString(hKey: HKEY, lpSubKey: PCWSTR, lpData: PWSTR, cchData: LONG) -> LSTATUS {
    let mut cbData: LONG = cchData * core::mem::size_of::<WCHAR>() as LONG;
    RegQueryValueW(hKey, lpSubKey, lpData, &mut cbData)
}

unsafe fn _RegSetVolatileString(hKey: HKEY, lpSubKey: PCWSTR, lpString: PCWSTR) -> LSTATUS {
    let mut hSubKey: HKEY = null_mut();
    let mut error: LSTATUS;
    if !lpSubKey.is_null() && *lpSubKey != 0 {
        error = RegCreateKeyExW(hKey, lpSubKey, 0, null_mut(), REG_OPTION_VOLATILE as DWORD, KEY_WRITE as REGSAM,
                                null_mut(), &mut hSubKey, null_mut());
    } else {
        error = RegOpenKeyExW(hKey, null(), 0, KEY_WRITE as REGSAM, &mut hSubKey);
    }
    if error != 0 {
        return error;
    }

    let cch: INT = lstrlenW(lpString);
    error = RegSetValueExW(hSubKey, null(), 0, REG_SZ as DWORD, lpString as *const BYTE,
                           ((cch + 1) as usize * core::mem::size_of::<WCHAR>()) as DWORD);
    RegCloseKey(hSubKey);
    error
}

unsafe extern "system" fn _QuerySourceDirect(
    pSource: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    keyName: PCWSTR,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    (*pSource).QueryValueDirect(keyName, valueName, pValue as *mut *mut FLAGGED_BYTE_BLOB)
}

unsafe extern "system" fn _QuerySourceDword(
    pSource: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    keyName: PCWSTR,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    (*pSource).QueryValueDword(keyName, valueName, pValue as PDWORD)
}

unsafe extern "system" fn _QuerySourceExists(
    pSource: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    keyName: PCWSTR,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    (*pSource).QueryValueExists(keyName, valueName)
}

unsafe extern "system" fn _QuerySourceString(
    pSource: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    keyName: PCWSTR,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    let hr = (*pSource).QueryValueString(keyName, valueName, pValue as *mut PWSTR);
    if FAILED_UNEXPECTEDLY!(hr) || (query & ASSOCQUERY_INDIRECT) == 0 {
        return hr;
    }
    SHAllocMUI(pValue as *mut PWSTR)
}

#[inline]
unsafe fn _QuerySourceCreateFromKey(hKey: HKEY, lpSubKey: PCWSTR, bCreate: BOOL, ppSource: *mut *mut IQuerySourceOld) -> HRESULT {
    QuerySourceCreateFromKey(hKey, lpSubKey, bCreate, &IID_IQuerySourceOld, ppSource as *mut *mut c_void)
}

unsafe fn _QuerySourceCreateFromKey2(
    hKey: HKEY,
    key1: PCWSTR,
    key2: PCWSTR,
    ppSource: *mut *mut IQuerySourceOld,
) -> HRESULT {
    let mut szBuff = [0 as WCHAR; MAX_PATH_US];

    if !key1.is_null() {
        PathCchCombineEx(szBuff.as_mut_ptr(), szBuff.len(), key1, key2, PATHCCH_NONE);
    } else {
        StringCchCopyW(szBuff.as_mut_ptr(), szBuff.len(), key2);
    }

    _QuerySourceCreateFromKey(hKey, szBuff.as_ptr(), FALSE, ppSource)
}

unsafe fn _AssocOpenRegKey(hKey: HKEY, lpSubKey: PCWSTR, phkResult: PHKEY, bCreate: BOOL) -> HRESULT {
    *phkResult = null_mut();
    if hKey.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NO_ASSOCIATION);
    }

    let error: LSTATUS = if bCreate != 0 {
        RegCreateKeyExW(hKey, lpSubKey, 0, null_mut(), 0, MAXIMUM_ALLOWED as REGSAM, null_mut(), phkResult, null_mut())
    } else {
        RegOpenKeyExW(hKey, lpSubKey, 0, MAXIMUM_ALLOWED as REGSAM, phkResult)
    };

    if error == ERROR_SUCCESS as LSTATUS {
        return S_OK;
    }

    HRESULT_FROM_WIN32!(error)
}

unsafe fn _OpenProgidKey(psz: PCWSTR) -> HKEY {
    let mut hKeyBase: HKEY = null_mut();
    let mut hr = _AssocOpenRegKey(HKEY_CLASSES_ROOT, psz, &mut hKeyBase, FALSE);
    if FAILED_UNEXPECTEDLY!(hr) {
        return null_mut();
    }

    let mut szData = [0 as WCHAR; 64];
    let mut cbData: DWORD = core::mem::size_of_val(&szData) as DWORD;
    if StrCmpIW(L!("Excel.Sheet.8"), psz) == 0 {
        return hKeyBase;
    }

    let error = SHGetValueW(hKeyBase, L!("CurVer"), null(), null_mut(), szData.as_mut_ptr() as LPVOID, &mut cbData);
    if error != 0 || cbData <= 2 {
        return hKeyBase;
    }

    let mut hKeyCurVer: HKEY = null_mut();
    hr = _AssocOpenRegKey(HKEY_CLASSES_ROOT, szData.as_ptr(), &mut hKeyCurVer, FALSE);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hKeyBase;
    }

    let mut hKeyShell: HKEY = null_mut();
    hr = _AssocOpenRegKey(hKeyCurVer, L!("shell"), &mut hKeyShell, FALSE);
    if FAILED_UNEXPECTEDLY!(hr) {
        hr = _AssocOpenRegKey(hKeyBase, L!("shell"), &mut hKeyShell, FALSE);
        if FAILED_UNEXPECTEDLY!(hr) {
            RegCloseKey(hKeyBase);
            return hKeyCurVer;
        }

        RegCloseKey(hKeyShell);
        RegCloseKey(hKeyCurVer);
        return hKeyBase;
    }

    RegCloseKey(hKeyShell);
    RegCloseKey(hKeyBase);
    hKeyCurVer
}

#[inline]
unsafe fn _MakeApplicationsKey(pszPath: PCWSTR, pszDest: PWSTR, cchDest: UINT) {
    let hr = PathCchCombineEx(pszDest, cchDest as usize, L!("Applications"), pszPath, PATHCCH_NONE);
    if FAILED_UNEXPECTEDLY!(hr) {
        return;
    }

    PathCchAddExtension(pszDest, cchDest as usize, L!(".exe"));
}

#[inline]
unsafe fn _ParamIsApp(psz: PCWSTR) -> BOOL {
    (StrCmpNW(psz, L!("%1"), 2) == 0 || StrCmpNW(psz, L!("\"%1\""), 4) == 0) as BOOL
}

unsafe fn _PathFileExists(lpFileName: PCWSTR) -> HRESULT {
    let mut attrs: DWORD = 0;
    if PathFileExistsAndAttributesW(lpFileName, &mut attrs) == 0 || (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0 {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }
    S_OK
}

unsafe fn _ExeFromCmd(pszCmdTemplate: PCWSTR, ppszApplication: *mut PWSTR) -> HRESULT {
    if _ParamIsApp(pszCmdTemplate) != 0 {
        return SHStrDupW(L!("%1"), ppszApplication);
    }

    let mut pszParameters: PWSTR = null_mut();
    let mut hr = SHEvaluateSystemCommandTemplate(pszCmdTemplate, ppszApplication, null_mut(), &mut pszParameters);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    if hr != S_OK || StrCmpIW(PathFindFileNameW(*ppszApplication), L!("rundll32.exe")) != 0 {
        CoTaskMemFree(pszParameters as LPVOID);
        return hr;
    }

    CoTaskMemFree(*ppszApplication as LPVOID);
    *ppszApplication = null_mut();

    let pchComma = StrChrW(pszParameters, b',' as WCHAR);
    if pchComma.is_null() {
        hr = HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
        CoTaskMemFree(pszParameters as LPVOID);
        return hr;
    }

    let mut szExe = [0 as WCHAR; MAX_PATH_US];
    hr = _PathCopyExeAndTrimWhiteSpaces(szExe.as_mut_ptr(), szExe.len(), pszParameters,
                                        pchComma.offset_from(pszParameters) as usize);
    if FAILED_UNEXPECTEDLY!(hr) {
        CoTaskMemFree(pszParameters as LPVOID);
        return hr;
    }

    PathUnquoteSpacesW(szExe.as_mut_ptr());

    PathCchAddExtension(szExe.as_mut_ptr(), szExe.len(), L!(".dll"));

    if PathIsAbsolute(szExe.as_ptr()) != 0 {
        hr = _PathFileExists(szExe.as_ptr());
    } else if PathIsFileSpecW(szExe.as_ptr()) != 0 {
        hr = _PathFindInSystem(szExe.as_mut_ptr(), szExe.len() as UINT);
    } else {
        CoTaskMemFree(pszParameters as LPVOID);
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }

    if SUCCEEDED!(hr) {
        hr = SHStrDupW(szExe.as_ptr(), ppszApplication);
    }

    CoTaskMemFree(pszParameters as LPVOID);
    hr
}

// ---- class layouts ---------------------------------------------------------------------------

/// CAssocElement's vtable: the primary base IObjectWithQuerySourceOld's slots, then the C++
/// virtuals CAssocElement introduces.
#[repr(C)]
struct CAssocElementVtbl {
    owqs: IObjectWithQuerySourceOldVtbl,
    /// `virtual ~CAssocElement()`: the deleting destructor (`delete this`).
    __deleting_dtor: unsafe fn(this: *mut CAssocElement),
    _GetQueryKeyVal: unsafe fn(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT,
}

/// CAssocShellElement's vtable: CAssocElement's, then the virtuals CAssocShellElement introduces.
#[repr(C)]
struct CAssocShellElementVtbl {
    base: CAssocElementVtbl,
    _UseEnumForDefaultVerb: unsafe fn(this: *mut CAssocElement) -> BOOL,
    _InitSource: unsafe fn(this: *mut CAssocElement) -> HRESULT,
    _IsAppSource: unsafe fn(this: *mut CAssocElement) -> BOOL,
    _GetVerbDelegate: unsafe fn(this: *mut CAssocElement, pszSrc: PCWSTR, ppElement: *mut *mut IAssociationElementOld) -> HRESULT,
}

/// elements.cpp:377
#[repr(C)]
pub struct CAssocElement {
    lpVtbl: *const CAssocElementVtbl, // IObjectWithQuerySourceOld (primary base)
    lpVtblAssocElement: *const IAssociationElementOldVtbl, // IAssociationElementOld
    m_cRefs: LONG,
    m_pSource: *mut IQuerySourceOld,
}

/// elements.cpp:426
#[repr(C)]
pub struct CAssocShellElement {
    base: CAssocElement,
    lpVtblPersistString2: *const IPersistString2Vtbl, // IPersistString2
    m_pszName: PWSTR,
    m_szBuff: [WCHAR; 64],
}

/// elements.cpp:465
#[repr(C)]
pub struct CAssocShellVerbElement {
    base: CAssocElement,
    m_bAppSource: BOOL,
}

/// elements.cpp:484
#[repr(C)]
pub struct CAssocApplicationElement {
    base: CAssocShellElement,
    m_bHasDir: BOOL,
}

/// elements.cpp:503
#[repr(C)]
pub struct CAssocProgidElement {
    base: CAssocShellElement,
    m_pSource2: *mut IQuerySourceOld,
}

/// elements.cpp:523
#[repr(C)]
pub struct CAssocClsidElement {
    base: CAssocShellElement,
}

/// elements.cpp:536
#[repr(C)]
pub struct CAssocSystemExtElement {
    base: CAssocShellElement,
}

/// elements.cpp:549
#[repr(C)]
pub struct CAssocFolderElement {
    base: CAssocShellElement,
}

/// elements.cpp:566
#[repr(C)]
pub struct CAssocStarElement {
    base: CAssocShellElement,
}

/// elements.cpp:583
#[repr(C)]
pub struct CAssocPerceivedElement {
    base: CAssocShellElement,
    m_bPerceived: BOOL,
}

/// elements.cpp:604
#[repr(C)]
pub struct CAssocClientElement {
    base: CAssocShellElement,
}

// ---- this-pointer adjustment and virtual dispatch ---------------------------------------------

#[inline(always)]
unsafe fn _ThisFromOWQS(This: *mut IObjectWithQuerySourceOld) -> *mut CAssocElement {
    This as *mut CAssocElement
}
#[inline(always)]
unsafe fn _ThisFromAE(This: *mut IAssociationElementOld) -> *mut CAssocElement {
    (This as *mut u8).sub(offset_of!(CAssocElement, lpVtblAssocElement)) as *mut CAssocElement
}
#[inline(always)]
unsafe fn _ThisFromPS2(This: *mut IPersistString2) -> *mut CAssocElement {
    (This as *mut u8).sub(offset_of!(CAssocShellElement, lpVtblPersistString2)) as *mut CAssocElement
}
/// static_cast<IObjectWithQuerySourceOld*>(this)
#[inline(always)]
unsafe fn _OWQS(this: *mut CAssocElement) -> *mut IObjectWithQuerySourceOld {
    core::ptr::addr_of_mut!((*this).lpVtbl) as *mut IObjectWithQuerySourceOld
}
/// static_cast<IAssociationElementOld*>(this)
#[inline(always)]
unsafe fn _AE(this: *mut CAssocElement) -> *mut IAssociationElementOld {
    core::ptr::addr_of_mut!((*this).lpVtblAssocElement) as *mut IAssociationElementOld
}
/// static_cast<IPersistString2*>(this) (shell family only)
#[inline(always)]
unsafe fn _PS2(this: *mut CAssocElement) -> *mut IPersistString2 {
    core::ptr::addr_of_mut!((*(this as *mut CAssocShellElement)).lpVtblPersistString2) as *mut IPersistString2
}
#[inline(always)]
unsafe fn _Vtbl(this: *mut CAssocElement) -> &'static CAssocElementVtbl {
    &*(*this).lpVtbl
}
/// Only for objects whose class derives from CAssocShellElement.
#[inline(always)]
unsafe fn _ShellVtbl(this: *mut CAssocElement) -> &'static CAssocShellElementVtbl {
    &*((*this).lpVtbl as *const CAssocShellElementVtbl)
}
#[inline(always)]
unsafe fn _Shell(this: *mut CAssocElement) -> *mut CAssocShellElement {
    this as *mut CAssocShellElement
}

// Virtual calls, as the C++ makes them unqualified on `this`.
#[inline(always)]
unsafe fn V_QueryInterface(this: *mut CAssocElement, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    ((*(*this).lpVtbl).owqs.QueryInterface.unwrap_unchecked())(_OWQS(this), riid, ppv)
}
#[inline(always)]
unsafe fn V_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    (*_AE(this)).QueryString(query, key, ppszValue)
}
#[inline(always)]
unsafe fn V_QueryExists(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR) -> HRESULT {
    (*_AE(this)).QueryExists(query, key)
}

// ---- COM entry points: adjust `This`, then call the implementation ---------------------------

macro_rules! owqs_QueryInterface { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IObjectWithQuerySourceOld, riid: *const IID, ppv: *mut PVOID) -> HRESULT {
        $imp(_ThisFromOWQS(This), riid, ppv)
    }
}; }
macro_rules! owqs_GetSource { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IObjectWithQuerySourceOld, riid: *const IID, ppSource: *mut PVOID) -> HRESULT {
        $imp(_ThisFromOWQS(This), riid, ppSource)
    }
}; }
macro_rules! ae_QueryString { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
        $imp(_ThisFromAE(This), query, key, ppszValue)
    }
}; }
macro_rules! ae_QueryDword { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, pdwValue: *mut DWORD) -> HRESULT {
        $imp(_ThisFromAE(This), query, key, pdwValue)
    }
}; }
macro_rules! ae_QueryExists { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR) -> HRESULT {
        $imp(_ThisFromAE(This), query, key)
    }
}; }
macro_rules! ae_QueryDirect { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, ppBlob: *mut *mut FLAGGED_BYTE_BLOB) -> HRESULT {
        $imp(_ThisFromAE(This), query, key, ppBlob)
    }
}; }
macro_rules! ae_QueryObject { ($thunk:ident => $imp:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IAssociationElementOld, query: ASSOCQUERY, key: PCWSTR, riid: *const IID, ppvObj: *mut PVOID) -> HRESULT {
        $imp(_ThisFromAE(This), query, key, riid, ppvObj)
    }
}; }
macro_rules! ps2_GetClassID { ($thunk:ident => $clsid:ident) => {
    unsafe extern "system" fn $thunk(This: *mut IPersistString2, pClassID: *mut CLSID) -> HRESULT {
        *pClassID = $clsid;
        S_OK
    }
}; }

// IUnknown, reached from any of the three interfaces. QueryInterface is virtual (the most
// derived class's); AddRef/Release are CAssocElement's (CAssocShellElement's overrides only
// forward to them, elements.cpp:800-808).
unsafe extern "system" fn CAssocElement_AddRef__OWQS(This: *mut IObjectWithQuerySourceOld) -> ULONG {
    CAssocElement_AddRef(_ThisFromOWQS(This))
}
unsafe extern "system" fn CAssocElement_Release__OWQS(This: *mut IObjectWithQuerySourceOld) -> ULONG {
    CAssocElement_Release(_ThisFromOWQS(This))
}
unsafe extern "system" fn CAssocElement_QueryInterface__AE(This: *mut IAssociationElementOld, riid: *const IID, ppv: *mut PVOID) -> HRESULT {
    V_QueryInterface(_ThisFromAE(This), riid, ppv)
}
unsafe extern "system" fn CAssocElement_AddRef__AE(This: *mut IAssociationElementOld) -> ULONG {
    CAssocElement_AddRef(_ThisFromAE(This))
}
unsafe extern "system" fn CAssocElement_Release__AE(This: *mut IAssociationElementOld) -> ULONG {
    CAssocElement_Release(_ThisFromAE(This))
}
unsafe extern "system" fn CAssocShellElement_QueryInterface__PS2(This: *mut IPersistString2, riid: *const IID, ppv: *mut PVOID) -> HRESULT {
    V_QueryInterface(_ThisFromPS2(This), riid, ppv)
}
unsafe extern "system" fn CAssocShellElement_AddRef__PS2(This: *mut IPersistString2) -> ULONG {
    CAssocElement_AddRef(_ThisFromPS2(This))
}
unsafe extern "system" fn CAssocShellElement_Release__PS2(This: *mut IPersistString2) -> ULONG {
    CAssocElement_Release(_ThisFromPS2(This))
}
unsafe extern "system" fn CAssocElement_SetSource__OWQS(This: *mut IObjectWithQuerySourceOld, pSource: *mut IQuerySourceOld) -> HRESULT {
    CAssocElement_SetSource(_ThisFromOWQS(This), pSource)
}
unsafe extern "system" fn CAssocShellElement_SetString__PS2(This: *mut IPersistString2, psz: PCWSTR) -> HRESULT {
    CAssocShellElement_SetString(_ThisFromPS2(This), psz)
}
unsafe extern "system" fn CAssocShellElement_GetString__PS2(This: *mut IPersistString2, ppsz: *mut PWSTR) -> HRESULT {
    CAssocShellElement_GetString(_ThisFromPS2(This), ppsz)
}

owqs_QueryInterface!(CAssocElement_QueryInterface__OWQS => CAssocElement_QueryInterface);
owqs_QueryInterface!(CAssocShellElement_QueryInterface__OWQS => CAssocShellElement_QueryInterface);
owqs_GetSource!(CAssocElement_GetSource__OWQS => CAssocElement_GetSource);
owqs_GetSource!(CAssocPerceivedElement_GetSource__OWQS => CAssocPerceivedElement_GetSource);

ae_QueryString!(CAssocElement_QueryString__AE => CAssocElement_QueryString);
ae_QueryDword!(CAssocElement_QueryDword__AE => CAssocElement_QueryDword);
ae_QueryExists!(CAssocElement_QueryExists__AE => CAssocElement_QueryExists);
ae_QueryDirect!(CAssocElement_QueryDirect__AE => CAssocElement_QueryDirect);
ae_QueryObject!(CAssocElement_QueryObject__AE => CAssocElement_QueryObject);
ae_QueryString!(CAssocShellVerbElement_QueryString__AE => CAssocShellVerbElement_QueryString);
ae_QueryObject!(CAssocShellVerbElement_QueryObject__AE => CAssocShellVerbElement_QueryObject);
ae_QueryString!(CAssocShellElement_QueryString__AE => CAssocShellElement_QueryString);
ae_QueryDword!(CAssocShellElement_QueryDword__AE => CAssocShellElement_QueryDword);
ae_QueryExists!(CAssocShellElement_QueryExists__AE => CAssocShellElement_QueryExists);
ae_QueryDirect!(CAssocShellElement_QueryDirect__AE => CAssocShellElement_QueryDirect);
ae_QueryObject!(CAssocShellElement_QueryObject__AE => CAssocShellElement_QueryObject);
ae_QueryString!(CAssocApplicationElement_QueryString__AE => CAssocApplicationElement_QueryString);
ae_QueryObject!(CAssocApplicationElement_QueryObject__AE => CAssocApplicationElement_QueryObject);
ae_QueryString!(CAssocProgidElement_QueryString__AE => CAssocProgidElement_QueryString);
ae_QueryString!(CAssocFolderElement_QueryString__AE => CAssocFolderElement_QueryString);
ae_QueryString!(CAssocStarElement_QueryString__AE => CAssocStarElement_QueryString);
ae_QueryString!(CAssocClientElement_QueryString__AE => CAssocClientElement_QueryString);

ps2_GetClassID!(CAssocShellElement_GetClassID__PS2 => CLSID_AssocShellElement);
ps2_GetClassID!(CAssocApplicationElement_GetClassID__PS2 => CLSID_AssocApplicationElement);
ps2_GetClassID!(CAssocProgidElement_GetClassID__PS2 => CLSID_AssocProgidElement);
ps2_GetClassID!(CAssocClsidElement_GetClassID__PS2 => CLSID_AssocClsidElement);
ps2_GetClassID!(CAssocSystemExtElement_GetClassID__PS2 => CLSID_AssocSystemElement);
ps2_GetClassID!(CAssocFolderElement_GetClassID__PS2 => CLSID_AssocFolderElement);
ps2_GetClassID!(CAssocStarElement_GetClassID__PS2 => CLSID_AssocStarElement);
ps2_GetClassID!(CAssocPerceivedElement_GetClassID__PS2 => CLSID_AssocPerceivedElement);
ps2_GetClassID!(CAssocClientElement_GetClassID__PS2 => CLSID_AssocClientElement);

// ---- vtables -------------------------------------------------------------------------------

static g_CAssocShellVerbElement_Vtbl: CAssocElementVtbl = CAssocElementVtbl {
    owqs: IObjectWithQuerySourceOldVtbl {
        QueryInterface: Some(CAssocElement_QueryInterface__OWQS),
        AddRef: Some(CAssocElement_AddRef__OWQS),
        Release: Some(CAssocElement_Release__OWQS),
        SetSource: Some(CAssocElement_SetSource__OWQS),
        GetSource: Some(CAssocElement_GetSource__OWQS),
    },
    __deleting_dtor: CAssocShellVerbElement__deleting_dtor,
    _GetQueryKeyVal: CAssocShellVerbElement__GetQueryKeyVal,
};

static g_CAssocShellVerbElement_AEVtbl: IAssociationElementOldVtbl = IAssociationElementOldVtbl {
    QueryInterface: Some(CAssocElement_QueryInterface__AE),
    AddRef: Some(CAssocElement_AddRef__AE),
    Release: Some(CAssocElement_Release__AE),
    QueryString: Some(CAssocShellVerbElement_QueryString__AE),
    QueryDword: Some(CAssocElement_QueryDword__AE),
    QueryExists: Some(CAssocElement_QueryExists__AE),
    QueryDirect: Some(CAssocElement_QueryDirect__AE),
    QueryObject: Some(CAssocShellVerbElement_QueryObject__AE),
};

/// The three vtables of one CAssocShellElement-derived class. Unnamed overrides default to
/// CAssocShellElement's own.
macro_rules! shell_class_vtables {
    (
        $vtbl:ident, $aevtbl:ident, $ps2vtbl:ident,
        dtor: $dtor:ident,
        GetClassID: $GetClassID:ident
        $(, GetSource: $GetSource:ident)?
        $(, GetQueryKeyVal: $GetQueryKeyVal:ident)?
        $(, UseEnumForDefaultVerb: $UseEnum:ident)?
        $(, InitSource: $InitSource:ident)?
        $(, GetVerbDelegate: $GetVerbDelegate:ident)?
        $(, QueryString: $QueryString:ident)?
        $(, QueryObject: $QueryObject:ident)?
        $(,)?
    ) => {
        static $vtbl: CAssocShellElementVtbl = CAssocShellElementVtbl {
            base: CAssocElementVtbl {
                owqs: IObjectWithQuerySourceOldVtbl {
                    QueryInterface: Some(CAssocShellElement_QueryInterface__OWQS),
                    AddRef: Some(CAssocElement_AddRef__OWQS),
                    Release: Some(CAssocElement_Release__OWQS),
                    SetSource: Some(CAssocElement_SetSource__OWQS),
                    GetSource: Some(shell_class_vtables!(@or CAssocElement_GetSource__OWQS $(, $GetSource)?)),
                },
                __deleting_dtor: $dtor,
                _GetQueryKeyVal: shell_class_vtables!(@or CAssocShellElement__GetQueryKeyVal $(, $GetQueryKeyVal)?),
            },
            _UseEnumForDefaultVerb: shell_class_vtables!(@or CAssocShellElement__UseEnumForDefaultVerb $(, $UseEnum)?),
            _InitSource: shell_class_vtables!(@or CAssocShellElement__InitSource $(, $InitSource)?),
            _IsAppSource: CAssocShellElement__IsAppSource,
            _GetVerbDelegate: shell_class_vtables!(@or CAssocShellElement__GetVerbDelegate $(, $GetVerbDelegate)?),
        };
        static $aevtbl: IAssociationElementOldVtbl = IAssociationElementOldVtbl {
            QueryInterface: Some(CAssocElement_QueryInterface__AE),
            AddRef: Some(CAssocElement_AddRef__AE),
            Release: Some(CAssocElement_Release__AE),
            QueryString: Some(shell_class_vtables!(@or CAssocShellElement_QueryString__AE $(, $QueryString)?)),
            QueryDword: Some(CAssocShellElement_QueryDword__AE),
            QueryExists: Some(CAssocShellElement_QueryExists__AE),
            QueryDirect: Some(CAssocShellElement_QueryDirect__AE),
            QueryObject: Some(shell_class_vtables!(@or CAssocShellElement_QueryObject__AE $(, $QueryObject)?)),
        };
        static $ps2vtbl: IPersistString2Vtbl = IPersistString2Vtbl {
            QueryInterface: Some(CAssocShellElement_QueryInterface__PS2),
            AddRef: Some(CAssocShellElement_AddRef__PS2),
            Release: Some(CAssocShellElement_Release__PS2),
            GetClassID: Some($GetClassID),
            SetString: Some(CAssocShellElement_SetString__PS2),
            GetString: Some(CAssocShellElement_GetString__PS2),
        };
    };
    (@or $default:ident) => { $default };
    (@or $default:ident, $given:ident) => { $given };
}

shell_class_vtables!(
    g_CAssocShellElement_Vtbl, g_CAssocShellElement_AEVtbl, g_CAssocShellElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocShellElement_GetClassID__PS2,
);
shell_class_vtables!(
    g_CAssocApplicationElement_Vtbl, g_CAssocApplicationElement_AEVtbl, g_CAssocApplicationElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocApplicationElement_GetClassID__PS2,
    GetQueryKeyVal: CAssocApplicationElement__GetQueryKeyVal,
    InitSource: CAssocApplicationElement__InitSource,
    QueryString: CAssocApplicationElement_QueryString__AE,
    QueryObject: CAssocApplicationElement_QueryObject__AE,
);
shell_class_vtables!(
    g_CAssocProgidElement_Vtbl, g_CAssocProgidElement_AEVtbl, g_CAssocProgidElement_PS2Vtbl,
    dtor: CAssocProgidElement__deleting_dtor,
    GetClassID: CAssocProgidElement_GetClassID__PS2,
    UseEnumForDefaultVerb: CAssocProgidElement__UseEnumForDefaultVerb,
    InitSource: CAssocProgidElement__InitSource,
    QueryString: CAssocProgidElement_QueryString__AE,
);
shell_class_vtables!(
    g_CAssocClsidElement_Vtbl, g_CAssocClsidElement_AEVtbl, g_CAssocClsidElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocClsidElement_GetClassID__PS2,
    InitSource: CAssocClsidElement__InitSource,
);
shell_class_vtables!(
    g_CAssocSystemExtElement_Vtbl, g_CAssocSystemExtElement_AEVtbl, g_CAssocSystemExtElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocSystemExtElement_GetClassID__PS2,
    InitSource: CAssocSystemExtElement__InitSource,
);
shell_class_vtables!(
    g_CAssocFolderElement_Vtbl, g_CAssocFolderElement_AEVtbl, g_CAssocFolderElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocFolderElement_GetClassID__PS2,
    InitSource: CAssocFolderElement__InitSource,
    QueryString: CAssocFolderElement_QueryString__AE,
);
shell_class_vtables!(
    g_CAssocStarElement_Vtbl, g_CAssocStarElement_AEVtbl, g_CAssocStarElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocStarElement_GetClassID__PS2,
    InitSource: CAssocStarElement__InitSource,
    QueryString: CAssocStarElement_QueryString__AE,
);
shell_class_vtables!(
    g_CAssocPerceivedElement_Vtbl, g_CAssocPerceivedElement_AEVtbl, g_CAssocPerceivedElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocPerceivedElement_GetClassID__PS2,
    GetSource: CAssocPerceivedElement_GetSource__OWQS,
    GetQueryKeyVal: CAssocPerceivedElement__GetQueryKeyVal,
    InitSource: CAssocPerceivedElement__InitSource,
    GetVerbDelegate: CAssocPerceivedElement__GetVerbDelegate,
);
shell_class_vtables!(
    g_CAssocClientElement_Vtbl, g_CAssocClientElement_AEVtbl, g_CAssocClientElement_PS2Vtbl,
    dtor: CAssocShellElement__deleting_dtor,
    GetClassID: CAssocClientElement_GetClassID__PS2,
    InitSource: CAssocClientElement__InitSource,
    QueryString: CAssocClientElement_QueryString__AE,
);

// ---- construction / destruction ----------------------------------------------------------------

#[inline(always)]
fn CAssocElement__ctor(lpVtbl: *const CAssocElementVtbl, lpVtblAE: *const IAssociationElementOldVtbl) -> CAssocElement {
    CAssocElement { lpVtbl, lpVtblAssocElement: lpVtblAE, m_cRefs: 1, m_pSource: null_mut() }
}

#[inline(always)]
fn CAssocShellElement__ctor(
    lpVtbl: &'static CAssocShellElementVtbl,
    lpVtblAE: &'static IAssociationElementOldVtbl,
    lpVtblPS2: &'static IPersistString2Vtbl,
) -> CAssocShellElement {
    CAssocShellElement {
        base: CAssocElement__ctor(&lpVtbl.base, lpVtblAE),
        lpVtblPersistString2: lpVtblPS2,
        m_pszName: null_mut(),
        m_szBuff: [0; 64],
    }
}

/// CAssocElement::~CAssocElement (elements.cpp:623), the non-deleting body.
unsafe fn CAssocElement__dtor(this: *mut CAssocElement) {
    if !(*this).m_pSource.is_null() {
        (*(*this).m_pSource).Release();
        (*this).m_pSource = null_mut();
    }
}

/// CAssocShellElement::~CAssocShellElement (elements.cpp:777), then the base's.
unsafe fn CAssocShellElement__dtor(this: *mut CAssocElement) {
    let shell = _Shell(this);
    if !(*shell).m_pszName.is_null() && (*shell).m_pszName != (*shell).m_szBuff.as_mut_ptr() {
        LocalFree((*shell).m_pszName as HLOCAL);
    }
    CAssocElement__dtor(this);
}

/// CAssocProgidElement::~CAssocProgidElement (elements.cpp:1217), then the bases'.
unsafe fn CAssocProgidElement__dtor(this: *mut CAssocElement) {
    let progid = this as *mut CAssocProgidElement;
    if !(*progid).m_pSource2.is_null() {
        (*(*progid).m_pSource2).Release();
        (*progid).m_pSource2 = null_mut();
    }
    CAssocShellElement__dtor(this);
}

// Deleting destructors. Every object comes from cpp_new (one calloc block), so cpp_free frees
// it whatever its most-derived size.
unsafe fn CAssocShellVerbElement__deleting_dtor(this: *mut CAssocElement) {
    CAssocElement__dtor(this);
    cpp_free(this as *mut c_void);
}
unsafe fn CAssocShellElement__deleting_dtor(this: *mut CAssocElement) {
    CAssocShellElement__dtor(this);
    cpp_free(this as *mut c_void);
}
unsafe fn CAssocProgidElement__deleting_dtor(this: *mut CAssocElement) {
    CAssocProgidElement__dtor(this);
    cpp_free(this as *mut c_void);
}

// ---- CAssocElement methods (elements.cpp:620-772) ---------------------------------------------

unsafe fn CAssocElement__GetQueryKeyVal(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT {
    *ppItems = null();
    0
}

unsafe fn CAssocElement__QueryKeyValAny(
    this: *mut CAssocElement,
    callback: QUERY_CALLBACK,
    pItems: *const QUERYKEYVAL,
    cItems: UINT,
    pQS: *mut IQuerySourceOld,
    query: ASSOCQUERY,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    let pItem = _FindKeyVal(query, pItems, cItems);
    if pItem.is_null() {
        return E_INVALIDARG;
    }

    let mut szBuff = [0 as WCHAR; 128];
    let mut key: PCWSTR = (*pItem).key;
    if (query & ASSOCQUERY_EXTRA_NON_VERB) != 0 && !key.is_null() {
        let _: HRESULT = StringCchPrintfW!(szBuff.as_mut_ptr(), szBuff.len(), key, valueName);
        key = szBuff.as_ptr();
    }
    callback(pQS, query, key, (*pItem).value, pValue)
}

unsafe fn CAssocElement__QuerySourceAny(
    this: *mut CAssocElement,
    callback: QUERY_CALLBACK,
    pSource: *mut IQuerySourceOld,
    dwFlags: DWORD,
    query: ASSOCQUERY,
    valueName: PCWSTR,
    pValue: PVOID,
) -> HRESULT {
    if pSource.is_null() {
        return E_INVALIDARG;
    }

    if query == (ASSOCQUERY_SDED | ASSOCQUERY_EXTRA_NON_VERB) || query == ASSOCQUERY_LOCALIZEDSTRING {
        return callback(pSource, query, null(), valueName, pValue);
    }

    if (query & dwFlags) != dwFlags {
        return E_INVALIDARG;
    }

    let mut pItems: *const QUERYKEYVAL = null();
    let cItems = (_Vtbl(this)._GetQueryKeyVal)(this, &mut pItems);
    if cItems == 0 {
        return E_INVALIDARG;
    }

    CAssocElement__QueryKeyValAny(this, callback, pItems, cItems, pSource, query, valueName, pValue)
}

unsafe fn CAssocElement_QueryInterface(this: *mut CAssocElement, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    // Not in the C (elements.cpp:691): IID_IUnknown. COM requires every object to answer it
    // (it is how identity is compared), and the C++ falls through to E_NOINTERFACE. Answer with
    // the primary interface, which is the object's identity pointer.
    if IsEqualGUID!(riid, IID_IObjectWithQuerySourceOld()) || IsEqualGUID!(riid, &IID_IUnknown) {
        *ppv = _OWQS(this) as PVOID;
        CAssocElement_AddRef(this);
        return S_OK;
    }
    if IsEqualGUID!(riid, &IID_IAssociationElementOld) {
        *ppv = _AE(this) as PVOID;
        CAssocElement_AddRef(this);
        return S_OK;
    }
    ERR!("E_NOINTERFACE: %s\n", wine_dbgstr_guid(riid));
    *ppv = null_mut();
    E_NOINTERFACE
}

unsafe fn CAssocElement_AddRef(this: *mut CAssocElement) -> ULONG {
    InterlockedIncrement(core::ptr::addr_of_mut!((*this).m_cRefs)) as ULONG
}

unsafe fn CAssocElement_Release(this: *mut CAssocElement) -> ULONG {
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this).m_cRefs));
    if refs == 0 {
        (_Vtbl(this).__deleting_dtor)(this);
    }
    refs as ULONG
}

unsafe fn CAssocElement_SetSource(this: *mut CAssocElement, pSource: *mut IQuerySourceOld) -> HRESULT {
    if !(*this).m_pSource.is_null() {
        return E_UNEXPECTED;
    }
    (*this).m_pSource = pSource;
    (*(*this).m_pSource).AddRef();
    S_OK
}

unsafe fn CAssocElement_GetSource(this: *mut CAssocElement, riid: REFIID, ppSource: *mut PVOID) -> HRESULT {
    if (*this).m_pSource.is_null() {
        *ppSource = null_mut();
        return E_NOINTERFACE;
    }
    (*(*this).m_pSource).QueryInterface(riid, ppSource)
}

unsafe fn CAssocElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    *ppszValue = null_mut();
    CAssocElement__QuerySourceAny(this, _QuerySourceString, (*this).m_pSource, ASSOCQUERY_STRING | ASSOCQUERY_DIRECT,
                                  query, key, ppszValue as PVOID)
}

unsafe fn CAssocElement_QueryDword(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, pdwValue: *mut DWORD) -> HRESULT {
    CAssocElement__QuerySourceAny(this, _QuerySourceDword, (*this).m_pSource, ASSOCQUERY_DWORD | ASSOCQUERY_DIRECT,
                                  query, key, pdwValue as PVOID)
}

unsafe fn CAssocElement_QueryExists(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR) -> HRESULT {
    CAssocElement__QuerySourceAny(this, _QuerySourceExists, (*this).m_pSource, ASSOCQUERY_STRING | ASSOCQUERY_DIRECT,
                                  query, key, null_mut())
}

unsafe fn CAssocElement_QueryDirect(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppBlob: *mut *mut FLAGGED_BYTE_BLOB) -> HRESULT {
    *ppBlob = null_mut();
    CAssocElement__QuerySourceAny(this, _QuerySourceDirect, (*this).m_pSource, ASSOCQUERY_DIRECT, query, key, ppBlob as PVOID)
}

unsafe fn CAssocElement_QueryObject(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, riid: REFIID, ppvObj: *mut PVOID) -> HRESULT {
    *ppvObj = null_mut();
    E_NOTIMPL
}

// ---- CAssocShellElement methods (elements.cpp:774-1029) ---------------------------------------

unsafe fn CAssocShellElement_QueryInterface(this: *mut CAssocElement, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IPersist) {
        *ppv = _PS2(this) as PVOID; // static_cast<IPersist*>: IPersistString2 derives from IPersist
        CAssocElement_AddRef(this);
        return S_OK;
    }
    if IsEqualGUID!(riid, &IID_IPersistString2) {
        *ppv = _PS2(this) as PVOID;
        CAssocElement_AddRef(this);
        return S_OK;
    }
    CAssocElement_QueryInterface(this, riid, ppv)
}

unsafe fn CAssocShellElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    _QuerySourceCreateFromKey(HKEY_CLASSES_ROOT, (*_Shell(this)).m_pszName, 0, &mut (*this).m_pSource)
}

unsafe fn CAssocShellElement__GetQueryKeyVal(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT {
    *ppItems = g_shellKeyVals.as_ptr();
    g_shellKeyVals.len() as UINT
}

unsafe fn CAssocShellElement__UseEnumForDefaultVerb(this: *mut CAssocElement) -> BOOL {
    FALSE
}

unsafe fn CAssocShellElement__IsAppSource(this: *mut CAssocElement) -> BOOL {
    FALSE
}

unsafe fn CAssocShellElement__GetVerbDelegate(
    this: *mut CAssocElement,
    pszSrc: PCWSTR,
    ppElement: *mut *mut IAssociationElementOld,
) -> HRESULT {
    if (*this).m_pSource.is_null() {
        return E_FAIL;
    }

    let mut hr: HRESULT;
    let mut pSource: *mut IQuerySourceOld = null_mut();
    if !pszSrc.is_null() {
        hr = QSOpen2((*this).m_pSource, L!("shell"), pszSrc, 0, &mut pSource);
    } else {
        hr = CAssocShellElement__DefaultVerbSource(this, &mut pSource);
    }

    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let bAppSource = (_ShellVtbl(this)._IsAppSource)(this);
    let pElement = CAssocShellVerbElement__new(bAppSource);
    if pElement.is_null() {
        ERR!("E_OUTOFMEMORY\n");
        (*pSource).Release();
        return E_OUTOFMEMORY;
    }

    hr = CAssocElement_SetSource(pElement as *mut CAssocElement, pSource);
    *ppElement = _AE(pElement as *mut CAssocElement);
    (*pSource).Release();
    hr
}

unsafe fn CAssocShellElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    if (query & ASSOCQUERY_EXTRA_VERB) == 0 {
        return CAssocElement_QueryString(this, query, key, ppszValue);
    }

    let mut pDelegate: *mut IAssociationElementOld = null_mut();
    let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pDelegate).QueryString(query, null(), ppszValue);
    (*pDelegate).Release();
    hr
}

unsafe fn CAssocShellElement_QueryDword(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, pdwValue: *mut DWORD) -> HRESULT {
    if (query & ASSOCQUERY_EXTRA_VERB) == 0 {
        return CAssocElement_QueryDword(this, query, key, pdwValue);
    }

    let mut pDelegate: *mut IAssociationElementOld = null_mut();
    let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pDelegate).QueryDword(query, null(), pdwValue);
    (*pDelegate).Release();
    hr
}

unsafe fn CAssocShellElement_QueryExists(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR) -> HRESULT {
    if (query & ASSOCQUERY_EXTRA_VERB) == 0 {
        return CAssocElement_QueryExists(this, query, key);
    }

    let mut pDelegate: *mut IAssociationElementOld = null_mut();
    let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pDelegate).QueryExists(query, null());
    (*pDelegate).Release();
    hr
}

unsafe fn CAssocShellElement_QueryDirect(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppBlob: *mut *mut FLAGGED_BYTE_BLOB) -> HRESULT {
    if (query & ASSOCQUERY_EXTRA_VERB) == 0 {
        return CAssocElement_QueryDirect(this, query, key, ppBlob);
    }

    let mut pDelegate: *mut IAssociationElementOld = null_mut();
    let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pDelegate).QueryDirect(query, null(), ppBlob);
    (*pDelegate).Release();
    hr
}

unsafe fn CAssocShellElement_QueryObject(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, riid: REFIID, ppvObj: *mut PVOID) -> HRESULT {
    if (query & ASSOCQUERY_EXTRA_VERB) == 0 {
        *ppvObj = null_mut();
        return E_INVALIDARG;
    }

    let mut pDelegate: *mut IAssociationElementOld = null_mut();
    let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    if query == (ASSOCQUERY_OBJECT | ASSOCQUERY_EXTRA_VERB) {
        hr = (*pDelegate).QueryInterface(riid, ppvObj);
    } else {
        hr = (*pDelegate).QueryObject(query, null(), riid, ppvObj);
    }

    (*pDelegate).Release();
    hr
}

unsafe fn CAssocShellElement_SetString(this: *mut CAssocElement, psz: PCWSTR) -> HRESULT {
    let shell = _Shell(this);
    if !(*shell).m_pszName.is_null() {
        return E_UNEXPECTED;
    }

    let cchBuff: UINT;
    let cchString: UINT = lstrlenW(psz) as UINT;
    let pszBuff: PWSTR;
    if cchString as usize >= (*shell).m_szBuff.len() {
        cchBuff = cchString + 1;
        pszBuff = LocalAlloc(LPTR, (cchBuff as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as PWSTR;
    } else {
        pszBuff = (*shell).m_szBuff.as_mut_ptr();
        cchBuff = (*shell).m_szBuff.len() as UINT;
    }

    (*shell).m_pszName = pszBuff;
    if (*shell).m_pszName.is_null() {
        return E_UNEXPECTED;
    }

    StringCchCopyW(pszBuff, cchBuff as usize, psz);
    (_ShellVtbl(this)._InitSource)(this)
}

unsafe fn CAssocShellElement_GetString(this: *mut CAssocElement, ppsz: *mut PWSTR) -> HRESULT {
    SHStrDupW((*_Shell(this)).m_pszName, ppsz)
}

unsafe fn CAssocShellElement__DefaultVerbSource(this: *mut CAssocElement, ppSource: *mut *mut IQuerySourceOld) -> HRESULT {
    let mut pShellSource: *mut IQuerySourceOld = null_mut();
    let mut hr = (*(*this).m_pSource).OpenSource(L!("shell"), FALSE, &mut pShellSource);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    // The C (elements.cpp:989) leaves pszValue uninitialized and relies on QueryValueString NULLing it on failure
    // (CRegistrySource does); start it at NULL so any IQuerySourceOld is safe.
    let mut pszValue: PWSTR = null_mut();
    let mut pszVerb: PCWSTR = L!("open");
    if SUCCEEDED!((*pShellSource).QueryValueString(null(), null(), &mut pszValue)) {
        pszVerb = pszValue;
    }

    hr = (*pShellSource).OpenSource(pszVerb, FALSE, ppSource);
    if FAILED_UNEXPECTEDLY!(hr) {
        if !pszValue.is_null() {
            let nDelim: INT = StrCSpnW(pszValue, L!(" ,"));
            if nDelim != lstrlenW(pszValue) {
                *pszValue.add(nDelim as usize) = UNICODE_NULL as WCHAR;
                hr = (*pShellSource).OpenSource(pszValue, FALSE, ppSource);
            }
        } else {
            let mut pEnum: *mut IEnumString = null_mut();
            if (_ShellVtbl(this)._UseEnumForDefaultVerb)(this) != 0
                && SUCCEEDED!((*pShellSource).EnumSources(&mut pEnum))
            {
                let mut pszFirst: PWSTR = null_mut();
                let mut cFetched: ULONG = 0;
                // The C (elements.cpp:1013) tests only SUCCEEDED(Next(...)), but an empty "shell" key makes Next
                // return S_FALSE with nothing fetched, and OpenSource(NULL) would then hand back
                // the "shell" key itself as the verb. Require a fetched name.
                if SUCCEEDED!((*pEnum).Next(1, &mut pszFirst, &mut cFetched)) && !pszFirst.is_null() {
                    hr = (*pShellSource).OpenSource(pszFirst, FALSE, ppSource);
                    CoTaskMemFree(pszFirst as LPVOID);
                }
                (*pEnum).Release();
            }
        }
    }

    if !pszValue.is_null() {
        CoTaskMemFree(pszValue as LPVOID);
    }

    (*pShellSource).Release();
    hr
}

// ---- CAssocShellVerbElement methods (elements.cpp:1031-1124) ----------------------------------

unsafe fn CAssocShellVerbElement__new(bAppSource: BOOL) -> *mut CAssocShellVerbElement {
    cpp_new(CAssocShellVerbElement {
        base: CAssocElement__ctor(&g_CAssocShellVerbElement_Vtbl, &g_CAssocShellVerbElement_AEVtbl),
        m_bAppSource: bAppSource,
    })
}

unsafe fn CAssocShellVerbElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppwsz: *mut PWSTR) -> HRESULT {
    let mut hr = CAssocElement_QueryString(this, query, key, ppwsz);
    if SUCCEEDED!(hr) {
        return hr;
    }

    let mut psz: PWSTR = null_mut();
    if query == ASSOCQUERY_SEV_7 {
        hr = CAssocElement_QueryString(this, ASSOCQUERY_COMMAND, null(), &mut psz);
        if SUCCEEDED!(hr) {
            hr = _ExeFromCmd(psz, ppwsz);
        }
        if !psz.is_null() {
            CoTaskMemFree(psz as LPVOID);
        }
        return hr;
    }

    if query == ASSOCQUERY_DDEEXEC_APPLICATION {
        hr = V_QueryString(this, ASSOCQUERY_DELEGATE, null(), &mut psz);
        if SUCCEEDED!(hr) {
            PathStripPathW(psz);
            PathRemoveExtensionW(psz);
        }
        *ppwsz = psz;
        return hr;
    }

    if query == ASSOCQUERY_DDEEXEC_TOPIC {
        return SHStrDupW(L!("System"), ppwsz);
    }

    if (*(this as *mut CAssocShellVerbElement)).m_bAppSource == 0 && query == ASSOCQUERY_VERB_FRIENDLYAPPNAME {
        let mut pElement: *mut IAssociationElementOld = null_mut();
        hr = CAssocShellVerbElement__GetAppDelegate(this, &IID_IAssociationElementOld,
                                                    &mut pElement as *mut _ as *mut PVOID);
        if SUCCEEDED!(hr) {
            hr = (*pElement).QueryString(ASSOCQUERY_APPKEY_FRIENDLYAPPNAME, null(), ppwsz);
            (*pElement).Release();
        }
    }

    hr
}

unsafe fn CAssocShellVerbElement__GetQueryKeyVal(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT {
    *ppItems = g_shellVerbKeyVals.as_ptr();
    g_shellVerbKeyVals.len() as UINT
}

unsafe fn CAssocShellVerbElement__GetAppDelegate(this: *mut CAssocElement, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    let mut psz: PWSTR = null_mut();
    let mut hr = CAssocElement_QueryString(this, ASSOCQUERY_DELEGATE, null(), &mut psz);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pPS2: *mut IPersistString2 = null_mut();
    hr = AssocCreateElement(&CLSID_AssocApplicationElement, &IID_IPersistString2,
                            &mut pPS2 as *mut _ as *mut PVOID);
    if SUCCEEDED!(hr) {
        hr = (*pPS2).SetString(psz);
        if SUCCEEDED!(hr) {
            hr = (*pPS2).QueryInterface(riid, ppv);
        }
        (*pPS2).Release();
    }

    if !psz.is_null() {
        CoTaskMemFree(psz as LPVOID);
    }

    hr
}

unsafe fn CAssocShellVerbElement_QueryObject(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, riid: REFIID, ppvObj: *mut PVOID) -> HRESULT {
    if query != ASSOCQUERY_OBJECT_EV_1 {
        return E_INVALIDARG;
    }
    CAssocShellVerbElement__GetAppDelegate(this, riid, ppvObj)
}

// ---- CAssocApplicationElement methods (elements.cpp:1126-1212) --------------------------------

unsafe fn CAssocApplicationElement__GetQueryKeyVal(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT {
    *ppItems = g_shellAppKeyVals.as_ptr();
    g_shellAppKeyVals.len() as UINT
}

unsafe fn CAssocApplicationElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    let app = this as *mut CAssocApplicationElement;
    let m_pszName = (*app).base.m_pszName;
    let pchFileName: PWSTR = PathFindFileNameW(m_pszName);

    let mut szSubKey = [0 as WCHAR; MAX_PATH_US];
    _MakeApplicationsKey(pchFileName, szSubKey.as_mut_ptr(), szSubKey.len() as UINT);

    let hr = QuerySourceCreateFromKey(HKEY_CLASSES_ROOT, szSubKey.as_ptr(), FALSE, &IID_IQuerySourceOld,
                                      &mut (*this).m_pSource as *mut _ as *mut *mut c_void);
    (*app).m_bHasDir = (pchFileName != m_pszName) as BOOL;
    if FAILED_UNEXPECTEDLY!(hr) && (*app).m_bHasDir != 0 && PathFileExistsW(m_pszName) != 0 {
        return S_FALSE;
    }

    hr
}

unsafe fn CAssocApplicationElement_QueryObject(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, riid: REFIID, ppv: *mut PVOID) -> HRESULT {
    if query == ASSOCQUERY_OBJECT_EV_1 {
        return CAssocElement_QueryInterface(this, riid, ppv);
    }
    CAssocShellElement_QueryObject(this, query, key, riid, ppv)
}

unsafe fn CAssocApplicationElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppsz: *mut PWSTR) -> HRESULT {
    let hr = CAssocShellElement_QueryString(this, query, key, ppsz);
    if FAILED_UNEXPECTEDLY!(hr) && query == ASSOCQUERY_APPKEY_FRIENDLYAPPNAME {
        return CAssocApplicationElement__GetAppDisplayName(this, ppsz);
    }

    hr
}

unsafe fn CAssocApplicationElement__GetAppDisplayName(this: *mut CAssocElement, ppsz: *mut PWSTR) -> HRESULT {
    let app = this as *mut CAssocApplicationElement;
    let mut pszName: PWSTR = null_mut();
    if (*app).m_bHasDir == 0 {
        let hr = V_QueryString(this, ASSOCQUERY_DELEGATE, null(), &mut pszName);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
    } else {
        pszName = (*app).base.m_pszName;
    }

    let mut szData = [0 as WCHAR; MAX_PATH_US];
    let mut cbData: DWORD = core::mem::size_of_val(&szData) as DWORD;
    let flags: DWORD = (_shellkey_flags_SHKEY_Subkey_MUICache | _shellkey_flags_SHKEY_Key_ShellNoRoam
                        | _shellkey_flags_SHKEY_Root_HKCU) as DWORD;
    let mut hr = SKGetValueW(flags, null(), pszName, null_mut(), szData.as_mut_ptr() as *mut c_void, &mut cbData);
    if FAILED_UNEXPECTEDLY!(hr) {
        let mut cchData: UINT = MAX_PATH;
        if SHGetFileDescriptionW(pszName, null(), null(), szData.as_mut_ptr(), &mut cchData) != 0 {
            let cchName: INT = lstrlenW(szData.as_ptr());
            let cbName: UINT = (cchName as UINT + 1) * core::mem::size_of::<WCHAR>() as UINT;
            SKSetValueW(flags, null(), pszName, REG_SZ as DWORD, szData.as_mut_ptr() as *mut c_void, cbName);
            hr = S_OK;
        }
    }

    if SUCCEEDED!(hr) {
        hr = SHStrDupW(szData.as_ptr(), ppsz);
    }

    if (*app).m_bHasDir == 0 {
        CoTaskMemFree(pszName as LPVOID);
    }

    hr
}

// ---- CAssocProgidElement methods (elements.cpp:1214-1304) -------------------------------------

unsafe fn CAssocProgidElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    let hr = CAssocShellElement_QueryString(this, query, key, ppszValue);
    if SUCCEEDED!(hr) {
        return hr;
    }

    let m_pSource2 = (*(this as *mut CAssocProgidElement)).m_pSource2;
    if !m_pSource2.is_null() && (query & ASSOCQUERY_FALLBACK) != 0 {
        return CAssocElement__QueryKeyValAny(this, _QuerySourceString,
                                             g_progidKeyVals.as_ptr(), g_progidKeyVals.len() as UINT,
                                             m_pSource2,
                                             query,
                                             key,
                                             ppszValue as PVOID);
    }

    if !(*this).m_pSource.is_null() && query == ASSOCQUERY_FRIENDLYAPPNAME {
        return (*(*this).m_pSource).QueryValueString(null(), null(), ppszValue);
    }

    hr
}

unsafe fn CAssocProgidElement__UseEnumForDefaultVerb(this: *mut CAssocElement) -> BOOL {
    TRUE
}

unsafe fn CAssocProgidElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    let progid = this as *mut CAssocProgidElement;
    let m_pszName = (*progid).base.m_pszName;
    let mut hr: HRESULT = S_OK;
    let mut pszName: PWSTR = null_mut();

    // C: `goto Exit` when the extension's source can't be created; the labeled block is that.
    'Exit: {
        if *m_pszName == b'.' as WCHAR {
            hr = _QuerySourceCreateFromKey(HKEY_CLASSES_ROOT, m_pszName, 0, &mut (*progid).m_pSource2);
            if FAILED_UNEXPECTEDLY!(hr) {
                break 'Exit;
            }

            hr = (*(*progid).m_pSource2).QueryValueString(null(), null(), &mut pszName);
        } else {
            pszName = m_pszName;
        }

        if SUCCEEDED!(hr) {
            let hKey = _OpenProgidKey(pszName);
            if !hKey.is_null() {
                hr = _QuerySourceCreateFromKey(hKey, null(), FALSE, &mut (*this).m_pSource);
                RegCloseKey(hKey);
            } else {
                hr = E_UNEXPECTED;
            }

            if pszName != m_pszName {
                CoTaskMemFree(pszName as LPVOID);
            }
        }
    }

    if FAILED_UNEXPECTEDLY!(hr) && !(*progid).m_pSource2.is_null() {
        (*this).m_pSource = (*progid).m_pSource2;
        (*progid).m_pSource2 = null_mut();
        return S_FALSE;
    }

    hr
}

// ---- CAssocClsidElement / CAssocSystemExtElement (elements.cpp:1306-1335) ----------------------

unsafe fn CAssocClsidElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    _QuerySourceCreateFromKey2(HKEY_CLASSES_ROOT, L!("CLSID"), (*_Shell(this)).m_pszName, &mut (*this).m_pSource)
}

unsafe fn CAssocSystemExtElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    _QuerySourceCreateFromKey2(HKEY_CLASSES_ROOT, L!("SystemFileAssociations"), (*_Shell(this)).m_pszName,
                               &mut (*this).m_pSource)
}

// ---- CAssocFolderElement (elements.cpp:1337-1358) -----------------------------------------------

unsafe fn CAssocFolderElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    if query == ASSOCQUERY_FRIENDLYAPPNAME {
        return _SHAllocLoadString(GetModuleHandleW(L!("shlwapi.dll")), IDS_FOLDER, ppszValue);
    }
    CAssocShellElement_QueryString(this, query, key, ppszValue)
}

unsafe fn CAssocFolderElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    QuerySourceCreateFromKey(HKEY_CLASSES_ROOT, L!("Folder"), FALSE, &IID_IQuerySourceOld,
                             &mut (*this).m_pSource as *mut _ as *mut *mut c_void)
}

// ---- CAssocStarElement (elements.cpp:1360-1382) -------------------------------------------------

unsafe fn CAssocStarElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    if query == ASSOCQUERY_FRIENDLYAPPNAME {
        return _GetFileTypeName((*_Shell(this)).m_pszName, ppszValue);
    }

    CAssocShellElement_QueryString(this, query, key, ppszValue)
}

unsafe fn CAssocStarElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    QuerySourceCreateFromKey(HKEY_CLASSES_ROOT, L!("*"), FALSE, &IID_IQuerySourceOld,
                             &mut (*this).m_pSource as *mut _ as *mut *mut c_void)
}

// ---- CAssocPerceivedElement (elements.cpp:1384-1439) --------------------------------------------

unsafe fn CAssocPerceivedElement__GetQueryKeyVal(this: *mut CAssocElement, ppItems: *mut *const QUERYKEYVAL) -> UINT {
    if (*(this as *mut CAssocPerceivedElement)).m_bPerceived != 0 {
        *ppItems = g_perceivedKeyVals.as_ptr();
        g_perceivedKeyVals.len() as UINT
    } else {
        *ppItems = g_shellKeyVals.as_ptr();
        g_shellKeyVals.len() as UINT
    }
}

unsafe fn CAssocPerceivedElement_GetSource(this: *mut CAssocElement, riid: REFIID, ppSource: *mut PVOID) -> HRESULT {
    *ppSource = null_mut();
    if (*(this as *mut CAssocPerceivedElement)).m_bPerceived != 0 {
        return E_FAIL;
    }

    CAssocElement_GetSource(this, riid, ppSource)
}

unsafe fn CAssocPerceivedElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    let perceived = this as *mut CAssocPerceivedElement;
    let mut type_: PERCEIVED = 0;
    let mut flags: INT = 0;
    let mut pszType: PWSTR = null_mut();
    let mut hr = AssocGetPerceivedType((*perceived).base.m_pszName, &mut type_, &mut flags, &mut pszType);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    (*perceived).m_bPerceived = ((flags & PERCEIVEDFLAG_NATIVESUPPORT) == 0) as BOOL;
    hr = _QuerySourceCreateFromKey2(HKEY_CLASSES_ROOT, L!("SystemFileAssociations"), pszType,
                                    &mut (*this).m_pSource);
    CoTaskMemFree(pszType as LPVOID);
    hr
}

unsafe fn CAssocPerceivedElement__GetVerbDelegate(
    this: *mut CAssocElement,
    pszSrc: PCWSTR,
    ppElement: *mut *mut IAssociationElementOld,
) -> HRESULT {
    if (*(this as *mut CAssocPerceivedElement)).m_bPerceived != 0 {
        return E_FAIL;
    }

    CAssocShellElement__GetVerbDelegate(this, pszSrc, ppElement)
}

// ---- CAssocClientElement (elements.cpp:1441-1602) ------------------------------------------------

unsafe fn CAssocClientElement_QueryString(this: *mut CAssocElement, query: ASSOCQUERY, key: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
    let mut hr: HRESULT;

    if query == ASSOCQUERY_DEFAULTICON {
        hr = CAssocElement_QueryString(this, ASSOCQUERY_DEFAULTICON, key, ppszValue);
        if SUCCEEDED!(hr) {
            return hr;
        }

        let mut pDelegate: *mut IAssociationElementOld = null_mut();
        let mut hr = (_ShellVtbl(this)._GetVerbDelegate)(this, key, &mut pDelegate);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = (*pDelegate).QueryString(ASSOCQUERY_DELEGATE, L!("open"), ppszValue);
        (*pDelegate).Release();
        return hr;
    }

    if query == ASSOCQUERY_FRIENDLYAPPNAME {
        hr = CAssocElement_QueryString(this, ASSOCQUERY_LOCALIZEDSTRING, L!("LocalizedString"), ppszValue);
        if SUCCEEDED!(hr) {
            return hr;
        }
        return CAssocElement_QueryString(this, ASSOCQUERY_SDED | ASSOCQUERY_EXTRA_NON_VERB, null(), ppszValue);
    }

    CAssocShellElement_QueryString(this, query, key, ppszValue)
}

unsafe fn CAssocClientElement__InitSource(this: *mut CAssocElement) -> HRESULT {
    let mut szBuff = [0 as WCHAR; MAX_PATH_US];
    let _: HRESULT = StringCchPrintfW!(szBuff.as_mut_ptr(), szBuff.len(), L!("SOFTWARE\\Clients\\%s"),
                                       (*_Shell(this)).m_pszName);

    let hr = CAssocClientElement__InitSourceFromKey(this, HKEY_CURRENT_USER, szBuff.as_ptr(), 0);
    if SUCCEEDED!(hr) {
        return hr;
    }
    CAssocClientElement__InitSourceFromKey(this, HKEY_LOCAL_MACHINE, szBuff.as_ptr(), 0)
}

unsafe fn CAssocClientElement__FixNetscapeRegistration(this: *mut CAssocElement) -> HRESULT {
    let mut hKeyParent: HKEY = null_mut();
    let mut error: LSTATUS = RegCreateKeyExW(HKEY_CURRENT_USER, L!("Software\\Clients\\Mail"), 0, null_mut(), 0,
                                             KEY_ALL_ACCESS as REGSAM, null_mut(), &mut hKeyParent, null_mut());
    if error != 0 {
        return E_FAIL;
    }

    let mut dwDisposition: DWORD = 0;
    let mut hKey: HKEY = null_mut();
    error = RegCreateKeyExW(hKeyParent, L!("Netscape Messenger"), 0, null_mut(), REG_OPTION_VOLATILE as DWORD,
                            KEY_ALL_ACCESS as REGSAM, null_mut(), &mut hKey, &mut dwDisposition);
    if error != 0 {
        SHDeleteKeyW(hKeyParent, L!("Netscape Messenger"));
        RegCloseKey(hKeyParent);
        return E_FAIL;
    }

    let mut hr: HRESULT = E_FAIL;
    if dwDisposition == REG_OPENED_EXISTING_KEY as DWORD
        || CAssocClientElement__CreateRepairedNetscapeRegistration(this, hKey) != 0
    {
        let mut pNewSource: *mut IQuerySourceOld = null_mut();
        hr = _QuerySourceCreateFromKey(hKey, null(), FALSE, &mut pNewSource);
        if SUCCEEDED!(hr) {
            if !(*this).m_pSource.is_null() {
                (*(*this).m_pSource).Release();
            }
            (*this).m_pSource = pNewSource;
        }
    }

    RegCloseKey(hKey);

    if FAILED_UNEXPECTEDLY!(hr) {
        SHDeleteKeyW(hKeyParent, L!("Netscape Messenger"));
    }

    RegCloseKey(hKeyParent);
    hr
}

unsafe fn CAssocClientElement__CreateRepairedNetscapeRegistration(this: *mut CAssocElement, hKey: HKEY) -> BOOL {
    let mut hkResult: HKEY = null_mut();
    let error: LSTATUS = RegOpenKeyExW(HKEY_LOCAL_MACHINE,
                                       L!("Software\\Clients\\Mail\\Netscape Messenger"),
                                       0, KEY_READ as REGSAM, &mut hkResult);
    if error != 0 {
        return FALSE;
    }

    let mut szIconFile = [0 as WCHAR; MAX_PATH_US];
    let cchIconFile = szIconFile.len();
    let error = _RegQueryString(hkResult, L!("Protocols\\mailto\\DefaultIcon"),
                                szIconFile.as_mut_ptr(), cchIconFile as LONG);
    if error == ERROR_SUCCESS as LSTATUS {
        PathParseIconLocationW(szIconFile.as_mut_ptr());
        StringCchCatW(szIconFile.as_mut_ptr(), cchIconFile, L!(",-1349"));
        _RegSetVolatileString(hKey, L!("DefaultIcon"), szIconFile.as_ptr());
    }

    let mut ret: BOOL = FALSE;
    let mut lpString2: PWSTR = null_mut();
    if _RegQueryString(hkResult, null(), szIconFile.as_mut_ptr(), cchIconFile as LONG) == ERROR_SUCCESS as LSTATUS
        && _RegSetVolatileString(hKey, null(), szIconFile.as_ptr()) == ERROR_SUCCESS as LSTATUS
        && _RegQueryString(hkResult, L!("Protocols\\mailto\\shell\\open\\command"),
                           szIconFile.as_mut_ptr(), cchIconFile as LONG) == ERROR_SUCCESS as LSTATUS
        && SUCCEEDED!(_ExeFromCmd(szIconFile.as_ptr(), &mut lpString2))
    {
        StringCchCopyW(szIconFile.as_mut_ptr(), cchIconFile, lpString2);
        CoTaskMemFree(lpString2 as LPVOID);
        PathQuoteSpacesW(szIconFile.as_mut_ptr());
        StringCchCatW(szIconFile.as_mut_ptr(), cchIconFile, L!(" -mail"));
        if _RegSetVolatileString(hKey, L!("shell\\open\\command"), szIconFile.as_ptr()) == ERROR_SUCCESS as LSTATUS {
            ret = TRUE;
        }
    }

    RegCloseKey(hkResult);
    ret
}

unsafe fn CAssocClientElement__InitSourceFromKey(this: *mut CAssocElement, hKey: HKEY, lpSubKey: PCWSTR, dwFlags: DWORD) -> HRESULT {
    let mut hKey2: HKEY = null_mut();
    let error: LSTATUS = RegOpenKeyExW(hKey, lpSubKey, 0, (KEY_READ | dwFlags) as REGSAM, &mut hKey2);
    if error != 0 {
        return E_INVALIDARG;
    }

    let mut hr: HRESULT = E_INVALIDARG;
    let mut hkeySrc: HKEY = null_mut();
    let mut szData = [0 as WCHAR; 80];
    let mut dwType: DWORD = 0;
    let mut cbData: DWORD = core::mem::size_of_val(&szData) as DWORD;
    let error = RegQueryValueExW(hKey2, null(), null_mut(), &mut dwType, szData.as_mut_ptr() as LPBYTE, &mut cbData);
    if error == ERROR_SUCCESS as LSTATUS && dwType == REG_SZ as DWORD && szData[0] != 0
        && RegOpenKeyExW(HKEY_LOCAL_MACHINE, lpSubKey, 0, KEY_READ as REGSAM, &mut hkeySrc) == ERROR_SUCCESS as LSTATUS
    {
        // Not in the C (elements.cpp:1587): _InitSource tries HKCU then HKLM, and an HKCU pass
        // that created m_pSource but then failed _FixNetscapeRegistration leaves it set, so the
        // HKLM pass would overwrite (leak) it. Drop the stale source first.
        if !(*this).m_pSource.is_null() {
            (*(*this).m_pSource).Release();
            (*this).m_pSource = null_mut();
        }
        hr = _QuerySourceCreateFromKey2(hkeySrc, null(), szData.as_ptr(), &mut (*this).m_pSource);
        RegCloseKey(hkeySrc);
    }

    RegCloseKey(hKey2);

    if FAILED_UNEXPECTEDLY!(hr)
        || lstrcmpiW((*_Shell(this)).m_pszName, L!("mail")) != 0
        || lstrcmpiW(szData.as_ptr(), L!("Netscape Messenger")) != 0
        || SUCCEEDED!(V_QueryExists(this, ASSOCQUERY_COMMAND, L!("open")))
    {
        return hr;
    }

    CAssocClientElement__FixNetscapeRegistration(this)
}

// ---- AssocCreateElement (elements.cpp:1604-1676) -------------------------------------------------

/// Allocate one shell-family object; NULL on out-of-memory (C++'s `new(std::nothrow)`).
unsafe fn _NewShellElement<T>(make: impl FnOnce(CAssocShellElement) -> T,
                              lpVtbl: &'static CAssocShellElementVtbl,
                              lpVtblAE: &'static IAssociationElementOldVtbl,
                              lpVtblPS2: &'static IPersistString2Vtbl) -> *mut IAssociationElementOld {
    let p: *mut T = cpp_new(make(CAssocShellElement__ctor(lpVtbl, lpVtblAE, lpVtblPS2)));
    if p.is_null() {
        return null_mut();
    }
    _AE(p as *mut CAssocElement)
}

/// AssocCreateElement [SHELL32.764] (Vista+), [SHLWAPI internal] (XP).
/// https://www.geoffchappell.com/studies/windows/shell/shell32/api/assocelem/createelement.htm
#[no_mangle]
pub unsafe extern "system" fn AssocCreateElement(rclsid: REFCLSID, riid: REFIID, ppvObj: *mut *mut c_void) -> HRESULT {
    let pElement: *mut IAssociationElementOld;
    if IsEqualGUID!(rclsid, &CLSID_AssocShellElement) {
        pElement = _NewShellElement(|base| base,
            &g_CAssocShellElement_Vtbl, &g_CAssocShellElement_AEVtbl, &g_CAssocShellElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocApplicationElement) {
        pElement = _NewShellElement(|base| CAssocApplicationElement { base, m_bHasDir: FALSE },
            &g_CAssocApplicationElement_Vtbl, &g_CAssocApplicationElement_AEVtbl, &g_CAssocApplicationElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocProgidElement) {
        pElement = _NewShellElement(|base| CAssocProgidElement { base, m_pSource2: null_mut() },
            &g_CAssocProgidElement_Vtbl, &g_CAssocProgidElement_AEVtbl, &g_CAssocProgidElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocClsidElement) {
        pElement = _NewShellElement(|base| CAssocClsidElement { base },
            &g_CAssocClsidElement_Vtbl, &g_CAssocClsidElement_AEVtbl, &g_CAssocClsidElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocSystemElement) {
        pElement = _NewShellElement(|base| CAssocSystemExtElement { base },
            &g_CAssocSystemExtElement_Vtbl, &g_CAssocSystemExtElement_AEVtbl, &g_CAssocSystemExtElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocFolderElement) {
        pElement = _NewShellElement(|base| CAssocFolderElement { base },
            &g_CAssocFolderElement_Vtbl, &g_CAssocFolderElement_AEVtbl, &g_CAssocFolderElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocStarElement) {
        pElement = _NewShellElement(|base| CAssocStarElement { base },
            &g_CAssocStarElement_Vtbl, &g_CAssocStarElement_AEVtbl, &g_CAssocStarElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocPerceivedElement) {
        pElement = _NewShellElement(|base| CAssocPerceivedElement { base, m_bPerceived: FALSE },
            &g_CAssocPerceivedElement_Vtbl, &g_CAssocPerceivedElement_AEVtbl, &g_CAssocPerceivedElement_PS2Vtbl);
    } else if IsEqualGUID!(rclsid, &CLSID_AssocClientElement) {
        pElement = _NewShellElement(|base| CAssocClientElement { base },
            &g_CAssocClientElement_Vtbl, &g_CAssocClientElement_AEVtbl, &g_CAssocClientElement_PS2Vtbl);
    } else {
        ERR!("rclsid: %s\n", wine_dbgstr_guid(rclsid));
        *ppvObj = null_mut();
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    if pElement.is_null() {
        ERR!("E_OUTOFMEMORY\n");
        return E_OUTOFMEMORY;
    }

    let hr = (*pElement).QueryInterface(riid, ppvObj);
    (*pElement).Release();
    hr
}
