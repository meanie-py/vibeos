use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const DEBUG_CHANNEL_HANDLE: &str = "handle";
#[no_mangle]
pub unsafe extern "C" fn init_handle_table(lpTable: *mut handle_table) {
    (*lpTable).paEntries = core::ptr::null_mut();
    (*lpTable).iEntries = 0;
    (*lpTable).iFirstFree = 0;
    InitializeCriticalSectionEx(&raw mut (*lpTable).mutex, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*lpTable).mutex.DebugInfo).__bindgen_anon_1.Spare[0] = (concat!(file!(), "\0").as_ptr() as *const u8 as *const i8) as DWORD_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn destroy_handle_table(lpTable: *mut handle_table) {
    free((*lpTable).paEntries as *mut core::ffi::c_void);
    (*(*lpTable).mutex.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
}
#[no_mangle]
pub unsafe extern "C" fn is_valid_handle(lpTable: *mut handle_table, handle: HCRYPTKEY, dwType: DWORD) -> BOOL {
    let index: ::core::ffi::c_uint = HANDLE2INDEX!(handle) as ::core::ffi::c_uint;
    let mut ret: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));

    'exit: {
        /* We don't use zero handle values */
        if handle == 0 {
            break 'exit;
        }

        /* Check for index out of table bounds */
        if index >= (*lpTable).iEntries {
            break 'exit;
        }

        /* Check if this handle is currently allocated */
        if (*(*lpTable).paEntries.offset(index as isize)).pObject.is_null() {
            break 'exit;
        }

        /* Check if this handle references an object of the correct type. */
        if (*(*(*lpTable).paEntries.offset(index as isize)).pObject).dwType != dwType {
            break 'exit;
        }

        ret = (TRUE) as BOOL;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    return ret;
}

unsafe extern "C" fn grow_handle_table(lpTable: *mut handle_table) -> BOOL {
    let mut newEntries: *mut handle_table_entry = core::ptr::null_mut::<handle_table_entry>();
    let mut i: u32;
    let mut newIEntries: u32;

    newIEntries = (*lpTable).iEntries.wrapping_add(TABLE_SIZE_INCREMENT);

    newEntries = malloc(
        (core::mem::size_of::<handle_table_entry>() as usize).wrapping_mul(newIEntries as usize),
    ) as *mut handle_table_entry;
    if newEntries.is_null() {
        return (FALSE) as BOOL;
    }

    if !(*lpTable).paEntries.is_null() {
        memcpy(
            newEntries as *mut core::ffi::c_void,
            (*lpTable).paEntries as *const core::ffi::c_void,
            (core::mem::size_of::<handle_table_entry>() as usize)
                .wrapping_mul((*lpTable).iEntries as usize),
        );
        free((*lpTable).paEntries as *mut core::ffi::c_void);
    }

    i = (*lpTable).iEntries;
    while i < newIEntries {
        (*newEntries.offset(i as isize)).pObject = core::ptr::null_mut();
        (*newEntries.offset(i as isize)).iNextFree = i.wrapping_add(1);
        i = i.wrapping_add(1);
    }

    (*lpTable).paEntries = newEntries;
    (*lpTable).iEntries = newIEntries;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn alloc_handle(lpTable: *mut handle_table, lpObject: *mut OBJECTHDR, lpHandle: *mut HCRYPTKEY) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(&raw mut (*lpTable).mutex);
    'exit: {
        if (*lpTable).iFirstFree >= (*lpTable).iEntries {
            if ((grow_handle_table(lpTable)) == 0) {
                *lpHandle = INVALID_HANDLE_VALUE as HCRYPTKEY;
                break 'exit;
            }
        }

        *lpHandle = INDEX2HANDLE!((*lpTable).iFirstFree) as HCRYPTKEY;

        (*(*lpTable).paEntries.offset((*lpTable).iFirstFree as isize)).pObject = lpObject;
        (*lpTable).iFirstFree = (*(*lpTable).paEntries.offset((*lpTable).iFirstFree as isize)).iNextFree;
        InterlockedIncrement(&raw mut (*lpObject).refcount);

        ret = (TRUE) as BOOL;
    }
    LeaveCriticalSection(&raw mut (*lpTable).mutex);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn release_handle(lpTable: *mut handle_table, handle: HCRYPTKEY, dwType: DWORD) -> BOOL {
    let index: ::core::ffi::c_uint = HANDLE2INDEX!(handle) as ::core::ffi::c_uint;
    let mut pObject: *mut OBJECTHDR = ::core::ptr::null_mut::<OBJECTHDR>();
    let mut ret: BOOL = FALSE as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));

    'exit: {
        if is_valid_handle(lpTable, handle, dwType) == 0 {
            break 'exit;
        }

        pObject = (*(*lpTable).paEntries.offset(index as isize)).pObject;
        if InterlockedDecrement(core::ptr::addr_of_mut!((*pObject).refcount) as *mut ::core::ffi::c_long) == 0 as ::core::ffi::c_long {
            if (*pObject).destructor.is_some() {
                (*pObject).destructor.unwrap_unchecked()(pObject);
            }
        }

        (*(*lpTable).paEntries.offset(index as isize)).pObject = core::ptr::null_mut::<OBJECTHDR>();
        (*(*lpTable).paEntries.offset(index as isize)).iNextFree = (*lpTable).iFirstFree;
        (*lpTable).iFirstFree = index;

        ret = TRUE as BOOL;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn lookup_handle(lpTable: *mut handle_table, handle: HCRYPTKEY, dwType: DWORD, lplpObject: *mut *mut OBJECTHDR) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    if is_valid_handle(lpTable, handle, dwType) == 0 {
        *lplpObject = core::ptr::null_mut();
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
        return ret;
    }
    *lplpObject = (*(*lpTable).paEntries.offset(HANDLE2INDEX!(handle) as isize)).pObject;

    ret = (TRUE) as BOOL;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn copy_handle(lpTable: *mut handle_table, handle: HCRYPTKEY, dwType: DWORD, copy: *mut HCRYPTKEY) -> BOOL {
    let mut pObject: *mut OBJECTHDR = core::ptr::null_mut();
    let mut ret: BOOL;

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    if lookup_handle(lpTable, handle, dwType, core::ptr::addr_of_mut!(pObject)) == 0 {
        *copy = INVALID_HANDLE_VALUE as HCRYPTKEY;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
        return (FALSE) as BOOL;
    }

    ret = alloc_handle(lpTable, pObject, copy);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpTable).mutex));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn new_object(lpTable: *mut handle_table, cbSize: size_t, dwType: DWORD, destructor: DESTRUCTOR, ppObject: *mut *mut OBJECTHDR) -> HCRYPTKEY {
    let mut pObject: *mut OBJECTHDR = core::ptr::null_mut();
    let mut hObject: HCRYPTKEY = 0;

    if !ppObject.is_null() {
        *ppObject = core::ptr::null_mut();
    }

    pObject = malloc(cbSize) as *mut OBJECTHDR;
    if pObject.is_null() {
        return INVALID_HANDLE_VALUE as HCRYPTKEY;
    }

    (*pObject).dwType = dwType;
    (*pObject).refcount = 0 as LONG;
    (*pObject).destructor = destructor;

    if alloc_handle(lpTable, pObject, &raw mut hObject) == 0 {
        free(pObject as *mut core::ffi::c_void);
    } else if !ppObject.is_null() {
        *ppObject = pObject;
    }

    return hObject;
}
