//! Which pixels an ellipse, arc, chord, pie or round rectangle covers, as Windows 11's GDI draws them.
//! The algorithm, its sources and what was measured are in ALGORITHM.md. In short: the outline is a path of cubic Beziers and
//! lines in 1/16 pixel, flattened with a chord error of half a pixel, then filled, drawn by the grid intersect rule, or
//! drawn with a polygonal pen. Integers only, no allocation, no panics.
use core::ops::Range;
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    /// The right and bottom edges belong to the shape, as in GM_ADVANCED.
    pub closed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pen {
    None,
    Solid(i32),
    InsideFrame(i32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArcKind {
    Arc,
    Chord,
    Pie,
}
#[derive(Clone, Copy, Debug)]
pub struct Arc {
    pub kind: ArcKind,
    pub start: (i32, i32),
    pub end: (i32, i32),
    pub clockwise: bool,
}
/// One run of pixels in row `y`, from `x0` up to but not including `x1`.
pub type Emit<'a> = &'a mut dyn FnMut(i32, i32, i32);

// `rows`: only these rows are visited and emitted, whatever the height of the shape. They look the same as in the whole drawing.
/// The fills look at the pen first where they stay out from under it. They then hand its runs to `line`, the same as the outline
/// function's with `filled`, and return true: the outline is done.
pub fn fill_ellipse(r: Rect, pen: Pen, rows: Range<i32>, emit: Emit, line: Emit) -> bool {
    frame(r, pen).is_some_and(|(b, t)| {
        let path = ellipse(b);
        path.fill(&path, t, rows, emit, line)
    })
}
/// `filled`, here and below: whether the same call also fills the shape with a brush. Pass false for a hollow brush. Windows picks
/// the vertices of a wide pen differently in the two cases (measured).
pub fn outline_ellipse(r: Rect, pen: Pen, filled: bool, rows: Range<i32>, emit: Emit) {
    if let Some((b, t)) = frame(r, pen) {
        ellipse(b).stroke(t, filled, rows, emit)
    }
}
pub fn fill_arc(r: Rect, a: Arc, pen: Pen, rows: Range<i32>, emit: Emit, line: Emit) -> bool {
    frame(r, pen).is_some_and(|(b, t)| {
        let mut outline = arc(r, b, a, t == Stroke::Solid);
        outline.tag = 8;
        arc(r, b, a, true).fill(&outline, t, rows, emit, line)
    })
}
/// `filled` is always false for `ArcKind::Arc`: Arc has no brush.
pub fn outline_arc(r: Rect, a: Arc, pen: Pen, filled: bool, rows: Range<i32>, emit: Emit) {
    if let Some((b, t)) = frame(r, pen) {
        arc(r, b, a, t == Stroke::Solid).stroke(t, filled, rows, emit)
    }
}
pub fn fill_round_rect(
    r: Rect,
    ew: i32,
    eh: i32,
    pen: Pen,
    rows: Range<i32>,
    emit: Emit,
    line: Emit,
) -> bool {
    frame(r, pen).is_some_and(|(b, t)| {
        let path = round_rect(r, b, ew, eh);
        path.fill(&path, t, rows, emit, line)
    })
}
pub fn outline_round_rect(
    r: Rect,
    ew: i32,
    eh: i32,
    pen: Pen,
    filled: bool,
    rows: Range<i32>,
    emit: Emit,
) {
    if let Some((b, t)) = frame(r, pen) {
        round_rect(r, b, ew, eh).stroke(t, filled, rows, emit)
    }
}

/// A point in 1/16 pixel; pixel centres are multiples of 16.
type P = (i64, i64);
#[derive(Clone, Copy)]
struct Bounds {
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}
/// How an outline is drawn. `Solid`: the pen is wider than the shape and covers all of it.
#[derive(Clone, Copy, PartialEq)]
enum Stroke {
    Nothing,
    Thin,
    Wide(i64),
    Solid,
}

/// Coordinates from -LIMIT to LIMIT-1 and sizes below LIMIT are drawn, anything beyond is not (measured).
const LIMIT: i64 = 1 << 27;
/// Wider pens are drawn this wide, to bound the time per row. Not Windows' rule.
const MAX_PEN: i64 = 1 << 14;
/// The box that the pen's centre runs along.
fn frame(r: Rect, pen: Pen) -> Option<(Bounds, Stroke)> {
    let (x, y) = (r.left as i64 * 16, r.top as i64 * 16);
    let (w, h) = (
        (r.right as i64 - r.left as i64) * 16,
        (r.bottom as i64 - r.top as i64) * 16,
    );
    if w <= 0 || h <= 0 || w >= 16 * LIMIT || h >= 16 * LIMIT {
        return None;
    }
    if [r.left, r.top, r.right, r.bottom]
        .iter()
        .any(|&v| !(-LIMIT..LIMIT).contains(&(v as i64)))
    {
        return None;
    }
    let wide = |p: i32| (p as i64).min(MAX_PEN);
    let (far, more) = if r.closed { (0, 32) } else { (16, 0) };
    let (before, after, stroke) = match pen {
        Pen::None => (-4, 28 - more, Stroke::Nothing),
        Pen::InsideFrame(p) if p > 1 && w.min(h) < p as i64 * 16 => (0, 0, Stroke::Solid),
        Pen::InsideFrame(p) if p > 1 => (wide(p) * 8, wide(p) * 8, Stroke::Wide(wide(p))),
        Pen::Solid(p) if p > 1 => (0, far, Stroke::Wide(wide(p))),
        _ => (0, far, Stroke::Thin),
    };
    let b = Bounds {
        x0: x + before,
        y0: y + before,
        x1: x + w - after,
        y1: y + h - after,
    };
    if b.x1 < b.x0 || b.y1 < b.y0 {
        None
    } else {
        Some((b, stroke))
    }
}

// ---- Path ----

/// The curve parameter runs from 0 to `T`.
const T: i64 = 1 << 20;
/// After so many segments of a piece in one row, look for a stretch that can be covered at once.
const MANY: usize = 16;
/// One Bezier, or a line from the first to the last point.
#[derive(Clone, Copy)]
struct Piece {
    p: [P; 4],
    line: bool,
}
/// Up to four corners with four lines, or five parts of an arc with two lines.
struct Path {
    piece: [Piece; 8],
    n: usize,
    closed: bool,
    square: bool,
    /// Added to the number of a piece in a Memo that two paths share.
    tag: usize,
}
/// One segment of a flattened piece, in the direction of the path.
#[derive(Clone, Copy)]
struct Seg {
    t0: i64,
    t1: i64,
    a: P,
    b: P,
}

impl Seg {
    fn dir(&self) -> P {
        (self.b.0 - self.a.0, self.b.1 - self.a.1)
    }
}

impl Piece {
    fn new(p: [P; 4]) -> Piece {
        Piece { p, line: false }
    }
    fn at(&self, t: i64) -> P {
        let [p0, p1, p2, p3] = self.p;
        if t <= 0 {
            return p0;
        }
        if t >= T {
            return p3;
        }
        let (t, u) = (t as i128, (T - t) as i128);
        let f = |a: i64, b: i64, c: i64, d: i64| {
            let s = 3 * u * u * t * (b - a) as i128
                + 3 * u * t * t * (c - a) as i128
                + t * t * t * (d - a) as i128;
            a + ((s + (1 << 59)) >> 60) as i64
        };
        (f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1))
    }
    /// Whether the chord over t0..t1 stays within half a pixel: h^2/8 max|B''| <= 8, and B'' is linear.
    fn flat(&self, t0: i64, t1: i64) -> bool {
        let [p0, p1, p2, p3] = self.p;
        let h = (t1 - t0) as i128;
        let ok = |a: i64, b: i64, c: i64, d: i64, t: i64| {
            let bend =
                (T - t) as i128 * (a - 2 * b + c) as i128 + t as i128 * (b - 2 * c + d) as i128;
            6 * bend.abs() * h * h <= 64 << 60
        };
        [t0, t1]
            .iter()
            .all(|&t| ok(p0.0, p1.0, p2.0, p3.0, t) && ok(p0.1, p1.1, p2.1, p3.1, t))
    }
    /// The segment that starts at `t`, or with `back` the one that ends there: the largest dyadic interval that is flat.
    fn seg(&self, t: i64, back: bool) -> Option<Seg> {
        if if back { t <= 0 } else { t >= T } {
            return None;
        }
        let mut h = if self.line || t == 0 || t == T {
            T
        } else {
            t & t.wrapping_neg()
        };
        let span = |h: i64| if back { (t - h, t) } else { (t, t + h) };
        while !self.line && h > 1 && !self.flat(span(h).0, span(h).1) {
            h /= 2
        }
        let (t0, t1) = span(h);
        Some(Seg {
            t0,
            t1,
            a: self.at(t0),
            b: self.at(t1),
        })
    }
    /// From the end `t` of a segment on past everything that adds nothing to `out`, seen from boxes around whole stretches of
    /// segments: `reach` wider than the curve they are covered already, or `tall` higher than the curve they miss row `y`.
    fn skip(&self, mut t: i64, back: bool, reach: i64, tall: i64, y: i64, out: &Runs) -> i64 {
        while if back { t > 0 } else { t < T } {
            let mut h = t & t.wrapping_neg();
            if h == 0 {
                h = T
            }
            let to = loop {
                let to = if back { t - h } else { t + h };
                if h == 1 || self.flat(t.min(to), t.max(to)) {
                    return t;
                }
                let (a, b) = (self.at(t), self.at(to));
                if 16 * y < a.1.min(b.1) - tall || 16 * y > a.1.max(b.1) + tall {
                    break to;
                }
                if out.has((a.0.min(b.0) - reach) >> 4, (a.0.max(b.0) + reach) >> 4) {
                    break to;
                }
                h /= 2;
            };
            t = to;
        }
        t
    }
    /// Going down, the first segment that ends at height `y` or below, or the last one. The steps are the largest flat dyadic
    /// intervals, so halving toward `y` finds the same segments as walking from the end.
    fn enter(&self, y: i64) -> Option<Seg> {
        let (mut t0, mut t1) = (0, T);
        while !self.line && t1 - t0 > 1 && !self.flat(t0, t1) {
            let mid = (t0 + t1) / 2;
            if (self.at(mid).1 >= y) == self.down() {
                t1 = mid
            } else {
                t0 = mid
            }
        }
        Some(Seg {
            t0,
            t1,
            a: self.at(t0),
            b: self.at(t1),
        })
    }
    fn down(&self) -> bool {
        self.p[3].1 >= self.p[0].1
    }
}

/// The segments and pen vertices found last. A segment comes up again in every row near it, and finding it costs far more than
/// drawing one row of it.
struct Memo {
    slot: [Slot; Memo::SLOTS],
    /// Piece, span, where the search for the pen vertex started, and the vertex.
    vertex: [((usize, i64, i64, usize), usize); Memo::SLOTS],
}
#[derive(Clone, Copy)]
struct Slot {
    piece: usize,
    t: i64,
    back: bool,
    seg: Option<Seg>,
}
impl Memo {
    /// A power of two. The whole of it, 4 KB, lies on the kernel stack.
    const SLOTS: usize = 32;
    fn new() -> Memo {
        let none = Slot {
            piece: usize::MAX,
            t: 0,
            back: false,
            seg: None,
        };
        Memo {
            slot: [none; Memo::SLOTS],
            vertex: [((usize::MAX, 0, 0, 0), 0); Memo::SLOTS],
        }
    }
    /// Short segments lie next to each other, long ones start at the high bits.
    fn place(piece: usize, t: i64) -> usize {
        ((t >> 15) ^ (t >> 10)) as usize ^ (piece * 9)
    }
    /// `p.seg(t, back)` for piece number `piece`, which is `p`.
    fn seg(&mut self, piece: usize, p: &Piece, t: i64, back: bool) -> Option<Seg> {
        let slot = &mut self.slot[(Memo::place(piece, t) ^ (back as usize * 4)) % Memo::SLOTS];
        if (slot.piece, slot.t, slot.back) != (piece, t, back) {
            *slot = Slot {
                piece,
                t,
                back,
                seg: p.seg(t, back),
            };
        }
        slot.seg
    }
    /// `nib.pick(p, s, from)` for piece number `piece`, which is `p`. Of two vertices that lie equally far out it is the first one
    /// from `from`, so that is part of the key.
    fn pick(&mut self, nib: &Nib, piece: usize, p: &Piece, s: &Seg, from: usize) -> usize {
        let key = (piece, s.t0, s.t1, from);
        let v = &mut self.vertex[(Memo::place(piece, s.t0) ^ (from * 2)) % Memo::SLOTS];
        if v.0 != key {
            *v = (key, nib.pick(p, s, from));
        }
        v.1
    }
}

impl Path {
    fn new() -> Path {
        Path {
            piece: [Piece::new([(0, 0); 4]); 8],
            n: 0,
            closed: true,
            square: false,
            tag: 0,
        }
    }
    fn add(&mut self, p: Piece) {
        if let Some(s) = self.piece.get_mut(self.n) {
            *s = p;
            self.n += 1
        }
    }
    fn line(&mut self, a: P, b: P) {
        self.add(Piece {
            p: [a, a, b, b],
            line: true,
        })
    }
    fn pieces(&self) -> &[Piece] {
        self.piece.get(..self.n).unwrap_or(&[])
    }
    /// The first segment with a length at or after `t` in piece `k`, and the number of its piece.
    fn next(&self, k: usize, t: i64, memo: &mut Memo) -> Option<(usize, Seg)> {
        let all = self.pieces();
        let turns = if self.closed {
            all.len() + 1
        } else {
            all.len().saturating_sub(k)
        };
        let mut t = t;
        for (_, (i, p)) in (0..turns).zip(all.iter().enumerate().cycle().skip(k)) {
            while let Some(s) = memo.seg(i + self.tag, p, t, false) {
                if s.a != s.b {
                    return Some((i, s));
                }
                t = s.t1
            }
            t = 0;
        }
        None
    }
}

/// 4(sqrt 2 - 1)/3, the control distance of a quarter circle, times 2^62.
const K: i128 = 2546963858985337602;
/// Horizontal and vertical control distance of a quarter ellipse. The rounding is measured.
fn control(rx: i64, ry: i64, clockwise: bool) -> P {
    let f = |r: i64, up: bool| {
        if r <= 0 {
            0
        } else {
            ((r as i128 * K) >> 62) as i64 + up as i64
        }
    };
    (f(rx, true), f(ry, clockwise))
}
/// Quarter `q` of an ellipse. Quarters count from the right end on, against the clock, or with it if `clockwise`.
fn quarter(c: P, r: P, q: usize, clockwise: bool) -> Piece {
    let d = control(r.0, r.1, clockwise);
    let f = if clockwise { -1 } else { 1 };
    let (u, v) = match q & 3 {
        0 => ((1, 0), (0, 1)),
        1 => ((0, 1), (-1, 0)),
        2 => ((-1, 0), (0, -1)),
        _ => ((0, -1), (1, 0)),
    };
    let at = |x: i64, y: i64| (c.0 + x, c.1 - y * f);
    Piece::new([
        at(r.0 * u.0, r.1 * u.1),
        at(r.0 * u.0 + d.0 * v.0, r.1 * u.1 + d.1 * v.1),
        at(r.0 * v.0 + d.0 * u.0, r.1 * v.1 + d.1 * u.1),
        at(r.0 * v.0, r.1 * v.1),
    ])
}
fn middle(b: Bounds) -> (P, P) {
    (
        ((b.x0 + b.x1) >> 1, (b.y0 + b.y1) >> 1),
        ((b.x1 - b.x0) >> 1, (b.y1 - b.y0) >> 1),
    )
}
fn ellipse(b: Bounds) -> Path {
    let (c, r) = middle(b);
    let mut p = Path::new();
    for q in 0..4 {
        p.add(quarter(c, r, q, false))
    }
    p
}
fn round_rect(r: Rect, b: Bounds, ew: i32, eh: i32) -> Path {
    let mut p = Path::new();
    if ew == 0 || eh == 0 {
        p.square = true;
        p.line((b.x1, b.y0), (b.x0, b.y0));
        p.line((b.x0, b.y0), (b.x0, b.y1));
        p.line((b.x0, b.y1), (b.x1, b.y1));
        p.line((b.x1, b.y1), (b.x1, b.y0));
        return p;
    }
    // Half the corner size, scaled from the rectangle to the box and rounded.
    let radius = |e: i32, from: i32, to: i32, size: i64| {
        let full = (to as i64 - from as i64).max(1) as i128;
        let e = (e as i64).abs() as i128;
        ((e.min(full) * size as i128 + full) / (2 * full)) as i64
    };
    let (rx, ry) = (
        radius(ew, r.left, r.right, b.x1 - b.x0),
        radius(eh, r.top, r.bottom, b.y1 - b.y0),
    );
    let centre = |q: usize| {
        (
            if q == 0 || q == 3 {
                b.x1 - rx
            } else {
                b.x0 + rx
            },
            if q < 2 { b.y0 + ry } else { b.y1 - ry },
        )
    };
    for q in 0..4 {
        let (a, n) = (
            quarter(centre(q), (rx, ry), q, false),
            quarter(centre((q + 1) & 3), (rx, ry), q + 1, false),
        );
        p.add(a);
        p.line(a.p[3], n.p[0]);
    }
    p
}

/// Unit vectors have 56 fraction bits.
const ONE: i128 = 1 << 56;
fn root(v: i128) -> i128 {
    if v <= 0 {
        return 0;
    }
    let mut x = 1i128 << ((129 - v.leading_zeros()) / 2);
    loop {
        let n = (x + v / x.max(1)) >> 1;
        if n >= x {
            return x;
        }
        x = n
    }
}
fn unit(x: i128, y: i128) -> (i128, i128) {
    let m = x.abs().max(y.abs());
    if m == 0 {
        return (ONE, 0);
    }
    let up = m.leading_zeros() as i32 - 67; // the larger one gets 61 bits
    let (x, y) = if up >= 0 {
        (x << up, y << up)
    } else {
        (x >> -up, y >> -up)
    };
    let l = root(x * x + y * y).max(1);
    (x * ONE / l, y * ONE / l)
}
/// The part of a quarter ellipse between two unit vectors less than or equal to 90 degrees apart.
fn part(c: P, r: P, a: (i128, i128), b: (i128, i128), clockwise: bool) -> Piece {
    let (sin, cos) = ((a.0 * b.1 - a.1 * b.0) >> 56, (a.0 * b.0 + a.1 * b.1) >> 56);
    let tan = sin * ONE / (ONE + cos).max(1); // of half the angle
    let k = 4 * ONE * ONE / (3 * (ONE + root(ONE * ONE + tan * tan))).max(1);
    let (cx, cy, rx, ry) = (c.0 as i128, c.1 as i128, r.0 as i128, r.1 as i128);
    let f = if clockwise { -1 } else { 1 };
    let at = |x: i128, y: i128| (cx * ONE + rx * x, cy * ONE - f * ry * y);
    let near = |v: i128| (v + ONE / 2) >> 56;
    let (p0, p3) = (at(a.0, a.1), at(b.0, b.1));
    let corner = at(a.0 - ((tan * a.1) >> 56), a.1 + ((tan * a.0) >> 56)); // where the end tangents meet
    let corner = (near(corner.0) * ONE, near(corner.1) * ONE);
    let toward = |p: i128, q: i128| near(p + ((((q - p) >> 24) * k) >> 32)) as i64;
    Piece::new([
        (near(p0.0) as i64, near(p0.1) as i64),
        (toward(p0.0, corner.0), toward(p0.1, corner.1)),
        (toward(p3.0, corner.0), toward(p3.1, corner.1)),
        (near(p3.0) as i64, near(p3.1) as i64),
    ])
}
fn arc(rect: Rect, b: Bounds, a: Arc, close: bool) -> Path {
    let (c, r) = middle(b);
    let cw = a.clockwise;
    let mut p = Path::new();
    let (w, h) = (
        rect.right as i128 - rect.left as i128,
        rect.bottom as i128 - rect.top as i128,
    );
    // Twice the distance from the middle of the rectangle, y in the direction of the path.
    let ray = |q: (i32, i32)| {
        let (x, y) = (
            2 * q.0 as i128 - rect.left as i128 - rect.right as i128,
            2 * q.1 as i128 - rect.top as i128 - rect.bottom as i128,
        );
        (x, if cw { y } else { -y })
    };
    let quadrant = |(x, y): (i128, i128)| match (x >= 0, y >= 0) {
        (true, true) => 0,
        (false, true) => 1,
        (false, false) => 2,
        _ => 3,
    };
    let axis = |q: usize| match q & 3 {
        0 => (ONE, 0),
        1 => (0, ONE),
        2 => (-ONE, 0),
        _ => (0, -ONE),
    };
    let (s, e) = (ray(a.start), ray(a.end));
    let (qs, qe) = (quadrant(s), quadrant(e));
    let (us, ue) = (unit(s.0 * h, s.1 * w), unit(e.0 * h, e.1 * w));
    if qs == qe && s.0 * e.1 - s.1 * e.0 > 0 {
        p.add(part(c, r, us, ue, cw))
    } else {
        p.add(part(c, r, us, axis(qs + 1), cw));
        let mut q = (qs + 1) & 3;
        while q != qe {
            p.add(quarter(c, r, q, cw));
            q = (q + 1) & 3
        }
        p.add(part(c, r, axis(qe), ue, cw));
    }
    let (from, to) = (p.pieces().last().map_or(c, |l| l.p[3]), p.piece[0].p[0]);
    match a.kind {
        ArcKind::Arc if !close => p.closed = false,
        ArcKind::Pie => {
            p.line(from, c);
            p.line(c, to)
        }
        _ => p.line(from, to),
    }
    p
}

// ---- Pixels ----

fn floor_div(a: i128, b: i128) -> i128 {
    a.div_euclid(b.max(1))
} // b > 0
fn ceil_div(a: i128, b: i128) -> i128 {
    -floor_div(-a, b)
}
/// Column where the line a-b crosses the row at height `y`, rounded up; `unit` coordinates make a pixel. None if it doesn't.
fn cross(a: P, b: P, y: i64, unit: i64) -> Option<i64> {
    let (a, b) = if a.1 <= b.1 { (a, b) } else { (b, a) };
    if y < a.1 || y >= b.1 {
        return None;
    }
    let d = (b.1 - a.1) as i128;
    Some(ceil_div(
        a.0 as i128 * d + (y - a.1) as i128 * (b.0 - a.0) as i128,
        d * unit as i128,
    ) as i64)
}

/// The runs of one row, sorted and apart from each other.
struct Runs {
    r: [(i64, i64); 24],
    n: usize,
}
impl Runs {
    fn add(&mut self, mut x0: i64, mut x1: i64) {
        if x0 >= x1 {
            return;
        }
        let used = self.r.get(..self.n).unwrap_or(&[]);
        let i = used.iter().take_while(|r| r.1 < x0).count();
        let mut j = i + used.iter().skip(i).take_while(|r| r.0 <= x1).count();
        // A row of these shapes has a handful of runs. Should there ever be more than fit, close a gap rather than lose pixels.
        if i == j && self.n >= self.r.len() {
            if i < self.n {
                j = i + 1
            } else {
                return self.widen_last(x1);
            }
        }
        for r in used.iter().take(j).skip(i) {
            x0 = x0.min(r.0);
            x1 = x1.max(r.1)
        }
        if i == j {
            for m in (i..self.n).rev() {
                self.copy(m, m + 1)
            }
        } else {
            for m in j..self.n {
                self.copy(m, m + 1 + i - j)
            }
        }
        self.n = self.n + 1 + i - j;
        if let Some(r) = self.r.get_mut(i) {
            *r = (x0, x1)
        }
    }
    fn copy(&mut self, from: usize, to: usize) {
        if let Some(&v) = self.r.get(from) {
            if let Some(t) = self.r.get_mut(to) {
                *t = v
            }
        }
    }
    fn without(&self, other: &Runs) -> Runs {
        let mut left = Runs {
            r: [(0, 0); 24],
            n: 0,
        };
        for &(mut x0, x1) in self.r.iter().take(self.n) {
            for &(a, b) in other.r.iter().take(other.n) {
                left.add(x0, a.min(x1));
                x0 = x0.max(b);
            }
            left.add(x0, x1);
        }
        left
    }
    fn has(&self, x0: i64, x1: i64) -> bool {
        self.r.iter().take(self.n).any(|r| r.0 <= x0 && r.1 > x1)
    }
    fn widen_last(&mut self, x1: i64) {
        if let Some(r) = self.r.last_mut() {
            r.1 = r.1.max(x1)
        }
    }
    fn send(&self, y: i32, emit: &mut dyn FnMut(i32, i32, i32)) {
        for r in self.r.iter().take(self.n) {
            let (a, b) = (
                r.0.max(i32::MIN as i64) as i32,
                r.1.min(i32::MAX as i64) as i32,
            );
            if r.0 <= i32::MAX as i64 && r.1 > i32::MIN as i64 && a < b {
                emit(y, a, b)
            }
        }
    }
}

enum Tool {
    Fill,
    Thin,
    Wide(Nib),
}

/// The part of row `y` that a one pixel wide line lights by the grid intersect rule.
fn thin(s: &Seg, y: i64, out: &mut Runs) {
    let (dx, dy) = s.dir();
    let steep = dy.abs() > dx.abs();
    let diagonal = dy.abs() == dx.abs();
    if dx == 0 && dy == 0 {
        return;
    }
    // u runs along the longer side, v across.
    let turn = |p: P| if steep { (p.1, p.0) } else { p };
    let (a, b) = (turn(s.a), turn(s.b));
    let (du, dv) = (b.0 - a.0, b.1 - a.1);
    let (n, dv) = if du < 0 {
        (-du as i128, -dv as i128)
    } else {
        (du as i128, dv as i128)
    };
    // Pixel v at pixel u: the nearest one, ties to the smaller.
    let base = (a.1 - 8) as i128 * n - a.0 as i128 * dv;
    let across = |u: i64| ceil_div(base + 16 * u as i128 * dv, 16 * n) as i64;
    let inside = |p: P, u: i64| {
        let (x, y) = turn((p.0 - 16 * u, p.1 - 16 * across(u)));
        let d = x.abs() + y.abs();
        d < 8
            || d == 8
                && if y == 0 {
                    x > 0 || diagonal
                } else {
                    y > 0 && (x == 0 || diagonal)
                }
    };
    // Pixels whose middle is passed from a up to but not including b, then the ends by their diamonds.
    let step = if du > 0 { 1 } else { -1 };
    let before = |u: i64| if du > 0 { (u - 1) >> 4 } else { (u >> 4) + 1 };
    let (mut first, mut last) = (before(a.0) + step, before(b.0));
    if inside(a, first - step) {
        first -= step
    }
    if inside(b, last) {
        last -= step
    }
    let (lo, hi) = if du > 0 { (first, last) } else { (last, first) };
    if lo > hi {
        return;
    }
    if steep {
        if y >= lo && y <= hi {
            let x = across(y);
            out.add(x, x + 1)
        }
        return;
    }
    // Solve across(u) = y for u.
    let (top, bottom) = (16 * n * (y - 1) as i128 - base, 16 * n * y as i128 - base);
    let (l, h) = if dv == 0 {
        if top < 0 && bottom >= 0 {
            (lo as i128, hi as i128)
        } else {
            return;
        }
    } else if dv > 0 {
        (floor_div(top, 16 * dv) + 1, floor_div(bottom, 16 * dv))
    } else {
        (ceil_div(-bottom, -16 * dv), ceil_div(-top, -16 * dv) - 1)
    };
    out.add(l.max(lo as i128) as i64, h.min(hi as i128) as i64 + 1);
}

/// A vertex of the polygonal pen: rounded to half pixels for the sides, exact for choosing the farthest one, and in 1/256 pixel
/// for joins and for turns and dots.
#[derive(Clone, Copy)]
struct Tip {
    side: P,
    exact: P,
    join: P,
    cap: P,
}
/// The pen: half of its vertices, against the clock from the right; the other half lies opposite.
struct Nib {
    v: [P; Nib::MAX],
    n: usize,
    by_tangent: bool,
    join_inner: bool,
    turn_inner: bool,
    reach: i64,
}
impl Nib {
    /// Vertices kept for half a pen. Enough to follow the flattening up to width 2000; wider pens get flatter corners.
    const MAX: usize = 64;
    fn new(w: i64, filled: bool) -> Nib {
        // Inner: joins (or turns and dots) leave out the pixels exactly on the edge of the pen. All three are measured.
        let mut nib = Nib {
            v: [(0, 0); Nib::MAX],
            n: 0,
            by_tangent: !filled,
            join_inner: filled && w > 5,
            turn_inner: !filled || w > 5,
            reach: 8 * w + 16,
        };
        // Regular polygons with 6, 8, 12, 16 and 16 corners, rounded to half pixels.
        let small: &[P] = match w {
            2 => &[(16, 0), (8, -16), (-8, -16)],
            3 => &[(24, -8), (8, -24), (-8, -24), (-24, -8)],
            4 => &[
                (32, -8),
                (24, -24),
                (8, -32),
                (-8, -32),
                (-24, -24),
                (-32, -8),
            ],
            5 => &[
                (40, -8),
                (32, -24),
                (24, -32),
                (8, -40),
                (-8, -40),
                (-24, -32),
                (-32, -24),
                (-40, -8),
            ],
            6 => &[
                (48, -8),
                (40, -24),
                (24, -40),
                (8, -48),
                (-8, -48),
                (-24, -40),
                (-40, -24),
                (-48, -8),
            ],
            _ => &[],
        };
        for &p in small {
            nib.push(p)
        }
        if small.is_empty() {
            for q in 0..2 {
                let (p, mut t) = (quarter((0, 0), (8 * w, 8 * w), q, false), 0);
                while let Some(s) = p.seg(t, false) {
                    nib.push(s.a);
                    t = s.t1.max(t + T / (Nib::MAX as i64 / 2)) & -(T / (Nib::MAX as i64 / 2))
                }
            }
        }
        nib
    }
    fn push(&mut self, p: P) {
        if let Some(v) = self.v.get_mut(self.n) {
            *v = p;
            self.n += 1
        }
    }
    fn tip(&self, i: usize) -> Tip {
        let i = i % (2 * self.n).max(1);
        let opposite = i >= self.n;
        let p = self
            .v
            .get(if opposite { i - self.n } else { i })
            .copied()
            .unwrap_or((0, 0));
        let p = if opposite { (-p.0, -p.1) } else { p };
        let half = |v: i64| (v.abs() + 4) / 8 * 8 * v.signum();
        let fine = |inner: bool| {
            (
                p.0 * 16 - inner as i64 * p.0.signum(),
                p.1 * 16 - inner as i64 * p.1.signum(),
            )
        };
        Tip {
            side: (half(p.0), half(p.1)),
            exact: p,
            join: fine(self.join_inner),
            cap: fine(self.turn_inner),
        }
    }
    /// The vertex farthest to the side of a segment. The pen is convex, so it is found by climbing from vertex `from`.
    fn pick(&self, p: &Piece, s: &Seg, from: usize) -> usize {
        let (first, last) = (s.t0 == 0, s.t1 == T);
        let d = |a: P, b: P| (b.0 - a.0, b.1 - a.1);
        let end = if first {
            d(p.p[0], p.p[1])
        } else {
            d(p.p[2], p.p[3])
        };
        let tangent = self.by_tangent && !p.line && first != last && end != (0, 0);
        let (x, y) = if tangent { end } else { s.dir() };
        let far = |t: &Tip| t.exact.1 as i128 * x as i128 - t.exact.0 as i128 * y as i128;
        let along = |t: &Tip| {
            if self.by_tangent {
                (t.side.0 + t.side.1) as i128
            } else {
                t.side.0 as i128 * x as i128 + t.side.1 as i128 * y as i128
            }
        };
        let better = |a: &Tip, b: &Tip| far(a) > far(b) || far(a) == far(b) && along(a) < along(b);
        let all = (2 * self.n).max(1);
        let mut best = from % all;
        for step in [1, all - 1] {
            for _ in 0..all {
                let i = (best + step) % all;
                if better(&self.tip(i), &self.tip(best)) {
                    best = i
                } else {
                    break;
                }
            }
        }
        best
    }
    /// The fan around `c` from vertex `i` on over `steps` vertices.
    fn fan(&self, c: P, i: usize, steps: usize, back: bool, kind: Fan, y: i64, out: &mut Runs) {
        let mut row = Span::new(y);
        let c = (c.0 * 16, c.1 * 16);
        row.to(c);
        for k in 0..=steps {
            let t = self.tip(i + if back { 2 * self.n - k } else { k });
            let v = match kind {
                Fan::Dot => t.cap,
                _ if k == 0 || k == steps => (t.side.0 * 16, t.side.1 * 16),
                Fan::Back => t.cap,
                _ => t.join,
            };
            row.to((c.0 + v.0, c.1 + v.1));
        }
        row.to(c);
        row.done(out);
    }
    /// Where row `y` cuts the pen's diameter at the point `t` of a piece, between two segments, and on which side the pen's
    /// vertex is. None if it doesn't.
    fn cut(&self, p: &Piece, t: i64, back: bool, from: usize, y: i64) -> Option<(i64, bool)> {
        let h = t & t.wrapping_neg();
        if t <= 0 || t >= T || p.flat(t - h, t + h) {
            return None;
        }
        let (c, i) = (p.at(t), self.pick(p, &p.seg(t, back)?, from));
        let v = self.tip(i).side;
        let up = v.1 < 0;
        Some((
            cross(
                (16 * (c.0 + v.0), 16 * (c.1 + v.1)),
                (16 * (c.0 - v.0), 16 * (c.1 - v.1)),
                256 * y,
                256,
            )?,
            up,
        ))
    }
    /// A row that cuts the pen's diameter at every point from `t` on up to a later one is covered between the cuts without a
    /// gap: each segment and each join there covers what lies between two cuts. Height and direction are monotone, so looking
    /// at the two ends is enough. Adds the longest such stretch found by halving, so that `skip` can jump over it.
    fn bridge(&self, p: &Piece, mut t: i64, back: bool, from: usize, y: i64, out: &mut Runs) {
        let Some((x, up)) = self.cut(p, t, back, from, y) else {
            return;
        };
        let (mut end, mut h) = (x, T / 2);
        while h > 0 {
            let to = if back { (t - 1) & -h } else { (t & -h) + h };
            match self.cut(p, to, back, from, y) {
                Some((x, u)) if u == up => {
                    t = to;
                    end = x
                }
                _ => h /= 2,
            }
        }
        out.add(x.min(end), x.max(end));
    }
    /// Row `y` of what the pen covers along segment `s` of piece `k` and around its end; `start`: also around its beginning.
    /// `hint` is the pen vertex of the segment before, a good place to look for the next one.
    fn draw(
        &self,
        path: &Path,
        k: usize,
        s: &Seg,
        start: bool,
        hint: &mut usize,
        memo: &mut Memo,
        y: i64,
        out: &mut Runs,
    ) {
        let Some(p) = path.pieces().get(k) else {
            return;
        };
        if s.a == s.b {
            return;
        }
        if path.square {
            // the sides of a rectangle, with full corners
            let w = self.reach - 16;
            if 16 * y >= s.a.1.min(s.b.1) - w && 16 * y < s.a.1.max(s.b.1) + w {
                out.add(
                    (s.a.0.min(s.b.0) - w + 15) >> 4,
                    (s.a.0.max(s.b.0) + w + 15) >> 4,
                )
            }
            return;
        }
        // With a pen as large as the shape most segments add nothing to the row.
        if out.has(
            (s.a.0.min(s.b.0) - self.reach) >> 4,
            (s.a.0.max(s.b.0) + self.reach) >> 4,
        ) {
            return;
        }
        let i = memo.pick(self, k + path.tag, p, s, *hint);
        *hint = i;
        let v = self.tip(i).side;
        let mut row = Span::new(y);
        for (c, f) in [(s.a, 16), (s.b, 16), (s.b, -16), (s.a, -16), (s.a, 16)] {
            row.to((c.0 * 16 + v.0 * f, c.1 * 16 + v.1 * f))
        }
        row.done(out);
        let near = |c: P| (c.1 - 16 * y).abs() <= self.reach;
        let (half, all) = (self.n, 2 * self.n);
        if start && near(s.a) {
            self.fan(s.a, i + half, half, false, Fan::End, y, out)
        }
        if !near(s.b) {
            return;
        }
        let next = path
            .next(k, s.t1, memo)
            .and_then(|(l, n)| Some(memo.pick(self, l + path.tag, path.pieces().get(l)?, &n, i)));
        match next.map(|n| (n + all - i) % all.max(1)) {
            None => self.fan(s.b, i, half, false, Fan::End, y, out),
            Some(0) => {}
            Some(turn) if turn == half => self.fan(s.b, i, half, false, Fan::Back, y, out),
            Some(turn) if turn < half => self.fan(s.b, i, turn, false, Fan::Join, y, out),
            Some(turn) => self.fan(s.b, i + half, all - turn, true, Fan::Join, y, out),
        }
    }
}
/// Where a fan of pen vertices is drawn: at a join, at an open end, where the path turns back, or around a single point.
#[derive(Clone, Copy, PartialEq)]
enum Fan {
    Join,
    End,
    Back,
    Dot,
}
/// What a convex polygon in 1/256 pixel covers of one row.
struct Span {
    y: i64,
    lo: i64,
    hi: i64,
    last: Option<P>,
}
impl Span {
    fn new(y: i64) -> Span {
        Span {
            y: y * 256,
            lo: i64::MAX,
            hi: i64::MIN,
            last: None,
        }
    }
    fn to(&mut self, p: P) {
        if let Some(x) = self.last.and_then(|l| cross(l, p, self.y, 256)) {
            self.lo = self.lo.min(x);
            self.hi = self.hi.max(x)
        }
        self.last = Some(p);
    }
    fn done(&self, out: &mut Runs) {
        out.add(self.lo, self.hi)
    }
}

impl Path {
    fn stroke(&self, how: Stroke, filled: bool, rows: Range<i32>, emit: Emit) {
        match how {
            Stroke::Nothing => {}
            Stroke::Thin => self.draw(&Tool::Thin, rows, emit),
            Stroke::Wide(w) => self.draw(&Tool::Wide(Nib::new(w, filled)), rows, emit),
            Stroke::Solid => self.draw(&Tool::Fill, rows, emit),
        }
    }
    /// Fills the shape, leaving out what its wide pen covers: with R2_XORPEN and the like the brush doesn't show under the
    /// pen. A thin pen goes over the fill, except around a rectangle. All as on Windows 11.
    /// The pen's runs then go to `line`, and the result is true.
    fn fill(&self, outline: &Path, how: Stroke, rows: Range<i32>, emit: Emit, line: Emit) -> bool {
        let nib = match how {
            Stroke::Thin if self.square => Tool::Thin,
            Stroke::Nothing | Stroke::Thin => {
                self.draw(&Tool::Fill, rows, emit);
                return false;
            }
            Stroke::Wide(w) => Tool::Wide(Nib::new(w, true)),
            Stroke::Solid => return false,
        };
        let memo = &mut Memo::new();
        let mut inner = self.scan(&Tool::Fill, rows.clone(), memo);
        let Some(mut pen) = outline.scan(&nib, rows.clone(), memo) else {
            // The outline has nothing in these rows.
            self.draw(&Tool::Fill, rows, emit);
            return true;
        };
        // The pen reaches at least as far up and down as what it runs around.
        for y in pen.rows.clone() {
            let covered = pen.row(y, memo);
            if let Some(inner) = inner.as_mut().filter(|i| i.rows.contains(&y)) {
                inner.row(y, memo).without(&covered).send(y as i32, emit);
            }
            covered.send(y as i32, line);
        }
        true
    }
    fn draw(&self, tool: &Tool, rows: Range<i32>, emit: Emit) {
        let memo = &mut Memo::new();
        if let Some(mut scan) = self.scan(tool, rows, memo) {
            for y in scan.rows.clone() {
                scan.row(y, memo).send(y as i32, emit);
            }
        }
    }
    /// The rows of `rows` that the tool can reach. None if there are none.
    fn scan<'a>(&'a self, tool: &'a Tool, rows: Range<i32>, memo: &mut Memo) -> Option<Scan<'a>> {
        let all = self.pieces();
        let reach = if let Tool::Wide(n) = tool {
            n.reach
        } else {
            16
        } + 16;
        let ends = || all.iter().flat_map(|p| [p.p[0].1, p.p[3].1]);
        let (top, bottom) = (ends().min()?, ends().max()?);
        if let Tool::Fill = tool {
            // a shape without a column to fill can still be billions of rows high
            let columns = || {
                all.iter()
                    .flat_map(|p| [(p.p[0].0 + 15) >> 4, (p.p[3].0 + 15) >> 4])
            };
            if columns().min() == columns().max() {
                return None;
            }
        }
        let first = self.next(0, 0, memo).map(|(k, s)| (k, s.t0)); // None: the whole path is one point
        let (from, to) = (
            ((top - reach) >> 4).max(rows.start as i64),
            (((bottom + reach) >> 4) + 1).min(rows.end as i64),
        );
        if from >= to {
            return None;
        }
        let mut now: [Option<Seg>; 8] = [None; 8];
        for (s, p) in now.iter_mut().zip(all) {
            *s = p.enter(16 * from - reach)
        }
        Some(Scan {
            path: self,
            tool,
            reach,
            rows: from..to,
            now,
            hint: 0,
            first,
        })
    }
}

/// Goes down a path row by row. Every piece is monotone in y, so its segments come into play and leave in order.
struct Scan<'a> {
    path: &'a Path,
    tool: &'a Tool,
    reach: i64,
    rows: Range<i64>,
    now: [Option<Seg>; 8],
    /// The pen vertex used last.
    hint: usize,
    /// The path's first segment.
    first: Option<(usize, i64)>,
}
impl Scan<'_> {
    /// The runs of row `y`, which is below the one asked for before.
    fn row(&mut self, y: i64, memo: &mut Memo) -> Runs {
        let (path, tool, reach, first) = (self.path, self.tool, self.reach, self.first);
        let (all, now, hint) = (path.pieces(), &mut self.now, &mut self.hint);
        let mut out = Runs {
            r: [(0, 0); 24],
            n: 0,
        };
        let (mut x, mut n) = ([0i64; 24], 0);
        for (k, (cur, p)) in now.iter_mut().zip(all).enumerate() {
            let back = !p.down();
            let onward = |s: &Seg, memo: &mut Memo| {
                memo.seg(k + path.tag, p, if back { s.t0 } else { s.t1 }, back)
            };
            while let Some(s) = cur {
                if s.a.1.max(s.b.1) + reach >= 16 * y {
                    break;
                }
                *cur = onward(s, memo)
            }
            let (mut it, mut count) = (*cur, 0);
            while let Some(s) = it {
                if s.a.1.min(s.b.1) - reach > 16 * y {
                    break;
                }
                match tool {
                    Tool::Fill => {
                        if let Some(mut c) = cross(s.a, s.b, 16 * y, 16) {
                            for v in x.iter_mut().take(n) {
                                if c < *v {
                                    core::mem::swap(&mut c, v)
                                }
                            } // stays sorted
                            if let Some(v) = x.get_mut(n) {
                                *v = c;
                                n += 1
                            }
                        }
                    }
                    Tool::Thin => thin(&s, y, &mut out),
                    Tool::Wide(nib) => nib.draw(
                        path,
                        k,
                        &s,
                        !path.closed && first == Some((k, s.t0)),
                        hint,
                        memo,
                        y,
                        &mut out,
                    ),
                }
                it = match tool {
                    _ if count >= MANY => {
                        // the row lies near a long stretch of the curve
                        let t = if back { s.t0 } else { s.t1 };
                        if let (Tool::Wide(nib), true) = (tool, count.is_power_of_two()) {
                            nib.bridge(p, t, back, *hint, y, &mut out)
                        }
                        p.seg(p.skip(t, back, reach, reach - 24, y, &out), back)
                    }
                    _ => onward(&s, memo),
                };
                count += 1;
            }
        }
        if let (Tool::Wide(nib), None) = (tool, first) {
            nib.fan(
                path.piece[0].p[0],
                0,
                2 * nib.n,
                false,
                Fan::Dot,
                y,
                &mut out,
            )
        }
        for c in x.get(..n).unwrap_or(&[]).chunks_exact(2) {
            if let [a, b] = c {
                out.add(*a, *b)
            }
        }
        out
    }
}
