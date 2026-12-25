//! Per-crate unsafe surface ratchet: it can only go down.
//!
//! The metric, per `sdk/lib/rust/<crate>`, is **unsafe fns + outermost unsafe blocks outside
//! any unsafe fn**. An unsafe fn counts once, as one contract, and nothing inside it counts
//! again. That is what keeps the number honest under an `unsafe_op_in_unsafe_fn` rollout:
//! the rollout wraps the ops inside unsafe fns in new explicit blocks while removing the
//! implicit fn-wide unsafety, so counting raw blocks would punish exactly the change that
//! makes unsafe code easier to audit. Under this metric that rollout counts zero. Redundant
//! nested blocks (`unsafe { unsafe { .. } }`) do not count either; turning a safe fn with an
//! unsafe block into an `unsafe fn` is net zero; deleting either is progress.
//!
//! Generated bindings do not count: a file with `bindgen` in its name, or bindgen's
//! "automatically generated" banner in its first 400 bytes, is the same test
//! `port-audit --rust` uses to split generated lines from translation. Bindgen's bitfield
//! accessors are `unsafe` by construction, and no lane can burn them down. Counting them
//! turned a crate's first per-arch island into a 13x "growth" (mscms-rust 71 -> 930,
//! 2026-12-17), so the ratchet read a layout change as new unsafe code.
//!
//! Source-only (lexical, no expansion, no cfg evaluation, so every cfg arm counts),
//! for cheapness; `tools/codegen unsafe-census` / `unsafe-lower` are the detailed views.
//! Counts live in `tools/lint-baseline/unsafe_surface_counts.txt` (`crate count` rows):
//! - a crate above its count fails with the delta;
//! - a crate with no row is admitted at whatever it has: the ratchet bites on growth only.
//!   Failing it instead made every DLL-flip lane add a row, and broke any branch that a
//!   new crate landed ahead of (batch 374 bounced on 23 of them, 2026-12-13). Until a row
//!   is recorded the crate is unguarded; `--update-unsafe-counts` records it;
//! - a crate below its count fails too, as does a row whose crate is gone: the difference is
//!   headroom a later regression would spend unseen (sxs-rust sat at 64 against an actual 61
//!   until batch 442). `vibeos-lint --root . --update-unsafe-counts` rewrites the file. A
//!   `--path` run that sees only part of `sdk/lib/rust` undercounts, so it checks growth only.
use crate::{Corpus, Rule, SourceSet};
use std::collections::BTreeMap;
use std::path::Path;
use tree_sitter::Node;

pub const COUNTS: &str = "tools/lint-baseline/unsafe_surface_counts.txt";
static INPUTS: &[SourceSet] = &[
    SourceSet::tree("unsafe_rust", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".git", ".build-tools", "build-*"])
        .with_inputs(),
    SourceSet::tracked("unsafe_counts", &[], &["unsafe_surface_counts.txt"]),
];

pub struct UnsafeSurface;
impl Rule for UnsafeSurface {
    fn name(&self) -> &'static str {
        "scan_unsafe_surface"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut now: BTreeMap<String, usize> = BTreeMap::new();
        let mut dirs: BTreeMap<String, String> = BTreeMap::new();
        for f in c.sources("unsafe_rust") {
            let Some((krate, dir)) = crate_dir(&f.path) else {
                continue;
            };
            dirs.entry(krate.clone()).or_insert(dir);
            *now.entry(krate).or_default() += file_surface(&f.path, &f.text)?;
        }
        let recorded = c
            .sources("unsafe_counts")
            .find(|f| f.path == Path::new(COUNTS))
            .map(|f| parse_counts(&f.text))
            .unwrap_or_default();
        let unrecorded = unrecorded(&now, &recorded);
        if !unrecorded.is_empty() {
            // INFO, not a finding: admitted at their first count (module doc).
            eprintln!(
                "INFO\tscan_unsafe_surface\t{} crate(s) with no row in {COUNTS}, admitted \
                 unguarded until `vibeos-lint --root . --update-unsafe-counts` records them: {}",
                unrecorded.len(),
                unrecorded.join(", ")
            );
        }
        let mut out = verdicts(&now, &recorded, &dirs);
        if sees_every_crate(c.explicit_paths()) {
            out.extend(slack(&now, &recorded));
        }
        Ok(out)
    }
}

/// Whether a run over `paths` (repo-relative; none = the whole repo) reads all of
/// `sdk/lib/rust`, so a low count is real and not a partial reading.
fn sees_every_crate(paths: &[std::path::PathBuf]) -> bool {
    paths.is_empty() || paths.iter().any(|p| Path::new("sdk/lib/rust").starts_with(p))
}

/// Rows recorded above the actual count, a vanished crate's row included.
fn slack(now: &BTreeMap<String, usize>, recorded: &BTreeMap<String, usize>) -> Vec<String> {
    recorded
        .iter()
        .filter_map(|(k, &was)| {
            let n = now.get(k).copied().unwrap_or(0);
            (was > n).then(|| {
                format!(
                    "sdk/lib/rust/{k}: unsafe surface is {n} but {COUNTS} records {was}: {} of \
                     headroom a regression could spend unseen; run `vibeos-lint --root . \
                     --update-unsafe-counts` and commit the file",
                    was - n
                )
            })
        })
        .collect()
}

/// Checked-in bindgen output, by `port-audit --rust`'s test
/// (`vibeos-codegen` `rust_inventory`): a `bindgen` file name, or bindgen's banner in the
/// first 400 bytes.
pub fn is_generated_binding(path: &Path, text: &str) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    let text = crate::after_notice(text);
    let head = &text.as_bytes()[..text.len().min(400)];
    name.contains("bindgen") || head.windows(23).any(|w| w == b"automatically generated")
}

/// One file's contribution to its crate's surface: generated bindings count zero.
fn file_surface(path: &Path, text: &str) -> Result<usize, String> {
    if is_generated_binding(path, text) || !text.contains("unsafe") {
        return Ok(0);
    }
    surface_of(text)
}

/// `.../sdk/lib/rust/<crate>/...` -> `<crate>`, wherever the tree sits (a lint fixture
/// passes an absolute path).
pub fn crate_of(path: &Path) -> Option<String> {
    crate_dir(path).map(|(k, _)| k)
}
/// The crate name and its directory as the path spells it (for the finding).
fn crate_dir(path: &Path) -> Option<(String, String)> {
    let s = path.to_str()?;
    let at = if s.starts_with("sdk/lib/rust/") {
        0
    } else {
        s.find("/sdk/lib/rust/")? + 1
    };
    let rest = &s[at + "sdk/lib/rust/".len()..];
    let (krate, tail) = rest.split_once('/')?;
    if krate.is_empty() || tail.is_empty() {
        return None;
    }
    Some((
        krate.to_owned(),
        s[..at + "sdk/lib/rust/".len() + krate.len()].to_owned(),
    ))
}

pub fn parse_counts(text: &str) -> BTreeMap<String, usize> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (k, v) = l.split_once(char::is_whitespace)?;
            Some((k.to_owned(), v.trim().parse().ok()?))
        })
        .collect()
}

pub fn render_counts(now: &BTreeMap<String, usize>) -> String {
    let mut out = String::from(
        "# scan_unsafe_surface: per-crate unsafe fns + outermost unsafe blocks outside unsafe\n\
         # fns (tools/vibeos-lint/src/rules/unsafe_surface.rs). It may only go down; rewrite\n\
         # with `vibeos-lint --root . --update-unsafe-counts` after a burn-down.\n",
    );
    for (k, v) in now {
        if *v > 0 {
            out.push_str(&format!("{k} {v}\n"));
        }
    }
    out
}

/// The counts on disk, walked with the rule's own pruning; for `--update-unsafe-counts`.
pub fn current_counts(root: &Path) -> Result<BTreeMap<String, usize>, String> {
    fn visit(root: &Path, dir: &Path, out: &mut BTreeMap<String, usize>) -> Result<(), String> {
        for e in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().map_err(|e| e.to_string())?.is_dir() {
                if !matches!(name.as_str(), "target" | ".git" | ".build-tools")
                    && !name.starts_with("build-")
                {
                    visit(root, &p, out)?;
                }
            } else if name.ends_with(".rs") {
                let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
                let Some(krate) = crate_of(rel) else { continue };
                let text =
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                *out.entry(krate).or_default() += file_surface(rel, &text)?;
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    visit(root, &root.join("sdk/lib/rust"), &mut out)?;
    Ok(out)
}

fn verdicts(
    now: &BTreeMap<String, usize>,
    recorded: &BTreeMap<String, usize>,
    dirs: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (k, &n) in now {
        let dir = dirs
            .get(k)
            .cloned()
            .unwrap_or_else(|| format!("sdk/lib/rust/{k}"));
        match recorded.get(k) {
            Some(&was) if n > was => out.push(format!(
                "{dir}: unsafe surface grew {was} -> {n} (+{}): unsafe fns + \
                 outermost unsafe blocks outside unsafe fns may only go down; remove the new \
                 unsafe, or make it a safe wrapper",
                n - was
            )),
            // No row: admitted at its first count (module doc).
            _ => {}
        }
    }
    out
}

/// Crates with unsafe surface and no recorded row: `name count`, for the INFO line.
fn unrecorded(now: &BTreeMap<String, usize>, recorded: &BTreeMap<String, usize>) -> Vec<String> {
    now.iter()
        .filter(|(k, &n)| n > 0 && !recorded.contains_key(*k))
        .map(|(k, n)| format!("{k} {n}"))
        .collect()
}

/// The tree-sitter reading of the metric, ~30x slower than `surface_of` over the whole
/// tree (114 s vs 3.9 s): the test oracle. They agree on 669 of 690 crates; in the rest the
/// lexical count is higher (+0.08%) because tree-sitter leaves macro ARGUMENTS as token
/// trees, so it misses real code like `assert_eq!(unsafe { f() }, 0)`.
pub fn surface_tree(text: &str) -> Result<usize, String> {
    let tree = crate::syntax::parse(text)?;
    let mut n = 0;
    walk(tree.root_node(), text, false, &mut n);
    Ok(n)
}

/// Unsafe fns + outermost unsafe blocks outside any unsafe fn, in one file. Lexical, over
/// `blank_rust` (comments, strings and chars blanked): a stack of `{` frames, each unsafe
/// or not. A fn body opens a frame that is unsafe iff the fn is (a nested fn does not
/// inherit); `unsafe {` opens an unsafe frame and counts only outside one; every other
/// `{` inherits (closures, loops, impls). `macro_rules!` bodies are skipped, as are fn
/// pointer types (`fn(`) and bodiless signatures (`;`).
pub fn surface_of(text: &str) -> Result<usize, String> {
    let blank = crate::twins::blank_rust(text);
    let b = blank.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let skip_ws = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    let ident_at = |i: usize| -> (usize, usize) {
        let mut j = i;
        while j < b.len() && word(b[j]) {
            j += 1;
        }
        (i, j)
    };
    let mut stack: Vec<bool> = Vec::new();
    // What the next `{` opens: Some(flag) when a fn body or an unsafe block is pending.
    let mut pending: Option<bool> = None;
    // Modifiers seen since the last item boundary: `unsafe` before `fn`.
    let mut unsafe_mod = false;
    let mut count = 0usize;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if word(c) && (i == 0 || !word(b[i - 1])) {
            let (s, e) = ident_at(i);
            let w = &blank[s..e];
            match w {
                "macro_rules" => {
                    // macro_rules! name { ... } / ( ... ); : skip the body.
                    let mut j = skip_ws(e);
                    if b.get(j) == Some(&b'!') {
                        j = skip_ws(j + 1);
                        let (_, ne) = ident_at(j);
                        j = skip_ws(ne);
                        if let Some(&open) = b.get(j) {
                            let close = match open {
                                b'{' => b'}',
                                b'(' => b')',
                                b'[' => b']',
                                _ => 0,
                            };
                            if close != 0 {
                                let mut depth = 0i32;
                                while j < b.len() {
                                    if b[j] == open {
                                        depth += 1;
                                    } else if b[j] == close {
                                        depth -= 1;
                                        if depth == 0 {
                                            break;
                                        }
                                    }
                                    j += 1;
                                }
                                i = j + 1;
                                continue;
                            }
                        }
                    }
                }
                "unsafe" => {
                    let j = skip_ws(e);
                    if b.get(j) == Some(&b'{') {
                        if !stack.last().copied().unwrap_or(false) {
                            count += 1;
                        }
                        pending = Some(true);
                    } else {
                        unsafe_mod = true;
                    }
                }
                "fn" => {
                    let j = skip_ws(e);
                    let is_item = b
                        .get(j)
                        .is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_');
                    if is_item {
                        // Find the body `{` or a `;` at bracket depth 0.
                        let mut depth = 0i32;
                        let mut k = j;
                        let mut body = false;
                        while k < b.len() {
                            match b[k] {
                                b'(' | b'[' => depth += 1,
                                b')' | b']' => depth -= 1,
                                b'{' if depth == 0 => {
                                    body = true;
                                    break;
                                }
                                b';' if depth == 0 => break,
                                _ => {}
                            }
                            k += 1;
                        }
                        if body {
                            if unsafe_mod {
                                count += 1;
                            }
                            pending = Some(unsafe_mod);
                            unsafe_mod = false;
                            i = k; // the `{` itself is handled below
                            continue;
                        }
                    }
                    unsafe_mod = false;
                }
                // Modifiers that may sit between `unsafe` and `fn`.
                "extern" | "const" | "async" | "pub" | "crate" | "default" => {}
                _ => unsafe_mod = false,
            }
            i = e;
            continue;
        }
        match c {
            b'{' => {
                let inherit = stack.last().copied().unwrap_or(false);
                stack.push(pending.take().unwrap_or(inherit));
                unsafe_mod = false;
            }
            b'}' => {
                stack.pop();
                unsafe_mod = false;
            }
            b';' => unsafe_mod = false,
            _ => {}
        }
        i += 1;
    }
    Ok(count)
}

fn is_unsafe_fn(n: Node) -> bool {
    let mut c = n.walk();
    let found = n.children(&mut c).any(|m| {
        m.kind() == "function_modifiers" && {
            let mut d = m.walk();
            let has = m.children(&mut d).any(|x| x.kind() == "unsafe");
            has
        }
    });
    found
}

fn walk(n: Node, src: &str, in_unsafe: bool, count: &mut usize) {
    let inside = match n.kind() {
        // Unexpanded macro bodies and definitions: no structure to trust.
        "token_tree" | "macro_definition" | "line_comment" | "block_comment" => return,
        // A nested fn item does not inherit the enclosing unsafe context; a closure does.
        "function_item" => {
            if is_unsafe_fn(n) {
                *count += 1;
                true
            } else {
                false
            }
        }
        "unsafe_block" => {
            if !in_unsafe {
                *count += 1;
            }
            true
        }
        _ => in_unsafe,
    };
    let mut c = n.walk();
    for x in n.children(&mut c) {
        walk(x, src, inside, count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_metric_counts_contracts_and_outermost_blocks_only() {
        let src = "unsafe fn a(p: *const u8) -> u8 { *p }\n\
                   fn b(p: *const u8) -> u8 { unsafe { *p } + unsafe { *p } }\n\
                   fn c(p: *const u8) -> u8 { unsafe { unsafe { *p } } }\n\
                   unsafe extern \"system\" fn d() { fn inner(p: *const u8) -> u8 { unsafe { *p } } }\n\
                   fn e() { let f = || unsafe { 1 }; }\n\
                   macro_rules! m { () => { unsafe { 1 } } }\n";
        // a:1, b:2, c:1, d:1 + inner's block (a nested fn does not inherit):1, e:1, macro:0
        assert_eq!(surface_of(src).unwrap(), 7);
        assert_eq!(surface_tree(src).unwrap(), 7);
    }

    #[test]
    fn generated_bindings_do_not_count() {
        let accessor = "impl S { pub unsafe fn set_a(&mut self, v: u32) { unsafe { self.b.set(0, 1, v as u64) } } }\n";
        let banner = format!("/* automatically generated by rust-bindgen 0.73.2 */\n{accessor}");
        let p = Path::new("sdk/lib/rust/mscms-rust/src/types_i386.rs");
        assert_eq!(file_surface(p, &banner).unwrap(), 0);
        let named = Path::new("sdk/lib/rust/hal-rust/src/hal_bindgen_x86.rs");
        assert_eq!(file_surface(named, accessor).unwrap(), 0);
        // Hand-written code with the same shape still counts, and so does a banner
        // that sits past bindgen's position at the top of the file.
        assert_eq!(file_surface(p, accessor).unwrap(), 1);
        let late = format!("{}// automatically generated\n{accessor}", "/".repeat(400));
        assert_eq!(file_surface(p, &late).unwrap(), 1);
    }

    #[test]
    fn an_unsafe_op_in_unsafe_fn_rollout_is_free() {
        let before = "unsafe fn a(p: *const u8, q: *const u8) -> u8 { *p + *q }\n";
        let after = "unsafe fn a(p: *const u8, q: *const u8) -> u8 {\n    \
                     unsafe { *p } + unsafe { *q }\n}\n";
        assert_eq!(surface_of(before).unwrap(), surface_of(after).unwrap());
        assert_eq!(surface_tree(before).unwrap(), surface_tree(after).unwrap());
    }

    #[test]
    fn a_row_above_the_actual_count_fails_when_the_whole_tree_was_read() {
        let now: BTreeMap<String, usize> =
            [("a-rust".to_owned(), 5), ("b-rust".to_owned(), 3)].into();
        let recorded = parse_counts("a-rust 5\nb-rust 9\ngone-rust 2\nzero-rust 0\n");
        let v = slack(&now, &recorded);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v[0].contains("b-rust: unsafe surface is 3 but"), "{v:?}");
        assert!(v[1].contains("gone-rust: unsafe surface is 0 but"), "{v:?}");
        // Re-recording clears it.
        assert!(slack(&now, &parse_counts(&render_counts(&now))).is_empty());

        let paths = |p: &[&str]| p.iter().map(std::path::PathBuf::from).collect::<Vec<_>>();
        assert!(sees_every_crate(&[]));
        assert!(sees_every_crate(&paths(&[""])));
        assert!(sees_every_crate(&paths(&["tools", "sdk/lib/rust"])));
        assert!(!sees_every_crate(&paths(&["sdk/lib/rust/a-rust"])));
        assert!(!sees_every_crate(&paths(&["tools"])));
    }

    #[test]
    fn growth_fails_and_a_missing_row_passes() {
        let now: BTreeMap<String, usize> =
            [("a-rust", 5), ("b-rust", 3), ("c-rust", 2), ("d-rust", 0)]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect();
        let recorded = parse_counts("# header\na-rust 4\nb-rust 9\n");
        let v = verdicts(&now, &recorded, &BTreeMap::new());
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(v[0].contains("a-rust: unsafe surface grew 4 -> 5 (+1)"));
        assert_eq!(unrecorded(&now, &recorded), ["c-rust 2"]);
        assert_eq!(parse_counts(&render_counts(&now)), {
            let mut m = now.clone();
            m.remove("d-rust");
            m
        });
    }

    #[test]
    fn crates_are_the_first_directory_under_sdk_lib_rust() {
        assert_eq!(
            crate_of(Path::new("sdk/lib/rust/kernel32-rust/src/file/find.rs")).as_deref(),
            Some("kernel32-rust")
        );
        assert_eq!(crate_of(Path::new("sdk/lib/rust/README.rs")), None);
        assert_eq!(crate_of(Path::new("tools/x.rs")), None);
        assert_eq!(
            crate_dir(Path::new("/tmp/f/sdk/lib/rust/w-rust/src/lib.rs")),
            Some(("w-rust".into(), "/tmp/f/sdk/lib/rust/w-rust".into()))
        );
    }

    /// The lexical counter agrees with the tree-sitter oracle on real translated code.
    #[test]
    fn the_lexical_count_matches_tree_sitter_on_real_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/lib/rust");
        let mut checked = 0;
        for rel in [
            "kernel32-rust/src/file/find.rs",
            "conutils-rust/src/conutils/stream.rs",
            "rtl-except/src/amd64/dynfntbl.rs",
            "pnpmgr-rust/src/devaction.rs",
            "uxtheme-rust/src/uxtheme/draw.rs",
            "i8042prt-rust/src/i8042prt_h.rs",
        ] {
            let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
                continue;
            };
            assert_eq!(
                surface_of(&text).unwrap(),
                surface_tree(&text).unwrap(),
                "{rel}"
            );
            checked += 1;
        }
        assert!(checked >= 4, "only {checked} sample files found");
    }
}
