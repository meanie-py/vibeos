//! An integer literal labelled with a constant's name (`= 0x4D014; // IOCTL_SCSI_EXECUTE_IN`,
//! `f(a, 0 /* SRB_SIMPLE_TAG_REQUEST */)`) whose value is not what that name is in the module's
//! own C.
//!
//! Translated Rust writes this shape when it lowers a C constant to a literal and keeps the name
//! as a comment. On famous code the model RECALLS the value instead of reading it, and the
//! comment then certifies a wrong number to every reader: cdrom-rust's autorun sent
//! IOCTL_SCSI_EXECUTE_IN as 0x4D014 (it is 0x1B0011), SRB_SIMPLE_TAG_REQUEST as 0 (0x20) and
//! CDROM_TEST_UNIT_READY_TIMEOUT as 10 (0x14); usbhub3 had WdfExecutionLevelPassive = 1 (2).
//! None of the constant seals see it: the name is in a comment, not in code.
//!
//! The authority is the module's C, asked through scan_const_vs_clang's probe (the C twin's own
//! compile command from THIS worktree's build-<arch>/compile_commands.json, every built arch).
//! The comparison is modulo 32 and 64 bits (`-1` labels a `0xFFFFFFFF` constant correctly).
//! Literal sites are found in every non-generated `.rs` of a crate with a C twin. A name the C
//! does not declare (prose, a Rust-only name) or cannot make an integer of is only counted.
//! A literal that matches on some arches but not others is a finding too: it is the
//! collapsed-arch-`#if` class unless the line is itself arch-gated, which the baseline records.
use crate::rules::const_vs_clang::{self as cvc, ArchProbe, CompileDbs, Outcome};
use crate::{Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub struct CommentNamedLiterals;

/// `<delim> <int literal> [as T]* [;,)\]]* // NAME` at end of line, where delim is `=`, `(`,
/// `,`, `:`, `[`, `=>` or `return`.
static TRAILING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:^|[=(,:\[]|=>|\breturn)\s*",
        r"(?P<lit>-?\s*(?:0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9][0-9_]*)(?:[iu](?:8|16|32|64|128|size))?)",
        r"\s*(?:as\s+[\w:]+\s*)*[;,)\]]*\s*//\s*(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*$",
    ))
    .unwrap()
});
/// `<int literal> [as T]* /* NAME */` anywhere on the line.
static INLINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:^|[=(,:\[]|=>|\breturn)\s*",
        r"(?P<lit>-?\s*(?:0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9][0-9_]*)(?:[iu](?:8|16|32|64|128|size))?)",
        r"\s*(?:as\s+[\w:]+\s*)*/\*\s*(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*\*/",
    ))
    .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"nolint:\s*comment-literal\b").unwrap());

#[derive(Clone, Debug)]
struct Site {
    file: PathBuf,
    line: usize,
    lit: String,
    value: i128,
    name: String,
}

/// A label worth asking clang about: has an uppercase letter and is not a bare word of prose.
fn constant_like(name: &str) -> bool {
    name.len() >= 3
        && name.chars().any(|c| c.is_ascii_uppercase())
        && (name.contains('_') || name.chars().filter(|c| c.is_ascii_uppercase()).count() >= 2)
}

fn parse_lit(raw: &str) -> Option<i128> {
    let s: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    match s.strip_prefix('-') {
        Some(b) => Some(-cvc::parse_int_literal(b).ok()?.0),
        None => Some(cvc::parse_int_literal(&s).ok()?.0),
    }
}

fn sites_in(rel: &Path, text: &str) -> Vec<Site> {
    let generated = cvc::generated_lines(text);
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if generated.get(i).copied().unwrap_or(false) || NOLINT.is_match(line) {
            continue;
        }
        let code = line.trim_start();
        if code.starts_with("//") || code.starts_with("/*") || code.starts_with('*') {
            continue;
        }
        for re in [&*TRAILING, &*INLINE] {
            for m in re.captures_iter(line) {
                let name = m["name"].to_owned();
                if !constant_like(&name) {
                    continue;
                }
                let Some(value) = parse_lit(&m["lit"]) else {
                    continue;
                };
                out.push(Site {
                    file: rel.to_path_buf(),
                    line: i + 1,
                    lit: m["lit"].split_whitespace().collect(),
                    value,
                    name,
                });
            }
        }
    }
    out
}

struct CrateUnit {
    krate: String,
    sites: Vec<Site>,
    tus: Vec<PathBuf>,
    unicode: bool,
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn is_generated_file(name: &str, text: &str) -> bool {
    name.starts_with("types_")
        || name.contains("bindgen_")
        || name.starts_with("island_")
        || crate::after_notice(text).lines().take(3).any(|l| {
            l.contains("automatically generated by rust-bindgen") || l.contains("@generated")
        })
}

fn crate_units(root: &Path, metas: &[(PathBuf, &str)]) -> Result<Vec<CrateUnit>, String> {
    let flips = cvc::flipped_tus(metas, root);
    let rust = root.join("sdk/lib/rust");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&rust)
        .map_err(|e| format!("{}: {e}", rust.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("src/lib.rs").is_file() && p.join("Cargo.toml").is_file())
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy();
            !n.ends_with("-sys") && !n.ends_with("-cargo")
        })
        .collect();
    dirs.sort();
    Ok(dirs
        .par_iter()
        .filter_map(|dir| {
            let krate = dir.file_name().unwrap().to_string_lossy().into_owned();
            let src = dir.join("src");
            let mut files = Vec::new();
            rs_files(&src, &mut files);
            let mut sites = Vec::new();
            for f in files {
                let name = f.file_name().unwrap().to_string_lossy().into_owned();
                let Ok(text) = std::fs::read_to_string(&f) else {
                    continue;
                };
                if is_generated_file(&name, &text) || !(text.contains("//") || text.contains("/*"))
                {
                    continue;
                }
                sites.extend(sites_in(f.strip_prefix(root).unwrap(), &text));
            }
            if sites.is_empty() {
                return None;
            }
            let tus = cvc::twin_tus(root, &krate, &src, metas, &flips);
            let unicode = cvc::module_is_unicode(
                dir,
                &std::fs::read_to_string(src.join("prelude.rs")).unwrap_or_default(),
            );
            Some(CrateUnit {
                krate,
                sites,
                tus,
                unicode,
            })
        })
        .collect())
}

#[derive(Default)]
struct Report {
    findings: Vec<String>,
    listed: Vec<String>,
    sites: usize,
    compared: usize,
    agree: usize,
    not_c: usize,
    not_integer: usize,
    probed: bool,
}

/// name -> arch -> value (first TU that declares it wins, as in scan_const_vs_clang).
fn c_values(
    u: &CrateUnit,
    dbs: &CompileDbs,
    names: &BTreeSet<String>,
    rep: &mut Report,
) -> BTreeMap<String, BTreeMap<&'static str, Outcome>> {
    let stem = u.krate.trim_end_matches("-rust");
    let mut got: BTreeMap<String, BTreeMap<&'static str, Outcome>> = BTreeMap::new();
    let mut pending: Vec<String> = names.iter().cloned().collect();
    let mut headers: Option<String> = None;
    let mut errors = Vec::new();
    for tu in &u.tus {
        if pending.is_empty() {
            break;
        }
        let todo: Vec<String> = if rep.probed {
            let text = std::fs::read_to_string(dbs.root.join(tu)).unwrap_or_default();
            let hdrs = headers.get_or_insert_with(|| cvc::module_headers(&dbs.root, &u.tus));
            pending
                .iter()
                .filter(|n| text.contains(n.as_str()) || hdrs.contains(n.as_str()))
                .cloned()
                .collect()
        } else {
            pending.clone()
        };
        if todo.is_empty() {
            continue;
        }
        let per_arch: Vec<_> = dbs
            .arches
            .par_iter()
            .map(|&arch| (arch, cvc::probe_arch(dbs, arch, tu, stem, u.unicode, &todo)))
            .collect();
        for (arch, r) in per_arch {
            match r {
                ArchProbe::NoCommand => {}
                ArchProbe::Failed(e) => errors.push(e),
                ArchProbe::Done {
                    outcomes,
                    tu_errors,
                    ..
                } => {
                    rep.probed = true;
                    for (n, o) in todo.iter().zip(outcomes) {
                        // A TU that did not compile cleanly may hand back recovery values.
                        if o == Outcome::Undeclared || (tu_errors > 0 && matches!(o, Outcome::Value(_))) {
                            continue;
                        }
                        got.entry(n.clone()).or_default().entry(arch).or_insert(o);
                    }
                }
            }
        }
        pending.retain(|n| !got.contains_key(n));
    }
    if !rep.probed {
        if let Some(e) = errors.first() {
            rep.listed.push(format!(
                "comment-literal unevaluable: {}: cannot probe its C twin: {}",
                u.krate,
                e.replace(&format!("{}/", dbs.root.display()), "")
            ));
        }
    }
    got
}

fn agrees(lit: i128, c: i128) -> bool {
    lit == c || cvc::same_mod(lit, c, 32) || cvc::same_mod(lit, c, 64)
}

fn hex(v: i128) -> String {
    if v < 10 {
        format!("{v}")
    } else {
        format!("{v} (0x{v:X})")
    }
}

fn check(u: &CrateUnit, dbs: &CompileDbs) -> Report {
    let mut rep = Report {
        sites: u.sites.len(),
        ..Default::default()
    };
    if u.tus.is_empty() {
        rep.not_c += u.sites.len();
        return rep;
    }
    let names: BTreeSet<String> = u.sites.iter().map(|s| s.name.clone()).collect();
    let got = c_values(u, dbs, &names, &mut rep);
    for s in &u.sites {
        let Some(per) = got.get(&s.name) else {
            rep.not_c += 1;
            continue;
        };
        let vals: BTreeMap<&str, i128> = per
            .iter()
            .filter_map(|(a, o)| match o {
                Outcome::Value(v) => Some((*a, *v)),
                _ => None,
            })
            .collect();
        if vals.is_empty() {
            rep.not_integer += 1;
            continue;
        }
        rep.compared += 1;
        let bad: Vec<(&str, i128)> = vals
            .iter()
            .filter(|(_, &v)| !agrees(s.value, v))
            .map(|(a, v)| (*a, *v))
            .collect();
        if bad.is_empty() {
            rep.agree += 1;
            continue;
        }
        // Group the arches by the C value, so one wrong value reads as one clause.
        let mut by_val: BTreeMap<i128, Vec<&str>> = BTreeMap::new();
        for (a, v) in &bad {
            by_val.entry(*v).or_default().push(a);
        }
        let what = by_val
            .iter()
            .map(|(v, a)| format!("{} on {}", hex(*v), a.join(",")))
            .collect::<Vec<_>>()
            .join("; ");
        let partly = if bad.len() < vals.len() {
            format!(
                " (right on {}: an arch #if collapsed, unless this line is arch-gated)",
                vals.keys()
                    .filter(|a| !bad.iter().any(|(b, _)| b == *a))
                    .copied()
                    .collect::<Vec<_>>()
                    .join(",")
            )
        } else {
            String::new()
        };
        rep.findings.push(format!(
            "{}:{}: comment-literal {} {} labelled {}, which the C makes {what}{partly}",
            s.file.display(),
            s.line,
            u.krate,
            s.lit,
            s.name
        ));
    }
    rep
}

impl Rule for CommentNamedLiterals {
    fn name(&self) -> &'static str {
        "scan_comment_named_literals"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        cvc::META
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let metas: Vec<(PathBuf, &str)> = c
            .sources("const-vs-clang-meta")
            .map(|f| (f.path.clone(), f.text.as_str()))
            .collect();
        let units = crate_units(&c.root, &metas)?;
        let dbs = CompileDbs::load(&c.root)?;
        let reports: Vec<Report> = units.par_iter().map(|u| check(u, &dbs)).collect();
        let mut out: Vec<String> = reports.iter().flat_map(|r| r.findings.clone()).collect();
        let mut listed: Vec<String> = reports.iter().flat_map(|r| r.listed.clone()).collect();
        listed.sort();
        out.extend(listed);
        let sum = |f: fn(&Report) -> usize| reports.iter().map(f).sum::<usize>();
        out.push(format!(
            "comment-literal summary: arches probed {}; {} crates with labelled literals; {} sites, {} compared, {} agree, {} wrong, {} not declared by the C, {} not an integer in the C",
            dbs.arches.join(","),
            reports.len(),
            sum(|r| r.sites),
            sum(|r| r.compared),
            sum(|r| r.agree),
            sum(|r| r.findings.len()),
            sum(|r| r.not_c),
            sum(|r| r.not_integer),
        ));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<(String, i128)> {
        sites_in(Path::new("x.rs"), text)
            .into_iter()
            .map(|s| (s.name, s.value))
            .collect()
    }

    #[test]
    fn the_cdrom_shapes_are_sites() {
        let t = "    let ioctl: ULONG = 0x4D014; // IOCTL_SCSI_EXECUTE_IN\n\
                 \x20   srb.QueueAction = 0, // SRB_SIMPLE_TAG_REQUEST\n\
                 \x20   f(a, 10 as ULONG, // CDROM_TEST_UNIT_READY_TIMEOUT\n\
                 \x20   g(1 /* WdfExecutionLevelPassive */, x);\n";
        assert_eq!(
            names(t),
            vec![
                ("IOCTL_SCSI_EXECUTE_IN".into(), 0x4D014),
                ("SRB_SIMPLE_TAG_REQUEST".into(), 0),
                ("CDROM_TEST_UNIT_READY_TIMEOUT".into(), 10),
                ("WdfExecutionLevelPassive".into(), 1),
            ]
        );
    }

    #[test]
    fn prose_comments_and_commented_out_code_are_not() {
        let t = "    let n = 4; // count\n\
                 \x20   // x = 5; // FOO_BAR\n\
                 \x20   let y = 3; // see Foo\n\
                 \x20   let z = a + 3; // FOO_BAR\n";
        assert!(names(t).is_empty(), "{:?}", names(t));
    }

    #[test]
    fn a_negative_literal_agrees_with_its_unsigned_spelling() {
        assert_eq!(names("    x = -1; // INVALID_FILE_SIZE\n")[0].1, -1);
        assert!(agrees(-1, 0xFFFF_FFFF));
        assert!(agrees(0x8000_0000, -0x8000_0000));
        assert!(!agrees(0x4D014, 0x1B0011));
    }
}
