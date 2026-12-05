use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp): debug-channel registration, handled by the crate's ERR!/WARN!/DPRINT1! macros.
pub type PDBGHELP_CREATE_USER_DUMP_CALLBACK = PVOID;
pub type PSYM_ENUMPROCESSES_CALLBACK = PVOID;
pub type PENUMSOURCEFILETOKENSCALLBACK = PVOID;
pub type PSYMSRV_INDEX_INFO = PVOID;
pub type POMAP = PVOID;

#[no_mangle]
pub unsafe extern "system" fn EnumerateLoadedModulesEx(
    hProcess: HANDLE,
    EnumLoadedModulesCallback: PENUMLOADED_MODULES_CALLBACK64,
    UserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DbgHelpCreateUserDump(
    pszFileName: LPSTR,
    Callback: PDBGHELP_CREATE_USER_DUMP_CALLBACK,
    pUserData: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DbgHelpCreateUserDumpW(
    pszFileName: LPWSTR,
    Callback: PDBGHELP_CREATE_USER_DUMP_CALLBACK,
    pUserData: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn FindFileInPath(
    hProcess: HANDLE,
    pszSearchPath: PCSTR,
    pszFileName: PCSTR,
    id: PVOID,
    two: DWORD,
    three: DWORD,
    flags: DWORD,
    FilePath: PSTR,
    callback: PFINDFILEINPATHCALLBACK,
    context: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn FindFileInSearchPath(
    hProcess: HANDLE,
    pszSearchPath: LPSTR,
    pszFileName: LPSTR,
    one: DWORD,
    two: DWORD,
    three: DWORD,
    pszFilePath: LPSTR,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymDeleteSymbol(
    hProcess: HANDLE,
    ModBase: ULONG64,
    pszName: PCSTR,
    Address: DWORD64,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymDeleteSymbolW(
    hProcess: HANDLE,
    ModBase: ULONG64,
    pszName: PCWSTR,
    Address: DWORD64,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumLinesW(
    hProcess: HANDLE,
    ModBase: ULONG64,
    pszObj: PCWSTR,
    pszFile: PCWSTR,
    Callback: PSYM_ENUMLINES_CALLBACKW,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumProcesses(
    Callback: PSYM_ENUMPROCESSES_CALLBACK,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSym(
    hProcess: HANDLE,
    ModBase: ULONG64,
    Callback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSymbolsForAddr(
    hProcess: HANDLE,
    Address: DWORD64,
    Callback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSymbolsForAddrW(
    hProcess: HANDLE,
    Address: DWORD64,
    Callback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateSymbolsW64(
    hProcess: HANDLE,
    ModBase: DWORD64,
    Callback: PSYM_ENUMSYMBOLS_CALLBACK64W,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumerateSymbolsW(
    hProcess: HANDLE,
    ModBase: DWORD,
    Callback: PSYM_ENUMSYMBOLS_CALLBACKW,
    pUserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFromNameW(
    hProcess: HANDLE,
    pszName: PCWSTR,
    Symbol: PSYMBOL_INFOW,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFromToken(
    hProcess: HANDLE,
    ModBase: DWORD64,
    Token: DWORD,
    Symbol: PSYMBOL_INFO,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFromTokenW(
    hProcess: HANDLE,
    ModBase: DWORD64,
    Token: DWORD,
    Symbol: PSYMBOL_INFOW,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetFileLineOffsets64(
    hProcess: HANDLE,
    pszModuleName: PCSTR,
    pszFileName: PCSTR,
    pBuffer: PDWORD64,
    BufferLines: ULONG,
) -> ULONG {
    // UNIMPLEMENTED;
    0 // C returns FALSE (windef.h: FALSE is 0), cast to the ULONG return
}

#[no_mangle]
pub unsafe extern "system" fn SymGetHomeDirectory(
    dwType: DWORD,
    pszDir: PSTR,
    Size: size_t,
) -> PCHAR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymGetHomeDirectoryW(
    dwType: DWORD,
    pszDir: PWSTR,
    Size: size_t,
) -> PWCHAR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLineNextW64(
    hProcess: HANDLE,
    Line: PIMAGEHLP_LINEW64,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetLinePrevW64(
    hProcess: HANDLE,
    Line: PIMAGEHLP_LINEW64,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetScope(
    hProcess: HANDLE,
    ModBase: ULONG64,
    Index: DWORD,
    Symbol: PSYMBOL_INFO,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetScopeW(
    hProcess: HANDLE,
    ModBase: ULONG64,
    Index: DWORD,
    Symbol: PSYMBOL_INFOW,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFile(
    hProcess: HANDLE,
    ModBase: ULONG64,
    pszParams: PCSTR,
    pszFileSpec: PCSTR,
    pszFilePath: PSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFileFromToken(
    hProcess: HANDLE,
    Token: PVOID,
    pszParams: PCSTR,
    pszFilePath: PSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFileFromTokenW(
    hProcess: HANDLE,
    Token: PVOID,
    pszParams: PCWSTR,
    pszFilePath: PWSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceFileW(
    hProcess: HANDLE,
    Base: ULONG64,
    Params: PCWSTR,
    FileSpec: PCWSTR,
    FilePath: PWSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceVarFromToken(
    hProcess: HANDLE,
    Token: PVOID,
    Params: PCSTR,
    VarName: PCSTR,
    Value: PSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSourceVarFromTokenW(
    hProcess: HANDLE,
    Token: PVOID,
    Params: PCWSTR,
    VarName: PCWSTR,
    Value: PWSTR,
    Size: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymbolFile(
    hProcess: HANDLE,
    pszSymPath: PCSTR,
    pszImageFile: PCSTR,
    Type: DWORD,
    SymbolFile: PSTR,
    cSymbolFile: size_t,
    DbgFile: PSTR,
    cDbgFile: size_t,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetSymbolFileW(
    hProcess: HANDLE,
    pszSymPath: PCWSTR,
    pszImageFile: PCWSTR,
    Type: DWORD,
    pszSymbolFile: PWSTR,
    cSymbolFile: size_t,
    pszDbgFile: PWSTR,
    cDbgFile: size_t,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetTypeFromNameW(
    hProcess: HANDLE,
    ModBase: ULONG64,
    pszName: PCWSTR,
    Symbol: PSYMBOL_INFOW,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetTypeInfoEx(
    hProcess: HANDLE,
    ModBase: DWORD64,
    Params: PIMAGEHLP_GET_TYPE_INFO_PARAMS,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymNext(hProcess: HANDLE, Symbol: PSYMBOL_INFO) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymNextW(hProcess: HANDLE, Symbol: PSYMBOL_INFOW) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymPrev(hProcess: HANDLE, Symbol: PSYMBOL_INFO) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymPrevW(hProcess: HANDLE, Symbol: PSYMBOL_INFOW) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSetScopeFromIndex(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    Index: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvDeltaName(
    hProcess: HANDLE,
    pszSymPath: PCSTR,
    pszType: PCSTR,
    pszFile1: PCSTR,
    pszFile2: PCSTR,
) -> PCSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvDeltaNameW(
    hProcess: HANDLE,
    pszSymPath: PCWSTR,
    pszType: PCWSTR,
    pszFile1: PCWSTR,
    pszFile2: PCWSTR,
) -> PCWSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexString(
    hProcess: HANDLE,
    pszSrvPath: PCSTR,
    pszFile: PCSTR,
    pszIndex: PSTR,
    Size: size_t,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexStringW(
    hProcess: HANDLE,
    pszSrvPath: PCWSTR,
    pszFile: PCWSTR,
    pszIndex: PWSTR,
    Size: size_t,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexes(
    File: PCSTR,
    Id: *mut GUID,
    Val1: *mut DWORD,
    Val2: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexesW(
    File: PCWSTR,
    Id: *mut GUID,
    Val1: *mut DWORD,
    Val2: *mut DWORD,
    dwFlags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetSupplement(
    hProcess: HANDLE,
    pszSymPath: PCSTR,
    pszNode: PCSTR,
    pszFile: PCSTR,
) -> PCSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetSupplementW(
    hProcess: HANDLE,
    pszSymPath: PCWSTR,
    pszNode: PCWSTR,
    pszFile: PCWSTR,
) -> PCWSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvIsStore(hProcess: HANDLE, pszPath: PCSTR) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvIsStoreW(hProcess: HANDLE, pszPath: PCWSTR) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvStoreFile(
    hProcess: HANDLE,
    pszSrvPath: PCSTR,
    pszFile: PCSTR,
    pszFlags: DWORD,
) -> PCSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvStoreFileW(
    hProcess: HANDLE,
    pszSrvPath: PCWSTR,
    pszFile: PCWSTR,
    dwFlags: DWORD,
) -> PCWSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvStoreSupplement(
    hProcess: HANDLE,
    pszSymPath: PCSTR,
    pszNode: PCSTR,
    pszFile: PCSTR,
    dwFlags: DWORD,
) -> PCSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvStoreSupplementW(
    hProcess: HANDLE,
    pszSymPath: PCWSTR,
    pszNode: PCWSTR,
    pszFile: PCWSTR,
    dwFlags: DWORD,
) -> PCWSTR {
    // UNIMPLEMENTED;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn FindDebugInfoFileExW(
    FileName: PCWSTR,
    SymbolPath: PCWSTR,
    DebugFilePath: PWSTR,
    Callback: PFIND_DEBUG_FILE_CALLBACKW,
    CallerData: PVOID,
) -> HANDLE {
    // UNIMPLEMENTED; return NULL;
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn SymAddSourceStream(
    hProcess: HANDLE,
    Base: ULONG64,
    StreamFile: PCSTR,
    Buffer: PBYTE,
    Size: size_t,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymAddSourceStreamW(
    hProcess: HANDLE,
    Base: ULONG64,
    FileSpec: PCWSTR,
    Buffer: PBYTE,
    Size: size_t,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumSourceFileTokens(
    hProcess: HANDLE,
    Base: ULONG64,
    Callback: PENUMSOURCEFILETOKENSCALLBACK,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymAddSourceStreamA(
    hProcess: HANDLE,
    Base: ULONG64,
    StreamFile: PCSTR,
    Buffer: PBYTE,
    Size: size_t,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumTypesByName(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    mask: PCSTR,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACK,
    UserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymEnumTypesByNameW(
    hProcess: HANDLE,
    BaseOfDll: ULONG64,
    mask: PCWSTR,
    EnumSymbolsCallback: PSYM_ENUMERATESYMBOLS_CALLBACKW,
    UserContext: PVOID,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymFindDebugInfoFile(
    hProcess: HANDLE,
    FileName: PCSTR,
    DebugFilePath: PSTR,
    Callback: PFIND_DEBUG_FILE_CALLBACK,
    CallerData: PVOID,
) -> HANDLE {
    // UNIMPLEMENTED;
    core::ptr::null_mut() // C: `return NULL;` (rosstubs.c)
}

#[no_mangle]
pub unsafe extern "system" fn SymFindDebugInfoFileW(
    hProcess: HANDLE,
    FileName: PCWSTR,
    DebugFilePath: PWSTR,
    Callback: PFIND_DEBUG_FILE_CALLBACKW,
    CallerData: PVOID,
) -> HANDLE {
    // UNIMPLEMENTED;
    core::ptr::null_mut() // C: `return NULL;` (rosstubs.c)
}

#[no_mangle]
pub unsafe extern "system" fn SymFindExecutableImage(
    hProcess: HANDLE,
    FileName: PCSTR,
    ImageFilePath: PSTR,
    Callback: PFIND_EXE_FILE_CALLBACK,
    CallerData: PVOID,
) -> HANDLE {
    // UNIMPLEMENTED;
    core::ptr::null_mut() // C: `return NULL;` (rosstubs.c)
}

#[no_mangle]
pub unsafe extern "system" fn SymFindExecutableImageW(
    hProcess: HANDLE,
    FileName: PCWSTR,
    ImageFilePath: PWSTR,
    Callback: PFIND_EXE_FILE_CALLBACKW,
    CallerData: PVOID,
) -> HANDLE {
    // UNIMPLEMENTED;
    core::ptr::null_mut() // C: `return NULL;` (rosstubs.c)
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexInfo(
    File: PCSTR,
    Info: PSYMSRV_INDEX_INFO,
    Flags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymSrvGetFileIndexInfoW(
    File: PCWSTR,
    Info: PSYMSRV_INDEX_INFO,
    Flags: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

pub unsafe extern "system" fn SymGetOmaps(
    hProcess: HANDLE,
    BaseOfDll: DWORD64,
    OmapTo: *mut POMAP,
    cOmapTo: PDWORD64,
    OmapFrom: *mut POMAP,
    cOmapFrom: PDWORD64,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SymGetUnwindInfo(
    hProcess: HANDLE,
    Address: DWORD64,
    Buffer: PVOID,
    Size: PULONG,
) -> BOOL {
    // UNIMPLEMENTED;
    FALSE
}
