//! A byte copy of a `SID_AND_ATTRIBUTES` array copies its `Sid` POINTERS, not the SIDs: the
//! destination then refers to the source's memory. SepPerformTokenFiltering did this (as its C
//! does) with the caller's restricting SIDs, which NtFilterToken freed on return; duplicating
//! the token later copied SIDs out of freed pool past the end of the new one (BUGCHECK 0x19
//! under Chrome's sandbox). Copy the SIDs with `RtlCopySidAndAttributesArray`, which relocates
//! each `Sid` into the destination buffer.
//!
//! Fires on `copy_nonoverlapping` / `RtlCopyMemory` / `memcpy` whose argument list sizes by
//! `SID_AND_ATTRIBUTES`. `core::ptr::copy` (memmove) is not flagged: moving entries within one
//! array (`SepRemoveUserGroupToken`) keeps every pointer valid.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct ShallowSidArrayCopy;

#[cfg(test)]
use crate::lexical::strip_noise as blank_noise;
#[cfg(test)]
fn scan(text: &str) -> Vec<usize> {
    scan_code(&blank_noise(text))
}

fn scan_code(code: &str) -> Vec<usize> {
    static CALL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:copy_nonoverlapping|RtlCopyMemory|memcpy)\s*(?:::<[^>]*>)?\s*\(([^;]*?)\)\s*;").unwrap()
    });
    static SAA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"size_of::<\s*(?:[\w:]+::)?_?SID_AND_ATTRIBUTES\s*>").unwrap());
    CALL.captures_iter(code)
        .filter(|m| SAA.is_match(&m[1]))
        .map(|m| code[..m.get(0).unwrap().start()].matches('\n').count() + 1)
        .collect()
}

impl Rule for ShallowSidArrayCopy {
    fn name(&self) -> &'static str {
        "scan_shallow_sid_array_copy"
    }
    fn needs_sdk_rust(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        Ok(c.sdk_rust_files()
            .flat_map(|f| {
                scan_code(&f.rust_noise()).into_iter().map(move |n| {
                    format!(
                        "{}:{}: SHALLOW_SID_ARRAY_COPY a byte copy of SID_AND_ATTRIBUTES entries copies the Sid POINTERS, so the destination still points at the source's SIDs. Use RtlCopySidAndAttributesArray, which copies each SID into the destination buffer.",
                        f.path.display(),
                        n
                    )
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_shipped_shape_fires() {
        let src = "unsafe fn f() {\n    core::ptr::copy_nonoverlapping(\n        restricted as *const u8,\n        (*t).RestrictedSids as *mut u8,\n        (n * core::mem::size_of::<_SID_AND_ATTRIBUTES>() as ULONG) as usize,\n    );\n}\n";
        assert_eq!(scan(src), vec![2]);
        let c = "fn f() { RtlCopyMemory(d, s, n * size_of::<SID_AND_ATTRIBUTES>()); }\n";
        assert_eq!(scan(c), vec![1]);
    }
    #[test]
    fn memmove_within_an_array_and_other_types_do_not_fire() {
        for src in [
            "fn f() { core::ptr::copy(a.add(1) as *const u8, a as *mut u8, n * core::mem::size_of::<_SID_AND_ATTRIBUTES>()); }\n",
            "fn f() { core::ptr::copy_nonoverlapping(p, d, n * core::mem::size_of::<_LUID_AND_ATTRIBUTES>()); }\n",
            "fn f() { RtlCopySidAndAttributesArray(n, src, len, dst, end, &mut end, &mut len); }\n",
            "// core::ptr::copy_nonoverlapping(s, d, n * size_of::<SID_AND_ATTRIBUTES>());\n",
        ] {
            assert!(scan(src).is_empty(), "{src}");
        }
    }
}
