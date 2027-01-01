//! Text that comes in blocks, decoded as if it came in one piece: what a block ends in the middle of (the mark at
//! the start, a character, a line break) waits for the next one.
//! From ME_StreamInText in editor.c. Tested on the host: riched20-blocks-test.

pub const BLOCK_BYTES: usize = 4096;
const MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];
const CR: u16 = 0x0D;
/// As many zero bytes follow UTF-8 when it is decoded, and go again afterwards. Our decoder gives up the rest of
/// the text at a first byte that announces more than there is, also when the next one doesn't fit: E0 41.
const ZEROS_BEHIND: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Code {
    /// The code page of the system.
    System,
    Utf8,
    Utf16,
}

pub struct Blocks {
    /// Unknown until it is clear whether the text starts with the mark.
    code: Option<Code>,
    /// What the text is without the mark.
    plain: Code,
    bytes: [u8; BLOCK_BYTES + 3 + ZEROS_BEHIND],
    held: usize,
    // A block never gives more units than it has bytes, also UTF-8 that is broken.
    wide: [u16; BLOCK_BYTES + 3 + ZEROS_BEHIND + 2],
    kept: core::ops::Range<usize>,
    /// How many bytes after the first of a character were at the ends of blocks.
    pub trailing: usize,
}

impl Blocks {
    pub fn new(code: Code) -> Self {
        Self {
            code: (code == Code::Utf16).then_some(code),
            plain: code,
            bytes: [0; BLOCK_BYTES + 3 + ZEROS_BEHIND],
            held: 0,
            wide: [0; BLOCK_BYTES + 3 + ZEROS_BEHIND + 2],
            kept: 0..0,
            trailing: 0,
        }
    }

    /// The text that is complete with `block`, at most BLOCK_BYTES bytes. `last`: nothing comes after it.
    /// `lead`: whether a byte starts a character of two bytes in the code page of the system.
    pub fn take(
        &mut self,
        block: &[u8],
        last: bool,
        lead: impl Fn(u8) -> bool,
        decode: impl FnOnce(Code, &[u8], &mut [u16]) -> usize,
    ) -> &[u16] {
        let mut size = self.held + block.len();
        self.bytes[self.held..size].copy_from_slice(block);
        let start = self.kept.len();
        self.wide.copy_within(self.kept.clone(), 0);
        self.kept = 0..start;

        let mut from = 0;
        let code = match self.code {
            Some(code) => code,
            None if !last && size < MARK.len() && MARK.starts_with(&self.bytes[..size]) => {
                self.held = size;
                return &[];
            }
            None if self.bytes[..size].starts_with(&MARK) => {
                from = MARK.len();
                Code::Utf8
            }
            None => self.plain,
        };
        self.code = Some(code);

        let bytes = &self.bytes[from..size];
        if code == Code::Utf8 && !block.is_empty() {
            self.trailing += bytes
                .iter()
                .rev()
                .take_while(|&&b| b & 0xC0 == 0x80)
                .count();
        }
        let open = if last {
            0
        } else {
            unfinished(code, bytes, lead)
        };
        size -= open;
        let waiting = [0, 1, 2].map(|i| self.bytes[size + i]);
        let bytes = &self.bytes[from..size];
        let end = start
            + match code {
                Code::Utf16 => {
                    for (unit, pair) in self.wide[start..].iter_mut().zip(bytes.chunks_exact(2)) {
                        *unit = u16::from_le_bytes([pair[0], pair[1]]);
                    }
                    bytes.len() / 2
                }
                _ if bytes.is_empty() => 0,
                Code::System => decode(code, bytes, &mut self.wide[start..]),
                Code::Utf8 => {
                    self.bytes[size..size + ZEROS_BEHIND].fill(0);
                    decode(
                        code,
                        &self.bytes[from..size + ZEROS_BEHIND],
                        &mut self.wide[start..],
                    )
                    .saturating_sub(ZEROS_BEHIND)
                }
            };
        self.bytes[..open].copy_from_slice(&waiting[..open]);
        self.held = open;

        // CR LF and CR CR LF are one line break each, and a pair of surrogates is one character.
        let wide = &self.wide[..end];
        let keep = match wide {
            _ if last => 0,
            [.., CR, CR] => 2,
            [.., CR | 0xD800..=0xDBFF] => 1,
            _ => 0,
        };
        self.kept = end - keep..end;
        &self.wide[..end - keep]
    }
}

/// How many bytes at the end belong to a character that isn't complete.
fn unfinished(code: Code, bytes: &[u8], lead: impl Fn(u8) -> bool) -> usize {
    match code {
        Code::Utf16 => bytes.len() % 2,
        Code::Utf8 => (1..=bytes.len().min(3))
            .rev()
            .find(|&n| {
                n <= match bytes[bytes.len() - n] {
                    0xC2..=0xDF => 1,
                    0xE0..=0xEF => 2,
                    0xF0..=0xF4 => 3,
                    _ => 0,
                }
            })
            .unwrap_or(0),
        Code::System => {
            let mut at = 0;
            while at < bytes.len() {
                at += 1 + lead(bytes[at]) as usize;
            }
            at - bytes.len()
        }
    }
}
