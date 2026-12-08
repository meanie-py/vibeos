//! The Windows version the OS reports lives in two places that nothing links: the kernel's
//! `NtMajorVersion`/`NtMinorVersion`/`VIBEOS_BUILD_NUMBER`/`NtBuildLab` (ex-rust init.rs, what
//! GetVersionEx and RtlGetVersion answer) and `VIBEOS_NT_VERSION_*` (sdk/include/reactos/
//! version.cmake, what kernel32.dll's FILEVERSION carries). Chrome reads the second: when it said
//! 42.x while the kernel said 10.0.22631, Chrome judged the OS unsupported and dumped itself into
//! a crashpad hang. A version bump that moves one and not the other is that bug again.
//!
//! Flags any disagreement, and fails loudly if either side can no longer be parsed (a refactor
//! that renames them must update this rule, not silence it). Baseline EMPTY.

use crate::{Corpus, Rule};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub struct NtVersionSync;

const CMAKE: &str = "sdk/include/reactos/version.cmake";
const INIT: &str = "sdk/lib/rust/ex-rust/src/init.rs";

static CMAKE_SET: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?m)^\s*set\(VIBEOS_NT_VERSION_(MAJOR|MINOR|BUILD)\s+"(\d+)"\)"#)
        .unwrap()
});
static RUST_CONST: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"(?m)^\s*pub (?:const|static mut) (VIBEOS_BUILD_NUMBER|NtMajorVersion|NtMinorVersion): ULONG = (\d+);",
    )
    .unwrap()
});
static BUILD_LAB: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?m)^\s*pub static NtBuildLab: \[u8; \d+\] = \*b"(\d+)\."#).unwrap()
});

/// (major, minor, build) from version.cmake.
fn cmake_version(text: &str) -> Result<(u32, u32, u32), String> {
    let get = |key: &str| {
        CMAKE_SET
            .captures_iter(text)
            .find(|m| &m[1] == key)
            .and_then(|m| m[2].parse::<u32>().ok())
            .ok_or_else(|| format!("{CMAKE}: no set(VIBEOS_NT_VERSION_{key} \"N\")"))
    };
    Ok((get("MAJOR")?, get("MINOR")?, get("BUILD")?))
}

/// (major, minor, build, every NtBuildLab's leading build number) from ex-rust init.rs.
fn kernel_version(text: &str) -> Result<(u32, u32, u32, Vec<u32>), String> {
    let get = |key: &str| {
        RUST_CONST
            .captures_iter(text)
            .find(|m| &m[1] == key)
            .and_then(|m| m[2].parse::<u32>().ok())
            .ok_or_else(|| format!("{INIT}: no `{key}: ULONG = N;`"))
    };
    let labs: Vec<u32> = BUILD_LAB
        .captures_iter(text)
        .filter_map(|m| m[1].parse().ok())
        .collect();
    if labs.is_empty() {
        return Err(format!("{INIT}: no NtBuildLab byte string"));
    }
    Ok((get("NtMajorVersion")?, get("NtMinorVersion")?, get("VIBEOS_BUILD_NUMBER")?, labs))
}

fn compare(cmake: &str, init: &str) -> Result<Vec<String>, String> {
    let (cmaj, cmin, cbuild) = cmake_version(cmake)?;
    let (kmaj, kmin, kbuild, labs) = kernel_version(init)?;
    let mut out = Vec::new();
    for (what, c, k) in [("major", cmaj, kmaj), ("minor", cmin, kmin), ("build", cbuild, kbuild)] {
        if c != k {
            out.push(format!(
                "{CMAKE}: VIBEOS_NT_VERSION {what} {c} != {INIT} {what} {k} (kernel32's FILEVERSION and GetVersionEx disagree)"
            ));
        }
    }
    for lab in labs {
        if lab != kbuild {
            out.push(format!("{INIT}: NtBuildLab starts {lab}, VIBEOS_BUILD_NUMBER is {kbuild}"));
        }
    }
    Ok(out)
}

impl Rule for NtVersionSync {
    fn name(&self) -> &'static str {
        "scan_nt_version_sync"
    }
    fn extra_files(&self) -> &'static [&'static str] {
        &[CMAKE]
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let cmake = corpus
            .file(Path::new(CMAKE))
            .ok_or_else(|| format!("{CMAKE} not in the corpus"))?;
        let init = corpus
            .file(Path::new(INIT))
            .ok_or_else(|| format!("{INIT} not in the corpus"))?;
        compare(&cmake.text, &init.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CMAKE_OK: &str = "set(VIBEOS_NT_VERSION_MAJOR \"10\")\nset(VIBEOS_NT_VERSION_MINOR \"0\")\nset(VIBEOS_NT_VERSION_BUILD \"22631\")\n";
    const INIT_OK: &str = "pub const VIBEOS_BUILD_NUMBER: ULONG = 22631;\npub static mut NtMajorVersion: ULONG = 10;\npub static mut NtMinorVersion: ULONG = 0;\n#[cfg(x)]\npub static NtBuildLab: [u8; 22] = *b\"22631.vibeos.0.x86fre\\0\";\n";

    #[test]
    fn agreeing_versions_are_clean() {
        assert!(compare(CMAKE_OK, INIT_OK).unwrap().is_empty());
    }

    #[test]
    fn a_bump_on_one_side_is_flagged() {
        let bumped = CMAKE_OK.replace("22631", "26100");
        let out = compare(&bumped, INIT_OK).unwrap();
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(out[0].contains("build 26100"));
        let lab = INIT_OK.replace("*b\"22631.", "*b\"19045.");
        assert_eq!(compare(CMAKE_OK, &lab).unwrap().len(), 1);
    }

    #[test]
    fn an_unparseable_side_fails_loudly() {
        assert!(compare("", INIT_OK).is_err());
        assert!(compare(CMAKE_OK, "pub const VIBEOS_BUILD_NUMBER: ULONG = 22631;\n").is_err());
    }
}
