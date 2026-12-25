//! A C pshpack region whose translated public Rust struct has lost packing.
//!
//! Not advisory: a NEW finding fails `check` like any other rule. windowscodecs' GIF headers
//! (13 -> 14 and 9 -> 10 bytes) made every Rust-encoded GIF undecodable, and the ICO/TGA
//! headers and gdiplus' TrueType tables carried the same drift; all were NEW, so `check` would
//! have refused them (2026-12-05). The fix is `repr(C, packed)` / `packed(N)` plus a const
//! `size_of` assert pinned to the C's own sizeof, measured under the C's pack.
//!
//! Why each tools/lint-baseline/scan_pack_drift.txt entry is there (the baseline file has no
//! comment syntax and `--update-baseline` rewrites it, so the reasons live here). Each was
//! checked to be layout-neutral WHERE IT IS USED; an entry whose struct starts being copied
//! by size, embedded, or arrayed must be fixed, not kept:
//! - freeldr machpc.c `PNP_DOCK_INFO` (ULONG, ULONG, USHORT): 10 bytes packed, 12 natural,
//!   but only ever read field by field (offsets 0/4/8 identical) from DiskReadBuffer; its
//!   size is never taken.
//! - freeldr uefildr.h `ACPI_BIOS_DATA` (PHYSICAL_ADDRESS, ULONGLONG, BIOS_MEMORY_MAP[]):
//!   every member is 8-byte aligned at a multiple of 8, so packing changes no offset or size.
//! - wined3d_private.h `color_fixup_desc` (pshpack2): sixteen bits of `unsigned short`
//!   bitfields, 2 bytes with 2-byte alignment either way.
//! - mmdrv mmddk.h `joyrange_tag`: three JOYPOS of DWORDs, no internal padding; only its
//!   alignment differs (1 vs 4). It is embedded in JOYREGUSERVALUES / JOYREGHWVALUES, but
//!   only after DWORD-only members, at offsets that are multiples of 4, so no offset moves.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub struct PackDrift;
static FLIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"#\s*\S+\.(?:c|cpp)\s+#\s*replaced by Rust \((sdk/lib/rust/[\w.-]+)").unwrap()
});
static REGION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)#include\s*[<"]pshpack(\d)\.h[>"](.*?)#include\s*[<"]poppack\.h[>"]"#)
        .unwrap()
});
static TYPEDEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)typedef\s+struct\s+(\w+)?\s*\{.*?\}\s*(\w+)").unwrap());
static TAGGED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bstruct\s+(\w+)\s*\{").unwrap());
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap());
fn packed(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let text = COMMENT.replace_all(text, "");
    let mut out = Vec::new();
    for region in REGION.captures_iter(&text) {
        for item in TYPEDEF.captures_iter(&region[2]) {
            out.push((
                region[1].to_owned(),
                [item.get(1), item.get(2)]
                    .into_iter()
                    .flatten()
                    .map(|m| m.as_str().to_owned())
                    .collect(),
            ));
        }
        for item in TAGGED.captures_iter(&region[2]) {
            if !region[2][..item.get(0).unwrap().start()].ends_with("typedef ") {
                out.push((region[1].to_owned(), BTreeSet::from([item[1].to_owned()])));
            }
        }
    }
    // A name the same file ALSO defines outside every pack region is an arch-conditional
    // twin: mscoree's corruntimehost.c packs `vtable_fixup_thunk` for i386/x86_64 and has a
    // natural-layout `#else` arm, whose faithful `#[repr(C)]` Rust arm was reported as drift.
    // The rule matches by name only, so it cannot tell the arms apart; leave both unjudged.
    let outside = REGION.replace_all(&text, "");
    let unpacked: BTreeSet<String> = TYPEDEF
        .captures_iter(&outside)
        .flat_map(|c| [c.get(1), c.get(2)].into_iter().flatten().map(|m| m.as_str().to_owned()))
        .chain(TAGGED.captures_iter(&outside).map(|c| c[1].to_owned()))
        .collect();
    for (_, names) in &mut out {
        names.retain(|n| !unpacked.contains(n));
    }
    out.retain(|(_, names)| !names.is_empty());
    out
}
/// Every field is a byte (or an array of bytes), so the struct's alignment is already 1 and
/// no pshpack can change its layout. bindgen leaves `packed` off exactly then: dmusic's
/// `struct sf_range { BYTE low; BYTE high; }` sits in soundfont.h's pshpack1 region and was
/// reported as drift with a byte-identical layout. A field whose type is a struct defined in
/// `rust` counts as a byte when that struct is `packed` (packed(1)) or is itself byte-aligned:
/// usbhub3's `HubMsOsContainerId { Header: HubMsOsHeader, ContainerId: [UCHAR; 16] }` has a
/// bindgen-`packed` header, so `#[repr(C)]` already IS the pshpack1 layout.
fn byte_aligned(body: &str, rust: &str) -> bool {
    byte_aligned_at(body, rust, 0)
}

fn byte_aligned_at(body: &str, rust: &str, depth: usize) -> bool {
    static FIELD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"pub\s+\w+\s*:\s*([^,]+),?").unwrap());
    static BYTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:\[\s*)*(?:u8|i8|BYTE|UCHAR|CHAR|BOOLEAN|(?:::)?(?:core::ffi::)?c_u?char|(?:::)?(?:core::ffi::)?c_schar)(?:\s*;\s*[^\]]+\])*$",
        )
        .unwrap()
    });
    static ELEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:\[\s*)*(?:[\w:]*::)?(\w+)(?:\s*;\s*[^\]]+\])*$").unwrap()
    });
    let align1_struct = |ty: &str| -> bool {
        if depth >= 4 {
            return false;
        }
        let Some(name) = ELEM.captures(ty).map(|m| m[1].to_string()) else {
            return false;
        };
        let Ok(def) = crate::regexes::cached(&format!(
            r"#\[repr\(([^)\]]*)\)\]\s*(?:#\[[^\]]*\]\s*)*pub struct {}\s*\{{([^}}]*)\}}",
            regex::escape(&name)
        )) else {
            return false;
        };
        def.captures(rust).is_some_and(|d| {
            let repr = d[1].replace(' ', "");
            repr.contains("packed") && !repr.contains("packed(") || repr.contains("packed(1)")
                || byte_aligned_at(&d[2], rust, depth + 1)
        })
    };
    let fields: Vec<_> = FIELD.captures_iter(body).collect();
    !fields.is_empty()
        && fields.iter().all(|f| {
            let ty = f[1].trim();
            BYTE.is_match(ty) || align1_struct(ty)
        })
}

impl Rule for PackDrift {
    fn name(&self) -> &'static str {
        "scan_pack_drift"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[
            SourceSet::tree("pack-meta", &[""], &[], &["CMakeLists.txt"])
                .with_pruning(&["target", ".*", "build-*", "output-*"]),
            SourceSet::tree("pack-c", &[""], &["c", "h"], &[]),
        ];
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut modules = BTreeMap::<PathBuf, BTreeSet<PathBuf>>::new();
        for meta in c.sources("pack-meta").filter(|f| {
            f.path.file_name().is_some_and(|n| n == "CMakeLists.txt")
                && !f.path.starts_with("vendor")
        }) {
            for hit in FLIP.captures_iter(&meta.text) {
                let crate_dir = PathBuf::from(&hit[1]);
                if c.rust_files().any(|f| f.path.starts_with(&crate_dir)) {
                    modules
                        .entry(meta.path.parent().unwrap_or(Path::new("")).to_owned())
                        .or_default()
                        .insert(crate_dir);
                }
            }
        }
        let candidates: Vec<_> = c
            .sources("pack-c")
            .filter(|f| {
                f.path
                    .extension()
                    .is_some_and(|ext| ext == "c" || ext == "h")
                    && f.text.contains("pshpack")
            })
            .collect();
        let mut out = Vec::new();
        for (module, crates) in modules {
            let rust = c
                .rust_files()
                .filter(|f| {
                    crates.iter().any(|dir| f.path.starts_with(dir))
                        && !f.path.file_name().is_some_and(|n| {
                            n.to_string_lossy().starts_with("bindgen_")
                                || n.to_string_lossy().starts_with("island_")
                        })
                })
                .map(|f| f.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            for file in candidates.iter().filter(|f| f.path.starts_with(&module)) {
                for (pack, names) in packed(&file.text) {
                    for name in names {
                        let pattern = crate::regexes::cached(&format!(
                            r"#\[repr\(([^)\]]*)\)\]\s*(?:#\[[^\]]*\]\s*)*pub struct {}\s*\{{([^}}]*)\}}",
                            regex::escape(&name)
                        ))
                        .map_err(|e| e.to_string())?;
                        for hit in pattern.captures_iter(&rust) {
                            if !hit[1].contains("packed") && !byte_aligned(&hit[2], &rust) {
                                out.push(format!("{}/{}: pack-drift {name} is pshpack{pack} in the C, #[repr({})] in the Rust",module.display(),file.path.file_name().unwrap().to_string_lossy(),&hit[1]));
                            }
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_only_structs_cannot_drift() {
        assert!(byte_aligned("\n    pub low: BYTE,\n    pub high: BYTE,\n", ""));
        assert!(byte_aligned("pub tag: [u8; 4], pub x: ::core::ffi::c_char,", ""));
        assert!(!byte_aligned("pub low: BYTE, pub value: WORD,", ""));
        assert!(!byte_aligned("", ""));
    }

    #[test]
    fn a_packed_or_byte_only_member_struct_is_align_1() {
        let rust = "#[repr(C, packed)]\npub struct Hdr {\n    pub dwLength: ULONG,\n}\n\
                    #[repr(C)]\npub struct Fn1 {\n    pub b: UCHAR,\n    pub c: [UCHAR; 3usize],\n}\n\
                    #[repr(C)]\npub struct Wide {\n    pub w: USHORT,\n}\n";
        assert!(byte_aligned("pub Header: Hdr, pub Id: [UCHAR; 16usize],", rust));
        assert!(byte_aligned("pub Header: Hdr, pub Function: [Fn1; 1usize],", rust));
        assert!(!byte_aligned("pub Header: Hdr, pub W: Wide,", rust));
        assert!(!byte_aligned("pub Header: Unknown,", rust));
    }
    use crate::SourceFile;
    #[test]
    fn original_partition_sector_bad_and_packed_controls() {
        for (repr, count) in [("C", 1), ("C, packed", 0)] {
            let c=Corpus::new("/repo".into(),vec![
                SourceFile::new("base/system/dp/CMakeLists.txt".into(),"list(APPEND SOURCE\n # partlist.c # replaced by Rust (sdk/lib/rust/dp-rust/src/partlist.rs)\n)".into()),
                SourceFile::new("base/system/dp/partlist.c".into(),"#include <pshpack1.h>\ntypedef struct _PARTITION_SECTOR { UCHAR BootCode[440]; ULONG Signature; } PARTITION_SECTOR, *PPARTITION_SECTOR;\n#include <poppack.h>\ntypedef struct _LOOSE { ULONG a; } LOOSE;".into()),
                SourceFile::new("sdk/lib/rust/dp-rust/src/partlist.rs".into(),format!("#[repr({repr})]\npub struct _PARTITION_SECTOR {{ pub BootCode: [u8;440], pub Signature: u32 }}\n#[repr(C)] pub struct LOOSE {{pub a:u32}}"))]);
            let rows = PackDrift.run(&c).unwrap();
            assert_eq!(rows.len(), count);
            if count == 1 {
                assert_eq!(rows[0],"base/system/dp/partlist.c: pack-drift _PARTITION_SECTOR is pshpack1 in the C, #[repr(C)] in the Rust");
            }
        }
    }
    #[test]
    fn an_arch_conditional_unpacked_twin_is_not_judged() {
        let c = "#if defined(__i386__)\n#include <pshpack1.h>\nstruct T { BYTE a; DWORD b; };\n\
                 #include <poppack.h>\n#else\nstruct T { void *p; };\n#endif\n\
                 #include <pshpack1.h>\nstruct U { BYTE a; DWORD b; };\n#include <poppack.h>";
        let names: Vec<_> = packed(c).into_iter().flat_map(|(_, n)| n).collect();
        assert_eq!(names, ["U"]);
    }
    #[test]
    fn comments_and_tag_only_structs() {
        assert!(packed("// #include <pshpack1.h>\nstruct X {};\n#include <poppack.h>").is_empty());
        assert_eq!(
            packed("#include <pshpack2.h>\nstruct X {};\n#include <poppack.h>")[0].0,
            "2"
        );
    }
}
