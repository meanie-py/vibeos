use crate::riched20::run::ME_CanJoinRuns;
use crate::riched20::run::ME_CharFromPointContext;
use crate::riched20::run::ME_CheckCharOffsets;
use crate::riched20::context::ME_DestroyContext;
use crate::riched20::list::ME_DestroyDisplayItem;
use crate::riched20::run::ME_GetRunSizeCommon;
use crate::riched20::context::ME_InitContext;
use crate::riched20::list::ME_InsertBefore;
use crate::riched20::list::ME_MakeDI;
use crate::riched20::run::ME_PointFromCharContext;
use crate::riched20::list::ME_Remove;
use crate::riched20::run::ME_UpdateRunFlags;
use crate::riched20::para::get_total_width;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_in_table;
use crate::riched20::para::para_next;
use crate::riched20::para::para_num_init;
use crate::riched20::run::run_join;
use crate::riched20::run::run_next;
use crate::riched20::run::run_prev;
use crate::riched20::run::run_split;
use crate::riched20::style::select_style;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(richedit): debug channel is handled by the crate's DPRINT macros.

#[repr(C)]
pub struct ME_WrapContext {
    pub style: *mut ME_Style,
    pub context: *mut ME_Context,
    pub nLeftMargin: i32,
    pub nRightMargin: i32,
    pub nFirstMargin: i32,
    pub nParaNumOffset: i32,
    pub nAvailWidth: i32,
    pub nRow: i32,
    pub pt: POINT,
    pub bOverflown: BOOL,
    pub bWordWrap: BOOL,
    pub para: *mut ME_Paragraph,
    pub pRowStart: *mut ME_Run,
    pub pLastSplittableRun: *mut ME_Run,
}

#[repr(C)]
pub struct repaint_range {
    pub start: *mut ME_Paragraph,
    pub end: *mut ME_Paragraph,
}

unsafe extern "C" fn get_run_glyph_buffers(run: *mut ME_Run) -> BOOL {
    free((*run).glyphs as *mut ::core::ffi::c_void);
    (*run).glyphs = malloc(
        ((*run).max_glyphs as usize).wrapping_mul(
            (::core::mem::size_of::<WORD>() as usize)
                .wrapping_add(::core::mem::size_of::<SCRIPT_VISATTR>() as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_add(::core::mem::size_of::<GOFFSET>() as usize),
        ),
    ) as *mut WORD;
    if (*run).glyphs.is_null() {
        return (FALSE) as BOOL;
    }

    (*run).vis_attrs = ((*run).glyphs as *mut ::core::ffi::c_char).offset(
        ((*run).max_glyphs as usize).wrapping_mul(::core::mem::size_of::<WORD>() as usize) as isize,
    ) as *mut SCRIPT_VISATTR;
    (*run).advances = ((*run).glyphs as *mut ::core::ffi::c_char).offset(
        ((*run).max_glyphs as usize).wrapping_mul(
            (::core::mem::size_of::<WORD>() as usize)
                .wrapping_add(::core::mem::size_of::<SCRIPT_VISATTR>() as usize),
        ) as isize,
    ) as *mut ::core::ffi::c_int;
    (*run).offsets = ((*run).glyphs as *mut ::core::ffi::c_char).offset(
        ((*run).max_glyphs as usize).wrapping_mul(
            (::core::mem::size_of::<WORD>() as usize)
                .wrapping_add(::core::mem::size_of::<SCRIPT_VISATTR>() as usize)
                .wrapping_add(::core::mem::size_of::<::core::ffi::c_int>() as usize),
        ) as isize,
    ) as *mut GOFFSET;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn shape_run(mut c: *mut ME_Context, mut run: *mut ME_Run) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: core::ffi::c_int = 0;
    if (*run).glyphs.is_null() {
        (*run).max_glyphs = (1.5f64 * (*run).len as f64
            + 16 as f64) as core::ffi::c_int;
        (*run).max_glyphs = ((*run).max_glyphs + 7) & !7;
        get_run_glyph_buffers(run);
    }

    if (*run).max_clusters < (*run).len {
        free((*run).clusters as *mut core::ffi::c_void);
        (*run).max_clusters = (*run).len * 2;
        (*run).clusters = malloc(
            ((*run).max_clusters as usize)
                .wrapping_mul(core::mem::size_of::<WORD>()),
        ) as *mut WORD;
    }

    select_style(c, (*run).style);
    while 1 != 0 {
        hr = ScriptShape(
            (*c).hDC,
            core::ptr::addr_of_mut!((*(*run).style).script_cache),
            get_text(run, 0),
            (*run).len,
            (*run).max_glyphs,
            core::ptr::addr_of_mut!((*run).script_analysis),
            (*run).glyphs,
            (*run).clusters,
            (*run).vis_attrs,
            core::ptr::addr_of_mut!((*run).num_glyphs),
        );
        if hr != E_OUTOFMEMORY {
            break;
        }
        if (*run).max_glyphs > 10 * (*run).len {
            break;
        }
        (*run).max_glyphs *= 2;
        get_run_glyph_buffers(run);
    }

    if hr >= 0 {
        hr = ScriptPlace(
            (*c).hDC,
            core::ptr::addr_of_mut!((*(*run).style).script_cache),
            (*run).glyphs,
            (*run).num_glyphs,
            (*run).vis_attrs,
            core::ptr::addr_of_mut!((*run).script_analysis),
            (*run).advances,
            (*run).offsets,
            core::ptr::null_mut(),
        );
    }

    if hr >= 0 {
        i = 0;
        (*run).nWidth = 0;
        while i < (*run).num_glyphs {
            (*run).nWidth += *(*run).advances.offset(i as isize);
            i += 1;
        }
    }

    return hr;
}

unsafe extern "C" fn calc_run_extent(
    c: *mut ME_Context,
    para: *const ME_Paragraph,
    startx: i32,
    run: *mut ME_Run,
) {
    if (*run).nFlags & (MERF_HIDDEN as i32) != 0 {
        (*run).nWidth = 0;
    } else {
        let mut size: SIZE = ME_GetRunSizeCommon(
            c,
            para,
            run,
            (*run).len,
            startx,
            core::ptr::addr_of_mut!((*run).nAscent),
            core::ptr::addr_of_mut!((*run).nDescent),
        );
        (*run).nWidth = size.cx;
    }
}

unsafe extern "C" fn split_run_extents(wc: *mut ME_WrapContext, run: *mut ME_Run, nVChar: i32) -> *mut ME_Run {
    let editor: *mut ME_TextEditor = (*(*wc).context).editor;
    let mut run2: *mut ME_Run = core::ptr::null_mut();
    let mut cursor: ME_Cursor = ME_Cursor {
        para: (*wc).para,
        run: run,
        nOffset: nVChar,
    };

    assert!((*run).nCharOfs != -1);
    ME_CheckCharOffsets(editor);

    TRACE!(
        "Before split: %s(%ld, %ld)\n",
        debugstr_run(run),
        (*run).pt.x,
        (*run).pt.y
    );

    run_split(editor, core::ptr::addr_of_mut!(cursor));

    run2 = cursor.run;
    (*run2).script_analysis = (*run).script_analysis;

    shape_run((*wc).context, run);
    shape_run((*wc).context, run2);
    calc_run_extent(
        (*wc).context,
        (*wc).para,
        if (*wc).nRow != 0 {
            (*wc).nLeftMargin
        } else {
            (*wc).nFirstMargin
        },
        run,
    );

    (*run2).pt.x = (*run).pt.x + (*run).nWidth;
    (*run2).pt.y = (*run).pt.y;

    ME_CheckCharOffsets(editor);

    TRACE!(
        "After split: %s(%ld, %ld), %s(%ld, %ld)\n",
        debugstr_run(run),
        (*run).pt.x,
        (*run).pt.y,
        debugstr_run(run2),
        (*run2).pt.x,
        (*run2).pt.y
    );

    return cursor.run;
}

unsafe extern "C" fn find_split_point(c: *mut ME_Context, cx: i32, run: *mut ME_Run) -> i32 {
    if (*run).len == 0 || cx <= 0 {
        return 0;
    }
    return ME_CharFromPointContext(c, cx, run, (FALSE) as BOOL, (FALSE) as BOOL);
}

unsafe extern "C" fn row_create(height: i32, baseline: i32, width: i32) -> *mut ME_Row {
    let item: *mut ME_DisplayItem = ME_MakeDI(diStartRow);

    (*item).member.row.nHeight = height;
    (*item).member.row.nBaseline = baseline;
    (*item).member.row.nWidth = width;
    return core::ptr::addr_of_mut!((*item).member.row);
}

unsafe extern "C" fn ME_BeginRow(mut wc: *mut ME_WrapContext) {
    let mut cell: *mut ME_Cell = ::core::ptr::null_mut::<ME_Cell>();
    (*wc).pRowStart = ::core::ptr::null_mut::<ME_Run>();
    (*wc).bOverflown = FALSE as BOOL;
    (*wc).pLastSplittableRun = ::core::ptr::null_mut::<ME_Run>();
    (*wc).bWordWrap = (*(*(*wc).context).editor).bWordWrap;
    if (*(*wc).para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int) != 0 {
        (*wc).nAvailWidth = 0 as ::core::ffi::c_int;
        (*wc).bWordWrap = FALSE as BOOL;
        if (*(*wc).para).nFlags & (MEPF_ROWEND as i32) != 0 {
            cell = table_row_end_cell((*wc).para);
            (*cell).nWidth = 0 as ::core::ffi::c_int;
        }
    } else if !para_cell((*wc).para).is_null() {
        let mut width: ::core::ffi::c_int = 0;
        cell = para_cell((*wc).para);
        width = (*cell).nRightBoundary;
        if !cell_prev(cell).is_null() {
            width -= (*cell_prev(cell)).nRightBoundary;
        } else {
            let mut rowIndent: ::core::ffi::c_int =
                (*table_row_end((*wc).para)).fmt.dxStartIndent as ::core::ffi::c_int;
            width -= rowIndent;
        }
        (*cell).nWidth = max!(
            ME_twips2pointsX((*wc).context, width),
            0 as ::core::ffi::c_int,
        );

        (*wc).nAvailWidth = (*cell).nWidth
            - (if (*wc).nRow != 0 {
                (*wc).nLeftMargin
            } else {
                (*wc).nFirstMargin
            })
            - (*wc).nRightMargin;
        (*wc).bWordWrap = TRUE as BOOL;
    } else {
        (*wc).nAvailWidth = (*(*wc).context).nAvailWidth
            - (if (*wc).nRow != 0 {
                (*wc).nLeftMargin
            } else {
                (*wc).nFirstMargin
            })
            - (*wc).nRightMargin;
    }
    (*wc).pt.x = (*(*wc).context).pt.x;
    if (*(*(*wc).context).editor).bEmulateVersion10() as ::core::ffi::c_int != 0
        && para_in_table((*wc).para) != 0
    {
        /* Shift the text down because of the border. */
        (*wc).pt.y += 1;
    }
}

unsafe extern "C" fn layout_row(start: *mut ME_Run, last: *mut ME_Run) {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int;
    let mut num_runs: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_int; 16 * 5] = [0; 16 * 5];
    let mut vis_to_log: *mut ::core::ffi::c_int = core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_int;
    let mut log_to_vis: *mut ::core::ffi::c_int = core::ptr::null_mut();
    let mut widths: *mut ::core::ffi::c_int = core::ptr::null_mut();
    let mut pos: *mut ::core::ffi::c_int = core::ptr::null_mut();
    let mut levels: *mut BYTE = core::ptr::null_mut();
    let mut found_black: BOOL = (FALSE as i32);

    run = last;
    while !run.is_null() {
        if found_black == 0 {
            found_black = (((*run).nFlags & (MERF_WHITESPACE as ::core::ffi::c_int | MERF_ENDPARA as ::core::ffi::c_int)) == 0) as ::core::ffi::c_int as BOOL;
        }
        if found_black != 0 {
            num_runs += 1;
        }
        if run == start {
            break;
        }
        run = run_prev(run);
    }

    if num_runs == 0 {
        return;
    }

    if (num_runs as usize) > ARRAY_SIZE!(buf) as usize / (5 as usize) {
        vis_to_log = malloc(
            (num_runs as usize)
                * core::mem::size_of::<::core::ffi::c_int>()
                * (5 as usize),
        ) as *mut ::core::ffi::c_int;
    }

    log_to_vis = vis_to_log.offset(num_runs as isize);
    widths = vis_to_log.offset((2 * num_runs) as isize);
    pos = vis_to_log.offset((3 * num_runs) as isize);
    levels = vis_to_log.offset((4 * num_runs) as isize) as *mut BYTE;

    i = 0;
    run = start;
    while i < num_runs {
        *levels.offset(i as isize) = (*run).script_analysis.s.uBidiLevel() as BYTE;
        *widths.offset(i as isize) = (*run).nWidth;
        i += 1;
        run = run_next(run);
    }

    ScriptLayout(num_runs, levels, vis_to_log, log_to_vis);

    *pos.offset(0 as isize) = (*(*run).para).pt.x as ::core::ffi::c_int;
    i = 1;
    while i < num_runs {
        *pos.offset(i as isize) = *pos.offset((i - 1) as isize)
            + *widths.offset(*vis_to_log.offset((i - 1) as isize) as isize);
        i += 1;
    }

    i = 0;
    run = start;
    while i < num_runs {
        (*run).pt.x = *pos.offset(*log_to_vis.offset(i as isize) as isize) as LONG;
        i += 1;
        run = run_next(run);
    }

    if vis_to_log != core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_int {
        free(vis_to_log as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn ME_InsertRowStart(wc: *mut ME_WrapContext, last: *mut ME_Run) {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut row: *mut ME_Row = core::ptr::null_mut();
    let mut bSkippingSpaces: BOOL = (TRUE as i32);
    let mut ascent: c_int = 0;
    let mut descent: c_int = 0;
    let mut width: c_int = 0;
    let mut shift: c_int = 0;
    let mut align: c_int = 0;

    /* Include height of para numbering label */
    if (*wc).nRow == 0 && (*(*wc).para).fmt.wNumbering as c_int != 0 {
        ascent = (*(*(*wc).para).para_num.style).tm.tmAscent as c_int;
        descent = (*(*(*wc).para).para_num.style).tm.tmDescent as c_int;
    }

    run = last;
    while !run.is_null() {
        /* ENDPARA run shouldn't affect row height, except if it's the only run in the paragraph */
        if run == (*wc).pRowStart || ((*run).nFlags & (MERF_ENDPARA as i32)) == 0 {
            if (*run).nAscent > ascent {
                ascent = (*run).nAscent;
            }
            if (*run).nDescent > descent {
                descent = (*run).nDescent;
            }
            if bSkippingSpaces != 0 {
                /* Exclude space characters from run width.
                 * Other whitespace or delimiters are not treated this way. */
                let mut len: c_int = (*run).len;
                let mut text: *mut WCHAR = get_text(run, len - 1);

                assert!(((len) != 0));
                if ((!(*run).nFlags) & (MERF_GRAPHICS as i32)) != 0 {
                    while len != 0 && {
                        let fresh = text;
                        text = text.offset(-1);
                        *fresh as c_int == ' ' as c_int
                    } {
                        len -= 1;
                    }
                }
                if len != 0 {
                    if len == (*run).len {
                        width += (*run).nWidth;
                    } else {
                        width += ME_PointFromCharContext((*wc).context, run, len, (FALSE) as BOOL);
                    }
                }
                bSkippingSpaces = (len == 0) as c_int as BOOL;
            } else if ((*run).nFlags & (MERF_ENDPARA as i32)) == 0 {
                width += (*run).nWidth;
            }
        }
        if run == (*wc).pRowStart {
            break;
        }
        run = run_prev(run);
    }

    (*(*wc).para).nWidth = max!((*(*wc).para).nWidth, width);
    row = row_create(ascent + descent, ascent, width);
    if (*(*(*wc).context).editor).bEmulateVersion10() != 0 /* v1.0 - 3.0 */
        && ((*(*wc).para).fmt.dwMask & PFM_TABLE) != 0
        && ((*(*wc).para).fmt.wEffects as c_int & (PFE_TABLE as i32)) != 0
    {
        /* The text was shifted down in ME_BeginRow so move the wrap context
         * back to where it should be. */
        (*wc).pt.y -= 1;
        /* The height of the row is increased by the borders. */
        (*row).nHeight += 2;
    }
    (*row).pt = (*wc).pt;
    (*row).nLMargin = if (*wc).nRow == 0 { (*wc).nFirstMargin } else { (*wc).nLeftMargin };
    (*row).nRMargin = (*wc).nRightMargin;
    assert!((((*(*wc).para).fmt.dwMask & PFM_ALIGNMENT) != 0));
    align = (*(*wc).para).fmt.wAlignment as c_int;
    if align == (PFA_CENTER as c_int) {
        shift = max!(((*wc).nAvailWidth - width) / 2, 0);
    }
    if align == (PFA_RIGHT as c_int) {
        shift = max!((*wc).nAvailWidth - width, 0);
    }

    if (*(*wc).para).nFlags & (MEPF_COMPLEX as i32) != 0 {
        layout_row((*wc).pRowStart, last);
    }

    (*row).pt.x = ((*row).nLMargin + shift) as LONG;

    run = (*wc).pRowStart;
    while !run.is_null() {
        (*run).pt.x += ((*row).nLMargin + shift) as LONG;
        if run == last {
            break;
        }
        run = run_next(run);
    }

    if (*wc).nRow == 0 && (*(*wc).para).fmt.wNumbering as c_int != 0 {
        (*(*wc).para).para_num.pt.x = ((*wc).nParaNumOffset + shift) as LONG;
        (*(*wc).para).para_num.pt.y = (*wc).pt.y + (*row).nBaseline as LONG;
    }

    ME_InsertBefore(run_get_di((*wc).pRowStart), row_get_di(row));
    (*wc).nRow += 1;
    (*wc).pt.y += (*row).nHeight as LONG;
    ME_BeginRow(wc);
}

unsafe extern "C" fn ME_WrapEndParagraph(wc: *mut ME_WrapContext) {
    if !(*wc).pRowStart.is_null() {
        ME_InsertRowStart(wc, (*(*wc).para).eop_run);
    }

    if (*(*(*wc).context).editor).bEmulateVersion10() != 0
        && (*(*wc).para).fmt.dwMask & PFM_TABLE != 0
        && (*(*wc).para).fmt.wEffects as i32 & (PFE_TABLE as i32) != 0
    {
        (*wc).pt.y -= 1;
    }
}

unsafe extern "C" fn ME_WrapSizeRun(wc: *mut ME_WrapContext, run: *mut ME_Run) {
    ME_UpdateRunFlags((*(*wc).context).editor, run);

    calc_run_extent(
        (*wc).context,
        (*wc).para,
        if (*wc).nRow != 0 {
            (*wc).nLeftMargin
        } else {
            (*wc).nFirstMargin
        },
        run,
    );
}

unsafe extern "C" fn find_non_whitespace(s: *const WCHAR, len: i32, start: i32) -> i32 {
    let mut i: i32;
    i = start;
    while i < len && ME_IsWSpace(*s.offset(i as isize)) != 0 {
        i += 1;
    }

    return i;
}

unsafe extern "C" fn reverse_find_non_whitespace(s: *const WCHAR, start: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = start;
    while i > 0 && ME_IsWSpace(*s.offset((i - 1) as isize)) != 0 {
        i -= 1;
    }

    return i;
}

unsafe extern "C" fn reverse_find_whitespace(s: *const WCHAR, start: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int;
    i = start;
    while i > 0 && ME_IsWSpace(*s.offset((i - 1) as isize)) == 0 {
        i -= 1;
    }
    return i;
}

unsafe extern "C" fn ME_MaximizeSplit(
    mut wc: *mut ME_WrapContext,
    mut run: *mut ME_Run,
    mut i: ::core::ffi::c_int,
) -> *mut ME_Run {
    let mut new_run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
    let mut iter: *mut ME_Run = run;
    let mut j: ::core::ffi::c_int = 0;
    if i == 0 {
        return ::core::ptr::null_mut::<ME_Run>();
    }
    j = reverse_find_non_whitespace(
        get_text(run, 0),
        i,
    );
    if j > 0 {
        new_run = split_run_extents(wc, iter, j);
        (*wc).pt.x += (*iter).nWidth;
        return new_run;
    } else {
        new_run = iter;
        while iter != (*wc).pRowStart {
            iter = run_prev(iter);
            if ((*iter).nFlags & (MERF_WHITESPACE as i32)) != 0 {
                new_run = iter;
                continue;
            }
            if ((*iter).nFlags & (MERF_ENDWHITE as i32)) != 0 {
                i = reverse_find_non_whitespace(
                    get_text(iter, 0),
                    (*iter).len,
                );
                new_run = split_run_extents(wc, iter, i);
                (*wc).pt = (*new_run).pt;
                return new_run;
            }
            /* this run is the end of spaces, so the run edge is a good point to split */
            (*wc).pt = (*new_run).pt;
            (*wc).bOverflown = (TRUE as i32);

            return new_run;
        }
        (*wc).pt = (*iter).pt;
        return iter;
    }
}

unsafe extern "C" fn ME_SplitByBacktracking(
    wc: *mut ME_WrapContext,
    mut run: *mut ME_Run,
    loc: core::ffi::c_int,
) -> *mut ME_Run {
    let mut new_run: *mut ME_Run = core::ptr::null_mut();
    let mut i: core::ffi::c_int;
    let idesp: core::ffi::c_int;
    let mut len: core::ffi::c_int;

    i = find_split_point((*wc).context, loc, run);
    idesp = i;
    len = (*run).len;
    assert!(len > 0);
    assert!(i < len);
    if i != 0 {
        /* don't split words */
        i = reverse_find_whitespace(get_text(run, 0), i);
        new_run = ME_MaximizeSplit(wc, run, i);
        if !new_run.is_null() {
            return new_run;
        }
    }

    if !(*wc).pLastSplittableRun.is_null() {
        if ((*(*wc).pLastSplittableRun).nFlags & (MERF_GRAPHICS as ::core::ffi::c_int | MERF_TAB as ::core::ffi::c_int)) != 0 {
            (*wc).pt = (*(*wc).pLastSplittableRun).pt;
            return (*wc).pLastSplittableRun;
        } else if ((*(*wc).pLastSplittableRun).nFlags & (MERF_SPLITTABLE as i32)) != 0 {
            /* the following two lines are just to check if we forgot to call UpdateRunFlags earlier,
               they serve no other purpose */
            ME_UpdateRunFlags((*(*wc).context).editor, run);
            assert!(((*(*wc).pLastSplittableRun).nFlags & (MERF_SPLITTABLE as i32)) != 0);

            run = (*wc).pLastSplittableRun;
            len = (*run).len;
            /* don't split words */
            i = reverse_find_whitespace(get_text(run, 0), len);
            if i == len {
                i = reverse_find_non_whitespace(get_text(run, 0), len);
            }
            new_run = split_run_extents(wc, run, i);
            (*wc).pt = (*new_run).pt;
            return new_run;
        } else {
            /* restart from the first run beginning with spaces */
            (*wc).pt = (*(*wc).pLastSplittableRun).pt;
            return (*wc).pLastSplittableRun;
        }
    }

    /* OK, no better idea, so assume we MAY split words if we can split at all*/
    if idesp != 0 {
        return split_run_extents(wc, run, idesp);
    } else if !(*wc).pRowStart.is_null() && run != (*wc).pRowStart {
        /* don't need to break current run, because it's possible to split
           before this run */
        (*wc).bOverflown = (TRUE as i32);
        return run;
    } else {
        /* split point inside first character - no choice but split after that char */
        if len != 1 {
            /* the run is more than 1 char, so we may split */
            return split_run_extents(wc, run, 1);
        }

        /* the run is one char, can't split it */
        return run;
    }
}

unsafe extern "C" fn ME_WrapHandleRun(wc: *mut ME_WrapContext, run: *mut ME_Run) -> *mut ME_Run {
    let mut new_run: *mut ME_Run = core::ptr::null_mut();
    let mut len: i32;

    if (*wc).pRowStart.is_null() {
        (*wc).pRowStart = run;
    }
    (*run).pt.x = (*wc).pt.x;
    (*run).pt.y = (*wc).pt.y;
    ME_WrapSizeRun(wc, run);
    len = (*run).len;

    if (*wc).bOverflown != 0 {
        /* just skipping final whitespaces */
        /* End paragraph run can't overflow to the next line by itself. */
        if ((*run).nFlags & (MERF_ENDPARA as i32)) != 0 {
            return run_next(run);
        }

        if ((*run).nFlags & (MERF_WHITESPACE as i32)) != 0 {
            (*wc).pt.x += (*run).nWidth as i32;
            /* skip runs consisting of only whitespaces */
            return run_next(run);
        }

        if ((*run).nFlags & (MERF_STARTWHITE as i32)) != 0 {
            /* try to split the run at the first non-white char */
            let mut black: i32;
            black = find_non_whitespace(
                get_text(run, 0),
                (*run).len,
                0,
            );
            if black != 0 {
                let mut new_run_0: *mut ME_Run = core::ptr::null_mut();
                (*wc).bOverflown = (FALSE as i32);
                new_run_0 = split_run_extents(wc, run, black);
                calc_run_extent(
                    (*wc).context,
                    (*wc).para,
                    if (*wc).nRow != 0 {
                        (*wc).nLeftMargin
                    } else {
                        (*wc).nFirstMargin
                    },
                    run,
                );
                ME_InsertRowStart(wc, run);
                return new_run_0;
            }
        }
        /* black run: the row goes from pRowStart to the previous run */
        ME_InsertRowStart(wc, run_prev(run));
        return run;
    }

    /* simply end the current row and move on to next one */
    if ((*run).nFlags & (MERF_ENDROW as i32)) != 0 {
        ME_InsertRowStart(wc, run);
        return run_next(run);
    }

    /* will current run fit? */
    if (*wc).bWordWrap != 0
        && (*wc).pt.x + (*run).nWidth as i32 - (*(*wc).context).pt.x > (*wc).nAvailWidth
    {
        let loc: i32 = (*(*wc).context).pt.x + (*wc).nAvailWidth - (*wc).pt.x;

        /* total white run or end para */
        if ((*run).nFlags & (MERF_WHITESPACE as ::core::ffi::c_int | MERF_ENDPARA as ::core::ffi::c_int)) != 0 {
            /* let the overflow logic handle it */
            (*wc).bOverflown = (TRUE as i32);
            return run;
        }

        /* TAB: we can split before */
        if ((*run).nFlags & (MERF_TAB as i32)) != 0 {
            (*wc).bOverflown = (TRUE as i32);
            if (*wc).pRowStart == run {
                /* Don't split before the start of the run, or we will get an
                 * endless loop. */
                return run_next(run);
            } else {
                return run;
            }
        }

        /* graphics: we can split before, if run's width is smaller than row's width */
        if ((*run).nFlags & (MERF_GRAPHICS as i32)) != 0 && (*run).nWidth <= (*wc).nAvailWidth {
            (*wc).bOverflown = (TRUE as i32);
            return run;
        }

        /* can we separate out the last spaces ? (to use overflow logic later) */
        if ((*run).nFlags & (MERF_ENDWHITE as i32)) != 0 {
            /* we aren't sure if it's *really* necessary, it's a good start however */
            let black: i32 = reverse_find_non_whitespace(
                get_text(run, 0),
                len,
            );
            split_run_extents(wc, run, black);
            /* handle both parts again */
            return run;
        }

        /* determine the split point by backtracking */
        new_run = ME_SplitByBacktracking(wc, run, loc);
        if new_run == (*wc).pRowStart {
            if ((*run).nFlags & (MERF_STARTWHITE as i32)) != 0 {
                /* We had only spaces so far, so we must be on the first line of the
                 * paragraph (or the first line after MERF_ENDROW forced the line
                 * break within the paragraph), since no other lines of the paragraph
                 * start with spaces. */

                /* The lines will only contain spaces, and the rest of the run will
                 * overflow onto the next line. */
                (*wc).bOverflown = (TRUE as i32);
                return run;
            }
            /* Couldn't split the first run, possible because we have a large font
             * with a single character that caused an overflow.
             */
            (*wc).pt.x += (*run).nWidth as i32;
            return run_next(run);
        }
        if run != new_run {
            /* found a suitable split point */
            (*wc).bOverflown = (TRUE as i32);
            return new_run;
        }
        /* we detected that it's best to split on start of this run */
        if (*wc).bOverflown != 0 {
            return new_run;
        }
        ERR!("failure!\n");
        /* not found anything - writing over margins is the only option left */
    }

    if ((*run).nFlags & (MERF_SPLITTABLE as ::core::ffi::c_int | MERF_STARTWHITE as ::core::ffi::c_int)) != 0
        || (((*run).nFlags & (MERF_GRAPHICS as ::core::ffi::c_int | MERF_TAB as ::core::ffi::c_int)) != 0
            && (run != (*wc).pRowStart))
    {
        (*wc).pLastSplittableRun = run;
    }
    (*wc).pt.x += (*run).nWidth as i32;
    return run_next(run);
}

unsafe extern "C" fn ME_GetParaLineSpace(c: *mut ME_Context, para: *mut ME_Paragraph) -> i32 {
    let mut sp: i32 = 0;
    let mut ls: i32 = 0;
    if ((*para).fmt.dwMask & (PFM_LINESPACING) as DWORD) == 0 {
        return 0;
    }

    match (*para).fmt.bLineSpacingRule as i32 {
        0 => {
            sp = ls;
        }
        1 => {
            sp = ((3) * ls) / 2;
        }
        2 => {
            sp = 2 * ls;
        }
        3 => {
            sp = ME_twips2pointsY(c, (*para).fmt.dyLineSpacing as i32);
            if sp < ls {
                sp = ls;
            }
        }
        4 => {
            sp = ME_twips2pointsY(c, (*para).fmt.dyLineSpacing as i32);
        }
        5 => {
            sp = ((*para).fmt.dyLineSpacing / 20) as i32;
        }
        _ => {
            FIXME!("Unsupported spacing rule value %d\n", (*para).fmt.bLineSpacingRule as i32);
        }
    }

    if (*(*c).editor).nZoomNumerator == 0 {
        return sp;
    } else {
        return sp * (*(*c).editor).nZoomNumerator / (*(*c).editor).nZoomDenominator;
    }
}

unsafe extern "C" fn ME_PrepareParagraphForWrapping(
    editor: *mut ME_TextEditor,
    c: *mut ME_Context,
    para: *mut ME_Paragraph,
) {
    let mut p: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();

    (*para).nWidth = 0;
    /* remove row start items as they will be reinserted by the
     * paragraph wrapper anyway */
    (*editor).total_rows -= (*para).nRows;
    (*para).nRows = 0;
    p = para_get_di(para);
    while p != (*para).next_para {
        if (*p).type_ as ::core::ffi::c_uint
            == diStartRow as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut pRow: *mut ME_DisplayItem = p;
            p = (*p).prev as *mut ME_DisplayItem;
            ME_Remove(pRow);
            ME_DestroyDisplayItem(pRow);
        }
        p = (*p).next as *mut ME_DisplayItem;
    }

    /* join runs that can be joined */
    p = (*para_get_di(para)).next as *mut ME_DisplayItem;
    while p != (*para).next_para {
        assert!(
            (*p).type_ as ::core::ffi::c_uint
                != diStartRow as ::core::ffi::c_int as ::core::ffi::c_uint,
        ); /* should have been deleted above */
        if (*p).type_ as ::core::ffi::c_uint == diRun as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            while (*(*p).next).type_ as ::core::ffi::c_uint
                == diRun as ::core::ffi::c_int as ::core::ffi::c_uint
                && ME_CanJoinRuns(
                    &raw mut (*p).member.run,
                    &raw mut (*(*p).next).member.run,
                ) != 0
            {
                run_join((*c).editor, &raw mut (*p).member.run);
            }
        }
        p = (*p).next as *mut ME_DisplayItem;
    }
}

unsafe extern "C" fn itemize_para(mut c: *mut ME_Context, mut para: *mut ME_Paragraph) -> HRESULT {
    let mut run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
    let mut buf: [SCRIPT_ITEM; 16] = core::mem::zeroed();
    let mut items: *mut SCRIPT_ITEM = core::ptr::addr_of_mut!(buf) as *mut SCRIPT_ITEM;
    let mut items_passed: ::core::ffi::c_int = ARRAY_SIZE!(buf) as ::core::ffi::c_int;
    let mut num_items: ::core::ffi::c_int = 0;
    let mut cur_item: ::core::ffi::c_int = 0;
    let mut control: SCRIPT_CONTROL = {
        let mut init = tag_SCRIPT_CONTROL {
            _bindgen_align: [],
            _bitfield_1: __BindgenBitfieldUnit::new([0; 4]),
        };
        init.set_uDefaultLanguage(LANG_USER_DEFAULT as DWORD);
        init.set_fContextDigits(FALSE as DWORD);
        init.set_fInvertPreBoundDir(FALSE as DWORD);
        init.set_fInvertPostBoundDir(FALSE as DWORD);
        init.set_fLinkStringBefore(FALSE as DWORD);
        init.set_fLinkStringAfter(FALSE as DWORD);
        init.set_fNeutralOverride(FALSE as DWORD);
        init.set_fNumericOverride(FALSE as DWORD);
        init.set_fLegacyBidiClass(FALSE as DWORD);
        init.set_fMergeNeutralItems(FALSE as DWORD);
        init.set_fReserved(0 as DWORD);
        init
    };
    let mut state: SCRIPT_STATE = {
        let mut init = tag_SCRIPT_STATE {
            _bindgen_align: [],
            _bitfield_1: __BindgenBitfieldUnit::new([0; 2]),
        };
        init.set_uBidiLevel(0 as WORD);
        init.set_fOverrideDirection(FALSE as WORD);
        init.set_fInhibitSymSwap(FALSE as WORD);
        init.set_fCharShape(FALSE as WORD);
        init.set_fDigitSubstitute(FALSE as WORD);
        init.set_fInhibitLigate(FALSE as WORD);
        init.set_fDisplayZWG(FALSE as WORD);
        init.set_fArabicNumContext(FALSE as WORD);
        init.set_fGcpClusters(FALSE as WORD);
        init.set_fReserved(0 as WORD);
        init.set_fEngineReserved(0 as WORD);
        init
    };
    let mut hr: HRESULT = 0;

    if (*para).fmt.dwMask & PFM_RTLPARA != 0 && (*para).fmt.wEffects & (PFE_RTLPARA as u16) != 0 {
        state.set_uBidiLevel(1 as WORD);
    }

    while 1 != 0 {
        hr = ScriptItemize(
            (*(*para).text).szData,
            (*(*para).text).nLen,
            items_passed,
            core::ptr::addr_of_mut!(control),
            core::ptr::addr_of_mut!(state),
            items,
            core::ptr::addr_of_mut!(num_items),
        );
        if hr != E_OUTOFMEMORY {
            break;
        }
        if items_passed > (*(*para).text).nLen + 1 {
            break;
        }
        items_passed *= 2;
        if items == core::ptr::addr_of_mut!(buf) as *mut SCRIPT_ITEM {
            items = malloc(
                (items_passed as usize).wrapping_mul(core::mem::size_of::<SCRIPT_ITEM>()),
            ) as *mut SCRIPT_ITEM;
        } else {
            items = realloc(
                items as *mut ::core::ffi::c_void,
                (items_passed as usize).wrapping_mul(core::mem::size_of::<SCRIPT_ITEM>()),
            ) as *mut SCRIPT_ITEM;
        }
        if items.is_null() {
            break;
        }
    }

    'end: {
        if hr < 0 {
            break 'end;
        }

        if TRACE_ON!(__wine_dbch_richedit) != 0 {
            cur_item = 0;
            while cur_item < num_items {
                cur_item += 1;
            }

            run = para_first_run(para);
            while !run.is_null() {
                TRACE!("\t%d: %s\n", (*run).nCharOfs, debugstr_run(run));
                run = run_next(run);
            }
        }

        /* split runs into ranges at item boundaries */
        run = para_first_run(para);
        cur_item = 0;
        while !run.is_null() {
            if (*run).nCharOfs == (*items.offset((cur_item + 1) as isize)).iCharPos {
                cur_item += 1;
            }

            (*items.offset(cur_item as isize)).a.set_fLogicalOrder(TRUE as WORD);
            (*run).script_analysis = (*items.offset(cur_item as isize)).a;

            if (*run).nFlags & (MERF_ENDPARA as i32) != 0 {
                break; /* don't split eop runs */
            }

            if (*run).nCharOfs + (*run).len > (*items.offset((cur_item + 1) as isize)).iCharPos {
                let mut cursor: ME_Cursor = ME_Cursor {
                    para: para,
                    run: run,
                    nOffset: (*items.offset((cur_item + 1) as isize)).iCharPos - (*run).nCharOfs,
                };
                run_split((*c).editor, core::ptr::addr_of_mut!(cursor));
            }
            run = run_next(run);
        }

        if TRACE_ON!(__wine_dbch_richedit) != 0 {
            run = para_first_run(para);
            while !run.is_null() {
                TRACE!("\t%d: %s\n", (*run).nCharOfs, debugstr_run(run));
                run = run_next(run);
            }
        }

        (*para).nFlags |= (MEPF_COMPLEX as i32);
    }

    if items != core::ptr::addr_of_mut!(buf) as *mut SCRIPT_ITEM {
        free(items as *mut ::core::ffi::c_void);
    }
    return hr;
}

unsafe extern "C" fn shape_para(c: *mut ME_Context, para: *mut ME_Paragraph) -> HRESULT {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    run = para_first_run(para);
    while !run.is_null() {
        hr = shape_run(c, run);
        if hr < 0 {
            (*para).nFlags &= (!MEPF_COMPLEX as ::core::ffi::c_int) as i32;
            return hr;
        }
        run = run_next(run);
    }
    return hr;
}

unsafe extern "C" fn ME_WrapTextParagraph(
    editor: *mut ME_TextEditor,
    c: *mut ME_Context,
    para: *mut ME_Paragraph,
) {
    let mut run: *mut ME_Run = core::ptr::null_mut::<ME_Run>();
    let mut wc: ME_WrapContext = core::mem::zeroed::<ME_WrapContext>();
    let mut border: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut linespace: core::ffi::c_int = 0 as core::ffi::c_int;

    if (*para).nFlags & (MEPF_REWRAP as i32) == 0 {
        return;
    }

    ME_PrepareParagraphForWrapping(editor, c, para);

    /* Calculate paragraph numbering label */
    para_num_init(c, para);

    /* For now treating all non-password text as complex for better testing */
    if (*(*c).editor).password_char == 0 {
        if (itemize_para(c, para)) >= 0 as HRESULT {
            shape_para(c, para);
        }
    } else {
        /* If the user has just converted a normal rich editor with already
         * existing text into a password input, the text may contain paragraphs
         * with MEPF_COMPLEX set.  Since we don't really shape any paragraphs
         * here, we need to ensure that the MEPF_COMPLEX flag is unset.
         */
        (*para).nFlags &= (!MEPF_COMPLEX as ::core::ffi::c_int) as i32;
    }

    wc.context = c;
    wc.para = para;
    wc.style = core::ptr::null_mut::<ME_Style>();
    wc.nParaNumOffset = 0 as core::ffi::c_int;
    if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
        wc.nRightMargin = 0 as core::ffi::c_int;
        wc.nLeftMargin = wc.nRightMargin;
        wc.nFirstMargin = wc.nLeftMargin;
    } else {
        let mut dxStartIndent: core::ffi::c_int = (*para).fmt.dxStartIndent as core::ffi::c_int;
        if !para_cell(wc.para).is_null() {
            dxStartIndent += (*table_row_end(para)).fmt.dxOffset as core::ffi::c_int;
        }

        wc.nLeftMargin = ME_twips2pointsX(
            c,
            dxStartIndent + (*para).fmt.dxOffset as core::ffi::c_int,
        );
        wc.nFirstMargin = ME_twips2pointsX(c, dxStartIndent);
        if (*para).fmt.wNumbering != 0 {
            wc.nParaNumOffset = wc.nFirstMargin;
            let tabw: core::ffi::c_int =
                ME_twips2pointsX(c, (*para).fmt.wNumberingTab as core::ffi::c_int);
            let pnw: core::ffi::c_int = (*para).para_num.width as core::ffi::c_int;
            dxStartIndent = if tabw > pnw { tabw } else { pnw };
            wc.nFirstMargin += dxStartIndent;
        }
        wc.nRightMargin = ME_twips2pointsX(c, (*para).fmt.dxRightIndent as core::ffi::c_int);

        if wc.nFirstMargin < 0 as core::ffi::c_int {
            wc.nFirstMargin = 0 as core::ffi::c_int;
        }
        if wc.nLeftMargin < 0 as core::ffi::c_int {
            wc.nLeftMargin = 0 as core::ffi::c_int;
        }
    }
    if (*(*c).editor).bEmulateVersion10() != 0
        && (*para).fmt.dwMask & PFM_TABLE as DWORD != 0
        && (*para).fmt.wEffects as core::ffi::c_int & PFE_TABLE as core::ffi::c_int != 0
    {
        wc.nFirstMargin += ME_twips2pointsX(
            c,
            ((*para).fmt.dxOffset * 2 as LONG) as core::ffi::c_int,
        );
    }
    wc.nRow = 0 as core::ffi::c_int;
    wc.pt.y = 0 as LONG;
    if (*para).fmt.dwMask & PFM_SPACEBEFORE as DWORD != 0 {
        wc.pt.y += ME_twips2pointsY(c, (*para).fmt.dySpaceBefore as core::ffi::c_int) as LONG;
    }
    if !((*para).fmt.dwMask & PFM_TABLE as DWORD != 0
        && (*para).fmt.wEffects as core::ffi::c_int & PFE_TABLE as core::ffi::c_int != 0)
        && (*para).fmt.dwMask & PFM_BORDER as DWORD != 0
    {
        border = ME_GetParaBorderWidth(c, (*para).fmt.wBorders as core::ffi::c_int);
        if (*para).fmt.wBorders as core::ffi::c_int & 1 as core::ffi::c_int != 0 {
            wc.nFirstMargin += border;
            wc.nLeftMargin += border;
        }
        if (*para).fmt.wBorders as core::ffi::c_int & 2 as core::ffi::c_int != 0 {
            wc.nRightMargin -= border;
        }
        if (*para).fmt.wBorders as core::ffi::c_int & 4 as core::ffi::c_int != 0 {
            wc.pt.y += border as LONG;
        }
    }

    linespace = ME_GetParaLineSpace(c, para);

    ME_BeginRow(core::ptr::addr_of_mut!(wc));
    run = para_first_run(para);
    while !run.is_null() {
        run = ME_WrapHandleRun(core::ptr::addr_of_mut!(wc), run);
        if wc.nRow != 0 && run == wc.pRowStart {
            wc.pt.y += linespace as LONG;
        }
    }
    ME_WrapEndParagraph(core::ptr::addr_of_mut!(wc));
    if !((*para).fmt.dwMask & PFM_TABLE as DWORD != 0
        && (*para).fmt.wEffects as core::ffi::c_int & PFE_TABLE as core::ffi::c_int != 0)
        && (*para).fmt.dwMask & PFM_BORDER as DWORD != 0
        && (*para).fmt.wBorders as core::ffi::c_int & 8 as core::ffi::c_int != 0
    {
        wc.pt.y += border as LONG;
    }
    if (*para).fmt.dwMask & PFM_SPACEAFTER as DWORD != 0 {
        wc.pt.y += ME_twips2pointsY(c, (*para).fmt.dySpaceAfter as core::ffi::c_int) as LONG;
    }

    (*para).nFlags &= (!MEPF_REWRAP as ::core::ffi::c_int) as i32;
    (*para).nHeight = wc.pt.y as core::ffi::c_int;
    (*para).nRows = wc.nRow;
    (*editor).total_rows += wc.nRow;
}

unsafe extern "C" fn update_repaint(para: *mut ME_Paragraph, repaint: *mut repaint_range) {
    if (*repaint).start.is_null() {
        (*repaint).start = para;
    }
    (*repaint).end = para;
}

unsafe extern "C" fn adjust_para_y(
    para: *mut ME_Paragraph,
    c: *mut ME_Context,
    repaint: *mut repaint_range,
) {
    let mut cell: *mut ME_Cell = core::ptr::null_mut();

    if ((*para).nFlags & (MEPF_ROWSTART as i32)) != 0 {
        let end_row_para: *mut ME_Paragraph = table_row_end(para);
        let mut borderWidth: i32 = 0;

        cell = table_row_first_cell(para);
        (*cell).pt = (*c).pt;
        /* Offset the text by the largest top border width. */
        while !cell_next(cell).is_null() {
            borderWidth = max!(borderWidth, (*cell).border.top.width);
            cell = cell_next(cell);
        }
        if borderWidth > 0 {
            borderWidth = max!(
                ME_twips2pointsY(c, borderWidth),
                1,
            );
            while !cell.is_null() {
                (*cell).yTextOffset = borderWidth;
                cell = cell_prev(cell);
            }
            (*c).pt.y += borderWidth as LONG;
        }
        if (*end_row_para).fmt.dxStartIndent > 0 {
            cell = table_row_first_cell(para);
            (*cell).pt.x += ME_twips2pointsX(c, (*end_row_para).fmt.dxStartIndent) as LONG;
            (*c).pt.x = (*cell).pt.x;
        }
    } else if ((*para).nFlags & (MEPF_ROWEND as i32)) != 0 {
        /* Set all the cells to the height of the largest cell */
        let start_row_para: *mut ME_Paragraph = table_row_start(para);
        let mut prevHeight: i32;
        let mut nHeight: i32;
        let mut bottomBorder: i32 = 0;

        cell = table_row_end_cell(para);
        (*para).nWidth = ((*cell).pt.x + (*cell).nWidth as LONG) as i32;
        if ((*para_next(para)).nFlags & (MEPF_ROWSTART as i32)) == 0 {
            /* Last row, the bottom border is added to the height. */
            loop {
                cell = cell_prev(cell);
                if cell.is_null() {
                    break;
                }
                bottomBorder = max!(bottomBorder, (*cell).border.bottom.width);
            }

            bottomBorder = ME_twips2pointsY(c, bottomBorder);
            cell = table_row_end_cell(para);
        }
        prevHeight = (*cell).nHeight;
        nHeight = (*cell_prev(cell)).nHeight + bottomBorder;
        (*cell).nHeight = nHeight;
        (*para).nHeight = nHeight;
        while !cell_prev(cell).is_null() {
            cell = cell_prev(cell);
            (*cell).nHeight = nHeight;
        }

        /* Also set the height of the start row paragraph */
        (*start_row_para).nHeight = nHeight;
        (*c).pt.x = (*start_row_para).pt.x;
        (*c).pt.y = (*cell).pt.y + nHeight as LONG;
        if prevHeight < nHeight {
            /* The height of the cells has grown, so invalidate the bottom of
             * the cells. */
            update_repaint(para, repaint);
            cell = cell_prev(table_row_end_cell(para));
            while !cell.is_null() {
                update_repaint(cell_end_para(cell), repaint);
                cell = cell_prev(cell);
            }
        }
    } else {
        cell = para_cell(para);
        if !cell.is_null() && para == cell_end_para(cell) {
            /* The next paragraph is in the next cell in the table row. */
            (*cell).nHeight =
                ((*c).pt.y + (*para).nHeight as LONG - (*cell).pt.y) as i32;

            /* Propagate the largest height to the end so that it can be easily
             * sent back to all the cells at the end of the row. */
            if !cell_prev(cell).is_null() {
                (*cell).nHeight = max!(
                    (*cell).nHeight,
                    (*cell_prev(cell)).nHeight,
                );
            }

            (*c).pt.x = (*cell).pt.x + (*cell).nWidth as LONG;
            (*c).pt.y = (*cell).pt.y;
            (*cell_next(cell)).pt = (*c).pt;
            if ((*para_next(para)).nFlags & (MEPF_ROWEND as i32)) == 0 {
                (*c).pt.y += (*cell).yTextOffset as LONG;
            }
        } else {
            if !({
                cell = para_cell(para);
                cell
            })
            .is_null()
            {
                /* Next paragraph in the same cell. */
                (*c).pt.x = (*cell).pt.x;
            } else {
                /* Normal paragraph */
                (*c).pt.x = 0;
            }
            (*c).pt.y += (*para).nHeight as LONG;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn wrap_marked_paras_dc(editor: *mut ME_TextEditor, hdc: HDC, invalidate: BOOL) -> BOOL {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut next: *mut ME_Paragraph = core::ptr::null_mut();
    let mut entry: *mut wine_rb_entry = core::ptr::null_mut();
    let mut next_entry: *mut wine_rb_entry = core::ptr::null_mut();
    let mut c: ME_Context = core::mem::zeroed();
    let mut totalWidth: core::ffi::c_int = (*editor).nTotalWidth;
    let mut prev_width: core::ffi::c_int = 0;
    let mut repaint: repaint_range = repaint_range {
        start: core::ptr::null_mut(),
        end: core::ptr::null_mut(),
    };

    if (*editor).marked_paras.root.is_null() {
        return (FALSE) as BOOL;
    }

    ME_InitContext(&raw mut c, editor, hdc);

    entry = rb_head((*editor).marked_paras.root);
    while !entry.is_null() {
        // WINE_RB_ENTRY_VALUE: the translation folded offsetof(ME_Paragraph, marked_entry) to
        // the 64-bit 328, so on i386 every marked paragraph was a misaligned pointer, nothing
        // wrapped, no rows existed, and editor_ensure_visible read through a NULL row.
        para = WINE_RB_ENTRY_VALUE!(entry, ME_Paragraph, marked_entry);

        /* If the first entry lies inside a table, go back to the start
           of the table to ensure cell heights are kept in sync. */
        if next_entry.is_null()
            && para_in_table(para) != 0
            && para != table_outer_para(para)
        {
            para = table_outer_para(para);
            next_entry = entry;
        } else {
            next_entry = rb_next(entry);
        }

        c.pt = (*para).pt;
        prev_width = (*para).nWidth;
        ME_WrapTextParagraph(editor, &raw mut c, para);
        if prev_width == totalWidth && (*para).nWidth < totalWidth {
            totalWidth = get_total_width(editor);
        } else {
            totalWidth = max!(totalWidth, (*para).nWidth);
        }

        update_repaint(para, &raw mut repaint);
        adjust_para_y(para, &raw mut c, &raw mut repaint);

        if !para_next(para).is_null() {
            if c.pt.x != (*para_next(para)).pt.x
                || c.pt.y != (*para_next(para)).pt.y
                || para_in_table(para) != 0
            {
                next = para;
                while !para_next(next).is_null()
                    && &raw mut (*next).marked_entry != next_entry
                    && next != &raw mut (*(*(*editor).pBuffer).pLast).member.para
                {
                    update_repaint(para_next(next), &raw mut repaint);
                    (*para_next(next)).pt = c.pt;
                    adjust_para_y(para_next(next), &raw mut c, &raw mut repaint);
                    next = para_next(next);
                }
            }
        }
        entry = next_entry;
    }
    wine_rb_destroy(&raw mut (*editor).marked_paras, None, core::ptr::null_mut());

    (*editor).sizeWindow.cx = c.rcView.right - c.rcView.left;
    (*editor).sizeWindow.cy = c.rcView.bottom - c.rcView.top;

    (*editor).nTotalLength = (*(*(*editor).pBuffer).pLast).member.para.pt.y;
    (*editor).nTotalWidth = totalWidth;

    ME_DestroyContext(&raw mut c);

    if invalidate != 0 && (!repaint.start.is_null() || (*editor).nTotalLength < (*editor).nLastTotalLength) {
        para_range_invalidate(editor, repaint.start, repaint.end);
    }
    return (!repaint.start.is_null()) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn ME_WrapMarkedParagraphs(editor: *mut ME_TextEditor) -> BOOL {
    let hdc: HDC = ITextHost_TxGetDC!((*editor).texthost);
    let ret: BOOL = wrap_marked_paras_dc(editor, hdc, (TRUE) as BOOL);
    ITextHost_TxReleaseDC!((*editor).texthost, hdc);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn para_range_invalidate(editor: *mut ME_TextEditor, mut start_para: *mut ME_Paragraph, mut last_para: *mut ME_Paragraph) {
    let mut rc: RECT = core::mem::zeroed();
    let mut ofs: i32;
    rc = (*editor).rcFormat;
    ofs = (*editor).vert_si.nPos;

    if !start_para.is_null() {
        start_para = table_outer_para(start_para);
        last_para = table_outer_para(last_para);
        rc.top += (*start_para).pt.y - ofs;
    } else {
        rc.top += (*editor).nTotalLength - ofs;
    }
    if (*editor).nTotalLength < (*editor).nLastTotalLength {
        rc.bottom = (*editor).rcFormat.top + (*editor).nLastTotalLength - ofs;
    } else {
        rc.bottom = (*editor).rcFormat.top + (*last_para).pt.y + (*last_para).nHeight - ofs;
    }
    ITextHost_TxInvalidateRect!(
        (*editor).texthost,
        core::ptr::addr_of_mut!(rc),
        TRUE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ME_SendRequestResize(editor: *mut ME_TextEditor, force: BOOL) {
    if (*editor).nEventMask & (ENM_REQUESTRESIZE as i32) != 0 {
        let mut rc: RECT = core::mem::zeroed();

        ITextHost_TxGetClientRect!((*editor).texthost, core::ptr::addr_of_mut!(rc));

        if force != 0 || rc.bottom != (*editor).nTotalLength as LONG {
            let mut info: REQRESIZE = core::mem::zeroed();

            info.nmhdr.hwndFrom = core::ptr::null_mut();
            info.nmhdr.idFrom = 0 as UINT_PTR;
            info.nmhdr.code = EN_REQUESTRESIZE as UINT;
            info.rc = rc;
            info.rc.right = (*editor).nTotalWidth as LONG;
            info.rc.bottom = (*editor).nTotalLength as LONG;

            (*editor).nEventMask &= (!ENM_REQUESTRESIZE) as i32;
            ITextHost_TxNotify!(
                (*editor).texthost,
                info.nmhdr.code as DWORD,
                core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
            );
            (*editor).nEventMask |= (ENM_REQUESTRESIZE as i32);
        }
    }
}
