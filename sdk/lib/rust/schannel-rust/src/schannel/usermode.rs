use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut secPkgUserTables: [SECPKG_USER_FUNCTION_TABLE; 2] = [
    _SECPKG_USER_FUNCTION_TABLE {
        InstanceInit: None,
        InitUserModeContext: None,
        MakeSignature: None,
        VerifySignature: None,
        SealMessage: None,
        UnsealMessage: None,
        GetContextToken: None,
        SpQueryContextAttributes: None,
        CompleteAuthToken: None,
        DeleteUserModeContext: None,
        FormatCredentials: None,
        MarshallSupplementalCreds: None,
        ExportContext: None,
        ImportContext: None,
    },
    _SECPKG_USER_FUNCTION_TABLE {
        InstanceInit: None,
        InitUserModeContext: None,
        MakeSignature: None,
        VerifySignature: None,
        SealMessage: None,
        UnsealMessage: None,
        GetContextToken: None,
        SpQueryContextAttributes: None,
        CompleteAuthToken: None,
        DeleteUserModeContext: None,
        FormatCredentials: None,
        MarshallSupplementalCreds: None,
        ExportContext: None,
        ImportContext: None,
    },
];

#[no_mangle]
pub unsafe extern "system" fn SpUserModeInitialize(
    mut LsaVersion: ULONG,
    mut PackageVersion: PULONG,
    mut ppTables: *mut PSECPKG_USER_FUNCTION_TABLE,
    mut pcTables: PULONG,
) -> NTSTATUS {
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/schannel/usermode.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"SpUserModeInitialize\0" as *const u8 as *const ::core::ffi::c_char,
            75 as ::core::ffi::c_int,
            b"(%u, %p, %p, %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            LsaVersion,
            PackageVersion,
            ppTables,
            pcTables,
        );
    }

    if LsaVersion != SECPKG_INTERFACE_VERSION {
        return STATUS_INVALID_PARAMETER;
    }

    *PackageVersion = SECPKG_INTERFACE_VERSION;
    *pcTables = 2;
    *ppTables = core::ptr::addr_of_mut!(secPkgUserTables)
        as *mut SECPKG_USER_FUNCTION_TABLE as PSECPKG_USER_FUNCTION_TABLE;

    return STATUS_SUCCESS;
}
