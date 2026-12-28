//! A C zero test (`if (!len) return E_X;`) translated as a comparison with the very error the
//! arm returns (`if len == E_X as u32 { return E_X; }`). It compiles and reads plausibly, but
//! the empty case is never rejected. Five shipped this way: d3dx9 D3DXCreateVolumeTexture-
//! FromFileInMemoryEx, combase WindowsTrimStringEnd, jscript Date_setUTCFullYear, netcfgx
//! INetCfg_fnApply and setupapi CM_Get_Child_Ex.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;
pub struct GuardComparesOwnError;

/// `if <condition> { <statements without a nested block> return <CONST>`
static GUARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bif\s+([^{};]*)\{[^{}]*?\breturn\s*\(?\s*(?:\w+::)*([A-Z][A-Z0-9_]+)\b").unwrap()
});
/// `<name> [as T] == [(]<CONST>`: the left side must be a variable or field, not a call.
static COMPARE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\w+)(?:\s+as\s+[\w:]+)?\s*==\s*\(?\s*(?:\w+::)*([A-Z][A-Z0-9_]+)\b").unwrap()
});
/// Codes only a status can hold. Sentinels (CB_ERR, INVALID_HANDLE_VALUE) are real values.
static ERROR_CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:\w+_)?E_\w+|CR_\w+|ERROR_\w+|STATUS_\w+|RPC_S_\w+|D3D\w*ERR_\w+|D[A-Z]+ERR_\w+)$")
        .unwrap()
});
/// A variable that holds a status: `hr == E_PENDING` is a real test.
static STATUS_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:hr|hres|ret|retval|rc|res|result|status|err|error|code)(?:_?\d+)?$|^(?:r|st)$")
        .unwrap()
});
static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)//[^\n]*|/\*.*?\*/").unwrap());

fn scan_text(text: &str) -> Vec<(usize, String, String)> {
    let code = COMMENT.replace_all(text, |m: &regex::Captures<'_>| {
        m[0].chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' })
            .collect::<String>()
    });
    let mut out = vec![];
    for guard in GUARD.captures_iter(&code) {
        let condition = guard.get(1).unwrap();
        for m in COMPARE.captures_iter(condition.as_str()) {
            let name = m.get(1).unwrap();
            // `f(x) as u32 == E_X`: the match starts at the cast's type, so this is a call.
            let cast_type = condition.as_str()[..name.start()].trim_end().ends_with(" as");
            if m[2] != guard[2]
                || cast_type
                || !ERROR_CODE.is_match(&m[2])
                || STATUS_NAME.is_match(name.as_str())
            {
                continue;
            }
            let at = condition.start() + name.start();
            let line = code[..at].matches('\n').count() + 1;
            out.push((line, name.as_str().to_owned(), m[2].to_owned()));
        }
    }
    out
}

impl Rule for GuardComparesOwnError {
    fn name(&self) -> &'static str {
        "scan_guard_compares_own_error"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            if f.path.to_string_lossy().contains("/target/") {
                continue;
            }
            for (line, name, code) in scan_text(&f.text) {
                out.push(format!("{}:{line}: [GUARD_COMPARES_OWN_ERROR] `{name} == {code}` guards `return {code}` -- the C tests `!{name}`; compare with 0/null", f.path.display()));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(text: &str) -> Vec<(usize, String)> {
        scan_text(text).into_iter().map(|(l, n, _)| (l, n)).collect()
    }
    #[test]
    fn the_five_shipped_shapes_fire() {
        let text = "if d.is_null() || data_size == (D3DERR_INVALIDCALL) as u32 || v.is_null() {\n return D3DERR_INVALIDCALL;\n}\nif (*priv2).header.length == E_INVALIDARG as UINT32 { return E_INVALIDARG; }\nif argc == JS_E_MISSING_ARG as core::ffi::c_uint { return JS_E_MISSING_ARG; }\nif (*This).bInitialized == (NETCFG_E_NOT_INITIALIZED) as i32 { return (NETCFG_E_NOT_INITIALIZED) as i32; }\nif BindingHandle == CR_FAILURE as RPC_BINDING_HANDLE { return CR_FAILURE as CONFIGRET; }\n";
        assert_eq!(
            names(text),
            [(1, "data_size"), (4, "length"), (5, "argc"), (6, "bInitialized"), (7, "BindingHandle")]
                .map(|(l, n)| (l, n.to_owned()))
        );
    }
    #[test]
    fn status_variables_and_calls_are_not_flagged() {
        assert!(names("if hr == E_NOINTERFACE { return E_NOINTERFACE; }\nif OplockStatus == STATUS_PENDING { return STATUS_PENDING; }\nif hres as u32 == E_ABORT { return E_ABORT; }\nif Set(x) == STG_E_MEDIUMFULL { return STG_E_MEDIUMFULL; }\nif Set(x) as u32 == E_FAIL { return E_FAIL; }\n").is_empty());
    }
    #[test]
    fn sentinels_other_codes_and_comments_are_not_flagged() {
        assert!(names("if count == CB_ERR { return CB_ERR; }\nif len == 0 { return E_INVALIDARG; }\nif len == E_FAIL as u32 { return E_INVALIDARG; }\n// if len == E_FAIL { return E_FAIL; }\n").is_empty());
    }
}
