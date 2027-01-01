//! Keeps the runs of the shapes drawn last. A program draws the same few buttons and markers over and over, and working
//! out an outline takes far longer than filling its runs.
//!
//! A shape's runs depend on its size, pen, corners and points, not on where it lies: moved by whole pixels it looks the
//! same (`tests/recent.rs`). So they are kept from its top left corner.
use crate::shapes::*;
use core::cell::RefCell;
use core::ops::Range;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering::*};

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Ellipse,
    /// The width and height of the corners' ellipse, in device units.
    RoundRect(i32, i32),
    /// With its two points on the surface.
    Arc(Arc),
}

/// The passes over a shape: the brush's, or the pen's with and without a brush.
#[derive(Clone, Copy)]
enum Pass {
    Fill,
    Outline { filled: bool },
}

const KEPT_SHAPES: usize = 16;
const RUNS: usize = 256;
/// Larger shapes and wider pens are worked out every time.
const LARGEST_KEPT: i32 = 256;
const PEN: i32 = 64;

type Key = [i32; 11];

struct Slot {
    key: [AtomicI32; 11],
    used: AtomicBool,
    /// Whether the fill drew the outline too.
    outlined: AtomicBool,
    count: AtomicUsize,
    runs: [AtomicU64; RUNS],
}

/// The runs of the last few shapes.
pub struct Recent {
    /// Whoever sets it has the slots. Nobody waits for it: a shape that finds it set is worked out.
    busy: AtomicBool,
    next: AtomicUsize,
    slots: [Slot; KEPT_SHAPES],
}

/// Runs from a shape's top left corner. The same run in several rows under each other is there once.
struct Record {
    runs: [u64; RUNS],
    count: usize,
    fits: bool,
}

/// One run in `rows` rows from `y` on, as it is kept.
#[derive(Clone, Copy)]
struct Run {
    y: i16,
    x0: i16,
    x1: i16,
    rows: u16,
    by_pen: bool,
}

impl Run {
    /// `rows` stays below 1 << 15: a shape that is kept has fewer.
    fn pack(self) -> u64 {
        let place = |v: i16, shift: u32| (v as u16 as u64) << shift;
        place(self.y, 0)
            | place(self.x0, 16)
            | place(self.x1, 32)
            | (self.rows as u64) << 48
            | (self.by_pen as u64) << 63
    }

    fn unpack(v: u64) -> Self {
        Run {
            y: v as i16,
            x0: (v >> 16) as i16,
            x1: (v >> 32) as i16,
            rows: (v >> 48) as u16 & 0x7FFF,
            by_pen: v >> 63 != 0,
        }
    }
}

impl Record {
    fn new() -> Self {
        Record {
            runs: [0; RUNS],
            count: 0,
            fits: true,
        }
    }

    fn add(&mut self, corner: (i32, i32), (y, x0, x1): (i32, i32, i32), by_pen: bool) {
        let near = |v: i32, from: i32| i16::try_from(v as i64 - from as i64);
        let (Ok(y), Ok(x0), Ok(x1)) = (near(y, corner.1), near(x0, corner.0), near(x1, corner.0))
        else {
            self.fits = false;
            return;
        };
        // The runs of the row above are among the last few.
        let last = self.count.saturating_sub(6)..self.count;
        for v in self.runs.get_mut(last).unwrap_or(&mut []) {
            let run = Run::unpack(*v);
            if (run.x0, run.x1, run.by_pen) == (x0, x1, by_pen)
                && run.y as i32 + run.rows as i32 == y as i32
            {
                *v = Run {
                    rows: run.rows + 1,
                    ..run
                }
                .pack();
                return;
            }
        }
        if let Some(v) = self.runs.get_mut(self.count) {
            let rows = 1;
            *v = Run {
                y,
                x0,
                x1,
                rows,
                by_pen,
            }
            .pack();
            self.count += 1;
        } else {
            self.fits = false;
        }
    }

    fn send(&self, corner: (i32, i32), rows: &Range<i32>, emit: Emit, line: Emit) {
        for &v in self.runs.iter().take(self.count) {
            let run = Run::unpack(v);
            let (x0, x1) = (corner.0 + run.x0 as i32, corner.0 + run.x1 as i32);
            let y = corner.1 + run.y as i32;
            for y in y.max(rows.start)..(y + run.rows as i32).min(rows.end) {
                if run.by_pen {
                    line(y, x0, x1)
                } else {
                    emit(y, x0, x1)
                }
            }
        }
    }
}

/// What a shape's runs depend on. None for one that isn't kept.
fn key(r: Rect, shape: Shape, pen: Pen, pass: Pass) -> Option<Key> {
    // Far away from the coordinates that are too large to be drawn.
    let near = |v: i32| (-(1 << 24)..1 << 24).contains(&v);
    if ![r.left, r.top, r.right, r.bottom].into_iter().all(near) {
        return None;
    }
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let (pen, width) = match pen {
        Pen::None => (0, 0),
        Pen::Solid(w) => (1, w),
        Pen::InsideFrame(w) => (2, w),
    };
    if !(1..=LARGEST_KEPT).contains(&w) || !(1..=LARGEST_KEPT).contains(&h) || width > PEN {
        return None;
    }
    let (kind, a, b, c, d) = match shape {
        Shape::Ellipse => (0, 0, 0, 0, 0),
        Shape::RoundRect(w, h) => (1, w, h, 0, 0),
        Shape::Arc(a) => {
            if ![a.start.0, a.start.1, a.end.0, a.end.1]
                .into_iter()
                .all(near)
            {
                return None;
            }
            (
                2 + a.kind as i32 * 2 + a.clockwise as i32,
                a.start.0 - r.left,
                a.start.1 - r.top,
                a.end.0 - r.left,
                a.end.1 - r.top,
            )
        }
    };
    let pass = match pass {
        Pass::Fill => 0,
        Pass::Outline { filled } => 1 + filled as i32,
    };
    Some([w, h, r.closed as i32, pen, width, pass, kind, a, b, c, d])
}

/// Works the shape out.
fn draw(
    r: Rect,
    shape: Shape,
    pen: Pen,
    pass: Pass,
    rows: Range<i32>,
    emit: Emit,
    line: Emit,
) -> bool {
    match (pass, shape) {
        (Pass::Fill, Shape::Ellipse) => return fill_ellipse(r, pen, rows, emit, line),
        (Pass::Fill, Shape::RoundRect(w, h)) => {
            return fill_round_rect(r, w, h, pen, rows, emit, line)
        }
        (Pass::Fill, Shape::Arc(a)) => return fill_arc(r, a, pen, rows, emit, line),
        (Pass::Outline { filled }, Shape::Ellipse) => outline_ellipse(r, pen, filled, rows, emit),
        (Pass::Outline { filled }, Shape::RoundRect(w, h)) => {
            outline_round_rect(r, w, h, pen, filled, rows, emit)
        }
        (Pass::Outline { filled }, Shape::Arc(a)) => outline_arc(r, a, pen, filled, rows, emit),
    }
    true
}

impl Recent {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Recent {
            busy: AtomicBool::new(false),
            next: AtomicUsize::new(0),
            slots: [const {
                Slot {
                    key: [const { AtomicI32::new(0) }; 11],
                    used: AtomicBool::new(false),
                    outlined: AtomicBool::new(false),
                    count: AtomicUsize::new(0),
                    runs: [const { AtomicU64::new(0) }; RUNS],
                }
            }; KEPT_SHAPES],
        }
    }

    /// The brush's part of a shape, as the `fill_…` functions: true if `line` got the pen's part too.
    pub fn fill(
        &self,
        r: Rect,
        shape: Shape,
        pen: Pen,
        rows: Range<i32>,
        emit: Emit,
        line: Emit,
    ) -> bool {
        self.pass(r, shape, pen, Pass::Fill, rows, emit, line)
    }

    /// The pen's part of a shape, as the `outline_…` functions.
    pub fn outline(
        &self,
        r: Rect,
        shape: Shape,
        pen: Pen,
        filled: bool,
        rows: Range<i32>,
        emit: Emit,
    ) {
        self.pass(
            r,
            shape,
            pen,
            Pass::Outline { filled },
            rows,
            emit,
            &mut |_, _, _| (),
        );
    }

    fn pass(
        &self,
        r: Rect,
        shape: Shape,
        pen: Pen,
        pass: Pass,
        rows: Range<i32>,
        emit: Emit,
        line: Emit,
    ) -> bool {
        let Some(key) = key(r, shape, pen, pass) else {
            return draw(r, shape, pen, pass, rows, emit, line);
        };
        let corner = (r.left, r.top);
        let mut record = Record::new();
        if let Some(outlined) = self.find(&key, &mut record) {
            record.send(corner, &rows, emit, line);
            return outlined;
        }
        // Every row, so that the next one finds them all, whatever is clipped now.
        let all = r.top - 2 * PEN..r.bottom + 2 * PEN;
        let outlined = {
            let record = RefCell::new(&mut record);
            let keep = |run, by_pen| {
                if let Ok(mut record) = record.try_borrow_mut() {
                    record.add(corner, run, by_pen)
                }
            };
            draw(
                r,
                shape,
                pen,
                pass,
                all,
                &mut |y, x0, x1| {
                    keep((y, x0, x1), false);
                    if rows.contains(&y) {
                        emit(y, x0, x1)
                    }
                },
                &mut |y, x0, x1| {
                    keep((y, x0, x1), true);
                    if rows.contains(&y) {
                        line(y, x0, x1)
                    }
                },
            )
        };
        if record.fits {
            self.keep(&key, &record, outlined);
        }
        outlined
    }

    /// Does `work` with the slots, unless somebody else has them.
    fn with_slots<R>(&self, work: impl FnOnce(&[Slot; KEPT_SHAPES]) -> Option<R>) -> Option<R> {
        self.busy
            .compare_exchange(false, true, Acquire, Relaxed)
            .ok()?;
        let result = work(&self.slots);
        self.busy.store(false, Release);
        result
    }

    fn find(&self, key: &Key, record: &mut Record) -> Option<bool> {
        self.with_slots(|slots| {
            let slot = slots.iter().find(|s| {
                s.used.load(Relaxed) && s.key.iter().zip(key).all(|(a, &b)| a.load(Relaxed) == b)
            })?;
            record.count = slot.count.load(Relaxed).min(RUNS);
            for (to, from) in record.runs.iter_mut().zip(&slot.runs).take(record.count) {
                *to = from.load(Relaxed);
            }
            Some(slot.outlined.load(Relaxed))
        })
    }

    fn keep(&self, key: &Key, record: &Record, outlined: bool) {
        self.with_slots(|slots| {
            let slot = slots.get(self.next.fetch_add(1, Relaxed) % KEPT_SHAPES)?;
            for (to, &from) in slot.key.iter().zip(key) {
                to.store(from, Relaxed);
            }
            for (to, &from) in slot.runs.iter().zip(&record.runs).take(record.count) {
                to.store(from, Relaxed);
            }
            slot.count.store(record.count, Relaxed);
            slot.outlined.store(outlined, Relaxed);
            slot.used.store(true, Relaxed);
            Some(())
        });
    }
}
