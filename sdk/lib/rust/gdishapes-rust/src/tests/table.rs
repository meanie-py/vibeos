//! Compares the drawing with what Windows 11 draws (tables/, made with the GDI documentation only).
//! `cargo test -p gdishapes-rust -- --nocapture` prints the worst cases.
use super::super::*;
use std::collections::BTreeMap;
use std::prelude::v1::*;
use std::{assert_eq, format, println, vec};

/// The table, unpacked with xz. A table that can't be read fails the test: nothing was compared.
fn unpack(name: &str) -> String {
    let path = format!("{}/tables/{name}.xz", env!("CARGO_MANIFEST_DIR"));
    let out = std::process::Command::new("xz")
        .args(["-dc", &path])
        .output()
        .unwrap_or_else(|e| panic!("the program xz is needed to unpack {path}: {e}"));
    assert!(
        out.status.success(),
        "xz can't unpack {path}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("a text table")
}
struct Case {
    name: String,
    f: BTreeMap<String, String>,
    kind: String,
    rows: Vec<Vec<u8>>,
}
fn runs(l: &str) -> Vec<u8> {
    let (mut v, mut n) = (vec![], 0usize);
    for c in l.bytes() {
        if c.is_ascii_digit() {
            n = n * 10 + (c - b'0') as usize
        } else {
            v.extend(std::iter::repeat(c).take(n));
            n = 0
        }
    }
    v
}
fn load(name: &str) -> Vec<Case> {
    let t = unpack(name);
    let mut out: Vec<Case> = vec![];
    for l in t.lines() {
        if let Some(h) = l.strip_prefix("S ") {
            let name = h.split(" ret=").next().unwrap().to_string();
            let f = name
                .split(' ')
                .filter_map(|w| w.split_once('='))
                .map(|(a, b)| (a.into(), b.into()))
                .collect();
            out.push(Case {
                kind: name.split(' ').next().unwrap().into(),
                name,
                f,
                rows: vec![],
            });
        } else if l == "E" || l.starts_with('#') || out.is_empty() {
            continue;
        } else {
            let rows = &mut out.last_mut().unwrap().rows;
            if let Some(n) = l.strip_prefix('-') {
                for _ in 0..n.parse().unwrap() {
                    rows.push(vec![])
                }
            } else if let Some(n) = l.strip_prefix('=') {
                let r = rows.last().unwrap().clone();
                for _ in 0..n.parse().unwrap() {
                    rows.push(r.clone())
                }
            } else {
                rows.push(runs(l))
            }
        }
    }
    out
}
struct Picture {
    w: usize,
    h: usize,
    p: Vec<u8>,
    outside: usize,
}
impl Picture {
    fn put(&mut self, y: i32, x0: i32, x1: i32, c: u8, start: i32) {
        for x in x0..x1 {
            let (a, b) = (x - start, y - start);
            if a < 0 || b < 0 || a as usize >= self.w || b as usize >= self.h {
                self.outside += 1
            } else {
                self.p[b as usize * self.w + a as usize] = c
            }
        }
    }
}
fn draw(c: &Case, at: i32, pad: i32) -> Picture {
    let n = |k: &str| c.f[k].parse::<i32>().unwrap();
    let (w, h) = (n("w"), n("h"));
    let mut pic = Picture {
        w: (w + 2 * pad) as usize,
        h: (h + 2 * pad) as usize,
        p: vec![],
        outside: 0,
    };
    pic.p = vec![b'.'; pic.w * pic.h];
    let r = Rect {
        left: at,
        top: at,
        right: at + w,
        bottom: at + h,
    };
    let i = c.f["pen"].find(|x: char| x.is_ascii_digit()).unwrap();
    let pw: i32 = c.f["pen"][i..].parse().unwrap();
    let pen = match &c.f["pen"][..i] {
        "null" => Pen::None,
        "inside" => Pen::InsideFrame(pw),
        _ => Pen::Solid(pw),
    };
    let arc = |kind| {
        let a: Vec<i32> = c.f["a"].split(',').map(|x| x.parse().unwrap()).collect();
        Arc {
            kind,
            start: (at + a[0], at + a[1]),
            end: (at + a[2], at + a[3]),
            clockwise: c.f["dir"] == "cw",
        }
    };
    let kind = match c.kind.as_str() {
        "arc" => ArcKind::Arc,
        "chord" => ArcKind::Chord,
        _ => ArcKind::Pie,
    };
    for (on, col) in [(c.f["fill"] == "1", b'f'), (pen != Pen::None, b'p')] {
        if !on {
            continue;
        }
        let all = at - pad..at + h + pad;
        let e = &mut |y, x0, x1| pic.put(y, x0, x1, col, at - pad);
        match (c.kind.as_str(), col) {
            ("ellipse", b'f') => fill_ellipse(r, pen, all.clone(), e),
            ("ellipse", _) => outline_ellipse(r, pen, c.f["fill"] == "1", all.clone(), e),
            ("roundrect", b'f') => fill_round_rect(r, n("ew"), n("eh"), pen, all.clone(), e),
            ("roundrect", _) => {
                outline_round_rect(r, n("ew"), n("eh"), pen, c.f["fill"] == "1", all.clone(), e)
            }
            (_, b'f') => fill_arc(r, arc(kind), pen, all.clone(), e),
            _ => outline_arc(r, arc(kind), pen, c.f["fill"] == "1", all.clone(), e),
        }
    }
    pic
}
fn diff(c: &Case, p: &Picture) -> (usize, String) {
    let (mut n, mut s) = (p.outside, String::new());
    for y in 0..p.h {
        for x in 0..p.w {
            let want = c
                .rows
                .get(y)
                .and_then(|r| r.get(x))
                .copied()
                .unwrap_or(b'.');
            let got = p.p[y * p.w + x];
            s.push(if want == got {
                '.'
            } else {
                n += 1;
                if want == b'.' {
                    '+'
                } else if got == b'.' {
                    '-'
                } else {
                    'x'
                }
            })
        }
        s.push('\n')
    }
    (n, s)
}

/// `at`: the shape's top left corner. The table's pictures start `pad` pixels before it.
/// `exact`: how many cases are the same to the pixel; `pixels`: how many pixels differ in the rest.
fn compare(name: &str, at: i32, pad: i32, cases: usize, exact: usize, pixels: usize) {
    let all = load(name);
    // GM_ADVANCED (mode=a) counts the right and bottom edges in; win32k doesn't draw that yet.
    let used: Vec<&Case> = all.iter().filter(|c| c.f["mode"] == "c").collect();
    let mut kinds: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut worst = vec![];
    for c in &used {
        let n = diff(c, &draw(c, at, pad)).0;
        let e = kinds
            .entry(format!("{:9} {}", c.kind, c.f["pen"]))
            .or_default();
        *e = [e[0] + 1, e[1] + (n == 0) as usize, e[2] + n];
        worst.push((n, &c.name));
    }
    worst.sort_by(|a, b| b.cmp(a));
    for (k, [n, same, off]) in &kinds {
        println!("{k:22} {n:5} cases, {same:5} exact, {off:6} pixels differ")
    }
    for (n, c) in worst.iter().take(10) {
        println!("{n:6}  {c}")
    }
    let sum = |i: usize| kinds.values().map(|e| e[i]).sum::<usize>();
    assert_eq!(
        (sum(0), sum(1), sum(2)),
        (cases, exact, pixels),
        "{name}: cases, exact ones, differing pixels"
    );
}
/// The comparison itself: 0 for the table's own picture, 1 with one pixel changed.
#[test]
fn the_comparison_counts() {
    for c in load("windows11-shapes.txt")
        .iter()
        .filter(|c| c.f["mode"] == "c")
    {
        let n = |k: &str| c.f[k].parse::<usize>().unwrap() + 24;
        let mut p = Picture {
            w: n("w"),
            h: n("h"),
            p: vec![b'.'; n("w") * n("h")],
            outside: 0,
        };
        for (y, r) in c.rows.iter().enumerate() {
            for (x, v) in r.iter().enumerate() {
                p.put(y as i32, x as i32, x as i32 + 1, *v, 0)
            }
        }
        assert_eq!(diff(c, &p).0, 0, "{}", c.name);
        p.p[0] = b'p';
        assert_eq!(diff(c, &p).0, 1, "{}", c.name);
    }
}
#[test]
fn as_windows_11_first_table() {
    compare("windows11-shapes.txt", 20, 12, 3716, 3531, 385)
}
#[test]
fn as_windows_11_second_table() {
    compare("windows11-shapes-2.txt", 40, 32, 3176, 2634, 923)
}
