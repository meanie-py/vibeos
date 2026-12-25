//! `wow64_layer_binding`: syswow64 must not hold an i386 copy of anything the 64-bit WoW64
//! layer imports.
//!
//! ntdll's LdrpEnterGuestLayer loads wow64.dll with the default search path, which starts at
//! the program's own directory: syswow64 for the 32-bit programs shipped there. An i386 copy of
//! a DLL the layer imports is found first and bound, and every such program dies at start with
//! 0xC0000139. win32u.dll did this once syswow64 carried the whole 32-bit user mode. ntdll.dll is
//! exempt: it is mapped already when the layer loads, so no search happens for it.
//!
//! Remove this rule, and win32u.dll's line in tools/fex/wow64-no-twin.txt, once the layer and
//! its imports load from System32 only.
//!
//! Input: the build's own media list (`boot/livecd.cmake.lst`) and the DLLs it names, so it
//! judges what ships, however a module got there (a twin, an import closure, a CMake row).
use super::imports::Pe;
use super::{BinaryContext, CheckOutput};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

const LAYER: [&str; 2] = ["wow64.dll", "wow64cpu.dll"];

/// Files the media list (`reactos/<dir>/<name>=<source>` rows) puts directly in `reactos/<dir>`:
/// lowercase name -> source path.
pub fn staged(list: &str, dir: &str) -> BTreeMap<String, String> {
    let dir = format!("reactos/{dir}/");
    list.lines()
        .filter_map(|line| line.trim().split_once('='))
        .filter_map(|(on_media, source)| {
            let on_media = on_media.to_ascii_lowercase();
            let name = on_media.strip_prefix(&dir)?;
            (!name.contains('/')).then(|| (name.to_owned(), source.to_owned()))
        })
        .collect()
}

/// Everything the layer imports, directly or through its imports, except ntdll.dll; each with
/// the module that imports it.
pub fn layer_imports(
    mut imports_of: impl FnMut(&str) -> Result<Vec<String>, String>,
) -> Result<BTreeMap<String, String>, String> {
    let mut found = BTreeMap::new();
    let mut todo: Vec<String> = LAYER.map(str::to_owned).to_vec();
    let mut seen: BTreeSet<String> = todo.iter().cloned().collect();
    while let Some(module) = todo.pop() {
        for name in imports_of(&module)? {
            let name = name.to_ascii_lowercase();
            if name != "ntdll.dll" && seen.insert(name.clone()) {
                found.insert(name.clone(), module.clone());
                todo.push(name);
            }
        }
    }
    Ok(found)
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let list = ctx.build_dir.join("boot/livecd.cmake.lst");
    if !list.is_file() {
        return Ok(
            CheckOutput::new(format!("SKIP: {} not built\n", list.display()), 0)
                .reading(0, vec!["livecd.cmake.lst".into()]),
        );
    }
    let text = fs::read_to_string(&list).map_err(|e| format!("{}: {e}", list.display()))?;
    let native = staged(&text, "system32");
    if native.is_empty() {
        // Every media has a system32: none parsed means the reader is wrong, not that there is
        // nothing to check.
        return Err(format!("no reactos/system32 row parsed from {}", list.display()));
    }
    let guest = staged(&text, "syswow64");
    if guest.is_empty() {
        return Ok(
            CheckOutput::new("OK: this media stages no syswow64\n".into(), 0).reading(1, vec![]),
        );
    }
    let imports = layer_imports(|module| {
        let source = native.get(module).ok_or_else(|| {
            format!("{module} is loaded by the WoW64 layer but not in the media's system32")
        })?;
        // The list holds the path the build ran at (/tmp/vibeos); this may be read outside it.
        let path = source
            .split_once(&format!("/build-{}/", ctx.arch))
            .map_or_else(|| PathBuf::from(source), |(_, rel)| ctx.build_dir.join(rel));
        let data = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let pe = Pe::new(&data).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(pe.imports()?.into_keys().collect())
    })?;
    let bad: Vec<_> = imports.iter().filter(|(name, _)| guest.contains_key(*name)).collect();
    if bad.is_empty() {
        return Ok(CheckOutput::new(
            format!(
                "OK: none of the WoW64 layer's {} import(s) besides ntdll.dll has a copy among \
                 syswow64's {} files\n",
                imports.len(),
                guest.len()
            ),
            0,
        )
        .reading(1, vec![]));
    }
    let mut out = String::new();
    for (name, importer) in bad {
        out.push_str(&format!(
            "FAIL: syswow64/{name} ({}) is an i386 copy of a DLL the 64-bit {importer} imports. \
             ntdll searches the 32-bit program's own directory first, so {importer} binds to it \
             and every 32-bit program dies at start (0xC0000139). Keep it out of syswow64: add \
             `{name} <why>` to tools/fex/wow64-no-twin.txt.\n",
            guest[name]
        ));
    }
    Ok(CheckOutput::new(out, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "reactos/system32/wow64.dll=/tmp/vibeos/build-amd64/dll/win32/wow64/wow64.dll\n\
reactos/syswow64/Win32u.dll=/tmp/vibeos/build-i386/win32ss/win32u/win32u.dll\n\
reactos/system32/drivers/disk.sys=/tmp/vibeos/build-amd64/disk.sys\n";

    #[test]
    fn staged_names_are_lowercase_and_not_from_subdirectories() {
        assert_eq!(staged(LIST, "syswow64").into_keys().collect::<Vec<_>>(), ["win32u.dll"]);
        assert_eq!(staged(LIST, "system32").into_keys().collect::<Vec<_>>(), ["wow64.dll"]);
    }

    #[test]
    fn the_walk_is_transitive_and_exempts_ntdll() {
        let got = layer_imports(|m| {
            Ok(match m {
                "wow64.dll" => vec!["ntdll.dll".into(), "WIN32U.dll".into()],
                "wow64cpu.dll" => vec!["wow64.dll".into()],
                "win32u.dll" => vec!["deeper.dll".into()],
                _ => vec![],
            })
        })
        .unwrap();
        assert_eq!(got["win32u.dll"], "wow64.dll");
        assert_eq!(got["deeper.dll"], "win32u.dll");
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn an_unreadable_layer_module_is_an_error_not_a_pass() {
        assert!(layer_imports(|m| Err(format!("{m} missing"))).is_err());
    }

    /// The whole rule over a build tree, with a list in the build's own row format. Both layer
    /// modules are the PE fixture, whose one import is ntoskrnl.exe.
    fn judge(name: &str, list: &str) -> Result<CheckOutput, String> {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/data/binary-pe.json")).unwrap();
        let pe: Vec<u8> =
            data["pe64"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
        let root = std::env::temp_dir().join(format!("wow64-layer-{name}-{}", std::process::id()));
        let build = root.join("build-amd64");
        fs::create_dir_all(build.join("boot")).unwrap();
        fs::write(build.join("layer.dll"), pe).unwrap();
        fs::write(build.join("boot/livecd.cmake.lst"), list).unwrap();
        let verdict = run(&BinaryContext::new(root.clone(), build, "amd64".into()));
        fs::remove_dir_all(&root).unwrap();
        verdict
    }

    #[test]
    fn a_copy_of_a_layer_import_fails_and_an_unreadable_list_is_an_error() {
        let base = "reactos/system32/wow64.dll=/tmp/vibeos/build-amd64/layer.dll\n\
reactos/system32/wow64cpu.dll=/tmp/vibeos/build-amd64/layer.dll\n\
reactos/system32/ntoskrnl.exe=/tmp/vibeos/build-amd64/layer.dll\n\
reactos/syswow64/user32.dll=/tmp/vibeos/build-i386/user32.dll\n";
        assert_eq!(judge("clean", base).unwrap().returncode, 0);
        let list = format!("{base}reactos/syswow64/ntoskrnl.exe=/x/ntoskrnl.exe");
        let clash = judge("clash", &list).unwrap();
        assert_eq!(clash.returncode, 1);
        assert!(clash.stdout.contains("syswow64/ntoskrnl.exe"), "{}", clash.stdout);
        // Rows in any other shape must not read as "no syswow64, nothing to check".
        assert!(judge("shape", &base.replace("reactos/", "livecd/reactos/")).is_err());
    }
}
