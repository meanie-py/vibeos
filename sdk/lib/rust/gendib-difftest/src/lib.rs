//! gendib differential: every one of the 256 ROPs, for 8, 16 and 32 bpp destinations,
//! against 1/4/8/16/24/32 bpp sources (and none), with a pattern surface or a solid brush,
//! trivial or real colour translation, top-down and bottom-up surfaces, and overlapping
//! blits within one surface. The C (genuine gendib.c output) and the Rust (shipping
//! `tools/codegen gendib` output) run on byte-identical copies at the same alignment;
//! the destination bytes, including the guard bytes around them, must match.
//!
//! The helpers both sides call (XLATEOBJ_iXlate, DIB_DoRop, DIB_GetSourceIndex,
//! ColorFill) are one shared implementation here, so only the generated routines differ.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::missing_safety_doc)]

pub mod win32k {
    use core::ffi::c_void;
    pub type ULONG = u32;
    pub type LONG = i32;
    pub type BOOLEAN = u8;
    pub type ROP4 = u32;
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct SIZEL { pub cx: LONG, pub cy: LONG }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct POINTL { pub x: LONG, pub y: LONG }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct RECTL { pub left: LONG, pub top: LONG, pub right: LONG, pub bottom: LONG }
    #[repr(C)]
    pub struct SURFOBJ { pub sizlBitmap: SIZEL, pub pvScan0: *mut c_void, pub lDelta: LONG, pub iBitmapFormat: ULONG }
    #[repr(C)]
    pub struct XLATEOBJ { pub flXlate: ULONG, pub Salt: ULONG }
    #[repr(C)]
    pub struct BRUSHOBJ { pub iSolidColor: ULONG }
    #[repr(C)]
    pub struct BLTINFO {
        pub DestSurface: *mut SURFOBJ,
        pub SourceSurface: *mut SURFOBJ,
        pub PatternSurface: *mut SURFOBJ,
        pub XlateSourceToDest: *mut XLATEOBJ,
        pub DestRect: RECTL,
        pub SourcePoint: POINTL,
        pub Brush: *mut BRUSHOBJ,
        pub BrushOrigin: POINTL,
        pub Rop4: ROP4,
    }
    pub type PBLTINFO = *mut BLTINFO;
    pub const BMF_1BPP: u32 = 1;
    pub const BMF_4BPP: u32 = 2;
    pub const BMF_8BPP: u32 = 3;
    pub const BMF_16BPP: u32 = 4;
    pub const BMF_24BPP: u32 = 5;
    pub const BMF_32BPP: u32 = 6;
    pub const XO_TRIVIAL: u32 = 1;

    /// A non-trivial translation scrambles; NULL or XO_TRIVIAL is the identity.
    #[no_mangle]
    pub unsafe extern "C" fn XLATEOBJ_iXlate(pxlo: *mut XLATEOBJ, iColor: ULONG) -> ULONG {
        if pxlo.is_null() || (*pxlo).flXlate & XO_TRIVIAL != 0 {
            return iColor;
        }
        (iColor.wrapping_mul(0x9e37_79b1) ^ (*pxlo).Salt).rotate_left(7)
    }
}

pub mod dib_helpers {
    use crate::win32k::*;

    /// Bitwise ROP3: result bit = Rop bit number (P<<2 | S<<1 | D).
    #[no_mangle]
    pub extern "C" fn DIB_DoRop(Rop: ULONG, Dest: ULONG, Source: ULONG, Pattern: ULONG) -> ULONG {
        let mut r = 0;
        for bit in 0..32 {
            let i = ((Pattern >> bit) & 1) << 2 | ((Source >> bit) & 1) << 1 | ((Dest >> bit) & 1);
            r |= ((Rop >> i) & 1) << bit;
        }
        r
    }

    pub unsafe fn ROP4_USES_SOURCE(rop4: u32) -> u32 {
        (((rop4 & 0xCCCC) >> 2) != (rop4 & 0x3333)) as u32
    }

    pub unsafe fn ROP4_USES_PATTERN(rop4: u32) -> u32 {
        (((rop4 & 0xF0F0) >> 4) != (rop4 & 0x0F0F)) as u32
    }

    pub unsafe fn DIB_GetSourceIndex(pso: *mut SURFOBJ, x: i32, y: i32) -> u32 {
        harness_GetSourceIndex(pso, x, y)
    }

    #[no_mangle]
    pub unsafe extern "C" fn harness_GetSourceIndex(pso: *mut SURFOBJ, x: LONG, y: LONG) -> ULONG {
        let s = &*pso;
        assert!(x >= 0 && y >= 0 && x < s.sizlBitmap.cx && y < s.sizlBitmap.cy, "pattern read ({x},{y}) outside");
        let row = (s.pvScan0 as *const u8).offset(y as isize * s.lDelta as isize);
        let x = x as usize;
        match s.iBitmapFormat {
            BMF_1BPP => ((*row.add(x / 8) >> (7 - x % 8)) & 1) as u32,
            BMF_4BPP => ((*row.add(x / 2) >> if x % 2 == 0 { 4 } else { 0 }) & 0xf) as u32,
            BMF_8BPP => *row.add(x) as u32,
            BMF_16BPP => (row.add(x * 2) as *const u16).read_unaligned() as u32,
            BMF_24BPP => {
                *row.add(x * 3) as u32 | (*row.add(x * 3 + 1) as u32) << 8 | (*row.add(x * 3 + 2) as u32) << 16
            }
            BMF_32BPP => (row.add(x * 4) as *const u32).read_unaligned(),
            f => panic!("pattern format {f}"),
        }
    }

    unsafe fn fill(pso: *mut SURFOBJ, prcl: *mut RECTL, bytes: usize, color: u32) -> BOOLEAN {
        let (s, r) = (&*pso, &*prcl);
        for y in r.top..r.bottom {
            let row = (s.pvScan0 as *mut u8).offset(y as isize * s.lDelta as isize);
            for x in r.left..r.right {
                let p = row.add(x as usize * bytes);
                core::ptr::copy_nonoverlapping(color.to_le_bytes().as_ptr(), p, bytes);
            }
        }
        1
    }
    #[no_mangle]
    pub unsafe extern "C" fn DIB_8BPP_ColorFill(pso: *mut SURFOBJ, prcl: *mut RECTL, c: ULONG) -> BOOLEAN {
        fill(pso, prcl, 1, c)
    }
    #[no_mangle]
    pub unsafe extern "C" fn DIB_16BPP_ColorFill(pso: *mut SURFOBJ, prcl: *mut RECTL, c: ULONG) -> BOOLEAN {
        fill(pso, prcl, 2, c)
    }
    #[no_mangle]
    pub unsafe extern "C" fn DIB_32BPP_ColorFill(pso: *mut SURFOBJ, prcl: *mut RECTL, c: ULONG) -> BOOLEAN {
        fill(pso, prcl, 4, c)
    }
}

#[allow(dead_code, unused_assignments, unused_mut, unused_variables, unused_parens, unused_braces, unused_imports)]
#[allow(clippy::all)]
pub mod dib8gen {
    include!(concat!(env!("OUT_DIR"), "/dib8gen.rs"));
}
#[allow(dead_code, unused_assignments, unused_mut, unused_variables, unused_parens, unused_braces, unused_imports)]
#[allow(clippy::all)]
pub mod dib16gen {
    include!(concat!(env!("OUT_DIR"), "/dib16gen.rs"));
}
#[allow(dead_code, unused_assignments, unused_mut, unused_variables, unused_parens, unused_braces, unused_imports)]
#[allow(clippy::all)]
pub mod dib32gen {
    include!(concat!(env!("OUT_DIR"), "/dib32gen.rs"));
}

#[cfg(test)]
extern "C" {
    fn c_DIB_8BPP_BitBlt(bi: win32k::PBLTINFO) -> win32k::BOOLEAN;
    fn c_DIB_16BPP_BitBlt(bi: win32k::PBLTINFO) -> win32k::BOOLEAN;
    fn c_DIB_32BPP_BitBlt(bi: win32k::PBLTINFO) -> win32k::BOOLEAN;
}

#[cfg(test)]
mod tests {
    use super::win32k::*;
    use super::*;
    use core::ffi::c_void;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 16) as u32
        }
        fn below(&mut self, n: u32) -> u32 {
            self.next() % n
        }
    }

    const ARENA_GUARD_BYTES: usize = 64;

    fn bits(format: u32) -> usize {
        [0, 1, 4, 8, 16, 24, 32][format as usize]
    }

    /// One surface's geometry inside a byte arena; `misalign` shifts the scan0 so the
    /// generated code's address-dependent head counts (LeftCount) vary.
    #[derive(Clone, Copy)]
    struct Geo {
        format: u32,
        cx: i32,
        cy: i32,
        delta: usize,
        bottom_up: bool,
        offset: usize,
    }

    impl Geo {
        fn new(r: &mut Rng, format: u32, offset: usize) -> Geo {
            let cx = 1 + r.below(70) as i32;
            let cy = 1 + r.below(12) as i32;
            let delta = ((cx as usize * bits(format) + 31) / 32) * 4 + 4 * r.below(3) as usize;
            Geo { format, cx, cy, delta, bottom_up: r.below(2) == 0, offset: offset + r.below(4) as usize }
        }
        fn size(&self) -> usize {
            self.delta * self.cy as usize
        }
        fn surf(&self, arena: *mut u8) -> SURFOBJ {
            let (scan0, delta) = if self.bottom_up {
                (unsafe { arena.add(self.offset + self.delta * (self.cy as usize - 1)) }, -(self.delta as i32))
            } else {
                (unsafe { arena.add(self.offset) }, self.delta as i32)
            };
            SURFOBJ {
                sizlBitmap: SIZEL { cx: self.cx, cy: self.cy },
                pvScan0: scan0 as *mut c_void,
                lDelta: delta,
                iBitmapFormat: self.format,
            }
        }
    }

    struct Case {
        rop: u32,
        dest: Geo,
        source: Option<Geo>, // None with shared = true: blit within the destination
        shared: bool,
        pattern: Option<Geo>,
        rect: RECTL,
        src_pt: POINTL,
        brush: Option<u32>,
        origin: POINTL,
        xlate: Option<(u32, u32)>,
        arena: Vec<u8>,
    }

    fn rand_case(r: &mut Rng, bpp: u32, rop: u32) -> Case {
        let dfmt = match bpp { 8 => BMF_8BPP, 16 => BMF_16BPP, _ => BMF_32BPP };
        let dest = Geo::new(r, dfmt, ARENA_GUARD_BYTES);
        let mut end = dest.offset + dest.size() + ARENA_GUARD_BYTES;
        let shared = r.below(4) == 0;
        let source = if shared {
            None
        } else {
            let fmt = 1 + r.below(6);
            let g = Geo::new(r, fmt, end);
            end = g.offset + g.size() + ARENA_GUARD_BYTES;
            Some(g)
        };
        let pattern = if r.below(2) == 0 {
            let fmt = [BMF_1BPP, BMF_8BPP, dfmt][r.below(3) as usize];
            let mut g = Geo::new(r, fmt, end);
            g.cx = 1 + r.below(9) as i32;
            g.cy = 1 + r.below(9) as i32;
            g.delta = ((g.cx as usize * bits(fmt) + 31) / 32) * 4;
            end = g.offset + g.size() + ARENA_GUARD_BYTES;
            Some(g)
        } else {
            None
        };
        let arena: Vec<u8> = (0..end + 8).map(|_| r.next() as u8).collect();
        let sg = source.unwrap_or(dest);
        let w = 1 + r.below(dest.cx.min(sg.cx) as u32) as i32;
        let h = 1 + r.below(dest.cy.min(sg.cy) as u32) as i32;
        let left = r.below((dest.cx - w + 1) as u32) as i32;
        let top = r.below((dest.cy - h + 1) as u32) as i32;
        let src_pt = POINTL { x: r.below((sg.cx - w + 1) as u32) as i32, y: r.below((sg.cy - h + 1) as u32) as i32 };
        // A brush origin anywhere at or before the rect keeps the C's `%` non-negative,
        // which every real caller guarantees.
        let origin = POINTL { x: left - r.below(20) as i32, y: top - r.below(20) as i32 };
        let brush = match r.below(4) {
            0 => None,
            1 => Some(0),
            2 => Some(!0 >> (32 - bpp)),
            _ => Some(r.next() & (!0 >> (32 - bpp))),
        };
        let xlate = match r.below(3) {
            0 => None,
            1 => Some((XO_TRIVIAL, 0)),
            _ => Some((0, r.next())),
        };
        Case {
            rop,
            dest,
            source,
            shared,
            pattern,
            rect: RECTL { left, top, right: left + w, bottom: top + h },
            src_pt,
            brush,
            origin,
            xlate,
            arena,
        }
    }

    /// Run one side on its own copy of the arena; same 16-aligned placement for both.
    unsafe fn run(c: &Case, blt: unsafe extern "C" fn(PBLTINFO) -> BOOLEAN) -> Vec<u8> {
        let mut backing = vec![0u128; c.arena.len() / 16 + 2];
        let arena = backing.as_mut_ptr() as *mut u8;
        core::ptr::copy_nonoverlapping(c.arena.as_ptr(), arena, c.arena.len());
        let mut dest = c.dest.surf(arena);
        let mut source = c.source.map(|g| g.surf(arena));
        let mut pattern = c.pattern.map(|g| g.surf(arena));
        let mut brush = c.brush.map(|b| BRUSHOBJ { iSolidColor: b });
        let mut xlate = c.xlate.map(|(f, s)| XLATEOBJ { flXlate: f, Salt: s });
        let dp: *mut SURFOBJ = &mut dest;
        let mut bi = BLTINFO {
            DestSurface: dp,
            SourceSurface: if c.shared { dp } else { source.as_mut().map_or(core::ptr::null_mut(), |s| s) },
            PatternSurface: pattern.as_mut().map_or(core::ptr::null_mut(), |s| s),
            XlateSourceToDest: xlate.as_mut().map_or(core::ptr::null_mut(), |x| x),
            DestRect: c.rect,
            SourcePoint: c.src_pt,
            Brush: brush.as_mut().map_or(core::ptr::null_mut(), |b| b),
            BrushOrigin: c.origin,
            Rop4: c.rop | (c.rop << 8),
        };
        assert_eq!(blt(&mut bi), 1);
        core::slice::from_raw_parts(arena, c.arena.len()).to_vec()
    }

    extern "C" fn rust_entry(bpp: u32) -> unsafe extern "C" fn(PBLTINFO) -> BOOLEAN {
        match bpp {
            8 => dib8gen::DIB_8BPP_BitBlt,
            16 => dib16gen::DIB_16BPP_BitBlt,
            _ => dib32gen::DIB_32BPP_BitBlt,
        }
    }

    fn c_entry(bpp: u32) -> unsafe extern "C" fn(PBLTINFO) -> BOOLEAN {
        match bpp {
            8 => c_DIB_8BPP_BitBlt,
            16 => c_DIB_16BPP_BitBlt,
            _ => c_DIB_32BPP_BitBlt,
        }
    }

    fn sweep(bpp: u32, per_rop: u32) {
        let mut r = Rng(0x5eed_0000 ^ bpp as u64);
        let mut graded = 0;
        let mut changed = 0;
        for rop in 0..256 {
            for _ in 0..per_rop {
                let c = rand_case(&mut r, bpp, rop);
                let (want, got) = unsafe { (run(&c, c_entry(bpp)), run(&c, rust_entry(bpp))) };
                if let Some(i) = want.iter().zip(&got).position(|(a, b)| a != b) {
                    panic!(
                        "{bpp} bpp rop {rop:#04x}: first difference at arena byte {i} (C {:#04x}, Rust {:#04x}); \
                         dest {}x{} delta {} bottom_up {} @{}, rect {:?}, source {:?}, shared {}, pattern {:?}, brush {:?}, xlate {:?}",
                        want[i], got[i], c.dest.cx, c.dest.cy, c.dest.delta, c.dest.bottom_up, c.dest.offset,
                        (c.rect.left, c.rect.top, c.rect.right, c.rect.bottom),
                        c.source.map(|g| (g.format, g.cx, g.cy, g.delta, g.bottom_up, g.offset, c.src_pt.x, c.src_pt.y)),
                        c.shared, c.pattern.map(|g| (g.format, g.cx, g.cy)), c.brush, c.xlate,
                    );
                }
                changed += (want != c.arena) as u32;
                graded += 1;
            }
        }
        // The sweep must actually draw, or matching proves nothing.
        assert!(changed * 2 > graded, "{bpp} bpp: only {changed}/{graded} cases changed the destination");
        println!("graded {graded} cases at {bpp} bpp ({changed} drew)");
    }

    #[test]
    fn diff_gendib_8bpp() {
        sweep(8, 400);
    }

    #[test]
    fn diff_gendib_16bpp() {
        sweep(16, 400);
    }

    #[test]
    fn diff_gendib_32bpp() {
        sweep(32, 400);
    }
}
