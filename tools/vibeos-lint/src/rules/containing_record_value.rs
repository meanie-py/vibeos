//! `CONTAINING_RECORD(&p->F, T, F)` ported as the VALUE of `p->F` minus `offset_of!(T, F)`.
//!
//! The C takes the field's ADDRESS; a translation that drops the `&` reads the field and does
//! the arithmetic on whatever it holds. rpcrt4's `impl_from_IRpcStubBuffer` did this with
//! `lpVtbl`, so every stub method's `This` was the vtable (in a proxy DLL's .rdata), the first
//! AddRef wrote there, and explorer died before its Startup folder ran. It compiles, links,
//! and only fails when the method is called.
//!
//! Only VTABLE fields (`lpVtbl`, `IFoo_iface.lpVtbl`-style `*Vtbl*` names) are judged. A
//! vtable pointer's value points at a vtable, never into an instance, so its value minus its
//! own offset is always this bug. Other same-named fields are routinely legitimate:
//! `CONTAINING_RECORD(IrpSp->DeviceObject, VOLUME_DEVICE_OBJECT, DeviceObject)` (cdfs,
//! fastfat) and ks's `CurFrame->Pin` hold a pointer TO the container's embedded member, and
//! a first draft of this rule listed all five of those.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct ContainingRecordValue;
impl Rule for ContainingRecordValue {
    fn name(&self) -> &'static str {
        "scan_containing_record_value"
    }
    fn needs_sdk_rust(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sdk_rust_files() {
            let path = file.path.to_string_lossy();
            for (line, field) in scan_text(&file.text) {
                out.push(format!("{path}:{line}: CONTAINING_RECORD_VALUE of field {field}"));
            }
        }
        Ok(out)
    }
}

fn pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            // An address-of prefix, when present, starts the leftmost match and is captured.
            r"(&raw\s+(?:mut|const)\s+|(?:core::ptr::|::core::ptr::|ptr::)?addr_of(?:_mut)?!\(\s*|&\s*(?:mut\s+)?)?",
            r"\(\s*\*\s*\w+\s*\)\s*\.\s*(\w+)\s*\)*\s*",
            r"(?:as\s*(?:\*\s*(?:mut|const)\s+)?[\w:]+\s*\)*\s*)+",
            r"\.\s*(?:wrapping_)?sub\(\s*(?:(?:::)?(?:core|std)::mem::)?offset_of!\(\s*[\w:<>]+\s*,\s*(\w+)\s*\)",
        ))
        .unwrap()
    })
}

fn scan_text(text: &str) -> Vec<(usize, String)> {
    if !text.contains("offset_of!") {
        return vec![];
    }
    pattern()
        .captures_iter(text)
        .filter(|c| c.get(1).is_none() && c[2] == c[3] && c[2].to_ascii_lowercase().contains("vtbl"))
        .map(|c| {
            let at = c.get(0).unwrap().start();
            (text[..at].matches('\n').count() + 1, c[2].to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::scan_text;

    #[test]
    fn the_value_of_the_field_is_listed() {
        let rs = "fn f(iface: *mut I) -> *mut S {\n    return (((*iface).lpVtbl) as *mut u8)\n        \
                  .sub(core::mem::offset_of!(S, lpVtbl)) as *mut S;\n}\n";
        assert_eq!(scan_text(rs), vec![(2, "lpVtbl".to_owned())]);
        let chained = "((*iface).lpVtbl as *const _ as *mut u8).wrapping_sub(offset_of!(S, lpVtbl))";
        assert_eq!(scan_text(chained).len(), 1);
    }

    #[test]
    fn the_address_of_the_field_is_not() {
        for rs in [
            "(core::ptr::addr_of_mut!((*iface).lpVtbl) as *mut u8).sub(core::mem::offset_of!(S, lpVtbl))",
            "(&raw mut (*iface).lpVtbl as *mut u8).sub(offset_of!(S, lpVtbl))",
            "(&(*iface).lpVtbl as *const _ as *mut u8).sub(offset_of!(S, lpVtbl))",
        ] {
            assert!(scan_text(rs).is_empty(), "{rs}");
        }
    }

    #[test]
    fn a_pointer_to_the_embedded_member_is_not() {
        // fastfat: IrpSp->DeviceObject points AT VOLUME_DEVICE_OBJECT.DeviceObject.
        let rs = "((*IrpSp).DeviceObject as *mut u8).sub(core::mem::offset_of!(VOLUME_DEVICE_OBJECT, DeviceObject))";
        assert!(scan_text(rs).is_empty());
    }

    #[test]
    fn a_pointer_field_minus_another_fields_offset_is_not() {
        // (*x).base points INTO another record whose field is `entry`: a real container walk.
        let rs = "((*x).base as *mut u8).sub(offset_of!(Node, entry))";
        assert!(scan_text(rs).is_empty());
    }
}
