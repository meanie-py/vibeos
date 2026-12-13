use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static NCRYPT_ALGORITHM_PROPERTY: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"A\0l\0g\0o\0r\0i\0t\0h\0m\0 \0N\0a\0m\0e\0\0\0",
    )
};

pub static NCRYPT_LENGTH_PROPERTY: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"L\0e\0n\0g\0t\0h\0\0\0")
};

pub static NCRYPT_LENGTHS_PROPERTY: [::core::ffi::c_ushort; 8] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(*b"L\0e\0n\0g\0t\0h\0s\0\0\0")
};

pub static NCRYPT_BLOCK_LENGTH_PROPERTY: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"B\0l\0o\0c\0k\0 \0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub static NCRYPT_EXPORT_POLICY_PROPERTY: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"E\0x\0p\0o\0r\0t\0 \0P\0o\0l\0i\0c\0y\0\0\0",
    )
};

pub static NCRYPT_KEY_USAGE_PROPERTY: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"K\0e\0y\0 \0U\0s\0a\0g\0e\0\0\0",
    )
};

pub static NCRYPT_KEY_TYPE_PROPERTY: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"K\0e\0y\0 \0T\0y\0p\0e\0\0\0")
};

pub static NCRYPT_ALGORITHM_GROUP_PROPERTY: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"A\0l\0g\0o\0r\0i\0t\0h\0m\0 \0G\0r\0o\0u\0p\0\0\0",
    )
};

pub static NCRYPT_PROVIDER_HANDLE_PROPERTY: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"P\0r\0o\0v\0i\0d\0e\0r\0 \0H\0a\0n\0d\0l\0e\0\0\0",
    )
};

pub static BCRYPT_KEY_LENGTH: [::core::ffi::c_ushort; 10] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
        *b"K\0e\0y\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub static BCRYPT_SIGNATURE_LENGTH: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"S\0i\0g\0n\0a\0t\0u\0r\0e\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub static BCRYPT_PUBLIC_KEY_LENGTH: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"P\0u\0b\0l\0i\0c\0K\0e\0y\0L\0e\0n\0g\0t\0h\0\0\0",
    )
};

pub static BCRYPT_ECDSA_P256_ALGORITHM: [::core::ffi::c_ushort; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
        *b"E\0C\0D\0S\0A\0_\0P\x002\x005\x006\0\0\0",
    )
};

pub static BCRYPT_RSA_ALGORITHM: [::core::ffi::c_ushort; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(*b"R\0S\0A\0\0\0") };

pub const BCRYPT_RSA_SIGN_ALGORITHM: [::core::ffi::c_ushort; 9] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(*b"R\0S\0A\0_\0S\0I\0G\0N\0\0\0")
};

unsafe extern "C" fn map_ntstatus(mut status: NTSTATUS) -> SECURITY_STATUS {
    match status {
        STATUS_INVALID_HANDLE => return NTE_INVALID_HANDLE,
        STATUS_INVALID_SIGNATURE => return NTE_BAD_SIGNATURE,
        STATUS_SUCCESS => return (ERROR_SUCCESS as i32),
        STATUS_INVALID_PARAMETER => return NTE_INVALID_PARAMETER,
        STATUS_NO_MEMORY => return NTE_NO_MEMORY,
        STATUS_NOT_SUPPORTED => return NTE_NOT_SUPPORTED,
        NTE_BAD_DATA => return NTE_BAD_DATA,
        STATUS_BUFFER_TOO_SMALL => return NTE_BUFFER_TOO_SMALL,
        _ => {
            FIXME!("unhandled status %#lx\n", status);
            return NTE_INTERNAL_ERROR;
        }
    }
}

unsafe extern "C" fn allocate_object(mut type_0: object_type) -> *mut object {
    let mut ret: *mut object = core::ptr::null_mut();
    ret = calloc((1 as size_t) as _, (core::mem::size_of::<object>() as size_t) as _) as *mut object;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    (*ret).type_ = type_0;
    (*ret).refs = 1 as LONG;
    return ret;
}

unsafe extern "C" fn provider_addref(handle: NCRYPT_PROV_HANDLE) {
    let object: *mut object = handle as *mut object;
    InterlockedIncrement(core::ptr::addr_of_mut!((*object).refs) as *mut ::core::ffi::c_long);
}

unsafe extern "C" fn get_object_property(
    object: *mut object,
    name: *const WCHAR,
) -> *mut object_property {
    let mut i: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*object).num_properties {
        let property: *mut object_property =
            (*object).properties.offset(i as isize) as *mut object_property;
        if lstrcmpW((*property).key as LPCWSTR, name as LPCWSTR) == 0 {
            return property;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<object_property>();
}
#[no_mangle]
pub unsafe extern "C" fn add_object_property(
    object: *mut object,
    name: *const WCHAR,
) -> *mut object_property {
    let mut property: *mut object_property = core::ptr::null_mut::<object_property>();

    if (*object).num_properties == 0 {
        (*object).properties =
            malloc(core::mem::size_of::<object_property>() as size_t) as *mut object_property;
        if (*object).properties.is_null() {
            ERR!("Error allocating memory.\n");
            return core::ptr::null_mut::<object_property>();
        }
        let fresh0 = (*object).num_properties;
        (*object).num_properties = (*object).num_properties.wrapping_add(1);
        property = (*object).properties.offset(fresh0 as isize) as *mut object_property;
    } else {
        let mut tmp: *mut object_property = core::ptr::null_mut::<object_property>();
        tmp = realloc(
            (*object).properties as *mut core::ffi::c_void,
            (core::mem::size_of::<object_property>() as size_t)
                .wrapping_mul((*object).num_properties.wrapping_add(1 as DWORD) as size_t),
        ) as *mut object_property;
        if tmp.is_null() {
            ERR!("Error allocating memory.\n");
            return core::ptr::null_mut::<object_property>();
        }
        (*object).properties = tmp;
        let fresh1 = (*object).num_properties;
        (*object).num_properties = (*object).num_properties.wrapping_add(1);
        property = (*object).properties.offset(fresh1 as isize) as *mut object_property;
    }

    memset(
        property as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<object_property>() as size_t,
    );
    (*property).key = wcsdup(name as *const wchar_t) as *mut WCHAR;
    if (*property).key.is_null() {
        ERR!("Error allocating memory.\n");
        return core::ptr::null_mut::<object_property>();
    }

    return property;
}

unsafe extern "C" fn set_object_property(
    mut object: *mut object,
    mut name: *const WCHAR,
    mut value: *mut BYTE,
    mut value_size: DWORD,
) -> SECURITY_STATUS {
    let mut property: *mut object_property = get_object_property(object, name);
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if property.is_null() {
        property = add_object_property(object, name);
        if property.is_null() {
            return NTE_NO_MEMORY;
        }
    }
    (*property).value_size = value_size;
    tmp = realloc((*property).value, value_size as usize);
    if tmp.is_null() {
        ERR!("Error allocating memory.\n");
        free((*property).key as *mut ::core::ffi::c_void);
        (*property).key = ::core::ptr::null_mut::<WCHAR>();
        return NTE_NO_MEMORY;
    }
    (*property).value = tmp;
    memcpy(
        (*property).value,
        value as *const ::core::ffi::c_void,
        value_size as usize,
    );
    return (ERROR_SUCCESS) as SECURITY_STATUS;
}

unsafe extern "C" fn create_key_object(algid: algid, mut provider: NCRYPT_PROV_HANDLE) -> *mut object {
    let mut supported_lengths: NCRYPT_SUPPORTED_LENGTHS = NCRYPT_SUPPORTED_LENGTHS {
        dwMinLength: 512,
        dwMaxLength: 16384,
        dwIncrement: 8,
        dwDefaultLength: 1024,
    };
    let mut object: *mut object = ::core::ptr::null_mut::<object>();
    let mut dw_value: DWORD = 0;
    match algid {
        RSA => {
            object = allocate_object(KEY);
            if object.is_null() {
                return ::core::ptr::null_mut::<object>();
            }
            (*object).__bindgen_anon_1.key.algid = RSA;
            set_object_property(
                object,
                NCRYPT_ALGORITHM_PROPERTY.as_ptr() as *const WCHAR,
                BCRYPT_RSA_ALGORITHM.as_ptr() as *mut BYTE,
                ::core::mem::size_of_val(&BCRYPT_RSA_ALGORITHM) as DWORD,
            );
            set_object_property(
                object,
                NCRYPT_ALGORITHM_GROUP_PROPERTY.as_ptr() as *const WCHAR,
                BCRYPT_RSA_ALGORITHM.as_ptr() as *mut BYTE,
                ::core::mem::size_of_val(&BCRYPT_RSA_ALGORITHM) as DWORD,
            );
            set_object_property(
                object,
                NCRYPT_LENGTHS_PROPERTY.as_ptr() as *const WCHAR,
                core::ptr::addr_of_mut!(supported_lengths) as *mut BYTE,
                ::core::mem::size_of::<NCRYPT_SUPPORTED_LENGTHS>() as DWORD,
            );
            dw_value = 128;
            set_object_property(
                object,
                NCRYPT_BLOCK_LENGTH_PROPERTY.as_ptr() as *const WCHAR,
                core::ptr::addr_of_mut!(dw_value) as *mut BYTE,
                ::core::mem::size_of::<DWORD>() as DWORD,
            );
            dw_value = 128;
            set_object_property(
                object,
                BCRYPT_SIGNATURE_LENGTH.as_ptr() as *const WCHAR,
                core::ptr::addr_of_mut!(dw_value) as *mut BYTE,
                ::core::mem::size_of::<DWORD>() as DWORD,
            );
        }
        ECDSA_P256 => {
            object = allocate_object(KEY);
            if object.is_null() {
                return ::core::ptr::null_mut::<object>();
            }
            (*object).__bindgen_anon_1.key.algid = ECDSA_P256;
        }
        _ => {
            ERR!("Invalid algid %#x\n", algid);
            return ::core::ptr::null_mut::<object>();
        }
    }
    dw_value = 0;
    set_object_property(
        object,
        NCRYPT_EXPORT_POLICY_PROPERTY.as_ptr() as *const WCHAR,
        core::ptr::addr_of_mut!(dw_value) as *mut BYTE,
        ::core::mem::size_of::<DWORD>() as DWORD,
    );
    dw_value = NCRYPT_ALLOW_ALL_USAGES;
    set_object_property(
        object,
        NCRYPT_KEY_USAGE_PROPERTY.as_ptr() as *const WCHAR,
        core::ptr::addr_of_mut!(dw_value) as *mut BYTE,
        ::core::mem::size_of::<DWORD>() as DWORD,
    );
    dw_value = 0;
    set_object_property(
        object,
        NCRYPT_KEY_TYPE_PROPERTY.as_ptr() as *const WCHAR,
        core::ptr::addr_of_mut!(dw_value) as *mut BYTE,
        ::core::mem::size_of::<DWORD>() as DWORD,
    );
    provider_addref(provider);
    set_object_property(
        object,
        NCRYPT_PROVIDER_HANDLE_PROPERTY.as_ptr() as *const WCHAR,
        core::ptr::addr_of_mut!(provider) as *mut BYTE,
        ::core::mem::size_of::<NCRYPT_PROV_HANDLE>() as DWORD,
    );
    return object;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptCreatePersistedKey(provider: NCRYPT_PROV_HANDLE, key: *mut NCRYPT_KEY_HANDLE, algid: *const WCHAR, name: *const WCHAR, keyspec: DWORD, flags: DWORD) -> SECURITY_STATUS {
    let mut object: *mut object;

    if provider == 0 {
        return NTE_INVALID_HANDLE;
    }
    if algid.is_null() {
        return HRESULT_FROM_WIN32!(RPC_X_NULL_REF_POINTER);
    }
    if !name.is_null() {
        FIXME!("Persistent keys are not supported\n");
    }

    if lstrcmpiW(algid, BCRYPT_RSA_ALGORITHM.as_ptr() as LPCWSTR) == 0 {
        let mut status: NTSTATUS;
        let mut default_bitlen: DWORD = 1024 as DWORD;

        object = create_key_object(RSA, provider);
        if object.is_null() {
            ERR!("Error allocating memory\n");
            return NTE_NO_MEMORY;
        }

        status = BCryptGenerateKeyPair(
            BCRYPT_RSA_ALG_HANDLE,
            core::ptr::addr_of_mut!((*object).__bindgen_anon_1.key.bcrypt_key),
            default_bitlen as ULONG,
            0 as ULONG,
        );
        if status != STATUS_SUCCESS {
            ERR!("Error generating key pair %#lx\n", status);
            free(object as *mut core::ffi::c_void);
            return map_ntstatus(status);
        }

        set_object_property(
            object,
            NCRYPT_LENGTH_PROPERTY.as_ptr() as *const WCHAR,
            core::ptr::addr_of_mut!(default_bitlen) as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
        set_object_property(
            object,
            BCRYPT_PUBLIC_KEY_LENGTH.as_ptr() as *const WCHAR,
            core::ptr::addr_of_mut!(default_bitlen) as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
    } else if lstrcmpiW(algid, BCRYPT_ECDSA_P256_ALGORITHM.as_ptr() as LPCWSTR) == 0 {
        let mut status: NTSTATUS;
        let mut bitlen: DWORD = 256 as DWORD;

        object = create_key_object(ECDSA_P256, provider);
        if object.is_null() {
            return NTE_NO_MEMORY;
        }

        status = BCryptGenerateKeyPair(
            BCRYPT_ECDSA_P256_ALG_HANDLE,
            core::ptr::addr_of_mut!((*object).__bindgen_anon_1.key.bcrypt_key),
            bitlen as ULONG,
            0 as ULONG,
        );
        if status != STATUS_SUCCESS {
            free(object as *mut core::ffi::c_void);
            return map_ntstatus(status);
        }

        set_object_property(
            object,
            NCRYPT_LENGTH_PROPERTY.as_ptr() as *const WCHAR,
            core::ptr::addr_of_mut!(bitlen) as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
        set_object_property(
            object,
            BCRYPT_PUBLIC_KEY_LENGTH.as_ptr() as *const WCHAR,
            core::ptr::addr_of_mut!(bitlen) as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
    } else {
        FIXME!("Algorithm not handled %s\n", wine_dbgstr_w(algid));
        return NTE_NOT_SUPPORTED;
    }

    *key = object as NCRYPT_KEY_HANDLE;
    return ERROR_SUCCESS as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptCreateClaim(
    subject_key: NCRYPT_KEY_HANDLE,
    authority_key: NCRYPT_KEY_HANDLE,
    claim_type: DWORD,
    parameters: *mut NCryptBufferDesc,
    claim_blob: *mut BYTE,
    claim_blob_size: DWORD,
    result_size: *mut DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %#Ix, %#lx, %p, %p, %lu, %p, %#lx): stub\n", subject_key, authority_key, claim_type, parameters, claim_blob, claim_blob_size, result_size, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptDecrypt(
    key: NCRYPT_KEY_HANDLE,
    input: *mut BYTE,
    insize: DWORD,
    padding: *mut core::ffi::c_void,
    output: *mut BYTE,
    outsize: DWORD,
    result: *mut DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %p, %lu, %p, %p, %lu, %p, %#lx): stub\n", key, input, insize, padding, output, outsize, result, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptDeleteKey(
    key: NCRYPT_KEY_HANDLE,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %#lx): stub\n", key, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptEncrypt(key: NCRYPT_KEY_HANDLE, input: *mut BYTE, insize: DWORD, padding: *mut core::ffi::c_void, output: *mut BYTE, outsize: DWORD, result: *mut DWORD, flags: DWORD) -> SECURITY_STATUS {
    let key_object: *mut object = key as *mut object;

    if flags & !(NCRYPT_NO_PADDING_FLAG as DWORD | NCRYPT_PAD_OAEP_FLAG as DWORD
                | NCRYPT_PAD_PKCS1_FLAG as DWORD | NCRYPT_SILENT_FLAG as DWORD) != 0
    {
        return NTE_BAD_FLAGS;
    }

    if (flags & (NCRYPT_NO_PADDING_FLAG as DWORD)) != 0 || (flags & (NCRYPT_PAD_OAEP_FLAG as DWORD)) != 0
    {
        return NTE_NOT_SUPPORTED;
    }

    if (*key_object).type_ != KEY {
        return NTE_INVALID_HANDLE;
    }

    return map_ntstatus(BCryptEncrypt(
        (*key_object).__bindgen_anon_1.key.bcrypt_key,
        input as PUCHAR,
        insize as ULONG,
        padding,
        core::ptr::null_mut::<UCHAR>(),
        0 as ULONG,
        output as PUCHAR,
        outsize as ULONG,
        result as *mut ULONG,
        flags as ULONG,
    ));
}

#[no_mangle]
pub unsafe extern "system" fn NCryptEnumAlgorithms(
    provider: NCRYPT_PROV_HANDLE,
    alg_ops: DWORD,
    alg_count: *mut DWORD,
    alg_list: *mut *mut NCryptAlgorithmName,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %#lx, %p, %p, %#lx): stub\n", provider, alg_ops, alg_count, alg_list, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptEnumKeys(
    provider: NCRYPT_PROV_HANDLE,
    scope: *const WCHAR,
    key_name: *mut *mut NCryptKeyName,
    enum_state: *mut PVOID,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %p, %p, %p, %#lx): stub\n", provider, scope, key_name, enum_state, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptFinalizeKey(handle: NCRYPT_KEY_HANDLE, flags: DWORD) -> SECURITY_STATUS {
    let object: *mut object = handle as *mut object;
    let mut key_length: DWORD = 0;
    let mut prop: *mut object_property = core::ptr::null_mut();
    let mut status: NTSTATUS = 0;

    if object.is_null() || (*object).type_ != KEY {
        return NTE_INVALID_HANDLE as SECURITY_STATUS;
    }

    prop = get_object_property(object, NCRYPT_LENGTH_PROPERTY.as_ptr() as *const WCHAR);
    if prop.is_null() {
        return NTE_INVALID_HANDLE as SECURITY_STATUS;
    }
    key_length = *((*prop).value as *mut DWORD);
    status = BCryptSetProperty(
        (*object).__bindgen_anon_1.key.bcrypt_key as BCRYPT_HANDLE,
        BCRYPT_KEY_LENGTH.as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(key_length) as PUCHAR,
        core::mem::size_of::<DWORD>() as ULONG,
        0,
    );
    if status != STATUS_SUCCESS {
        ERR!("Error setting key length property\n");
        return map_ntstatus(status);
    }

    status = BCryptFinalizeKeyPair((*object).__bindgen_anon_1.key.bcrypt_key, 0);
    if status != STATUS_SUCCESS {
        ERR!("Error finalizing key pair\n");
        return map_ntstatus(status);
    }

    return ERROR_SUCCESS as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptFreeBuffer(buf: PVOID) -> SECURITY_STATUS {
    FIXME!("(%p): stub\n", buf);
    NTE_NOT_SUPPORTED
}

unsafe extern "C" fn free_key_object(key: *mut key) -> SECURITY_STATUS {
    return map_ntstatus(BCryptDestroyKey((*key).bcrypt_key));
}

#[no_mangle]
pub unsafe extern "system" fn NCryptFreeObject(mut handle: NCRYPT_HANDLE) -> SECURITY_STATUS {
    let mut object: *mut object = handle as *mut object;
    let mut ret: SECURITY_STATUS = STATUS_SUCCESS;
    let mut i: ::core::ffi::c_uint;

    if object.is_null() {
        WARN!("invalid handle %#Ix\n", handle);
        return NTE_INVALID_HANDLE;
    }

    match (*object).type_ as ::core::ffi::c_uint {
        KEY => {
            ret = free_key_object(core::ptr::addr_of_mut!((*object).__bindgen_anon_1.key));
            if ret != 0 {
                return ret;
            }
        }
        STORAGE_PROVIDER => {
            if InterlockedDecrement(core::ptr::addr_of_mut!((*object).refs) as *mut ::core::ffi::c_long) != 0 {
                return 0;
            }
        }
        _ => {
            WARN!("invalid handle %#Ix\n", handle);
            return NTE_INVALID_HANDLE;
        }
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*object).num_properties {
        if wcscmp(
            (*(*object).properties.offset(i as isize)).key,
            (NCRYPT_PROVIDER_HANDLE_PROPERTY).as_ptr(),
        ) == 0
        {
            NCryptFreeObject(
                *((*(*object).properties.offset(i as isize)).value as *mut NCRYPT_HANDLE),
            );
        }

        free((*(*object).properties.offset(i as isize)).key as *mut ::core::ffi::c_void);
        free((*(*object).properties.offset(i as isize)).value as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*object).properties as *mut ::core::ffi::c_void);
    free(object as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptGetProperty(
    handle: NCRYPT_HANDLE,
    name: *const WCHAR,
    output: *mut BYTE,
    outsize: DWORD,
    result: *mut DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    let mut object: *mut object = handle as *mut object;
    let mut property: *const object_property = core::ptr::null::<object_property>();
    TRACE!(
        "(%#Ix, %s, %p, %lu, %p, %#lx)\n",
        handle,
        wine_dbgstr_w(name),
        output,
        outsize,
        result,
        flags
    );
    if flags != 0 {
        FIXME!("flags %#lx not supported\n", flags);
    }
    if object.is_null() {
        return NTE_INVALID_HANDLE;
    }
    property = get_object_property(object, name);
    if property.is_null() {
        return NTE_INVALID_PARAMETER;
    }
    *result = (*property).value_size;
    if output.is_null() {
        return ERROR_SUCCESS as SECURITY_STATUS;
    }
    if outsize < (*property).value_size {
        return NTE_BUFFER_TOO_SMALL;
    }
    memcpy(
        output as *mut core::ffi::c_void,
        (*property).value,
        (*property).value_size as size_t,
    );
    if wcscmp(
        name as *const wchar_t,
        (NCRYPT_PROVIDER_HANDLE_PROPERTY).as_ptr() as *const wchar_t,
    ) == 0
    {
        provider_addref(*((*property).value as *mut NCRYPT_PROV_HANDLE));
    }
    return ERROR_SUCCESS as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptImportKey(
    mut provider: NCRYPT_PROV_HANDLE,
    mut decrypt_key: NCRYPT_KEY_HANDLE,
    mut type_0: *const WCHAR,
    mut params: *mut NCryptBufferDesc,
    mut handle: *mut NCRYPT_KEY_HANDLE,
    mut data: *mut BYTE,
    mut datasize: DWORD,
    mut flags: DWORD,
) -> SECURITY_STATUS {
    let mut header: *mut BCRYPT_KEY_BLOB = data as *mut BCRYPT_KEY_BLOB;
    let mut object: *mut object = core::ptr::null_mut();

    TRACE!(
        "(%#Ix, %#Ix, %s, %p, %p, %p, %lu, %#lx)\n",
        provider,
        decrypt_key,
        wine_dbgstr_w(type_0),
        params,
        handle,
        data,
        datasize,
        flags
    );

    if decrypt_key != 0 {
        FIXME!("Key blob decryption not implemented\n");
        return NTE_NOT_SUPPORTED;
    }
    if !params.is_null() {
        FIXME!("Parameter information not implemented\n");
        return NTE_NOT_SUPPORTED;
    }
    if flags == NCRYPT_SILENT_FLAG {
        FIXME!("Silent flag not implemented\n");
    } else if flags != 0 {
        WARN!("Invalid flags %#lx\n", flags);
        return NTE_BAD_FLAGS;
    }
    if header.is_null() {
        return NTE_INVALID_PARAMETER;
    }

    match (*header).Magic {
        BCRYPT_RSAFULLPRIVATE_MAGIC | BCRYPT_RSAPRIVATE_MAGIC | BCRYPT_RSAPUBLIC_MAGIC => {
            let mut status: NTSTATUS = 0;
            let mut rsablob: *mut BCRYPT_RSAKEY_BLOB = data as *mut BCRYPT_RSAKEY_BLOB;

            object = create_key_object(RSA, provider);
            if object.is_null() {
                ERR!("Error allocating memory\n");
                return NTE_NO_MEMORY;
            }

            status = BCryptImportKeyPair(
                BCRYPT_RSA_ALG_HANDLE,
                core::ptr::null_mut(),
                type_0,
                &raw mut (*object).__bindgen_anon_1.key.bcrypt_key,
                data,
                datasize,
                0,
            );
            if status != STATUS_SUCCESS {
                WARN!("Error importing key pair %#lx\n", status);
                free(object as *mut core::ffi::c_void);
                return map_ntstatus(status);
            }

            set_object_property(
                object,
                (NCRYPT_LENGTH_PROPERTY).as_ptr(),
                &raw mut (*rsablob).BitLength as *mut BYTE,
                core::mem::size_of::<ULONG>() as DWORD,
            );
            set_object_property(
                object,
                (BCRYPT_PUBLIC_KEY_LENGTH).as_ptr(),
                &raw mut (*rsablob).BitLength as *mut BYTE,
                core::mem::size_of::<ULONG>() as DWORD,
            );
        }
        _ => {
            FIXME!("Unhandled key magic %#lx\n", (*header).Magic);
            return NTE_INVALID_PARAMETER;
        }
    }

    *handle = object as NCRYPT_KEY_HANDLE;
    return (ERROR_SUCCESS) as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptExportKey(
    key: NCRYPT_KEY_HANDLE,
    encrypt_key: NCRYPT_KEY_HANDLE,
    type_: *const WCHAR,
    params: *mut NCryptBufferDesc,
    output: *mut BYTE,
    output_len: DWORD,
    ret_len: *mut DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    let mut object: *mut object = key as *mut object;

    if encrypt_key != 0 {
        return NTE_NOT_SUPPORTED;
    }
    if !params.is_null() {
        return NTE_NOT_SUPPORTED;
    }
    if flags == NCRYPT_SILENT_FLAG {
    }

    return map_ntstatus(BCryptExportKey(
        (*object).__bindgen_anon_1.key.bcrypt_key,
        core::ptr::null_mut(),
        type_,
        output,
        output_len,
        ret_len,
        0,
    ));
}

#[no_mangle]
pub unsafe extern "system" fn NCryptIsAlgSupported(
    provider: NCRYPT_PROV_HANDLE,
    algid: *const WCHAR,
    flags: DWORD,
) -> SECURITY_STATUS {
    let supported: ULONG = BCRYPT_CIPHER_OPERATION |
        BCRYPT_ASYMMETRIC_ENCRYPTION_OPERATION |
        BCRYPT_SIGNATURE_OPERATION |
        BCRYPT_SECRET_AGREEMENT_OPERATION;
    let mut list: *mut BCRYPT_ALGORITHM_IDENTIFIER = core::ptr::null_mut();
    let mut i: ULONG;
    let mut count: ULONG = 0;
    let mut status: NTSTATUS;

    TRACE!("(%#Ix, %s, %#lx)\n", provider, wine_dbgstr_w(algid), flags);

    if provider == 0 {
        return NTE_INVALID_HANDLE;
    }
    if algid.is_null() {
        return HRESULT_FROM_WIN32!(RPC_X_NULL_REF_POINTER as core::ffi::c_ulong);
    }
    if flags == NCRYPT_SILENT_FLAG as DWORD {
        FIXME!("Silent flag not implemented\n");
    } else if flags != 0 {
        WARN!("Invalid flags %#lx\n", flags);
        return NTE_BAD_FLAGS;
    }
    if lstrcmpiW((BCRYPT_RSA_SIGN_ALGORITHM).as_ptr(), algid as LPCWSTR) == 0 {
        return NTE_NOT_SUPPORTED;
    }

    status = BCryptEnumAlgorithms(
        supported,
        &raw mut count,
        &raw mut list,
        0,
    );
    if status != STATUS_SUCCESS {
        ERR!("Error retrieving algorithm list %#lx\n", status);
        return map_ntstatus(status);
    }

    status = STATUS_NOT_SUPPORTED;
    i = 0 as ULONG;
    while i < count {
        if lstrcmpiW(
            (*list.offset(i as isize)).pszName as LPCWSTR,
            algid as LPCWSTR,
        ) == 0
        {
            status = STATUS_SUCCESS;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    BCryptFreeBuffer(list as *mut core::ffi::c_void);
    return map_ntstatus(status);
}

#[no_mangle]
pub unsafe extern "system" fn NCryptIsKeyHandle(hKey: NCRYPT_KEY_HANDLE) -> BOOL {
    FIXME!("(%#Ix): stub\n", hKey);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn NCryptOpenKey(
    provider: NCRYPT_PROV_HANDLE,
    key: *mut NCRYPT_KEY_HANDLE,
    name: *const WCHAR,
    keyspec: DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    FIXME!("(%#Ix, %p, %s, %#lx, %#lx): stub\n", provider, key, wine_dbgstr_w(name), keyspec, flags);
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub unsafe extern "system" fn NCryptOpenStorageProvider(provider: *mut NCRYPT_PROV_HANDLE, name: *const WCHAR, flags: DWORD) -> SECURITY_STATUS {
    let mut object: *mut object = core::ptr::null_mut();

    if {
        object = allocate_object(STORAGE_PROVIDER);
        object.is_null()
    } {
        ERR!("Error allocating memory.\n");
        return NTE_NO_MEMORY;
    }
    *provider = object as NCRYPT_PROV_HANDLE;
    return (ERROR_SUCCESS) as SECURITY_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn NCryptSetProperty(handle: NCRYPT_HANDLE, name: *const WCHAR, input: *mut BYTE, insize: DWORD, flags: DWORD) -> SECURITY_STATUS {
    let object: *mut object = handle as *mut object;

    if flags != 0 {
        FIXME!("flags %#lx not supported\n", flags);
    }

    if object.is_null() {
        return NTE_INVALID_HANDLE;
    }
    if wcscmp(name as *const wchar_t, NCRYPT_PROVIDER_HANDLE_PROPERTY.as_ptr() as *const wchar_t) == 0 {
        return NTE_NOT_SUPPORTED;
    }
    return set_object_property(object, name, input, insize);
}

#[no_mangle]
pub unsafe extern "system" fn NCryptSignHash(
    handle: NCRYPT_KEY_HANDLE,
    padding: *mut core::ffi::c_void,
    value: *mut BYTE,
    value_len: DWORD,
    sig: *mut BYTE,
    sig_len: DWORD,
    ret_len: *mut DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    let object: *mut object = handle as *mut object;

    if (flags & NCRYPT_SILENT_FLAG) != 0 {
        FIXME!("Silent flag not implemented\n");
    }

    if object.is_null() || (*object).type_ != KEY {
        return NTE_INVALID_HANDLE;
    }

    return map_ntstatus(BCryptSignHash(
        (*object).__bindgen_anon_1.key.bcrypt_key,
        padding,
        value as PUCHAR,
        value_len as ULONG,
        sig as PUCHAR,
        sig_len as ULONG,
        ret_len as *mut ULONG,
        flags & !(NCRYPT_SILENT_FLAG as DWORD) as ULONG,
    ));
}

#[no_mangle]
pub unsafe extern "system" fn NCryptVerifySignature(
    handle: NCRYPT_KEY_HANDLE,
    padding: *mut core::ffi::c_void,
    hash: *mut BYTE,
    hash_size: DWORD,
    signature: *mut BYTE,
    signature_size: DWORD,
    flags: DWORD,
) -> SECURITY_STATUS {
    let key_object: *mut object = handle as *mut object;

    WINE_TRACE!("(%#Ix, %p, %p, %lu, %p, %lu, %#lx)\n", handle, padding, hash, hash_size, signature, signature_size, flags);

    if hash_size == 0 || signature_size == 0 {
        return NTE_INVALID_PARAMETER;
    }
    if hash.is_null() || signature.is_null() {
        return HRESULT_FROM_WIN32!(RPC_X_NULL_REF_POINTER);
    }
    if handle == 0 || (*key_object).type_ != KEY {
        return NTE_INVALID_HANDLE;
    }

    if ((*key_object).__bindgen_anon_1.key.algid as core::ffi::c_uint)
        < RSA as core::ffi::c_uint
    {
        WINE_FIXME!("Symmetric keys not supported.\n");
        return NTE_NOT_SUPPORTED;
    }

    return map_ntstatus(BCryptVerifySignature(
        (*key_object).__bindgen_anon_1.key.bcrypt_key,
        padding,
        hash as *mut UCHAR,
        hash_size as ULONG,
        signature as *mut UCHAR,
        signature_size as ULONG,
        flags as ULONG,
    ));
}
