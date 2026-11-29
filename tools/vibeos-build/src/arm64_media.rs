//! Where arm64 boot media lives: `qemu/` unless `VIBEOS_ARM64_MEDIA_DIR` names another
//! repo-relative directory. `qemu/mkramdisk.sh --fex-out-dir D` masters FEX media into
//! one, so the gate's `ladder:arm64-fex` stage can boot it without touching the plain
//! `qemu/boot.img` that smoke:arm64 and the lints read at the same time.
//!
//! The override is the single knob for every reader: the boot (vibeos-test config),
//! the ladder's staged-guest read, and provenance's staleness and probe checks all
//! resolve through here, so they all judge the same image. A reader that kept
//! `qemu/` would grade the plain media while the FEX media booted: a false green.
use std::path::{Component, Path};

pub const ENV: &str = "VIBEOS_ARM64_MEDIA_DIR";
pub const DEFAULT_DIR: &str = "qemu";
/// Written by `mkramdisk.sh --fex-out-dir` beside the images it masters: the sha256
/// of the build stamp it mastered from. Media outside `qemu/` is never stamped by
/// `build`, so this is what ties it to the build it came from.
pub const MASTERED_FROM: &str = "mastered-from.json";

/// The media directory for an override value (unset or empty means `qemu`). Refuses
/// an absolute path or one that leaves the repo: the readers join it onto the repo.
pub fn dir_from(raw: Option<&str>) -> Result<String, String> {
    let raw = raw.map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Ok(DEFAULT_DIR.into());
    }
    let p = Path::new(raw);
    let ok = p
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !ok {
        return Err(format!(
            "{ENV}={raw:?} must be a directory relative to the repo root, inside it"
        ));
    }
    Ok(raw.trim_end_matches('/').into())
}
/// The process environment's media directory.
pub fn dir() -> Result<String, String> {
    dir_from(std::env::var(ENV).ok().as_deref())
}
pub fn boot_rel(dir: &str) -> String {
    format!("{dir}/boot.img")
}
pub fn ramdisk_rel(dir: &str) -> String {
    format!("{dir}/ramdisk.img")
}
pub fn is_default(dir: &str) -> bool {
    dir == DEFAULT_DIR
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unset_and_empty_are_qemu() {
        assert_eq!(dir_from(None).unwrap(), "qemu");
        assert_eq!(dir_from(Some("  ")).unwrap(), "qemu");
    }
    #[test]
    fn a_relative_dir_is_taken_as_given() {
        assert_eq!(dir_from(Some("qemu/fex/")).unwrap(), "qemu/fex");
        assert_eq!(boot_rel("qemu/fex"), "qemu/fex/boot.img");
        assert_eq!(ramdisk_rel("qemu/fex"), "qemu/fex/ramdisk.img");
    }
    #[test]
    fn escapes_are_refused() {
        for bad in ["/tmp/x", "../sibling/qemu", "qemu/../../x"] {
            assert!(dir_from(Some(bad)).is_err(), "{bad}");
        }
    }
}
