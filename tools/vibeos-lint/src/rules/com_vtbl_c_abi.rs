//! A COM vtable slot spelled `extern "C"` outside the bindgen islands.
//!
//! Every method of a COM interface is STDMETHODCALLTYPE: stdcall on i386, the platform C ABI
//! elsewhere. c2rust drops `__stdcall` (it reads the TU for a 64-bit host, where the attribute
//! is a no-op), so a vtable it emits comes back with `extern "C"` slots -- urlmon's uri.c-local
//! IMarshalVtbl had nine. Filled with `extern "C"` methods it compiles on all three arches and
//! only on i386 leaves the callee's arguments on the stack: the hardest kind of bug to grade
//! into. `port resolve` lowers such slots since 2ce2c3a24e7; this proves the tree.
//!
//! A struct counts as a COM vtable when it is named `I<Upper>..Vtbl` and some slot takes
//! `*mut <Iface>` / `*const <Iface>` (the `This` pointer) -- module-private wine tables
//! (`stgmed_obj_vtbl`, ole32's `StorageBaseImplVtbl` -- `void (*Destroy)(StorageBaseImpl*)`)
//! are cdecl in their C and do not match. Islands
//! (`types_*.rs`, `bindgen_*.rs`) are `scan_island_abi_normalized`'s. A table the C really
//! declares cdecl takes `// nolint: com-vtbl-c-abi (<the C declaration>)` on its struct line.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct ComVtblCAbi;

static STRUCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*pub struct (I[A-Z]\w*)Vtbl\s*\{").expect("valid regex"));
static FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*pub (\w+)\s*:").expect("valid regex"));
static C_FN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bextern\s+"C"\s+fn\b"#).expect("valid regex"));
const NOLINT: &str = "nolint: com-vtbl-c-abi";

fn is_island(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.starts_with("types_") || name.starts_with("bindgen_")
}

/// `(line, struct, field)` for each `extern "C"` slot of a COM-shaped `*Vtbl` struct.
fn scan(text: &str) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    for m in STRUCT.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let iface = &m[1];
        let line_start = text[..whole.start()].rfind('\n').map_or(0, |i| i + 1);
        let struct_line_end = text[whole.end()..]
            .find('\n')
            .map_or(text.len(), |i| whole.end() + i);
        if text[line_start..struct_line_end].contains(NOLINT) {
            continue;
        }
        // The body, brace-matched.
        let mut depth = 1usize;
        let mut end = whole.end();
        for (i, c) in text[whole.end()..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = whole.end() + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let body = &text[whole.end()..end];
        let this = Regex::new(&format!(r"\*(?:mut|const)\s+{}\b", regex::escape(iface)))
            .expect("valid regex");
        if !this.is_match(body) {
            continue;
        }
        let first_line = text[..whole.end()].matches('\n').count() + 1;
        let mut field = String::new();
        for (i, line) in body.lines().enumerate() {
            if let Some(f) = FIELD.captures(line) {
                field = f[1].to_owned();
            }
            if C_FN.is_match(line) && !line.trim_start().starts_with("//") {
                out.push((first_line + i, format!("{iface}Vtbl"), field.clone()));
            }
        }
    }
    out
}

impl Rule for ComVtblCAbi {
    fn name(&self) -> &'static str {
        "scan_com_vtbl_c_abi"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in corpus.rust_files() {
            let path = f.path.display().to_string();
            if is_island(&path) {
                continue;
            }
            for (line, st, field) in scan(&f.text) {
                out.push(format!(
                    "{path}:{line}: {st}.{field} is `extern \"C\"` -- a COM slot is STDMETHODCALLTYPE \
                     (stdcall on i386): `extern \"system\"`"
                ));
            }
        }
        out.sort();
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn c2rust_com_vtbl_slots_are_flagged() {
        // urlmon uri.c's IMarshalVtbl, as c2rust emitted it.
        let t = "pub struct IMarshalVtbl {\n    pub QueryInterface: Option<\n        unsafe extern \"C\" fn(*mut IMarshal, *const IID) -> HRESULT,\n    >,\n    pub AddRef: Option<unsafe extern \"C\" fn(*mut IMarshal) -> ULONG>,\n}\n";
        let got = scan(t);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0], (3, "IMarshalVtbl".into(), "QueryInterface".into()));
        assert_eq!(got[1].2, "AddRef");
    }
    #[test]
    fn system_slots_private_tables_and_nolint_pass() {
        let ok = "pub struct IFooVtbl {\n    pub AddRef: Option<unsafe extern \"system\" fn(*mut IFoo) -> ULONG>,\n}\n";
        assert!(scan(ok).is_empty());
        // No `*mut <Iface>` slot: a module-private table, cdecl in its C.
        let private = "pub struct stgmed_objVtbl {\n    pub release: unsafe extern \"C\" fn(*mut stgmed_obj_t),\n}\n";
        assert!(scan(private).is_empty());
        // ole32 storage32.h: a non-interface table whose slots take `This`, cdecl in the C.
        let storage = "pub struct StorageBaseImplVtbl {\n    pub Flush: unsafe extern \"C\" fn(*mut StorageBaseImpl) -> HRESULT,\n}\n";
        assert!(scan(storage).is_empty());
        let waived = "pub struct IBarVtbl { // nolint: com-vtbl-c-abi (bar.h: __cdecl)\n    pub f: Option<unsafe extern \"C\" fn(*mut IBar)>,\n}\n";
        assert!(scan(waived).is_empty());
        assert!(is_island("sdk/lib/rust/x-rust/src/types_i386.rs"));
    }
}
