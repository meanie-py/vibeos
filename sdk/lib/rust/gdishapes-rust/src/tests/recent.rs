//! Shapes out of the store look as if they were worked out.
use super::*;
use std::vec::Vec;

/// The runs sorted: their order is free.
type Drawn = (bool, Vec<(char, i32, i32, i32)>);

fn direct(r: Rect, shape: Shape, pen: Pen, pass: usize, rows: core::ops::Range<i32>) -> Drawn {
    let out = core::cell::RefCell::new(Vec::new());
    let emit = &mut |y, a, b| out.borrow_mut().push(('b', y, a, b));
    let line = &mut |y, a, b| out.borrow_mut().push(('p', y, a, b));
    let filled = pass == 2;
    let ret = match (pass, shape) {
        (0, Shape::Ellipse) => fill_ellipse(r, pen, rows, emit, line),
        (0, Shape::RoundRect(w, h)) => fill_round_rect(r, w, h, pen, rows, emit, line),
        (0, Shape::Arc(a)) => fill_arc(r, a, pen, rows, emit, line),
        (_, Shape::Ellipse) => {
            outline_ellipse(r, pen, filled, rows, emit);
            true
        }
        (_, Shape::RoundRect(w, h)) => {
            outline_round_rect(r, w, h, pen, filled, rows, emit);
            true
        }
        (_, Shape::Arc(a)) => {
            outline_arc(r, a, pen, filled, rows, emit);
            true
        }
    };
    let mut out = out.into_inner();
    out.sort_unstable();
    (ret, out)
}

fn stored(
    store: &Recent,
    r: Rect,
    shape: Shape,
    pen: Pen,
    pass: usize,
    rows: core::ops::Range<i32>,
) -> Drawn {
    let out = core::cell::RefCell::new(Vec::new());
    let emit = &mut |y, a, b| out.borrow_mut().push(('b', y, a, b));
    let line = &mut |y, a, b| out.borrow_mut().push(('p', y, a, b));
    let ret = if pass == 0 {
        store.fill(r, shape, pen, rows, emit, line)
    } else {
        store.outline(r, shape, pen, pass == 2, rows, emit);
        true
    };
    let mut out = out.into_inner();
    out.sort_unstable();
    (ret, out)
}

/// A small generator, so that a failure comes back.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, from: i32, to: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        from + (self.0 % (to - from) as u64) as i32
    }
    fn shape(&mut self) -> (Rect, Shape, Pen, usize) {
        let (w, h) = (self.roll(1, 60), self.roll(1, 60));
        let r = Rect {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
            closed: self.roll(0, 4) == 0,
        };
        let shape = match self.roll(0, 5) {
            0 | 1 => Shape::Ellipse,
            2 | 3 => Shape::RoundRect(self.roll(-3, 40), self.roll(-3, 40)),
            _ => Shape::Arc(Arc {
                kind: [ArcKind::Arc, ArcKind::Chord, ArcKind::Pie][self.roll(0, 3) as usize],
                start: (self.roll(-20, 80), self.roll(-20, 80)),
                end: (self.roll(-20, 80), self.roll(-20, 80)),
                clockwise: self.roll(0, 2) == 0,
            }),
        };
        let pen = match self.roll(0, 4) {
            0 => Pen::None,
            1 => Pen::Solid(1),
            2 => Pen::Solid(self.roll(2, 12)),
            _ => Pen::InsideFrame(self.roll(0, 12)),
        };
        (r, shape, pen, self.roll(0, 3) as usize)
    }
}

fn moved(r: Rect, shape: Shape, (x, y): (i32, i32)) -> (Rect, Shape) {
    let at = |p: (i32, i32)| (p.0 + x, p.1 + y);
    let r = Rect {
        left: r.left + x,
        top: r.top + y,
        right: r.right + x,
        bottom: r.bottom + y,
        ..r
    };
    let shape = match shape {
        Shape::Arc(a) => Shape::Arc(Arc {
            start: at(a.start),
            end: at(a.end),
            ..a
        }),
        s => s,
    };
    (r, shape)
}

fn compare(store: &Recent, dice: &mut Dice, shapes: usize) {
    for _ in 0..shapes {
        let (r, shape, pen, pass) = dice.shape();
        // First worked out, often with a part clipped away, then from the store in other places.
        for _ in 0..3 {
            let (r, shape) = moved(r, shape, (dice.roll(-3000, 3000), dice.roll(-3000, 3000)));
            let rows = match dice.roll(0, 3) {
                0 => r.top + dice.roll(-10, 40)..r.bottom + dice.roll(-40, 10),
                _ => -100_000..100_000,
            };
            assert_eq!(
                stored(store, r, shape, pen, pass, rows.clone()),
                direct(r, shape, pen, pass, rows.clone()),
                "{r:?} {shape:?} {pen:?} pass {pass} rows {rows:?}"
            );
        }
    }
}

#[test]
fn as_if_worked_out() {
    compare(
        &Recent::new(),
        &mut Dice(0x9E37_79B9_7F4A_7C15),
        if cfg!(miri) { 20 } else { 20_000 },
    );
}

/// What isn't kept: large shapes, wide pens, coordinates near the limit.
#[test]
fn too_large_to_keep() {
    let store = Recent::new();
    let far = (1 << 27) - 30;
    for (left, size, pen) in [
        (0, 600, 5),
        (0, 257, 1),
        (0, 256, 64),
        (0, 200, 65),
        (far, 20, 5),
        (far, 40, 5),
    ] {
        let r = Rect {
            left,
            top: 3,
            right: left + size,
            bottom: 3 + size,
            closed: false,
        };
        for _ in 0..2 {
            for shape in [Shape::Ellipse, Shape::RoundRect(9, 9)] {
                let (pen, rows) = (Pen::Solid(pen), -1000..1000);
                assert_eq!(
                    stored(&store, r, shape, pen, 1, rows.clone()),
                    direct(r, shape, pen, 1, rows)
                );
            }
        }
    }
}

#[test]
fn many_threads() {
    let store = Recent::new();
    std::thread::scope(|s| {
        for t in 1..=if cfg!(miri) { 2 } else { 8 } {
            let store = &store;
            // Pairs of threads draw the same shapes.
            s.spawn(move || {
                compare(
                    store,
                    &mut Dice(t / 2 + 77),
                    if cfg!(miri) { 5 } else { 4_000 },
                )
            });
        }
    });
}
