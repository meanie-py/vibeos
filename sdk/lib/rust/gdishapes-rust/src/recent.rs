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

const SLOTS: usize = 16;
const RUNS: usize = 256;
/// Larger shapes and wider pens are worked out every time.
const SIZE: i32 = 256;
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
    slots: [Slot; SLOTS],
}

/// Runs from a shape's top left corner, in the order they were drawn.
struct Record {
    runs: [u64; RUNS],
    count: usize,
    fits: bool,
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
        let near =
            |v: i32, from: i32| i16::try_from(v as i64 - from as i64).map(|v| v as u16 as u64);
        match (
            near(y, corner.1),
            near(x0, corner.0),
            near(x1, corner.0),
            self.runs.get_mut(self.count),
        ) {
            (Ok(y), Ok(x0), Ok(x1), Some(run)) => {
                *run = y | x0 << 16 | x1 << 32 | (by_pen as u64) << 48;
                self.count += 1;
            }
            _ => self.fits = false,
        }
    }

    fn send(&self, corner: (i32, i32), rows: &Range<i32>, emit: Emit, line: Emit) {
        for &run in self.runs.iter().take(self.count) {
            let part = |shift: u32| (run >> shift) as u16 as i16 as i32;
            let y = corner.1 + part(0);
            if rows.contains(&y) {
                let (x0, x1) = (corner.0 + part(16), corner.0 + part(32));
                if run >> 48 != 0 {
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
    if !(1..=SIZE).contains(&w) || !(1..=SIZE).contains(&h) || width > PEN {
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
            }; SLOTS],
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
    fn with_slots<R>(&self, work: impl FnOnce(&[Slot; SLOTS]) -> Option<R>) -> Option<R> {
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
            let slot = slots.get(self.next.fetch_add(1, Relaxed) % SLOTS)?;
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
