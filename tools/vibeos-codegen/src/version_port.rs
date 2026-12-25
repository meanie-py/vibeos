//! `version-port`: retire a versioned cargo cell's per-version data TU: d3dx9_NN's
//! `sdk_version.c`, d3dx11_NN's `sdk_version.c`, d3dcompiler_NN's `compiler_version.c`.
//!
//! One C file builds every version of the family. The version reaches it as a compile
//! definition (`D3DX_SDK_VERSION=${VERSION}`), and the C turns it into data: the version number,
//! and for d3dx9 the IIDs that changed between SDK releases (`IID_ID3DXEffect` has three values
//! across 24..43). The body crate is shared by the whole family, so that data cannot live in it;
//! it goes into the one crate each version owns, the cell itself, as `src/version_data.rs`.
//!
//! The values come from the OBJECT the C compiler emitted for this version, on every built arch,
//! read by [`crate::guidlib::object_data`]. They are never re-derived from the preprocessor logic,
//! and the arches must agree byte for byte. The C's data is `const unsigned int` (4 bytes) or a
//! `GUID` (16); any other size is an error, never a guess.
//!
//! `--write` makes the edits: the generated file, its `mod` in the cell's `main.rs`, the TU out of
//! the cell's `c_from_compile_db` list, and the TU commented out of the family's CMake template.
//! The OBJECT library stays: the family's `rust_cohab_stub.c` is still in it.
use crate::guid_port::{
    compile_entries, edit_build_rs, edit_cmake_template, read_cell, template_cmake,
};
use crate::guidlib::object_data;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What one cell's version TU becomes.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub cell: String,
    pub shims: String,
    /// Repo-relative path of the version TU.
    pub tu: String,
    /// The TU's external data, by undecorated name (all arches agree).
    pub data: BTreeMap<String, Vec<u8>>,
    /// Arches whose object was read.
    pub arches: Vec<String>,
}

/// The `mod` line `main.rs` carries when the cell has a `src/version_data.rs`.
pub const MOD_DECL: &str = "mod version_data; // generated: tools/codegen version-port";

/// A TU is a version TU when its file name is one of the families'.
pub fn is_version_tu(tu: &str) -> bool {
    matches!(
        tu.rsplit('/').next().unwrap_or(tu),
        "sdk_version.c" | "compiler_version.c"
    )
}

/// The plan for one cell (`<name>-cargo`).
pub fn plan(root: &Path, arches: &[&str], cell: &str) -> Result<Plan, String> {
    let build_rs = root.join(format!("sdk/lib/rust/{cell}/build.rs"));
    let text =
        std::fs::read_to_string(&build_rs).map_err(|e| format!("{}: {e}", build_rs.display()))?;
    let (shims, tus, _) = read_cell(&text).map_err(|e| format!("{cell}: {e}"))?;
    let found: Vec<&String> = tus.iter().filter(|t| is_version_tu(t)).collect();
    let tu = match found.as_slice() {
        [one] => (*one).clone(),
        [] => return Err(format!("{cell}: no version TU among {}", tus.join(", "))),
        _ => return Err(format!("{cell}: several version TUs")),
    };
    let mut p = Plan {
        cell: cell.to_string(),
        shims: shims.clone(),
        tu: tu.clone(),
        ..Plan::default()
    };
    let mut first: Option<String> = None;
    for &arch in arches {
        let build = root.join(format!("build-{arch}"));
        if !build.join("compile_commands.json").is_file() {
            continue;
        }
        let entries = compile_entries(root, arch)?;
        let Some(obj) = entries
            .iter()
            .find(|(f, o)| *f == tu && o.contains(&format!("/{shims}.dir/")))
            .map(|(_, o)| build.join(o))
        else {
            return Err(format!(
                "{cell}: build-{arch} has no compile of {tu} for {shims}\nfix: ./vibeos-cli build --arch {arch}"
            ));
        };
        let bytes = std::fs::read(&obj).map_err(|e| {
            format!(
                "{}: {e}\nfix: ./vibeos-cli build --arch {arch}",
                obj.display()
            )
        })?;
        let mut map = BTreeMap::new();
        for (name, b) in object_data(&tu, &bytes, &[4, 16])? {
            if map
                .insert(name.clone(), b.clone())
                .is_some_and(|prev| prev != b)
            {
                return Err(format!("{tu} on {arch}: {name} defined twice, differently"));
            }
        }
        if map.is_empty() {
            return Err(format!("{cell}: {tu} on {arch} defines no data"));
        }
        match &first {
            None => {
                p.data = map;
                first = Some(arch.to_string());
            }
            Some(a) if p.data != map => {
                return Err(format!(
                    "{cell}: {tu} differs between {a} and {arch}: {}",
                    diff(&p.data, &map)
                ))
            }
            Some(_) => {}
        }
        p.arches.push(arch.to_string());
    }
    if p.arches.is_empty() {
        return Err(format!(
            "{cell}: no arch has a compile_commands.json\nfix: ./vibeos-cli build --arch i386"
        ));
    }
    Ok(p)
}

fn diff(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> String {
    let mut names: Vec<&String> = a.keys().chain(b.keys()).collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .filter(|n| a.get(*n) != b.get(*n))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// `src/version_data.rs` for a plan.
pub fn render(p: &Plan) -> String {
    let guids = p.data.values().any(|b| b.len() == 16);
    let mut s = format!(
        "//! The data `{tu}` defined for {module}, generated by `tools/codegen version-port {cell}\n\
         //! --write` from the object the C compiler emitted for this version (identical on {arches}).\n\
         //! Do not edit: regenerate.\n\
         \n\
         #![allow(non_upper_case_globals)]\n",
        tu = p.tu,
        module = p.cell.trim_end_matches("-cargo"),
        cell = p.cell,
        arches = p.arches.join(", "),
    );
    if guids {
        s += "\n/// Win32 `GUID`, the layout `DEFINE_GUID` emits.\n\
              #[repr(C)]\n\
              #[allow(dead_code)]\n\
              pub struct Guid {\n    pub data1: u32,\n    pub data2: u16,\n    pub data3: u16,\n    pub data4: [u8; 8],\n}\n";
    }
    for (name, b) in &p.data {
        s += &match b.len() {
            4 => format!(
                "\n#[no_mangle]\npub static {name}: u32 = {};\n",
                u32::from_le_bytes([b[0], b[1], b[2], b[3]])
            ),
            _ => format!(
                "\n#[no_mangle]\npub static {name}: Guid = Guid {{ data1: 0x{:08x}, data2: 0x{:04x}, data3: 0x{:04x}, data4: [{}] }};\n",
                u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                u16::from_le_bytes([b[4], b[5]]),
                u16::from_le_bytes([b[6], b[7]]),
                b[8..16]
                    .iter()
                    .map(|x| format!("0x{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        };
    }
    s
}

/// `main.rs` with [`MOD_DECL`] after its inner attributes, unless it has one.
pub fn add_mod(main: &str) -> String {
    if main.contains(MOD_DECL) {
        return main.to_string();
    }
    let mut lines: Vec<&str> = main.lines().collect();
    let pos = lines
        .iter()
        .rposition(|l| l.starts_with("#![") || l.starts_with("//!"))
        .map_or(0, |i| i + 1);
    lines.insert(pos, "");
    lines.insert(pos + 1, MOD_DECL);
    lines.join("\n") + "\n"
}

/// Apply a plan to the tree.
pub fn write(root: &Path, p: &Plan) -> Result<Vec<PathBuf>, String> {
    let cell_dir = root.join(format!("sdk/lib/rust/{}", p.cell));
    let build_rs = cell_dir.join("build.rs");
    let main_rs = cell_dir.join("src/main.rs");
    let text = std::fs::read_to_string(&build_rs).map_err(|e| e.to_string())?;
    let new_build = edit_build_rs(&text, &p.shims, &p.tu, &[])?;
    let main =
        std::fs::read_to_string(&main_rs).map_err(|e| format!("{}: {e}", main_rs.display()))?;
    let (dir, file) = p.tu.rsplit_once('/').ok_or("TU path has no directory")?;
    let cmake = template_cmake(root, dir)?;
    let ctext = std::fs::read_to_string(&cmake).map_err(|e| format!("{}: {e}", cmake.display()))?;
    let new_cmake = edit_cmake_template(
        &ctext,
        file,
        "generated per version: tools/codegen version-port, into each cell's src/version_data.rs",
    )?;
    let data = cell_dir.join("src/version_data.rs");
    // Every edit computed; now write.
    std::fs::write(&build_rs, new_build).map_err(|e| e.to_string())?;
    std::fs::write(&main_rs, add_mod(&main)).map_err(|e| e.to_string())?;
    std::fs::write(&data, render(p)).map_err(|e| e.to_string())?;
    std::fs::write(&cmake, new_cmake).map_err(|e| e.to_string())?;
    Ok(vec![build_rs, main_rs, data, cmake])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_the_version_and_its_iids() {
        let mut data = BTreeMap::new();
        data.insert(
            "__d3dx9_sdk_version".to_string(),
            42u32.to_le_bytes().to_vec(),
        );
        data.insert(
            "IID_ID3DXFont".to_string(),
            vec![
                0x70, 0xbb, 0x9d, 0xd7, 0x21, 0x5f, 0x36, 0x4d, 0xbb, 0xc2, 0xff, 0x52, 0x5c, 0x21,
                0x3c, 0xdc,
            ],
        );
        let p = Plan {
            cell: "d3dx9_42-cargo".into(),
            tu: "dll/directx/wine/d3dx9_36/sdk_version.c".into(),
            data,
            arches: vec!["i386".into()],
            ..Plan::default()
        };
        let s = render(&p);
        assert!(s.contains("pub static __d3dx9_sdk_version: u32 = 42;"));
        assert!(s.contains("pub static IID_ID3DXFont: Guid = Guid { data1: 0xd79dbb70, data2: 0x5f21, data3: 0x4d36, data4: [0xbb, 0xc2, 0xff, 0x52, 0x5c, 0x21, 0x3c, 0xdc] };"));
    }

    #[test]
    fn a_version_only_crate_has_no_guid_type() {
        let mut data = BTreeMap::new();
        data.insert(
            "__d3dcompiler_version".to_string(),
            47u32.to_le_bytes().to_vec(),
        );
        let p = Plan {
            cell: "d3dcompiler_47-cargo".into(),
            data,
            ..Plan::default()
        };
        let s = render(&p);
        assert!(s.contains("pub static __d3dcompiler_version: u32 = 47;"));
        assert!(!s.contains("struct Guid"));
    }

    #[test]
    fn the_mod_goes_after_the_inner_attributes_once() {
        let main = "//! doc\n\n#![no_std]\n#![no_main]\n\n#[panic_handler]\nfn panic() {}\n";
        let once = add_mod(main);
        assert!(once.contains("#![no_main]\n\nmod version_data;"));
        assert_eq!(add_mod(&once), once);
    }

    #[test]
    fn only_the_family_files_are_version_tus() {
        assert!(is_version_tu("dll/directx/wine/d3dx9_36/sdk_version.c"));
        assert!(is_version_tu(
            "dll/directx/wine/d3dcompiler_43/compiler_version.c"
        ));
        assert!(!is_version_tu("dll/directx/wine/d3dx9_36/guid.c"));
    }
}
