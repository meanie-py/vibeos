//! One owner for a C module's build facts: where its CMake target lives, how far its flip to
//! Rust has got, and which crates carry it. rustconv re-derived these in ~30 places from
//! different inputs, and at least 66 of 176 defects since 2026-11 were two of those places
//! disagreeing (docs/engineering/rustconv-module-facts-design.md). This module reads the
//! artifacts the build itself reads, CMakeLists.txt and the cell's `build.rs`/Cargo.toml,
//! and REFUSES a fact they cannot settle instead of guessing one.
//!
//! v1 covers flip state and crates (design steps 0 and 1). Source lists and per-TU flags
//! come later.
use crate::cells::graph::{args, statements};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// `# x.c  # replaced by Rust (path)` (port, cargo_cell_gen) and `# x.c — replaced by Rust
/// (path)` (assembler's HAL spelling): both mean the same thing, recognised in ONE place.
fn replaced() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?m)^\s*#\s*(\S+\.(?:c|cc|cpp|cxx))\s*(?:#|—)\s*replaced by Rust\s*\(([^)]*)\)",
        )
        .unwrap()
    })
}
fn staticlib() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"\.rust_(?:staticlib|lib)\(\s*"([^"]+)""#).unwrap())
}
fn sys_dep() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?m)^\s*([A-Za-z0-9_-]+-sys)\s*=").unwrap())
}

const DEFINERS: &[&str] = &[
    "add_library",
    "add_executable",
    "add_cargo_module",
    "add_cargo_kernel_dll",
];

/// A statement whose first argument names `target`, in one CMakeLists.
struct Found {
    cmake: PathBuf,
    text: String,
}

fn cmake_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = crate::source_walk::files(root)?
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "CMakeLists.txt"))
        .collect();
    files.sort();
    Ok(files)
}

fn defines(text: &str, target: &str) -> bool {
    statements(text).iter().any(|(_, _, cmd, raw)| {
        DEFINERS.contains(&cmd.as_str()) && args(raw).first().is_some_and(|a| a == target)
    })
}

fn find(root: &Path, target: &str, dir: Option<&str>) -> Result<Found, String> {
    let mut hits = Vec::new();
    let files = match dir {
        // The caller knows the module's directory (port's state): only its CMakeLists.
        Some(d) => vec![root.join(d).join("CMakeLists.txt")],
        None => cmake_files(root)?,
    };
    for f in files {
        let p = if f.is_absolute() {
            f.clone()
        } else {
            root.join(&f)
        };
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        if text.contains(target) && defines(&text, target) {
            hits.push(Found { cmake: p, text });
        }
    }
    match hits.len() {
        1 => Ok(hits.pop().unwrap()),
        0 => Err(format!("no CMakeLists defines a target named `{target}`")),
        _ => Err(format!(
            "`{target}` is defined in {} CMakeLists ({}); name the directory",
            hits.len(),
            hits.iter()
                .map(|h| rel(root, &h.cmake))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// The raw body of the first `cmd(<name> ...)` statement.
fn body<'a>(stmts: &'a [(usize, usize, String, String)], cmd: &str, name: &str) -> Option<&'a str> {
    stmts
        .iter()
        .find(|(_, _, c, raw)| c == cmd && args(raw).first().is_some_and(|a| a == name))
        .map(|(_, _, _, raw)| raw.as_str())
}

/// `raw` with every `${VAR}` replaced by the raw bodies (comments kept, so flipped lines
/// stay visible) of the file's `set(VAR ...)` and `list(APPEND VAR ...)`: cicero and
/// vfatlib list their sources that way and name only `${SOURCE}` in `add_library`.
/// One level, file-local; a variable the file never sets stays as written.
fn expand(stmts: &[(usize, usize, String, String)], raw: &str) -> String {
    let var = Regex::new(r"\$\{([A-Za-z0-9_]+)\}").unwrap();
    let mut out = raw.to_owned();
    for name in var
        .captures_iter(raw)
        .map(|c| c[1].to_owned())
        .collect::<BTreeSet<_>>()
    {
        let mut parts = Vec::new();
        for (_, _, cmd, body) in stmts {
            let a = args(body);
            let skip = match (
                cmd.as_str(),
                a.first().map(String::as_str),
                a.get(1).map(String::as_str),
            ) {
                ("set", Some(n), _) if n == name => 1,
                ("list", Some("APPEND"), Some(n)) if n == name => 2,
                _ => continue,
            };
            // Drop the leading keyword tokens but keep the comment lines that follow them.
            let mut rest = body.as_str();
            for _ in 0..skip {
                rest = rest.trim_start();
                rest = &rest[rest.find(char::is_whitespace).unwrap_or(rest.len())..];
            }
            parts.push(rest.to_owned());
        }
        if !parts.is_empty() {
            out = out.replace(&format!("${{{name}}}"), &parts.join("\n"));
        }
    }
    out
}

fn is_source(tok: &str) -> bool {
    let t = tok.trim_matches('"');
    [".c", ".cc", ".cpp", ".cxx"].iter().any(|s| t.ends_with(s))
}

/// Live (uncommented) sources and translated (`replaced by Rust`) sources of a list body.
fn sources(raw: &str) -> (Vec<String>, Vec<(String, String)>) {
    let live = args(raw)
        .into_iter()
        .filter(|t| is_source(t))
        .map(|t| t.trim_matches('"').to_owned())
        .collect();
    let translated = replaced()
        .captures_iter(raw)
        .map(|c| (c[1].to_owned(), c[2].trim().to_owned()))
        .collect();
    (live, translated)
}

fn keyword(raw: &str, key: &str) -> Option<String> {
    let a = args(raw);
    a.iter()
        .position(|x| x == key)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

/// The single `*-sys` crate `crate_dir`'s Cargo.toml declares, or why there is not one.
pub fn declared_sys(crate_dir: &Path) -> Result<String, String> {
    let toml = crate_dir.join("Cargo.toml");
    let text = std::fs::read_to_string(&toml).map_err(|e| format!("{}: {e}", toml.display()))?;
    let deps: BTreeSet<String> = sys_dep()
        .captures_iter(&text)
        .map(|c| c[1].to_owned())
        .collect();
    match deps.len() {
        1 => Ok(deps.into_iter().next().unwrap()),
        0 => Err(format!(
            "{}: declares no `*-sys` dependency",
            toml.display()
        )),
        _ => Err(format!(
            "{}: declares several `*-sys` dependencies ({}); refusing to guess",
            toml.display(),
            deps.into_iter().collect::<Vec<_>>().join(", ")
        )),
    }
}

fn fact(r: Result<String, String>) -> Value {
    match r {
        Ok(v) => json!(v),
        Err(why) => json!({ "unknown": why }),
    }
}

/// Everything v1 knows about `target`. `tus` is the caller's translation set (port's
/// `state["tus"]`): whether a live shim TU still has flip work depends on what is being
/// translated, which no build artifact records, so it is an input and never a guess.
pub fn facts(
    root: &Path,
    target: &str,
    dir: Option<&str>,
    output_crate: Option<&str>,
    tus: &[String],
) -> Value {
    let found = match find(root, target, dir) {
        Ok(f) => f,
        Err(why) => return json!({ "target": target, "unknown": why }),
    };
    let stmts = statements(&found.text);
    // A helper library port recorded as "the target" (`batt_shims`, `psapi_static`) is
    // answered as the cargo cell that owns it: the cell whose arguments name it, or whose
    // name is its stem. One rule, here, instead of each caller guessing.
    let queried = target;
    let owner = if body(&stmts, "add_cargo_module", target).is_some() {
        None
    } else {
        let stem = target
            .trim_end_matches("_shims")
            .trim_end_matches("_static");
        let cells: Vec<String> = stmts
            .iter()
            .filter(|(_, _, c, _)| c == "add_cargo_module" || c == "add_cargo_kernel_dll")
            .map(|(_, _, _, raw)| args(raw))
            .filter(|a| {
                a.first().is_some_and(|n| n == stem) || a.iter().skip(1).any(|x| x == target)
            })
            .filter_map(|a| a.first().cloned())
            .collect();
        match cells.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    };
    let target: &str = owner.as_deref().unwrap_or(target);
    let dir = rel(root, found.cmake.parent().unwrap_or(root));
    let rust = root.join("sdk/lib/rust");

    let cargo = body(&stmts, "add_cargo_module", target)
        .or_else(|| body(&stmts, "add_cargo_kernel_dll", target));
    let shims = body(&stmts, "add_library", &format!("{target}_shims"));
    let own =
        body(&stmts, "add_library", target).or_else(|| body(&stmts, "add_executable", target));
    let list = expand(&stmts, shims.or(own).unwrap_or(""));
    let (live, mut translated) = sources(&list);
    // A fully flipped classic module keeps its `replaced by Rust` lines as free-standing
    // comments above an INTERFACE library (apisets). They belong to the target when the
    // file defines no other one; with several targets they are not attributable, so they
    // are left out rather than guessed.
    let defined: BTreeSet<String> = stmts
        .iter()
        .filter(|(_, _, c, _)| DEFINERS.contains(&c.as_str()))
        .filter_map(|(_, _, _, raw)| args(raw).first().cloned())
        .filter(|n| n != &format!("{target}_shims"))
        .collect();
    // ...or, in a file with several targets, when the comment's Rust path names this
    // target's crate (winegdi, user32_optional_vista): the path is the attribution.
    if translated.is_empty() {
        let inside = |at: usize| stmts.iter().any(|(b, e, _, _)| (*b..*e).contains(&at));
        let mine = format!("/{target}-rust/");
        translated = replaced()
            .captures_iter(&found.text)
            .filter(|c| !inside(c.get(0).unwrap().start()))
            .filter(|c| {
                defined.len() == 1
                    || c[2].contains(&mine)
                    || output_crate.is_some_and(|o| c[2].contains(&format!("/{o}/")))
            })
            .map(|c| (c[1].to_owned(), c[2].trim().to_owned()))
            .collect();
    }
    // Compare repo-relative PATHS, never basenames: vfatlib compiles the vendored
    // dosfstools/common.c beside its own translated common.c, and a basename match calls
    // the vendored one "a translated TU still compiled".
    let repo_rel = |tok: &str| -> String {
        let t = tok.trim_matches('"');
        if let Some(r) = t.strip_prefix("${REACTOS_SOURCE_DIR}/") {
            r.to_owned()
        } else if let Some(r) = t.strip_prefix("${CMAKE_CURRENT_SOURCE_DIR}/") {
            format!("{dir}/{r}")
        } else {
            format!("{dir}/{t}")
        }
    };
    let wanted: BTreeSet<String> = tus
        .iter()
        .map(|t| {
            if t.contains('/') {
                t.clone()
            } else {
                format!("{dir}/{t}")
            }
        })
        .collect();
    let live_translated: Vec<String> = live
        .iter()
        .filter(|p| wanted.contains(&repo_rel(p)))
        .cloned()
        .collect();

    let cell = cargo.and_then(|raw| args(raw).get(1).cloned());
    let cmake_body =
        cargo.and_then(|raw| keyword(raw, "BODY_CRATE").or_else(|| keyword(raw, "BODY_CRATES")));
    let build_rs_bodies: Vec<String> = cell
        .as_ref()
        .and_then(|c| std::fs::read_to_string(rust.join(c).join("build.rs")).ok())
        .map(|t| {
            staticlib()
                .captures_iter(&t)
                .map(|c| c[1].to_owned())
                .collect()
        })
        .unwrap_or_default();

    // The body crate this cell links, if exactly one: the fact (1) and (3) of the 2026-12-05
    // stage_flip collision both needed and neither had.
    let body_crate: Option<String> = match build_rs_bodies.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    };
    let state = if cargo.is_none() {
        match (translated.is_empty(), live.is_empty()) {
            (true, _) => "c",
            (false, false) => "partial",
            (false, true) => "flipped",
        }
    } else if build_rs_bodies.is_empty() && translated.is_empty() {
        // Converted to cargo BEFORE any translation (the body-less waves: dsound): the C
        // still lives in <target>_shims and nothing was flipped yet. Not an interruption.
        "bodyless"
    } else if build_rs_bodies.is_empty() {
        "interrupted"
    } else if output_crate.is_some_and(|o| !build_rs_bodies.iter().any(|b| b == o)) {
        "reported_elsewhere"
    } else if !live_translated.is_empty() {
        "cell_live_tus"
    } else {
        "cell"
    };

    let output = output_crate
        .map(str::to_owned)
        .or_else(|| body_crate.clone())
        .or_else(|| cmake_body.clone());
    let sys = match &output {
        Some(o) if rust.join(o).join("Cargo.toml").is_file() => declared_sys(&rust.join(o)),
        Some(o) => Err(format!(
            "output crate {o} does not exist yet; pass --sys-crate"
        )),
        None => Err("no output crate: not a cell, and none was named".into()),
    };

    json!({
        "target": target,
        "queried": queried,
        "dir": dir,
        "cmake": rel(root, &found.cmake),
        "flip": {
            "state": state,
            "cell_crate": cell,
            "cmake_body_crate": cmake_body,
            "build_rs_bodies": build_rs_bodies,
            "live_sources": live,
            "translated_sources": translated.iter().map(|(c, r)| json!({"c": c, "rust": r})).collect::<Vec<_>>(),
            "live_translated_tus": live_translated,
        },
        "crates": {
            "output": output,
            "sys": fact(sys),
            "sys_from": "the output crate's Cargo.toml",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree(name: &str, cml: &str, crates: &[(&str, &str, Option<&str>)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("module-facts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("dll/win32/m")).unwrap();
        fs::write(root.join("dll/win32/m/CMakeLists.txt"), cml).unwrap();
        for (c, toml, build) in crates {
            let d = root.join("sdk/lib/rust").join(c);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("Cargo.toml"), toml).unwrap();
            if let Some(b) = build {
                fs::write(d.join("build.rs"), b).unwrap();
            }
        }
        root
    }
    const CELL: &str = "add_library(m_shims OBJECT\n    # a.c  # replaced by Rust (sdk/lib/rust/m-rust/src/a.rs)\n    b.c\n    ${CMAKE_CURRENT_BINARY_DIR}/gen.c)\nadd_cargo_module(m m-cargo m.dll\n    BODY_CRATE m-rust\n    EXTRA_DEPENDS m_shims)\n";
    const LINKS_BODY: &str =
        "fn main() { b.rust_staticlib(\"m-rust\").c_from_compile_db(\"m_shims\", &[]); }";
    const SYS: &str = "[dependencies]\nntdll-sys = { path = \"../ntdll-sys\" }\n";

    #[test]
    fn the_stage_flip_collision_cases_each_get_one_state() {
        // (1) a finished cell: refuse a re-flip.
        let r = tree(
            "cell",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        let f = facts(&r, "m", None, None, &["a.c".into()]);
        assert_eq!(f["flip"]["state"], "cell");
        assert_eq!(f["crates"]["sys"], "ntdll-sys");
        // (4) a generated source keeps the shims list non-empty.
        assert!(f["flip"]["live_sources"].to_string().contains("gen.c"));
        // (2) a live shim TU that is being translated: flip work remains.
        assert_eq!(
            facts(&r, "m", None, None, &["b.c".into()])["flip"]["state"],
            "cell_live_tus"
        );
        // The wined3d hole: a re-port into ANOTHER crate is not "interrupted".
        assert_eq!(
            facts(&r, "m", None, Some("m2-rust"), &[])["flip"]["state"],
            "reported_elsewhere"
        );
        // A cell converted before translation: no body, nothing flipped yet.
        let pre = CELL.replace(
            "# a.c  # replaced by Rust (sdk/lib/rust/m-rust/src/a.rs)",
            "a.c",
        );
        let r = tree("bodyless", &pre, &[("m-cargo", "", Some("fn main() {}"))]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "bodyless");
        // (3) CMake flipped, build.rs links no body: resumable.
        let r = tree(
            "interrupted",
            CELL,
            &[("m-cargo", "", Some("fn main() {}")), ("m-rust", SYS, None)],
        );
        assert_eq!(
            facts(&r, "m", None, None, &[])["flip"]["state"],
            "interrupted"
        );
    }

    #[test]
    fn plain_c_and_partial_and_both_comment_spellings() {
        let r = tree("c", "add_library(m MODULE a.c b.c)\n", &[]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "c");
        let r = tree(
            "partial",
            "add_library(m MODULE\n    # a.c  # replaced by Rust (x/a.rs)\n    # d.c — replaced by Rust (x/d.rs)\n    b.c)\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "partial");
        assert_eq!(f["flip"]["translated_sources"].as_array().unwrap().len(), 2);
        assert_eq!(f["flip"]["live_sources"], json!(["b.c"]));
    }

    #[test]
    fn free_standing_flip_comments_belong_to_a_lone_target() {
        let r = tree(
            "iface",
            "# a.c  # replaced by Rust (x/a.rs)\n# b.c  # replaced by Rust (x/b.rs, generated: port data)\nadd_library(m INTERFACE)\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "flipped");
        assert_eq!(f["flip"]["translated_sources"].as_array().unwrap().len(), 2);
        // With a second target in the file only a comment naming this target's crate counts.
        let r = tree("two-targets", "# a.c  # replaced by Rust (x/a.rs)\n# b.c  # replaced by Rust (sdk/lib/rust/m-rust/src/b.rs)\nadd_library(m INTERFACE)\nadd_library(n STATIC c.c)\n", &[]);
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(
            f["flip"]["translated_sources"],
            json!([{"c": "b.c", "rust": "sdk/lib/rust/m-rust/src/b.rs"}])
        );
        assert_eq!(facts(&r, "n", None, None, &[])["flip"]["state"], "c");
    }

    #[test]
    fn sys_comes_from_the_output_crates_own_cargo_toml_or_is_refused() {
        // A crate NAMED like the module's -sys (hid-sys) is not evidence the module uses it;
        // nor is an unrelated crate sharing its stem (dbgprint-rust vs dbgprint_app-rust).
        let r = tree(
            "sys",
            "add_library(m MODULE a.c)\n",
            &[
                ("m-sys", "", None),
                ("m-rust", "[dependencies]\nk-sys = \"1\"\n", None),
                ("m_app-rust", SYS, None),
            ],
        );
        assert_eq!(
            facts(&r, "m", None, Some("m_app-rust"), &[])["crates"]["sys"],
            "ntdll-sys"
        );
        assert_eq!(
            facts(&r, "m", None, Some("m-rust"), &[])["crates"]["sys"],
            "k-sys"
        );
        assert!(facts(&r, "m", None, None, &[])["crates"]["sys"]["unknown"].is_string());
        let r = tree(
            "two",
            "add_library(m MODULE a.c)\n",
            &[("m-rust", "a-sys = 1\nb-sys = 2\n", None)],
        );
        assert!(
            facts(&r, "m", None, Some("m-rust"), &[])["crates"]["sys"]["unknown"]
                .as_str()
                .unwrap()
                .contains("several")
        );
    }

    #[test]
    fn a_source_variable_is_expanded_with_its_flip_comments() {
        let r = tree(
            "var",
            "list(APPEND SOURCE\n    # a.c  # replaced by Rust (x/a.rs)\n    b.c)\nlist(APPEND SOURCE c.c)\nadd_library(m STATIC ${SOURCE})\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "partial");
        assert_eq!(f["flip"]["live_sources"], json!(["b.c", "c.c"]));
        let r = tree("var2", "set(SOURCE\n    # a.c  # replaced by Rust (x/a.rs)\n)\nadd_library(m STATIC ${SOURCE})\n", &[]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "flipped");
    }

    #[test]
    fn a_vendored_tu_with_a_translated_basename_is_not_a_translated_tu() {
        let r = tree("vendored", "add_library(m STATIC\n    ${REACTOS_SOURCE_DIR}/vendor/x/common.c\n    # common.c  # replaced by Rust (sdk/lib/rust/m-rust/src/common.rs)\n)\n", &[]);
        let f = facts(&r, "m", None, None, &["dll/win32/m/common.c".into()]);
        assert_eq!(f["flip"]["live_translated_tus"], json!([]));
        let f = facts(&r, "m", None, None, &["vendor/x/common.c".into()]);
        assert_eq!(
            f["flip"]["live_translated_tus"].as_array().unwrap().len(),
            1
        );
    }

    #[test]
    fn a_body_linked_by_rust_lib_counts_like_rust_staticlib() {
        let r = tree(
            "rustlib",
            CELL,
            &[
                (
                    "m-cargo",
                    "",
                    Some("fn main() { b.rust_lib(\"m-rust\", &[\"dllmain\"], true); }"),
                ),
                ("m-rust", SYS, None),
            ],
        );
        assert_eq!(
            facts(&r, "m", None, None, &[])["flip"]["build_rs_bodies"],
            json!(["m-rust"])
        );
    }

    #[test]
    fn a_helper_library_is_answered_as_its_cell() {
        let r = tree(
            "helper",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        let f = facts(&r, "m_shims", None, None, &[]);
        assert_eq!(
            (f["target"].as_str(), f["queried"].as_str()),
            (Some("m"), Some("m_shims"))
        );
        assert_eq!(f["flip"]["state"], "cell");
    }

    #[test]
    fn an_unknown_or_ambiguous_target_is_refused() {
        let r = tree("none", "add_library(other MODULE a.c)\n", &[]);
        assert!(facts(&r, "m", None, None, &[])["unknown"]
            .as_str()
            .unwrap()
            .contains("no CMakeLists"));
    }
}
