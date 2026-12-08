//! The firmware boot logo (ACPI BGRT), redrawn by the UEFI loader under its progress bar —
//! upstream arch/uefi/uefivid.c (UefiInitializeBgrtLogo / UefiDrawBgrtLogo).
//!
//! Everything here is parsing and geometry over byte slices, with no firmware pointers and no
//! crate dependencies, so `bgrt-difftest` compiles it for the host and its tests run under the
//! gate. uefivid.rs reads the tables and writes the pixels.

/// ACPI BGRT: header (36) + Version u16 + Status u8 + ImageType u8 + LogoAddress u64 +
/// OffsetX u32 + OffsetY u32.
pub const BGRT_SIZE: usize = 56;
const STATUS_IMAGE_VALID: u8 = 1;
const STATUS_ORIENTATION_MASK: u8 = 0x3 << 1;
const IMAGE_TYPE_BITMAP: u8 = 0;

const BMP_SIGNATURE: u16 = 0x4D42;
const BMP_FILE_HEADER: usize = 14;
const BMP_INFO_HEADER: usize = 40;
const BI_RGB: u32 = 0;

pub const ORIENTATION_0: u8 = 0;
pub const ORIENTATION_90: u8 = 1;
pub const ORIENTATION_180: u8 = 2;
pub const ORIENTATION_270: u8 = 3;

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn u64_at(d: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?))
}

/// What a valid BGRT says: where the BMP is, how it is rotated, and where firmware drew it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bgrt {
    pub logo_address: u64,
    pub orientation: u8,
    pub offset_x: u32,
    pub offset_y: u32,
}

/// A BGRT the loader can use: long enough, marked valid, a bitmap, at an address this
/// loader can reach (`usize_max`: the loader's pointer range).
pub fn bgrt(table: &[u8], usize_max: u64) -> Option<Bgrt> {
    if table.len() < BGRT_SIZE || u32_at(table, 4)? < BGRT_SIZE as u32 {
        return None;
    }
    let status = table[38];
    if status & STATUS_IMAGE_VALID == 0 || table[39] != IMAGE_TYPE_BITMAP {
        return None;
    }
    let logo_address = u64_at(table, 40)?;
    if logo_address == 0 || logo_address > usize_max {
        return None;
    }
    Some(Bgrt {
        logo_address,
        orientation: (status & STATUS_ORIENTATION_MASK) >> 1,
        offset_x: u32_at(table, 48)?,
        offset_y: u32_at(table, 52)?,
    })
}

/// The BMP's whole size as its file header claims it, to bound the slice `bitmap` reads.
pub fn bmp_file_size(file_header: &[u8]) -> Option<u32> {
    (u16_at(file_header, 0)? == BMP_SIGNATURE).then(|| u32_at(file_header, 2))?
}

/// An uncompressed 24/32-bit BMP whose pixels lie wholly inside the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bitmap {
    pub pixels: usize, // offset of the pixel array in the file
    pub width: u32,
    pub height: u32,
    pub row_stride: u32,
    pub bytes_per_pixel: u32,
    pub top_down: bool,
}

/// `file` is the whole BMP (`bmp_file_size` bytes).
pub fn bitmap(file: &[u8]) -> Option<Bitmap> {
    let size = bmp_file_size(file)? as usize;
    if size < BMP_FILE_HEADER + BMP_INFO_HEADER || file.len() < size {
        return None;
    }
    let bits_offset = u32_at(file, 10)? as usize;
    let info = &file[BMP_FILE_HEADER..size];
    let info_size = u32_at(info, 0)? as usize;
    if info_size < BMP_INFO_HEADER || info_size > size - BMP_FILE_HEADER {
        return None;
    }
    let width = u32_at(info, 4)? as i32;
    let height = u32_at(info, 8)? as i32;
    let (planes, bits, compression) = (u16_at(info, 12)?, u16_at(info, 14)?, u32_at(info, 16)?);
    if width <= 0 || height == 0 || planes != 1 || !(bits == 24 || bits == 32) || compression != BI_RGB {
        return None;
    }
    let width = width as u32;
    let rows = height.unsigned_abs();
    // Rows are padded to 32 bits.
    let stride = (width as u64 * bits as u64).div_ceil(32) * 4;
    if stride > u32::MAX as u64 {
        return None;
    }
    let image = stride * rows as u64;
    if bits_offset < BMP_FILE_HEADER + info_size
        || bits_offset > size
        || image > (size - bits_offset) as u64
    {
        return None;
    }
    Some(Bitmap {
        pixels: bits_offset,
        width,
        height: rows,
        row_stride: stride as u32,
        bytes_per_pixel: bits as u32 / 8,
        top_down: height < 0,
    })
}

/// The bitmap's size on screen once rotated.
pub fn rotated_size(b: &Bitmap, orientation: u8) -> (u32, u32) {
    if matches!(orientation, ORIENTATION_90 | ORIENTATION_270) {
        (b.height, b.width)
    } else {
        (b.width, b.height)
    }
}

/// One axis of the drawn rectangle: `(source offset, screen position, drawn length)`.
pub type Axis = (u32, u32, u32);

/// Centred on the screen, cropped symmetrically when larger than it.
pub fn centered(bitmap: u32, screen: u32) -> Axis {
    if bitmap >= screen {
        ((bitmap - screen) / 2, 0, screen)
    } else {
        (0, (screen - bitmap) / 2, bitmap)
    }
}

/// Where firmware put it, cropped at the screen edge.
pub fn positioned(bitmap: u32, screen: u32, offset: u32) -> Axis {
    if offset >= screen {
        (0, offset, 0)
    } else {
        (0, offset, bitmap.min(screen - offset))
    }
}

/// Where to draw: the firmware's placement when the rotated logo fits there whole (the
/// loader's screen may not be the mode firmware drew in), else centred.
pub fn placement(rotated: (u32, u32), screen: (u32, u32), g: &Bgrt) -> (Axis, Axis) {
    let (w, h) = rotated;
    let (sw, sh) = screen;
    if w <= sw && h <= sh && g.offset_x <= sw - w && g.offset_y <= sh - h {
        (positioned(w, sw, g.offset_x), positioned(h, sh, g.offset_y))
    } else {
        (centered(w, sw), centered(h, sh))
    }
}

/// The source pixel shown at rotated coordinates (x, y).
pub fn source(b: &Bitmap, orientation: u8, x: u32, y: u32) -> (u32, u32) {
    match orientation {
        ORIENTATION_90 => (y, b.height - 1 - x),
        ORIENTATION_180 => (b.width - 1 - x, b.height - 1 - y),
        ORIENTATION_270 => (b.width - 1 - y, x),
        _ => (x, y),
    }
}

/// Byte offset in the file of source pixel (x, y): BMP rows run bottom-up unless top-down.
pub fn pixel_at(b: &Bitmap, x: u32, y: u32) -> usize {
    let row = if b.top_down { y } else { b.height - 1 - y };
    b.pixels + row as usize * b.row_stride as usize + x as usize * b.bytes_per_pixel as usize
}

/// A BMP pixel (B, G, R[, x]) as a 32-bit xRGB framebuffer pixel.
pub fn xrgb(p: &[u8]) -> u32 {
    0xFF00_0000 | (p[2] as u32) << 16 | (p[1] as u32) << 8 | p[0] as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec::Vec;

    fn table(status: u8, kind: u8, address: u64, x: u32, y: u32) -> Vec<u8> {
        let mut t = std::vec![0u8; BGRT_SIZE];
        t[..4].copy_from_slice(b"BGRT");
        t[4..8].copy_from_slice(&(BGRT_SIZE as u32).to_le_bytes());
        t[38] = status;
        t[39] = kind;
        t[40..48].copy_from_slice(&address.to_le_bytes());
        t[48..52].copy_from_slice(&x.to_le_bytes());
        t[52..56].copy_from_slice(&y.to_le_bytes());
        t
    }

    /// A `w`x`h` BMP (height negated when top-down) whose pixel at (x,y) is (x, y, 7).
    fn bmp(w: i32, h: i32, bits: u16) -> Vec<u8> {
        let rows = h.unsigned_abs();
        let stride = ((w as u32 * bits as u32).div_ceil(32) * 4) as usize;
        let size = 54 + stride * rows as usize;
        let mut f = std::vec![0u8; size];
        f[0..2].copy_from_slice(&BMP_SIGNATURE.to_le_bytes());
        f[2..6].copy_from_slice(&(size as u32).to_le_bytes());
        f[10..14].copy_from_slice(&54u32.to_le_bytes());
        f[14..18].copy_from_slice(&40u32.to_le_bytes());
        f[18..22].copy_from_slice(&w.to_le_bytes());
        f[22..26].copy_from_slice(&h.to_le_bytes());
        f[26..28].copy_from_slice(&1u16.to_le_bytes());
        f[28..30].copy_from_slice(&bits.to_le_bytes());
        let b = bitmap(&f).unwrap();
        for y in 0..rows {
            for x in 0..w as u32 {
                let o = pixel_at(&b, x, y);
                f[o..o + 3].copy_from_slice(&[x as u8, y as u8, 7]);
            }
        }
        f
    }

    #[test]
    fn only_a_valid_reachable_bitmap_bgrt_is_used() {
        let g = bgrt(&table(1 | (1 << 1), 0, 0x1000, 3, 4), u32::MAX as u64).unwrap();
        assert_eq!(g, Bgrt { logo_address: 0x1000, orientation: ORIENTATION_90, offset_x: 3, offset_y: 4 });
        assert!(bgrt(&table(0, 0, 0x1000, 0, 0), u64::MAX).is_none(), "not marked valid");
        assert!(bgrt(&table(1, 1, 0x1000, 0, 0), u64::MAX).is_none(), "not a bitmap");
        assert!(bgrt(&table(1, 0, 0, 0, 0), u64::MAX).is_none(), "no address");
        assert!(bgrt(&table(1, 0, 1 << 33, 0, 0), u32::MAX as u64).is_none(), "out of reach");
        assert!(bgrt(&table(1, 0, 0x1000, 0, 0)[..40], u64::MAX).is_none(), "truncated");
    }

    #[test]
    fn a_bmp_is_read_bottom_up_or_top_down_with_padded_rows() {
        for h in [3, -3] {
            let f = bmp(5, h, 24);
            let b = bitmap(&f).unwrap();
            assert_eq!((b.width, b.height, b.row_stride, b.top_down), (5, 3, 16, h < 0));
            let o = pixel_at(&b, 4, 2);
            assert_eq!(&f[o..o + 3], &[4, 2, 7]);
            assert_eq!(xrgb(&f[o..o + 3]), 0xFF07_0204);
        }
    }

    #[test]
    fn a_bmp_whose_pixels_run_past_the_file_is_refused() {
        let mut f = bmp(4, 4, 32);
        assert!(bitmap(&f).is_some());
        f.truncate(f.len() - 1);
        let n = f.len() as u32;
        f[2..6].copy_from_slice(&n.to_le_bytes());
        assert!(bitmap(&f).is_none());
        let mut g = bmp(4, 4, 32);
        g[28..30].copy_from_slice(&16u16.to_le_bytes());
        assert!(bitmap(&g).is_none(), "16-bit");
        let mut z = bmp(4, 4, 32);
        z[18..22].copy_from_slice(&0i32.to_le_bytes());
        assert!(bitmap(&z).is_none(), "zero width");
    }

    #[test]
    fn rotation_maps_every_screen_pixel_onto_the_bitmap() {
        let f = bmp(5, 3, 24);
        let b = bitmap(&f).unwrap();
        for o in [ORIENTATION_0, ORIENTATION_90, ORIENTATION_180, ORIENTATION_270] {
            let (w, h) = rotated_size(&b, o);
            let mut seen = std::collections::BTreeSet::new();
            for y in 0..h {
                for x in 0..w {
                    let (sx, sy) = source(&b, o, x, y);
                    assert!(sx < b.width && sy < b.height, "orientation {o}");
                    seen.insert((sx, sy));
                }
            }
            assert_eq!(seen.len(), 15, "orientation {o} is a bijection");
        }
        assert_eq!(source(&b, ORIENTATION_90, 0, 0), (0, 2));
    }

    #[test]
    fn firmware_placement_is_kept_only_when_the_logo_fits_there() {
        let g = Bgrt { logo_address: 1, orientation: 0, offset_x: 10, offset_y: 20 };
        assert_eq!(placement((100, 50), (640, 480), &g), ((0, 10, 100), (0, 20, 50)));
        // Off the edge of a smaller screen than firmware's: centred instead.
        let far = Bgrt { offset_x: 600, ..g };
        assert_eq!(placement((100, 50), (640, 480), &far), ((0, 270, 100), (0, 215, 50)));
        // Larger than the screen: cropped symmetrically.
        assert_eq!(centered(800, 640), (80, 0, 640));
        assert_eq!(positioned(100, 640, 640), (0, 640, 0));
    }
}
