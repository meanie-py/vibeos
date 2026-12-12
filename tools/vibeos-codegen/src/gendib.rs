//! `tools/codegen gendib`: sdk/tools/gendib/gendib.c, ported to emit Rust.
//!
//! gendib.c writes win32k's per-ROP BitBlt routines for 8, 16 and 32 bpp destinations
//! (dib{8,16,32}gen.c): named ROPs get a routine whose inner loops are specialised, every
//! other ROP shares a Generic one. This is the same generator, function for function
//! (CreateBase, CreateGetSource, CreateCounts, CreateBitCase, ...), emitting Rust instead.
//!
//! What the C left to the language is spelled out in the Rust it emits:
//! - integer promotions and conversions are explicit casts (a `(UCHAR)` operand of a
//!   ROP is `as u8 as u32`; `right - left - LeftCount` is `(w as u32).wrapping_sub(..)`,
//!   the usual arithmetic conversion to unsigned);
//! - arithmetic that wraps in C (all of the unsigned counts) wraps here too, and the signed
//!   arithmetic is `wrapping_*`, so no overflow check can change behaviour;
//! - every surface access is `read_unaligned`/`write_unaligned`: the C reads the 24 bpp
//!   source through a `PUSHORT` at any byte, which x86 tolerates and Rust does not promise;
//! - `RtlMoveMemory` is `core::ptr::copy` (memmove).
//!
//! The output is graded against the C generator's on the host (`difftest`, gendib case):
//! both are compiled and run over the same surfaces, ROPs and rectangles.

use std::fmt::Write;

const FLAG_PATTERNSURFACE: u32 = 0x01;
const FLAG_TRIVIALXLATE: u32 = 0x02;
const FLAG_BOTTOMUP: u32 = 0x04;
const FLAG_FORCENOUSESSOURCE: u32 = 0x08;
const FLAG_FORCERAWSOURCEAVAIL: u32 = 0x10;

const ROPCODE_BLACKNESS: u32 = 0x00;
const ROPCODE_PATINVERT: u32 = 0x5a;
const ROPCODE_NOOP: u32 = 0xaa;
const ROPCODE_MERGECOPY: u32 = 0xc0;
const ROPCODE_SRCCOPY: u32 = 0xcc;
const ROPCODE_PATPAINT: u32 = 0xfb;
const ROPCODE_WHITENESS: u32 = 0xff;
const ROPCODE_GENERIC: u32 = 256;

struct RopInfo {
    code: u32,
    name: &'static str,
    operation: &'static str,
    uses_source: bool,
    uses_pattern: bool,
}

const fn rop(
    code: u32,
    name: &'static str,
    operation: &'static str,
    _dest: bool,
    uses_source: bool,
    uses_pattern: bool,
) -> RopInfo {
    RopInfo { code, name, operation, uses_source, uses_pattern }
}

/// gendib.c's KnownCodes, in its order.
const KNOWN: &[RopInfo] = &[
    rop(0x00, "BLACKNESS", "0", false, false, false),
    rop(0x11, "NOTSRCERASE", "~(D | S)", true, true, false),
    rop(0x33, "NOTSRCCOPY", "~S", false, true, false),
    rop(0x44, "SRCERASE", "(~D) & S", true, true, false),
    rop(0x55, "DSTINVERT", "~D", true, false, false),
    rop(0x5a, "PATINVERT", "D ^ P", true, false, true),
    rop(0x66, "SRCINVERT", "D ^ S", true, true, false),
    rop(0x88, "SRCAND", "D & S", true, true, false),
    rop(0xaa, "NOOP", "D", true, false, false),
    rop(0xbb, "MERGEPAINT", "D | (~S)", true, true, false),
    rop(0xc0, "MERGECOPY", "S & P", false, true, true),
    rop(0xcc, "SRCCOPY", "S", false, true, false),
    rop(0xee, "SRCPAINT", "D | S", true, true, false),
    rop(0xf0, "PATCOPY", "P", false, false, true),
    rop(0xfb, "PATPAINT", "D | (~S) | P", true, true, true),
    rop(0xff, "WHITENESS", "0xffffffff", false, false, false),
    rop(ROPCODE_GENERIC, "", "", true, true, true),
];

fn find_rop(code: u32) -> Option<&'static RopInfo> {
    KNOWN.iter().find(|r| r.code == code)
}

const BI: &str = "(*BltInfo)";

/// Lines, indented by brace depth as gendib.c's Output() does.
struct Out {
    text: String,
    depth: usize,
}

impl Out {
    fn line(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            self.text.push('\n');
            return;
        }
        let leading = trimmed.chars().take_while(|&c| c == '}').count();
        self.depth = self.depth.saturating_sub(leading);
        writeln!(self.text, "{}{}", "    ".repeat(self.depth), trimmed).unwrap();
        let opens = trimmed.matches('{').count();
        let closes = trimmed.matches('}').count() - leading;
        self.depth = (self.depth + opens).saturating_sub(closes);
    }
}

fn routine_name(bpp: u32, r: Option<&RopInfo>) -> String {
    match r {
        Some(r) if r.code != ROPCODE_GENERIC => format!("DIB_{bpp}BPP_BitBlt_{}", r.name),
        _ => format!("DIB_{bpp}BPP_BitBlt_Generic"),
    }
}

fn shift_tables(o: &mut Out) {
    o.line("");
    o.line("static Shift1Bpp: [u32; 33] = [");
    o.line("    0,");
    o.line("    24, 25, 26, 27, 28, 29, 30, 31, 16, 17, 18, 19, 20, 21, 22, 23,");
    o.line("    8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7,");
    o.line("];");
    o.line("static Shift4Bpp: [u32; 9] = [0, 24, 28, 16, 20, 8, 12, 0, 4];");
    o.line("static Shift8Bpp: [u32; 5] = [0, 24, 16, 8, 0];");
    o.line("static Shift16Bpp: [u32; 3] = [0, 16, 0];");
}

/// The destination width in pixels, `right - left` (a LONG).
fn width() -> String {
    format!("{BI}.DestRect.right.wrapping_sub({BI}.DestRect.left)")
}

/// CreateOperation: the store of one ROP result. `bits` is 32 for a whole ULONG, else one
/// pixel of `bpp` bits. The C's `(UCHAR)`/`(USHORT)` operand casts truncate and then
/// promote back to int; `as u8 as u32` is the same value. A promoted `~` sets the high bits,
/// which the store's truncation drops, so computing in u32 stores the same bytes.
fn operation(bpp: u32, r: &RopInfo, bits: u32) -> String {
    let (dest, store, operand): (&str, String, fn(&str) -> String) = if bits == 32 {
        ("DestPtr.read_unaligned()", "DestPtr.write_unaligned".into(), |v| v.to_owned())
    } else if bpp == 16 {
        (
            "((DestPtr as *mut u16).read_unaligned() as u32)",
            "(DestPtr as *mut u16).write_unaligned".into(),
            |v| format!("({v} as u16 as u32)"),
        )
    } else {
        (
            "((DestPtr as *mut u8).read_unaligned() as u32)",
            "(DestPtr as *mut u8).write_unaligned".into(),
            |v| format!("({v} as u8 as u32)"),
        )
    };
    let value = if r.code == ROPCODE_GENERIC {
        format!("DIB_DoRop({BI}.Rop4, {dest}, Source, Pattern)")
    } else {
        let mut v = String::new();
        for c in r.operation.chars() {
            match c {
                'S' => v.push_str(&operand("Source")),
                'P' => v.push_str(&operand("Pattern")),
                'D' => v.push_str(dest),
                '~' => v.push('!'),
                c => v.push(c),
            }
        }
        if v == "0xffffffff" {
            v.push_str("u32");
        }
        v
    };
    let narrow = match (bits, bpp) {
        (32, _) => "",
        (_, 16) => " as u16",
        _ => " as u8",
    };
    format!("{store}(({value}){narrow})")
}

/// CreateBase: `SourceBase`/`DestBase` for the first line, plus BaseSourcePixels.
fn base(o: &mut Out, source: bool, flags: u32, bpp: u32) {
    let what = if source { "Source" } else { "Dest" };
    let row = match (source, flags & FLAG_BOTTOMUP != 0) {
        (true, false) => format!("{BI}.SourcePoint.y"),
        (true, true) => format!(
            "{BI}.SourcePoint.y.wrapping_add({BI}.DestRect.bottom).wrapping_sub({BI}.DestRect.top).wrapping_sub(1)"
        ),
        (false, false) => format!("{BI}.DestRect.top"),
        (false, true) => format!("{BI}.DestRect.bottom.wrapping_sub(1)"),
    };
    let x = if source { format!("{BI}.SourcePoint.x") } else { format!("{BI}.DestRect.left") };
    let mut col = if bpp < 8 {
        format!("({x} / {})", 8 / bpp)
    } else if bpp > 8 {
        format!("{x}.wrapping_mul({})", bpp / 8)
    } else {
        x
    };
    if source && bpp <= 16 {
        col = format!("({col} & !0x3)");
    }
    o.line(&format!(
        "{what}Base = ((*{BI}.{what}Surface).pvScan0 as *mut u8)\
         .wrapping_offset(({row}).wrapping_mul((*{BI}.{what}Surface).lDelta) as isize)\
         .wrapping_offset(({col}) as isize);"
    ));
    if source && bpp <= 16 {
        o.line(&format!(
            "BaseSourcePixels = {}u32.wrapping_sub(({BI}.SourcePoint.x & 0x{:x}) as u32);",
            32 / bpp,
            32 / bpp - 1
        ));
    }
}

/// CreateGetSource: one source pixel, translated and placed at bit `shift`.
fn get_source(o: &mut Out, bpp: u32, r: &RopInfo, flags: u32, sbpp: u32, shift: u32) {
    if r.code == ROPCODE_SRCCOPY && flags & FLAG_TRIVIALXLATE != 0 && bpp == sbpp {
        return;
    }
    if flags & FLAG_FORCERAWSOURCEAVAIL == 0 && sbpp <= 16 {
        o.line("if 0 == SourcePixels {");
        o.line("RawSource = SourcePtr.read_unaligned();");
        o.line("SourcePtr = SourcePtr.wrapping_add(1);");
        o.line(&format!("SourcePixels = {};", 32 / sbpp));
        o.line("}");
    }
    let raw = match sbpp {
        32 => "{ let v = SourcePtr.read_unaligned(); SourcePtr = SourcePtr.wrapping_add(1); v }"
            .to_owned(),
        24 => "((SourcePtr as *const u16).read_unaligned() as u32)\
               .wrapping_add(((SourcePtr as *const u8).wrapping_add(2).read_unaligned() as u32) << 16)"
            .to_owned(),
        _ => format!("(RawSource >> Shift{sbpp}Bpp[SourcePixels as usize])"),
    };
    let mut v = if flags & FLAG_TRIVIALXLATE == 0 {
        if sbpp > 16 {
            format!("XLATEOBJ_iXlate({BI}.XlateSourceToDest, {raw})")
        } else {
            format!("XLATEOBJ_iXlate({BI}.XlateSourceToDest, {raw} & 0x{:x})", (1u32 << sbpp) - 1)
        }
    } else {
        raw
    };
    if bpp != 32 {
        v = format!("({v} & 0x{:x})", (1u32 << bpp) - 1);
    }
    if shift == 0 {
        o.line(&format!("Source = {v};"));
    } else {
        o.line(&format!("Source |= {v} << {shift};"));
    }
    if sbpp <= 16 {
        o.line("SourcePixels = SourcePixels.wrapping_sub(1);");
    } else if sbpp == 24 {
        o.line("SourcePtr = (SourcePtr as *mut u8).wrapping_add(3) as *mut u32;");
    }
}

/// CreateCounts: the unaligned head, aligned ULONG body and tail of each line.
fn counts(o: &mut Out, bpp: u32) {
    let w = width();
    if bpp == 32 {
        o.line(&format!("CenterCount = ({w}) as u32;"));
        return;
    }
    if bpp > 8 {
        o.line("LeftCount = ((DestBase as usize >> 1) & 0x01) as u32;");
    } else {
        o.line("LeftCount = (DestBase as usize & 0x03) as u32;");
        o.line(&format!("if (({w}) as u32) < LeftCount {{"));
        o.line(&format!("LeftCount = ({w}) as u32;"));
        o.line("}");
    }
    o.line(&format!("CenterCount = (({w}) as u32).wrapping_sub(LeftCount) / {};", 32 / bpp));
    o.line(&format!(
        "RightCount = (({w}) as u32).wrapping_sub(LeftCount).wrapping_sub({}u32.wrapping_mul(CenterCount));",
        32 / bpp
    ));
}

fn pattern_step(o: &mut Out) {
    o.line("PatternX = PatternX.wrapping_add(1);");
    o.line(&format!("if (*{BI}.PatternSurface).sizlBitmap.cx <= PatternX {{"));
    o.line(&format!("PatternX = PatternX.wrapping_sub((*{BI}.PatternSurface).sizlBitmap.cx);"));
    o.line("}");
}

fn uses_source(r: &RopInfo, flags: u32) -> bool {
    r.uses_source && flags & FLAG_FORCENOUSESSOURCE == 0
}

fn uses_pattern_surface(r: &RopInfo, flags: u32) -> bool {
    r.uses_pattern && flags & FLAG_PATTERNSURFACE != 0
}

/// CreateSetSinglePixel.
fn single_pixel(o: &mut Out, bpp: u32, r: &RopInfo, flags: u32, sbpp: u32) {
    if uses_source(r, flags) {
        get_source(o, bpp, r, flags, sbpp, 0);
    }
    if uses_pattern_surface(r, flags) {
        o.line(&format!(
            "Pattern = DIB_GetSourceIndex({BI}.PatternSurface, PatternX, PatternY);"
        ));
        pattern_step(o);
    }
    if (uses_source(r, flags) && bpp != sbpp) || uses_pattern_surface(r, flags) {
        o.line("");
    }
    o.line(&format!("{};", operation(bpp, r, 16)));
    o.line("");
    o.line(&format!("DestPtr = (DestPtr as *mut u8).wrapping_add({}) as *mut u32;", bpp / 8));
}

/// CreateBitCase: one fully specialised pass over the destination rectangle.
fn bit_case(o: &mut Out, bpp: u32, r: &RopInfo, flags: u32, sbpp: u32) {
    let bottom_up = flags & FLAG_BOTTOMUP != 0;
    let pattern = uses_pattern_surface(r, flags);
    let copy = r.code == ROPCODE_SRCCOPY && flags & FLAG_TRIVIALXLATE != 0 && bpp == sbpp;
    if r.uses_source {
        if flags & FLAG_FORCENOUSESSOURCE == 0 {
            base(o, true, flags, sbpp);
        }
        base(o, false, flags, bpp);
        counts(o, bpp);
    }
    if pattern {
        let top = if bottom_up {
            format!("{BI}.DestRect.bottom.wrapping_sub(1)")
        } else {
            format!("{BI}.DestRect.top")
        };
        o.line(&format!(
            "PatternY = {top}.wrapping_sub({BI}.BrushOrigin.y).wrapping_rem((*{BI}.PatternSurface).sizlBitmap.cy);"
        ));
    }
    if copy {
        o.line(&format!("CenterCount = {}u32.wrapping_mul(({}) as u32);", bpp >> 3, width()));
    }
    if pattern {
        o.line(&format!(
            "BasePatternX = {BI}.DestRect.left.wrapping_sub({BI}.BrushOrigin.x).wrapping_rem((*{BI}.PatternSurface).sizlBitmap.cx);"
        ));
    }

    o.line("for _LineIndex in 0..LineCount {");
    if !copy {
        if uses_source(r, flags) {
            o.line("SourcePtr = SourceBase as *mut u32;");
            if sbpp <= 16 {
                o.line("RawSource = SourcePtr.read_unaligned();");
                o.line("SourcePtr = SourcePtr.wrapping_add(1);");
                o.line("SourcePixels = BaseSourcePixels;");
            }
        }
        o.line("DestPtr = DestBase as *mut u32;");
    }
    if pattern {
        o.line("PatternX = BasePatternX;");
    }
    if copy {
        o.line("core::ptr::copy(SourceBase as *const u8, DestBase, CenterCount as usize);");
        o.line("");
    } else {
        o.line("");
        if bpp != 32 {
            o.line(if bpp == 16 { "if 0 != LeftCount {" } else { "for _ in 0..LeftCount {" });
            let f = if bpp == 16 { flags | FLAG_FORCERAWSOURCEAVAIL } else { flags };
            single_pixel(o, bpp, r, f, sbpp);
            o.line("}");
            o.line("");
        }
        o.line("for _ in 0..CenterCount {");
        if uses_source(r, flags) {
            for partial in 0..32 / bpp {
                get_source(o, bpp, r, flags, sbpp, partial * bpp);
            }
            o.line("");
        }
        if pattern {
            for partial in 0..32 / bpp {
                if partial == 0 {
                    o.line(&format!(
                        "Pattern = DIB_GetSourceIndex({BI}.PatternSurface, PatternX, PatternY);"
                    ));
                } else {
                    o.line(&format!(
                        "Pattern |= DIB_GetSourceIndex({BI}.PatternSurface, PatternX, PatternY) << {};",
                        partial * bpp
                    ));
                }
                pattern_step(o);
            }
            o.line("");
        }
        o.line(&format!("{};", operation(bpp, r, 32)));
        o.line("");
        o.line("DestPtr = DestPtr.wrapping_add(1);");
        o.line("}");
        o.line("");
        if bpp != 32 {
            o.line(if bpp == 16 { "if 0 != RightCount {" } else { "for _ in 0..RightCount {" });
            single_pixel(o, bpp, r, flags, sbpp);
            o.line("}");
            o.line("");
        }
        if pattern {
            if bottom_up {
                // `if (0 == PatternY--)`: the test reads the value before the decrement.
                o.line("let PatternYWasZero = 0 == PatternY;");
                o.line("PatternY = PatternY.wrapping_sub(1);");
                o.line("if PatternYWasZero {");
                o.line(&format!(
                    "PatternY = (*{BI}.PatternSurface).sizlBitmap.cy.wrapping_sub(1);"
                ));
                o.line("}");
            } else {
                o.line("PatternY = PatternY.wrapping_add(1);");
                o.line(&format!("if (*{BI}.PatternSurface).sizlBitmap.cy <= PatternY {{"));
                o.line(&format!(
                    "PatternY = PatternY.wrapping_sub((*{BI}.PatternSurface).sizlBitmap.cy);"
                ));
                o.line("}");
            }
        }
    }
    let step = |what: &str| {
        if bottom_up {
            format!("{what}Base = {what}Base.wrapping_offset(-((*{BI}.{what}Surface).lDelta as isize));")
        } else {
            format!("{what}Base = {what}Base.wrapping_offset((*{BI}.{what}Surface).lDelta as isize);")
        }
    };
    if uses_source(r, flags) {
        o.line(&step("Source"));
    }
    o.line(&step("Dest"));
    o.line("}");
}

/// CreateActionBlock: dispatch on the source format, and on a trivial translation and the
/// blit direction where source and destination share a depth.
fn action_block(o: &mut Out, bpp: u32, r: &RopInfo, flags: u32) {
    if !r.uses_source {
        bit_case(o, bpp, r, flags, 0);
        return;
    }
    if r.code == ROPCODE_GENERIC {
        o.line("if UsesSource != 0 {");
    }
    o.line(&format!("match (*{BI}.SourceSurface).iBitmapFormat {{"));
    for sbpp in [1u32, 4, 8, 16, 24, 32] {
        o.line(&format!("BMF_{sbpp}BPP => {{"));
        if bpp == sbpp {
            o.line(&format!(
                "if {BI}.XlateSourceToDest.is_null() || 0 != ((*{BI}.XlateSourceToDest).flXlate as u32 & XO_TRIVIAL) {{"
            ));
            for trivial in [FLAG_TRIVIALXLATE, 0] {
                if trivial == 0 {
                    o.line("} else {");
                }
                o.line(&format!("if {BI}.DestRect.top < {BI}.SourcePoint.y {{"));
                bit_case(o, bpp, r, flags | trivial, sbpp);
                o.line("} else {");
                bit_case(o, bpp, r, flags | FLAG_BOTTOMUP | trivial, sbpp);
                o.line("}");
            }
            o.line("}");
        } else {
            bit_case(o, bpp, r, flags, sbpp);
        }
        o.line("}");
    }
    o.line("_ => {}");
    o.line("}");
    if r.code == ROPCODE_GENERIC {
        o.line("} else {");
        bit_case(o, bpp, r, flags | FLAG_FORCENOUSESSOURCE, 0);
        o.line("}");
    }
}

/// CreatePrimitive: one routine.
fn primitive(o: &mut Out, bpp: u32, r: &RopInfo) {
    let fill = |o: &mut Out, color: &str| {
        o.line(&format!(
            "DIB_{bpp}BPP_ColorFill({BI}.DestSurface, core::ptr::addr_of_mut!({BI}.DestRect), {color});"
        ));
    };
    o.line("");
    o.line(&format!("unsafe fn {}(BltInfo: PBLTINFO) {{", routine_name(bpp, Some(r))));
    if r.code == ROPCODE_BLACKNESS {
        fill(o, "0x0");
    } else if r.code == ROPCODE_WHITENESS {
        fill(o, "!0");
    } else if r.code == ROPCODE_NOOP {
        o.line("return;");
    } else {
        o.line("let mut LineCount: u32;");
        if r.uses_pattern {
            o.line("let mut PatternX: i32 = 0;");
            o.line("let mut PatternY: i32 = 0;");
            o.line("let mut BasePatternX: i32 = 0;");
        }
        if r.uses_source {
            o.line("let mut Source: u32 = 0;");
        }
        if r.uses_pattern {
            o.line("let mut Pattern: u32 = 0;");
        }
        o.line("let mut DestBase: *mut u8 = core::ptr::null_mut();");
        o.line("let mut DestPtr: *mut u32 = core::ptr::null_mut();");
        if r.uses_source {
            o.line("let mut SourceBase: *mut u8 = core::ptr::null_mut();");
            o.line("let mut SourcePtr: *mut u32 = core::ptr::null_mut();");
            o.line("let mut RawSource: u32 = 0;");
            o.line("let mut SourcePixels: u32 = 0;");
            o.line("let mut BaseSourcePixels: u32 = 0;");
        }
        o.line("let mut CenterCount: u32 = 0;");
        if bpp != 32 {
            o.line("let mut LeftCount: u32 = 0;");
            o.line("let mut RightCount: u32 = 0;");
        }
        if r.code == ROPCODE_GENERIC {
            o.line(&format!("let UsesSource: u32 = ROP4_USES_SOURCE({BI}.Rop4);"));
            o.line(&format!("let UsesPattern: u32 = ROP4_USES_PATTERN({BI}.Rop4);"));
        }
        o.line("");
        if !r.uses_source {
            base(o, false, 0, bpp);
            counts(o, bpp);
        }
        o.line(&format!(
            "LineCount = {BI}.DestRect.bottom.wrapping_sub({BI}.DestRect.top) as u32;"
        ));
        o.line("");
        if r.uses_pattern {
            if r.code == ROPCODE_GENERIC {
                o.line(&format!("if UsesPattern != 0 && !{BI}.PatternSurface.is_null() {{"));
            } else {
                o.line(&format!("if !{BI}.PatternSurface.is_null() {{"));
            }
            action_block(o, bpp, r, FLAG_PATTERNSURFACE);
            o.line("} else {");
            if r.code == ROPCODE_GENERIC {
                o.line("if UsesPattern != 0 {");
            }
            o.line(&format!("if {BI}.Brush.is_null() {{"));
            o.line("Pattern = 0;");
            o.line("} else {");
            let terms: Vec<String> = (0..32 / bpp)
                .map(|p| {
                    if p == 0 {
                        format!("(*{BI}.Brush).iSolidColor")
                    } else {
                        format!("((*{BI}.Brush).iSolidColor << {})", p * bpp)
                    }
                })
                .collect();
            o.line(&format!("Pattern = {};", terms.join(" | ")));
            o.line("}");
            if r.code == ROPCODE_PATINVERT || r.code == ROPCODE_MERGECOPY {
                o.line("if 0 == Pattern {");
                if r.code == ROPCODE_MERGECOPY {
                    fill(o, "0x0");
                }
                o.line("return;");
                o.line("}");
            } else if r.code == ROPCODE_PATPAINT {
                o.line("if !0u32 == Pattern {");
                fill(o, "!0");
                o.line("return;");
                o.line("}");
            }
            if r.code == ROPCODE_GENERIC {
                o.line("}");
            }
            action_block(o, bpp, r, 0);
            o.line("}");
        } else {
            action_block(o, bpp, r, 0);
        }
    }
    o.line("}");
}

/// One dib<bpp>gen.rs.
pub fn generate(bpp: u32) -> String {
    let mut o = Out { text: String::new(), depth: 0 };
    o.line(&format!(
        "// AUTO-GENERATED by `tools/codegen gendib` (sdk/tools/gendib/gendib.c, emitting Rust):"
    ));
    o.line(&format!(
        "// win32k's {bpp} bpp BitBlt, one routine per named ROP. Do not edit: regenerate."
    ));
    o.line("#![allow(non_snake_case, non_upper_case_globals, dead_code)]");
    o.line("#![allow(unused_assignments, unused_mut, unused_variables, unused_parens, unused_braces)]");
    o.line("#![allow(clippy::all)]");
    o.line("");
    o.line("use crate::dib_helpers::{DIB_DoRop, DIB_GetSourceIndex, ROP4_USES_PATTERN, ROP4_USES_SOURCE};");
    o.line("use win32k_sys::win32k::*;");
    o.line("");
    o.line("extern \"C\" {");
    o.line(&format!(
        "fn DIB_{bpp}BPP_ColorFill(DestSurface: *mut SURFOBJ, DestRect: *mut RECTL, Color: ULONG) -> BOOLEAN;"
    ));
    o.line("}");
    shift_tables(&mut o);
    primitive(&mut o, bpp, find_rop(ROPCODE_GENERIC).unwrap());
    for code in 0..256 {
        if let Some(r) = find_rop(code) {
            primitive(&mut o, bpp, r);
        }
    }
    o.line("");
    o.line("static PrimitivesTable: [unsafe fn(PBLTINFO); 256] = [");
    for code in 0..256 {
        o.line(&format!("    {},", routine_name(bpp, find_rop(code))));
    }
    o.line("];");
    o.line("");
    o.line("#[no_mangle]");
    o.line(&format!("pub unsafe extern \"C\" fn DIB_{bpp}BPP_BitBlt(BltInfo: PBLTINFO) -> BOOLEAN {{"));
    o.line(&format!("PrimitivesTable[({BI}.Rop4 & 0xff) as usize](BltInfo);"));
    o.line("");
    o.line("return 1;");
    o.line("}");
    o.text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routines_table_and_entry_point() {
        let out = generate(8);
        // Generic + the 16 named ROPs.
        assert_eq!(out.matches("\nunsafe fn DIB_8BPP_BitBlt_").count(), 17);
        assert!(out.contains("static PrimitivesTable: [unsafe fn(PBLTINFO); 256] = [\nDIB_8BPP_BitBlt_BLACKNESS,\nDIB_8BPP_BitBlt_Generic,"));
        assert!(out.contains("pub unsafe extern \"C\" fn DIB_8BPP_BitBlt(BltInfo: PBLTINFO) -> BOOLEAN {"));
        assert_eq!(out.matches('{').count(), out.matches('}').count());
    }

    #[test]
    fn narrow_operands_truncate_then_widen() {
        let r = find_rop(0x11).unwrap(); // NOTSRCERASE, ~(D | S)
        assert_eq!(
            operation(8, r, 16),
            "(DestPtr as *mut u8).write_unaligned((!(((DestPtr as *mut u8).read_unaligned() as u32) | (Source as u8 as u32))) as u8)"
        );
        assert_eq!(
            operation(32, r, 32),
            "DestPtr.write_unaligned((!(DestPtr.read_unaligned() | Source)))"
        );
    }
}
