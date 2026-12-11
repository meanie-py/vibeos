use crate::lpk::direction::bidi_direction_table;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(bidi): debug-channel macro, no Rust declaration emitted.
// #define odd(x): function-like macro, inlined by the functions that use it.

// extern const unsigned short bidi_direction_table[];
// Size is not given in this declaration. The definition must be supplied elsewhere
// with the full element list, and it must be declared as `pub static bidi_direction_table: [u16; N]`.

pub const ON: i32 = 0;
pub const L: i32 = 1;
pub const R: i32 = 2;
pub const AN: i32 = 3;
pub const EN: i32 = 4;
pub const AL: i32 = 5;
pub const NSM: i32 = 6;
pub const CS: i32 = 7;
pub const ES: i32 = 8;
pub const ET: i32 = 9;
pub const BN: i32 = 10;
pub const S: i32 = 11;
pub const WS: i32 = 12;
pub const B: i32 = 13;
pub const RLO: i32 = 14;
pub const RLE: i32 = 15;
pub const LRO: i32 = 16;
pub const LRE: i32 = 17;
pub const PDF: i32 = 18;
pub const LRI: i32 = 19;
pub const RLI: i32 = 20;
pub const FSI: i32 = 21;
pub const PDI: i32 = 22;
pub const NI: i32 = ON;

unsafe extern "C" fn get_table_entry(table: *const ::core::ffi::c_ushort, ch: WCHAR) -> ::core::ffi::c_ushort {
    let ch_i: ::core::ffi::c_int = ch as ::core::ffi::c_int;
    return *table.offset(
        (*table.offset(
            (*table.offset((ch_i >> 8) as isize) as ::core::ffi::c_int
                + ((ch_i >> 4) & 0x0f))
                as isize,
        ) as ::core::ffi::c_int
            + (ch_i & 0xf)) as isize,
    );
}

unsafe extern "C" fn classify(lpString: LPCWSTR, chartype: *mut WORD, uCount: DWORD) {
    let mut i: u32 = 0;
    while i < uCount {
        *chartype.offset(i as isize) = get_table_entry(
            &raw const bidi_direction_table as *const u16,
            *lpString.offset(i as isize),
        ) as WORD;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn SetDeferredRun(pval: *mut BYTE, cval: i32, iStart: i32, nval: i32) {
    let mut i: i32 = iStart - 1;
    while i >= iStart - cval {
        *pval.offset(i as isize) = nval as BYTE;
        i -= 1;
    }
}

unsafe extern "C" fn resolveParagraphs(
    mut types: *mut WORD,
    mut cch: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ich: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while ich < cch && *types.offset(ich as isize) as ::core::ffi::c_int != B as ::core::ffi::c_int
    {
        ich += 1;
    }
    if ich < cch && *types.offset(ich as isize) as ::core::ffi::c_int == B as ::core::ffi::c_int {
        let fresh31 = ich;
        ich = ich + 1;
        *types.offset(fresh31 as isize) = BN as WORD;
    }
    return ich;
}

unsafe extern "C" fn resolveLines(pszInput: LPCWSTR, pbrk: *const BOOL, cch: i32) -> i32 {
    /* skip characters not of type LS */
    let mut ich: i32 = 0;
    while ich < cch {
        if *pszInput.offset(ich as isize) == '\n' as u16
            || (!pbrk.is_null() && *pbrk.offset(ich as isize) != 0)
        {
            ich += 1;
            break;
        }
        ich += 1;
    }

    return ich;
}

unsafe extern "C" fn resolveWhitespace(baselevel: ::core::ffi::c_int, pcls: *const WORD, plevel: *mut BYTE, cch: ::core::ffi::c_int) {
    let mut cchrun: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut oldlevel: BYTE = baselevel as BYTE;

    let mut ich: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while ich < cch {
        match *pcls.offset(ich as isize) as ::core::ffi::c_int {
            WS => {
                cchrun += 1;
            }
            RLE
            | LRE
            | LRO
            | RLO
            | PDF
            | LRI
            | RLI
            | FSI
            | PDI
            | BN => {
                *plevel.offset(ich as isize) = oldlevel;
                cchrun += 1;
            }
            S | B => {
                /* reset levels for WS before eot */
                SetDeferredRun(plevel, cchrun, ich, baselevel);
                cchrun = 0 as ::core::ffi::c_int;
                *plevel.offset(ich as isize) = baselevel as BYTE;
            }
            _ => {
                /* any other character breaks the run */
                cchrun = 0 as ::core::ffi::c_int;
            }
        }
        oldlevel = *plevel.offset(ich as isize);
        ich += 1;
    }
    /* reset level before eot */
    SetDeferredRun(plevel, cchrun, ich, baselevel);
}

unsafe extern "C" fn BidiLines(mut baselevel: ::core::ffi::c_int, mut pszOutLine: LPWSTR, mut pszLine: LPCWSTR, mut pclsLine: *const WORD, mut plevelLine: *mut BYTE, mut cchPara: ::core::ffi::c_int, mut pbrk: *const BOOL) {
    let mut cchLine: ::core::ffi::c_int = 0;
    let mut done: ::core::ffi::c_int = 0;
    let mut run: *mut ::core::ffi::c_int;

    run = HeapAlloc(GetProcessHeap(), 0 as DWORD, (cchPara as SIZE_T).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as SIZE_T)) as *mut ::core::ffi::c_int;
    if run.is_null() {
        WARN!("Out of memory\n");
        return;
    }

    loop {
        /* break lines at LS */
        cchLine = resolveLines(pszLine, pbrk, cchPara);

        /* resolve whitespace */
        resolveWhitespace(baselevel, pclsLine, plevelLine, cchLine);

        if !pszOutLine.is_null() {
            let mut i: ::core::ffi::c_int;
            /* reorder each line in place */
            ScriptLayout(cchLine, plevelLine, ::core::ptr::null_mut::<::core::ffi::c_int>(), run);
            i = 0;
            while i < cchLine {
                *pszOutLine.offset((done + *run.offset(i as isize)) as isize) = *pszLine.offset(i as isize);
                i += 1;
            }
        }

        pszLine = pszLine.offset(cchLine as isize);
        plevelLine = plevelLine.offset(cchLine as isize);
        pbrk = pbrk.offset((if !pbrk.is_null() { cchLine } else { 0 }) as isize);
        pclsLine = pclsLine.offset(cchLine as isize);
        cchPara -= cchLine;
        done += cchLine;

        if !(cchPara != 0) {
            break;
        }
    }

    HeapFree(GetProcessHeap(), 0 as DWORD, run as PVOID);
}
#[no_mangle]
pub unsafe extern "C" fn BIDI_Reorder(hDC: HDC, lpString: LPCWSTR, uCount: INT, dwFlags: DWORD, dwWineGCP_Flags: DWORD, lpOutString: LPWSTR, uCountOut: INT, lpOrder: *mut UINT, lpGlyphs: *mut *mut WORD, cGlyphs: *mut INT) -> BOOL {
    let mut chartype: *mut WORD = core::ptr::null_mut();
    let mut levels: *mut BYTE = core::ptr::null_mut();
    let mut i: INT = 0;
    let mut done: INT = 0;
    let mut glyph_i: u32 = 0;
    let mut is_complex: BOOL = 0;

    let mut maxItems: INT = 0;
    let mut nItems: INT = 0;
    let mut Control: SCRIPT_CONTROL = core::mem::zeroed();
    let mut State: SCRIPT_STATE = core::mem::zeroed();
    let mut pItems: *mut SCRIPT_ITEM = core::ptr::null_mut();
    let mut res: HRESULT = 0;
    let mut psc: SCRIPT_CACHE = core::ptr::null_mut();
    let mut run_glyphs: *mut WORD = core::ptr::null_mut();
    let mut pwLogClust: *mut WORD = core::ptr::null_mut();
    let mut psva: *mut SCRIPT_VISATTR = core::ptr::null_mut();
    let mut cMaxGlyphs: DWORD = 0;
    let mut doGlyphs: BOOL = (TRUE) as BOOL;

    memset(
        core::ptr::addr_of_mut!(Control) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SCRIPT_CONTROL>() as usize,
    );
    memset(
        core::ptr::addr_of_mut!(State) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<SCRIPT_STATE>() as usize,
    );
    if !lpGlyphs.is_null() {
        *lpGlyphs = core::ptr::null_mut();
    }

    if (dwFlags & GCP_REORDER) == 0 {
        return (FALSE) as BOOL;
    }

    if !lpOutString.is_null() && uCountOut < uCount {
        return (FALSE) as BOOL;
    }

    chartype = HeapAlloc(
        GetProcessHeap(),
        0,
        (uCount as SIZE_T).wrapping_mul(core::mem::size_of::<WORD>() as SIZE_T),
    ) as *mut WORD;
    if chartype.is_null() {
        WARN!("Out of memory\n");
        return (FALSE) as BOOL;
    }

    if !lpOutString.is_null() {
        memcpy(
            lpOutString as *mut core::ffi::c_void,
            lpString as *const core::ffi::c_void,
            ((uCount as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        );
    }

    is_complex = (FALSE) as BOOL;
    i = 0;
    while i < uCount && is_complex == 0 {
        if ((*lpString.offset(i as isize) as INT) >= 0x900
            && (*lpString.offset(i as isize) as INT) <= 0xfff)
            || ((*lpString.offset(i as isize) as INT) >= 0x1cd0
                && (*lpString.offset(i as isize) as INT) <= 0x1cff)
            || ((*lpString.offset(i as isize) as INT) >= 0xa840
                && (*lpString.offset(i as isize) as INT) <= 0xa8ff)
        {
            is_complex = (TRUE) as BOOL;
        }
        i += 1;
    }

    /* Verify reordering will be required */
    if (WINE_GCPW_FORCE_RTL == (dwWineGCP_Flags & WINE_GCPW_DIR_MASK))
        || ((dwWineGCP_Flags & WINE_GCPW_DIR_MASK) == WINE_GCPW_LOOSE_RTL)
    {
        State.set_uBidiLevel((1) as WORD);
    } else if is_complex == 0 {
        done = 1;
        classify(lpString, chartype, uCount as DWORD);
        i = 0;
        while i < uCount {
            match *chartype.offset(i as isize) as INT {
                2 /* R */ | AL | RLE | RLO => {
                    done = 0;
                }
                _ => {}
            }
            i += 1;
        }
        if done != 0 {
            HeapFree(
                GetProcessHeap(),
                0,
                chartype as PVOID,
            );
            if !lpOrder.is_null() {
                i = 0;
                while i < uCount {
                    *lpOrder.offset(i as isize) = i as UINT;
                    i += 1;
                }
            }
            // DIVERGES FROM THE C: this fast path (no RTL character, nothing to reorder) returns
            // TRUE without writing *cGlyphs, and both callers declare their count uninitialized,
            // so LpkGetCharacterPlacement handed back stack garbage as nGlyphs (0xFFFFFFFF on
            // arm64, 0 on amd64; modrun suite `lpk`). The string went through unchanged, one
            // glyph per character, so the count is uCount -- what the shaping path's glyph_i
            // counts for the same text.
            if !cGlyphs.is_null() {
                *cGlyphs = uCount;
            }
            return (TRUE) as BOOL;
        }
    }

    levels = HeapAlloc(
        GetProcessHeap(),
        0,
        (uCount as SIZE_T).wrapping_mul(core::mem::size_of::<BYTE>() as SIZE_T),
    ) as *mut BYTE;
    if levels.is_null() {
        WARN!("Out of memory\n");
        HeapFree(
            GetProcessHeap(),
            0,
            chartype as PVOID,
        );
        return (FALSE) as BOOL;
    }

    maxItems = 5;
    pItems = HeapAlloc(
        GetProcessHeap(),
        0,
        (maxItems as SIZE_T).wrapping_mul(core::mem::size_of::<SCRIPT_ITEM>() as SIZE_T),
    ) as *mut SCRIPT_ITEM;
    if pItems.is_null() {
        WARN!("Out of memory\n");
        HeapFree(
            GetProcessHeap(),
            0,
            chartype as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0,
            levels as PVOID,
        );
        return (FALSE) as BOOL;
    }

    if !lpGlyphs.is_null() {
        cMaxGlyphs = ((3 * uCount / 2
            + 16) as DWORD);
        run_glyphs = HeapAlloc(
            GetProcessHeap(),
            0,
            (core::mem::size_of::<WORD>() as SIZE_T).wrapping_mul(cMaxGlyphs as SIZE_T),
        ) as *mut WORD;
        if run_glyphs.is_null() {
            WARN!("Out of memory\n");
            HeapFree(
                GetProcessHeap(),
                0,
                chartype as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                levels as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                pItems as PVOID,
            );
            return (FALSE) as BOOL;
        }
        pwLogClust = HeapAlloc(
            GetProcessHeap(),
            0,
            (core::mem::size_of::<WORD>() as SIZE_T).wrapping_mul(uCount as SIZE_T),
        ) as *mut WORD;
        if pwLogClust.is_null() {
            WARN!("Out of memory\n");
            HeapFree(
                GetProcessHeap(),
                0,
                chartype as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                levels as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                pItems as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                run_glyphs as PVOID,
            );
            return (FALSE) as BOOL;
        }
        psva = HeapAlloc(
            GetProcessHeap(),
            0,
            (core::mem::size_of::<SCRIPT_VISATTR>() as SIZE_T).wrapping_mul(uCount as SIZE_T),
        ) as *mut SCRIPT_VISATTR;
        if psva.is_null() {
            WARN!("Out of memory\n");
            HeapFree(
                GetProcessHeap(),
                0,
                chartype as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                levels as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                pItems as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                run_glyphs as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                pwLogClust as PVOID,
            );
            return (FALSE) as BOOL;
        }
    }

    done = 0;
    glyph_i = 0;
    while done < uCount {
        let mut j: INT = 0;
        classify(
            lpString.offset(done as isize),
            chartype,
            (uCount - done) as DWORD,
        );
        /* limit text to first block */
        i = resolveParagraphs(chartype, uCount - done) as INT;
        j = 0;
        while j < i {
            match *chartype.offset(j as isize) as INT {
                13 /* B */ | 11 /* S */ | WS | ON => {
                    *chartype.offset(j as isize) = NI as WORD;
                }
                _ => {}
            }
            j += 1;
        }

        if (dwWineGCP_Flags & WINE_GCPW_DIR_MASK) == WINE_GCPW_LOOSE_RTL {
            State.set_uBidiLevel((1) as WORD);
        } else if (dwWineGCP_Flags & WINE_GCPW_DIR_MASK) == WINE_GCPW_LOOSE_LTR {
            State.set_uBidiLevel((0) as WORD);
        }

        if (dwWineGCP_Flags & WINE_GCPW_LOOSE_MASK) != 0 {
            j = 0;
            while j < i {
                if *chartype.offset(j as isize) as INT == 1 /* L */ {
                    State.set_uBidiLevel((0) as WORD);
                    break;
                } else if *chartype.offset(j as isize) as INT == 2 /* R */
                    || *chartype.offset(j as isize) as INT == AL
                {
                    State.set_uBidiLevel((1) as WORD);
                    break;
                } else {
                    j += 1;
                }
            }
        }

        res = ScriptItemize(
            lpString.offset(done as isize),
            i,
            maxItems,
            core::ptr::addr_of_mut!(Control),
            core::ptr::addr_of_mut!(State),
            pItems,
            core::ptr::addr_of_mut!(nItems),
        );
        while res == E_OUTOFMEMORY {
            maxItems = maxItems * 2;
            pItems = HeapReAlloc(
                GetProcessHeap(),
                0,
                pItems as PVOID,
                (core::mem::size_of::<SCRIPT_ITEM>() as SIZE_T).wrapping_mul(maxItems as SIZE_T),
            ) as *mut SCRIPT_ITEM;
            if pItems.is_null() {
                WARN!("Out of memory\n");
                HeapFree(
                    GetProcessHeap(),
                    0,
                    chartype as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    levels as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    run_glyphs as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    pwLogClust as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    psva as PVOID,
                );
                return (FALSE) as BOOL;
            }
            res = ScriptItemize(
                lpString.offset(done as isize),
                i,
                maxItems,
                core::ptr::addr_of_mut!(Control),
                core::ptr::addr_of_mut!(State),
                pItems,
                core::ptr::addr_of_mut!(nItems),
            );
        }

        if !lpOutString.is_null() || !lpOrder.is_null() {
            j = 0;
            while j < nItems {
                let mut k: INT = 0;
                k = (*pItems.offset(j as isize)).iCharPos;
                while k
                    < (*pItems.offset((j + 1) as isize)).iCharPos
                {
                    *levels.offset(k as isize) =
                        (*pItems.offset(j as isize)).a.s.uBidiLevel() as BYTE;
                    k += 1;
                }
                j += 1;
            }
        }

        if !lpOutString.is_null() {
            /* assign directional types again, but for WS, S this time */
            classify(lpString.offset(done as isize), chartype, i as DWORD);

            BidiLines(
                State.uBidiLevel() as INT,
                lpOutString.offset(done as isize),
                lpString.offset(done as isize),
                chartype,
                levels,
                i,
                core::ptr::null(),
            );
        }

        if !lpOrder.is_null() {
            let mut k_0: INT = 0;
            let mut lastgood: INT = 0;
            lastgood = 0;
            j = lastgood;
            while j < i {
                if *levels.offset(j as isize) as INT
                    != *levels.offset(lastgood as isize) as INT
                {
                    j -= 1;
                    if odd!(*levels.offset(lastgood as isize) as INT) != 0 {
                        k_0 = j;
                        while k_0 >= lastgood {
                            *lpOrder.offset((done + k_0) as isize) =
                                (done + j - k_0) as UINT;
                            k_0 -= 1;
                        }
                    } else {
                        k_0 = lastgood;
                        while k_0 <= j {
                            *lpOrder.offset((done + k_0) as isize) =
                                (done + k_0) as UINT;
                            k_0 += 1;
                        }
                    }
                    j += 1;
                    lastgood = j;
                }
                j += 1;
            }
            if odd!(*levels.offset(lastgood as isize) as INT) != 0 {
                k_0 = j - 1;
                while k_0 >= lastgood {
                    *lpOrder.offset((done + k_0) as isize) =
                        (done + j - 1 - k_0) as UINT;
                    k_0 -= 1;
                }
            } else {
                k_0 = lastgood;
                while k_0 < j {
                    *lpOrder.offset((done + k_0) as isize) =
                        (done + k_0) as UINT;
                    k_0 += 1;
                }
            }
        }

        if !lpGlyphs.is_null() && doGlyphs != 0 {
            let mut runOrder: *mut BYTE = core::ptr::null_mut();
            let mut visOrder: *mut INT = core::ptr::null_mut();
            let mut curItem: *mut SCRIPT_ITEM = core::ptr::null_mut();

            runOrder = HeapAlloc(
                GetProcessHeap(),
                0,
                (maxItems as SIZE_T).wrapping_mul(core::mem::size_of::<BYTE>() as SIZE_T),
            ) as *mut BYTE;
            visOrder = HeapAlloc(
                GetProcessHeap(),
                0,
                (maxItems as SIZE_T).wrapping_mul(core::mem::size_of::<INT>() as SIZE_T),
            ) as *mut INT;
            if runOrder.is_null() || visOrder.is_null() {
                WARN!("Out of memory\n");
                HeapFree(
                    GetProcessHeap(),
                    0,
                    runOrder as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    visOrder as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    chartype as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    levels as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    pItems as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    psva as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0,
                    pwLogClust as PVOID,
                );
                return (FALSE) as BOOL;
            }

            j = 0;
            while j < nItems {
                *runOrder.offset(j as isize) =
                    (*pItems.offset(j as isize)).a.s.uBidiLevel() as BYTE;
                j += 1;
            }

            ScriptLayout(
                nItems,
                runOrder,
                visOrder,
                core::ptr::null_mut(),
            );

            j = 0;
            while j < nItems {
                let mut k_1: INT = 0;
                let mut cChars: INT = 0;
                let mut cOutGlyphs: INT = 0;
                curItem = pItems.offset(*visOrder.offset(j as isize) as isize);

                cChars = (*pItems
                    .offset((*visOrder.offset(j as isize) + 1) as isize))
                    .iCharPos
                    - (*curItem).iCharPos;

                res = ScriptShape(
                    hDC,
                    core::ptr::addr_of_mut!(psc),
                    lpString
                        .offset(done as isize)
                        .offset((*curItem).iCharPos as isize),
                    cChars,
                    cMaxGlyphs as INT,
                    core::ptr::addr_of_mut!((*curItem).a),
                    run_glyphs,
                    pwLogClust,
                    psva,
                    core::ptr::addr_of_mut!(cOutGlyphs),
                );
                while res == E_OUTOFMEMORY {
                    cMaxGlyphs = cMaxGlyphs.wrapping_mul(2 as DWORD);
                    run_glyphs = HeapReAlloc(
                        GetProcessHeap(),
                        0,
                        run_glyphs as PVOID,
                        (core::mem::size_of::<WORD>() as SIZE_T)
                            .wrapping_mul(cMaxGlyphs as SIZE_T),
                    ) as *mut WORD;
                    if run_glyphs.is_null() {
                        WARN!("Out of memory\n");
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            runOrder as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            visOrder as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            chartype as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            levels as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            pItems as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            psva as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            pwLogClust as PVOID,
                        );
                        HeapFree(
                            GetProcessHeap(),
                            0,
                            *lpGlyphs as PVOID,
                        );
                        ScriptFreeCache(core::ptr::addr_of_mut!(psc));
                        *lpGlyphs = core::ptr::null_mut();
                        return (FALSE) as BOOL;
                    }
                    res = ScriptShape(
                        hDC,
                        core::ptr::addr_of_mut!(psc),
                        lpString
                            .offset(done as isize)
                            .offset((*curItem).iCharPos as isize),
                        cChars,
                        cMaxGlyphs as INT,
                        core::ptr::addr_of_mut!((*curItem).a),
                        run_glyphs,
                        pwLogClust,
                        psva,
                        core::ptr::addr_of_mut!(cOutGlyphs),
                    );
                }
                if res != 0 {
                    if res == USP_E_SCRIPT_NOT_IN_FONT {
                        TRACE!("Unable to shape with currently selected font\n");
                    } else {
                        FIXME!("Unable to shape string (%x)\n", res);
                    }
                    j = nItems;
                    doGlyphs = FALSE as BOOL;
                    HeapFree(
                        GetProcessHeap(),
                        0,
                        *lpGlyphs as PVOID,
                    );
                    *lpGlyphs = core::ptr::null_mut();
                } else {
                    if !(*lpGlyphs).is_null() {
                        *lpGlyphs = HeapReAlloc(
                            GetProcessHeap(),
                            0,
                            *lpGlyphs as PVOID,
                            (core::mem::size_of::<WORD>() as SIZE_T).wrapping_mul(
                                glyph_i.wrapping_add(cOutGlyphs as u32) as SIZE_T,
                            ),
                        ) as *mut WORD;
                    } else {
                        *lpGlyphs = HeapAlloc(
                            GetProcessHeap(),
                            0,
                            (core::mem::size_of::<WORD>() as SIZE_T).wrapping_mul(
                                glyph_i.wrapping_add(cOutGlyphs as u32) as SIZE_T,
                            ),
                        ) as *mut WORD;
                    }
                    k_1 = 0;
                    while k_1 < cOutGlyphs {
                        *(*lpGlyphs).offset(glyph_i.wrapping_add(k_1 as u32) as isize) =
                            *run_glyphs.offset(k_1 as isize);
                        k_1 += 1;
                    }
                    glyph_i = glyph_i.wrapping_add(cOutGlyphs as u32);
                }
                j += 1;
            }
            HeapFree(
                GetProcessHeap(),
                0,
                runOrder as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0,
                visOrder as PVOID,
            );
        }

        done += i;
    }
    if !cGlyphs.is_null() {
        *cGlyphs = glyph_i as INT;
    }

    HeapFree(
        GetProcessHeap(),
        0,
        chartype as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        levels as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        pItems as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        run_glyphs as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        pwLogClust as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0,
        psva as PVOID,
    );
    ScriptFreeCache(core::ptr::addr_of_mut!(psc));
    return (TRUE) as BOOL;
}
