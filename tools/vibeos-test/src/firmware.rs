//! UEFI firmware blobs (`qemu/QEMU_EFI.fd`, `efivars.fd`, `OVMF32_{CODE,VARS}.fd`).
//!
//! They are NOT tracked in git (2026-12-10: the repo is public, and shipping third-party
//! firmware binaries in it was never the intent). The exact bytes every boot has used since
//! 2026-06-07 live in a store outside all worktrees, pinned by `qemu/firmware.sha256`, and are
//! copied into a worktree's `qemu/` on first use. Every consumer (QEMU args, Windows staging,
//! `start.sh`) keeps reading `qemu/<name>`, so nothing downstream changes.
//!
//! Store: `$VIBEOS_FIRMWARE_DIR`, else `$HOME/.local/share/vibeos/firmware`. A missing store, a
//! missing entry or a hash mismatch is a hard error naming the fix. A blob already present in
//! `qemu/` is left alone (a local override stays possible); only a MISSING one is provisioned.

use crate::{Error, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const PINS: &str = "qemu/firmware.sha256";

pub fn store_dir() -> Result<PathBuf> {
    if let Some(d) = std::env::var_os("VIBEOS_FIRMWARE_DIR") {
        return Ok(PathBuf::from(d));
    }
    let home = std::env::var_os("HOME").ok_or("HOME is unset; set VIBEOS_FIRMWARE_DIR")?;
    Ok(PathBuf::from(home).join(".local/share/vibeos/firmware"))
}

fn pinned(root: &Path, name: &str) -> Result<String> {
    let path = root.join(PINS);
    let text = fs::read_to_string(&path)
        .map_err(|e| Error::new(format!("cannot read {}: {e}", path.display())))?;
    text.lines()
        .filter_map(|l| l.split_once("  "))
        .find(|(_, n)| n.trim() == name)
        .map(|(h, _)| h.trim().to_ascii_lowercase())
        .ok_or_else(|| Error::new(format!("{name} has no pin in {}", path.display())))
}

fn sha256(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)
        .map_err(|e| Error::new(format!("cannot open {}: {e}", path.display())))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

/// Make `root/qemu/<name>` exist, copying the pinned blob from the store if it is missing.
pub fn ensure(root: &Path, name: &str) -> Result<PathBuf> {
    let dest = root.join("qemu").join(name);
    if dest.is_file() {
        return Ok(dest);
    }
    let store = store_dir()?;
    let src = store.join(name);
    let fix = format!(
        "fix: put the pinned blob at {} (sha256 in {PINS}; copy it from any machine's firmware store, \
         or set VIBEOS_FIRMWARE_DIR)",
        src.display()
    );
    // Name the missing blob in every failure, including a tree with no pins file: the
    // provisioning preflight reports each one as its own actionable finding.
    let want = pinned(root, name).map_err(|e| {
        Error::new(format!(
            "UEFI firmware {name} is missing from {} ({e})\n    {fix}",
            dest.display()
        ))
    })?;
    if !src.is_file() {
        return Err(Error::new(format!(
            "UEFI firmware {name} is missing from {} and from the store\n    {fix}",
            dest.display()
        )));
    }
    let got = sha256(&src)?;
    if got != want {
        return Err(Error::new(format!(
            "firmware store {} has sha256 {got}, {PINS} pins {want}\n    {fix}",
            src.display()
        )));
    }
    fs::create_dir_all(dest.parent().unwrap())?;
    let tmp = dest.with_extension(format!("fd.partial-{}", std::process::id()));
    fs::copy(&src, &tmp)
        .map_err(|e| Error::new(format!("copy {} -> {}: {e}", src.display(), tmp.display())))?;
    // The store copy is read-only; the worktree copy must be writable like a normal file.
    let mut perm = fs::metadata(&tmp)?.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    fs::set_permissions(&tmp, perm)?;
    fs::rename(&tmp, &dest)?;
    Ok(dest)
}

/// Every blob `arch` boots with. amd64 UEFI uses the system OVMF and needs none of ours.
pub fn names_for(arch: &str) -> &'static [&'static str] {
    if arch.starts_with("arm64") {
        &["QEMU_EFI.fd", "efivars.fd"]
    } else if arch.starts_with("i386") {
        &["OVMF32_CODE.fd", "OVMF32_VARS.fd"]
    } else {
        &[]
    }
}

pub fn ensure_for(root: &Path, arch: &str) -> Result<()> {
    for name in names_for(arch) {
        ensure(root, name)?;
    }
    Ok(())
}

/// Every blob `arch` is missing and cannot be provisioned, one actionable finding each.
pub fn gaps_for(root: &Path, arch: &str) -> Vec<String> {
    names_for(arch)
        .iter()
        .filter_map(|n| ensure(root, n).err().map(|e| e.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(blob: &[u8], pin_ok: bool) -> (tempfile::TempDir, tempfile::TempDir) {
        let root = tempfile::tempdir().unwrap();
        let store = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("qemu")).unwrap();
        fs::write(store.path().join("QEMU_EFI.fd"), blob).unwrap();
        let h = format!("{:x}", Sha256::digest(if pin_ok { blob } else { b"other" }));
        fs::write(root.path().join(PINS), format!("{h}  QEMU_EFI.fd\n")).unwrap();
        (root, store)
    }

    #[test]
    fn provisions_a_missing_blob_and_rejects_a_wrong_hash() {
        let (root, store) = tree(b"firmware", true);
        unsafe { std::env::set_var("VIBEOS_FIRMWARE_DIR", store.path()) };
        let p = ensure(root.path(), "QEMU_EFI.fd").unwrap();
        assert_eq!(fs::read(p).unwrap(), b"firmware");

        let (root, store) = tree(b"firmware", false);
        unsafe { std::env::set_var("VIBEOS_FIRMWARE_DIR", store.path()) };
        let e = ensure(root.path(), "QEMU_EFI.fd").unwrap_err().to_string();
        assert!(e.contains("pins"), "{e}");
        assert!(!root.path().join("qemu/QEMU_EFI.fd").exists());
        unsafe { std::env::remove_var("VIBEOS_FIRMWARE_DIR") };
    }
}
