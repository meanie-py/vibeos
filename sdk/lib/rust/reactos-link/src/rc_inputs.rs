//! What a resource script reads, as the resource compiler itself reports it.
//!
//! windres works in two steps, and each names its own inputs: the preprocessor writes the
//! `#include`s to a depfile (`-MD`), and `--verbose` prints every resource with the file its
//! statement loads. A report that cannot be read, or a name that resolves to no file, is an
//! error: an input that goes unrecorded leaves a stale resource in the module, and in the
//! cell cache.

use std::path::{Path, PathBuf};

/// Resources that load a file.
const FROM_FILE: &[&str] = &["Icon", "Cursor", "Bitmap", "HTML", "User-defined"];
/// Resources whose content stands in the script.
const IN_SCRIPT: &[&str] = &[
    "Accelerators",
    "Dialog",
    "DialogEx",
    "Menu",
    "MenuEx",
    "VersionInfo",
];

/// The files that the statements load: a resource's line is `<Kind> (<name>): <value>`.
pub fn statement_files(verbose: &str) -> Result<Vec<&str>, String> {
    let mut files = Vec::new();
    for line in verbose.lines() {
        let Some((kind, rest)) = line.split_once(" (") else {
            continue;
        };
        // Indented lines are parts of a dialog or a menu; a kind of several words still counts.
        if !kind.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !kind
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b' ')
        {
            continue;
        }
        if IN_SCRIPT.contains(&kind) {
            continue;
        }
        if !FROM_FILE.contains(&kind) {
            return Err(format!(
                "unknown kind of resource in windres' report: {line}"
            ));
        }
        let (_, value) = rest
            .split_once("): ")
            .ok_or_else(|| format!("a resource without a value in windres' report: {line}"))?;
        if kind == "User-defined" && value.starts_with("data = ") {
            continue;
        }
        let name = value.trim_end();
        let name = name
            .strip_prefix('L')
            .filter(|n| n.starts_with('"'))
            .unwrap_or(name);
        let name = name
            .strip_prefix('"')
            .and_then(|n| n.strip_suffix('"'))
            .unwrap_or(name);
        if name.is_empty() {
            return Err(format!(
                "a resource without a file name in windres' report: {line}"
            ));
        }
        files.push(name);
    }
    Ok(files)
}

/// Find `name` where windres does: its working directory, the script's directory, then the
/// include directories in order.
pub fn resolve(
    name: &str,
    cwd: &Path,
    script: &Path,
    includes: &[PathBuf],
) -> Result<PathBuf, String> {
    let beside = script.parent().unwrap_or(cwd);
    [cwd, beside]
        .into_iter()
        .chain(includes.iter().map(PathBuf::as_path))
        .map(|dir| cwd.join(dir).join(name))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            format!(
                "{} loads {name}, which is in none of windres' directories",
                script.display()
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_come_from_the_resource_lines_only() {
        let report = concat!(
            "Int: 2; int value = 2\n",
            "String: \"token.bin\"\n",
            "Icon (110): \"resources/applet.ico\"\n",
            "Cursor (1): nodrop.cur\n",
            "Bitmap (7): L\"a b.bmp\"\n",
            "HTML (blank.htm): \"blank.htm\"\n",
            "User-defined (type: 24, name: 123): \"manifest.xml\"\n",
            "User-defined (type: 10, name: 3): data = \"inline.bin\" 5L \n",
            "Menu (106):\n",
            "Accelerators (256): \n",
            "DialogEx (1): loc: (0, 0), size: [10, 10], help ID: 0\n",
            "  Option: Caption: \"caption.bin\"\n",
            "  Control (1): LTEXT, title: \"title.bin\", loc: (0, 0), size: [1, 1]\n",
            "StringTable:\n",
            "  1 => \"text.bin\"\n",
        );
        assert_eq!(
            statement_files(report).unwrap(),
            [
                "resources/applet.ico",
                "nodrop.cur",
                "a b.bmp",
                "blank.htm",
                "manifest.xml"
            ]
        );
    }

    #[test]
    fn a_report_that_cannot_be_read_is_an_error() {
        for report in [
            "Font (1): \"a.fnt\"\n",
            "Message Table (1): \"a.bin\"\n",
            "Icon (1)\n",
            "Icon (1): \n",
            "Icon (1): \"\"\n",
        ] {
            assert!(statement_files(report).is_err(), "accepted {report:?}");
        }
    }

    #[test]
    fn names_resolve_in_windres_order() {
        let top = std::env::temp_dir().join(format!("reactos-link-rc-{}", std::process::id()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(top.clone());
        let (cwd, script) = (top.join("build"), top.join("module/a.rc"));
        let includes = [top.join("first"), top.join("second")];
        let dirs = [
            cwd.clone(),
            top.join("module"),
            includes[0].clone(),
            includes[1].clone(),
        ];
        for dir in &dirs {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("x.ico"), "").unwrap();
        }
        for dir in &dirs {
            assert_eq!(
                resolve("x.ico", &cwd, &script, &includes).unwrap(),
                dir.join("x.ico")
            );
            std::fs::remove_file(dir.join("x.ico")).unwrap();
        }
        assert!(resolve("x.ico", &cwd, &script, &includes).is_err());
    }
}
