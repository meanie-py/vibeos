use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_03A79074148B: [u16; 35] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x006E, 0x0074, 0x006F, 0x0073, 0x006B, 0x0072, 0x006E, 0x006C,
    0x002E, 0x0065, 0x0078, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B8777DC5D20: [u16; 35] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x006B, 0x0065, 0x0072, 0x006E, 0x0065, 0x006C, 0x0033, 0x0032,
    0x002E, 0x0064, 0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_185D42988704: [u16; 32] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x006E, 0x0074, 0x0064, 0x006C, 0x006C, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4E1E823B7EEE: [u16; 35] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x0063, 0x006F, 0x006D, 0x0064, 0x006C, 0x0067, 0x0033, 0x0032,
    0x002E, 0x0064, 0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7467C72BC4B5: [u16; 35] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x0061, 0x0064, 0x0076, 0x0061, 0x0070, 0x0069, 0x0033, 0x0032,
    0x002E, 0x0064, 0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E522F3267F75: [u16; 35] = [
    0x0025u16, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0072, 0x006F, 0x006F,
    0x0074, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033,
    0x0032, 0x005C, 0x0063, 0x006F, 0x006D, 0x0063, 0x0074, 0x006C, 0x0033, 0x0032,
    0x002E, 0x0064, 0x006C, 0x006C, 0x0000,
];

static mut ProtectedFiles: [PROTECT_FILE_ENTRY; 6] = unsafe {
    [
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_7467C72BC4B5.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_E522F3267F75.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_4E1E823B7EEE.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_0B8777DC5D20.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_185D42988704.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
        _PROTECT_FILE_ENTRY {
            SourceFileName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            FileName: RUSTCONV_C2R_WSTR_03A79074148B.as_ptr() as PWSTR,
            InfName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        },
    ]
};

// No file-scope declarations to emit. `#define WIN32_NO_STATUS` has no value, and the `static PROTECT_FILE_ENTRY` fragment has no name or initializer. Its comment says the data is defined elsewhere.

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hInstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
        }
        DLL_PROCESS_DETACH => {}
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SfcGetFiles(
    ProtFileData: *mut PPROTECT_FILE_ENTRY,
    FileCount: PULONG,
) -> NTSTATUS {
    *ProtFileData = core::ptr::addr_of_mut!(ProtectedFiles) as *mut PROTECT_FILE_ENTRY as PPROTECT_FILE_ENTRY;
    // ARRAYSIZE(ProtectedFiles): the element count of the 6-entry table.
    *FileCount = (*core::ptr::addr_of!(ProtectedFiles)).len() as ULONG;
    return STATUS_SUCCESS;
}
