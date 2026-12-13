use crate::prelude::*;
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
    WINE_TRACE!("(%u, %p, %p, %p)\n", LsaVersion, PackageVersion, ppTables, pcTables);

    if LsaVersion != SECPKG_INTERFACE_VERSION {
        return STATUS_INVALID_PARAMETER;
    }

    *PackageVersion = SECPKG_INTERFACE_VERSION;
    *pcTables = 2;
    *ppTables = core::ptr::addr_of_mut!(secPkgUserTables)
        as *mut SECPKG_USER_FUNCTION_TABLE as PSECPKG_USER_FUNCTION_TABLE;

    return STATUS_SUCCESS;
}
