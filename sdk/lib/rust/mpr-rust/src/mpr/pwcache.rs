use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut mpr_key: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"Software\\Wine\\Wine\\Mpr\\\0")
};
unsafe extern "C" fn hex(mut x: BYTE) -> BYTE {
    if x as ::core::ffi::c_int <= 9 as ::core::ffi::c_int {
        return (x as ::core::ffi::c_int + '0' as ::core::ffi::c_int) as BYTE;
    }
    return (x as ::core::ffi::c_int + 'A' as ::core::ffi::c_int - 10 as ::core::ffi::c_int) as BYTE;
}

unsafe extern "C" fn ctox(x: CHAR) -> ::core::ffi::c_schar {
    if x as ::core::ffi::c_int >= '0' as ::core::ffi::c_int && x as ::core::ffi::c_int <= '9' as ::core::ffi::c_int {
        return (x as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as ::core::ffi::c_schar;
    }
    if x as ::core::ffi::c_int >= 'A' as ::core::ffi::c_int && x as ::core::ffi::c_int <= 'F' as ::core::ffi::c_int {
        return (x as ::core::ffi::c_int - 'A' as ::core::ffi::c_int + 10) as ::core::ffi::c_schar;
    }
    if x as ::core::ffi::c_int >= 'a' as ::core::ffi::c_int && x as ::core::ffi::c_int <= 'f' as ::core::ffi::c_int {
        return (x as ::core::ffi::c_int - 'a' as ::core::ffi::c_int + 10) as ::core::ffi::c_schar;
    }
    return (-1) as ::core::ffi::c_schar;
}

unsafe extern "C" fn MPR_GetValueName(pbResource: LPCSTR, cbResource: WORD, nType: BYTE) -> LPSTR {
    let mut name: LPSTR;
    let mut i: DWORD;

    name = HeapAlloc(GetProcessHeap(), 0, 6 + cbResource as SIZE_T * 2) as LPSTR;
    if name.is_null() {
        return core::ptr::null_mut();
    }

    sprintf(name as *mut i8, b"X-%02X-\0".as_ptr() as *const i8, nType as u32);
    i = 0;
    while i < cbResource as DWORD {
        *name.offset((5 + i as isize * 2) as isize) =
            hex(((*pbResource.offset(i as isize) as i32 & 0xf0) >> 4) as BYTE) as i8;
        *name.offset((6 + i as isize * 2) as isize) =
            hex((*pbResource.offset(i as isize) as i32 & 0x0f) as BYTE) as i8;
        i += 1;
    }
    *name.offset((5 + i as isize * 2) as isize) = 0 as i8;

    name
}

#[no_mangle]
pub unsafe extern "system" fn WNetCachePassword(
    pbResource: LPSTR,
    cbResource: WORD,
    pbPassword: LPSTR,
    cbPassword: WORD,
    nType: BYTE,
    x: WORD,
) -> DWORD {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: DWORD;
    let mut valname: LPSTR;

    WARN!(
        "(%p(%s), %d, %p(%s), %d, %d, 0x%08x): totally insecure\n",
        pbResource,
        debugstr_a(pbResource),
        cbResource as core::ffi::c_uint,
        pbPassword,
        debugstr_a(pbPassword),
        cbPassword as core::ffi::c_uint,
        nType as core::ffi::c_uint,
        x as core::ffi::c_uint
    );

    r = (RegCreateKeyA(
        HKEY_CURRENT_USER,
        mpr_key.as_ptr() as LPCSTR,
        &mut hkey,
    )) as DWORD;
    if r != 0 {
        return WN_ACCESS_DENIED;
    }

    valname = MPR_GetValueName(pbResource, cbResource, nType);
    if !valname.is_null() {
        r = (RegSetValueExA(
            hkey,
            valname,
            0,
            REG_BINARY,
            pbPassword as LPBYTE,
            cbPassword as DWORD,
        )) as DWORD;
        if r != 0 {
            r = WN_CANCEL;
        } else {
            r = WN_SUCCESS;
        }
        HeapFree(
            GetProcessHeap(),
            0,
            (valname).cast(),
        );
    } else {
        r = WN_OUT_OF_MEMORY;
    }

    RegCloseKey(hkey);

    r
}

#[no_mangle]
pub unsafe extern "system" fn WNetRemoveCachedPassword(
    pbResource: LPSTR,
    cbResource: WORD,
    nType: BYTE,
) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: DWORD;
    let mut valname: LPSTR;

    WARN!(
        "(%p(%s), %d, %d): totally insecure\n",
        pbResource,
        debugstr_a(pbResource),
        cbResource as core::ffi::c_uint,
        nType as core::ffi::c_uint
    );

    r = RegCreateKeyA(
        HKEY_CURRENT_USER,
        mpr_key.as_ptr() as LPCSTR,
        &mut hkey,
    ) as DWORD;
    if r != 0 {
        return WN_ACCESS_DENIED as UINT;
    }

    valname = MPR_GetValueName(pbResource as LPCSTR, cbResource, nType);
    if !valname.is_null() {
        r = RegDeleteValueA(hkey, valname as LPCSTR) as DWORD;
        if r != 0 {
            r = WN_ACCESS_DENIED as DWORD;
        } else {
            r = WN_SUCCESS as DWORD;
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            valname as PVOID,
        );
    } else {
        r = WN_OUT_OF_MEMORY as DWORD;
    }

    r as UINT
}

#[no_mangle]
pub unsafe extern "system" fn WNetGetCachedPassword(
    pbResource: LPSTR,
    cbResource: WORD,
    pbPassword: LPSTR,
    pcbPassword: LPWORD,
    nType: BYTE,
) -> DWORD {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: DWORD;
    let mut type_: DWORD = 0;
    let mut sz: DWORD;
    let mut valname: LPSTR;

    WARN!(
        "(%p(%s), %d, %p, %p, %d): totally insecure\n",
        pbResource, debugstr_a(pbResource), cbResource as core::ffi::c_uint,
        pbPassword, pcbPassword, nType as core::ffi::c_uint
    );

    memset(pbPassword as *mut core::ffi::c_void, 0, *pcbPassword as usize);

    r = RegCreateKeyA(HKEY_CURRENT_USER, mpr_key.as_ptr() as LPCSTR, &mut hkey as *mut HKEY) as DWORD;
    if r != 0 {
        return WN_ACCESS_DENIED;
    }

    valname = MPR_GetValueName(pbResource, cbResource, nType);
    if !valname.is_null() {
        sz = *pcbPassword as DWORD;
        r = RegQueryValueExA(
            hkey,
            valname as LPCSTR,
            core::ptr::null_mut(),
            &mut type_,
            pbPassword as LPBYTE,
            &mut sz,
        ) as DWORD;
        *pcbPassword = sz as WORD;
        if r != 0 {
            r = WN_CANCEL;
        } else {
            r = WN_SUCCESS;
        }
        HeapFree(GetProcessHeap(), 0, valname as PVOID);
    } else {
        r = WN_OUT_OF_MEMORY;
    }

    r
}

#[no_mangle]
pub unsafe extern "system" fn WNetEnumCachedPasswords(
    pbPrefix: LPSTR,
    cbPrefix: WORD,
    nType: BYTE,
    enumPasswordProc: ENUMPASSWORDPROC,
    param: DWORD,
) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: DWORD;
    let mut type_: DWORD;
    let mut val_sz: DWORD;
    let mut data_sz: DWORD;
    let mut i: DWORD;
    let mut j: DWORD;
    let mut size: DWORD;
    let mut entry: *mut PASSWORD_CACHE_ENTRY;
    let mut val: [CHAR; 256] = [0; 256];
    let mut prefix: [CHAR; 6] = [0; 6];

    WARN!(
        "(%s, %d, %d, %p, 0x%08x) totally insecure\n",
        debugstr_an(pbPrefix, (cbPrefix) as _),
        cbPrefix as core::ffi::c_uint,
        nType as core::ffi::c_uint,
        enumPasswordProc,
        param
    );

    /* @@ Wine registry key: HKCU\Software\Wine\Wine\Mpr */
    r = RegCreateKeyA(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(mpr_key) as LPCSTR,
        &mut hkey,
    ) as DWORD;
    if r != 0 {
        return WN_ACCESS_DENIED;
    }

    sprintf(
        core::ptr::addr_of_mut!(prefix) as *mut CHAR,
        b"X-%02X-\0".as_ptr() as *const CHAR,
        nType as core::ffi::c_int,
    );

    i = 0;
    loop {
        val_sz = core::mem::size_of::<[CHAR; 256]>() as DWORD;
        data_sz = 0;
        type_ = 0;
        val[0] = 0;
        r = RegEnumValueA(
            hkey,
            i,
            core::ptr::addr_of_mut!(val) as *mut CHAR,
            &mut val_sz,
            core::ptr::null_mut(),
            &mut type_,
            core::ptr::null_mut(),
            &mut data_sz,
        ) as DWORD;
        if r != ERROR_SUCCESS {
            break;
        }
        if type_ != REG_BINARY {
            i += 1;
            continue;
        }

        /* check the value is in the format we expect */
        if (val_sz as usize) < core::mem::size_of::<[CHAR; 6]>() {
            i += 1;
            continue;
        }
        if memcmp(
            (core::ptr::addr_of!(prefix) as *const CHAR).cast(),
            (core::ptr::addr_of!(val) as *const CHAR).cast(),
            5,
        ) != 0
        {
            i += 1;
            continue;
        }

        /* decode the value */
        j = 5;
        while j < val_sz {
            let hi: i8 = ctox(val[j as usize]);
            let lo: i8 = ctox(val[(j + 1) as usize]);
            if (hi as i32) < 0 || (lo as i32) < 0 {
                break;
            }
            val[((j - 5) / 2) as usize] =
                ((hi as i32) << 4 | lo as i32) as CHAR;
            j += 2;
        }

        /* find the decoded length */
        val_sz = (j - 5) / 2;
        val[val_sz as usize] = 0;
        if val_sz < cbPrefix as DWORD {
            i += 1;
            continue;
        }

        /* check the prefix matches */
        if memcmp(
            (core::ptr::addr_of!(val) as *const CHAR).cast(),
            (pbPrefix as *const CHAR).cast(),
            cbPrefix as usize,
        ) != 0
        {
            i += 1;
            continue;
        }

        /* read the value data */
        size = core::mem::offset_of!(PASSWORD_CACHE_ENTRY, abResource) as DWORD
            + (val_sz + data_sz) as DWORD;
        entry = HeapAlloc(
            GetProcessHeap(),
            0,
            (size) as SIZE_T,
        ) as *mut PASSWORD_CACHE_ENTRY;
        memcpy(
            (core::ptr::addr_of_mut!((*entry).abResource) as *mut CHAR).cast(),
            (core::ptr::addr_of!(val) as *const CHAR).cast(),
            val_sz as usize,
        );
        (*entry).cbEntry = size as WORD;
        (*entry).cbResource = val_sz as WORD;
        (*entry).cbPassword = data_sz as WORD;
        (*entry).iEntry = i as BYTE;
        (*entry).nType = nType;
        size = core::mem::size_of::<[CHAR; 256]>() as DWORD;
        r = RegEnumValueA(
            hkey,
            i,
            core::ptr::addr_of_mut!(val) as *mut CHAR,
            &mut size,
            core::ptr::null_mut(),
            &mut type_,
            core::ptr::addr_of_mut!((*entry).abResource).cast::<BYTE>().add(val_sz as usize),
            &mut data_sz,
        ) as DWORD;
        if r == ERROR_SUCCESS {
            (enumPasswordProc.unwrap_unchecked())(entry, param);
        }
        HeapFree(GetProcessHeap(), 0, entry as *mut _);
        i += 1;
    }

    RegCloseKey(hkey);

    WN_SUCCESS
}
