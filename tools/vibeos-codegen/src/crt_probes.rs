//! Compiler-derived msvcrt reference constants and layout assertions.
//!
//! The embedded specifications preserve the Python generators' ordered probes
//! and output text. All values are obtained from the current worktree's headers.
use crate::probe::{harvest, Recipe};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

fn spec(kind: &str) -> Result<Value, String> {
    let source = match kind {
        "msvcrt-consts" => include_str!("msvcrt-consts.json"),
        "seh-layout" => include_str!("seh-layout.json"),
        _ => return Err(format!("unknown CRT probe kind: {kind}")),
    };
    serde_json::from_str(source).map_err(|e| format!("invalid {kind} specification: {e}"))
}

fn string(v: &Value) -> Result<String, String> {
    v.as_str()
        .map(str::to_owned)
        .ok_or_else(|| "expected string in CRT probe specification".into())
}
fn strings(v: &Value) -> Result<Vec<String>, String> {
    v.as_array()
        .ok_or("expected array in CRT probe specification")?
        .iter()
        .map(string)
        .collect()
}
fn pairs(v: &Value) -> Result<Vec<(String, String)>, String> {
    v.as_array()
        .ok_or("expected array in CRT probe specification")?
        .iter()
        .map(|entry| {
            let pair = entry
                .as_array()
                .ok_or("expected pair in CRT probe specification")?;
            if pair.len() != 2 {
                return Err("expected two elements in CRT probe specification pair".into());
            }
            Ok((string(&pair[0])?, string(&pair[1])?))
        })
        .collect()
}

pub fn recipe(kind: &str) -> Result<Recipe, String> {
    let s = spec(kind)?;
    Ok(Recipe {
        arch: string(&s["arch"])?,
        includes: strings(&s["includes"])?,
        include_dirs: strings(&s["include_dirs"])?,
        defines: strings(&s["defines"])?,
        expressions: pairs(&s["expressions"])?,
    })
}

fn const_literal(v: i64) -> String {
    if v < 0 {
        format!("((int)0x{:08X})", v as u32)
    } else if v > 0x7fff_ffff {
        format!("0x{v:08X}u")
    } else if v > 9 {
        format!("0x{v:08X}")
    } else {
        v.to_string()
    }
}

fn expand(
    template: &str,
    values: &BTreeMap<String, i64>,
    crt_constants: bool,
) -> Result<String, String> {
    let mut rest = template;
    let mut result = String::with_capacity(template.len());
    while let Some(start) = rest.find("{{") {
        result.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        let end = rest
            .find("}}")
            .ok_or("unterminated CRT probe template placeholder")?;
        let key = &rest[..end];
        let v = values
            .get(key)
            .ok_or_else(|| format!("missing CRT probe value: {key}"))?;
        if crt_constants && key.starts_with("const:") {
            result.push_str(&const_literal(*v));
        } else {
            result.push_str(&v.to_string());
        }
        rest = &rest[end + 2..];
    }
    if rest.contains("}}") {
        return Err("unexpected closing CRT probe template placeholder".into());
    }
    result.push_str(rest);
    Ok(result)
}

/// The second arch msvcrt_crt_layout.h is measured for: the msvcrt-difftest harness also runs
/// on an i686 host target (x64-primary-plan.md step 7 grades the 32-bit floats there), where
/// pointer-bearing structs (FILE, ioinfo, ...) have their i386 layout.
pub const LAYOUT_ALSO: &str = "i386";
const LAYOUT_HEADER: &str = "msvcrt_crt_layout.h";
const LAYOUT_GUARD: &str = "#define MSVCRT_DIFFTEST_CRT_LAYOUT_H\n";
const LAYOUT_END: &str = "#endif /* MSVCRT_DIFFTEST_CRT_LAYOUT_H */";

/// `kind`'s recipe for another arch: the same probes against that arch's generated headers.
pub fn recipe_for(kind: &str, arch: &str) -> Result<Recipe, String> {
    let mut r = recipe(kind)?;
    let from = format!("build-{}/", r.arch);
    r.include_dirs = r
        .include_dirs
        .iter()
        .map(|d| d.replacen(&from, &format!("build-{arch}/"), 1))
        .collect();
    r.arch = arch.to_owned();
    Ok(r)
}

/// The layout header's asserts once per measured arch, selected by the host compiler's
/// target. Any other target is an `#error`: an unmeasured layout must not pass by default.
fn two_arch_layout(
    template: &str,
    amd64: &BTreeMap<String, i64>,
    i386: &BTreeMap<String, i64>,
) -> Result<String, String> {
    let head = template
        .find(LAYOUT_GUARD)
        .map(|i| i + LAYOUT_GUARD.len())
        .ok_or("msvcrt_crt_layout.h template has no include guard")?;
    let tail = template
        .rfind(LAYOUT_END)
        .ok_or("msvcrt_crt_layout.h template has no closing guard")?;
    let body = &template[head..tail];
    Ok(format!(
        "{}\n#if defined(__x86_64__)\n{}#elif defined(__i386__)\n{}#else\n\
         #error \"msvcrt_crt_layout.h: no layout measured for this target\"\n#endif\n\n{}",
        &template[..head],
        expand(body, amd64, false)?,
        expand(body, i386, false)?,
        &template[tail..]
    ))
}

pub fn render(kind: &str, values: &BTreeMap<String, i64>) -> Result<Vec<(String, String)>, String> {
    render_with(kind, values, None)
}

/// As `render`, plus, for msvcrt-consts, the i386 harvest (`LAYOUT_ALSO`): the layout header
/// then pins both arches. The constants header stays single, so a constant that differs
/// between the arches is refused rather than silently taken from amd64.
pub fn render_with(
    kind: &str,
    values: &BTreeMap<String, i64>,
    also: Option<&BTreeMap<String, i64>>,
) -> Result<Vec<(String, String)>, String> {
    let s = spec(kind)?;
    if let Some(also) = also {
        let differ: Vec<&String> = values
            .iter()
            .filter(|(k, v)| k.starts_with("const:") && also.get(*k).is_some_and(|a| a != *v))
            .map(|(k, _)| k)
            .collect();
        if !differ.is_empty() {
            return Err(format!(
                "constants differ between amd64 and {LAYOUT_ALSO}: {differ:?}; \
                 msvcrt_crt_consts.h is single-arch"
            ));
        }
    }
    // Refuse incomplete harvests even if a missing expression is not currently rendered.
    for (key, _) in pairs(&s["expressions"])? {
        if !values.contains_key(&key) {
            return Err(format!("missing CRT probe value: {key}"));
        }
    }
    pairs(&s["outputs"])?
        .into_iter()
        .map(|(path, template)| {
            let constants = kind == "msvcrt-consts" && path.ends_with("msvcrt_crt_consts.h");
            if let (Some(also), true) = (also, path.ends_with(LAYOUT_HEADER)) {
                return Ok((path, two_arch_layout(&template, values, also)?));
            }
            Ok((path, expand(&template, values, constants)?))
        })
        .collect()
}

pub fn generate(root: &Path, kind: &str) -> Result<Vec<(String, String)>, String> {
    let values = harvest(root, &recipe(kind)?)?;
    if kind == "msvcrt-consts" {
        // Only what the layout header pins (and the constants, for the cross-arch check):
        // the Win64 EH probes behind msvcrt_cpp_layout.h (RUNTIME_FUNCTION, ...) have no
        // i386 meaning, and that header stays amd64-only.
        let s = spec(kind)?;
        let layout = pairs(&s["outputs"])?
            .into_iter()
            .find(|(p, _)| p.ends_with(LAYOUT_HEADER))
            .map(|(_, t)| t)
            .ok_or("msvcrt-consts has no msvcrt_crt_layout.h output")?;
        let mut r = recipe_for(kind, LAYOUT_ALSO)?;
        r.expressions
            .retain(|(k, _)| k.starts_with("const:") || layout.contains(&format!("{{{{{k}}}}}")));
        let also = harvest(root, &r)?;
        return render_with(kind, &values, Some(&also));
    }
    render(kind, &values)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_kind_and_missing_values() {
        assert!(recipe("bad").is_err());
        assert!(render("seh-layout", &BTreeMap::new())
            .unwrap_err()
            .contains("missing CRT probe value"));
        assert!(expand("{{missing}}", &BTreeMap::new(), false).is_err());
        assert!(expand("{{broken", &BTreeMap::new(), false).is_err());
    }
    #[test]
    fn python_generator_fixture_parity() {
        for (kind, fixture) in [
            ("msvcrt-consts", include_str!("msvcrt-consts-fixture.json")),
            ("seh-layout", include_str!("seh-layout-fixture.json")),
        ] {
            let data: Value = serde_json::from_str(fixture).unwrap();
            let values = serde_json::from_value(data["values"].clone()).unwrap();
            let expected: Vec<(String, String)> =
                serde_json::from_value(data["outputs"].clone()).unwrap();
            assert_eq!(render(kind, &values).unwrap(), expected);
        }
    }
    #[test]
    fn the_layout_header_pins_each_arch_and_refuses_others() {
        let data: Value =
            serde_json::from_str(include_str!("msvcrt-consts-fixture.json")).unwrap();
        let amd64: BTreeMap<String, i64> = serde_json::from_value(data["values"].clone()).unwrap();
        let mut i386 = amd64.clone();
        i386.insert("off:FILE:_cnt".into(), 4); // the fixture's synthetic values never use 4
        let out = render_with("msvcrt-consts", &amd64, Some(&i386)).unwrap();
        let (_, layout) = out.iter().find(|(p, _)| p.ends_with(LAYOUT_HEADER)).unwrap();
        let x64 = layout.find("#if defined(__x86_64__)").unwrap();
        let x86 = layout.find("#elif defined(__i386__)").unwrap();
        let other = layout.find("#error").unwrap();
        assert!(x64 < x86 && x86 < other);
        let cnt = format!("_cnt) == {},", amd64["off:FILE:_cnt"]);
        assert!(layout[x64..x86].contains(&cnt), "{cnt}");
        assert!(layout[x86..other].contains("_cnt) == 4,"));
        assert!(layout.trim_end().ends_with(LAYOUT_END));
        // A constant that differs by arch is refused: the consts header is single-arch.
        let key = amd64.keys().find(|k| k.starts_with("const:")).unwrap().clone();
        i386.insert(key, amd64[amd64.keys().find(|k| k.starts_with("const:")).unwrap()] + 1);
        assert!(render_with("msvcrt-consts", &amd64, Some(&i386))
            .unwrap_err()
            .contains("constants differ"));
    }
    #[test]
    fn constant_signedness_and_formats() {
        assert_eq!(const_literal(-1073741819), "((int)0xC0000005)");
        assert_eq!(const_literal(4294967295), "0xFFFFFFFFu");
        assert_eq!(const_literal(10), "0x0000000A");
        assert_eq!(const_literal(9), "9");
    }
}
