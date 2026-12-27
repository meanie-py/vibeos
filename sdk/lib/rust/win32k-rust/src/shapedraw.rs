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
        let (across, _) = device_size(dc, width, 0);
        let (_, down) = device_size(dc, 0, width);
        let sum = across.unsigned_abs() as u64 + down.unsigned_abs() as u64;
        width = (sum.div_ceil(2)).clamp(1, i32::MAX as u64) as i32;
    }
    if style == PS_INSIDEFRAME {
        Pen::InsideFrame(width)
    } else {
        Pen::Solid(width)
    }
}

/// Whether the pen's width counts at all: a cosmetic pen is one pixel wide in any mapping.
unsafe fn is_wide_kind(pen: *const BrushBodyView) -> bool {
    (*pen).flAttrs & BR_IS_OLDSTYLEPEN != 0 || (*pen).ulPenStyle & PS_TYPE_MASK == PS_GEOMETRIC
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
    DC_vPrepareDCsForBlit(dc, addr_of!(bounds), null_mut(), null_mut());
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

    if filled {
        let brush = addr_of_mut!((*dc).eboFill.BrushObject);
        let mut runs = Runs::new(dc, brush, origin, rop);
        let emit = &mut |y, x0, x1| runs.add(y, x0, x1);
        match shape {
            Shape::Ellipse => fill_ellipse(r, pen, rows.clone(), emit),
            Shape::RoundRect(w, h) => fill_round_rect(r, w, h, pen, rows.clone(), emit),
            Shape::Arc(a) => fill_arc(r, a, pen, rows.clone(), emit),
        }
        ok = runs.finish();
    }
    if ok && pen != Pen::None {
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
