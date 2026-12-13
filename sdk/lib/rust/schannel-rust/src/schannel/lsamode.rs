use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const UNISP_NAME_W: [::core::ffi::c_ushort; 45] = unsafe {
    ::core::mem::transmute::<
        [u8; 90],
        [::core::ffi::c_ushort; 45],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0U\0n\0i\0f\0i\0e\0d\0 \0S\0e\0c\0u\0r\0i\0t\0y\0 \0P\0r\0o\0t\0o\0c\0o\0l\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

pub const SCHANNEL_NAME_W: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"S\0c\0h\0a\0n\0n\0e\0l\0\0\0")
};

static mut schannelCommentW: [SEC_WCHAR; 26] = [
    'S' as i32 as SEC_WCHAR,
    'c' as i32 as SEC_WCHAR,
    'h' as i32 as SEC_WCHAR,
    'a' as i32 as SEC_WCHAR,
    'n' as i32 as SEC_WCHAR,
    'n' as i32 as SEC_WCHAR,
    'e' as i32 as SEC_WCHAR,
    'l' as i32 as SEC_WCHAR,
    ' ' as i32 as SEC_WCHAR,
    'S' as i32 as SEC_WCHAR,
    'e' as i32 as SEC_WCHAR,
    'c' as i32 as SEC_WCHAR,
    'u' as i32 as SEC_WCHAR,
    'r' as i32 as SEC_WCHAR,
    'i' as i32 as SEC_WCHAR,
    't' as i32 as SEC_WCHAR,
    'y' as i32 as SEC_WCHAR,
    ' ' as i32 as SEC_WCHAR,
    'P' as i32 as SEC_WCHAR,
    'a' as i32 as SEC_WCHAR,
    'c' as i32 as SEC_WCHAR,
    'k' as i32 as SEC_WCHAR,
    'a' as i32 as SEC_WCHAR,
    'g' as i32 as SEC_WCHAR,
    'e' as i32 as SEC_WCHAR,
    0 as ::core::ffi::c_int as SEC_WCHAR,
];

static mut secPkgFunctionTable: [SECPKG_FUNCTION_TABLE; 2] = unsafe {
    [
        _SECPKG_FUNCTION_TABLE {
            InitializePackage: None,
            LsaLogonUser: None,
            CallPackage: None,
            LogonTerminated: None,
            CallPackageUntrusted: None,
            CallPackagePassthrough: None,
            LogonUserExA: None,
            LogonUserEx2: None,
            Initialize: None,
            Shutdown: None,
            GetInfo: Some(SpGetInfoUnified as unsafe extern "C" fn(PSecPkgInfoW) -> NTSTATUS),
            AcceptCredentials: None,
            SpAcquireCredentialsHandle: None,
            SpQueryCredentialsAttributes: None,
            FreeCredentialsHandle: None,
            SaveCredentials: None,
            GetCredentials: None,
            DeleteCredentials: None,
            InitLsaModeContext: None,
            AcceptLsaModeContext: None,
            DeleteContext: None,
            ApplyControlToken: None,
            GetUserInfo: None,
            GetExtendedInformation: None,
            SpQueryContextAttributes: None,
            SpAddCredentials: None,
            SetExtendedInformation: None,
            SetContextAttributesA: None,
            SetCredentialsAttributes: None,
            ChangeAccountPassword: None,
            QueryMetaData: None,
            ExchangeMetaData: None,
            GetCredUIContext: None,
            UpdateCredentials: None,
            ValidateTargetInfo: None,
            PostLogonUser: None,
        },
        _SECPKG_FUNCTION_TABLE {
            InitializePackage: None,
            LsaLogonUser: None,
            CallPackage: None,
            LogonTerminated: None,
            CallPackageUntrusted: None,
            CallPackagePassthrough: None,
            LogonUserExA: None,
            LogonUserEx2: None,
            Initialize: None,
            Shutdown: None,
            GetInfo: Some(SpGetInfoSChannel as unsafe extern "C" fn(PSecPkgInfoW) -> NTSTATUS),
            AcceptCredentials: None,
            SpAcquireCredentialsHandle: None,
            SpQueryCredentialsAttributes: None,
            FreeCredentialsHandle: None,
            SaveCredentials: None,
            GetCredentials: None,
            DeleteCredentials: None,
            InitLsaModeContext: None,
            AcceptLsaModeContext: None,
            DeleteContext: None,
            ApplyControlToken: None,
            GetUserInfo: None,
            GetExtendedInformation: None,
            SpQueryContextAttributes: None,
            SpAddCredentials: None,
            SetExtendedInformation: None,
            SetContextAttributesA: None,
            SetCredentialsAttributes: None,
            ChangeAccountPassword: None,
            QueryMetaData: None,
            ExchangeMetaData: None,
            GetCredUIContext: None,
            UpdateCredentials: None,
            ValidateTargetInfo: None,
            PostLogonUser: None,
        },
    ]
};

unsafe extern "system" fn SpGetInfoUnified(PackageInfo: PSecPkgInfoW) -> NTSTATUS {
    TRACE!("(%p)\n", PackageInfo);
    (*PackageInfo).fCapabilities = (SECPKG_FLAG_MUTUAL_AUTH
        | SECPKG_FLAG_INTEGRITY | SECPKG_FLAG_PRIVACY
        | SECPKG_FLAG_CONNECTION | SECPKG_FLAG_MULTI_REQUIRED
        | SECPKG_FLAG_EXTENDED_ERROR | SECPKG_FLAG_IMPERSONATION
        | SECPKG_FLAG_ACCEPT_WIN32_NAME | SECPKG_FLAG_STREAM) as ULONG;
    (*PackageInfo).wVersion = 1 as ::core::ffi::c_ushort;
    (*PackageInfo).wRPCID = UNISP_RPC_ID as ::core::ffi::c_ushort;
    (*PackageInfo).cbMaxToken = 0x4000 as ULONG;
    (*PackageInfo).Name = UNISP_NAME_W.as_ptr() as LPWSTR as *mut SEC_WCHAR;
    (*PackageInfo).Comment = UNISP_NAME_W.as_ptr() as LPWSTR as *mut SEC_WCHAR;
    return STATUS_SUCCESS;
}
unsafe extern "system" fn SpGetInfoSChannel(mut PackageInfo: PSecPkgInfoW) -> NTSTATUS {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/lsamode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"SpGetInfoSChannel\0" as *const u8 as *const ::core::ffi::c_char,
            65 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            PackageInfo,
        );
    }
    (*PackageInfo).fCapabilities = (SECPKG_FLAG_MUTUAL_AUTH
        | SECPKG_FLAG_INTEGRITY
        | SECPKG_FLAG_PRIVACY
        | SECPKG_FLAG_CONNECTION
        | SECPKG_FLAG_MULTI_REQUIRED
        | SECPKG_FLAG_EXTENDED_ERROR
        | SECPKG_FLAG_IMPERSONATION
        | SECPKG_FLAG_ACCEPT_WIN32_NAME
        | SECPKG_FLAG_STREAM) as ULONG;
    (*PackageInfo).wVersion = 1 as ::core::ffi::c_ushort;
    (*PackageInfo).wRPCID = UNISP_RPC_ID as ::core::ffi::c_ushort;
    (*PackageInfo).cbMaxToken = 0x4000 as ULONG;
    (*PackageInfo).Name = SCHANNEL_NAME_W as LPWSTR as *mut SEC_WCHAR;
    (*PackageInfo).Comment = core::ptr::addr_of_mut!(schannelCommentW) as *mut SEC_WCHAR;
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn SpLsaModeInitialize(
    mut LsaVersion: ULONG,
    mut PackageVersion: PULONG,
    mut ppTables: *mut PSECPKG_FUNCTION_TABLE,
    mut pcTables: PULONG,
) -> NTSTATUS {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/lsamode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"SpLsaModeInitialize\0" as *const u8 as *const ::core::ffi::c_char,
            165 as ::core::ffi::c_int,
            b"(%u, %p, %p, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            LsaVersion,
            PackageVersion,
            ppTables,
            pcTables,
        );
    }

    *PackageVersion = SECPKG_INTERFACE_VERSION_7;
    *pcTables = 2;
    *ppTables = core::ptr::addr_of_mut!(secPkgFunctionTable) as *mut SECPKG_FUNCTION_TABLE as PSECPKG_FUNCTION_TABLE;

    return STATUS_SUCCESS;
}
