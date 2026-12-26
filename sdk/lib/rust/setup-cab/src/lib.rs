//! The data blocks of a cabinet. Every block is checked before it is used: it lies inside the
//! file, its checksum is right (0 says there is none), and it unpacks to the size it states.
#![no_std]
#![forbid(unsafe_code)]

/// The most a data block holds once unpacked.
pub const DATA_BLOCK: usize = 32768;

/// The cabinet is not what its own numbers say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damaged;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packing {
    Stored,
    MsZip,
}

/// A data block: where its header is in the file, and where its first byte is in the folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub at: usize,
    pub offset: u32,
}

/// The file `len` bytes long from `at`, if the cabinet has them.
pub fn part(cabinet: &[u8], at: usize, len: usize) -> Option<&[u8]> {
    cabinet.get(at..)?.get(..len)
}

/// Where the zero that ends the text at `at` is.
pub fn text_end(cabinet: &[u8], at: usize) -> Option<usize> {
    Some(at + cabinet.get(at..)?.iter().position(|&b| b == 0)?)
}

/// CFDATA's checksum: little-endian words, a rest of one to three bytes with its first byte
/// highest, and last the two sizes of the header.
pub fn checksum(data: &[u8], unpacked: u16) -> u32 {
    let words = data.chunks_exact(4);
    let rest = words.remainder().iter().fold(0, |sum, &b| sum << 8 | u32::from(b));
    let sum = words.fold(rest, |sum, w| sum ^ u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    sum ^ (data.len() as u32 & 0xFFFF) ^ u32::from(unpacked) << 16
}

struct Block<'a> {
    checksum: u32,
    data: &'a [u8],
    size: u16,
    next: usize,
}

fn block(cabinet: &[u8], at: usize, reserved: usize) -> Result<Block<'_>, Damaged> {
    let &[a, b, c, d, packed_low, packed_high, size_low, size_high] =
        part(cabinet, at, 8).ok_or(Damaged)?
    else {
        return Err(Damaged);
    };
    let len = usize::from(u16::from_le_bytes([packed_low, packed_high]));
    let start = at + 8 + reserved;
    let data = part(cabinet, start, len).ok_or(Damaged)?;
    let size = u16::from_le_bytes([size_low, size_high]);
    if usize::from(size) > DATA_BLOCK {
        return Err(Damaged);
    }
    Ok(Block { checksum: u32::from_le_bytes([a, b, c, d]), data, size, next: start + len })
}

/// Unpacks the file that starts `start` bytes into its folder and fills `out`. `from` is a block
/// at or before it: the folder's first, or what this returned for an earlier file, which is the
/// block that file starts in. `inflate` unpacks one deflate stream and says how many bytes it
/// wrote, or None if the data is wrong. `reserved` bytes follow each block's header.
pub fn unpack(
    cabinet: &[u8],
    packing: Packing,
    reserved: usize,
    from: Place,
    start: u32,
    mut out: &mut [u8],
    spare: &mut [u8; DATA_BLOCK],
    mut inflate: impl FnMut(&[u8], &mut [u8]) -> Option<usize>,
) -> Result<Place, Damaged> {
    // An empty file has no data to look for: as the folder's last, it lies behind the last block.
    if out.is_empty() {
        return Ok(from);
    }
    let mut first = from;
    let mut skip = start.checked_sub(from.offset).ok_or(Damaged)? as usize;
    let mut now = loop {
        let block = block(cabinet, first.at, reserved)?;
        if skip < usize::from(block.size) {
            break block;
        }
        skip -= usize::from(block.size);
        first = Place { at: block.next, offset: first.offset + u32::from(block.size) };
    };
    while !out.is_empty() {
        if now.checksum != 0 && now.checksum != checksum(now.data, now.size) {
            return Err(Damaged);
        }
        let size = usize::from(now.size);
        // A block the file fills goes straight to it, any other by way of `spare`.
        let whole = skip == 0 && size <= out.len();
        let target = if whole { &mut out[..size] } else { &mut spare[..size] };
        match packing {
            Packing::Stored if now.data.len() == size => target.copy_from_slice(now.data),
            Packing::MsZip => {
                let packed = now.data.strip_prefix(b"CK").ok_or(Damaged)?;
                if inflate(packed, target) != Some(size) {
                    return Err(Damaged);
                }
            }
            Packing::Stored => return Err(Damaged),
        }
        let wrote = if whole { size } else { (size - skip).min(out.len()) };
        let (done, rest) = out.split_at_mut(wrote);
        if !whole {
            done.copy_from_slice(&spare[skip..skip + wrote]);
        }
        (out, skip) = (rest, 0);
        if !out.is_empty() {
            now = block(cabinet, now.next, reserved)?;
        }
    }
    Ok(first)
}
