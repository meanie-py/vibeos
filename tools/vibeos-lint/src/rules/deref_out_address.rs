//! An out-pointer accessor DEREFERENCED and then cast back to an out-pointer.
//!
//! rshell's CQuickLaunchBand::ResizeBorderDW came back from translation as
//! `punk.QueryInterface(&IID_IDeskBand, (*pIDB.GetAddressOf()) as *mut *mut c_void)`: the C++
//! `IID_PPV_ARG(IDeskBand, &pIDB)` takes the ADDRESS of the CComPtr's slot, but the `*` reads the
//! slot instead -- a fresh CComPtr's null -- and the cast makes that null the out-pointer, so
//! QueryInterface writes the interface through address 0. It compiles on every arch, and the
//! cast hides the type change. `GetAddressOf()` already is the `T**` the callee wants: pass it
//! as is.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct DerefOutAddress;
const INPUTS: &[SourceSet] = &[SourceSet::tree("deref-out-rust", &["sdk/lib/rust"], &["rs"], &[])
    .with_pruning(&["target", "tests", "examples", "benches"])];
static DEREF_OUT: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\(\s*\*\s*[\w.()*]*?\.GetAddressOf\(\)\s*\)\s*as\s+\*mut\s+\*mut\b")
        .unwrap()
});

impl Rule for DerefOutAddress {
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn name(&self) -> &'static str {
        "scan_deref_out_address"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in corpus.sources("deref-out-rust") {
            let path = f.path.strip_prefix(".").unwrap_or(&f.path);
            out.extend(scan(&path.display().to_string(), &f.text));
        }
        Ok(out)
    }
}
pub fn scan(path: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") || line.contains("nolint: deref-out-address") {
            continue;
        }
        if DEREF_OUT.is_match(line) {
            out.push(format!(
                "{path}:{}: [DEREF_OUT_ADDRESS] `(*x.GetAddressOf()) as *mut *mut _` passes the slot's VALUE (null) as an out-pointer -- the callee writes through it; pass `x.GetAddressOf()`",
                n + 1
            ));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_the_dereferenced_slot_and_nothing_else() {
        let text = "hr = p.QueryInterface(&IID_IDeskBand, (*pIDB.GetAddressOf()) as *mut *mut core::ffi::c_void);\n\
                    hr = p.QueryInterface(&IID_IDeskBand, pIDB.GetAddressOf() as *mut *mut core::ffi::c_void);\n\
                    hr = (*(*this_).m_punk.Get()).QueryInterface(&IID_X, (*(*this_).m_p.GetAddressOf()) as *mut *mut c_void);\n\
                    let v = *pIDB.GetAddressOf();\n\
                    // (*pIDB.GetAddressOf()) as *mut *mut c_void\n";
        let hits = scan("a.rs", text);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert!(hits[0].starts_with("a.rs:1: [DEREF_OUT_ADDRESS]"));
        assert!(hits[1].starts_with("a.rs:3: [DEREF_OUT_ADDRESS]"));
    }
}
