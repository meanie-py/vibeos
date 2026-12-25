// rustconv-assembly: whole-tu
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_FD080E3331C9: [u16; 6] = [0x0049u16, 0x004D, 0x0041, 0x0047, 0x0045, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut szThemesIniResource: [WCHAR; 11] = [
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

pub const MSSTYLES_VERSION: i32 = 0x0003;
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_OpenThemeFile(lpThemeFile: LPCWSTR, pszColorName: LPCWSTR, pszSizeName: LPCWSTR, tf: *mut PTHEME_FILE) -> HRESULT {
    let mut hTheme: HMODULE = core::ptr::null_mut();
    let mut hrsc: HRSRC = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    static szPackThemVersionResource: [u16; 17] = [
    0x0050u16, 0x0041, 0x0043, 0x004B, 0x0054, 0x0048, 0x0045, 0x004D, 0x005F, 0x0056,
    0x0045, 0x0052, 0x0053, 0x0049, 0x004F, 0x004E, 0x0000,
];
    static szColorNamesResource: [u16; 11] = [
    0x0043u16, 0x004F, 0x004C, 0x004F, 0x0052, 0x004E, 0x0041, 0x004D, 0x0045, 0x0053,
    0x0000,
];
    static szSizeNamesResource: [u16; 10] = [0x0053u16, 0x0049, 0x005A, 0x0045, 0x004E, 0x0041, 0x004D, 0x0045, 0x0053, 0x0000];

    let mut version: WORD = 0;
    let mut versize: DWORD = 0;
    let mut pszColors: LPWSTR = core::ptr::null_mut();
    let mut pszSelectedColor: LPWSTR = core::ptr::null_mut();
    let mut pszSizes: LPWSTR = core::ptr::null_mut();
    let mut pszSelectedSize: LPWSTR = core::ptr::null_mut();
    let mut tmp: LPWSTR = core::ptr::null_mut();

    'body: {
        hTheme = LoadLibraryExW(lpThemeFile, core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE) as HMODULE;

        if hTheme.is_null() {
            hr = HRESULT_FROM_WIN32!(GetLastError());
            break 'body;
        }
        hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW!(1), szPackThemVersionResource.as_ptr());
        if hrsc.is_null() {
            hr = HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
            break 'body;
        }
        versize = SizeofResource(hTheme, hrsc);
        if versize != 2 {
            hr = HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
            break 'body;
        }
        version = *(LoadResource(hTheme, hrsc) as *const WORD);
        if version != (MSSTYLES_VERSION as WORD) {
            hr = HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
            break 'body;
        }

        hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW!(1), szColorNamesResource.as_ptr());
        if hrsc.is_null() {
            hr = HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
            break 'body;
        }
        pszColors = LoadResource(hTheme, hrsc) as LPWSTR;

        hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW!(1), szSizeNamesResource.as_ptr());
        if hrsc.is_null() {
            hr = HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
            break 'body;
        }
        pszSizes = LoadResource(hTheme, hrsc) as LPWSTR;

        if !pszColorName.is_null() {
            tmp = pszColors;
            while *tmp != 0 {
                if lstrcmpiW(pszColorName, tmp as LPCWSTR) == 0 {
                    pszSelectedColor = tmp;
                    break;
                }
                tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
            }
        } else {
            pszSelectedColor = pszColors;
        }

        if !pszSizeName.is_null() {
            tmp = pszSizes;
            while *tmp != 0 {
                if lstrcmpiW(pszSizeName, tmp as LPCWSTR) == 0 {
                    pszSelectedSize = tmp;
                    break;
                }
                tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
            }
        } else {
            pszSelectedSize = pszSizes;
        }

        if pszSelectedColor.is_null() || pszSelectedSize.is_null() {
            hr = E_PROP_ID_UNSUPPORTED;
            break 'body;
        }

        *tf = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY,
            core::mem::size_of::<THEME_FILE>() as SIZE_T,
        ) as PTHEME_FILE;
        (**tf).hTheme = hTheme;

        GetFullPathNameW(lpThemeFile, MAX_PATH, (**tf).szThemeFile.as_mut_ptr(), core::ptr::null_mut());

        (**tf).pszAvailColors = pszColors;
        (**tf).pszAvailSizes = pszSizes;
        (**tf).pszSelectedColor = pszSelectedColor;
        (**tf).pszSelectedSize = pszSelectedSize;
        (**tf).dwRefCount = 1;

        return S_OK;
    }

    if !hTheme.is_null() {
        FreeLibrary(hTheme);
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_CloseThemeFile(tf: PTHEME_FILE) {
    if !tf.is_null() {
        (*tf).dwRefCount = (*tf).dwRefCount.wrapping_sub(1);
        if (*tf).dwRefCount == 0 {
            if !(*tf).hTheme.is_null() {
                FreeLibrary((*tf).hTheme);
            }
            if !(*tf).classes.is_null() {
                while !(*tf).classes.is_null() {
                    let mut pcls: PTHEME_CLASS = (*tf).classes;
                    (*tf).classes = (*pcls).next as PTHEME_CLASS;
                    while !(*pcls).partstate.is_null() {
                        let mut ps: PTHEME_PARTSTATE = (*pcls).partstate;
                        while !(*ps).properties.is_null() {
                            let mut prop: PTHEME_PROPERTY = (*ps).properties;
                            (*ps).properties = (*prop).next as PTHEME_PROPERTY;
                            HeapFree(GetProcessHeap(), 0, prop as PVOID);
                        }
                        (*pcls).partstate = (*ps).next as PTHEME_PARTSTATE;
                        HeapFree(GetProcessHeap(), 0, ps as PVOID);
                    }
                    HeapFree(GetProcessHeap(), 0, pcls as PVOID);
                }
            }
            while !(*tf).images.is_null() {
                let mut img: PTHEME_IMAGE = (*tf).images;
                (*tf).images = (*img).next as PTHEME_IMAGE;
                DeleteObject((*img).image as HGDIOBJ);
                HeapFree(GetProcessHeap(), 0, img as PVOID);
            }
            HeapFree(GetProcessHeap(), 0, tf as PVOID);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_ReferenceTheme(tf: PTHEME_FILE) -> HRESULT {
    (*tf).dwRefCount += 1;
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetThemeIni(tf: PTHEME_FILE) -> PUXINI_FILE {
    return UXINI_LoadINI((*tf).hTheme, szThemesIniResource.as_ptr() as LPCWSTR);
}
unsafe extern "C" fn MSSTYLES_GetActiveThemeIni(tf: PTHEME_FILE) -> PUXINI_FILE {
    static szFileResNamesResource: [u16; 13] = [
    0x0046u16, 0x0049, 0x004C, 0x0045, 0x0052, 0x0045, 0x0053, 0x004E, 0x0041, 0x004D,
    0x0045, 0x0053, 0x0000,
];
    let mut dwColorCount: DWORD = 0;
    let mut dwSizeCount: DWORD = 0;
    let mut dwColorNum: DWORD = 0;
    let mut dwSizeNum: DWORD = 0;
    let mut i: DWORD;
    let mut dwResourceIndex: DWORD;
    let mut tmp: LPWSTR;
    let mut hrsc: HRSRC;

    tmp = (*tf).pszAvailColors;
    while *tmp != 0 {
        if lstrcmpiW((*tf).pszSelectedColor as LPCWSTR, tmp as LPCWSTR) == 0 {
            dwColorNum = dwColorCount;
        }
        tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
        dwColorCount = dwColorCount.wrapping_add(1);
    }
    tmp = (*tf).pszAvailSizes;
    while *tmp != 0 {
        if lstrcmpiW((*tf).pszSelectedSize as LPCWSTR, tmp as LPCWSTR) == 0 {
            dwSizeNum = dwSizeCount;
        }
        tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
        dwSizeCount = dwSizeCount.wrapping_add(1);
    }

    hrsc = FindResourceW(
        (*tf).hTheme,
        MAKEINTRESOURCEW!(1) as LPCWSTR,
        szFileResNamesResource.as_ptr() as LPCWSTR,
    );
    if hrsc.is_null() {
        return core::ptr::null_mut();
    }
    tmp = LoadResource((*tf).hTheme, hrsc) as LPWSTR;
    dwResourceIndex = dwSizeCount.wrapping_mul(dwColorNum).wrapping_add(dwSizeNum);
    i = 0;
    while i < dwResourceIndex {
        tmp = tmp.offset((lstrlenW(tmp as LPCWSTR) + 1) as isize);
        i = i.wrapping_add(1);
    }
    UXINI_LoadINI((*tf).hTheme, tmp as LPCWSTR)
}
unsafe extern "C" fn MSSTYLES_ParseIniSectionName(lpSection: LPCWSTR, dwLen: DWORD, szAppName: LPWSTR, szClassName: LPWSTR, iPartId: *mut ::core::ffi::c_int, iStateId: *mut ::core::ffi::c_int) -> BOOL {
    let mut sec: [WCHAR; 255] = [0 as WCHAR; 255];
    let mut part: [WCHAR; 60] = [0 as WCHAR; 60];
    let mut state: [WCHAR; 60] = [0 as WCHAR; 60];
    let mut tmp: LPWSTR;
    let mut comp: LPWSTR;
    lstrcpynW(sec.as_mut_ptr(), lpSection, min(dwLen + 1, (::core::mem::size_of_val(&sec) / ::core::mem::size_of_val(&sec[0])) as DWORD) as ::core::ffi::c_int);

    *szAppName = 0;
    *szClassName = 0;
    *iPartId = 0;
    *iStateId = 0;
    comp = sec.as_mut_ptr();
    /* Get the application name */
    tmp = strchrW(comp, ':' as WCHAR);
    if !tmp.is_null() {
        let fresh = tmp;
        tmp = tmp.add(1);
        *fresh = 0;
        tmp = tmp.add(1);
        lstrcpynW(szAppName, comp, (MAX_THEME_APP_NAME as i32));
        comp = tmp;
    }

    tmp = strchrW(comp, '.' as WCHAR);
    if !tmp.is_null() {
        let fresh = tmp;
        tmp = tmp.add(1);
        *fresh = 0;
        lstrcpynW(szClassName, comp, (MAX_THEME_CLASS_NAME as i32));
        comp = tmp;
        /* now get the part & state */
        tmp = strchrW(comp, '(' as WCHAR);
        if !tmp.is_null() {
            let fresh = tmp;
            tmp = tmp.add(1);
            *fresh = 0;
            lstrcpynW(part.as_mut_ptr(), comp, (::core::mem::size_of_val(&part) / ::core::mem::size_of_val(&part[0])) as ::core::ffi::c_int);
            comp = tmp;
            /* now get the state */
            tmp = strchrW(comp, ')' as WCHAR);
            if tmp.is_null() {
                return (FALSE) as BOOL;
            }
            *tmp = 0;
            lstrcpynW(state.as_mut_ptr(), comp, (::core::mem::size_of_val(&state) / ::core::mem::size_of_val(&state[0])) as ::core::ffi::c_int);
        } else {
            lstrcpynW(part.as_mut_ptr(), comp, (::core::mem::size_of_val(&part) / ::core::mem::size_of_val(&part[0])) as ::core::ffi::c_int);
        }
    } else {
        tmp = strchrW(comp, '(' as WCHAR);
        if !tmp.is_null() {
            let fresh = tmp;
            tmp = tmp.add(1);
            *fresh = 0;
            lstrcpynW(szClassName, comp, (MAX_THEME_CLASS_NAME as i32));
            comp = tmp;
            /* now get the state */
            tmp = strchrW(comp, ')' as WCHAR);
            if tmp.is_null() {
                return (FALSE) as BOOL;
            }
            *tmp = 0;
            lstrcpynW(state.as_mut_ptr(), comp, (::core::mem::size_of_val(&state) / ::core::mem::size_of_val(&state[0])) as ::core::ffi::c_int);
        } else {
            lstrcpynW(szClassName, comp, (MAX_THEME_CLASS_NAME as i32));
        }
    }
    if *szClassName == 0 {
        return (FALSE) as BOOL;
    }
    MSSTYLES_LookupPartState(
        szClassName as LPCWSTR,
        if part[0] != 0 { part.as_mut_ptr() as LPCWSTR } else { ::core::ptr::null() },
        if state[0] != 0 { state.as_mut_ptr() as LPCWSTR } else { ::core::ptr::null() },
        iPartId,
        iStateId,
    )
}
unsafe extern "C" fn MSSTYLES_FindClass(tf: PTHEME_FILE, pszAppName: LPCWSTR, pszClassName: LPCWSTR) -> PTHEME_CLASS {
    let mut cur: PTHEME_CLASS = (*tf).classes;
    while !cur.is_null() {
        if pszAppName.is_null() {
            if *(*cur).szAppName.as_ptr() == 0
                && lstrcmpiW(pszClassName, (*cur).szClassName.as_ptr() as LPCWSTR) == 0
            {
                return cur;
            }
        } else if lstrcmpiW(pszAppName, (*cur).szAppName.as_ptr() as LPCWSTR) == 0
            && lstrcmpiW(pszClassName, (*cur).szClassName.as_ptr() as LPCWSTR) == 0
        {
            return cur;
        }
        cur = (*cur).next as PTHEME_CLASS;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn MSSTYLES_AddClass(tf: PTHEME_FILE, pszAppName: LPCWSTR, pszClassName: LPCWSTR) -> PTHEME_CLASS {
    let mut cur: PTHEME_CLASS = MSSTYLES_FindClass(tf, pszAppName, pszClassName);
    if !cur.is_null() {
        return cur;
    }
    cur = HeapAlloc(
        GetProcessHeap(),
        0,
        ::core::mem::size_of::<THEME_CLASS>() as SIZE_T,
    ) as PTHEME_CLASS;
    (*cur).hTheme = (*tf).hTheme;
    lstrcpyW(core::ptr::addr_of_mut!((*cur).szAppName) as LPWSTR, pszAppName);
    lstrcpyW(core::ptr::addr_of_mut!((*cur).szClassName) as LPWSTR, pszClassName);
    (*cur).next = (*tf).classes as *mut _THEME_CLASS;
    (*cur).partstate = core::ptr::null_mut();
    (*cur).overrides = core::ptr::null_mut();
    (*tf).classes = cur;
    cur
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_FindPartState(tc: PTHEME_CLASS, iPartId: ::core::ffi::c_int, iStateId: ::core::ffi::c_int, tcNext: *mut PTHEME_CLASS) -> PTHEME_PARTSTATE {
    let mut cur: PTHEME_PARTSTATE = (*tc).partstate;
    while !cur.is_null() {
        if (*cur).iPartId == iPartId && (*cur).iStateId == iStateId {
            if !tcNext.is_null() {
                *tcNext = (*tc).overrides as PTHEME_CLASS;
            }
            return cur;
        }
        cur = (*cur).next as PTHEME_PARTSTATE;
    }
    if !(*tc).overrides.is_null() {
        return MSSTYLES_FindPartState((*tc).overrides as PTHEME_CLASS, iPartId, iStateId, tcNext);
    }
    core::ptr::null_mut::<_THEME_PARTSTATE>()
}
unsafe extern "C" fn MSSTYLES_AddPartState(tc: PTHEME_CLASS, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int) -> PTHEME_PARTSTATE {
    let mut cur: PTHEME_PARTSTATE = MSSTYLES_FindPartState(tc, iPartId, iStateId, core::ptr::null_mut());
    if !cur.is_null() {
        return cur;
    }
    cur = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<THEME_PARTSTATE>() as SIZE_T,
    ) as PTHEME_PARTSTATE;
    (*cur).iPartId = iPartId;
    (*cur).iStateId = iStateId;
    (*cur).properties = core::ptr::null_mut();
    (*cur).next = (*tc).partstate as *mut _THEME_PARTSTATE;
    (*tc).partstate = cur;
    return cur;
}
unsafe extern "C" fn MSSTYLES_LFindProperty(tp: PTHEME_PROPERTY, iPropertyPrimitive: core::ffi::c_int, iPropertyId: core::ffi::c_int) -> PTHEME_PROPERTY {
    let mut cur: PTHEME_PROPERTY = tp;
    while !cur.is_null() {
        if (*cur).iPropertyId == iPropertyId {
            if (*cur).iPrimitiveType == iPropertyPrimitive {
                return cur;
            } else {
                if iPropertyPrimitive == 0 {
                    return cur;
                }
                return core::ptr::null_mut();
            }
        }
        cur = (*cur).next as PTHEME_PROPERTY;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn MSSTYLES_PSFindProperty(ps: PTHEME_PARTSTATE, iPropertyPrimitive: core::ffi::c_int, iPropertyId: core::ffi::c_int) -> PTHEME_PROPERTY {
    return MSSTYLES_LFindProperty((*ps).properties, iPropertyPrimitive, iPropertyId);
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_FindMetric(tf: PTHEME_FILE, iPropertyPrimitive: ::core::ffi::c_int, iPropertyId: ::core::ffi::c_int) -> PTHEME_PROPERTY {
    MSSTYLES_LFindProperty((*tf).metrics, iPropertyPrimitive, iPropertyId)
}
unsafe extern "C" fn MSSTYLES_AddProperty(ps: PTHEME_PARTSTATE, iPropertyPrimitive: core::ffi::c_int, iPropertyId: core::ffi::c_int, lpValue: LPCWSTR, dwValueLen: DWORD, isGlobal: BOOL) -> PTHEME_PROPERTY {
    let mut cur: PTHEME_PROPERTY = MSSTYLES_PSFindProperty(ps, iPropertyPrimitive, iPropertyId);
    if !cur.is_null() {
        return cur;
    }
    cur = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<THEME_PROPERTY>() as SIZE_T,
    ) as PTHEME_PROPERTY;
    (*cur).iPrimitiveType = iPropertyPrimitive;
    (*cur).iPropertyId = iPropertyId;
    (*cur).lpValue = lpValue;
    (*cur).dwValueLen = dwValueLen;
    if (*ps).iStateId != 0 {
        (*cur).origin = PO_STATE;
    } else if (*ps).iPartId != 0 {
        (*cur).origin = PO_PART;
    } else if isGlobal != 0 {
        (*cur).origin = PO_GLOBAL;
    } else {
        (*cur).origin = PO_CLASS;
    }
    (*cur).next = (*ps).properties as *mut _THEME_PROPERTY;
    (*ps).properties = cur;
    return cur;
}
unsafe extern "C" fn MSSTYLES_AddMetric(tf: PTHEME_FILE, iPropertyPrimitive: core::ffi::c_int, iPropertyId: core::ffi::c_int, lpValue: LPCWSTR, dwValueLen: DWORD) -> PTHEME_PROPERTY {
    let mut cur: PTHEME_PROPERTY = MSSTYLES_FindMetric(tf, iPropertyPrimitive, iPropertyId);
    if !cur.is_null() {
        return cur;
    }
    cur = HeapAlloc(
        GetProcessHeap(),
        0,
        core::mem::size_of::<THEME_PROPERTY>() as SIZE_T,
    ) as PTHEME_PROPERTY;
    (*cur).iPrimitiveType = iPropertyPrimitive;
    (*cur).iPropertyId = iPropertyId;
    (*cur).lpValue = lpValue;
    (*cur).dwValueLen = dwValueLen;

    (*cur).origin = PO_GLOBAL;

    (*cur).next = (*tf).metrics;
    (*tf).metrics = cur;
    return cur;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_ParseThemeIni(tf: PTHEME_FILE) {
    static szSysMetrics: [u16; 11] = [
    0x0053u16, 0x0079, 0x0073, 0x004D, 0x0065, 0x0074, 0x0072, 0x0069, 0x0063, 0x0073,
    0x0000,
];
    static szGlobals: [u16; 8] = [0x0067u16, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0073, 0x0000];
    let mut cls: PTHEME_CLASS = core::ptr::null_mut();
    let mut globals: PTHEME_CLASS = core::ptr::null_mut();
    let mut ps: PTHEME_PARTSTATE = core::ptr::null_mut();
    let mut ini: PUXINI_FILE = core::ptr::null_mut();
    let mut szAppName: [WCHAR; (MAX_THEME_APP_NAME as _)] = [0; (MAX_THEME_APP_NAME as _)];
    let mut szClassName: [WCHAR; (MAX_THEME_CLASS_NAME as _)] = [0; (MAX_THEME_CLASS_NAME as _)];
    let mut szPropertyName: [WCHAR; (MAX_THEME_VALUE_NAME as _)] = [0; (MAX_THEME_VALUE_NAME as _)];
    let mut iPartId: core::ffi::c_int = 0;
    let mut iStateId: core::ffi::c_int = 0;
    let mut iPropertyPrimitive: core::ffi::c_int = 0;
    let mut iPropertyId: core::ffi::c_int = 0;
    let mut dwLen: DWORD = 0;
    let mut lpName: LPCWSTR = core::ptr::null();
    let mut dwValueLen: DWORD = 0;
    let mut lpValue: LPCWSTR = core::ptr::null();

    if !(*tf).classes.is_null() {
        return;
    }

    ini = MSSTYLES_GetActiveThemeIni(tf);

    loop {
        lpName = UXINI_GetNextSection(ini, &raw mut dwLen);
        if lpName.is_null() {
            break;
        }
        if CompareStringW(
            LOCALE_SYSTEM_DEFAULT,
            NORM_IGNORECASE,
            lpName,
            dwLen as core::ffi::c_int,
            szSysMetrics.as_ptr(),
            -(1 as core::ffi::c_int),
        ) == (CSTR_EQUAL as i32)
        {
            loop {
                lpName = UXINI_GetNextValue(
                    ini,
                    &raw mut dwLen,
                    &raw mut lpValue,
                    &raw mut dwValueLen,
                );
                if lpName.is_null() {
                    break;
                }
                lstrcpynW(
                    szPropertyName.as_mut_ptr(),
                    lpName,
                    min(
                        dwLen.wrapping_add(1 as DWORD) as usize,
                        core::mem::size_of_val(&szPropertyName)
                            / core::mem::size_of_val(&szPropertyName[0]),
                    ) as core::ffi::c_int,
                );
                if MSSTYLES_LookupProperty(
                    szPropertyName.as_ptr(),
                    &raw mut iPropertyPrimitive,
                    &raw mut iPropertyId,
                ) != 0
                {
                    /* Catch all metrics, including colors */
                    MSSTYLES_AddMetric(
                        tf,
                        iPropertyPrimitive,
                        iPropertyId,
                        lpValue,
                        dwValueLen,
                    );
                } else {
                    TRACE!(
                        b"Unknown system metric %s\n\0".as_ptr() as PCHAR,
                        debugstr_w(szPropertyName.as_ptr()),
                    );
                }
            }
            continue;
        }

        if MSSTYLES_ParseIniSectionName(
            lpName,
            dwLen,
            szAppName.as_mut_ptr(),
            szClassName.as_mut_ptr(),
            &raw mut iPartId,
            &raw mut iStateId,
        ) != 0
        {
            let mut isGlobal: BOOL = FALSE as BOOL;
            if lstrcmpiW(szClassName.as_ptr(), szGlobals.as_ptr()) == 0 {
                isGlobal = TRUE as BOOL;
            }
            cls = MSSTYLES_AddClass(tf, szAppName.as_ptr(), szClassName.as_ptr());
            ps = MSSTYLES_AddPartState(cls, iPartId, iStateId);

            loop {
                lpName = UXINI_GetNextValue(
                    ini,
                    &raw mut dwLen,
                    &raw mut lpValue,
                    &raw mut dwValueLen,
                );
                if lpName.is_null() {
                    break;
                }
                lstrcpynW(
                    szPropertyName.as_mut_ptr(),
                    lpName,
                    min(
                        dwLen.wrapping_add(1 as DWORD) as usize,
                        core::mem::size_of_val(&szPropertyName)
                            / core::mem::size_of_val(&szPropertyName[0]),
                    ) as core::ffi::c_int,
                );
                if MSSTYLES_LookupProperty(
                    szPropertyName.as_ptr(),
                    &raw mut iPropertyPrimitive,
                    &raw mut iPropertyId,
                ) != 0
                {
                    MSSTYLES_AddProperty(
                        ps,
                        iPropertyPrimitive,
                        iPropertyId,
                        lpValue,
                        dwValueLen,
                        isGlobal,
                    );
                } else {
                    TRACE!(
                        b"Unknown property %s\n\0".as_ptr() as PCHAR,
                        debugstr_w(szPropertyName.as_ptr()),
                    );
                }
            }
        }
    }

    /* App/Class combos override values defined by the base class, map these overrides */
    globals = MSSTYLES_FindClass(tf, core::ptr::null(), szGlobals.as_ptr());
    cls = (*tf).classes;
    while !cls.is_null() {
        if (*cls).szAppName[0] != 0 {
            (*cls).overrides =
                MSSTYLES_FindClass(tf, core::ptr::null(), (*cls).szClassName.as_ptr())
                    as *mut _THEME_CLASS;
            if (*cls).overrides.is_null() {
                TRACE!(
                    b"No overrides found for app %s class %s\n\0".as_ptr() as PCHAR,
                    debugstr_w((*cls).szAppName.as_ptr()),
                    debugstr_w((*cls).szClassName.as_ptr()),
                );
            } else {
                (*cls).overrides = globals as *mut _THEME_CLASS;
            }
        } else {
            /* Everything overrides globals..except globals */
            if cls != globals {
                (*cls).overrides = globals as *mut _THEME_CLASS;
            }
        }
        cls = (*cls).next as PTHEME_CLASS;
    }
    UXINI_CloseINI(ini);

    if (*tf).classes.is_null() {
        ERR!(b"Failed to parse theme ini\n\0".as_ptr() as PCHAR);
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_OpenThemeClass(tf: PTHEME_FILE, pszAppName: LPCWSTR, pszClassList: LPCWSTR) -> PTHEME_CLASS {
    let mut cls: PTHEME_CLASS = core::ptr::null_mut();
    let mut defaultCls: PTHEME_CLASS = core::ptr::null_mut();
    let mut szClassName: [WCHAR; (MAX_THEME_CLASS_NAME as _)] = [0; (MAX_THEME_CLASS_NAME as _)];
    let mut start: LPCWSTR = pszClassList;
    let mut end: LPCWSTR = core::ptr::null();
    let mut len: DWORD = 0;

    if (*tf).classes.is_null() {
        return core::ptr::null_mut();
    }

    start = pszClassList;
    loop {
        end = strchrW(start, ';' as WCHAR);
        if end.is_null() {
            break;
        }
        len = end.offset_from(start) as DWORD;
        lstrcpynW(
            szClassName.as_mut_ptr(),
            start,
            min(
                (len + 1) as usize,
                core::mem::size_of_val(&szClassName) / core::mem::size_of_val(&szClassName[0]),
            ) as i32,
        );
        start = end.offset(1 as isize);
        cls = MSSTYLES_FindClass(tf, pszAppName, szClassName.as_ptr());
        if !cls.is_null() {
            break;
        }

        if defaultCls.is_null() {
            defaultCls = MSSTYLES_FindClass(tf, core::ptr::null(), szClassName.as_ptr());
        }
    }
    if cls.is_null() && *start != 0 {
        lstrcpynW(
            szClassName.as_mut_ptr(),
            start,
            (core::mem::size_of_val(&szClassName) / core::mem::size_of_val(&szClassName[0])) as i32,
        );
        cls = MSSTYLES_FindClass(tf, pszAppName, szClassName.as_ptr());

        if defaultCls.is_null() {
            defaultCls = MSSTYLES_FindClass(tf, core::ptr::null(), szClassName.as_ptr());
        }
    }
    if !cls.is_null() {
        (*cls).tf = tf;
        (*(*cls).tf).dwRefCount = (*(*cls).tf).dwRefCount.wrapping_add(1);
    } else if !defaultCls.is_null() {
        cls = defaultCls;
        (*cls).tf = tf;
        (*(*cls).tf).dwRefCount = (*(*cls).tf).dwRefCount.wrapping_add(1);
    }

    cls
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_CloseThemeClass(tc: PTHEME_CLASS) -> HRESULT {
    MSSTYLES_CloseThemeFile((*tc).tf);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_FindProperty(tc: PTHEME_CLASS, mut iPartId: ::core::ffi::c_int, mut iStateId: ::core::ffi::c_int, iPropertyPrimitive: ::core::ffi::c_int, iPropertyId: ::core::ffi::c_int) -> PTHEME_PROPERTY {
    let mut next: PTHEME_CLASS = tc;
    let mut ps: PTHEME_PARTSTATE = core::ptr::null_mut();
    let mut tp: PTHEME_PROPERTY = core::ptr::null_mut();
    while !next.is_null() && {
        ps = MSSTYLES_FindPartState(next, iPartId, iStateId, &raw mut next);
        !ps.is_null()
    } {
        tp = MSSTYLES_PSFindProperty(ps, iPropertyPrimitive, iPropertyId);
        if !tp.is_null() {
            return tp;
        }
    }
    if iStateId != 0 {
        iStateId = 0;
    } else if iPartId != 0 {
        iPartId = 0;
    } else {
        return core::ptr::null_mut();
    }
    tp = MSSTYLES_FindProperty(tc, iPartId, iStateId, iPropertyPrimitive, iPropertyId);
    if !tp.is_null() {
        return tp;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn prepare_alpha(bmp: HBITMAP, hasAlpha: *mut BOOL) -> BOOL {
    let mut dib: DIBSECTION = core::mem::zeroed();
    let mut n: ::core::ffi::c_int;
    let mut p: *mut BYTE;

    *hasAlpha = (FALSE as i32);

    if bmp.is_null()
        || GetObjectW(
            bmp as HANDLE,
            ::core::mem::size_of::<DIBSECTION>() as ::core::ffi::c_int,
            &raw mut dib as LPVOID,
        ) as usize
            != ::core::mem::size_of::<DIBSECTION>() as usize
    {
        return (FALSE) as BOOL;
    }

    if dib.dsBm.bmBitsPixel as ::core::ffi::c_int != 32 {
        return (TRUE) as BOOL;
    }

    p = dib.dsBm.bmBits as *mut BYTE;
    n = (dib.dsBmih.biHeight * dib.dsBmih.biWidth) as ::core::ffi::c_int;
    loop {
        let fresh20 = n;
        n = n - 1;
        if !(fresh20 > 0) {
            break;
        }
        let a: ::core::ffi::c_int =
            *p.add(3 as usize) as ::core::ffi::c_int + 1;
        *p.add(0 as usize) =
            ((*p.add(0 as usize) as ::core::ffi::c_int * a)
                >> 8) as BYTE;
        *p.add(1 as usize) =
            ((*p.add(1 as usize) as ::core::ffi::c_int * a)
                >> 8) as BYTE;
        *p.add(2 as usize) =
            ((*p.add(2 as usize) as ::core::ffi::c_int * a)
                >> 8) as BYTE;
        p = p.add(4 as usize);

        if a != 256 {
            *hasAlpha = (TRUE as i32);
        }
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_LoadBitmap(tc: PTHEME_CLASS, lpFilename: LPCWSTR, hasAlpha: *mut BOOL) -> HBITMAP {
    let mut szFile: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];
    let mut tmp: LPWSTR;
    let mut img: PTHEME_IMAGE;
    lstrcpynW(
        szFile.as_mut_ptr() as LPWSTR,
        lpFilename,
        (core::mem::size_of_val(&szFile) / core::mem::size_of_val(&szFile[0])) as core::ffi::c_int,
    );
    tmp = szFile.as_mut_ptr() as LPWSTR;
    loop {
        if *tmp == '\\' as WCHAR {
            *tmp = '_' as WCHAR;
        }
        if *tmp == '/' as WCHAR {
            *tmp = '_' as WCHAR;
        }
        if *tmp == '.' as WCHAR {
            *tmp = '_' as WCHAR;
        }
        let fresh = tmp;
        tmp = tmp.add(1);
        if *fresh == 0 {
            break;
        }
    }

    /* Try to locate in list of loaded images */
    img = (*(*tc).tf).images;
    while !img.is_null() {
        if lstrcmpiW(
            szFile.as_mut_ptr() as LPCWSTR,
            core::ptr::addr_of_mut!((*img).name) as LPCWSTR,
        ) == 0
        {
            *hasAlpha = (*img).hasAlpha;
            return (*img).image;
        }
        img = (*img).next as PTHEME_IMAGE;
    }

    /* Not found? Load from resources */
    img = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<THEME_IMAGE>()) as SIZE_T,
    ) as PTHEME_IMAGE;

    // msstyles.c: the PNG branch is #ifdef ENABLE_PNG_SUPPORT (set only when DLL_EXPORT_VERSION >= 0x600;
    // the default 0x502 leaves it out), so the BMP path is the only one that compiles here.
    #[cfg(feature = "png_support")]
    let png_loaded = if MSSTYLES_TryLoadPng(
        (*tc).hTheme,
        szFile.as_mut_ptr() as LPWSTR,
        RUSTCONV_WSTR_FD080E3331C9.as_ptr(),
        core::ptr::addr_of_mut!((*img).image),
    ) != 0
    {
        // ...as PNG...
        prepare_png_alpha((*img).image, hasAlpha);
        true
    } else {
        false
    };
    #[cfg(not(feature = "png_support"))]
    let png_loaded = false;
    if !png_loaded {
        // ...or, failing that, as BMP
        (*img).image = LoadImageW(
            (*tc).hTheme as HINSTANCE,
            szFile.as_mut_ptr() as LPCWSTR,
            IMAGE_BITMAP as UINT,
            0 as core::ffi::c_int,
            0 as core::ffi::c_int,
            LR_CREATEDIBSECTION as UINT,
        ) as HBITMAP;
        prepare_alpha((*img).image, hasAlpha);
    }

    (*img).hasAlpha = *hasAlpha;
    /* ...and stow away for later reuse. */
    lstrcpyW(
        core::ptr::addr_of_mut!((*img).name) as LPWSTR,
        szFile.as_mut_ptr() as LPCWSTR,
    );
    (*img).next = (*(*tc).tf).images;
    (*(*tc).tf).images = img;

    return (*img).image;
}
unsafe extern "C" fn MSSTYLES_GetNextInteger(
    lpStringStart: LPCWSTR,
    lpStringEnd: LPCWSTR,
    lpValEnd: *mut LPCWSTR,
    value: *mut ::core::ffi::c_int,
) -> BOOL {
    let mut cur: LPCWSTR = lpStringStart;
    let mut total: ::core::ffi::c_int = 0;
    let mut gotNeg: BOOL = (FALSE) as BOOL;
    while cur < lpStringEnd
        && (((*cur as ::core::ffi::c_int) < '0' as ::core::ffi::c_int
            || *cur as ::core::ffi::c_int > '9' as ::core::ffi::c_int)
            && *cur as ::core::ffi::c_int != '-' as ::core::ffi::c_int)
    {
        cur = cur.offset(1);
    }
    if cur >= lpStringEnd {
        return (FALSE) as BOOL;
    }
    if *cur as ::core::ffi::c_int == '-' as ::core::ffi::c_int {
        cur = cur.offset(1);
        gotNeg = (TRUE) as BOOL;
    }
    while cur < lpStringEnd
        && (*cur as ::core::ffi::c_int >= '0' as ::core::ffi::c_int
            && *cur as ::core::ffi::c_int <= '9' as ::core::ffi::c_int)
    {
        total = total * 10
            + (*cur as ::core::ffi::c_int - '0' as ::core::ffi::c_int);
        cur = cur.offset(1);
    }
    if gotNeg != 0 {
        total = -total;
    }
    *value = total;
    if !lpValEnd.is_null() {
        *lpValEnd = cur;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn MSSTYLES_GetNextToken(lpStringStart: LPCWSTR, lpStringEnd: LPCWSTR, lpValEnd: *mut LPCWSTR, lpBuff: LPWSTR, buffSize: DWORD) -> BOOL {
    let mut cur: LPCWSTR = lpStringStart;
    let mut start: LPCWSTR;
    let mut end: LPCWSTR;

    while cur < lpStringEnd && (isspace(*cur as i32) != 0 || *cur == ',' as WCHAR) {
        cur = cur.offset(1);
    }
    if cur >= lpStringEnd {
        return (FALSE) as BOOL;
    }
    start = cur;
    while cur < lpStringEnd && *cur != '\n' as WCHAR && *cur != ',' as WCHAR {
        cur = cur.offset(1);
    }
    end = cur;
    while isspace(*end.offset(-(1)) as i32) != 0 {
        end = end.offset(-1);
    }

    lstrcpynW(lpBuff, start, min(buffSize as isize, end.offset_from(start) + 1) as i32);

    if !lpValEnd.is_null() {
        *lpValEnd = cur;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyBool(tp: PTHEME_PROPERTY, pfVal: *mut BOOL) -> HRESULT {
    *pfVal = FALSE as BOOL;
    if *(*tp).lpValue as core::ffi::c_int == 't' as core::ffi::c_int
        || *(*tp).lpValue as core::ffi::c_int == 'T' as core::ffi::c_int
    {
        *pfVal = TRUE as BOOL;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyColor(tp: PTHEME_PROPERTY, pColor: *mut COLORREF) -> HRESULT {
    let mut lpEnd: LPCWSTR = core::ptr::null_mut();
    let mut lpCur: LPCWSTR = core::ptr::null_mut();
    let mut red: core::ffi::c_int = 0;
    let mut green: core::ffi::c_int = 0;
    let mut blue: core::ffi::c_int = 0;

    lpCur = (*tp).lpValue;
    lpEnd = (*tp).lpValue.offset((*tp).dwValueLen as isize);

    if MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!(red)) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    if MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!(green)) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    if MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!(blue)) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    *pColor = RGB!(red as BYTE, green as BYTE, blue as BYTE);
    return S_OK;
}
unsafe extern "C" fn MSSTYLES_GetFont(
    mut lpCur: LPCWSTR,
    mut lpEnd: LPCWSTR,
    mut lpValEnd: *mut LPCWSTR,
    mut pFont: *mut LOGFONTW,
) -> HRESULT {
    static mut szBold: [u16; 5] = [0x0062u16, 0x006F, 0x006C, 0x0064, 0x0000];
    static mut szItalic: [u16; 7] = [0x0069u16, 0x0074, 0x0061, 0x006C, 0x0069, 0x0063, 0x0000];
    static mut szUnderline: [u16; 10] = [0x0075u16, 0x006E, 0x0064, 0x0065, 0x0072, 0x006C, 0x0069, 0x006E, 0x0065, 0x0000];
    static mut szStrikeOut: [u16; 10] = [0x0073u16, 0x0074, 0x0072, 0x0069, 0x006B, 0x0065, 0x006F, 0x0075, 0x0074, 0x0000];
    let mut pointSize: ::core::ffi::c_int = 0;
    let mut attr: [WCHAR; 32] = [0 as WCHAR; 32];

    if MSSTYLES_GetNextToken(
        lpCur,
        lpEnd,
        &raw mut lpCur,
        (*pFont).lfFaceName.as_mut_ptr(),
        LF_FACESIZE,
    ) == 0
    {
        *lpValEnd = lpCur;
        return E_PROP_ID_UNSUPPORTED;
    }
    if MSSTYLES_GetNextInteger(lpCur, lpEnd, &raw mut lpCur, &raw mut pointSize) == 0 {
        *lpValEnd = lpCur;
        return E_PROP_ID_UNSUPPORTED;
    }
    if pointSize > 0 {
        let mut hdc: HDC = GetDC(core::ptr::null_mut());
        pointSize = -MulDiv(
            pointSize,
            GetDeviceCaps(hdc, (LOGPIXELSY as i32)),
            72,
        );
        ReleaseDC(core::ptr::null_mut(), hdc);
    }

    (*pFont).lfHeight = pointSize as LONG;
    (*pFont).lfWeight = FW_REGULAR as LONG;
    (*pFont).lfCharSet = DEFAULT_CHARSET as BYTE;
    while MSSTYLES_GetNextToken(
        lpCur,
        lpEnd,
        &raw mut lpCur,
        attr.as_mut_ptr(),
        (::core::mem::size_of_val(&attr) / ::core::mem::size_of_val(&attr[0]))
            as DWORD,
    ) != 0
    {
        if lstrcmpiW(&raw const szBold as LPCWSTR, attr.as_ptr()) == 0 {
            (*pFont).lfWeight = FW_BOLD as LONG;
        } else if lstrcmpiW(&raw const szItalic as LPCWSTR, attr.as_ptr()) == 0 {
            (*pFont).lfItalic = TRUE as BYTE;
        } else if lstrcmpiW(&raw const szUnderline as LPCWSTR, attr.as_ptr()) == 0 {
            (*pFont).lfUnderline = TRUE as BYTE;
        } else if lstrcmpiW(&raw const szStrikeOut as LPCWSTR, attr.as_ptr()) == 0 {
            (*pFont).lfStrikeOut = TRUE as BYTE;
        }
    }
    *lpValEnd = lpCur;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyFont(tp: PTHEME_PROPERTY, hdc: HDC, pFont: *mut LOGFONTW) -> HRESULT {
    let mut lpCur: LPCWSTR = (*tp).lpValue;
    let mut lpEnd: LPCWSTR = (*tp).lpValue.offset((*tp).dwValueLen as isize);
    let mut hr: HRESULT;

    ZeroMemory!(pFont as *mut core::ffi::c_void, core::mem::size_of::<LOGFONTW>() as usize);
    hr = MSSTYLES_GetFont(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), pFont);

    hr
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyInt(tp: PTHEME_PROPERTY, piVal: *mut ::core::ffi::c_int) -> HRESULT {
    if MSSTYLES_GetNextInteger(
        (*tp).lpValue,
        (*tp).lpValue.offset((*tp).dwValueLen as isize),
        core::ptr::null_mut::<LPCWSTR>(),
        piVal,
    ) == 0
    {
        return E_PROP_ID_UNSUPPORTED;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyIntList(tp: PTHEME_PROPERTY, pIntList: *mut INTLIST) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut lpCur: LPCWSTR = (*tp).lpValue;
    let lpEnd: LPCWSTR = (*tp).lpValue.offset((*tp).dwValueLen as isize);
    i = 0;
    while ((i) as u32) < (MAX_INTLIST_COUNT as DWORD) {
        if MSSTYLES_GetNextInteger(
            lpCur,
            lpEnd,
            core::ptr::addr_of_mut!(lpCur),
            (core::ptr::addr_of_mut!((*pIntList).iValues) as *mut ::core::ffi::c_int).offset(i as isize),
        ) == 0
        {
            break;
        }
        i += 1;
    }
    (*pIntList).iValueCount = i;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyPosition(tp: PTHEME_PROPERTY, pPoint: *mut POINT) -> HRESULT {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut lpCur: LPCWSTR = (*tp).lpValue;
    let lpEnd: LPCWSTR = (*tp).lpValue.add((*tp).dwValueLen as usize);

    if MSSTYLES_GetNextInteger(lpCur, lpEnd, &mut lpCur, &mut x) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    if MSSTYLES_GetNextInteger(lpCur, lpEnd, &mut lpCur, &mut y) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    (*pPoint).x = x as LONG;
    (*pPoint).y = y as LONG;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyString(tp: PTHEME_PROPERTY, pszBuff: LPWSTR, cchMaxBuffChars: ::core::ffi::c_int) -> HRESULT {
    lstrcpynW(pszBuff, (*tp).lpValue, min((*tp).dwValueLen.wrapping_add(1 as DWORD), cchMaxBuffChars as DWORD) as core::ffi::c_int);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyRect(tp: PTHEME_PROPERTY, pRect: *mut RECT) -> HRESULT {
    let mut lpCur: LPCWSTR = (*tp).lpValue;
    let mut lpEnd: LPCWSTR = (*tp).lpValue.offset((*tp).dwValueLen as isize);

    MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!((*pRect).left));
    MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!((*pRect).top));
    MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!((*pRect).right));
    if MSSTYLES_GetNextInteger(lpCur, lpEnd, core::ptr::addr_of_mut!(lpCur), core::ptr::addr_of_mut!((*pRect).bottom)) == 0 {
        return E_PROP_ID_UNSUPPORTED;
    }
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn MSSTYLES_GetPropertyMargins(tp: PTHEME_PROPERTY, prc: *mut RECT, pMargins: *mut MARGINS) -> HRESULT {
    let mut lpCur: LPCWSTR = (*tp).lpValue;
    let mut lpEnd: LPCWSTR = (*tp).lpValue.add((*tp).dwValueLen as usize);

    MSSTYLES_GetNextInteger(
        lpCur,
        lpEnd,
        core::ptr::addr_of_mut!(lpCur),
        core::ptr::addr_of_mut!((*pMargins).cxLeftWidth),
    );
    MSSTYLES_GetNextInteger(
        lpCur,
        lpEnd,
        core::ptr::addr_of_mut!(lpCur),
        core::ptr::addr_of_mut!((*pMargins).cxRightWidth),
    );
    MSSTYLES_GetNextInteger(
        lpCur,
        lpEnd,
        core::ptr::addr_of_mut!(lpCur),
        core::ptr::addr_of_mut!((*pMargins).cyTopHeight),
    );
    if MSSTYLES_GetNextInteger(
        lpCur,
        lpEnd,
        core::ptr::addr_of_mut!(lpCur),
        core::ptr::addr_of_mut!((*pMargins).cyBottomHeight),
    ) == 0
    {
        return E_PROP_ID_UNSUPPORTED;
    }
    S_OK
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 msstyles theme format
//  *
//  * Copyright (C) 2003 Kevin Koltzau
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "uxthemep.h"
//
// #include <wine/unicode.h>
//
// /***********************************************************************
//  * Defines and global variables
//  */
//
// extern int alphaBlendMode;
//
// #define MSSTYLES_VERSION 0x0003
//
// static const WCHAR szThemesIniResource[] = {
//     't','h','e','m','e','s','_','i','n','i','\0'
// };
//
// /***********************************************************************/
//
// /**********************************************************************
//  *      MSSTYLES_OpenThemeFile
//  *
//  * Load and validate a theme
//  *
//  * PARAMS
//  *     lpThemeFile         Path to theme file to load
//  *     pszColorName        Color name wanted, can be NULL
//  *     pszSizeName         Size name wanted, can be NULL
//  *
//  * NOTES
//  * If pszColorName or pszSizeName are NULL, the default color/size will be used.
//  * If one/both are provided, they are validated against valid color/sizes and if
//  * a match is not found, the function fails.
//  */
// HRESULT MSSTYLES_OpenThemeFile(LPCWSTR lpThemeFile, LPCWSTR pszColorName, LPCWSTR pszSizeName, PTHEME_FILE *tf)
// {
//     HMODULE hTheme;
//     HRSRC hrsc;
//     HRESULT hr = S_OK;
//     static const WCHAR szPackThemVersionResource[] = {
//         'P','A','C','K','T','H','E','M','_','V','E','R','S','I','O','N', '\0'
//     };
//     static const WCHAR szColorNamesResource[] = {
//         'C','O','L','O','R','N','A','M','E','S','\0'
//     };
//     static const WCHAR szSizeNamesResource[] = {
//         'S','I','Z','E','N','A','M','E','S','\0'
//     };
//
//     WORD version;
//     DWORD versize;
//     LPWSTR pszColors;
//     LPWSTR pszSelectedColor = NULL;
//     LPWSTR pszSizes;
//     LPWSTR pszSelectedSize = NULL;
//     LPWSTR tmp;
//
//     TRACE("Opening %s\n", debugstr_w(lpThemeFile));
//
//     hTheme = LoadLibraryExW(lpThemeFile, NULL, LOAD_LIBRARY_AS_DATAFILE);
//
//     /* Validate that this is really a theme */
//     if(!hTheme) {
//         hr = HRESULT_FROM_WIN32(GetLastError());
//         goto invalid_theme;
//     }
//     if(!(hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW(1), szPackThemVersionResource))) {
//         TRACE("No version resource found\n");
//         hr = HRESULT_FROM_WIN32(ERROR_BAD_FORMAT);
//         goto invalid_theme;
//     }
//     if((versize = SizeofResource(hTheme, hrsc)) != 2)
//     {
//         TRACE("Version resource found, but wrong size: %d\n", versize);
//         hr = HRESULT_FROM_WIN32(ERROR_BAD_FORMAT);
//         goto invalid_theme;
//     }
//     version = *(WORD*)LoadResource(hTheme, hrsc);
//     if(version != MSSTYLES_VERSION)
//     {
//         TRACE("Version of theme file is unsupported: 0x%04x\n", version);
//         hr = HRESULT_FROM_WIN32(ERROR_BAD_FORMAT);
//         goto invalid_theme;
//     }
//
//     if(!(hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW(1), szColorNamesResource))) {
//         TRACE("Color names resource not found\n");
//         hr = HRESULT_FROM_WIN32(ERROR_BAD_FORMAT);
//         goto invalid_theme;
//     }
//     pszColors = LoadResource(hTheme, hrsc);
//
//     if(!(hrsc = FindResourceW(hTheme, MAKEINTRESOURCEW(1), szSizeNamesResource))) {
//         TRACE("Size names resource not found\n");
//         hr = HRESULT_FROM_WIN32(ERROR_BAD_FORMAT);
//         goto invalid_theme;
//     }
//     pszSizes = LoadResource(hTheme, hrsc);
//
//     /* Validate requested color against what's available from the theme */
//     if(pszColorName) {
//         tmp = pszColors;
//         while(*tmp) {
//             if(!lstrcmpiW(pszColorName, tmp)) {
//                 pszSelectedColor = tmp;
//                 break;
//             }
//             tmp += lstrlenW(tmp)+1;
//         }
//     }
//     else
//         pszSelectedColor = pszColors; /* Use the default color */
//
//     /* Validate requested size against what's available from the theme */
//     if(pszSizeName) {
//         tmp = pszSizes;
//         while(*tmp) {
//             if(!lstrcmpiW(pszSizeName, tmp)) {
//                 pszSelectedSize = tmp;
//                 break;
//             }
//             tmp += lstrlenW(tmp)+1;
//         }
//     }
//     else
//         pszSelectedSize = pszSizes; /* Use the default size */
//
//     if(!pszSelectedColor || !pszSelectedSize) {
//         TRACE("Requested color/size (%s/%s) not found in theme\n",
//               debugstr_w(pszColorName), debugstr_w(pszSizeName));
//         hr = E_PROP_ID_UNSUPPORTED;
//         goto invalid_theme;
//     }
//
//     *tf = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(THEME_FILE));
//     (*tf)->hTheme = hTheme;
//
//     GetFullPathNameW(lpThemeFile, MAX_PATH, (*tf)->szThemeFile, NULL);
//
//     (*tf)->pszAvailColors = pszColors;
//     (*tf)->pszAvailSizes = pszSizes;
//     (*tf)->pszSelectedColor = pszSelectedColor;
//     (*tf)->pszSelectedSize = pszSelectedSize;
//     (*tf)->dwRefCount = 1;
//
//     TRACE("Theme %p refcount: %d\n", *tf, (*tf)->dwRefCount);
//
//     return S_OK;
//
// invalid_theme:
//     if(hTheme) FreeLibrary(hTheme);
//     return hr;
// }
//
// /***********************************************************************
//  *      MSSTYLES_CloseThemeFile
//  *
//  * Close theme file and free resources
//  */
// void MSSTYLES_CloseThemeFile(PTHEME_FILE tf)
// {
//     if(tf) {
//
//         tf->dwRefCount--;
//         TRACE("Theme %p refcount: %d\n", tf, tf->dwRefCount);
//
//         if(!tf->dwRefCount) {
//             if(tf->hTheme) FreeLibrary(tf->hTheme);
//             if(tf->classes) {
//                 while(tf->classes) {
//                     PTHEME_CLASS pcls = tf->classes;
//                     tf->classes = pcls->next;
//                     while(pcls->partstate) {
//                         PTHEME_PARTSTATE ps = pcls->partstate;
//
//                         while(ps->properties) {
//                             PTHEME_PROPERTY prop = ps->properties;
//                             ps->properties = prop->next;
//                             HeapFree(GetProcessHeap(), 0, prop);
//                         }
//
//                         pcls->partstate = ps->next;
//                         HeapFree(GetProcessHeap(), 0, ps);
//                     }
//                     HeapFree(GetProcessHeap(), 0, pcls);
//                 }
//             }
//             while (tf->images)
//             {
//                 PTHEME_IMAGE img = tf->images;
//                 tf->images = img->next;
//                 DeleteObject (img->image);
//                 HeapFree (GetProcessHeap(), 0, img);
//             }
//             HeapFree(GetProcessHeap(), 0, tf);
//         }
//     }
// }
//
// /***********************************************************************
//  *      MSSTYLES_ReferenceTheme
//  *
//  * Increase the reference count of the theme file
//  */
// HRESULT MSSTYLES_ReferenceTheme(PTHEME_FILE tf)
// {
//     tf->dwRefCount++;
//     TRACE("Theme %p refcount: %d\n", tf, tf->dwRefCount);
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetThemeIni
//  *
//  * Retrieves themes.ini from a theme
//  */
// PUXINI_FILE MSSTYLES_GetThemeIni(PTHEME_FILE tf)
// {
//     return UXINI_LoadINI(tf->hTheme, szThemesIniResource);
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetActiveThemeIni
//  *
//  * Retrieve the ini file for the selected color/style
//  */
// static PUXINI_FILE MSSTYLES_GetActiveThemeIni(PTHEME_FILE tf)
// {
//     static const WCHAR szFileResNamesResource[] = {
//         'F','I','L','E','R','E','S','N','A','M','E','S','\0'
//     };
//     DWORD dwColorCount = 0;
//     DWORD dwSizeCount = 0;
//     DWORD dwColorNum = 0;
//     DWORD dwSizeNum = 0;
//     DWORD i;
//     DWORD dwResourceIndex;
//     LPWSTR tmp;
//     HRSRC hrsc;
//
//     /* Count the number of available colors & styles, and determine the index number
//        of the color/style we are interested in
//     */
//     tmp = tf->pszAvailColors;
//     while(*tmp) {
//         if(!lstrcmpiW(tf->pszSelectedColor, tmp))
//             dwColorNum = dwColorCount;
//         tmp += lstrlenW(tmp)+1;
//         dwColorCount++;
//     }
//     tmp = tf->pszAvailSizes;
//     while(*tmp) {
//         if(!lstrcmpiW(tf->pszSelectedSize, tmp))
//             dwSizeNum = dwSizeCount;
//         tmp += lstrlenW(tmp)+1;
//         dwSizeCount++;
//     }
//
//     if(!(hrsc = FindResourceW(tf->hTheme, MAKEINTRESOURCEW(1), szFileResNamesResource))) {
//         TRACE("FILERESNAMES map not found\n");
//         return NULL;
//     }
//     tmp = LoadResource(tf->hTheme, hrsc);
//     dwResourceIndex = (dwSizeCount * dwColorNum) + dwSizeNum;
//     for(i=0; i < dwResourceIndex; i++) {
//         tmp += lstrlenW(tmp)+1;
//     }
//     return UXINI_LoadINI(tf->hTheme, tmp);
// }
//
//
// /***********************************************************************
//  *      MSSTYLES_ParseIniSectionName
//  *
//  * Parse an ini section name into its component parts
//  * Valid formats are:
//  * [classname]
//  * [classname(state)]
//  * [classname.part]
//  * [classname.part(state)]
//  * [application::classname]
//  * [application::classname(state)]
//  * [application::classname.part]
//  * [application::classname.part(state)]
//  *
//  * PARAMS
//  *     lpSection           Section name
//  *     dwLen               Length of section name
//  *     szAppName           Location to store application name
//  *     szClassName         Location to store class name
//  *     iPartId             Location to store part id
//  *     iStateId            Location to store state id
//  */
// static BOOL MSSTYLES_ParseIniSectionName(LPCWSTR lpSection, DWORD dwLen, LPWSTR szAppName, LPWSTR szClassName, int *iPartId, int *iStateId)
// {
//     WCHAR sec[255];
//     WCHAR part[60] = {'\0'};
//     WCHAR state[60] = {'\0'};
//     LPWSTR tmp;
//     LPWSTR comp;
//     lstrcpynW(sec, lpSection, min(dwLen+1, sizeof(sec)/sizeof(sec[0])));
//
//     *szAppName = 0;
//     *szClassName = 0;
//     *iPartId = 0;
//     *iStateId = 0;
//     comp = sec;
//     /* Get the application name */
//     tmp = strchrW(comp, ':');
//     if(tmp) {
//         *tmp++ = 0;
//         tmp++;
//         lstrcpynW(szAppName, comp, MAX_THEME_APP_NAME);
//         comp = tmp;
//     }
//
//     tmp = strchrW(comp, '.');
//     if(tmp) {
//         *tmp++ = 0;
//         lstrcpynW(szClassName, comp, MAX_THEME_CLASS_NAME);
//         comp = tmp;
//         /* now get the part & state */
//         tmp = strchrW(comp, '(');
//         if(tmp) {
//             *tmp++ = 0;
//             lstrcpynW(part, comp, sizeof(part)/sizeof(part[0]));
//             comp = tmp;
//             /* now get the state */
//             tmp = strchrW(comp, ')');
//             if (!tmp)
//                 return FALSE;
//             *tmp = 0;
//             lstrcpynW(state, comp, sizeof(state)/sizeof(state[0]));
//         }
//         else {
//             lstrcpynW(part, comp, sizeof(part)/sizeof(part[0]));
//         }
//     }
//     else {
//         tmp = strchrW(comp, '(');
//         if(tmp) {
//             *tmp++ = 0;
//             lstrcpynW(szClassName, comp, MAX_THEME_CLASS_NAME);
//             comp = tmp;
//             /* now get the state */
//             tmp = strchrW(comp, ')');
//             if (!tmp)
//                 return FALSE;
//             *tmp = 0;
//             lstrcpynW(state, comp, sizeof(state)/sizeof(state[0]));
//         }
//         else {
//             lstrcpynW(szClassName, comp, MAX_THEME_CLASS_NAME);
//         }
//     }
//     if(!*szClassName) return FALSE;
//     return MSSTYLES_LookupPartState(szClassName, part[0]?part:NULL, state[0]?state:NULL, iPartId, iStateId);
// }
//
// /***********************************************************************
//  *      MSSTYLES_FindClass
//  *
//  * Find a class
//  *
//  * PARAMS
//  *     tf                  Theme file
//  *     pszAppName          App name to find
//  *     pszClassName        Class name to find
//  *
//  * RETURNS
//  *  The class found, or NULL
//  */
// static PTHEME_CLASS MSSTYLES_FindClass(PTHEME_FILE tf, LPCWSTR pszAppName, LPCWSTR pszClassName)
// {
//     PTHEME_CLASS cur = tf->classes;
//     while(cur) {
//         if(!pszAppName) {
//             if(!*cur->szAppName && !lstrcmpiW(pszClassName, cur->szClassName))
//                 return cur;
//         }
//         else {
//             if(!lstrcmpiW(pszAppName, cur->szAppName) && !lstrcmpiW(pszClassName, cur->szClassName))
//                 return cur;
//         }
//         cur = cur->next;
//     }
//     return NULL;
// }
//
// /***********************************************************************
//  *      MSSTYLES_AddClass
//  *
//  * Add a class to a theme file
//  *
//  * PARAMS
//  *     tf                  Theme file
//  *     pszAppName          App name to add
//  *     pszClassName        Class name to add
//  *
//  * RETURNS
//  *  The class added, or a class previously added with the same name
//  */
// static PTHEME_CLASS MSSTYLES_AddClass(PTHEME_FILE tf, LPCWSTR pszAppName, LPCWSTR pszClassName)
// {
//     PTHEME_CLASS cur = MSSTYLES_FindClass(tf, pszAppName, pszClassName);
//     if(cur) return cur;
//
//     cur = HeapAlloc(GetProcessHeap(), 0, sizeof(THEME_CLASS));
//     cur->hTheme = tf->hTheme;
//     lstrcpyW(cur->szAppName, pszAppName);
//     lstrcpyW(cur->szClassName, pszClassName);
//     cur->next = tf->classes;
//     cur->partstate = NULL;
//     cur->overrides = NULL;
//     tf->classes = cur;
//     return cur;
// }
//
// /***********************************************************************
//  *      MSSTYLES_FindPartState
//  *
//  * Find a part/state
//  *
//  * PARAMS
//  *     tc                  Class to search
//  *     iPartId             Part ID to find
//  *     iStateId            State ID to find
//  *     tcNext              Receives the next class in the override chain
//  *
//  * RETURNS
//  *  The part/state found, or NULL
//  */
// PTHEME_PARTSTATE MSSTYLES_FindPartState(PTHEME_CLASS tc, int iPartId, int iStateId, PTHEME_CLASS *tcNext)
// {
//     PTHEME_PARTSTATE cur = tc->partstate;
//     while(cur) {
//         if(cur->iPartId == iPartId && cur->iStateId == iStateId) {
//             if(tcNext) *tcNext = tc->overrides;
//             return cur;
//         }
//         cur = cur->next;
//     }
//     if(tc->overrides) return MSSTYLES_FindPartState(tc->overrides, iPartId, iStateId, tcNext);
//     return NULL;
// }
//
// /***********************************************************************
//  *      MSSTYLES_AddPartState
//  *
//  * Add a part/state to a class
//  *
//  * PARAMS
//  *     tc                  Theme class
//  *     iPartId             Part ID to add
//  *     iStateId            State ID to add
//  *
//  * RETURNS
//  *  The part/state added, or a part/state previously added with the same IDs
//  */
// static PTHEME_PARTSTATE MSSTYLES_AddPartState(PTHEME_CLASS tc, int iPartId, int iStateId)
// {
//     PTHEME_PARTSTATE cur = MSSTYLES_FindPartState(tc, iPartId, iStateId, NULL);
//     if(cur) return cur;
//
//     cur = HeapAlloc(GetProcessHeap(), 0, sizeof(THEME_PARTSTATE));
//     cur->iPartId = iPartId;
//     cur->iStateId = iStateId;
//     cur->properties = NULL;
//     cur->next = tc->partstate;
//     tc->partstate = cur;
//     return cur;
// }
//
// /***********************************************************************
//  *      MSSTYLES_LFindProperty
//  *
//  * Find a property within a property list
//  *
//  * PARAMS
//  *     tp                  property list to scan
//  *     iPropertyPrimitive  Type of value expected
//  *     iPropertyId         ID of the required value
//  *
//  * RETURNS
//  *  The property found, or NULL
//  */
// static PTHEME_PROPERTY MSSTYLES_LFindProperty(PTHEME_PROPERTY tp, int iPropertyPrimitive, int iPropertyId)
// {
//     PTHEME_PROPERTY cur = tp;
//     while(cur) {
//         if(cur->iPropertyId == iPropertyId) {
//             if(cur->iPrimitiveType == iPropertyPrimitive) {
//                 return cur;
//             }
//             else {
//                 if(!iPropertyPrimitive)
//                     return cur;
//                 return NULL;
//             }
//         }
//         cur = cur->next;
//     }
//     return NULL;
// }
//
// /***********************************************************************
//  *      MSSTYLES_PSFindProperty
//  *
//  * Find a value within a part/state
//  *
//  * PARAMS
//  *     ps                  Part/state to search
//  *     iPropertyPrimitive  Type of value expected
//  *     iPropertyId         ID of the required value
//  *
//  * RETURNS
//  *  The property found, or NULL
//  */
// static inline PTHEME_PROPERTY MSSTYLES_PSFindProperty(PTHEME_PARTSTATE ps, int iPropertyPrimitive, int iPropertyId)
// {
//     return MSSTYLES_LFindProperty(ps->properties, iPropertyPrimitive, iPropertyId);
// }
//
// /***********************************************************************
//  *      MSSTYLES_FindMetric
//  *
//  * Find a metric property for a theme file
//  *
//  * PARAMS
//  *     tf                  Theme file
//  *     iPropertyPrimitive  Type of value expected
//  *     iPropertyId         ID of the required value
//  *
//  * RETURNS
//  *  The property found, or NULL
//  */
// PTHEME_PROPERTY MSSTYLES_FindMetric(PTHEME_FILE tf, int iPropertyPrimitive, int iPropertyId)
// {
//     return MSSTYLES_LFindProperty(tf->metrics, iPropertyPrimitive, iPropertyId);
// }
//
// /***********************************************************************
//  *      MSSTYLES_AddProperty
//  *
//  * Add a property to a part/state
//  *
//  * PARAMS
//  *     ps                  Part/state
//  *     iPropertyPrimitive  Primitive type of the property
//  *     iPropertyId         ID of the property
//  *     lpValue             Raw value (non-NULL terminated)
//  *     dwValueLen          Length of the value
//  *
//  * RETURNS
//  *  The property added, or a property previously added with the same IDs
//  */
// static PTHEME_PROPERTY MSSTYLES_AddProperty(PTHEME_PARTSTATE ps, int iPropertyPrimitive, int iPropertyId, LPCWSTR lpValue, DWORD dwValueLen, BOOL isGlobal)
// {
//     PTHEME_PROPERTY cur = MSSTYLES_PSFindProperty(ps, iPropertyPrimitive, iPropertyId);
//     /* Should duplicate properties overwrite the original, or be ignored? */
//     if(cur) return cur;
//
//     cur = HeapAlloc(GetProcessHeap(), 0, sizeof(THEME_PROPERTY));
//     cur->iPrimitiveType = iPropertyPrimitive;
//     cur->iPropertyId = iPropertyId;
//     cur->lpValue = lpValue;
//     cur->dwValueLen = dwValueLen;
//
//     if(ps->iStateId)
//         cur->origin = PO_STATE;
//     else if(ps->iPartId)
//         cur->origin = PO_PART;
//     else if(isGlobal)
//         cur->origin = PO_GLOBAL;
//     else
//         cur->origin = PO_CLASS;
//
//     cur->next = ps->properties;
//     ps->properties = cur;
//     return cur;
// }
//
// /***********************************************************************
//  *      MSSTYLES_AddMetric
//  *
//  * Add a property to a part/state
//  *
//  * PARAMS
//  *     tf                  Theme file
//  *     iPropertyPrimitive  Primitive type of the property
//  *     iPropertyId         ID of the property
//  *     lpValue             Raw value (non-NULL terminated)
//  *     dwValueLen          Length of the value
//  *
//  * RETURNS
//  *  The property added, or a property previously added with the same IDs
//  */
// static PTHEME_PROPERTY MSSTYLES_AddMetric(PTHEME_FILE tf, int iPropertyPrimitive, int iPropertyId, LPCWSTR lpValue, DWORD dwValueLen)
// {
//     PTHEME_PROPERTY cur = MSSTYLES_FindMetric(tf, iPropertyPrimitive, iPropertyId);
//     /* Should duplicate properties overwrite the original, or be ignored? */
//     if(cur) return cur;
//
//     cur = HeapAlloc(GetProcessHeap(), 0, sizeof(THEME_PROPERTY));
//     cur->iPrimitiveType = iPropertyPrimitive;
//     cur->iPropertyId = iPropertyId;
//     cur->lpValue = lpValue;
//     cur->dwValueLen = dwValueLen;
//
//     cur->origin = PO_GLOBAL;
//
//     cur->next = tf->metrics;
//     tf->metrics = cur;
//     return cur;
// }
//
// /***********************************************************************
//  *      MSSTYLES_ParseThemeIni
//  *
//  * Parse the theme ini for the selected color/style
//  *
//  * PARAMS
//  *     tf                  Theme to parse
//  */
// void MSSTYLES_ParseThemeIni(PTHEME_FILE tf)
// {
//     static const WCHAR szSysMetrics[] = {'S','y','s','M','e','t','r','i','c','s','\0'};
//     static const WCHAR szGlobals[] = {'g','l','o','b','a','l','s','\0'};
//     PTHEME_CLASS cls;
//     PTHEME_CLASS globals;
//     PTHEME_PARTSTATE ps;
//     PUXINI_FILE ini;
//     WCHAR szAppName[MAX_THEME_APP_NAME];
//     WCHAR szClassName[MAX_THEME_CLASS_NAME];
//     WCHAR szPropertyName[MAX_THEME_VALUE_NAME];
//     int iPartId;
//     int iStateId;
//     int iPropertyPrimitive;
//     int iPropertyId;
//     DWORD dwLen;
//     LPCWSTR lpName;
//     DWORD dwValueLen;
//     LPCWSTR lpValue;
//
//     if(tf->classes)
//         return;
//
//     ini = MSSTYLES_GetActiveThemeIni(tf);
//
//     while((lpName=UXINI_GetNextSection(ini, &dwLen)))
//     {
//         if(CompareStringW(LOCALE_SYSTEM_DEFAULT, NORM_IGNORECASE, lpName, dwLen, szSysMetrics, -1) == CSTR_EQUAL)
//         {
//             while((lpName=UXINI_GetNextValue(ini, &dwLen, &lpValue, &dwValueLen)))
//             {
//                 lstrcpynW(szPropertyName, lpName, min(dwLen+1, sizeof(szPropertyName)/sizeof(szPropertyName[0])));
//                 if(MSSTYLES_LookupProperty(szPropertyName, &iPropertyPrimitive, &iPropertyId))
//                 {
//                    /* Catch all metrics, including colors */
//                    MSSTYLES_AddMetric(tf, iPropertyPrimitive, iPropertyId, lpValue, dwValueLen);
//                 }
//                 else
//                 {
//                     TRACE("Unknown system metric %s\n", debugstr_w(szPropertyName));
//                 }
//             }
//             continue;
//         }
//
//         if(MSSTYLES_ParseIniSectionName(lpName, dwLen, szAppName, szClassName, &iPartId, &iStateId))
//         {
//             BOOL isGlobal = FALSE;
//             if(!lstrcmpiW(szClassName, szGlobals))
//             {
//                 isGlobal = TRUE;
//             }
//             cls = MSSTYLES_AddClass(tf, szAppName, szClassName);
//             ps = MSSTYLES_AddPartState(cls, iPartId, iStateId);
//
//             while((lpName=UXINI_GetNextValue(ini, &dwLen, &lpValue, &dwValueLen)))
//             {
//                 lstrcpynW(szPropertyName, lpName, min(dwLen+1, sizeof(szPropertyName)/sizeof(szPropertyName[0])));
//                 if(MSSTYLES_LookupProperty(szPropertyName, &iPropertyPrimitive, &iPropertyId))
//                 {
//                     MSSTYLES_AddProperty(ps, iPropertyPrimitive, iPropertyId, lpValue, dwValueLen, isGlobal);
//                 }
//                 else
//                 {
//                     TRACE("Unknown property %s\n", debugstr_w(szPropertyName));
//                 }
//             }
//         }
//     }
//
//     /* App/Class combos override values defined by the base class, map these overrides */
//     globals = MSSTYLES_FindClass(tf, NULL, szGlobals);
//     cls = tf->classes;
//     while(cls)
//     {
//         if(*cls->szAppName)
//         {
//             cls->overrides = MSSTYLES_FindClass(tf, NULL, cls->szClassName);
//             if(!cls->overrides)
//             {
//                 TRACE("No overrides found for app %s class %s\n", debugstr_w(cls->szAppName), debugstr_w(cls->szClassName));
//             }
//             else
//             {
//                 cls->overrides = globals;
//             }
//         }
//         else
//         {
//             /* Everything overrides globals..except globals */
//             if(cls != globals)
//                 cls->overrides = globals;
//         }
//         cls = cls->next;
//     }
//     UXINI_CloseINI(ini);
//
//     if(!tf->classes) {
//         ERR("Failed to parse theme ini\n");
//     }
// }
//
// /***********************************************************************
//  *      MSSTYLES_OpenThemeClass
//  *
//  * Open a theme class, uses the current active theme
//  *
//  * PARAMS
//  *     pszAppName          Application name, for theme styles specific
//  *                         to a particular application
//  *     pszClassList        List of requested classes, semicolon delimited
//  */
// PTHEME_CLASS MSSTYLES_OpenThemeClass(PTHEME_FILE tf, LPCWSTR pszAppName, LPCWSTR pszClassList)
// {
//     PTHEME_CLASS cls = NULL;
//
//     PTHEME_CLASS defaultCls = NULL;
//
//     WCHAR szClassName[MAX_THEME_CLASS_NAME];
//     LPCWSTR start;
//     LPCWSTR end;
//     DWORD len;
//
//     if(!tf->classes) {
//         return NULL;
//     }
//
//     start = pszClassList;
//     while((end = strchrW(start, ';'))) {
//         len = end-start;
//         lstrcpynW(szClassName, start, min(len+1, sizeof(szClassName)/sizeof(szClassName[0])));
//         start = end+1;
//         cls = MSSTYLES_FindClass(tf, pszAppName, szClassName);
//         if(cls) break;
//
//         if (!defaultCls)
//             defaultCls = MSSTYLES_FindClass(tf, NULL, szClassName);
//
//     }
//     if(!cls && *start) {
//         lstrcpynW(szClassName, start, sizeof(szClassName)/sizeof(szClassName[0]));
//         cls = MSSTYLES_FindClass(tf, pszAppName, szClassName);
//
//         if (!defaultCls)
//             defaultCls = MSSTYLES_FindClass(tf, NULL, szClassName);
//
//     }
//     if(cls) {
//         TRACE("Opened app %s, class %s from list %s\n", debugstr_w(cls->szAppName), debugstr_w(cls->szClassName), debugstr_w(pszClassList));
// 	cls->tf = tf;
// 	cls->tf->dwRefCount++;
//     TRACE("Theme %p refcount: %d\n", tf, tf->dwRefCount);
//     }
//
//     else if (defaultCls)
//     {
//         cls = defaultCls;
//         TRACE("Opened default class %s from list %s\n", debugstr_w(cls->szClassName), debugstr_w(pszClassList));
//         cls->tf = tf;
//         cls->tf->dwRefCount++;
//         TRACE("Theme %p refcount: %d\n", tf, tf->dwRefCount);
//     }
//
//     return cls;
// }
//
// /***********************************************************************
//  *      MSSTYLES_CloseThemeClass
//  *
//  * Close a theme class
//  *
//  * PARAMS
//  *     tc                  Theme class to close
//  *
//  * NOTES
//  *  The MSSTYLES_CloseThemeFile decreases the refcount of the owning
//  *  theme file and cleans it up, if needed.
//  */
// HRESULT MSSTYLES_CloseThemeClass(PTHEME_CLASS tc)
// {
//     MSSTYLES_CloseThemeFile (tc->tf);
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_FindProperty
//  *
//  * Locate a property in a class. Part and state IDs will be used as a
//  * preference, but may be ignored in the attempt to locate the property.
//  * Will scan the entire chain of overrides for this class.
//  */
// PTHEME_PROPERTY MSSTYLES_FindProperty(PTHEME_CLASS tc, int iPartId, int iStateId, int iPropertyPrimitive, int iPropertyId)
// {
//     PTHEME_CLASS next = tc;
//     PTHEME_PARTSTATE ps;
//     PTHEME_PROPERTY tp;
//
//     TRACE("(%p, %d, %d, %d)\n", tc, iPartId, iStateId, iPropertyId);
//      /* Try and find an exact match on part & state */
//     while(next && (ps = MSSTYLES_FindPartState(next, iPartId, iStateId, &next))) {
//         if((tp = MSSTYLES_PSFindProperty(ps, iPropertyPrimitive, iPropertyId))) {
//             return tp;
//         }
//     }
//     /* If that fails, and we didn't already try it, search for just part */
//     if(iStateId != 0)
//         iStateId = 0;
//     /* As a last ditch attempt..go for just class */
//     else if(iPartId != 0)
//         iPartId = 0;
//     else
//         return NULL;
//
//     if((tp = MSSTYLES_FindProperty(tc, iPartId, iStateId, iPropertyPrimitive, iPropertyId)))
//         return tp;
//     return NULL;
// }
//
// /* Prepare a bitmap to be used for alpha blending */
// static BOOL prepare_alpha (HBITMAP bmp, BOOL* hasAlpha)
// {
//     DIBSECTION dib;
//     int n;
//     BYTE* p;
//
//     *hasAlpha = FALSE;
//
//     if (!bmp || GetObjectW( bmp, sizeof(dib), &dib ) != sizeof(dib))
//         return FALSE;
//
//     if(dib.dsBm.bmBitsPixel != 32)
//         /* nothing to do */
//         return TRUE;
//
//     p = dib.dsBm.bmBits;
//     n = dib.dsBmih.biHeight * dib.dsBmih.biWidth;
//     /* AlphaBlend() wants premultiplied alpha, so do that now */
//     while (n-- > 0)
//     {
//         int a = p[3]+1;
//         p[0] = (p[0] * a) >> 8;
//         p[1] = (p[1] * a) >> 8;
//         p[2] = (p[2] * a) >> 8;
//         p += 4;
//
//         if (a != 256)
//             *hasAlpha = TRUE;
//     }
//
//     return TRUE;
// }
//
// HBITMAP MSSTYLES_LoadBitmap (PTHEME_CLASS tc, LPCWSTR lpFilename, BOOL* hasAlpha)
// {
//     WCHAR szFile[MAX_PATH];
//     LPWSTR tmp;
//     PTHEME_IMAGE img;
//     lstrcpynW(szFile, lpFilename, sizeof(szFile)/sizeof(szFile[0]));
//     tmp = szFile;
//     do {
//         if(*tmp == '\\') *tmp = '_';
//         if(*tmp == '/') *tmp = '_';
//         if(*tmp == '.') *tmp = '_';
//     } while(*tmp++);
//
//     /* Try to locate in list of loaded images */
//     img = tc->tf->images;
//     while (img)
//     {
//         if (lstrcmpiW (szFile, img->name) == 0)
//         {
//             TRACE ("found %p %s: %p\n", img, debugstr_w (img->name), img->image);
//             *hasAlpha = img->hasAlpha;
//             return img->image;
//         }
//         img = img->next;
//     }
//     /* Not found? Load from resources */
//     img = HeapAlloc (GetProcessHeap(), 0, sizeof (THEME_IMAGE));
//
//     if (MSSTYLES_TryLoadPng(tc->hTheme, szFile, TEXT(L"IMAGE"), &img->image)) // ...as PNG...
//     {
//         prepare_png_alpha(img->image, hasAlpha);
//     }
//     else // ...or, failing that, as BMP
//     {
//
//     img->image = LoadImageW(tc->hTheme, szFile, IMAGE_BITMAP, 0, 0, LR_CREATEDIBSECTION);
//     prepare_alpha (img->image, hasAlpha);
//
//     }
//
//     img->hasAlpha = *hasAlpha;
//     /* ...and stow away for later reuse. */
//     lstrcpyW (img->name, szFile);
//     img->next = tc->tf->images;
//     tc->tf->images = img;
//     TRACE ("new %p %s: %p\n", img, debugstr_w (img->name), img->image);
//     return img->image;
// }
//
// static BOOL MSSTYLES_GetNextInteger(LPCWSTR lpStringStart, LPCWSTR lpStringEnd, LPCWSTR *lpValEnd, int *value)
// {
//     LPCWSTR cur = lpStringStart;
//     int total = 0;
//     BOOL gotNeg = FALSE;
//
//     while(cur < lpStringEnd && ((*cur < '0' || *cur > '9') && *cur != '-')) cur++;
//     if(cur >= lpStringEnd) {
//         return FALSE;
//     }
//     if(*cur == '-') {
//         cur++;
//         gotNeg = TRUE;
//     }
//     while(cur < lpStringEnd && (*cur >= '0' && *cur <= '9')) {
//         total = total * 10 + (*cur - '0');
//         cur++;
//     }
//     if(gotNeg) total = -total;
//     *value = total;
//     if(lpValEnd) *lpValEnd = cur;
//     return TRUE;
// }
//
// static BOOL MSSTYLES_GetNextToken(LPCWSTR lpStringStart, LPCWSTR lpStringEnd, LPCWSTR *lpValEnd, LPWSTR lpBuff, DWORD buffSize) {
//     LPCWSTR cur = lpStringStart;
//     LPCWSTR start;
//     LPCWSTR end;
//
//     while(cur < lpStringEnd && (isspace(*cur) || *cur == ',')) cur++;
//     if(cur >= lpStringEnd) {
//         return FALSE;
//     }
//     start = cur;
//     while(cur < lpStringEnd && *cur != '\n'&& *cur != ',') cur++;
//     end = cur;
//     while(isspace(*(end-1))) end--;
//
//     lstrcpynW(lpBuff, start, min(buffSize, end-start+1));
//
//     if(lpValEnd) *lpValEnd = cur;
//     return TRUE;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyBool
//  *
//  * Retrieve a color value for a property
//  */
// HRESULT MSSTYLES_GetPropertyBool(PTHEME_PROPERTY tp, BOOL *pfVal)
// {
//     *pfVal = FALSE;
//     if(*tp->lpValue == 't' || *tp->lpValue == 'T')
//         *pfVal = TRUE;
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyColor
//  *
//  * Retrieve a color value for a property
//  */
// HRESULT MSSTYLES_GetPropertyColor(PTHEME_PROPERTY tp, COLORREF *pColor)
// {
//     LPCWSTR lpEnd;
//     LPCWSTR lpCur;
//     int red, green, blue;
//
//     lpCur = tp->lpValue;
//     lpEnd = tp->lpValue + tp->dwValueLen;
//
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &red)) {
//         TRACE("Could not parse color property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &green)) {
//         TRACE("Could not parse color property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &blue)) {
//         TRACE("Could not parse color property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     *pColor = RGB(red,green,blue);
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyColor
//  *
//  * Retrieve a color value for a property
//  */
// static HRESULT MSSTYLES_GetFont (LPCWSTR lpCur, LPCWSTR lpEnd,
//                                  LPCWSTR *lpValEnd, LOGFONTW* pFont)
// {
//     static const WCHAR szBold[] = {'b','o','l','d','\0'};
//     static const WCHAR szItalic[] = {'i','t','a','l','i','c','\0'};
//     static const WCHAR szUnderline[] = {'u','n','d','e','r','l','i','n','e','\0'};
//     static const WCHAR szStrikeOut[] = {'s','t','r','i','k','e','o','u','t','\0'};
//     int pointSize;
//     WCHAR attr[32];
//
//     if(!MSSTYLES_GetNextToken(lpCur, lpEnd, &lpCur, pFont->lfFaceName, LF_FACESIZE)) {
//         TRACE("Property is there, but failed to get face name\n");
//         *lpValEnd = lpCur;
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pointSize)) {
//         TRACE("Property is there, but failed to get point size\n");
//         *lpValEnd = lpCur;
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     if(pointSize > 0)
//     {
//         HDC hdc = GetDC(0);
//         pointSize = -MulDiv(pointSize, GetDeviceCaps(hdc, LOGPIXELSY), 72);
//         ReleaseDC(0, hdc);
//     }
//
//     pFont->lfHeight = pointSize;
//     pFont->lfWeight = FW_REGULAR;
//     pFont->lfCharSet = DEFAULT_CHARSET;
//     while(MSSTYLES_GetNextToken(lpCur, lpEnd, &lpCur, attr, sizeof(attr)/sizeof(attr[0]))) {
//         if(!lstrcmpiW(szBold, attr)) pFont->lfWeight = FW_BOLD;
//         else if(!lstrcmpiW(szItalic, attr)) pFont->lfItalic = TRUE;
//         else if(!lstrcmpiW(szUnderline, attr)) pFont->lfUnderline = TRUE;
//         else if(!lstrcmpiW(szStrikeOut, attr)) pFont->lfStrikeOut = TRUE;
//     }
//     *lpValEnd = lpCur;
//     return S_OK;
// }
//
// HRESULT MSSTYLES_GetPropertyFont(PTHEME_PROPERTY tp, HDC hdc, LOGFONTW *pFont)
// {
//     LPCWSTR lpCur = tp->lpValue;
//     LPCWSTR lpEnd = tp->lpValue + tp->dwValueLen;
//     HRESULT hr;
//
//     ZeroMemory(pFont, sizeof(LOGFONTW));
//     hr = MSSTYLES_GetFont (lpCur, lpEnd, &lpCur, pFont);
//
//     return hr;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyInt
//  *
//  * Retrieve an int value for a property
//  */
// HRESULT MSSTYLES_GetPropertyInt(PTHEME_PROPERTY tp, int *piVal)
// {
//     if(!MSSTYLES_GetNextInteger(tp->lpValue, (tp->lpValue + tp->dwValueLen), NULL, piVal)) {
//         TRACE("Could not parse int property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyIntList
//  *
//  * Retrieve an int list value for a property
//  */
// HRESULT MSSTYLES_GetPropertyIntList(PTHEME_PROPERTY tp, INTLIST *pIntList)
// {
//     int i;
//     LPCWSTR lpCur = tp->lpValue;
//     LPCWSTR lpEnd = tp->lpValue + tp->dwValueLen;
//
//     for(i=0; i < MAX_INTLIST_COUNT; i++) {
//         if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pIntList->iValues[i]))
//             break;
//     }
//     pIntList->iValueCount = i;
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyPosition
//  *
//  * Retrieve a position value for a property
//  */
// HRESULT MSSTYLES_GetPropertyPosition(PTHEME_PROPERTY tp, POINT *pPoint)
// {
//     int x,y;
//     LPCWSTR lpCur = tp->lpValue;
//     LPCWSTR lpEnd = tp->lpValue + tp->dwValueLen;
//
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &x)) {
//         TRACE("Could not parse position property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &y)) {
//         TRACE("Could not parse position property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     pPoint->x = x;
//     pPoint->y = y;
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyString
//  *
//  * Retrieve a string value for a property
//  */
// HRESULT MSSTYLES_GetPropertyString(PTHEME_PROPERTY tp, LPWSTR pszBuff, int cchMaxBuffChars)
// {
//     lstrcpynW(pszBuff, tp->lpValue, min(tp->dwValueLen+1, cchMaxBuffChars));
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyRect
//  *
//  * Retrieve a rect value for a property
//  */
// HRESULT MSSTYLES_GetPropertyRect(PTHEME_PROPERTY tp, RECT *pRect)
// {
//     LPCWSTR lpCur = tp->lpValue;
//     LPCWSTR lpEnd = tp->lpValue + tp->dwValueLen;
//
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pRect->left);
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pRect->top);
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pRect->right);
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pRect->bottom)) {
//         TRACE("Could not parse rect property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  *      MSSTYLES_GetPropertyMargins
//  *
//  * Retrieve a margins value for a property
//  */
// HRESULT MSSTYLES_GetPropertyMargins(PTHEME_PROPERTY tp, RECT *prc, MARGINS *pMargins)
// {
//     LPCWSTR lpCur = tp->lpValue;
//     LPCWSTR lpEnd = tp->lpValue + tp->dwValueLen;
//
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pMargins->cxLeftWidth);
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pMargins->cxRightWidth);
//     MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pMargins->cyTopHeight);
//     if(!MSSTYLES_GetNextInteger(lpCur, lpEnd, &lpCur, &pMargins->cyBottomHeight)) {
//         TRACE("Could not parse margins property\n");
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
