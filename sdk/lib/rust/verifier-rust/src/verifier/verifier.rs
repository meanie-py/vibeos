use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_80073828D8A0: [u16; 10] = [0x006Eu16, 0x0074, 0x0064, 0x006C, 0x006C, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_990385C876A2: [u16; 13] = [
    0x006Bu16, 0x0065, 0x0072, 0x006E, 0x0065, 0x006C, 0x0033, 0x0032, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];

static mut AVrfpNtdllThunks: [RTL_VERIFIER_THUNK_DESCRIPTOR; 2] = unsafe {
    [
        _RTL_VERIFIER_THUNK_DESCRIPTOR {
            ThunkName: b"LdrGetProcedureAddress\0" as *const u8 as *const ::core::ffi::c_char
                as PCHAR,
            ThunkOldAddress: NULL,
            ThunkNewAddress: ::core::mem::transmute::<
                Option<unsafe extern "system" fn(PVOID, PANSI_STRING, ULONG, *mut PVOID) -> NTSTATUS>,
                PVOID,
            >(Some(
                AVrfpLdrGetProcedureAddress,
            )),
        },
        _RTL_VERIFIER_THUNK_DESCRIPTOR {
            ThunkName: ::core::ptr::null::<CHAR>() as *mut CHAR,
            ThunkOldAddress: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            ThunkNewAddress: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        },
    ]
};

static mut AVrfpKernel32Thunks: [RTL_VERIFIER_THUNK_DESCRIPTOR; 2] = unsafe {
    [
        _RTL_VERIFIER_THUNK_DESCRIPTOR {
            ThunkName: b"GetProcAddress\0" as *const u8 as *const ::core::ffi::c_char as PCHAR,
            ThunkOldAddress: NULL,
            ThunkNewAddress: ::core::mem::transmute::<
                Option<unsafe extern "system" fn(HMODULE, LPCSTR) -> FARPROC>,
                PVOID,
            >(Some(
                AVrfpGetProcAddress,
            )),
        },
        _RTL_VERIFIER_THUNK_DESCRIPTOR {
            ThunkName: ::core::ptr::null::<CHAR>() as *mut CHAR,
            ThunkOldAddress: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            ThunkNewAddress: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        },
    ]
};

static mut AVrfpDllDescriptors: [RTL_VERIFIER_DLL_DESCRIPTOR; 3] = unsafe {
    [
        _RTL_VERIFIER_DLL_DESCRIPTOR {
            DllName: RUSTCONV_C2R_WSTR_80073828D8A0.as_ptr() as PWCHAR,
            DllFlags: 0 as DWORD,
            DllAddress: NULL,
            DllThunks: &raw const AVrfpNtdllThunks as PRTL_VERIFIER_THUNK_DESCRIPTOR,
        },
        _RTL_VERIFIER_DLL_DESCRIPTOR {
            DllName: RUSTCONV_C2R_WSTR_990385C876A2.as_ptr() as PWCHAR,
            DllFlags: 0 as DWORD,
            DllAddress: NULL,
            DllThunks: &raw const AVrfpKernel32Thunks as PRTL_VERIFIER_THUNK_DESCRIPTOR,
        },
        _RTL_VERIFIER_DLL_DESCRIPTOR {
            DllName: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
            DllFlags: 0,
            DllAddress: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
            DllThunks: ::core::ptr::null::<_RTL_VERIFIER_THUNK_DESCRIPTOR>()
                as *mut _RTL_VERIFIER_THUNK_DESCRIPTOR,
        },
    ]
};

#[no_mangle]
pub static mut AVrfpProvider: RTL_VERIFIER_PROVIDER_DESCRIPTOR = unsafe {
    _RTL_VERIFIER_PROVIDER_DESCRIPTOR {
        Length: ::core::mem::size_of::<RTL_VERIFIER_PROVIDER_DESCRIPTOR>() as DWORD,
        ProviderDlls: &raw const AVrfpDllDescriptors as PRTL_VERIFIER_DLL_DESCRIPTOR,
        ProviderDllLoadCallback: Some(
            AVrfpDllLoadCallback,
        ),
        ProviderDllUnloadCallback: Some(
            AVrfpDllUnloadCallback,
        ),
        VerifierImage: ::core::ptr::null::<WCHAR>() as *mut WCHAR,
        VerifierFlags: 0 as DWORD,
        VerifierDebug: 0 as DWORD,
        RtlpGetStackTraceAddress: NULL,
        RtlpDebugPageHeapCreate: NULL,
        RtlpDebugPageHeapDestroy: NULL,
        ProviderNtdllHeapFreeCallback: Some(
            AVrfpNtdllHeapFreeCallback,
        ),
    }
};

// C's `#define PROVIDER_PREFIX "RVRF"` (the `#if 0` arm is "AVRF") is pasted next to other
// literals, so it stays a literal-producing macro: a `const` cannot go into `concat!`.
macro_rules! PROVIDER_PREFIX {
    () => {
        "RVRF"
    };
}
// Prototypes for AVrfpDllLoadCallback, AVrfpDllUnloadCallback, AVrfpNtdllHeapFreeCallback,
// AVrfpLdrGetProcedureAddress and AVrfpGetProcAddress are function declarations, not data.
// They are emitted with their function definitions, not here.
// AVrfpNtdllThunks, AVrfpKernel32Thunks, AVrfpDllDescriptors and AVrfpProvider are
// provided by c2rust file-scope data and are not emitted here.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HANDLE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH | DLL_PROCESS_DETACH | DLL_THREAD_ATTACH | DLL_THREAD_DETACH => {}
        DLL_PROCESS_VERIFIER => {
            *(lpReserved as *mut PRTL_VERIFIER_PROVIDER_DESCRIPTOR) =
                core::ptr::addr_of_mut!(AVrfpProvider) as PRTL_VERIFIER_PROVIDER_DESCRIPTOR;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn AVrfpDllLoadCallback(
    DllName: PWSTR,
    DllBase: PVOID,
    DllSize: SIZE_T,
    Reserved: PVOID,
) {
    let LdrEntry: PLDR_DATA_TABLE_ENTRY = Reserved as PLDR_DATA_TABLE_ENTRY;
    DbgPrint(
        concat!(PROVIDER_PREFIX!(), ": loading %ws @ %p: ep: %p\n", "\0").as_ptr() as LPCSTR,
        DllName,
        DllBase,
        (*LdrEntry).EntryPoint,
    );
    /* TODO: Hook entrypoint */
}

#[no_mangle]
pub unsafe extern "system" fn AVrfpDllUnloadCallback(
    DllName: PWSTR,
    DllBase: PVOID,
    DllSize: SIZE_T,
    Reserved: PVOID,
) {
    // An unconditional DbgPrint in the C, not a debug macro: kept.
    DbgPrint(concat!(PROVIDER_PREFIX!(), ": unloading %ws\n\0").as_ptr() as PCSTR, DllName);
}

#[no_mangle]
pub unsafe extern "system" fn AVrfpNtdllHeapFreeCallback(
    AllocationBase: PVOID,
    AllocationSize: SIZE_T,
) {
    // An unconditional DbgPrint in the C, not a debug macro: kept.
    DbgPrint(
        concat!(PROVIDER_PREFIX!(), ": Heap free 0x%x @ %p\n\0").as_ptr() as PCSTR,
        AllocationSize,
        AllocationBase,
    );
}
#[no_mangle]
pub unsafe extern "C" fn AVrfpFindReplacementThunk(Proc: PVOID) -> PVOID {
    let mut DllDescriptor: PRTL_VERIFIER_DLL_DESCRIPTOR = core::ptr::null_mut();
    let mut ThunkDescriptor: PRTL_VERIFIER_THUNK_DESCRIPTOR = core::ptr::null_mut();
    DllDescriptor = core::ptr::addr_of_mut!(AVrfpDllDescriptors) as PRTL_VERIFIER_DLL_DESCRIPTOR;
    while !(*DllDescriptor).DllName.is_null() {
        ThunkDescriptor = (*DllDescriptor).DllThunks;
        while !(*ThunkDescriptor).ThunkName.is_null() {
            if (*ThunkDescriptor).ThunkOldAddress == Proc {
                return (*ThunkDescriptor).ThunkNewAddress;
            }
            ThunkDescriptor = ThunkDescriptor.offset(1);
        }
        DllDescriptor = DllDescriptor.offset(1);
    }
    return Proc;
}

#[no_mangle]
pub unsafe extern "system" fn AVrfpLdrGetProcedureAddress(mut BaseAddress: PVOID, mut Name: PANSI_STRING, mut Ordinal: ULONG, mut ProcedureAddress: *mut PVOID) -> NTSTATUS {
    let _ = core::mem::size_of::<NTSTATUS>() as usize;
    let mut oLdrGetProcedureAddress: unsafe extern "system" fn(
        PVOID,
        PANSI_STRING,
        ULONG,
        *mut PVOID,
    ) -> NTSTATUS;
    let mut Status: NTSTATUS;
    let mut Replacement: PVOID;

    oLdrGetProcedureAddress = core::mem::transmute::<
        PVOID,
        unsafe extern "system" fn(PVOID, PANSI_STRING, ULONG, *mut PVOID) -> NTSTATUS,
    >(AVrfpNtdllThunks[0 as usize].ThunkOldAddress);

    Status = oLdrGetProcedureAddress(BaseAddress, Name, Ordinal, ProcedureAddress);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Replacement = AVrfpFindReplacementThunk(*ProcedureAddress);
    if Replacement != *ProcedureAddress {
        *ProcedureAddress = Replacement;
        if (AVrfpProvider.VerifierDebug & RTL_VRF_DBG_VERIFIER_SHOWDYNTHUNKS as DWORD) != 0 {
            DbgPrint(
                concat!(
                    PROVIDER_PREFIX!(),
                    ": AVrfpLdrGetProcedureAddress (%p, %Z) -> thunk address %p\n\0"
                )
                .as_ptr() as PCSTR,
                BaseAddress,
                Name,
                *ProcedureAddress,
            );
        }
    }

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn AVrfpGetProcAddress(
    mut hModule: HMODULE,
    mut lpProcName: LPCSTR,
) -> FARPROC {
    let _ = core::mem::size_of::<FARPROC>();
    let mut oGetProcAddress: Option<unsafe extern "system" fn(HMODULE, LPCSTR) -> FARPROC> = None;
    let mut Proc: FARPROC = None;
    let mut Replacement: FARPROC = None;

    if (AVrfpProvider.VerifierDebug & (RTL_VRF_DBG_VERIFIER_LOGCALLS as DWORD)) != 0 {
        DbgPrint(
            concat!(PROVIDER_PREFIX!(), ": AVrfpGetProcAddress (%p, %s)\n\0").as_ptr() as PCSTR,
            hModule,
            lpProcName,
        );
    }

    oGetProcAddress = ::core::mem::transmute::<
        PVOID,
        Option<unsafe extern "system" fn(HMODULE, LPCSTR) -> FARPROC>,
    >(AVrfpKernel32Thunks[0 as usize].ThunkOldAddress);
    Proc = oGetProcAddress.unwrap_unchecked()(hModule, lpProcName);
    if Proc.is_none() {
        return Proc;
    }

    Replacement = ::core::mem::transmute::<PVOID, FARPROC>(AVrfpFindReplacementThunk(
        ::core::mem::transmute::<FARPROC, PVOID>(Proc),
    ));
    if Replacement != Proc {
        Proc = Replacement;
        if (AVrfpProvider.VerifierDebug & (RTL_VRF_DBG_VERIFIER_SHOWDYNTHUNKS as DWORD)) != 0 {
            DbgPrint(
                concat!(PROVIDER_PREFIX!(), ": AVrfpGetProcAddress (%p, %s) -> thunk address %p\n\0")
                    .as_ptr() as PCSTR,
                hModule,
                lpProcName,
                Proc,
            );
        }
    }

    return Proc;
}
