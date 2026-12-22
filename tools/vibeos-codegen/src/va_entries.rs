//! `codegen va-entries`: a rustconv `rust_varargs_shim.c` -> `va_entries.rs`, one varargs-rust
//! `va_entry!` per C-variadic entry point.
//!
//! The shim's entries are all one shape: `R name(fixed.., ...)` does `va_start(ap, last)` and
//! returns `name_v(fixed.., (void *)&ap)`. `va_entry!`'s naked thunk lays the argument list
//! out contiguously, so the Rust entry reads fixed argument `i` as `a.get(i)` and builds the
//! `va_list` (`a.va(n)`, a plain pointer on every Windows target); `name_v` takes a POINTER to
//! that `va_list`, as it took `&ap`. Return values pass straight through the thunk.
//!
//! Fails loud on anything else: an entry whose body is not that forward, a `_v` without its
//! entry, or a fixed parameter `VaSlots::get` cannot read (a `long long` or `double` takes two
//! slots on i386, and a fixed float travels in a vector register the thunk does not spill).

use std::collections::BTreeMap;

use regex::Regex;

#[derive(Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub ret: String,
    pub params: Vec<(String, String)>,
}

/// A primitive C type as the shim spells it -> its Rust spelling, or why a slot cannot hold it.
pub fn rust_type(c: &str) -> Result<&'static str, String> {
    let t = c.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = t.strip_prefix("const ").unwrap_or(&t);
    if t.contains('*') {
        return Ok("*mut c_void");
    }
    Ok(match t {
        "void" => "()",
        "int" | "long" | "signed int" | "signed long" | "INT" | "LONG" | "HRESULT" => "i32",
        "unsigned int" | "unsigned long" | "unsigned" | "UINT" | "ULONG" | "DWORD" => "u32",
        "short" => "i16",
        "unsigned short" => "u16",
        "char" | "signed char" => "i8",
        "unsigned char" => "u8",
        "size_t" | "__UINTPTR_TYPE__" | "ULONG_PTR" | "SIZE_T" => "usize",
        _ => return Err(format!("`{c}`: no one-slot Rust spelling (va_entry! reads every fixed argument as one pointer-width slot)")),
    })
}

fn split_params(params: &str) -> Result<Vec<(String, String)>, String> {
    let re = Regex::new(r"^(.*?[\s*])([A-Za-z_]\w*)$").unwrap();
    params
        .split(',')
        .map(|p| {
            let p = p.split_whitespace().collect::<Vec<_>>().join(" ");
            let c = re
                .captures(&p)
                .ok_or_else(|| format!("parameter `{p}` has no name"))?;
            Ok((c[2].to_string(), c[1].trim().to_string()))
        })
        .collect()
}

/// File-scope variables the shim defines (kdbg's shim held `const CSTRING KdbPromptStr = {..}`).
fn data_definitions(source: &str) -> Vec<String> {
    let data =
        Regex::new(r"(?m)^([A-Za-z_][^;{}()=#]*?)\b(\w+)\s*(?:\[[^\]]*\]\s*)*(?:=|;)").unwrap();
    data.captures_iter(source)
        .filter(|d| {
            let first = d[1].split_whitespace().next().unwrap_or("");
            // A lone word is a macro line; `struct X;` only declares a tag.
            let tag = matches!(first, "struct" | "union" | "enum")
                && d[1].split_whitespace().count() == 1;
            !matches!(first, "" | "typedef" | "extern") && !tag
        })
        .map(|d| d[2].to_string())
        .collect()
}

/// Every entry of the shim, checked against the one shape it may have.
pub fn parse(shim: &str) -> Result<Vec<Entry>, String> {
    let no_comments = Regex::new(r"(?s)/\*.*?\*/").unwrap().replace_all(shim, "");
    let flat = no_comments.split_whitespace().collect::<Vec<_>>().join(" ");
    let decl =
        Regex::new(r"extern ([\w ]+?\**) ?([A-Za-z_]\w*)_v\(([^()]*), void \*ap\);").unwrap();
    let mut out = Vec::new();
    let mut seen = BTreeMap::new();
    for c in decl.captures_iter(&flat) {
        let (ret, name) = (c[1].trim().to_string(), c[2].to_string());
        let params = split_params(&c[3])?;
        let last = &params
            .last()
            .ok_or_else(|| format!("{name}: no fixed parameter"))?
            .0;
        let names = params
            .iter()
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let ret_re = regex::escape(&ret)
            .replace(r"\ ", r"\s*")
            .replace(r"\*", r"\s*\*\s*");
        let def = Regex::new(&format!(
            r"{ret_re}\s*(?:__cdecl\s+)?{n}\(([^()]*), \.\.\.\) \{{ va_list ap;(?: {ret_re} r;)? va_start\(ap, {l}\); (r = )?{n}_v\({args}, \(void \*\)&ap\); va_end\(ap\);(?: return r;)? \}}",
            n = regex::escape(&name),
            l = regex::escape(last),
            args = regex::escape(&names),
        ))
        .unwrap();
        let d = def.captures(&flat).ok_or_else(|| {
            format!("{name}: its C entry is not `va_start` + `return {name}_v(.., (void *)&ap)`")
        })?;
        if split_params(&d[1])? != params {
            return Err(format!(
                "{name}: the entry's parameters differ from {name}_v's"
            ));
        }
        if (ret == "void") == d.get(2).is_some() {
            return Err(format!(
                "{name}: the entry's return does not match {name}_v's `{ret}`"
            ));
        }
        if seen.insert(name.clone(), ()).is_some() {
            return Err(format!("{name}: defined twice"));
        }
        out.push(Entry { name, ret, params });
    }
    // Anything else the shim DEFINES would vanish with it (pcix's shim also carried a
    // `vibeos_vsprintf` helper, and deleting it was an i386 link failure): refuse by name.
    let defs = Regex::new(r"(?m)^[A-Za-z_][^;{}()]*?\b(\w+)\s*\(([^;{}]*)\)\s*\{").unwrap();
    let others: Vec<String> = defs
        .captures_iter(&no_comments)
        .filter(|d| !d[2].contains("...") && !d[1].starts_with("vibeos_va_arg_"))
        .map(|d| d[1].to_string())
        .chain(data_definitions(&no_comments))
        .collect();
    if !others.is_empty() {
        return Err(format!(
            "the shim also defines {}: not a `...` entry or a vibeos_va_arg_* puller, so it \
             needs a Rust home before the shim can go",
            others.join(", ")
        ));
    }
    let entries = Regex::new(r"\.\.\.\)\s*\{")
        .unwrap()
        .find_iter(&flat)
        .count();
    if entries != out.len() {
        return Err(format!(
            "{entries} variadic definition(s) but {} `_v` forward(s): convert the rest by hand",
            out.len()
        ));
    }
    if out.is_empty() {
        return Err("no `_v` forward in the shim".into());
    }
    Ok(out)
}

/// The Rust module replacing `shim_path` (named in its header).
pub fn emit(shim: &str, shim_path: &str) -> Result<String, String> {
    let entries = parse(shim)?;
    let mut decls = String::new();
    let mut body = String::new();
    for e in &entries {
        let ret = rust_type(&e.ret)?;
        let n = e.params.len();
        let typed = e
            .params
            .iter()
            .map(|(p, t)| Ok(format!("{p}: {}", rust_type(t)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let arrow = if ret == "()" {
            String::new()
        } else {
            format!(" -> {ret}")
        };
        decls.push_str(&format!(
            "    fn {}_v({}, ap: *mut c_void){arrow};\n",
            e.name,
            typed.join(", ")
        ));
        let c_params = e
            .params
            .iter()
            .map(|(p, t)| format!("{t} {p}"))
            .collect::<Vec<_>>()
            .join(", ");
        let args = (0..n)
            .map(|i| format!("a.get({i}) as _"))
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!(
            "// {} {}({c_params}, ...)\nva_entry!({} => |a| -> {ret} {{\n    let mut va = a.va({n});\n    {}_v({args}, &mut va as *mut _ as *mut c_void)\n}});\n",
            e.ret, e.name, e.name, e.name
        ));
    }
    Ok(format!(
        "//! The module's C-variadic entry points, as varargs-rust `va_entry!` thunks over their\n\
         //! Rust `_v` twins. GENERATED by `tools/codegen va-entries` from {shim_path}, which\n\
         //! this replaces: stable Rust cannot `va_start`, and the thunk lays the argument list\n\
         //! out contiguously instead, so fixed argument i is `a.get(i)` and the `va_list` after n\n\
         //! fixed ones is `a.va(n)`. Each `_v` takes a POINTER to that list, as it took `&ap`.\n\
         //! The `vibeos_va_arg_*` pullers come from varargs-rust's `rust-pullers` feature.\n\
         #![cfg(target_os = \"windows\")]\n#![allow(non_snake_case, clippy::missing_safety_doc)]\n\n\
         use core::ffi::c_void;\nuse varargs_rust::va_entry;\n\n\
         extern \"C\" {{\n{decls}}}\n\n{body}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIM: &str = r#"
/* x */
#include <stdarg.h>
int vibeos_va_arg_i32(void *app) { return va_arg(*(va_list *)app, int); }
extern int wnsprintfA_v(void * lpOut, int cchLimitIn, void * lpFmt, void *ap);

int __cdecl wnsprintfA(void * lpOut, int cchLimitIn, void * lpFmt, ...)
{
    va_list ap;
    int r;
    va_start(ap, lpFmt);
    r = wnsprintfA_v(lpOut, cchLimitIn, lpFmt, (void *)&ap);
    va_end(ap);
    return r;
}
extern void FT_Message_v(void * format, void *ap);
void __cdecl FT_Message(void * format, ...)
{
    va_list ap;
    va_start(ap, format);
    FT_Message_v(format, (void *)&ap);
    va_end(ap);
}
extern void * msi_build_directory_name_v(unsigned long count, void *ap);
void * __cdecl msi_build_directory_name(unsigned long count, ...)
{
    va_list ap;
    void * r;
    va_start(ap, count);
    r = msi_build_directory_name_v(count, (void *)&ap);
    va_end(ap);
    return r;
}
"#;

    #[test]
    fn the_generated_shape_converts() {
        let out = emit(SHIM, "d/rust_varargs_shim.c").unwrap();
        assert!(out.contains("    fn wnsprintfA_v(lpOut: *mut c_void, cchLimitIn: i32, lpFmt: *mut c_void, ap: *mut c_void) -> i32;\n"));
        assert!(out.contains("va_entry!(wnsprintfA => |a| -> i32 {\n    let mut va = a.va(3);\n    wnsprintfA_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, &mut va as *mut _ as *mut c_void)\n});"));
        assert!(out.contains("va_entry!(FT_Message => |a| -> () {"));
        assert!(out.contains("    fn FT_Message_v(format: *mut c_void, ap: *mut c_void);\n"));
        assert!(out.contains("va_entry!(msi_build_directory_name => |a| -> *mut c_void {"));
        assert!(out.contains(
            "    fn msi_build_directory_name_v(count: u32, ap: *mut c_void) -> *mut c_void;\n"
        ));
    }

    #[test]
    fn a_body_that_does_more_than_forward_is_refused() {
        let bad = SHIM.replace(
            "    FT_Message_v(format, (void *)&ap);",
            "    log(1);\n    FT_Message_v(format, (void *)&ap);",
        );
        assert!(parse(&bad).unwrap_err().contains("FT_Message"));
    }

    #[test]
    fn a_variadic_without_its_forward_is_refused() {
        let extra = format!("{SHIM}\nint other(int a, ...) {{ return 0; }}\n");
        assert!(parse(&extra).unwrap_err().contains("by hand"));
    }

    #[test]
    fn a_helper_the_shim_also_defines_is_refused() {
        let helper = format!(
            "{SHIM}\nint vibeos_vsprintf(char *buffer, const char *format, void *app)\n{{\n    return 0;\n}}\n"
        );
        assert!(parse(&helper)
            .unwrap_err()
            .contains("also defines vibeos_vsprintf"));
    }

    #[test]
    fn data_the_shim_also_defines_is_refused() {
        for (data, name) in [
            ("int msi_flag = 0;", "msi_flag"),
            ("static int counter;", "counter"),
            (
                "const CSTRING KdbPromptStr = { 6, 7, \"kdb:> \" };",
                "KdbPromptStr",
            ),
            ("static const char table[] = { 1, 2 };", "table"),
        ] {
            let err = parse(&format!("{SHIM}\n{data}\n")).unwrap_err();
            assert!(
                err.contains(&format!("also defines {name}")),
                "{data}: {err}"
            );
        }
        let declarations = "typedef int INT;\nextern int elsewhere;\nstruct tag;\n";
        assert!(parse(&format!("{declarations}{SHIM}")).is_ok());
    }

    #[test]
    fn a_two_slot_fixed_parameter_is_refused() {
        let wide = SHIM.replace("unsigned long count", "long long count");
        assert!(emit(&wide, "x").unwrap_err().contains("one-slot"));
    }
}
