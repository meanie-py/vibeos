//! Which installed font fits a request best (the C's GetFontPenalty, freetype.c).
//!
//! The C asked FreeType for every font's names and metrics, at the requested size, in every
//! search. A score needs only a few values, and they never change while a font is installed:
//! [`FontFacts`] holds them, one per font entry, made in the first search that meets the font.
//!
//! The C also scored a font with the weight and the italic of whoever used it last, so that the
//! choice depended on what other programs had drawn. Here only the font's own style counts.

use win32k_sys::win32k::*;

/// A face name as a LOGFONT can ask for it, always with a terminator.
pub type Name = [u16; LF_FACESIZE as usize];

/// The empty name for one that is too long for any LOGFONT to match.
pub fn name(chars: impl Iterator<Item = u16>) -> Name {
    let mut out: Name = [0; LF_FACESIZE as usize];
    for (i, c) in chars.take_while(|&c| c != 0).enumerate() {
        if i + 1 >= out.len() {
            return [0; LF_FACESIZE as usize];
        }
        out[i] = c;
    }
    out
}

/// `a * b / c`, rounded as FT_MulDiv does.
fn mul_div(a: i32, b: i32, c: i32) -> i32 {
    if c == 0 {
        return i32::MAX;
    }
    let (n, d) = (a as i64 * b as i64, c as i64);
    let q = (n.abs() + (d.abs() >> 1)) / d.abs();
    (if (n < 0) != (d < 0) { -q } else { q }) as i32
}

/// The heights of an outline font at one size.
#[derive(Clone, Copy)]
pub struct Cell {
    pub ascent: i32,
    pub descent: i32,
    pub internal_leading: i32,
}

impl Cell {
    pub fn height(&self) -> i32 {
        self.ascent.wrapping_add(self.descent)
    }

    /// The size FreeType is asked for.
    pub fn em_height(&self) -> i32 {
        self.height().wrapping_sub(self.internal_leading).clamp(1, u16::MAX as i32)
    }
}

/// What an outline font's heights follow from, in font units.
#[derive(Clone, Copy)]
pub struct Outline {
    pub units_per_em: i32,
    pub average_width: i32,
    pub win_ascent: i32,
    pub win_descent: i32,
    pub hhea_ascent: i32,
    pub hhea_descent: i32,
    pub use_typo_metrics: bool,
}

impl Outline {
    /// `height` as [`effective_size`] gives it.
    pub fn cell(&self, height: i32) -> Cell {
        let hhea = (self.hhea_ascent, self.hhea_descent);
        let win = (self.win_ascent, self.win_descent);
        if height > 0 {
            let (a, d) = if win.0 + win.1 == 0 || self.use_typo_metrics { hhea } else { win };
            let sum = a + d;
            let (ascent, descent) = (mul_div(height, a, sum), mul_div(height, d, sum));
            let em = mul_div(height, self.units_per_em, sum);
            Cell { ascent, descent, internal_leading: ascent.wrapping_add(descent).wrapping_sub(em) }
        } else {
            let (a, d) = if self.use_typo_metrics { hhea } else { win };
            let ascent = mul_div(height.wrapping_neg(), a, self.units_per_em);
            let descent = mul_div(height.wrapping_neg(), d, self.units_per_em);
            Cell { ascent, descent, internal_leading: ascent.wrapping_add(descent).wrapping_add(height) }
        }
    }
}

/// The width and height a request stands for: a height of 0 is the default size, or the width.
pub fn effective_size(width: i32, height: i32) -> (i32, i32) {
    let width = width.wrapping_abs();
    let height = match height {
        0 if width == 0 => -16,
        0 => width,
        -1 => -2,
        h => h,
    };
    (width, height)
}

#[derive(Clone, Copy)]
pub enum Shape {
    /// One strike, in pixels.
    Raster { height: i32, internal_leading: i32, average_width: i32 },
    Outline(Outline),
}

#[derive(Clone, Copy)]
pub struct FontFacts {
    pub family: Name,
    pub face: Name,
    pub char_set: u8,
    /// tmPitchAndFamily.
    pub pitch_and_family: u8,
    pub weight: i32,
    pub italic: bool,
    pub shape: Shape,
}

/// Case-insensitive, as the CRT compares.
fn same_name(a: &Name, b: &Name) -> bool {
    // Nearly every font is told apart by the first letter.
    if a[0] < 0x80 && b[0] < 0x80 && (a[0] as u8).to_ascii_lowercase() != (b[0] as u8).to_ascii_lowercase() {
        return false;
    }
    extern "C" {
        fn _wcsnicmp(a: *const u16, b: *const u16, n: usize) -> i32;
    }
    // SAFETY: both arrays have `n` readable characters.
    unsafe { _wcsnicmp(a.as_ptr(), b.as_ptr(), a.len()) == 0 }
}

/// What a font costs at least that doesn't have the name asked for.
pub const OTHER_NAME: u32 = 10000;

/// Whether `want` asks for a name and `font` has it.
pub fn has_name(want: &LOGFONTW, font: &FontFacts) -> bool {
    want.lfFaceName[0] != 0
        && (same_name(&want.lfFaceName, &font.family) || same_name(&want.lfFaceName, &font.face))
}

/// How badly `font` fits `want`; the lowest wins. `user_char_set` is that of the user's language.
pub fn penalty(want: &LOGFONTW, user_char_set: u8, font: &FontFacts) -> u32 {
    let mut penalty: u32 = 0;
    let pitch = font.pitch_and_family as u32;
    let family = pitch & 0xF0;
    let outline = pitch & (TMPF_TRUETYPE | TMPF_VECTOR) != 0;
    let not_fixed = pitch & TMPF_FIXED_PITCH != 0; // The bit is set for a variable pitch.
    let (width, height) = effective_size(want.lfWidth, want.lfHeight);
    let (have_height, have_leading, have_width) = match font.shape {
        Shape::Raster { height, internal_leading, average_width } => {
            (height, internal_leading, average_width)
        }
        Shape::Outline(o) => {
            let cell = o.cell(height);
            let average = if width != 0 {
                width
            } else {
                mul_div(o.average_width, cell.em_height(), o.units_per_em).max(1)
            };
            (cell.height(), cell.internal_leading, average)
        }
    };

    let char_set = want.lfCharSet as u32;
    let have_char_set = font.char_set as u32;
    if char_set != have_char_set {
        // The C waives the charset penalty for an ANSI request because a face here carries
        // ONE tmCharSet, and most non-ANSI faces (CJK, Cyrillic) also cover Latin-1. A
        // symbol face never does: Windows and Wine map "Marlett" + ANSI_CHARSET to another
        // face (oleaut32 olefont test_realization), where the C kept Marlett.
        if (char_set != DEFAULT_CHARSET && char_set != ANSI_CHARSET)
            || (char_set == ANSI_CHARSET && have_char_set == SYMBOL_CHARSET)
        {
            penalty += 65000;
        } else if user_char_set as u32 != have_char_set {
            penalty += if have_char_set != ANSI_CHARSET { 200 } else { 100 };
        }
    }

    penalty += match want.lfOutPrecision as u32 {
        OUT_DEVICE_PRECIS if pitch & TMPF_DEVICE == 0 || !outline => 19000,
        // Divergence from the C, which charged TrueType faces 19000 for every other value. That
        // is more than a wrong name costs (10000), so a raster face won any request that asked
        // for TrueType, and any made from an enumerated LOGFONT (OUT_OUTLINE_PRECIS below).
        OUT_TT_ONLY_PRECIS if pitch & TMPF_TRUETYPE == 0 => 19000,
        OUT_OUTLINE_PRECIS | OUT_SCREEN_OUTLINE_PRECIS | OUT_PS_ONLY_PRECIS if !outline => 19000,
        // These two decide only between faces that match equally well.
        OUT_RASTER_PRECIS if outline => 4,
        OUT_TT_PRECIS if pitch & TMPF_TRUETYPE == 0 => 4,
        // The string, character and stroke values are what enumeration reports, not a request.
        _ => 0,
    };

    match want.lfPitchAndFamily as u32 & 0x0F {
        FIXED_PITCH if not_fixed => penalty += 15000,
        DEFAULT_PITCH if !not_fixed => penalty += 351,
        VARIABLE_PITCH if !not_fixed => penalty += 350,
        _ => {}
    }

    if want.lfFaceName[0] != 0 && !has_name(want, font) {
        penalty += OTHER_NAME;
    }

    let want_family = want.lfPitchAndFamily as u32 & 0xF0;
    if want_family != FF_DONTCARE && want_family != family {
        penalty += 9000;
    }
    if family == FF_DONTCARE {
        penalty += 8000;
    }
    let text = |f| matches!(f, FF_ROMAN | FF_MODERN | FF_SWISS);
    let fancy = |f| matches!(f, FF_DECORATIVE | FF_SCRIPT);
    if (text(want_family) && fancy(family)) || (fancy(want_family) && text(family)) {
        penalty += 50;
    }

    let mut scaled = false;
    // A raster face is one fixed strike, so its height is matched here. lfHeight > 0 asks
    // for the cell height (tmHeight), lfHeight < 0 for the CHARACTER height (tmHeight -
    // tmInternalLeading), as everywhere else in GDI. Comparing |lfHeight| with the cell in
    // both cases picked a strike one size too small for every point-size request: "MS Sans
    // Serif" 10pt (-13) got the 13-pixel cell where Windows 11 gives 16, and 12pt (-16) got
    // 16 for 20 (payload fontsel, winref 20261204-223411-Ro6YOE).
    if !outline && want.lfHeight != 0 {
        let have = if want.lfHeight < 0 { have_height - have_leading } else { have_height };
        let want = want.lfHeight.unsigned_abs();
        let off = have.unsigned_abs().abs_diff(want);
        if off != 0 {
            scaled = true;
            // Too large is worse than too small.
            penalty = penalty.saturating_add(if want < have.unsigned_abs() {
                600 + off.saturating_mul(151)
            } else {
                off.saturating_mul(152)
            });
        }
    }

    if want.lfWidth != 0 && want.lfWidth != have_width {
        let off = want.lfWidth.abs_diff(have_width);
        penalty = penalty.saturating_add(off.saturating_mul(50));
        scaled |= !outline;
    }
    if scaled {
        penalty = penalty.saturating_add(50);
    }

    let mut rest = match (want.lfItalic != 0, font.italic) {
        (false, true) => 40,
        (true, false) => 1,
        _ => 0,
    };
    let weight = if want.lfWeight == FW_DONTCARE as i32 { FW_NORMAL as i32 } else { want.lfWeight };
    rest += 3 * (weight.abs_diff(font.weight) / 10);
    if pitch & TMPF_DEVICE == 0 {
        rest += 2;
    }
    if have_width >= 5 && have_height >= 5 {
        let ratio = (have_width / have_height).max(have_height / have_width);
        if ratio >= 3 {
            rest += (ratio - 2) as u32 * 30;
        }
    }
    penalty.saturating_add(rest)
}
