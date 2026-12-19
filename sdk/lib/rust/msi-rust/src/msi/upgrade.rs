use crate::msi::registry::MSIREG_OpenProductKey;
use crate::msi::registry::MSIREG_OpenUpgradeCodesKey;
use crate::msi::record::MSI_CreateRecord;
use crate::msi::msiquery::MSI_DatabaseOpenViewW;
use crate::msi::msiquery::MSI_IterateRecords;
use crate::msi::package::MSI_ProcessMessage;
use crate::msi::record::MSI_RecordGetInteger;
use crate::msi::record::MSI_RecordGetString;
use crate::msi::record::MSI_RecordSetStringW;
use crate::msi::package::msi_dup_property;
use crate::msi::package::msi_get_property_int;
use crate::msi::package::msi_reset_source_folders;
use crate::msi::package::msi_set_property;
use crate::msi::registry::msi_version_str_to_dword;
use crate::msi::handle::msiobj_release;
use crate::msi::registry::unsquash_guid;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_41CC9D4C7325: [u16; 24] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0055, 0x0070, 0x0067, 0x0072, 0x0061,
    0x0064, 0x0065, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_C53F1704ADF8: [u16; 2] = [0x003Bu16, 0x0000];
pub static RUSTCONV_WSTR_E4AFF96FC49D: [u16; 20] = [
    0x0046u16, 0x0069, 0x006E, 0x0064, 0x0052, 0x0065, 0x006C, 0x0061, 0x0074, 0x0065,
    0x0064, 0x0050, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_F6FB2E66D843: [u16; 10] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut INSTALLPROPERTY_LANGUAGEW: [WCHAR; 9] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_VERSIONW: [WCHAR; 8] = [
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

const msidbUpgradeAttributesLanguagesExclusive: DWORD = 0x0000_0400; // msidbUpgradeAttributesLanguagesExclusive

unsafe extern "C" fn check_language(lang1: DWORD, lang2: LPCWSTR, attributes: DWORD) -> BOOL {
    let mut langdword: DWORD;

    if lang2.is_null() || *lang2.add(0) == 0 {
        return (TRUE) as BOOL;
    }

    langdword = wcstol(lang2, core::ptr::null_mut(), 10) as DWORD;

    if attributes & msidbUpgradeAttributesLanguagesExclusive != 0 {
        return (lang1 != langdword) as BOOL;
    } else {
        return (lang1 == langdword) as BOOL;
    }
}

unsafe extern "C" fn find_product(list: *const WCHAR, product: *const WCHAR) -> BOOL {
    let mut p: *const WCHAR = list;
    let mut q: *const WCHAR = core::ptr::null::<WCHAR>();
    if list.is_null() {
        return (FALSE) as BOOL;
    }
    loop {
        while *p as i32 != 0 && *p as i32 != '{' as i32 {
            p = p.offset(1);
        }
        if *p as i32 != '{' as i32 {
            return (FALSE) as BOOL;
        }
        q = p;
        while *q as i32 != 0 && *q as i32 != '}' as i32 {
            q = q.offset(1);
        }
        if *q as i32 != '}' as i32 {
            return (FALSE) as BOOL;
        }
        q = q.offset(1);
        if (q.offset_from(p) as isize) < lstrlenW(product as LPCWSTR) as isize {
            return (FALSE) as BOOL;
        }
        if memcmp(
            p as *const core::ffi::c_void,
            product as *const core::ffi::c_void,
            (q.offset_from(p) as isize as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) == 0
        {
            return (TRUE) as BOOL;
        }
        p = q.offset(1 as isize);
        while *p as i32 != 0 && *p as i32 != ';' as i32 {
            p = p.offset(1);
        }
        if *p as i32 != ';' as i32 {
            break;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn append_productcode(
    package: *mut MSIPACKAGE,
    action_prop: *const WCHAR,
    product: *const WCHAR,
) {
    let mut prop: *mut WCHAR = core::ptr::null_mut();
    let mut newprop: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0 as DWORD;
    let mut r: UINT;

    prop = msi_dup_property((*package).db, action_prop) as *mut WCHAR;
    if find_product(prop as *const WCHAR, product) != 0 {
        free(prop as *mut core::ffi::c_void);
        return;
    }

    if !prop.is_null() {
        len = len.wrapping_add(lstrlenW(prop as LPCWSTR) as DWORD);
    }
    len = len.wrapping_add(
        (lstrlenW(product as LPCWSTR) + 2) as DWORD,
    );
    newprop = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if newprop.is_null() {
        free(prop as *mut core::ffi::c_void);
        return;
    }
    if !prop.is_null() {
        lstrcpyW(newprop as LPWSTR, prop as LPCWSTR);
        lstrcatW(newprop as LPWSTR, RUSTCONV_WSTR_C53F1704ADF8.as_ptr() as LPCWSTR);
    } else {
        *newprop.offset(0 as isize) = 0 as WCHAR;
    }
    lstrcatW(newprop as LPWSTR, product as LPCWSTR);

    r = msi_set_property(
        (*package).db,
        action_prop,
        newprop,
        -(1),
    );
    if r == ERROR_SUCCESS as UINT
        && wcscmp(action_prop, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) == 0
    {
        msi_reset_source_folders(package);
    }

    free(prop as *mut core::ffi::c_void);
    free(newprop as *mut core::ffi::c_void);
}

unsafe extern "C" fn ITERATE_FindRelatedProducts(mut rec: *mut MSIRECORD, mut param: LPVOID) -> UINT {
    let mut package: *mut MSIPACKAGE = param as *mut MSIPACKAGE;
    let mut product: [WCHAR; (SQUASHED_GUID_SIZE as _)] = [0; (SQUASHED_GUID_SIZE as _)];
    let mut index: DWORD = 0 as DWORD;
    let mut attributes: DWORD = 0 as DWORD;
    let mut sz: DWORD = (::core::mem::size_of::<[WCHAR; (SQUASHED_GUID_SIZE as _)]>() as usize)
        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    let mut upgrade_code: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut rc: UINT = ERROR_SUCCESS as UINT;
    let mut uirow: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();

    upgrade_code = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;

    rc = MSIREG_OpenUpgradeCodesKey(upgrade_code, &raw mut hkey, (FALSE) as BOOL) as UINT;
    if rc != ERROR_SUCCESS as UINT {
        return ERROR_SUCCESS as UINT;
    }

    uirow = MSI_CreateRecord(1 as UINT);
    if uirow.is_null() {
        RegCloseKey(hkey);
        return ERROR_OUTOFMEMORY as UINT;
    }
    attributes = MSI_RecordGetInteger(rec, 5 as UINT) as DWORD;

    while rc == ERROR_SUCCESS as UINT {
        rc = RegEnumValueW(
            hkey,
            index,
            &raw mut product as LPWSTR,
            &raw mut sz,
            ::core::ptr::null_mut::<DWORD>(),
            ::core::ptr::null_mut::<DWORD>(),
            ::core::ptr::null_mut::<BYTE>(),
            ::core::ptr::null_mut::<DWORD>(),
        ) as UINT;
        if rc == ERROR_SUCCESS as UINT {
            let mut productid: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
            let mut ver: LPCWSTR = ::core::ptr::null::<WCHAR>();
            let mut language: LPCWSTR = ::core::ptr::null::<WCHAR>();
            let mut action_property: LPCWSTR = ::core::ptr::null::<WCHAR>();
            let mut check: DWORD = 0 as DWORD;
            let mut comp_ver: DWORD = 0;
            let mut sz: DWORD = 0x100 as DWORD;
            let mut hukey: HKEY = ::core::ptr::null_mut::<HKEY__>();
            let mut r: INT = 0;

            TRACE!(
                "looking at index %lu product %s\n",
                index,
                debugstr_w(&raw mut product as *mut WCHAR)
            );
            unsquash_guid(
                &raw mut product as *mut WCHAR as LPCWSTR,
                &raw mut productid as LPWSTR,
            );
            if MSIREG_OpenProductKey(
                &raw mut productid as *mut WCHAR as LPCWSTR,
                ::core::ptr::null::<WCHAR>(),
                MSIINSTALLCONTEXT_USERMANAGED,
                &raw mut hukey,
                (FALSE) as BOOL,
            ) != 0
                && MSIREG_OpenProductKey(
                    &raw mut productid as *mut WCHAR as LPCWSTR,
                    ::core::ptr::null::<WCHAR>(),
                    MSIINSTALLCONTEXT_USERUNMANAGED,
                    &raw mut hukey,
                    (FALSE) as BOOL,
                ) != 0
                && MSIREG_OpenProductKey(
                    &raw mut productid as *mut WCHAR as LPCWSTR,
                    ::core::ptr::null::<WCHAR>(),
                    MSIINSTALLCONTEXT_MACHINE,
                    &raw mut hukey,
                    (FALSE) as BOOL,
                ) != 0
            {
                TRACE!("product key not found\n");
                rc = ERROR_SUCCESS as UINT;
                index = index.wrapping_add(1);
                continue;
            }

            sz = ::core::mem::size_of::<DWORD>() as DWORD;
            RegQueryValueExW(
                hukey,
                (INSTALLPROPERTY_VERSIONW).as_ptr(),
                ::core::ptr::null_mut::<DWORD>(),
                ::core::ptr::null_mut::<DWORD>(),
                &raw mut check as LPBYTE,
                &raw mut sz,
            );

            /* check version minimum */
            ver = MSI_RecordGetString(rec, 2 as UINT) as LPCWSTR;
            if !ver.is_null() {
                comp_ver = msi_version_str_to_dword(ver);
                r = check.wrapping_sub(comp_ver) as INT;
                if r < 0
                    || (r == 0
                        && (attributes & msidbUpgradeAttributesVersionMinInclusive as DWORD) == 0)
                {
                    TRACE!("version below minimum\n");
                    RegCloseKey(hukey);
                    index = index.wrapping_add(1);
                    continue;
                }
            }

            /* check version maximum */
            ver = MSI_RecordGetString(rec, 3 as UINT) as LPCWSTR;
            if !ver.is_null() {
                comp_ver = msi_version_str_to_dword(ver);
                r = check.wrapping_sub(comp_ver) as INT;
                if r > 0
                    || (r == 0
                        && (attributes & msidbUpgradeAttributesVersionMaxInclusive as DWORD) == 0)
                {
                    RegCloseKey(hukey);
                    index = index.wrapping_add(1);
                    continue;
                } else {
                    TRACE!("version above maximum\n");
                }
            }

            /* check language */
            sz = ::core::mem::size_of::<DWORD>() as DWORD;
            RegQueryValueExW(
                hukey,
                (INSTALLPROPERTY_LANGUAGEW).as_ptr(),
                ::core::ptr::null_mut::<DWORD>(),
                ::core::ptr::null_mut::<DWORD>(),
                &raw mut check as LPBYTE,
                &raw mut sz,
            );
            RegCloseKey(hukey);
            language = MSI_RecordGetString(rec, 4 as UINT) as LPCWSTR;
            if check_language(check, language, attributes) == 0 {
                index = index.wrapping_add(1);
                TRACE!("language doesn't match\n");
                continue;
            } else {
                TRACE!("found related product\n");
                action_property = MSI_RecordGetString(rec, 7 as UINT) as LPCWSTR;
                append_productcode(
                    package,
                    action_property as *const WCHAR,
                    &raw mut productid as *mut WCHAR,
                );
                MSI_RecordSetStringW(
                    uirow,
                    1 as UINT,
                    &raw mut productid as *mut WCHAR as LPCWSTR,
                );
                MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            }
        }
        index = index.wrapping_add(1);
    }
    RegCloseKey(hkey);
    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_FindRelatedProducts(mut package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut rc: UINT = 0;

    if msi_get_property_int((*package).db, RUSTCONV_WSTR_F6FB2E66D843.as_ptr(), 0) != 0
    {
        return ERROR_SUCCESS;
    }
    if msi_action_is_unique(package, RUSTCONV_WSTR_E4AFF96FC49D.as_ptr()) != 0
    {
        return ERROR_SUCCESS;
    } else {
        msi_register_unique_action(package, RUSTCONV_WSTR_E4AFF96FC49D.as_ptr());
    }

    rc = MSI_DatabaseOpenViewW(
        (*package).db,
        RUSTCONV_WSTR_41CC9D4C7325.as_ptr(),
        core::ptr::addr_of_mut!(view),
    );
    if rc != ERROR_SUCCESS {
        return ERROR_SUCCESS;
    }

    rc = MSI_IterateRecords(
        view,
        core::ptr::null_mut::<DWORD>(),
        Some(ITERATE_FindRelatedProducts as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT),
        package as LPVOID,
    );
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rc;
}
