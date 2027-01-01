//! Text cut into blocks at every position must come out as the same text decoded in one piece. Both files are the
//! shipping ones; riched20-rust itself does not build for the host.
#![cfg(test)]

#[path = "../../riched20-rust/src/riched20/blocks.rs"]
mod blocks;
#[allow(dead_code)]
#[path = "../../rtl-strings/src/core_rs/utf8.rs"]
mod utf8;

use blocks::{Blocks, Code, BLOCK_BYTES};

const MARK: &[u8] = b"\xEF\xBB\xBF";

fn lead(b: u8) -> bool {
    matches!(b, 0x81..=0x9F | 0xE0..=0xFC)
}

/// What the program gets from the system: the count, or 0 if the text doesn't fit.
fn decode(code: Code, bytes: &[u8], out: &mut [u16]) -> usize {
    match code {
        Code::Utf8 => {
            let max = out.len() as u32 * 2;
            let (units, status) = utf8::utf8_to_unicode(bytes, Some(out), max);
            if status < 0 {
                0
            } else {
                units as usize
            }
        }
        // A code page with characters of two bytes.
        Code::System => {
            let (mut at, mut n) = (0, 0);
            while at < bytes.len() {
                let two = lead(bytes[at]);
                out[n] = match bytes.get(at + 1) {
                    Some(&next) if two => u16::from_be_bytes([bytes[at], next]),
                    None if two => 0xFFFD,
                    _ => bytes[at] as u16,
                };
                n += 1;
                at += 1 + two as usize;
            }
            n
        }
        Code::Utf16 => unreachable!(),
    }
}

#[derive(Debug, PartialEq)]
enum Part {
    Text(Vec<u16>),
    Tab,
    Break,
    Space,
}

/// ME_InsertTextFromCursor: each call finds its line breaks by itself.
fn insert(doc: &mut Vec<Part>, text: &[u16]) {
    let mut at = 0;
    while at < text.len() {
        let (part, used) = match &text[at..] {
            [0x0D, 0x0D, 0x0A, ..] => (Part::Space, 3),
            [0x0D, 0x0A, ..] => (Part::Break, 2),
            [0x0D | 0x0A, ..] => (Part::Break, 1),
            [0x09, ..] => (Part::Tab, 1),
            rest => {
                let n = rest
                    .iter()
                    .position(|u| matches!(u, 9 | 10 | 13))
                    .unwrap_or(rest.len());
                if let Some(Part::Text(t)) = doc.last_mut() {
                    t.extend(&rest[..n]);
                    at += n;
                    continue;
                }
                (Part::Text(rest[..n].to_vec()), n)
            }
        };
        doc.push(part);
        at += used;
    }
}

/// The decoder alone loses what follows a first byte that announces more than there is.
fn utf8_whole(text: &[u8], out: &mut Vec<u16>) -> usize {
    out.resize(text.len() + 3, 0);
    decode(Code::Utf8, &[text, &[0; 3]].concat(), out) - 3
}

fn whole(code: Code, text: &[u8]) -> Vec<Part> {
    let mut doc = Vec::new();
    let mut out = vec![0; text.len() + 1];
    let n = match code {
        Code::Utf16 => {
            for (unit, pair) in out.iter_mut().zip(text.chunks_exact(2)) {
                *unit = u16::from_le_bytes([pair[0], pair[1]]);
            }
            text.len() / 2
        }
        _ => match text.strip_prefix(MARK) {
            Some(rest) => utf8_whole(rest, &mut out),
            None if code == Code::Utf8 => utf8_whole(text, &mut out),
            None => decode(code, text, &mut out),
        },
    };
    insert(&mut doc, &out[..n]);
    doc
}

fn in_blocks<'a>(code: Code, text: impl Iterator<Item = &'a [u8]>) -> Vec<Part> {
    let mut doc = Vec::new();
    let mut blocks = Blocks::new(code);
    for block in text {
        insert(&mut doc, blocks.take(block, false, lead, decode));
    }
    insert(&mut doc, blocks.take(&[], true, lead, decode));
    doc
}

fn check<'a>(code: Code, text: &[u8], cut: impl Iterator<Item = &'a [u8]>, what: &str) {
    let (want, got) = (whole(code, text), in_blocks(code, cut));
    assert!(
        got == want,
        "{code:?} {what}: {:02X?}",
        &text[..text.len().min(40)]
    );
}

/// Every short text of these units, cut in every way.
fn short_texts(code: Code, head: &[u8], units: &[&[u8]], most: usize) {
    for count in 0..=most {
        for mut number in 0..units.len().pow(count as u32) {
            let mut text = head.to_vec();
            for _ in 0..count {
                text.extend(units[number % units.len()]);
                number /= units.len();
            }
            for cuts in 0u32..1 << text.len().saturating_sub(1) {
                let mut at = 0;
                let ends =
                    (1..=text.len()).filter(|&i| i == text.len() || cuts >> (i - 1) & 1 == 1);
                let list: Vec<&[u8]> = ends
                    .map(|e| &text[core::mem::replace(&mut at, e)..e])
                    .collect();
                check(code, &text, list.into_iter(), &format!("cuts {cuts:b}"));
            }
        }
    }
}

const BYTES: &[&[u8]] = &[
    b"\0", b"A", b"\r", b"\n", b"\x80", b"\xBF", b"\xC1", b"\xC3", b"\xE0", b"\xE2", b"\xED",
    b"\xF0", b"\xF4", b"\xF8",
];

#[test]
fn utf8_with_any_bytes() {
    short_texts(Code::System, MARK, BYTES, 4);
    short_texts(Code::Utf8, b"", BYTES, 4);
}

#[test]
fn code_page_with_any_bytes() {
    short_texts(Code::System, b"", BYTES, 4);
    // Parts of the mark that are not the mark.
    short_texts(
        Code::System,
        b"",
        &[b"\xEF", b"\xBB", b"\xBF", b"a", b"\r"],
        5,
    );
}

#[test]
fn utf16_with_any_units() {
    short_texts(
        Code::Utf16,
        b"",
        &[
            b"A\0",
            b"\r\0",
            b"\n\0",
            b"\0\0",
            b"\x34\xD8",
            b"\x1E\xDD",
            b"\xFF",
        ],
        4,
    );
}

/// Every kind of character, and every line break, at the edge of full blocks.
#[test]
fn full_blocks() {
    let some = ["é", "€", "𝄞", "x", "日", "\r\n", "\r", "\n", "\r\r\n", "\t"].map(str::as_bytes);
    let broken: [&[u8]; 8] = [
        b"\0",
        b"\0\0\0\0",
        b"\xF0\0\0",
        b"\xE2\x82",
        b"\xF0",
        b"\xF0\x9D\x84",
        b"\x80\x80\x80\x80\x80",
        b"\xED\xA0\x80",
    ];
    for head in [&b""[..], MARK] {
        for piece in some.into_iter().chain(broken) {
            for tail in [&b"a"[..], b"\0", b"\n", b"\r\n", b"\x80", "𝄞".as_bytes()] {
                for shift in 0..9 {
                    let mut text = head.to_vec();
                    text.resize(BLOCK_BYTES - shift, b'a');
                    text.extend(piece);
                    while text.len() < 3 * BLOCK_BYTES + 100 {
                        text.extend(tail);
                    }
                    for code in [Code::System, Code::Utf8, Code::Utf16] {
                        check(
                            code,
                            &text,
                            text.chunks(BLOCK_BYTES),
                            &format!("{piece:02X?} {tail:02X?} {shift}"),
                        );
                    }
                }
            }
        }
    }
}

/// A longer text with all of it, cut at every position, and into blocks of every small size.
#[test]
fn every_position() {
    let text = "aé€𝄞\r\n\u{FEFF}Ж日\r\r\n\tx\n\r𝄞𝄞€€éé\r\r\r\n".repeat(3) + "\0\0\0\0";
    let mut all = vec![text.as_bytes().to_vec(), [MARK, text.as_bytes()].concat()];
    let mut broken = all[1].clone();
    for i in (5..broken.len()).step_by(7) {
        broken[i] ^= 0x40;
    }
    all.push(broken);
    for text in &all {
        for code in [Code::System, Code::Utf8, Code::Utf16] {
            for first in 0..=text.len() {
                let (a, b) = text.split_at(first);
                check(
                    code,
                    text,
                    [a, b].into_iter().filter(|b| !b.is_empty()),
                    &format!("cut at {first}"),
                );
            }
            for size in 1..=text.len() {
                check(code, text, text.chunks(size), &format!("blocks of {size}"));
            }
        }
    }
}

/// No letter is lost, whatever broken bytes stand before it. This doesn't ask the decoder for the right answer.
#[test]
fn letters_stay() {
    for broken in 0..=0xFFFFu16 {
        let [a, b] = broken.to_be_bytes();
        let text = [MARK, &[a, b'x', b, b'y']].concat();
        for cut in 1..text.len() {
            let (first, rest) = text.split_at(cut);
            let doc = in_blocks(Code::System, [first, rest].into_iter());
            let count = |letter: u8| {
                let units = |p: &Part| {
                    if let Part::Text(t) = p {
                        t.iter().filter(|&&u| u == letter as u16).count()
                    } else {
                        0
                    }
                };
                doc.iter().map(units).sum::<usize>()
            };
            let want = |letter: u8| text[3..].iter().filter(|&&t| t == letter).count();
            assert!(
                count(b'x') == want(b'x') && count(b'y') == want(b'y'),
                "{text:02X?} cut at {cut}: {doc:02X?}"
            );
        }
    }
}

/// Text that is right comes out as Rust's own decoder has it.
#[test]
fn right_text_is_right() {
    for text in [
        "aé€𝄞x日".repeat(3000),
        "a\0é\0\0€\0\0\0𝄞\0\0\0\0".repeat(2000),
        "\0".repeat(2 * BLOCK_BYTES - 3),
    ] {
        let bytes = [MARK, text.as_bytes()].concat();
        for size in [BLOCK_BYTES, BLOCK_BYTES - 1, 1000, 7, 1] {
            let doc = in_blocks(Code::System, bytes.chunks(size));
            assert!(
                doc == [Part::Text(text.encode_utf16().collect())],
                "blocks of {size}"
            );
        }
    }
}

/// What EM_STREAMIN returns: bytes read, less these (wine's UTF8Split test: 9 bytes, 8 counted).
#[test]
fn trailing_bytes() {
    let mut blocks = Blocks::new(Code::System);
    for block in [&b"\xEF\xBB\xBF\xC3\x96\xC3"[..], b"\x8F\xC3\x8B"] {
        blocks.take(block, false, lead, decode);
    }
    blocks.take(&[], true, lead, decode);
    assert_eq!(blocks.trailing, 1);
}
