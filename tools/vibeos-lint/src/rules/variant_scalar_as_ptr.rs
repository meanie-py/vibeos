//! A scalar VARIANT accessor cast to a pointer: the VALUE handed over where C passed its address.
//!
//! C writes `SHSetValueW(.., REG_DWORD, &V_UI4(&v), sizeof(DWORD))`. shlwapi's translated
//! CRegPropertyBag::Write passed `V_UI4!(&mut v) as *const c_void` -- 0xDEADFACE as an
//! address -- and every DWORD write to a registry property bag failed with E_FAIL. Rust
//! accepts an integer-to-pointer `as` cast silently, so only the shape gives it away. The
//! pointer-valued accessors (V_BSTR, V_UNKNOWN, V_DISPATCH, V_BYREF, ...) are not flagged.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::OnceLock;

pub struct VariantScalarAsPtr;
const INPUTS: &[SourceSet] =
    &[SourceSet::tree("variant-scalar-as-ptr", &["sdk/lib/rust"], &["rs"], &[]).with_inputs()];

/// `V_UI4!(..) as *const ..`; [`scan_code`] drops the ones whose address is taken first.
fn shape() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        crate::regexes::cached(
            r"\b(V_(?:UI1|UI2|UI4|UI8|I1|I2|I4|I8|INT|UINT|BOOL|R4|R8|ERROR|CY|DATE))!\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s+as\s+\*(?:const|mut)\b",
        )
        .unwrap()
    })
}

/// The accessor's address is taken before the cast: `&V_x!(..)`, `&mut V_x!(..)`,
/// `&raw mut V_x!(..)` / `&raw const` (devenum's RegSetValueExW), `addr_of!(V_x!(..))`.
fn address_taken(before: &str) -> bool {
    let b = before.trim_end();
    b.ends_with('&')
        || b.ends_with("&mut")
        || b.ends_with("&raw mut")
        || b.ends_with("&raw const")
        || b.ends_with("addr_of!(")
        || b.ends_with("addr_of_mut!(")
}

pub fn scan_code(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        for c in shape().captures_iter(code) {
            let whole = c.get(0).unwrap();
            if address_taken(&code[..whole.start()])
                || line.contains("nolint: variant-scalar-as-ptr")
            {
                continue;
            }
            let mac = c.get(1).unwrap().as_str();
            out.push((
                i + 1,
                format!(
                    "{mac}! value cast to a pointer -- C passes its ADDRESS: \
                     `core::ptr::addr_of!({mac}!(..))`"
                ),
            ));
        }
    }
    out
}

impl Rule for VariantScalarAsPtr {
    fn name(&self) -> &'static str {
        "scan_variant_scalar_as_ptr"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut files: Vec<_> = corpus
            .sources("variant-scalar-as-ptr")
            .filter(|f| f.path.extension().is_some_and(|e| e == "rs"))
            .filter(|f| {
                let p = f.path.to_string_lossy();
                !p.contains("/target/") && !p.contains("/.responses/")
            })
            .collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let mut findings = Vec::new();
        for file in files {
            for (line, msg) in scan_code(&file.text) {
                findings.push(format!("{}:{}: {msg}", file.path.display(), line));
            }
        }
        Ok(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_on_the_shipped_shape() {
        let bad = "                    V_UI4!(core::ptr::addr_of_mut!(vargTemp)) as *const core::ffi::c_void,\n";
        let f = scan_code(bad);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 1);
        assert!(f[0].1.starts_with("V_UI4! value cast to a pointer"));
        assert_eq!(scan_code("let p = V_BOOL!(pv) as *mut c_void;\n").len(), 1);
    }

    #[test]
    fn an_address_a_pointer_accessor_and_a_comment_are_clean() {
        for good in [
            "core::ptr::addr_of!(V_UI4!(core::ptr::addr_of_mut!(vargTemp))) as *const core::ffi::c_void,\n",
            "&V_UI4!(pv) as *const u32 as *const c_void,\n",
            "DosDateTimeToVariantTime(a, b, &mut V_DATE!(pv) as *mut _)\n",
            "RegSetValueExW(k, n, 0, REG_DWORD, &raw mut V_I4!(var) as *mut BYTE, 4)\n",
            "f(&raw const V_I4!(var) as *const BYTE)\n",
            "V_BSTR!(core::ptr::addr_of_mut!(vargTemp)) as *const core::ffi::c_void,\n",
            "let n = V_UI4!(pv) as u64;\n",
            "// V_UI4!(pv) as *const c_void was the bug\n",
            "V_I4!(pv) as *const c_void; // nolint: variant-scalar-as-ptr\n",
        ] {
            assert!(scan_code(good).is_empty(), "{good}");
        }
    }
}
