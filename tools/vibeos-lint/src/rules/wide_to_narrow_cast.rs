//! A UTF-16 array's pointer cast to a narrow `char` pointer.
//!
//! tftpd is an ANSI module: `TEXT("AchalTFTServerLogEvent")` is the narrow string and
//! `CreateEvent` is `CreateEventA`. The translation spelled the name as
//! `TEXT!(['A' as u16, 'c' as u16, .., 0].as_ptr()) as *const i8`, which compiles on every
//! target -- and CreateEventA reads `"A\0c\0h\0.."` as `"A"`. All four of its named events got
//! ONE name, the second CreateEvent opened the first, and the server exited at startup with
//! "Server May already be Running". Smoke never starts tftpd; the modrun suite found it.
//!
//! A narrow API never wants UTF-16 code units, so the cast is the bug whichever side is wrong:
//! spell the string as `b"..\0"` for an `*A` API, or keep the array and call the `*W` one.
//! Baseline EMPTY.

use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct WideToNarrowCast;

const INPUTS: &[SourceSet] =
    &[SourceSet::tree("wide-to-narrow-cast-rust", &["sdk/lib/rust"], &["rs"], &[]).with_inputs()];

/// `..u16, 0].as_ptr()) as *const i8`, `[0x0041u16]).as_ptr() /* TEXT "A" */ as *const c_char`.
static CAST: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"u16[^\]]{0,40}\]\s*\)?\.as_ptr\(\)(?:\s*/\*.*?\*/)?\s*\)?\s*as\s+\*(?:const|mut)\s+(?:core::ffi::)?(?:i8|u8|c_char|CHAR)\b",
    )
    .unwrap()
});

fn scan(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| {
            let code = l.split_once("//").map_or(*l, |(before, _)| before);
            CAST.is_match(code) && !l.contains("nolint: wide-to-narrow-cast")
        })
        .map(|(i, _)| i + 1)
        .collect()
}

impl Rule for WideToNarrowCast {
    fn name(&self) -> &'static str {
        "scan_wide_to_narrow_cast"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sources("wide-to-narrow-cast-rust") {
            let rel = file.path.to_string_lossy().replace('\\', "/");
            if rel.contains("/target/") || rel.contains("/.responses/") {
                continue;
            }
            for line in scan(&file.text) {
                out.push(format!(
                    "{rel}:{line}: [WIDE_TO_NARROW_CAST] a UTF-16 array's pointer cast to a narrow char pointer -- an *A API reads \"A\\0b\\0..\" as \"A\": use b\"..\\0\", or the *W API"
                ));
            }
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tftpds_event_names_are_flagged() {
        let bad = "    lEvent = CreateEvent(\n        core::ptr::null_mut(),\n        TEXT!(['A' as u16, 'c' as u16, 0].as_ptr()) as *const i8);\n";
        assert_eq!(scan(bad), vec![3]);
        let sealed = "f((&[0x0041u16, 0x0000u16]).as_ptr() /* TEXT \"A\" */ as *const c_char);\n";
        assert_eq!(scan(sealed), vec![1]);
        let mutp = "g([0u16; 4].as_ptr() as *mut u8);\n";
        assert_eq!(scan(mutp), vec![1]);
    }

    #[test]
    fn narrow_strings_and_wide_apis_are_not() {
        let good = "CreateEventA(p, 0, 1, b\"AchalTFTServerLogEvent\\0\".as_ptr() as *const i8);\nCreateEventW(p, 0, 1, (&[0x0041u16, 0u16]).as_ptr());\nlet w = [0u16; 4].as_ptr() as *const u16;\n// TEXT!(['A' as u16, 0].as_ptr()) as *const i8\n";
        assert!(scan(good).is_empty());
    }
}
