// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
// npapi.h's provider-SPI types and WNNC_* capabilities: wnet.c's own island (lib.rs says why
// there are two); every other name comes from the prelude's `types` glob.
use crate::types_1::{
    PF_NPAddConnection,
    PF_NPAddConnection3,
    PF_NPCancelConnection,
    PF_NPCloseEnum,
    PF_NPEnumResource,
    PF_NPGetCaps,
    PF_NPGetConnection,
    PF_NPGetResourceInformation,
    PF_NPOpenEnum,
    WNNC_CONNECTION,
    WNNC_CON_ADDCONNECTION,
    WNNC_CON_ADDCONNECTION3,
    WNNC_CON_CANCELCONNECTION,
    WNNC_CON_GETCONNECTIONS,
    WNNC_DIALOG,
    WNNC_DLG_GETRESOURCEINFORMATION,
    WNNC_ENUMERATION,
    WNNC_ENUM_CONTEXT,
    WNNC_ENUM_GLOBAL,
    WNNC_ENUM_LOCAL,
    WNNC_NET_TYPE,
    WNNC_SPEC_VERSION,
};
pub static RUSTCONV_WSTR_14F41483E406: [u16; 13] = [
    0x0050u16, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_C28102BB491E: [u16; 13] = [
    0x006Eu16, 0x0065, 0x0074, 0x0070, 0x006C, 0x0077, 0x0069, 0x007A, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_E018F371C13A: [u16; 11] = [
    0x0052u16, 0x0065, 0x006D, 0x006F, 0x0074, 0x0065, 0x0050, 0x0061, 0x0074, 0x0068,
    0x0000,
];
pub static RUSTCONV_WSTR_EA6903A62155: [u16; 15] = [
    0x0043u16, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0054, 0x0079, 0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_FCF60029E473: [u16; 13] = [
    0x0050u16, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut providerTable: PWNetProviderTable =
    ::core::ptr::null::<_WNetProviderTable>() as *mut _WNetProviderTable;

static mut connectionType: [WCHAR; 15] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut providerName: [WCHAR; 13] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut remotePath: [WCHAR; 11] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut providerType: [WCHAR; 13] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut userName: [WCHAR; 9] = [
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[repr(C)]
pub struct _WNetProvider {
    pub hLib: HMODULE,
    pub name: PWSTR,
    pub getCaps: PF_NPGetCaps,
    pub dwSpecVersion: DWORD,
    pub dwNetType: DWORD,
    pub dwEnumScopes: DWORD,
    pub openEnum: PF_NPOpenEnum,
    pub enumResource: PF_NPEnumResource,
    pub closeEnum: PF_NPCloseEnum,
    pub getResourceInformation: PF_NPGetResourceInformation,
    pub addConnection: PF_NPAddConnection,
    pub addConnection3: PF_NPAddConnection3,
    pub cancelConnection: PF_NPCancelConnection,
    pub getConnection: PF_NPGetConnection,
}
pub type WNetProvider = _WNetProvider;
pub type PWNetProvider = *mut _WNetProvider;

#[repr(C)]
pub struct _WNetProviderTable {
    pub entireNetwork: LPWSTR,
    pub numAllocated: DWORD,
    pub numProviders: DWORD,
    pub table: [WNetProvider; 1],
}
pub type WNetProviderTable = _WNetProviderTable;
pub type PWNetProviderTable = *mut _WNetProviderTable;

pub const WNET_ENUMERATOR_TYPE_GLOBAL: i32 = 0;
pub const WNET_ENUMERATOR_TYPE_PROVIDER: i32 = 1;
pub const WNET_ENUMERATOR_TYPE_CONTEXT: i32 = 2;
pub const WNET_ENUMERATOR_TYPE_CONNECTED: i32 = 3;
pub const WNET_ENUMERATOR_TYPE_REMEMBERED: i32 = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _WNetEnumerator {
    pub enumType: DWORD,
    pub providerIndex: DWORD,
    pub handle: HANDLE,
    pub providerDone: BOOL,
    pub dwScope: DWORD,
    pub dwType: DWORD,
    pub dwUsage: DWORD,
    pub specific: _WNetEnumerator_specific,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union _WNetEnumerator_specific {
    pub net: *mut NETRESOURCEW,
    pub handles: *mut HANDLE,
    pub remembered: _WNetEnumerator_specific_remembered,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct _WNetEnumerator_specific_remembered {
    pub registry: HKEY,
    pub index: DWORD,
}
pub type WNetEnumerator = _WNetEnumerator;
pub type PWNetEnumerator = *mut _WNetEnumerator;

pub const BAD_PROVIDER_INDEX: DWORD = 0xffffffff;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct use_connection_context {
    pub hwndOwner: HWND,
    pub resource: *mut NETRESOURCEW,
    pub resourceA: *mut NETRESOURCEA,
    pub password: *mut WCHAR,
    pub userid: *mut WCHAR,
    pub flags: DWORD,
    pub accessname: *mut core::ffi::c_void,
    pub buffer_size: *mut DWORD,
    pub result: *mut DWORD,
    pub pre_set_accessname: Option<unsafe extern "C" fn(*mut use_connection_context, *mut WCHAR) -> DWORD>,
    pub set_accessname: Option<unsafe extern "C" fn(*mut use_connection_context, *mut WCHAR)>,
}

static mut _createConnectedEnumerator_unused: () = ();

unsafe extern "C" fn _tryLoadProvider(provider: PCWSTR) {
    static servicePrefix: [u16; 35] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F,
    0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069,
    0x0063, 0x0065, 0x0073, 0x005C, 0x0000,
];
    static serviceFmt: [u16; 21] = [
    0x0025u16, 0x0073, 0x0025, 0x0073, 0x005C, 0x004E, 0x0065, 0x0074, 0x0077, 0x006F,
    0x0072, 0x006B, 0x0050, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072,
    0x0000,
];
    let mut serviceName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hKey: HKEY = core::ptr::null_mut();

    TRACE!("%s\n", debugstr_w(provider));
    DbgPrint(b"[mpr] _tryLoadProvider: '%S' ENTER\n\0".as_ptr() as *const i8, provider);
    swprintf(
        serviceName.as_mut_ptr(),
        serviceFmt.as_ptr(),
        servicePrefix.as_ptr(),
        provider,
    );
    serviceName[(ARRAY_SIZE!(serviceName) - 1) as usize] = '\0' as u16;
    DbgPrint(b"[mpr] _tryLoadProvider: opening reg key\n\0".as_ptr() as *const i8);
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        serviceName.as_ptr(),
        0,
        KEY_READ,
        &mut hKey,
    ) == (ERROR_SUCCESS as i32)
    {
        static szProviderPath: [u16; 13] = [
    0x0050u16, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x0050, 0x0061,
    0x0074, 0x0068, 0x0000,
];
        let mut providerPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut type_: DWORD = 0;
        let mut size: DWORD = core::mem::size_of_val(&providerPath) as DWORD;

        DbgPrint(b"[mpr] _tryLoadProvider: reg key opened, reading ProviderPath\n\0".as_ptr() as *const i8);
        if RegQueryValueExW(
            hKey,
            szProviderPath.as_ptr(),
            core::ptr::null_mut(),
            &mut type_,
            providerPath.as_mut_ptr() as LPBYTE,
            &mut size,
        ) == (ERROR_SUCCESS as i32)
            && (type_ == REG_SZ || type_ == REG_EXPAND_SZ)
        {
            static szProviderName: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
            let mut name: PWSTR = core::ptr::null_mut();
            DbgPrint(
                b"[mpr] _tryLoadProvider: ProviderPath='%S'\n\0".as_ptr() as *const i8,
                providerPath.as_ptr(),
            );

            if type_ == REG_EXPAND_SZ {
                let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                if ExpandEnvironmentStringsW(
                    providerPath.as_ptr(),
                    path.as_mut_ptr(),
                    MAX_PATH,
                ) != 0
                {
                    lstrcpyW(providerPath.as_mut_ptr(), path.as_ptr());
                }
            }

            size = 0;
            RegQueryValueExW(
                hKey,
                szProviderName.as_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                &mut size,
            );
            if size != 0 {
                name = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    (size) as SIZE_T,
                ) as PWSTR;
                if RegQueryValueExW(
                    hKey,
                    szProviderName.as_ptr(),
                    core::ptr::null_mut(),
                    &mut type_,
                    name as LPBYTE,
                    &mut size,
                ) != (ERROR_SUCCESS as i32)
                    || type_ != REG_SZ
                {
                    HeapFree(GetProcessHeap(), 0, (name).cast());
                    name = core::ptr::null_mut();
                }
            }
            if !name.is_null() {
                let mut hLib: HMODULE;
                DbgPrint(
                    b"[mpr] _tryLoadProvider: calling LoadLibraryW('%S')\n\0".as_ptr() as *const i8,
                    providerPath.as_ptr(),
                );
                hLib = LoadLibraryW(providerPath.as_ptr());
                DbgPrint(
                    b"[mpr] _tryLoadProvider: LoadLibraryW returned %p\n\0".as_ptr() as *const i8,
                    hLib,
                );

                if !hLib.is_null() {
                    // MPR_GETPROC(proc) => GetProcAddress(hLib, "proc") transmuted to PF_proc
                    let getCaps: PF_NPGetCaps =
                        core::mem::transmute(GetProcAddress(hLib, b"NPGetCaps\0".as_ptr() as LPCSTR));

                    TRACE!("loaded lib %p\n", hLib);
                    if let Some(get_caps) = getCaps {
                        let connectCap: DWORD;
                        let provider_p: PWNetProvider = (*providerTable)
                            .table
                            .as_mut_ptr()
                            .add((*providerTable).numProviders as usize);

                        (*provider_p).hLib = hLib;
                        (*provider_p).name = name;
                        TRACE!("name is %s\n", debugstr_w(name));
                        (*provider_p).getCaps = getCaps;
                        (*provider_p).dwSpecVersion = get_caps(WNNC_SPEC_VERSION);
                        (*provider_p).dwNetType = get_caps(WNNC_NET_TYPE);
                        TRACE!("net type is 0x%08x\n", (*provider_p).dwNetType);
                        (*provider_p).dwEnumScopes = get_caps(WNNC_ENUMERATION);
                        if (*provider_p).dwEnumScopes != 0 {
                            TRACE!("supports enumeration\n");
                            (*provider_p).openEnum = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPOpenEnum\0".as_ptr() as LPCSTR,
                            ));
                            TRACE!("NPOpenEnum %p\n", (*provider_p).openEnum);
                            (*provider_p).enumResource = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPEnumResource\0".as_ptr() as LPCSTR,
                            ));
                            TRACE!("NPEnumResource %p\n", (*provider_p).enumResource);
                            (*provider_p).closeEnum = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPCloseEnum\0".as_ptr() as LPCSTR,
                            ));
                            TRACE!("NPCloseEnum %p\n", (*provider_p).closeEnum);
                            (*provider_p).getResourceInformation = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPGetResourceInformation\0".as_ptr() as LPCSTR,
                            ));
                            TRACE!(
                                "NPGetResourceInformation %p\n",
                                (*provider_p).getResourceInformation
                            );
                            if (*provider_p).openEnum.is_none()
                                || (*provider_p).enumResource.is_none()
                                || (*provider_p).closeEnum.is_none()
                            {
                                (*provider_p).openEnum = None;
                                (*provider_p).enumResource = None;
                                (*provider_p).closeEnum = None;
                                (*provider_p).dwEnumScopes = 0;
                                WARN!("Couldn't load enumeration functions\n");
                            }
                        }
                        connectCap = get_caps(WNNC_CONNECTION);
                        if connectCap & WNNC_CON_ADDCONNECTION != 0 {
                            (*provider_p).addConnection = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPAddConnection\0".as_ptr() as LPCSTR,
                            ));
                        }
                        if connectCap & WNNC_CON_ADDCONNECTION3 != 0 {
                            (*provider_p).addConnection3 = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPAddConnection3\0".as_ptr() as LPCSTR,
                            ));
                        }
                        if connectCap & WNNC_CON_CANCELCONNECTION != 0 {
                            (*provider_p).cancelConnection = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPCancelConnection\0".as_ptr() as LPCSTR,
                            ));
                        }
                        if connectCap & WNNC_CON_GETCONNECTIONS != 0 {
                            (*provider_p).getConnection = core::mem::transmute(GetProcAddress(
                                hLib,
                                b"NPGetConnection\0".as_ptr() as LPCSTR,
                            ));
                        }
                        TRACE!("NPAddConnection %p\n", (*provider_p).addConnection);
                        TRACE!("NPAddConnection3 %p\n", (*provider_p).addConnection3);
                        TRACE!("NPCancelConnection %p\n", (*provider_p).cancelConnection);
                        (*providerTable).numProviders += 1;
                    } else {
                        WARN!(
                            "Provider %s didn't export NPGetCaps\n",
                            debugstr_w(provider)
                        );
                        HeapFree(GetProcessHeap(), 0, (name).cast());
                        FreeLibrary(hLib);
                    }
                } else {
                    WARN!(
                        "Couldn't load library %s for provider %s\n",
                        debugstr_w(providerPath.as_ptr()),
                        debugstr_w(provider)
                    );
                    HeapFree(GetProcessHeap(), 0, (name).cast());
                }
            } else {
                WARN!(
                    "Couldn't get provider name for provider %s\n",
                    debugstr_w(provider)
                );
            }
        } else {
            WARN!("Couldn't open value %s\n", debugstr_w(szProviderPath.as_ptr()));
        }
        RegCloseKey(hKey);
    } else {
        WARN!(
            "Couldn't open service key for provider %s\n",
            debugstr_w(provider)
        );
    }
}

unsafe extern "C" fn _restoreSavedConnection(connection: HKEY, local: PWSTR) {
    let mut net: NETRESOURCEW = core::mem::zeroed();
    let mut type_: DWORD = 0;
    let mut prov: DWORD = 0;
    let mut index: DWORD = 0;
    let mut size: DWORD = 0;

    net.lpProvider = core::ptr::null_mut();
    net.lpRemoteName = core::ptr::null_mut();
    net.lpLocalName = core::ptr::null_mut();

    size = core::mem::size_of::<DWORD>() as DWORD;
    'cleanup: {
        if RegQueryValueExW(connection, RUSTCONV_WSTR_EA6903A62155.as_ptr(), core::ptr::null_mut(), &mut type_, &mut net.dwType as *mut DWORD as *mut BYTE, &mut size) != (ERROR_SUCCESS as i32) {
            return;
        }

        if type_ != REG_DWORD || size != core::mem::size_of::<DWORD>() as DWORD {
            return;
        }

        if RegQueryValueExW(connection, RUSTCONV_WSTR_FCF60029E473.as_ptr(), core::ptr::null_mut(), &mut type_, core::ptr::null_mut(), &mut size) != (ERROR_SUCCESS as i32) {
            return;
        }

        if type_ != REG_SZ {
            return;
        }

        net.lpProvider = HeapAlloc(GetProcessHeap(), 0, size as SIZE_T) as PWSTR;
        if net.lpProvider.is_null() {
            return;
        }

        if RegQueryValueExW(connection, RUSTCONV_WSTR_FCF60029E473.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), net.lpProvider as *mut BYTE, &mut size) != (ERROR_SUCCESS as i32) {
            break 'cleanup;
        }

        size = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExW(connection, RUSTCONV_WSTR_14F41483E406.as_ptr(), core::ptr::null_mut(), &mut type_, &mut prov as *mut DWORD as *mut BYTE, &mut size) != (ERROR_SUCCESS as i32) {
            break 'cleanup;
        }

        if type_ != REG_DWORD || size != core::mem::size_of::<DWORD>() as DWORD {
            break 'cleanup;
        }

        index = _findProviderIndexW(net.lpProvider);
        if index == BAD_PROVIDER_INDEX {
            break 'cleanup;
        }

        if (*providerTable).table.as_ptr().add(index as usize).read().dwNetType != prov {
            break 'cleanup;
        }

        if RegQueryValueExW(connection, RUSTCONV_WSTR_E018F371C13A.as_ptr(), core::ptr::null_mut(), &mut type_, core::ptr::null_mut(), &mut size) != (ERROR_SUCCESS as i32) {
            break 'cleanup;
        }

        if type_ != REG_SZ {
            break 'cleanup;
        }

        net.lpRemoteName = HeapAlloc(GetProcessHeap(), 0, size as SIZE_T) as PWSTR;
        if net.lpRemoteName.is_null() {
            break 'cleanup;
        }

        if RegQueryValueExW(connection, RUSTCONV_WSTR_E018F371C13A.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), net.lpRemoteName as *mut BYTE, &mut size) != (ERROR_SUCCESS as i32) {
            break 'cleanup;
        }

        size = strlenW(local) as DWORD;
        net.lpLocalName = HeapAlloc(GetProcessHeap(), 0, size as SIZE_T * (core::mem::size_of::<WCHAR>()) as SIZE_T + 2 as SIZE_T * (core::mem::size_of::<WCHAR>()) as SIZE_T) as PWSTR;
        if net.lpLocalName.is_null() {
            break 'cleanup;
        }

        strcpyW!(net.lpLocalName, local);
        *net.lpLocalName.add(size as usize) = ':' as WCHAR;
        *net.lpLocalName.add(size as usize + 1) = 0 as WCHAR;

        WNetAddConnection2W(&mut net, core::ptr::null_mut(), core::ptr::null_mut(), 0);
    }

    HeapFree(GetProcessHeap(), 0, net.lpProvider as PVOID);
    HeapFree(GetProcessHeap(), 0, net.lpRemoteName as PVOID);
    HeapFree(GetProcessHeap(), 0, net.lpLocalName as PVOID);
}
#[no_mangle]
pub unsafe extern "C" fn wnetInit(hInstDll: HINSTANCE) {
    static providerOrderKey: [u16; 55] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F,
    0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072,
    0x006F, 0x006C, 0x005C, 0x004E, 0x0065, 0x0074, 0x0077, 0x006F, 0x0072, 0x006B,
    0x0050, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x005C, 0x004F,
    0x0072, 0x0064, 0x0065, 0x0072, 0x0000,
];
    static providerOrder: [u16; 14] = [
    0x0050u16, 0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x004F, 0x0072,
    0x0064, 0x0065, 0x0072, 0x0000,
];
    let mut hKey: HKEY = core::ptr::null_mut();

    DbgPrint(b"[mpr] wnetInit: ENTER\n\0".as_ptr() as *const i8);

    if RegOpenKeyExW(HKEY_LOCAL_MACHINE, providerOrderKey.as_ptr(), 0, KEY_READ, &mut hKey)
        == (ERROR_SUCCESS as i32)
    {
        let mut size: DWORD = 0;

        RegQueryValueExW(hKey, providerOrder.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), &mut size);
        if size != 0 {
            let providers: PWSTR = HeapAlloc(GetProcessHeap(), 0, (size) as SIZE_T) as PWSTR;

            if !providers.is_null() {
                let mut type_: DWORD = 0;

                if RegQueryValueExW(hKey, providerOrder.as_ptr(), core::ptr::null_mut(), &mut type_,
                    providers as LPBYTE, &mut size) == (ERROR_SUCCESS as i32) && type_ == REG_SZ
                {
                    let mut ptr: PWSTR;
                    let mut numToAllocate: DWORD;

                    /* first count commas as a heuristic for how many to
                     * allocate space for */
                    ptr = providers;
                    numToAllocate = 1;
                    while !ptr.is_null() {
                        ptr = wcschr(ptr, ',' as _) as PWSTR;
                        if !ptr.is_null() {
                            numToAllocate += 1;
                            ptr = ptr.add(1);
                        }
                    }
                    providerTable = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY,
                        (core::mem::size_of::<WNetProviderTable>()
                            + (numToAllocate as usize - 1) * core::mem::size_of::<WNetProvider>()) as SIZE_T)
                        as PWNetProviderTable;
                    if !providerTable.is_null() {
                        let mut ptrPrev: PWSTR;
                        let mut entireNetworkLen: i32;
                        let mut stringresource: LPCWSTR = core::ptr::null();

                        entireNetworkLen = LoadStringW(hInstDll,
                            IDS_ENTIRENETWORK, &mut stringresource as *mut LPCWSTR as LPWSTR, 0);
                        (*providerTable).entireNetwork = HeapAlloc(
                            GetProcessHeap(), 0, (((entireNetworkLen + 1) as usize) *
                            core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
                        if !(*providerTable).entireNetwork.is_null() {
                            memcpy((*providerTable).entireNetwork as *mut _, stringresource as *const _, entireNetworkLen as usize * core::mem::size_of::<WCHAR>());
                            *(*providerTable).entireNetwork.offset(entireNetworkLen as isize) = 0;
                        }
                        (*providerTable).numAllocated = numToAllocate;
                        ptr = providers;
                        while !ptr.is_null() {
                            ptrPrev = ptr;
                            ptr = wcschr(ptr, ',' as _) as PWSTR;
                            if !ptr.is_null() {
                                *ptr = 0;
                                ptr = ptr.add(1);
                            }
                            DbgPrint(b"[mpr] wnetInit: loading provider '%S'\n\0".as_ptr() as *const i8, ptrPrev);
                            _tryLoadProvider(ptrPrev as PCWSTR);
                            DbgPrint(b"[mpr] wnetInit: provider done\n\0".as_ptr() as *const i8);
                        }
                    }
                }
                HeapFree(GetProcessHeap(), 0, providers as PVOID);
            }
        }
        RegCloseKey(hKey);
    }

    DbgPrint(b"[mpr] wnetInit: providers done, checking saved connections (providerTable=%p)\n\0".as_ptr() as *const i8, providerTable);
    if !providerTable.is_null() {
        let mut user_profile: HKEY = core::ptr::null_mut();

        DbgPrint(b"[mpr] wnetInit: calling RegOpenCurrentUser\n\0".as_ptr() as *const i8);
        if RegOpenCurrentUser(KEY_ALL_ACCESS, &mut user_profile) == (ERROR_SUCCESS as i32) {
            let mut network: HKEY = core::ptr::null_mut();
            let mut subkey: [u16; 8] = [0x004Eu16, 0x0065, 0x0074, 0x0077, 0x006F, 0x0072, 0x006B, 0x0000];

            DbgPrint(b"[mpr] wnetInit: RegOpenCurrentUser ok, opening Network key\n\0".as_ptr() as *const i8);
            if RegOpenKeyExW(user_profile, subkey.as_mut_ptr(), 0, KEY_READ, &mut network) == (ERROR_SUCCESS as i32) {
                let mut size: DWORD = 0;
                let mut max: DWORD = 0;

                DbgPrint(b"[mpr] wnetInit: Network key opened, querying info\n\0".as_ptr() as *const i8);

                if RegQueryInfoKey(network, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), &mut max, &mut size, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == (ERROR_SUCCESS as i32) {
                    let mut local: *mut WCHAR;

                    local = HeapAlloc(GetProcessHeap(), 0, ((size as usize + 1) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
                    if !local.is_null() {
                        let mut index: DWORD;

                        index = 0;
                        while index < max {
                            let mut len: DWORD = size + 1;
                            let mut connection: HKEY = core::ptr::null_mut();

                            if RegEnumKeyExW(network, index, local, &mut len, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) != (ERROR_SUCCESS as i32) {
                                index += 1;
                                continue;
                            }

                            if RegOpenKeyExW(network, local, 0, KEY_READ, &mut connection) != (ERROR_SUCCESS as i32) {
                                index += 1;
                                continue;
                            }

                            _restoreSavedConnection(connection, local);
                            RegCloseKey(connection);
                            index += 1;
                        }

                        HeapFree(GetProcessHeap(), 0, local as PVOID);
                    }
                }

                RegCloseKey(network);
            }

            RegCloseKey(user_profile);
        } else {
            DbgPrint(b"[mpr] wnetInit: RegOpenCurrentUser failed\n\0".as_ptr() as *const i8);
        }
    }
    DbgPrint(b"[mpr] wnetInit: EXIT\n\0".as_ptr() as *const i8);
}
#[no_mangle]
pub unsafe extern "C" fn wnetFree() {
    if !providerTable.is_null() {
        let mut i: DWORD = 0;
        while i < (*providerTable).numProviders {
            HeapFree(GetProcessHeap(), 0 as DWORD, (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name as PVOID);
            FreeModule!((*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).hLib);
            i = i.wrapping_add(1);
        }
        HeapFree(GetProcessHeap(), 0 as DWORD, (*providerTable).entireNetwork as PVOID);
        HeapFree(GetProcessHeap(), 0 as DWORD, providerTable as PVOID);
        providerTable = core::ptr::null_mut();
    }
}

unsafe extern "C" fn _findProviderIndexW(lpProvider: LPCWSTR) -> DWORD {
    let mut ret: DWORD = BAD_PROVIDER_INDEX;
    if !providerTable.is_null() && (*providerTable).numProviders != 0 {
        let mut i: DWORD;
        i = 0;
        while i < (*providerTable).numProviders && ret == BAD_PROVIDER_INDEX {
            if lstrcmpW(
                lpProvider,
                (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name
                    as LPCWSTR,
            ) == 0
            {
                ret = i;
            }
            i = i.wrapping_add(1);
        }
    }
    return ret;
}

unsafe extern "C" fn _copyNetResourceForEnumW(mut lpNet: LPNETRESOURCEW) -> LPNETRESOURCEW {
    let mut ret: LPNETRESOURCEW;

    if !lpNet.is_null() {
        ret = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<NETRESOURCEW>() as SIZE_T) as LPNETRESOURCEW;
        if !ret.is_null() {
            let mut len: size_t;

            *ret = *lpNet;
            (*ret).lpLocalName = core::ptr::null_mut();
            (*ret).lpComment = (*ret).lpLocalName;
            (*ret).lpProvider = (*ret).lpLocalName;
            if !(*lpNet).lpRemoteName.is_null() {
                len = (lstrlenW((*lpNet).lpRemoteName as LPCWSTR) + 1) as size_t;
                (*ret).lpRemoteName = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
                if !(*ret).lpRemoteName.is_null() {
                    lstrcpyW((*ret).lpRemoteName, (*lpNet).lpRemoteName as LPCWSTR);
                }
            }
        }
    } else {
        ret = core::ptr::null_mut();
    }
    return ret;
}

unsafe extern "C" fn _freeEnumNetResource(mut lpNet: LPNETRESOURCEW) {
    if !lpNet.is_null() {
        HeapFree(GetProcessHeap(), 0, (*lpNet).lpRemoteName as PVOID);
        HeapFree(GetProcessHeap(), 0, lpNet as PVOID);
    }
}

unsafe extern "C" fn _createGlobalEnumeratorW(
    dwScope: DWORD,
    dwType: DWORD,
    dwUsage: DWORD,
    lpNet: LPNETRESOURCEW,
) -> PWNetEnumerator {
    let mut ret: PWNetEnumerator = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        core::mem::size_of::<WNetEnumerator>() as SIZE_T,
    ) as PWNetEnumerator;

    if !ret.is_null() {
        (*ret).enumType = (WNET_ENUMERATOR_TYPE_GLOBAL as u32);
        (*ret).dwScope = dwScope;
        (*ret).dwType = dwType;
        (*ret).dwUsage = dwUsage;
        (*ret).specific.net = _copyNetResourceForEnumW(lpNet) as *mut NETRESOURCEW;
    }
    return ret;
}

unsafe extern "C" fn _createProviderEnumerator(
    dwScope: DWORD,
    dwType: DWORD,
    dwUsage: DWORD,
    index: DWORD,
    handle: HANDLE,
) -> PWNetEnumerator {
    let mut ret: PWNetEnumerator;

    if providerTable.is_null() || index >= (*providerTable).numProviders {
        ret = core::ptr::null_mut();
    } else {
        ret = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, core::mem::size_of::<WNetEnumerator>() as SIZE_T) as PWNetEnumerator;
        if !ret.is_null() {
            (*ret).enumType = (WNET_ENUMERATOR_TYPE_PROVIDER as u32);
            (*ret).providerIndex = index;
            (*ret).dwScope = dwScope;
            (*ret).dwType = dwType;
            (*ret).dwUsage = dwUsage;
            (*ret).handle = handle;
        }
    }
    return ret;
}

unsafe extern "C" fn _createContextEnumerator(dwScope: DWORD, dwType: DWORD, dwUsage: DWORD) -> PWNetEnumerator {
    let mut ret: PWNetEnumerator = HeapAlloc(GetProcessHeap(),
     HEAP_ZERO_MEMORY, ::core::mem::size_of::<WNetEnumerator>() as SIZE_T) as PWNetEnumerator;

    if !ret.is_null() {
        (*ret).enumType = (WNET_ENUMERATOR_TYPE_CONTEXT as u32);
        (*ret).dwScope = dwScope;
        (*ret).dwType = dwType;
        (*ret).dwUsage = dwUsage;
    }
    return ret;
}

unsafe extern "C" fn _createConnectedEnumerator(dwScope: DWORD, dwType: DWORD, dwUsage: DWORD) -> PWNetEnumerator {
    let mut ret: PWNetEnumerator = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, ::core::mem::size_of::<WNetEnumerator>() as SIZE_T) as PWNetEnumerator;
    if !ret.is_null() {
        (*ret).enumType = WNET_ENUMERATOR_TYPE_CONNECTED as DWORD;
        (*ret).dwScope = dwScope;
        (*ret).dwType = dwType;
        (*ret).dwUsage = dwUsage;
        (*ret).specific.handles = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (::core::mem::size_of::<HANDLE>() as SIZE_T).wrapping_mul((*providerTable).numProviders as SIZE_T)) as *mut HANDLE;
        if (*ret).specific.handles.is_null() {
            HeapFree(GetProcessHeap(), 0, ret as PVOID);
            ret = ::core::ptr::null_mut::<_WNetEnumerator>();
        }
    }
    return ret;
}

unsafe extern "C" fn _createRememberedEnumerator(
    dwScope: DWORD,
    dwType: DWORD,
    remembered: HKEY,
) -> PWNetEnumerator {
    let mut ret: PWNetEnumerator = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<WNetEnumerator>() as SIZE_T,
    ) as PWNetEnumerator;
    if !ret.is_null() {
        (*ret).enumType = WNET_ENUMERATOR_TYPE_REMEMBERED as DWORD;
        (*ret).dwScope = dwScope;
        (*ret).dwType = dwType;
        (*ret).specific.remembered.registry = remembered;
    }
    return ret;
}

unsafe extern "C" fn _thunkNetResourceArrayWToA(
    lpNetArrayIn: *const NETRESOURCEW,
    lpcCount: *const DWORD,
    lpBuffer: LPVOID,
    lpBufferSize: *const DWORD,
) -> DWORD {
    let mut i: DWORD;
    let mut numToThunk: DWORD;
    let mut totalBytes: DWORD;
    let mut ret: DWORD;
    let mut strNext: LPSTR;

    if lpNetArrayIn.is_null() {
        return WN_BAD_POINTER;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if *lpcCount == (-(1 as i32)) as DWORD {
        return WN_BAD_VALUE;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }

    i = 0;
    numToThunk = 0;
    totalBytes = 0;
    while i < *lpcCount {
        let lpNet: *const NETRESOURCEW = lpNetArrayIn.add(i as usize);

        totalBytes = totalBytes.wrapping_add(core::mem::size_of::<NETRESOURCEA>() as DWORD);
        if !(*lpNet).lpLocalName.is_null() {
            totalBytes = totalBytes.wrapping_add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNet).lpLocalName,
                -(1 as i32),
                core::ptr::null_mut(),
                0 as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD);
        }
        if !(*lpNet).lpRemoteName.is_null() {
            totalBytes = totalBytes.wrapping_add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNet).lpRemoteName,
                -(1 as i32),
                core::ptr::null_mut(),
                0 as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD);
        }
        if !(*lpNet).lpComment.is_null() {
            totalBytes = totalBytes.wrapping_add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNet).lpComment,
                -(1 as i32),
                core::ptr::null_mut(),
                0 as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD);
        }
        if !(*lpNet).lpProvider.is_null() {
            totalBytes = totalBytes.wrapping_add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNet).lpProvider,
                -(1 as i32),
                core::ptr::null_mut(),
                0 as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD);
        }
        if totalBytes < *lpBufferSize {
            numToThunk = i.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    strNext = (lpBuffer as LPBYTE).add(
        (numToThunk as usize).wrapping_mul(core::mem::size_of::<NETRESOURCEA>()),
    ) as LPSTR;

    i = 0;
    while i < numToThunk {
        let lpNetOut: LPNETRESOURCEA = (lpBuffer as LPNETRESOURCEA).add(i as usize);
        let lpNetIn: *const NETRESOURCEW = lpNetArrayIn.add(i as usize);

        memcpy(
            lpNetOut as *mut core::ffi::c_void,
            lpNetIn as *const core::ffi::c_void,
            core::mem::size_of::<NETRESOURCEA>(),
        );
        if !(*lpNetIn).lpLocalName.is_null() {
            (*lpNetOut).lpLocalName = strNext;
            strNext = strNext.add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNetIn).lpLocalName,
                -(1 as i32),
                (*lpNetOut).lpLocalName,
                *lpBufferSize as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as usize);
        }
        if !(*lpNetIn).lpRemoteName.is_null() {
            (*lpNetOut).lpRemoteName = strNext;
            strNext = strNext.add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNetIn).lpRemoteName,
                -(1 as i32),
                (*lpNetOut).lpRemoteName,
                *lpBufferSize as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as usize);
        }
        if !(*lpNetIn).lpComment.is_null() {
            (*lpNetOut).lpComment = strNext;
            strNext = strNext.add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNetIn).lpComment,
                -(1 as i32),
                (*lpNetOut).lpComment,
                *lpBufferSize as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as usize);
        }
        if !(*lpNetIn).lpProvider.is_null() {
            (*lpNetOut).lpProvider = strNext;
            strNext = strNext.add(WideCharToMultiByte(
                CP_ACP,
                0,
                (*lpNetIn).lpProvider,
                -(1 as i32),
                (*lpNetOut).lpProvider,
                *lpBufferSize as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as usize);
        }
        i = i.wrapping_add(1);
    }

    ret = if numToThunk < *lpcCount {
        WN_MORE_DATA
    } else {
        WN_SUCCESS
    };

    return ret;
}

unsafe extern "C" fn _thunkNetResourceArrayAToW(
    lpNetArrayIn: *const NETRESOURCEA,
    lpcCount: *const DWORD,
    lpBuffer: LPVOID,
    lpBufferSize: *const DWORD,
) -> DWORD {
    let mut i: DWORD;
    let mut numToThunk: DWORD;
    let mut totalBytes: DWORD;
    let mut ret: DWORD;
    let mut strNext: LPWSTR;

    if lpNetArrayIn.is_null() {
        return WN_BAD_POINTER;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if *lpcCount == -(1 as i32) as DWORD {
        return WN_BAD_VALUE;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }

    i = 0;
    numToThunk = 0;
    totalBytes = 0;
    while i < *lpcCount {
        let lpNet: *const NETRESOURCEA = lpNetArrayIn.offset(i as isize);

        totalBytes = totalBytes.wrapping_add(core::mem::size_of::<NETRESOURCEW>() as DWORD);
        if !(*lpNet).lpLocalName.is_null() {
            totalBytes = totalBytes.wrapping_add(
                (MultiByteToWideChar(
                    CP_ACP,
                    0,
                    (*lpNet).lpLocalName as LPCSTR,
                    -(1 as i32),
                    core::ptr::null_mut(),
                    0,
                ) as DWORD)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
            );
        }
        if !(*lpNet).lpRemoteName.is_null() {
            totalBytes = totalBytes.wrapping_add(
                (MultiByteToWideChar(
                    CP_ACP,
                    0,
                    (*lpNet).lpRemoteName as LPCSTR,
                    -(1 as i32),
                    core::ptr::null_mut(),
                    0,
                ) as DWORD)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
            );
        }
        if !(*lpNet).lpComment.is_null() {
            totalBytes = totalBytes.wrapping_add(
                (MultiByteToWideChar(
                    CP_ACP,
                    0,
                    (*lpNet).lpComment as LPCSTR,
                    -(1 as i32),
                    core::ptr::null_mut(),
                    0,
                ) as DWORD)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
            );
        }
        if !(*lpNet).lpProvider.is_null() {
            totalBytes = totalBytes.wrapping_add(
                (MultiByteToWideChar(
                    CP_ACP,
                    0,
                    (*lpNet).lpProvider as LPCSTR,
                    -(1 as i32),
                    core::ptr::null_mut(),
                    0,
                ) as DWORD)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD),
            );
        }
        if totalBytes < *lpBufferSize {
            numToThunk = i.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    strNext = (lpBuffer as LPBYTE)
        .offset((numToThunk as usize).wrapping_mul(core::mem::size_of::<NETRESOURCEW>()) as isize)
        as LPWSTR;
    i = 0;
    while i < numToThunk {
        let lpNetOut: LPNETRESOURCEW = (lpBuffer as LPNETRESOURCEW).offset(i as isize);
        let lpNetIn: *const NETRESOURCEA = lpNetArrayIn.offset(i as isize);

        memcpy(
            lpNetOut as *mut core::ffi::c_void,
            lpNetIn as *const core::ffi::c_void,
            core::mem::size_of::<NETRESOURCEW>() as usize,
        );
        if !(*lpNetIn).lpLocalName.is_null() {
            (*lpNetOut).lpLocalName = strNext;
            strNext = strNext.offset(MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpNetIn).lpLocalName as LPCSTR,
                -(1 as i32),
                (*lpNetOut).lpLocalName,
                *lpBufferSize as i32,
            ) as isize);
        }
        if !(*lpNetIn).lpRemoteName.is_null() {
            (*lpNetOut).lpRemoteName = strNext;
            strNext = strNext.offset(MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpNetIn).lpRemoteName as LPCSTR,
                -(1 as i32),
                (*lpNetOut).lpRemoteName,
                *lpBufferSize as i32,
            ) as isize);
        }
        if !(*lpNetIn).lpComment.is_null() {
            (*lpNetOut).lpComment = strNext;
            strNext = strNext.offset(MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpNetIn).lpComment as LPCSTR,
                -(1 as i32),
                (*lpNetOut).lpComment,
                *lpBufferSize as i32,
            ) as isize);
        }
        if !(*lpNetIn).lpProvider.is_null() {
            (*lpNetOut).lpProvider = strNext;
            strNext = strNext.offset(MultiByteToWideChar(
                CP_ACP,
                0,
                (*lpNetIn).lpProvider as LPCSTR,
                -(1 as i32),
                (*lpNetOut).lpProvider,
                *lpBufferSize as i32,
            ) as isize);
        }
        i = i.wrapping_add(1);
    }
    ret = if numToThunk < *lpcCount {
        WN_MORE_DATA
    } else {
        WN_SUCCESS
    };

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetOpenEnumA(
    dwScope: DWORD,
    dwType: DWORD,
    dwUsage: DWORD,
    lpNet: LPNETRESOURCEA,
    lphEnum: LPHANDLE,
) -> DWORD {
    TRACE!("(%08X, %08X, %08X, %p, %p)\n", dwScope, dwType, dwUsage, lpNet, lphEnum);
    let mut ret: DWORD;

    if lphEnum.is_null() {
        ret = WN_BAD_POINTER;
    } else if providerTable.is_null() || (*providerTable).numProviders == 0 {
        *lphEnum = core::ptr::null_mut();
        ret = WN_NO_NETWORK;
    } else {
        if !lpNet.is_null() {
            let mut lpNetWide: LPNETRESOURCEW = core::ptr::null_mut();
            let mut buf: [BYTE; 1024] = [0; 1024];
            let mut size: DWORD = core::mem::size_of::<[BYTE; 1024]>() as DWORD;
            let mut count: DWORD = 1;
            let mut allocated: BOOL = (FALSE) as BOOL;

            ret = _thunkNetResourceArrayAToW(lpNet, &raw mut count, buf.as_mut_ptr() as LPVOID, &raw mut size);
            if ret == WN_MORE_DATA {
                lpNetWide = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    size as SIZE_T,
                ) as LPNETRESOURCEW;
                if !lpNetWide.is_null() {
                    ret = _thunkNetResourceArrayAToW(lpNet, &raw mut count, lpNetWide as LPVOID, &raw mut size);
                    allocated = (TRUE) as BOOL;
                } else {
                    ret = WN_OUT_OF_MEMORY;
                }
            } else if ret == WN_SUCCESS {
                lpNetWide = buf.as_mut_ptr() as LPNETRESOURCEW;
            }
            if ret == WN_SUCCESS {
                ret = WNetOpenEnumW(dwScope, dwType, dwUsage, lpNetWide, lphEnum);
            }
            if allocated != 0 {
                HeapFree(GetProcessHeap(), 0, lpNetWide as PVOID);
            }
        } else {
            ret = WNetOpenEnumW(dwScope, dwType, dwUsage, core::ptr::null_mut(), lphEnum);
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetOpenEnumW(
    dwScope: DWORD,
    dwType: DWORD,
    dwUsage: DWORD,
    lpNet: LPNETRESOURCEW,
    lphEnum: LPHANDLE,
) -> DWORD {
    TRACE!("(%08X, %08X, %08X, %p, %p)\n", dwScope, dwType, dwUsage, lpNet, lphEnum);
    let mut ret: DWORD;

    if lphEnum.is_null() {
        ret = WN_BAD_POINTER;
    } else if providerTable.is_null() || (*providerTable).numProviders == 0 {
        *lphEnum = NULL as HANDLE;
        ret = WN_NO_NETWORK;
    } else {
        match dwScope {
            RESOURCE_GLOBALNET => {
                if !lpNet.is_null() {
                    if !(*lpNet).lpProvider.is_null() {
                        let index: DWORD = _findProviderIndexW((*lpNet).lpProvider);

                        if index != BAD_PROVIDER_INDEX {
                            if (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                                .openEnum
                                .is_some()
                                && (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                                    .dwEnumScopes
                                    & WNNC_ENUM_GLOBAL
                                    != 0
                            {
                                let mut handle: HANDLE = core::ptr::null_mut();
                                let RemoteName: PWSTR = (*lpNet).lpRemoteName;

                                if ((*lpNet).dwUsage & RESOURCEUSAGE_CONTAINER) != 0
                                    && !RemoteName.is_null()
                                    && !(lstrcmpW(RemoteName, (*lpNet).lpProvider) != 0)
                                {
                                    (*lpNet).lpRemoteName = core::ptr::null_mut();
                                }

                                ret = (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                                    .openEnum
                                    .unwrap_unchecked()(
                                    dwScope,
                                    dwType,
                                    dwUsage,
                                    (lpNet).cast(),
                                    &raw mut handle,
                                );
                                if ret == WN_SUCCESS {
                                    *lphEnum = (_createProviderEnumerator(dwScope, dwType, dwUsage, index, handle)).cast();
                                    ret = if !(*lphEnum).is_null() {
                                        WN_SUCCESS
                                    } else {
                                        WN_OUT_OF_MEMORY
                                    };
                                }

                                (*lpNet).lpRemoteName = RemoteName;
                            } else {
                                ret = WN_NOT_SUPPORTED;
                            }
                        } else {
                            ret = WN_BAD_PROVIDER;
                        }
                    } else if !(*lpNet).lpRemoteName.is_null() {
                        *lphEnum = (_createGlobalEnumeratorW(dwScope, dwType, dwUsage, lpNet)).cast();
                        ret = if !(*lphEnum).is_null() {
                            WN_SUCCESS
                        } else {
                            WN_OUT_OF_MEMORY
                        };
                    } else {
                        if !(*lpNet).lpComment.is_null()
                            && !(lstrcmpW((*lpNet).lpComment, (*providerTable).entireNetwork) != 0)
                        {
                            *lphEnum = (_createGlobalEnumeratorW(dwScope, dwType, dwUsage, lpNet)).cast();
                        } else {
                            *lphEnum = (_createGlobalEnumeratorW(dwScope, dwType, dwUsage, core::ptr::null_mut())).cast();
                        }
                        ret = if !(*lphEnum).is_null() {
                            WN_SUCCESS
                        } else {
                            WN_OUT_OF_MEMORY
                        };
                    }
                } else {
                    *lphEnum = (_createGlobalEnumeratorW(dwScope, dwType, dwUsage, lpNet)).cast();
                    ret = if !(*lphEnum).is_null() {
                        WN_SUCCESS
                    } else {
                        WN_OUT_OF_MEMORY
                    };
                }
            }
            RESOURCE_CONTEXT => {
                *lphEnum = (_createContextEnumerator(dwScope, dwType, dwUsage)).cast();
                ret = if !(*lphEnum).is_null() {
                    WN_SUCCESS
                } else {
                    WN_OUT_OF_MEMORY
                };
            }
            RESOURCE_CONNECTED => {
                *lphEnum = (_createConnectedEnumerator(dwScope, dwType, dwUsage)).cast();
                ret = if !(*lphEnum).is_null() {
                    WN_SUCCESS
                } else {
                    WN_OUT_OF_MEMORY
                };
            }
            RESOURCE_REMEMBERED => {
                let mut remembered: HKEY = core::ptr::null_mut();
                let mut user_profile: HKEY = core::ptr::null_mut();

                ret = WN_OUT_OF_MEMORY;
                if RegOpenCurrentUser(KEY_READ, &raw mut user_profile) == (ERROR_SUCCESS as i32) {
                    let mut subkey: [WCHAR; 8] = [0x004Eu16, 0x0065, 0x0074, 0x0077, 0x006F, 0x0072, 0x006B, 0x0000];

                    if RegOpenKeyExW(
                        user_profile,
                        subkey.as_mut_ptr(),
                        0,
                        KEY_READ,
                        &raw mut remembered,
                    ) == (ERROR_SUCCESS as i32)
                    {
                        *lphEnum = (_createRememberedEnumerator(dwScope, dwType, remembered)).cast();
                        ret = if !(*lphEnum).is_null() {
                            WN_SUCCESS
                        } else {
                            WN_OUT_OF_MEMORY
                        };
                    }

                    RegCloseKey(user_profile);
                }
            }
            _ => {
                WARN!("unknown scope 0x%08x\n", dwScope);
                ret = WN_BAD_VALUE;
            }
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetEnumResourceA(
    hEnum: HANDLE,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    TRACE!("(%p, %p, %p, %p)\n", hEnum, lpcCount, lpBuffer, lpBufferSize);
    let mut ret: DWORD;

    if hEnum.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpcCount.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBuffer.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER;
    } else if *lpBufferSize < core::mem::size_of::<NETRESOURCEA>() as DWORD {
        *lpBufferSize = core::mem::size_of::<NETRESOURCEA>() as DWORD;
        ret = WN_MORE_DATA;
    } else {
        let mut localCount: DWORD = *lpcCount;
        let mut localSize: DWORD = *lpBufferSize;
        let localBuffer: LPVOID = HeapAlloc(
            GetProcessHeap(),
            0,
            (localSize) as SIZE_T,
        ) as LPVOID;

        if !localBuffer.is_null() {
            ret = WNetEnumResourceW(hEnum, &mut localCount, localBuffer, &mut localSize);
            if ret == WN_SUCCESS
                || (ret == WN_MORE_DATA && localCount != (-(1 as i32)) as DWORD)
            {
                ret = _thunkNetResourceArrayWToA(
                    localBuffer as *const NETRESOURCEW,
                    &localCount,
                    lpBuffer,
                    lpBufferSize,
                );
                *lpcCount = localCount;
            }
            HeapFree(GetProcessHeap(), 0, localBuffer as LPVOID);
        } else {
            ret = WN_OUT_OF_MEMORY;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    ret
}

unsafe extern "C" fn _countProviderBytesW(provider: PWNetProvider) -> DWORD {
    let mut ret: DWORD;

    if !provider.is_null() {
        ret = core::mem::size_of::<NETRESOURCEW>() as DWORD;
        ret += 2
            * (lstrlenW((*provider).name as LPCWSTR) as DWORD + 1)
            * core::mem::size_of::<WCHAR>() as DWORD;
    } else {
        ret = 0;
    }
    ret
}

unsafe extern "C" fn _enumerateProvidersW(
    enumerator: PWNetEnumerator,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: *const DWORD,
) -> DWORD {
    let mut ret: DWORD;

    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_GLOBAL as DWORD) {
        return WN_BAD_VALUE;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }
    if *lpBufferSize < core::mem::size_of::<NETRESOURCEA>() as DWORD {
        return WN_MORE_DATA;
    }

    if providerTable.is_null() || (*enumerator).providerIndex >= (*providerTable).numProviders {
        ret = WN_NO_MORE_ENTRIES;
    } else {
        let mut bytes: DWORD = 0;
        let mut count: DWORD = 0;
        let mut countLimit: DWORD;
        let mut i: DWORD;
        let mut resource: LPNETRESOURCEW;
        let mut strNext: LPWSTR;

        countLimit = if *lpcCount == (-(1 as i32)) as DWORD {
            (*providerTable).numProviders.wrapping_sub((*enumerator).providerIndex)
        } else {
            *lpcCount
        };
        while count < countLimit && bytes < *lpBufferSize {
            let bytesNext: DWORD = _countProviderBytesW(
                (&raw mut (*providerTable).table as *mut WNetProvider)
                    .offset(count.wrapping_add((*enumerator).providerIndex) as isize),
            );

            if bytes.wrapping_add(bytesNext) < *lpBufferSize {
                bytes = bytes.wrapping_add(bytesNext);
                count = count.wrapping_add(1);
            }
        }
        strNext = (lpBuffer as LPBYTE).offset(
            (count as usize).wrapping_mul(core::mem::size_of::<NETRESOURCEW>()) as isize,
        ) as LPWSTR;
        i = 0;
        resource = lpBuffer as LPNETRESOURCEW;
        while i < count {
            (*resource).dwScope = RESOURCE_GLOBALNET;
            (*resource).dwType = RESOURCETYPE_ANY;
            (*resource).dwDisplayType = RESOURCEDISPLAYTYPE_NETWORK;
            (*resource).dwUsage = RESOURCEUSAGE_CONTAINER | RESOURCEUSAGE_RESERVED;
            (*resource).lpLocalName = core::ptr::null_mut();
            (*resource).lpRemoteName = strNext;
            lstrcpyW(
                (*resource).lpRemoteName,
                (*(&raw mut (*providerTable).table as *mut WNetProvider)
                    .offset(i.wrapping_add((*enumerator).providerIndex) as isize))
                .name,
            );
            strNext = strNext.offset(
                (lstrlenW((*resource).lpRemoteName) + 1) as isize,
            );
            (*resource).lpComment = core::ptr::null_mut();
            (*resource).lpProvider = strNext;
            lstrcpyW(
                (*resource).lpProvider,
                (*(&raw mut (*providerTable).table as *mut WNetProvider)
                    .offset(i.wrapping_add((*enumerator).providerIndex) as isize))
                .name,
            );
            strNext = strNext.offset(
                (lstrlenW((*resource).lpProvider) + 1) as isize,
            );
            i = i.wrapping_add(1);
            resource = resource.offset(1);
        }
        (*enumerator).providerIndex = (*enumerator).providerIndex.wrapping_add(count);
        *lpcCount = count;
        ret = if count > 0 {
            WN_SUCCESS
        } else {
            WN_MORE_DATA
        };
    }

    return ret;
}

unsafe extern "C" fn _globalEnumeratorAdvance(mut enumerator: PWNetEnumerator) -> DWORD {
    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_GLOBAL as DWORD) {
        return WN_BAD_VALUE;
    }
    if providerTable.is_null() || (*enumerator).providerIndex >= (*providerTable).numProviders {
        return WN_NO_MORE_ENTRIES;
    }

    if (*enumerator).providerDone != 0 {
        let mut dwEnum: DWORD = 0;
        (*enumerator).providerDone = (FALSE as i32);
        if !(*enumerator).handle.is_null() {
            (*(&raw mut (*providerTable).table as *mut WNetProvider)
                .offset((*enumerator).providerIndex as isize))
            .closeEnum
            .unwrap_unchecked()((*enumerator).handle);
            (*enumerator).handle = NULL as HANDLE;
            (*enumerator).providerIndex = (*enumerator).providerIndex.wrapping_add(1);
        }
        if (*enumerator).dwScope == RESOURCE_CONNECTED {
            dwEnum = WNNC_ENUM_LOCAL;
        } else if (*enumerator).dwScope == RESOURCE_GLOBALNET {
            dwEnum = WNNC_ENUM_GLOBAL;
        } else if (*enumerator).dwScope == RESOURCE_CONTEXT {
            dwEnum = WNNC_ENUM_CONTEXT;
        }
        while (*enumerator).providerIndex < (*providerTable).numProviders
            && (*(&raw mut (*providerTable).table as *mut WNetProvider)
                .offset((*enumerator).providerIndex as isize))
            .dwEnumScopes
                & dwEnum
                == 0
        {
            (*enumerator).providerIndex = (*enumerator).providerIndex.wrapping_add(1);
        }
    }
    return if (*enumerator).providerIndex < (*providerTable).numProviders {
        WN_SUCCESS
    } else {
        WN_NO_MORE_ENTRIES
    };
}

unsafe extern "C" fn _enumerateGlobalPassthroughW(
    enumerator: PWNetEnumerator,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    let mut ret: DWORD;

    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_GLOBAL as DWORD) {
        return WN_BAD_VALUE;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }
    if *lpBufferSize < core::mem::size_of::<NETRESOURCEW>() as DWORD {
        return WN_MORE_DATA;
    }

    ret = _globalEnumeratorAdvance(enumerator);
    if ret == WN_SUCCESS {
        ret = ((*(&raw mut (*providerTable).table as *mut WNetProvider)
            .offset((*enumerator).providerIndex as isize))
        .openEnum
        .unwrap_unchecked())(
            (*enumerator).dwScope,
            (*enumerator).dwType,
            (*enumerator).dwUsage,
            ((*enumerator).specific.net).cast(),
            &raw mut (*enumerator).handle,
        );
        if ret == WN_SUCCESS {
            ret = ((*(&raw mut (*providerTable).table as *mut WNetProvider)
                .offset((*enumerator).providerIndex as isize))
            .enumResource
            .unwrap_unchecked())(
                (*enumerator).handle,
                lpcCount,
                lpBuffer,
                lpBufferSize,
            );
            if ret != WN_MORE_DATA {
                (*enumerator).providerDone = (TRUE as i32);
            }
        }
    }

    return ret;
}

unsafe extern "C" fn _enumerateGlobalW(
    enumerator: PWNetEnumerator,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    let mut ret: DWORD;

    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_GLOBAL as DWORD) {
        return WN_BAD_VALUE;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }
    if *lpBufferSize < core::mem::size_of::<NETRESOURCEW>() as DWORD {
        return WN_MORE_DATA;
    }
    if providerTable.is_null() {
        return WN_NO_NETWORK;
    }

    match (*enumerator).dwScope {
        RESOURCE_GLOBALNET => {
            if !(*enumerator).specific.net.is_null() {
                ret = _enumerateGlobalPassthroughW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            } else {
                ret = _enumerateProvidersW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
        }
        RESOURCE_CONTEXT => {
            ret = _enumerateGlobalPassthroughW(enumerator, lpcCount, lpBuffer, lpBufferSize);
        }
        _ => {
            WARN!("unexpected scope 0x%08x\n", (*enumerator).dwScope);
            ret = WN_NO_MORE_ENTRIES;
        }
    }

    ret
}

unsafe extern "C" fn _enumerateProviderW(
    enumerator: PWNetEnumerator,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_PROVIDER as DWORD) {
        return WN_BAD_VALUE;
    }
    if (*enumerator).handle.is_null() {
        return WN_BAD_VALUE;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }
    if providerTable.is_null() {
        return WN_NO_NETWORK;
    }
    if (*enumerator).providerIndex >= (*providerTable).numProviders {
        return WN_NO_MORE_ENTRIES;
    }
    if (*(&raw mut (*providerTable).table as *mut WNetProvider)
        .offset((*enumerator).providerIndex as isize))
    .enumResource
    .is_none()
    {
        return WN_BAD_VALUE;
    }
    return (*(&raw mut (*providerTable).table as *mut WNetProvider)
        .offset((*enumerator).providerIndex as isize))
    .enumResource
    .unwrap_unchecked()(
        (*enumerator).handle, lpcCount, lpBuffer, lpBufferSize
    );
}

unsafe extern "C" fn _enumerateContextW(
    enumerator: PWNetEnumerator,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    let mut ret: DWORD;
    let mut cchEntireNetworkLen: size_t;
    let mut bytesNeeded: size_t;

    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_CONTEXT as DWORD) {
        return WN_BAD_VALUE;
    }
    if lpcCount.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBuffer.is_null() {
        return WN_BAD_POINTER;
    }
    if lpBufferSize.is_null() {
        return WN_BAD_POINTER;
    }
    if providerTable.is_null() {
        return WN_NO_NETWORK;
    }

    cchEntireNetworkLen =
        (lstrlenW((*providerTable).entireNetwork as LPCWSTR) + (1 as size_t) as i32) as size_t;
    bytesNeeded = (::core::mem::size_of::<NETRESOURCEW>() as usize).wrapping_add(
        (cchEntireNetworkLen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
    ) as size_t;
    if (*lpBufferSize as size_t) < bytesNeeded {
        *lpBufferSize = bytesNeeded as DWORD;
        ret = WN_MORE_DATA;
    } else {
        let lpNet: LPNETRESOURCEW = lpBuffer as LPNETRESOURCEW;

        (*lpNet).dwScope = RESOURCE_GLOBALNET;
        (*lpNet).dwType = (*enumerator).dwType;
        (*lpNet).dwDisplayType = RESOURCEDISPLAYTYPE_ROOT;
        (*lpNet).dwUsage = RESOURCEUSAGE_CONTAINER;
        (*lpNet).lpLocalName = ::core::ptr::null_mut::<WCHAR>();
        (*lpNet).lpRemoteName = ::core::ptr::null_mut::<WCHAR>();
        (*lpNet).lpProvider = ::core::ptr::null_mut::<WCHAR>();
        // odd, but correct: put comment at end of buffer, so it won't get
        // overwritten by subsequent calls to a provider's enumResource
        (*lpNet).lpComment = (lpBuffer as LPBYTE).offset(*lpBufferSize as isize).offset(
            -((cchEntireNetworkLen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as isize),
        ) as LPWSTR;
        lstrcpyW((*lpNet).lpComment, (*providerTable).entireNetwork as LPCWSTR);
        ret = WN_SUCCESS;
    }
    if ret == WN_SUCCESS {
        let mut bufferSize: DWORD = (*lpBufferSize as size_t).wrapping_sub(bytesNeeded) as DWORD;

        // "Entire Network" entry enumerated--morph this into a global
        // enumerator.  enumerator->lpNet continues to be NULL, since it has
        // no meaning when the scope isn't RESOURCE_GLOBALNET.
        (*enumerator).enumType = (WNET_ENUMERATOR_TYPE_GLOBAL as u32);
        ret = _enumerateGlobalW(
            enumerator,
            lpcCount,
            (lpBuffer as LPBYTE).offset(bytesNeeded as isize) as LPVOID,
            &raw mut bufferSize,
        );
        if ret == WN_SUCCESS {
            // reflect the fact that we already enumerated "Entire Network"
            *lpcCount = (*lpcCount).wrapping_add(1);
            *lpBufferSize = (bufferSize as size_t).wrapping_add(bytesNeeded) as DWORD;
        } else {
            // the provider enumeration failed, but we already succeeded in
            // enumerating "Entire Network"--leave type as global to allow a
            // retry, but indicate success with a count of one.
            ret = WN_SUCCESS;
            *lpcCount = 1;
            *lpBufferSize = bytesNeeded as DWORD;
        }
    }

    return ret;
}

unsafe extern "C" fn _copyStringToEnumW(source: *const WCHAR, left: *mut DWORD, end: *mut *mut core::ffi::c_void) -> DWORD {
    let mut len: DWORD;
    let mut local: *mut WCHAR = *end as *mut WCHAR;

    len = (lstrlenW(source as LPCWSTR) + 1) as DWORD + 1 - 1 + 1;
    len *= core::mem::size_of::<WCHAR>() as DWORD;
    if *left < len {
        return WN_MORE_DATA;
    }

    local = local.offset(-((len as usize / core::mem::size_of::<WCHAR>()) as isize));
    memcpy(local as *mut core::ffi::c_void, source as *const core::ffi::c_void, len as usize);
    *left -= len;
    *end = local as *mut core::ffi::c_void;

    WN_SUCCESS
}

unsafe extern "C" fn _enumerateConnectedW(enumerator: PWNetEnumerator, user_count: *mut DWORD, user_buffer: *mut core::ffi::c_void, user_size: *mut DWORD) -> DWORD {
    let mut ret: DWORD;
    let mut index: DWORD;
    let mut count: DWORD;
    let mut total_count: DWORD;
    let mut size: DWORD;
    let mut i: DWORD;
    let mut left: DWORD;
    let mut end: *mut core::ffi::c_void;
    let mut curr: *mut NETRESOURCEW;
    let mut buffer: *mut NETRESOURCEW;
    let mut handles: *mut HANDLE;

    if enumerator.is_null() {
        return WN_BAD_POINTER;
    }
    if (*enumerator).enumType != (WNET_ENUMERATOR_TYPE_CONNECTED as DWORD) {
        return WN_BAD_VALUE;
    }
    if user_count.is_null() || user_buffer.is_null() || user_size.is_null() {
        return WN_BAD_POINTER;
    }
    if providerTable.is_null() {
        return WN_NO_NETWORK;
    }

    handles = (*enumerator).specific.handles;
    left = *user_size;
    size = *user_size;
    buffer = HeapAlloc(GetProcessHeap(), 0, *user_size as SIZE_T) as *mut NETRESOURCEW;
    if buffer.is_null() {
        return WN_NO_NETWORK;
    }

    curr = user_buffer as *mut NETRESOURCEW;
    end = (user_buffer as *mut u8).add(size as usize) as *mut core::ffi::c_void;
    count = *user_count;
    total_count = 0;

    ret = WN_NO_MORE_ENTRIES;
    index = 0;
    while index < (*providerTable).numProviders {
        if (*(&raw mut (*providerTable).table as *mut WNetProvider).add(index as usize)).dwEnumScopes != 0 {
            let mut skip_enum = false;
            if *handles.add(index as usize) == core::ptr::null_mut() {
                ret = (*(&raw mut (*providerTable).table as *mut WNetProvider).add(index as usize))
                    .openEnum
                    .unwrap_unchecked()(
                    (*enumerator).dwScope,
                    (*enumerator).dwType,
                    (*enumerator).dwUsage,
                    core::ptr::null_mut(),
                    handles.add(index as usize) as LPHANDLE,
                );
                if ret != WN_SUCCESS {
                    skip_enum = true;
                }
            }

            if !skip_enum {
                ret = (*(&raw mut (*providerTable).table as *mut WNetProvider).add(index as usize))
                    .enumResource
                    .unwrap_unchecked()(
                    *handles.add(index as usize),
                    &raw mut count,
                    buffer as LPVOID,
                    &raw mut size,
                );
                total_count = total_count.wrapping_add(count);
                if ret == WN_MORE_DATA {
                    break;
                }

                if ret == WN_SUCCESS {
                    i = 0;
                    while i < count {
                        if (left as usize) < core::mem::size_of::<NETRESOURCEW>() {
                            ret = WN_MORE_DATA;
                            break;
                        }

                        memcpy(
                            curr as *mut core::ffi::c_void,
                            buffer.add(i as usize) as *const core::ffi::c_void,
                            core::mem::size_of::<NETRESOURCEW>() as size_t,
                        );
                        left = left.wrapping_sub(core::mem::size_of::<NETRESOURCEW>() as DWORD);

                        ret = _copyStringToEnumW((*buffer.add(i as usize)).lpLocalName as *const WCHAR, &raw mut left, &raw mut end);
                        if ret == WN_MORE_DATA {
                            break;
                        }
                        (*curr).lpLocalName = end as LPWSTR;

                        ret = _copyStringToEnumW((*buffer.add(i as usize)).lpRemoteName as *const WCHAR, &raw mut left, &raw mut end);
                        if ret == WN_MORE_DATA {
                            break;
                        }
                        (*curr).lpRemoteName = end as LPWSTR;

                        ret = _copyStringToEnumW((*buffer.add(i as usize)).lpProvider as *const WCHAR, &raw mut left, &raw mut end);
                        if ret == WN_MORE_DATA {
                            break;
                        }
                        (*curr).lpProvider = end as LPWSTR;

                        curr = curr.add(1);
                        i = i.wrapping_add(1);
                    }

                    size = left;
                }

                if *user_count != (-(1 as i32)) as DWORD {
                    count = (*user_count).wrapping_sub(total_count);
                } else {
                    count = *user_count;
                }
            }
        }
        index = index.wrapping_add(1);
    }

    if total_count == 0 {
        ret = WN_NO_MORE_ENTRIES;
    }

    *user_count = total_count;
    if ret != WN_MORE_DATA && ret != WN_NO_MORE_ENTRIES {
        ret = WN_SUCCESS;
    }

    HeapFree(GetProcessHeap(), 0, buffer as PVOID);

    return ret;
}

unsafe extern "C" fn get_reg_str(hkey: HKEY, value: *const WCHAR, len: *mut DWORD) -> *mut WCHAR {
    let mut type_: DWORD = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    if RegQueryValueExW(
        hkey,
        value as LPCWSTR,
        core::ptr::null_mut(),
        &mut type_,
        core::ptr::null_mut(),
        len as LPDWORD,
    ) == 0
        && type_ == REG_SZ as DWORD
    {
        ret = HeapAlloc(GetProcessHeap(), 0 as DWORD, *len as SIZE_T) as *mut WCHAR;
        if ret.is_null() {
            return core::ptr::null_mut();
        }
        RegQueryValueExW(
            hkey,
            value as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            ret as LPBYTE,
            len as LPDWORD,
        );
    }

    ret
}

unsafe extern "C" fn _enumeratorRememberedW(
    enumerator: PWNetEnumerator,
    user_count: *mut DWORD,
    user_buffer: *mut ::core::ffi::c_void,
    user_size: *mut DWORD,
) -> DWORD {
    let mut registry: HKEY = core::ptr::null_mut();
    let mut connection: HKEY = core::ptr::null_mut();
    let mut buffer: [WCHAR; 255] = [0; 255];
    let mut size_left: LONG;
    let mut index: DWORD;
    let mut ret: DWORD;
    let mut type_: DWORD;
    let mut len: DWORD;
    let mut size: DWORD;
    let mut registry_size: DWORD;
    let mut full_size: DWORD = 0;
    let mut total_count: DWORD;
    let mut net_buffer: *mut NETRESOURCEW = user_buffer as *mut NETRESOURCEW;
    let mut str_: *mut WCHAR;
    let mut registry_string: *mut WCHAR;

    size_left = *user_size as LONG;
    total_count = 0;
    type_ = (*enumerator).dwType;
    registry = (*enumerator).specific.remembered.registry;
    str_ = (user_buffer as usize + *user_size as usize - core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    index = (*enumerator).specific.remembered.index;
    loop {
        (*enumerator).specific.remembered.index = index;

        if *user_count != (-(1 as i32)) as DWORD && total_count == *user_count {
            ret = WN_SUCCESS;
            break;
        }

        len = ARRAY_SIZE!(buffer);
        ret = RegEnumKeyExW(registry, index, buffer.as_mut_ptr(), &mut len, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) as DWORD;
        if ret != ERROR_SUCCESS {
            if ret == ERROR_NO_MORE_ITEMS {
                ret = WN_SUCCESS;
            }
            break;
        }

        if RegOpenKeyExW(registry, buffer.as_ptr(), 0, KEY_READ, &mut connection) != (ERROR_SUCCESS as i32) {
            index = index.wrapping_add(1);
            continue;
        }

        full_size = core::mem::size_of::<NETRESOURCEW>() as DWORD;
        size_left -= core::mem::size_of::<NETRESOURCEW>() as LONG;

        if size_left > 0 {
            size = core::mem::size_of::<DWORD>() as DWORD;
            RegQueryValueExW(connection, connectionType.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), &mut (*net_buffer).dwType as *mut DWORD as *mut BYTE, &mut size);
            if type_ != RESOURCETYPE_ANY && (*net_buffer).dwType != type_ {
                size_left += core::mem::size_of::<NETRESOURCEW>() as LONG;
                RegCloseKey(connection);
                index = index.wrapping_add(1);
                continue;
            }

            (*net_buffer).dwScope = RESOURCE_REMEMBERED;
            (*net_buffer).dwDisplayType = RESOURCEDISPLAYTYPE_GENERIC;
            (*net_buffer).dwUsage = RESOURCEUSAGE_CONNECTABLE;
        } else {
            ret = WN_MORE_DATA;
        }

        full_size += 3 * core::mem::size_of::<WCHAR>() as DWORD;
        size_left -= (3 * core::mem::size_of::<WCHAR>()) as LONG;
        if size_left > 0 {
            str_ = str_.offset(-(3 as isize));
            *str_.offset(0 as isize) = buffer[0];
            *str_.offset(1 as isize) = ':' as WCHAR;
            *str_.offset(2 as isize) = 0;
            (*net_buffer).lpLocalName = str_;
        }

        registry_size = 0;
        registry_string = get_reg_str(connection, providerName.as_ptr(), &mut registry_size);
        if !registry_string.is_null() {
            full_size += registry_size;
            size_left -= registry_size as LONG;

            if size_left > 0 {
                str_ = str_.offset(-((registry_size as usize / core::mem::size_of::<WCHAR>()) as isize));
                lstrcpyW(str_, registry_string);
                (*net_buffer).lpProvider = str_;
            } else {
                ret = WN_MORE_DATA;
            }

            HeapFree(GetProcessHeap(), 0, registry_string as PVOID);
        }

        registry_size = 0;
        registry_string = get_reg_str(connection, remotePath.as_ptr(), &mut registry_size);
        if !registry_string.is_null() {
            full_size += registry_size;
            size_left -= registry_size as LONG;

            if size_left > 0 {
                str_ = str_.offset(-((registry_size as usize / core::mem::size_of::<WCHAR>()) as isize));
                lstrcpyW(str_, registry_string);
                (*net_buffer).lpRemoteName = str_;
            } else {
                ret = WN_MORE_DATA;
            }

            HeapFree(GetProcessHeap(), 0, registry_string as PVOID);
        }

        RegCloseKey(connection);

        (*net_buffer).lpComment = core::ptr::null_mut();

        if size_left < 0 {
            break;
        }

        total_count += 1;
        net_buffer = net_buffer.add(1);
        index = index.wrapping_add(1);
    }

    if total_count == 0 {
        ret = WN_NO_MORE_ENTRIES;
    }

    *user_count = total_count;

    if ret != WN_MORE_DATA && ret != WN_NO_MORE_ENTRIES {
        ret = WN_SUCCESS;
    }

    if ret == WN_MORE_DATA {
        *user_size = *user_size + full_size;
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetEnumResourceW(
    hEnum: HANDLE,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    TRACE!("(%p, %p, %p, %p)\n", hEnum, lpcCount, lpBuffer, lpBufferSize);
    let mut ret: DWORD;

    if hEnum.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpcCount.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBuffer.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER;
    } else if (*lpBufferSize as usize) < core::mem::size_of::<NETRESOURCEW>() {
        *lpBufferSize = core::mem::size_of::<NETRESOURCEW>() as DWORD;
        ret = WN_MORE_DATA;
    } else {
        let enumerator: PWNetEnumerator = hEnum as PWNetEnumerator;

        match ((*enumerator).enumType) as i32 {
            WNET_ENUMERATOR_TYPE_GLOBAL => {
                ret = _enumerateGlobalW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
            WNET_ENUMERATOR_TYPE_PROVIDER => {
                ret = _enumerateProviderW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
            WNET_ENUMERATOR_TYPE_CONTEXT => {
                ret = _enumerateContextW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
            WNET_ENUMERATOR_TYPE_CONNECTED => {
                ret = _enumerateConnectedW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
            WNET_ENUMERATOR_TYPE_REMEMBERED => {
                ret = _enumeratorRememberedW(enumerator, lpcCount, lpBuffer, lpBufferSize);
            }
            _ => {
                WARN!("bogus enumerator type!\n");
                ret = WN_NO_NETWORK;
            }
        }
    }

    if ret != 0 {
        SetLastError(ret);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetCloseEnum(hEnum: HANDLE) -> DWORD {
    TRACE!("(%p)\n", hEnum);
    let mut ret: DWORD;
    let mut index: DWORD;
    let mut handles: *mut HANDLE;

    if !hEnum.is_null() {
        let enumerator: PWNetEnumerator = hEnum as PWNetEnumerator;

        match ((*enumerator).enumType) as i32 {
            WNET_ENUMERATOR_TYPE_GLOBAL => {
                if !(*enumerator).specific.net.is_null() {
                    _freeEnumNetResource((*enumerator).specific.net as LPNETRESOURCEW);
                }
                if !(*enumerator).handle.is_null() {
                    (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset((*enumerator).providerIndex as isize))
                        .closeEnum
                        .unwrap_unchecked()((*enumerator).handle);
                }
                ret = WN_SUCCESS;
            }
            WNET_ENUMERATOR_TYPE_PROVIDER => {
                if !(*enumerator).handle.is_null() {
                    (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset((*enumerator).providerIndex as isize))
                        .closeEnum
                        .unwrap_unchecked()((*enumerator).handle);
                }
                ret = WN_SUCCESS;
            }
            WNET_ENUMERATOR_TYPE_CONNECTED => {
                handles = (*enumerator).specific.handles;
                index = 0;
                while index < (*providerTable).numProviders {
                    if (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset(index as isize))
                        .dwEnumScopes
                        != 0
                        && !(*handles.offset(index as isize)).is_null()
                    {
                        (*(&raw mut (*providerTable).table as *mut WNetProvider)
                            .offset(index as isize))
                            .closeEnum
                            .unwrap_unchecked()(
                            *handles.offset(index as isize),
                        );
                    }
                    index = index.wrapping_add(1);
                }
                HeapFree(GetProcessHeap(), 0, handles as PVOID);
                ret = WN_SUCCESS;
            }
            WNET_ENUMERATOR_TYPE_REMEMBERED => {
                RegCloseKey((*enumerator).specific.remembered.registry);
                ret = WN_SUCCESS;
            }
            _ => {
                WARN!("bogus enumerator type!\n");
                ret = WN_BAD_HANDLE;
            }
        }
        HeapFree(GetProcessHeap(), 0, hEnum as PVOID);
    } else {
        ret = WN_BAD_HANDLE;
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetResourceInformationA(
    lpNetResource: LPNETRESOURCEA,
    lpBuffer: LPVOID,
    cbBuffer: LPDWORD,
    lplpSystem: *mut LPSTR,
) -> DWORD {
    TRACE!("(%p, %p, %p, %p)\n", lpNetResource, lpBuffer, cbBuffer, lplpSystem);
    let mut ret: DWORD;

    if providerTable.is_null() || (*providerTable).numProviders == 0 as DWORD {
        ret = WN_NO_NETWORK as DWORD;
    } else if !lpNetResource.is_null() {
        let mut lpNetResourceW: LPNETRESOURCEW = core::ptr::null_mut();
        let mut size: DWORD = 1024 as DWORD;
        let mut count: DWORD = 1 as DWORD;
        let mut len: DWORD;

        lpNetResourceW = HeapAlloc(GetProcessHeap(), 0 as DWORD, size as SIZE_T) as LPNETRESOURCEW;
        ret = _thunkNetResourceArrayAToW(lpNetResource, &mut count, lpNetResourceW as LPVOID, &mut size);
        if ret == WN_MORE_DATA as DWORD {
            HeapFree(GetProcessHeap(), 0 as DWORD, lpNetResourceW as PVOID);
            lpNetResourceW = HeapAlloc(GetProcessHeap(), 0 as DWORD, size as SIZE_T) as LPNETRESOURCEW;
            if !lpNetResourceW.is_null() {
                ret = _thunkNetResourceArrayAToW(lpNetResource, &mut count, lpNetResourceW as LPVOID, &mut size);
            } else {
                ret = WN_OUT_OF_MEMORY as DWORD;
            }
        }
        if ret == WN_SUCCESS as DWORD {
            let mut lpSystemW: LPWSTR = core::ptr::null_mut();
            let mut lpBufferW: LPVOID;
            size = 1024 as DWORD;
            lpBufferW = HeapAlloc(GetProcessHeap(), 0 as DWORD, size as SIZE_T) as LPVOID;
            if !lpBufferW.is_null() {
                ret = WNetGetResourceInformationW(lpNetResourceW, lpBufferW, &mut size, &mut lpSystemW);
                if ret == WN_MORE_DATA as DWORD {
                    HeapFree(GetProcessHeap(), 0 as DWORD, lpBufferW as PVOID);
                    lpBufferW = HeapAlloc(GetProcessHeap(), 0 as DWORD, size as SIZE_T) as LPVOID;
                    if !lpBufferW.is_null() {
                        ret = WNetGetResourceInformationW(lpNetResourceW, lpBufferW, &mut size, &mut lpSystemW);
                    } else {
                        ret = WN_OUT_OF_MEMORY as DWORD;
                    }
                }
                if ret == WN_SUCCESS as DWORD {
                    ret = _thunkNetResourceArrayWToA(lpBufferW as *const NETRESOURCEW, &mut count, lpBuffer, cbBuffer as *const DWORD);
                    // The C puts the answer into lpNetResourceW as well, and later frees it
                    // under both names, and lpSystemW, which points into it.
                    let answer = lpBufferW as LPNETRESOURCEW;
                    size = core::mem::size_of::<NETRESOURCEA>() as DWORD;
                    size = size.wrapping_add(WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, (*answer).lpRemoteName as LPCWSTR,
                            -(1 as ::core::ffi::c_int), core::ptr::null_mut(), 0 as ::core::ffi::c_int, core::ptr::null(), core::ptr::null_mut()) as DWORD);
                    size = size.wrapping_add(WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, (*answer).lpProvider as LPCWSTR,
                            -(1 as ::core::ffi::c_int), core::ptr::null_mut(), 0 as ::core::ffi::c_int, core::ptr::null(), core::ptr::null_mut()) as DWORD);

                    len = WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, lpSystemW as LPCWSTR,
                                      -(1 as ::core::ffi::c_int), core::ptr::null_mut(), 0 as ::core::ffi::c_int, core::ptr::null(), core::ptr::null_mut()) as DWORD;
                    if len != 0 && size.wrapping_add(len) < *cbBuffer {
                        *lplpSystem = (lpBuffer as *mut ::core::ffi::c_char)
                            .offset(*cbBuffer as isize)
                            .offset(-(len as isize)) as LPSTR;
                        WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, lpSystemW as LPCWSTR, -(1 as ::core::ffi::c_int),
                             *lplpSystem, len as ::core::ffi::c_int, core::ptr::null(), core::ptr::null_mut());
                        ret = WN_SUCCESS as DWORD;
                    } else {
                        ret = WN_MORE_DATA as DWORD;
                    }
                }
                // Any other answer is the provider's own error, as on Windows 11; the C makes
                // WN_OUT_OF_MEMORY of each.
                HeapFree(GetProcessHeap(), 0 as DWORD, lpBufferW as PVOID);
            } else {
                ret = WN_OUT_OF_MEMORY as DWORD;
            }
        }
        HeapFree(GetProcessHeap(), 0 as DWORD, lpNetResourceW as PVOID);
    } else {
        ret = WN_NO_NETWORK as DWORD;
    }

    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetResourceInformationW(
    lpNetResource: LPNETRESOURCEW,
    lpBuffer: LPVOID,
    cbBuffer: LPDWORD,
    lplpSystem: *mut LPWSTR,
) -> DWORD {
    TRACE!("(%p, %p, %p, %p)\n", lpNetResource, lpBuffer, cbBuffer, lplpSystem);
    let mut ret: DWORD = WN_NO_NETWORK;
    let mut index: DWORD;

    if lpBuffer.is_null() {
        ret = WN_OUT_OF_MEMORY;
    } else if !providerTable.is_null() {
        index = 0;
        while index < (*providerTable).numProviders {
            if (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                .getCaps
                .unwrap_unchecked()(WNNC_DIALOG as DWORD)
                & WNNC_DLG_GETRESOURCEINFORMATION
                != 0
            {
                if (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                    .getResourceInformation
                    .is_some()
                {
                    ret = (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset(index as isize))
                    .getResourceInformation
                    .unwrap_unchecked()(
                        (lpNetResource).cast(),
                        lpBuffer,
                        cbBuffer,
                        lplpSystem,
                    );
                } else {
                    ret = WN_NO_NETWORK;
                }
                if ret == WN_SUCCESS {
                    break;
                }
            }
            index = index.wrapping_add(1);
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetResourceParentA(
    lpNetResource: LPNETRESOURCEA,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub\n", lpNetResource, lpBuffer, lpBufferSize);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetResourceParentW(
    lpNetResource: LPNETRESOURCEW,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub\n", lpNetResource, lpBuffer, lpBufferSize);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnectionA(
    lpRemoteName: LPCSTR,
    lpPassword: LPCSTR,
    lpLocalName: LPCSTR,
) -> DWORD {
    let mut resourcesA: NETRESOURCEA = core::mem::zeroed();
    memset(
        core::ptr::addr_of_mut!(resourcesA) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<NETRESOURCEA>(),
    );
    resourcesA.lpRemoteName = lpRemoteName as LPSTR;
    resourcesA.lpLocalName = lpLocalName as LPSTR;
    WNetUseConnectionA(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(resourcesA),
        lpPassword,
        core::ptr::null(),
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    )
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnectionW(
    lpRemoteName: LPCWSTR,
    lpPassword: LPCWSTR,
    lpLocalName: LPCWSTR,
) -> DWORD {
    let mut resourcesW: NETRESOURCEW = core::mem::zeroed();
    memset(
        &mut resourcesW as *mut NETRESOURCEW as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<NETRESOURCEW>(),
    );
    resourcesW.lpRemoteName = lpRemoteName as LPWSTR;
    resourcesW.lpLocalName = lpLocalName as LPWSTR;
    WNetUseConnectionW(
        core::ptr::null_mut::<HWND__>(),
        &mut resourcesW as *mut NETRESOURCEW,
        lpPassword,
        core::ptr::null::<WCHAR>(),
        0 as DWORD,
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
    )
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnection2A(
    lpNetResource: LPNETRESOURCEA,
    lpPassword: LPCSTR,
    lpUserID: LPCSTR,
    dwFlags: DWORD,
) -> DWORD {
    return WNetUseConnectionA(
        core::ptr::null_mut(),
        lpNetResource,
        lpPassword,
        lpUserID,
        dwFlags,
        core::ptr::null_mut(),
        0 as *mut DWORD,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnection2W(
    lpNetResource: LPNETRESOURCEW,
    lpPassword: LPCWSTR,
    lpUserID: LPCWSTR,
    dwFlags: DWORD,
) -> DWORD {
    return WNetUseConnectionW(
        core::ptr::null_mut(),
        lpNetResource as *mut NETRESOURCEW,
        lpPassword,
        lpUserID,
        dwFlags,
        core::ptr::null_mut(),
        0 as *mut DWORD,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnection3A(
    hwndOwner: HWND,
    lpNetResource: LPNETRESOURCEA,
    lpPassword: LPCSTR,
    lpUserID: LPCSTR,
    dwFlags: DWORD,
) -> DWORD {
    return WNetUseConnectionA(
        hwndOwner,
        lpNetResource as *mut NETRESOURCEA,
        lpPassword,
        lpUserID,
        dwFlags,
        core::ptr::null_mut::<CHAR>(),
        0 as *mut DWORD,
        core::ptr::null_mut::<DWORD>(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn WNetAddConnection3W(
    hwndOwner: HWND,
    lpNetResource: LPNETRESOURCEW,
    lpPassword: LPCWSTR,
    lpUserID: LPCWSTR,
    dwFlags: DWORD,
) -> DWORD {
    return WNetUseConnectionW(
        hwndOwner,
        lpNetResource as *mut NETRESOURCEW,
        lpPassword,
        lpUserID,
        dwFlags,
        core::ptr::null_mut::<WCHAR>(),
        0 as *mut DWORD,
        core::ptr::null_mut::<DWORD>(),
    );
}

unsafe extern "C" fn use_connection_pre_set_accessnameW(
    ctxt: *mut use_connection_context,
    local_name: *mut WCHAR,
) -> DWORD {
    if !(*ctxt).accessname.is_null() && !(*ctxt).buffer_size.is_null() && *(*ctxt).buffer_size != 0
    {
        let mut len: DWORD;

        if !local_name.is_null() {
            len = lstrlenW(local_name as LPCWSTR) as DWORD;
        } else {
            len = lstrlenW((*(*ctxt).resource).lpRemoteName as LPCWSTR) as DWORD;
        }

        len = len.wrapping_add(1);
        if len > *(*ctxt).buffer_size {
            *(*ctxt).buffer_size = len;
            return ERROR_MORE_DATA;
        }
    } else {
        (*ctxt).accessname = core::ptr::null_mut();
    }

    ERROR_SUCCESS
}

unsafe extern "C" fn use_connection_set_accessnameW(
    ctxt: *mut use_connection_context,
    local_name: *mut WCHAR,
) {
    let accessname: *mut WCHAR = (*ctxt).accessname as *mut WCHAR;
    if !local_name.is_null() {
        lstrcpyW(accessname, local_name);
        if !(*ctxt).result.is_null() {
            *(*ctxt).result = CONNECT_LOCALDRIVE;
        }
    } else {
        lstrcpyW(accessname, (*(*ctxt).resource).lpRemoteName);
    }
}

unsafe extern "C" fn wnet_use_provider(
    ctxt: *mut use_connection_context,
    netres: *mut NETRESOURCEW,
    provider: *mut WNetProvider,
    redirect: BOOLEAN,
) -> DWORD {
    let mut caps: DWORD;
    let mut ret: DWORD;

    caps = (*provider).getCaps.unwrap_unchecked()(WNNC_CONNECTION);
    if (caps & (WNNC_CON_ADDCONNECTION | WNNC_CON_ADDCONNECTION3)) == 0 {
        return ERROR_BAD_PROVIDER;
    }

    ret = WN_ACCESS_DENIED;
    loop {
        if (caps & WNNC_CON_ADDCONNECTION3) != 0 && (*provider).addConnection3.is_some() {
            ret = (*provider).addConnection3.unwrap_unchecked()(
                (*ctxt).hwndOwner,
                (netres).cast(),
                (*ctxt).password,
                (*ctxt).userid,
                (*ctxt).flags,
            );
        } else if (caps & WNNC_CON_ADDCONNECTION) != 0 && (*provider).addConnection.is_some() {
            ret = (*provider).addConnection.unwrap_unchecked()(
                (netres).cast(),
                (*ctxt).password,
                (*ctxt).userid,
            );
        }

        if ret == WN_ALREADY_CONNECTED && redirect != 0 {
            *(*netres).lpLocalName.offset(0 as isize) -= 1 as WCHAR;
        }

        if !(redirect != 0
            && ret == WN_ALREADY_CONNECTED
            && *(*netres).lpLocalName.offset(0 as isize) >= 'C' as WCHAR)
        {
            break;
        }
    }

    if ret == WN_SUCCESS && !(*ctxt).accessname.is_null() {
        (*ctxt).set_accessname.unwrap_unchecked()(ctxt, (*netres).lpLocalName);
    }

    return ret;
}

unsafe extern "C" fn wnet_use_connection(ctxt: *mut use_connection_context) -> DWORD {
    let mut provider: *mut WNetProvider = core::ptr::null_mut();
    let mut index: DWORD;
    let mut ret: DWORD = WN_NO_NETWORK;
    let mut redirect: BOOL = (FALSE) as BOOL;
    let mut letter: [WCHAR; 3] = [0x005Au16, 0x003A, 0x0000];
    let mut netres: NETRESOURCEW;

    if providerTable.is_null() || (*providerTable).numProviders == 0 {
        return WN_NO_NETWORK;
    }

    if (*ctxt).resource.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    netres = *(*ctxt).resource;

    if netres.lpLocalName.is_null() && ((*ctxt).flags & CONNECT_REDIRECT) != 0 {
        if netres.dwType != RESOURCETYPE_DISK && netres.dwType != RESOURCETYPE_PRINT {
            return ERROR_BAD_DEV_TYPE;
        }

        if netres.dwType == RESOURCETYPE_PRINT {
            return WN_NO_NETWORK;
        }

        redirect = (TRUE) as BOOL;
        netres.lpLocalName = letter.as_mut_ptr();
    }

    if ((*ctxt).flags & CONNECT_INTERACTIVE) != 0 {
        return ERROR_BAD_NET_NAME;
    }

    ret = ((*ctxt).pre_set_accessname.unwrap_unchecked())(ctxt, netres.lpLocalName);
    if ret != 0 {
        return ret;
    }

    if !netres.lpProvider.is_null() {
        index = _findProviderIndexW(netres.lpProvider);
        if index == BAD_PROVIDER_INDEX {
            return ERROR_BAD_PROVIDER;
        }

        provider = (&raw mut (*providerTable).table as *mut WNetProvider).add(index as usize);
        ret = wnet_use_provider(ctxt, &raw mut netres, provider, redirect as BOOLEAN);
    } else {
        index = 0;
        while index < (*providerTable).numProviders {
            provider = (&raw mut (*providerTable).table as *mut WNetProvider).add(index as usize);
            ret = wnet_use_provider(ctxt, &raw mut netres, provider, redirect as BOOLEAN);
            if ret == WN_SUCCESS || ret == WN_ALREADY_CONNECTED {
                break;
            }
            index += 1;
        }
    }

    if ret == WN_SUCCESS && ((*ctxt).flags & CONNECT_UPDATE_PROFILE) != 0 {
        let mut user_profile: HKEY = core::ptr::null_mut();

        if netres.dwType == RESOURCETYPE_PRINT {
            return ret;
        }

        if RegOpenCurrentUser(KEY_ALL_ACCESS, &raw mut user_profile) == (ERROR_SUCCESS as i32) {
            let mut network: HKEY = core::ptr::null_mut();
            let mut subkey: [WCHAR; 10] = [
                'N' as u16, 'e' as u16, 't' as u16, 'w' as u16, 'o' as u16, 'r' as u16, 'k' as u16,
                '\\' as u16,
                *netres.lpLocalName.add(0 as usize),
                0 as u16,
            ];

            if RegCreateKeyExW(
                user_profile,
                subkey.as_mut_ptr(),
                0,
                core::ptr::null_mut(),
                REG_OPTION_NON_VOLATILE,
                KEY_ALL_ACCESS,
                core::ptr::null_mut(),
                &raw mut network,
                core::ptr::null_mut(),
            ) == (ERROR_SUCCESS as i32)
            {
                let mut dword_arg: DWORD = RESOURCETYPE_DISK;
                let mut len: DWORD = ((lstrlenW((*provider).name) + 1) as usize
                    * core::mem::size_of::<WCHAR>()) as DWORD;
                static empty: [WCHAR; 1] = [0; 1];

                RegSetValueExW(
                    network,
                    connectionType.as_ptr(),
                    0,
                    REG_DWORD,
                    &raw const dword_arg as *const BYTE,
                    core::mem::size_of::<DWORD>() as DWORD,
                );
                RegSetValueExW(
                    network,
                    providerName.as_ptr(),
                    0,
                    REG_SZ,
                    (*provider).name as *const BYTE,
                    len,
                );
                RegSetValueExW(
                    network,
                    providerType.as_ptr(),
                    0,
                    REG_DWORD,
                    &raw const (*provider).dwNetType as *const BYTE,
                    core::mem::size_of::<DWORD>() as DWORD,
                );
                len = ((lstrlenW(netres.lpRemoteName) + 1) as usize
                    * core::mem::size_of::<WCHAR>()) as DWORD;
                RegSetValueExW(
                    network,
                    remotePath.as_ptr(),
                    0,
                    REG_SZ,
                    netres.lpRemoteName as *const BYTE,
                    len,
                );
                len = core::mem::size_of_val(&empty) as DWORD;
                RegSetValueExW(
                    network,
                    userName.as_ptr(),
                    0,
                    REG_SZ,
                    empty.as_ptr() as *const BYTE,
                    len,
                );
                RegCloseKey(network);
            }

            RegCloseKey(user_profile);
        }
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetUseConnectionW(hwndOwner: HWND, resource: *mut NETRESOURCEW, password: LPCWSTR, userid: LPCWSTR, flags: DWORD, accessname: LPWSTR, buffer_size: *mut DWORD, result: *mut DWORD) -> DWORD {
    TRACE!("(%p, %p, %p, %s, 0x%08X, %p, %p, %p)\n", hwndOwner, resource, password, debugstr_w(userid), flags, accessname, buffer_size, result);
    let mut ctxt: use_connection_context = core::mem::zeroed();

    ctxt.hwndOwner = hwndOwner;
    ctxt.resource = resource;
    ctxt.resourceA = core::ptr::null_mut();
    ctxt.password = password as *mut WCHAR;
    ctxt.userid = userid as *mut WCHAR;
    ctxt.flags = flags;
    ctxt.accessname = accessname as *mut core::ffi::c_void;
    ctxt.buffer_size = buffer_size;
    ctxt.result = result;
    ctxt.pre_set_accessname = Some(use_connection_pre_set_accessnameW);
    ctxt.set_accessname = Some(use_connection_set_accessnameW);

    wnet_use_connection(&mut ctxt as *mut use_connection_context)
}

unsafe extern "C" fn use_connection_pre_set_accessnameA(
    ctxt: *mut use_connection_context,
    local_name: *mut WCHAR,
) -> DWORD {
    if !(*ctxt).accessname.is_null() && !(*ctxt).buffer_size.is_null() && *(*ctxt).buffer_size != 0 {
        let mut len: DWORD;

        if !local_name.is_null() {
            len = (WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                local_name as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            ) - 1 as ::core::ffi::c_int) as DWORD;
        } else {
            len = strlen((*(*ctxt).resourceA).lpRemoteName as *const ::core::ffi::c_char) as DWORD;
        }
        len = len.wrapping_add(1);
        if len > *(*ctxt).buffer_size {
            *(*ctxt).buffer_size = len;
            return ERROR_MORE_DATA as DWORD;
        }
    } else {
        (*ctxt).accessname = core::ptr::null_mut();
    }
    ERROR_SUCCESS as DWORD
}

unsafe extern "C" fn use_connection_set_accessnameA(ctxt: *mut use_connection_context, local_name: *mut WCHAR) {
    let accessname: *mut ::core::ffi::c_char = (*ctxt).accessname as *mut ::core::ffi::c_char;
    if !local_name.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            local_name as LPCWSTR,
            -1 as ::core::ffi::c_int,
            accessname as LPSTR,
            *(*ctxt).buffer_size as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        if !(*ctxt).result.is_null() {
            *(*ctxt).result = CONNECT_LOCALDRIVE as DWORD;
        }
    } else {
        strcpy(
            accessname,
            (*(*ctxt).resourceA).lpRemoteName as *const ::core::ffi::c_char,
        );
    };
}

unsafe extern "C" fn strdupAtoW(str: LPCSTR) -> LPWSTR {
    let mut ret: LPWSTR;
    let mut len: INT;

    if str.is_null() { return core::ptr::null_mut(); }
    len = MultiByteToWideChar(CP_ACP, 0, str, -(1), core::ptr::null_mut(), 0) as INT;
    ret = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
    if !ret.is_null() {
        MultiByteToWideChar(CP_ACP, 0, str, -(1), ret, len);
    }
    return ret;
}

unsafe extern "C" fn netresource_a_to_w(resourceA: *mut NETRESOURCEA, resourceW: *mut NETRESOURCEW) {
    (*resourceW).dwScope = (*resourceA).dwScope;
    (*resourceW).dwType = (*resourceA).dwType;
    (*resourceW).dwDisplayType = (*resourceA).dwDisplayType;
    (*resourceW).dwUsage = (*resourceA).dwUsage;
    (*resourceW).lpLocalName = strdupAtoW((*resourceA).lpLocalName as LPCSTR);
    (*resourceW).lpRemoteName = strdupAtoW((*resourceA).lpRemoteName as LPCSTR);
    (*resourceW).lpComment = strdupAtoW((*resourceA).lpComment as LPCSTR);
    (*resourceW).lpProvider = strdupAtoW((*resourceA).lpProvider as LPCSTR);
}

unsafe extern "C" fn free_netresourceW(resource: *mut NETRESOURCEW) {
    HeapFree(GetProcessHeap(), 0, (*resource).lpLocalName as LPVOID);
    HeapFree(GetProcessHeap(), 0, (*resource).lpRemoteName as LPVOID);
    HeapFree(GetProcessHeap(), 0, (*resource).lpComment as LPVOID);
    HeapFree(GetProcessHeap(), 0, (*resource).lpProvider as LPVOID);
}

#[no_mangle]
pub unsafe extern "system" fn WNetUseConnectionA(
    hwndOwner: HWND,
    resource: *mut NETRESOURCEA,
    password: LPCSTR,
    userid: LPCSTR,
    flags: DWORD,
    accessname: LPSTR,
    buffer_size: *mut DWORD,
    result: *mut DWORD,
) -> DWORD {
    TRACE!("(%p, %p, %p, %s, 0x%08X, %p, %p, %p)\n", hwndOwner, resource, password, debugstr_a(userid), flags, accessname, buffer_size, result);
    let mut ctxt: use_connection_context = use_connection_context {
        hwndOwner: core::ptr::null_mut(),
        resource: core::ptr::null_mut(),
        resourceA: core::ptr::null_mut(),
        password: core::ptr::null_mut(),
        userid: core::ptr::null_mut(),
        flags: 0,
        accessname: core::ptr::null_mut(),
        buffer_size: core::ptr::null_mut(),
        result: core::ptr::null_mut(),
        pre_set_accessname: None,
        set_accessname: None,
    };
    let mut resourceW: NETRESOURCEW = NETRESOURCEW {
        dwScope: 0,
        dwType: 0,
        dwDisplayType: 0,
        dwUsage: 0,
        lpLocalName: core::ptr::null_mut(),
        lpRemoteName: core::ptr::null_mut(),
        lpComment: core::ptr::null_mut(),
        lpProvider: core::ptr::null_mut(),
    };
    let mut ret: DWORD;

    netresource_a_to_w(resource, core::ptr::addr_of_mut!(resourceW));

    ctxt.hwndOwner = hwndOwner;
    ctxt.resource = core::ptr::addr_of_mut!(resourceW);
    ctxt.resourceA = resource;
    ctxt.password = strdupAtoW(password) as *mut WCHAR;
    ctxt.userid = strdupAtoW(userid) as *mut WCHAR;
    ctxt.flags = flags;
    ctxt.accessname = accessname as *mut core::ffi::c_void;
    ctxt.buffer_size = buffer_size;
    ctxt.result = result;
    ctxt.pre_set_accessname = Some(use_connection_pre_set_accessnameA);
    ctxt.set_accessname = Some(use_connection_set_accessnameA);

    ret = wnet_use_connection(core::ptr::addr_of_mut!(ctxt));

    free_netresourceW(core::ptr::addr_of_mut!(resourceW));
    HeapFree(GetProcessHeap(), 0, ctxt.password as PVOID);
    HeapFree(GetProcessHeap(), 0, ctxt.userid as PVOID);

    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetCancelConnectionA(lpName: LPCSTR, fForce: BOOL) -> DWORD {
    return WNetCancelConnection2A(lpName, 0, fForce);
}

#[no_mangle]
pub unsafe extern "system" fn WNetCancelConnectionW(lpName: LPCWSTR, fForce: BOOL) -> DWORD {
    return WNetCancelConnection2W(lpName, 0, fForce);
}

#[no_mangle]
pub unsafe extern "system" fn WNetCancelConnection2A(lpName: LPCSTR, dwFlags: DWORD, fForce: BOOL) -> DWORD {
    let mut ret: DWORD;
    let mut name: *mut WCHAR = strdupAtoW(lpName);
    if name.is_null() {
        return ERROR_NOT_CONNECTED;
    }

    ret = WNetCancelConnection2W(name, dwFlags, fForce);
    HeapFree(GetProcessHeap(), 0, name as PVOID);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetCancelConnection2W(
    lpName: LPCWSTR,
    dwFlags: DWORD,
    fForce: BOOL,
) -> DWORD {
    let mut ret: DWORD = WN_NO_NETWORK;
    let mut index: DWORD;

    if !providerTable.is_null() {
        index = 0;
        while index < (*providerTable).numProviders {
            if ((*providerTable).table.as_mut_ptr().offset(index as isize).read().getCaps.unwrap_unchecked())(WNNC_CONNECTION as DWORD)
                & WNNC_CON_CANCELCONNECTION
                != 0
            {
                if (*providerTable).table.as_mut_ptr().offset(index as isize).read().cancelConnection.is_some() {
                    ret = ((*providerTable).table.as_mut_ptr().offset(index as isize).read().cancelConnection.unwrap_unchecked())(
                        lpName as LPWSTR,
                        fForce,
                    );
                } else {
                    ret = WN_NO_NETWORK;
                }
                if ret == WN_SUCCESS || ret == WN_OPEN_FILES {
                    break;
                }
            }
            index = index.wrapping_add(1);
        }
    }

    if ret == WN_SUCCESS && dwFlags & CONNECT_UPDATE_PROFILE != 0 {
        let mut user_profile: HKEY = core::ptr::null_mut();

        if iswalpha(*lpName.offset(0 as isize) as wint_t) != 0
            && *lpName.offset(1 as isize) == ':' as WCHAR
            && RegOpenCurrentUser(KEY_ALL_ACCESS, &mut user_profile) == (ERROR_SUCCESS as i32)
        {
            let mut subkey: [WCHAR; 10] = [
                'N' as WCHAR,
                'e' as WCHAR,
                't' as WCHAR,
                'w' as WCHAR,
                'o' as WCHAR,
                'r' as WCHAR,
                'k' as WCHAR,
                '\\' as WCHAR,
                *lpName.offset(0 as isize),
                0,
            ];

            RegDeleteKeyW(user_profile, subkey.as_ptr());

            RegCloseKey(user_profile);
        }
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetRestoreConnectionA(hwndOwner: HWND, lpszDevice: LPCSTR) -> DWORD {
    FIXME!("(%p, %s), stub\n", hwndOwner, debugstr_a(lpszDevice));
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetRestoreConnectionW(hwndOwner: HWND, lpszDevice: LPCWSTR) -> DWORD {
    FIXME!("(%p, %s), stub\n", hwndOwner, debugstr_w(lpszDevice));
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetConnectionA(
    lpLocalName: LPCSTR,
    lpRemoteName: LPSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    let mut ret: DWORD;

    if lpLocalName.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpRemoteName.is_null() && *lpBufferSize != 0 {
        ret = WN_BAD_POINTER;
    } else {
        let len: core::ffi::c_int = MultiByteToWideChar(
            CP_ACP,
            0,
            lpLocalName,
            -1,
            core::ptr::null_mut(),
            0,
        );

        if len != 0 {
            let wideLocalName: PWSTR = HeapAlloc(
                GetProcessHeap(),
                0,
                ((len as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T,
            ) as PWSTR;

            if !wideLocalName.is_null() {
                let mut wideRemoteStatic: [WCHAR; (MAX_PATH) as _] =
                    [0; (MAX_PATH) as _];
                let mut wideRemoteSize: DWORD =
                    (core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>()
                        / core::mem::size_of::<WCHAR>()) as DWORD;

                MultiByteToWideChar(
                    CP_ACP,
                    0,
                    lpLocalName,
                    -1,
                    wideLocalName,
                    len,
                );

                /* try once without memory allocation */
                ret = WNetGetConnectionW(
                    wideLocalName,
                    wideRemoteStatic.as_mut_ptr(),
                    &mut wideRemoteSize,
                );
                if ret == WN_SUCCESS {
                    let len: core::ffi::c_int = WideCharToMultiByte(
                        CP_ACP,
                        0,
                        wideRemoteStatic.as_ptr(),
                        -1,
                        core::ptr::null_mut(),
                        0,
                        core::ptr::null(),
                        core::ptr::null_mut(),
                    );

                    if len as DWORD <= *lpBufferSize {
                        WideCharToMultiByte(
                            CP_ACP,
                            0,
                            wideRemoteStatic.as_ptr(),
                            -1,
                            lpRemoteName,
                            *lpBufferSize as core::ffi::c_int,
                            core::ptr::null(),
                            core::ptr::null_mut(),
                        );
                        ret = WN_SUCCESS;
                    } else {
                        *lpBufferSize = len as DWORD;
                        ret = WN_MORE_DATA;
                    }
                } else if ret == WN_MORE_DATA {
                    let wideRemote: PWSTR = HeapAlloc(
                        GetProcessHeap(),
                        0,
                        ((wideRemoteSize as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T,
                    ) as PWSTR;

                    if !wideRemote.is_null() {
                        ret = WNetGetConnectionW(
                            wideLocalName,
                            wideRemote,
                            &mut wideRemoteSize,
                        );
                        if ret == WN_SUCCESS {
                            if len as DWORD <= *lpBufferSize {
                                WideCharToMultiByte(
                                    CP_ACP,
                                    0,
                                    wideRemoteStatic.as_ptr(),
                                    -1,
                                    lpRemoteName,
                                    *lpBufferSize as core::ffi::c_int,
                                    core::ptr::null(),
                                    core::ptr::null_mut(),
                                );
                                ret = WN_SUCCESS;
                            } else {
                                *lpBufferSize = len as DWORD;
                                ret = WN_MORE_DATA;
                            }
                        }
                        HeapFree(GetProcessHeap(), 0, wideRemote as PVOID);
                    } else {
                        ret = WN_OUT_OF_MEMORY;
                    }
                }
                HeapFree(GetProcessHeap(), 0, wideLocalName as PVOID);
            } else {
                ret = WN_OUT_OF_MEMORY;
            }
        } else {
            ret = WN_BAD_LOCALNAME;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

unsafe extern "C" fn get_drive_connection(
    mut letter: WCHAR,
    mut remote: LPWSTR,
    mut size: LPDWORD,
) -> DWORD {
    let mut ret: DWORD = WN_NO_NETWORK;
    let mut index: DWORD;
    let mut local: [WCHAR; 3] = [letter, ':' as WCHAR, 0];

    if !providerTable.is_null() {
        index = 0;
        while index < (*providerTable).numProviders {
            if (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                .getCaps
                .unwrap_unchecked()(WNNC_CONNECTION as DWORD)
                & WNNC_CON_GETCONNECTIONS
                != 0
            {
                if (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(index as isize))
                    .getConnection
                    .is_some()
                {
                    ret = (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset(index as isize))
                    .getConnection
                    .unwrap_unchecked()(
                        &raw mut local as LPWSTR, remote, size
                    );
                } else {
                    ret = WN_NO_NETWORK;
                }
                if ret == WN_SUCCESS || ret == WN_MORE_DATA {
                    break;
                }
            }
            index = index.wrapping_add(1);
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetConnectionW(
    lpLocalName: LPCWSTR,
    lpRemoteName: LPWSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    let mut ret: DWORD;

    if lpLocalName.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpRemoteName.is_null() && *lpBufferSize != 0 {
        ret = WN_BAD_POINTER;
    } else if *lpLocalName.offset(0) == 0 {
        ret = WN_BAD_LOCALNAME;
    } else {
        if *lpLocalName.offset(1) == ':' as u16 {
            match GetDriveTypeW(lpLocalName) {
                DRIVE_REMOTE => {
                    ret = get_drive_connection(
                        *lpLocalName.offset(0),
                        lpRemoteName,
                        lpBufferSize,
                    );
                }
                DRIVE_REMOVABLE | DRIVE_FIXED | DRIVE_CDROM => {
                    TRACE!("file is local\n");
                    ret = WN_NOT_CONNECTED;
                }
                _ => {
                    ret = WN_BAD_LOCALNAME;
                }
            }
        } else {
            ret = WN_BAD_LOCALNAME;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetSetConnectionA(
    lpName: LPCSTR,
    dwProperty: DWORD,
    pvValue: LPVOID,
) -> DWORD {
    FIXME!("(%s, %08X, %p): stub\n", debugstr_a(lpName), dwProperty, pvValue);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetSetConnectionW(
    lpName: LPCWSTR,
    dwProperty: DWORD,
    pvValue: LPVOID,
) -> DWORD {
    FIXME!("(%s, %08X, %p): stub\n", debugstr_w(lpName), dwProperty, pvValue);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetUniversalNameA(
    lpLocalPath: LPCSTR,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%s, 0x%08X, %p, %p): stub\n", debugstr_a(lpLocalPath), dwInfoLevel, lpBuffer, lpBufferSize);
    let mut err: DWORD;
    let mut size: DWORD;

    match dwInfoLevel {
        UNIVERSAL_NAME_INFO_LEVEL => {
            let info: LPUNIVERSAL_NAME_INFOA = lpBuffer as LPUNIVERSAL_NAME_INFOA;

            if GetDriveTypeA(lpLocalPath) != DRIVE_REMOTE {
                err = ERROR_NOT_CONNECTED;
            } else {
                size = (core::mem::size_of::<_UNIVERSAL_NAME_INFOA>() as usize)
                    .wrapping_add(lstrlenA(lpLocalPath) as usize)
                    .wrapping_add(1 as usize) as DWORD;
                if *lpBufferSize < size {
                    err = WN_MORE_DATA;
                } else {
                    (*info).lpUniversalName = (info as *mut core::ffi::c_char)
                        .offset(core::mem::size_of::<_UNIVERSAL_NAME_INFOA>() as usize as isize)
                        as LPSTR;
                    lstrcpyA((*info).lpUniversalName, lpLocalPath);
                    err = WN_NO_ERROR;
                }
            }
        }
        REMOTE_NAME_INFO_LEVEL => {
            err = WN_NOT_CONNECTED;
        }
        _ => {
            err = WN_BAD_VALUE;
        }
    }

    SetLastError(err);
    return err;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetUniversalNameW(
    lpLocalPath: LPCWSTR,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    FIXME!("(%s, 0x%08X, %p, %p): stub\n", debugstr_w(lpLocalPath), dwInfoLevel, lpBuffer, lpBufferSize);
    let mut err: DWORD;
    let mut size: DWORD;

    match dwInfoLevel {
        UNIVERSAL_NAME_INFO_LEVEL => {
            let info: LPUNIVERSAL_NAME_INFOW = lpBuffer as LPUNIVERSAL_NAME_INFOW;

            if GetDriveTypeW(lpLocalPath) != DRIVE_REMOTE {
                err = ERROR_NOT_CONNECTED;
            } else {
                size = (core::mem::size_of::<_UNIVERSAL_NAME_INFOW>() as usize)
                    .wrapping_add(
                        ((lstrlenW(lpLocalPath) + 1) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                    ) as DWORD;
                if *lpBufferSize < size {
                    *lpBufferSize = size;
                    err = WN_MORE_DATA;
                } else {
                    (*info).lpUniversalName = (info as *mut i8)
                        .offset(core::mem::size_of::<_UNIVERSAL_NAME_INFOW>() as usize as isize)
                        as LPWSTR;
                    lstrcpyW((*info).lpUniversalName, lpLocalPath);
                    err = WN_NO_ERROR;
                }
            }
        }
        REMOTE_NAME_INFO_LEVEL => {
            err = WN_NO_NETWORK;
        }
        _ => {
            err = WN_BAD_VALUE;
        }
    }

    if err != WN_NO_ERROR {
        SetLastError(err);
    }
    return err;
}

#[no_mangle]
pub unsafe extern "system" fn WNetClearConnections(owner: HWND) -> DWORD {
    let mut connected: HANDLE = core::ptr::null_mut();
    let mut connection: PWSTR = core::ptr::null_mut();
    let mut ret: DWORD;
    let mut size: DWORD;
    let mut count: DWORD;
    let mut resources: *mut NETRESOURCEW;
    let mut iter: *mut NETRESOURCEW;

    ret = WNetOpenEnumW(
        RESOURCE_CONNECTED,
        RESOURCETYPE_ANY,
        0,
        core::ptr::null_mut(),
        &mut connected,
    );
    if ret != WN_SUCCESS {
        if ret != WN_NO_NETWORK {
            return ret;
        }
        /* Means no provider, then, clearing is OK */
        return WN_SUCCESS;
    }

    size = 0x1000;
    resources = HeapAlloc(GetProcessHeap(), 0, (size) as SIZE_T) as *mut NETRESOURCEW;
    if resources.is_null() {
        WNetCloseEnum(connected);
        return WN_OUT_OF_MEMORY;
    }

    loop {
        size = 0x1000;
        count = (-(1 as i32)) as DWORD;

        memset(resources as *mut core::ffi::c_void, 0, size as usize);
        ret = WNetEnumResourceW(connected, &mut count, resources as LPVOID, &mut size);
        if ret == WN_SUCCESS || ret == WN_MORE_DATA {
            iter = resources;
            while count != 0 {
                if !(*iter).lpLocalName.is_null() && *(*iter).lpLocalName.offset(0) != 0 {
                    connection = (*iter).lpLocalName;
                } else {
                    connection = (*iter).lpRemoteName;
                }

                WNetCancelConnection2W(connection, 0, (TRUE) as BOOL);
                count = count.wrapping_sub(1);
                iter = iter.offset(1);
            }
        } else {
            break;
        }
    }

    HeapFree(GetProcessHeap(), 0, resources as LPVOID);
    WNetCloseEnum(connected);

    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetUserA(
    lpName: LPCSTR,
    lpUserID: LPSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    if GetUserNameA(lpUserID, lpBufferSize) != 0 {
        return WN_SUCCESS;
    }
    return GetLastError();
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetUserW(
    lpName: LPCWSTR,
    lpUserID: LPWSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    if GetUserNameW(lpUserID, lpBufferSize) != 0 {
        return WN_SUCCESS;
    }
    return GetLastError();
}

#[no_mangle]
pub unsafe extern "system" fn WNetConnectionDialog(hwnd: HWND, dwType: DWORD) -> DWORD {
    let mut conn_dlg: CONNECTDLGSTRUCTW = core::mem::zeroed();
    let mut net_res: NETRESOURCEW = core::mem::zeroed();

    core::ptr::write_bytes(&raw mut conn_dlg as *mut u8, 0, core::mem::size_of::<CONNECTDLGSTRUCTW>());
    core::ptr::write_bytes(&raw mut net_res as *mut u8, 0, core::mem::size_of::<NETRESOURCEW>());

    conn_dlg.cbStructure = core::mem::size_of::<CONNECTDLGSTRUCTW>() as DWORD;
    conn_dlg.lpConnRes = &raw mut net_res as LPNETRESOURCEW;
    conn_dlg.hwndOwner = hwnd;
    net_res.dwType = dwType;

    WNetConnectionDialog1W(&raw mut conn_dlg)
}

#[no_mangle]
pub unsafe extern "system" fn WNetConnectionDialog1A(lpConnDlgStruct: LPCONNECTDLGSTRUCTA) -> DWORD {
    FIXME!("(%p): stub\n", lpConnDlgStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetConnectionDialog1W(lpConnDlgStruct: LPCONNECTDLGSTRUCTW) -> DWORD {
    FIXME!("(%p): stub\n", lpConnDlgStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetDisconnectDialog(hwnd: HWND, dwType: DWORD) -> DWORD {
    let mut dwRet: DWORD;
    let hDll: HMODULE = LoadLibraryW(RUSTCONV_WSTR_C28102BB491E.as_ptr());
    static mut pSHDisconnectNetDrives: Option<unsafe extern "system" fn(PVOID) -> BOOL> = None;
    pSHDisconnectNetDrives = core::mem::transmute::<*mut core::ffi::c_void, Option<unsafe extern "system" fn(PVOID) -> BOOL>>(
        (GetProcAddress(hDll, b"SHDisconnectNetDrives\0".as_ptr() as LPCSTR)).map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void),
    );

    dwRet = (pSHDisconnectNetDrives.unwrap_unchecked())(core::ptr::null_mut()) as DWORD;

    FreeLibrary(hDll);
    return dwRet;
}

#[no_mangle]
pub unsafe extern "system" fn WNetDisconnectDialog1A(lpConnDlgStruct: LPDISCDLGSTRUCTA) -> DWORD {
    FIXME!("(%p): stub\n", lpConnDlgStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetDisconnectDialog1W(lpConnDlgStruct: LPDISCDLGSTRUCTW) -> DWORD {
    FIXME!("(%p): stub\n", lpConnDlgStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetLastErrorA(
    lpError: LPDWORD,
    lpErrorBuf: LPSTR,
    nErrorBufSize: DWORD,
    lpNameBuf: LPSTR,
    nNameBufSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %d, %p, %d): stub\n", lpError, lpErrorBuf, nErrorBufSize, lpNameBuf, nNameBufSize);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetLastErrorW(lpError: LPDWORD, lpErrorBuf: LPWSTR, nErrorBufSize: DWORD, lpNameBuf: LPWSTR, nNameBufSize: DWORD) -> DWORD {
    FIXME!("(%p, %p, %d, %p, %d): stub\n", lpError, lpErrorBuf, nErrorBufSize, lpNameBuf, nNameBufSize);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetNetworkInformationA(
    lpProvider: LPCSTR,
    lpNetInfoStruct: LPNETINFOSTRUCT,
) -> DWORD {
    TRACE!("(%s, %p)\n", debugstr_a(lpProvider), lpNetInfoStruct);
    let mut ret: DWORD = 0;

    if lpProvider.is_null() {
        ret = WN_BAD_POINTER;
    } else {
        let mut len: i32;

        len = MultiByteToWideChar(CP_ACP, 0, lpProvider, -1, core::ptr::null_mut(), 0);
        if len != 0 {
            let wideProvider: LPWSTR = HeapAlloc(GetProcessHeap(), 0, (len as usize * core::mem::size_of::<u16>()) as SIZE_T) as LPWSTR;

            if !wideProvider.is_null() {
                MultiByteToWideChar(CP_ACP, 0, lpProvider, -1, wideProvider, len);
                ret = WNetGetNetworkInformationW(wideProvider, lpNetInfoStruct);
                HeapFree(GetProcessHeap(), 0, wideProvider as *mut core::ffi::c_void);
            } else {
                ret = WN_OUT_OF_MEMORY;
            }
        } else {
            ret = GetLastError();
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetNetworkInformationW(
    lpProvider: LPCWSTR,
    lpNetInfoStruct: LPNETINFOSTRUCT,
) -> DWORD {
    TRACE!("(%s, %p)\n", debugstr_w(lpProvider), lpNetInfoStruct);
    let mut ret: DWORD;

    if lpProvider.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpNetInfoStruct.is_null() {
        ret = WN_BAD_POINTER;
    } else if ((*lpNetInfoStruct).cbStructure as usize)
        < core::mem::size_of::<NETINFOSTRUCT>() as usize
    {
        ret = WN_BAD_VALUE;
    } else {
        if !providerTable.is_null() && (*providerTable).numProviders != 0 {
            let providerIndex: DWORD = _findProviderIndexW(lpProvider);

            if providerIndex != BAD_PROVIDER_INDEX {
                (*lpNetInfoStruct).cbStructure =
                    core::mem::size_of::<NETINFOSTRUCT>() as DWORD;
                (*lpNetInfoStruct).dwProviderVersion =
                    (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset(providerIndex as isize))
                    .dwSpecVersion;
                (*lpNetInfoStruct).dwStatus = NO_ERROR;
                (*lpNetInfoStruct).dwCharacteristics = 0;
                (*lpNetInfoStruct).dwHandle = 0;
                (*lpNetInfoStruct).wNetType = HIWORD!(
                    (*(&raw mut (*providerTable).table as *mut WNetProvider)
                        .offset(providerIndex as isize))
                    .dwNetType,
                );
                (*lpNetInfoStruct).dwPrinters = (-(1 as i32)) as DWORD;
                (*lpNetInfoStruct).dwDrives = (-(1 as i32)) as DWORD;
                ret = WN_SUCCESS;
            } else {
                ret = WN_BAD_PROVIDER;
            }
        } else {
            ret = WN_NO_NETWORK;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetProviderNameA(
    dwNetType: DWORD,
    lpProvider: LPSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    TRACE!("(0x%08x, %s, %p)\n", dwNetType, debugstr_a(lpProvider), lpBufferSize);
    let mut ret: DWORD;

    if lpProvider.is_null() {
        ret = WN_BAD_POINTER as DWORD;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER as DWORD;
    } else {
        if !providerTable.is_null() {
            let mut i: DWORD;

            ret = WN_NO_NETWORK as DWORD;
            i = 0 as DWORD;
            while i < (*providerTable).numProviders
                && (HIWORD!((*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).dwNetType)
                    != HIWORD!(dwNetType))
            {
                i = i.wrapping_add(1);
            }
            if i < (*providerTable).numProviders {
                let sizeNeeded: DWORD = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                ) as DWORD;

                if *lpBufferSize < sizeNeeded {
                    *lpBufferSize = sizeNeeded;
                    ret = WN_MORE_DATA as DWORD;
                } else {
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        lpProvider,
                        *lpBufferSize as ::core::ffi::c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    ret = WN_SUCCESS as DWORD;
                }
            }
        } else {
            ret = WN_NO_NETWORK as DWORD;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetProviderNameW(
    dwNetType: DWORD,
    lpProvider: LPWSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    TRACE!("(0x%08x, %s, %p)\n", dwNetType, debugstr_w(lpProvider), lpBufferSize);
    let mut ret: DWORD;

    if lpProvider.is_null() {
        ret = WN_BAD_POINTER;
    } else if lpBufferSize.is_null() {
        ret = WN_BAD_POINTER;
    } else {
        if !providerTable.is_null() {
            let mut i: DWORD;

            ret = WN_NO_NETWORK;
            i = 0;
            while i < (*providerTable).numProviders
                && HIWORD!((*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).dwNetType)
                    != HIWORD!(dwNetType)
            {
                i += 1;
            }
            if i < (*providerTable).numProviders {
                let sizeNeeded: DWORD = (lstrlenW(
                    (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name,
                ) + 1) as DWORD;

                if *lpBufferSize < sizeNeeded {
                    *lpBufferSize = sizeNeeded;
                    ret = WN_MORE_DATA;
                } else {
                    lstrcpyW(
                        lpProvider,
                        (*(&raw mut (*providerTable).table as *mut WNetProvider).offset(i as isize)).name,
                    );
                    ret = WN_SUCCESS;
                    /* FIXME: is *lpBufferSize set to the number of characters
                     * copied? */
                }
            }
        } else {
            ret = WN_NO_NETWORK;
        }
    }
    if ret != 0 {
        SetLastError(ret);
    }
    return ret;
}
