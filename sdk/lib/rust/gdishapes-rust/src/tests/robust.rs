//! Away from the measured sizes: no panic or overflow, no pixel twice, valid runs, and time by the
//! number of rows only. The regular tests take a small part; all of it, by hand:
//! `cargo test --release -p gdishapes-rust -- --ignored --nocapture`.
//! A shape can be 134 million rows high, so a drawing at the limits gets 1000 rows and is stopped
//! after LIMIT runs (by a panic that is caught here).
use super::super::*;
use std::ops::Range;
use std::panic::{catch_unwind, panic_any, AssertUnwindSafe};
use std::prelude::v1::*;
use std::time::Instant;
use std::{assert_eq, eprintln, format, println, vec};
/// Every row there is (a row i32::MAX can't be named by a range).
const ALL: Range<i32> = i32::MIN..i32::MAX;
const EVERY: (i32, i32) = (i32::MIN, i32::MAX);
/// Windows' limit of coordinates and sizes.
const L: i32 = 1 << 27;
const LIMIT: usize = 20;
struct Stop;
#[derive(Default)]
struct Seen {
    drawings: usize,
    stopped: usize,
    empty: usize,
    runs: usize,
    slowest: f64,
    slow: String,
}
/// Runs one drawing. Rows must go down and the runs of a row to the right without touching, so no pixel can come twice.
fn check(name: &dyn Fn() -> String, limit: usize, seen: &mut Seen, f: &dyn Fn(Emit)) -> usize {
    let (mut n, mut last, start) = (0usize, None::<(i32, i32)>, Instant::now());
    let mut wrong = None;
    let end = catch_unwind(AssertUnwindSafe(|| {
        f(&mut |y, x0, x1| {
            if x0 >= x1 || last.map_or(false, |(ly, lx)| y < ly || y == ly && x0 <= lx) {
                wrong = Some((y, x0, x1, last));
                panic_any(Stop)
            }
            last = Some((y, x1));
            n += 1;
            if n >= limit {
                panic_any(Stop)
            }
        })
    }));
    assert!(wrong.is_none(), "{}: bad run {:?}", name(), wrong);
    if let Err(e) = end {
        if e.is::<Stop>() {
            seen.stopped += 1
        } else {
            panic!("panic in {}", name())
        }
    }
    let t = start.elapsed().as_secs_f64();
    if t > seen.slowest {
        seen.slowest = t;
        seen.slow = name()
    }
    seen.drawings += 1;
    seen.runs += n;
    seen.empty += (n == 0) as usize;
    n
}
fn all(
    r: Rect,
    pen: Pen,
    a: (i32, i32),
    b: (i32, i32),
    e: (i32, i32),
    rows: (i32, i32),
    limit: usize,
    seen: &mut Seen,
) -> usize {
    let n = |s: &'static str| {
        move || format!("{s} {r:?} {pen:?} {a:?} {b:?} corner {e:?} rows {rows:?}")
    };
    let mut sum = 0;
    let filled = (a.0 ^ e.1) & 1 == 1;
    sum += check(&n("fill_ellipse"), limit, seen, &|m| {
        fill_ellipse(r, pen, rows.0..rows.1, m, &mut |_, _, _| ());
    });
    sum += check(&n("outline_ellipse"), limit, seen, &|m| {
        outline_ellipse(r, pen, filled, rows.0..rows.1, m)
    });
    sum += check(&n("fill_round_rect"), limit, seen, &|m| {
        fill_round_rect(r, e.0, e.1, pen, rows.0..rows.1, m, &mut |_, _, _| ());
    });
    sum += check(&n("outline_round_rect"), limit, seen, &|m| {
        outline_round_rect(r, e.0, e.1, pen, filled, rows.0..rows.1, m)
    });
    for kind in [ArcKind::Arc, ArcKind::Chord, ArcKind::Pie] {
        for clockwise in [false, true] {
            let c = Arc {
                kind,
                start: a,
                end: b,
                clockwise,
            };
            sum += check(&n("fill_arc"), limit, seen, &|m| {
                fill_arc(r, c, pen, rows.0..rows.1, m, &mut |_, _, _| ());
            });
            sum += check(&n("outline_arc"), limit, seen, &|m| {
                outline_arc(r, c, pen, filled, rows.0..rows.1, m)
            });
        }
    }
    sum
}
/// One of the ten kinds of drawing: fill and outline of an ellipse, a round rectangle, an arc, a chord, a pie.
#[derive(Clone, Copy, Debug)]
struct Shape {
    r: Rect,
    pen: Pen,
    a: (i32, i32),
    b: (i32, i32),
    e: (i32, i32),
    kind: usize,
}
impl Shape {
    fn draw(&self, rows: Range<i32>, m: Emit) {
        let (r, pen, e) = (self.r, self.pen, self.e);
        let kind = [ArcKind::Arc, ArcKind::Chord, ArcKind::Pie][(self.kind / 2 + 1) % 3];
        let c = Arc {
            kind,
            start: self.a,
            end: self.b,
            clockwise: (self.a.0 ^ self.b.1) & 1 == 1,
        };
        let filled = self.e.0 & 1 == 1;
        match self.kind {
            0 => drop(fill_ellipse(r, pen, rows, m, &mut |_, _, _| ())),
            1 => outline_ellipse(r, pen, filled, rows, m),
            2 => drop(fill_round_rect(
                r,
                e.0,
                e.1,
                pen,
                rows,
                m,
                &mut |_, _, _| (),
            )),
            3 => outline_round_rect(r, e.0, e.1, pen, filled, rows, m),
            k if k % 2 == 0 => drop(fill_arc(r, c, pen, rows, m, &mut |_, _, _| ())),
            _ => outline_arc(r, c, pen, filled, rows, m),
        }
    }
    fn runs(&self, rows: Range<i32>) -> Vec<(i32, i32, i32)> {
        let mut v = vec![];
        self.draw(rows, &mut |y, x0, x1| v.push((y, x0, x1)));
        v
    }
    /// Corners at the limits of what is drawn.
    fn extreme(rnd: &mut dyn FnMut() -> u64, edge: &[i32], pens: &[Pen]) -> Shape {
        let mut two = || loop {
            let (a, b) = (
                edge[(rnd() % edge.len() as u64) as usize],
                edge[(rnd() % edge.len() as u64) as usize],
            );
            if a < b && ((b as i64) - (a as i64)) < L as i64 {
                break (a, b);
            }
        };
        let ((left, right), (top, bottom), p, q, e) = (two(), two(), two(), two(), two());
        Shape {
            r: Rect {
                left,
                top,
                right,
                bottom,
                closed: false,
            },
            pen: pens[(rnd() % pens.len() as u64) as usize],
            a: (p.0, q.1),
            b: (q.0, p.1),
            e,
            kind: (rnd() % 10) as usize,
        }
    }
    /// Some row of the shape: near an end or anywhere.
    fn row(&self, rnd: &mut dyn FnMut() -> u64) -> i32 {
        let (t, b) = (self.r.top as i64, self.r.bottom as i64);
        let n = rnd();
        (match n % 4 {
            0 => t - 8,
            1 => b - 15,
            2 => (t + b) / 2,
            _ => t + (n >> 8) as i64 % (b - t),
        })
        .clamp(i32::MIN as i64, i32::MAX as i64) as i32
    }
}
/// `part` 5 and up need a range of rows. `less`: how many times fewer drawings than the whole test.
fn run(whole: bool, less: u64) {
    std::panic::set_hook(Box::new(|i| {
        if !i.payload().is::<Stop>() {
            eprintln!("{i}")
        }
    }));
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut rnd = move || -> u64 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    // Within Windows' limits, and across them.
    let near = [
        -L,
        -L + 1,
        -L / 2,
        -(1 << 20),
        -65537,
        -1000,
        -3,
        -1,
        0,
        1,
        2,
        7,
        100,
        1000,
        65536,
        1 << 20,
        L / 2 - 1,
        L - 2,
        L - 1,
    ];
    let edge = [
        -L - 1,
        -L,
        L - 1,
        L,
        i32::MIN,
        i32::MIN + 1,
        -(1 << 30),
        -65537,
        -3,
        -1,
        0,
        1,
        2,
        7,
        100,
        65536,
        1 << 30,
        i32::MAX - 1,
        i32::MAX,
    ];
    let pens = [
        Pen::None,
        Pen::Solid(i32::MIN),
        Pen::Solid(-1),
        Pen::Solid(0),
        Pen::Solid(1),
        Pen::Solid(2),
        Pen::Solid(3),
        Pen::Solid(5),
        Pen::Solid(6),
        Pen::Solid(8),
        Pen::Solid(31),
        Pen::Solid(1000),
        Pen::Solid(1 << 14),
        Pen::Solid(i32::MAX),
        Pen::InsideFrame(i32::MIN),
        Pen::InsideFrame(0),
        Pen::InsideFrame(2),
        Pen::InsideFrame(7),
        Pen::InsideFrame(i32::MAX),
    ];

    if whole {
        // 1. Everything at the limits of i32 and of what is drawn, mixed at random; most of the rectangles are empty, inverted or too large.
        let mut s = Seen::default();
        let t = Instant::now();
        for i in 0..60000u64 / less {
            let mut e = || {
                if i % 2 == 0 {
                    edge[(rnd() % edge.len() as u64) as usize]
                } else {
                    near[(rnd() % near.len() as u64) as usize]
                }
            };
            let (r, a, b, c, y) = (
                Rect {
                    left: e(),
                    top: e(),
                    right: e(),
                    bottom: e(),
                    closed: false,
                },
                (e(), e()),
                (e(), e()),
                (e(), e()),
                e(),
            );
            all(
                r,
                pens[(rnd() % pens.len() as u64) as usize],
                a,
                b,
                c,
                (y, y.saturating_add(1000)),
                LIMIT,
                &mut s,
            );
        }
        println!(
            "limits:    {:7} drawings, {} stopped, {} empty, slowest {:.1} ms, {:.1} s",
            s.drawings,
            s.stopped,
            s.empty,
            s.slowest * 1e3,
            t.elapsed().as_secs_f64()
        );
        let drawn = |l: i32, r: i32| {
            let mut n = 0;
            for v in [false, true] {
                let r = if v {
                    Rect {
                        left: 0,
                        top: l,
                        right: 50,
                        bottom: r,
                        closed: false,
                    }
                } else {
                    Rect {
                        left: l,
                        top: 0,
                        right: r,
                        bottom: 50,
                        closed: false,
                    }
                };
                outline_ellipse(
                    r,
                    Pen::Solid(1),
                    false,
                    if v { l..l.saturating_add(2) } else { 20..22 },
                    &mut |_, _, _| n += 1,
                )
            }
            n > 0
        };
        for (l, r, yes) in [
            (0, L - 1, true),
            (-L, -1, true),
            (-1, L - 1, false),
            (0, L, false),
            (-L, 0, false),
            (L - 100, L - 1, true),
            (L - 100, L, false),
            (-L, -L + 100, true),
            (-L - 1, -L + 100, false),
            (i32::MIN, i32::MAX, false),
        ] {
            assert_eq!(drawn(l, r), yes, "{l}..{r}")
        }
        // The widest pen covers what it reaches: a huge pen covers the whole of a shape and its surroundings.
        for p in [1 << 14, 1 << 20, i32::MAX] {
            for filled in [false, true] {
                let mut n = 0;
                outline_ellipse(
                    Rect {
                        left: 0,
                        top: 0,
                        right: 3000,
                        bottom: 2000,
                        closed: false,
                    },
                    Pen::Solid(p),
                    filled,
                    0..100,
                    &mut |_, x0, x1| n += (x0 <= 0 && x1 >= 3000) as i32,
                );
                assert_eq!(n, 100, "pen {p}");
                let r = Rect {
                    left: 0,
                    top: 0,
                    right: 40000,
                    bottom: 40000,
                    closed: false,
                };
                let (mut a, mut b) = (vec![], vec![]);
                for y in (-9000..49000).step_by(997) {
                    outline_ellipse(r, Pen::Solid(p), filled, y..y + 1, &mut |y, x0, x1| {
                        a.push((y, x0, x1))
                    });
                    outline_ellipse(
                        r,
                        Pen::Solid(1 << 14),
                        filled,
                        y..y + 1,
                        &mut |y, x0, x1| b.push((y, x0, x1)),
                    );
                }
                assert!(a == b && !a.is_empty(), "pen {p}");
            }
        }
        // 2. Empty and inverted rectangles draw nothing.
        let mut s = Seen::default();
        for (l, t, r, b) in [
            (5, 5, 5, 9),
            (5, 5, 9, 5),
            (5, 5, 5, 5),
            (9, 5, 5, 9),
            (5, 9, 9, 5),
            (i32::MAX, i32::MAX, i32::MIN, i32::MIN),
        ] {
            for p in pens {
                assert_eq!(
                    all(
                        Rect {
                            left: l,
                            top: t,
                            right: r,
                            bottom: b,
                            closed: false,
                        },
                        p,
                        (0, 0),
                        (9, 0),
                        (3, 3),
                        EVERY,
                        LIMIT,
                        &mut s
                    ),
                    0
                )
            }
        }
        println!("empty:     {:7} drawings", s.drawings);
        // 3. Small shapes with every pen width, corners and arc points, the middle of the shape among them; none is stopped.
        let mut s = Seen::default();
        let t = Instant::now();
        for i in 0..20000u64 / less {
            let mut d = |n: u64| (rnd() % n) as i32;
            let (w, h) = (d(40) + 1, d(40) + 1);
            let r = Rect {
                left: -7,
                top: 11,
                right: w - 7,
                bottom: h + 11,
                closed: false,
            };
            let mid = (w / 2 - 7, h / 2 + 11);
            let p = d(24);
            let a = if i % 5 == 0 {
                mid
            } else {
                (d(99) - 50, d(99) - 40)
            };
            let b = match i % 7 {
                0 => mid,
                1 => a,
                _ => (d(99) - 50, d(99) - 40),
            };
            let pen = match i % 3 {
                0 => Pen::InsideFrame(p),
                1 => Pen::Solid(p),
                _ => Pen::Solid(d(5)),
            };
            all(
                r,
                pen,
                a,
                b,
                (d(60) - 10, d(60) - 10),
                EVERY,
                usize::MAX,
                &mut s,
            );
        }
        println!(
            "small:     {:7} drawings, {} runs, slowest {:.1} ms, {:.1} s",
            s.drawings,
            s.runs,
            s.slowest * 1e3,
            t.elapsed().as_secs_f64()
        );
        // 4. Large shapes, drawn completely.
        for (name, r, pen) in [
            (
                "2^27-1 wide, 1000 high, pen 1",
                Rect {
                    left: -L / 2,
                    top: 0,
                    right: L / 2 - 1,
                    bottom: 1000,
                    closed: false,
                },
                Pen::Solid(1),
            ),
            (
                "2^27-1 wide, 1000 high, pen 5",
                Rect {
                    left: -L / 2,
                    top: 0,
                    right: L / 2 - 1,
                    bottom: 1000,
                    closed: false,
                },
                Pen::Solid(5),
            ),
            (
                "100000 x 100000, pen 1",
                Rect {
                    left: 0,
                    top: 0,
                    right: 100000,
                    bottom: 100000,
                    closed: false,
                },
                Pen::Solid(1),
            ),
            (
                "100000 x 100000, pen 40",
                Rect {
                    left: 0,
                    top: 0,
                    right: 100000,
                    bottom: 100000,
                    closed: false,
                },
                Pen::Solid(40),
            ),
            (
                "20000 x 20000, inside frame 3000",
                Rect {
                    left: 0,
                    top: 0,
                    right: 20000,
                    bottom: 20000,
                    closed: false,
                },
                Pen::InsideFrame(3000),
            ),
        ] {
            let mut s = Seen::default();
            let c = (r.left as i64 + r.right as i64) as i32 / 2;
            all(
                r,
                pen,
                (c + 100, r.top - 5),
                (c - 1000, r.bottom),
                (r.right / 3, r.bottom / 3),
                EVERY,
                usize::MAX,
                &mut s,
            );
            println!(
                "{name}: {} drawings, {} runs, slowest {:.0} ms ({})",
                s.drawings,
                s.runs,
                s.slowest * 1e3,
                s.slow.split(' ').next().unwrap_or("")
            );
        }
    }
    if whole {
        return;
    }
    // 5. A range of rows gives exactly those rows of the whole drawing; an empty or inverted range gives nothing.
    let mut s = 0;
    let mut some = 0;
    let t = Instant::now();
    for i in 0..60000u64 / less {
        let size = if i % 10 == 0 { 2000 } else { 60 };
        let mut d = |n: i32| (rnd() % n as u64) as i32;
        let r = Rect {
            left: -7,
            top: 11,
            right: d(size) - 6,
            bottom: d(size) + 12,
            closed: false,
        };
        let q = Shape {
            r,
            pen: [
                Pen::None,
                Pen::Solid(d(3)),
                Pen::Solid(d(12)),
                Pen::Solid(d(90)),
                Pen::InsideFrame(d(30)),
            ][d(5) as usize],
            a: (d(2 * size) - size, d(2 * size) - size),
            b: (d(2 * size) - size, d(2 * size) - size),
            e: (d(size) - 10, d(size) - 10),
            kind: d(10) as usize,
        };
        let (a, b) = (d(size + 120) - 60, d(size + 120) - 60);
        let whole = q.runs(ALL);
        let want: Vec<_> = whole
            .iter()
            .copied()
            .filter(|x| x.0 >= a && x.0 < b)
            .collect();
        assert_eq!(q.runs(a..b), want, "{q:?} rows {a}..{b}");
        s += 1;
        some += (!want.is_empty() && want.len() < whole.len()) as usize;
    }
    println!("ranges:    {s:7} drawings the same as the whole, {some} of them a real part of it, {:.1} s", t.elapsed().as_secs_f64());
    // 6. The same at the largest sizes, where the whole takes too long: a range entered directly and one entered 1000 rows earlier.
    let mut s = 0;
    let mut some = 0;
    let t = Instant::now();
    for _ in 0..6000u64 / less {
        let q = Shape::extreme(&mut rnd, &near, &pens);
        let a = q.row(&mut rnd);
        let (direct, early) = (
            q.runs(a..a.saturating_add(20)),
            q.runs(a.saturating_sub(1000)..a.saturating_add(20)),
        );
        assert!(
            direct.iter().eq(early.iter().filter(|x| x.0 >= a)),
            "{q:?} from row {a}"
        );
        s += 1;
        some += (!direct.is_empty()) as usize;
    }
    println!(
        "far rows:  {s:7} drawings the same from two entries, {some} not empty, {:.1} s",
        t.elapsed().as_secs_f64()
    );
    // 7. Time for 1000 rows at the largest sizes, none left out.
    for (name, pens, times) in [
        ("no pen, pens up to 1", &pens[..5], 6000 / less),
        ("pens 2 to 1000", &pens[5..12], 6000 / less),
        ("the widest pen", &pens[12..13], 300 / less),
    ] {
        let (mut worst, mut what, mut tall) = (0f64, String::new(), 0);
        let t = Instant::now();
        for _ in 0..times {
            let q = Shape::extreme(&mut rnd, &near, pens);
            let a = q.row(&mut rnd);
            let one = Instant::now();
            q.draw(a..a.saturating_add(1000), &mut |_, _, _| {});
            let u = one.elapsed().as_secs_f64();
            tall += (q.r.right - q.r.left < 1001 && q.r.bottom - q.r.top > 1_000_000) as usize;
            if u > worst {
                worst = u;
                what = format!("{q:?} from row {a}")
            }
        }
        println!("1000 rows, {name}: {times} drawings, {tall} of them narrow and tall, slowest {:.1} ms, {:.1} s\n    {what}", worst * 1e3, t.elapsed().as_secs_f64());
    }
    // Narrow and as high as possible, every kind and pen, 1000 rows at the top, the middle and the bottom.
    let (mut worst, mut n) = (0f64, 0);
    for w in [1, 2, 7, 500] {
        for pen in pens {
            for kind in 0..10 {
                for a in [-L / 2 - 500, -500, L / 2 - 500] {
                    let q = Shape {
                        r: Rect {
                            left: 0,
                            top: -L / 2,
                            right: w,
                            bottom: L / 2 - 1,
                            closed: false,
                        },
                        pen,
                        a: (-5, 100),
                        b: (9, L / 4),
                        e: (3, L),
                        kind,
                    };
                    let one = Instant::now();
                    q.draw(a..a + 1000, &mut |_, _, _| {});
                    worst = worst.max(one.elapsed().as_secs_f64());
                    n += 1;
                }
            }
        }
    }
    println!(
        "1000 rows, narrow and 2^27-1 high: {n} drawings, slowest {:.1} ms",
        worst * 1e3
    );
    println!("ok");
}

#[test]
fn short_drawings() {
    run(true, 200)
}
#[test]
fn short_rows() {
    run(false, 200)
}
#[test]
#[ignore = "minutes: all drawings"]
fn all_drawings() {
    run(true, 1)
}
#[test]
#[ignore = "minutes: all ranges of rows"]
fn all_rows() {
    run(false, 1)
}
