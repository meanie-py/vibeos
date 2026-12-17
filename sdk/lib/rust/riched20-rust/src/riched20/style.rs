use crate::riched20::para::editor_mark_rewrap_all;
use crate::riched20::run::run_prev;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut all_refs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

// No file-scope declarations to emit: the WINE debug-channel macros are logging metadata with no Rust equivalent, and the two `COPY_STYLE_ITEM*` macros are function-like and are inlined by the functions that use them.
#[no_mangle]
pub unsafe extern "C" fn cfany_to_cf2w(to: *mut CHARFORMAT2W, from: *const CHARFORMAT2W) -> BOOL {
    if (*from).cbSize as usize == core::mem::size_of::<CHARFORMATA>() {
        let f: *mut CHARFORMATA = from as *mut CHARFORMATA;
        CopyMemory!(
            to as *mut core::ffi::c_void,
            f as *const core::ffi::c_void,
            FIELD_OFFSET!(CHARFORMATA, szFaceName),
        );
        (*to).cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
        if (*f).dwMask & CFM_FACE != 0 {
            MultiByteToWideChar(
                CP_ACP,
                0,
                core::ptr::addr_of_mut!((*f).szFaceName) as LPCSTR,
                -1,
                core::ptr::addr_of_mut!((*to).szFaceName) as LPWSTR,
                ARRAY_SIZE!((*to).szFaceName) as core::ffi::c_int,
            );
        }
        return (TRUE) as BOOL;
    }
    if (*from).cbSize as usize == core::mem::size_of::<CHARFORMATW>() {
        let f: *mut CHARFORMATW = from as *mut CHARFORMATW;
        CopyMemory!(
            to as *mut core::ffi::c_void,
            f as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMATW>(),
        );
        /* theoretically, we don't need to zero the remaining memory */
        ZeroMemory!(
            core::ptr::addr_of_mut!((*to).wWeight) as *mut core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2W>()
                - (FIELD_OFFSET!(CHARFORMAT2W, wWeight)) as usize,
        );
        (*to).cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
        return (TRUE) as BOOL;
    }
    if (*from).cbSize as usize == core::mem::size_of::<CHARFORMAT2A>() {
        let f: *mut CHARFORMAT2A = from as *mut CHARFORMAT2A;
        /* copy the A structure without face name */
        CopyMemory!(
            to as *mut core::ffi::c_void,
            f as *const core::ffi::c_void,
            FIELD_OFFSET!(CHARFORMATA, szFaceName),
        );
        /* convert face name */
        if (*f).dwMask & CFM_FACE != 0 {
            MultiByteToWideChar(
                CP_ACP,
                0,
                core::ptr::addr_of_mut!((*f).szFaceName) as LPCSTR,
                -1,
                core::ptr::addr_of_mut!((*to).szFaceName) as LPWSTR,
                ARRAY_SIZE!((*to).szFaceName) as core::ffi::c_int,
            );
        }
        /* copy the rest of the 2A structure to 2W */
        CopyMemory!(
            core::ptr::addr_of_mut!((*to).wWeight) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*f).wWeight) as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2A>()
                - (FIELD_OFFSET!(CHARFORMAT2A, wWeight)) as usize,
        );
        (*to).cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
        return (TRUE) as BOOL;
    }
    if (*from).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>() {
        CopyMemory!(
            to as *mut core::ffi::c_void,
            from as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2W>(),
        );
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cf2w_to_cfany(to: *mut CHARFORMAT2W, from: *const CHARFORMAT2W) -> BOOL {
    assert!((*from).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>());
    if (*to).cbSize as usize == core::mem::size_of::<CHARFORMATA>() {
        let t: *mut CHARFORMATA = to as *mut CHARFORMATA;
        CopyMemory!(
            t as *mut core::ffi::c_void,
            from as *const core::ffi::c_void,
            core::mem::offset_of!(CHARFORMATA, szFaceName),
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*from).szFaceName.as_ptr() as LPCWSTR,
            -1,
            (*t).szFaceName.as_mut_ptr() as LPSTR,
            core::mem::size_of::<[core::ffi::c_char; 32]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        (*t).cbSize = core::mem::size_of::<CHARFORMATA>() as UINT;
        (*t).dwMask &= CFM_ALL as DWORD;
        (*t).dwEffects &= CFM_EFFECTS as DWORD;
        return TRUE as BOOL;
    }
    if (*to).cbSize as usize == core::mem::size_of::<CHARFORMATW>() {
        let t: *mut CHARFORMATW = to as *mut CHARFORMATW;
        CopyMemory!(
            t as *mut core::ffi::c_void,
            from as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMATW>(),
        );
        (*t).cbSize = core::mem::size_of::<CHARFORMATW>() as UINT;
        (*t).dwMask &= CFM_ALL as DWORD;
        (*t).dwEffects &= CFM_EFFECTS as DWORD;
        return TRUE as BOOL;
    }
    if (*to).cbSize as usize == core::mem::size_of::<CHARFORMAT2A>() {
        let t: *mut CHARFORMAT2A = to as *mut CHARFORMAT2A;
        // copy the A structure without face name
        CopyMemory!(
            t as *mut core::ffi::c_void,
            from as *const core::ffi::c_void,
            core::mem::offset_of!(CHARFORMATA, szFaceName),
        );
        // convert face name
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*from).szFaceName.as_ptr() as LPCWSTR,
            -1,
            (*t).szFaceName.as_mut_ptr() as LPSTR,
            core::mem::size_of::<[core::ffi::c_char; 32]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        // copy the rest of the 2A structure to 2W
        CopyMemory!(
            core::ptr::addr_of_mut!((*t).wWeight) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*from).wWeight) as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2W>()
                - core::mem::offset_of!(CHARFORMAT2W, wWeight),
        );
        (*t).cbSize = core::mem::size_of::<CHARFORMAT2A>() as UINT; // it was overwritten by CopyMemory
        return TRUE as BOOL;
    }
    if (*to).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>() {
        CopyMemory!(
            to as *mut core::ffi::c_void,
            from as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2W>(),
        );
        return TRUE as BOOL;
    }
    FALSE as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeStyle(style: *mut CHARFORMAT2W) -> *mut ME_Style {
    let mut s: *mut ME_Style = malloc(core::mem::size_of::<ME_Style>() as usize) as *mut ME_Style;

    assert!(((*style).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>()));
    (*s).fmt = *style;
    (*s).nRefs = 1;
    (*s).font_cache = core::ptr::null_mut();
    memset(core::ptr::addr_of_mut!((*s).tm) as *mut core::ffi::c_void, 0, core::mem::size_of::<TEXTMETRICW>() as usize);
    (*s).tm.tmAscent = -(1) as LONG;
    (*s).script_cache = core::ptr::null_mut();
    list_init(core::ptr::addr_of_mut!((*s).entry));
    all_refs += 1;
    WINE_TRACE_!(__wine_dbch_richedit_style,b"ME_MakeStyle %p, total refs=%d\n\0".as_ptr() as *const i8, s, all_refs);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_InitCharFormat2W(pFmt: *mut CHARFORMAT2W) {
    ZeroMemory!(
        pFmt as *mut core::ffi::c_void,
        core::mem::size_of::<CHARFORMAT2W>() as usize,
    );
    (*pFmt).cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn ME_ApplyStyle(editor: *mut ME_TextEditor, sSrc: *mut ME_Style, mod_0: *mut CHARFORMAT2W) -> *mut ME_Style {
    let mut fmt: CHARFORMAT2W = (*sSrc).fmt;
    let mut s: *mut ME_Style = core::ptr::null_mut::<ME_Style>();
    ASSERT!((*mod_0).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>() as usize);
    if ((*mod_0).dwMask & (CFM_ANIMATION as DWORD)) != 0 {
        fmt.dwMask |= CFM_ANIMATION as DWORD;
        fmt.bAnimation = (*mod_0).bAnimation;
    }
    if ((*mod_0).dwMask & (CFM_BACKCOLOR as DWORD)) != 0 {
        fmt.dwMask |= CFM_BACKCOLOR as DWORD;
        fmt.crBackColor = (*mod_0).crBackColor;
    }
    if ((*mod_0).dwMask & (CFM_CHARSET as DWORD)) != 0 {
        fmt.dwMask |= CFM_CHARSET as DWORD;
        fmt.bCharSet = (*mod_0).bCharSet;
    }
    if ((*mod_0).dwMask & (CFM_COLOR as DWORD)) != 0 {
        fmt.dwMask |= CFM_COLOR as DWORD;
        fmt.crTextColor = (*mod_0).crTextColor;
    }
    if ((*mod_0).dwMask & (CFM_FACE as DWORD)) != 0 {
        fmt.dwMask |= CFM_FACE as DWORD;
        // COPY_STYLE_ITEM_MEMCPY is `CopyMemory(fmt.member, mod->member, ..)`: DEST first.
        // copy_nonoverlapping takes SOURCE first; with the C's order kept, the old face was
        // copied back into the caller's request and WM_SETFONT/EM_SETCHARFORMAT never
        // changed the face (Wine: "Sent: Marlett, Returned: System").
        core::ptr::copy_nonoverlapping(
            &raw const (*mod_0).szFaceName as *const WCHAR,
            &raw mut fmt.szFaceName as *mut WCHAR,
            core::mem::size_of::<[WCHAR; 32]>() / core::mem::size_of::<WCHAR>(),
        );
    }
    if ((*mod_0).dwMask & (CFM_KERNING as DWORD)) != 0 {
        fmt.dwMask |= CFM_KERNING as DWORD;
        fmt.wKerning = (*mod_0).wKerning;
    }
    if ((*mod_0).dwMask & (CFM_LCID as DWORD)) != 0 {
        fmt.dwMask |= CFM_LCID as DWORD;
        fmt.lcid = (*mod_0).lcid;
    }
    if ((*mod_0).dwMask & (CFM_OFFSET as DWORD)) != 0 {
        fmt.dwMask |= CFM_OFFSET as DWORD;
        fmt.yOffset = (*mod_0).yOffset;
    }
    if ((*mod_0).dwMask & (CFM_REVAUTHOR as DWORD)) != 0 {
        fmt.dwMask |= CFM_REVAUTHOR as DWORD;
        fmt.bRevAuthor = (*mod_0).bRevAuthor;
    }
    if ((*mod_0).dwMask & (CFM_SIZE as DWORD)) != 0 {
        fmt.dwMask |= CFM_SIZE as DWORD;
        let __lim = yHeightCharPtsMost * ((20 as LONG)) as u32;
        fmt.yHeight = if (((*mod_0).yHeight) as u32) < __lim {
            (*mod_0).yHeight
        } else {
            (__lim) as i32
        };
    }
    if ((*mod_0).dwMask & (CFM_SPACING as DWORD)) != 0 {
        fmt.dwMask |= CFM_SPACING as DWORD;
        fmt.sSpacing = (*mod_0).sSpacing;
    }
    if ((*mod_0).dwMask & (CFM_STYLE as DWORD)) != 0 {
        fmt.dwMask |= CFM_STYLE as DWORD;
        fmt.sStyle = (*mod_0).sStyle;
    }
    if ((*mod_0).dwMask & (CFM_WEIGHT as DWORD)) != 0 {
        fmt.dwMask |= CFM_WEIGHT as DWORD;
        fmt.wWeight = (*mod_0).wWeight;
    }
    /* FIXME: this is not documented this way, but that's the more logical */
    if ((*mod_0).dwMask & (CFM_FACE as DWORD)) != 0 {
        fmt.dwMask |= CFM_FACE as DWORD;
        fmt.bPitchAndFamily = (*mod_0).bPitchAndFamily;
    }

    fmt.dwEffects &= !((*mod_0).dwMask);
    fmt.dwEffects |= (*mod_0).dwEffects & (*mod_0).dwMask;
    fmt.dwMask |= (*mod_0).dwMask;
    if ((*mod_0).dwMask & (CFM_COLOR as DWORD)) != 0 {
        if ((*mod_0).dwEffects & (CFE_AUTOCOLOR as DWORD)) != 0 {
            fmt.dwEffects |= CFE_AUTOCOLOR as DWORD;
        } else {
            fmt.dwEffects &= !(CFE_AUTOCOLOR as DWORD);
        }
    }

    if ((*mod_0).dwMask & (CFM_UNDERLINETYPE as DWORD)) != 0 {
        fmt.dwMask |= CFM_UNDERLINETYPE as DWORD;
        fmt.bUnderlineType = (*mod_0).bUnderlineType;
    }
    /* If the CFM_UNDERLINE effect is not specified, set it appropriately */
    if ((*mod_0).dwMask & (CFM_UNDERLINETYPE as DWORD)) != 0
        && ((*mod_0).dwMask & (CFM_UNDERLINE as DWORD)) == 0
    {
        fmt.dwMask |= CFM_UNDERLINE as DWORD;
        if (*mod_0).bUnderlineType as DWORD == (CFU_UNDERLINENONE as DWORD) {
            fmt.dwEffects &= !(CFE_UNDERLINE as DWORD);
        } else {
            fmt.dwEffects |= CFE_UNDERLINE as DWORD;
        }
    }

    if ((*mod_0).dwMask & (CFM_BOLD as DWORD)) != 0
        && ((*mod_0).dwMask & (CFM_WEIGHT as DWORD)) == 0
    {
        fmt.wWeight = if ((*mod_0).dwEffects & (CFE_BOLD as DWORD)) != 0 {
            FW_BOLD as WORD
        } else {
            FW_NORMAL as WORD
        };
    } else if ((*mod_0).dwMask & (CFM_WEIGHT as DWORD)) != 0
        && ((*mod_0).dwMask & (CFM_BOLD as DWORD)) == 0
    {
        if (*mod_0).wWeight > (FW_NORMAL as WORD) {
            fmt.dwEffects |= CFE_BOLD as DWORD;
        } else {
            fmt.dwEffects &= !(CFE_BOLD as DWORD);
        }
    }

    s = ((*editor).style_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(ME_Style, entry) as isize)) as *mut ME_Style;
    while &raw mut (*s).entry != &raw mut (*editor).style_list {
        if memcmp(
            &raw mut (*s).fmt as *const core::ffi::c_void,
            &raw mut fmt as *const core::ffi::c_void,
            core::mem::size_of::<CHARFORMAT2W>() as size_t,
        ) == 0
        {
            TRACE!("found existing style %p\n", s);
            ME_AddRefStyle(s);
            return s;
        }
        s = ((*s).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(ME_Style, entry) as isize)) as *mut ME_Style;
    }

    s = ME_MakeStyle(&raw mut fmt);
    if !s.is_null() {
        list_add_head(&raw mut (*editor).style_list, &raw mut (*s).entry);
    }
    TRACE!("created new style %p\n", s);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_CopyCharFormat(pDest: *mut CHARFORMAT2W, pSrc: *const CHARFORMAT2W) {
    assert!((*pSrc).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>() as usize);
    assert!((*pDest).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>() as usize);
    *pDest = *pSrc;
}

unsafe extern "C" fn ME_DumpStyleEffect(p: *mut *mut c_char, name: *const c_char, fmt: *const CHARFORMAT2W, mask: c_int) {
    *p = (*p).offset(sprintf(
        *p,
        b"%-22s%s\n\0".as_ptr() as *const c_char,
        name,
        if (*fmt).dwMask & mask as DWORD != 0 {
            if (*fmt).dwEffects & mask as DWORD != 0 {
                b"YES\0".as_ptr() as *const c_char
            } else {
                b"no\0".as_ptr() as *const c_char
            }
        } else {
            b"N/A\0".as_ptr() as *const c_char
        },
    ) as isize);
}
#[no_mangle]
pub unsafe extern "C" fn ME_DumpStyle(s: *mut ME_Style) {
    let mut buf: [i8; 2048] = [0; 2048];
    ME_DumpStyleToBuf(core::ptr::addr_of_mut!((*s).fmt), buf.as_mut_ptr());
    WINE_TRACE_!(__wine_dbch_richedit_style,"%s\n", buf.as_mut_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn ME_DumpStyleToBuf(pFmt: *mut CHARFORMAT2W, buf: *mut ::core::ffi::c_char) {
    /* FIXME only CHARFORMAT styles implemented */
    /* this function sucks, doesn't check for buffer overruns but it's "good enough" as for debug code */
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    p = buf;
    p = p.offset(sprintf(p, b"Font face:            \0".as_ptr() as *const ::core::ffi::c_char) as isize);
    if ((*pFmt).dwMask & (CFM_FACE as DWORD)) != 0 {
        let mut q: *mut WCHAR = core::ptr::addr_of_mut!((*pFmt).szFaceName) as *mut WCHAR;
        while *q != 0 {
            let val: ::core::ffi::c_char = (if (*q as i32) > 255 {
                '?' as i32
            } else {
                *q as i32
            }) as ::core::ffi::c_char;
            *p = val;
            p = p.add(1);
            q = q.add(1);
        }
    } else {
        p = p.offset(sprintf(p, b"N/A\0".as_ptr() as *const ::core::ffi::c_char) as isize);
    }

    if ((*pFmt).dwMask & (CFM_SIZE as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"\nFont size:            %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*pFmt).yHeight,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"\nFont size:            N/A\n\0".as_ptr() as *const ::core::ffi::c_char,
        ) as isize);
    }

    if ((*pFmt).dwMask & (CFM_OFFSET as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"Char offset:          %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*pFmt).yOffset,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"Char offset:          N/A\n\0".as_ptr() as *const ::core::ffi::c_char,
        ) as isize);
    }

    if ((*pFmt).dwMask & (CFM_CHARSET as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"Font charset:         %d\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*pFmt).bCharSet as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"Font charset:         N/A\n\0".as_ptr() as *const ::core::ffi::c_char,
        ) as isize);
    }

    /* I'm assuming CFM_xxx and CFE_xxx are the same values, fortunately it IS true wrt used flags*/
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Font bold:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_BOLD as i32),
    );
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Font italic:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_ITALIC as i32),
    );
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Font underline:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_UNDERLINE as i32),
    );
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Font strikeout:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_STRIKEOUT as i32),
    );
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Hidden text:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_HIDDEN as i32),
    );
    p = p.offset(sprintf(p, b"Text color:           \0".as_ptr() as *const ::core::ffi::c_char) as isize);
    if ((*pFmt).dwMask & (CFM_COLOR as DWORD)) != 0 {
        if ((*pFmt).dwEffects & (CFE_AUTOCOLOR as DWORD)) != 0 {
            p = p.offset(sprintf(p, b"auto\n\0".as_ptr() as *const ::core::ffi::c_char) as isize);
        } else {
            p = p.offset(sprintf(
                p,
                b"%06x\n\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt).crTextColor as ::core::ffi::c_int,
            ) as isize);
        }
    } else {
        p = p.offset(sprintf(p, b"N/A\n\0".as_ptr() as *const ::core::ffi::c_char) as isize);
    }
    ME_DumpStyleEffect(
        core::ptr::addr_of_mut!(p),
        b"Text protected:\0".as_ptr() as *const ::core::ffi::c_char,
        pFmt,
        (CFM_PROTECTED as i32),
    );
}

unsafe extern "C" fn ME_LogFontFromStyle(
    c: *mut ME_Context,
    lf: *mut LOGFONTW,
    s: *const ME_Style,
) {
    ZeroMemory!(lf as *mut core::ffi::c_void, core::mem::size_of::<LOGFONTW>() as usize);
    lstrcpyW(
        core::ptr::addr_of_mut!((*lf).lfFaceName) as LPWSTR,
        core::ptr::addr_of!((*s).fmt.szFaceName) as LPCWSTR,
    );

    (*lf).lfHeight = ME_twips2pointsY(c, -((*s).fmt.yHeight as core::ffi::c_int)) as LONG;

    (*lf).lfWeight = FW_NORMAL as LONG;
    if ((*s).fmt.dwEffects & (*s).fmt.dwMask & (CFM_BOLD as DWORD)) != 0 {
        (*lf).lfWeight = FW_BOLD as LONG;
    }
    if ((*s).fmt.dwMask & (CFM_WEIGHT as DWORD)) != 0 {
        (*lf).lfWeight = (*s).fmt.wWeight as LONG;
    }
    if ((*s).fmt.dwEffects & (*s).fmt.dwMask & (CFM_ITALIC as DWORD)) != 0 {
        (*lf).lfItalic = 1 as BYTE;
    }
    if ((*s).fmt.dwEffects & (*s).fmt.dwMask & (CFM_UNDERLINE as DWORD)) != 0
        && ((*s).fmt.dwEffects & (CFE_LINK as DWORD)) == 0
        && ((*s).fmt.bUnderlineType as core::ffi::c_int) == (CFU_CF1UNDERLINE as core::ffi::c_int)
    {
        (*lf).lfUnderline = 1 as BYTE;
    }
    if ((*s).fmt.dwEffects & (*s).fmt.dwMask & (CFM_STRIKEOUT as DWORD)) != 0 {
        (*lf).lfStrikeOut = 1 as BYTE;
    }
    if ((*s).fmt.dwEffects
        & (*s).fmt.dwMask
        & ((CFM_SUBSCRIPT | CFM_SUPERSCRIPT) as DWORD))
        != 0
    {
        (*lf).lfHeight = ((*lf).lfHeight * (2 as LONG))
            / (3 as LONG);
    }
    if ((*s).fmt.dwMask & (CFM_FACE as DWORD)) != 0 {
        (*lf).lfPitchAndFamily = (*s).fmt.bPitchAndFamily;
    }
    if ((*s).fmt.dwMask & (CFM_CHARSET as DWORD)) != 0 {
        (*lf).lfCharSet = (*s).fmt.bCharSet;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_CharFormatFromLogFont(hDC: HDC, lf: *const LOGFONTW, fmt: *mut CHARFORMAT2W) {
    let mut ry: ::core::ffi::c_int;

    ME_InitCharFormat2W(fmt);
    ry = GetDeviceCaps(hDC, LOGPIXELSY as ::core::ffi::c_int);
    lstrcpyW(
        core::ptr::addr_of_mut!((*fmt).szFaceName) as LPWSTR,
        core::ptr::addr_of!((*lf).lfFaceName) as LPCWSTR,
    );
    (*fmt).dwEffects = 0 as DWORD;
    (*fmt).dwMask = ((CFM_WEIGHT as DWORD)
        | (CFM_BOLD as DWORD)
        | (CFM_ITALIC as DWORD)
        | (CFM_UNDERLINE as DWORD)
        | (CFM_UNDERLINETYPE as DWORD)
        | (CFM_STRIKEOUT as DWORD)
        | (CFM_SIZE as DWORD)
        | (CFM_FACE as DWORD)
        | (CFM_CHARSET as DWORD)) as DWORD;
    (*fmt).wWeight = (*lf).lfWeight as WORD;
    (*fmt).yHeight = (-(*lf).lfHeight * (1440 as LONG) / ry as LONG) as LONG;
    if (*lf).lfWeight > (FW_NORMAL as LONG) {
        (*fmt).dwEffects |= CFM_BOLD as DWORD;
    }
    if (*lf).lfItalic != 0 {
        (*fmt).dwEffects |= CFM_ITALIC as DWORD;
    }
    if (*lf).lfUnderline != 0 {
        (*fmt).dwEffects |= CFM_UNDERLINE as DWORD;
    }
    (*fmt).bUnderlineType = CFU_UNDERLINE as BYTE;
    if (*lf).lfStrikeOut != 0 {
        (*fmt).dwEffects |= CFM_STRIKEOUT as DWORD;
    }
    (*fmt).bPitchAndFamily = (*lf).lfPitchAndFamily;
    (*fmt).bCharSet = (*lf).lfCharSet;
}

unsafe extern "C" fn ME_IsFontEqual(p1: *const LOGFONTW, p2: *const LOGFONTW) -> BOOL {
    if memcmp(
        p1 as *const core::ffi::c_void,
        p2 as *const core::ffi::c_void,
        core::mem::size_of::<LOGFONTW>() - core::mem::size_of::<[WCHAR; 32]>(),
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    if wcscmp(
        core::ptr::addr_of!((*p1).lfFaceName) as *const wchar_t,
        core::ptr::addr_of!((*p2).lfFaceName) as *const wchar_t,
    ) != 0
    {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn release_font_cache(mut item: *mut ME_FontCacheItem) {
    if (*item).nRefs > 0 {
        (*item).nRefs -= 1;
        (*item).nAge = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn select_style(c: *mut ME_Context, s: *mut ME_Style) {
    let mut old_font: HFONT = core::ptr::null_mut();
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut i: i32;
    let mut empty: i32;
    let mut age: i32 = 0x7FFFFFFF;
    let mut item: *mut ME_FontCacheItem;

    if (*c).current_style == s {
        return;
    }

    if !s.is_null() {
        ME_LogFontFromStyle(c, &raw mut lf, s);

        i = 0;
        while i < (HFONT_CACHE_SIZE as i32) {
            (*(*c).editor).pFontCache[i as usize].nAge += 1;
            i += 1;
        }

        i = 0;
        empty = -1;
        age = 0;
        while i < (HFONT_CACHE_SIZE as i32) {
            item = &raw mut (*(*c).editor).pFontCache[i as usize];
            if (*item).nRefs == 0 {
                if (*item).nAge > age {
                    empty = i;
                    age = (*item).nAge;
                }
            }

            if !(*item).hFont.is_null()
                && ME_IsFontEqual(&raw mut (*item).lfSpecs, &raw mut lf) != 0
            {
                break;
            }
            i += 1;
        }

        if i < (HFONT_CACHE_SIZE as i32) {
            /* found */
            item = &raw mut (*(*c).editor).pFontCache[i as usize];
            WINE_TRACE_!(__wine_dbch_richedit_style,"font reused %d\n", i);
            (*item).nRefs += 1;
        } else {
            assert!(empty != -1);
            item = &raw mut (*(*c).editor).pFontCache[empty as usize];
            if !(*item).hFont.is_null() {
                WINE_TRACE_!(__wine_dbch_richedit_style,"font deleted %d\n", empty);
                DeleteObject((*item).hFont as _);
                (*item).hFont = core::ptr::null_mut();
            }
            (*item).hFont = CreateFontIndirectW(&raw mut lf);
            WINE_TRACE_!(__wine_dbch_richedit_style,"font created %d\n", empty);
            (*item).nRefs = 1;
            (*item).lfSpecs = lf;
        }
        (*s).font_cache = item;
        old_font = SelectObject((*c).hDC, (*item).hFont as _) as _;
        GetTextMetricsW((*c).hDC, &raw mut (*s).tm);
        if (*c).orig_font.is_null() {
            (*c).orig_font = old_font;
        }
    } else {
        SelectObject((*c).hDC, (*c).orig_font as _);
        (*c).orig_font = core::ptr::null_mut();
    }

    if !(*c).current_style.is_null() && !(*(*c).current_style).font_cache.is_null() {
        release_font_cache((*(*c).current_style).font_cache);
        (*(*c).current_style).font_cache = core::ptr::null_mut();
    }
    (*c).current_style = s;

    return;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DestroyStyle(s: *mut ME_Style) {
    list_remove(core::ptr::addr_of_mut!((*s).entry));
    if !(*s).font_cache.is_null() {
        release_font_cache((*s).font_cache);
        (*s).font_cache = core::ptr::null_mut();
    }
    ScriptFreeCache(core::ptr::addr_of_mut!((*s).script_cache));
    free(s as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ME_AddRefStyle(s: *mut ME_Style) {
    assert!((*s).nRefs > 0); /* style with 0 references isn't supposed to exist */
    (*s).nRefs += 1;
    all_refs += 1;
    WINE_TRACE_!(__wine_dbch_richedit_style, "ME_AddRefStyle %p, new refs=%d, total refs=%d\n", s, (*s).nRefs, all_refs);
}
#[no_mangle]
pub unsafe extern "C" fn ME_ReleaseStyle(s: *mut ME_Style) {
    (*s).nRefs -= 1;
    all_refs -= 1;
    if (*s).nRefs == 0 {
        WINE_TRACE_!(__wine_dbch_richedit_style,b"destroy style %p, total refs=%d\n\0".as_ptr() as *const i8, s, all_refs);
    } else {
        WINE_TRACE_!(__wine_dbch_richedit_style,b"release style %p, new refs=%d, total refs=%d\n\0".as_ptr() as *const i8, s, (*s).nRefs, all_refs);
    }
    if all_refs == 0 {
        TRACE!(b"all style references freed (good!)\n\0".as_ptr() as *const i8);
    }
    assert!((*s).nRefs >= 0);
    if (*s).nRefs == 0 {
        ME_DestroyStyle(s);
    }
}
#[no_mangle]
pub unsafe extern "C" fn style_get_insert_style(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) -> *mut ME_Style {
    let mut style: *mut ME_Style = core::ptr::null_mut();
    let mut from: *mut ME_Cursor = core::ptr::null_mut();
    let mut to: *mut ME_Cursor = core::ptr::null_mut();
    let mut prev: *mut ME_Run = core::ptr::null_mut();

    if ME_IsSelection(editor) != 0 {
        ME_GetSelection(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
        style = (*(*from).run).style;
    } else if !(*(*editor).pBuffer).pCharStyle.is_null() {
        style = (*(*editor).pBuffer).pCharStyle;
    } else if (*cursor).nOffset == 0 && {
        prev = run_prev((*cursor).run);
        !prev.is_null()
    } {
        style = (*prev).style;
    } else {
        style = (*(*cursor).run).style;
    }

    ME_AddRefStyle(style);
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn ME_SaveTempStyle(mut editor: *mut ME_TextEditor, mut style: *mut ME_Style) {
    let mut old_style: *mut ME_Style = (*(*editor).pBuffer).pCharStyle;
    if !style.is_null() {
        ME_AddRefStyle(style);
    }
    (*(*editor).pBuffer).pCharStyle = style;
    if !old_style.is_null() {
        ME_ReleaseStyle(old_style);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_ClearTempStyle(editor: *mut ME_TextEditor) {
    if (*(*editor).pBuffer).pCharStyle.is_null() {
        return;
    }
    ME_ReleaseStyle((*(*editor).pBuffer).pCharStyle);
    (*(*editor).pBuffer).pCharStyle = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn ME_SetDefaultCharFormat(editor: *mut ME_TextEditor, mod_: *mut CHARFORMAT2W) {
    let mut style: *mut ME_Style = core::ptr::null_mut();
    let def: *mut ME_Style = (*(*editor).pBuffer).pDefaultStyle;

    ASSERT!((*mod_).cbSize as usize == core::mem::size_of::<CHARFORMAT2W>());
    style = ME_ApplyStyle(editor, def, mod_);
    (*def).fmt = (*style).fmt;
    (*def).tm = (*style).tm;
    if !(*def).font_cache.is_null() {
        release_font_cache((*def).font_cache);
        (*def).font_cache = core::ptr::null_mut();
    }
    ScriptFreeCache(core::ptr::addr_of_mut!((*def).script_cache));
    ME_ReleaseStyle(style);
    editor_mark_rewrap_all(editor);
}
