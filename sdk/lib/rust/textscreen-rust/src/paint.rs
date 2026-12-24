//! Draws the cells of a [`Screen`] into a linear framebuffer.
//!
//! The framebuffer is only ever written: reading it back is slow, and what is on it is already
//! known. The caller keeps one `u32` per cell for that, and only cells that differ are drawn.

use crate::{Cursor, Part, Screen};

/// 256 characters of 8 rows, the leftmost pixel in the top bit: what setup loads per code page.
pub type Font = [u8; 256 * GLYPH];
const GLYPH: usize = 8;

/// The entry of a cell whose content on the framebuffer isn't known: it is always drawn.
pub const NOT_SHOWN: u32 = u32::MAX;
const CURSOR: u32 = 1 << 16;

/// The 16 text colours, as red, green, blue.
const PALETTE: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0xAA],
    [0x00, 0xAA, 0x00],
    [0x00, 0xAA, 0xAA],
    [0xAA, 0x00, 0x00],
    [0xAA, 0x00, 0xAA],
    [0xAA, 0x55, 0x00],
    [0xAA, 0xAA, 0xAA],
    [0x55, 0x55, 0x55],
    [0x55, 0x55, 0xFF],
    [0x55, 0xFF, 0x55],
    [0x55, 0xFF, 0xFF],
    [0xFF, 0x55, 0x55],
    [0xFF, 0x55, 0xFF],
    [0xFF, 0xFF, 0x55],
    [0xFF, 0xFF, 0xFF],
];

/// The graphics mode, as the loader describes it. `stride` is in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub bits_per_pixel: u32,
    pub red: u32,
    pub green: u32,
    pub blue: u32,
}

/// Why a mode can't show the text screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unusable {
    /// Not 32 bits per pixel with 8 bits for each colour.
    Format,
    /// The memory doesn't hold the lines the mode claims.
    Memory,
    /// Fewer pixels than the text screen has at its smallest.
    Size,
}

pub struct Painter {
    memory: *mut u32,
    width: usize,
    height: usize,
    stride: usize,
    /// Of the top left cell, which centres the text.
    origin: usize,
    scale: usize,
    columns: usize,
    rows: usize,
    colours: [u32; 16],
}

impl Painter {
    /// A painter for `columns` by `rows` cells, as large as whole-number scaling allows.
    ///
    /// # Safety
    /// `memory` must be valid for writes of `size` bytes as long as the painter is used, and
    /// aligned to 4 bytes.
    pub unsafe fn new(
        memory: *mut u8,
        size: usize,
        mode: Mode,
        (columns, rows): (usize, usize),
    ) -> Result<Self, Unusable> {
        let channel = |mask: u32| {
            let shift = mask.trailing_zeros();
            (shift < 32 && mask >> shift == 0xFF).then_some(shift)
        };
        let (Some(red), Some(green), Some(blue)) =
            (channel(mode.red), channel(mode.green), channel(mode.blue))
        else {
            return Err(Unusable::Format);
        };
        if mode.bits_per_pixel != 32
            || mode.red | mode.green | mode.blue != mode.red ^ mode.green ^ mode.blue
        {
            return Err(Unusable::Format);
        }
        let bytes = mode
            .stride
            .checked_mul(mode.height)
            .and_then(|pixels| pixels.checked_mul(4));
        if memory.is_null() || mode.width > mode.stride || bytes.is_none_or(|bytes| bytes > size) {
            return Err(Unusable::Memory);
        }
        let (Some(across), Some(down)) = (columns.checked_mul(GLYPH), rows.checked_mul(GLYPH))
        else {
            return Err(Unusable::Size);
        };
        if across == 0 || down == 0 {
            return Err(Unusable::Size);
        }
        let scale = (mode.width / across).min(mode.height / down);
        if scale == 0 {
            return Err(Unusable::Size);
        }
        let left = (mode.width - across * scale) / 2;
        let top = (mode.height - down * scale) / 2;
        Ok(Painter {
            memory: memory.cast(),
            width: mode.width,
            height: mode.height,
            stride: mode.stride,
            origin: top * mode.stride + left,
            scale,
            columns,
            rows,
            colours: PALETTE
                .map(|[r, g, b]| (r as u32) << red | (g as u32) << green | (b as u32) << blue),
        })
    }

    pub fn scale(&self) -> usize {
        self.scale
    }

    /// Blackens the whole picture, border included; every cell has to be drawn again.
    pub fn clear(&self, shown: &mut [u32]) {
        for line in 0..self.height {
            for x in 0..self.width {
                // SAFETY: `new` checked that `height` lines of `stride` pixels are in the memory.
                unsafe { self.memory.add(line * self.stride + x).write_volatile(0) }
            }
        }
        shown.fill(NOT_SHOWN);
    }

    /// Draws the cells of `screen` that differ from `shown`, and records them there. Stops when
    /// `ours` says that the display has been taken away.
    pub fn show(
        &self,
        screen: &Screen,
        shown: &mut [u32],
        font: &Font,
        cursor: Option<Cursor>,
        mut ours: impl FnMut() -> bool,
    ) {
        for (cell, shown) in shown
            .iter_mut()
            .enumerate()
            .take(screen.cells().min(self.columns * self.rows))
        {
            let (x, y) = (cell % self.columns, cell / self.columns);
            let character = screen.get(cell, Part::Character);
            let attribute = screen.get(cell, Part::Attribute);
            let mut wanted = character as u32 | (attribute as u32) << 8;
            if cursor == Some(Cursor { x, y }) {
                wanted |= CURSOR;
            }
            if *shown == wanted {
                continue;
            }
            if !ours() {
                return;
            }
            *shown = wanted;
            self.draw(x, y, wanted, font);
        }
    }

    fn draw(&self, x: usize, y: usize, cell: u32, font: &Font) {
        let glyph = &font[(cell & 0xFF) as usize * GLYPH..][..GLYPH];
        let ink = self.colours[(cell >> 8 & 0xF) as usize];
        let paper = self.colours[(cell >> 12 & 0xF) as usize];
        let start = self.origin + (y * self.stride + x) * GLYPH * self.scale;
        for (row, &bits) in glyph.iter().enumerate() {
            // The cursor is a steady underline.
            let bits = if cell & CURSOR != 0 && row == GLYPH - 1 {
                0xFF
            } else {
                bits
            };
            for line in 0..self.scale {
                let line = start + (row * self.scale + line) * self.stride;
                for pixel in 0..GLYPH * self.scale {
                    let colour = if bits << (pixel / self.scale) & 0x80 != 0 {
                        ink
                    } else {
                        paper
                    };
                    // SAFETY: `new` checked that `columns` by `rows` cells at this scale and
                    // origin are inside the memory; `show` gives no other cell.
                    unsafe { self.memory.add(line + pixel).write_volatile(colour) }
                }
            }
        }
    }
}

/// Code page 437, until setup loads the font of its language.
pub static FONT_437: Font = *include_bytes!("437-8x8.bin");

#[cfg(test)]
mod tests {
    use super::*;

    const EDGE_PIXELS: usize = 5000;
    const UNTOUCHED_PIXEL: u32 = 0x1234_5678;
    const RGB: (u32, u32, u32) = (0xFF, 0xFF00, 0xFF_0000);
    const BGR: (u32, u32, u32) = (0xFF_0000, 0xFF00, 0xFF);

    fn mode(
        width: usize,
        height: usize,
        stride: usize,
        (red, green, blue): (u32, u32, u32),
    ) -> Mode {
        Mode {
            width,
            height,
            stride,
            bits_per_pixel: 32,
            red,
            green,
            blue,
        }
    }

    /// A framebuffer with untouched pixels before and after it, and the cells to show on it.
    struct Display {
        pixels: Vec<u32>,
        mode: Mode,
        cells: Vec<u8>,
        shown: Vec<u32>,
    }

    impl Display {
        fn new(mode: Mode) -> Self {
            Display {
                pixels: vec![UNTOUCHED_PIXEL; mode.stride * mode.height + 2 * EDGE_PIXELS],
                mode,
                cells: [b' ', 0x17].repeat(80 * 50),
                shown: vec![NOT_SHOWN; 80 * 50],
            }
        }
        fn painter(&mut self) -> Result<Painter, Unusable> {
            let size = self.mode.stride * self.mode.height * 4;
            let memory = unsafe { self.pixels.as_mut_ptr().add(EDGE_PIXELS) };
            unsafe { Painter::new(memory.cast(), size, self.mode, (80, 50)) }
        }
        fn show(&mut self, cursor: Option<Cursor>) -> usize {
            let painter = self.painter().unwrap();
            let screen =
                unsafe { Screen::new(self.cells.as_mut_ptr(), self.cells.len(), 80, 50) }.unwrap();
            let mut drawn = 0;
            painter.show(&screen, &mut self.shown, &FONT_437, cursor, || {
                drawn += 1;
                true
            });
            drawn
        }
        fn pixel(&self, x: usize, y: usize) -> u32 {
            self.pixels[EDGE_PIXELS + y * self.mode.stride + x]
        }
    }

    #[test]
    fn text_is_centred_at_the_largest_whole_scale_and_stays_in_its_memory() {
        // Mode, scale, left, top; one stride is wider than the picture.
        for (width, height, stride, scale, left, top) in [
            (640, 400, 640, 1, 0, 0),
            (1024, 768, 1024, 1, 192, 184),
            (1280, 800, 1280, 2, 0, 0),
            (1366, 768, 1376, 1, 363, 184),
            (1281, 801, 1300, 2, 0, 0),
            (1920, 1080, 1920, 2, 320, 140),
            (3840, 2160, 3840, 5, 320, 80),
        ] {
            let mut display = Display::new(mode(width, height, stride, BGR));
            let painter = display.painter().unwrap();
            assert_eq!(painter.scale(), scale, "{width}x{height}");
            painter.clear(&mut display.shown);
            assert_eq!(display.show(None), 80 * 50);
            let blue = 0xAA;
            let (right, bottom) = (left + 640 * scale, top + 400 * scale);
            assert_eq!(display.pixel(left, top), blue);
            assert_eq!(display.pixel(right - 1, bottom - 1), blue);
            for y in 0..height {
                for x in 0..stride {
                    let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                    let expected = if inside {
                        blue
                    } else if x < width {
                        0
                    } else {
                        UNTOUCHED_PIXEL
                    };
                    assert_eq!(display.pixel(x, y), expected, "{width}x{height} at {x},{y}");
                }
            }
            let end = display.pixels.len() - EDGE_PIXELS;
            assert!(display.pixels[..EDGE_PIXELS]
                .iter()
                .all(|&p| p == UNTOUCHED_PIXEL));
            assert!(display.pixels[end..].iter().all(|&p| p == UNTOUCHED_PIXEL));
        }
    }

    #[test]
    fn a_character_is_drawn_from_the_font_in_its_colours() {
        for (order, ink, paper) in [(RGB, 0x55_FFFF, 0xAA_0000), (BGR, 0xFF_FF55, 0xAA)] {
            let mut display = Display::new(mode(1280, 800, 1280, order));
            display.cells[(3 * 80 + 2) * 2..][..2].copy_from_slice(&[b'A', 0x1E]);
            display.show(None);
            for y in 0..16 {
                for x in 0..16 {
                    let set = FONT_437[b'A' as usize * 8 + y / 2] >> (7 - x / 2) & 1 != 0;
                    assert_eq!(
                        display.pixel(2 * 16 + x, 3 * 16 + y),
                        if set { ink } else { paper }
                    );
                }
            }
        }
    }

    #[test]
    fn only_changed_cells_are_drawn() {
        let mut display = Display::new(mode(1024, 768, 1024, BGR));
        assert_eq!(display.show(None), 80 * 50);
        assert_eq!(display.show(None), 0);
        display.cells[100] = b'x';
        assert_eq!(display.show(None), 1);
        // The cursor counts as part of its cell: both the old and the new place are drawn.
        assert_eq!(display.show(Some(Cursor { x: 0, y: 0 })), 1);
        assert_eq!(display.show(Some(Cursor { x: 1, y: 0 })), 2);
        assert_eq!(display.pixel(192 + 8, 184 + 7), 0xAA_AAAA);
        assert_eq!(display.pixel(192, 184 + 7), 0xAA);
    }

    #[test]
    fn drawing_stops_when_the_display_is_taken_away_and_resumes_after() {
        let mut display = Display::new(mode(1024, 768, 1024, BGR));
        let painter = display.painter().unwrap();
        let screen =
            unsafe { Screen::new(display.cells.as_mut_ptr(), display.cells.len(), 80, 50) }
                .unwrap();
        let mut left = 10;
        painter.show(&screen, &mut display.shown, &FONT_437, None, || {
            left -= 1;
            left >= 0
        });
        assert_eq!(
            display
                .shown
                .iter()
                .filter(|&&cell| cell != NOT_SHOWN)
                .count(),
            10
        );
        assert_eq!(display.show(None), 80 * 50 - 10);
    }

    #[test]
    fn a_mode_that_cannot_show_the_text_is_refused() {
        let good = mode(1024, 768, 1024, BGR);
        let refused = |mode: Mode, size: usize| {
            unsafe { Painter::new(16 as *mut u8, size, mode, (80, 50)) }.err()
        };
        let size = 1024 * 768 * 4;
        assert_eq!(refused(good, size), None);
        assert_eq!(refused(good, size - 1), Some(Unusable::Memory));
        assert_eq!(
            refused(
                Mode {
                    stride: 1000,
                    ..good
                },
                size
            ),
            Some(Unusable::Memory)
        );
        assert_eq!(
            refused(
                Mode {
                    height: usize::MAX,
                    ..good
                },
                size
            ),
            Some(Unusable::Memory)
        );
        assert_eq!(
            refused(
                Mode {
                    bits_per_pixel: 24,
                    ..good
                },
                size
            ),
            Some(Unusable::Format)
        );
        assert_eq!(
            refused(Mode { red: 0, ..good }, size),
            Some(Unusable::Format)
        );
        assert_eq!(
            refused(
                Mode {
                    red: 0xF800,
                    green: 0x7E0,
                    blue: 0x1F,
                    ..good
                },
                size
            ),
            Some(Unusable::Format)
        );
        assert_eq!(
            refused(
                Mode {
                    red: good.blue,
                    ..good
                },
                size
            ),
            Some(Unusable::Format)
        );
        assert_eq!(
            refused(mode(639, 480, 640, BGR), size),
            Some(Unusable::Size)
        );
        assert_eq!(
            refused(mode(640, 399, 640, BGR), size),
            Some(Unusable::Size)
        );
    }
}
