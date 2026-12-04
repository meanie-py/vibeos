//! `vibeos-cli fex-cache`: build the FEX code caches the image ships, in one command.
//!
//! The caches come from a training boot. The payload's sweep writes code maps, the guest's
//! own generators (`fexcachegen64/32.exe`) compile them, and appstorm exports the result to a
//! USB stick with a `MANIFEST.TXT` written last. This command runs that boot through the real
//! `smoke` front door, so staleness, payload and media guards all still fire. It then takes the
//! caches off the kept stick into `qemu/fex-cache/`, and with `--build` stages them into the
//! image (mkramdisk `VIBEOS_FEX_CACHE_DIR`).
//!
//! It replaces a three-step hand recipe (wow64-plan.md). The step that cost a night was getting
//! the export off the VM at all, so every step here hard-fails rather than producing a smaller
//! cache set. The swap into the output dir happens only after the whole manifest checks out.
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use vibeos_build::{build_policy::Environment, Error, Result};

const TRAINING_TRIPWIRE: &str = "FEX_ENABLECODECACHINGWIP=1 FEX_ENABLELAZYCODECACHINGWIP=1";

/// One cache the manifest lists, checked against the file extracted beside it.
#[derive(Debug, PartialEq)]
pub struct Manifest {
    pub entries: Vec<(String, u64)>,
    /// The config id every cache's name ends in (`<image>-<fileid>-<configid>`).
    pub config_id: String,
}

/// Parse and check `MANIFEST.TXT` (`name size\r\n` per cache) against `dir`. It refuses an empty
/// manifest, a size mismatch, a listed file that is missing, an unlisted file, and a set that
/// mixes config ids (a set trained under two configurations never comes from one boot).
pub fn check_manifest(dir: &Path) -> Result<Manifest> {
    let text = fs::read_to_string(dir.join("MANIFEST.TXT"))
        .map_err(|e| Error::new(format!("fex-cache: no MANIFEST.TXT in {}: {e}", dir.display())))?;
    let mut entries = Vec::new();
    let mut ids = BTreeMap::<String, usize>::new();
    for line in text.lines().map(|l| l.trim_end_matches('\r')).filter(|l| !l.is_empty()) {
        let (name, size) = line
            .rsplit_once(' ')
            .ok_or_else(|| Error::new(format!("fex-cache: bad manifest line {line:?}")))?;
        let size: u64 = size
            .parse()
            .map_err(|_| Error::new(format!("fex-cache: bad size in manifest line {line:?}")))?;
        let actual = fs::metadata(dir.join(name))
            .map_err(|_| Error::new(format!("fex-cache: {name} is in the manifest but was not extracted")))?
            .len();
        if actual != size {
            return Err(Error::new(format!(
                "fex-cache: {name} is {actual} bytes, the manifest says {size} (a truncated export)"
            )));
        }
        let id = name.rsplit('-').next().unwrap_or("");
        if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::new(format!("fex-cache: {name} does not end in a config id")));
        }
        *ids.entry(id.to_owned()).or_default() += 1;
        entries.push((name.to_owned(), size));
    }
    if entries.is_empty() {
        return Err(Error::new("fex-cache: the manifest lists no caches"));
    }
    if ids.len() != 1 {
        return Err(Error::new(format!("fex-cache: the caches carry {} config ids: {ids:?}", ids.len())));
    }
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name != "MANIFEST.TXT" && !entries.iter().any(|(n, _)| *n == name) {
            return Err(Error::new(format!("fex-cache: {name} was extracted but is not in the manifest")));
        }
    }
    let config_id = ids.into_keys().next().unwrap_or_default();
    Ok(Manifest { entries, config_id })
}

/// The byte offset of the stick's first partition, read from its MBR rather than assumed:
/// the harness builds the stick (`config.rs` `stick`), and its layout is that code's to change.
pub fn first_partition_offset(raw: &Path) -> Result<u64> {
    use std::io::Read;
    let mut mbr = [0u8; 512];
    fs::File::open(raw)?.read_exact(&mut mbr)?;
    if mbr[510] != 0x55 || mbr[511] != 0xAA {
        return Err(Error::new(format!("fex-cache: {} has no MBR signature", raw.display())));
    }
    let lba = u32::from_le_bytes([mbr[0x1C6], mbr[0x1C7], mbr[0x1C8], mbr[0x1C9]]);
    if lba == 0 {
        return Err(Error::new(format!("fex-cache: {} has no first partition", raw.display())));
    }
    Ok(u64::from(lba) * 512)
}

fn run(what: &str, command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .map_err(|e| Error::new(format!("fex-cache: {what} did not start: {e}")))?;
    if !status.success() {
        return Err(Error::new(format!("fex-cache: {what} failed ({status})")));
    }
    Ok(())
}

/// Take the caches off a kept stick (`usbdisk.qcow2`) into `out`. The new set is extracted
/// and checked in `out.new`, and replaces `out` only once it is complete.
pub fn extract(stick: &Path, out: &Path, scratch: &Path) -> Result<Manifest> {
    let raw = scratch.join("stick.raw");
    run(
        "qemu-img convert",
        Command::new("qemu-img").args(["convert", "-O", "raw"]).arg(stick).arg(&raw),
    )?;
    let offset = first_partition_offset(&raw)?;
    let staging = out.with_extension("new");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging)?;
    let image = format!("{}@@{offset}", raw.display());
    run(
        "mcopy (is FEXCACHE on the stick? the export may not have run)",
        Command::new("mcopy")
            .args(["-s", "-n", "-i", &image, "::/FEXCACHE/*"])
            .arg(&staging),
    )?;
    let manifest = check_manifest(&staging)?;
    let _ = fs::remove_file(&raw);
    let old = out.with_extension("old");
    let _ = fs::remove_dir_all(&old);
    if out.exists() {
        fs::rename(out, &old)?;
    }
    fs::rename(&staging, out)?;
    let _ = fs::remove_dir_all(&old);
    Ok(manifest)
}

fn text<'a>(args: &'a Value, key: &str) -> &'a str {
    args[key].as_str().unwrap_or("")
}

fn absolute(repo: &Path, path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.is_absolute() {
        p
    } else {
        repo.join(p)
    }
}

/// `vibeos-cli fex-cache`.
pub fn fex_cache(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let arch = text(args, "arch");
    let payload = text(args, "payload");
    let out = absolute(repo, text(args, "out"));
    let scratch = repo.join(".cache").join("fex-cache-train");
    let cli = repo.join("vibeos-cli");
    let stick = if let Some(from) = args["from_stick"].as_str().filter(|s| !s.is_empty()) {
        absolute(repo, from)
    } else {
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch)?;
        let smp = args["smp"].as_i64().unwrap_or(2).to_string();
        let mib = args["stick_mib"].as_i64().unwrap_or(1024).to_string();
        println!("fex-cache: training boot ({payload}, --smp {smp}, {mib} MiB stick); about 50 min");
        let mut smoke = Command::new(&cli);
        smoke
            .current_dir(repo)
            .envs(env)
            .env("VIBEOS_QEMU_USB_DISK", "1")
            .env("VIBEOS_QEMU_USB_STICK_MIB", &mib)
            .env("VIBEOS_QEMU_USB_STICK_KEEP", &scratch)
            .args(["smoke", "--arch", arch, "--payload", payload, "--smp", &smp])
            .args(["--tripwire", TRAINING_TRIPWIRE]);
        if args["allow_stale"].as_bool() == Some(true) {
            smoke.arg("--allow-stale");
        }
        run("the training smoke", &mut smoke)?;
        scratch.join("usbdisk.qcow2")
    };
    if !stick.is_file() {
        return Err(Error::new(format!("fex-cache: no stick at {}", stick.display())));
    }
    fs::create_dir_all(&scratch)?;
    let manifest = extract(&stick, &out, &scratch)?;
    let bytes: u64 = manifest.entries.iter().map(|(_, s)| s).sum();
    println!(
        "fex-cache: {} caches, {bytes} bytes, config {} -> {}",
        manifest.entries.len(),
        manifest.config_id,
        out.display()
    );
    if args["build"].as_bool() == Some(true) {
        println!("fex-cache: building the image with the caches");
        run(
            "the build",
            Command::new(&cli)
                .current_dir(repo)
                .envs(env)
                .env("VIBEOS_FEX", "1")
                .env("VIBEOS_PAYLOAD", payload)
                .env("VIBEOS_FEX_CACHE_DIR", &out)
                .args(["build", "--arch", arch]),
        )?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "1ea6a04dd7055118";

    fn set(dir: &Path, files: &[(&str, usize)], manifest: &[(&str, usize)]) {
        for (name, size) in files {
            fs::write(dir.join(name), vec![0u8; *size]).unwrap();
        }
        let text: String = manifest.iter().map(|(n, s)| format!("{n} {s}\r\n")).collect();
        fs::write(dir.join("MANIFEST.TXT"), text).unwrap();
    }

    #[test]
    fn a_complete_set_checks_out() {
        let t = tempfile::tempdir().unwrap();
        let a = format!("notepad.exe-0123456789abcdef-{ID}");
        let b = format!("calc.exe-fedcba9876543210-{ID}");
        set(t.path(), &[(&a, 10), (&b, 3)], &[(&a, 10), (&b, 3)]);
        let m = check_manifest(t.path()).unwrap();
        assert_eq!(m.entries.len(), 2);
        assert_eq!(m.config_id, ID);
    }

    #[test]
    fn a_truncated_missing_or_extra_file_fails() {
        let name = format!("notepad.exe-0123456789abcdef-{ID}");
        let t = tempfile::tempdir().unwrap();
        set(t.path(), &[(&name, 9)], &[(&name, 10)]);
        assert!(check_manifest(t.path()).unwrap_err().message.contains("truncated"));
        let t = tempfile::tempdir().unwrap();
        set(t.path(), &[], &[(&name, 10)]);
        assert!(check_manifest(t.path()).unwrap_err().message.contains("not extracted"));
        let t = tempfile::tempdir().unwrap();
        set(t.path(), &[(&name, 1), ("stray", 1)], &[(&name, 1)]);
        assert!(check_manifest(t.path()).unwrap_err().message.contains("not in the manifest"));
    }

    #[test]
    fn an_empty_or_mixed_set_fails() {
        let t = tempfile::tempdir().unwrap();
        set(t.path(), &[], &[]);
        assert!(check_manifest(t.path()).unwrap_err().message.contains("no caches"));
        let t = tempfile::tempdir().unwrap();
        let a = format!("a.exe-0123456789abcdef-{ID}");
        let b = "b.exe-0123456789abcdef-0000000000000000";
        set(t.path(), &[(&a, 1), (b, 1)], &[(&a, 1), (b, 1)]);
        assert!(check_manifest(t.path()).unwrap_err().message.contains("2 config ids"));
    }

    #[test]
    fn the_partition_offset_comes_from_the_mbr() {
        let t = tempfile::tempdir().unwrap();
        let raw = t.path().join("s.raw");
        let mut mbr = vec![0u8; 512];
        mbr[0x1C6..0x1CA].copy_from_slice(&2048u32.to_le_bytes());
        mbr[510] = 0x55;
        mbr[511] = 0xAA;
        fs::write(&raw, &mbr).unwrap();
        assert_eq!(first_partition_offset(&raw).unwrap(), 1 << 20);
        fs::write(&raw, vec![0u8; 512]).unwrap();
        assert!(first_partition_offset(&raw).is_err());
    }
}
