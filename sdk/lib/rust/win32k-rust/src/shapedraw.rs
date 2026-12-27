//! Ellipses, arcs and round rectangles on a surface. The crate gdishapes-rust says which pixels a
//! shape covers; here its runs go through the DC's clip region to the engine.
use crate::brushbody::{pbrushbody, BrushBodyView};
use crate::coord::IntLPtoDP;
use crate::paint::mix_to_rop4;
use core::ptr::{addr_of, addr_of_mut, null_mut};
use gdishapes_rust::*;
use win32k_sys::win32k::*;

#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Ellipse,
    /// The width and height of the corners' ellipse, in device units.
    RoundRect(i32, i32),
    /// With its two points on the surface.
    Arc(Arc),
}

/// Sends runs to the engine; runs of the same width under each other go as one rectangle.
pub(crate) struct Runs {
    surface: *mut SURFOBJ,
    clip: *mut CLIPOBJ,
    brush: *mut BRUSHOBJ,
    origin: POINTL,
    rop: ROP4,
    waiting: RECTL,
    ok: bool,
}

impl Runs {
    /// Runs on the DC's surface, which is prepared for a blit, inside its clip region.
    pub(crate) unsafe fn new(dc: PDC, brush: *mut BRUSHOBJ, origin: POINTL, rop: ROP4) -> Self {
        Runs {
            surface: addr_of_mut!((*(*dc).dclevel.pSurface).SurfObj),
            clip: addr_of_mut!((*dc).co) as *mut CLIPOBJ,
            brush,
            origin,
            rop,
            waiting: core::mem::zeroed(),
            ok: true,
        }
    }

    pub(crate) unsafe fn add(&mut self, y: i32, x0: i32, x1: i32) {
        let w = &mut self.waiting;
        if (w.bottom, w.left, w.right) == (y, x0, x1) {
            w.bottom += 1;
            return;
        }
        self.send();
        self.waiting = RECTL {
            left: x0,
            top: y,
            right: x1,
            bottom: y + 1,
        };
    }

    /// Sends what is still waiting. True if the engine took every run.
    pub(crate) unsafe fn finish(mut self) -> bool {
        self.send();
        self.ok
    }

    /// One rectangle, if it is not empty.
    pub(crate) unsafe fn rect(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        if left < right && top < bottom {
            self.send();
            self.waiting = RECTL {
                left,
                top,
                right,
                bottom,
            };
        }
    }

    unsafe fn send(&mut self) {
        if self.waiting.top < self.waiting.bottom {
            self.ok &= IntEngBitBlt(
                self.surface,
                null_mut(),
                null_mut(),
                self.clip,
                null_mut(),
                addr_of_mut!(self.waiting),
                null_mut(),
                null_mut(),
                self.brush,
                addr_of_mut!(self.origin),
                self.rop,
            ) != 0;
        }
    }
}

/// The rectangle on the surface that logical coordinates give, sorted after the mapping: a mapping
/// can turn it round.
pub(crate) unsafe fn device_rect(dc: PDC, left: i32, top: i32, right: i32, bottom: i32) -> Rect {
    let [a, b] = device_points(dc, [(left, top), (right, bottom)]);
    Rect {
        left: a.0.min(b.0),
        top: a.1.min(b.1),
        right: a.0.max(b.0),
        bottom: a.1.max(b.1),
        closed: (*(*dc).pdcattr).iGraphicsMode == GM_ADVANCED as i32,
    }
}

pub(crate) unsafe fn device_points(dc: PDC, p: [(i32, i32); 2]) -> [(i32, i32); 2] {
    let mut points = p.map(|(x, y)| POINT { x, y });
    IntLPtoDP(dc, points.as_mut_ptr(), 2);
    let origin = (*dc).ptlDCOrig;
    points.map(|p| (p.x.saturating_add(origin.x), p.y.saturating_add(origin.y)))
}

/// A width and height in logical units, on the surface.
pub(crate) unsafe fn device_size(dc: PDC, width: i32, height: i32) -> (i32, i32) {
    let [a, b] = device_points(dc, [(0, 0), (width, height)]);
    (b.0.saturating_sub(a.0), b.1.saturating_sub(a.1))
}

/// The pen as the shapes take it. Its width scales with the mapping, as on Windows 11. Where the
/// mapping stretches the two axes differently Windows' pen is an ellipse; this one is round, of
/// the mean width.
unsafe fn shape_pen(dc: PDC, pen: *const BrushBodyView) -> Pen {
    let style = (*pen).ulPenStyle & PS_STYLE_MASK;
    if (*pen).flAttrs & BR_IS_NULL != 0 || style == PS_NULL {
        return Pen::None;
    }
    let mut width = (*pen).lWidth;
    if width > 0 && is_wide_kind(pen) {
        width = scaled_pen_width(dc, width);
    }
    if style == PS_INSIDEFRAME {
        Pen::InsideFrame(width)
    } else {
        Pen::Solid(width)
    }
}

/// A wide pen's width in pixels: the mean of what the mapping makes of it along the two axes.
pub(crate) unsafe fn scaled_pen_width(dc: PDC, width: i32) -> i32 {
    let (across, _) = device_size(dc, width, 0);
    let (_, down) = device_size(dc, 0, width);
    let sum = across.unsigned_abs() as u64 + down.unsigned_abs() as u64;
    sum.div_ceil(2).clamp(1, i32::MAX as u64) as i32
}

/// Whether lines with this pen cover more than one pixel across, which the mapping has a say in.
pub(crate) unsafe fn is_wide_pen(dc: PDC, pen: PBRUSH) -> bool {
    let pen = pbrushbody(pen);
    (*pen).lWidth > 0 && is_wide_kind(pen) && scaled_pen_width(dc, (*pen).lWidth) > 1
}

pub(crate) unsafe fn is_null_pen(pen: PBRUSH) -> bool {
    (*pbrushbody(pen)).flAttrs & BR_IS_NULL != 0
}

/// Whether the pen's width counts at all: a cosmetic pen is one pixel wide in any mapping.
unsafe fn is_wide_kind(pen: *const BrushBodyView) -> bool {
    (*pen).flAttrs & BR_IS_OLDSTYLEPEN != 0 || (*pen).ulPenStyle & PS_TYPE_MASK == PS_GEOMETRIC
}

/// Prepares the DC for drawing inside `bounds`, for GetBoundsRect and for the mouse pointer.
unsafe fn prepare(dc: PDC, mut bounds: RECTL) {
    if (*dc).fs as u32 & (DC_ACCUM_APP | DC_ACCUM_WMGR) != 0 {
        IntUpdateBoundsRect(dc, addr_of_mut!(bounds));
    }
    DC_vPrepareDCsForBlit(dc, addr_of!(bounds), null_mut(), null_mut());
}

/// Prepares the DC, draws the shape with its brush and pen, and finishes.
pub(crate) unsafe fn paint(dc: PDC, r: Rect, shape: Shape) -> BOOL {
    if (*(*dc).pdcattr).ulDirty_ & (DIRTY_LINE | DC_PEN_DIRTY) != 0 {
        DC_vUpdateLineBrush(dc);
    }
    // What the pen can reach, for the mouse pointer.
    let reach = match shape_pen(dc, pbrushbody((*dc).dclevel.pbrLine)) {
        Pen::Solid(w) => w.max(1),
        _ => 1,
    };
    let bounds = RECTL {
        left: r.left.saturating_sub(reach),
        top: r.top.saturating_sub(reach),
        right: r.right.saturating_add(reach),
        bottom: r.bottom.saturating_add(reach),
    };
    prepare(dc, bounds);
    let ret = draw(dc, r, shape);
    DC_vFinishBlit(dc, null_mut());
    ret
}

/// The DC's SetROP2 mode, and nothing between the lines of a hatch if the background is transparent.
pub(crate) unsafe fn shape_rop4(dc: PDC) -> ROP4 {
    let attr = (*dc).pdcattr;
    let front = (*attr).jROP2 as MIX;
    let back = if (*attr).jBkMode as u32 == OPAQUE {
        front
    } else {
        R2_NOP
    };
    mix_to_rop4(front | back << 8)
}

/// Draws the shape with the DC's brush and pen. The DC is prepared for a blit.
pub(crate) unsafe fn draw(dc: PDC, r: Rect, shape: Shape) -> BOOL {
    let surface = (*dc).dclevel.pSurface;
    if surface.is_null() {
        EngSetLastError(ERROR_INTERNAL_ERROR);
        return 0;
    }
    let front = (*(*dc).pdcattr).jROP2 as MIX;
    let rop = shape_rop4(dc);
    let clip = addr_of_mut!((*dc).co) as *mut CLIPOBJ;
    let rows = (*clip).rclBounds.top..(*clip).rclBounds.bottom;

    let fill = pbrushbody((*dc).dclevel.pbrFill);
    let line = pbrushbody((*dc).dclevel.pbrLine);
    let pen = shape_pen(dc, line);
    let is_arc = matches!(
        shape,
        Shape::Arc(Arc {
            kind: ArcKind::Arc,
            ..
        })
    );
    let filled = (*fill).flAttrs & BR_IS_NULL == 0 && !is_arc;
    let origin = (*dc).ptlFillOrigin;
    let mut ok = true;

    let mut outlined = pen == Pen::None;
    if filled {
        let mut runs = Runs::new(dc, addr_of_mut!((*dc).eboFill.BrushObject), origin, rop);
        let mut edge = Runs::new(dc, addr_of_mut!((*dc).eboLine.BrushObject), origin, rop);
        let emit = &mut |y, x0, x1| runs.add(y, x0, x1);
        let line = &mut |y, x0, x1| edge.add(y, x0, x1);
        outlined |= match shape {
            Shape::Ellipse => fill_ellipse(r, pen, rows.clone(), emit, line),
            Shape::RoundRect(w, h) => fill_round_rect(r, w, h, pen, rows.clone(), emit, line),
            Shape::Arc(a) => fill_arc(r, a, pen, rows.clone(), emit, line),
        };
        ok = runs.finish() & edge.finish();
    }
    if ok && !outlined {
        // A thin dashed pen: the curve is solid (the runs come row by row, a dash needs the order
        // along the curve), and the line code draws the straight sides, which it can dash.
        let thin = matches!(pen, Pen::Solid(w) if w <= 1);
        let sides = match shape {
            Shape::Arc(a) if thin && !is_arc && (*line).dwStyleCount > 0 => Some(a),
            _ => None,
        };
        let brush = addr_of_mut!((*dc).eboLine.BrushObject);
        let mut runs = Runs::new(dc, brush, origin, rop);
        let emit = &mut |y, x0, x1| runs.add(y, x0, x1);
        match shape {
            Shape::Ellipse => outline_ellipse(r, pen, filled, rows, emit),
            Shape::RoundRect(w, h) => outline_round_rect(r, w, h, pen, filled, rows, emit),
            Shape::Arc(a) => {
                let kind = if sides.is_some() {
                    ArcKind::Arc
                } else {
                    a.kind
                };
                outline_arc(r, Arc { kind, ..a }, pen, filled, rows, emit)
            }
        }
        ok = runs.finish();
        if let Some(a) = sides {
            if let (Some(start), Some(end)) = (on_curve(r, a.start), on_curve(r, a.end)) {
                let mut bounds = RECTL {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                };
                let mut side = |from: (i32, i32), to: (i32, i32)| {
                    IntEngLineTo(
                        addr_of_mut!((*surface).SurfObj),
                        clip,
                        brush,
                        from.0,
                        from.1,
                        to.0,
                        to.1,
                        addr_of_mut!(bounds),
                        front | front << 8,
                    ) != 0
                };
                if a.kind == ArcKind::Pie {
                    let middle = (
                        r.left + (r.right - r.left) / 2,
                        r.top + (r.bottom - r.top) / 2,
                    );
                    ok &= side(end, middle) & side(middle, start);
                } else {
                    ok &= side(end, start);
                }
            }
        }
    }
    ok as BOOL
}

/// Rectangle with the DC's brush and pen; `r` as device_rect gives it. As on Windows 11 the brush
/// stays out from under the pen, and a pen made with CreatePen has square corners.
pub(crate) unsafe fn rectangle(dc: PDC, r: Rect) -> BOOL {
    let attr = (*dc).pdcattr;
    if (*attr).ulDirty_ & (DIRTY_FILL | DC_BRUSH_DIRTY) != 0 {
        DC_vUpdateFillBrush(dc);
    }
    if (*attr).ulDirty_ & (DIRTY_LINE | DC_PEN_DIRTY) != 0 {
        DC_vUpdateLineBrush(dc);
    }
    let line = pbrushbody((*dc).dclevel.pbrLine);
    let pen = shape_pen(dc, line);
    // The last column and row the pen's centre runs along.
    let (last_x, last_y) = match r.closed {
        true => (r.right, r.bottom),
        false => (r.right.saturating_sub(1), r.bottom.saturating_sub(1)),
    };
    // How far the pen reaches before and after its centre, and inside the shape.
    let (outer, inner) = match pen {
        Pen::None => {
            let all = (r.left, r.top, last_x, last_y);
            (all, all)
        }
        Pen::InsideFrame(w) if w > 1 => (
            (r.left, r.top, r.right, r.bottom),
            (
                r.left.saturating_add(w),
                r.top.saturating_add(w),
                r.right.saturating_sub(w),
                r.bottom.saturating_sub(w),
            ),
        ),
        Pen::Solid(w) | Pen::InsideFrame(w) => {
            let before = w.max(1) / 2;
            let after = w.max(1) - before;
            (
                (
                    r.left.saturating_sub(before),
                    r.top.saturating_sub(before),
                    last_x.saturating_add(after),
                    last_y.saturating_add(after),
                ),
                (
                    r.left.saturating_add(after),
                    r.top.saturating_add(after),
                    last_x.saturating_sub(before),
                    last_y.saturating_sub(before),
                ),
            )
        }
    };
    let bounds = RECTL {
        left: outer.0,
        top: outer.1,
        right: outer.2,
        bottom: outer.3,
    };
    prepare(dc, bounds);
    let ok = if (*dc).dclevel.pSurface.is_null() || r.left > last_x || r.top > last_y {
        true
    } else {
        rectangle_parts(dc, (r.left, r.top, last_x, last_y), outer, inner, pen)
    };
    DC_vFinishBlit(dc, null_mut());
    ok as BOOL
}

type Edges = (i32, i32, i32, i32);

unsafe fn rectangle_parts(dc: PDC, centre: Edges, outer: Edges, inner: Edges, pen: Pen) -> bool {
    let line = pbrushbody((*dc).dclevel.pbrLine);
    let corners = [
        (centre.0, centre.1),
        (centre.2, centre.1),
        (centre.2, centre.3),
        (centre.0, centre.3),
    ]
    .map(|(x, y)| POINT { x, y });
    let thin = !matches!(pen, Pen::None | Pen::Solid(2..) | Pen::InsideFrame(2..));
    let filled = (*pbrushbody((*dc).dclevel.pbrFill)).flAttrs & BR_IS_NULL == 0;
    if pen != Pen::None && !thin && (*line).flAttrs & BR_IS_OLDSTYLEPEN == 0 {
        // ExtCreatePen's joins and dashes are the path's business.
        return crate::fillshap::wide_polygon(dc, &corners, &[4], filled);
    }

    let mut ok = true;
    if filled {
        // A mode that doesn't use the brush covers the space between a hatch's lines too, also with
        // a transparent background. The other shapes leave it alone. Both as on Windows 11.
        let mode = (*(*dc).pdcattr).jROP2 as MIX;
        let rop = match mode {
            R2_BLACK | R2_NOT | R2_WHITE => mix_to_rop4(mode | mode << 8),
            _ => shape_rop4(dc),
        };
        let brush = addr_of_mut!((*dc).eboFill.BrushObject);
        let mut runs = Runs::new(dc, brush, (*dc).ptlFillOrigin, rop);
        runs.rect(inner.0, inner.1, inner.2, inner.3);
        ok = runs.finish();
    }
    if thin {
        ok &= crate::fillshap::outline(dc, &corners);
    } else if pen != Pen::None {
        let brush = addr_of_mut!((*dc).eboLine.BrushObject);
        let mut runs = Runs::new(dc, brush, (*dc).ptlFillOrigin, shape_rop4(dc));
        if inner.0 < inner.2 && inner.1 < inner.3 {
            runs.rect(outer.0, outer.1, outer.2, inner.1);
            runs.rect(outer.0, inner.1, inner.0, inner.3);
            runs.rect(inner.2, inner.1, outer.2, inner.3);
            runs.rect(outer.0, inner.3, outer.2, outer.3);
        } else {
            runs.rect(outer.0, outer.1, outer.2, outer.3);
        }
        ok &= runs.finish();
    }
    ok
}
