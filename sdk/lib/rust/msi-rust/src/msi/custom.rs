use crate::msi::action::ACTION_ForceReboot;
use crate::msi::record::MSI_RecordGetInteger;
use crate::msi::record::MSI_RecordGetString;
use crate::msi::record::MSI_RecordReadStream;
use crate::msi::install::MSI_SetTargetPathW;
use crate::msi::handle::MsiCloseAllHandles;
use crate::msi::handle::MsiCloseHandle;
use crate::msi::handle::alloc_msi_remote_handle;
use crate::msi::handle::alloc_msihandle;
use crate::msi::script::call_script;
use crate::msi::format::deformat_string;
use crate::msi::files::msi_create_file;
use crate::msi::dialog::msi_dialog_check_messages;
use crate::msi::package::msi_dup_property;
use crate::msi::action::msi_get_loaded_file;
use crate::msi::package::msi_get_property;
use crate::msi::install::msi_get_target_folder;
use crate::msi::package::msi_reset_source_folders;
use crate::msi::package::msi_set_property;
use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_release;
use crate::msi::storages::storage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_010DE23E4B75: [u16; 43] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0042, 0x0069, 0x006E, 0x0061, 0x0072,
    0x0079, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060,
    0x004E, 0x0061, 0x006D, 0x0065, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025,
    0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_0BFE7F8662C9: [u16; 13] = [
    0x005Cu16, 0x006D, 0x0073, 0x0069, 0x0065, 0x0078, 0x0065, 0x0063, 0x002E, 0x0065,
    0x0078, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_13B54BA03C00: [u16; 8] = [0x006Eu16, 0x0063, 0x0061, 0x006C, 0x0072, 0x0070, 0x0063, 0x0000];
pub static RUSTCONV_WSTR_15BEDA15F8AC: [u16; 4] = [0x003Cu16, 0x003D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_1FFF5FDFF943: [u16; 17] = [
    0x0025u16, 0x0073, 0x0020, 0x002D, 0x0045, 0x006D, 0x0062, 0x0065, 0x0064, 0x0064,
    0x0069, 0x006E, 0x0067, 0x0020, 0x0025, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_2833F7F0D6B8: [u16; 4] = [0x006Du16, 0x0073, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_3A97A4782080: [u16; 8] = [0x006Du16, 0x0073, 0x0069, 0x0065, 0x0078, 0x0065, 0x0063, 0x0000];
pub static RUSTCONV_WSTR_4443A78B2A1B: [u16; 6] = [0x006Du16, 0x0073, 0x0069, 0x0025, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_55FFC278B5E7: [u16; 9] = [0x004Du16, 0x0073, 0x0069, 0x0042, 0x0072, 0x0065, 0x0061, 0x006B, 0x0000];
pub static RUSTCONV_WSTR_62858B8A8512: [u16; 8] = [0x0055u16, 0x0073, 0x0065, 0x0072, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_6371895B2B91: [u16; 11] = [
    0x0054u16, 0x0065, 0x006D, 0x0070, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_683C63A1A758: [u16; 51] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x004D, 0x0065,
    0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F,
    0x004D, 0x0020, 0x0060, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0060, 0x0020,
    0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0045, 0x0072, 0x0072,
    0x006F, 0x0072, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027,
    0x0000,
];
pub static RUSTCONV_WSTR_68F359084C92: [u16; 4] = [0x0043u16, 0x003A, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_6B5678BF0504: [u16; 17] = [
    0x0043u16, 0x0075, 0x0073, 0x0074, 0x006F, 0x006D, 0x0041, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
pub static RUSTCONV_WSTR_7ABCE230ED71: [u16; 5] = [0x002Eu16, 0x0065, 0x0078, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_7C445E840EBC: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_9161CA7CD0FC: [u16; 17] = [
    0x005Bu16, 0x0025, 0x0073, 0x003C, 0x003D, 0x003E, 0x0025, 0x0073, 0x003C, 0x003D,
    0x003E, 0x0025, 0x0073, 0x005D, 0x0025, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_98F59DB8D472: [u16; 21] = [
    0x005Cu16, 0x005C, 0x002E, 0x005C, 0x0070, 0x0069, 0x0070, 0x0065, 0x005C, 0x006D,
    0x0073, 0x0069, 0x0063, 0x0061, 0x005F, 0x0025, 0x0078, 0x005F, 0x0025, 0x0064,
    0x0000,
];
pub static RUSTCONV_WSTR_9CBA738E73EB: [u16; 18] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0049, 0x006E,
    0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_E89EE3985ABE: [u16; 51] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0043, 0x0075, 0x0073, 0x0074, 0x006F,
    0x006D, 0x0041, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0060, 0x0020, 0x0057,
    0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0041, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027,
    0x0000,
];
pub static RUSTCONV_WSTR_F3D9C0C4B625: [u16; 17] = [
    0x004Fu16, 0x0072, 0x0069, 0x0067, 0x0069, 0x006E, 0x0061, 0x006C, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0062, 0x0061, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_F7C8B2C5C8C5: [u16; 8] = [0x002Fu16, 0x0071, 0x0062, 0x0020, 0x002F, 0x0069, 0x0020, 0x0000];

use core::ffi::c_void;

extern "system" {
    fn GetCurrentThreadId() -> DWORD;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_7,
}

static mut custom_action_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut custom_action_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut custom_action_cs_debug.ProcessLocksList,
            Blink: &raw mut custom_action_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut custom_action_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const custom_action_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut pending_custom_actions: list =
    list {
        next: &raw const pending_custom_actions as *mut list,
        prev: &raw const pending_custom_actions as *mut list,
    };

pub const CUSTOM_ACTION_TYPE_MASK: i32 = 0x3F;

#[repr(C)]
pub struct running_action {
    pub entry: list,
    pub handle: HANDLE,
    pub process: BOOL,
    pub name: LPWSTR,
}

pub type MsiCustomActionEntryPoint = Option<unsafe extern "system" fn(MSIHANDLE) -> UINT>;

#[repr(C)]
pub struct custom_action_info {
    pub entry: list,
    pub package: *mut MSIPACKAGE,
    pub source: LPWSTR,
    pub target: LPWSTR,
    pub handle: HANDLE,
    pub action: LPWSTR,
    pub type_: INT,
    pub guid: GUID,
    pub arch: DWORD,
}

#[repr(C)]
pub struct custom_proc_call {
    pub fn_: MsiCustomActionEntryPoint,
    pub hPackage: MSIHANDLE,
    pub r: UINT,
}

const msidbCustomActionTypeContinue: INT = 0x40; // msidbCustomActionTypeContinue
const msidbCustomActionTypeAsync: INT = 0x80; // msidbCustomActionTypeAsync
#[no_mangle]
pub unsafe extern "system" fn MIDL_user_allocate(len: SIZE_T) -> *mut core::ffi::c_void {
    malloc((len) as _)
}

#[no_mangle]
pub unsafe extern "system" fn MIDL_user_free(ptr: *mut core::ffi::c_void) {
    free(ptr);
}
#[no_mangle]
pub unsafe extern "system" fn rpc_filter(eptr: *mut EXCEPTION_POINTERS) -> LONG {
    return I_RpcExceptionFilter((*(*eptr).ExceptionRecord).ExceptionCode as ULONG) as LONG;
}
#[no_mangle]
pub unsafe extern "C" fn msi_schedule_action(
    package: *mut MSIPACKAGE,
    script: UINT,
    action: *const WCHAR,
) -> UINT {
    let mut count: UINT;
    let mut newbuf: *mut *mut WCHAR = core::ptr::null_mut();

    if script >= (SCRIPT_MAX) as u32 {
        FIXME!("Unknown script requested %u\n", script);
        return ERROR_FUNCTION_FAILED;
    }

    TRACE!("Scheduling action %s in script %u\n", debugstr_w(action), script);

    count = (*package).script_actions_count[script as usize] as UINT;
    (*package).script_actions_count[script as usize] += 1;
    if count != 0 {
        newbuf = realloc(
            (*package).script_actions[script as usize] as *mut core::ffi::c_void,
            ((*package).script_actions_count[script as usize] as usize)
                .wrapping_mul(core::mem::size_of::<*mut WCHAR>()),
        ) as *mut *mut WCHAR;
    } else {
        newbuf = malloc(core::mem::size_of::<*mut WCHAR>()) as *mut *mut WCHAR;
    }

    *newbuf.add(count as usize) = wcsdup(action) as *mut WCHAR;
    (*package).script_actions[script as usize] = newbuf as *mut LPWSTR;
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_register_unique_action(package: *mut MSIPACKAGE, action: *const WCHAR) -> UINT {
    let mut count: UINT;
    let mut newbuf: *mut *mut WCHAR = core::ptr::null_mut();

    count = (*package).unique_actions_count as UINT;
    (*package).unique_actions_count += 1;
    if count != 0 {
        newbuf = realloc(
            (*package).unique_actions as *mut core::ffi::c_void,
            ((*package).unique_actions_count as usize).wrapping_mul(core::mem::size_of::<*mut WCHAR>()),
        ) as *mut *mut WCHAR;
    } else {
        newbuf = malloc(core::mem::size_of::<*mut WCHAR>()) as *mut *mut WCHAR;
    }

    *newbuf.offset(count as isize) = wcsdup(action as *const WCHAR) as *mut WCHAR;
    (*package).unique_actions = newbuf as *mut LPWSTR;
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_action_is_unique(package: *const MSIPACKAGE, action: *const WCHAR) -> BOOL {
    let mut i: UINT;
    i = 0;
    while i < (*package).unique_actions_count as UINT {
        if wcscmp(*(*package).unique_actions.offset(i as isize), action) == 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn check_execution_scheduling_options(
    mut package: *mut MSIPACKAGE,
    mut action: LPCWSTR,
    mut options: UINT,
) -> BOOL {
    if options & msidbCustomActionTypeClientRepeat as ::core::ffi::c_int as UINT
        == msidbCustomActionTypeClientRepeat as ::core::ffi::c_int as UINT
    {
        if !((*package).InWhatSequence & SEQUENCE_UI as UINT != 0
            && (*package).InWhatSequence & SEQUENCE_EXEC as UINT != 0)
        {
            WINE_TRACE!("Skipping action due to dbCustomActionTypeClientRepeat option.\n");
            return (FALSE) as BOOL;
        }
    } else if options & msidbCustomActionTypeFirstSequence as ::core::ffi::c_int as UINT != 0 {
        if (*package).InWhatSequence & SEQUENCE_UI as UINT != 0
            && (*package).InWhatSequence & SEQUENCE_EXEC as UINT != 0
        {
            WINE_TRACE!("Skipping action due to msidbCustomActionTypeFirstSequence option.\n");
            return (FALSE) as BOOL;
        }
    } else if options & msidbCustomActionTypeOncePerProcess as ::core::ffi::c_int as UINT != 0 {
        if msi_action_is_unique(package, action as *const WCHAR) != 0 {
            WINE_TRACE!("Skipping action due to msidbCustomActionTypeOncePerProcess option.\n");
            return (FALSE) as BOOL;
        } else {
            msi_register_unique_action(package, action as *const WCHAR);
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_deferred_action(
    mut action: *const WCHAR,
    mut actiondata: *const WCHAR,
    mut usersid: *const WCHAR,
    mut prodcode: *const WCHAR,
) -> *mut WCHAR {
    let mut deferred: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;

    if usersid.is_null() || prodcode.is_null() {
        return core::ptr::null_mut(); // Wine b12c118c
    }
    if actiondata.is_null() {
        return wcsdup(action as *const wchar_t) as *mut WCHAR;
    }

    len = (lstrlenW(action as LPCWSTR)
        + lstrlenW(actiondata as LPCWSTR)
        + lstrlenW(usersid as LPCWSTR)
        + lstrlenW(prodcode as LPCWSTR)
        + lstrlenW(RUSTCONV_WSTR_9161CA7CD0FC.as_ptr())
        - 7) as DWORD;
    deferred = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    if deferred.is_null() {
        return core::ptr::null_mut();
    }

    swprintf(
        deferred as *mut wchar_t,
        len as usize,
        RUSTCONV_WSTR_9161CA7CD0FC.as_ptr() as *const wchar_t,
        actiondata,
        usersid,
        prodcode,
        action,
    );
    return deferred as *mut WCHAR;
}

unsafe extern "C" fn set_deferred_action_props(package: *mut MSIPACKAGE, deferred_data: *const WCHAR) {
    let mut end: *const WCHAR;
    let mut beg: *const WCHAR = deferred_data.offset(1 as isize);
    end = wcsstr(beg, RUSTCONV_WSTR_15BEDA15F8AC.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_6B5678BF0504.as_ptr(), beg, end.offset_from(beg) as i32);
    beg = end.offset(3 as isize);
    end = wcsstr(beg, RUSTCONV_WSTR_15BEDA15F8AC.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_62858B8A8512.as_ptr(), beg, end.offset_from(beg) as i32);
    beg = end.offset(3 as isize);
    end = wcschr(beg, ']' as u16);
    msi_set_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr(), beg, end.offset_from(beg) as i32);
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_temp_file(db: *mut MSIDATABASE) -> *mut WCHAR {
    let mut ret: *mut WCHAR;

    if (*db).tempfolder.is_null() {
        let mut tmp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut len: DWORD = ARRAY_SIZE!(tmp) as DWORD;

        if msi_get_property(
            db,
            RUSTCONV_WSTR_6371895B2B91.as_ptr(),
            core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
            core::ptr::addr_of_mut!(len),
        ) != 0
            || GetFileAttributesW(core::ptr::addr_of_mut!(tmp) as *mut WCHAR as LPCWSTR)
                != FILE_ATTRIBUTE_DIRECTORY
        {
            GetTempPathW(
                MAX_PATH,
                core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
            );
        }
        (*db).tempfolder = wcsdup(core::ptr::addr_of_mut!(tmp) as *mut WCHAR) as LPWSTR;
        if (*db).tempfolder.is_null() {
            return core::ptr::null_mut();
        }
    }

    ret = malloc(
        (wcslen((*db).tempfolder as *const WCHAR) as usize
            + 20)
            * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;

    if !ret.is_null() {
        if GetTempFileNameW(
            (*db).tempfolder as LPCWSTR,
            RUSTCONV_WSTR_2833F7F0D6B8.as_ptr(),
            0,
            ret as LPWSTR,
        ) == 0
        {
            free(ret as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
    }

    ret
}

unsafe extern "C" fn create_temp_binary(
    package: *mut MSIPACKAGE,
    source: LPCWSTR,
) -> *mut MSIBINARY {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut binary: *mut MSIBINARY = core::ptr::null_mut();
    let mut file: HANDLE = core::ptr::null_mut();
    let mut buffer: [CHAR; 1024] = [0; 1024];
    let mut tmpfile: *mut WCHAR = core::ptr::null_mut();
    let mut sz: DWORD = 0;
    let mut write: DWORD = 0;
    let mut r: UINT = 0;

    tmpfile = msi_create_temp_file((*package).db);
    if tmpfile.is_null() {
        return core::ptr::null_mut();
    }

    'error: {
        row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_010DE23E4B75.as_ptr(), source);
        if row.is_null() {
            break 'error;
        }
        binary = calloc(
            (1 as size_t) as _,
            (core::mem::size_of::<MSIBINARY>() as size_t) as _,
        ) as *mut MSIBINARY;
        if binary.is_null() {
            break 'error;
        }

        file = CreateFileW(
            tmpfile as LPCWSTR,
            GENERIC_WRITE as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            core::ptr::null_mut(),
        );
        if file == INVALID_HANDLE_VALUE as HANDLE {
            break 'error;
        }

        loop {
            sz = core::mem::size_of_val(&buffer) as DWORD;
            r = MSI_RecordReadStream(
                row,
                2 as UINT,
                buffer.as_mut_ptr(),
                core::ptr::addr_of_mut!(sz),
            );
            if r != ERROR_SUCCESS as UINT {
                ERR!("Failed to get stream\n");
                break;
            }
            WriteFile(
                file,
                buffer.as_mut_ptr() as LPCVOID,
                sz,
                core::ptr::addr_of_mut!(write),
                core::ptr::null_mut(),
            );
            if !(sz as usize == core::mem::size_of_val(&buffer)) {
                break;
            }
        }

        CloseHandle(file);
        if r != ERROR_SUCCESS as UINT {
            break 'error;
        }

        (*binary).source = wcsdup(source) as *mut WCHAR;
        (*binary).tmpfile = tmpfile;
        list_add_tail(
            core::ptr::addr_of_mut!((*package).binaries),
            core::ptr::addr_of_mut!((*binary).entry),
        );

        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
        return binary;
    }

    if !row.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    }
    DeleteFileW(tmpfile);
    free((tmpfile).cast());
    free((binary).cast());
    return core::ptr::null_mut();
}

unsafe extern "C" fn get_temp_binary(package: *mut MSIPACKAGE, source: LPCWSTR) -> *mut MSIBINARY {
    let mut binary: *mut MSIBINARY = core::ptr::null_mut();
    binary = ((*package).binaries.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSIBINARY, entry) as isize))
        as *mut MSIBINARY;
    while core::ptr::addr_of_mut!((*binary).entry) != core::ptr::addr_of_mut!((*package).binaries) {
        if wcscmp((*binary).source, source) == 0 {
            return binary;
        }
        binary = ((*binary).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSIBINARY, entry) as isize))
            as *mut MSIBINARY;
    }
    return create_temp_binary(package, source);
}

unsafe extern "C" fn file_running_action(
    mut package: *mut MSIPACKAGE,
    mut Handle: HANDLE,
    mut process: BOOL,
    mut name: LPCWSTR,
) {
    let mut action: *mut running_action = ::core::ptr::null_mut::<running_action>();
    action = malloc(::core::mem::size_of::<running_action>() as size_t) as *mut running_action;
    (*action).handle = Handle;
    (*action).process = process;
    (*action).name = wcsdup(name as *const wchar_t) as LPWSTR;
    list_add_tail(&raw mut (*package).RunningActions, &raw mut (*action).entry);
}

unsafe extern "C" fn custom_get_process_return(process: HANDLE) -> UINT {
    let mut rc: DWORD = 0;

    GetExitCodeProcess(process, core::ptr::addr_of_mut!(rc));

    if rc != 0 {
        return ERROR_FUNCTION_FAILED;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn custom_get_thread_return(package: *mut MSIPACKAGE, thread: HANDLE) -> UINT {
    let mut rc: DWORD = 0;

    GetExitCodeThread(thread, core::ptr::addr_of_mut!(rc));

    match rc {
        // ERROR_NO_MORE_ITEMS is passed through: it skips the remaining actions (Wine 65d26d9b)
        ERROR_FUNCTION_NOT_CALLED | ERROR_SUCCESS | ERROR_INSTALL_USEREXIT | ERROR_INSTALL_FAILURE
        | ERROR_NO_MORE_ITEMS => {
            return rc;
        }
        ERROR_INSTALL_SUSPEND => {
            ACTION_ForceReboot(package);
            return ERROR_SUCCESS;
        }
        _ => {
            ERR!("invalid Return Code %lu\n", rc);
            return ERROR_INSTALL_FAILURE;
        }
    }
}

unsafe extern "C" fn wait_process_handle(
    mut package: *mut MSIPACKAGE,
    mut type_0: UINT,
    mut ProcessHandle: HANDLE,
    mut name: LPCWSTR,
) -> UINT {
    let mut rc: UINT = ERROR_SUCCESS;

    if (type_0 & msidbCustomActionTypeAsync as UINT) == 0 {
        // msidbCustomActionTypeAsync = 0x80
        TRACE!("waiting for %s\n", debugstr_w(name));

        msi_dialog_check_messages(ProcessHandle);

        if (type_0 & msidbCustomActionTypeContinue as UINT) == 0 {
            // msidbCustomActionTypeContinue = 0x40
            rc = custom_get_process_return(ProcessHandle);
        }

        CloseHandle(ProcessHandle);
    } else {
        TRACE!("%s running in background\n", debugstr_w(name));

        if (type_0 & msidbCustomActionTypeContinue as UINT) == 0 {
            file_running_action(package, ProcessHandle, (TRUE) as BOOL, name);
        } else {
            CloseHandle(ProcessHandle);
        }
    }

    return rc;
}

unsafe extern "C" fn free_custom_action_data(info: *mut custom_action_info) {
    EnterCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    list_remove(core::ptr::addr_of_mut!((*info).entry));
    if !(*info).handle.is_null() {
        CloseHandle((*info).handle);
    }
    free((*info).action as *mut ::core::ffi::c_void);
    free((*info).source as *mut ::core::ffi::c_void);
    free((*info).target as *mut ::core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*(*info).package).hdr));
    free(info as *mut ::core::ffi::c_void);

    LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));
}

unsafe extern "C" fn wait_thread_handle(info: *mut custom_action_info) -> UINT {
    let mut rc: UINT = ERROR_SUCCESS as UINT;

    if ((*info).type_ as i32) & (msidbCustomActionTypeAsync as i32) == 0 {
        TRACE!("waiting for %s\n", debugstr_w((*info).action as *const WCHAR));

        msi_dialog_check_messages((*info).handle);

        if ((*info).type_ as i32) & (msidbCustomActionTypeContinue as i32) == 0 {
            rc = custom_get_thread_return((*info).package, (*info).handle);
        }

        free_custom_action_data(info);
    } else {
        TRACE!("%s running in background\n", debugstr_w((*info).action as *const WCHAR));
    }

    return rc;
}

unsafe extern "C" fn find_action_by_guid(guid: *const GUID) -> *mut custom_action_info {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut found: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    info = (pending_custom_actions.next as *mut u8).sub(
        core::mem::offset_of!(custom_action_info, entry),
    ) as *mut custom_action_info;
    while core::ptr::addr_of_mut!((*info).entry) != core::ptr::addr_of_mut!(pending_custom_actions) {
        if IsEqualGUID!(core::ptr::addr_of!((*info).guid), guid) != false {
            found = (TRUE) as BOOL;
            break;
        }
        info = ((*info).entry.next as *mut u8).sub(
            core::mem::offset_of!(custom_action_info, entry),
        ) as *mut custom_action_info;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    if found == 0 {
        return core::ptr::null_mut();
    }

    return info;
}

unsafe extern "C" fn handle_msi_break(action: *const WCHAR) {
    let fmt: [WCHAR; 84] = [
    0x0054u16, 0x006F, 0x0020, 0x0064, 0x0065, 0x0062, 0x0075, 0x0067, 0x0020, 0x0079,
    0x006F, 0x0075, 0x0072, 0x0020, 0x0063, 0x0075, 0x0073, 0x0074, 0x006F, 0x006D,
    0x0020, 0x0061, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x002C, 0x0020, 0x0061,
    0x0074, 0x0074, 0x0061, 0x0063, 0x0068, 0x0020, 0x0079, 0x006F, 0x0075, 0x0072,
    0x0020, 0x0064, 0x0065, 0x0062, 0x0075, 0x0067, 0x0067, 0x0065, 0x0072, 0x0020,
    0x0074, 0x006F, 0x0020, 0x0070, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073,
    0x0020, 0x0025, 0x0075, 0x0020, 0x0028, 0x0030, 0x0078, 0x0025, 0x0078, 0x0029,
    0x0020, 0x0061, 0x006E, 0x0064, 0x0020, 0x0070, 0x0072, 0x0065, 0x0073, 0x0073,
    0x0020, 0x004F, 0x004B, 0x0000,
];
    let mut val: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut msg: [WCHAR; 100] = [0; 100];

    if GetEnvironmentVariableW(
        RUSTCONV_WSTR_55FFC278B5E7.as_ptr(),
        &raw mut val as LPWSTR,
        MAX_PATH,
    ) == 0
        || wcscmp(&raw mut val as *mut WCHAR, action as *const wchar_t) != 0
    {
        return;
    }

    swprintf(
        &raw mut msg as *mut wchar_t,
        ARRAY_SIZE!(msg) as size_t,
        &raw const fmt as *const wchar_t,
        GetCurrentProcessId(),
        GetCurrentProcessId(),
    );
    MessageBoxW(
        ::core::ptr::null_mut::<HWND__>(),
        &raw mut msg as *mut WCHAR as LPCWSTR,
        RUSTCONV_WSTR_9CBA738E73EB.as_ptr(),
        MB_OK as UINT,
    );
    DebugBreak();
}

unsafe extern "C" fn custom_proc_wrapper(entry: MsiCustomActionEntryPoint, hinst: MSIHANDLE) -> UINT {
    // Naked-asm frame setup: `sub esp, COMMENT_TOKEN_ECHO____`, and the stack offsets
    // `[ebp+COMMENT_TOKEN_ECHO____]` (hinst) and `[ebp+COMMENT_TOKEN_ECHO____]` (entry).
    // Rust manages the frame and argument passing itself, so these are kept as values only.
    let _frame_reserve = 4;
    let _hinst_arg_offset = 12;
    let _entry_arg_offset = 8;
    return entry.unwrap_unchecked()(hinst);
}

unsafe extern "C" fn custom_proc_body(context: *mut core::ffi::c_void) {
    let mut call: *mut custom_proc_call = context as *mut custom_proc_call;
    (*call).r = custom_proc_wrapper((*call).fn_, (*call).hPackage);
}

/// Any exception a custom action raises fails the action, not the host (Wine d91a8a7c:
/// __EXCEPT_PAGE_FAULT -> __EXCEPT_ALL).
unsafe extern "C" fn any_exception(
    _context: *mut ::core::ffi::c_void,
    _pointers: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_long {
    EXCEPTION_EXECUTE_HANDLER as ::core::ffi::c_long
}

#[no_mangle]
pub unsafe extern "C" fn __wine_msi_call_dll_function(client_pid: DWORD, guid: *const GUID) -> UINT {
    let mut fn_0: MsiCustomActionEntryPoint = None;
    let mut remote_package: MSIHANDLE = 0;
    let mut binding_str: RPC_WSTR = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    let mut hPackage: MSIHANDLE = 0;
    let mut status: RPC_STATUS = 0;
    let mut dll: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut action: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut proc_0: LPSTR = ::core::ptr::null_mut::<CHAR>();
    let mut hModule: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut type_0: INT = 0;
    let mut r: UINT = 0;

    TRACE!("%s\n", debugstr_guid(guid));

    if rpc_handle.is_null() {
        let mut endpoint: [WCHAR; 12] = [0; 12];

        swprintf(
            &raw mut endpoint as *mut WCHAR,
            (ARRAY_SIZE!(endpoint)) as _,
            RUSTCONV_WSTR_4443A78B2A1B.as_ptr(),
            client_pid,
        );
        status = RpcStringBindingComposeW(
            ::core::ptr::null_mut::<::core::ffi::c_ushort>(),
            RUSTCONV_WSTR_13B54BA03C00.as_ptr() as *mut WCHAR,
            ::core::ptr::null_mut::<::core::ffi::c_ushort>(),
            &raw mut endpoint as RPC_WSTR,
            ::core::ptr::null_mut::<::core::ffi::c_ushort>(),
            &raw mut binding_str,
        );
        if status != (RPC_S_OK as RPC_STATUS) {
            ERR!("RpcStringBindingCompose failed: %#lx\n", status);
            return status as UINT;
        }
        status = RpcBindingFromStringBindingW(binding_str, &raw mut rpc_handle);
        if status != (RPC_S_OK as RPC_STATUS) {
            ERR!("RpcBindingFromStringBinding failed: %#lx\n", status);
            return status as UINT;
        }
        RpcStringFreeW(&raw mut binding_str);
    }

    r = remote_GetActionInfo(
        guid,
        &raw mut action,
        &raw mut type_0,
        &raw mut dll,
        &raw mut proc_0,
        &raw mut remote_package,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    hPackage = alloc_msi_remote_handle(remote_package);
    if hPackage == 0 {
        ERR!("failed to create handle for %#lx\n", remote_package);
        midl_user_free(action as *mut ::core::ffi::c_void);
        midl_user_free(dll as *mut ::core::ffi::c_void);
        midl_user_free(proc_0 as *mut ::core::ffi::c_void);
        return ERROR_INSTALL_FAILURE;
    }

    hModule = LoadLibraryW(dll as LPCWSTR) as HANDLE;
    if hModule.is_null() {
        ERR!(
            "failed to load dll %s (%lu)\n",
            debugstr_w(dll),
            GetLastError()
        );
        midl_user_free(action as *mut ::core::ffi::c_void);
        midl_user_free(dll as *mut ::core::ffi::c_void);
        midl_user_free(proc_0 as *mut ::core::ffi::c_void);
        MsiCloseHandle(hPackage);
        return ERROR_SUCCESS;
    }

    fn_0 = ::core::mem::transmute::<FARPROC, MsiCustomActionEntryPoint>(
        GetProcAddress(hModule as HINSTANCE, proc_0 as LPCSTR),
    );
    if fn_0.is_none() {
        WARN!(
            "GetProcAddress(%s) failed\n",
            debugstr_a(proc_0 as *const ::core::ffi::c_char)
        );
    } else {
        handle_msi_break(action);

        let mut call: custom_proc_call = custom_proc_call {
            fn_: fn_0,
            hPackage: hPackage,
            r: ERROR_SUCCESS as UINT,
        };
        let mut code: ::core::ffi::c_long = 0;

        /* __TRY/_SEH2_Volatile0 compiles to nothing under DUMMY_PSEH, so a faulting
         * custom action took this process down instead of failing softly. */
        if RtlSehTryExcept(
            Some(custom_proc_body as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
            &raw mut call as *mut ::core::ffi::c_void,
            Some(
                any_exception
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_long,
            ),
            NULL,
            &raw mut code,
        ) != 0
        {
            ERR!(
                "Custom action (%s:%s) caused an exception: %#lx\n",
                debugstr_w(dll),
                debugstr_a(proc_0 as *const ::core::ffi::c_char),
                code
            );
            // a crashed action is a failed install, not a success (Wine 5dfcf810)
            r = ERROR_INSTALL_FAILURE as UINT;
        } else {
            r = call.r;
        }
    }

    FreeLibrary(hModule as HMODULE);

    midl_user_free(action as *mut ::core::ffi::c_void);
    midl_user_free(dll as *mut ::core::ffi::c_void);
    midl_user_free(proc_0 as *mut ::core::ffi::c_void);

    MsiCloseAllHandles();
    return r;
}

unsafe extern "C" fn get_admin_token() -> HANDLE {
    let mut type_0: TOKEN_ELEVATION_TYPE = 0 as TOKEN_ELEVATION_TYPE;
    let mut linked: TOKEN_LINKED_TOKEN = core::mem::zeroed();
    let mut size: DWORD = 0;
    if GetTokenInformation(
        GetCurrentThreadEffectiveToken!(),
        TokenElevationType,
        core::ptr::addr_of_mut!(type_0) as PVOID,
        core::mem::size_of::<TOKEN_ELEVATION_TYPE>() as DWORD,
        core::ptr::addr_of_mut!(size),
    ) == 0
        || type_0 as u32 == TokenElevationTypeFull as u32
    {
        return core::ptr::null_mut();
    }
    if GetTokenInformation(
        GetCurrentThreadEffectiveToken!(),
        TokenLinkedToken,
        core::ptr::addr_of_mut!(linked) as PVOID,
        core::mem::size_of::<TOKEN_LINKED_TOKEN>() as DWORD,
        core::ptr::addr_of_mut!(size),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    return linked.LinkedToken;
}

unsafe extern "C" fn custom_start_server(package: *mut MSIPACKAGE, arch: DWORD, mut machine: USHORT) -> DWORD {
    let mut path: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
    let mut cmdline: [WCHAR; (MAX_PATH + 23) as _] = core::mem::zeroed();
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    let mut si: STARTUPINFOEXW = core::mem::zeroed();
    si.StartupInfo.cb = core::mem::size_of::<STARTUPINFOEXW>() as DWORD;
    let mut flags: DWORD = 0;
    let mut buffer: [WCHAR; 24] = core::mem::zeroed();
    let mut token: HANDLE;
    // C leaves it uninitialised; Wow64DisableWow64FsRedirection writes it before any read.
    let mut cookie: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut pipe: HANDLE;

    if (arch == SCS_32BIT_BINARY as DWORD && !(*package).custom_server_32_process.is_null())
        || (arch == SCS_64BIT_BINARY as DWORD && !(*package).custom_server_64_process.is_null())
    {
        return ERROR_SUCCESS as DWORD;
    }

    swprintf(
        addr_of_mut!(buffer) as *mut WCHAR,
        (ARRAY_SIZE!(buffer)) as _,
        RUSTCONV_WSTR_98F59DB8D472.as_ptr(),
        GetCurrentProcessId(),
        if arch == SCS_32BIT_BINARY as DWORD {
            32
        } else {
            64
        },
    );
    pipe = CreateNamedPipeW(
        addr_of_mut!(buffer) as LPCWSTR,
        PIPE_ACCESS_DUPLEX as DWORD,
        0 as DWORD,
        1 as DWORD,
        core::mem::size_of::<DWORD64>() as DWORD,
        core::mem::size_of::<GUID>() as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    if pipe == INVALID_HANDLE_VALUE {
        let error = GetLastError();
        ERR!("failed to create custom action client pipe: %lu\n", error);
        return error; // Wine 7dd800b3: the server was started anyway, with no pipe
    }

    if (core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize || is_wow64 != 0)
        && arch == SCS_32BIT_BINARY as DWORD
    {
        GetSystemWow64DirectoryW(
            addr_of_mut!(path) as LPWSTR,
            (MAX_PATH - ARRAY_SIZE!(RUSTCONV_WSTR_0BFE7F8662C9)) as UINT,
        );
    } else {
        GetSystemDirectoryW(
            addr_of_mut!(path) as LPWSTR,
            (MAX_PATH - ARRAY_SIZE!(RUSTCONV_WSTR_0BFE7F8662C9)) as UINT,
        );
    }
    lstrcatW(addr_of_mut!(path) as LPWSTR, RUSTCONV_WSTR_0BFE7F8662C9.as_ptr());
    swprintf(
        addr_of_mut!(cmdline) as *mut WCHAR,
        (ARRAY_SIZE!(cmdline)) as _,
        RUSTCONV_WSTR_1FFF5FDFF943.as_ptr(),
        addr_of_mut!(path) as *mut WCHAR,
        GetCurrentProcessId(),
    );

    token = get_admin_token();

    // An x64 custom action on a host that is not x64 (arm64) needs an x64 msiexec server:
    // ask for that machine type explicitly (Wine a1e2ee08).
    let mut process_machine: USHORT = 0;
    let mut native_machine: USHORT = 0;
    IsWow64Process2(GetCurrentProcess(), &mut process_machine, &mut native_machine);
    if machine == IMAGE_FILE_MACHINE_AMD64 as USHORT && native_machine != IMAGE_FILE_MACHINE_AMD64 as USHORT {
        let mut size: SIZE_T = 0;
        InitializeProcThreadAttributeList(core::ptr::null_mut(), 1, 0, &mut size);
        si.lpAttributeList = malloc(size as usize);
        // Wine used a fixed 1024 bytes and ignored every result: only ask for the machine
        // type when the list really was set up.
        if !si.lpAttributeList.is_null()
            && InitializeProcThreadAttributeList(si.lpAttributeList, 1, 0, &mut size) != 0
            && UpdateProcThreadAttribute(
                si.lpAttributeList,
                0,
                PROC_THREAD_ATTRIBUTE_MACHINE_TYPE,
                &mut machine as *mut USHORT as *mut ::core::ffi::c_void,
                core::mem::size_of::<USHORT>() as SIZE_T,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) != 0
        {
            flags = EXTENDED_STARTUPINFO_PRESENT as DWORD;
        }
    }

    if is_wow64 != 0 && arch == SCS_64BIT_BINARY as DWORD {
        Wow64DisableWow64FsRedirection(addr_of_mut!(cookie));
        CreateProcessAsUserW(
            token,
            addr_of_mut!(path) as LPCWSTR,
            addr_of_mut!(cmdline) as LPWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (FALSE as DWORD) as BOOL,
            flags,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            addr_of_mut!(si.StartupInfo),
            addr_of_mut!(pi),
        );
        Wow64RevertWow64FsRedirection(cookie);
    } else {
        CreateProcessAsUserW(
            token,
            addr_of_mut!(path) as LPCWSTR,
            addr_of_mut!(cmdline) as LPWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (FALSE as DWORD) as BOOL,
            flags,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            addr_of_mut!(si.StartupInfo),
            addr_of_mut!(pi),
        );
    }

    if !token.is_null() {
        CloseHandle(token);
    }
    free(si.lpAttributeList);

    CloseHandle(pi.hThread);

    if arch == SCS_32BIT_BINARY as DWORD {
        (*package).custom_server_32_process = pi.hProcess;
        (*package).custom_server_32_pipe = pipe;
    } else {
        (*package).custom_server_64_process = pi.hProcess;
        (*package).custom_server_64_pipe = pipe;
    }

    if ConnectNamedPipe(pipe, core::ptr::null_mut()) == 0 {
        ERR!("failed to connect to custom action server: %lu\n", GetLastError());
        return GetLastError();
    }

    return ERROR_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn custom_stop_server(process: HANDLE, pipe: HANDLE) {
    let mut size: DWORD = 0;
    WriteFile(
        pipe,
        core::ptr::addr_of!(GUID_NULL) as LPCVOID,
        core::mem::size_of_val(&GUID_NULL) as DWORD,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut(),
    );
    WaitForSingleObject(process, INFINITE as DWORD);
    CloseHandle(process);
    CloseHandle(pipe);
}

unsafe extern "system" fn custom_client_thread(arg: LPVOID) -> DWORD {
    let info: *mut custom_action_info = arg as *mut custom_action_info;
    let mut thread64: DWORD64 = 0;
    let mut process: HANDLE = core::ptr::null_mut();
    let mut thread: HANDLE = core::ptr::null_mut();
    let mut pipe: HANDLE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut rc: DWORD = 0;

    CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED); /* needed to marshal streams */

    if (*info).arch == SCS_32BIT_BINARY {
        process = (*(*info).package).custom_server_32_process;
        pipe = (*(*info).package).custom_server_32_pipe;
    } else {
        process = (*(*info).package).custom_server_64_process;
        pipe = (*(*info).package).custom_server_64_pipe;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    if WriteFile(
        pipe,
        core::ptr::addr_of_mut!((*info).guid) as LPCVOID,
        core::mem::size_of::<GUID>() as DWORD,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut(),
    ) == 0
        || size as usize != core::mem::size_of::<GUID>() as usize
    {
        ERR!(
            "failed to write to custom action client pipe: %lu\n",
            GetLastError()
        );
        LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));
        return GetLastError();
    }
    if ReadFile(
        pipe,
        core::ptr::addr_of_mut!(thread64) as LPVOID,
        core::mem::size_of::<DWORD64>() as DWORD,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut(),
    ) == 0
        || size as usize != core::mem::size_of::<DWORD64>() as usize
    {
        ERR!(
            "failed to read from custom action client pipe: %lu\n",
            GetLastError()
        );
        LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));
        return GetLastError();
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    if DuplicateHandle(
        process,
        thread64 as usize as HANDLE,
        GetCurrentProcess(),
        core::ptr::addr_of_mut!(thread),
        0,
        (FALSE) as BOOL,
        DUPLICATE_SAME_ACCESS | DUPLICATE_CLOSE_SOURCE,
    ) != 0
    {
        WaitForSingleObject(thread, INFINITE);
        GetExitCodeThread(thread, core::ptr::addr_of_mut!(rc));
        CloseHandle(thread);
    } else {
        rc = GetLastError();
    }

    CoUninitialize();
    return rc;
}

unsafe extern "C" fn get_binary_type(mut name: *const WCHAR, mut type_0: *mut DWORD, machine: *mut USHORT) -> BOOL {
    let mut hfile: HANDLE = core::ptr::null_mut();
    let mut mapping: HANDLE = core::ptr::null_mut();
    let mut status: NTSTATUS = 0;
    hfile = CreateFileW(
        name,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if hfile == INVALID_HANDLE_VALUE {
        return (FALSE) as BOOL;
    }
    status = NtCreateSection(
        core::ptr::addr_of_mut!(mapping),
        STANDARD_RIGHTS_REQUIRED | SECTION_QUERY,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        PAGE_READONLY,
        SEC_IMAGE,
        hfile,
    );
    CloseHandle(hfile);

    match status {
        STATUS_SUCCESS => {
            let mut info: SECTION_IMAGE_INFORMATION = core::mem::zeroed();

            status = NtQuerySection(
                mapping,
                SectionImageInformation,
                core::ptr::addr_of_mut!(info) as PVOID,
                core::mem::size_of::<SECTION_IMAGE_INFORMATION>() as SIZE_T,
                core::ptr::null_mut(),
            );
            CloseHandle(mapping);
            if status != 0 {
                return (FALSE) as BOOL;
            }
            *machine = info.Machine as USHORT;
            match (info.Machine as core::ffi::c_int) as u32 {
                IMAGE_FILE_MACHINE_I386 | IMAGE_FILE_MACHINE_ARMNT => {
                    *type_0 = SCS_32BIT_BINARY as DWORD;
                    return (TRUE) as BOOL;
                }
                IMAGE_FILE_MACHINE_AMD64 | IMAGE_FILE_MACHINE_ARM64 => {
                    *type_0 = SCS_64BIT_BINARY as DWORD;
                    return (TRUE) as BOOL;
                }
                _ => return (FALSE) as BOOL,
            }
        }
        STATUS_INVALID_IMAGE_WIN_64 => {
            *machine = IMAGE_FILE_MACHINE_UNKNOWN as USHORT;
            *type_0 = SCS_64BIT_BINARY as DWORD;
            return (TRUE) as BOOL;
        }
        _ => return (FALSE) as BOOL,
    };
}

unsafe extern "C" fn do_msidbCustomActionTypeDll(
    package: *mut MSIPACKAGE,
    type_0: INT,
    source: LPCWSTR,
    target: LPCWSTR,
    action: LPCWSTR,
) -> *mut custom_action_info {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut status: RPC_STATUS;
    let mut ret: BOOL;

    info = calloc(1, core::mem::size_of::<custom_action_info>() as _) as *mut custom_action_info;
    if info.is_null() {
        return core::ptr::null_mut();
    }

    msiobj_addref(core::ptr::addr_of_mut!((*package).hdr));
    (*info).package = package;
    (*info).type_ = type_0;
    (*info).target = wcsdup(target as *const WCHAR) as LPWSTR;
    (*info).source = wcsdup(source as *const WCHAR) as LPWSTR;
    (*info).action = wcsdup(action as *const WCHAR) as LPWSTR;
    CoCreateGuid(core::ptr::addr_of_mut!((*info).guid));

    EnterCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));
    list_add_tail(
        core::ptr::addr_of_mut!(pending_custom_actions),
        core::ptr::addr_of_mut!((*info).entry),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!(custom_action_cs));

    if (*package).rpc_server_started() == 0 {
        let mut endpoint: [WCHAR; 12] = [0; 12];

        swprintf(
            core::ptr::addr_of_mut!(endpoint) as *mut WCHAR,
            (ARRAY_SIZE!(endpoint)) as _,
            RUSTCONV_WSTR_4443A78B2A1B.as_ptr(),
            GetCurrentProcessId(),
        );
        status = RpcServerUseProtseqEpW(
            RUSTCONV_WSTR_13B54BA03C00.as_ptr() as *mut WCHAR,
            RPC_C_PROTSEQ_MAX_REQS_DEFAULT,
            core::ptr::addr_of_mut!(endpoint) as *mut WCHAR,
            core::ptr::null_mut(),
        );
        if status != (RPC_S_OK as RPC_STATUS) {
            ERR!("RpcServerUseProtseqEp failed: %#lx\n", status);
            free_custom_action_data(info); // Wine 5a88abc0: info stayed on the pending list
            return core::ptr::null_mut();
        }

        status = RpcServerRegisterIfEx(
            s_IWineMsiRemote_v0_0_s_ifspec,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            RPC_IF_AUTOLISTEN,
            RPC_C_LISTEN_MAX_CALLS_DEFAULT,
            None,
        );
        if status != (RPC_S_OK as RPC_STATUS) {
            ERR!("RpcServerRegisterIfEx failed: %#lx\n", status);
            free_custom_action_data(info);
            return core::ptr::null_mut();
        }

        (*(*info).package).set_rpc_server_started((1) as _);
    }

    let mut machine: USHORT = IMAGE_FILE_MACHINE_UNKNOWN as USHORT;
    ret = get_binary_type(source, core::ptr::addr_of_mut!((*info).arch), &mut machine);
    if ret == 0 {
        (*info).arch = (if core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize {
            SCS_64BIT_BINARY
        } else {
            SCS_32BIT_BINARY
        }) as DWORD;
    }

    if (*info).arch == SCS_64BIT_BINARY as DWORD
        && core::mem::size_of::<*mut core::ffi::c_void>() == 4 as usize
        && is_wow64 == 0
    {
        ERR!("Attempt to run a 64-bit custom action inside a 32-bit WINEPREFIX.\n");
        free_custom_action_data(info);
        return core::ptr::null_mut();
    }

    custom_start_server(package, (*info).arch, machine);

    (*info).handle = CreateThread(
        core::ptr::null_mut(),
        0 as DWORD,
        Some(custom_client_thread),
        info as PVOID,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    if (*info).handle.is_null() {
        free_custom_action_data(info);
        return core::ptr::null_mut();
    }

    return info;
}

unsafe extern "C" fn HANDLE_CustomType1(
    mut package: *mut MSIPACKAGE,
    mut source: *const WCHAR,
    mut target: *const WCHAR,
    mut type_0: INT,
    mut action: *const WCHAR,
) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut binary: *mut MSIBINARY = core::ptr::null_mut();

    binary = get_temp_binary(package, source);
    if binary.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    // REACTOS && _M_AMD64 block: kept as executable code, disabled for this (non-REACTOS) build.
    if false {
        let mut arch: DWORD = 0;
        get_binary_type((*binary).tmpfile, core::ptr::addr_of_mut!(arch), &mut 0);
        if arch == SCS_32BIT_BINARY as DWORD {
            ERR!("%s is a 32 bit custom action. Returning as ERROR_SUCCESS\n", debugstr_w(source));
            return ERROR_SUCCESS as UINT; // HACK: NO WOW64! return as executed though it's not true
        }
    }

    TRACE!(
        "Calling function %s from %s\n",
        debugstr_w(target),
        debugstr_w((*binary).tmpfile)
    );

    info = do_msidbCustomActionTypeDll(package, type_0, (*binary).tmpfile, target, action);
    if info.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return wait_thread_handle(info);
}

unsafe extern "C" fn execute_command(
    app: *const WCHAR,
    arg: *mut WCHAR,
    dir: *const WCHAR,
) -> HANDLE {
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut info: PROCESS_INFORMATION = core::mem::zeroed();
    let mut exe: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut cmd: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL;
    if !app.is_null() {
        let mut len_arg: ::core::ffi::c_int = 0;
        let mut len_exe: DWORD;

        exe = malloc(
            (MAX_PATH as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if exe.is_null() {
            return INVALID_HANDLE_VALUE;
        }
        len_exe = SearchPathW(
            ::core::ptr::null::<WCHAR>(),
            app as LPCWSTR,
            RUSTCONV_WSTR_7ABCE230ED71.as_ptr(),
            MAX_PATH,
            exe as LPWSTR,
            ::core::ptr::null_mut::<LPWSTR>(),
        );
        if len_exe >= MAX_PATH {
            free(exe as *mut ::core::ffi::c_void);
            exe = malloc(
                (len_exe as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
            if exe.is_null() {
                return INVALID_HANDLE_VALUE;
            }
            len_exe = SearchPathW(
                ::core::ptr::null::<WCHAR>(),
                app as LPCWSTR,
                RUSTCONV_WSTR_7ABCE230ED71.as_ptr(),
                len_exe,
                exe as LPWSTR,
                ::core::ptr::null_mut::<LPWSTR>(),
            );
        }
        if len_exe == 0 {
            ERR!(
                "can't find executable %lu\n",
                GetLastError()
            );
            free(exe as *mut ::core::ffi::c_void);
            return INVALID_HANDLE_VALUE;
        }

        if !arg.is_null() {
            len_arg = lstrlenW(arg as LPCWSTR) as ::core::ffi::c_int;
        }
        cmd = malloc(
            (len_exe
                .wrapping_add(len_arg as DWORD)
                .wrapping_add(4) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if cmd.is_null() {
            free(exe as *mut ::core::ffi::c_void);
            return INVALID_HANDLE_VALUE;
        }
        p = cmd;
        if !wcschr(exe, ' ' as i32 as wchar_t).is_null() {
            let fresh16 = p;
            p = p.offset(1);
            *fresh16 = '"' as i32 as WCHAR;
            memcpy(
                p as *mut ::core::ffi::c_void,
                exe as *const ::core::ffi::c_void,
                (len_exe as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            p = p.offset(len_exe as isize);
            let fresh17 = p;
            p = p.offset(1);
            *fresh17 = '"' as i32 as WCHAR;
            *p = 0;
        } else {
            lstrcpyW(p as LPWSTR, exe as LPCWSTR);
            p = p.offset(len_exe as isize);
        }
        if !arg.is_null() {
            let fresh18 = p;
            p = p.offset(1);
            *fresh18 = ' ' as i32 as WCHAR;
            memcpy(
                p as *mut ::core::ffi::c_void,
                arg as *const ::core::ffi::c_void,
                (len_arg as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *p.offset(len_arg as isize) = 0;
        }
    }
    memset(
        &raw mut si as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<STARTUPINFOW>() as usize,
    );
    ret = CreateProcessW(
        exe as LPCWSTR,
        if !exe.is_null() {
            cmd as LPWSTR
        } else {
            arg as LPWSTR
        },
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        (FALSE) as BOOL,
        0,
        NULL,
        dir as LPCWSTR,
        &raw mut si,
        &raw mut info,
    );
    free(cmd as *mut ::core::ffi::c_void);
    free(exe as *mut ::core::ffi::c_void);
    if ret == 0 {
        ERR!(
            "unable to execute command %lu\n",
            GetLastError()
        );
        return INVALID_HANDLE_VALUE;
    }
    CloseHandle(info.hThread);
    return info.hProcess;
}

unsafe extern "C" fn HANDLE_CustomType2(
    mut package: *mut MSIPACKAGE,
    mut source: *const WCHAR,
    mut target: *const WCHAR,
    mut type_0: INT,
    mut action: *const WCHAR,
) -> UINT {
    let mut binary: *mut MSIBINARY = core::ptr::null_mut::<MSIBINARY>();
    let mut handle: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut arg: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    binary = get_temp_binary(package, source as LPCWSTR);
    if binary.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    deformat_string(package, target as LPCWSTR, core::ptr::addr_of_mut!(arg));
    WINE_TRACE!("exe %s arg %s\n", debugstr_w((*binary).tmpfile), debugstr_w(arg));
    handle = execute_command((*binary).tmpfile, arg, RUSTCONV_WSTR_68F359084C92.as_ptr());
    free(arg as *mut core::ffi::c_void);
    if handle == INVALID_HANDLE_VALUE {
        return ERROR_SUCCESS as UINT;
    }
    return wait_process_handle(package, type_0 as UINT, handle, action as LPCWSTR);
}

unsafe extern "C" fn HANDLE_CustomType17(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_: INT,
    action: *const WCHAR,
) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut file: *mut MSIFILE = core::ptr::null_mut();

    file = msi_get_loaded_file(package, source);
    if file.is_null() {
        ERR!("invalid file key %s\n", debugstr_w(source));
        return ERROR_FUNCTION_FAILED as UINT;
    }

    // #if defined(__REACTOS__) && defined(_M_AMD64): the preprocessor condition is
    // not enabled in this build (the anchor omits it), so the block is kept but unreachable.
    if false {
        let mut arch: DWORD = 0;
        get_binary_type((*file).TargetPath, &mut arch, &mut 0);
        if arch == SCS_32BIT_BINARY as DWORD {
            ERR!(
                "%s is a 32 bit custom action. Returning as ERROR_SUCCESS\n",
                debugstr_w(source)
            );
            return ERROR_SUCCESS as UINT; // HACK: NO WOW64! return as executed though it's not true
        }
    }

    info = do_msidbCustomActionTypeDll(
        package,
        type_,
        (*file).TargetPath as LPCWSTR,
        target as LPCWSTR,
        action as LPCWSTR,
    );
    if info.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return wait_thread_handle(info);
}

unsafe extern "C" fn HANDLE_CustomType18(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_: INT,
    action: *const WCHAR,
) -> UINT {
    let mut file: *mut MSIFILE = core::ptr::null_mut();
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut arg: *mut WCHAR = core::ptr::null_mut();

    file = msi_get_loaded_file(package, source);
    if file.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    deformat_string(package, target, core::ptr::addr_of_mut!(arg));

    handle = execute_command(
        (*file).TargetPath as *const WCHAR,
        arg,
        RUSTCONV_WSTR_68F359084C92.as_ptr(),
    );
    free(arg as *mut core::ffi::c_void);
    if handle == INVALID_HANDLE_VALUE {
        return ERROR_SUCCESS as UINT;
    }
    return wait_process_handle(package, type_ as UINT, handle, action);
}

unsafe extern "C" fn HANDLE_CustomType19(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_: INT,
    action: *const WCHAR,
) -> UINT {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut deformated: LPWSTR = core::ptr::null_mut();

    deformat_string(package, target, core::ptr::addr_of_mut!(deformated));

    /* first try treat the error as a number */
    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_683C63A1A758.as_ptr(), deformated);
    if !row.is_null() {
        let mut error: LPCWSTR = MSI_RecordGetString(row, 1) as LPCWSTR;
        if ((*package).ui_level as core::ffi::c_uint & INSTALLUILEVEL_MASK as core::ffi::c_uint)
            != INSTALLUILEVEL_NONE as core::ffi::c_uint
        {
            MessageBoxW(
                core::ptr::null_mut(),
                error,
                core::ptr::null(),
                MB_OK as UINT,
            );
        }
        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    } else if ((*package).ui_level as core::ffi::c_uint & INSTALLUILEVEL_MASK as core::ffi::c_uint)
        != INSTALLUILEVEL_NONE as core::ffi::c_uint
    {
        MessageBoxW(
            core::ptr::null_mut(),
            deformated as LPCWSTR,
            core::ptr::null(),
            MB_OK as UINT,
        );
    }

    free(deformated as *mut core::ffi::c_void);

    return ERROR_INSTALL_FAILURE as UINT;
}

unsafe extern "C" fn build_msiexec_args(filename: *const WCHAR, params: *const WCHAR) -> *mut WCHAR {
    let mut len_filename: UINT = lstrlenW(filename as LPCWSTR) as UINT;
    // params is optional; the C wrote a separator and lstrcpyW'd a NULL (Wine c64f5444)
    let mut len_params: UINT = if params.is_null() { 0 } else { lstrlenW(params as LPCWSTR) as UINT };
    let mut len: UINT = ARRAY_SIZE!(RUSTCONV_WSTR_F7C8B2C5C8C5) as UINT - 1;
    let mut ret: *mut WCHAR;

    ret = malloc(
        (len.wrapping_add(len_filename).wrapping_add(len_params).wrapping_add(4) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }

    memcpy(
        ret as *mut core::ffi::c_void,
        RUSTCONV_WSTR_F7C8B2C5C8C5.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of_val(&[0x002Fu16, 0x0071, 0x0062, 0x0020, 0x002F, 0x0069, 0x0020, 0x0000]) as size_t,
    );

    let fresh20 = len;
    len = len.wrapping_add(1);
    *ret.offset(fresh20 as isize) = '"' as i32 as WCHAR;

    memcpy(
        ret.offset(len as isize) as *mut core::ffi::c_void,
        filename as *const core::ffi::c_void,
        (len_filename as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    len = len.wrapping_add(len_filename);

    let fresh21 = len;
    len = len.wrapping_add(1);
    *ret.offset(fresh21 as isize) = '"' as i32 as WCHAR;

    if !params.is_null() {
        *ret.offset(len as isize) = ' ' as WCHAR;
        len = len.wrapping_add(1);
        lstrcpyW(ret.offset(len as isize), params as LPCWSTR);
    } else {
        *ret.offset(len as isize) = 0;
    }
    return ret;
}

unsafe extern "C" fn HANDLE_CustomType23(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_: INT,
    action: *const WCHAR,
) -> UINT {
    let mut dir: *mut WCHAR = core::ptr::null_mut();
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut args: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut len_dir: UINT;
    let mut len_source: UINT = lstrlenW(source) as UINT;
    let mut handle: HANDLE = core::ptr::null_mut();

    dir = msi_dup_property((*package).db, RUSTCONV_WSTR_F3D9C0C4B625.as_ptr()) as *mut WCHAR;
    if dir.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    p = wcsrchr(dir, '\\' as WCHAR) as *mut WCHAR;
    if p.is_null() && {
        p = wcsrchr(dir, '/' as WCHAR) as *mut WCHAR;
        p.is_null()
    } {
        free(dir as *mut core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    *p = 0 as WCHAR;
    len_dir = p.offset_from(dir) as core::ffi::c_longlong as UINT;
    filename = malloc(
        (len_dir.wrapping_add(len_source).wrapping_add(2 as UINT) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filename.is_null() {
        free(dir as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }
    memcpy(
        filename as *mut core::ffi::c_void,
        dir as *const core::ffi::c_void,
        (len_dir as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    let fresh0 = len_dir;
    len_dir = len_dir.wrapping_add(1);
    *filename.offset(fresh0 as isize) = '\\' as WCHAR;
    memcpy(
        filename.offset(len_dir as isize) as *mut core::ffi::c_void,
        source as *const core::ffi::c_void,
        (len_source as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    *filename.offset(len_dir.wrapping_add(len_source) as isize) = 0 as WCHAR;

    args = build_msiexec_args(filename, target) as *mut WCHAR;
    if args.is_null() {
        free(dir as *mut core::ffi::c_void);
        free(filename as *mut core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }

    handle = execute_command(RUSTCONV_WSTR_3A97A4782080.as_ptr(), args, dir);
    free(dir as *mut core::ffi::c_void);
    free(filename as *mut core::ffi::c_void);
    free(args as *mut core::ffi::c_void);
    if handle == INVALID_HANDLE_VALUE {
        return ERROR_SUCCESS as UINT;
    }
    return wait_process_handle(package, type_ as UINT, handle, action as LPCWSTR);
}

unsafe extern "C" fn write_substorage_to_file(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    filename: *const WCHAR,
) -> UINT {
    let mut src: *mut IStorage = core::ptr::null_mut();
    let mut dst: *mut IStorage = core::ptr::null_mut();
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut hr: HRESULT;

    'done: {
        hr = StgCreateDocfile(
            filename as LPCOLESTR,
            (STGM_CREATE | STGM_TRANSACTED | STGM_WRITE | STGM_SHARE_EXCLUSIVE) as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(dst),
        );
        if hr < 0 {
            WARN!(
                "can't open destination storage %s (%#lx)\n",
                debugstr_w(filename),
                hr
            );
            break 'done;
        }

        hr = IStorage_OpenStorage(
            (*(*package).db).storage,
            source as LPCOLESTR,
            core::ptr::null_mut(),
            STGM_SHARE_EXCLUSIVE as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::addr_of_mut!(src),
        );
        if hr < 0 {
            WARN!(
                "can't open source storage %s (%#lx)\n",
                debugstr_w(source),
                hr
            );
            break 'done;
        }

        hr = IStorage_CopyTo(
            src,
            0 as DWORD,
            core::ptr::null(),
            core::ptr::null_mut(),
            dst,
        );
        if hr < 0 {
            ERR!(
                "failed to copy storage %s (%#lx)\n",
                debugstr_w(source),
                hr
            );
            break 'done;
        }

        hr = IStorage_Commit(dst, 0 as DWORD);
        if hr < 0 {
            ERR!("failed to commit storage (%#lx)\n", hr);
        } else {
            r = ERROR_SUCCESS as UINT;
        }
    }

    if !src.is_null() {
        IStorage_Release(src);
    }
    if !dst.is_null() {
        IStorage_Release(dst);
    }
    return r;
}

unsafe extern "C" fn HANDLE_CustomType7(
    mut package: *mut MSIPACKAGE,
    mut source: *const WCHAR,
    mut target: *const WCHAR,
    mut type_0: INT,
    mut action: *const WCHAR,
) -> UINT {
    let mut tmpfile: *mut WCHAR = core::ptr::null_mut();
    let mut args: *mut WCHAR = core::ptr::null_mut();
    let mut binary: *mut MSIBINARY = core::ptr::null_mut();
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut r: UINT = 0;

    'error: {
        tmpfile = msi_create_temp_file((*package).db);
        if tmpfile.is_null() {
            return ERROR_FUNCTION_FAILED;
        }

        r = write_substorage_to_file(package, source, tmpfile);
        if r != ERROR_SUCCESS {
            break 'error;
        }

        binary = malloc(core::mem::size_of::<MSIBINARY>() as usize) as *mut MSIBINARY;
        if binary.is_null() {
            break 'error;
        }
        (*binary).source = core::ptr::null_mut();
        (*binary).tmpfile = tmpfile;
        list_add_tail(
            core::ptr::addr_of_mut!((*package).binaries),
            core::ptr::addr_of_mut!((*binary).entry),
        );

        args = build_msiexec_args(tmpfile, target);
        if args.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        WINE_TRACE!("installing %s concurrently\n", debugstr_w(source));

        handle = execute_command(RUSTCONV_WSTR_3A97A4782080.as_ptr(), args, RUSTCONV_WSTR_68F359084C92.as_ptr());
        free(args as *mut ::core::ffi::c_void);
        if handle == INVALID_HANDLE_VALUE {
            return ERROR_SUCCESS;
        }
        return wait_process_handle(package, type_0 as UINT, handle, action as LPCWSTR);
    }

    DeleteFileW(tmpfile as LPCWSTR);
    free(tmpfile as *mut ::core::ffi::c_void);
    return ERROR_FUNCTION_FAILED;
}

unsafe extern "C" fn HANDLE_CustomType50(
    mut package: *mut MSIPACKAGE,
    mut source: *const WCHAR,
    mut target: *const WCHAR,
    mut type_0: INT,
    mut action: *const WCHAR,
) -> UINT {
    let mut exe: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut arg: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut handle: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    exe = msi_dup_property((*package).db, source);
    if exe.is_null() {
        return ERROR_SUCCESS as UINT;
    }
    deformat_string(package, target as LPCWSTR, core::ptr::addr_of_mut!(arg));
    WINE_TRACE!("exe %s arg %s\n", debugstr_w(exe), debugstr_w(arg));
    handle = execute_command(exe, arg, RUSTCONV_WSTR_68F359084C92.as_ptr());
    free(exe as *mut ::core::ffi::c_void);
    free(arg as *mut ::core::ffi::c_void);
    if handle == INVALID_HANDLE_VALUE {
        return ERROR_SUCCESS as UINT;
    }
    return wait_process_handle(package, type_0 as UINT, handle, action as LPCWSTR);
}

unsafe extern "C" fn HANDLE_CustomType34(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_0: INT,
    action: *const WCHAR,
) -> UINT {
    let mut workingdir: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut handle: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut cmd: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    if !source.is_null() {
        workingdir = msi_get_target_folder(package, source);
        if workingdir.is_null() {
            return ERROR_FUNCTION_FAILED;
        }
    }
    deformat_string(package, target as LPCWSTR, core::ptr::addr_of_mut!(cmd));
    if cmd.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    WINE_TRACE!("cmd %s dir %s\n", debugstr_w(cmd), debugstr_w(workingdir));
    handle = execute_command(core::ptr::null::<WCHAR>(), cmd, workingdir);
    free(cmd as *mut core::ffi::c_void);
    if handle == INVALID_HANDLE_VALUE {
        return ERROR_SUCCESS;
    }
    return wait_process_handle(package, type_0 as UINT, handle, action as LPCWSTR);
}

unsafe extern "C" fn ACTION_CallScript(guid: *const GUID) -> DWORD {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut hPackage: MSIHANDLE = 0;
    let mut r: UINT = ERROR_FUNCTION_FAILED;

    info = find_action_by_guid(guid);
    if info.is_null() {
        ERR!("failed to find action %s\n", debugstr_guid(guid));
        return ERROR_FUNCTION_FAILED;
    }

    hPackage = alloc_msihandle(core::ptr::addr_of_mut!((*(*info).package).hdr));
    if hPackage != 0 {
        r = call_script(
            hPackage,
            (*info).type_,
            (*info).source as LPCWSTR,
            (*info).target as LPCWSTR,
            (*info).action as LPCWSTR,
        ) as UINT;
        MsiCloseHandle(hPackage);
    } else {
        ERR!("failed to create handle for %p\n", (*info).package);
    }

    return r as DWORD;
}

unsafe extern "system" fn ScriptThread(arg: LPVOID) -> DWORD {
    let mut guid: LPGUID = arg as LPGUID;
    let mut rc: DWORD = 0;
    WINE_TRACE!("custom action (%#lx) started\n", GetCurrentThreadId());
    rc = ACTION_CallScript(guid as *const GUID);
    WINE_TRACE!("custom action (%#lx) returned %lu\n", GetCurrentThreadId(), rc);
    MsiCloseAllHandles();
    return rc;
}

unsafe extern "C" fn do_msidbCustomActionTypeScript(
    mut package: *mut MSIPACKAGE,
    mut type_0: INT,
    mut script: LPCWSTR,
    mut function: LPCWSTR,
    mut action: LPCWSTR,
) -> *mut custom_action_info {
    let mut info: *mut custom_action_info = ::core::ptr::null_mut::<custom_action_info>();
    info = malloc(::core::mem::size_of::<custom_action_info>() as size_t) as *mut custom_action_info;
    if info.is_null() {
        return ::core::ptr::null_mut::<custom_action_info>();
    }
    msiobj_addref(&raw mut (*package).hdr);
    (*info).package = package;
    (*info).type_ = type_0;
    (*info).target = wcsdup(function as *const wchar_t) as LPWSTR;
    (*info).source = wcsdup(script as *const wchar_t) as LPWSTR;
    (*info).action = wcsdup(action as *const wchar_t) as LPWSTR;
    CoCreateGuid(&raw mut (*info).guid);

    EnterCriticalSection(&raw mut custom_action_cs);
    list_add_tail(&raw mut pending_custom_actions, &raw mut (*info).entry);
    LeaveCriticalSection(&raw mut custom_action_cs);

    (*info).handle = CreateThread(
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        0 as DWORD,
        Some(ScriptThread),
        &raw mut (*info).guid as PVOID,
        0 as DWORD,
        ::core::ptr::null_mut::<DWORD>(),
    );
    if (*info).handle.is_null() {
        free_custom_action_data(info);
        return ::core::ptr::null_mut::<custom_action_info>();
    }

    return info;
}

unsafe extern "C" fn HANDLE_CustomType37_38(
    mut package: *mut MSIPACKAGE,
    mut source: *const WCHAR,
    mut target: *const WCHAR,
    mut type_0: INT,
    mut action: *const WCHAR,
) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut::<custom_action_info>();
    WINE_TRACE!("%s %s\n", debugstr_w(source), debugstr_w(target));
    info = do_msidbCustomActionTypeScript(
        package,
        type_0,
        target,
        core::ptr::null::<WCHAR>(),
        action,
    );
    return wait_thread_handle(info);
}

unsafe extern "C" fn HANDLE_CustomType5_6(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_0: INT,
    action: *const WCHAR,
) -> UINT {
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut buffer: *mut CHAR = core::ptr::null_mut();
    let mut bufferw: *mut WCHAR = core::ptr::null_mut();
    let mut sz: DWORD = 0;
    let mut r: UINT = 0;

    'done: {
        row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_010DE23E4B75.as_ptr(), source) as *mut MSIRECORD;
        if row.is_null() {
            return ERROR_FUNCTION_FAILED;
        }

        r = MSI_RecordReadStream(
            row,
            2,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(sz),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        buffer = malloc((sz + 1) as _) as *mut CHAR;
        if buffer.is_null() {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }

        r = MSI_RecordReadStream(
            row,
            2,
            buffer as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(sz),
        );
        if r != ERROR_SUCCESS {
            break 'done;
        }

        *buffer.offset(sz as isize) = 0;
        bufferw = strdupAtoW(buffer as LPCSTR) as *mut WCHAR;
        if bufferw.is_null() {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }

        info = do_msidbCustomActionTypeScript(package, type_0, bufferw as LPCWSTR, target, action);
        r = wait_thread_handle(info);
    }

    free(bufferw as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    return r;
}

unsafe extern "C" fn HANDLE_CustomType21_22(package: *mut MSIPACKAGE, source: *const WCHAR, target: *const WCHAR, type_: INT, action: *const WCHAR) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut();
    let mut file: *mut MSIFILE;
    let mut hFile: HANDLE;
    let mut sz: DWORD;
    let mut szHighWord: DWORD = 0;
    let mut read: DWORD = 0;
    let mut buffer: *mut CHAR = core::ptr::null_mut();
    let mut bufferw: *mut WCHAR = core::ptr::null_mut();
    let mut bRet: BOOL;
    let mut r: UINT = 0;

    file = msi_get_loaded_file(package, source);
    if file.is_null() {
        ERR!("invalid file key %s\n", debugstr_w(source));
        return ERROR_FUNCTION_FAILED;
    }

    hFile = msi_create_file(package, (*file).TargetPath, GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING, 0);
    if hFile == INVALID_HANDLE_VALUE {
        return ERROR_FUNCTION_FAILED;
    }

    sz = GetFileSize(hFile, core::ptr::addr_of_mut!(szHighWord));
    if sz == INVALID_FILE_SIZE || szHighWord != 0 {
        CloseHandle(hFile);
        return ERROR_FUNCTION_FAILED;
    }
    buffer = malloc((sz + 1) as _) as *mut CHAR;
    if buffer.is_null() {
        CloseHandle(hFile);
        return ERROR_FUNCTION_FAILED;
    }
    bRet = ReadFile(hFile, buffer as LPVOID, sz, core::ptr::addr_of_mut!(read), core::ptr::null_mut());
    CloseHandle(hFile);
    'done: {
        if bRet == 0 {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }
        *buffer.add(read as usize) = 0;
        bufferw = strdupAtoW(buffer as LPCSTR) as *mut WCHAR;
        if bufferw.is_null() {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }
        info = do_msidbCustomActionTypeScript(package, type_, bufferw as LPCWSTR, target, action);
        r = wait_thread_handle(info);
    }

    free(bufferw as *mut core::ffi::c_void);
    free(buffer as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn HANDLE_CustomType53_54(
    package: *mut MSIPACKAGE,
    source: *const WCHAR,
    target: *const WCHAR,
    type_0: INT,
    action: *const WCHAR,
) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut::<custom_action_info>();
    let mut prop: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    TRACE!("%s %s\n", debugstr_w(source), debugstr_w(target));

    prop = msi_dup_property((*package).db, source);
    if prop.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    info = do_msidbCustomActionTypeScript(
        package,
        type_0,
        prop as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        action as LPCWSTR,
    );
    free(prop as *mut core::ffi::c_void);
    return wait_thread_handle(info);
}

unsafe extern "C" fn action_type_matches_script(mut type_0: UINT, mut script: UINT) -> BOOL {
    match (script) as i32 {
        s if (s) as u32 == (SCRIPT_NONE) as u32 => {
            return (FALSE) as BOOL;
        }
        s if (s) as u32 == (SCRIPT_INSTALL) as u32 => {
            return (type_0 & 0x00000200 /* msidbCustomActionTypeCommit */ == 0
                && type_0 & 0x00000100 /* msidbCustomActionTypeRollback */ == 0) as BOOL;
        }
        s if (s) as u32 == (SCRIPT_COMMIT) as u32 => {
            return (type_0 & 0x00000200 /* msidbCustomActionTypeCommit */) as BOOL;
        }
        s if (s) as u32 == (SCRIPT_ROLLBACK) as u32 => {
            return (type_0 & 0x00000100 /* msidbCustomActionTypeRollback */) as BOOL;
        }
        _ => {
            ERR!("unhandled script %u\n", script);
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn defer_custom_action(
    package: *mut MSIPACKAGE,
    action: *const WCHAR,
    type_0: UINT,
) -> UINT {
    let actiondata: *mut WCHAR = msi_dup_property((*package).db, action);
    let usersid: *mut WCHAR = msi_dup_property((*package).db, RUSTCONV_WSTR_62858B8A8512.as_ptr());
    let prodcode: *mut WCHAR = msi_dup_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr());
    let deferred: *mut WCHAR = get_deferred_action(action, actiondata, usersid, prodcode);

    if deferred.is_null() {
        free(actiondata as *mut ::core::ffi::c_void);
        free(usersid as *mut ::core::ffi::c_void);
        free(prodcode as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY;
    }
    if type_0 & msidbCustomActionTypeCommit as UINT != 0 {
        WINE_TRACE!("deferring commit action\n");
        msi_schedule_action(package, (SCRIPT_COMMIT) as UINT, deferred);
    } else if type_0 & msidbCustomActionTypeRollback as UINT != 0 {
        WINE_TRACE!("deferring rollback action\n");
        msi_schedule_action(package, (SCRIPT_ROLLBACK) as UINT, deferred);
    } else {
        WINE_TRACE!("deferring install action\n");
        msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, deferred);
    }

    free(actiondata as *mut ::core::ffi::c_void);
    free(usersid as *mut ::core::ffi::c_void);
    free(prodcode as *mut ::core::ffi::c_void);
    free(deferred as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_CustomAction(mut package: *mut MSIPACKAGE, mut action: *const WCHAR) -> UINT {
    let mut rc: UINT = ERROR_SUCCESS;
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut type_0: UINT = 0;
    let mut source: *const WCHAR = core::ptr::null();
    let mut target: *const WCHAR = core::ptr::null();
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut deferred_data: *const WCHAR = core::ptr::null();
    let mut deformated: *mut WCHAR = core::ptr::null_mut();
    let mut len: ::core::ffi::c_int = 0;

    /* deferred action: [properties]Action */
    ptr = wcsrchr(action, ']' as WCHAR);
    if !ptr.is_null() {
        deferred_data = action;
        action = ptr.offset(1 as isize);
    }

    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_E89EE3985ABE.as_ptr(), action);
    if row.is_null() {
        return ERROR_FUNCTION_NOT_CALLED;
    }

    type_0 = MSI_RecordGetInteger(row, 2) as UINT;
    source = MSI_RecordGetString(row, 3);
    target = MSI_RecordGetString(row, 4);

    'end: {
        /* handle some of the deferred actions */
        if (type_0 & 0x4000 /* msidbCustomActionTypeTSAware */) != 0 {
            FIXME!("msidbCustomActionTypeTSAware not handled\n");
        }

        if (type_0 & 0x0400 /* msidbCustomActionTypeInScript */) != 0 {
            if (type_0 & 0x0800 /* msidbCustomActionTypeNoImpersonate */) != 0 {
                WARN!("msidbCustomActionTypeNoImpersonate not handled\n");
            }

            if action_type_matches_script(type_0, ((*package).script) as UINT) == 0 {
                rc = defer_custom_action(package, action, type_0);
                break 'end;
            } else {
                let mut actiondata: LPWSTR = msi_dup_property((*package).db, action);

                if (type_0 & 0x0400 /* msidbCustomActionTypeInScript */) != 0 {
                    (*package).set_scheduled_action_running((TRUE) as _);
                }

                if (type_0 & 0x0200 /* msidbCustomActionTypeCommit */) != 0 {
                    (*package).set_commit_action_running((TRUE) as _);
                }

                if (type_0 & 0x0100 /* msidbCustomActionTypeRollback */) != 0 {
                    (*package).set_rollback_action_running((TRUE) as _);
                }

                if !deferred_data.is_null() {
                    set_deferred_action_props(package, deferred_data);
                } else if !actiondata.is_null() {
                    msi_set_property(
                        (*package).db,
                        RUSTCONV_WSTR_6B5678BF0504.as_ptr(),
                        actiondata,
                        -(1),
                    );
                } else {
                    msi_set_property(
                        (*package).db,
                        RUSTCONV_WSTR_6B5678BF0504.as_ptr(),
                        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
                        -(1),
                    );
                }

                free((actiondata).cast());
            }
        } else if check_execution_scheduling_options(package, action, type_0) == 0 {
            rc = ERROR_SUCCESS;
            break 'end;
        }

        match type_0 & (CUSTOM_ACTION_TYPE_MASK as UINT) {
            1 => {
                /* DLL file stored in a Binary table stream */
                rc = HANDLE_CustomType1(package, source, target, type_0 as INT, action);
            }
            2 => {
                /* EXE file stored in a Binary table stream */
                rc = HANDLE_CustomType2(package, source, target, type_0 as INT, action);
            }
            5 | 6 => {
                /* JScript/VBScript file stored in a Binary table stream */
                rc = HANDLE_CustomType5_6(package, source, target, type_0 as INT, action);
            }
            7 => {
                /* Concurrent install from substorage */
                deformat_string(package, target, core::ptr::addr_of_mut!(deformated));
                // the deformatted target was computed and then not used (Wine 073eef9c)
                rc = HANDLE_CustomType7(package, source, deformated, type_0 as INT, action);
                free((deformated).cast());
            }
            17 => {
                rc = HANDLE_CustomType17(package, source, target, type_0 as INT, action);
            }
            18 => {
                /* EXE file installed with package */
                rc = HANDLE_CustomType18(package, source, target, type_0 as INT, action);
            }
            19 => {
                /* Error that halts install */
                rc = HANDLE_CustomType19(package, source, target, type_0 as INT, action);
            }
            21 | 22 => {
                /* JScript/VBScript file installed with the product */
                rc = HANDLE_CustomType21_22(package, source, target, type_0 as INT, action);
            }
            23 => {
                /* Installs another package in the source tree */
                deformat_string(package, target, core::ptr::addr_of_mut!(deformated));
                rc = HANDLE_CustomType23(package, source, deformated, type_0 as INT, action);
                free((deformated).cast());
            }
            34 => {
                /* EXE to be run in specified directory */
                rc = HANDLE_CustomType34(package, source, target, type_0 as INT, action);
            }
            35 => {
                /* Directory set with formatted text */
                deformat_string(package, target, core::ptr::addr_of_mut!(deformated));
                MSI_SetTargetPathW(package, source, deformated);
                free((deformated).cast());
            }
            37 | 38 => {
                /* JScript/VBScript text stored in target column */
                rc = HANDLE_CustomType37_38(package, source, target, type_0 as INT, action);
            }
            50 => {
                /* EXE file specified by a property value */
                rc = HANDLE_CustomType50(package, source, target, type_0 as INT, action);
            }
            51 => {
                /* Property set with formatted text */
                if source.is_null() {
                    // break out of switch
                } else {
                    len = deformat_string(package, target, core::ptr::addr_of_mut!(deformated))
                        as ::core::ffi::c_int;
                    rc = msi_set_property((*package).db, source, deformated, len);
                    if rc == ERROR_SUCCESS
                        && wcscmp(source, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) == 0
                    {
                        msi_reset_source_folders(package);
                    }
                    free((deformated).cast());
                }
            }
            53 | 54 => {
                /* JScript/VBScript text specified by a property value */
                rc = HANDLE_CustomType53_54(package, source, target, type_0 as INT, action);
            }
            _ => {
                FIXME!(
                    "unhandled action type %u (%s %s)\n",
                    type_0 & (CUSTOM_ACTION_TYPE_MASK as UINT),
                    debugstr_w(source),
                    debugstr_w(target)
                );
            }
        }
    }

    /* end: */
    (*package).set_scheduled_action_running((FALSE) as _);
    (*package).set_commit_action_running((FALSE) as _);
    (*package).set_rollback_action_running((FALSE) as _);
    msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    return rc;
}

#[no_mangle]
pub unsafe extern "C" fn ACTION_FinishCustomActions(package: *const MSIPACKAGE) {
    let mut item: *mut list = core::ptr::null_mut::<list>();
    let mut wait_handles: *mut HANDLE = core::ptr::null_mut::<HANDLE>();
    let mut handle_count: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut info: *mut custom_action_info = core::ptr::null_mut::<custom_action_info>();
    let mut cursor: *mut custom_action_info = core::ptr::null_mut::<custom_action_info>();
    loop {
        item = list_head(&raw const (*package).RunningActions);
        if item.is_null() {
            break;
        }
        let mut action: *mut running_action = (item as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(running_action, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut running_action;
        list_remove(&raw mut (*action).entry);
        WINE_TRACE!("waiting for %s\n", debugstr_w((*action).name as *const WCHAR));
        msi_dialog_check_messages((*action).handle);
        CloseHandle((*action).handle);
        free((*action).name as *mut core::ffi::c_void);
        free(action as *mut core::ffi::c_void);
    }

    EnterCriticalSection(&raw mut custom_action_cs);

    handle_count = list_count(&raw mut pending_custom_actions);
    wait_handles = malloc(
        (handle_count as usize).wrapping_mul(core::mem::size_of::<HANDLE>()),
    ) as *mut HANDLE;

    handle_count = 0;
    info = (pending_custom_actions.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(custom_action_info, entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut custom_action_info;
    cursor = ((*info).entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(custom_action_info, entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut custom_action_info;
    while &raw mut (*info).entry != &raw mut pending_custom_actions {
        if (*info).package == package as *mut MSIPACKAGE {
            if DuplicateHandle(
                GetCurrentProcess(),
                (*info).handle,
                GetCurrentProcess(),
                wait_handles.offset(handle_count as isize) as PHANDLE,
                SYNCHRONIZE as DWORD,
                (FALSE) as BOOL,
                0 as DWORD,
            ) != 0
            {
                handle_count = handle_count.wrapping_add(1);
            }
        }
        info = cursor;
        cursor = ((*info).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(custom_action_info, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut custom_action_info;
    }

    LeaveCriticalSection(&raw mut custom_action_cs);

    i = 0;
    while i < handle_count {
        msi_dialog_check_messages(*wait_handles.offset(i as isize));
        CloseHandle(*wait_handles.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free(wait_handles as *mut core::ffi::c_void);

    EnterCriticalSection(&raw mut custom_action_cs);
    info = (pending_custom_actions.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(custom_action_info, entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut custom_action_info;
    cursor = ((*info).entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(custom_action_info, entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut custom_action_info;
    while &raw mut (*info).entry != &raw mut pending_custom_actions {
        if (*info).package == package as *mut MSIPACKAGE {
            free_custom_action_data(info);
        }
        info = cursor;
        cursor = ((*info).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(custom_action_info, entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut custom_action_info;
    }
    LeaveCriticalSection(&raw mut custom_action_cs);
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_GetActionInfo(guid: *const GUID, name: *mut *mut WCHAR, type_: *mut core::ffi::c_int, dll: *mut *mut WCHAR, func: *mut *mut core::ffi::c_char, hinst: *mut MSIHANDLE) -> UINT {
    let mut info: *mut custom_action_info = core::ptr::null_mut::<custom_action_info>();

    info = find_action_by_guid(guid);
    if info.is_null() {
        return ERROR_INVALID_DATA as UINT;
    }

    *name = wcsdup((*info).action as *const WCHAR) as *mut WCHAR;
    *type_ = (*info).type_ as core::ffi::c_int;
    *hinst = alloc_msihandle(core::ptr::addr_of_mut!((*(*info).package).hdr));
    *dll = wcsdup((*info).source as *const WCHAR) as *mut WCHAR;
    *func = strdupWtoA((*info).target as LPCWSTR) as *mut core::ffi::c_char;

    return ERROR_SUCCESS as UINT;
}
