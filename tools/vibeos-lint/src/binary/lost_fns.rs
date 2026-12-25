//! On-demand audit: functions a cohab-flipped C TU defines that its Rust crate never names.
//!
//! A flip comments a `.c` out of CMake (`# x.c  # replaced by Rust (…)`) and lets the Rust
//! crate's `#[no_mangle]` symbols take over. Nothing checks that every function the C
//! defined came across: a static helper whose only caller was also dropped, or a command
//! table the translation trimmed, leaves no link error behind. This lists, per flipped TU,
//! the C definitions whose names appear nowhere in the owning crate's Rust.
//!
//! The C is read PREPROCESSED, with the flags `sign_compare::Flipped` borrows from the
//! nearest live TU: the unpreprocessed prototype (parked at `refs/wip/lost-fn-census`)
//! counted code under `#if 0`, `#ifdef NT4_INTERNAL_COMMANDS` and `DLL_EXPORT_VERSION >=
//! 0x600` as live, and every hit checked by hand was compiled out in the C too. Only the
//! lines the TU itself contributes are kept (clang's `# N "file"` markers), so headers'
//! inline functions are not the TU's.
//!
//! A name counts as present if it appears in any non-comment line of the crate's `.rs`
//! files other than bindgen islands, which declare the C prototypes and would make every
//! function look present; or if ANY crate defines `fn <name>`, because a DLL's cell links
//! several crates and an export can live in a sibling (user32's SetCoalescableTimer is in
//! user32_optional_vista-rust, not the user32-rust its marker names). A REVIEW list, not a gate: a helper the translation inlined into
//! its one caller is listed and is fine. Run all three arches, since `#ifdef _M_AMD64`
//! moves which definitions exist.
//!
//! ```text
//! ./vibeos-cli lint --arch amd64 --rules scan_lost_functions
//! ```
use super::sign_compare::{foreign_arch, Flipped, Reduce, AREAS};
use super::{BinaryContext, CheckOutput};
use crate::twins;
use rayon::prelude::*;
use regex::Regex;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

fn marker() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"#\s*(\S+\.c)\b.{0,12}replaced by Rust(.*)").unwrap())
}
fn crate_name() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b([a-z0-9_]+(?:-[a-z0-9_]+)*-rust)\b").unwrap())
}
fn line_marker() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"^# \d+ "((?:[^"\\]|\\.)*)""#).unwrap())
}

/// A flipped TU and the crate its marker names (None: the marker names no `*-rust` crate).
struct Flip {
    c: PathBuf,
    krate: Option<String>,
}

fn walk_cmake(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut ents: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    ents.sort();
    for p in ents {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
        if p.is_dir() && !p.is_symlink() {
            if !name.is_some_and(|n| n.starts_with('.') || n == "target") {
                walk_cmake(&p, out);
            }
        } else if name.as_deref() == Some("CMakeLists.txt") {
            out.push(p);
        }
    }
}

/// The flips a CMakeLists records, one per marker line.
pub(crate) fn flips_in(dir: &Path, text: &str) -> Vec<(PathBuf, Option<String>)> {
    text.lines()
        .filter_map(|l| marker().captures(l))
        .map(|c| {
            let krate = crate_name().captures(&c[2]).map(|k| k[1].to_string());
            (dir.join(&c[1]), krate)
        })
        .collect()
}

/// The names `-E` output defines in the TU's own lines (not its headers').
pub(crate) fn own_definitions(pre: &str, tu: &str) -> Vec<String> {
    let mut own = String::new();
    let mut mine = false;
    for line in pre.lines() {
        if let Some(c) = line_marker().captures(line) {
            mine = c[1].replace("\\\\", "\\") == tu;
            own.push('\n');
            continue;
        }
        if mine {
            own.push_str(line);
        }
        own.push('\n');
    }
    twins::defined_names(&twins::blank_c(&own))
}

/// Every word the crate's Rust uses outside comments and bindgen islands (`ident`), or with
/// `ident` = `fn (\w+)`'s group 1, every function the tree under `dir` defines.
fn crate_words(dir: &Path) -> HashSet<String> {
    words_under(dir, &Regex::new(r"[A-Za-z_]\w*").unwrap())
}

fn words_under(dir: &Path, ident: &Regex) -> HashSet<String> {
    fn go(dir: &Path, words: &mut HashSet<String>, ident: &Regex) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for p in rd.flatten().map(|e| e.path()) {
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    go(&p, words, ident);
                }
                continue;
            }
            if p.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&p) else { continue };
            if text.contains("automatically generated by rust-bindgen") {
                continue;
            }
            for line in text.lines() {
                let code = line.split("//").next().unwrap_or("");
                words.extend(ident.captures_iter(code).map(|c| {
                    c.get(1).unwrap_or_else(|| c.get(0).unwrap()).as_str().to_string()
                }));
            }
        }
    }
    let mut words = HashSet::new();
    go(dir, &mut words, ident);
    words
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let flipped = Flipped::load(ctx)?;
    let mut cmakes = Vec::new();
    for area in AREAS {
        walk_cmake(&ctx.root.join(area), &mut cmakes);
    }
    let mut flips: BTreeMap<PathBuf, Flip> = BTreeMap::new();
    for cm in &cmakes {
        let Ok(text) = fs::read_to_string(cm) else { continue };
        let dir = cm.parent().unwrap_or(&ctx.root);
        for (c, krate) in flips_in(dir, &text) {
            let rel = c.strip_prefix(&ctx.root).unwrap_or(&c).to_path_buf();
            if !c.exists() || flipped.live.contains(&c) || foreign_arch(&ctx.arch, &rel) {
                continue;
            }
            flips.entry(c.clone()).or_insert(Flip { c, krate });
        }
    }
    // One word set per crate, shared by its TUs.
    let rust = ctx.root.join("sdk/lib/rust");
    let crates: BTreeMap<String, HashSet<String>> = flips
        .values()
        .filter_map(|f| f.krate.clone())
        .collect::<HashSet<_>>()
        .into_par_iter()
        .map(|k| {
            let words = crate_words(&rust.join(&k));
            (k, words)
        })
        .collect();
    let defined = words_under(&rust, &Regex::new(r"\bfn\s+([A-Za-z_]\w*)").unwrap());
    const TAIL: &[&str] = &["-E", "-Wno-everything", "-ferror-limit=0"];
    // The cache keeps only the TU's own definitions, so it is keyed by the code that
    // derives them.
    let reduce = Reduce {
        identity: crate::binary::rule_identity(&[
            ("binary/lost_fns.rs", include_bytes!("lost_fns.rs")),
            ("twins.rs", include_bytes!("../twins.rs")),
        ]),
        f: |pre, tu| serde_json::json!(own_definitions(pre, &tu.display().to_string())),
    };
    let rows: Vec<_> = flips
        .values()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|f| {
            let rel = f.c.strip_prefix(&ctx.root).unwrap_or(&f.c).display().to_string();
            let Some(words) = f.krate.as_ref().and_then(|k| crates.get(k)) else {
                return Ok((rel, None, 0, Vec::new(), 0));
            };
            let (defs, _, errs) = flipped.clang(ctx, &f.c, TAIL, &reduce)?;
            let defs: Vec<String> = serde_json::from_value(defs).map_err(|e| e.to_string())?;
            let lost: Vec<String> = defs
                .iter()
                .filter(|n| !words.contains(*n) && !defined.contains(*n))
                .cloned()
                .collect();
            Ok((rel, f.krate.clone(), defs.len(), lost, errs))
        })
        .collect::<Result<_, String>>()?;
    let mut stdout = String::new();
    let (mut n_lost, mut n_tus, mut unmapped, mut partial) = (0, 0, 0, 0);
    for (rel, krate, n, lost, errs) in &rows {
        let Some(krate) = krate else {
            unmapped += 1;
            continue;
        };
        if *errs > 0 {
            partial += 1;
            stdout.push_str(&format!("#ERR {errs} {rel}\n"));
        }
        if !lost.is_empty() {
            n_tus += 1;
            n_lost += lost.len();
            stdout.push_str(&format!(
                "{rel}: {krate}: {} of {n} definitions unnamed: {}\n",
                lost.len(),
                lost.join(", ")
            ));
        }
    }
    stdout.push_str(&format!(
        "# {}: {} flipped .c ({unmapped} name no *-rust crate, {partial} partly parsed); \
         {n_lost} definitions in {n_tus} TUs unnamed by their crate (review list, not a gate)\n",
        ctx.arch,
        rows.len(),
    ));
    Ok(CheckOutput::new(stdout, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flips_take_the_crate_wherever_the_marker_names_it() {
        let text = "list(APPEND SOURCE\n\
            # a.c  # replaced by Rust (sdk/lib/rust/foo-rust/src/a.rs)\n\
            # b.c — replaced by Rust (user32-rust/src/windows/b.rs); cohab via lib\n\
            # sub/c.c — replaced by Rust implementation\n\
            real.c)\n";
        let got = flips_in(Path::new("/r/dll/x"), text);
        assert_eq!(
            got,
            vec![
                (PathBuf::from("/r/dll/x/a.c"), Some("foo-rust".into())),
                (PathBuf::from("/r/dll/x/b.c"), Some("user32-rust".into())),
                (PathBuf::from("/r/dll/x/sub/c.c"), None),
            ]
        );
    }

    #[test]
    fn only_the_tus_own_live_lines_define() {
        // what `clang -E` leaves: a header's inline, the TU's live function, and nothing
        // of the `#if 0` block (the preprocessor dropped it before we see it)
        let pre = "# 1 \"/r/x.c\"\n\
            # 1 \"/r/inc/h.h\" 1\n\
            static int HeaderInline(void) { return 1; }\n\
            # 3 \"/r/x.c\" 2\n\
            int __attribute__((__stdcall__)) Live(int a)\n{\n  return HeaderInline() + a;\n}\n\
            static void Helper(void) { }\n";
        assert_eq!(own_definitions(pre, "/r/x.c"), vec!["Live", "Helper"]);
    }
}
