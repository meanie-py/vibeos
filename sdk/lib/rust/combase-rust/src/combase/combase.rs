use crate::combase::malloc::CoTaskMemAlloc;
use crate::combase::malloc::CoTaskMemFree;
use crate::combase::apartment::apartment_decrement_mta_usage;
use crate::combase::apartment::apartment_freeunusedlibraries;
use crate::combase::apartment::apartment_get_current_or_mta;
use crate::combase::apartment::apartment_get_inproc_class_object;
use crate::combase::apartment::apartment_get_local_server_stream;
use crate::combase::apartment::apartment_get_mta;
use crate::combase::apartment::apartment_global_cleanup;
use crate::combase::apartment::apartment_increment_mta_usage;
use crate::combase::apartment::apartment_release;
use crate::combase::apartment::enter_apartment;
use crate::combase::stubmanager::get_stub_manager_from_object;
use crate::combase::apartment::leave_apartment;
use crate::combase::stubmanager::stub_manager_disconnect;
use crate::combase::stubmanager::stub_manager_ext_addref;
use crate::combase::stubmanager::stub_manager_ext_release;
use crate::combase::stubmanager::stub_manager_int_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub post: BOOL,
    pub code: UINT,
}

pub static RUSTCONV_WSTR_1ED916BE6B34: [u16; 7] = [0x005Cu16, 0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_392AD6783BE6: [u16; 6] = [0x0041u16, 0x0070, 0x0070, 0x0049, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_475A553D86C8: [u16; 35] = [
    0x005Cu16, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, 0x005C,
    0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x005C, 0x0053, 0x006F,
    0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x006C, 0x0061,
    0x0073, 0x0073, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_5B9913F54607: [u16; 8] = [0x0054u16, 0x0072, 0x0065, 0x0061, 0x0074, 0x0041, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_89E3C2C9E5FD: [u16; 7] = [0x0050u16, 0x0072, 0x006F, 0x0067, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_BDF9CD9A3EDC: [u16; 12] = [
    0x0057u16, 0x006F, 0x0077, 0x0036, 0x0034, 0x0033, 0x0032, 0x004E, 0x006F, 0x0064,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_CE60A4EB6FB9: [u16; 16] = [
    0x0049u16, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0048, 0x0061, 0x006E, 0x0064,
    0x006C, 0x0065, 0x0072, 0x0033, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_F685DFB536FF: [u16; 15] = [
    0x0049u16, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0053, 0x0065, 0x0072, 0x0076,
    0x0065, 0x0072, 0x0033, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_FF65F7182CB1: [u16; 51] = [
    0x007Bu16, 0x0025, 0x0030, 0x0038, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058,
    0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058,
    0x0025, 0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025,
    0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032,
    0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x007D,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_10 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_11,
}

#[no_mangle]
pub static mut hProxyDll: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut global_options: [ULONG_PTR; 9] = [0; 9];

static mut com_lockcount: LONG = 0;

static mut com_server_process_refcount: LONG = 0;

static mut registered_proxystubs: list = unsafe {
    list {
        next: &raw const registered_proxystubs as *mut list,
        prev: &raw const registered_proxystubs as *mut list,
    }
};

static mut psclsid_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_registered_ps,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut psclsid_cs_debug.ProcessLocksList,
            Blink: &raw mut psclsid_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cs_registered_ps: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const psclsid_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut registered_classes: list = unsafe {
    list {
        next: &raw const registered_classes as *mut list,
        prev: &raw const registered_classes as *mut list,
    }
};

static mut registered_classes_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut registered_classes_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut registered_classes_cs_debug.ProcessLocksList,
            Blink: &raw mut registered_classes_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut registered_classes_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const registered_classes_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut classes_root_hkey: HKEY = ::core::ptr::null::<HKEY__>() as *mut HKEY__;

static mut global_options_factory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const global_options_factory_vtbl,
    }
};

static mut guid_conv_table: [BYTE; 256] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    2 as ::core::ffi::c_int as BYTE,
    3 as ::core::ffi::c_int as BYTE,
    4 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    6 as ::core::ffi::c_int as BYTE,
    7 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    9 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xa as ::core::ffi::c_int as BYTE,
    0xb as ::core::ffi::c_int as BYTE,
    0xc as ::core::ffi::c_int as BYTE,
    0xd as ::core::ffi::c_int as BYTE,
    0xe as ::core::ffi::c_int as BYTE,
    0xf as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xa as ::core::ffi::c_int as BYTE,
    0xb as ::core::ffi::c_int as BYTE,
    0xc as ::core::ffi::c_int as BYTE,
    0xd as ::core::ffi::c_int as BYTE,
    0xe as ::core::ffi::c_int as BYTE,
    0xf as ::core::ffi::c_int as BYTE,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];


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
pub struct ifacepsredirect_data {
    pub size: ULONG,
    pub mask: DWORD,
    pub iid: GUID,
    pub nummethods: ULONG,
    pub tlbid: GUID,
    pub base: GUID,
    pub name_len: ULONG,
    pub name_offset: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct progidredirect_data {
    pub size: ULONG,
    pub reserved: DWORD,
    pub clsid_offset: ULONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct init_spy {
    pub entry: list,
    pub spy: *mut IInitializeSpy,
    pub id: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct registered_ps {
    pub entry: list,
    pub iid: IID,
    pub clsid: CLSID,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct registered_class {
    pub entry: list,
    pub clsid: CLSID,
    pub apartment_id: OXID,
    pub object: *mut IUnknown,
    pub clscontext: DWORD,
    pub flags: DWORD,
    pub cookie: u32,
    pub rpcss_cookie: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_options {
    pub IGlobalOptions_iface: IGlobalOptions,
    pub refcount: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct thread_context {
    pub IComThreadingInfo_iface: IComThreadingInfo,
    pub IContextCallback_iface: IContextCallback,
    pub IObjContext_iface: IObjContext,
    pub refcount: LONG,
}
#[no_mangle]
pub unsafe extern "C" fn com_get_registered_class_object(
    apt: *const apartment,
    rclsid: *const CLSID,
    clscontext: DWORD,
) -> *mut IUnknown {
    let mut cur: *mut registered_class = core::ptr::null_mut();
    let mut object: *mut IUnknown = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    cur = ((*core::ptr::addr_of_mut!(registered_classes)).next as *mut u8)
        .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
        as *mut registered_class;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(registered_classes) {
        if (*apt).oxid == (*cur).apartment_id
            && (clscontext & (*cur).clscontext) != 0
            && IsEqualGUID!(core::ptr::addr_of_mut!((*cur).clsid), rclsid) != false
        {
            object = (*cur).object;
            IUnknown_AddRef((*cur).object);
            break;
        }
        cur = ((*cur).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
            as *mut registered_class;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    object
}

unsafe extern "C" fn get_spy_entry(
    mut tlsdata: *mut tlsdata,
    mut id: ::core::ffi::c_uint,
) -> *mut init_spy {
    let mut spy: *mut init_spy = ((*tlsdata).spies.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(init_spy, entry) as isize),
    ) as *mut init_spy;
    while core::ptr::addr_of_mut!((*spy).entry) != core::ptr::addr_of_mut!((*tlsdata).spies) {
        if id == (*spy).id && !(*spy).spy.is_null() {
            return spy;
        }
        spy = ((*spy).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(init_spy, entry) as isize),
        ) as *mut init_spy;
    }
    return core::ptr::null_mut::<init_spy>();
}

unsafe extern "C" fn create_key(retkey: *mut HKEY, access: ACCESS_MASK, attr: *const _OBJECT_ATTRIBUTES) -> NTSTATUS {
    let mut status: NTSTATUS = NtCreateKey(retkey as PHANDLE, access, attr as *mut _OBJECT_ATTRIBUTES, 0, core::ptr::null_mut::<_UNICODE_STRING>(), 0, core::ptr::null_mut::<ULONG>());

    if status == STATUS_OBJECT_NAME_NOT_FOUND {
        let mut subkey: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
        let buffer: *mut WCHAR = (*(*attr).ObjectName).Buffer as *mut WCHAR;
        let mut pos: DWORD = 0;
        let mut i: DWORD = 0;
        let len: DWORD = ((*(*attr).ObjectName).Length as usize).wrapping_div(core::mem::size_of::<WCHAR>()) as DWORD;
        let mut str_: _UNICODE_STRING = _UNICODE_STRING {
            Length: 0,
            MaximumLength: 0,
            Buffer: core::ptr::null_mut::<WCHAR>(),
        };
        let mut attr2: _OBJECT_ATTRIBUTES = *attr;

        while i < len && *buffer.offset(i as isize) as core::ffi::c_int != '\\' as core::ffi::c_int {
            i = i.wrapping_add(1);
        }
        if i == len {
            return status;
        }

        attr2.ObjectName = &raw mut str_ as PUNICODE_STRING;

        while i < len {
            str_.Buffer = buffer.offset(pos as isize) as PWSTR;
            str_.Length = (i.wrapping_sub(pos) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as USHORT;
            status = NtCreateKey(&raw mut subkey, access, &raw mut attr2, 0, core::ptr::null_mut::<_UNICODE_STRING>(), 0, core::ptr::null_mut::<ULONG>());
            if attr2.RootDirectory != (*attr).RootDirectory {
                NtClose(attr2.RootDirectory);
            }
            if status != 0 {
                return status;
            }
            attr2.RootDirectory = subkey;
            while i < len && *buffer.offset(i as isize) as core::ffi::c_int == '\\' as core::ffi::c_int {
                i = i.wrapping_add(1);
            }
            pos = i;
            while i < len && *buffer.offset(i as isize) as core::ffi::c_int != '\\' as core::ffi::c_int {
                i = i.wrapping_add(1);
            }
        }
        str_.Buffer = buffer.offset(pos as isize) as PWSTR;
        str_.Length = (i.wrapping_sub(pos) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as USHORT;
        status = NtCreateKey(retkey as PHANDLE, access, &raw mut attr2, 0, core::ptr::null_mut::<_UNICODE_STRING>(), 0, core::ptr::null_mut::<ULONG>());
        if attr2.RootDirectory != (*attr).RootDirectory {
            NtClose(attr2.RootDirectory);
        }
    }
    return status;
}

unsafe extern "C" fn create_classes_root_hkey(access: DWORD) -> HKEY {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut ret: HKEY = core::ptr::null_mut();
    let mut attr: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut name: _UNICODE_STRING = _UNICODE_STRING {
        Length: (core::mem::size_of_val(&([
    0x005Cu16, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, 0x005C,
    0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x005C, 0x0053, 0x006F,
    0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x006C, 0x0061,
    0x0073, 0x0073, 0x0065, 0x0073, 0x0000,
]))
            - core::mem::size_of_val(&*(RUSTCONV_WSTR_475A553D86C8.as_ptr()).add(0 as usize)))
            as USHORT,
        MaximumLength: core::mem::size_of_val(&([
    0x005Cu16, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, 0x005C,
    0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x005C, 0x0053, 0x006F,
    0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x006C, 0x0061,
    0x0073, 0x0073, 0x0065, 0x0073, 0x0000,
])) as USHORT,
        Buffer: RUSTCONV_WSTR_475A553D86C8.as_ptr() as *mut u16,
    };

    attr.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
    attr.RootDirectory = core::ptr::null_mut();
    attr.ObjectName = core::ptr::addr_of_mut!(name);
    {
        attr.Attributes = OBJ_CASE_INSENSITIVE;
    }
    attr.SecurityDescriptor = core::ptr::null_mut();
    attr.SecurityQualityOfService = core::ptr::null_mut();

    if create_key(
        core::ptr::addr_of_mut!(hkey),
        access as ACCESS_MASK,
        core::ptr::addr_of_mut!(attr),
    ) != 0
    {
        return core::ptr::null_mut();
    }

    if (access & KEY_WOW64_64KEY) == 0 {
        ret = InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(classes_root_hkey) as *mut *mut core::ffi::c_void,
            hkey as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        ) as HKEY;
        if ret.is_null() {
            ret = hkey;
        } else {
            NtClose(hkey as HANDLE); /* somebody beat us to it */
        }
    } else {
        ret = hkey;
    }
    return ret;
}

unsafe extern "C" fn create_classes_key(
    mut hkey: HKEY,
    mut name: *const WCHAR,
    mut access: REGSAM,
    mut retkey: *mut HKEY,
) -> LSTATUS {
    let mut attr: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut nameW: _UNICODE_STRING = core::mem::zeroed();

    hkey = get_classes_root_hkey(hkey, access);
    if hkey.is_null() {
        return ERROR_INVALID_HANDLE as LSTATUS;
    }

    attr.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
    attr.RootDirectory = hkey as HANDLE;
    attr.ObjectName = core::ptr::addr_of_mut!(nameW) as PUNICODE_STRING;
    {
        attr.Attributes = OBJ_CASE_INSENSITIVE as ULONG;
    }
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    {
        attr.Attributes = 0 as ULONG;
    }
    attr.SecurityDescriptor = core::ptr::null_mut::<core::ffi::c_void>() as PVOID;
    attr.SecurityQualityOfService = core::ptr::null_mut::<core::ffi::c_void>() as PVOID;
    RtlInitUnicodeString(core::ptr::addr_of_mut!(nameW), name as PCWSTR);

    return RtlNtStatusToDosError(create_key(
        retkey,
        access as ACCESS_MASK,
        core::ptr::addr_of_mut!(attr),
    )) as LSTATUS;
}

unsafe extern "C" fn get_classes_root_hkey(mut hkey: HKEY, mut access: REGSAM) -> HKEY {
    let mut ret: HKEY = hkey;
    let is_win64: BOOL = (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize
        > ::core::mem::size_of::<::core::ffi::c_int>() as usize) as BOOL;
    let force_wow32: BOOL =
        (is_win64 != 0 && access & KEY_WOW64_32KEY as REGSAM != 0) as BOOL;

    if hkey == HKEY_CLASSES_ROOT
        && (access & KEY_WOW64_64KEY as REGSAM != 0 || {
            ret = classes_root_hkey;
            ret.is_null()
        })
    {
        ret = create_classes_root_hkey(
            (MAXIMUM_ALLOWED as REGSAM | (access & KEY_WOW64_64KEY as REGSAM)) as DWORD,
        );
    }
    if force_wow32 != 0 && !ret.is_null() && ret == classes_root_hkey {
        access &= !(KEY_WOW64_32KEY as REGSAM);
        if create_classes_key(
            classes_root_hkey,
            RUSTCONV_WSTR_BDF9CD9A3EDC.as_ptr() as *const WCHAR,
            access,
            &raw mut hkey,
        ) != 0
        {
            return 0 as HKEY;
        }
        ret = hkey;
    }

    return ret;
}

unsafe extern "C" fn open_classes_key(
    mut hkey: HKEY,
    mut name: *const WCHAR,
    mut access: REGSAM,
    mut retkey: *mut HKEY,
) -> LSTATUS {
    let mut attr: _OBJECT_ATTRIBUTES = _OBJECT_ATTRIBUTES {
        Length: 0,
        RootDirectory: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ObjectName: ::core::ptr::null_mut::<_UNICODE_STRING>(),
        Attributes: 0,
        SecurityDescriptor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        SecurityQualityOfService: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut nameW: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: ::core::ptr::null_mut::<WCHAR>(),
    };
    hkey = get_classes_root_hkey(hkey, access);
    if hkey.is_null() {
        return ERROR_INVALID_HANDLE as LSTATUS;
    }
    attr.Length = ::core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
    attr.RootDirectory = hkey as HANDLE;
    attr.ObjectName = &raw mut nameW as PUNICODE_STRING;
    attr.Attributes = 0 as ULONG;
    attr.SecurityDescriptor = NULL as PVOID;
    attr.SecurityQualityOfService = NULL as PVOID;
    RtlInitUnicodeString(&raw mut nameW, name as PCWSTR);
    return RtlNtStatusToDosError(NtOpenKey(
        retkey as PHANDLE,
        access as ACCESS_MASK,
        &raw mut attr,
    )) as LSTATUS;
}
#[no_mangle]
pub unsafe extern "C" fn open_key_for_clsid(clsid: *const CLSID, keyname: *const WCHAR, access: REGSAM, subkey: *mut HKEY) -> HRESULT {
    static clsidW: [u16; 7] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
    let mut path: [WCHAR; (CHARS_IN_GUID + ARRAY_SIZE!(clsidW) - 1) as _] = [0; (CHARS_IN_GUID + ARRAY_SIZE!(clsidW) - 1) as _];
    let mut res: LONG;
    let mut key: HKEY = core::mem::zeroed();

    lstrcpyW(path.as_mut_ptr(), clsidW.as_ptr());
    StringFromGUID2(clsid, path.as_mut_ptr().add((lstrlenW(clsidW.as_ptr())) as usize), (CHARS_IN_GUID) as INT);
    res = open_classes_key(HKEY_CLASSES_ROOT, path.as_ptr(), access, &mut key);

    if res == (ERROR_FILE_NOT_FOUND as LONG) {
        return REGDB_E_CLASSNOTREG;
    } else if res != (ERROR_SUCCESS as LONG) {
        return REGDB_E_READREGDB;
    }

    if keyname.is_null() {
        *subkey = key;
        return S_OK;
    }

    res = open_classes_key(key, keyname, access, subkey);
    RegCloseKey(key);
    if res == (ERROR_FILE_NOT_FOUND as LONG) {
        return REGDB_E_KEYMISSING;
    } else if res != (ERROR_SUCCESS as LONG) {
        return REGDB_E_READREGDB;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn open_appidkey_from_clsid(clsid: *const CLSID, access: REGSAM, subkey: *mut HKEY) -> HRESULT {
    static appidkeyW: [u16; 7] = [0x0041u16, 0x0070, 0x0070, 0x0049, 0x0064, 0x005C, 0x0000];
    let mut res: DWORD;
    let mut buf: [WCHAR; (CHARS_IN_GUID as _)] = [0; (CHARS_IN_GUID as _)];
    let mut keyname: [WCHAR; (ARRAY_SIZE!(appidkeyW) + CHARS_IN_GUID) as _] = [0; (ARRAY_SIZE!(appidkeyW) + CHARS_IN_GUID) as _];
    let mut size: DWORD;
    let mut hkey: HKEY = core::mem::zeroed();
    let mut type_: DWORD = core::mem::zeroed();
    let mut hr: HRESULT;

    /* read the AppID value under the class's key */
    hr = open_key_for_clsid(clsid, core::ptr::null(), access, &mut hkey);
    if hr < 0 {
        return hr;
    }

    size = core::mem::size_of_val(&buf) as DWORD;
    res = (RegQueryValueExW(hkey, RUSTCONV_WSTR_392AD6783BE6.as_ptr(), core::ptr::null_mut(), &mut type_, buf.as_mut_ptr() as LPBYTE, &mut size)) as DWORD;
    RegCloseKey(hkey);
    if res == ERROR_FILE_NOT_FOUND {
        return REGDB_E_KEYMISSING;
    } else if res != ERROR_SUCCESS || type_ != REG_SZ {
        return REGDB_E_READREGDB;
    }

    lstrcpyW(keyname.as_mut_ptr(), appidkeyW.as_ptr());
    lstrcatW(keyname.as_mut_ptr(), buf.as_ptr());
    res = (open_classes_key(HKEY_CLASSES_ROOT, keyname.as_ptr(), access, subkey)) as DWORD;
    if res == ERROR_FILE_NOT_FOUND {
        return REGDB_E_KEYMISSING;
    } else if res != ERROR_SUCCESS {
        return REGDB_E_READREGDB;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn InternalIsProcessInitialized() -> BOOL {
    let mut apt: *mut apartment = core::ptr::null_mut();
    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        return (FALSE) as BOOL;
    }
    apartment_release(apt);

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternalTlsAllocData(data: *mut *mut tlsdata) -> HRESULT {
    *data = calloc(1, ::core::mem::size_of::<tlsdata>()) as *mut tlsdata;
    if (*data).is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(&raw mut (**data).spies);
    (*NtCurrentTeb()).ReservedForOle = *data as PVOID;

    return S_OK;
}

unsafe extern "C" fn com_cleanup_tlsdata() {
    let mut tlsdata: *mut tlsdata = (*NtCurrentTeb()).ReservedForOle as *mut tlsdata;
    let mut cursor: *mut init_spy;
    let mut cursor2: *mut init_spy;

    if tlsdata.is_null() {
        return;
    }

    if !(*tlsdata).apt.is_null() {
        apartment_release((*tlsdata).apt);
    }
    if !(*tlsdata).implicit_mta_cookie.is_null() {
        apartment_decrement_mta_usage((*tlsdata).implicit_mta_cookie);
    }

    if !(*tlsdata).errorinfo.is_null() {
        IErrorInfo_Release((*tlsdata).errorinfo);
    }
    if !(*tlsdata).state.is_null() {
        IUnknown_Release((*tlsdata).state);
    }

    cursor = ((*tlsdata).spies.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(init_spy, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut init_spy;
    cursor2 = ((*cursor).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(init_spy, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut init_spy;
    while &raw mut (*cursor).entry != &raw mut (*tlsdata).spies {
        list_remove(&raw mut (*cursor).entry);
        if !(*cursor).spy.is_null() {
            IInitializeSpy_Release((*cursor).spy);
        }
        free(cursor as *mut ::core::ffi::c_void);
        cursor = cursor2;
        cursor2 = ((*cursor).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(init_spy, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut init_spy;
    }

    if !(*tlsdata).context_token.is_null() {
        IObjContext_Release((*tlsdata).context_token);
    }

    free(tlsdata as *mut ::core::ffi::c_void);
    (*NtCurrentTeb()).ReservedForOle = core::ptr::null_mut();
}

unsafe extern "C" fn impl_from_IGlobalOptions(iface: *mut IGlobalOptions) -> *mut global_options {
    CONTAINING_RECORD!(iface, global_options, IGlobalOptions_iface)
}

unsafe extern "system" fn global_options_QueryInterface(iface: *mut IGlobalOptions, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(&raw const IID_IGlobalOptions, riid) != false || IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn global_options_AddRef(iface: *mut IGlobalOptions) -> ULONG {
    let options: *mut global_options = impl_from_IGlobalOptions(iface);
    let refcount: LONG = InterlockedIncrement(&raw mut (*options).refcount) as LONG;

    return refcount as ULONG;
}

unsafe extern "system" fn global_options_Release(iface: *mut IGlobalOptions) -> ULONG {
    let options: *mut global_options = impl_from_IGlobalOptions(iface);
    let refcount: LONG = InterlockedDecrement(&raw mut (*options).refcount as *mut ::core::ffi::c_long) as LONG;

    if refcount == 0 {
        free(options as *mut ::core::ffi::c_void);
    }

    return refcount as ULONG;
}
unsafe extern "system" fn global_options_Set(
    iface: *mut IGlobalOptions,
    property: GLOBALOPT_PROPERTIES,
    value: ULONG_PTR,
) -> HRESULT {
    // FIXME("%p, %u, %Ix.\n", iface, property, value);
    S_OK
}

unsafe extern "system" fn global_options_Query(iface: *mut IGlobalOptions, property: GLOBALOPT_PROPERTIES, value: *mut ULONG_PTR) -> HRESULT {
    if (property as u32) < (COMGLB_EXCEPTION_HANDLING as u32) || (property as u32) > (COMGLB_PROPERTIES_RESERVED3 as u32) {
        return E_INVALIDARG;
    }

    *value = global_options[property as usize];

    return S_OK;
}

unsafe extern "system" fn class_factory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn class_factory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn class_factory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}
unsafe extern "system" fn class_factory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    // TRACE("%d\n", fLock);
    S_OK
}
unsafe extern "system" fn global_options_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut global_options;
    let mut hr: HRESULT;

    if !outer.is_null() {
        return E_INVALIDARG;
    }

    object = malloc(core::mem::size_of::<global_options>()) as *mut global_options;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IGlobalOptions_iface.lpVtbl = &raw const global_options_vtbl;
    (*object).refcount = 1;

    hr = IGlobalOptions_QueryInterface(&raw mut (*object).IGlobalOptions_iface, riid, ppv);
    IGlobalOptions_Release(&raw mut (*object).IGlobalOptions_iface);
    return hr;
}

unsafe extern "C" fn get_builtin_class_factory(
    rclsid: *const CLSID,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_GlobalOptions)) != 0 {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(global_options_factory), riid, obj);
    }
    E_UNEXPECTED
}
#[no_mangle]
pub unsafe extern "system" fn FreePropVariantArray(count: ULONG, rgvars: *mut PROPVARIANT) -> HRESULT {
    let mut i: ULONG;

    if rgvars.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    while i < count {
        PropVariantClear(rgvars.offset(i as isize) as *mut PROPVARIANT);
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn propvar_validatetype(vt: VARTYPE) -> HRESULT {
    // C: one `switch` whose labels include `case VT_I1|VT_VECTOR:` -- ONE value, the OR. As a
    // Rust `match` arm, `VT_I1 | VT_VECTOR` is an or-PATTERN matching either constant alone
    // (so plain VT_VECTOR was accepted, and VT_I1|VT_VECTOR rejected). Compare values instead.
    const VALID: [i32; 73] = [
        VT_EMPTY,
        VT_NULL,
        VT_I1,
        VT_I2,
        VT_I4,
        VT_I8,
        VT_R4,
        VT_R8,
        VT_CY,
        VT_DATE,
        VT_BSTR,
        VT_ERROR,
        VT_BOOL,
        VT_DECIMAL,
        VT_UI1,
        VT_UI2,
        VT_UI4,
        VT_UI8,
        VT_INT,
        VT_UINT,
        VT_LPSTR,
        VT_LPWSTR,
        VT_FILETIME,
        VT_BLOB,
        VT_DISPATCH,
        VT_UNKNOWN,
        VT_STREAM,
        VT_STORAGE,
        VT_STREAMED_OBJECT,
        VT_STORED_OBJECT,
        VT_BLOB_OBJECT,
        VT_CF,
        VT_CLSID,
        VT_I1 | VT_VECTOR,
        VT_I2 | VT_VECTOR,
        VT_I4 | VT_VECTOR,
        VT_I8 | VT_VECTOR,
        VT_R4 | VT_VECTOR,
        VT_R8 | VT_VECTOR,
        VT_CY | VT_VECTOR,
        VT_DATE | VT_VECTOR,
        VT_BSTR | VT_VECTOR,
        VT_ERROR | VT_VECTOR,
        VT_BOOL | VT_VECTOR,
        VT_VARIANT | VT_VECTOR,
        VT_UI1 | VT_VECTOR,
        VT_UI2 | VT_VECTOR,
        VT_UI4 | VT_VECTOR,
        VT_UI8 | VT_VECTOR,
        VT_LPSTR | VT_VECTOR,
        VT_LPWSTR | VT_VECTOR,
        VT_FILETIME | VT_VECTOR,
        VT_CF | VT_VECTOR,
        VT_CLSID | VT_VECTOR,
        VT_ARRAY | VT_I1,
        VT_ARRAY | VT_UI1,
        VT_ARRAY | VT_I2,
        VT_ARRAY | VT_UI2,
        VT_ARRAY | VT_I4,
        VT_ARRAY | VT_UI4,
        VT_ARRAY | VT_INT,
        VT_ARRAY | VT_UINT,
        VT_ARRAY | VT_R4,
        VT_ARRAY | VT_R8,
        VT_ARRAY | VT_CY,
        VT_ARRAY | VT_DATE,
        VT_ARRAY | VT_BSTR,
        VT_ARRAY | VT_BOOL,
        VT_ARRAY | VT_DECIMAL,
        VT_ARRAY | VT_DISPATCH,
        VT_ARRAY | VT_UNKNOWN,
        VT_ARRAY | VT_ERROR,
        VT_ARRAY | VT_VARIANT,
    ];
    if VALID.contains(&(vt as i32)) {
        return S_OK;
    }
    WARN!("Bad type %d\n", vt as core::ffi::c_uint);
    return STG_E_INVALIDPARAMETER;
}

unsafe extern "C" fn propvar_free_cf_array(count: ULONG, data: *mut CLIPDATA) {
    let mut i: ULONG = 0;
    while i < count {
        CoTaskMemFree((*data.offset(i as isize)).pClipData as LPVOID);
        i = i.wrapping_add(1);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT {
    let mut hr: HRESULT;

    if pvar.is_null() {
        return S_OK;
    }

    hr = propvar_validatetype((*pvar).vt);
    if hr < 0 {
        memset(pvar as *mut core::ffi::c_void, 0, core::mem::size_of::<PROPVARIANT>());
        return hr;
    }

    match (*pvar).vt as i32 {
        VT_EMPTY
        | VT_NULL
        | VT_I1
        | VT_I2
        | VT_I4
        | VT_I8
        | VT_R4
        | VT_R8
        | VT_CY
        | VT_DATE
        | VT_ERROR
        | VT_BOOL
        | VT_DECIMAL
        | VT_UI1
        | VT_UI2
        | VT_UI4
        | VT_UI8
        | VT_INT
        | VT_UINT
        | VT_FILETIME => {}
        VT_DISPATCH
        | VT_UNKNOWN
        | VT_STREAM
        | VT_STREAMED_OBJECT
        | VT_STORAGE
        | VT_STORED_OBJECT => {
            if !(*pvar).__bindgen_anon_1.pStream.is_null() {
                IStream_Release((*pvar).__bindgen_anon_1.pStream);
            }
        }
        VT_CLSID | VT_LPSTR | VT_LPWSTR => {
            // pick an arbitrary typed pointer - we don't care about the type
            // as we are just freeing it
            CoTaskMemFree((*pvar).__bindgen_anon_1.puuid as *mut core::ffi::c_void);
        }
        VT_BLOB | VT_BLOB_OBJECT => {
            CoTaskMemFree((*pvar).__bindgen_anon_1.blob.pBlobData as *mut core::ffi::c_void);
        }
        VT_BSTR => {
            SysFreeString((*pvar).__bindgen_anon_1.bstrVal);
        }
        VT_CF => {
            if !(*pvar).__bindgen_anon_1.pclipdata.is_null() {
                propvar_free_cf_array(1, (*pvar).__bindgen_anon_1.pclipdata);
                CoTaskMemFree((*pvar).__bindgen_anon_1.pclipdata as *mut core::ffi::c_void);
            }
        }
        _ => {
            if (*pvar).vt & (VT_VECTOR as VARTYPE) != 0 {
                let mut i: ULONG;

                match ((*pvar).vt & (!VT_VECTOR) as u16) as i32 {
                    VT_VARIANT => {
                        FreePropVariantArray((*pvar).__bindgen_anon_1.capropvar.cElems, (*pvar).__bindgen_anon_1.capropvar.pElems);
                    }
                    VT_CF => {
                        propvar_free_cf_array((*pvar).__bindgen_anon_1.caclipdata.cElems, (*pvar).__bindgen_anon_1.caclipdata.pElems);
                    }
                    VT_BSTR => {
                        i = 0;
                        while i < (*pvar).__bindgen_anon_1.cabstr.cElems {
                            SysFreeString(*(*pvar).__bindgen_anon_1.cabstr.pElems.offset(i as isize));
                            i += 1;
                        }
                    }
                    VT_LPSTR => {
                        i = 0;
                        while i < (*pvar).__bindgen_anon_1.calpstr.cElems {
                            CoTaskMemFree((*(*pvar).__bindgen_anon_1.calpstr.pElems.offset(i as isize)).cast());
                            i += 1;
                        }
                    }
                    VT_LPWSTR => {
                        i = 0;
                        while i < (*pvar).__bindgen_anon_1.calpwstr.cElems {
                            CoTaskMemFree((*(*pvar).__bindgen_anon_1.calpwstr.pElems.offset(i as isize)).cast());
                            i += 1;
                        }
                    }
                    _ => {}
                }
                if (*pvar).vt as i32 & !VT_VECTOR != 0 {
                    // pick an arbitrary VT_VECTOR structure - they all have the same
                    // memory layout
                    CoTaskMemFree((*pvar).__bindgen_anon_1.capropvar.pElems as *mut core::ffi::c_void);
                }
            } else if (*pvar).vt & (VT_ARRAY as VARTYPE) != 0 {
                hr = SafeArrayDestroy((*pvar).__bindgen_anon_1.parray);
            } else {
                WARN!("Invalid/unsupported type %d\n", (*pvar).vt as core::ffi::c_uint);
                hr = STG_E_INVALIDPARAMETER;
            }
        }
    }

    memset(pvar as *mut core::ffi::c_void, 0, core::mem::size_of::<PROPVARIANT>());
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn PropVariantCopy(
    pvarDest: *mut PROPVARIANT,
    pvarSrc: *const PROPVARIANT,
) -> HRESULT {
    let mut len: ULONG;
    let mut hr: HRESULT;

    hr = propvar_validatetype((*pvarSrc).vt);
    if hr < 0 {
        return DISP_E_BADVARTYPE;
    }

    /* this will deal with most cases */
    *pvarDest = *pvarSrc;

    match (*pvarSrc).vt as i32 {
        VT_EMPTY | VT_NULL | VT_I1 | VT_UI1
        | VT_I2 | VT_UI2 | VT_BOOL | VT_DECIMAL
        | VT_I4 | VT_UI4 | VT_R4 | VT_ERROR
        | VT_I8 | VT_UI8 | VT_INT | VT_UINT
        | VT_R8 | VT_CY | VT_DATE | VT_FILETIME => {}
        VT_DISPATCH | VT_UNKNOWN | VT_STREAM | VT_STREAMED_OBJECT
        | VT_STORAGE | VT_STORED_OBJECT => {
            if !(*pvarDest).__bindgen_anon_1.pStream.is_null() {
                IStream_AddRef((*pvarDest).__bindgen_anon_1.pStream);
            }
        }
        VT_CLSID => {
            (*pvarDest).__bindgen_anon_1.puuid = CoTaskMemAlloc((core::mem::size_of::<CLSID>()) as SIZE_T) as *mut CLSID;
            *(*pvarDest).__bindgen_anon_1.puuid = *(*pvarSrc).__bindgen_anon_1.puuid;
        }
        VT_LPSTR => {
            if !(*pvarSrc).__bindgen_anon_1.pszVal.is_null() {
                len = strlen((*pvarSrc).__bindgen_anon_1.pszVal) as ULONG;
                (*pvarDest).__bindgen_anon_1.pszVal = CoTaskMemAlloc(
                    ((len + 1) as usize * core::mem::size_of::<CHAR>()) as SIZE_T,
                ) as _;
                CopyMemory!(
                    (*pvarDest).__bindgen_anon_1.pszVal as *mut _,
                    (*pvarSrc).__bindgen_anon_1.pszVal as *const _,
                    (len + 1) as usize * core::mem::size_of::<CHAR>(),
                );
            }
        }
        VT_LPWSTR => {
            if !(*pvarSrc).__bindgen_anon_1.pwszVal.is_null() {
                len = lstrlenW((*pvarSrc).__bindgen_anon_1.pwszVal) as ULONG;
                (*pvarDest).__bindgen_anon_1.pwszVal = CoTaskMemAlloc(
                    ((len + 1) as usize * core::mem::size_of::<WCHAR>()) as SIZE_T,
                ) as _;
                CopyMemory!(
                    (*pvarDest).__bindgen_anon_1.pwszVal as *mut _,
                    (*pvarSrc).__bindgen_anon_1.pwszVal as *const _,
                    (len + 1) as usize * core::mem::size_of::<WCHAR>(),
                );
            }
        }
        VT_BLOB | VT_BLOB_OBJECT => {
            if !(*pvarSrc).__bindgen_anon_1.blob.pBlobData.is_null() {
                len = (*pvarSrc).__bindgen_anon_1.blob.cbSize;
                (*pvarDest).__bindgen_anon_1.blob.pBlobData = CoTaskMemAlloc((len) as SIZE_T) as *mut BYTE;
                CopyMemory!(
                    (*pvarDest).__bindgen_anon_1.blob.pBlobData as *mut _,
                    (*pvarSrc).__bindgen_anon_1.blob.pBlobData as *const _,
                    len as usize,
                );
            }
        }
        VT_BSTR => {
            (*pvarDest).__bindgen_anon_1.bstrVal = SysAllocString((*pvarSrc).__bindgen_anon_1.bstrVal);
        }
        VT_CF => {
            if !(*pvarSrc).__bindgen_anon_1.pclipdata.is_null() {
                len = (*(*pvarSrc).__bindgen_anon_1.pclipdata).cbSize
                    - core::mem::size_of::<CLIPDATA>() as ULONG;
                (*pvarDest).__bindgen_anon_1.pclipdata = CoTaskMemAlloc(
                    (core::mem::size_of::<CLIPDATA>()) as SIZE_T,
                ) as *mut CLIPDATA;
                (*(*pvarDest).__bindgen_anon_1.pclipdata).cbSize = (*(*pvarSrc).__bindgen_anon_1.pclipdata).cbSize;
                (*(*pvarDest).__bindgen_anon_1.pclipdata).ulClipFmt = (*(*pvarSrc).__bindgen_anon_1.pclipdata).ulClipFmt;
                (*(*pvarDest).__bindgen_anon_1.pclipdata).pClipData = CoTaskMemAlloc((len) as SIZE_T) as *mut BYTE;
                CopyMemory!(
                    (*(*pvarDest).__bindgen_anon_1.pclipdata).pClipData as *mut _,
                    (*(*pvarSrc).__bindgen_anon_1.pclipdata).pClipData as *const _,
                    len as usize,
                );
            }
        }
        _ => {
            if (*pvarSrc).vt as i32 & VT_VECTOR != 0 {
                let mut elemSize: i32;
                let mut i: ULONG;

                match (*pvarSrc).vt as i32 & !VT_VECTOR {
                    VT_I1 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.cVal) as i32,
                    VT_UI1 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.bVal) as i32,
                    VT_I2 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.iVal) as i32,
                    VT_UI2 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.uiVal) as i32,
                    VT_BOOL => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.boolVal) as i32,
                    VT_I4 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.lVal) as i32,
                    VT_UI4 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.ulVal) as i32,
                    VT_R4 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.fltVal) as i32,
                    VT_R8 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.dblVal) as i32,
                    VT_ERROR => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.scode) as i32,
                    VT_I8 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.hVal) as i32,
                    VT_UI8 => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.uhVal) as i32,
                    VT_CY => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.cyVal) as i32,
                    VT_DATE => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.date) as i32,
                    VT_FILETIME => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.filetime) as i32,
                    VT_CLSID => elemSize = core::mem::size_of_val(&*(*pvarSrc).__bindgen_anon_1.puuid) as i32,
                    VT_CF => elemSize = core::mem::size_of_val(&*(*pvarSrc).__bindgen_anon_1.pclipdata) as i32,
                    VT_BSTR => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.bstrVal) as i32,
                    VT_LPSTR => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.pszVal) as i32,
                    VT_LPWSTR => elemSize = core::mem::size_of_val(&(*pvarSrc).__bindgen_anon_1.pwszVal) as i32,
                    VT_VARIANT => elemSize = core::mem::size_of_val(&*(*pvarSrc).__bindgen_anon_1.pvarVal) as i32,
                    _ => {
                        FIXME!("Invalid element type: %ul\n", (*pvarSrc).vt as i32 & !VT_VECTOR);
                        return E_INVALIDARG;
                    }
                }
                len = (*pvarSrc).__bindgen_anon_1.capropvar.cElems;
                (*pvarDest).__bindgen_anon_1.capropvar.pElems = if len != 0 {
                    CoTaskMemAlloc((len as usize * (elemSize) as usize) as SIZE_T) as *mut PROPVARIANT
                } else {
                    core::ptr::null_mut()
                };
                if (*pvarSrc).vt as i32 == (VT_VECTOR | VT_VARIANT) {
                    i = 0;
                    while i < len {
                        PropVariantCopy(
                            &mut (*(*pvarDest).__bindgen_anon_1.capropvar.pElems.add(i as usize)),
                            &(*(*pvarSrc).__bindgen_anon_1.capropvar.pElems.add(i as usize)),
                        );
                        i += 1;
                    }
                } else if (*pvarSrc).vt as i32 == (VT_VECTOR | VT_CF) {
                    // empty
                } else if (*pvarSrc).vt as i32 == (VT_VECTOR | VT_BSTR) {
                    i = 0;
                    while i < len {
                        *(*pvarDest).__bindgen_anon_1.cabstr.pElems.add(i as usize) =
                            SysAllocString(*(*pvarSrc).__bindgen_anon_1.cabstr.pElems.add(i as usize));
                        i += 1;
                    }
                } else if (*pvarSrc).vt as i32 == (VT_VECTOR | VT_LPSTR) {
                    let mut strLen: usize;
                    i = 0;
                    while i < len {
                        strLen = (lstrlenA(*(*pvarSrc).__bindgen_anon_1.calpstr.pElems.add(i as usize))
                            + 1) as usize;
                        *(*pvarDest).__bindgen_anon_1.calpstr.pElems.add(i as usize) = CoTaskMemAlloc((strLen) as SIZE_T) as _;
                        memcpy(
                            *(*pvarDest).__bindgen_anon_1.calpstr.pElems.add(i as usize) as *mut _,
                            *(*pvarSrc).__bindgen_anon_1.calpstr.pElems.add(i as usize) as *const _,
                            strLen,
                        );
                        i += 1;
                    }
                } else if (*pvarSrc).vt as i32 == (VT_VECTOR | VT_LPWSTR) {
                    let mut strLen: usize;
                    i = 0;
                    while i < len {
                        strLen = ((lstrlenW(*(*pvarSrc).__bindgen_anon_1.calpwstr.pElems.add(i as usize))
                            + 1)
                            * (core::mem::size_of::<WCHAR>()) as i32) as usize;
                        *(*pvarDest).__bindgen_anon_1.calpstr.pElems.add(i as usize) = CoTaskMemAlloc((strLen) as SIZE_T) as _;
                        memcpy(
                            *(*pvarDest).__bindgen_anon_1.calpstr.pElems.add(i as usize) as *mut _,
                            *(*pvarSrc).__bindgen_anon_1.calpstr.pElems.add(i as usize) as *const _,
                            strLen,
                        );
                        i += 1;
                    }
                } else {
                    CopyMemory!(
                        (*pvarDest).__bindgen_anon_1.capropvar.pElems as *mut _,
                        (*pvarSrc).__bindgen_anon_1.capropvar.pElems as *const _,
                        len as usize * elemSize as usize,
                    );
                }
            } else if (*pvarSrc).vt as i32 & VT_ARRAY != 0 {
                (*pvarDest).__bindgen_anon_1.uhVal.QuadPart = 0;
                return SafeArrayCopy((*pvarSrc).__bindgen_anon_1.parray, &mut (*pvarDest).__bindgen_anon_1.parray);
            } else {
                WARN!("Invalid/unsupported type %d\n", (*pvarSrc).vt as i32);
            }
        }
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoFileTimeNow(filetime: *mut FILETIME) -> HRESULT {
    GetSystemTimeAsFileTime(filetime as LPFILETIME);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoCreateGuid(guid: *mut GUID) -> HRESULT {
    let mut status: RPC_STATUS;

    if guid.is_null() {
        return E_INVALIDARG;
    }

    status = UuidCreate(guid as *mut UUID);
    if status == RPC_S_OK || status == (RPC_S_UUID_LOCAL_ONLY as RPC_STATUS) {
        return S_OK;
    }
    return HRESULT_FROM_WIN32!(status);
}

#[no_mangle]
pub unsafe extern "system" fn CoQueryProxyBlanket(proxy: *mut IUnknown, authn_service: *mut DWORD, authz_service: *mut DWORD, servername: *mut *mut OLECHAR, authn_level: *mut DWORD, imp_level: *mut DWORD, auth_info: *mut *mut core::ffi::c_void, capabilities: *mut DWORD) -> HRESULT {
    let mut client_security: *mut IClientSecurity = core::ptr::null_mut::<IClientSecurity>();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(proxy, &raw const IID_IClientSecurity, &raw mut client_security as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IClientSecurity_QueryBlanket(client_security, proxy, authn_service, authz_service, servername, authn_level, imp_level, auth_info, capabilities);
        IClientSecurity_Release(client_security);
    }

    if hr < 0 {
        ERR!("-- failed with %#lx.\n", hr);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoSetProxyBlanket(
    proxy: *mut IUnknown,
    authn_service: DWORD,
    authz_service: DWORD,
    servername: *mut OLECHAR,
    authn_level: DWORD,
    imp_level: DWORD,
    auth_info: *mut core::ffi::c_void,
    capabilities: DWORD,
) -> HRESULT {
    let mut client_security: *mut IClientSecurity = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(
        proxy,
        core::ptr::addr_of!(IID_IClientSecurity),
        &mut client_security as *mut *mut IClientSecurity as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IClientSecurity_SetBlanket(
            client_security,
            proxy,
            authn_service,
            authz_service,
            servername,
            authn_level,
            imp_level,
            auth_info,
            capabilities,
        );
        IClientSecurity_Release(client_security);
    }

    if hr < 0 {
        ERR!("-- failed with %#lx.\n", hr);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoCopyProxy(proxy: *mut IUnknown, proxy_copy: *mut *mut IUnknown) -> HRESULT {
    let mut client_security: *mut IClientSecurity = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = (*(*proxy).lpVtbl).QueryInterface.unwrap_unchecked()(
        proxy,
        &raw const IID_IClientSecurity,
        &raw mut client_security as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IClientSecurity_CopyProxy(client_security, proxy, proxy_copy);
        IClientSecurity_Release(client_security);
    }

    if hr < 0 {
        ERR!("-- failed with %#lx.\n", hr);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoQueryClientBlanket(authn_service: *mut DWORD, authz_service: *mut DWORD, servername: *mut *mut OLECHAR, authn_level: *mut DWORD, imp_level: *mut DWORD, privs: *mut RPC_AUTHZ_HANDLE, capabilities: *mut DWORD) -> HRESULT {
    let mut server_security: *mut IServerSecurity = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CoGetCallContext(&IID_IServerSecurity, &mut server_security as *mut *mut IServerSecurity as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IServerSecurity_QueryBlanket(server_security, authn_service, authz_service, servername, authn_level,
                imp_level, privs, capabilities);
        IServerSecurity_Release(server_security);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoImpersonateClient() -> HRESULT {
    let mut server_security: *mut IServerSecurity = core::ptr::null_mut::<IServerSecurity>();
    let mut hr: HRESULT = 0;

    hr = CoGetCallContext(
        &raw const IID_IServerSecurity,
        &raw mut server_security as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IServerSecurity_ImpersonateClient(server_security);
        IServerSecurity_Release(server_security);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoRevertToSelf() -> HRESULT {
    let mut server_security: *mut IServerSecurity = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CoGetCallContext(&IID_IServerSecurity, &mut server_security as *mut *mut IServerSecurity as *mut *mut core::ffi::c_void);
    if 0 <= hr {
        hr = IServerSecurity_RevertToSelf(server_security);
        IServerSecurity_Release(server_security);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoInitializeSecurity(
    sd: PSECURITY_DESCRIPTOR,
    cAuthSvc: LONG,
    asAuthSvc: *mut SOLE_AUTHENTICATION_SERVICE,
    reserved1: *mut core::ffi::c_void,
    authn_level: DWORD,
    imp_level: DWORD,
    reserved2: *mut core::ffi::c_void,
    capabilities: DWORD,
    reserved3: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%p, %ld, %p, %p, %ld, %ld, %p, %ld, %p stub\n", sd, cAuthSvc, asAuthSvc, reserved1, authn_level, imp_level, reserved2, capabilities, reserved3);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoGetObjectContext(riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut context: *mut IObjContext = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();
    hr = CoGetContextToken(&mut context as *mut *mut IObjContext as *mut ULONG_PTR);
    if hr < 0 {
        return hr;
    }

    return IObjContext_QueryInterface(context, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn CoGetDefaultContext(
    r#type: APTTYPE,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%d, %s, %p stub\n", type, debugstr_guid(riid), obj);
    E_NOINTERFACE
}

#[no_mangle]
pub unsafe extern "system" fn CoGetCallState(arg1: i32, arg2: *mut ULONG) -> HRESULT {
    // FIXME("%d, %p.\n", arg1, arg2);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CoGetActivationState(
    guid: GUID,
    arg2: DWORD,
    arg3: *mut DWORD,
) -> HRESULT {
    // FIXME("%s, %lx, %p.\n", debugstr_guid(&guid), arg2, arg3);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CoGetTreatAsClass(clsidOld: REFCLSID, clsidNew: *mut CLSID) -> HRESULT {
    let mut buffW: [WCHAR; (CHARS_IN_GUID as _)] = [0; (CHARS_IN_GUID as _)];
    let mut len: LONG = core::mem::size_of::<[WCHAR; (CHARS_IN_GUID as _)]>() as LONG;
    let mut hr: HRESULT = S_OK;
    let mut hkey: HKEY = core::ptr::null_mut();

    if clsidOld.is_null() || clsidNew.is_null() {
        return E_INVALIDARG;
    }

    *clsidNew = *clsidOld;

    hr = open_key_for_clsid(clsidOld, RUSTCONV_WSTR_5B9913F54607.as_ptr(), KEY_READ as REGSAM, &raw mut hkey);
    'done: {
        if hr < 0 {
            hr = S_FALSE;
            break 'done;
        }

        if RegQueryValueW(hkey, core::ptr::null(), buffW.as_mut_ptr(), &raw mut len) != 0 {
            hr = S_FALSE;
            break 'done;
        }

        hr = CLSIDFromString(buffW.as_mut_ptr() as LPCOLESTR, clsidNew as LPCLSID);
        if hr < 0 {
            ERR!("Failed to get CLSID from string %s, hr %#lx.\n", debugstr_w(buffW.as_mut_ptr()), hr);
        }
    }
    if !hkey.is_null() {
        RegCloseKey(hkey);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn ProgIDFromCLSID(clsid: REFCLSID, progid: *mut LPOLESTR) -> HRESULT {
    let mut data: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();
    let mut progidlen: LONG = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut opposite: REGSAM = if core::mem::size_of::<*mut core::ffi::c_void>() > core::mem::size_of::<core::ffi::c_int>() {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    };
    let mut is_wow64: BOOL = 0;
    let mut hr: HRESULT;

    if progid.is_null() {
        return E_INVALIDARG;
    }

    *progid = core::ptr::null_mut();

    data.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
    if FindActCtxSectionGuid(0, core::ptr::null(), ACTIVATION_CONTEXT_SECTION_COM_SERVER_REDIRECTION,
            clsid, &mut data) != 0
    {
        let comclass: *mut comclassredirect_data = data.lpData as *mut comclassredirect_data;
        if (*comclass).progid_len != 0 {
            let mut ptrW: *mut WCHAR;

            *progid = CoTaskMemAlloc(((*comclass).progid_len as usize + core::mem::size_of::<WCHAR>()) as SIZE_T) as LPOLESTR;
            if (*progid).is_null() {
                return E_OUTOFMEMORY;
            }

            ptrW = (comclass as *mut BYTE).add((*comclass).progid_offset as usize) as *mut WCHAR;
            memcpy(*progid as *mut core::ffi::c_void, ptrW as *const core::ffi::c_void,
                (*comclass).progid_len as usize + core::mem::size_of::<WCHAR>());
            return S_OK;
        } else {
            return REGDB_E_CLASSNOTREG;
        }
    }

    hr = open_key_for_clsid(clsid, RUSTCONV_WSTR_89E3C2C9E5FD.as_ptr(), KEY_READ, &mut hkey);
    if (hr < 0) && (opposite == KEY_WOW64_32KEY || (IsWow64Process(GetCurrentProcess(), &mut is_wow64) != 0 && is_wow64 != 0)) {
        hr = open_key_for_clsid(clsid, RUSTCONV_WSTR_89E3C2C9E5FD.as_ptr(), opposite | KEY_READ, &mut hkey);
        if hr < 0 {
            return hr;
        }
    }

    if RegQueryValueW(hkey, core::ptr::null(), core::ptr::null_mut(), &mut progidlen) != 0 {
        hr = REGDB_E_CLASSNOTREG;
    }

    if hr == S_OK {
        *progid = CoTaskMemAlloc((progidlen as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPOLESTR;
        if !(*progid).is_null() {
            if RegQueryValueW(hkey, core::ptr::null(), *progid, &mut progidlen) != 0 {
                hr = REGDB_E_CLASSNOTREG;
                CoTaskMemFree(*progid as LPVOID);
                *progid = core::ptr::null_mut();
            }
        } else {
            hr = E_OUTOFMEMORY;
        }
    }

    RegCloseKey(hkey);
    hr
}

unsafe extern "C" fn is_valid_hex(c: WCHAR) -> BOOL {
    if !(((c >= '0' as WCHAR) && (c <= '9' as WCHAR))
        || ((c >= 'a' as WCHAR) && (c <= 'f' as WCHAR))
        || ((c >= 'A' as WCHAR) && (c <= 'F' as WCHAR)))
    {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn guid_from_string(s: LPCWSTR, id: *mut GUID) -> BOOL {
    let mut i: i32;

    if s.is_null() || *s.offset(0 as isize) != '{' as u16 {
        memset(id as *mut core::ffi::c_void, 0, core::mem::size_of::<GUID>());
        if s.is_null() { return (TRUE) as BOOL; }
        return (FALSE) as BOOL;
    }

    /* In form {XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX} */

    (*id).Data1 = 0;
    i = 1;
    while i < 9 {
        if is_valid_hex(*s.offset(i as isize)) == 0 { return (FALSE) as BOOL; }
        (*id).Data1 = ((*id).Data1 << 4) | guid_conv_table[*s.offset(i as isize) as usize] as u32;
        i += 1;
    }
    if *s.offset(9 as isize) != '-' as u16 { return (FALSE) as BOOL; }

    (*id).Data2 = 0;
    i = 10;
    while i < 14 {
        if is_valid_hex(*s.offset(i as isize)) == 0 { return (FALSE) as BOOL; }
        (*id).Data2 = (((*id).Data2 as i32) << 4 | guid_conv_table[*s.offset(i as isize) as usize] as i32) as u16;
        i += 1;
    }
    if *s.offset(14 as isize) != '-' as u16 { return (FALSE) as BOOL; }

    (*id).Data3 = 0;
    i = 15;
    while i < 19 {
        if is_valid_hex(*s.offset(i as isize)) == 0 { return (FALSE) as BOOL; }
        (*id).Data3 = (((*id).Data3 as i32) << 4 | guid_conv_table[*s.offset(i as isize) as usize] as i32) as u16;
        i += 1;
    }
    if *s.offset(19 as isize) != '-' as u16 { return (FALSE) as BOOL; }

    i = 20;
    while i < 37 {
        if i == 24 {
            if *s.offset(i as isize) != '-' as u16 { return (FALSE) as BOOL; }
            i += 1;
        }
        if is_valid_hex(*s.offset(i as isize)) == 0 || is_valid_hex(*s.offset((i + 1) as isize)) == 0 {
            return (FALSE) as BOOL;
        }
        (*id).Data4[((i - 20) / 2) as usize] =
            ((guid_conv_table[*s.offset(i as isize) as usize] as i32) << 4
                | guid_conv_table[*s.offset((i + 1) as isize) as usize] as i32) as u8;
        i += 2;
    }

    if *s.offset(37 as isize) == '}' as u16 && *s.offset(38 as isize) == 0 {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn clsid_from_string_reg(progid: LPCOLESTR, clsid: *mut CLSID) -> HRESULT {
    let mut buf2: [WCHAR; (CHARS_IN_GUID as _)] = [0; (CHARS_IN_GUID as _)];
    let mut buf2len: LONG = core::mem::size_of::<[WCHAR; (CHARS_IN_GUID as _)]>() as LONG;
    let mut xhkey: HKEY = core::ptr::null_mut();
    let mut buf: *mut WCHAR;

    memset(clsid as *mut core::ffi::c_void, 0, core::mem::size_of::<CLSID>());
    buf = malloc(((lstrlenW(progid as LPCWSTR) as usize + 8) * core::mem::size_of::<WCHAR>()) as usize) as *mut WCHAR;
    if buf.is_null() {
        return E_OUTOFMEMORY;
    }

    lstrcpyW(buf as LPWSTR, progid as LPCWSTR);
    lstrcatW(buf as LPWSTR, RUSTCONV_WSTR_1ED916BE6B34.as_ptr() as LPCWSTR);
    if open_classes_key(HKEY_CLASSES_ROOT, buf, MAXIMUM_ALLOWED, &mut xhkey) != 0 {
        free(buf as *mut core::ffi::c_void);
        WARN!("couldn't open key for ProgID %s\n", debugstr_w(progid as *const WCHAR));
        return CO_E_CLASSSTRING;
    }
    free(buf as *mut core::ffi::c_void);

    if RegQueryValueW(xhkey, core::ptr::null(), buf2.as_mut_ptr() as LPWSTR, &mut buf2len) != 0 {
        RegCloseKey(xhkey);
        WARN!("couldn't query clsid value for ProgID %s\n", debugstr_w(progid as *const WCHAR));
        return CO_E_CLASSSTRING;
    }
    RegCloseKey(xhkey);
    if guid_from_string(buf2.as_ptr() as LPCWSTR, clsid as *mut GUID) != 0 {
        S_OK
    } else {
        CO_E_CLASSSTRING
    }
}

#[no_mangle]
pub unsafe extern "system" fn CLSIDFromProgID(progid: LPCOLESTR, clsid: *mut CLSID) -> HRESULT {
    let mut data: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();

    if progid.is_null() || clsid.is_null() {
        return E_INVALIDARG;
    }

    data.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
    if FindActCtxSectionStringW(
        0,
        core::ptr::null(),
        ACTIVATION_CONTEXT_SECTION_COM_PROGID_REDIRECTION,
        progid,
        &mut data,
    ) != 0
    {
        let progiddata: *mut progidredirect_data = data.lpData as *mut progidredirect_data;
        let alias: *mut CLSID = (data.lpSectionBase as *mut u8)
            .offset((*progiddata).clsid_offset as isize) as *mut CLSID;
        *clsid = *alias;
        return S_OK;
    }

    clsid_from_string_reg(progid, clsid)
}

#[no_mangle]
pub unsafe extern "system" fn CLSIDFromProgIDEx(
    progid: LPCOLESTR,
    clsid: *mut CLSID,
) -> HRESULT {
    // FIXME("%s, %p: semi-stub\n", debugstr_w(progid), clsid);
    CLSIDFromProgID(progid, clsid)
}

#[no_mangle]
pub unsafe extern "system" fn CLSIDFromString(str: LPCOLESTR, clsid: LPCLSID) -> HRESULT {
    let mut tmp_id: CLSID = core::mem::zeroed();
    let mut hr: HRESULT;

    if clsid.is_null() {
        return E_INVALIDARG;
    }

    if guid_from_string(str as LPCWSTR, clsid as *mut GUID) != 0 {
        return S_OK;
    }

    /* It appears a ProgID is also valid */
    hr = clsid_from_string_reg(str, &mut tmp_id);
    if hr >= 0 {
        *clsid = tmp_id;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn IIDFromString(str: LPCOLESTR, iid: *mut IID) -> HRESULT {
    if !str.is_null() {
        // fall through to length check below
    } else {
        memset(iid as *mut core::ffi::c_void, 0, core::mem::size_of::<IID>());
        return S_OK;
    }

    /* length mismatch is a special case */
    if lstrlenW(str) + 1 != (CHARS_IN_GUID as i32) {
        return E_INVALIDARG;
    }

    if *str.offset(0 as isize) as i32 != '{' as i32 {
        return CO_E_IIDSTRING;
    }

    if guid_from_string(str as LPCWSTR, iid as *mut GUID) != 0 {
        S_OK
    } else {
        CO_E_IIDSTRING
    }
}

#[no_mangle]
pub unsafe extern "system" fn StringFromCLSID(clsid: *const CLSID, str: *mut LPOLESTR) -> HRESULT {
    *str = CoTaskMemAlloc((CHARS_IN_GUID as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as LPOLESTR;
    if (*str).is_null() {
        return E_OUTOFMEMORY;
    }
    StringFromGUID2(clsid as *const GUID, *str, (CHARS_IN_GUID) as INT);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn StringFromGUID2(guid: *const GUID, str: LPOLESTR, cmax: INT) -> INT {
    if guid.is_null() || cmax < (CHARS_IN_GUID as INT) {
        return 0;
    }
    swprintf(
        str,
        (CHARS_IN_GUID as _),
        RUSTCONV_WSTR_FF65F7182CB1.as_ptr(),
        (*guid).Data1,
        (*guid).Data2 as INT,
        (*guid).Data3 as INT,
        (*guid).Data4[0] as INT,
        (*guid).Data4[1] as INT,
        (*guid).Data4[2] as INT,
        (*guid).Data4[3] as INT,
        (*guid).Data4[4] as INT,
        (*guid).Data4[5] as INT,
        (*guid).Data4[6] as INT,
        (*guid).Data4[7] as INT,
    );
    (CHARS_IN_GUID as i32)
}

unsafe extern "C" fn init_multi_qi(count: DWORD, mqi: *mut MULTI_QI, hr: HRESULT) {
    let mut i: ULONG = 0;
    while i < count {
        (*mqi.offset(i as isize)).pItf = core::ptr::null_mut();
        (*mqi.offset(i as isize)).hr = hr;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn return_multi_qi(
    unk: *mut IUnknown,
    count: DWORD,
    mqi: *mut MULTI_QI,
    include_unk: BOOL,
) -> HRESULT {
    let mut index: ULONG = 0;
    let mut fetched: ULONG = 0;

    if include_unk != 0 {
        (*mqi.add(0 as usize)).hr = S_OK;
        (*mqi.add(0 as usize)).pItf = unk as _;
        index = 1;
        fetched = 1;
    }

    while index < count {
        (*mqi.add(index as usize)).hr = IUnknown_QueryInterface(
            unk,
            (*mqi.add(index as usize)).pIID,
            &raw mut (*mqi.add(index as usize)).pItf as *mut *mut core::ffi::c_void,
        );
        if (*mqi.add(index as usize)).hr == S_OK {
            fetched = fetched.wrapping_add(1);
        }
        index = index.wrapping_add(1);
    }

    if include_unk == 0 {
        IUnknown_Release(unk);
    }

    if fetched == 0 {
        return E_NOINTERFACE;
    }

    if fetched == count {
        S_OK
    } else {
        CO_S_NOTALLINTERFACES
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoGetInstanceFromFile(
    server_info: *mut COSERVERINFO,
    mut rclsid: *mut CLSID,
    outer: *mut IUnknown,
    cls_context: DWORD,
    grfmode: DWORD,
    filename: *mut OLECHAR,
    count: DWORD,
    results: *mut MULTI_QI,
) -> HRESULT {
    let mut pf: *mut IPersistFile = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut clsid: CLSID = core::mem::zeroed();
    let mut hr: HRESULT;

    if count == 0 || results.is_null() {
        return E_INVALIDARG;
    }

    if !server_info.is_null() {
        FIXME!("() non-NULL server_info not supported\n");
    }

    init_multi_qi(count, results, E_NOINTERFACE);

    if rclsid.is_null() {
        hr = GetClassFile(filename as LPCOLESTR, &mut clsid);
        if hr < 0 {
            ERR!("Failed to get CLSID from a file.\n");
            return hr;
        }

        rclsid = &mut clsid;
    }

    hr = CoCreateInstance(
        rclsid,
        outer,
        cls_context,
        &IID_IUnknown,
        &mut obj as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        init_multi_qi(count, results, hr);
        return hr;
    }

    /* Init from file */
    hr = IUnknown_QueryInterface(
        obj,
        &IID_IPersistFile,
        &mut pf as *mut *mut IPersistFile as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        init_multi_qi(count, results, hr);
        IUnknown_Release(obj);
        return hr;
    }

    hr = IPersistFile_Load(pf, filename as LPCOLESTR, grfmode);
    IPersistFile_Release(pf);
    if hr >= 0 {
        return return_multi_qi(obj, count, results, (FALSE) as BOOL);
    } else {
        init_multi_qi(count, results, hr);
        IUnknown_Release(obj);
        return hr;
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoGetInstanceFromIStorage(
    server_info: *mut COSERVERINFO,
    rclsid: *mut CLSID,
    outer: *mut IUnknown,
    cls_context: DWORD,
    storage: *mut IStorage,
    count: DWORD,
    results: *mut MULTI_QI,
) -> HRESULT {
    let mut ps: *mut IPersistStorage = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut rclsid = rclsid;

    if count == 0 || results.is_null() || storage.is_null() {
        return E_INVALIDARG;
    }

    if !server_info.is_null() {
        FIXME!("() non-NULL server_info not supported\n");
    }

    init_multi_qi(count, results, E_NOINTERFACE);

    if rclsid.is_null() {
        memset(
            &mut stat.clsid as *mut CLSID as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<CLSID>(),
        );
        hr = IStorage_Stat(storage, &mut stat, STATFLAG_NONAME);
        if hr < 0 {
            ERR!("Failed to get CLSID from a storage.\n");
            return hr;
        }

        rclsid = &mut stat.clsid;
    }

    hr = CoCreateInstance(
        rclsid,
        outer,
        cls_context,
        &IID_IUnknown,
        &mut obj as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        return hr;
    }

    /* Init from IStorage */
    hr = IUnknown_QueryInterface(
        obj,
        &IID_IPersistStorage,
        &mut ps as *mut *mut IPersistStorage as *mut *mut core::ffi::c_void
    );
    if hr < 0 {
        ERR!("failed to get IPersistStorage\n");
    }

    if !ps.is_null() {
        IPersistStorage_Load(ps, storage);
        IPersistStorage_Release(ps);
    }

    return_multi_qi(obj, count, results, (FALSE) as BOOL)
}

#[no_mangle]
pub unsafe extern "system" fn CoCreateInstance(
    rclsid: *const CLSID,
    outer: *mut IUnknown,
    cls_context: DWORD,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut multi_qi: MULTI_QI = MULTI_QI {
        pIID: riid,
        pItf: core::ptr::null_mut(),
        hr: 0,
    };
    let mut hr: HRESULT;

    if obj.is_null() {
        return E_POINTER;
    }

    hr = CoCreateInstanceEx(
        rclsid,
        outer,
        cls_context,
        core::ptr::null_mut(),
        1 as ULONG,
        &mut multi_qi,
    );
    *obj = multi_qi.pItf as *mut core::ffi::c_void;
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoCreateInstanceFromApp(
    rclsid: REFCLSID,
    outer: *mut IUnknown,
    cls_context: DWORD,
    server_info: *mut core::ffi::c_void,
    count: ULONG,
    results: *mut MULTI_QI,
) -> HRESULT {
    return CoCreateInstanceEx(
        rclsid,
        outer,
        cls_context | CLSCTX_APPCONTAINER,
        (server_info).cast(),
        count,
        results,
    );
}

unsafe extern "C" fn com_get_class_object(
    rclsid: *const CLSID,
    clscontext: DWORD,
    server_info: *mut COSERVERINFO,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut clsreg: class_reg_data = core::mem::zeroed();
    let mut hr: HRESULT = E_UNEXPECTED;
    let mut registered_obj: *mut IUnknown;
    let mut apt: *mut apartment;

    if obj.is_null() {
        return E_INVALIDARG;
    }

    *obj = core::ptr::null_mut();

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    if !server_info.is_null() {
        FIXME!(
            "server_info name %s, authinfo %p\n",
            debugstr_w((*server_info).pwszName),
            (*server_info).pAuthInfo
        );
    }

    if clscontext & CLSCTX_INPROC_SERVER != 0 {
        if ((IsEqualCLSID!(rclsid, &raw const CLSID_InProcFreeMarshaler)) != 0)
            || ((IsEqualCLSID!(rclsid, &raw const CLSID_GlobalOptions)) != 0)
            || (clscontext & CLSCTX_APPCONTAINER == 0
                && ((IsEqualCLSID!(rclsid, &raw const CLSID_ManualResetEvent)) != 0))
            || ((IsEqualCLSID!(rclsid, &raw const CLSID_StdGlobalInterfaceTable)) != 0)
        {
            apartment_release(apt);

            if ((IsEqualCLSID!(rclsid, &raw const CLSID_GlobalOptions)) != 0) {
                return get_builtin_class_factory(rclsid, riid, obj);
            } else {
                return Ole32DllGetClassObject(rclsid, riid, obj);
            }
        }
    }

    if clscontext & CLSCTX_INPROC != 0 {
        let mut data: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();

        data.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
        /* search activation context first */
        if FindActCtxSectionGuid(
            FIND_ACTCTX_SECTION_KEY_RETURN_HACTCTX,
            core::ptr::null(),
            ACTIVATION_CONTEXT_SECTION_COM_SERVER_REDIRECTION,
            rclsid,
            &mut data,
        ) != 0
        {
            let comclass: *mut comclassredirect_data = data.lpData as *mut comclassredirect_data;

            clsreg.u.actctx.module_name =
                (data.lpSectionBase as *mut BYTE).add((*comclass).name_offset as usize) as *mut WCHAR;
            clsreg.u.actctx.hactctx = data.hActCtx;
            clsreg.u.actctx.threading_model = (*comclass).model;
            clsreg.origin = (CLASS_REG_ACTCTX as u32);

            hr = apartment_get_inproc_class_object(
                apt,
                &mut clsreg,
                &mut (*comclass).clsid,
                riid,
                clscontext,
                obj,
            );
            ReleaseActCtx(data.hActCtx);
            apartment_release(apt);
            return hr;
        }
    }

    /*
     * First, try and see if we can't match the class ID with one of the
     * registered classes.
     */
    if clscontext & CLSCTX_APPCONTAINER == 0 && {
        registered_obj = com_get_registered_class_object(apt, rclsid, clscontext);
        !registered_obj.is_null()
    } {
        hr = IUnknown_QueryInterface(registered_obj, riid, obj);
        IUnknown_Release(registered_obj);
        apartment_release(apt);
        return hr;
    }

    /* First try in-process server */
    if clscontext & CLSCTX_INPROC_SERVER != 0 {
        let mut hkey: HKEY = core::ptr::null_mut();

        hr = open_key_for_clsid(
            rclsid,
            RUSTCONV_WSTR_F685DFB536FF.as_ptr(),
            KEY_READ,
            &mut hkey,
        );
        if hr < 0 {
            if hr == REGDB_E_CLASSNOTREG {
                ERR!("class %s not registered\n", debugstr_guid(rclsid));
            } else if hr == REGDB_E_KEYMISSING {
                WARN!(
                    "class %s not registered as in-proc server\n",
                    debugstr_guid(rclsid)
                );
                hr = REGDB_E_CLASSNOTREG;
            }
        }

        if hr >= 0 {
            clsreg.u.hkey = hkey;
            clsreg.origin = (CLASS_REG_REGISTRY as u32);

            hr = apartment_get_inproc_class_object(apt, &mut clsreg, rclsid, riid, clscontext, obj);
            RegCloseKey(hkey);
        }

        /* return if we got a class, otherwise fall through to one of the
         * other types */
        if hr >= 0 {
            apartment_release(apt);
            return hr;
        }
    }

    /* Next try in-process handler */
    if clscontext & CLSCTX_INPROC_HANDLER != 0 {
        let mut hkey: HKEY = core::ptr::null_mut();

        hr = open_key_for_clsid(
            rclsid,
            RUSTCONV_WSTR_CE60A4EB6FB9.as_ptr(),
            KEY_READ,
            &mut hkey,
        );
        if hr < 0 {
            if hr == REGDB_E_CLASSNOTREG {
                ERR!("class %s not registered\n", debugstr_guid(rclsid));
            } else if hr == REGDB_E_KEYMISSING {
                WARN!(
                    "class %s not registered in-proc handler\n",
                    debugstr_guid(rclsid)
                );
                hr = REGDB_E_CLASSNOTREG;
            }
        }

        if hr >= 0 {
            clsreg.u.hkey = hkey;
            clsreg.origin = (CLASS_REG_REGISTRY as u32);

            hr = apartment_get_inproc_class_object(apt, &mut clsreg, rclsid, riid, clscontext, obj);
            RegCloseKey(hkey);
        }

        /* return if we got a class, otherwise fall through to one of the
         * other types */
        if hr >= 0 {
            apartment_release(apt);
            return hr;
        }
    }
    apartment_release(apt);

    /* Next try out of process */
    if clscontext & CLSCTX_LOCAL_SERVER != 0 {
        hr = rpc_get_local_class_object(rclsid, riid, obj);
        if hr >= 0 {
            return hr;
        }
    }

    /* Finally try remote: this requires networked DCOM (a lot of work) */
    if clscontext & CLSCTX_REMOTE_SERVER != 0 {
        hr = REGDB_E_CLASSNOTREG;
    }

    if hr < 0 {
        ERR!(
            "no class object %s could be created for context %#lx\n",
            debugstr_guid(rclsid),
            clscontext
        );
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoCreateInstanceEx(
    rclsid: REFCLSID,
    outer: *mut IUnknown,
    cls_context: DWORD,
    server_info: *mut COSERVERINFO,
    count: ULONG,
    results: *mut MULTI_QI,
) -> HRESULT {
    let mut factory: *mut IClassFactory = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut clsid: CLSID = core::mem::zeroed();
    let mut hr: HRESULT;

    if count == 0 || results.is_null() {
        return E_INVALIDARG;
    }

    if !server_info.is_null() {
        FIXME!("Server info is not supported.\n");
    }

    init_multi_qi(count, results, E_NOINTERFACE);

    clsid = *rclsid;
    if (cls_context & CLSCTX_APPCONTAINER) == 0 {
        CoGetTreatAsClass(rclsid, &mut clsid);
    }

    hr = com_get_class_object(&mut clsid, cls_context, core::ptr::null_mut(), &IID_IClassFactory, &mut factory as *mut *mut IClassFactory as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    hr = IClassFactory_CreateInstance(factory, outer, (*results.offset(0 as isize)).pIID, &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    IClassFactory_Release(factory);
    if hr < 0 {
        if hr == CLASS_E_NOAGGREGATION && !outer.is_null() {
            FIXME!("Class %s does not support aggregation\n", debugstr_guid(&mut clsid));
        } else {
            FIXME!("no instance created for interface %s of class %s, hr %#lx.\n",
                debugstr_guid((*results.offset(0 as isize)).pIID), debugstr_guid(&mut clsid), hr);
        }
        return hr;
    }

    return return_multi_qi(unk, count, results, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "system" fn CoGetClassObject(
    rclsid: REFCLSID,
    clscontext: DWORD,
    server_info: *mut COSERVERINFO,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // C: `HRESULT WINAPI DECLSPEC_HOTPATCH CoGetClassObject(..)`; the hotpatch prologue has no Rust form.
    TRACE!("%s, %#lx, %s\n", debugstr_guid(rclsid), clscontext, debugstr_guid(riid));
    com_get_class_object(rclsid, clscontext, server_info, riid, obj)
}

#[no_mangle]
pub unsafe extern "system" fn CoFreeUnusedLibraries() {
    CoFreeUnusedLibrariesEx(INFINITE, 0);
}
#[no_mangle]
pub unsafe extern "system" fn CoGetCallContext(riid: *const IID, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut tlsdata: *mut tlsdata = ::core::ptr::null_mut::<tlsdata>();
    let mut hr: HRESULT = 0;
    hr = com_get_tlsdata(&raw mut tlsdata);
    if hr < 0 {
        return hr;
    }
    if (*tlsdata).call_state.is_null() {
        return RPC_E_CALL_COMPLETE;
    }
    return IUnknown_QueryInterface((*tlsdata).call_state, riid, obj);
}

#[no_mangle]
pub unsafe extern "system" fn CoSwitchCallContext(context: *mut IUnknown, old_context: *mut *mut IUnknown) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    /* Reference counts are not touched. */
    *old_context = (*tlsdata).call_state;
    (*tlsdata).call_state = context;

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterInitializeSpy(
    spy: *mut IInitializeSpy,
    cookie: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut entry: *mut init_spy = core::ptr::null_mut::<init_spy>();
    let mut id: u32;
    let mut hr: HRESULT;
    let mut spy = spy;

    if spy.is_null() || cookie.is_null() {
        return E_INVALIDARG;
    }

    // As on Windows 11, whatever fails from here on leaves a cookie of -1.
    (*cookie).QuadPart = u64::MAX as _;

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    hr = IInitializeSpy_QueryInterface(spy, &IID_IInitializeSpy, &mut spy as *mut *mut IInitializeSpy as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    entry = malloc(core::mem::size_of::<init_spy>() as usize) as *mut init_spy;
    if entry.is_null() {
        IInitializeSpy_Release(spy);
        return E_OUTOFMEMORY;
    }

    (*entry).spy = spy;

    id = 0;
    while !get_spy_entry(tlsdata, id).is_null() {
        id = id.wrapping_add(1);
    }

    (*entry).id = id;
    list_add_head(&mut (*tlsdata).spies, &mut (*entry).entry);

    (*cookie).u.HighPart = GetCurrentThreadId() as _;
    (*cookie).u.LowPart = (*entry).id;

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoRevokeInitializeSpy(cookie: ULARGE_INTEGER) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut spy: *mut init_spy = core::ptr::null_mut();
    let mut hr: HRESULT;

    if cookie.u.HighPart != GetCurrentThreadId() {
        return E_INVALIDARG;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    spy = get_spy_entry(tlsdata, cookie.u.LowPart);
    if spy.is_null() {
        return E_INVALIDARG;
    }

    IInitializeSpy_Release((*spy).spy);
    (*spy).spy = core::ptr::null_mut();
    if (*tlsdata).spies_lock == 0 {
        list_remove(&mut (*spy).entry);
        free(spy as *mut core::ffi::c_void);
    }
    S_OK
}

unsafe extern "C" fn com_peek_message(apt: *mut apartment, msg: *mut MSG) -> BOOL {
    return ((!(*apt).win.is_null()
        && PeekMessageW(msg, (*apt).win, 0, 0, PM_REMOVE | PM_NOYIELD) != 0)
        || PeekMessageW(msg, core::ptr::null_mut(), WM_DDE_FIRST, WM_DDE_LAST, PM_REMOVE | PM_NOYIELD) != 0
        || PeekMessageW(msg, core::ptr::null_mut(), 0, 0, PM_QS_PAINT | PM_QS_SENDMESSAGE | PM_REMOVE | PM_NOYIELD) != 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CoWaitForMultipleHandles(flags: DWORD, timeout: DWORD, handle_count: ULONG, handles: *mut HANDLE, index: *mut DWORD) -> HRESULT {
    let mut check_apc: BOOL = (flags & COWAIT_ALERTABLE != 0) as BOOL;
    let mut message_loop: BOOL;
    let mut quit = C2RustUnnamed_24 { post: (FALSE as i32), code: 0 };
    let mut start_time: DWORD;
    let mut wait_flags: DWORD = 0;
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut apt: *mut apartment;
    let mut hr: HRESULT;

    if index.is_null() {
        return E_INVALIDARG;
    }

    *index = 0;

    if handles.is_null() {
        return E_INVALIDARG;
    }

    if handle_count == 0 {
        return RPC_E_NO_SYNC;
    }

    hr = com_get_tlsdata(&raw mut tlsdata);
    if hr < 0 {
        return hr;
    }

    apt = com_get_current_apt();
    message_loop = (!apt.is_null() && (*apt).multi_threaded == 0) as BOOL;

    if flags & COWAIT_WAITALL != 0 {
        wait_flags |= MWMO_WAITALL;
    }
    if flags & COWAIT_ALERTABLE != 0 {
        wait_flags |= MWMO_ALERTABLE;
    }

    start_time = GetTickCount();

    loop {
        let now: DWORD = GetTickCount();
        let mut res: DWORD;

        if now.wrapping_sub(start_time) > timeout {
            hr = RPC_S_CALLPENDING;
            break;
        }

        if message_loop != 0 {
            res = WAIT_TIMEOUT;

            if check_apc != 0 {
                res = WaitForMultipleObjectsEx(handle_count, handles, (flags & COWAIT_WAITALL != 0) as BOOL, 0, (TRUE) as BOOL);
                check_apc = (FALSE) as BOOL;
            }

            if res == WAIT_TIMEOUT {
                res = MsgWaitForMultipleObjectsEx(handle_count, handles,
                        if timeout == INFINITE { INFINITE } else { start_time.wrapping_add(timeout).wrapping_sub(now) },
                        QS_SENDMESSAGE | QS_ALLPOSTMESSAGE | QS_PAINT, wait_flags);
            }

            if res == WAIT_OBJECT_0 + handle_count /* messages available */ {
                let mut msg_count: i32 = 0;
                let mut msg: MSG = core::mem::zeroed();

                if !(*apt).filter.is_null() {
                    let pendingtype: PENDINGTYPE = if (*tlsdata).pending_call_count_server != 0 { PENDINGTYPE_NESTED } else { PENDINGTYPE_TOPLEVEL };
                    let be_handled: DWORD = IMessageFilter_MessagePending((*apt).filter, core::ptr::null_mut() /* FIXME */, now.wrapping_sub(start_time), pendingtype as DWORD);

                    match be_handled as i32 {
                        PENDINGMSG_CANCELCALL => {
                            WARN!("call canceled\n");
                            hr = RPC_E_CALL_CANCELED;
                        }
                        _ /* PENDINGMSG_WAITNOPROCESS, PENDINGMSG_WAITDEFPROCESS, default */ => {
                            /* FIXME: MSDN is very vague about the difference
                             * between WAITNOPROCESS and WAITDEFPROCESS - there
                             * appears to be none, so it is possibly a left-over
                             * from the 16-bit world. */
                        }
                    }
                }

                if (*apt).win.is_null() {
                    /* If window is NULL on apartment, peek at messages so that it will not trigger
                     * MsgWaitForMultipleObjects next time. */
                    PeekMessageW(core::ptr::null_mut(), core::ptr::null_mut(), 0, 0, PM_QS_POSTMESSAGE | PM_NOREMOVE | PM_NOYIELD);
                }

                /* Some apps (e.g. Visio 2010) don't handle WM_PAINT properly and loop forever,
                 * so after processing 100 messages we go back to checking the wait handles */
                loop {
                    let fresh = msg_count;
                    msg_count += 1;
                    if !(fresh < 100 && com_peek_message(apt, &mut msg) != 0) {
                        break;
                    }
                    if msg.message == WM_QUIT {
                        quit.post = (TRUE as i32);
                        quit.code = msg.wParam as UINT;
                    } else {
                        TranslateMessage(&mut msg);
                        DispatchMessageW(&mut msg);
                    }
                }
                continue;
            }
        } else {
            res = WaitForMultipleObjectsEx(handle_count, handles, (flags & COWAIT_WAITALL != 0) as BOOL,
                    if timeout == INFINITE { INFINITE } else { start_time.wrapping_add(timeout).wrapping_sub(now) },
                    (flags & COWAIT_ALERTABLE != 0) as BOOL);
        }

        match res {
            WAIT_TIMEOUT => {
                hr = RPC_S_CALLPENDING;
            }
            WAIT_FAILED => {
                hr = HRESULT_FROM_WIN32!(GetLastError());
            }
            _ => {
                *index = res;
            }
        }
        break;
    }

    if quit.post != 0 {
        PostQuitMessage(quit.code as i32);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterMessageFilter(filter: *mut IMessageFilter, ret_filter: *mut *mut IMessageFilter) -> HRESULT {
    let mut old_filter: *mut IMessageFilter;
    let mut apt: *mut apartment;

    apt = com_get_current_apt();

    /* Can't set a message filter in a multi-threaded apartment */
    if apt.is_null() || (*apt).multi_threaded != 0 {
        WARN!("Can't set message filter in MTA or uninitialized apt\n");
        return CO_E_NOT_SUPPORTED;
    }

    if !filter.is_null() {
        IMessageFilter_AddRef(filter);
    }

    EnterCriticalSection(&raw mut (*apt).cs);

    old_filter = (*apt).filter;
    (*apt).filter = filter;

    LeaveCriticalSection(&raw mut (*apt).cs);

    if !ret_filter.is_null() {
        *ret_filter = old_filter;
    } else if !old_filter.is_null() {
        IMessageFilter_Release(old_filter);
    }

    return S_OK;
}

unsafe extern "C" fn com_revoke_all_ps_clsids() {
    let mut cur: *mut registered_ps = ::core::ptr::null_mut::<registered_ps>();
    let mut cur2: *mut registered_ps = ::core::ptr::null_mut::<registered_ps>();
    EnterCriticalSection(&raw mut cs_registered_ps);
    cur = (registered_proxystubs.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(registered_ps, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut registered_ps;
    cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(registered_ps, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut registered_ps;
    while &raw mut (*cur).entry != &raw mut registered_proxystubs {
        list_remove(&raw mut (*cur).entry);
        free(cur as *mut ::core::ffi::c_void);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(registered_ps, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut registered_ps;
    }
    LeaveCriticalSection(&raw mut cs_registered_ps);
}

unsafe extern "C" fn get_ps_clsid_from_registry(
    path: *const WCHAR,
    mut access: REGSAM,
    pclsid: *mut CLSID,
) -> HRESULT {
    let mut value: [WCHAR; (CHARS_IN_GUID as _)] = [0; (CHARS_IN_GUID as _)];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut len: DWORD;

    access |= KEY_READ;

    if open_classes_key(HKEY_CLASSES_ROOT, path, access, &mut hkey) != 0 {
        return REGDB_E_IIDNOTREG;
    }

    len = core::mem::size_of::<[WCHAR; (CHARS_IN_GUID as _)]>() as DWORD;
    if ERROR_SUCCESS != (RegQueryValueExW(
        hkey,
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        value.as_mut_ptr() as *mut BYTE,
        &mut len,
    ) as LSTATUS) as u32
    {
        return REGDB_E_IIDNOTREG;
    }
    RegCloseKey(hkey);

    if CLSIDFromString(value.as_mut_ptr(), pclsid) != NOERROR {
        return REGDB_E_IIDNOTREG;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoGetPSClsid(riid: *const IID, pclsid: *mut CLSID) -> HRESULT {
    static interfaceW: [u16; 11] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x0066, 0x0061, 0x0063, 0x0065, 0x005C,
    0x0000,
];
    static psW: [u16; 18] = [
    0x005Cu16, 0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x0053, 0x0074, 0x0075, 0x0062,
    0x0043, 0x006C, 0x0073, 0x0069, 0x0064, 0x0033, 0x0032, 0x0000,
];
    let mut path: [WCHAR; (ARRAY_SIZE!(interfaceW) - 1 + CHARS_IN_GUID - 1 + ARRAY_SIZE!(psW)) as _] = [0; (ARRAY_SIZE!(interfaceW) - 1 + CHARS_IN_GUID - 1 + ARRAY_SIZE!(psW)) as _];
    let mut data: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();
    let mut cur: *mut registered_ps;
    let opposite: REGSAM = if core::mem::size_of::<*mut core::ffi::c_void>() > core::mem::size_of::<core::ffi::c_int>() {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    };
    let mut is_wow64: BOOL = 0;
    let mut hr: HRESULT;

    if ((InternalIsProcessInitialized()) == 0) {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    if pclsid.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut cs_registered_ps);

    cur = (registered_proxystubs.next as *mut u8).sub(core::mem::offset_of!(registered_ps, entry)) as *mut registered_ps;
    while &raw mut (*cur).entry != &raw mut registered_proxystubs {
        if ((IsEqualIID!(&raw const (*cur).iid, riid)) != 0) {
            *pclsid = (*cur).clsid;
            LeaveCriticalSection(&raw mut cs_registered_ps);
            return S_OK;
        }
        cur = ((*cur).entry.next as *mut u8).sub(core::mem::offset_of!(registered_ps, entry)) as *mut registered_ps;
    }

    LeaveCriticalSection(&raw mut cs_registered_ps);

    data.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
    if FindActCtxSectionGuid(0, core::ptr::null(), ACTIVATION_CONTEXT_SECTION_COM_INTERFACE_REDIRECTION,
            riid, &mut data) != 0
    {
        let ifaceps = data.lpData as *mut ifacepsredirect_data;
        *pclsid = (*ifaceps).iid;
        return S_OK;
    }

    /* Interface\\{string form of riid}\\ProxyStubClsid32 */
    lstrcpyW(path.as_mut_ptr(), interfaceW.as_ptr());
    StringFromGUID2(riid, path.as_mut_ptr().add((ARRAY_SIZE!(interfaceW) - 1) as _), (CHARS_IN_GUID) as INT);
    lstrcpyW(path.as_mut_ptr().add((ARRAY_SIZE!(interfaceW) - 1 + CHARS_IN_GUID - 1) as _), psW.as_ptr());

    hr = get_ps_clsid_from_registry(path.as_ptr(), KEY_READ, pclsid);
    if hr < 0 && (opposite == KEY_WOW64_32KEY || (IsWow64Process(GetCurrentProcess(), &mut is_wow64) != 0 && is_wow64 != 0)) {
        hr = get_ps_clsid_from_registry(path.as_ptr(), opposite | KEY_READ, pclsid);
    }

    if hr == S_OK {
        TRACE!("() Returning CLSID %s\n", debugstr_guid(pclsid));
    } else {
        WARN!("No PSFactoryBuffer object is registered for IID %s\n", debugstr_guid(riid));
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterPSClsid(riid: *const IID, rclsid: *const CLSID) -> HRESULT {
    let mut cur: *mut registered_ps = core::ptr::null_mut::<registered_ps>();

    if InternalIsProcessInitialized() == 0 {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(cs_registered_ps));

    cur = (registered_proxystubs.next as *mut u8)
        .offset(-(core::mem::offset_of!(registered_ps, entry) as isize))
        as *mut registered_ps;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(registered_proxystubs) {
        if IsEqualIID!(core::ptr::addr_of_mut!((*cur).iid), riid) != 0 {
            (*cur).clsid = *rclsid;
            LeaveCriticalSection(core::ptr::addr_of_mut!(cs_registered_ps));
            return S_OK;
        }
        cur = ((*cur).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(registered_ps, entry) as isize))
            as *mut registered_ps;
    }

    cur = malloc(core::mem::size_of::<registered_ps>()) as *mut registered_ps;
    if cur.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cs_registered_ps));
        return E_OUTOFMEMORY;
    }

    (*cur).iid = *riid;
    (*cur).clsid = *rclsid;
    list_add_head(
        core::ptr::addr_of_mut!(registered_proxystubs),
        core::ptr::addr_of_mut!((*cur).entry),
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!(cs_registered_ps));

    return S_OK;
}

unsafe extern "C" fn impl_from_IComThreadingInfo(iface: *mut IComThreadingInfo) -> *mut thread_context {
    CONTAINING_RECORD!(iface, thread_context, IComThreadingInfo_iface)
}

unsafe extern "C" fn impl_from_IContextCallback(iface: *mut IContextCallback) -> *mut thread_context {
    return CONTAINING_RECORD!(iface, thread_context, IContextCallback_iface);
}

unsafe extern "C" fn impl_from_IObjContext(iface: *mut IObjContext) -> *mut thread_context {
    CONTAINING_RECORD!(iface, thread_context, IObjContext_iface)
}
unsafe extern "system" fn thread_context_info_QueryInterface(
    iface: *mut IComThreadingInfo,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let context: *mut thread_context = impl_from_IComThreadingInfo(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IComThreadingInfo) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *obj = &raw mut (*context).IComThreadingInfo_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IContextCallback) != 0 {
        *obj = &raw mut (*context).IContextCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IObjContext) != 0 {
        *obj = &raw mut (*context).IObjContext_iface as *mut core::ffi::c_void;
    }

    if !(*obj).is_null() {
        IUnknown_AddRef(*obj as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn thread_context_info_AddRef(iface: *mut IComThreadingInfo) -> ULONG {
    let context: *mut thread_context = impl_from_IComThreadingInfo(iface);
    return InterlockedIncrement(&raw mut (*context).refcount as *mut LONG) as ULONG;
}

unsafe extern "system" fn thread_context_info_Release(iface: *mut IComThreadingInfo) -> ULONG {
    let context: *mut thread_context = impl_from_IComThreadingInfo(iface);

    /* Context instance is initially created with CoGetContextToken() with refcount set to 0,
       releasing context while refcount is at 0 destroys it. */
    if (*context).refcount == 0 {
        free(context as *mut ::core::ffi::c_void);
        return 0;
    }

    InterlockedDecrement(core::ptr::addr_of_mut!((*context).refcount)) as ULONG
}
unsafe extern "system" fn thread_context_info_GetCurrentApartmentType(
    iface: *mut IComThreadingInfo,
    apttype: *mut APTTYPE,
) -> HRESULT {
    let mut qualifier: APTTYPEQUALIFIER = APTTYPEQUALIFIER_NONE;
    let _ = iface;
    return CoGetApartmentType(apttype, &raw mut qualifier);
}
unsafe extern "system" fn thread_context_info_GetCurrentThreadType(iface: *mut IComThreadingInfo, thdtype: *mut THDTYPE) -> HRESULT {
    let mut qualifier: APTTYPEQUALIFIER = APTTYPEQUALIFIER_NONE;
    let mut apttype: APTTYPE = APTTYPE_STA;
    let mut hr: HRESULT = 0;

    hr = CoGetApartmentType(&mut apttype as *mut APTTYPE, &mut qualifier as *mut APTTYPEQUALIFIER);
    if hr < 0 {
        return hr;
    }

    match apttype {
        APTTYPE_STA | APTTYPE_MAINSTA => {
            *thdtype = THDTYPE_PROCESSMESSAGES;
        }
        _ => {
            *thdtype = THDTYPE_BLOCKMESSAGES;
        }
    }
    S_OK
}
unsafe extern "system" fn thread_context_info_GetCurrentLogicalThreadId(iface: *mut IComThreadingInfo, logical_thread_id: *mut GUID) -> HRESULT {
    WINE_TRACE!("%p\n", logical_thread_id);
    return CoGetCurrentLogicalThreadId(logical_thread_id);
}
unsafe extern "system" fn thread_context_info_SetCurrentLogicalThreadId(
    iface: *mut IComThreadingInfo,
    logical_thread_id: REFGUID,
) -> HRESULT {
    // FIXME("%s stub\n", debugstr_guid(logical_thread_id));
    E_NOTIMPL
}

unsafe extern "system" fn thread_context_callback_QueryInterface(
    iface: *mut IContextCallback,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let context: *mut thread_context = impl_from_IContextCallback(iface);
    return IComThreadingInfo_QueryInterface(core::ptr::addr_of_mut!((*context).IComThreadingInfo_iface), riid, obj);
}

unsafe extern "system" fn thread_context_callback_AddRef(iface: *mut IContextCallback) -> ULONG {
    let context: *mut thread_context = impl_from_IContextCallback(iface);
    return IComThreadingInfo_AddRef(&raw mut (*context).IComThreadingInfo_iface);
}

unsafe extern "system" fn thread_context_callback_Release(iface: *mut IContextCallback) -> ULONG {
    let context: *mut thread_context = impl_from_IContextCallback(iface);
    return IComThreadingInfo_Release(core::ptr::addr_of_mut!((*context).IComThreadingInfo_iface));
}
unsafe extern "system" fn thread_context_callback_ContextCallback(
    iface: *mut IContextCallback,
    callback: PFNCONTEXTCALL,
    param: *mut ComCallData,
    riid: REFIID,
    method: i32,
    punk: *mut IUnknown,
) -> HRESULT {
    // FIXME("%p, %p, %p, %s, %d, %p\n", iface, callback, param, debugstr_guid(riid), method, punk);
    E_NOTIMPL
}
unsafe extern "system" fn thread_object_context_QueryInterface(
    iface: *mut IObjContext,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let context: *mut thread_context = impl_from_IObjContext(iface);
    return IComThreadingInfo_QueryInterface(core::ptr::addr_of_mut!((*context).IComThreadingInfo_iface), riid, obj);
}
unsafe extern "system" fn thread_object_context_AddRef(iface: *mut IObjContext) -> ULONG {
    let context: *mut thread_context = impl_from_IObjContext(iface);
    return IComThreadingInfo_AddRef(core::ptr::addr_of_mut!((*context).IComThreadingInfo_iface));
}

unsafe extern "system" fn thread_object_context_Release(iface: *mut IObjContext) -> ULONG {
    let context: *mut thread_context = impl_from_IObjContext(iface);
    return IComThreadingInfo_Release(core::ptr::addr_of_mut!((*context).IComThreadingInfo_iface));
}
unsafe extern "system" fn thread_object_context_SetProperty(
    iface: *mut IObjContext,
    propid: REFGUID,
    flags: CPFLAGS,
    punk: *mut IUnknown,
) -> HRESULT {
    // FIXME("%p, %s, %lx, %p\n", iface, debugstr_guid(propid), flags, punk);
    E_NOTIMPL
}
unsafe extern "system" fn thread_object_context_RemoveProperty(
    iface: *mut IObjContext,
    propid: REFGUID,
) -> HRESULT {
    // FIXME("%p, %s\n", iface, debugstr_guid(propid));
    E_NOTIMPL
}
unsafe extern "system" fn thread_object_context_GetProperty(
    iface: *mut IObjContext,
    propid: REFGUID,
    flags: *mut CPFLAGS,
    punk: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("%p, %s, %p, %p\n", iface, debugstr_guid(propid), flags, punk);
    E_NOTIMPL
}
unsafe extern "system" fn thread_object_context_EnumContextProps(
    iface: *mut IObjContext,
    props: *mut *mut IEnumContextProps,
) -> HRESULT {
    // FIXME("%p, %p\n", iface, props);
    E_NOTIMPL
}
unsafe extern "system" fn thread_object_context_Reserved1(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved2(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved3(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved4(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved5(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved6(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}
unsafe extern "system" fn thread_object_context_Reserved7(iface: *mut IObjContext) {
    // FIXME("%p\n", iface);
}

#[no_mangle]
pub unsafe extern "system" fn CoGetContextToken(token: *mut ULONG_PTR) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut hr: HRESULT;

    if ((InternalIsProcessInitialized()) == 0) {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if token.is_null() {
        return E_POINTER;
    }

    if (*tlsdata).context_token.is_null() {
        let mut context: *mut thread_context = core::ptr::null_mut::<thread_context>();

        context = calloc(
            1,
            core::mem::size_of::<thread_context>() as size_t,
        ) as *mut thread_context;
        if context.is_null() {
            return E_OUTOFMEMORY;
        }

        (*context).IComThreadingInfo_iface.lpVtbl = &raw const thread_context_info_vtbl;
        (*context).IContextCallback_iface.lpVtbl = &raw const thread_context_callback_vtbl;
        (*context).IObjContext_iface.lpVtbl = &raw const thread_object_context_vtbl;
        // Context token does not take a reference, it's always zero until the
        // interface is explicitly requested with CoGetObjectContext().
        (*context).refcount = 0;

        (*tlsdata).context_token = &raw mut (*context).IObjContext_iface;
    }

    *token = (*tlsdata).context_token as ULONG_PTR;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoGetCurrentLogicalThreadId(id: *mut GUID) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut hr: HRESULT;

    if id.is_null() {
        return E_INVALIDARG;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if IsEqualGUID!(
        core::ptr::addr_of!((*tlsdata).causality_id),
        core::ptr::addr_of!(GUID_NULL),
    ) != false
    {
        CoCreateGuid(core::ptr::addr_of_mut!((*tlsdata).causality_id));
        (*tlsdata).flags |= OLETLS_UUIDINITIALIZED;
    }

    *id = (*tlsdata).causality_id;

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoGetCurrentProcess() -> DWORD {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    if (com_get_tlsdata(&mut tlsdata as *mut *mut tlsdata)) < 0 {
        return 0;
    }
    if (*tlsdata).thread_seqid == 0 {
        rpcss_get_next_seqid(core::ptr::addr_of_mut!((*tlsdata).thread_seqid));
    }
    (*tlsdata).thread_seqid
}

#[no_mangle]
pub unsafe extern "system" fn CoFreeUnusedLibrariesEx(unload_delay: DWORD, reserved: DWORD) {
    let apt: *mut apartment = com_get_current_apt();
    if apt.is_null() {
        ERR!("apartment not initialised\n");
        return;
    }

    apartment_freeunusedlibraries(apt, unload_delay);
}

unsafe extern "C" fn lock_init_spies(tlsdata: *mut tlsdata) {
    (*tlsdata).spies_lock = (*tlsdata).spies_lock.wrapping_add(1);
}

unsafe extern "C" fn unlock_init_spies(tlsdata: *mut tlsdata) {
    let mut spy: *mut init_spy;
    let mut next: *mut init_spy;

    (*tlsdata).spies_lock -= 1;
    if (*tlsdata).spies_lock != 0 {
        return;
    }

    spy = ((*tlsdata).spies.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    next = ((*spy).entry.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    while core::ptr::addr_of_mut!((*spy).entry) != &raw mut (*tlsdata).spies {
        if (*spy).spy.is_null() {
            list_remove(core::ptr::addr_of_mut!((*spy).entry));
            free(spy as *mut core::ffi::c_void);
        }
        spy = next;
        next = ((*spy).entry.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoInitializeWOW(arg1: DWORD, arg2: DWORD) -> HRESULT {
    // FIXME("%#lx, %#lx\n", arg1, arg2);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoInitializeEx(reserved: LPVOID, model: DWORD) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut cursor: *mut init_spy = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !reserved.is_null() {
        WARN!("Unexpected reserved argument %p\n", reserved);
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if InterlockedExchangeAdd(core::ptr::addr_of_mut!(com_lockcount), 1) == 0 {
        TRACE!("Initializing the COM libraries\n");
    }

    lock_init_spies(tlsdata);
    cursor = ((*tlsdata).spies.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    while core::ptr::addr_of_mut!((*cursor).entry) != core::ptr::addr_of_mut!((*tlsdata).spies) {
        if !(*cursor).spy.is_null() {
            IInitializeSpy_PreInitialize((*cursor).spy, model, (*tlsdata).inits);
        }
        cursor = ((*cursor).entry.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    }
    unlock_init_spies(tlsdata);

    hr = enter_apartment(tlsdata, model);

    lock_init_spies(tlsdata);
    cursor = ((*tlsdata).spies.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    while core::ptr::addr_of_mut!((*cursor).entry) != core::ptr::addr_of_mut!((*tlsdata).spies) {
        if !(*cursor).spy.is_null() {
            hr = IInitializeSpy_PostInitialize((*cursor).spy, hr, model, (*tlsdata).inits);
        }
        cursor = ((*cursor).entry.next as *mut u8).offset(-(core::mem::offset_of!(init_spy, entry) as isize)) as *mut init_spy;
    }
    unlock_init_spies(tlsdata);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn CoUninitialize() {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut cursor: *mut init_spy = core::ptr::null_mut::<init_spy>();
    let mut next: *mut init_spy = core::ptr::null_mut::<init_spy>();
    let mut lockcount: LONG = 0;

    if com_get_tlsdata(&mut tlsdata) < 0 {
        return;
    }

    lock_init_spies(tlsdata);
    LIST_FOR_EACH_ENTRY_SAFE!(cursor, next, &mut (*tlsdata).spies, init_spy, entry, {
        if !(*cursor).spy.is_null() {
            IInitializeSpy_PreUninitialize((*cursor).spy, (*tlsdata).inits);
        }
    });
    unlock_init_spies(tlsdata);

    /* sanity check */
    if (*tlsdata).inits == 0 {
        ERR!("Mismatched CoUninitialize\n");

        lock_init_spies(tlsdata);
        LIST_FOR_EACH_ENTRY_SAFE!(cursor, next, &mut (*tlsdata).spies, init_spy, entry, {
            if !(*cursor).spy.is_null() {
                IInitializeSpy_PostUninitialize((*cursor).spy, (*tlsdata).inits);
            }
        });
        unlock_init_spies(tlsdata);

        return;
    }

    leave_apartment(tlsdata);

    /*
     * Decrease the reference count.
     * If we are back to 0 locks on the COM library, make sure we free
     * all the associated data structures.
     */
    lockcount = InterlockedExchangeAdd(&mut com_lockcount, -1) as LONG;
    if lockcount == 1 {
        com_revoke_all_ps_clsids();
        DestroyRunningObjectTable();
    } else if lockcount < 1 {
        ERR!("Unbalanced lock count %ld\n", lockcount);
        InterlockedExchangeAdd(&mut com_lockcount, 1);
    }

    lock_init_spies(tlsdata);
    LIST_FOR_EACH_ENTRY!(cursor, &mut (*tlsdata).spies, init_spy, entry, {
        if !(*cursor).spy.is_null() {
            IInitializeSpy_PostUninitialize((*cursor).spy, (*tlsdata).inits);
        }
    });
    unlock_init_spies(tlsdata);
}

#[no_mangle]
pub unsafe extern "system" fn CoIncrementMTAUsage(cookie: *mut CO_MTA_USAGE_COOKIE) -> HRESULT {
    // TRACE("%p\n", cookie);
    apartment_increment_mta_usage(cookie)
}

#[no_mangle]
pub unsafe extern "system" fn CoDecrementMTAUsage(cookie: CO_MTA_USAGE_COOKIE) -> HRESULT {
    TRACE!("%p\n", cookie);
    apartment_decrement_mta_usage(cookie);
    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn CoGetApartmentType(type_: *mut APTTYPE, qualifier: *mut APTTYPEQUALIFIER) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %p\n", type_, qualifier);

    if type_.is_null() || qualifier.is_null() {
        return E_INVALIDARG;
    }

    hr = com_get_tlsdata(&raw mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if (*tlsdata).apt.is_null() {
        *type_ = APTTYPE_CURRENT;
    } else if (*(*tlsdata).apt).multi_threaded != 0 {
        *type_ = APTTYPE_MTA;
    } else if (*(*tlsdata).apt).main != 0 {
        *type_ = APTTYPE_MAINSTA;
    } else {
        *type_ = APTTYPE_STA;
    }

    *qualifier = APTTYPEQUALIFIER_NONE;

    if (*tlsdata).apt.is_null() && {
        apt = apartment_get_mta();
        !apt.is_null()
    } {
        apartment_release(apt);
        *type_ = APTTYPE_MTA;
        *qualifier = APTTYPEQUALIFIER_IMPLICIT_MTA;
        return S_OK;
    }

    if !(*tlsdata).apt.is_null() {
        S_OK
    } else {
        CO_E_NOTINITIALIZED
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterClassObject(rclsid: REFCLSID, object: *mut IUnknown, clscontext: DWORD, flags: DWORD, cookie: *mut DWORD) -> HRESULT {
    static mut next_cookie: LONG = 0;

    let mut newclass: *mut registered_class = core::ptr::null_mut();
    let mut found_object: *mut IUnknown = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut clscontext = clscontext;

    if cookie.is_null() || object.is_null() {
        return E_INVALIDARG;
    }

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("COM was not initialized\n");
        return CO_E_NOTINITIALIZED;
    }

    *cookie = 0;

    if flags & REGCLS_MULTIPLEUSE != 0 {
        clscontext |= CLSCTX_INPROC_SERVER;
    }

    found_object = com_get_registered_class_object(apt, rclsid, clscontext);
    if !found_object.is_null() {
        if flags & REGCLS_MULTIPLEUSE != 0 {
            if clscontext & CLSCTX_LOCAL_SERVER != 0 {
                hr = CoLockObjectExternal(found_object, (TRUE) as BOOL, (FALSE) as BOOL);
            }
            IUnknown_Release(found_object);
            apartment_release(apt);
            return hr;
        }

        IUnknown_Release(found_object);
        ERR!("object already registered for class %s\n", debugstr_guid(rclsid));
        apartment_release(apt);
        return CO_E_OBJISREG;
    }

    newclass = calloc(1, core::mem::size_of::<registered_class>()) as *mut registered_class;
    if newclass.is_null() {
        apartment_release(apt);
        return E_OUTOFMEMORY;
    }

    (*newclass).clsid = *rclsid;
    (*newclass).apartment_id = (*apt).oxid;
    (*newclass).clscontext = clscontext;
    (*newclass).flags = flags;

    (*newclass).cookie = InterlockedIncrement(core::ptr::addr_of_mut!(next_cookie)) as _;
    if (*newclass).cookie == 0 {
        (*newclass).cookie = InterlockedIncrement(core::ptr::addr_of_mut!(next_cookie)) as _;
    }

    (*newclass).object = object;
    IUnknown_AddRef((*newclass).object);

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
    list_add_tail(core::ptr::addr_of_mut!(registered_classes), core::ptr::addr_of_mut!((*newclass).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    *cookie = (*newclass).cookie;

    if clscontext & CLSCTX_LOCAL_SERVER != 0 {
        let mut marshal_stream: *mut IStream = core::ptr::null_mut();

        hr = apartment_get_local_server_stream(apt, core::ptr::addr_of_mut!(marshal_stream));
        if hr < 0 {
            apartment_release(apt);
            return hr;
        }

        hr = rpc_register_local_server(core::ptr::addr_of_mut!((*newclass).clsid), marshal_stream, flags, core::ptr::addr_of_mut!((*newclass).rpcss_cookie));
        IStream_Release(marshal_stream);
    }

    apartment_release(apt);
    S_OK
}

unsafe extern "C" fn com_revoke_class_object(entry: *mut registered_class) {
    list_remove(&raw mut (*entry).entry);

    if (*entry).clscontext & CLSCTX_LOCAL_SERVER != 0 {
        rpc_revoke_local_server((*entry).rpcss_cookie);
    }

    IUnknown_Release((*entry).object);
    free(entry as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn com_revoke_local_servers() {
    let mut cur: *mut registered_class = core::ptr::null_mut();
    let mut cur2: *mut registered_class = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    cur = (registered_classes.next as *mut u8).offset(
        -(core::mem::offset_of!(registered_class, entry) as isize),
    ) as *mut registered_class;
    cur2 = ((*cur).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(registered_class, entry) as isize),
    ) as *mut registered_class;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(registered_classes) {
        if (*cur).clscontext & CLSCTX_LOCAL_SERVER != 0 {
            com_revoke_class_object(cur);
        }
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(registered_class, entry) as isize),
        ) as *mut registered_class;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
}
#[no_mangle]
pub unsafe extern "C" fn apartment_revoke_all_classes(apt: *const apartment) {
    let mut cur: *mut registered_class = core::ptr::null_mut();
    let mut cur2: *mut registered_class = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    cur = ((*core::ptr::addr_of_mut!(registered_classes)).next as *mut u8)
        .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
        as *mut registered_class;
    cur2 = ((*cur).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
        as *mut registered_class;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(registered_classes) {
        if (*cur).apartment_id == (*apt).oxid {
            com_revoke_class_object(cur);
        }
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
            as *mut registered_class;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
}

#[no_mangle]
pub unsafe extern "system" fn CoRevokeClassObject(cookie: DWORD) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;
    let mut cur: *mut registered_class;
    let mut apt: *mut apartment;

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("COM was not initialized\n");
        return CO_E_NOTINITIALIZED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    cur = ((*core::ptr::addr_of_mut!(registered_classes)).next as *mut u8)
        .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
        as *mut registered_class;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(registered_classes) {
        if (*cur).cookie != cookie {
            cur = ((*cur).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(registered_class, entry) as isize))
                as *mut registered_class;
            continue;
        }

        if (*cur).apartment_id == (*apt).oxid {
            com_revoke_class_object(cur);
            hr = S_OK;
        } else {
            ERR!("called from wrong apartment, should be called from %s\n", wine_dbgstr_longlong((*cur).apartment_id));
            hr = RPC_E_WRONG_THREAD;
        }

        break;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
    apartment_release(apt);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoAddRefServerProcess() -> ULONG {
    let mut refs: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
    com_server_process_refcount += 1;
    refs = com_server_process_refcount as ULONG;
    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    return refs;
}

#[no_mangle]
pub unsafe extern "system" fn CoReleaseServerProcess() -> ULONG {
    let mut refs: ULONG;

    EnterCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    com_server_process_refcount -= 1;
    refs = com_server_process_refcount as ULONG;
    /* FIXME: suspend objects */

    LeaveCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));

    refs
}

#[no_mangle]
pub unsafe extern "system" fn CoDisconnectObject(object: *mut IUnknown, reserved: DWORD) -> HRESULT {
    let mut manager: *mut stub_manager = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();
    let mut marshal: *mut IMarshal = core::ptr::null_mut();
    let mut hr: HRESULT;

    if object.is_null() {
        return E_INVALIDARG;
    }

    hr = IUnknown_QueryInterface(object, &IID_IMarshal, &mut marshal as *mut *mut IMarshal as *mut *mut core::ffi::c_void);
    if hr == S_OK {
        hr = IMarshal_DisconnectObject(marshal, reserved);
        IMarshal_Release(marshal);
        return hr;
    }

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    manager = get_stub_manager_from_object(apt, object, (FALSE) as BOOL);
    if !manager.is_null() {
        stub_manager_disconnect(manager);
        /* Release stub manager twice, to remove the apartment reference. */
        stub_manager_int_release(manager);
        stub_manager_int_release(manager);
    }

    /* Note: native is pretty broken here because it just silently
     * fails, without returning an appropriate error code if the object was
     * not found, making apps think that the object was disconnected, when
     * it actually wasn't */

    apartment_release(apt);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoLockObjectExternal(
    object: *mut IUnknown,
    lock: BOOL,
    last_unlock_releases: BOOL,
) -> HRESULT {
    let mut stubmgr: *mut stub_manager = core::ptr::null_mut();
    let mut apt: *mut apartment = core::ptr::null_mut();

    apt = apartment_get_current_or_mta();
    if apt.is_null() {
        ERR!("apartment not initialised\n");
        return CO_E_NOTINITIALIZED;
    }

    stubmgr = get_stub_manager_from_object(apt, object, lock);
    if stubmgr.is_null() {
        WARN!("stub object not found %p\n", object);
        apartment_release(apt);
        return S_OK;
    }

    if lock != 0 {
        stub_manager_ext_addref(stubmgr, 1, (FALSE) as BOOL);
    } else {
        stub_manager_ext_release(stubmgr, 1, (FALSE) as BOOL, last_unlock_releases);
    }

    stub_manager_int_release(stubmgr);
    apartment_release(apt);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterChannelHook(
    guidExtension: REFGUID,
    channel_hook: *mut IChannelHook,
) -> HRESULT {
    // TRACE("%s, %p\n", debugstr_guid(guidExtension), channel_hook);
    rpc_register_channel_hook(guidExtension, channel_hook)
}

#[no_mangle]
pub unsafe extern "system" fn CoDisableCallCancellation(reserved: *mut core::ffi::c_void) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut::<tlsdata>();
    let mut hr: HRESULT;

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if (*tlsdata).cancelcount == 0 {
        return CO_E_CANCEL_DISABLED;
    }

    (*tlsdata).cancelcount = (*tlsdata).cancelcount.wrapping_sub(1);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoEnableCallCancellation(reserved: *mut core::ffi::c_void) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut hr: HRESULT;

    if { hr = com_get_tlsdata(&mut tlsdata as *mut *mut tlsdata); hr } < 0 {
        return hr;
    }

    (*tlsdata).cancelcount += 1;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoGetCallerTID(tid: *mut DWORD) -> HRESULT {
    // FIXME("stub!\n");
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CoIsHandlerConnected(object: *mut IUnknown) -> BOOL {
    // FIXME("%p\n", object);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CoSuspendClassObjects() -> HRESULT {
    // FIXME("\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoResumeClassObjects() -> HRESULT {
    // FIXME("stub\n");
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterSurrogate(surrogate: *mut ISurrogate) -> HRESULT {
    // FIXME("%p stub\n", surrogate);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterSurrogateEx(
    guid: REFGUID,
    reserved: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%s, %p stub\n", debugstr_guid(guid), reserved);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            hProxyDll = hinstDLL;
        }
        DLL_PROCESS_DETACH => {
            com_revoke_local_servers();
            if !reserved.is_null() {
                ()
            } else {
                apartment_global_cleanup();
                DeleteCriticalSection(core::ptr::addr_of_mut!(registered_classes_cs));
                rpc_unregister_channel_hooks();
            }
        }
        DLL_THREAD_DETACH => {
            com_cleanup_tlsdata();
        }
        _ => {}
    }

    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    *obj = core::ptr::null_mut();

    if IsEqualCLSID!(rclsid, core::ptr::addr_of!(CLSID_GlobalOptions)) != 0 {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(global_options_factory) as *mut _, riid, obj);
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from combase.c by vtbl_gen.py
/// combase.c:520 `static const IGlobalOptionsVtbl global_options_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static global_options_vtbl: IGlobalOptionsVtbl = IGlobalOptionsVtbl {
    QueryInterface: Some(global_options_QueryInterface),
    AddRef: Some(global_options_AddRef),
    Release: Some(global_options_Release),
    Set: Some(global_options_Set),
    Query: Some(global_options_Query),
};

/// combase.c:580 `static const IClassFactoryVtbl global_options_factory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static global_options_factory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(class_factory_QueryInterface),
    AddRef: Some(class_factory_AddRef),
    Release: Some(class_factory_Release),
    CreateInstance: Some(global_options_CreateInstance),
    LockServer: Some(class_factory_LockServer),
};

/// combase.c:2521 `static const IComThreadingInfoVtbl thread_context_info_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static thread_context_info_vtbl: IComThreadingInfoVtbl = IComThreadingInfoVtbl {
    QueryInterface: Some(thread_context_info_QueryInterface),
    AddRef: Some(thread_context_info_AddRef),
    Release: Some(thread_context_info_Release),
    GetCurrentApartmentType: Some(thread_context_info_GetCurrentApartmentType),
    GetCurrentThreadType: Some(thread_context_info_GetCurrentThreadType),
    GetCurrentLogicalThreadId: Some(thread_context_info_GetCurrentLogicalThreadId),
    SetCurrentLogicalThreadId: Some(thread_context_info_SetCurrentLogicalThreadId),
};

/// combase.c:2558 `static const IContextCallbackVtbl thread_context_callback_vtbl`  (slot order: rust:types_amd64.rs)
pub static thread_context_callback_vtbl: IContextCallbackVtbl = IContextCallbackVtbl {
    QueryInterface: Some(thread_context_callback_QueryInterface),
    AddRef: Some(thread_context_callback_AddRef),
    Release: Some(thread_context_callback_Release),
    ContextCallback: Some(thread_context_callback_ContextCallback),
};

/// combase.c:2647 `static const IObjContextVtbl thread_object_context_vtbl`  (slot order: rust:types_amd64.rs)
pub static thread_object_context_vtbl: IObjContextVtbl = IObjContextVtbl {
    QueryInterface: Some(thread_object_context_QueryInterface),
    AddRef: Some(thread_object_context_AddRef),
    Release: Some(thread_object_context_Release),
    SetProperty: Some(thread_object_context_SetProperty),
    RemoveProperty: Some(thread_object_context_RemoveProperty),
    GetProperty: Some(thread_object_context_GetProperty),
    EnumContextProps: Some(thread_object_context_EnumContextProps),
    Reserved1: Some(thread_object_context_Reserved1),
    Reserved2: Some(thread_object_context_Reserved2),
    Reserved3: Some(thread_object_context_Reserved3),
    Reserved4: Some(thread_object_context_Reserved4),
    Reserved5: Some(thread_object_context_Reserved5),
    Reserved6: Some(thread_object_context_Reserved6),
    Reserved7: Some(thread_object_context_Reserved7),
};
