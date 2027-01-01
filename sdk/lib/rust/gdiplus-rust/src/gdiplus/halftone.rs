//! Pictures of any number of colours for an encoder that takes 256 (GIF).
//!
//! Not in the C, which saved such a picture without its pixels. Windows 11 uses the fixed table of 252
//! colours for every one of them, mixes neighbouring pixels to come close to the others, and ignores the
//! alpha value. So does this, by Floyd and Steinberg's method: each pixel's error is spread over the next one and
//! the three below it. The dots do not fall where Windows puts them; over areas of 5 by 5 pixels both are as near.

/// What of the row above is still to be made good at each place, in sixteenths: blue, green, red.
/// A row needs two places more than it has pixels. All zero before the first row.
pub type Left = [i16; 3];

/// Red and blue have 6 steps, green 7. Blue changes fastest, as in the table of
/// PaletteTypeFixedHalftone252.
const STEPS: [i32; 3] = [5, 6, 5];
const WEIGHT: [u8; 3] = [1, 6, 42];

/// The value of a step as the table has it: 7 steps of green are 00 2b 55 80 aa d5 ff.
fn value(step: i32, steps: i32) -> i32 {
    (step * 255 + steps / 2) / steps
}

/// One row, from blue, green and red bytes to indices of the table. Rows come from the top.
pub fn row(pixels: &[u8], left: &mut [Left], indices: &mut [u8]) {
    // For the next pixel, and for the one below it.
    let mut ahead = [0i32; 3];
    let mut below_next = [0i16; 3];
    for (x, (pixel, index)) in pixels.chunks_exact(3).zip(indices).enumerate() {
        *index = 0;
        for c in 0..3 {
            let owed = ahead[c] + i32::from(left[x + 1][c]);
            let wanted = (i32::from(pixel[c]) + ((owed + 8) >> 4)).clamp(0, 255);
            let step = (wanted * STEPS[c] + 127) / 255;
            *index += step as u8 * WEIGHT[c];
            // At most half a step, 26.
            let error = wanted - value(step, STEPS[c]);
            ahead[c] = 7 * error;
            left[x][c] += 3 * error as i16;
            left[x + 1][c] = 5 * error as i16 + below_next[c];
            below_next[c] = error as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colour(index: u8) -> [i32; 3] {
        let i = i32::from(index);
        [value(i % 6, 5), value(i / 6 % 7, 6), value(i / 42, 5)]
    }

    fn convert(width: usize, height: usize, pixel: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        let mut left = vec![[0; 3]; width + 2];
        let mut out = vec![0; width * height];
        for (y, indices) in out.chunks_exact_mut(width).enumerate() {
            let pixels: Vec<u8> = (0..width).flat_map(|x| pixel(x, y)).collect();
            row(&pixels, &mut left, indices);
        }
        out
    }

    #[test]
    fn the_table_is_windows_table() {
        assert_eq!(
            (0..7).map(|s| value(s, 6)).collect::<Vec<_>>(),
            [0, 0x2b, 0x55, 0x80, 0xaa, 0xd5, 0xff]
        );
        assert_eq!(
            (0..6).map(|s| value(s, 5)).collect::<Vec<_>>(),
            [0, 0x33, 0x66, 0x99, 0xcc, 0xff]
        );
        // Two entries read from a file Windows wrote.
        assert_eq!(colour(98), [0x66, 0x55, 0x66]);
        assert_eq!(colour(74), [0x66, 0xd5, 0x33]);
    }

    #[test]
    fn a_colour_of_the_table_stays() {
        for index in 0..252 {
            let c = colour(index).map(|v| v as u8);
            assert!(convert(9, 4, |_, _| c).iter().all(|&i| i == index));
        }
    }

    #[test]
    fn areas_keep_their_colour() {
        for c in [
            [100, 100, 100],
            [0x5a, 0xc8, 0x1e],
            [1, 254, 128],
            [255, 3, 77],
        ] {
            let out = convert(64, 64, |_, _| c);
            for channel in 0..3 {
                let sum: i32 = out.iter().map(|&i| colour(i)[channel]).sum();
                let mean = f64::from(sum) / out.len() as f64;
                assert!((mean - f64::from(c[channel])).abs() < 1.5, "{c:?}: {mean}");
            }
        }
    }

    #[test]
    fn one_column_works() {
        assert_eq!(convert(1, 3, |_, _| [255; 3]), [251; 3]);
    }
}
