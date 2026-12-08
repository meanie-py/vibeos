//! msvcrt's time family changes width per arch, and a Rust declaration that pins one width is
//! silently wrong on the other.
//!
//! msvcrt.spec maps `-arch=win32 time(ptr) _time32` and `-arch=win64 time(ptr) _time64` (13
//! names: time, localtime, mktime, ctime, _utime, ...), and the top-level CMakeLists defines
//! `_USE_32BIT_TIME_T` on i386 only, so `time_t` is 32-bit there and 64-bit elsewhere. These
//! are header inlines, so no bindgen island declares them, and `port resolve` copied finger's
//! `fn time(*mut i64) -> i64` into syssetup, winmine and tftpd: on i386 that reads EDX as the
//! high half. crt-shared-rust aliased `_finddata_t` to the 32-bit-time struct on every arch,
//! read off dir.c's i386 compile line, so `_findfirst` on amd64/arm64 wrote `name` at offset 20
//! where every caller reads 36. Both compile cleanly on all three targets.
//!
//! Flags, outside generated bindgen islands:
//!  * `[CRT_TIME_WIDTH]` a declaration of a spec-remapped name whose signature spells a fixed
//!    width (`i64`, `c_long`, `__time64_t`, `*mut c_void`, ...) instead of `time_t`;
//!  * `[CRT_TIME_ALIAS]` `type time_t`/`_finddata_t`/... aliased to a fixed width or a
//!    `32`/`64` variant without a `#[cfg(target_arch ...)]` on it.
//! Baseline EMPTY.

use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::{collections::BTreeSet, sync::LazyLock};

pub struct CrtTimeWidth;

static SOURCES: &[SourceSet] = &[SourceSet::tree(
    "crt_time_spec",
    &["dll/win32/msvcrt"],
    &["spec"],
    &[],
)];

static SPEC_WIN32: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"^@\s+\S+\s+(?P<flags>(?:-\S+\s+)*)(?P<name>\w+)\([^)]*\)\s+(?P<target>\w+)\s*$",
    )
    .unwrap()
});
static FN_DECL: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bfn\s+(?P<name>\w+)\s*\(").unwrap());
static FIXED_WIDTH: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"\b(?:i64|u64|i32|u32|isize|usize|c_long|c_ulong|c_longlong|c_ulonglong|__time32_t|__time64_t|c_void)\b",
    )
    .unwrap()
});
static ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?type\s+(?P<name>time_t|_finddata_t|_finddatai64_t|_wfinddata_t|_wfinddatai64_t)\s*=\s*(?P<rhs>[^;]+);",
    )
    .unwrap()
});

/// Names msvcrt.spec maps to a `..32` export on win32 (and so a `..64` one on win64).
fn remapped(spec: &str) -> BTreeSet<String> {
    spec.lines()
        .filter_map(|l| SPEC_WIN32.captures(l))
        .filter(|m| {
            m["flags"].split_whitespace().any(|f| f == "-arch=win32")
                && m["target"].ends_with("32")
                && m["target"] != m["name"]
        })
        .map(|m| m["name"].to_owned())
        .collect()
}

fn is_generated_island(rel: &str) -> bool {
    let file = rel.rsplit('/').next().unwrap_or(rel);
    file.starts_with("types_") || file.contains("bindgen_")
}

fn strip_comment(line: &str) -> &str {
    line.split_once("//").map_or(line, |(before, _)| before)
}

fn scan(text: &str, names: &BTreeSet<String>) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut hits = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let line = strip_comment(raw);
        if let Some(m) = FN_DECL.captures(line) {
            let name = &m["name"];
            if names.contains(name) {
                // the signature, to its `;` or `{`, across lines
                let mut sig = line[m.get(0).unwrap().start()..].to_owned();
                let mut k = i;
                while !sig.contains(';') && !sig.contains('{') && k + 1 < lines.len() {
                    k += 1;
                    sig.push(' ');
                    sig.push_str(strip_comment(lines[k]));
                }
                let sig = sig.split(['{', ';']).next().unwrap_or("");
                if let Some(w) = FIXED_WIDTH.find(sig) {
                    hits.push((
                        i + 1,
                        format!(
                            "[CRT_TIME_WIDTH] {name} spells `{}`, but msvcrt exports it as _{}32 on i386 and _{}64 elsewhere -- declare it over the island's time_t",
                            w.as_str(),
                            name.trim_start_matches('_'),
                            name.trim_start_matches('_')
                        ),
                    ));
                }
            }
        }
        if let Some(m) = ALIAS.captures(line) {
            let rhs = m["rhs"].trim();
            let width_bound = FIXED_WIDTH.is_match(rhs)
                || rhs.ends_with("32_t")
                || rhs.ends_with("64_t")
                || rhs.contains("32i64")
                || rhs.contains("64i32");
            let cfgd = i > 0
                && strip_comment(lines[i - 1]).contains("cfg(")
                && lines[i - 1].contains("target_arch");
            if width_bound && !cfgd {
                hits.push((
                    i + 1,
                    format!(
                        "[CRT_TIME_ALIAS] {} = {rhs} on every arch, but _USE_32BIT_TIME_T is i386-only -- cfg it per target_arch",
                        &m["name"]
                    ),
                ));
            }
        }
    }
    hits
}

impl Rule for CrtTimeWidth {
    fn name(&self) -> &'static str {
        "scan_crt_time_width"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SOURCES
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut names = BTreeSet::new();
        for file in corpus.sources("crt_time_spec") {
            if file.path.to_string_lossy().ends_with("msvcrt.spec") {
                names.extend(remapped(&file.text));
            }
        }
        if names.is_empty() {
            return Err("dll/win32/msvcrt/msvcrt.spec has no -arch=win32 X(..) X32 lines: the rule cannot judge".into());
        }
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            let rel = file.path.to_string_lossy().replace('\\', "/");
            if rel.contains("/target/") || is_generated_island(&rel) {
                continue;
            }
            for (line, msg) in scan(&file.text, &names) {
                out.push(format!("{rel}:{line}: {msg}"));
            }
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    const SPEC: &str = "@ cdecl -arch=win32 time(ptr) _time32\n@ cdecl -arch=win64 time(ptr) _time64\n@ cdecl -arch=win32 -version=0x600+ mktime(ptr) _mktime32\n@ cdecl _time32(ptr)\n@ cdecl -arch=win32 ??2@YAPAXI@Z(long) operator_new\n";

    #[test]
    fn spec_yields_only_the_32_bit_remaps() {
        assert_eq!(
            remapped(SPEC),
            BTreeSet::from(["mktime".to_owned(), "time".to_owned()])
        );
    }

    #[test]
    fn fixed_width_declarations_are_flagged_and_time_t_is_not() {
        let names = remapped(SPEC);
        let bad = "extern \"C\" {\n    pub fn time(t: *mut i64) -> i64;\n    pub fn time(timer: *mut core::ffi::c_void)\n        -> i64;\n    pub fn mktime(t: *mut tm) -> c_long;\n}\n";
        let hits: Vec<usize> = scan(bad, &names).into_iter().map(|h| h.0).collect();
        assert_eq!(hits, vec![2, 3, 5]);
        let good = "extern \"C\" {\n    pub fn time(t: *mut time_t) -> time_t;\n    pub fn mktime(t: *mut tm) -> time_t;\n    pub fn _time64(t: *mut i64) -> i64; // explicit width: fine\n    // pub fn time(t: *mut i64) -> i64;\n}\n";
        assert!(scan(good, &names).is_empty());
    }

    #[test]
    fn an_unconditional_width_alias_is_flagged_and_a_cfgd_one_is_not() {
        let names = remapped(SPEC);
        let bad = "pub type _finddata_t = _finddata32_t;\npub type time_t = i64;\n";
        assert_eq!(scan(bad, &names).len(), 2);
        let good = "#[cfg(target_arch = \"x86\")]\npub type _finddata_t = _finddata32_t;\n#[cfg(not(target_arch = \"x86\"))]\npub type _finddata_t = _finddata64i32_t;\npub type time_t = __crt_time_t_of_the_island;\n";
        assert!(scan(good, &names).is_empty());
    }

    #[test]
    fn generated_islands_are_skipped() {
        let spec = SourceFile::new("dll/win32/msvcrt/msvcrt.spec".into(), SPEC.into());
        let island = SourceFile::new(
            "sdk/lib/rust/ntkrnl-sys/src/bindgen_i386.rs".into(),
            "pub type time_t = __time64_t;\n".into(),
        );
        let hand = SourceFile::new(
            "sdk/lib/rust/x-rust/src/prelude.rs".into(),
            "extern \"C\" { pub fn time(t: *mut i64) -> i64; }\n".into(),
        );
        let corpus = Corpus::new(PathBuf::from("/repo"), vec![spec, island, hand]);
        assert_eq!(CrtTimeWidth.run(&corpus).unwrap().len(), 1);
    }
}
