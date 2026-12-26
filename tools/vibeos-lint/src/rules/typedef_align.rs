//! An alignment that the C writes on a typedef, and that the Rust type has lost.
//!
//! `typedef __ALIGNED(16) struct _FOO {...} FOO;` aligns the NAME `FOO`; clang leaves the record
//! `_FOO` as its fields have it. bindgen translates the record, so the island's `_FOO`, and its
//! alias `FOO`, start wherever they like. EX_PUSH_LOCK_WAIT_BLOCK is one: a push lock keeps
//! flags in the low four bits of the block's address, and a block at an address ending in 8
//! reads as another state, which is a hang. (Alignment written on the struct or on a field
//! survives bindgen.)
//!
//! The rule reads the headers' text, because an island has no C beside it to ask, and the three
//! generators of ntdll-sys, winlogon-sys and winsrv-sys no longer run (they take their flags
//! from C files that are gone). On 2026-12-25 clang was asked once for `_Alignof` of the names
//! in every -sys island that has a shell generator, and named no typedef that this misses.
//! `scan_struct_vs_clang` asks clang for the hand-written types. Neither sees an alignment
//! written on a VARIABLE, as rtl's `__ALIGNED(16) RTLP_SRWLOCK_WAITBLOCK` has it.
//!
//! A finding is about objects: `repr(align(16))` on the island's type is not the cure, since
//! the C type keeps its size (88 bytes) and Rust would round it up. Declare the object in a
//! wrapper, as ex-rust's `AlignedPlWaitBlock` does, then take the finding into the baseline.
//! Why each entry of tools/lint-baseline/scan_typedef_align.txt may stay, as of 2026-12-25:
//! - `_EX_PUSH_LOCK_WAIT_BLOCK`: every object is an `AlignedPlWaitBlock` (ex-rust, three places).
//!   Not for good: extypes.h is to align the struct itself, and these go with the bindings
//!   generated after that.
//! - `_SETJMP_FLOAT128`, `_JUMP_BUFFER`: only setjmp-rt touches one with `movdqa`, by an aligned
//!   type of its own; windowscodecs' shim puts its buffer at an aligned address on the stack,
//!   and no setjmp reads ftp's six any more.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub struct TypedefAlign;

static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap());
/// The alignment, if it is a number, and the tag.
static ASKED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\btypedef\s+(?:__declspec\s*\(\s*align\s*\(\s*(\d+)\s*\)\s*\)|__attribute__\s*\(\(\s*(?:__)?aligned(?:__)?\s*\(\s*(\d+)\s*\)\s*\)\)|\w*ALIGN\w*\s*(?:\(\s*(\w+)\s*\))?)\s*(?:struct|union)\s+(\w+)",
    )
    .unwrap()
});
static ALIGN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\balign\((\d+)\)").unwrap());

/// Each tag whose typedef a header aligns, with the number it writes.
fn asked(text: &str) -> Vec<(String, Option<u32>)> {
    if !text.contains("typedef") || !(text.contains("ALIGN") || text.contains("align")) {
        return Vec::new();
    }
    ASKED
        .captures_iter(&COMMENT.replace_all(text, " "))
        .map(|c| {
            let n = c.get(1).or(c.get(2)).or(c.get(3)).and_then(|n| n.as_str().parse().ok());
            (c[4].to_owned(), n)
        })
        .collect()
}

/// The attributes of each definition of `name` in `text`.
fn definitions(text: &str, name: &str) -> Vec<String> {
    let item = crate::regexes::cached(&format!(
        r"((?:#\[[^\n]*\]\s*)*)pub(?:\([^)]*\))? (?:struct|union) {}\b",
        regex::escape(name)
    ))
    .expect("a type's name in a pattern");
    item.captures_iter(text).map(|c| c[1].to_owned()).collect()
}

impl Rule for TypedefAlign {
    fn name(&self) -> &'static str {
        "scan_typedef_align"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[SourceSet::tree("typedef-align-h", &[""], &["h"], &[])
            .with_pruning(&["target", ".*", "build-*", "output-*", "vendor"])];
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut tags = BTreeMap::<String, (Option<u32>, String)>::new();
        for h in c.sources("typedef-align-h").filter(|f| !f.path.starts_with("vendor")) {
            for (tag, n) in asked(&h.text) {
                let e = tags.entry(tag).or_insert((n, h.path.display().to_string()));
                if n > e.0 && e.0.is_some() {
                    *e = (n, h.path.display().to_string());
                }
            }
        }
        let mut out = Vec::new();
        for f in c.rust_files() {
            for (tag, (n, header)) in &tags {
                if !f.text.contains(tag.as_str()) {
                    continue;
                }
                for attributes in definitions(&f.text, tag) {
                    let has = ALIGN.captures(&attributes).and_then(|a| a[1].parse::<u32>().ok());
                    let why = match (n, has) {
                        (Some(n), Some(has)) if has >= *n => continue,
                        (Some(n), _) => format!("the C aligns its typedef to {n}"),
                        (None, _) => "the C aligns its typedef by a macro that names no number; check it by hand".into(),
                    };
                    let has = has.map_or("no align".into(), |a| format!("align({a})"));
                    out.push(format!("{}: typedef-align {tag}: {why} ({header}), the Rust type has {has}: an object of it needs an aligned wrapper", f.path.display()));
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;

    fn rows(header: &str, rust: &str) -> Vec<String> {
        let c = Corpus::new(
            "/repo".into(),
            vec![
                SourceFile::new("sdk/include/x.h".into(), header.into()),
                SourceFile::new("sdk/lib/rust/x-sys/src/bindgen_i386.rs".into(), rust.into()),
            ],
        );
        TypedefAlign.run(&c).unwrap()
    }
    const RUST: &str = "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct _W {\n    pub n: *mut _W,\n}\npub type W = _W;\n";

    #[test]
    fn an_island_type_without_its_typedefs_alignment_is_found() {
        for c in ["__ALIGNED(16)", "DECLSPEC_ALIGN( 16 )", "__declspec(align(16))", "__attribute__((aligned(16)))"] {
            assert_eq!(
                rows(&format!("typedef {c} struct _W\n{{ void *n; }} W;"), RUST),
                ["sdk/lib/rust/x-sys/src/bindgen_i386.rs: typedef-align _W: the C aligns its typedef to 16 (sdk/include/x.h), the Rust type has no align: an object of it needs an aligned wrapper"],
                "{c}"
            );
        }
        // Too little, and enough: as bindgen writes it, or by hand.
        let c = "typedef __ALIGNED(16) struct _W { void *n; } W;";
        assert!(rows(c, &RUST.replace("#[repr(C)]", "#[repr(C)]\n#[repr(align(8))]"))[0].contains("the Rust type has align(8):"));
        assert!(rows(c, &RUST.replace("#[repr(C)]", "#[repr(C)]\n#[repr(align(16))]")).is_empty());
        assert!(rows(c, &RUST.replace("repr(C)", "repr(C, align(64))")).is_empty());
        // Cannot be judged, so said.
        assert_eq!(rows("typedef CACHEALIGN struct _W { void *n; } W;", RUST).len(), 1);
        assert_eq!(rows("typedef __ALIGNED(LINE) struct _W { void *n; } W;", RUST).len(), 1);
    }

    #[test]
    fn what_bindgen_keeps_and_other_types_are_left_alone() {
        for c in [
            "typedef struct __ALIGNED(16) _W { void *n; } W;",
            "typedef struct _W { __ALIGNED(16) void *n; } W;",
            "// typedef __ALIGNED(16) struct _W { void *n; } W;",
            "/* typedef __ALIGNED(16)\n struct _W */ typedef struct _W { void *n; } W;",
            "typedef __ALIGNED(16) struct _WIDE { void *n; } WIDE;",
            "typedef DD_GETHEAPALIGNMENTDATA *PDD;",
        ] {
            assert!(rows(c, RUST).is_empty(), "{c}");
        }
        let longer = RUST.replace("_W", "_WIDE");
        assert!(rows("typedef __ALIGNED(16) struct _W { void *n; } W;", &longer).is_empty());
    }
}
