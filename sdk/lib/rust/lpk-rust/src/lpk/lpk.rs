use crate::lpk::bidi::BIDI_Reorder;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0C671556E060: [u16; 16] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069,
    0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut LpkEditControl: LPK_LPEDITCONTROL_LIST = unsafe {
    _LPK_LPEDITCONTROL_LIST {
        EditCreate: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditCreate,
        )),
        EditIchToXY: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditIchToXY,
        )),
        EditMouseToIch: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditMouseToIch,
        )),
        EditCchInWidth: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditCchInWidth,
        )),
        EditGetLineWidth: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditGetLineWidth,
        )),
        EditDrawText: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditDrawText,
        )),
        EditHScroll: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditHScroll,
        )),
        EditMoveSelection: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditMoveSelection,
        )),
        EditVerifyText: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditVerifyText,
        )),
        EditNextWord: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditNextWord,
        )),
        EditSetMenu: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditSetMenu,
        )),
        EditProcessMenu: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditProcessMenu,
        )),
        EditCreateCaret: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditCreateCaret,
        )),
        EditAdjustCaret: ::core::mem::transmute::<
            Option<unsafe extern "system" fn(DWORD, DWORD, DWORD, DWORD) -> DWORD>,
            PVOID,
        >(Some(
            EditAdjustCaret,
        )),
    }
};

pub const PREFIX: i32 = 38;

pub const ALPHA_PREFIX: i32 = 30;

pub const KANA_PREFIX: i32 = 31;

unsafe extern "C" fn PSM_FindLastPrefix(str: LPCWSTR, count: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int;
    let mut prefix_count: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = -1;
    i = 0;
    while i < count - 1 {
        if *str.offset(i as isize) as ::core::ffi::c_int == PREFIX
            && *str.offset((i + 1) as isize) as ::core::ffi::c_int != PREFIX
        {
            index = i - prefix_count;
            prefix_count += 1;
        } else if *str.offset(i as isize) as ::core::ffi::c_int == PREFIX
            && *str.offset((i + 1) as isize) as ::core::ffi::c_int == PREFIX
        {
            i += 1;
        }
        i += 1;
    }
    return index;
}

unsafe extern "C" fn PSM_PrepareToDraw(str: LPCWSTR, count: INT, new_str: LPWSTR, new_count: LPINT) {
    let mut len: c_int;
    let mut i: INT = 0;
    let mut j: INT = 0;

    while i < count {
        if *str.offset(i as isize) as INT == PREFIX
            || (iswspace(*str.offset(i as isize) as wint_t) != 0 && *str.offset(i as isize) != 0x0020u16)
        {
            if i < count - 1 && *str.offset((i + 1) as isize) as INT == PREFIX {
                let fresh0 = i;
                i += 1;
                let fresh1 = j;
                j += 1;
                *new_str.offset(fresh1 as isize) = *str.offset(fresh0 as isize);
            } else {
                i += 1;
            }
        } else {
            let fresh2 = i;
            i += 1;
            let fresh3 = j;
            j += 1;
            *new_str.offset(fresh3 as isize) = *str.offset(fresh2 as isize);
        }
    }
    *new_str.offset(j as isize) = 0x0000u16;
    len = wcslen(new_str) as c_int;
    *new_count = len;
}

unsafe extern "C" fn LPK_DrawUnderscore(hdc: HDC, x: i32, y: i32, str: LPCWSTR, count: i32, offset: i32) {
    let mut ssa: SCRIPT_STRING_ANALYSIS = core::ptr::null_mut();
    let mut dwSSAFlags: DWORD = SSA_GLYPHS;
    let mut prefix_x: i32;
    let mut prefix_end: i32;
    let mut pos: i32 = 0;
    let mut size: SIZE = core::mem::zeroed();
    let mut hpen: HPEN = core::ptr::null_mut();
    let mut oldPen: HPEN = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;

    if offset == -1 {
        return;
    }

    if ScriptIsComplex(str, count, SIC_COMPLEX) == S_OK {
        if (GetLayout(hdc) & LAYOUT_RTL) != 0
            || (GetTextAlign(hdc) & TA_RTLREADING) != 0
        {
            dwSSAFlags |= SSA_RTL;
        }

        hr = ScriptStringAnalyse(
            hdc,
            (str).cast(),
            count,
            (3 * count / 2 + 16),
            -1,
            dwSSAFlags,
            -1,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::addr_of_mut!(ssa),
        );
    }

    if hr == S_OK {
        ScriptStringCPtoX(ssa, offset, (FALSE) as BOOL, core::ptr::addr_of_mut!(pos));
        prefix_x = x + pos;
        ScriptStringCPtoX(ssa, offset, (TRUE) as BOOL, core::ptr::addr_of_mut!(pos));
        prefix_end = x + pos;
        ScriptStringFree(core::ptr::addr_of_mut!(ssa));
    } else {
        GetTextExtentPointW(hdc, str, offset, core::ptr::addr_of_mut!(size));
        prefix_x = x + size.cx;
        GetTextExtentPointW(hdc, str, offset + 1, core::ptr::addr_of_mut!(size));
        prefix_end = x + size.cx - 1;
    }

    hpen = CreatePen((PS_SOLID as i32), 1, GetTextColor(hdc));
    oldPen = SelectObject(hdc, hpen as HGDIOBJ) as HPEN;
    MoveToEx(hdc, prefix_x, y, core::ptr::null_mut());
    LineTo(hdc, prefix_end, y);
    SelectObject(hdc, oldPen as HGDIOBJ);
    DeleteObject(hpen as HGDIOBJ);
}

unsafe extern "C" fn GetProcessImageVersionInfo(
    pFileInfo: *mut PVOID,
    pdwLen: LPDWORD,
) -> BOOL {
    let mut hResource: HRSRC = core::ptr::null_mut();
    let mut dwResourceSize: DWORD = 0;
    let mut hResourceData: HGLOBAL = core::ptr::null_mut();
    let mut pvResourceData: PVOID = core::ptr::null_mut();

    *pFileInfo = core::ptr::null_mut();
    *pdwLen = 0;

    /* Try to get the VersionInfo resource */
    hResource = FindResourceW(
        core::ptr::null_mut(),
        MAKEINTRESOURCEW!(VS_VERSION_INFO),
        RT_VERSION,
    );
    if hResource.is_null() {
        return (FALSE) as BOOL;
    }

    /* Get resource size and do basic size check */
    dwResourceSize = SizeofResource(core::ptr::null_mut(), hResource);
    if (dwResourceSize as usize) < (core::mem::size_of::<VS_FIXEDFILEINFO>()) as usize {
        return (FALSE) as BOOL;
    }

    /* Load the resource */
    hResourceData = LoadResource(core::ptr::null_mut(), hResource);
    if hResourceData.is_null() {
        return (FALSE) as BOOL;
    }

    /* Lock the resource */
    pvResourceData = LockResource(hResourceData);
    if pvResourceData.is_null() {
        return (FALSE) as BOOL;
    }

    *pFileInfo = pvResourceData;
    *pdwLen = dwResourceSize;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn LPK_ApplyMirroring() {
    let mut pwstrFileDescription: PWSTR = core::ptr::null_mut();
    let mut pvFileInfo: PVOID = core::ptr::null_mut();
    let mut cbFileInfoSize: DWORD = 0;

    /* Get the VersionInfo resource of the main executable */
    if GetProcessImageVersionInfo(core::ptr::addr_of_mut!(pvFileInfo), core::ptr::addr_of_mut!(cbFileInfoSize)) == 0 {
        return;
    }

    /* The length (in WCHARs) of the key name, including the null-terminator */
    let cchKeyLength: DWORD = (core::mem::size_of_val(&[
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069,
    0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
]) / core::mem::size_of::<WCHAR>()) as DWORD;

    /* Calculate the required length (in WCHARs) for a FileDescription entry:
       The key (incl. null) + alignment byte + 2 LTR markers (note: the key
       is always unaligned by 2 bytes) */
    let cchRequired: DWORD = cchKeyLength + 1 as DWORD + 2 as DWORD;

    /* Scan the VersionInfo resource for the "FileDescription" key */
    let mut pwchCurrent: PWSTR = pvFileInfo as PWSTR;
    let mut cchRemining: DWORD = (cbFileInfoSize as usize / core::mem::size_of::<WCHAR>()) as DWORD;
    while cchRemining >= cchRequired {
        /* Compare current position with the "FileDescription" key */
        if lstrcmpW(pwchCurrent as LPCWSTR, RUSTCONV_WSTR_0C671556E060.as_ptr()) == 0 as i32 {
            /* The value starts after the key, the null-terminator and 1 WCHAR alignment */
            pwstrFileDescription = pwchCurrent.offset((cchKeyLength + 1 as DWORD) as isize);
            break;
        }

        /* Move to next position */
        pwchCurrent = pwchCurrent.offset(1);
        cchRemining = cchRemining.wrapping_sub(1);
    }

    /* Check if the description starts with 2 LTR markers (u200E).
       Yes, this is how MS marks the layout as RTL (see article linked above). */
    if !pwstrFileDescription.is_null()
        && *pwstrFileDescription.offset(0 as isize) == 0x200E as WCHAR
        && *pwstrFileDescription.offset(1 as isize) == 0x200E as WCHAR
    {
        SetProcessDefaultLayout(LAYOUT_RTL as DWORD);
    }
}

#[no_mangle]
pub unsafe extern "system" fn LpkDllInitialize(
    mut hDll: HANDLE,
    mut dwReason: ULONG,
    mut pReserved: PVOID,
) -> BOOL {
    UNREFERENCED_PARAMETER!(pReserved);

    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hDll as HMODULE);
            // Tell usp10 it is activated usp10
            //LpkPresent();
            LPK_ApplyMirroring();
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn LpkExtTextOut(
    hdc: HDC,
    x: INT,
    y: INT,
    mut fuOptions: UINT,
    lprc: *const RECT,
    lpString: LPCWSTR,
    mut uCount: UINT,
    lpDx: *const INT,
    unknown: INT,
) -> BOOL {
    let mut glyphs: LPWORD = core::ptr::null_mut();
    let mut reordered_str: LPWSTR = core::ptr::null_mut();
    let mut cGlyphs: INT = 0;
    let mut dwSICFlags: DWORD = SIC_COMPLEX as DWORD;
    let mut bResult: BOOL = 0;
    let mut bReorder: BOOL = 0;

    UNREFERENCED_PARAMETER!(unknown);

    fuOptions |= ETO_IGNORELANGUAGE as UINT;

    /* Check text direction */
    if (GetLayout(hdc) & (LAYOUT_RTL as DWORD)) != 0
        || (GetTextAlign(hdc) & (TA_RTLREADING as UINT)) != 0
    {
        fuOptions |= ETO_RTLREADING as UINT;
    }

    /* If text direction is RTL change flag to account neutral characters */
    if (fuOptions & (ETO_RTLREADING as UINT)) != 0 {
        dwSICFlags |= SIC_NEUTRAL as DWORD;
    }

    /* Check if the string requires complex script processing and not a "glyph indices" array */
    if ScriptIsComplex(lpString, uCount as INT, dwSICFlags) == (S_OK as HRESULT)
        && (fuOptions & (ETO_GLYPH_INDEX as UINT)) == 0
    {
        /* reordered_str is used as fallback in case the glyphs array fails to generate,
           BIDI_Reorder() doesn't attempt to write into reordered_str if memory allocation fails */
        reordered_str = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (uCount as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;

        bReorder = BIDI_Reorder(
            hdc,
            lpString,
            uCount as INT,
            GCP_REORDER as DWORD,
            (if (fuOptions & (ETO_RTLREADING as UINT)) != 0 {
                WINE_GCPW_FORCE_RTL
            } else {
                WINE_GCPW_FORCE_LTR
            }) as DWORD,
            reordered_str,
            uCount as INT,
            core::ptr::null_mut::<UINT>(),
            core::ptr::addr_of_mut!(glyphs),
            core::ptr::addr_of_mut!(cGlyphs),
        );

        /* Now display the reordered text if any of the arrays is valid and if BIDI_Reorder() succeeded */
        if (!glyphs.is_null() || !reordered_str.is_null()) && bReorder != 0 {
            if !glyphs.is_null() {
                fuOptions |= ETO_GLYPH_INDEX as UINT;
                uCount = cGlyphs as UINT;
            }

            bResult = ExtTextOutW(
                hdc,
                x,
                y,
                fuOptions,
                lprc,
                (if !glyphs.is_null() {
                    glyphs as LPWSTR
                } else {
                    reordered_str
                }) as LPCWSTR,
                uCount,
                lpDx,
            );
        } else {
            WARN!("BIDI_Reorder failed, falling back to original string.\n");
            bResult = ExtTextOutW(hdc, x, y, fuOptions, lprc, lpString, uCount, lpDx);
        }

        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            glyphs as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            reordered_str as PVOID,
        );

        return bResult;
    }

    return ExtTextOutW(hdc, x, y, fuOptions, lprc, lpString, uCount, lpDx);
}

#[no_mangle]
pub unsafe extern "system" fn LpkGetCharacterPlacement(
    hdc: HDC,
    lpString: LPCWSTR,
    uCount: INT,
    nMaxExtent: INT,
    lpResults: LPGCP_RESULTSW,
    dwFlags: DWORD,
    dwUnused: DWORD,
) -> DWORD {
    let mut ret: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut ssa: SCRIPT_STRING_ANALYSIS = core::ptr::null_mut();
    let mut lpGlyphs: LPWORD = core::ptr::null_mut();
    let mut size: SIZE = SIZE { cx: 0, cy: 0 };
    let mut nSet: UINT = 0;
    let mut i: UINT = 0;
    let mut cGlyphs: INT = 0;

    UNREFERENCED_PARAMETER!(dwUnused);

    /* Sanity check (most likely a direct call) */
    if (dwFlags & GCP_REORDER) == 0 {
        return GetCharacterPlacementW(hdc, lpString, uCount, nMaxExtent, lpResults, dwFlags);
    }

    nSet = uCount as UINT;
    if nSet > (*lpResults).nGlyphs {
        nSet = (*lpResults).nGlyphs;
    }

    BIDI_Reorder(
        hdc,
        lpString,
        uCount,
        dwFlags,
        WINE_GCPW_FORCE_LTR,
        (*lpResults).lpOutString,
        nSet as INT,
        (*lpResults).lpOrder,
        core::ptr::addr_of_mut!(lpGlyphs),
        core::ptr::addr_of_mut!(cGlyphs),
    );

    (*lpResults).nGlyphs = cGlyphs as UINT;

    if !(*lpResults).lpGlyphs.is_null() {
        if !lpGlyphs.is_null() {
            StringCchCopyW(
                (*lpResults).lpGlyphs as STRSAFE_LPWSTR,
                cGlyphs as size_t,
                lpGlyphs as STRSAFE_LPCWSTR,
            );
        } else if !(*lpResults).lpOutString.is_null() {
            GetGlyphIndicesW(
                hdc,
                (*lpResults).lpOutString as LPCWSTR,
                nSet as INT,
                (*lpResults).lpGlyphs as LPWORD,
                0,
            );
        }
    }

    if !(*lpResults).lpDx.is_null() {
        let mut c: INT = 0;

        /* If glyph shaping was requested */
        if (dwFlags & GCP_GLYPHSHAPE) != 0 {
            if !(*lpResults).lpGlyphs.is_null() {
                i = 0;
                while i < (*lpResults).nGlyphs {
                    if GetCharWidthI(
                        hdc,
                        0,
                        1,
                        (*lpResults).lpGlyphs.offset(i as isize) as *mut WORD,
                        core::ptr::addr_of_mut!(c),
                    ) != 0
                    {
                        *(*lpResults).lpDx.offset(i as isize) = c as INT;
                    }
                    i = i.wrapping_add(1);
                }
            }
        } else {
            i = 0;
            while i < nSet {
                if GetCharWidth32W(
                    hdc,
                    *(*lpResults).lpOutString.offset(i as isize) as UINT,
                    *(*lpResults).lpOutString.offset(i as isize) as UINT,
                    core::ptr::addr_of_mut!(c),
                ) != 0
                {
                    *(*lpResults).lpDx.offset(i as isize) = c as INT;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    if !(*lpResults).lpCaretPos.is_null() {
        let mut pos: INT = 0;

        hr = ScriptStringAnalyse(
            hdc,
            lpString as *const core::ffi::c_void,
            nSet as INT,
            ((3 * nSet / 2) + 16) as INT,
            -1,
            SSA_GLYPHS,
            -1,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::addr_of_mut!(ssa),
        );
        if hr == S_OK {
            i = 0;
            while i < nSet {
                if ScriptStringCPtoX(
                    ssa,
                    i as INT,
                    (FALSE) as BOOL,
                    core::ptr::addr_of_mut!(pos),
                ) == S_OK
                {
                    *(*lpResults).lpCaretPos.offset(i as isize) = pos as INT;
                }
                i = i.wrapping_add(1);
            }
            ScriptStringFree(core::ptr::addr_of_mut!(ssa));
        } else {
            *(*lpResults).lpCaretPos.offset(0 as isize) = 0;
            i = 1;
            while i < nSet {
                if GetTextExtentPoint32W(
                    hdc,
                    lpString.offset((i - 1) as isize) as LPCWSTR,
                    1,
                    core::ptr::addr_of_mut!(size),
                ) != 0
                {
                    pos = (pos as LONG + size.cx) as INT;
                    *(*lpResults).lpCaretPos.offset(i as isize) = pos as INT;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    if GetTextExtentPoint32W(
        hdc,
        lpString,
        uCount as INT,
        core::ptr::addr_of_mut!(size),
    ) != 0
    {
        ret = MAKELONG!(size.cx, size.cy) as DWORD;
    }

    HeapFree(
        GetProcessHeap(),
        0,
        lpGlyphs as PVOID,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn LpkPSMTextOut(
    hdc: HDC,
    x: ::core::ffi::c_int,
    y: ::core::ffi::c_int,
    lpString: LPCWSTR,
    cString: ::core::ffi::c_int,
    dwFlags: DWORD,
) -> INT {
    let mut size: SIZE = core::mem::zeroed();
    let mut tm: TEXTMETRICW = core::mem::zeroed();
    let mut prefix_offset: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut display_str: LPWSTR = core::ptr::null_mut::<WCHAR>();

    if lpString.is_null() || cString <= 0 as ::core::ffi::c_int {
        return 0 as INT;
    }

    if dwFlags & (DT_NOPREFIX as DWORD) != 0 {
        LpkExtTextOut(
            hdc,
            x,
            y,
            0 as UINT,
            core::ptr::null::<RECT>(),
            lpString,
            cString as UINT,
            core::ptr::null::<INT>(),
            0 as INT,
        );
        GetTextExtentPointW(hdc, lpString, cString, core::ptr::addr_of_mut!(size));
        return size.cx as INT;
    }

    display_str = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ((cString + 1 as ::core::ffi::c_int) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;

    if display_str.is_null() {
        return 0 as INT;
    }

    PSM_PrepareToDraw(
        lpString,
        cString as INT,
        display_str,
        core::ptr::addr_of_mut!(len),
    );

    if dwFlags & (DT_PREFIXONLY as DWORD) == 0 {
        LpkExtTextOut(
            hdc,
            x,
            y,
            0 as UINT,
            core::ptr::null::<RECT>(),
            display_str as LPCWSTR,
            len as UINT,
            core::ptr::null::<INT>(),
            0 as INT,
        );
    }

    if dwFlags & (DT_HIDEPREFIX as DWORD) == 0 {
        prefix_offset = PSM_FindLastPrefix(lpString, cString);
        GetTextMetricsW(hdc, core::ptr::addr_of_mut!(tm));
        LPK_DrawUnderscore(
            hdc,
            x,
            y + tm.tmAscent + 1 as ::core::ffi::c_int,
            display_str as LPCWSTR,
            len,
            prefix_offset,
        );
    }

    GetTextExtentPointW(
        hdc,
        display_str as LPCWSTR,
        len + 1 as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(size),
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        display_str as PVOID,
    );

    return size.cx as INT;
}

#[no_mangle]
pub unsafe extern "system" fn LpkGetTextExtentExPoint(
    hdc: HDC,
    lpString: LPCWSTR,
    cString: INT,
    nMaxExtent: INT,
    lpnFit: LPINT,
    lpnDx: LPINT,
    lpSize: LPSIZE,
    dwUnused: DWORD,
    unknown: i32,
) -> BOOL {
    let mut ssa: SCRIPT_STRING_ANALYSIS = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: INT;
    let mut extent: INT;
    let mut Dx: *mut INT;
    let mut tm: TEXTMETRICW = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(dwUnused);
    UNREFERENCED_PARAMETER!(unknown);

    if cString < 0 || lpSize.is_null() {
        return (FALSE) as BOOL;
    }

    if cString == 0 || lpString.is_null() {
        (*lpSize).cx = 0;
        (*lpSize).cy = 0;
        return (TRUE) as BOOL;
    }

    'fallback: {
        /* Check if any processing is required */
        if ScriptIsComplex(lpString, cString, SIC_COMPLEX) != S_OK {
            break 'fallback;
        }

        hr = ScriptStringAnalyse(
            hdc,
            (lpString).cast(),
            cString,
            3 * cString / 2 + 16,
            -1,
            SSA_GLYPHS,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::addr_of_mut!(ssa),
        );
        if hr != S_OK {
            break 'fallback;
        }

        /* Use logic from TextIntGetTextExtentPoint() */
        Dx = HeapAlloc(
            GetProcessHeap(),
            0,
            (cString as SIZE_T).wrapping_mul(core::mem::size_of::<INT>() as SIZE_T),
        ) as *mut INT;
        if Dx.is_null() {
            ScriptStringFree(core::ptr::addr_of_mut!(ssa));
            break 'fallback;
        }

        if !lpnFit.is_null() {
            *lpnFit = 0;
        }

        ScriptStringGetLogicalWidths(ssa, Dx);

        i = 0;
        extent = 0;
        while i < cString {
            extent += *Dx.offset(i as isize);

            if extent <= nMaxExtent && !lpnFit.is_null() {
                *lpnFit = i + 1;
            }

            if !lpnDx.is_null() {
                *lpnDx.offset(i as isize) = extent;
            }
            i += 1;
        }

        HeapFree(GetProcessHeap(), 0, Dx as PVOID);
        ScriptStringFree(core::ptr::addr_of_mut!(ssa));

        if GetTextMetricsW(hdc, core::ptr::addr_of_mut!(tm)) == 0 {
            return GetTextExtentExPointWPri(
                hdc,
                lpString,
                cString,
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                lpSize,
            );
        }

        (*lpSize).cx = extent;
        (*lpSize).cy = tm.tmHeight;

        return (TRUE) as BOOL;
    }

    // fallback:
    GetTextExtentExPointWPri(hdc, lpString, cString, nMaxExtent, lpnFit, lpnDx, lpSize)
}
