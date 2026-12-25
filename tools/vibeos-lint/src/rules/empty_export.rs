//! An exported function with an empty body and no reason given.
//!
//! Nothing fails to build or link when a C function is translated to `{}`: its callers just get
//! nothing done. MmFreeDriverInitialization, MiFindInitializationCode, EngCreateWnd and the
//! kernel resource section's write protection all sat empty that way, found only by comparing
//! every empty Rust body with its C (2026-12). Where empty is right (the C is empty too, or the
//! hardware isn't there), say why with `EMPTY-BY-DESIGN: <reason>` in a comment above the
//! function or inside it.
//!
//! A body that does nothing at all counts only in an exported function: a private helper has its
//! callers beside it. One that only returns a constant (STATUS_NOT_IMPLEMENTED, FALSE, null, 0) is
//! usually an honest answer, so it counts, exported or not, where the same function in the C does
//! work: classpnp's sense-data checks always said "no" that way (2026-12-24). Where the C is no
//! longer in the tree there is nothing to compare with, and nothing is said; nor where the crate
//! has a second definition that does work, for another architecture or build.
use crate::{lexical::strip_noise, twins, Corpus, Rule, SourceFile, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

pub struct EmptyExport;

fn scan(text: &str) -> Vec<(usize, String)> {
    static DEF: LazyLock<Regex> = LazyLock::new(|| {
        // Group 2 is the body: empty, or arguments discarded with `let _ = x;` or `let _ = (x, y);`.
        // `let _ = f(x);` is a call, so it is a body; `opaque_ptr(x)` is only a cast.
        Regex::new(r"\bfn\s+(\w+)\s*\([^{};]*\)\s*(?:->\s*\(\)\s*)?\{((?:let\s+_\w*\s*=\s*(?:&?\w+|(?:opaque_ptr(?:_const)?)?\([\w\s,&]*\))\s*;|\s)*)\}")
            .unwrap()
    });
    static REASON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"//.*\bEMPTY-BY-DESIGN:\s*\w").unwrap());
    let code = strip_noise(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for m in DEF.captures_iter(&code) {
        let (name, body) = (m.get(1).unwrap(), m.get(2).unwrap());
        let row = code[..name.start()].matches('\n').count();
        let end = code[..body.end()].matches('\n').count();
        let above = lines[..row]
            .iter()
            .rev()
            .take_while(|l| {
                let l = l.trim_start();
                l.starts_with("#[") || l.starts_with("//")
            })
            .count();
        let item = &lines[row - above..=end];
        let exported = item.iter().any(|l| {
            let l = l.trim_start();
            l.starts_with("#[") && (l.contains("no_mangle") || l.contains("export_name"))
        });
        if exported && !item.iter().any(|l| REASON.is_match(l)) {
            out.push((row + 1, name.as_str().to_string()));
        }
    }
    out
}

const SETS: &[SourceSet] = &[
    crate::catalog::SOURCES[0],
    crate::catalog::SOURCES[1],
    crate::catalog::SOURCES[2],
    SourceSet::tree("empty-export-ddk", &["sdk/include/ddk"], &["h"], &[]).with_inputs(),
];

/// Nothing but a value: no call, no branch, no assignment, once discarded arguments and prints
/// are gone. `body` has its braces, and comments and strings blanked.
fn only_a_value(body: &str) -> Option<String> {
    static NOISE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"let\s+(?:mut\s+)?\w+\s*=\s*opaque_ptr(?:_const)?\(\w+\)\s*;|let\s+_\w*\s*=\s*(?:&?\w+|\([\w\s,&]*\))\s*;|\b(?:PAGED_CODE|DPRINT1?|TRACE|FIXME|ERR|WARN|UNIMPLEMENTED\w*)!\([^;]*\)\s*;?|\bDbgPrint\([^;]*\)\s*;")
            .unwrap()
    });
    static VALUE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:return\s+)?(?:-?\w+|(?:core::)?ptr::null(?:_mut)?(?:::<[^(){};]*>)?\(\)|null(?:_mut)?\(\)|\(?-?\w+\)?(?:\s+as\s+[\w:]+)+|[\w:]+::[A-Z]\w*)\s*;?$")
            .unwrap()
    });
    let inner = body.strip_prefix('{')?.strip_suffix('}')?;
    if inner.len() > 900 {
        return None;
    }
    let inner = NOISE.replace_all(inner, "");
    let inner = inner.split_whitespace().collect::<Vec<_>>().join(" ");
    // A lone lowercase word is a variable handed back, not a constant.
    let variable = |v: &str| {
        let v = v.trim_start_matches("return ").trim_end_matches(';').trim();
        v.starts_with(|c: char| c.is_ascii_lowercase())
            && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !matches!(v, "false" | "true")
    };
    (VALUE.is_match(&inner) && !variable(&inner)).then_some(inner)
}

/// The C that is built: without what stands in `#if 0`, in the `#else` of `#if 1`, or in
/// `#ifdef HAVE_LDAP` and its like (we have none of the host libraries Wine's configure looks for).
fn built(body: &str) -> String {
    // One entry per open #if: Some(built) where we know, None where we don't.
    let mut open: Vec<Option<bool>> = vec![];
    let mut out = String::new();
    for l in body.lines() {
        let d = l
            .trim_start()
            .strip_prefix('#')
            .map(str::trim_start)
            .unwrap_or("");
        let words: Vec<&str> = d.split_whitespace().collect();
        if d.starts_with("if") {
            open.push(match words[..] {
                ["if", "0", ..] => Some(false),
                ["if", "1", ..] => Some(true),
                ["ifdef", n, ..] if n.starts_with("HAVE_") => Some(false),
                ["if", n, ..] if n.starts_with("defined(HAVE_") => Some(false),
                _ => None,
            });
        } else if d.starts_with("else") {
            if let Some(last) = open.last_mut() {
                *last = last.map(|b| !b);
            }
        } else if d.starts_with("endif") {
            open.pop();
        } else if !open.contains(&Some(false)) {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

/// The C function does something: four lines or more, a call that isn't a print or an assertion,
/// and no word that it's unfinished itself.
fn does_work(body: &str) -> bool {
    // A print is not work, nor are the calls that format its arguments.
    static PRINT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:TRACE|WARN|ERR|DPRINT1?|DbgPrint)\s*\([^;]*\)\s*;").unwrap()
    });
    let body = &PRINT.replace_all(&built(body), "").into_owned();
    static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b([A-Za-z_]\w*)\s*\(").unwrap());
    const NOT_WORK: &[&str] = &[
        "if",
        "while",
        "for",
        "switch",
        "return",
        "sizeof",
        "DPRINT",
        "DPRINT1",
        "DbgPrint",
        "TRACE",
        "WARN",
        "ERR",
        "ASSERT",
        "NT_ASSERT",
        "PAGED_CODE",
        "UNREFERENCED_PARAMETER",
        "DBG_UNREFERENCED_PARAMETER",
        "defined",
    ];
    let lines = body
        .lines()
        .filter(|l| !matches!(l.trim(), "" | "{" | "}"))
        .count();
    lines >= 4
        && !body.contains("UNIMPLEMENTED")
        && !body.contains("FIXME")
        && CALL.captures_iter(body).any(|m| !NOT_WORK.contains(&&m[1]))
}

/// The inline functions of headers, which the C index leaves out.
fn inlines<'a>(headers: impl Iterator<Item = &'a SourceFile>) -> HashMap<String, twins::Function> {
    let mut out = HashMap::new();
    for h in headers {
        // `extern "C" {` around a whole header would put every function inside a block.
        let text = twins::blank_c_first_branch(&h.text.replace("extern \"C\" {", ""));
        let names = twins::defined_names(&text).into_iter().collect();
        out.extend(
            twins::c_functions(&text, &h.path, &names)
                .into_iter()
                .map(|f| (f.name.clone(), f)),
        );
    }
    out
}

/// (line, name, value, C file) of every function that only returns a constant where its C works.
fn constants(
    text: &str,
    path: &Path,
    index: &twins::CIndex,
    ddk: &HashMap<String, twins::Function>,
) -> Vec<(usize, String, String, String)> {
    static REASON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"//.*\bEMPTY-BY-DESIGN:\s*\w").unwrap());
    let code = twins::blank_rust(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for f in twins::rust_functions(&code, path) {
        let Some(value) = only_a_value(&f.body) else {
            continue;
        };
        // The shortest twin: a second copy that is a stub too never makes a finding.
        let twin = twins::prefer(path, index.get(&f.name))
            .into_iter()
            .filter(|t| twins::same_module(path, t))
            .min_by_key(|t| t.body.len())
            // The DDK's inline functions belong to every driver that copies them.
            .or_else(|| ddk.get(&f.name));
        let Some(twin) = twin.filter(|t| does_work(&t.body)) else {
            continue;
        };
        let end = code[..f.body_start + f.body.len()].matches('\n').count();
        let above = lines[..f.line - 1]
            .iter()
            .rev()
            .take_while(|l| {
                let l = l.trim_start();
                l.starts_with("#[") || l.starts_with("//")
            })
            .count();
        if !lines[f.line - 1 - above..=end.min(lines.len() - 1)]
            .iter()
            .any(|l| REASON.is_match(l))
        {
            out.push((
                f.line,
                f.name.clone(),
                value,
                twin.path.display().to_string(),
            ));
        }
    }
    out
}

impl Rule for EmptyExport {
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SETS
    }
    fn name(&self) -> &'static str {
        "scan_empty_export"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        static HARNESS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(-difftest|-test|-tests|-harness|-fuzz|-loom)/|/tests/|/target/|^tools/")
                .unwrap()
        });
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if HARNESS.is_match(&p)
                || !(f.text.contains("no_mangle") || f.text.contains("export_name"))
            {
                continue;
            }
            for (line, name) in scan(&f.text) {
                out.push(format!(
                    "{p}:{line}: {name} is exported with an empty body, so its callers silently get nothing -- translate it, or give the reason in a comment: `EMPTY-BY-DESIGN: <reason>`"
                ));
            }
        }
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| !HARNESS.is_match(&f.path.to_string_lossy()))
            .collect();
        let index = c.c_twins();
        let ddk = inlines(c.sources("empty-export-ddk"));
        let found: Vec<_> = files
            .par_iter()
            .flat_map_iter(|f| {
                constants(&f.text, &f.path, index, &ddk)
                    .into_iter()
                    .map(move |x| (f, x))
            })
            .collect();
        // The other half of a `#[cfg]` pair: the same crate has a definition that works.
        let names: HashSet<&str> = found.iter().map(|(_, x)| x.1.as_str()).collect();
        let real: HashSet<(String, String)> = files
            .par_iter()
            .filter(|f| names.iter().any(|n| f.text.contains(n)))
            .flat_map_iter(|f| {
                twins::rust_functions(&twins::blank_rust(&f.text), &f.path)
                    .into_iter()
                    .filter(|d| names.contains(d.name.as_str()) && only_a_value(&d.body).is_none())
                    .map(|d| (twins::crate_of(&f.path), d.name))
            })
            .collect();
        out.extend(found.iter().filter(|(f, x)| !real.contains(&(twins::crate_of(&f.path), x.1.clone()))).map(
                |(f, (line, name, value, twin))| {
                    let value = if value.is_empty() { "nothing" } else { value };
                    format!(
                        "{}:{line}: {name} only returns {value} where {twin} does work, so its callers get an answer nobody worked out -- translate it, or give the reason in a comment: `EMPTY-BY-DESIGN: <reason>`",
                        f.path.display()
                    )
                }));
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_exports_without_a_reason_are_flagged() {
        for t in [
            "#[no_mangle]\npub unsafe extern \"system\" fn MmFree(e: P) {\n}\n",
            "#[unsafe(no_mangle)]\nfn MmFree(e: P) { let _ = e; }",
            "#[no_mangle]\nfn MmFree(e: P, n: u32) {\n    let _ = (e, n);\n}",
            "#[no_mangle]\nfn MmFree(_e: P) { let _e = opaque_ptr(_e); }",
            "#[export_name = \"MmFree\"]\nfn MmFree(e: P) {}",
            // A comment that gives no reason is not one.
            "/// Frees it.\n#[no_mangle]\nfn MmFree(\n    e: P,\n) -> () {\n    // TODO\n}",
            "// EMPTY-BY-DESIGN:\n#[no_mangle]\nfn MmFree() {}",
        ] {
            let got = scan(t);
            assert_eq!(got.len(), 1, "{t}");
            assert_eq!(got[0].1, "MmFree");
        }
    }

    #[test]
    fn reasons_private_functions_and_real_bodies_pass() {
        for t in [
            "// EMPTY-BY-DESIGN: the C is empty too\n#[no_mangle]\nfn MmFree() {}",
            "#[no_mangle]\nfn MmFree() {\n    // EMPTY-BY-DESIGN: no such hardware on arm64\n}",
            "fn mm_free() {}",
            "#[no_mangle]\nfn MmFree(e: P) { free(e) }",
            "#[no_mangle]\nfn MmSize() -> u32 { 0 }",
            "#[no_mangle]\nfn MmFree(e: P) { let _ = free(e); }",
            "#[no_mangle]\nfn MmFree() { let _status = free(table, null_mut()); }",
            "#[no_mangle]\nfn rust_eh_personality() -> i32 { 1 }",
            "extern \"C\" { fn MmFree(); }",
            // The attribute belongs to the function above.
            "#[no_mangle]\nfn a() { b() }\nfn b() {}",
        ] {
            assert!(scan(t).is_empty(), "{t}");
        }
    }

    fn found(rust: &str, c: &str) -> Vec<(usize, String, String, String)> {
        let file = crate::SourceFile::new("drivers/storage/classpnp/shims.c".into(), c.into());
        let index = twins::CIndex::from_files([&file]);
        constants(
            rust,
            Path::new("sdk/lib/rust/classpnp-rust/src/shims.rs"),
            &index,
            &HashMap::new(),
        )
    }
    const WORKS: &str = "BOOLEAN ScsiValidate(PVOID p, ULONG n)\n{\n    ULONG i;\n    if (!p) return FALSE;\n    i = Length(p);\n    return i <= n;\n}\n";

    #[test]
    fn a_constant_where_the_c_works_is_flagged() {
        for t in [
            "unsafe fn ScsiValidate(_p: PVOID, _n: ULONG) -> BOOLEAN { 0 }",
            "#[no_mangle]\npub unsafe extern \"system\" fn ScsiValidate(p: PVOID, n: ULONG) -> BOOLEAN {\n    let _ = (p, n);\n    FALSE as BOOLEAN\n}",
            "fn ScsiValidate(p: PVOID) -> NTSTATUS { DPRINT1!(\"no\\n\"); return STATUS_NOT_IMPLEMENTED; }",
            "fn ScsiValidate(p: PVOID) -> PVOID { core::ptr::null_mut() }",
        ] {
            assert_eq!(found(t, WORKS).len(), 1, "{t}");
        }
    }

    #[test]
    fn a_constant_where_the_ddk_inline_works_is_flagged() {
        let h = SourceFile::new(
            "sdk/include/ddk/scsi.h".into(),
            format!("extern \"C\" {{\n_Success_(return != FALSE)\nFORCEINLINE\n{WORKS}"),
        );
        let ddk = inlines([&h].into_iter());
        let rust = "#[no_mangle] pub unsafe extern \"C\" fn ScsiValidate(d: PVOID, len: UCHAR) -> u8 { 0 }";
        let path = Path::new("sdk/lib/rust/classpnp-rust/src/ddk_shims.rs");
        assert_eq!(
            constants(rust, path, &twins::CIndex::from_files([]), &ddk).len(),
            1
        );
    }

    #[test]
    fn real_bodies_reasons_and_c_that_does_nothing_pass() {
        for t in [
            "fn ScsiValidate(p: PVOID, n: ULONG) -> BOOLEAN { length(p) <= n }",
            "fn ScsiValidate(p: PVOID, n: ULONG) -> ULONG { n }",
            "fn ScsiValidate(p: PVOID) -> BOOLEAN { if p.is_null() { 0 } else { 1 } }",
            "// EMPTY-BY-DESIGN: no such drive on this machine\nfn ScsiValidate(p: PVOID) -> BOOLEAN { 0 }",
            "fn ScsiOther(p: PVOID) -> BOOLEAN { 0 }",
        ] {
            assert!(found(t, WORKS).is_empty(), "{t}");
        }
        let stub = "BOOLEAN ScsiValidate(PVOID p, ULONG n)\n{\n    DPRINT(p);\n    (void)n;\n    (void)p;\n    return FALSE;\n}\n";
        assert!(found("fn ScsiValidate(p: PVOID) -> BOOLEAN { 0 }", stub).is_empty());
        // wldap32: the work is only there with a host library we never have.
        let ldap = "ULONG ScsiValidate(PVOID p)\n{\n    ULONG ret = 0;\n#ifdef HAVE_LDAP\n    int n;\n#ifdef X\n    n = 1;\n#endif\n    ret = ldap_add(p);\n#endif\n    TRACE(p);\n    return ret;\n}\n";
        assert!(found("fn ScsiValidate(p: PVOID) -> ULONG { 0 }", ldap).is_empty());
        let off = "ULONG ScsiValidate(PVOID p)\n{\n#if 0\n    ULONG a = Work(p);\n    Work(a);\n    More(a);\n#endif\n    TRACE(p, name(p));\n    return 0;\n}\n";
        assert!(found("fn ScsiValidate(p: PVOID) -> ULONG { 0 }", off).is_empty());
        let on = off.replace("#if 0", "#if 1");
        assert_eq!(
            found("fn ScsiValidate(p: PVOID) -> ULONG { 0 }", &on).len(),
            1
        );
    }
}
