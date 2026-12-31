//! Regions as outlines: a region's rectangles to polygons, and polygons back to rectangles.
//!
//! Measured on Windows 11 with 20 transforms: a pixel belongs to a polygon when the point at its
//! upper left corner lies inside, with the corners of the polygon in 1/16 of a pixel.

use core::ops::ControlFlow;
use win32k_sys::win32k::*;

/// Collects rectangles that come sorted by row and then from left to right. Those that touch are
/// one, and equal rows below each other are one band, so equal areas have equal rectangles.
pub(crate) struct Bands<'a> {
    rects: &'a mut [RECTL],
    count: usize,
    /// The first rectangle of the row that is being filled.
    row: usize,
    /// The first rectangle of the band above that row.
    above: usize,
}

impl<'a> Bands<'a> {
    /// `rects` has room for every rectangle that is added.
    pub(crate) fn new(rects: &'a mut [RECTL]) -> Self {
        Bands {
            rects,
            count: 0,
            row: 0,
            above: 0,
        }
    }

    pub(crate) fn add(&mut self, r: RECTL) {
        if r.left >= r.right || r.top >= r.bottom {
            return;
        }
        if self.count > self.row {
            let last = &mut self.rects[self.count - 1];
            if last.top != r.top {
                self.end_row();
            } else if r.left <= last.right {
                last.right = last.right.max(r.right);
                return;
            }
        }
        self.rects[self.count] = r;
        self.count += 1;
    }

    /// The row extends the band above when it continues it, and is a band of its own otherwise.
    fn end_row(&mut self) {
        let (upper, lower) = self.rects[self.above..self.count].split_at_mut(self.row - self.above);
        let continues = upper.len() == lower.len()
            && upper
                .iter()
                .zip(lower.iter())
                .all(|(a, b)| a.bottom == b.top && a.left == b.left && a.right == b.right);
        if continues {
            for (a, b) in upper.iter_mut().zip(lower.iter()) {
                a.bottom = b.bottom;
            }
            self.count = self.row;
        } else {
            self.above = self.row;
        }
        self.row = self.count;
    }

    /// The number of rectangles and the box around them.
    pub(crate) fn finish(mut self) -> (usize, RECTL) {
        self.end_row();
        let rects = &self.rects[..self.count];
        let (Some(&first), Some(last)) = (rects.first(), rects.last()) else {
            return (
                0,
                RECTL {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
            );
        };
        let bounds = RECTL {
            left: rects.iter().fold(first.left, |v, r| v.min(r.left)),
            top: first.top,
            right: rects.iter().fold(first.right, |v, r| v.max(r.right)),
            bottom: last.bottom,
        };
        (self.count, bounds)
    }
}

/// A corner of a region's outline, and the corners at the other ends of its two edges.
#[derive(Copy, Clone)]
pub(crate) struct Corner {
    at: POINT,
    across: u32,
    along: u32,
}

/// Traces the outline of `rects`, a region's rectangles in bands: `points` gets the corners and
/// `counts` the number in each polygon. Returns the number of polygons.
///
/// `corners` and `points` have room for four and `sides` for two entries per rectangle.
pub(crate) fn trace_outline(
    rects: &[RECTL],
    corners: &mut [Corner],
    sides: &mut [u32],
    points: &mut [POINT],
    counts: &mut [u32],
) -> usize {
    let side = |s: usize| {
        if s % 2 == 0 {
            rects[s / 2].left
        } else {
            rects[s / 2].right
        }
    };
    let band_end = |from: usize| {
        let same = |r: &&RECTL| r.top == rects[from].top;
        from + rects[from..].iter().take_while(same).count()
    };

    // The corners on each horizontal line, from the sides that end and begin there. A side is
    // 2 * rectangle, plus 1 for the right one; `sides` has the corner at its upper end.
    let mut used = 0;
    let mut upper = 0..0;
    loop {
        let start = upper.end;
        let next = if start < rects.len() {
            start..band_end(start)
        } else {
            start..start
        };
        if upper.is_empty() && next.is_empty() {
            break;
        }
        let touch =
            !upper.is_empty() && !next.is_empty() && rects[upper.start].bottom == rects[start].top;
        let lines = if touch || upper.is_empty() || next.is_empty() {
            [(upper.clone(), next.clone()), (0..0, 0..0)]
        } else {
            [(upper.clone(), 0..0), (0..0, next.clone())]
        };
        for (above, below) in lines {
            let y = match (above.is_empty(), below.is_empty()) {
                (true, true) => continue,
                (false, _) => rects[above.start].bottom,
                (true, false) => rects[below.start].top,
            };
            let first = used;
            let (mut a, mut b) = (2 * above.start, 2 * below.start);
            loop {
                let (more_a, more_b) = (a < 2 * above.end, b < 2 * below.end);
                if !more_a && !more_b {
                    break;
                }
                // Right sides first: where two rectangles touch at a corner, each keeps its own.
                let key = |s: usize| (side(s), s % 2 == 0);
                if more_a && more_b && key(a) == key(b) {
                    sides[b] = sides[a];
                    a += 1;
                    b += 1;
                    continue;
                }
                let corner = used as u32;
                let from_above = more_a && (!more_b || key(a) < key(b));
                let s = if from_above { a } else { b };
                corners[used] = Corner {
                    at: POINT { x: side(s), y },
                    across: 0,
                    along: 0,
                };
                if from_above {
                    corners[used].along = sides[a];
                    corners[sides[a] as usize].along = corner;
                    a += 1;
                } else {
                    sides[b] = corner;
                    b += 1;
                }
                used += 1;
            }
            for pair in (first..used).step_by(2) {
                corners[pair].across = pair as u32 + 1;
                corners[pair + 1].across = pair as u32;
            }
        }
        upper = next;
    }

    const DONE: u32 = u32::MAX;
    let (mut polygons, mut n) = (0, 0);
    for first in 0..used {
        let start = n;
        let mut i = first;
        while corners[i].across != DONE {
            let j = corners[i].along as usize;
            points[n] = corners[i].at;
            points[n + 1] = corners[j].at;
            n += 2;
            corners[i].across = DONE;
            i = core::mem::replace(&mut corners[j].across, DONE) as usize;
        }
        if n != start {
            counts[polygons] = (n - start) as u32;
            polygons += 1;
        }
    }
    polygons
}

/// The first whole pixel at or after a coordinate in 1/16 of a pixel.
fn pixel_at(fix: i32) -> i32 {
    ((i64::from(fix) + 15) >> 4) as i32
}

/// A side of a polygon, from its upper to its lower end, and the pixel rows it crosses.
#[derive(Copy, Clone)]
pub(crate) struct Edge {
    top: i32,
    bottom: i32,
    from: POINT,
    to: POINT,
}

impl Edge {
    fn is_vertical(&self) -> bool {
        self.from.x == self.to.x
    }

    /// The first pixel at or right of the edge in row `y`, which the edge crosses.
    fn pixel_in_row(&self, y: i32) -> i32 {
        let dx = i64::from(self.to.x) - i64::from(self.from.x);
        let dy = (i64::from(self.to.y) - i64::from(self.from.y)) as u64;
        let down = (i64::from(y) * 16 - i64::from(self.from.y)) as u64;
        // Both factors have at most 32 bits.
        let product = dx.unsigned_abs() * down;
        let (whole, rest) = ((product / dy) as i64, product % dy != 0);
        let x = i64::from(self.from.x)
            + if dx < 0 {
                -whole
            } else {
                whole + i64::from(rest)
            };
        ((x + 15) >> 4) as i32
    }
}

/// Sorts by `key` in place, with n log n steps for any input. The library's sort has a path that
/// panics, which a driver can't have.
fn heap_sort<T>(items: &mut [T], key: impl Fn(&T) -> i32) {
    let sift_down = |items: &mut [T], mut at: usize| loop {
        let mut child = 2 * at + 1;
        if child >= items.len() {
            return;
        }
        if child + 1 < items.len() && key(&items[child]) < key(&items[child + 1]) {
            child += 1;
        }
        if key(&items[at]) >= key(&items[child]) {
            return;
        }
        items.swap(at, child);
        at = child;
    };
    for at in (0..items.len() / 2).rev() {
        sift_down(items, at);
    }
    for end in (1..items.len()).rev() {
        items.swap(0, end);
        sift_down(&mut items[..end], 0);
    }
}

/// Fills `edges` from polygons with corners in 1/16 of a pixel, sorted by their first row.
/// Returns their number; there is at most one for each point.
pub(crate) fn sorted_edges(points: &[POINT], counts: &[u32], edges: &mut [Edge]) -> usize {
    let mut n = 0;
    let mut start = 0;
    for &count in counts {
        let polygon = &points[start..start + count as usize];
        start += count as usize;
        for (i, &a) in polygon.iter().enumerate() {
            let b = polygon[(i + 1) % polygon.len()];
            let (from, to) = if a.y <= b.y { (a, b) } else { (b, a) };
            let (top, bottom) = (pixel_at(from.y), pixel_at(to.y));
            if top < bottom {
                edges[n] = Edge {
                    top,
                    bottom,
                    from,
                    to,
                };
                n += 1;
            }
        }
    }
    heap_sort(&mut edges[..n], |e| e.top);
    n
}

/// Calls `emit` with the area between the edges, sorted by row and then from left to right.
/// `active` and `xs` have room for one entry per edge. Stops when `emit` breaks.
pub(crate) fn scan_edges(
    edges: &[Edge],
    active: &mut [u32],
    xs: &mut [i32],
    mut emit: impl FnMut(RECTL) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let mut next = 0;
    let mut used = 0;
    let mut y = i32::MIN;
    loop {
        let mut kept = 0;
        for i in 0..used {
            if edges[active[i] as usize].bottom > y {
                active[kept] = active[i];
                kept += 1;
            }
        }
        used = kept;
        if used == 0 {
            match edges.get(next) {
                Some(edge) => y = edge.top,
                None => return ControlFlow::Continue(()),
            }
        }
        while next < edges.len() && edges[next].top <= y {
            active[used] = next as u32;
            used += 1;
            next += 1;
        }

        // Rows are the same until an edge begins or ends, if all of them are vertical.
        let mut end = edges.get(next).map_or(i32::MAX, |e| e.top);
        for (x, &i) in xs.iter_mut().zip(&active[..used]) {
            let edge = &edges[i as usize];
            *x = edge.pixel_in_row(y);
            end = end.min(if edge.is_vertical() {
                edge.bottom
            } else {
                y + 1
            });
        }
        let xs = &mut xs[..used];
        heap_sort(xs, |&x| x);
        for pair in xs.chunks_exact(2) {
            emit(RECTL {
                left: pair[0],
                top: y,
                right: pair[1],
                bottom: end,
            })?;
        }
        y = end;
    }
}
