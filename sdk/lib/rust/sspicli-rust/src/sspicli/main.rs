use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn SspiEncodeStringsAsAuthIdentity(
    mut username: *const WCHAR,
    mut domainname: *const WCHAR,
    mut creds: *const WCHAR,
    mut opaque_id: *mut PSEC_WINNT_AUTH_IDENTITY_OPAQUE,
) -> SECURITY_STATUS {
    let mut id: *mut SEC_WINNT_AUTH_IDENTITY_W =
        ::core::ptr::null_mut::<SEC_WINNT_AUTH_IDENTITY_W>();
    let mut len_username: DWORD = 0 as DWORD;
    let mut len_domainname: DWORD = 0 as DWORD;
    let mut len_password: DWORD = 0 as DWORD;
    let mut size: DWORD = 0;
    let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_FIXME!("%s %s %s %p\n", debugstr_w(username), debugstr_w(domainname), debugstr_w(creds), opaque_id);
    if username.is_null() && domainname.is_null() && creds.is_null() {
        return SEC_E_INVALID_TOKEN as SECURITY_STATUS;
    }
    if !username.is_null() {
        len_username = lstrlenW(username as LPCWSTR) as DWORD;
    }
    if !domainname.is_null() {
        len_domainname = lstrlenW(domainname as LPCWSTR) as DWORD;
    }
    if !creds.is_null() {
        len_password = lstrlenW(creds as LPCWSTR) as DWORD;
    }
    size = ::core::mem::size_of::<SEC_WINNT_AUTH_IDENTITY_W>() as DWORD;
    if !username.is_null() {
        size = (size as ::core::ffi::c_ulonglong).wrapping_add(
            (len_username.wrapping_add(1 as DWORD) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as DWORD as DWORD;
    }
    if !domainname.is_null() {
        size = (size as ::core::ffi::c_ulonglong).wrapping_add(
            (len_domainname.wrapping_add(1 as DWORD) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as DWORD as DWORD;
    }
    if !creds.is_null() {
        size = (size as ::core::ffi::c_ulonglong).wrapping_add(
            (len_password.wrapping_add(1 as DWORD) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as DWORD as DWORD;
    }
    id = calloc((1 as size_t) as _, (size as size_t) as _)
        as *mut SEC_WINNT_AUTH_IDENTITY_W;
    if id.is_null() {
        return ERROR_OUTOFMEMORY as SECURITY_STATUS;
    }
    ptr = id.offset(1 as isize) as *mut WCHAR;
    if !username.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            username as *const ::core::ffi::c_void,
            (len_username.wrapping_add(1 as DWORD) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        (*id).User = ptr as *mut ::core::ffi::c_ushort;
        (*id).UserLength = len_username as ULONG;
        ptr = ptr.offset(len_username.wrapping_add(1 as DWORD) as isize);
    }
    if !domainname.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            domainname as *const ::core::ffi::c_void,
            (len_domainname.wrapping_add(1 as DWORD) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        (*id).Domain = ptr as *mut ::core::ffi::c_ushort;
        (*id).DomainLength = len_domainname as ULONG;
        ptr = ptr.offset(len_domainname.wrapping_add(1 as DWORD) as isize);
    }
    if !creds.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            creds as *const ::core::ffi::c_void,
            (len_password.wrapping_add(1 as DWORD) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        (*id).Password = ptr as *mut ::core::ffi::c_ushort;
        (*id).PasswordLength = len_password as ULONG;
    }
    *opaque_id = id as PSEC_WINNT_AUTH_IDENTITY_OPAQUE;
    return SEC_E_OK as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn SspiZeroAuthIdentity(opaque_id: PSEC_WINNT_AUTH_IDENTITY_OPAQUE) {
    let mut id: *mut SEC_WINNT_AUTH_IDENTITY_W = opaque_id as *mut SEC_WINNT_AUTH_IDENTITY_W;
    TRACE!("%p\n", opaque_id);
    if id.is_null() {
        return;
    }
    if !(*id).User.is_null() {
        memset(
            (*id).User as *mut core::ffi::c_void,
            0,
            ((*id).UserLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    }
    if !(*id).Domain.is_null() {
        memset(
            (*id).Domain as *mut core::ffi::c_void,
            0,
            ((*id).DomainLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    }
    if !(*id).Password.is_null() {
        memset(
            (*id).Password as *mut core::ffi::c_void,
            0,
            ((*id).PasswordLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    }
    memset(
        id as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SEC_WINNT_AUTH_IDENTITY_W>(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn SspiEncodeAuthIdentityAsStrings(
    mut opaque_id: PSEC_WINNT_AUTH_IDENTITY_OPAQUE,
    mut username: *mut PCWSTR,
    mut domainname: *mut PCWSTR,
    mut creds: *mut PCWSTR,
) -> SECURITY_STATUS {
    let mut id: *mut SEC_WINNT_AUTH_IDENTITY_W = opaque_id as *mut SEC_WINNT_AUTH_IDENTITY_W;
    WINE_FIXME!("%p %p %p %p\n", opaque_id, username, domainname, creds);
    *username = wcsdup((*id).User) as PCWSTR;
    *domainname = wcsdup((*id).Domain) as PCWSTR;
    *creds = wcsdup((*id).Password) as PCWSTR;
    return SEC_E_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SspiFreeAuthIdentity(opaque_id: PSEC_WINNT_AUTH_IDENTITY_OPAQUE) {
    TRACE!("%p\n", opaque_id);
    free(opaque_id);
}

#[no_mangle]
pub unsafe extern "system" fn SspiLocalFree(ptr: *mut core::ffi::c_void) {
    TRACE!("%p\n", ptr);
    free(ptr);
}

#[no_mangle]
pub unsafe extern "system" fn SspiPrepareForCredWrite(
    opaque_id: PSEC_WINNT_AUTH_IDENTITY_OPAQUE,
    target: PCWSTR,
    type_0: PULONG,
    targetname: *mut PCWSTR,
    username: *mut PCWSTR,
    blob: *mut PUCHAR,
    size: PULONG,
) -> SECURITY_STATUS {
    FIXME!("%p %s %p %p %p %p %p\n", opaque_id, debugstr_w(target), type_0, targetname, username, blob, size);
    let id: *mut SEC_WINNT_AUTH_IDENTITY_W = opaque_id as *mut SEC_WINNT_AUTH_IDENTITY_W;
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut str2: *mut WCHAR = core::ptr::null_mut();
    let mut password: *mut UCHAR = core::ptr::null_mut();
    let mut len: ULONG = 0;

    if (*id).DomainLength != 0 {
        len = (((*id).DomainLength as usize
            + (*id).UserLength as usize
            + 2 as usize)
            * core::mem::size_of::<WCHAR>()) as ULONG;
        str = malloc(len as usize) as *mut WCHAR;
        if str.is_null() {
            return SEC_E_INSUFFICIENT_MEMORY;
        }
        memcpy(
            str as *mut core::ffi::c_void,
            (*id).Domain as *const core::ffi::c_void,
            (*id).DomainLength as usize * core::mem::size_of::<WCHAR>(),
        );
        *str.add((*id).DomainLength as usize) = '\\' as WCHAR;
        memcpy(
            str.add((*id).DomainLength as usize + 1 as usize)
                as *mut core::ffi::c_void,
            (*id).User as *const core::ffi::c_void,
            (*id).UserLength as usize * core::mem::size_of::<WCHAR>(),
        );
        *str.add(
            (*id).DomainLength as usize
                + 1 as usize
                + (*id).UserLength as usize,
        ) = 0 as WCHAR;
    } else {
        len = (((*id).UserLength as usize + 1 as usize)
            * core::mem::size_of::<WCHAR>()) as ULONG;
        str = malloc(len as usize) as *mut WCHAR;
        if str.is_null() {
            return SEC_E_INSUFFICIENT_MEMORY;
        }
        memcpy(
            str as *mut core::ffi::c_void,
            (*id).User as *const core::ffi::c_void,
            (*id).UserLength as usize * core::mem::size_of::<WCHAR>(),
        );
        *str.add((*id).UserLength as usize) = 0 as WCHAR;
    }

    str2 = (if !target.is_null() {
        wcsdup(target as *const WCHAR)
    } else {
        wcsdup(str as *const WCHAR)
    }) as *mut WCHAR;
    if str2.is_null() {
        free(str as *mut core::ffi::c_void);
        return SEC_E_INSUFFICIENT_MEMORY;
    }

    len = ((*id).PasswordLength as usize * core::mem::size_of::<WCHAR>()) as ULONG;
    password = malloc(len as usize) as *mut UCHAR;
    if password.is_null() {
        free(str as *mut core::ffi::c_void);
        free(str2 as *mut core::ffi::c_void);
        return SEC_E_INSUFFICIENT_MEMORY;
    }
    memcpy(
        password as *mut core::ffi::c_void,
        (*id).Password as *const core::ffi::c_void,
        len as usize,
    );

    *type_0 = CRED_TYPE_DOMAIN_PASSWORD as ULONG;
    *username = str as PCWSTR;
    *targetname = str2 as PCWSTR;
    *blob = password as PUCHAR;
    *size = len;

    return SEC_E_OK;
}

#[no_mangle]
pub unsafe extern "system" fn QueryContextAttributesExW(
    context: PCtxtHandle,
    attr: ULONG,
    buffer: *mut core::ffi::c_void,
    size: ULONG,
) -> SECURITY_STATUS {
    TRACE!("%p %lu %p %lu\n", context, attr, buffer, size);
    if buffer.is_null() {
        return SEC_E_INVALID_PARAMETER;
    }
    return QueryContextAttributesW(context, attr, buffer);
}
