use crate::mscoree::cordebug::CorDebug_Create;
use crate::mscoree::metahost::ICLRRuntimeInfo_GetRuntimeHost;
use crate::mscoree::metadata::MetaDataDispenser_CreateInstance;
use crate::mscoree::assembly::assembly_from_hmodule;
use crate::mscoree::assembly::assembly_get_native_entrypoint;
use crate::mscoree::assembly::assembly_get_vtable_fixups;
use crate::mscoree::assembly::assembly_release;
use crate::mscoree::config::free_parsed_config_file;
use crate::mscoree::metahost::get_file_from_strongname;
use crate::mscoree::metahost::get_root_domain;
use crate::mscoree::metahost::get_runtime_info;
use crate::mscoree::config::parse_config_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_6373E785AB3F: [u16; 6] = [0x0043u16, 0x006C, 0x0061, 0x0073, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_6B04803ED4D0: [u16; 11] = [
    0x0076u16, 0x0034, 0x002E, 0x0030, 0x002E, 0x0033, 0x0030, 0x0033, 0x0031, 0x0039,
    0x0000,
];
pub static RUSTCONV_WSTR_B426F9D7A813: [u16; 7] = [0x0053u16, 0x0065, 0x0072, 0x0076, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_C47BF7ED263F: [u16; 8] = [0x002Eu16, 0x0063, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_CA9ACE8D39AF: [u16; 9] = [0x0041u16, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_D7A3DA74DB86: [u16; 5] = [0x002Eu16, 0x0064, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_E08554D11F34: [u16; 9] = [0x0043u16, 0x006F, 0x0064, 0x0065, 0x0042, 0x0061, 0x0073, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

#[no_mangle]
pub static mut IID__AppDomain: GUID = _GUID {
    Data1: 0x5f696dc as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2b29 as ::core::ffi::c_ushort,
    Data3: 0x3663 as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut dll_fixup_heap: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut fixup_list_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut fixup_list_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut fixup_list_cs_debug.ProcessLocksList,
            Blink: &raw mut fixup_list_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut fixup_list_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const fixup_list_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut dll_fixups: list = list {
    next: ::core::ptr::null::<list>() as *mut list,
    prev: ::core::ptr::null::<list>() as *mut list,
};

#[no_mangle]
pub static mut private_path: *mut *mut WCHAR = ::core::ptr::null::<*mut WCHAR>() as *mut *mut WCHAR;


#[repr(C)]
#[derive(Copy, Clone)]
pub struct DomainEntry {
    pub entry: list,
    pub domain: *mut MonoDomain,
}
pub type PDomainEntry = *mut DomainEntry;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dll_fixup {
    pub entry: list,
    pub done: BOOL,
    pub dll: HMODULE,
    pub thunk_code: *mut core::ffi::c_void,
    pub fixup: *mut VTableFixup,
    pub vtable: *mut core::ffi::c_void,
    pub tokens: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct comclassredirect_data {
    pub size: ULONG,
    pub flags: ULONG,
    pub model: DWORD,
    pub clsid: GUID,
    pub alias: GUID,
    pub clsid2: GUID,
    pub tlbid: GUID,
    pub name_len: ULONG,
    pub name_offset: ULONG,
    pub progid_len: ULONG,
    pub progid_offset: ULONG,
    pub clrdata_len: ULONG,
    pub clrdata_offset: ULONG,
    pub miscstatus: DWORD,
    pub miscstatuscontent: DWORD,
    pub miscstatusthumbnail: DWORD,
    pub miscstatusicon: DWORD,
    pub miscstatusdocprint: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct clrclass_data {
    pub size: ULONG,
    pub res: [DWORD; 2],
    pub module_len: ULONG,
    pub module_offset: ULONG,
    pub name_len: ULONG,
    pub name_offset: ULONG,
    pub version_len: ULONG,
    pub version_offset: ULONG,
    pub res2: [DWORD; 2],
}

// The vtable fixup thunk is machine code, one layout per arch under `#include "pshpack1.h"`
// (BYTE-packed: the opcode bytes and their immediates must be adjacent). The translation
// kept only the x86_64 struct, NOT packed (so `mov function,%rax`'s 8-byte immediate was
// padded away from its opcode), and an empty template: every fixed-up vtable slot would
// have jumped into zero bytes. Hand-ported from all three arms of the C.
#[cfg(target_arch = "x86")]
pub const CAN_FIXUP_VTABLE: i32 = 1;

#[cfg(target_arch = "x86")]
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct vtable_fixup_thunk {
    /* push %ecx */
    pub i7: u8,
    /* sub $0x4,%esp */
    pub i1: [u8; 3],
    /* mov fixup,(%esp) */
    pub i2: [u8; 3],
    pub fixup: *mut dll_fixup,
    /* mov function,%eax */
    pub i3: u8,
    pub function: Option<unsafe extern "C" fn(*mut dll_fixup)>,
    /* call *%eax */
    pub i4: [u8; 2],
    /* pop %eax */
    pub i5: u8,
    /* pop %ecx */
    pub i8: u8,
    /* jmp *vtable_entry */
    pub i6: [u8; 2],
    pub vtable_entry: *mut core::ffi::c_void,
}

#[cfg(target_arch = "x86")]
static thunk_template: vtable_fixup_thunk = vtable_fixup_thunk {
    i7: 0x51,
    i1: [0x83, 0xec, 0x04],
    i2: [0xc7, 0x04, 0x24],
    fixup: core::ptr::null_mut(),
    i3: 0xb8,
    function: None,
    i4: [0xff, 0xd0],
    i5: 0x58,
    i8: 0x59,
    i6: [0xff, 0x25],
    vtable_entry: core::ptr::null_mut(),
};

#[cfg(target_arch = "x86_64")]
pub const CAN_FIXUP_VTABLE: i32 = 1;

#[cfg(target_arch = "x86_64")]
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct vtable_fixup_thunk {
    /* push %rbp; mov %rsp, %rbp; sub $0x80, %rsp */
    pub i1: [u8; 11],
    /* spill rcx/rdx/r8/r9 and xmm0-3 */
    pub i2: [u8; 40],
    /* mov function,%rax */
    pub i3: [u8; 2],
    pub function: Option<unsafe extern "C" fn(*mut dll_fixup)>,
    /* mov fixup,%rcx */
    pub i4: [u8; 2],
    pub fixup: *mut dll_fixup,
    /* call *%rax */
    pub i5: [u8; 2],
    /* reload rcx/rdx/r8/r9 and xmm0-3 */
    pub i6: [u8; 40],
    /* mov %rbp, %rsp; pop %rbp */
    pub i7: [u8; 4],
    /* mov vtable_entry, %rax */
    pub i8: [u8; 2],
    pub vtable_entry: *mut core::ffi::c_void,
    /* mov [%rax],%rax; jmp %rax */
    pub i9: [u8; 5],
}

#[cfg(target_arch = "x86_64")]
static thunk_template: vtable_fixup_thunk = vtable_fixup_thunk {
    i1: [0x55, 0x48, 0x89, 0xE5, 0x48, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00],
    i2: [
        0x48, 0x89, 0x4C, 0x24, 0x60, 0x48, 0x89, 0x54, 0x24, 0x68, 0x4C, 0x89, 0x44, 0x24, 0x70,
        0x4C, 0x89, 0x4C, 0x24, 0x78, 0x0F, 0x29, 0x44, 0x24, 0x20, 0x0F, 0x29, 0x4C, 0x24, 0x30,
        0x0F, 0x29, 0x54, 0x24, 0x40, 0x0F, 0x29, 0x5C, 0x24, 0x50,
    ],
    i3: [0x48, 0xB8],
    function: None,
    i4: [0x48, 0xB9],
    fixup: core::ptr::null_mut(),
    i5: [0xFF, 0xD0],
    i6: [
        0x48, 0x8B, 0x4C, 0x24, 0x60, 0x48, 0x8B, 0x54, 0x24, 0x68, 0x4C, 0x8B, 0x44, 0x24, 0x70,
        0x4C, 0x8B, 0x4C, 0x24, 0x78, 0x0F, 0x28, 0x44, 0x24, 0x20, 0x0F, 0x28, 0x4C, 0x24, 0x30,
        0x0F, 0x28, 0x54, 0x24, 0x40, 0x0F, 0x28, 0x5C, 0x24, 0x50,
    ],
    i7: [0x48, 0x89, 0xEC, 0x5D],
    i8: [0x48, 0xB8],
    vtable_entry: core::ptr::null_mut(),
    i9: [0x48, 0x8B, 0x00, 0xFF, 0xE0],
};

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub const CAN_FIXUP_VTABLE: i32 = 0;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vtable_fixup_thunk {
    pub fixup: *mut dll_fixup,
    pub function: Option<unsafe extern "C" fn(*mut dll_fixup)>,
    pub vtable_entry: *mut core::ffi::c_void,
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
static thunk_template: vtable_fixup_thunk = vtable_fixup_thunk {
    fixup: core::ptr::null_mut(),
    function: None,
    vtable_entry: core::ptr::null_mut(),
};

// Byte-exact against the C's pshpack1 layouts (sum of the members above).
#[cfg(target_arch = "x86")]
const _: () = core::assert!(core::mem::size_of::<vtable_fixup_thunk>() == 26);
#[cfg(target_arch = "x86_64")]
const _: () = core::assert!(core::mem::size_of::<vtable_fixup_thunk>() == 132);

// The C's statics hold raw pointers; a `static` needs Sync, which a const template has.
unsafe impl Sync for vtable_fixup_thunk {}

pub const CHARS_IN_GUID: i32 = 39;

unsafe extern "C" fn domain_attach(mut domain: *mut MonoDomain) -> *mut MonoDomain {
    let mut prev_domain: *mut MonoDomain = (mono_domain_get.unwrap_unchecked())();
    if prev_domain == domain {
        return core::ptr::null_mut();
    }
    (mono_thread_attach.unwrap_unchecked())(domain);
    return prev_domain;
}

unsafe extern "C" fn domain_restore(prev_domain: *mut MonoDomain) {
    if !prev_domain.is_null() {
        (mono_domain_set.unwrap_unchecked())(prev_domain, (FALSE as i32));
    }
}

unsafe extern "C" fn RuntimeHost_GetDefaultDomain(
    This: *mut RuntimeHost,
    mut config_path: *const WCHAR,
    result: *mut *mut MonoDomain,
) -> HRESULT {
    let mut exe_config: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut base_dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut base_dirA: *mut i8;
    let mut config_pathA: *mut i8;
    let mut slash: *mut i8;
    let mut res: HRESULT = S_OK;
    static mut configured_domain: BOOL = 0;

    *result = get_root_domain();

    EnterCriticalSection(&raw mut (*This).lock);

    'end: {
        if configured_domain != 0 {
            break 'end;
        }

        if config_path.is_null() {
            GetModuleFileNameW(core::ptr::null_mut(), exe_config.as_mut_ptr(), MAX_PATH);
            lstrcatW(exe_config.as_mut_ptr(), RUSTCONV_WSTR_C47BF7ED263F.as_ptr() as *const u16);

            config_path = exe_config.as_ptr();
        }

        config_pathA = WtoA(config_path);
        if config_pathA.is_null() {
            res = E_OUTOFMEMORY;
            break 'end;
        }

        GetModuleFileNameW(core::ptr::null_mut(), base_dir.as_mut_ptr(), ARRAY_SIZE!(base_dir));
        base_dirA = WtoA(base_dir.as_mut_ptr());
        if base_dirA.is_null() {
            free((config_pathA).cast());
            res = E_OUTOFMEMORY;
            break 'end;
        }

        slash = strrchr(base_dirA, b'\\' as i32) as *mut _;
        if !slash.is_null() {
            *slash.add(1 as usize) = 0 as i8;
        }

        (mono_domain_set_config.unwrap_unchecked())(*result, base_dirA, config_pathA);

        free((config_pathA).cast());
        free((base_dirA).cast());
    }

    configured_domain = (TRUE as i32);

    LeaveCriticalSection(&raw mut (*This).lock);

    res
}

unsafe extern "C" fn RuntimeHost_GetMethod(domain: *mut MonoDomain, assemblyname: *const i8, namespace: *const i8, typename: *const i8, methodname: *const i8, arg_count: i32, method: *mut *mut MonoMethod) -> BOOL {
    let mut assembly: *mut MonoAssembly = core::ptr::null_mut();
    let mut image: *mut MonoImage = core::ptr::null_mut();
    let mut klass: *mut MonoClass = core::ptr::null_mut();

    if assemblyname.is_null() {
        image = (mono_get_corlib.unwrap_unchecked())();
    } else {
        let mut status: MonoImageOpenStatus = MonoImageOpenStatus_MONO_IMAGE_OK;
        assembly = (mono_assembly_open.unwrap_unchecked())(assemblyname, core::ptr::addr_of_mut!(status));
        if assembly.is_null() {
            ERR!("Cannot load assembly %s, status=%i\n", assemblyname, status as u32);
            return (FALSE) as BOOL;
        }

        image = (mono_assembly_get_image.unwrap_unchecked())(assembly);
        if image.is_null() {
            ERR!("Couldn't get assembly image for %s\n", assemblyname);
            return (FALSE) as BOOL;
        }
    }

    klass = (mono_class_from_name.unwrap_unchecked())(image, namespace, typename);
    if klass.is_null() {
        ERR!("Couldn't get class %s.%s from image\n", namespace, typename);
        return (FALSE) as BOOL;
    }

    *method = (mono_class_get_method_from_name.unwrap_unchecked())(klass, methodname, arg_count);
    if (*method).is_null() {
        ERR!("Couldn't get method %s from class %s.%s\n", methodname, namespace, typename);
        return (FALSE) as BOOL;
    }

    (TRUE as i32)
}

unsafe extern "C" fn RuntimeHost_DoInvoke(This: *mut RuntimeHost, domain: *mut MonoDomain, methodname: *const core::ffi::c_char, method: *mut MonoMethod, obj: *mut MonoObject, args: *mut *mut core::ffi::c_void, result: *mut *mut MonoObject) -> HRESULT {
    let mut exc: *mut MonoObject = core::ptr::null_mut::<MonoObject>();
    static mut get_hresult: *const core::ffi::c_char = b"get_HResult\0" as *const u8 as *const core::ffi::c_char;
    *result = (mono_runtime_invoke.unwrap_unchecked())(method, obj as *mut core::ffi::c_void, args, &raw mut exc);
    if !exc.is_null() {
        let mut hr: HRESULT = 0;
        let mut hr_object: *mut MonoObject = core::ptr::null_mut::<MonoObject>();
        if methodname != get_hresult {
            hr = RuntimeHost_Invoke(
                This,
                domain,
                core::ptr::null::<core::ffi::c_char>(),
                b"System\0" as *const u8 as *const core::ffi::c_char,
                b"Exception\0" as *const u8 as *const core::ffi::c_char,
                get_hresult,
                exc,
                core::ptr::null_mut::<*mut core::ffi::c_void>(),
                0,
                &raw mut hr_object,
            );
            if hr >= 0 {
                hr = *((mono_object_unbox.unwrap_unchecked())(hr_object) as *mut HRESULT);
            }
            if hr >= 0 {
                hr = E_FAIL;
            }
        } else {
            hr = E_FAIL;
        }
        *result = core::ptr::null_mut::<MonoObject>();
        return hr;
    }
    return S_OK;
}

unsafe extern "C" fn RuntimeHost_Invoke(
    This: *mut RuntimeHost,
    domain: *mut MonoDomain,
    assemblyname: *const core::ffi::c_char,
    namespace: *const core::ffi::c_char,
    typename: *const core::ffi::c_char,
    methodname: *const core::ffi::c_char,
    obj: *mut MonoObject,
    args: *mut *mut core::ffi::c_void,
    arg_count: core::ffi::c_int,
    result: *mut *mut MonoObject,
) -> HRESULT {
    let mut method: *mut MonoMethod = core::ptr::null_mut::<MonoMethod>();
    let mut prev_domain: *mut MonoDomain = core::ptr::null_mut::<MonoDomain>();
    let mut hr: HRESULT = 0;

    *result = core::ptr::null_mut::<MonoObject>();

    prev_domain = domain_attach(domain);

    if RuntimeHost_GetMethod(
        domain,
        assemblyname,
        namespace,
        typename,
        methodname,
        arg_count,
        &raw mut method,
    ) == 0
    {
        domain_restore(prev_domain);
        return E_FAIL;
    }

    hr = RuntimeHost_DoInvoke(This, domain, methodname, method, obj, args, result);
    if hr < 0 {
        ERR!(
            "Method %s.%s:%s raised an exception, hr=%lx\n",
            namespace,
            typename,
            methodname,
            hr
        );
    }

    domain_restore(prev_domain);

    return hr;
}

unsafe extern "C" fn RuntimeHost_VirtualInvoke(
    This: *mut RuntimeHost,
    domain: *mut MonoDomain,
    assemblyname: *const core::ffi::c_char,
    namespace: *const core::ffi::c_char,
    typename: *const core::ffi::c_char,
    methodname: *const core::ffi::c_char,
    obj: *mut MonoObject,
    args: *mut *mut core::ffi::c_void,
    arg_count: core::ffi::c_int,
    result: *mut *mut MonoObject,
) -> HRESULT {
    let mut method: *mut MonoMethod = core::ptr::null_mut();
    let mut prev_domain: *mut MonoDomain = core::ptr::null_mut();
    let mut hr: HRESULT;

    *result = core::ptr::null_mut();

    if obj.is_null() {
        ERR!("\"this\" object cannot be null\n");
        return E_POINTER;
    }

    prev_domain = domain_attach(domain);

    if RuntimeHost_GetMethod(
        domain,
        assemblyname,
        namespace,
        typename,
        methodname,
        arg_count,
        &mut method,
    ) == 0
    {
        domain_restore(prev_domain);
        return E_FAIL;
    }

    method = (mono_object_get_virtual_method.unwrap_unchecked())(obj, method);
    if method.is_null() {
        ERR!(
            "Object {:p} does not support method {}.{}:{}\n",
            obj,
            namespace,
            typename,
            methodname
        );
        domain_restore(prev_domain);
        return E_FAIL;
    }

    hr = RuntimeHost_DoInvoke(This, domain, methodname, method, obj, args, result);
    if hr < 0 {
        ERR!(
            "Method {}.{}:{} raised an exception, hr={:x}\n",
            namespace,
            typename,
            methodname,
            hr
        );
    }

    domain_restore(prev_domain);

    hr
}

unsafe extern "C" fn RuntimeHost_GetObjectForIUnknown(
    This: *mut RuntimeHost,
    domain: *mut MonoDomain,
    mut unk: *mut IUnknown,
    obj: *mut *mut MonoObject,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut args: [*mut core::ffi::c_void; 1] =
        [core::ptr::null_mut::<core::ffi::c_void>(); 1];
    let mut result: *mut MonoObject = core::mem::zeroed();

    args[0] = core::ptr::addr_of_mut!(unk) as *mut core::ffi::c_void;
    hr = RuntimeHost_Invoke(
        This,
        domain,
        core::ptr::null::<core::ffi::c_char>(),
        b"System.Runtime.InteropServices\0".as_ptr() as *const core::ffi::c_char,
        b"Marshal\0".as_ptr() as *const core::ffi::c_char,
        b"GetObjectForIUnknown\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::null_mut::<MonoObject>(),
        args.as_mut_ptr(),
        1,
        core::ptr::addr_of_mut!(result),
    );

    if hr >= 0 {
        *obj = result;
    }
    return hr;
}

unsafe extern "C" fn RuntimeHost_AddDomain(
    This: *mut RuntimeHost,
    name: *const WCHAR,
    setup: *mut IUnknown,
    evidence: *mut IUnknown,
    result: *mut *mut MonoDomain,
) -> HRESULT {
    let mut res: HRESULT;
    let mut nameA: *mut ::core::ffi::c_char;
    let mut domain: *mut MonoDomain = ::core::ptr::null_mut::<MonoDomain>();
    let mut args: [*mut ::core::ffi::c_void; 3] =
        [::core::ptr::null_mut::<::core::ffi::c_void>(); 3];
    let mut new_domain: *mut MonoObject = ::core::ptr::null_mut::<MonoObject>();
    let mut id: *mut MonoObject = ::core::ptr::null_mut::<MonoObject>();

    res = RuntimeHost_GetDefaultDomain(This, ::core::ptr::null_mut(), &raw mut domain);
    if res < 0 {
        return res;
    }

    nameA = WtoA(name);
    if nameA.is_null() {
        return E_OUTOFMEMORY;
    }

    args[0] =
        (mono_string_new.unwrap_unchecked())(domain, nameA) as *mut ::core::ffi::c_void;
    free(nameA as *mut ::core::ffi::c_void);

    if args[0].is_null() {
        return E_OUTOFMEMORY;
    }

    if !evidence.is_null() {
        res = RuntimeHost_GetObjectForIUnknown(
            This,
            domain,
            evidence,
            (&raw mut args as *mut *mut ::core::ffi::c_void).offset(1 as isize)
                as *mut *mut MonoObject,
        );
        if res < 0 {
            return res;
        }
    } else {
        args[1] = ::core::ptr::null_mut();
    }

    if !setup.is_null() {
        res = RuntimeHost_GetObjectForIUnknown(
            This,
            domain,
            setup,
            (&raw mut args as *mut *mut ::core::ffi::c_void).offset(2 as isize)
                as *mut *mut MonoObject,
        );
        if res < 0 {
            return res;
        }
    } else {
        args[2] = ::core::ptr::null_mut();
    }

    res = RuntimeHost_Invoke(
        This,
        domain,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"System\0" as *const u8 as *const ::core::ffi::c_char,
        b"AppDomain\0" as *const u8 as *const ::core::ffi::c_char,
        b"CreateDomain\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<MonoObject>(),
        &raw mut args as *mut *mut ::core::ffi::c_void,
        3,
        &raw mut new_domain,
    );

    if res < 0 {
        return res;
    }

    // new_domain is a transparent proxy; retrieve its ID via a virtual call
    // (a regular invoke would bypass the proxy).
    res = RuntimeHost_VirtualInvoke(
        This,
        domain,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"System\0" as *const u8 as *const ::core::ffi::c_char,
        b"AppDomain\0" as *const u8 as *const ::core::ffi::c_char,
        b"get_Id\0" as *const u8 as *const ::core::ffi::c_char,
        new_domain,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        0,
        &raw mut id,
    );

    if res < 0 {
        return res;
    }

    *result = (mono_domain_get_by_id.unwrap_unchecked())(*((mono_object_unbox.unwrap_unchecked())(id) as *mut ::core::ffi::c_int));

    return S_OK;
}
unsafe extern "C" fn RuntimeHost_GetIUnknownForDomain(This: *mut RuntimeHost, domain: *mut MonoDomain, punk: *mut *mut IUnknown) -> HRESULT {
    let mut hr: HRESULT;
    let mut appdomain_object: *mut MonoObject = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();

    hr = RuntimeHost_Invoke(This, domain, core::ptr::null(), b"System\0".as_ptr() as *const i8, b"AppDomain\0".as_ptr() as *const i8, b"get_CurrentDomain\0".as_ptr() as *const i8,
        core::ptr::null_mut(), core::ptr::null_mut(), 0, &mut appdomain_object);

    if hr >= 0 {
        hr = RuntimeHost_GetIUnknownForObject(This, appdomain_object, &mut unk);
    }

    if hr >= 0 {
        hr = IUnknown_QueryInterface(unk, &IID__AppDomain, punk as *mut *mut core::ffi::c_void);

        IUnknown_Release(unk);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn RuntimeHost_ExitProcess(This: *mut RuntimeHost, mut exitcode: INT) {
    let mut hr: HRESULT;
    let mut args: [*mut core::ffi::c_void; 2] =
        [core::ptr::null_mut::<core::ffi::c_void>(); 2];
    let mut domain: *mut MonoDomain = core::ptr::null_mut::<MonoDomain>();
    let mut dummy: *mut MonoObject = core::ptr::null_mut::<MonoObject>();

    hr = RuntimeHost_GetDefaultDomain(This, core::ptr::null::<WCHAR>(), &raw mut domain);
    if hr < 0 {
        ERR!("Cannot get domain, hr=%lx\n", hr);
        return;
    }

    args[0] = &raw mut exitcode as *mut core::ffi::c_void;
    args[1] = core::ptr::null_mut();
    RuntimeHost_Invoke(
        This,
        domain,
        core::ptr::null::<core::ffi::c_char>(),
        b"System\0".as_ptr() as *const core::ffi::c_char,
        b"Environment\0".as_ptr() as *const core::ffi::c_char,
        b"Exit\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::null_mut::<MonoObject>(),
        &raw mut args as *mut *mut core::ffi::c_void,
        1,
        &raw mut dummy,
    );

    ERR!("Process should have exited\n");
}

unsafe extern "C" fn impl_from_ICLRRuntimeHost(iface: *mut ICLRRuntimeHost) -> *mut RuntimeHost {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(RuntimeHost, ICLRRuntimeHost_iface) as ULONG_PTR,
    ) as *mut RuntimeHost;
}

unsafe extern "C" fn impl_from_ICorRuntimeHost(iface: *mut ICorRuntimeHost) -> *mut RuntimeHost {
    return CONTAINING_RECORD!(iface, RuntimeHost, ICorRuntimeHost_iface);
}

unsafe extern "system" fn corruntimehost_QueryInterface(iface: *mut ICorRuntimeHost, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);

    if IsEqualGUID!(riid, &raw const IID_ICorRuntimeHost) != false ||
       IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }
    else
    {
        return E_NOINTERFACE;
    }

    ICorRuntimeHost_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn corruntimehost_AddRef(iface: *mut ICorRuntimeHost) -> ULONG {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);

    return InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
}

unsafe extern "system" fn corruntimehost_Release(iface: *mut ICorRuntimeHost) -> ULONG {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);
    let mut ref_: ULONG = 0;

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}
unsafe extern "system" fn corruntimehost_CreateLogicalThreadState(
    iface: *mut ICorRuntimeHost,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_DeleteLogicalThreadState(
    iface: *mut ICorRuntimeHost,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_SwitchInLogicalThreadState(
    iface: *mut ICorRuntimeHost,
    fiberCookie: *mut DWORD,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_SwitchOutLogicalThreadState(
    iface: *mut ICorRuntimeHost,
    fiberCookie: *mut *mut DWORD,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_LocksHeldByLogicalThread(
    iface: *mut ICorRuntimeHost,
    pCount: *mut DWORD,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_MapFile(
    iface: *mut ICorRuntimeHost,
    hFile: HANDLE,
    mapAddress: *mut HMODULE,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_GetConfiguration(
    iface: *mut ICorRuntimeHost,
    pConfiguration: *mut *mut ICorConfiguration,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn corruntimehost_Start(iface: *mut ICorRuntimeHost) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);
    let mut dummy: *mut MonoDomain = core::ptr::null_mut();

    return RuntimeHost_GetDefaultDomain(This, core::ptr::null(), &mut dummy);
}
unsafe extern "system" fn corruntimehost_Stop(iface: *mut ICorRuntimeHost) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn corruntimehost_CreateDomain(
    iface: *mut ICorRuntimeHost,
    friendlyName: LPCWSTR,
    identityArray: *mut IUnknown,
    appDomain: *mut *mut IUnknown,
) -> HRESULT {
    return ICorRuntimeHost_CreateDomainEx(
        iface,
        friendlyName,
        core::ptr::null_mut::<IUnknown>(),
        core::ptr::null_mut::<IUnknown>(),
        appDomain,
    );
}

unsafe extern "system" fn corruntimehost_GetDefaultDomain(
    iface: *mut ICorRuntimeHost,
    pAppDomain: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);
    let mut hr: HRESULT;
    let mut domain: *mut MonoDomain = core::ptr::null_mut();

    hr = RuntimeHost_GetDefaultDomain(This, core::ptr::null(), &mut domain);

    if hr >= 0 {
        hr = RuntimeHost_GetIUnknownForDomain(This, domain, pAppDomain);
    }

    hr
}
unsafe extern "system" fn corruntimehost_EnumDomains(
    iface: *mut ICorRuntimeHost,
    hEnum: *mut HDOMAINENUM,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_NextDomain(
    iface: *mut ICorRuntimeHost,
    hEnum: HDOMAINENUM,
    appDomain: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_CloseEnum(
    iface: *mut ICorRuntimeHost,
    hEnum: HDOMAINENUM,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn corruntimehost_CreateDomainEx(
    iface: *mut ICorRuntimeHost,
    friendlyName: LPCWSTR,
    setup: *mut IUnknown,
    evidence: *mut IUnknown,
    appDomain: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);
    let mut hr: HRESULT;
    let mut domain: *mut MonoDomain = core::ptr::null_mut();

    if friendlyName.is_null() || appDomain.is_null() {
        return E_POINTER;
    }
    if is_mono_started == 0 {
        return E_FAIL;
    }

    hr = RuntimeHost_AddDomain(This, friendlyName, setup, evidence, &mut domain);

    if hr >= 0 {
        hr = RuntimeHost_GetIUnknownForDomain(This, domain, appDomain);
    }

    return hr;
}
unsafe extern "system" fn corruntimehost_CreateDomainSetup(
    iface: *mut ICorRuntimeHost,
    appDomainSetup: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICorRuntimeHost(iface);
    let mut hr: HRESULT;
    let mut domain: *mut MonoDomain = core::ptr::null_mut();
    let mut obj: *mut MonoObject = core::ptr::null_mut();
    static classnameW: [u16; 31] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x002E, 0x0041, 0x0070, 0x0070,
    0x0044, 0x006F, 0x006D, 0x0061, 0x0069, 0x006E, 0x0053, 0x0065, 0x0074, 0x0075,
    0x0070, 0x002C, 0x006D, 0x0073, 0x0063, 0x006F, 0x0072, 0x006C, 0x0069, 0x0062,
    0x0000,
];

    hr = RuntimeHost_GetDefaultDomain(This, core::ptr::null(), &mut domain);

    if hr >= 0 {
        hr = RuntimeHost_CreateManagedInstance(This, classnameW.as_ptr(), domain, &mut obj);
    }

    if hr >= 0 {
        hr = RuntimeHost_GetIUnknownForObject(This, obj, appDomainSetup);
    }

    return hr;
}
unsafe extern "system" fn corruntimehost_CreateEvidence(
    iface: *mut ICorRuntimeHost,
    evidence: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_UnloadDomain(
    iface: *mut ICorRuntimeHost,
    appDomain: *mut IUnknown,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn corruntimehost_CurrentDomain(
    iface: *mut ICorRuntimeHost,
    appDomain: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("stub %p\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn CLRRuntimeHost_QueryInterface(
    iface: *mut ICLRRuntimeHost,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICLRRuntimeHost(iface);

    if IsEqualGUID!(riid, &raw const IID_ICLRRuntimeHost) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    ICLRRuntimeHost_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn CLRRuntimeHost_AddRef(iface: *mut ICLRRuntimeHost) -> ULONG {
    let This: *mut RuntimeHost = impl_from_ICLRRuntimeHost(iface);
    return ICorRuntimeHost_AddRef(core::ptr::addr_of_mut!((*This).ICorRuntimeHost_iface));
}

unsafe extern "system" fn CLRRuntimeHost_Release(iface: *mut ICLRRuntimeHost) -> ULONG {
    let This: *mut RuntimeHost = impl_from_ICLRRuntimeHost(iface);
    return ICorRuntimeHost_Release(core::ptr::addr_of_mut!((*This).ICorRuntimeHost_iface));
}

unsafe extern "system" fn CLRRuntimeHost_Start(iface: *mut ICLRRuntimeHost) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICLRRuntimeHost(iface);
    let mut dummy: *mut MonoDomain = core::ptr::null_mut();

    return RuntimeHost_GetDefaultDomain(This, core::ptr::null(), &mut dummy);
}
unsafe extern "system" fn CLRRuntimeHost_Stop(iface: *mut ICLRRuntimeHost) -> HRESULT {
    // FIXME("(%p)\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_SetHostControl(
    iface: *mut ICLRRuntimeHost,
    pHostControl: *mut IHostControl,
) -> HRESULT {
    // FIXME("(%p,%p)\n", iface, pHostControl);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_GetCLRControl(
    iface: *mut ICLRRuntimeHost,
    pCLRControl: *mut *mut ICLRControl,
) -> HRESULT {
    // FIXME("(%p,%p)\n", iface, pCLRControl);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_UnloadAppDomain(
    iface: *mut ICLRRuntimeHost,
    dwAppDomainId: DWORD,
    fWaitUntilDone: BOOL,
) -> HRESULT {
    // FIXME("(%p,%lu,%i)\n", iface, dwAppDomainId, fWaitUntilDone);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_ExecuteInAppDomain(
    iface: *mut ICLRRuntimeHost,
    dwAppDomainId: DWORD,
    pCallback: FExecuteInAppDomainCallback,
    cookie: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%lu,%p,%p)\n", iface, dwAppDomainId, pCallback, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_GetCurrentAppDomainId(
    iface: *mut ICLRRuntimeHost,
    pdwAppDomainId: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p)\n", iface, pdwAppDomainId);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_ExecuteApplication(
    iface: *mut ICLRRuntimeHost,
    pwzAppFullName: LPCWSTR,
    dwManifestPaths: DWORD,
    ppwzManifestPaths: *mut LPCWSTR,
    dwActivationData: DWORD,
    ppwzActivationData: *mut LPCWSTR,
    pReturnValue: *mut i32,
) -> HRESULT {
    // FIXME("(%p,%s,%lu,%lu)\n", iface, debugstr_w(pwzAppFullName), dwManifestPaths, dwActivationData);
    E_NOTIMPL
}
unsafe extern "system" fn CLRRuntimeHost_ExecuteInDefaultAppDomain(
    iface: *mut ICLRRuntimeHost,
    pwzAssemblyPath: LPCWSTR,
    pwzTypeName: LPCWSTR,
    pwzMethodName: LPCWSTR,
    pwzArgument: LPCWSTR,
    pReturnValue: *mut DWORD,
) -> HRESULT {
    let This: *mut RuntimeHost = impl_from_ICLRRuntimeHost(iface);
    let mut hr: HRESULT;
    let mut domain: *mut MonoDomain = core::ptr::null_mut();
    let mut prev_domain: *mut MonoDomain;
    let mut result: *mut MonoObject = core::ptr::null_mut();
    let mut str: *mut MonoString = core::ptr::null_mut();
    let mut filenameA: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut classA: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut methodA: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut argsA: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ns: *mut core::ffi::c_char = core::ptr::null_mut();

    hr = RuntimeHost_GetDefaultDomain(This, core::ptr::null(), &raw mut domain);

    if hr < 0 {
        return hr;
    }

    prev_domain = domain_attach(domain);

    if hr >= 0 {
        filenameA = WtoA(pwzAssemblyPath as *const WCHAR);
        if filenameA.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        classA = WtoA(pwzTypeName as *const WCHAR);
        if classA.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        ns = strrchr(classA, '.' as core::ffi::c_int) as *mut _;
        if !ns.is_null() {
            *ns = 0;
        } else {
            hr = E_INVALIDARG;
        }
    }

    if hr >= 0 {
        methodA = WtoA(pwzMethodName as *const WCHAR);
        if methodA.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    /* The .NET function we are calling has the following declaration
     *   public static int functionName(String param)
     */
    if hr >= 0 {
        argsA = WtoA(pwzArgument as *const WCHAR);
        if argsA.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        str = (mono_string_new.unwrap_unchecked())(domain, argsA);
        if str.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        hr = RuntimeHost_Invoke(
            This,
            domain,
            filenameA,
            classA,
            ns.offset(1),
            methodA,
            core::ptr::null_mut(),
            &raw mut str as *mut *mut core::ffi::c_void,
            1,
            &raw mut result,
        );
    }

    if hr >= 0 {
        *pReturnValue = *((mono_object_unbox.unwrap_unchecked())(result) as *mut DWORD);
    }

    domain_restore(prev_domain);

    free(filenameA as *mut core::ffi::c_void);
    free(classA as *mut core::ffi::c_void);
    free(argsA as *mut core::ffi::c_void);
    free(methodA as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "C" fn RuntimeHost_CreateManagedInstance(This: *mut RuntimeHost, name: LPCWSTR, mut domain: *mut MonoDomain, result: *mut *mut MonoObject) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut nameA: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut type_0: *mut MonoType = ::core::ptr::null_mut();
    let mut klass: *mut MonoClass = ::core::ptr::null_mut();
    let mut obj: *mut MonoObject = ::core::ptr::null_mut();
    let mut prev_domain: *mut MonoDomain;

    if domain.is_null() {
        hr = RuntimeHost_GetDefaultDomain(This, ::core::ptr::null(), &raw mut domain);
    }

    if hr < 0 {
        return hr;
    }

    prev_domain = domain_attach(domain);

    if hr >= 0 {
        nameA = WtoA(name as *const WCHAR);
        if nameA.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        type_0 = (mono_reflection_type_from_name.unwrap_unchecked())(
            nameA,
            ::core::ptr::null_mut::<MonoImage>(),
        );
        if type_0.is_null() {
            ERR!(
                "Cannot find type %s\n",
                debugstr_w(name as *const WCHAR)
            );
            hr = E_FAIL;
        }
    }

    if hr >= 0 {
        klass = (mono_class_from_mono_type.unwrap_unchecked())(type_0);
        if klass.is_null() {
            ERR!(
                "Cannot convert type %s to a class\n",
                debugstr_w(name as *const WCHAR)
            );
            hr = E_FAIL;
        }
    }

    if hr >= 0 {
        obj = (mono_object_new.unwrap_unchecked())(domain, klass);
        if obj.is_null() {
            ERR!(
                "Cannot allocate object of type %s\n",
                debugstr_w(name as *const WCHAR)
            );
            hr = E_FAIL;
        }
    }

    if hr >= 0 {
        /* FIXME: Detect exceptions from the constructor? */
        (mono_runtime_object_init.unwrap_unchecked())(obj);
        *result = obj;
    }

    domain_restore(prev_domain);

    free(nameA as *mut ::core::ffi::c_void);

    hr
}
#[no_mangle]
pub unsafe extern "C" fn RuntimeHost_GetIUnknownForObject(This: *mut RuntimeHost, mut obj: *mut MonoObject, ppUnk: *mut *mut IUnknown) -> HRESULT {
    let mut domain: *mut MonoDomain;
    let mut result: *mut MonoObject = core::mem::zeroed();
    let mut hr: HRESULT;

    domain = (mono_object_get_domain.unwrap_unchecked())(obj);

    hr = RuntimeHost_Invoke(This, domain, core::ptr::null(), b"System.Runtime.InteropServices\0".as_ptr() as *const i8, b"Marshal\0".as_ptr() as *const i8, b"GetIUnknownForObject\0".as_ptr() as *const i8,
        core::ptr::null_mut(), &raw mut obj as *mut *mut core::ffi::c_void, 1, &raw mut result);

    if hr >= 0 {
        *ppUnk = *((mono_object_unbox.unwrap_unchecked())(result) as *mut *mut IUnknown);
    } else {
        *ppUnk = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "C" fn get_utf8_args(argc: *mut i32, argv: *mut *mut *mut i8) {
    let mut argvw: *mut *mut u16 = core::ptr::null_mut();
    let mut size: i32 = 0;
    let mut i: i32;
    let mut current_arg: *mut i8;

    argvw = CommandLineToArgvW(GetCommandLineW() as *const u16, argc) as *mut *mut u16;

    i = 0;
    while i < *argc {
        size += core::mem::size_of::<*mut i8>() as i32;
        size += WideCharToMultiByte(
            CP_UTF8,
            0,
            *argvw.offset(i as isize) as *const u16,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        i += 1;
    }
    size += core::mem::size_of::<*mut i8>() as i32;

    *argv = malloc(size as usize) as *mut *mut i8;
    current_arg = (*argv).offset(*argc as isize).offset(1 as isize) as *mut i8;

    i = 0;
    while i < *argc {
        *(*argv).offset(i as isize) = current_arg;
        current_arg = current_arg.offset(WideCharToMultiByte(
            CP_UTF8,
            0,
            *argvw.offset(i as isize) as *const u16,
            -1,
            current_arg,
            size,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as isize);
        i += 1;
    }

    *(*argv).offset(*argc as isize) = core::ptr::null_mut();

    LocalFree(argvw as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn GetTokenForVTableEntry(hinst: HINSTANCE, ppVTEntry: *mut *mut BYTE) -> DWORD {
    let mut fixup: *mut dll_fixup;
    let mut result: DWORD = 0;
    let mut rva: DWORD;
    let mut i: i32;

    rva = (ppVTEntry as *mut BYTE).offset_from(hinst as *mut BYTE) as DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!(fixup_list_cs));
    fixup = (dll_fixups.next as *mut u8).sub(core::mem::offset_of!(dll_fixup, entry)) as *mut dll_fixup;
    'outer: while core::ptr::addr_of_mut!((*fixup).entry) != core::ptr::addr_of_mut!(dll_fixups) {
        'body: {
            if (*fixup).dll != hinst {
                break 'body;
            }
            if rva < (*(*fixup).fixup).rva
                || rva - (*(*fixup).fixup).rva >= (*(*fixup).fixup).count as DWORD * (core::mem::size_of::<ULONG_PTR>() as DWORD)
            {
                break 'body;
            }
            i = ((rva - (*(*fixup).fixup).rva) / (core::mem::size_of::<ULONG_PTR>() as DWORD)) as i32;
            result = *((*fixup).tokens as *mut ULONG_PTR).offset(i as isize) as DWORD;
            break 'outer;
        }
        fixup = ((*fixup).entry.next as *mut u8).sub(core::mem::offset_of!(dll_fixup, entry)) as *mut dll_fixup;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(fixup_list_cs));

    return result;
}

unsafe extern "C" fn ReallyFixupVTable(fixup: *mut dll_fixup) {
    let mut hr: HRESULT = S_OK;
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut host: *mut RuntimeHost = core::ptr::null_mut();
    let mut filenameA: *mut i8 = core::ptr::null_mut();
    let mut image: *mut MonoImage = core::ptr::null_mut();
    let mut assembly: *mut MonoAssembly = core::ptr::null_mut();
    let mut status: MonoImageOpenStatus = 0;
    let mut domain: *mut MonoDomain = core::ptr::null_mut();

    if (*fixup).done != 0 {
        return;
    }

    GetModuleFileNameW((*fixup).dll, filename.as_mut_ptr(), MAX_PATH);

    filenameA = WtoA(filename.as_mut_ptr());
    if filenameA.is_null() {
        hr = E_OUTOFMEMORY;
    }

    if hr >= 0 {
        hr = get_runtime_info(
            filename.as_mut_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            0,
            (FALSE) as BOOL,
            &mut info,
        );
    }

    if hr >= 0 {
        hr = ICLRRuntimeInfo_GetRuntimeHost(info, &mut host);
    }

    if hr >= 0 {
        hr = RuntimeHost_GetDefaultDomain(host, core::ptr::null_mut(), &mut domain);
    }

    if hr >= 0 {
        let mut prev_domain: *mut MonoDomain;

        prev_domain = domain_attach(domain);

        assembly = (mono_assembly_open.unwrap_unchecked())(filenameA, &mut status);

        if !assembly.is_null() {
            let mut i: i32;

            // Mono needs an image that belongs to an assembly.
            image = (mono_assembly_get_image.unwrap_unchecked())(assembly);

            // `#if __x86_64__ COR_VTABLE_64BIT #else COR_VTABLE_32BIT`: the translation emptied
            // the 64-bit arm and tested 32BIT on every arch.
            #[cfg(target_arch = "x86_64")]
            let width = COR_VTABLE_64BIT as WORD;
            #[cfg(not(target_arch = "x86_64"))]
            let width = COR_VTABLE_32BIT as WORD;
            if (*(*fixup).fixup).type_ & width != 0 {
                let vtable = (*fixup).vtable as *mut *mut core::ffi::c_void;
                let tokens = (*fixup).tokens as *mut ULONG_PTR;
                i = 0;
                while i < (*(*fixup).fixup).count as i32 {
                    *vtable.offset(i as isize) = (mono_marshal_get_vtfixup_ftnptr.unwrap_unchecked())(
                        image,
                        (*tokens.offset(i as isize)) as u32,
                        (*(*fixup).fixup).type_,
                    );
                    i += 1;
                }
            }

            (*fixup).done = (TRUE as i32);
        }

        domain_restore(prev_domain);
    }

    if !info.is_null() {
        ICLRRuntimeInfo_Release(info);
    }

    free((filenameA).cast());

    if (*fixup).done == 0 {
        ERR!("unable to fixup vtable, hr=%lx, status=%d\n", hr, status);
        // If we returned now, we'd get an infinite loop.
        assert!(0);
    }
}

unsafe extern "C" fn FixupVTableEntry(hmodule: HMODULE, vtable_fixup: *mut VTableFixup) {
    let mut fixup: *mut dll_fixup = malloc((::core::mem::size_of::<dll_fixup>() as SIZE_T) as _) as *mut dll_fixup;

    (*fixup).dll = hmodule;
    (*fixup).thunk_code = HeapAlloc(dll_fixup_heap, 0, (::core::mem::size_of::<vtable_fixup_thunk>() as SIZE_T).wrapping_mul((*vtable_fixup).count as SIZE_T)) as *mut ::core::ffi::c_void;
    (*fixup).fixup = vtable_fixup;
    (*fixup).vtable = (hmodule as *mut BYTE).offset((*vtable_fixup).rva as isize) as *mut ::core::ffi::c_void;
    (*fixup).done = FALSE as BOOL;

    // `#if __x86_64__ COR_VTABLE_64BIT #else COR_VTABLE_32BIT`: the translation required BOTH
    // bits (`&&` across the two #if arms), so no real image was ever fixed up.
    #[cfg(target_arch = "x86_64")]
    let width = COR_VTABLE_64BIT as ::core::ffi::c_int;
    #[cfg(not(target_arch = "x86_64"))]
    let width = COR_VTABLE_32BIT as ::core::ffi::c_int;
    if (*vtable_fixup).type_ as ::core::ffi::c_int & width != 0 {
        let vtable: *mut *mut ::core::ffi::c_void = (*fixup).vtable as *mut *mut ::core::ffi::c_void;
        let mut tokens: *mut ULONG_PTR = ::core::ptr::null_mut::<ULONG_PTR>();
        let mut i: ::core::ffi::c_int = 0;
        let thunks: *mut vtable_fixup_thunk = (*fixup).thunk_code as *mut vtable_fixup_thunk;

        tokens = malloc(((::core::mem::size_of::<ULONG_PTR>() as SIZE_T).wrapping_mul((*vtable_fixup).count as SIZE_T)) as _) as *mut ULONG_PTR;
        (*fixup).tokens = tokens as *mut ::core::ffi::c_void;
        memcpy(tokens as *mut ::core::ffi::c_void, vtable as *const ::core::ffi::c_void, ((::core::mem::size_of::<ULONG_PTR>() as SIZE_T).wrapping_mul((*vtable_fixup).count as SIZE_T)) as _);
        i = 0 as ::core::ffi::c_int;
        while i < (*vtable_fixup).count as ::core::ffi::c_int {
            *thunks.offset(i as isize) = thunk_template;
            (*thunks.offset(i as isize)).fixup = fixup;
            (*thunks.offset(i as isize)).function = Some(ReallyFixupVTable as unsafe extern "C" fn(*mut dll_fixup));
            (*thunks.offset(i as isize)).vtable_entry = vtable.offset(i as isize) as *mut ::core::ffi::c_void;
            *vtable.offset(i as isize) = thunks.offset(i as isize) as *mut ::core::ffi::c_void;
            i += 1;
        }
    } else {
        ERR!("unsupported vtable fixup flags %x\n", (*vtable_fixup).type_ as ::core::ffi::c_int);
        HeapFree(dll_fixup_heap, 0, (*fixup).thunk_code as PVOID);
        free(fixup as *mut ::core::ffi::c_void);
        return;
    }

    EnterCriticalSection(&raw mut fixup_list_cs);
    list_add_tail(&raw mut dll_fixups, &raw mut (*fixup).entry);
    LeaveCriticalSection(&raw mut fixup_list_cs);
}

unsafe extern "C" fn FixupVTable_Assembly(hmodule: HMODULE, assembly: *mut ASSEMBLY) {
    let mut vtable_fixups: *mut VTableFixup = core::ptr::null_mut();
    let mut vtable_fixup_count: ULONG = 0;
    let mut i: ULONG;

    assembly_get_vtable_fixups(assembly, &mut vtable_fixups, &mut vtable_fixup_count);
    if CAN_FIXUP_VTABLE != 0 {
        i = 0;
        while i < vtable_fixup_count {
            FixupVTableEntry(hmodule, vtable_fixups.add(i as usize));
            i += 1;
        }
    } else if vtable_fixup_count != 0 {
        FIXME!("cannot fixup vtable; expect a crash\n");
    }
}

unsafe extern "C" fn FixupVTable(mut hmodule: HMODULE) {
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut::<ASSEMBLY>();
    let mut hr: HRESULT;
    hr = assembly_from_hmodule(&raw mut assembly, hmodule);
    if hr >= 0 {
        FixupVTable_Assembly(hmodule, assembly);
        assembly_release(assembly);
    } else {
        ERR!("failed to read CLR headers, hr=%lx\n", hr);
    }
}

#[no_mangle]
pub unsafe extern "system" fn _CorExeMain() -> i32 {
    static dotconfig: [u16; 8] = [0x002Eu16, 0x0063, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];
    static scW: [u16; 2] = [0x003Bu16, 0x0000];
    let mut exit_code: i32;
    let mut argc: i32 = 0;
    let mut argv: *mut *mut i8 = core::ptr::null_mut();
    let mut domain: *mut MonoDomain = core::ptr::null_mut();
    let mut image: *mut MonoImage;
    let mut status: MonoImageOpenStatus = core::mem::zeroed();
    let mut assembly: *mut MonoAssembly = core::ptr::null_mut();
    let mut filename: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut config_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut temp: *mut WCHAR;
    let mut priv_path: *mut *mut WCHAR;
    let mut config_file_dir_size: SIZE_T;
    let mut filenameA: *mut i8;
    let mut info: *mut ICLRRuntimeInfo = core::mem::zeroed();
    let mut host: *mut RuntimeHost = core::mem::zeroed();
    let mut parsed_config: parsed_config_file = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut i: i32;
    let mut number_of_private_paths: i32 = 0;

    get_utf8_args(&mut argc, &mut argv);

    GetModuleFileNameW(core::ptr::null_mut(), filename.as_mut_ptr(), MAX_PATH);

    filenameA = WtoA(filename.as_mut_ptr());
    if filenameA.is_null() {
        free(argv as *mut _);
        return -1;
    }

    FixupVTable(GetModuleHandleW(core::ptr::null()));

    wcscpy(config_file.as_mut_ptr(), filename.as_mut_ptr());
    wcscat(config_file.as_mut_ptr(), dotconfig.as_ptr());

    hr = parse_config_file(config_file.as_mut_ptr(), &mut parsed_config);
    if hr >= 0 && !parsed_config.private_path.is_null() && *parsed_config.private_path.add(0) != 0 {
        i = 0;
        while *parsed_config.private_path.add(i as usize) != 0 {
            if *parsed_config.private_path.add(i as usize) == b';' as u16 {
                number_of_private_paths += 1;
            }
            i += 1;
        }
        if *parsed_config.private_path.add(wcslen(parsed_config.private_path) - 1) != b';' as u16 {
            number_of_private_paths += 1;
        }
        config_file_dir_size = ((wcsrchr(config_file.as_mut_ptr(), b'\\' as u16) as usize - config_file.as_mut_ptr() as usize) / 2 + 1) as SIZE_T;
        priv_path = malloc(((number_of_private_paths + 1) as usize) * core::mem::size_of::<*mut WCHAR>()) as *mut *mut WCHAR;
        /* wcstok ignores trailing semicolons */

        temp = wcstok(parsed_config.private_path, scW.as_ptr());

        i = 0;
        while i < number_of_private_paths {
            *priv_path.add(i as usize) = malloc(((config_file_dir_size + (wcslen(temp) as usize) as SIZE_T + 1) * 2) as _) as *mut WCHAR;
            memcpy(*priv_path.add(i as usize) as *mut _, config_file.as_ptr() as *const _, (config_file_dir_size * 2) as _);
            wcscpy((*priv_path.add(i as usize)).add((config_file_dir_size) as _), temp);

            temp = wcstok(core::ptr::null_mut(), scW.as_ptr());

            i += 1;
        }
        *priv_path.add(number_of_private_paths as usize) = core::ptr::null_mut();
        if !InterlockedCompareExchangePointer(&mut private_path as *mut _ as *mut _, priv_path as *mut _, core::ptr::null_mut()).is_null() {
            ERR!("private_path was already set\n");
        }
    }

    free_parsed_config_file(&mut parsed_config);

    hr = get_runtime_info(filename.as_ptr(), core::ptr::null(), core::ptr::null(), core::ptr::null_mut(), 0, 0, (FALSE) as BOOL, &mut info);

    if hr >= 0 {
        hr = ICLRRuntimeInfo_GetRuntimeHost(info, &mut host);

        if hr >= 0 {
            hr = RuntimeHost_GetDefaultDomain(host, config_file.as_ptr(), &mut domain);
        }

        if hr >= 0 {
            image = (mono_image_open_from_module_handle.unwrap_unchecked())(GetModuleHandleW(core::ptr::null()), filenameA, 1, &mut status);

            if !image.is_null() {
                assembly = (mono_assembly_load_from.unwrap_unchecked())(image, filenameA, &mut status);
            }

            if !assembly.is_null() {
                (mono_callspec_set_assembly.unwrap_unchecked())(assembly);

                exit_code = (mono_jit_exec.unwrap_unchecked())(domain, assembly, argc, argv);
            } else {
                ERR!("couldn't load %s, status=%d\n", debugstr_w(filename.as_ptr()), status);
                exit_code = -1;
            }
        } else {
            exit_code = -1;
        }

        ICLRRuntimeInfo_Release(info);
    } else {
        exit_code = -1;
    }

    free(argv as *mut _);

    if !domain.is_null() {
        (mono_thread_manage.unwrap_unchecked())();
        (mono_runtime_quit.unwrap_unchecked())();
    }

    ExitProcess((exit_code) as UINT);

    exit_code
}

#[no_mangle]
pub unsafe extern "system" fn _CorDllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = assembly_from_hmodule(&mut assembly, hinstDLL);
    if hr >= 0 {
        let mut NativeEntryPoint: NativeEntryPointFunc = None;

        assembly_get_native_entrypoint(assembly, &mut NativeEntryPoint);
        if fdwReason == DLL_PROCESS_ATTACH {
            if NativeEntryPoint.is_none() {
                DisableThreadLibraryCalls(hinstDLL);
            }
            FixupVTable_Assembly(hinstDLL, assembly);
        }
        assembly_release(assembly);
        /* FIXME: clean up the vtables on DLL_PROCESS_DETACH */
        if let Some(entry) = NativeEntryPoint {
            return (NativeEntryPoint.unwrap_unchecked())(hinstDLL, fdwReason, lpvReserved);
        }
    } else {
        ERR!("failed to read CLR headers, hr=%lx\n", hr);
    }

    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn runtimehost_init() {
    dll_fixup_heap = HeapCreate(HEAP_CREATE_ENABLE_EXECUTE, 0, 0);
    list_init(core::ptr::addr_of_mut!(dll_fixups));
}
#[no_mangle]
pub unsafe extern "C" fn runtimehost_uninit() {
    let mut fixup: *mut dll_fixup;
    let mut fixup2: *mut dll_fixup;
    HeapDestroy(dll_fixup_heap);
    fixup = (dll_fixups.next as *mut u8).offset(
        -(core::mem::offset_of!(dll_fixup, entry) as isize),
    ) as *mut dll_fixup;
    fixup2 = ((*fixup).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(dll_fixup, entry) as isize),
    ) as *mut dll_fixup;
    while core::ptr::addr_of_mut!((*fixup).entry) != core::ptr::addr_of_mut!(dll_fixups) {
        free((*fixup).tokens);
        free(fixup as *mut core::ffi::c_void);
        fixup = fixup2;
        fixup2 = ((*fixup).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(dll_fixup, entry) as isize),
        ) as *mut dll_fixup;
    }
}
#[no_mangle]
pub unsafe extern "C" fn RuntimeHost_Construct(runtime_version: *mut CLRRuntimeInfo, result: *mut *mut RuntimeHost) -> HRESULT {
    let mut This: *mut RuntimeHost;

    This = (malloc(core::mem::size_of::<RuntimeHost>())).cast();
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).ICorRuntimeHost_iface.lpVtbl = core::ptr::addr_of!(corruntimehost_vtbl) as *const ICorRuntimeHostVtbl;
    (*This).ICLRRuntimeHost_iface.lpVtbl = core::ptr::addr_of!(CLRHostVtbl) as *const ICLRRuntimeHostVtbl;

    (*This).ref_ = 1 as LONG;
    (*This).version = runtime_version;
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*This).lock), 0 as DWORD, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD);
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (b"__FILE__: RuntimeHost.lock\0".as_ptr() as *const i8) as DWORD_PTR;

    *result = This;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn RuntimeHost_GetInterface(This: *mut RuntimeHost, clsid: *const CLSID, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CorRuntimeHost)) {
        unk = core::ptr::addr_of_mut!((*This).ICorRuntimeHost_iface) as *mut IUnknown;
        IUnknown_AddRef(unk);
    } else if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CLRRuntimeHost)) {
        unk = core::ptr::addr_of_mut!((*This).ICLRRuntimeHost_iface) as *mut IUnknown;
        IUnknown_AddRef(unk);
    } else if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CorMetaDataDispenser))
        || IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CorMetaDataDispenserRuntime))
    {
        hr = MetaDataDispenser_CreateInstance(core::ptr::addr_of_mut!(unk));
        if hr < 0 {
            return hr;
        }
    } else if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CLRDebuggingLegacy)) {
        hr = CorDebug_Create(
            core::ptr::addr_of_mut!((*This).ICLRRuntimeHost_iface),
            core::ptr::addr_of_mut!(unk),
        );
        if hr < 0 {
            return hr;
        }
    } else {
        unk = core::ptr::null_mut();
    }

    if !unk.is_null() {
        hr = IUnknown_QueryInterface(unk, riid, ppv);

        IUnknown_Release(unk);

        return hr;
    } else {
        FIXME!("not implemented for class %s\n", debugstr_guid(clsid));
    }

    CLASS_E_CLASSNOTAVAILABLE
}

unsafe extern "C" fn try_create_registration_free_com(clsid: REFIID, classname: *mut WCHAR, classname_size: UINT, filename: *mut WCHAR, filename_size: UINT) -> BOOL {
    let mut guid_info: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();
    guid_info.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
    let mut assembly_info: *mut ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION = core::ptr::null_mut();
    let mut bytes_assembly_info: SIZE_T = 0;
    let mut redirect_data: *mut comclassredirect_data;
    let mut class_data: *mut clrclass_data;
    let mut ptr_name: *mut core::ffi::c_void;
    let mut ptr_path_start: *const WCHAR;
    let mut ptr_path_end: *const WCHAR;
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut str_dll: [u16; 5] = [0x002Eu16, 0x0064, 0x006C, 0x006C, 0x0000];
    let mut ret: BOOL = (FALSE) as BOOL;

    'end: {
        if FindActCtxSectionGuid(FIND_ACTCTX_SECTION_KEY_RETURN_HACTCTX, core::ptr::null(), ACTIVATION_CONTEXT_SECTION_COM_SERVER_REDIRECTION, clsid, &mut guid_info) == 0 {
            let error: DWORD = GetLastError();
            if error != ERROR_SXS_KEY_NOT_FOUND {
                ERR!("Failed to find guid: %ld\n", error);
            }
            break 'end;
        }

        QueryActCtxW(0, guid_info.hActCtx, (&raw mut guid_info.ulAssemblyRosterIndex).cast(), AssemblyDetailedInformationInActivationContext, core::ptr::null_mut(), 0, &mut bytes_assembly_info);
        assembly_info = malloc((bytes_assembly_info) as _) as *mut ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION;
        if QueryActCtxW(0, guid_info.hActCtx, (&raw mut guid_info.ulAssemblyRosterIndex).cast(),
            AssemblyDetailedInformationInActivationContext, assembly_info as *mut core::ffi::c_void, bytes_assembly_info, &mut bytes_assembly_info) == 0
        {
            ERR!("QueryActCtxW failed: %ld!\n", GetLastError());
            break 'end;
        }

        redirect_data = guid_info.lpData as *mut comclassredirect_data;
        class_data = (redirect_data as *mut u8).add((*redirect_data).clrdata_offset as usize) as *mut clrclass_data;

        ptr_name = (class_data as *mut u8).add((*class_data).name_offset as usize) as *mut core::ffi::c_void;
        if (lstrlenW(ptr_name as *const WCHAR) + 1) as UINT > classname_size {
            ERR!("Buffer is too small\n");
            break 'end;
        }
        lstrcpyW(classname, ptr_name as *const WCHAR);

        ptr_path_start = (*assembly_info).lpAssemblyEncodedAssemblyIdentity as *const WCHAR;
        ptr_path_end = wcschr(ptr_path_start, ',' as WCHAR);
        memcpy(path.as_mut_ptr() as *mut core::ffi::c_void, ptr_path_start as *const core::ffi::c_void,
            (ptr_path_end as usize - ptr_path_start as usize) as size_t);

        GetModuleFileNameW(core::ptr::null_mut(), filename, filename_size);
        PathRemoveFileSpecW(filename);

        if (lstrlenW(filename) + lstrlenW(path.as_ptr()) + str_dll.len() as core::ffi::c_int + 1) as UINT > filename_size {
            ERR!("Buffer is too small\n");
            break 'end;
        }

        PathAppendW(filename, path.as_ptr());
        lstrcatW(filename, str_dll.as_ptr());

        ret = (TRUE) as BOOL;
    }

    free(assembly_info as *mut core::ffi::c_void);

    if !guid_info.hActCtx.is_null() {
        ReleaseActCtx(guid_info.hActCtx);
    }

    ret
}
#[no_mangle]
pub unsafe extern "C" fn create_monodata(clsid: *const CLSID, ppObj: *mut LPVOID) -> HRESULT {
    static mut wszFileSlash: [WCHAR; 9] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x003A, 0x002F, 0x002F, 0x002F, 0x0000];
    static mut wszCLSIDSlash: [WCHAR; 7] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
    static mut wszInprocServer32: [WCHAR; 16] = [
    0x005Cu16, 0x0049, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0053, 0x0065, 0x0072,
    0x0076, 0x0065, 0x0072, 0x0033, 0x0032, 0x0000,
];
    // CHARS_IN_GUID + ARRAY_SIZE(wszCLSIDSlash) + ARRAY_SIZE(wszInprocServer32) - 1 (7 and 16).
    let mut path: [WCHAR; (CHARS_IN_GUID + 7 + 16 - 1) as usize] = core::mem::zeroed();
    let mut domain: *mut MonoDomain = core::ptr::null_mut();
    let mut assembly: *mut MonoAssembly = core::ptr::null_mut();
    let mut info: *mut ICLRRuntimeInfo = core::ptr::null_mut();
    let mut host: *mut RuntimeHost = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut key: HKEY = core::ptr::null_mut();
    let mut subkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut offset: ::core::ffi::c_int = 0;
    let mut file: HANDLE = INVALID_HANDLE_VALUE;
    let mut numKeys: DWORD = 0;
    let mut keyLength: DWORD = 0;
    let mut codebase: [WCHAR; (MAX_PATH + 8) as _] = core::mem::zeroed();
    let mut classname: [WCHAR; 350] = core::mem::zeroed();
    let mut subkeyName: [WCHAR; 256] = core::mem::zeroed();
    let mut filename: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
    let mut dwBufLen: DWORD = 0;

    lstrcpyW(addr_of_mut!(path) as LPWSTR, addr_of!(wszCLSIDSlash) as LPCWSTR);
    StringFromGUID2(
        clsid,
        (addr_of_mut!(path) as *mut WCHAR).offset(lstrlenW(addr_of!(wszCLSIDSlash) as LPCWSTR) as isize),
        CHARS_IN_GUID,
    );
    lstrcatW(addr_of_mut!(path) as LPWSTR, addr_of!(wszInprocServer32) as LPCWSTR);

    'cleanup: {
        res = RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            addr_of_mut!(path) as LPCWSTR,
            0,
            KEY_READ,
            addr_of_mut!(key),
        );
        if res != (ERROR_FILE_NOT_FOUND as LONG) {
            res = RegOpenKeyExW(
                key,
                RUSTCONV_WSTR_B426F9D7A813.as_ptr(),
                0,
                KEY_READ,
                addr_of_mut!(subkey),
            );
            if res == (ERROR_SUCCESS as LONG) {
                /* Not a managed class, just chain through LoadLibraryShim */
                let mut module: HMODULE = core::ptr::null_mut();
                let mut classfactory: *mut IClassFactory = core::ptr::null_mut();

                dwBufLen = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
                res = RegGetValueW(
                    subkey,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    RRF_RT_REG_SZ,
                    core::ptr::null_mut(),
                    addr_of_mut!(filename) as PVOID,
                    addr_of_mut!(dwBufLen),
                );

                RegCloseKey(subkey);

                if res != (ERROR_SUCCESS as LONG) {
                    WARN!("Can't read default value from Server subkey.\n");
                    hr = CLASS_E_CLASSNOTAVAILABLE;
                    break 'cleanup;
                }

                hr = LoadLibraryShim(
                    addr_of_mut!(filename) as LPCWSTR,
                    RUSTCONV_WSTR_6B04803ED4D0.as_ptr(),
                    core::ptr::null_mut(),
                    addr_of_mut!(module),
                );
                if hr < 0 {
                    WARN!("Can't load %s.\n", debugstr_w(addr_of_mut!(filename) as *mut WCHAR));
                    break 'cleanup;
                }

                let mut pDllGetClassObject: *mut ::core::ffi::c_void =
                    (GetProcAddress(module as HINSTANCE, b"DllGetClassObject\0".as_ptr() as LPCSTR)).map_or(core::ptr::null_mut(), |f| f as *mut ::core::ffi::c_void);
                if pDllGetClassObject.is_null() {
                    WARN!("Can't get DllGetClassObject from %s.\n", debugstr_w(addr_of_mut!(filename) as *mut WCHAR));
                    hr = CLASS_E_CLASSNOTAVAILABLE;
                    break 'cleanup;
                }
                let pDllGetClassObject: unsafe extern "C" fn(
                    REFCLSID,
                    REFIID,
                    *mut LPVOID,
                ) -> HRESULT = core::mem::transmute(pDllGetClassObject);

                hr = pDllGetClassObject(
                    clsid,
                    addr_of!(IID_IClassFactory) as REFIID,
                    addr_of_mut!(classfactory) as *mut LPVOID,
                );
                if hr >= 0 {
                    hr = IClassFactory_CreateInstance(
                        classfactory,
                        core::ptr::null_mut(),
                        addr_of!(IID_IUnknown) as REFIID,
                        ppObj,
                    );

                    IClassFactory_Release(classfactory);
                }

                break 'cleanup;
            }

            dwBufLen = core::mem::size_of::<[WCHAR; 350]>() as DWORD;
            res = RegGetValueW(
                key,
                core::ptr::null_mut(),
                RUSTCONV_WSTR_6373E785AB3F.as_ptr(),
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                addr_of_mut!(classname) as PVOID,
                addr_of_mut!(dwBufLen),
            );
            if res != (ERROR_SUCCESS as LONG) {
                WARN!("Class value cannot be found.\n");
                hr = CLASS_E_CLASSNOTAVAILABLE;
                break 'cleanup;
            }

            dwBufLen = core::mem::size_of::<[WCHAR; (MAX_PATH + 8) as _]>() as DWORD;
            res = RegGetValueW(
                key,
                core::ptr::null_mut(),
                RUSTCONV_WSTR_E08554D11F34.as_ptr(),
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                addr_of_mut!(codebase) as PVOID,
                addr_of_mut!(dwBufLen),
            );
            if res == (ERROR_SUCCESS as LONG) {
                /* Strip file:/// */
                if wcsncmp(
                    addr_of_mut!(codebase) as *mut WCHAR,
                    addr_of!(wszFileSlash) as *const WCHAR,
                    lstrlenW(addr_of!(wszFileSlash) as LPCWSTR) as usize,
                ) == 0
                {
                    offset = lstrlenW(addr_of!(wszFileSlash) as LPCWSTR);
                }

                lstrcpyW(
                    addr_of_mut!(filename) as LPWSTR,
                    (addr_of_mut!(codebase) as *mut WCHAR).offset(offset as isize) as LPCWSTR,
                );

                file = CreateFileW(
                    addr_of_mut!(filename) as LPCWSTR,
                    GENERIC_READ,
                    0,
                    core::ptr::null_mut(),
                    OPEN_EXISTING,
                    0,
                    core::ptr::null_mut(),
                );
            }

            if file != INVALID_HANDLE_VALUE {
                CloseHandle(file);
            } else {
                let mut assemblyname: [WCHAR; (MAX_PATH + 8) as _] = core::mem::zeroed();

                hr = CLASS_E_CLASSNOTAVAILABLE;
                WARN!("CodeBase value cannot be found, trying Assembly.\n");
                /* get the last subkey of InprocServer32 */
                res = RegQueryInfoKeyW(
                    key,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    addr_of_mut!(numKeys),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
                if res != (ERROR_SUCCESS as LONG) {
                    break 'cleanup;
                }
                if numKeys > 0 {
                    numKeys = numKeys.wrapping_sub(1);
                    keyLength = ARRAY_SIZE!(subkeyName) as DWORD;
                    res = RegEnumKeyExW(
                        key,
                        numKeys,
                        addr_of_mut!(subkeyName) as *mut WCHAR,
                        addr_of_mut!(keyLength),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'cleanup;
                    }
                    res = RegOpenKeyExW(
                        key,
                        addr_of_mut!(subkeyName) as *mut WCHAR as LPCWSTR,
                        0,
                        KEY_READ,
                        addr_of_mut!(subkey),
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'cleanup;
                    }
                    dwBufLen = core::mem::size_of::<[WCHAR; (MAX_PATH + 8) as _]>() as DWORD;
                    res = RegGetValueW(
                        subkey,
                        core::ptr::null_mut(),
                        RUSTCONV_WSTR_CA9ACE8D39AF.as_ptr(),
                        RRF_RT_REG_SZ,
                        core::ptr::null_mut(),
                        addr_of_mut!(assemblyname) as PVOID,
                        addr_of_mut!(dwBufLen),
                    );
                    RegCloseKey(subkey);
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'cleanup;
                    }
                } else {
                    dwBufLen = core::mem::size_of::<[WCHAR; (MAX_PATH + 8) as _]>() as DWORD;
                    res = RegGetValueW(
                        key,
                        core::ptr::null_mut(),
                        RUSTCONV_WSTR_CA9ACE8D39AF.as_ptr(),
                        RRF_RT_REG_SZ,
                        core::ptr::null_mut(),
                        addr_of_mut!(assemblyname) as PVOID,
                        addr_of_mut!(dwBufLen),
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'cleanup;
                    }
                }

                hr = get_file_from_strongname(
                    addr_of_mut!(assemblyname) as *mut WCHAR,
                    addr_of_mut!(filename) as *mut WCHAR,
                    (MAX_PATH as i32),
                );
                if hr < 0 {
                    /*
                     * The registry doesn't have a CodeBase entry or the file isn't there, and it's not in the GAC.
                     *
                     * Use the Assembly Key to retrieve the filename.
                     *    Assembly : REG_SZ : AssemblyName, Version=X.X.X.X, Culture=neutral, PublicKeyToken=null
                     */
                    let mut ns: *mut WCHAR = core::ptr::null_mut();

                    WARN!("Attempt to load from the application directory.\n");
                    GetModuleFileNameW(
                        core::ptr::null_mut(),
                        addr_of_mut!(filename) as LPWSTR,
                        MAX_PATH,
                    );
                    ns = wcsrchr(addr_of_mut!(filename) as *mut WCHAR, '\\' as WCHAR) as *mut _;
                    *ns.offset(1 as isize) = 0 as WCHAR;

                    ns = wcschr(addr_of_mut!(assemblyname) as *mut WCHAR, ',' as WCHAR) as *mut _;
                    *ns = 0 as WCHAR;
                    lstrcatW(
                        addr_of_mut!(filename) as LPWSTR,
                        addr_of_mut!(assemblyname) as *mut WCHAR as LPCWSTR,
                    );
                    *ns = '.' as WCHAR;
                    lstrcatW(addr_of_mut!(filename) as LPWSTR, RUSTCONV_WSTR_D7A3DA74DB86.as_ptr());
                }
            }
        } else {
            if try_create_registration_free_com(
                clsid,
                addr_of_mut!(classname) as *mut WCHAR,
                ARRAY_SIZE!(classname),
                addr_of_mut!(filename) as *mut WCHAR,
                ARRAY_SIZE!(filename),
            ) == 0
            {
                return CLASS_E_CLASSNOTAVAILABLE;
            }
        }

        *ppObj = core::ptr::null_mut();

        hr = get_runtime_info(
            addr_of_mut!(filename) as *mut WCHAR as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            0,
            (FALSE) as BOOL,
            addr_of_mut!(info),
        );
        if hr >= 0 {
            hr = ICLRRuntimeInfo_GetRuntimeHost(info, addr_of_mut!(host));

            if hr >= 0 {
                hr = RuntimeHost_GetDefaultDomain(host, core::ptr::null_mut(), addr_of_mut!(domain));
            }

            if hr >= 0 {
                let mut image: *mut MonoImage = core::ptr::null_mut();
                let mut klass: *mut MonoClass = core::ptr::null_mut();
                let mut result: *mut MonoObject = core::ptr::null_mut();
                let mut prev_domain: *mut MonoDomain = core::ptr::null_mut();
                let mut status: MonoImageOpenStatus = MONO_IMAGE_OK;
                let mut unk: *mut IUnknown = core::ptr::null_mut();
                let mut filenameA: *mut ::core::ffi::c_char = core::ptr::null_mut();
                let mut ns: *mut ::core::ffi::c_char = core::ptr::null_mut();
                let mut classA: *mut ::core::ffi::c_char = core::ptr::null_mut();

                hr = CLASS_E_CLASSNOTAVAILABLE;

                prev_domain = domain_attach(domain);

                filenameA = WtoA(addr_of_mut!(filename) as *mut WCHAR);
                assembly = (mono_assembly_open.unwrap_unchecked())(filenameA, addr_of_mut!(status));
                free(filenameA as *mut ::core::ffi::c_void);
                if assembly.is_null() {
                    ERR!(
                        "Cannot open assembly %s, status=%i\n",
                        debugstr_w(addr_of_mut!(filename) as *mut WCHAR),
                        status as ::core::ffi::c_uint
                    );
                    domain_restore(prev_domain);
                    break 'cleanup;
                }

                image = (mono_assembly_get_image.unwrap_unchecked())(assembly);
                if image.is_null() {
                    ERR!("Couldn't get assembly image\n");
                    domain_restore(prev_domain);
                    break 'cleanup;
                }

                classA = WtoA(addr_of_mut!(classname) as *mut WCHAR);
                ns = strrchr(classA, '.' as ::core::ffi::c_int) as *mut _;
                *ns = 0 as ::core::ffi::c_char;

                klass = (mono_class_from_name.unwrap_unchecked())(image, classA, ns.offset(1 as isize));
                free(classA as *mut ::core::ffi::c_void);
                if klass.is_null() {
                    ERR!("Couldn't get class from image\n");
                    domain_restore(prev_domain);
                    break 'cleanup;
                }

                /*
                 * Use the default constructor for the .NET class.
                 */
                result = (mono_object_new.unwrap_unchecked())(domain, klass);
                (mono_runtime_object_init.unwrap_unchecked())(result);

                hr = RuntimeHost_GetIUnknownForObject(host, result, addr_of_mut!(unk));
                if hr >= 0 {
                    hr = IUnknown_QueryInterface(unk, addr_of!(IID_IUnknown) as REFIID, ppObj);

                    IUnknown_Release(unk);
                } else {
                    hr = CLASS_E_CLASSNOTAVAILABLE;
                }

                domain_restore(prev_domain);
            } else {
                hr = CLASS_E_CLASSNOTAVAILABLE;
            }
        } else {
            hr = CLASS_E_CLASSNOTAVAILABLE;
        }
    }

    if !info.is_null() {
        ICLRRuntimeInfo_Release(info);
    }

    RegCloseKey(key);

    return hr;
}

// COM vtable tables — generated from corruntimehost.c by vtbl_gen.py
/// corruntimehost.c:754 `static const ICorRuntimeHostVtbl corruntimehost_vtbl`  (slot order: rust:types_amd64.rs)
pub static corruntimehost_vtbl: ICorRuntimeHostVtbl = ICorRuntimeHostVtbl {
    QueryInterface: Some(corruntimehost_QueryInterface),
    AddRef: Some(corruntimehost_AddRef),
    Release: Some(corruntimehost_Release),
    CreateLogicalThreadState: Some(corruntimehost_CreateLogicalThreadState),
    DeleteLogicalThreadState: Some(corruntimehost_DeleteLogicalThreadState),
    SwitchInLogicalThreadState: Some(corruntimehost_SwitchInLogicalThreadState),
    SwitchOutLogicalThreadState: Some(corruntimehost_SwitchOutLogicalThreadState),
    LocksHeldByLogicalThread: Some(corruntimehost_LocksHeldByLogicalThread),
    MapFile: Some(corruntimehost_MapFile),
    GetConfiguration: Some(corruntimehost_GetConfiguration),
    Start: Some(corruntimehost_Start),
    Stop: Some(corruntimehost_Stop),
    CreateDomain: Some(corruntimehost_CreateDomain),
    GetDefaultDomain: Some(corruntimehost_GetDefaultDomain),
    EnumDomains: Some(corruntimehost_EnumDomains),
    NextDomain: Some(corruntimehost_NextDomain),
    CloseEnum: Some(corruntimehost_CloseEnum),
    CreateDomainEx: Some(corruntimehost_CreateDomainEx),
    CreateDomainSetup: Some(corruntimehost_CreateDomainSetup),
    CreateEvidence: Some(corruntimehost_CreateEvidence),
    UnloadDomain: Some(corruntimehost_UnloadDomain),
    CurrentDomain: Some(corruntimehost_CurrentDomain),
};

/// corruntimehost.c:957 `static const ICLRRuntimeHostVtbl CLRHostVtbl`  (slot order: rust:types_amd64.rs)
pub static CLRHostVtbl: ICLRRuntimeHostVtbl = ICLRRuntimeHostVtbl {
    QueryInterface: Some(CLRRuntimeHost_QueryInterface),
    AddRef: Some(CLRRuntimeHost_AddRef),
    Release: Some(CLRRuntimeHost_Release),
    Start: Some(CLRRuntimeHost_Start),
    Stop: Some(CLRRuntimeHost_Stop),
    SetHostControl: Some(CLRRuntimeHost_SetHostControl),
    GetCLRControl: Some(CLRRuntimeHost_GetCLRControl),
    UnloadAppDomain: Some(CLRRuntimeHost_UnloadAppDomain),
    ExecuteInAppDomain: Some(CLRRuntimeHost_ExecuteInAppDomain),
    GetCurrentAppDomainId: Some(CLRRuntimeHost_GetCurrentAppDomainId),
    ExecuteApplication: Some(CLRRuntimeHost_ExecuteApplication),
    ExecuteInDefaultAppDomain: Some(CLRRuntimeHost_ExecuteInDefaultAppDomain),
};
