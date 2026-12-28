use setup_cab::*;

/// Block-sized pieces, small ones and one that spans several blocks.
fn files() -> Vec<Vec<u8>> {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut byte = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 32) as u8
    };
    [5usize, 32763, 32768, 1, 0, 100_000, 70, 32767, 40_000]
        .iter()
        .enumerate()
        .map(|(i, &n)| (0..n).map(|k| if i % 2 == 0 { byte() } else { (k / 9) as u8 }).collect())
        .collect()
}

/// The folder's blocks behind 100 other bytes.
fn cabinet(packing: Packing, reserved: usize, sums: bool) -> Vec<u8> {
    let (whole, mut cab) = (files().concat(), vec![0xEE; 100]);
    for data in whole.chunks(DATA_BLOCK) {
        let mut body = data.to_vec();
        if packing == Packing::MsZip {
            let mut out = vec![0; 2 * DATA_BLOCK];
            let config = zlib_rs::DeflateConfig { window_bits: -15, ..Default::default() };
            let (packed, code) = zlib_rs::compress_slice(&mut out, data, config);
            assert_eq!(code, zlib_rs::ReturnCode::Ok);
            body = [b"CK", &*packed].concat();
        }
        let sum = if sums { checksum(&body, data.len() as u16) } else { 0 };
        cab.extend(sum.to_le_bytes());
        cab.extend((body.len() as u16).to_le_bytes());
        cab.extend((data.len() as u16).to_le_bytes());
        cab.extend(std::iter::repeat(0xAA).take(reserved));
        cab.extend(body);
    }
    cab
}

fn inflate(data: &[u8], out: &mut [u8]) -> Option<usize> {
    let config = zlib_rs::InflateConfig { window_bits: -15 };
    let (wrote, code) = zlib_rs::decompress_slice(out, data, config);
    (code == zlib_rs::ReturnCode::Ok).then_some(wrote.len())
}

const START: Place = Place { at: 100, offset: 0 };

/// Every file in turn, each from the place the one before returned, as setup does.
fn read(cab: &[u8], packing: Packing, reserved: usize) -> Vec<Result<Vec<u8>, Damaged>> {
    let (mut from, mut offset, mut spare) = (START, 0, [0; DATA_BLOCK]);
    files()
        .iter()
        .map(|f| {
            let mut out = vec![0x55; f.len()];
            let r = unpack(cab, packing, reserved, from, offset, &mut out, &mut spare, inflate);
            offset += f.len() as u32;
            from = r?;
            Ok(out)
        })
        .collect()
}

#[test]
fn whole_cabinets_are_read() {
    for packing in [Packing::Stored, Packing::MsZip] {
        for (reserved, sums) in [(0, true), (0, false), (6, true)] {
            let got = read(&cabinet(packing, reserved, sums), packing, reserved);
            for (i, (got, want)) in got.iter().zip(files()).enumerate() {
                assert!(got.as_ref() == Ok(&want), "file {i}, {packing:?}");
            }
        }
    }
}

#[test]
fn a_file_is_found_from_the_first_block() {
    let (cab, mut offset) = (cabinet(Packing::MsZip, 0, true), 0);
    for want in files() {
        let mut out = vec![0; want.len()];
        unpack(&cab, Packing::MsZip, 0, START, offset, &mut out, &mut [0; DATA_BLOCK], inflate).unwrap();
        assert!(out == want);
        offset += want.len() as u32;
    }
}

/// An empty file at the end starts behind the last block; one can also be all a folder has.
#[test]
fn an_empty_last_file_is_read() {
    let end = files().concat().len() as u32;
    for packing in [Packing::Stored, Packing::MsZip] {
        let cab = cabinet(packing, 0, true);
        for (cab, offset) in [(&cab[..], end), (&cab[..100], 0)] {
            let got = unpack(cab, packing, 0, START, offset, &mut [], &mut [0; DATA_BLOCK], inflate);
            assert_eq!(got, Ok(START), "{packing:?}, {offset}");
        }
    }
}

/// The formula is Microsoft's: 'abcdefg' is 'abcd' as a word, then e, f, g with e highest.
#[test]
fn the_checksum_covers_data_and_sizes() {
    assert_eq!(checksum(b"abcdefg", 9), 0x6463_6261 ^ 0x0065_6667 ^ 7 ^ 9 << 16);
    assert_eq!(checksum(b"", 0), 0);
}

#[test]
fn a_flipped_byte_is_noticed() {
    for packing in [Packing::Stored, Packing::MsZip] {
        let good = cabinet(packing, 0, true);
        for at in (100..good.len()).step_by(997) {
            let mut cab = good.clone();
            cab[at] ^= 0x10;
            assert!(read(&cab, packing, 0).iter().any(|r| r.is_err()), "byte {at}, {packing:?}");
        }
    }
}

#[test]
fn a_cut_off_cabinet_is_noticed() {
    for packing in [Packing::Stored, Packing::MsZip] {
        let good = cabinet(packing, 0, true);
        for len in (0..good.len()).step_by(1009).chain([99, 100, 107, 108, good.len() - 1]) {
            assert!(read(&good[..len], packing, 0).iter().any(|r| r.is_err()), "{len} bytes");
        }
    }
}

/// Both lengths of a block, with a right checksum, none, and an old one.
#[test]
fn a_wrong_block_length_is_noticed() {
    for packing in [Packing::Stored, Packing::MsZip] {
        for (sums, field, value) in (0..2).flat_map(|s| {
            [104, 106].into_iter().flat_map(move |f| [0u16, 1, 2, 32767, 32769, 65535].map(|v| (s == 1, f, v)))
        }) {
            let mut cab = cabinet(packing, 0, sums);
            cab[field..field + 2].copy_from_slice(&value.to_le_bytes());
            let got = read(&cab, packing, 0);
            let all_right = got.iter().zip(files()).all(|(g, w)| g.as_ref() == Ok(&w));
            assert!(!all_right, "{packing:?}, length at {field} = {value}");
        }
    }
}

/// Whatever the bytes are, the answer is files or `Damaged`, never a panic or an endless loop.
#[test]
fn noise_does_not_stop_it() {
    let mut seed = 77u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 8) as usize
    };
    let good = [cabinet(Packing::Stored, 0, false), cabinet(Packing::MsZip, 0, false)];
    for round in 0..3000 {
        let (mut cab, packing) = (good[round % 2].clone(), [Packing::Stored, Packing::MsZip][round % 2]);
        for _ in 0..1 + next() % 6 {
            let at = if next() % 2 == 0 { 100 + next() % 12 } else { next() % cab.len() };
            cab[at] = next() as u8;
        }
        cab.truncate(cab.len() - if next() % 4 == 0 { next() % cab.len() } else { 0 });
        read(&cab, packing, next() % 3);
    }
    let at = Place { at: usize::MAX - 4, offset: 0 };
    assert_eq!(unpack(&good[0], Packing::Stored, 0, at, 0, &mut [0; 9], &mut [0; DATA_BLOCK], inflate), Err(Damaged));
    let zeros = vec![0; 1 << 20];
    assert_eq!(unpack(&zeros, Packing::Stored, 0, START, 0, &mut [0; 9], &mut [0; DATA_BLOCK], inflate), Err(Damaged));
}
