use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IUnknown: GUID = _GUID {
    Data1: 0 as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient: GUID = _GUID {
    Data1: 0x27fe5639 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x8407 as ::core::ffi::c_ushort,
    Data3: 0x4f47 as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient2: GUID = _GUID {
    Data1: 0xedbed635 as ::core::ffi::c_uint,
    Data2: 0x372e as ::core::ffi::c_ushort,
    Data3: 0x4dab as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient3: GUID = _GUID {
    Data1: 0xdd492d7f as ::core::ffi::c_uint,
    Data2: 0x71b8 as ::core::ffi::c_ushort,
    Data3: 0x4ad6 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient4: GUID = _GUID {
    Data1: 0xca83c3de as ::core::ffi::c_uint,
    Data2: 0x5089 as ::core::ffi::c_ushort,
    Data3: 0x4cf8 as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient5: GUID = _GUID {
    Data1: 0xe3acb9d7 as ::core::ffi::c_uint,
    Data2: 0x7ec2 as ::core::ffi::c_ushort,
    Data3: 0x4f0c as ::core::ffi::c_ushort,
    Data4: [
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient6: GUID = _GUID {
    Data1: 0xfd28b4c5 as ::core::ffi::c_uint,
    Data2: 0xc498 as ::core::ffi::c_ushort,
    Data3: 0x4686 as ::core::ffi::c_ushort,
    Data4: [
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugClient7: GUID = _GUID {
    Data1: 0x13586be3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x542e as ::core::ffi::c_ushort,
    Data3: 0x481e as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugDataSpaces: GUID = _GUID {
    Data1: 0x88f7dfab as ::core::ffi::c_uint,
    Data2: 0x3ea7 as ::core::ffi::c_ushort,
    Data3: 0x4c3a as ::core::ffi::c_ushort,
    Data4: [
        0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugSymbols: GUID = _GUID {
    Data1: 0x8c31e98c as ::core::ffi::c_uint,
    Data2: 0x983a as ::core::ffi::c_ushort,
    Data3: 0x48a5 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugSymbols2: GUID = _GUID {
    Data1: 0x3a707211 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xafdd as ::core::ffi::c_ushort,
    Data3: 0x4495 as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugSymbols3: GUID = _GUID {
    Data1: 0xf02fbecc as ::core::ffi::c_uint,
    Data2: 0x50ac as ::core::ffi::c_ushort,
    Data3: 0x4f36 as ::core::ffi::c_ushort,
    Data4: [
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugControl: GUID = _GUID {
    Data1: 0x5182e668 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x105e as ::core::ffi::c_ushort,
    Data3: 0x416e as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugControl2: GUID = _GUID {
    Data1: 0xd4366723 as ::core::ffi::c_uint,
    Data2: 0x44df as ::core::ffi::c_ushort,
    Data3: 0x4bed as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugControl3: GUID = _GUID {
    Data1: 0x7df74a86 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb03f as ::core::ffi::c_ushort,
    Data3: 0x407f as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugControl4: GUID = _GUID {
    Data1: 0x94e60ce9 as ::core::ffi::c_uint,
    Data2: 0x9b41 as ::core::ffi::c_ushort,
    Data3: 0x4b19 as ::core::ffi::c_ushort,
    Data4: [
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugAdvanced: GUID = _GUID {
    Data1: 0xf2df5f53 as ::core::ffi::c_uint,
    Data2: 0x71f as ::core::ffi::c_ushort,
    Data3: 0x47bd as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugAdvanced2: GUID = _GUID {
    Data1: 0x716d14c9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x119b as ::core::ffi::c_ushort,
    Data3: 0x4ba5 as ::core::ffi::c_ushort,
    Data4: [
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugAdvanced3: GUID = _GUID {
    Data1: 0xcba4abb4 as ::core::ffi::c_uint,
    Data2: 0x84c4 as ::core::ffi::c_ushort,
    Data3: 0x444d as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDebugSystemObjects: GUID = _GUID {
    Data1: 0x6b86fe2c as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2c4f as ::core::ffi::c_ushort,
    Data3: 0x4f0c as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(dbgeng): debug-channel registration macro, no runtime declaration emitted here.
// COBJMACROS: configuration define only, nothing to emit.
// extern NtSuspendProcess / NtResumeProcess: provided by the imports above.
// EnumProcessModulesEx: function-like macro, skipped (inlined by callers).

pub const LIST_MODULES_DEFAULT: u32 = 0x00;
pub const LIST_MODULES_32BIT: u32 = 0x01;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct module_info {
    pub params: DEBUG_MODULE_PARAMETERS,
    pub image_name: [i8; 260], // char image_name[MAX_PATH]
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_process_modules {
    pub info: *mut module_info,
    pub loaded: u32,
    pub unloaded: u32,
    pub initialized: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_process {
    pub entry: list, // struct list entry
    pub pid: u32,
    pub attach_flags: u32,
    pub handle: HANDLE,
    pub modules: target_process_modules,
    pub cpu_type: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct debug_client {
    pub IDebugClient_iface: IDebugClient7,
    pub IDebugDataSpaces_iface: IDebugDataSpaces,
    pub IDebugSymbols3_iface: IDebugSymbols3,
    pub IDebugControl4_iface: IDebugControl4,
    pub IDebugAdvanced3_iface: IDebugAdvanced3,
    pub IDebugSystemObjects_iface: IDebugSystemObjects,
    pub refcount: LONG,
    pub engine_options: ULONG,
    pub targets: list, // struct list targets
    pub event_callbacks: *mut IDebugEventCallbacks,
}

pub type Pmodule_info = *mut module_info;
pub type Ptarget_process = *mut target_process;
pub type Pdebug_client = *mut debug_client;
unsafe extern "C" fn debug_client_get_target(
    mut debug_client: *mut debug_client,
) -> *mut target_process {
    if list_empty(core::ptr::addr_of_mut!((*debug_client).targets)) != 0 {
        return core::ptr::null_mut::<target_process>();
    }

    return LIST_ENTRY!(
        list_head(core::ptr::addr_of_mut!((*debug_client).targets)),
        target_process,
        entry,
    );
}

unsafe extern "C" fn debug_target_return_string(
    str: *const ::core::ffi::c_char,
    buffer: *mut ::core::ffi::c_char,
    buffer_size: ::core::ffi::c_uint,
    size: *mut ULONG,
) -> HRESULT {
    let mut len: ::core::ffi::c_uint = strlen(str) as ::core::ffi::c_uint;
    let mut dst_len: ::core::ffi::c_uint = 0;

    if !size.is_null() {
        *size = len.wrapping_add(1 as ::core::ffi::c_uint) as ULONG;
    }

    if !buffer.is_null() && buffer_size != 0 {
        dst_len = min!(
            len,
            buffer_size.wrapping_sub(1 as ::core::ffi::c_uint),
        );
        if dst_len != 0 {
            memcpy(
                buffer as *mut ::core::ffi::c_void,
                str as *const ::core::ffi::c_void,
                dst_len as size_t,
            );
        }
        *buffer.offset(dst_len as isize) = 0 as ::core::ffi::c_char;
    }

    return if len < buffer_size {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn debug_target_get_module_machine(target: *mut target_process, module: HMODULE) -> WORD {
    let mut dos: IMAGE_DOS_HEADER = core::mem::zeroed();
    let mut machine: WORD = 0;

    ReadProcessMemory(
        (*target).handle,
        module as LPCVOID,
        core::ptr::addr_of_mut!(dos) as LPVOID,
        core::mem::size_of::<IMAGE_DOS_HEADER>() as SIZE_T,
        core::ptr::null_mut(),
    );
    if dos.e_magic == (IMAGE_DOS_SIGNATURE as u16) {
        ReadProcessMemory(
            (*target).handle,
            (module as *const core::ffi::c_char)
                .offset(dos.e_lfanew as isize + 4 as isize) as LPCVOID,
            core::ptr::addr_of_mut!(machine) as LPVOID,
            core::mem::size_of::<WORD>() as SIZE_T,
            core::ptr::null_mut(),
        );
    }

    return machine;
}

unsafe extern "C" fn debug_target_get_module_timestamp(target: *mut target_process, module: HMODULE) -> DWORD {
    let mut dos: IMAGE_DOS_HEADER = core::mem::zeroed();
    let mut timestamp: DWORD = 0;

    ReadProcessMemory(
        (*target).handle,
        module as LPCVOID,
        core::ptr::addr_of_mut!(dos) as LPVOID,
        core::mem::size_of::<IMAGE_DOS_HEADER>() as SIZE_T,
        core::ptr::null_mut::<ULONG_PTR>(),
    );
    if dos.e_magic as ::core::ffi::c_int == (IMAGE_DOS_SIGNATURE as i32) {
        ReadProcessMemory(
            (*target).handle,
            (module as *const ::core::ffi::c_char)
                .offset(dos.e_lfanew as isize)
                .offset(4 as isize)
                .offset(FIELD_OFFSET!(IMAGE_FILE_HEADER, TimeDateStamp) as isize) as LPCVOID,
            core::ptr::addr_of_mut!(timestamp) as LPVOID,
            core::mem::size_of::<DWORD>() as SIZE_T,
            core::ptr::null_mut::<ULONG_PTR>(),
        );
    }

    return timestamp;
}

unsafe extern "C" fn debug_target_init_modules_info(target: *mut target_process) -> HRESULT {
    let mut i: u32 = 0;
    let mut count: u32 = 0;
    let mut modules: *mut HMODULE = core::ptr::null_mut();
    let mut info: MODULEINFO = core::mem::zeroed();
    let mut needed: DWORD = 0;
    let mut wow64: BOOL = 0;
    let mut filter: DWORD = LIST_MODULES_DEFAULT as DWORD;
    let _ = filter;
    let _ = wow64;

    if (*target).modules.initialized != 0 {
        return S_OK;
    }

    if (*target).handle.is_null() {
        return E_UNEXPECTED;
    }

    if core::mem::size_of::<*mut core::ffi::c_void>() > core::mem::size_of::<core::ffi::c_int>()
        && IsWow64Process((*target).handle, core::ptr::addr_of_mut!(wow64)) != 0
        && wow64 != 0
    {
        filter = LIST_MODULES_32BIT as DWORD;
    }

    needed = 0 as DWORD;
    EnumProcessModulesEx!(
        (*target).handle,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::addr_of_mut!(needed),
        filter,
    );
    if needed == 0 {
        return E_FAIL;
    }

    count = ((needed as usize) / core::mem::size_of::<HMODULE>()) as u32;

    modules = calloc(
        (count as size_t) as _,
        (core::mem::size_of::<HMODULE>() as size_t) as _,
    ) as *mut HMODULE;
    if modules.is_null() {
        return E_OUTOFMEMORY;
    }

    (*target).modules.info = calloc(
        (count as size_t) as _,
        (core::mem::size_of::<module_info>() as size_t) as _,
    ) as *mut module_info;
    if (*target).modules.info.is_null() {
        free(modules as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    if EnumProcessModulesEx!(
        (*target).handle,
        modules,
        (count as usize).wrapping_mul(core::mem::size_of::<HMODULE>()) as DWORD,
        core::ptr::addr_of_mut!(needed),
        filter,
    ) != 0
    {
        i = 0 as u32;
        while i < count {
            if GetModuleInformation(
                (*target).handle,
                *modules.offset(i as isize),
                core::ptr::addr_of_mut!(info),
                core::mem::size_of::<MODULEINFO>() as DWORD,
            ) == 0
            {
                WARN!(
                    "Failed to get module information, error %ld.\n",
                    GetLastError()
                );
            } else {
                (*(*target).modules.info.offset(i as isize)).params.Base =
                    info.lpBaseOfDll as ULONG_PTR as ULONG64;
                (*(*target).modules.info.offset(i as isize)).params.Size =
                    info.SizeOfImage as ULONG;
                (*(*target).modules.info.offset(i as isize)).params.TimeDateStamp =
                    debug_target_get_module_timestamp(target, *modules.offset(i as isize)) as ULONG;

                GetModuleFileNameExA(
                    (*target).handle,
                    *modules.offset(i as isize),
                    core::ptr::addr_of_mut!((*(*target).modules.info.offset(i as isize)).image_name)
                        as LPSTR,
                    ARRAY_SIZE!((*(*target).modules.info.offset(i as isize)).image_name) as DWORD,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    (*target).cpu_type = debug_target_get_module_machine(
        target,
        *modules.offset(0 as isize),
    ) as ULONG;

    free(modules as *mut core::ffi::c_void);

    (*target).modules.loaded = count;
    (*target).modules.unloaded = 0 as u32; /* FIXME */

    (*target).modules.initialized = TRUE as BOOL;

    return S_OK;
}

unsafe extern "C" fn debug_target_get_module_info(target: *mut target_process, i: ::core::ffi::c_uint) -> *const module_info {
    if (debug_target_init_modules_info(target)) < 0 {
        return core::ptr::null::<module_info>();
    }

    if i >= (*target).modules.loaded {
        return core::ptr::null::<module_info>();
    }

    return (*target).modules.info.add(i as usize) as *const module_info;
}

unsafe extern "C" fn debug_target_get_module_info_by_base(target: *mut target_process, base: ULONG64) -> *const module_info {
    let mut i: ::core::ffi::c_uint;

    if (debug_target_init_modules_info(target) < 0 as HRESULT) {
        return core::ptr::null::<module_info>();
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*target).modules.loaded {
        if (*(*target).modules.info.add(i as usize)).params.Base == base {
            return (*target).modules.info.add(i as usize) as *const module_info;
        }
        i += 1;
    }

    return core::ptr::null::<module_info>();
}

unsafe extern "C" fn debug_client_detach_target(target: *mut target_process) {
    let mut status: NTSTATUS = 0;

    if (*target).handle.is_null() {
        return;
    }

    if ((*target).attach_flags & DEBUG_ATTACH_NONINVASIVE) != 0 {
        let resume: BOOL = (((*target).attach_flags & DEBUG_ATTACH_NONINVASIVE_NO_SUSPEND) == 0) as i32;

        if resume != 0 {
            status = NtResumeProcess((*target).handle);
            if status != 0 {
                WARN!("Failed to resume process, status %#lx.\n", status);
            }
        }
    }

    CloseHandle((*target).handle);
    (*target).handle = core::ptr::null_mut();
}

unsafe extern "C" fn impl_from_IDebugClient(iface: *mut IDebugClient7) -> *mut debug_client {
    return CONTAINING_RECORD!(iface, debug_client, IDebugClient_iface);
}

unsafe extern "C" fn impl_from_IDebugDataSpaces(iface: *mut IDebugDataSpaces) -> *mut debug_client {
    return CONTAINING_RECORD!(iface, debug_client, IDebugDataSpaces_iface);
}

unsafe extern "C" fn impl_from_IDebugSymbols3(iface: *mut IDebugSymbols3) -> *mut debug_client {
    return (iface as *mut u8).sub(core::mem::offset_of!(debug_client, IDebugSymbols3_iface)) as *mut debug_client;
}

unsafe extern "C" fn impl_from_IDebugControl4(iface: *mut IDebugControl4) -> *mut debug_client {
    return CONTAINING_RECORD!(iface, debug_client, IDebugControl4_iface);
}

unsafe extern "C" fn impl_from_IDebugAdvanced3(iface: *mut IDebugAdvanced3) -> *mut debug_client {
    return CONTAINING_RECORD!(iface, debug_client, IDebugAdvanced3_iface);
}

unsafe extern "C" fn impl_from_IDebugSystemObjects(mut iface: *mut IDebugSystemObjects) -> *mut debug_client {
    return (iface as ULONG_PTR).wrapping_sub(core::mem::offset_of!(debug_client, IDebugSystemObjects_iface)) as *mut debug_client;
}
unsafe extern "system" fn debugclient_QueryInterface(iface: *mut IDebugClient7, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugClient(iface);

    if IsEqualIID!(riid, &raw const IID_IDebugClient) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient2) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient3) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient4) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient5) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient6) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugClient7) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDebugDataSpaces) != 0 {
        *obj = &raw mut (*debug_client).IDebugDataSpaces_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDebugSymbols) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugSymbols2) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugSymbols3) != 0
    {
        *obj = &raw mut (*debug_client).IDebugSymbols3_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDebugControl4) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugControl3) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugControl2) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugControl) != 0
    {
        *obj = &raw mut (*debug_client).IDebugControl4_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDebugAdvanced3) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugAdvanced2) != 0
        || IsEqualIID!(riid, &raw const IID_IDebugAdvanced) != 0
    {
        *obj = &raw mut (*debug_client).IDebugAdvanced3_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDebugSystemObjects) != 0 {
        *obj = &raw mut (*debug_client).IDebugSystemObjects_iface as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn debugclient_AddRef(iface: *mut IDebugClient7) -> ULONG {
    let mut debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*debug_client).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "C" fn debug_target_free(target: *mut target_process) {
    free((*target).modules.info as *mut core::ffi::c_void);
    free(target as *mut core::ffi::c_void);
}

unsafe extern "system" fn debugclient_Release(iface: *mut IDebugClient7) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*debug_client).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    let mut cur: *mut target_process = core::ptr::null_mut::<target_process>();
    let mut cur2: *mut target_process = core::ptr::null_mut::<target_process>();

    WINE_TRACE!("%p, refcount %lu.\n", debug_client, refcount);

    if refcount == 0 {
        cur = ((*debug_client).targets.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(target_process, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut target_process;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(target_process, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut target_process;
        while core::ptr::addr_of_mut!((*cur).entry)
            != core::ptr::addr_of_mut!((*debug_client).targets)
        {
            debug_client_detach_target(cur);
            list_remove(core::ptr::addr_of_mut!((*cur).entry));
            debug_target_free(cur);
            cur = cur2;
            cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(target_process, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut target_process;
        }

        if !(*debug_client).event_callbacks.is_null() {
            ((*(*(*debug_client).event_callbacks).lpVtbl).Release)
                .unwrap_unchecked()((*debug_client).event_callbacks);
        }
        free(debug_client as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn debugclient_AttachKernel(
    iface: *mut IDebugClient7,
    flags: ULONG,
    options: *const i8,
) -> HRESULT {
    FIXME!("%p, %#lx, %s stub.\n", iface, flags, debugstr_a(options));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetKernelConnectionOptions(
    iface: *mut IDebugClient7,
    buffer: *mut i8,
    buffer_size: ULONG,
    options_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, options_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetKernelConnectionOptions(
    iface: *mut IDebugClient7,
    options: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(options));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_StartProcessServer(
    iface: *mut IDebugClient7,
    flags: ULONG,
    options: *const i8,
    reserved: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("%p, %#lx, %s, %p stub.\n", iface, flags, debugstr_a(options), reserved);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_ConnectProcessServer(
    iface: *mut IDebugClient7,
    remote_options: *const i8,
    server: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_a(remote_options), server);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_DisconnectProcessServer(
    iface: *mut IDebugClient7,
    server: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, wine_dbgstr_longlong(server));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetRunningProcessSystemIds(
    iface: *mut IDebugClient7,
    server: ULONG64,
    ids: *mut ULONG,
    count: ULONG,
    actual_count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(server), ids, count, actual_count);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetRunningProcessSystemIdByExecutableName(
    iface: *mut IDebugClient7,
    server: ULONG64,
    exe_name: *const i8,
    flags: ULONG,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx, %p stub.\n", iface, wine_dbgstr_longlong(server), debugstr_a(exe_name), flags, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetRunningProcessDescription(
    iface: *mut IDebugClient7,
    server: ULONG64,
    systemid: ULONG,
    flags: ULONG,
    exe_name: *mut i8,
    exe_name_size: ULONG,
    actual_exe_name_size: *mut ULONG,
    description: *mut i8,
    description_size: ULONG,
    actual_description_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %p, %lu, %p, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(server), systemid, flags, exe_name, exe_name_size, actual_exe_name_size, description, description_size, actual_description_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AttachProcess(iface: *mut IDebugClient7, server: ULONG64, pid: ULONG, flags: ULONG) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    let mut process: *mut target_process = core::ptr::null_mut::<target_process>();

    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        TRACE!(
            "%p, %s, %lu, %#lx.\n",
            iface,
            wine_dbgstr_longlong(server as ULONGLONG),
            pid,
            flags
        );
    }

    if server != 0 {
        if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            FIXME!("Remote debugging is not supported.\n");
        }
        return E_NOTIMPL;
    }

    process = calloc((1 as size_t) as _, (core::mem::size_of::<target_process>() as size_t) as _) as *mut target_process;
    if process.is_null() {
        return E_OUTOFMEMORY;
    }

    (*process).pid = pid as ::core::ffi::c_uint;
    (*process).attach_flags = flags as ::core::ffi::c_uint;

    list_add_head(&raw mut (*debug_client).targets, &raw mut (*process).entry);

    return S_OK;
}
unsafe extern "system" fn debugclient_CreateProcess(
    iface: *mut IDebugClient7,
    server: ULONG64,
    cmdline: *mut i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx stub.\n", iface, wine_dbgstr_longlong(server), debugstr_a(cmdline), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcessAndAttach(
    iface: *mut IDebugClient7,
    server: ULONG64,
    cmdline: *mut i8,
    create_flags: ULONG,
    pid: ULONG,
    attach_flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx, %lu, %#lx stub.\n", iface, wine_dbgstr_longlong(server), debugstr_a(cmdline), create_flags, pid, attach_flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetProcessOptions(
    iface: *mut IDebugClient7,
    options: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AddProcessOptions(
    iface: *mut IDebugClient7,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_RemoveProcessOptions(
    iface: *mut IDebugClient7,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetProcessOptions(
    iface: *mut IDebugClient7,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OpenDumpFile(
    iface: *mut IDebugClient7,
    filename: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(filename));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_WriteDumpFile(
    iface: *mut IDebugClient7,
    filename: *const i8,
    qualifier: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu stub.\n", iface, debugstr_a(filename), qualifier);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_ConnectSession(
    iface: *mut IDebugClient7,
    flags: ULONG,
    history_limit: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx, %lu stub.\n", iface, flags, history_limit);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_StartServer(
    iface: *mut IDebugClient7,
    options: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(options));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OutputServers(
    iface: *mut IDebugClient7,
    output_control: ULONG,
    machine: *const i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx stub.\n", iface, output_control, debugstr_a(machine), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_TerminateProcesses(
    iface: *mut IDebugClient7,
) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_DetachProcesses(mut iface: *mut IDebugClient7) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    let mut target: *mut target_process = ::core::ptr::null_mut::<target_process>();
    WINE_TRACE!("%p.\n", iface);
    target = ((*debug_client).targets.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(target_process, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut target_process;
    while &raw mut (*target).entry != &raw mut (*debug_client).targets {
        debug_client_detach_target(target);
        target = ((*target).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(target_process, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut target_process;
    }
    return S_OK;
}
unsafe extern "system" fn debugclient_EndSession(
    iface: *mut IDebugClient7,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetExitCode(
    iface: *mut IDebugClient7,
    code: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, code);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_DispatchCallbacks(
    iface: *mut IDebugClient7,
    timeout: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_ExitDispatch(
    iface: *mut IDebugClient7,
    client: *mut IDebugClient,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, client);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateClient(
    iface: *mut IDebugClient7,
    client: *mut *mut IDebugClient,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, client);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetInputCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut *mut IDebugInputCallbacks,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetInputCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugInputCallbacks,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut *mut IDebugOutputCallbacks,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugOutputCallbacks,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputMask(
    iface: *mut IDebugClient7,
    mask: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputMask(
    iface: *mut IDebugClient7,
    mask: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOtherOutputMask(
    iface: *mut IDebugClient7,
    client: *mut IDebugClient,
    mask: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p stub.\n", iface, client, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOtherOutputMask(
    iface: *mut IDebugClient7,
    client: *mut IDebugClient,
    mask: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %#lx stub.\n", iface, client, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputWidth(
    iface: *mut IDebugClient7,
    columns: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, columns);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputWidth(
    iface: *mut IDebugClient7,
    columns: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, columns);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputLinePrefix(
    iface: *mut IDebugClient7,
    buffer: *mut i8,
    buffer_size: ULONG,
    prefix_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, prefix_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputLinePrefix(
    iface: *mut IDebugClient7,
    prefix: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(prefix));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetIdentity(
    iface: *mut IDebugClient7,
    buffer: *mut i8,
    buffer_size: ULONG,
    identity_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, identity_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OutputIdentity(
    iface: *mut IDebugClient7,
    output_control: ULONG,
    flags: ULONG,
    format: *const i8,
) -> HRESULT {
    FIXME!("%p, %lu, %#lx, %s stub.\n", iface, output_control, flags, debugstr_a(format));
    E_NOTIMPL
}

unsafe extern "system" fn debugclient_GetEventCallbacks(
    mut iface: *mut IDebugClient7,
    mut callbacks: *mut *mut IDebugEventCallbacks,
) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    if !(*debug_client).event_callbacks.is_null() {
        *callbacks = (*debug_client).event_callbacks;
        (*(**callbacks).lpVtbl)
            .AddRef
            .unwrap_unchecked()(*callbacks);
    }
    return S_OK;
}
unsafe extern "system" fn debugclient_SetEventCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugEventCallbacks,
) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugClient(iface);
    WINE_TRACE!("%p, %p.\n", iface, callbacks);
    if !(*debug_client).event_callbacks.is_null() {
        ((*(*(*debug_client).event_callbacks).lpVtbl).Release)
            .unwrap_unchecked()((*debug_client).event_callbacks);
    }
    (*debug_client).event_callbacks = callbacks;
    if !(*debug_client).event_callbacks.is_null() {
        ((*(*(*debug_client).event_callbacks).lpVtbl).AddRef)
            .unwrap_unchecked()((*debug_client).event_callbacks);
    }
    return S_OK;
}
unsafe extern "system" fn debugclient_FlushCallbacks(iface: *mut IDebugClient7) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_WriteDumpFile2(
    iface: *mut IDebugClient7,
    dumpfile: *const i8,
    qualifier: ULONG,
    flags: ULONG,
    comment: *const i8,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %s.\n", iface, debugstr_a(dumpfile), qualifier, flags, debugstr_a(comment));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AddDumpInformationFile(
    iface: *mut IDebugClient7,
    infofile: *const i8,
    r#type: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu.\n", iface, debugstr_a(infofile), r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_EndProcessServer(
    iface: *mut IDebugClient7,
    server: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, wine_dbgstr_longlong(server));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_WaitForProcessServerEnd(
    iface: *mut IDebugClient7,
    timeout: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu.\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_IsKernelDebuggerEnabled(
    iface: *mut IDebugClient7,
) -> HRESULT {
    FIXME!("%p.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_TerminateCurrentProcess(
    iface: *mut IDebugClient7,
) -> HRESULT {
    FIXME!("%p.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_DetachCurrentProcess(
    iface: *mut IDebugClient7,
) -> HRESULT {
    FIXME!("%p.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AbandonCurrentProcess(
    iface: *mut IDebugClient7,
) -> HRESULT {
    FIXME!("%p.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetRunningProcessSystemIdByExecutableNameWide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    exename: *const WCHAR,
    flags: ULONG,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx, %p.\n", iface, wine_dbgstr_longlong(server), debugstr_w(exename), flags, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetRunningProcessDescriptionWide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    id: ULONG,
    flags: ULONG,
    exename: *mut WCHAR,
    size: ULONG,
    actualsize: *mut ULONG,
    description: *mut WCHAR,
    desc_size: ULONG,
    actual_desc_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %s, %lu, %p, %s, %lu, %p.\n", iface, wine_dbgstr_longlong(server), id, flags, debugstr_w(exename), size, actualsize, debugstr_w(description), desc_size, actual_desc_size );
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcessWide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    commandline: *mut WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx.\n", iface, wine_dbgstr_longlong(server), debugstr_w(commandline), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcessAndAttachWide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    commandline: *mut WCHAR,
    flags: ULONG,
    processid: ULONG,
    attachflags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx, %lu, %#lx.\n", iface, wine_dbgstr_longlong(server), debugstr_w(commandline), flags, processid, attachflags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OpenDumpFileWide(
    iface: *mut IDebugClient7,
    filename: *const WCHAR,
    handle: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %s.\n", iface, debugstr_w(filename), wine_dbgstr_longlong(handle));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_WriteDumpFileWide(
    iface: *mut IDebugClient7,
    filename: *const WCHAR,
    handle: ULONG64,
    qualifier: ULONG,
    flags: ULONG,
    comment: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu, %#lx, %s.\n", iface, debugstr_w(filename), wine_dbgstr_longlong(handle), qualifier, flags, debugstr_w(comment));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AddDumpInformationFileWide(
    iface: *mut IDebugClient7,
    filename: *const WCHAR,
    handle: ULONG64,
    r#type: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu.\n", iface, debugstr_w(filename), wine_dbgstr_longlong(handle), r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetNumberDumpFiles(
    iface: *mut IDebugClient7,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetDumpFile(
    iface: *mut IDebugClient7,
    index: ULONG,
    buffer: *mut i8,
    buf_size: ULONG,
    name_size: *mut ULONG,
    handle: *mut ULONG64,
    r#type: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %p.\n", iface, index, buffer, buf_size, name_size, handle, r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetDumpFileWide(
    iface: *mut IDebugClient7,
    index: ULONG,
    buffer: *mut WCHAR,
    buf_size: ULONG,
    name_size: *mut ULONG,
    handle: *mut ULONG64,
    r#type: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %p.\n", iface, index, buffer, buf_size, name_size, handle, r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_AttachKernelWide(
    iface: *mut IDebugClient7,
    flags: ULONG,
    options: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %#lx, %s.\n", iface, flags, debugstr_w(options));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetKernelConnectionOptionsWide(
    iface: *mut IDebugClient7,
    buffer: *mut WCHAR,
    buf_size: ULONG,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p.\n", iface, buffer, buf_size, size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetKernelConnectionOptionsWide(
    iface: *mut IDebugClient7,
    options: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_StartProcessServerWide(
    iface: *mut IDebugClient7,
    flags: ULONG,
    options: *const WCHAR,
    reserved: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("%p, %#lx, %s, %p.\n", iface, flags, debugstr_w(options), reserved);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_ConnectProcessServerWide(
    iface: *mut IDebugClient7,
    options: *const WCHAR,
    server: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p.\n", iface, debugstr_w(options), server);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_StartServerWide(
    iface: *mut IDebugClient7,
    options: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_w(options));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OutputServersWide(
    iface: *mut IDebugClient7,
    control: ULONG,
    machine: *const WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx.\n", iface, control, debugstr_w(machine), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputCallbacksWide(
    iface: *mut IDebugClient7,
    callbacks: *mut *mut IDebugOutputCallbacksWide,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputCallbacksWide(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugOutputCallbacksWide,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetOutputLinePrefixWide(
    iface: *mut IDebugClient7,
    buffer: *mut WCHAR,
    buf_size: ULONG,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p.\n", iface, buffer, buf_size, size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetOutputLinePrefixWide(
    iface: *mut IDebugClient7,
    prefix: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_w(prefix));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetIdentityWide(
    iface: *mut IDebugClient7,
    buffer: *mut WCHAR,
    buf_size: ULONG,
    identity: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p.\n", iface, buffer, buf_size, identity);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_OutputIdentityWide(
    iface: *mut IDebugClient7,
    control: ULONG,
    flags: ULONG,
    format: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %ld, %#lx, %s.\n", iface, control, flags, debugstr_w(format));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetEventCallbacksWide(
    iface: *mut IDebugClient7,
    callbacks: *mut *mut IDebugEventCallbacksWide,
) -> HRESULT {
    FIXME!("%p, %p .\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetEventCallbacksWide(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugEventCallbacksWide,
) -> HRESULT {
    FIXME!("%p .\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcess2(
    iface: *mut IDebugClient7,
    server: ULONG64,
    command: *mut i8,
    options: *mut core::ffi::c_void,
    buf_size: ULONG,
    initial: *const i8,
    environment: *const i8,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p, %ld, %s, %s.\n", iface, wine_dbgstr_longlong(server), debugstr_a(command), options, buf_size, debugstr_a(initial), debugstr_a(environment));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcess2Wide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    command: *mut WCHAR,
    options: *mut core::ffi::c_void,
    size: ULONG,
    initial: *const WCHAR,
    environment: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p, %ld, %s, %s.\n", iface, wine_dbgstr_longlong(server), debugstr_w(command), options, size, debugstr_w(initial), debugstr_w(environment));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcessAndAttach2(
    iface: *mut IDebugClient7,
    server: ULONG64,
    command: *mut i8,
    options: *mut core::ffi::c_void,
    buf_size: ULONG,
    initial: *const i8,
    environment: *const i8,
    processid: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p, %ld, %s, %s, %ld, %#lx.\n", iface, wine_dbgstr_longlong(server), debugstr_a(command), options, buf_size, debugstr_a(initial), debugstr_a(environment), processid, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_CreateProcessAndAttach2Wide(
    iface: *mut IDebugClient7,
    server: ULONG64,
    command: *mut WCHAR,
    buffer: *mut core::ffi::c_void,
    buf_size: ULONG,
    initial: *const WCHAR,
    environment: *const WCHAR,
    processid: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p %s, %s, %p, %ld, %s, %s, %ld, %#lx.\n", iface, wine_dbgstr_longlong(server), debugstr_w(command), buffer, buf_size, debugstr_w(initial), debugstr_w(environment), processid, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_PushOutputLinePrefix(
    iface: *mut IDebugClient7,
    prefix: *const i8,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_PushOutputLinePrefixWide(
    iface: *mut IDebugClient7,
    prefix: *const WCHAR,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_PopOutputLinePrefix(
    iface: *mut IDebugClient7,
    handle: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, wine_dbgstr_longlong(handle));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetNumberInputCallbacks(
    iface: *mut IDebugClient7,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetNumberOutputCallbacks(
    iface: *mut IDebugClient7,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetNumberEventCallbacks(
    iface: *mut IDebugClient7,
    flags: ULONG,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx, %p.\n", iface, flags, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetQuitLockString(
    iface: *mut IDebugClient7,
    buffer: *mut i8,
    buf_size: ULONG,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %ld, %p.\n", iface, debugstr_a(buffer), buf_size, size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetQuitLockString(
    iface: *mut IDebugClient7,
    string: *mut i8,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_a(string));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_GetQuitLockStringWide(
    iface: *mut IDebugClient7,
    buffer: *mut WCHAR,
    buf_size: ULONG,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %ld, %p.\n", iface, debugstr_w(buffer), buf_size, size);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetQuitLockStringWide(
    iface: *mut IDebugClient7,
    string: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_w(string));
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetEventContextCallbacks(
    iface: *mut IDebugClient7,
    callbacks: *mut IDebugEventContextCallbacks,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, callbacks);
    E_NOTIMPL
}
unsafe extern "system" fn debugclient_SetClientContext(
    iface: *mut IDebugClient7,
    context: *mut core::ffi::c_void,
    size: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %ld.\n", iface, context, size);
    E_NOTIMPL
}

unsafe extern "system" fn debugdataspaces_QueryInterface(iface: *mut IDebugDataSpaces, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugDataSpaces(iface);
    return IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
}
unsafe extern "system" fn debugdataspaces_AddRef(iface: *mut IDebugDataSpaces) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugDataSpaces(iface);
    return IUnknown_AddRef((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}

unsafe extern "system" fn debugdataspaces_Release(iface: *mut IDebugDataSpaces) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugDataSpaces(iface);
    return IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}

unsafe extern "system" fn debugdataspaces_ReadVirtual(iface: *mut IDebugDataSpaces, offset: ULONG64, buffer: *mut core::ffi::c_void, buffer_size: ULONG, read_len: *mut ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugDataSpaces(iface);
    static mut target: *mut target_process = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut length: SIZE_T = 0;

    TRACE!("%p, %s, %p, %lu, %p.\n", iface, wine_dbgstr_longlong(offset as ULONGLONG), buffer, buffer_size, read_len);

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    if ReadProcessMemory((*target).handle, offset as LPCVOID, buffer as LPVOID, buffer_size as SIZE_T, core::ptr::addr_of_mut!(length)) != 0
    {
        if !read_len.is_null() {
            *read_len = length as ULONG;
        }
    }
    else
    {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        WARN!("Failed to read process memory %#lx.\n", hr);
    }

    return hr;
}
unsafe extern "system" fn debugdataspaces_WriteVirtual(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_SearchVirtual(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    length: ULONG64,
    pattern: *mut core::ffi::c_void,
    pattern_size: ULONG,
    pattern_granularity: ULONG,
    ret_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p, %lu, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(length), pattern, pattern_size, pattern_granularity, ret_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadVirtualUncached(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WriteVirtualUncached(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadPointersVirtual(
    iface: *mut IDebugDataSpaces,
    count: ULONG,
    offset: ULONG64,
    pointers: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p stub.\n", iface, count, wine_dbgstr_longlong(offset), pointers);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WritePointersVirtual(
    iface: *mut IDebugDataSpaces,
    count: ULONG,
    offset: ULONG64,
    pointers: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p stub.\n", iface, count, wine_dbgstr_longlong(offset), pointers);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadPhysical(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WritePhysical(
    iface: *mut IDebugDataSpaces,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadControl(
    iface: *mut IDebugDataSpaces,
    processor: ULONG,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p, %lu, %p stub.\n", iface, processor, wine_dbgstr_longlong(offset), buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WriteControl(
    iface: *mut IDebugDataSpaces,
    processor: ULONG,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p, %lu, %p stub.\n", iface, processor, wine_dbgstr_longlong(offset), buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadIo(
    iface: *mut IDebugDataSpaces,
    r#type: ULONG,
    bus_number: ULONG,
    address_space: ULONG,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %lu, %s, %p, %lu, %p stub.\n", iface, r#type, bus_number, address_space, wine_dbgstr_longlong(offset), buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WriteIo(
    iface: *mut IDebugDataSpaces,
    r#type: ULONG,
    bus_number: ULONG,
    address_space: ULONG,
    offset: ULONG64,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %lu, %s, %p, %lu, %p stub.\n", iface, r#type, bus_number, address_space, wine_dbgstr_longlong(offset), buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadMsr(
    iface: *mut IDebugDataSpaces,
    msr: ULONG,
    value: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, msr, value);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WriteMsr(
    iface: *mut IDebugDataSpaces,
    msr: ULONG,
    value: ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, msr, wine_dbgstr_longlong(value));
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadBusData(
    iface: *mut IDebugDataSpaces,
    data_type: ULONG,
    bus_number: ULONG,
    slot_number: ULONG,
    offset: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %lu, %lu, %p, %lu, %p stub.\n", iface, data_type, bus_number, slot_number, offset, buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_WriteBusData(
    iface: *mut IDebugDataSpaces,
    data_type: ULONG,
    bus_number: ULONG,
    slot_number: ULONG,
    offset: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %lu, %lu, %p, %lu, %p stub.\n", iface, data_type, bus_number, slot_number, offset, buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_CheckLowMemory(
    iface: *mut IDebugDataSpaces,
) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadDebuggerData(
    iface: *mut IDebugDataSpaces,
    index: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    data_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, data_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugdataspaces_ReadProcessorSystemData(
    iface: *mut IDebugDataSpaces,
    processor: ULONG,
    index: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    data_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p, %lu, %p stub.\n", iface, processor, index, buffer, buffer_size, data_size);
    E_NOTIMPL
}

unsafe extern "system" fn debugsymbols_QueryInterface(iface: *mut IDebugSymbols3, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    return IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
}
unsafe extern "system" fn debugsymbols_AddRef(iface: *mut IDebugSymbols3) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    return IUnknown_AddRef((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}

unsafe extern "system" fn debugsymbols_Release(iface: *mut IDebugSymbols3) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    return IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugsymbols_GetSymbolOptions(
    iface: *mut IDebugSymbols3,
    options: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddSymbolOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_RemoveSymbolOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetSymbolOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNameByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    buffer: *mut i8,
    buffer_size: ULONG,
    name_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, name_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetOffsetByName(
    iface: *mut IDebugSymbols3,
    symbol: *const i8,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_a(symbol), offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNearNameByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    delta: LONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    name_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %ld, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), delta, buffer, buffer_size, name_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetLineByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    line: *mut ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), line, buffer, buffer_size, file_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetOffsetByLine(
    iface: *mut IDebugSymbols3,
    line: ULONG,
    file: *const i8,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p stub.\n", iface, line, debugstr_a(file), offset);
    E_NOTIMPL
}

unsafe extern "system" fn debugsymbols_GetNumberModules(iface: *mut IDebugSymbols3, loaded: *mut ULONG, unloaded: *mut ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    static mut target: *mut target_process = core::ptr::null_mut();
    let mut hr: HRESULT;

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    hr = debug_target_init_modules_info(target);
    if hr < 0 {
        return hr;
    }

    *loaded = (*target).modules.loaded;
    *unloaded = (*target).modules.unloaded;

    return S_OK;
}
unsafe extern "system" fn debugsymbols_GetModuleByIndex(iface: *mut IDebugSymbols3, index: ULONG, base: *mut ULONG64) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    let mut info: *const module_info = core::ptr::null();
    let mut target: *mut target_process = core::ptr::null_mut();
    TRACE!("%p, %lu, %p.\n", iface, index, base);
    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }
    info = debug_target_get_module_info(target, index);
    if info.is_null() {
        return E_INVALIDARG;
    }
    *base = (*info).params.Base;
    return S_OK;
}
unsafe extern "system" fn debugsymbols_GetModuleByModuleName(
    iface: *mut IDebugSymbols3,
    name: *const i8,
    start_index: ULONG,
    index: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %p stub.\n", iface, debugstr_a(name), start_index, index, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleByOffset(
    mut iface: *mut IDebugSymbols3,
    mut offset: ULONG64,
    mut start_index: ULONG,
    mut index: *mut ULONG,
    mut base: *mut ULONG64,
) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    static mut target: *mut target_process =
        ::core::ptr::null::<target_process>() as *mut target_process;
    let mut info: *const module_info = ::core::ptr::null::<module_info>();
    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }
    loop {
        info = debug_target_get_module_info(target, start_index as ::core::ffi::c_uint);
        if info.is_null() {
            break;
        }
        if offset >= (*info).params.Base
            && offset
                < (*info)
                    .params
                    .Base
                    .wrapping_add((*info).params.Size as ULONG64)
        {
            if !index.is_null() {
                *index = start_index;
            }
            if !base.is_null() {
                *base = (*info).params.Base;
            }
            return S_OK;
        }
        start_index = start_index.wrapping_add(1);
    }
    return E_INVALIDARG;
}
unsafe extern "system" fn debugsymbols_GetModuleNames(
    iface: *mut IDebugSymbols3,
    index: ULONG,
    base: ULONG64,
    image_name: *mut i8,
    image_name_buffer_size: ULONG,
    image_name_size: *mut ULONG,
    module_name: *mut i8,
    module_name_buffer_size: ULONG,
    module_name_size: *mut ULONG,
    loaded_image_name: *mut i8,
    loaded_image_name_buffer_size: ULONG,
    loaded_image_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p, %lu, %p, %p, %lu, %p, %p, %lu, %p stub.\n", iface, index, wine_dbgstr_longlong(base), image_name, image_name_buffer_size, image_name_size, module_name, module_name_buffer_size, module_name_size, loaded_image_name, loaded_image_name_buffer_size, loaded_image_size);
    E_NOTIMPL
}

unsafe extern "system" fn debugsymbols_GetModuleParameters(
    iface: *mut IDebugSymbols3,
    count: ULONG,
    bases: *mut ULONG64,
    start: ULONG,
    params: *mut DEBUG_MODULE_PARAMETERS,
) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    let mut info: *const module_info = core::ptr::null::<module_info>();
    let mut target: *mut target_process = core::ptr::null_mut::<target_process>();
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("%p, %lu, %p, %lu, %p.\n", iface, count, bases, start, params);

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    if !bases.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while (i as ULONG) < count {
            info = debug_target_get_module_info_by_base(target, *bases.offset(i as isize));
            if !info.is_null() {
                *params.offset(i as isize) = (*info).params;
            } else {
                memset(
                    params.offset(i as isize) as *mut DEBUG_MODULE_PARAMETERS
                        as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    core::mem::size_of::<DEBUG_MODULE_PARAMETERS>() as size_t,
                );
                (*params.offset(i as isize)).Base = DEBUG_INVALID_OFFSET;
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = start as ::core::ffi::c_uint;
        while (i as ULONG) < start.wrapping_add(count) {
            info = debug_target_get_module_info(target, i);
            if info.is_null() {
                return E_INVALIDARG;
            }
            *params.offset(i as isize) = (*info).params;
            i = i.wrapping_add(1);
        }
    }

    return S_OK;
}
unsafe extern "system" fn debugsymbols_GetSymbolModule(
    iface: *mut IDebugSymbols3,
    symbol: *const i8,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_a(symbol), base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeName(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    type_id: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(base), type_id, buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeId(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    name: *const i8,
    type_id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(base), debugstr_a(name), type_id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeSize(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    type_id: ULONG,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p stub.\n", iface, wine_dbgstr_longlong(base), type_id, size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldOffset(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    type_id: ULONG,
    field: *const i8,
    offset: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p stub.\n", iface, wine_dbgstr_longlong(base), type_id, debugstr_a(field), offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolTypeId(
    iface: *mut IDebugSymbols3,
    symbol: *const i8,
    type_id: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p stub.\n", iface, debugstr_a(symbol), type_id, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetOffsetTypeId(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    type_id: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), type_id, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_ReadTypedDataVirtual(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_WriteTypedDataVirtual(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_OutputTypedDataVirtual(
    iface: *mut IDebugSymbols3,
    output_control: ULONG,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx, %s, %s, %lu, %#lx stub.\n", iface, output_control, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_ReadTypedDataPhysical(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    read_len: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, buffer, buffer_size, read_len);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_WriteTypedDataPhysical(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, buffer, buffer_size, written);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_OutputTypedDataPhysical(
    iface: *mut IDebugSymbols3,
    output_control: ULONG,
    offset: ULONG64,
    base: ULONG64,
    type_id: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx, %s, %s, %lu, %#lx stub.\n", iface, output_control, wine_dbgstr_longlong(offset), wine_dbgstr_longlong(base), type_id, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetScope(
    iface: *mut IDebugSymbols3,
    instr_offset: *mut ULONG64,
    frame: *mut DEBUG_STACK_FRAME,
    scope_context: *mut core::ffi::c_void,
    scope_context_size: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %lu stub.\n", iface, instr_offset, frame, scope_context, scope_context_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetScope(
    iface: *mut IDebugSymbols3,
    instr_offset: ULONG64,
    frame: *mut DEBUG_STACK_FRAME,
    scope_context: *mut core::ffi::c_void,
    scope_context_size: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p, %lu stub.\n", iface, wine_dbgstr_longlong(instr_offset), frame, scope_context, scope_context_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_ResetScope(iface: *mut IDebugSymbols3) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetScopeSymbolGroup(
    iface: *mut IDebugSymbols3,
    flags: ULONG,
    update: *mut IDebugSymbolGroup,
    symbols: *mut *mut IDebugSymbolGroup,
) -> HRESULT {
    FIXME!("%p, %#lx, %p, %p stub.\n", iface, flags, update, symbols);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_CreateSymbolGroup(
    iface: *mut IDebugSymbols3,
    group: *mut *mut IDebugSymbolGroup,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, group);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_StartSymbolMatch(
    iface: *mut IDebugSymbols3,
    pattern: *const i8,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, pattern, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNextSymbolMatch(
    iface: *mut IDebugSymbols3,
    handle: ULONG64,
    buffer: *mut i8,
    buffer_size: ULONG,
    match_size: *mut ULONG,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(handle), buffer, buffer_size, match_size, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_EndSymbolMatch(
    iface: *mut IDebugSymbols3,
    handle: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, wine_dbgstr_longlong(handle));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_Reload(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolPath(
    iface: *mut IDebugSymbols3,
    buffer: *mut i8,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetSymbolPath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendSymbolPath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetImagePath(
    iface: *mut IDebugSymbols3,
    buffer: *mut i8,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetImagePath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendImagePath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourcePath(
    iface: *mut IDebugSymbols3,
    buffer: *mut i8,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourcePathElement(
    iface: *mut IDebugSymbols3,
    index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    element_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, element_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetSourcePath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendSourcePath(
    iface: *mut IDebugSymbols3,
    path: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_FindSourceFile(
    iface: *mut IDebugSymbols3,
    start: ULONG,
    file: *const i8,
    flags: ULONG,
    found_element: *mut ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    found_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p, %p, %lu, %p stub.\n", iface, start, debugstr_a(file), flags, found_element, buffer, buffer_size, found_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceFileLineOffsets(
    iface: *mut IDebugSymbols3,
    file: *const i8,
    buffer: *mut ULONG64,
    buffer_lines: ULONG,
    file_lines: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, debugstr_a(file), buffer, buffer_lines, file_lines);
    E_NOTIMPL
}

unsafe extern "system" fn debugsymbols_GetModuleVersionInformation(iface: *mut IDebugSymbols3, index: ULONG, base: ULONG64, item: *const ::core::ffi::c_char, buffer: *mut ::core::ffi::c_void, buffer_size: ULONG, info_size: *mut ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    let mut info: *const module_info = ::core::ptr::null();
    let mut target: *mut target_process = ::core::ptr::null_mut();
    let mut version_info: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;
    let mut handle: DWORD = 0;
    let mut size: UINT = 0;

    TRACE!("%p, %lu, %s, %s, %p, %lu, %p.\n", iface, index, wine_dbgstr_longlong(base as ULONGLONG), debugstr_a(item), buffer, buffer_size, info_size);

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    if index == DEBUG_ANY_ID as ULONG {
        info = debug_target_get_module_info_by_base(target, base);
    } else {
        info = debug_target_get_module_info(target, index as ::core::ffi::c_uint);
    }

    if info.is_null() {
        WARN!("Was unable to locate module.\n");
        return E_INVALIDARG;
    }

    size = GetFileVersionInfoSizeA(&raw const (*info).image_name as LPCSTR, &raw mut handle) as UINT;
    if size == 0 {
        return E_FAIL;
    }

    version_info = malloc(size as usize);
    if version_info.is_null() {
        return E_OUTOFMEMORY;
    }

    if GetFileVersionInfoA(&raw const (*info).image_name as LPCSTR, handle, size as DWORD, version_info as PVOID) != 0 {
        if VerQueryValueA(version_info as LPCVOID, item as LPCSTR, &raw mut ptr, &raw mut size) != 0 {
            if !info_size.is_null() {
                *info_size = size as ULONG;
            }

            if !buffer.is_null() && buffer_size != 0 {
                let mut dst_len: ::core::ffi::c_uint = min!(size as ULONG, buffer_size) as ::core::ffi::c_uint;
                if dst_len != 0 {
                    memcpy(buffer, ptr, dst_len as usize);
                }
            }

            hr = if !buffer.is_null() && buffer_size < size as ULONG { S_FALSE } else { S_OK };
        }
    }

    free(version_info);

    return hr;
}

unsafe extern "system" fn debugsymbols_GetModuleNameString(iface: *mut IDebugSymbols3, which: ULONG, index: ULONG, base: ULONG64, buffer: *mut core::ffi::c_char, buffer_size: ULONG, name_size: *mut ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugSymbols3(iface);
    let mut info: *const module_info = core::ptr::null();
    let mut target: *mut target_process = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    if index == DEBUG_ANY_ID {
        info = debug_target_get_module_info_by_base(target, base);
    } else {
        info = debug_target_get_module_info(target, index as core::ffi::c_uint);
    }

    if info.is_null() {
        WARN!("Was unable to locate module.\n");
        return E_INVALIDARG;
    }

    match which {
        DEBUG_MODNAME_IMAGE => {
            hr = debug_target_return_string(
                core::ptr::addr_of!((*info).image_name) as *const core::ffi::c_char,
                buffer,
                buffer_size as core::ffi::c_uint,
                name_size,
            );
        }
        DEBUG_MODNAME_MODULE | DEBUG_MODNAME_LOADED_IMAGE | DEBUG_MODNAME_SYMBOL_FILE | DEBUG_MODNAME_MAPPED_IMAGE => {
            FIXME!("Unsupported name info %ld.\n", which);
            return E_NOTIMPL;
        }
        _ => {
            WARN!("Unknown name info %ld.\n", which);
            return E_INVALIDARG;
        }
    }

    return hr;
}
unsafe extern "system" fn debugsymbols_GetConstantName(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    value: ULONG64,
    buffer: *mut i8,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, wine_dbgstr_longlong(value), buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldName(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    field_index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, field_index, buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeOptions(
    iface: *mut IDebugSymbols3,
    options: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddTypeOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_RemoveTypeOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetTypeOptions(
    iface: *mut IDebugSymbols3,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNameByOffsetWide(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), buffer, buffer_size, name_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetOffsetByNameWide(
    iface: *mut IDebugSymbols3,
    symbol: *const WCHAR,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_w(symbol), offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNearNameByOffsetWide(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    delta: LONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %ld, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), delta, buffer, buffer_size, name_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetLineByOffsetWide(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    line: *mut ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    displacement: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), line, buffer, buffer_size, file_size, displacement);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetOffsetByLineWide(
    iface: *mut IDebugSymbols3,
    line: ULONG,
    file: *const WCHAR,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %p stub.\n", iface, line, debugstr_w(file), offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleByModuleNameWide(
    iface: *mut IDebugSymbols3,
    name: *const WCHAR,
    start_index: ULONG,
    index: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %p stub.\n", iface, debugstr_w(name), start_index, index, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolModuleWide(
    iface: *mut IDebugSymbols3,
    symbol: *const WCHAR,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_w(symbol), base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeNameWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetTypeIdWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    name: *const WCHAR,
    type_id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(module), debugstr_w(name), type_id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldOffsetWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    field: *const WCHAR,
    offset: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, debugstr_w(field), offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolTypeIdWide(
    iface: *mut IDebugSymbols3,
    symbol: *const WCHAR,
    type_id: *mut ULONG,
    module: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %p stub.\n", iface, debugstr_w(symbol), type_id, module);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetScopeSymbolGroup2(
    iface: *mut IDebugSymbols3,
    flags: ULONG,
    update: PDEBUG_SYMBOL_GROUP2,
    symbols: *mut PDEBUG_SYMBOL_GROUP2,
) -> HRESULT {
    FIXME!("%p, %#lx, %p, %p stub.\n", iface, flags, update, symbols);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_CreateSymbolGroup2(
    iface: *mut IDebugSymbols3,
    group: *mut PDEBUG_SYMBOL_GROUP2,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, group);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_StartSymbolMatchWide(
    iface: *mut IDebugSymbols3,
    pattern: *const WCHAR,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_w(pattern), handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetNextSymbolMatchWide(
    iface: *mut IDebugSymbols3,
    handle: ULONG64,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    match_size: *mut ULONG,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(handle), buffer, buffer_size, match_size, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_ReloadWide(
    iface: *mut IDebugSymbols3,
    module: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(module));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolPathWide(
    iface: *mut IDebugSymbols3,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetSymbolPathWide(
    iface: *mut IDebugSymbols3,
    path: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendSymbolPathWide(
    iface: *mut IDebugSymbols3,
    addition: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(addition));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetImagePathWide(
    iface: *mut IDebugSymbols3,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetImagePathWide(
    iface: *mut IDebugSymbols3,
    path: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendImagePathWide(
    iface: *mut IDebugSymbols3,
    addition: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(addition));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourcePathWide(
    iface: *mut IDebugSymbols3,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    path_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, path_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourcePathElementWide(
    iface: *mut IDebugSymbols3,
    index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    element_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, element_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetSourcePathWide(
    iface: *mut IDebugSymbols3,
    path: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(path));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AppendSourcePathWide(
    iface: *mut IDebugSymbols3,
    addition: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(addition));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_FindSourceFileWide(
    iface: *mut IDebugSymbols3,
    start_element: ULONG,
    file: *const WCHAR,
    flags: ULONG,
    found_element: *mut ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    found_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p, %p, %lu, %p stub.\n", iface, start_element, debugstr_w(file), flags, found_element, buffer, buffer_size, found_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceFileLineOffsetsWide(
    iface: *mut IDebugSymbols3,
    file: *const WCHAR,
    buffer: *mut ULONG64,
    buffer_lines: ULONG,
    file_lines: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p, %lu, %p stub.\n", iface, debugstr_w(file), buffer, buffer_lines, file_lines);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleVersionInformationWide(
    iface: *mut IDebugSymbols3,
    index: ULONG,
    base: ULONG64,
    item: *const WCHAR,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    version_info_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %s, %p, %lu, %p stub.\n", iface, index, wine_dbgstr_longlong(base), debugstr_w(item), buffer, buffer_size, version_info_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleNameStringWide(
    iface: *mut IDebugSymbols3,
    which: ULONG,
    index: ULONG,
    base: ULONG64,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %s, %p, %lu, %p stub.\n", iface, which, index, wine_dbgstr_longlong(base), buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetConstantNameWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    value: ULONG64,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, wine_dbgstr_longlong(value), buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldNameWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    type_id: ULONG,
    field_index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %lu, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(module), type_id, field_index, buffer, buffer_size, name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_IsManagedModule(
    iface: *mut IDebugSymbols3,
    index: ULONG,
    base: ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, wine_dbgstr_longlong(base));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleByModuleName2(
    iface: *mut IDebugSymbols3,
    name: *const i8,
    start_index: ULONG,
    flags: ULONG,
    index: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %p, %p stub.\n", iface, debugstr_a(name), start_index, flags, index, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleByModuleName2Wide(
    iface: *mut IDebugSymbols3,
    name: *const WCHAR,
    start_index: ULONG,
    flags: ULONG,
    index: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %p, %p stub.\n", iface, debugstr_w(name), start_index, flags, index, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetModuleByOffset2(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    start_index: ULONG,
    flags: ULONG,
    index: *mut ULONG,
    base: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %#lx, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), start_index, flags, index, base);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddSyntheticModule(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    size: ULONG,
    image_path: *const i8,
    module_name: *const i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %s, %#lx stub.\n", iface, wine_dbgstr_longlong(base), size, debugstr_a(image_path), debugstr_a(module_name), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddSyntheticModuleWide(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    size: ULONG,
    image_path: *const WCHAR,
    module_name: *const WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %s, %#lx stub.\n", iface, wine_dbgstr_longlong(base), size, debugstr_w(image_path), debugstr_w(module_name), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_RemoveSyntheticModule(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, wine_dbgstr_longlong(base));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetCurrentScopeFrameIndex(
    iface: *mut IDebugSymbols3,
    index: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetScopeFrameByIndex(
    iface: *mut IDebugSymbols3,
    index: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetScopeFromJitDebugInfo(
    iface: *mut IDebugSymbols3,
    output_control: ULONG,
    info_offset: ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, output_control, wine_dbgstr_longlong(info_offset));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_SetScopeFromStoredEvent(
    iface: *mut IDebugSymbols3,
) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_OutputSymbolByOffset(
    iface: *mut IDebugSymbols3,
    output_control: ULONG,
    flags: ULONG,
    offset: ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %#lx, %s stub.\n", iface, output_control, flags, wine_dbgstr_longlong(offset));
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFunctionEntryByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    flags: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    needed_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), flags, buffer, buffer_size, needed_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldTypeAndOffset(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    container_type_id: ULONG,
    field: *const i8,
    field_type_id: *mut ULONG,
    offset: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p, %p stub.\n", iface, wine_dbgstr_longlong(module), container_type_id, debugstr_a(field), field_type_id, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetFieldTypeAndOffsetWide(
    iface: *mut IDebugSymbols3,
    module: ULONG64,
    container_type_id: ULONG,
    field: *const WCHAR,
    field_type_id: *mut ULONG,
    offset: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %p, %p stub.\n", iface, wine_dbgstr_longlong(module), container_type_id, debugstr_w(field), field_type_id, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddSyntheticSymbol(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    size: ULONG,
    name: *const i8,
    flags: ULONG,
    id: *mut DEBUG_MODULE_AND_ID,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %#lx, %p stub.\n", iface, wine_dbgstr_longlong(offset), size, debugstr_a(name), flags, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_AddSyntheticSymbolWide(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    size: ULONG,
    name: *const WCHAR,
    flags: ULONG,
    id: *mut DEBUG_MODULE_AND_ID,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %s, %#lx, %p stub.\n", iface, wine_dbgstr_longlong(offset), size, debugstr_w(name), flags, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_RemoveSyntheticSymbol(
    iface: *mut IDebugSymbols3,
    id: *mut DEBUG_MODULE_AND_ID,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntriesByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    flags: ULONG,
    ids: *mut DEBUG_MODULE_AND_ID,
    displacements: *mut LONG64,
    count: ULONG,
    entries: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), flags, ids, displacements, count, entries);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntriesByName(
    iface: *mut IDebugSymbols3,
    symbol: *const i8,
    flags: ULONG,
    ids: *mut DEBUG_MODULE_AND_ID,
    count: ULONG,
    entries: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, debugstr_a(symbol), flags, ids, count, entries);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntriesByNameWide(
    iface: *mut IDebugSymbols3,
    symbol: *const WCHAR,
    flags: ULONG,
    ids: *mut DEBUG_MODULE_AND_ID,
    count: ULONG,
    entries: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, debugstr_w(symbol), flags, ids, count, entries);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryByToken(
    iface: *mut IDebugSymbols3,
    base: ULONG64,
    token: ULONG,
    id: *mut DEBUG_MODULE_AND_ID,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(base), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryInformation(
    iface: *mut IDebugSymbols3,
    id: *mut DEBUG_MODULE_AND_ID,
    info: *mut DEBUG_SYMBOL_ENTRY,
) -> HRESULT {
    FIXME!("%p, %p, %p stub.\n", iface, id, info);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryString(
    iface: *mut IDebugSymbols3,
    id: *mut DEBUG_MODULE_AND_ID,
    which: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %p stub.\n", iface, id, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryStringWide(
    iface: *mut IDebugSymbols3,
    id: *mut DEBUG_MODULE_AND_ID,
    which: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %p stub.\n", iface, id, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryOffsetRegions(
    iface: *mut IDebugSymbols3,
    id: *mut DEBUG_MODULE_AND_ID,
    flags: ULONG,
    regions: *mut DEBUG_OFFSET_REGION,
    regions_count: ULONG,
    regions_avail: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %#lx, %p, %lu, %p stub.\n", iface, id, flags, regions, regions_count, regions_avail);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSymbolEntryBySymbolEntry(
    iface: *mut IDebugSymbols3,
    from_id: *mut DEBUG_MODULE_AND_ID,
    flags: ULONG,
    to_id: *mut DEBUG_MODULE_AND_ID,
) -> HRESULT {
    FIXME!("%p, %p, %#lx, %p stub.\n", iface, from_id, flags, to_id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntriesByOffset(
    iface: *mut IDebugSymbols3,
    offset: ULONG64,
    flags: ULONG,
    entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    count: ULONG,
    entries_avail: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(offset), flags, entries, count, entries_avail);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntriesByLine(
    iface: *mut IDebugSymbols3,
    line: ULONG,
    file: *const i8,
    flags: ULONG,
    entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    count: ULONG,
    entries_avail: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, debugstr_a(file), flags, entries, count, entries_avail);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntriesByLineWide(
    iface: *mut IDebugSymbols3,
    line: ULONG,
    file: *const WCHAR,
    flags: ULONG,
    entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    count: ULONG,
    entries_avail: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p stub.\n", iface, debugstr_w(file), flags, entries, count, entries_avail);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntryString(
    iface: *mut IDebugSymbols3,
    entry: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    which: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %p stub.\n", iface, entry, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntryStringWide(
    iface: *mut IDebugSymbols3,
    entry: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    which: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %p stub.\n", iface, entry, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntryOffsetRegions(
    iface: *mut IDebugSymbols3,
    entry: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    flags: ULONG,
    regions: *mut DEBUG_OFFSET_REGION,
    count: ULONG,
    regions_avail: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %#lx, %p, %lu, %p stub.\n", iface, entry, flags, regions, count, regions_avail);
    E_NOTIMPL
}
unsafe extern "system" fn debugsymbols_GetSourceEntryBySourceEntry(
    iface: *mut IDebugSymbols3,
    from_entry: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
    flags: ULONG,
    to_entry: *mut DEBUG_SYMBOL_SOURCE_ENTRY,
) -> HRESULT {
    FIXME!("%p, %p, %#lx, %p stub.\n", iface, from_entry, flags, to_entry);
    E_NOTIMPL
}

unsafe extern "system" fn debugcontrol_QueryInterface(iface: *mut IDebugControl4, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    return IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
}

unsafe extern "system" fn debugcontrol_AddRef(iface: *mut IDebugControl4) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    return IUnknown_AddRef((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}

unsafe extern "system" fn debugcontrol_Release(iface: *mut IDebugControl4) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    return IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugcontrol_GetInterrupt(iface: *mut IDebugControl4) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetInterrupt(
    iface: *mut IDebugControl4,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetInterruptTimeout(
    iface: *mut IDebugControl4,
    timeout: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetInterruptTimeout(
    iface: *mut IDebugControl4,
    timeout: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, timeout);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLogFile(
    iface: *mut IDebugControl4,
    buffer: *mut i8,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    append: *mut BOOL,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %p stub.\n", iface, buffer, buffer_size, file_size, append);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OpenLogFile(
    iface: *mut IDebugControl4,
    file: *const i8,
    append: BOOL,
) -> HRESULT {
    FIXME!("%p, %s, %d stub.\n", iface, debugstr_a(file), append);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_CloseLogFile(iface: *mut IDebugControl4) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLogMask(
    iface: *mut IDebugControl4,
    mask: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetLogMask(
    iface: *mut IDebugControl4,
    mask: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, mask);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_Input(
    iface: *mut IDebugControl4,
    buffer: *mut i8,
    buffer_size: ULONG,
    input_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, input_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ReturnInput(
    iface: *mut IDebugControl4,
    buffer: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(buffer));
    E_NOTIMPL
}

#[no_mangle]
unsafe extern "C" fn debugcontrol_Output_v(
    mut iface: *mut IDebugControl4,
    mut mask: ULONG,
    mut format: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("%p, %#lx, %s stub.\n", iface, mask, debugstr_a(format));
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_OutputVaList(
    iface: *mut IDebugControl4,
    mask: ULONG,
    format: *const i8,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %#lx, %s stub.\n", iface, mask, debugstr_a(format));
    E_NOTIMPL
}
#[no_mangle]
unsafe extern "C" fn debugcontrol_ControlledOutput_v(
    mut iface: *mut IDebugControl4,
    mut output_control: ULONG,
    mut mask: ULONG,
    mut format: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("%p, %lu, %#lx, %s stub.\n", iface, output_control, mask, debugstr_a(format));
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_ControlledOutputVaList(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    mask: ULONG,
    format: *const i8,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %lu, %#lx, %s stub.\n", iface, output_control, mask, debugstr_a(format));
    E_NOTIMPL
}

#[no_mangle]
unsafe extern "C" fn debugcontrol_OutputPrompt_v(
    mut iface: *mut IDebugControl4,
    mut output_control: ULONG,
    mut format: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("%p, %lu, %s stub.\n", iface, output_control, debugstr_a(format));
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_OutputPromptVaList(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    format: *const i8,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, output_control, debugstr_a(format));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetPromptText(
    iface: *mut IDebugControl4,
    buffer: *mut i8,
    buffer_size: ULONG,
    text_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, text_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputCurrentState(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %#lx stub.\n", iface, output_control, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputVersionInformation(
    iface: *mut IDebugControl4,
    output_control: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, output_control);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNotifyEventHandle(
    iface: *mut IDebugControl4,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetNotifyEventHandle(
    iface: *mut IDebugControl4,
    handle: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, wine_dbgstr_longlong(handle));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_Assemble(
    iface: *mut IDebugControl4,
    offset: ULONG64,
    code: *const i8,
    end_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), debugstr_a(code), end_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_Disassemble(
    iface: *mut IDebugControl4,
    offset: ULONG64,
    flags: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    disassm_size: *mut ULONG,
    end_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), flags, buffer, buffer_size, disassm_size, end_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetDisassembleEffectiveOffset(
    iface: *mut IDebugControl4,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputDisassembly(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    offset: ULONG64,
    flags: ULONG,
    end_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p stub.\n", iface, output_control, wine_dbgstr_longlong(offset), flags, end_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputDisassemblyLines(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    prev_lines: ULONG,
    total_lines: ULONG,
    offset: ULONG64,
    flags: ULONG,
    offset_line: *mut ULONG,
    start_offset: *mut ULONG64,
    end_offset: *mut ULONG64,
    line_offsets: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %lu, %s, %#lx, %p, %p, %p, %p stub.\n", iface, output_control, prev_lines, total_lines, wine_dbgstr_longlong(offset), flags, offset_line, start_offset, end_offset, line_offsets);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNearInstruction(
    iface: *mut IDebugControl4,
    offset: ULONG64,
    delta: LONG,
    instr_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %ld, %p stub.\n", iface, wine_dbgstr_longlong(offset), delta, instr_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetStackTrace(
    iface: *mut IDebugControl4,
    frame_offset: ULONG64,
    stack_offset: ULONG64,
    instr_offset: ULONG64,
    frames: *mut DEBUG_STACK_FRAME,
    frames_size: ULONG,
    frames_filled: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %s, %s, %p, %lu, %p stub.\n", iface, wine_dbgstr_longlong(frame_offset), wine_dbgstr_longlong(stack_offset), wine_dbgstr_longlong(instr_offset), frames, frames_size, frames_filled);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetReturnOffset(
    iface: *mut IDebugControl4,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputStackTrace(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    frames: *mut DEBUG_STACK_FRAME,
    frames_size: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %#lx stub.\n", iface, output_control, frames, frames_size, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetDebuggeeType(
    mut iface: *mut IDebugControl4,
    mut debug_class: *mut ULONG,
    mut qualifier: *mut ULONG,
) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    static mut target: *mut target_process =
        ::core::ptr::null::<target_process>() as *mut target_process;
    WINE_FIXME!("%p, %p, %p stub.\n", iface, debug_class, qualifier);
    *debug_class = DEBUG_CLASS_UNINITIALIZED as ULONG;
    *qualifier = 0 as ULONG;
    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }
    *debug_class = DEBUG_CLASS_USER_WINDOWS as ULONG;
    *qualifier = DEBUG_USER_WINDOWS_PROCESS as ULONG;
    return S_OK;
}
unsafe extern "system" fn debugcontrol_GetActualProcessorType(
    iface: *mut IDebugControl4,
    r#type: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExecutingProcessorType(iface: *mut IDebugControl4, type_0: *mut ULONG) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    static mut target: *mut target_process = core::ptr::null_mut();
    let mut hr: HRESULT;

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    hr = debug_target_init_modules_info(target);
    if hr < 0 {
        return hr;
    }

    *type_0 = (*target).cpu_type;

    return S_OK;
}
unsafe extern "system" fn debugcontrol_GetNumberPossibleExecutingProcessorTypes(
    iface: *mut IDebugControl4,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetPossibleExecutingProcessorTypes(
    iface: *mut IDebugControl4,
    start: ULONG,
    count: ULONG,
    types: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, start, count, types);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberProcessors(
    iface: *mut IDebugControl4,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSystemVersion(
    iface: *mut IDebugControl4,
    platform_id: *mut ULONG,
    major: *mut ULONG,
    minor: *mut ULONG,
    sp_string: *mut i8,
    sp_string_size: ULONG,
    sp_string_used: *mut ULONG,
    sp_number: *mut ULONG,
    build_string: *mut i8,
    build_string_size: ULONG,
    build_string_used: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %lu, %p, %p, %p, %lu, %p stub.\n", iface, platform_id, major, minor, sp_string, sp_string_size, sp_string_used, sp_number, build_string, build_string_size, build_string_used);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetPageSize(
    iface: *mut IDebugControl4,
    size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, size);
    E_NOTIMPL
}

unsafe extern "system" fn debugcontrol_IsPointer64Bit(iface: *mut IDebugControl4) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    static mut target: *mut target_process = core::ptr::null_mut();
    let mut hr: HRESULT;

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    hr = debug_target_init_modules_info(target);
    if hr < 0 {
        return hr;
    }

    let cpu_type = (*target).cpu_type;
    if cpu_type == IMAGE_FILE_MACHINE_I386 || cpu_type == IMAGE_FILE_MACHINE_ARMNT {
        hr = S_FALSE;
    } else if cpu_type == IMAGE_FILE_MACHINE_IA64
        || cpu_type == IMAGE_FILE_MACHINE_AMD64
        || cpu_type == IMAGE_FILE_MACHINE_ARM64
    {
        hr = S_OK;
    } else {
        FIXME!("Unexpected cpu type %#lx.\n", (*target).cpu_type);
        hr = E_UNEXPECTED;
    }

    return hr;
}
unsafe extern "system" fn debugcontrol_ReadBugCheckData(
    iface: *mut IDebugControl4,
    code: *mut ULONG,
    arg1: *mut ULONG64,
    arg2: *mut ULONG64,
    arg3: *mut ULONG64,
    arg4: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %p stub.\n", iface, code, arg1, arg2, arg3, arg4);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberSupportedProcessorTypes(
    iface: *mut IDebugControl4,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSupportedProcessorTypes(
    iface: *mut IDebugControl4,
    start: ULONG,
    count: ULONG,
    types: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, start, count, types);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetProcessorTypeNames(
    iface: *mut IDebugControl4,
    r#type: ULONG,
    full_name: *mut i8,
    full_name_buffer_size: ULONG,
    full_name_size: *mut ULONG,
    abbrev_name: *mut i8,
    abbrev_name_buffer_size: ULONG,
    abbrev_name_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, r#type, full_name, full_name_buffer_size, full_name_size, abbrev_name, abbrev_name_buffer_size, abbrev_name_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEffectiveProcessorType(
    iface: *mut IDebugControl4,
    r#type: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetEffectiveProcessorType(
    iface: *mut IDebugControl4,
    r#type: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, r#type);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExecutionStatus(
    iface: *mut IDebugControl4,
    status: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, status);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExecutionStatus(
    iface: *mut IDebugControl4,
    status: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, status);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetCodeLevel(
    iface: *mut IDebugControl4,
    level: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, level);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetCodeLevel(
    iface: *mut IDebugControl4,
    level: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, level);
    E_NOTIMPL
}

unsafe extern "system" fn debugcontrol_GetEngineOptions(iface: *mut IDebugControl4, options: *mut ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);

    *options = (*debug_client).engine_options;

    return S_OK;
}

unsafe extern "system" fn debugcontrol_AddEngineOptions(iface: *mut IDebugControl4, options: ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);

    if (options & !DEBUG_ENGOPT_ALL) != 0 {
        return E_INVALIDARG;
    }

    (*debug_client).engine_options |= options;

    return S_OK;
}
unsafe extern "system" fn debugcontrol_RemoveEngineOptions(iface: *mut IDebugControl4, options: ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);

    (*debug_client).engine_options &= !options;

    return S_OK;
}

unsafe extern "system" fn debugcontrol_SetEngineOptions(iface: *mut IDebugControl4, options: ULONG) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugControl4(iface);

    if (options & !DEBUG_ENGOPT_ALL) != 0 {
        return E_INVALIDARG;
    }

    (*debug_client).engine_options = options;

    return S_OK;
}
unsafe extern "system" fn debugcontrol_GetSystemErrorControl(
    iface: *mut IDebugControl4,
    output_level: *mut ULONG,
    break_level: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p stub.\n", iface, output_level, break_level);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetSystemErrorControl(
    iface: *mut IDebugControl4,
    output_level: ULONG,
    break_level: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu stub.\n", iface, output_level, break_level);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetTextMacro(
    iface: *mut IDebugControl4,
    slot: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    macro_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, slot, buffer, buffer_size, macro_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetTextMacro(
    iface: *mut IDebugControl4,
    slot: ULONG,
    r#macro: *const i8,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, slot, debugstr_a(r#macro));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetRadix(
    iface: *mut IDebugControl4,
    radix: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, radix);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetRadix(
    iface: *mut IDebugControl4,
    radix: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, radix);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_Evaluate(
    iface: *mut IDebugControl4,
    expression: *const i8,
    desired_type: ULONG,
    value: *mut DEBUG_VALUE,
    remainder_index: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %p stub.\n", iface, debugstr_a(expression), desired_type, value, remainder_index);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_CoerceValue(
    iface: *mut IDebugControl4,
    input: DEBUG_VALUE,
    output_type: ULONG,
    output: *mut DEBUG_VALUE,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, output_type, output);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_CoerceValues(
    iface: *mut IDebugControl4,
    count: ULONG,
    input: *mut DEBUG_VALUE,
    output_types: *mut ULONG,
    output: *mut DEBUG_VALUE,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %p, %p stub.\n", iface, count, input, output_types, output);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_Execute(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    command: *const i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx stub.\n", iface, output_control, debugstr_a(command), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ExecuteCommandFile(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    command_file: *const i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx stub.\n", iface, output_control, debugstr_a(command_file), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberBreakpoints(
    iface: *mut IDebugControl4,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetBreakpointByIndex(
    iface: *mut IDebugControl4,
    index: ULONG,
    bp: *mut *mut IDebugBreakpoint,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, index, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetBreakpointById(
    iface: *mut IDebugControl4,
    id: ULONG,
    bp: *mut *mut IDebugBreakpoint,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, id, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetBreakpointParameters(
    iface: *mut IDebugControl4,
    count: ULONG,
    ids: *mut ULONG,
    start: ULONG,
    parameters: *mut DEBUG_BREAKPOINT_PARAMETERS,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, count, ids, start, parameters);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AddBreakpoint(
    iface: *mut IDebugControl4,
    r#type: ULONG,
    desired_id: ULONG,
    bp: *mut *mut IDebugBreakpoint,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, r#type, desired_id, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_RemoveBreakpoint(
    iface: *mut IDebugControl4,
    bp: *mut IDebugBreakpoint,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AddExtension(
    iface: *mut IDebugControl4,
    path: *const i8,
    flags: ULONG,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p stub.\n", iface, debugstr_a(path), flags, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_RemoveExtension(
    iface: *mut IDebugControl4,
    handle: ULONG64,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, wine_dbgstr_longlong(handle));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExtensionByPath(
    iface: *mut IDebugControl4,
    path: *const i8,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_a(path), handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_CallExtension(
    iface: *mut IDebugControl4,
    handle: ULONG64,
    function: *const i8,
    args: *const i8,
) -> HRESULT {
    FIXME!("%p, %s, %s, %s stub.\n", iface, wine_dbgstr_longlong(handle), debugstr_a(function), debugstr_a(args));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExtensionFunction(
    iface: *mut IDebugControl4,
    handle: ULONG64,
    name: *const i8,
    function: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(handle), debugstr_a(name), function);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetWindbgExtensionApis32(
    iface: *mut IDebugControl4,
    api: PWINDBG_EXTENSION_APIS32,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, api);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetWindbgExtensionApis64(
    iface: *mut IDebugControl4,
    api: PWINDBG_EXTENSION_APIS64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, api);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberEventFilters(
    iface: *mut IDebugControl4,
    specific_events: *mut ULONG,
    specific_exceptions: *mut ULONG,
    arbitrary_exceptions: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p stub.\n", iface, specific_events, specific_exceptions, arbitrary_exceptions);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventFilterText(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    text_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, text_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventFilterCommand(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    command_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, command_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetEventFilterCommand(
    iface: *mut IDebugControl4,
    index: ULONG,
    command: *const i8,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_a(command));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSpecificFilterParameters(
    iface: *mut IDebugControl4,
    start: ULONG,
    count: ULONG,
    parameters: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, start, count, parameters);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetSpecificFilterParameters(
    iface: *mut IDebugControl4,
    start: ULONG,
    count: ULONG,
    parameters: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, start, count, parameters);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSpecificFilterArgument(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    argument_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, argument_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetSpecificFilterArgument(
    iface: *mut IDebugControl4,
    index: ULONG,
    argument: *const i8,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_a(argument));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExceptionFilterParameters(
    iface: *mut IDebugControl4,
    count: ULONG,
    codes: *mut ULONG,
    start: ULONG,
    parameters: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, count, codes, start, parameters);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExceptionFilterParameters(
    iface: *mut IDebugControl4,
    count: ULONG,
    parameters: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, count, parameters);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExceptionFilterSecondCommand(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    command_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, command_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExceptionFilterSecondCommand(
    iface: *mut IDebugControl4,
    index: ULONG,
    command: *const i8,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_a(command));
    E_NOTIMPL
}

unsafe extern "system" fn debugcontrol_WaitForEvent(iface: *mut IDebugControl4, flags: ULONG, timeout: ULONG) -> HRESULT {
    let mut debug_client: *mut debug_client = impl_from_IDebugControl4(iface);
    let mut target: *mut target_process = core::ptr::null_mut::<target_process>();

    TRACE!("%p, %#lx, %lu.\n", iface, flags, timeout);

    /* FIXME: only one target is used currently */

    target = debug_client_get_target(debug_client);
    if target.is_null() {
        return E_UNEXPECTED;
    }

    if ((*target).attach_flags & DEBUG_ATTACH_NONINVASIVE) != 0 {
        let mut suspend: BOOL = (((*target).attach_flags & DEBUG_ATTACH_NONINVASIVE_NO_SUSPEND) == 0) as BOOL;
        let mut access: DWORD = (PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_LIMITED_INFORMATION) as DWORD;
        let mut status: NTSTATUS = 0;

        if suspend != 0 {
            access |= PROCESS_SUSPEND_RESUME as DWORD;
        }

        (*target).handle = OpenProcess(access, (FALSE) as BOOL, (*target).pid as DWORD);
        if (*target).handle.is_null() {
            WARN!("Failed to get process handle for pid %#x.\n", (*target).pid);
            return E_UNEXPECTED;
        }

        if suspend != 0 {
            status = NtSuspendProcess((*target).handle);
            if status != 0 {
                WARN!("Failed to suspend a process, status %#lx.\n", status);
            }
        }

        return S_OK;
    } else {
        FIXME!("Unsupported attach flags %#x.\n", (*target).attach_flags);
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn debugcontrol_GetLastEventInformation(
    iface: *mut IDebugControl4,
    r#type: *mut ULONG,
    pid: *mut ULONG,
    tid: *mut ULONG,
    extra_info: *mut core::ffi::c_void,
    extra_info_size: ULONG,
    extra_info_used: *mut ULONG,
    description: *mut i8,
    desc_size: ULONG,
    desc_used: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %lu, %p, %p, %lu, %p stub.\n", iface, r#type, pid, tid, extra_info, extra_info_size, extra_info_used, description, desc_size, desc_used);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetCurrentTimeDate(
    iface: *mut IDebugControl4,
    timedate: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, timedate);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetCurrentSystemUpTime(
    iface: *mut IDebugControl4,
    uptime: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, uptime);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetDumpFormatFlags(
    iface: *mut IDebugControl4,
    flags: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberTextPlacements(
    iface: *mut IDebugControl4,
    count: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberTextReplacement(
    iface: *mut IDebugControl4,
    src_text: *const i8,
    index: ULONG,
    src_buffer: *mut i8,
    src_buffer_size: ULONG,
    src_size: *mut ULONG,
    dst_buffer: *mut i8,
    dst_buffer_size: ULONG,
    dst_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, debugstr_a(src_text), index, src_buffer, src_buffer_size, src_size, dst_buffer, dst_buffer_size, dst_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetTextReplacement(
    iface: *mut IDebugControl4,
    src_text: *const i8,
    dst_text: *const i8,
) -> HRESULT {
    FIXME!("%p, %s, %s stub.\n", iface, debugstr_a(src_text), debugstr_a(dst_text));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_RemoveTextReplacements(
    iface: *mut IDebugControl4,
) -> HRESULT {
    FIXME!("%p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputTextReplacements(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %#lx stub.\n", iface, output_control, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetAssemblyOptions(
    iface: *mut IDebugControl4,
    options: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AddAssemblyOptions(
    iface: *mut IDebugControl4,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_RemoveAssemblyOptions(
    iface: *mut IDebugControl4,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetAssemblyOptions(
    iface: *mut IDebugControl4,
    options: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExpressionSyntax(
    iface: *mut IDebugControl4,
    flags: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExpressionSyntax(
    iface: *mut IDebugControl4,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExpressionSyntaxByName(
    iface: *mut IDebugControl4,
    name: *const i8,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_a(name));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberExpressionSyntaxes(
    iface: *mut IDebugControl4,
    number: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, number);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExpressionSyntaxNames(
    iface: *mut IDebugControl4,
    index: ULONG,
    fullname: *mut i8,
    fullname_buffer_size: ULONG,
    fullname_size: *mut ULONG,
    abbrevname: *mut i8,
    abbrevname_buffer_size: ULONG,
    abbrevname_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, index, fullname, fullname_buffer_size, fullname_size, abbrevname, abbrevname_buffer_size, abbrevname_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetNumberEvents(
    iface: *mut IDebugControl4,
    events: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, events);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventIndexDescription(
    iface: *mut IDebugControl4,
    index: ULONG,
    which: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    desc_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p, %lu, %p stub.\n", iface, index, which, buffer, buffer_size, desc_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetCurrentEventIndex(
    iface: *mut IDebugControl4,
    index: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetNextEventIndex(
    iface: *mut IDebugControl4,
    relation: ULONG,
    value: ULONG,
    next_index: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, relation, value, next_index);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLogFileWide(
    iface: *mut IDebugControl4,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    append: *mut BOOL,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %p stub.\n", iface, buffer, buffer_size, file_size, append);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OpenLogFileWide(
    iface: *mut IDebugControl4,
    filename: *const WCHAR,
    append: BOOL,
) -> HRESULT {
    FIXME!("%p, %s, %d stub.\n", iface, debugstr_w(filename), append);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_InputWide(
    iface: *mut IDebugControl4,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    input_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, input_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ReturnInputWide(
    iface: *mut IDebugControl4,
    buffer: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, buffer);
    E_NOTIMPL
}

#[no_mangle]
unsafe extern "C" fn debugcontrol_OutputWide_v(iface: *mut IDebugControl4, mask: ULONG, format: *const WCHAR, ap_list: *mut ::core::ffi::c_void) -> HRESULT {
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_OutputVaListWide(
    iface: *mut IDebugControl4,
    mask: ULONG,
    format: *const WCHAR,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %lx, %s stub.\n", iface, mask, debugstr_w(format));
    E_NOTIMPL
}

#[no_mangle]
unsafe extern "C" fn debugcontrol_ControlledOutputWide_v(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    mask: ULONG,
    format: *const WCHAR,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!(
            "%p, %lx, %lx, %s stub.\n",
            iface,
            output_control,
            mask,
            debugstr_w(format)
        );
    }
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_ControlledOutputVaListWide(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    mask: ULONG,
    format: *const WCHAR,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %lx, %lx, %s stub.\n", iface, output_control, mask, debugstr_w(format));
    E_NOTIMPL
}

#[no_mangle]
unsafe extern "C" fn debugcontrol_OutputPromptWide_v(
    mut iface: *mut IDebugControl4,
    mut output_control: ULONG,
    mut format: *const WCHAR,
    ap_list: *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_FIXME!("%p, %lx, %s stub.\n", iface, output_control, debugstr_w(format));
    return E_NOTIMPL;
}


unsafe extern "system" fn debugcontrol_OutputPromptVaListWide(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    format: *const WCHAR,
    args: va_list,
) -> HRESULT {
    FIXME!("%p, %lx, %s stub.\n", iface, output_control, debugstr_w(format));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetPromptTextWide(
    iface: *mut IDebugControl4,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    text_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, text_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AssembleWide(
    iface: *mut IDebugControl4,
    offset: ULONG64,
    instr: *const WCHAR,
    end_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), debugstr_w(instr), end_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_DisassembleWide(
    iface: *mut IDebugControl4,
    offset: ULONG64,
    flags: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    size: *mut ULONG,
    end_offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p, %lu, %p, %p stub.\n", iface, wine_dbgstr_longlong(offset), flags, buffer, buffer_size, size, end_offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetProcessorTypeNamesWide(
    iface: *mut IDebugControl4,
    r#type: ULONG,
    fullname: *mut WCHAR,
    fullname_buffer_size: ULONG,
    fullname_size: *mut ULONG,
    abbrevname: *mut WCHAR,
    abbrevname_buffer_size: ULONG,
    abbrevname_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, r#type, fullname, fullname_buffer_size, fullname_size, abbrevname, abbrevname_buffer_size, abbrevname_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetTextMacroWide(
    iface: *mut IDebugControl4,
    slot: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    macro_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, slot, buffer, buffer_size, macro_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetTextMacroWide(
    iface: *mut IDebugControl4,
    slot: ULONG,
    r#macro: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, slot, debugstr_w(r#macro));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_EvaluateWide(
    iface: *mut IDebugControl4,
    expression: *const WCHAR,
    desired_type: ULONG,
    value: *mut DEBUG_VALUE,
    remainder_index: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %p stub.\n", iface, debugstr_w(expression), desired_type, value, remainder_index);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ExecuteWide(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    command: *const WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lx, %s, %lx stub.\n", iface, output_control, debugstr_w(command), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ExecuteCommandFileWide(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    commandfile: *const WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %lx, %s, %lx stub.\n", iface, output_control, debugstr_w(commandfile), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetBreakpointByIndex2(
    iface: *mut IDebugControl4,
    index: ULONG,
    bp: *mut PDEBUG_BREAKPOINT2,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, index, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetBreakpointById2(
    iface: *mut IDebugControl4,
    id: ULONG,
    bp: *mut PDEBUG_BREAKPOINT2,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, id, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AddBreakpoint2(
    iface: *mut IDebugControl4,
    r#type: ULONG,
    desired_id: ULONG,
    bp: *mut PDEBUG_BREAKPOINT2,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p stub.\n", iface, r#type, desired_id, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_RemoveBreakpoint2(
    iface: *mut IDebugControl4,
    bp: PDEBUG_BREAKPOINT2,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, bp);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_AddExtensionWide(
    iface: *mut IDebugControl4,
    path: *const WCHAR,
    flags: ULONG,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %#lx, %p stub.\n", iface, debugstr_w(path), flags, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExtensionByPathWide(
    iface: *mut IDebugControl4,
    path: *const WCHAR,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, debugstr_w(path), handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_CallExtensionWide(
    iface: *mut IDebugControl4,
    handle: ULONG64,
    function: *const WCHAR,
    arguments: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s, %s, %s stub.\n", iface, wine_dbgstr_longlong(handle), debugstr_w(function), debugstr_w(arguments));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExtensionFunctionWide(
    iface: *mut IDebugControl4,
    handle: ULONG64,
    function: *const WCHAR,
    func: *mut FARPROC,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p stub.\n", iface, wine_dbgstr_longlong(handle), debugstr_w(function), func);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventFilterTextWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    text_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, text_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventFilterCommandWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    command_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, command_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetEventFilterCommandWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    command: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_w(command));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSpecificFilterArgumentWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    argument_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, argument_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetSpecificFilterArgumentWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    argument: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_w(argument));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSpecificFilterSecondCommandWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    command_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, index, buffer, buffer_size, command_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetSpecificFilterSecondCommandWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    command: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %lu, %s stub.\n", iface, index, debugstr_w(command));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLastEventInformationWide(
    iface: *mut IDebugControl4,
    r#type: *mut ULONG,
    processid: *mut ULONG,
    threadid: *mut ULONG,
    extra_info: *mut core::ffi::c_void,
    extra_info_size: ULONG,
    extra_info_used: *mut ULONG,
    desc: *mut WCHAR,
    desc_size: ULONG,
    desc_used: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %lu, %p, %p, %lu, %p stub.\n", iface, r#type, processid, threadid, extra_info, extra_info_size, extra_info_used, desc, desc_size, desc_used);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetTextReplacementWide(
    iface: *mut IDebugControl4,
    src_text: *const WCHAR,
    index: ULONG,
    src_buffer: *mut WCHAR,
    src_buffer_size: ULONG,
    src_size: *mut ULONG,
    dst_buffer: *mut WCHAR,
    dest_buffer_size: ULONG,
    dst_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, debugstr_w(src_text), index, src_buffer, src_buffer_size, src_size, dst_buffer, dest_buffer_size, dst_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetTextReplacementWide(
    iface: *mut IDebugControl4,
    src_text: *const WCHAR,
    dst_text: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s, %s stub.\n", iface, debugstr_w(src_text), debugstr_w(dst_text));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_SetExpressionSyntaxByNameWide(
    iface: *mut IDebugControl4,
    abbrevname: *const WCHAR,
) -> HRESULT {
    FIXME!("%p, %s stub.\n", iface, debugstr_w(abbrevname));
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetExpressionSyntaxNamesWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    fullname_buffer: *mut WCHAR,
    fullname_buffer_size: ULONG,
    fullname_size: *mut ULONG,
    abbrevname_buffer: *mut WCHAR,
    abbrevname_buffer_size: ULONG,
    abbrev_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %p, %lu, %p stub.\n", iface, index, fullname_buffer, fullname_buffer_size, fullname_size, abbrevname_buffer, abbrevname_buffer_size, abbrev_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetEventIndexDescriptionWide(
    iface: *mut IDebugControl4,
    index: ULONG,
    which: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    desc_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p, %lu, %p stub.\n", iface, index, which, buffer, buffer_size, desc_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLogFile2(
    iface: *mut IDebugControl4,
    buffer: *mut i8,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    flags: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %p stub.\n", iface, buffer, buffer_size, file_size, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OpenLogFile2(
    iface: *mut IDebugControl4,
    filename: *const i8,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx stub.\n", iface, debugstr_a(filename), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetLogFile2Wide(
    iface: *mut IDebugControl4,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    file_size: *mut ULONG,
    flags: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %p stub.\n", iface, buffer, buffer_size, file_size, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OpenLogFile2Wide(
    iface: *mut IDebugControl4,
    filename: *const WCHAR,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %#lx stub.\n", iface, debugstr_w(filename), flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSystemVersionValues(
    iface: *mut IDebugControl4,
    platformid: *mut ULONG,
    win32major: *mut ULONG,
    win32minor: *mut ULONG,
    kdmajor: *mut ULONG,
    kdminor: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %p stub.\n", iface, platformid, win32major, win32minor, kdmajor, kdminor);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSystemVersionString(
    iface: *mut IDebugControl4,
    which: ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetSystemVersionStringWide(
    iface: *mut IDebugControl4,
    which: ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p stub.\n", iface, which, buffer, buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetContextStackTrace(
    iface: *mut IDebugControl4,
    start_context: *mut core::ffi::c_void,
    start_context_size: ULONG,
    frames: PDEBUG_STACK_FRAME,
    frames_size: ULONG,
    frame_contexts: *mut core::ffi::c_void,
    frame_contexts_size: ULONG,
    frame_contexts_entry_size: ULONG,
    frames_filled: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %p, %lu, %lu, %p stub.\n", iface, start_context, start_context_size, frames, frames_size, frame_contexts, frame_contexts_size, frame_contexts_entry_size, frames_filled);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_OutputContextStackTrace(
    iface: *mut IDebugControl4,
    output_control: ULONG,
    frames: PDEBUG_STACK_FRAME,
    frames_size: ULONG,
    frame_contexts: *mut core::ffi::c_void,
    frame_contexts_size: ULONG,
    frame_contexts_entry_size: ULONG,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx, %p, %lu, %p, %lu, %lu, %#lx stub.\n", iface, output_control, frames, frames_size, frame_contexts, frame_contexts_size, frame_contexts_entry_size, flags);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetStoredEventInformation(
    iface: *mut IDebugControl4,
    r#type: *mut ULONG,
    processid: *mut ULONG,
    threadid: *mut ULONG,
    context: *mut core::ffi::c_void,
    context_size: ULONG,
    context_used: *mut ULONG,
    extra_info: *mut core::ffi::c_void,
    extra_info_size: ULONG,
    extra_info_used: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p, %p, %lu, %p, %p, %lu, %p stub.\n", iface, r#type, processid, threadid, context, context_size, context_used, extra_info, extra_info_size, extra_info_used);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetManagedStatus(
    iface: *mut IDebugControl4,
    flags: *mut ULONG,
    which_string: ULONG,
    string: *mut i8,
    string_size: ULONG,
    string_needed: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %lu stub.\n", iface, flags, which_string, string, string_size, string_needed);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_GetManagedStatusWide(
    iface: *mut IDebugControl4,
    flags: *mut ULONG,
    which_string: ULONG,
    string: *mut WCHAR,
    string_size: ULONG,
    string_needed: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p, %lu, %lu stub.\n", iface, flags, which_string, string, string_size, string_needed);
    E_NOTIMPL
}
unsafe extern "system" fn debugcontrol_ResetManagedStatus(
    iface: *mut IDebugControl4,
    flags: ULONG,
) -> HRESULT {
    FIXME!("%p, %#lx stub.\n", iface, flags);
    E_NOTIMPL
}

unsafe extern "system" fn debugadvanced_QueryInterface(iface: *mut IDebugAdvanced3, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugAdvanced3(iface);
    return IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
}
unsafe extern "system" fn debugadvanced_AddRef(iface: *mut IDebugAdvanced3) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugAdvanced3(iface);
    return IUnknown_AddRef((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugadvanced_Release(iface: *mut IDebugAdvanced3) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugAdvanced3(iface);
    return IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugadvanced_GetThreadContext(
    iface: *mut IDebugAdvanced3,
    context: *mut core::ffi::c_void,
    context_size: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu stub.\n", iface, context, context_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_SetThreadContext(
    iface: *mut IDebugAdvanced3,
    context: *mut core::ffi::c_void,
    context_size: ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu stub.\n", iface, context, context_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_Request(
    iface: *mut IDebugAdvanced3,
    request: ULONG,
    inbuffer: *mut core::ffi::c_void,
    inbuffer_size: ULONG,
    outbuffer: *mut core::ffi::c_void,
    outbuffer_size: ULONG,
    outsize: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %lu, %p, %lu, %p stub.\n", iface, request, inbuffer, inbuffer_size, outbuffer, outbuffer_size, outsize);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_GetSourceFileInformation(
    iface: *mut IDebugAdvanced3,
    which: ULONG,
    sourcefile: *mut i8,
    arg64: ULONG64,
    arg32: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    info_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %s, %#lx, %p, %lu, %p stub.\n", iface, which, sourcefile, wine_dbgstr_longlong(arg64), arg32, buffer, buffer_size, info_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_FindSourceFileAndToken(
    iface: *mut IDebugAdvanced3,
    start_element: ULONG,
    modaddr: ULONG64,
    filename: *const i8,
    flags: ULONG,
    filetoken: *mut core::ffi::c_void,
    filetokensize: ULONG,
    found_element: *mut ULONG,
    buffer: *mut i8,
    buffer_size: ULONG,
    found_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %s, %#lx, %p, %lu, %p, %p, %lu, %p stub.\n", iface, start_element, wine_dbgstr_longlong(modaddr), debugstr_a(filename), flags, filetoken, filetokensize, found_element, buffer, buffer_size, found_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_GetSymbolInformation(
    iface: *mut IDebugAdvanced3,
    which: ULONG,
    arg64: ULONG64,
    arg32: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    info_size: *mut ULONG,
    string_buffer: *mut i8,
    string_buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p, %lu, %p, %p, %lu, %p stub.\n", iface, which, wine_dbgstr_longlong(arg64), arg32, buffer, buffer_size, info_size, string_buffer, string_buffer_size, string_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_GetSystemObjectInformation(
    iface: *mut IDebugAdvanced3,
    which: ULONG,
    arg64: ULONG64,
    arg32: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    info_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p, %lu, %p stub.\n", iface, which, wine_dbgstr_longlong(arg64), arg32, buffer, buffer_size, info_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_GetSourceFileInformationWide(
    iface: *mut IDebugAdvanced3,
    which: ULONG,
    source_file: *mut WCHAR,
    arg64: ULONG64,
    arg32: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    info_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p, %s, %#lx, %p, %lu, %p stub.\n", iface, which, source_file, wine_dbgstr_longlong(arg64), arg32, buffer, buffer_size, info_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_FindSourceFileAndTokenWide(
    iface: *mut IDebugAdvanced3,
    start_element: ULONG,
    modaddr: ULONG64,
    filename: *const WCHAR,
    flags: ULONG,
    filetoken: *mut core::ffi::c_void,
    filetokensize: ULONG,
    found_element: *mut ULONG,
    buffer: *mut WCHAR,
    buffer_size: ULONG,
    found_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %s, %#lx, %p, %lu, %p, %p, %lu, %p stub.\n", iface, start_element, wine_dbgstr_longlong(modaddr), debugstr_w(filename), flags, filetoken, filetokensize, found_element, buffer, buffer_size, found_size);
    E_NOTIMPL
}
unsafe extern "system" fn debugadvanced_GetSymbolInformationWide(
    iface: *mut IDebugAdvanced3,
    which: ULONG,
    arg64: ULONG64,
    arg32: ULONG,
    buffer: *mut core::ffi::c_void,
    buffer_size: ULONG,
    info_size: *mut ULONG,
    string_buffer: *mut WCHAR,
    string_buffer_size: ULONG,
    string_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %s, %#lx, %p, %lu, %p, %p, %lu, %p stub.\n", iface, which, wine_dbgstr_longlong(arg64), arg32, buffer, buffer_size, info_size, string_buffer, string_buffer_size, string_size);
    E_NOTIMPL
}

unsafe extern "system" fn debugsystemobjects_QueryInterface(iface: *mut IDebugSystemObjects, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let debug_client: *mut debug_client = impl_from_IDebugSystemObjects(iface);
    return IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
}

unsafe extern "system" fn debugsystemobjects_AddRef(iface: *mut IDebugSystemObjects) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugSystemObjects(iface);
    return IUnknown_AddRef((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugsystemobjects_Release(iface: *mut IDebugSystemObjects) -> ULONG {
    let debug_client: *mut debug_client = impl_from_IDebugSystemObjects(iface);
    return IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());
}
unsafe extern "system" fn debugsystemobjects_GetEventThread(
    iface: *mut IDebugSystemObjects,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetEventProcess(
    iface: *mut IDebugSystemObjects,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentThreadId(
    iface: *mut IDebugSystemObjects,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_SetCurrentThreadId(
    iface: *mut IDebugSystemObjects,
    id: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_SetCurrentProcessId(
    iface: *mut IDebugSystemObjects,
    id: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu stub.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetNumberThreads(
    iface: *mut IDebugSystemObjects,
    number: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, number);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetTotalNumberThreads(
    iface: *mut IDebugSystemObjects,
    total: *mut ULONG,
    largest_process: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %p stub.\n", iface, total, largest_process);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdsByIndex(
    iface: *mut IDebugSystemObjects,
    start: ULONG,
    count: ULONG,
    ids: *mut ULONG,
    sysids: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p, %p stub.\n", iface, start, count, ids, sysids);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdByProcessor(
    iface: *mut IDebugSystemObjects,
    processor: ULONG,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, processor, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentThreadDataOffset(
    iface: *mut IDebugSystemObjects,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdByDataOffset(
    iface: *mut IDebugSystemObjects,
    offset: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentThreadTeb(
    iface: *mut IDebugSystemObjects,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdByTeb(
    iface: *mut IDebugSystemObjects,
    offset: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentThreadSystemId(
    iface: *mut IDebugSystemObjects,
    sysid: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, sysid);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdBySystemId(
    iface: *mut IDebugSystemObjects,
    sysid: ULONG,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, sysid, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentThreadHandle(
    iface: *mut IDebugSystemObjects,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetThreadIdByHandle(
    iface: *mut IDebugSystemObjects,
    handle: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(handle), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetNumberProcesses(
    iface: *mut IDebugSystemObjects,
    number: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, number);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetProcessIdsByIndex(
    iface: *mut IDebugSystemObjects,
    start: ULONG,
    count: ULONG,
    ids: *mut ULONG,
    sysids: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %lu, %p, %p stub.\n", iface, start, count, ids, sysids);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentProcessDataOffset(
    iface: *mut IDebugSystemObjects,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetProcessIdByDataOffset(
    iface: *mut IDebugSystemObjects,
    offset: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentProcessPeb(
    iface: *mut IDebugSystemObjects,
    offset: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, offset);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetProcessIdByPeb(
    iface: *mut IDebugSystemObjects,
    offset: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(offset), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentProcessSystemId(
    iface: *mut IDebugSystemObjects,
    sysid: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, sysid);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetProcessIdBySystemId(
    iface: *mut IDebugSystemObjects,
    sysid: ULONG,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %lu, %p stub.\n", iface, sysid, id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentProcessHandle(
    iface: *mut IDebugSystemObjects,
    handle: *mut ULONG64,
) -> HRESULT {
    FIXME!("%p, %p stub.\n", iface, handle);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetProcessIdByHandle(
    iface: *mut IDebugSystemObjects,
    handle: ULONG64,
    id: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %s, %p stub.\n", iface, wine_dbgstr_longlong(handle), id);
    E_NOTIMPL
}
unsafe extern "system" fn debugsystemobjects_GetCurrentProcessExecutableName(
    iface: *mut IDebugSystemObjects,
    buffer: *mut i8,
    buffer_size: ULONG,
    exe_size: *mut ULONG,
) -> HRESULT {
    FIXME!("%p, %p, %lu, %p stub.\n", iface, buffer, buffer_size, exe_size);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DebugExtensionInitialize(pVersion: *mut ULONG, pFlags: *mut ULONG) -> HRESULT {
    FIXME!("(%p,%p): stub\n", pVersion, pFlags);

    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);

    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn DebugCreate(riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut debug_client: *mut debug_client = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("%s, %p.\n", debugstr_guid(riid as *const _), obj);

    debug_client = calloc(1, (core::mem::size_of::<debug_client>()) as _) as *mut debug_client;
    if debug_client.is_null() {
        return E_OUTOFMEMORY;
    }

    (*debug_client).IDebugClient_iface.lpVtbl = core::ptr::addr_of!(debugclientvtbl) as *const IDebugClient7Vtbl;
    (*debug_client).IDebugDataSpaces_iface.lpVtbl = core::ptr::addr_of!(debugdataspacesvtbl) as *const IDebugDataSpacesVtbl;
    (*debug_client).IDebugSymbols3_iface.lpVtbl = core::ptr::addr_of!(debugsymbolsvtbl) as *const IDebugSymbols3Vtbl;
    (*debug_client).IDebugControl4_iface.lpVtbl = core::ptr::addr_of!(debugcontrolvtbl) as *const IDebugControl4Vtbl;
    (*debug_client).IDebugAdvanced3_iface.lpVtbl = core::ptr::addr_of!(debugadvancedvtbl) as *const IDebugAdvanced3Vtbl;
    (*debug_client).IDebugSystemObjects_iface.lpVtbl = core::ptr::addr_of!(debugsystemobjectsvtbl) as *const IDebugSystemObjectsVtbl;
    (*debug_client).refcount = 1;
    list_init(core::ptr::addr_of_mut!((*debug_client).targets));

    hr = IUnknown_QueryInterface((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast(), riid, obj);
    IUnknown_Release((core::ptr::addr_of_mut!((*debug_client).IDebugClient_iface)).cast());

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DebugCreateEx(
    riid: REFIID,
    flags: DWORD,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("%s, %#lx, %p: stub\n", debugstr_guid(riid), flags, obj);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DebugConnect(
    RemoteOptions: PCSTR,
    InterfaceId: REFIID,
    pInterface: *mut PVOID,
) -> HRESULT {
    FIXME!("(%p,%p,%p): stub\n", RemoteOptions, InterfaceId, pInterface);

    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);

    return E_NOTIMPL;
}

// COM vtable tables — generated from dbgeng.c by vtbl_gen.py
/// dbgeng.c:1068 `static const IDebugClient7Vtbl debugclientvtbl`  (slot order: rust:types_amd64.rs)
pub static debugclientvtbl: IDebugClient7Vtbl = IDebugClient7Vtbl {
    QueryInterface: Some(debugclient_QueryInterface),
    AddRef: Some(debugclient_AddRef),
    Release: Some(debugclient_Release),
    AttachKernel: Some(debugclient_AttachKernel),
    GetKernelConnectionOptions: Some(debugclient_GetKernelConnectionOptions),
    SetKernelConnectionOptions: Some(debugclient_SetKernelConnectionOptions),
    StartProcessServer: Some(debugclient_StartProcessServer),
    ConnectProcessServer: Some(debugclient_ConnectProcessServer),
    DisconnectProcessServer: Some(debugclient_DisconnectProcessServer),
    GetRunningProcessSystemIds: Some(debugclient_GetRunningProcessSystemIds),
    GetRunningProcessSystemIdByExecutableName: Some(debugclient_GetRunningProcessSystemIdByExecutableName),
    GetRunningProcessDescription: Some(debugclient_GetRunningProcessDescription),
    AttachProcess: Some(debugclient_AttachProcess),
    CreateProcess: Some(debugclient_CreateProcess),
    CreateProcessAndAttach: Some(debugclient_CreateProcessAndAttach),
    GetProcessOptions: Some(debugclient_GetProcessOptions),
    AddProcessOptions: Some(debugclient_AddProcessOptions),
    RemoveProcessOptions: Some(debugclient_RemoveProcessOptions),
    SetProcessOptions: Some(debugclient_SetProcessOptions),
    OpenDumpFile: Some(debugclient_OpenDumpFile),
    WriteDumpFile: Some(debugclient_WriteDumpFile),
    ConnectSession: Some(debugclient_ConnectSession),
    StartServer: Some(debugclient_StartServer),
    OutputServers: Some(debugclient_OutputServers),
    TerminateProcesses: Some(debugclient_TerminateProcesses),
    DetachProcesses: Some(debugclient_DetachProcesses),
    EndSession: Some(debugclient_EndSession),
    GetExitCode: Some(debugclient_GetExitCode),
    DispatchCallbacks: Some(debugclient_DispatchCallbacks),
    ExitDispatch: Some(debugclient_ExitDispatch),
    CreateClient: Some(debugclient_CreateClient),
    GetInputCallbacks: Some(debugclient_GetInputCallbacks),
    SetInputCallbacks: Some(debugclient_SetInputCallbacks),
    GetOutputCallbacks: Some(debugclient_GetOutputCallbacks),
    SetOutputCallbacks: Some(debugclient_SetOutputCallbacks),
    GetOutputMask: Some(debugclient_GetOutputMask),
    SetOutputMask: Some(debugclient_SetOutputMask),
    GetOtherOutputMask: Some(debugclient_GetOtherOutputMask),
    SetOtherOutputMask: Some(debugclient_SetOtherOutputMask),
    GetOutputWidth: Some(debugclient_GetOutputWidth),
    SetOutputWidth: Some(debugclient_SetOutputWidth),
    GetOutputLinePrefix: Some(debugclient_GetOutputLinePrefix),
    SetOutputLinePrefix: Some(debugclient_SetOutputLinePrefix),
    GetIdentity: Some(debugclient_GetIdentity),
    OutputIdentity: Some(debugclient_OutputIdentity),
    GetEventCallbacks: Some(debugclient_GetEventCallbacks),
    SetEventCallbacks: Some(debugclient_SetEventCallbacks),
    FlushCallbacks: Some(debugclient_FlushCallbacks),
    WriteDumpFile2: Some(debugclient_WriteDumpFile2),
    AddDumpInformationFile: Some(debugclient_AddDumpInformationFile),
    EndProcessServer: Some(debugclient_EndProcessServer),
    WaitForProcessServerEnd: Some(debugclient_WaitForProcessServerEnd),
    IsKernelDebuggerEnabled: Some(debugclient_IsKernelDebuggerEnabled),
    TerminateCurrentProcess: Some(debugclient_TerminateCurrentProcess),
    DetachCurrentProcess: Some(debugclient_DetachCurrentProcess),
    AbandonCurrentProcess: Some(debugclient_AbandonCurrentProcess),
    GetRunningProcessSystemIdByExecutableNameWide: Some(debugclient_GetRunningProcessSystemIdByExecutableNameWide),
    GetRunningProcessDescriptionWide: Some(debugclient_GetRunningProcessDescriptionWide),
    CreateProcessWide: Some(debugclient_CreateProcessWide),
    CreateProcessAndAttachWide: Some(debugclient_CreateProcessAndAttachWide),
    OpenDumpFileWide: Some(debugclient_OpenDumpFileWide),
    WriteDumpFileWide: Some(debugclient_WriteDumpFileWide),
    AddDumpInformationFileWide: Some(debugclient_AddDumpInformationFileWide),
    GetNumberDumpFiles: Some(debugclient_GetNumberDumpFiles),
    GetDumpFile: Some(debugclient_GetDumpFile),
    GetDumpFileWide: Some(debugclient_GetDumpFileWide),
    AttachKernelWide: Some(debugclient_AttachKernelWide),
    GetKernelConnectionOptionsWide: Some(debugclient_GetKernelConnectionOptionsWide),
    SetKernelConnectionOptionsWide: Some(debugclient_SetKernelConnectionOptionsWide),
    StartProcessServerWide: Some(debugclient_StartProcessServerWide),
    ConnectProcessServerWide: Some(debugclient_ConnectProcessServerWide),
    StartServerWide: Some(debugclient_StartServerWide),
    OutputServersWide: Some(debugclient_OutputServersWide),
    GetOutputCallbacksWide: Some(debugclient_GetOutputCallbacksWide),
    SetOutputCallbacksWide: Some(debugclient_SetOutputCallbacksWide),
    GetOutputLinePrefixWide: Some(debugclient_GetOutputLinePrefixWide),
    SetOutputLinePrefixWide: Some(debugclient_SetOutputLinePrefixWide),
    GetIdentityWide: Some(debugclient_GetIdentityWide),
    OutputIdentityWide: Some(debugclient_OutputIdentityWide),
    GetEventCallbacksWide: Some(debugclient_GetEventCallbacksWide),
    SetEventCallbacksWide: Some(debugclient_SetEventCallbacksWide),
    CreateProcess2: Some(debugclient_CreateProcess2),
    CreateProcess2Wide: Some(debugclient_CreateProcess2Wide),
    CreateProcessAndAttach2: Some(debugclient_CreateProcessAndAttach2),
    CreateProcessAndAttach2Wide: Some(debugclient_CreateProcessAndAttach2Wide),
    PushOutputLinePrefix: Some(debugclient_PushOutputLinePrefix),
    PushOutputLinePrefixWide: Some(debugclient_PushOutputLinePrefixWide),
    PopOutputLinePrefix: Some(debugclient_PopOutputLinePrefix),
    GetNumberInputCallbacks: Some(debugclient_GetNumberInputCallbacks),
    GetNumberOutputCallbacks: Some(debugclient_GetNumberOutputCallbacks),
    GetNumberEventCallbacks: Some(debugclient_GetNumberEventCallbacks),
    GetQuitLockString: Some(debugclient_GetQuitLockString),
    SetQuitLockString: Some(debugclient_SetQuitLockString),
    GetQuitLockStringWide: Some(debugclient_GetQuitLockStringWide),
    SetQuitLockStringWide: Some(debugclient_SetQuitLockStringWide),
    SetEventContextCallbacks: Some(debugclient_SetEventContextCallbacks),
    SetClientContext: Some(debugclient_SetClientContext),
};

/// dbgeng.c:1374 `static const IDebugDataSpacesVtbl debugdataspacesvtbl`  (slot order: rust:types_amd64.rs)
pub static debugdataspacesvtbl: IDebugDataSpacesVtbl = IDebugDataSpacesVtbl {
    QueryInterface: Some(debugdataspaces_QueryInterface),
    AddRef: Some(debugdataspaces_AddRef),
    Release: Some(debugdataspaces_Release),
    ReadVirtual: Some(debugdataspaces_ReadVirtual),
    WriteVirtual: Some(debugdataspaces_WriteVirtual),
    SearchVirtual: Some(debugdataspaces_SearchVirtual),
    ReadVirtualUncached: Some(debugdataspaces_ReadVirtualUncached),
    WriteVirtualUncached: Some(debugdataspaces_WriteVirtualUncached),
    ReadPointersVirtual: Some(debugdataspaces_ReadPointersVirtual),
    WritePointersVirtual: Some(debugdataspaces_WritePointersVirtual),
    ReadPhysical: Some(debugdataspaces_ReadPhysical),
    WritePhysical: Some(debugdataspaces_WritePhysical),
    ReadControl: Some(debugdataspaces_ReadControl),
    WriteControl: Some(debugdataspaces_WriteControl),
    ReadIo: Some(debugdataspaces_ReadIo),
    WriteIo: Some(debugdataspaces_WriteIo),
    ReadMsr: Some(debugdataspaces_ReadMsr),
    WriteMsr: Some(debugdataspaces_WriteMsr),
    ReadBusData: Some(debugdataspaces_ReadBusData),
    WriteBusData: Some(debugdataspaces_WriteBusData),
    CheckLowMemory: Some(debugdataspaces_CheckLowMemory),
    ReadDebuggerData: Some(debugdataspaces_ReadDebuggerData),
    ReadProcessorSystemData: Some(debugdataspaces_ReadProcessorSystemData),
};

/// dbgeng.c:2565 `static const IDebugSymbols3Vtbl debugsymbolsvtbl`  (slot order: rust:types_amd64.rs)
pub static debugsymbolsvtbl: IDebugSymbols3Vtbl = IDebugSymbols3Vtbl {
    QueryInterface: Some(debugsymbols_QueryInterface),
    AddRef: Some(debugsymbols_AddRef),
    Release: Some(debugsymbols_Release),
    GetSymbolOptions: Some(debugsymbols_GetSymbolOptions),
    AddSymbolOptions: Some(debugsymbols_AddSymbolOptions),
    RemoveSymbolOptions: Some(debugsymbols_RemoveSymbolOptions),
    SetSymbolOptions: Some(debugsymbols_SetSymbolOptions),
    GetNameByOffset: Some(debugsymbols_GetNameByOffset),
    GetOffsetByName: Some(debugsymbols_GetOffsetByName),
    GetNearNameByOffset: Some(debugsymbols_GetNearNameByOffset),
    GetLineByOffset: Some(debugsymbols_GetLineByOffset),
    GetOffsetByLine: Some(debugsymbols_GetOffsetByLine),
    GetNumberModules: Some(debugsymbols_GetNumberModules),
    GetModuleByIndex: Some(debugsymbols_GetModuleByIndex),
    GetModuleByModuleName: Some(debugsymbols_GetModuleByModuleName),
    GetModuleByOffset: Some(debugsymbols_GetModuleByOffset),
    GetModuleNames: Some(debugsymbols_GetModuleNames),
    GetModuleParameters: Some(debugsymbols_GetModuleParameters),
    GetSymbolModule: Some(debugsymbols_GetSymbolModule),
    GetTypeName: Some(debugsymbols_GetTypeName),
    GetTypeId: Some(debugsymbols_GetTypeId),
    GetTypeSize: Some(debugsymbols_GetTypeSize),
    GetFieldOffset: Some(debugsymbols_GetFieldOffset),
    GetSymbolTypeId: Some(debugsymbols_GetSymbolTypeId),
    GetOffsetTypeId: Some(debugsymbols_GetOffsetTypeId),
    ReadTypedDataVirtual: Some(debugsymbols_ReadTypedDataVirtual),
    WriteTypedDataVirtual: Some(debugsymbols_WriteTypedDataVirtual),
    OutputTypedDataVirtual: Some(debugsymbols_OutputTypedDataVirtual),
    ReadTypedDataPhysical: Some(debugsymbols_ReadTypedDataPhysical),
    WriteTypedDataPhysical: Some(debugsymbols_WriteTypedDataPhysical),
    OutputTypedDataPhysical: Some(debugsymbols_OutputTypedDataPhysical),
    GetScope: Some(debugsymbols_GetScope),
    SetScope: Some(debugsymbols_SetScope),
    ResetScope: Some(debugsymbols_ResetScope),
    GetScopeSymbolGroup: Some(debugsymbols_GetScopeSymbolGroup),
    CreateSymbolGroup: Some(debugsymbols_CreateSymbolGroup),
    StartSymbolMatch: Some(debugsymbols_StartSymbolMatch),
    GetNextSymbolMatch: Some(debugsymbols_GetNextSymbolMatch),
    EndSymbolMatch: Some(debugsymbols_EndSymbolMatch),
    Reload: Some(debugsymbols_Reload),
    GetSymbolPath: Some(debugsymbols_GetSymbolPath),
    SetSymbolPath: Some(debugsymbols_SetSymbolPath),
    AppendSymbolPath: Some(debugsymbols_AppendSymbolPath),
    GetImagePath: Some(debugsymbols_GetImagePath),
    SetImagePath: Some(debugsymbols_SetImagePath),
    AppendImagePath: Some(debugsymbols_AppendImagePath),
    GetSourcePath: Some(debugsymbols_GetSourcePath),
    GetSourcePathElement: Some(debugsymbols_GetSourcePathElement),
    SetSourcePath: Some(debugsymbols_SetSourcePath),
    AppendSourcePath: Some(debugsymbols_AppendSourcePath),
    FindSourceFile: Some(debugsymbols_FindSourceFile),
    GetSourceFileLineOffsets: Some(debugsymbols_GetSourceFileLineOffsets),
    GetModuleVersionInformation: Some(debugsymbols_GetModuleVersionInformation),
    GetModuleNameString: Some(debugsymbols_GetModuleNameString),
    GetConstantName: Some(debugsymbols_GetConstantName),
    GetFieldName: Some(debugsymbols_GetFieldName),
    GetTypeOptions: Some(debugsymbols_GetTypeOptions),
    AddTypeOptions: Some(debugsymbols_AddTypeOptions),
    RemoveTypeOptions: Some(debugsymbols_RemoveTypeOptions),
    SetTypeOptions: Some(debugsymbols_SetTypeOptions),
    GetNameByOffsetWide: Some(debugsymbols_GetNameByOffsetWide),
    GetOffsetByNameWide: Some(debugsymbols_GetOffsetByNameWide),
    GetNearNameByOffsetWide: Some(debugsymbols_GetNearNameByOffsetWide),
    GetLineByOffsetWide: Some(debugsymbols_GetLineByOffsetWide),
    GetOffsetByLineWide: Some(debugsymbols_GetOffsetByLineWide),
    GetModuleByModuleNameWide: Some(debugsymbols_GetModuleByModuleNameWide),
    GetSymbolModuleWide: Some(debugsymbols_GetSymbolModuleWide),
    GetTypeNameWide: Some(debugsymbols_GetTypeNameWide),
    GetTypeIdWide: Some(debugsymbols_GetTypeIdWide),
    GetFieldOffsetWide: Some(debugsymbols_GetFieldOffsetWide),
    GetSymbolTypeIdWide: Some(debugsymbols_GetSymbolTypeIdWide),
    GetScopeSymbolGroup2: Some(debugsymbols_GetScopeSymbolGroup2),
    CreateSymbolGroup2: Some(debugsymbols_CreateSymbolGroup2),
    StartSymbolMatchWide: Some(debugsymbols_StartSymbolMatchWide),
    GetNextSymbolMatchWide: Some(debugsymbols_GetNextSymbolMatchWide),
    ReloadWide: Some(debugsymbols_ReloadWide),
    GetSymbolPathWide: Some(debugsymbols_GetSymbolPathWide),
    SetSymbolPathWide: Some(debugsymbols_SetSymbolPathWide),
    AppendSymbolPathWide: Some(debugsymbols_AppendSymbolPathWide),
    GetImagePathWide: Some(debugsymbols_GetImagePathWide),
    SetImagePathWide: Some(debugsymbols_SetImagePathWide),
    AppendImagePathWide: Some(debugsymbols_AppendImagePathWide),
    GetSourcePathWide: Some(debugsymbols_GetSourcePathWide),
    GetSourcePathElementWide: Some(debugsymbols_GetSourcePathElementWide),
    SetSourcePathWide: Some(debugsymbols_SetSourcePathWide),
    AppendSourcePathWide: Some(debugsymbols_AppendSourcePathWide),
    FindSourceFileWide: Some(debugsymbols_FindSourceFileWide),
    GetSourceFileLineOffsetsWide: Some(debugsymbols_GetSourceFileLineOffsetsWide),
    GetModuleVersionInformationWide: Some(debugsymbols_GetModuleVersionInformationWide),
    GetModuleNameStringWide: Some(debugsymbols_GetModuleNameStringWide),
    GetConstantNameWide: Some(debugsymbols_GetConstantNameWide),
    GetFieldNameWide: Some(debugsymbols_GetFieldNameWide),
    IsManagedModule: Some(debugsymbols_IsManagedModule),
    GetModuleByModuleName2: Some(debugsymbols_GetModuleByModuleName2),
    GetModuleByModuleName2Wide: Some(debugsymbols_GetModuleByModuleName2Wide),
    GetModuleByOffset2: Some(debugsymbols_GetModuleByOffset2),
    AddSyntheticModule: Some(debugsymbols_AddSyntheticModule),
    AddSyntheticModuleWide: Some(debugsymbols_AddSyntheticModuleWide),
    RemoveSyntheticModule: Some(debugsymbols_RemoveSyntheticModule),
    GetCurrentScopeFrameIndex: Some(debugsymbols_GetCurrentScopeFrameIndex),
    SetScopeFrameByIndex: Some(debugsymbols_SetScopeFrameByIndex),
    SetScopeFromJitDebugInfo: Some(debugsymbols_SetScopeFromJitDebugInfo),
    SetScopeFromStoredEvent: Some(debugsymbols_SetScopeFromStoredEvent),
    OutputSymbolByOffset: Some(debugsymbols_OutputSymbolByOffset),
    GetFunctionEntryByOffset: Some(debugsymbols_GetFunctionEntryByOffset),
    GetFieldTypeAndOffset: Some(debugsymbols_GetFieldTypeAndOffset),
    GetFieldTypeAndOffsetWide: Some(debugsymbols_GetFieldTypeAndOffsetWide),
    AddSyntheticSymbol: Some(debugsymbols_AddSyntheticSymbol),
    AddSyntheticSymbolWide: Some(debugsymbols_AddSyntheticSymbolWide),
    RemoveSyntheticSymbol: Some(debugsymbols_RemoveSyntheticSymbol),
    GetSymbolEntriesByOffset: Some(debugsymbols_GetSymbolEntriesByOffset),
    GetSymbolEntriesByName: Some(debugsymbols_GetSymbolEntriesByName),
    GetSymbolEntriesByNameWide: Some(debugsymbols_GetSymbolEntriesByNameWide),
    GetSymbolEntryByToken: Some(debugsymbols_GetSymbolEntryByToken),
    GetSymbolEntryInformation: Some(debugsymbols_GetSymbolEntryInformation),
    GetSymbolEntryString: Some(debugsymbols_GetSymbolEntryString),
    GetSymbolEntryStringWide: Some(debugsymbols_GetSymbolEntryStringWide),
    GetSymbolEntryOffsetRegions: Some(debugsymbols_GetSymbolEntryOffsetRegions),
    GetSymbolEntryBySymbolEntry: Some(debugsymbols_GetSymbolEntryBySymbolEntry),
    GetSourceEntriesByOffset: Some(debugsymbols_GetSourceEntriesByOffset),
    GetSourceEntriesByLine: Some(debugsymbols_GetSourceEntriesByLine),
    GetSourceEntriesByLineWide: Some(debugsymbols_GetSourceEntriesByLineWide),
    GetSourceEntryString: Some(debugsymbols_GetSourceEntryString),
    GetSourceEntryStringWide: Some(debugsymbols_GetSourceEntryStringWide),
    GetSourceEntryOffsetRegions: Some(debugsymbols_GetSourceEntryOffsetRegions),
    GetSourceEntryBySourceEntry: Some(debugsymbols_GetSourceEntryBySourceEntry),
};

/// dbgeng.c:4109 `static const IDebugControl4Vtbl debugcontrolvtbl`  (slot order: rust:types_amd64.rs)
pub static debugcontrolvtbl: IDebugControl4Vtbl = IDebugControl4Vtbl {
    QueryInterface: Some(debugcontrol_QueryInterface),
    AddRef: Some(debugcontrol_AddRef),
    Release: Some(debugcontrol_Release),
    GetInterrupt: Some(debugcontrol_GetInterrupt),
    SetInterrupt: Some(debugcontrol_SetInterrupt),
    GetInterruptTimeout: Some(debugcontrol_GetInterruptTimeout),
    SetInterruptTimeout: Some(debugcontrol_SetInterruptTimeout),
    GetLogFile: Some(debugcontrol_GetLogFile),
    OpenLogFile: Some(debugcontrol_OpenLogFile),
    CloseLogFile: Some(debugcontrol_CloseLogFile),
    GetLogMask: Some(debugcontrol_GetLogMask),
    SetLogMask: Some(debugcontrol_SetLogMask),
    Input: Some(debugcontrol_Input),
    ReturnInput: Some(debugcontrol_ReturnInput),
    Output: Some(debugcontrol_Output),
    OutputVaList: Some(debugcontrol_OutputVaList),
    ControlledOutput: Some(debugcontrol_ControlledOutput),
    ControlledOutputVaList: Some(debugcontrol_ControlledOutputVaList),
    OutputPrompt: Some(debugcontrol_OutputPrompt),
    OutputPromptVaList: Some(debugcontrol_OutputPromptVaList),
    GetPromptText: Some(debugcontrol_GetPromptText),
    OutputCurrentState: Some(debugcontrol_OutputCurrentState),
    OutputVersionInformation: Some(debugcontrol_OutputVersionInformation),
    GetNotifyEventHandle: Some(debugcontrol_GetNotifyEventHandle),
    SetNotifyEventHandle: Some(debugcontrol_SetNotifyEventHandle),
    Assemble: Some(debugcontrol_Assemble),
    Disassemble: Some(debugcontrol_Disassemble),
    GetDisassembleEffectiveOffset: Some(debugcontrol_GetDisassembleEffectiveOffset),
    OutputDisassembly: Some(debugcontrol_OutputDisassembly),
    OutputDisassemblyLines: Some(debugcontrol_OutputDisassemblyLines),
    GetNearInstruction: Some(debugcontrol_GetNearInstruction),
    GetStackTrace: Some(debugcontrol_GetStackTrace),
    GetReturnOffset: Some(debugcontrol_GetReturnOffset),
    OutputStackTrace: Some(debugcontrol_OutputStackTrace),
    GetDebuggeeType: Some(debugcontrol_GetDebuggeeType),
    GetActualProcessorType: Some(debugcontrol_GetActualProcessorType),
    GetExecutingProcessorType: Some(debugcontrol_GetExecutingProcessorType),
    GetNumberPossibleExecutingProcessorTypes: Some(debugcontrol_GetNumberPossibleExecutingProcessorTypes),
    GetPossibleExecutingProcessorTypes: Some(debugcontrol_GetPossibleExecutingProcessorTypes),
    GetNumberProcessors: Some(debugcontrol_GetNumberProcessors),
    GetSystemVersion: Some(debugcontrol_GetSystemVersion),
    GetPageSize: Some(debugcontrol_GetPageSize),
    IsPointer64Bit: Some(debugcontrol_IsPointer64Bit),
    ReadBugCheckData: Some(debugcontrol_ReadBugCheckData),
    GetNumberSupportedProcessorTypes: Some(debugcontrol_GetNumberSupportedProcessorTypes),
    GetSupportedProcessorTypes: Some(debugcontrol_GetSupportedProcessorTypes),
    GetProcessorTypeNames: Some(debugcontrol_GetProcessorTypeNames),
    GetEffectiveProcessorType: Some(debugcontrol_GetEffectiveProcessorType),
    SetEffectiveProcessorType: Some(debugcontrol_SetEffectiveProcessorType),
    GetExecutionStatus: Some(debugcontrol_GetExecutionStatus),
    SetExecutionStatus: Some(debugcontrol_SetExecutionStatus),
    GetCodeLevel: Some(debugcontrol_GetCodeLevel),
    SetCodeLevel: Some(debugcontrol_SetCodeLevel),
    GetEngineOptions: Some(debugcontrol_GetEngineOptions),
    AddEngineOptions: Some(debugcontrol_AddEngineOptions),
    RemoveEngineOptions: Some(debugcontrol_RemoveEngineOptions),
    SetEngineOptions: Some(debugcontrol_SetEngineOptions),
    GetSystemErrorControl: Some(debugcontrol_GetSystemErrorControl),
    SetSystemErrorControl: Some(debugcontrol_SetSystemErrorControl),
    GetTextMacro: Some(debugcontrol_GetTextMacro),
    SetTextMacro: Some(debugcontrol_SetTextMacro),
    GetRadix: Some(debugcontrol_GetRadix),
    SetRadix: Some(debugcontrol_SetRadix),
    Evaluate: Some(debugcontrol_Evaluate),
    CoerceValue: Some(debugcontrol_CoerceValue),
    CoerceValues: Some(debugcontrol_CoerceValues),
    Execute: Some(debugcontrol_Execute),
    ExecuteCommandFile: Some(debugcontrol_ExecuteCommandFile),
    GetNumberBreakpoints: Some(debugcontrol_GetNumberBreakpoints),
    GetBreakpointByIndex: Some(debugcontrol_GetBreakpointByIndex),
    GetBreakpointById: Some(debugcontrol_GetBreakpointById),
    GetBreakpointParameters: Some(debugcontrol_GetBreakpointParameters),
    AddBreakpoint: Some(debugcontrol_AddBreakpoint),
    RemoveBreakpoint: Some(debugcontrol_RemoveBreakpoint),
    AddExtension: Some(debugcontrol_AddExtension),
    RemoveExtension: Some(debugcontrol_RemoveExtension),
    GetExtensionByPath: Some(debugcontrol_GetExtensionByPath),
    CallExtension: Some(debugcontrol_CallExtension),
    GetExtensionFunction: Some(debugcontrol_GetExtensionFunction),
    GetWindbgExtensionApis32: Some(debugcontrol_GetWindbgExtensionApis32),
    GetWindbgExtensionApis64: Some(debugcontrol_GetWindbgExtensionApis64),
    GetNumberEventFilters: Some(debugcontrol_GetNumberEventFilters),
    GetEventFilterText: Some(debugcontrol_GetEventFilterText),
    GetEventFilterCommand: Some(debugcontrol_GetEventFilterCommand),
    SetEventFilterCommand: Some(debugcontrol_SetEventFilterCommand),
    GetSpecificFilterParameters: Some(debugcontrol_GetSpecificFilterParameters),
    SetSpecificFilterParameters: Some(debugcontrol_SetSpecificFilterParameters),
    GetSpecificFilterArgument: Some(debugcontrol_GetSpecificFilterArgument),
    SetSpecificFilterArgument: Some(debugcontrol_SetSpecificFilterArgument),
    GetExceptionFilterParameters: Some(debugcontrol_GetExceptionFilterParameters),
    SetExceptionFilterParameters: Some(debugcontrol_SetExceptionFilterParameters),
    GetExceptionFilterSecondCommand: Some(debugcontrol_GetExceptionFilterSecondCommand),
    SetExceptionFilterSecondCommand: Some(debugcontrol_SetExceptionFilterSecondCommand),
    WaitForEvent: Some(debugcontrol_WaitForEvent),
    GetLastEventInformation: Some(debugcontrol_GetLastEventInformation),
    GetCurrentTimeDate: Some(debugcontrol_GetCurrentTimeDate),
    GetCurrentSystemUpTime: Some(debugcontrol_GetCurrentSystemUpTime),
    GetDumpFormatFlags: Some(debugcontrol_GetDumpFormatFlags),
    GetNumberTextPlacements: Some(debugcontrol_GetNumberTextPlacements),
    GetNumberTextReplacement: Some(debugcontrol_GetNumberTextReplacement),
    SetTextReplacement: Some(debugcontrol_SetTextReplacement),
    RemoveTextReplacements: Some(debugcontrol_RemoveTextReplacements),
    OutputTextReplacements: Some(debugcontrol_OutputTextReplacements),
    GetAssemblyOptions: Some(debugcontrol_GetAssemblyOptions),
    AddAssemblyOptions: Some(debugcontrol_AddAssemblyOptions),
    RemoveAssemblyOptions: Some(debugcontrol_RemoveAssemblyOptions),
    SetAssemblyOptions: Some(debugcontrol_SetAssemblyOptions),
    GetExpressionSyntax: Some(debugcontrol_GetExpressionSyntax),
    SetExpressionSyntax: Some(debugcontrol_SetExpressionSyntax),
    SetExpressionSyntaxByName: Some(debugcontrol_SetExpressionSyntaxByName),
    GetNumberExpressionSyntaxes: Some(debugcontrol_GetNumberExpressionSyntaxes),
    GetExpressionSyntaxNames: Some(debugcontrol_GetExpressionSyntaxNames),
    GetNumberEvents: Some(debugcontrol_GetNumberEvents),
    GetEventIndexDescription: Some(debugcontrol_GetEventIndexDescription),
    GetCurrentEventIndex: Some(debugcontrol_GetCurrentEventIndex),
    SetNextEventIndex: Some(debugcontrol_SetNextEventIndex),
    GetLogFileWide: Some(debugcontrol_GetLogFileWide),
    OpenLogFileWide: Some(debugcontrol_OpenLogFileWide),
    InputWide: Some(debugcontrol_InputWide),
    ReturnInputWide: Some(debugcontrol_ReturnInputWide),
    OutputWide: Some(debugcontrol_OutputWide),
    OutputVaListWide: Some(debugcontrol_OutputVaListWide),
    ControlledOutputWide: Some(debugcontrol_ControlledOutputWide),
    ControlledOutputVaListWide: Some(debugcontrol_ControlledOutputVaListWide),
    OutputPromptWide: Some(debugcontrol_OutputPromptWide),
    OutputPromptVaListWide: Some(debugcontrol_OutputPromptVaListWide),
    GetPromptTextWide: Some(debugcontrol_GetPromptTextWide),
    AssembleWide: Some(debugcontrol_AssembleWide),
    DisassembleWide: Some(debugcontrol_DisassembleWide),
    GetProcessorTypeNamesWide: Some(debugcontrol_GetProcessorTypeNamesWide),
    GetTextMacroWide: Some(debugcontrol_GetTextMacroWide),
    SetTextMacroWide: Some(debugcontrol_SetTextMacroWide),
    EvaluateWide: Some(debugcontrol_EvaluateWide),
    ExecuteWide: Some(debugcontrol_ExecuteWide),
    ExecuteCommandFileWide: Some(debugcontrol_ExecuteCommandFileWide),
    GetBreakpointByIndex2: Some(debugcontrol_GetBreakpointByIndex2),
    GetBreakpointById2: Some(debugcontrol_GetBreakpointById2),
    AddBreakpoint2: Some(debugcontrol_AddBreakpoint2),
    RemoveBreakpoint2: Some(debugcontrol_RemoveBreakpoint2),
    AddExtensionWide: Some(debugcontrol_AddExtensionWide),
    GetExtensionByPathWide: Some(debugcontrol_GetExtensionByPathWide),
    CallExtensionWide: Some(debugcontrol_CallExtensionWide),
    GetExtensionFunctionWide: Some(debugcontrol_GetExtensionFunctionWide),
    GetEventFilterTextWide: Some(debugcontrol_GetEventFilterTextWide),
    GetEventFilterCommandWide: Some(debugcontrol_GetEventFilterCommandWide),
    SetEventFilterCommandWide: Some(debugcontrol_SetEventFilterCommandWide),
    GetSpecificFilterArgumentWide: Some(debugcontrol_GetSpecificFilterArgumentWide),
    SetSpecificFilterArgumentWide: Some(debugcontrol_SetSpecificFilterArgumentWide),
    GetSpecificFilterSecondCommandWide: Some(debugcontrol_GetSpecificFilterSecondCommandWide),
    SetSpecificFilterSecondCommandWide: Some(debugcontrol_SetSpecificFilterSecondCommandWide),
    GetLastEventInformationWide: Some(debugcontrol_GetLastEventInformationWide),
    GetTextReplacementWide: Some(debugcontrol_GetTextReplacementWide),
    SetTextReplacementWide: Some(debugcontrol_SetTextReplacementWide),
    SetExpressionSyntaxByNameWide: Some(debugcontrol_SetExpressionSyntaxByNameWide),
    GetExpressionSyntaxNamesWide: Some(debugcontrol_GetExpressionSyntaxNamesWide),
    GetEventIndexDescriptionWide: Some(debugcontrol_GetEventIndexDescriptionWide),
    GetLogFile2: Some(debugcontrol_GetLogFile2),
    OpenLogFile2: Some(debugcontrol_OpenLogFile2),
    GetLogFile2Wide: Some(debugcontrol_GetLogFile2Wide),
    OpenLogFile2Wide: Some(debugcontrol_OpenLogFile2Wide),
    GetSystemVersionValues: Some(debugcontrol_GetSystemVersionValues),
    GetSystemVersionString: Some(debugcontrol_GetSystemVersionString),
    GetSystemVersionStringWide: Some(debugcontrol_GetSystemVersionStringWide),
    GetContextStackTrace: Some(debugcontrol_GetContextStackTrace),
    OutputContextStackTrace: Some(debugcontrol_OutputContextStackTrace),
    GetStoredEventInformation: Some(debugcontrol_GetStoredEventInformation),
    GetManagedStatus: Some(debugcontrol_GetManagedStatus),
    GetManagedStatusWide: Some(debugcontrol_GetManagedStatusWide),
    ResetManagedStatus: Some(debugcontrol_ResetManagedStatus),
};

/// dbgeng.c:4391 `static const IDebugAdvanced3Vtbl debugadvancedvtbl`  (slot order: rust:types_amd64.rs)
pub static debugadvancedvtbl: IDebugAdvanced3Vtbl = IDebugAdvanced3Vtbl {
    QueryInterface: Some(debugadvanced_QueryInterface),
    AddRef: Some(debugadvanced_AddRef),
    Release: Some(debugadvanced_Release),
    GetThreadContext: Some(debugadvanced_GetThreadContext),
    SetThreadContext: Some(debugadvanced_SetThreadContext),
    Request: Some(debugadvanced_Request),
    GetSourceFileInformation: Some(debugadvanced_GetSourceFileInformation),
    FindSourceFileAndToken: Some(debugadvanced_FindSourceFileAndToken),
    GetSymbolInformation: Some(debugadvanced_GetSymbolInformation),
    GetSystemObjectInformation: Some(debugadvanced_GetSystemObjectInformation),
    GetSourceFileInformationWide: Some(debugadvanced_GetSourceFileInformationWide),
    FindSourceFileAndTokenWide: Some(debugadvanced_FindSourceFileAndTokenWide),
    GetSymbolInformationWide: Some(debugadvanced_GetSymbolInformationWide),
};

/// dbgeng.c:4638 `static const IDebugSystemObjectsVtbl debugsystemobjectsvtbl`  (slot order: rust:types_amd64.rs)
pub static debugsystemobjectsvtbl: IDebugSystemObjectsVtbl = IDebugSystemObjectsVtbl {
    QueryInterface: Some(debugsystemobjects_QueryInterface),
    AddRef: Some(debugsystemobjects_AddRef),
    Release: Some(debugsystemobjects_Release),
    GetEventThread: Some(debugsystemobjects_GetEventThread),
    GetEventProcess: Some(debugsystemobjects_GetEventProcess),
    GetCurrentThreadId: Some(debugsystemobjects_GetCurrentThreadId),
    SetCurrentThreadId: Some(debugsystemobjects_SetCurrentThreadId),
    SetCurrentProcessId: Some(debugsystemobjects_SetCurrentProcessId),
    GetNumberThreads: Some(debugsystemobjects_GetNumberThreads),
    GetTotalNumberThreads: Some(debugsystemobjects_GetTotalNumberThreads),
    GetThreadIdsByIndex: Some(debugsystemobjects_GetThreadIdsByIndex),
    GetThreadIdByProcessor: Some(debugsystemobjects_GetThreadIdByProcessor),
    GetCurrentThreadDataOffset: Some(debugsystemobjects_GetCurrentThreadDataOffset),
    GetThreadIdByDataOffset: Some(debugsystemobjects_GetThreadIdByDataOffset),
    GetCurrentThreadTeb: Some(debugsystemobjects_GetCurrentThreadTeb),
    GetThreadIdByTeb: Some(debugsystemobjects_GetThreadIdByTeb),
    GetCurrentThreadSystemId: Some(debugsystemobjects_GetCurrentThreadSystemId),
    GetThreadIdBySystemId: Some(debugsystemobjects_GetThreadIdBySystemId),
    GetCurrentThreadHandle: Some(debugsystemobjects_GetCurrentThreadHandle),
    GetThreadIdByHandle: Some(debugsystemobjects_GetThreadIdByHandle),
    GetNumberProcesses: Some(debugsystemobjects_GetNumberProcesses),
    GetProcessIdsByIndex: Some(debugsystemobjects_GetProcessIdsByIndex),
    GetCurrentProcessDataOffset: Some(debugsystemobjects_GetCurrentProcessDataOffset),
    GetProcessIdByDataOffset: Some(debugsystemobjects_GetProcessIdByDataOffset),
    GetCurrentProcessPeb: Some(debugsystemobjects_GetCurrentProcessPeb),
    GetProcessIdByPeb: Some(debugsystemobjects_GetProcessIdByPeb),
    GetCurrentProcessSystemId: Some(debugsystemobjects_GetCurrentProcessSystemId),
    GetProcessIdBySystemId: Some(debugsystemobjects_GetProcessIdBySystemId),
    GetCurrentProcessHandle: Some(debugsystemobjects_GetCurrentProcessHandle),
    GetProcessIdByHandle: Some(debugsystemobjects_GetProcessIdByHandle),
    GetCurrentProcessExecutableName: Some(debugsystemobjects_GetCurrentProcessExecutableName),
};
