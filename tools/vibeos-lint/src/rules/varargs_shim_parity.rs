//! Keep msvcrt's `...` entry points faithful to the C bodies they transcribe.
//!
//! The shells ship as msvcrt-crt-rust's `va_entries.rs` (varargs-rust `va_entry!` thunks),
//! generated from five C shim files, one `// ---- <shim> (N) ----` section each. The rule
//! renders a section back into the C shells it stands for and compares those with the
//! reference (wcs.c, scanf.c, file.c), so it grades the thunks that are linked, not the C
//! they were generated from. The C shims are only the fixture shape (unit tests, or a
//! corpus that names them explicitly).
use crate::{Corpus, Rule, SourceFile, SourceSet};
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::LazyLock,
};
pub struct VarargsShimParity;
const WCS: &str = "dll/win32/msvcrt/wcs.c";
const SHIM: &str = "dll/win32/msvcrt/rust_varargs_shim.c";
const SCAN: &str = "dll/win32/msvcrt/scanf.c";
const SSHIM: &str = "dll/win32/msvcrt/rust_scanf_shim.c";
const FILE: &str = "dll/win32/msvcrt/file.c";
const FSHIM: &str = "dll/win32/msvcrt/rust_file_varargs_shim.c";
const STDIO: &str = "sdk/include/crt/stdio.h";
const VAE: &str = "sdk/lib/rust/msvcrt-crt-rust/src/va_entries.rs";
impl Rule for VarargsShimParity {
    fn name(&self) -> &'static str {
        "scan_varargs_shim_parity"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const INPUTS: &[SourceSet] =
            &[SourceSet::tree("varargs-fixtures", &[], &["c", "h"], &[]).with_inputs()];
        INPUTS
    }
    fn extra_files(&self) -> &'static [&'static str] {
        &[WCS, SCAN, FILE, FSHIM, STDIO, VAE]
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        // The shared corpus can include generated sources and unrelated C
        // shims from other rules. Only named fixtures (or the unit tests'
        // bare filenames) may replace the shipping Rust thunks.
        let fixture = (c.file(std::path::Path::new(VAE)).is_none()
            || !c.explicit_paths().is_empty())
            && [SHIM, SSHIM, FSHIM]
                .iter()
                .any(|path| fixture_file(c, path).is_some());
        let find = |path: &str| {
            if fixture {
                fixture_file(c, path)
            } else {
                c.file(std::path::Path::new(path))
            }
        };
        let wcs = find(WCS).map(|f| f.text.as_str());
        let mut out = Vec::new();
        let vae = if fixture {
            None
        } else if let Some(vae) = find(VAE) {
            Some(vae)
        } else {
            return Ok(vec![format!("{VAE}: missing")]);
        };
        for (r, s) in [(WCS, SHIM), (SCAN, SSHIM), (FILE, FSHIM)] {
            let rendered;
            let subject = match vae {
                Some(v) => {
                    let base = PathName::base(s);
                    let Some(text) = va_entries_as_c(&v.text, base) else {
                        out.push(format!("{VAE}: no `// ---- {base} (N) ----` section"));
                        continue;
                    };
                    rendered = SourceFile::new(format!("{VAE} [{base}]").into(), text);
                    Some(&rendered)
                }
                None => find(s),
            };
            let (Some(rt), Some(st)) = (find(r), subject) else {
                if fixture {
                    continue;
                }
                let missing = if find(r).is_none() { r } else { s };
                out.push(format!("{missing}: missing"));
                continue;
            };
            let stdio = find(STDIO).map(|x| x.text.as_str());
            let hand = vae.map(|v| hand_written(&v.text)).unwrap_or_default();
            out.extend(check_pair(
                &rt.path.to_string_lossy(),
                &rt.text,
                &st.path.to_string_lossy(),
                &st.text,
                stdio,
                wcs.unwrap_or(&rt.text),
            )
            .into_iter()
            .filter(|f| !hand.iter().any(|n| f.contains(&format!(": {n}: in ")) && f.ends_with("MISSING from the shim — its export stays on the C engine"))));
        }
        Ok(out)
    }
}
fn fixture_file<'a>(c: &'a Corpus, path: &str) -> Option<&'a SourceFile> {
    let name = std::path::Path::new(path).file_name()?;
    c.files.iter().find(|f| {
        f.path.file_name() == Some(name)
            && !f.path.starts_with("dll/win32/msvcrt")
            && if c.explicit_paths().is_empty() {
                f.path == std::path::Path::new(name)
            } else {
                c.explicit_paths()
                    .iter()
                    .any(|p| f.resolved_path().starts_with(p))
            }
    })
}
static COMMENT_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?s)/\*.*?\*/").unwrap());
static COMMENT_LINE: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"//[^\n]*").unwrap());
static IDENT: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"\w+").unwrap());
static CALL: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?:=|\breturn)\s*([A-Za-z_]\w*)\s*\(").unwrap());
static WINAPIV_FN: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?m)^int WINAPIV (\w+)\s*\(").unwrap());
static CDECL_FN: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?m)^int CDECL (\w+)\s*\(").unwrap());
static SHIM_DEF: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?m)^int WINAPIV (\w+)\s*\(").unwrap());
static VLIST: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bva_list\s+(\w+)\s*;").unwrap());
static VASTART: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bva_start\s*\(\s*\w+\s*,\s*(\w+)\s*\)").unwrap());
static IF: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"^#\s*if").unwrap());
static GATE_ZERO: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"_MSVCR_VER\s*==\s*0").unwrap());
static GATE_DEF: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"^int (?:WINAPIV|CDECL) (\w+)\s*\(").unwrap());
fn strip_comments(s: &str) -> String {
    COMMENT_LINE
        .replace_all(&COMMENT_BLOCK.replace_all(s, " "), " ")
        .into_owned()
}
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, ch) in s.char_indices() {
        if ch == '(' {
            depth += 1
        } else if ch == ')' {
            depth -= 1
        }
        if ch == ',' && depth == 0 {
            let a = s[start..i].trim();
            out.push(a.to_owned());
            start = i + 1;
        }
    }
    let last = s[start..].trim();
    if !last.is_empty() {
        out.push(last.to_owned())
    }
    out
}
fn close_match(s: &str, open: usize, left: char, right: char) -> Option<usize> {
    let mut d = 0;
    for (i, ch) in s.char_indices().skip_while(|(i, _)| *i < open) {
        if ch == left {
            d += 1
        } else if ch == right {
            d -= 1;
            if d == 0 {
                return Some(i);
            }
        }
    }
    None
}
fn body_of(s: &str, open: usize) -> Option<(String, usize)> {
    close_match(s, open, '{', '}').map(|end| (s[open + 1..end].to_owned(), end))
}
fn gated_in(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut stack = Vec::new();
    for line in text.lines() {
        let s = line.trim();
        if IF.is_match(s) {
            stack.push(s.contains("_MSVCR_VER") && !GATE_ZERO.is_match(s));
        } else if s.starts_with("#else") && !stack.is_empty() {
            let n = stack.len() - 1;
            stack[n] = !stack[n];
        } else if s.starts_with("#endif") && !stack.is_empty() {
            stack.pop();
        }
        if let Some(m) = GATE_DEF.captures(s) {
            if stack.iter().any(|x| *x) {
                out.insert(m[1].to_owned());
            }
        }
    }
    out
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shell {
    params: Vec<String>,
    callee: String,
    args: Vec<String>,
}
fn shells(text: &str, keyword: &str) -> BTreeMap<String, Shell> {
    let text = strip_comments(text);
    let gated = gated_in(&text);
    let re = if keyword == "WINAPIV" {
        &*WINAPIV_FN
    } else {
        &*CDECL_FN
    };
    let mut found = BTreeMap::new();
    for m in re.captures_iter(&text) {
        let name = m[1].to_owned();
        if gated.contains(&name) {
            continue;
        }
        let full = m.get(0).unwrap();
        let open = full.end() - 1;
        let Some(pclose) = close_match(&text, open, '(', ')') else {
            continue;
        };
        let params = split_args(&text[open + 1..pclose]);
        let pnames: Vec<_> = params
            .iter()
            .filter(|a| !matches!(a.trim(), "..." | "void" | ""))
            .filter_map(|a| IDENT.find_iter(a).last().map(|m| m.as_str().to_owned()))
            .collect();
        let Some(brace) = text[pclose + 1..].find('{').map(|i| pclose + 1 + i) else {
            continue;
        };
        let Some((body, _)) = body_of(&text, brace) else {
            continue;
        };
        let mut pos = 0;
        let mut cm = None;
        loop {
            let Some(m) = CALL.find_at(&body, pos) else {
                break;
            };
            let cap = CALL.captures_at(&body, m.start()).unwrap();
            let callname = cap[1].to_owned();
            if !["va_arg", "va_start", "va_end", "va_copy"].contains(&callname.as_str()) {
                cm = Some((m, callname));
                break;
            }
            pos = cap.get(1).unwrap().end();
        }
        let Some((mat, callee)) = cm else { continue };
        let call_open = mat.end() - 1;
        let Some(call_close) = close_match(&body, call_open, '(', ')') else {
            continue;
        };
        let args = split_args(&body[call_open + 1..call_close]);
        found.insert(
            name,
            Shell {
                params: pnames,
                callee,
                args,
            },
        );
    }
    found
}
fn body_facts(text: &str, name: &str) -> (String, Option<String>) {
    let stripped = strip_comments(text);
    let header = crate::regexes::cached(&format!(r"(?m)^int WINAPIV {}\s*\(", regex::escape(name)))
        .expect("escaped function name is a valid regex");
    let Some(m) = header.find(&stripped) else {
        return ("valist".into(), None);
    };
    let Some(brace) = stripped[m.end()..].find('{').map(|i| m.end() + i) else {
        return ("valist".into(), None);
    };
    let Some((body, _)) = body_of(&stripped, brace) else {
        return ("valist".into(), None);
    };
    let v = VLIST
        .captures(&body)
        .map(|x| x[1].to_owned())
        .unwrap_or_else(|| "valist".into());
    let a = VASTART.captures(&body).map(|x| x[1].to_owned());
    (v, a)
}
fn canon(args: &[String], valist: &str) -> Vec<String> {
    let re = crate::regexes::cached(&format!(r"\b{}\b", regex::escape(valist)))
        .expect("escaped va_list name is a valid regex");
    args.iter()
        .map(|a| re.replace_all(a, "V").trim().to_owned())
        .collect()
}
fn py_optional(value: &Option<String>) -> String {
    value.as_deref().unwrap_or("None").to_owned()
}
fn check_pair(
    ref_name: &str,
    ref_text: &str,
    shim_name: &str,
    shim_text: &str,
    stdio: Option<&str>,
    global_wcs: &str,
) -> Vec<String> {
    let mut findings = Vec::new();
    let rf = shells(ref_text, "WINAPIV");
    let sub = shells(shim_text, "WINAPIV");
    let fwd = shells(ref_text, "CDECL");
    let mut rewrites = Vec::<(String, String, Vec<usize>, HashMap<usize, String>)>::new();
    // C implements the count-only wide printf family by passing NULL and
    // INT_MAX. Rust calls the counting wrappers directly (1580ffea833).
    // Check both the wrapper expansion and the actual arguments at the
    // call site before comparing the remaining variadic arguments.
    for (wrapper, delegate, want) in [
        (
            "_vscwprintf",
            "_vsnwprintf",
            vec!["NULL", "INT_MAX", "format", "args"],
        ),
        (
            "_vscwprintf_l",
            "_vsnwprintf_l",
            vec!["NULL", "INT_MAX", "format", "locale", "args"],
        ),
        (
            "_vswprintf_p_l",
            "vswprintf_p_l_opt",
            vec!["buffer", "length", "format", "0", "locale", "args"],
        ),
        (
            "_vscwprintf_p_l",
            "vswprintf_p_l_opt",
            vec!["NULL", "INT_MAX", "format", "0", "locale", "args"],
        ),
    ] {
        if let Some(x) = fwd.get(wrapper) {
            if x.callee != delegate
                || x.args.iter().map(String::as_str).collect::<Vec<_>>() != want
            {
                findings.push(format!("{wrapper}: {} no longer forwards to {delegate}({}) (now {}({})) — the shim's substitution is no longer an identity",PathName::base(ref_name),want.join(", "),x.callee,x.args.join(", ")));
                continue;
            }
            let keep: Option<Vec<_>> = x
                .params
                .iter()
                .map(|p| want.iter().position(|v| v == p))
                .collect();
            let Some(keep) = keep else {
                findings.push(format!(
                    "{wrapper}: forwards something other than its own parameters"
                ));
                continue;
            };
            let fixed = (0..want.len())
                .filter(|i| !keep.contains(i))
                .map(|i| (i, want[i].to_string()))
                .collect();
            rewrites.push((delegate.into(), wrapper.into(), keep, fixed));
        }
    }
    let needs_vsnprintf = rf.values().any(|x| x.callee == "vsnprintf");
    if needs_vsnprintf && stdio.is_some_and(|s| !s.contains("#define vsnprintf _vsnprintf")) {
        findings.push("sdk/include/crt/stdio.h no longer defines vsnprintf -> _vsnprintf; the shim calls _vsnprintf directly where wcs.c writes vsnprintf".into());
    }
    for (name, sh) in &sub {
        let Some(r) = rf.get(name) else {
            findings.push(format!(
                "{name}: defined in the shim but not in {}",
                PathName::base(ref_name)
            ));
            continue;
        };
        if sh.params != r.params {
            findings.push(format!(
                "{name}: parameter names differ — shim({}) vs {}({})",
                sh.params.join(", "),
                PathName::base(ref_name),
                r.params.join(", ")
            ));
            continue;
        }
        let mut rc = r.callee.clone();
        let mut ra = r.args.clone();
        if rc == "vsnprintf" {
            rc = "_vsnprintf".into()
        }
        rewrites.sort_by_key(|x| std::cmp::Reverse(x.3.len()));
        for (src, dst, keep, fixed) in &rewrites {
            if rc == *src
                && ra.len() == keep.len() + fixed.len()
                && fixed.iter().all(|(i, v)| ra[*i] == *v)
            {
                rc = dst.clone();
                ra = keep.iter().map(|i| ra[*i].clone()).collect();
                break;
            }
        }
        let (v_sub, anchor_sub) = body_facts(shim_text, name);
        let (v_ref, anchor_ref) = body_facts(ref_text, name);
        let a_sub = canon(&sh.args, &v_sub);
        let a_ref = canon(&ra, &v_ref);
        if anchor_sub != anchor_ref {
            findings.push(format!("{name}: va_start anchored on {}, {} anchors on {} — every variadic argument shifts by one slot",py_optional(&anchor_sub),PathName::base(ref_name),py_optional(&anchor_ref)));
        }
        if rc != sh.callee {
            findings.push(format!(
                "{name}: delegates to {}, {} delegates to {rc}",
                sh.callee,
                PathName::base(ref_name)
            ));
        } else if a_sub != a_ref {
            findings.push(format!(
                "{name}: argument drift — shim {}({}) vs {} {}({})",
                sh.callee,
                a_sub.join(", "),
                PathName::base(ref_name),
                rc,
                a_ref.join(", ")
            ));
        }
    }
    for n in rf.keys() {
        if !sub.contains_key(n) {
            findings.push(format!(
                "{n}: in {} but MISSING from the shim — its export stays on the C engine",
                PathName::base(ref_name)
            ));
        }
    }
    let gated_ref = gated_in(&strip_comments(global_wcs));
    let gated_sub = gated_in(&strip_comments(shim_text));
    let defs: BTreeSet<_> = SHIM_DEF
        .captures_iter(shim_text)
        .map(|m| m[1].to_owned())
        .collect();
    for n in gated_ref.intersection(&defs) {
        if !gated_sub.contains(n) {
            findings.push(format!("{n}: _MSVCR_VER-gated in {} but UNGATED in the shim — adds a symbol this vintage does not have",PathName::base(ref_name)));
        }
    }
    for n in gated_sub.difference(&gated_ref) {
        findings.push(format!(
            "{n}: gated in the shim but not in {} — export lost",
            PathName::base(ref_name)
        ));
    }
    findings
        .into_iter()
        .map(|x| format!("{shim_name}: {x}"))
        .collect()
}
static VA_SECTION: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?m)^// ---- (\S+) \(\d+\) ----$").unwrap());
static VA_SIG: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"^// int (\w+)\s*\((.*)\)\s*$").unwrap());
static VA_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"^va_entry!\((\w+) => \|a\| -> \w+ \{ (.*) \}\);$").unwrap()
});
static VA_CALL: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"crate::(?:\w+::)*(\w+)\(").unwrap());
static VA_GET: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"^a\.get\((\d+)\)$").unwrap());
static VA_VA: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"^a\.va\((\d+)\)$").unwrap());
/// The `// ---- <shim> (N) ----` section of va_entries.rs as the C `WINAPIV` shells it was
/// generated from: each one-line `va_entry!` under its `// int name(params)` signature
/// comment becomes `va_start(valist, <param before a.va(n)>); retval = callee(args);`, with
/// `a.get(i)` named by the signature, `a.va(n)` as `valist`, and the Rust spellings of
/// `INT_MAX`/`NULL` mapped back. A line it cannot read is rendered as a body with no call,
/// so the comparison reports that export instead of passing it.
fn va_entries_as_c(text: &str, shim: &str) -> Option<String> {
    let start = VA_SECTION
        .captures_iter(text)
        .find(|m| &m[1] == shim)?
        .get(0)?
        .end();
    let end = VA_SECTION.find_at(text, start).map_or(text.len(), |m| m.start());
    let mut out = String::new();
    let mut sig: Option<(String, String)> = None;
    for line in text[start..end].lines() {
        if let Some(m) = VA_SIG.captures(line) {
            sig = Some((m[1].to_owned(), m[2].to_owned()));
            continue;
        }
        let Some(m) = VA_ENTRY.captures(line) else { continue };
        let Some((sname, params)) = sig.take().filter(|(n, _)| n == &m[1]) else {
            out.push_str(&format!("int WINAPIV {}(...)\n{{\n}}\n\n", &m[1]));
            continue;
        };
        let names: Vec<String> = split_args(&params)
            .iter()
            .filter(|a| !matches!(a.trim(), "..." | "void" | ""))
            .filter_map(|a| IDENT.find_iter(a).last().map(|x| x.as_str().to_owned()))
            .collect();
        let body = &m[2];
        let call = VA_CALL.captures(body).and_then(|c| {
            let open = c.get(0)?.end() - 1;
            let close = close_match(body, open, '(', ')')?;
            Some((c[1].to_owned(), split_args(&body[open + 1..close])))
        });
        let mut anchor = None;
        let args: Option<Vec<String>> = call.as_ref().map(|(_, args)| {
            args.iter()
                .map(|a| {
                    let a = a.trim().trim_end_matches(" as _").trim();
                    if let Some(g) = VA_GET.captures(a) {
                        names.get(g_usize(&g[1])).cloned().unwrap_or_else(|| a.to_owned())
                    } else if let Some(v) = VA_VA.captures(a) {
                        anchor = g_usize(&v[1]).checked_sub(1).and_then(|k| names.get(k).cloned());
                        "valist".to_owned()
                    } else {
                        match a {
                            "i32::MAX" => "INT_MAX".to_owned(),
                            "core::ptr::null_mut()" | "core::ptr::null()" => "NULL".to_owned(),
                            // msvcrt's stdio.h: stdin/stdout/stderr are &__iob_func()[0..2].
                            "crate::msvcrt::file::__iob_func()" => "stdin".to_owned(),
                            "crate::msvcrt::file::__iob_func().add(1)" => "stdout".to_owned(),
                            "crate::msvcrt::file::__iob_func().add(2)" => "stderr".to_owned(),
                            other => other.to_owned(),
                        }
                    }
                })
                .collect()
        });
        out.push_str(&format!("int WINAPIV {sname}({params})\n{{\n    va_list valist;\n"));
        if let Some(a) = &anchor {
            out.push_str(&format!("    va_start(valist, {a});\n"));
        }
        if let (Some((callee, _)), Some(args)) = (&call, &args) {
            out.push_str(&format!("    retval = {callee}({});\n", args.join(", ")));
        }
        out.push_str("}\n\n");
    }
    Some(out)
}
/// The thunks va_entries.rs writes by hand above its first generated section (the `_open`
/// family, whose optional `pmode` is read only for `_O_CREAT`): they are not one-line
/// transcriptions, so the rule counts them as present rather than rendering them.
fn hand_written(text: &str) -> BTreeSet<String> {
    let head = VA_SECTION.find(text).map_or(text, |m| &text[..m.start()]);
    VA_HAND
        .captures_iter(head)
        .map(|m| m[1].to_owned())
        .collect()
}
static VA_HAND: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?m)^va_entry!\((\w+) =>").unwrap());
fn g_usize(s: &str) -> usize {
    s.parse().unwrap_or(usize::MAX)
}
struct PathName;
impl PathName {
    fn base(p: &str) -> &str {
        p.rsplit('/').next().unwrap_or(p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    const WCS_FIX: &str = r#"int WINAPIV _snprintf(char *str, size_t len, const char *format, ...)
{
    int retval;
    va_list valist;
    va_start(valist, format);
    retval = vsnprintf(str, len, format, valist);
    va_end(valist);
    return retval;
}

int WINAPIV _snprintf_s_l(char *str, size_t len, size_t count,
        const char *format, _locale_t locale, ...)
{
    int retval;
    va_list valist;
    va_start(valist, locale);
    retval = _vsnprintf_s_l(str, len, count, format, locale, valist);
    va_end(valist);
    return retval;
}
"#;
    const SHIM_GOOD: &str = r#"int WINAPIV _snprintf(char *str, size_t len, const char *format, ...)
{
    int retval;
    va_list valist;
    va_start(valist, format);
    retval = _vsnprintf(str, len, format, valist);
    va_end(valist);
    return retval;
}

int WINAPIV _snprintf_s_l(char *str, size_t len, size_t count,
        const char *format, _locale_t locale, ...)
{
    int retval;
    va_list valist;
    va_start(valist, locale);
    retval = _vsnprintf_s_l(str, len, count, format, locale, valist);
    va_end(valist);
    return retval;
}
"#;
    const SHIM_STDIO: &str = "#define vsnprintf _vsnprintf\n";
    #[test]
    fn control_bad_and_good_pairs() {
        let bad = SHIM_GOOD.replace(
            "_vsnprintf_s_l(str, len, count,",
            "_vsnprintf_s_l(str, count, len,",
        );
        let findings = check_pair(
            "wcs.c",
            WCS_FIX,
            "rust_varargs_shim.c",
            &bad,
            Some(SHIM_STDIO),
            WCS_FIX,
        );
        assert!(
            findings
                .iter()
                .any(|x| x.contains("rust_varargs_shim.c: _snprintf_s_l: argument drift")),
            "{findings:?}"
        );
        assert!(check_pair(
            "wcs.c",
            WCS_FIX,
            "rust_varargs_shim.c",
            SHIM_GOOD,
            Some(SHIM_STDIO),
            WCS_FIX
        )
        .is_empty());
    }
    const VAE_GOOD: &str = r#"
va_entry!(_open => |a| -> i32 { 0 });

// ---- rust_varargs_shim.c (2) ----
// int _snprintf(char *str, size_t len, const char *format, ...)
va_entry!(_snprintf => |a| -> i32 { crate::printf_shells::_vsnprintf(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.va(3) as _) as _ });
// int _snprintf_s_l(char *str, size_t len, size_t count, const char *format, _locale_t locale, ...)
va_entry!(_snprintf_s_l => |a| -> i32 { crate::printf_shells::_vsnprintf_s_l(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.get(3) as _, a.get(4) as _, a.va(5) as _) as _ });
"#;
    #[test]
    fn va_entries_render_control() {
        let run = |vae: &str| {
            let c = va_entries_as_c(vae, "rust_varargs_shim.c").expect("section");
            check_pair("wcs.c", WCS_FIX, "va_entries.rs", &c, Some(SHIM_STDIO), WCS_FIX)
        };
        assert!(run(VAE_GOOD).is_empty(), "{:?}", run(VAE_GOOD));
        // swapped len/count: argument drift
        let swapped = VAE_GOOD.replace("a.get(1) as _, a.get(2) as _, a.get(3) as _, a.get(4)", "a.get(2) as _, a.get(1) as _, a.get(3) as _, a.get(4)");
        assert!(run(&swapped).iter().any(|x| x.contains("_snprintf_s_l: argument drift")), "{:?}", run(&swapped));
        // va_list taken one slot early: the anchor moves off `locale`
        let early = VAE_GOOD.replace("a.get(4) as _, a.va(5)", "a.get(4) as _, a.va(4)");
        assert!(run(&early).iter().any(|x| x.contains("_snprintf_s_l: va_start anchored on format")), "{:?}", run(&early));
        // an entry dropped from the section
        let dropped: String = VAE_GOOD.lines().filter(|l| !l.contains("_snprintf =>")).collect::<Vec<_>>().join("\n");
        assert!(run(&dropped).iter().any(|x| x.contains("_snprintf: in wcs.c but MISSING")), "{:?}", run(&dropped));
        assert_eq!(hand_written(VAE_GOOD).into_iter().collect::<Vec<_>>(), ["_open"]);
    }
    #[test]
    fn wide_count_wrappers_require_matching_fixed_arguments_and_locale() {
        let reference = r#"
int CDECL _vscwprintf(const wchar_t *format, va_list args)
{ return _vsnwprintf(NULL, INT_MAX, format, args); }
int CDECL _vscwprintf_l(const wchar_t *format, _locale_t locale, va_list args)
{ return _vsnwprintf_l(NULL, INT_MAX, format, locale, args); }
int WINAPIV _scwprintf(const wchar_t *format, ...)
{ va_list ap; va_start(ap, format); return _vsnwprintf(NULL, INT_MAX, format, ap); }
int WINAPIV _scwprintf_l(const wchar_t *format, _locale_t locale, ...)
{ va_list ap; va_start(ap, locale); return _vsnwprintf_l(NULL, INT_MAX, format, locale, ap); }
"#;
        let thunks = r#"
int WINAPIV _scwprintf(const wchar_t *format, ...)
{ va_list ap; va_start(ap, format); return _vscwprintf(format, ap); }
int WINAPIV _scwprintf_l(const wchar_t *format, _locale_t locale, ...)
{ va_list ap; va_start(ap, locale); return _vscwprintf_l(format, locale, ap); }
"#;
        let run = |r: &str, t: &str| check_pair(WCS, r, VAE, t, None, r);
        assert!(run(reference, thunks).is_empty());
        for (r, t, reason) in [
            (
                reference.replace("INT_MAX, format, args", "0, format, args"),
                thunks.into(),
                "no longer forwards",
            ),
            (
                reference.replace("INT_MAX, format, ap", "0, format, ap"),
                thunks.into(),
                "_scwprintf: delegates to",
            ),
            (
                reference.into(),
                thunks.replace("format, locale, ap", "locale, format, ap"),
                "_scwprintf_l: argument drift",
            ),
        ] {
            let findings = run(&r, &t);
            assert!(findings.iter().any(|s| s.contains(reason)), "{findings:?}");
        }
    }

    #[test]
    fn cached_shim_cannot_mask_the_rust_thunks() {
        let files = vec![
            SourceFile::new(WCS.into(), WCS_FIX.into()),
            SourceFile::new(STDIO.into(), SHIM_STDIO.into()),
            SourceFile::new(
                ".cache/proof/dhcpcsvc/rust_varargs_shim.c".into(),
                SHIM_GOOD.into(),
            ),
            SourceFile::new(VAE.into(), VAE_GOOD.replace("a.va(5)", "a.va(4)")),
        ];
        let findings = VarargsShimParity
            .run(&Corpus::new(".".into(), files))
            .unwrap();
        assert!(
            findings.iter().any(
                |s| s.contains(VAE) && s.contains("_snprintf_s_l: va_start anchored on format")
            ),
            "{findings:?}"
        );
        assert!(findings.iter().all(|s| !s.contains(".cache/")));
    }

    #[test]
    fn unrelated_shim_cannot_hide_a_missing_thunk_file() {
        let c = Corpus::new(
            ".".into(),
            vec![
                SourceFile::new(WCS.into(), WCS_FIX.into()),
                SourceFile::new(".cache/proof/rust_varargs_shim.c".into(), SHIM_GOOD.into()),
            ],
        );
        assert_eq!(
            VarargsShimParity.run(&c).unwrap(),
            [format!("{VAE}: missing")]
        );
    }

    #[test]
    fn explicitly_requested_fixture_wins_over_shipping_sources() {
        let c = Corpus::new(
            ".".into(),
            vec![
                SourceFile::new(VAE.into(), String::new()),
                SourceFile::new("fixture/wcs.c".into(), WCS_FIX.into()),
                SourceFile::new("fixture/rust_varargs_shim.c".into(), SHIM_GOOD.into()),
                SourceFile::new("fixture/stdio.h".into(), SHIM_STDIO.into()),
            ],
        )
        .with_explicit_paths(vec!["fixture".into()]);
        assert_eq!(VarargsShimParity.run(&c).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn corpus_fixture_control() {
        let bad = SHIM_GOOD.replace(
            "_vsnprintf_s_l(str, len, count,",
            "_vsnprintf_s_l(str, count, len,",
        );
        let c = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new("wcs.c".into(), WCS_FIX.into()),
                SourceFile::new("rust_varargs_shim.c".into(), bad),
                SourceFile::new("stdio.h".into(), SHIM_STDIO.into()),
            ],
        );
        assert!(VarargsShimParity
            .run(&c)
            .unwrap()
            .iter()
            .any(|x| x.contains("rust_varargs_shim.c: _snprintf_s_l")));
    }
}
