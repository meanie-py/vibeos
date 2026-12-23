//! Which build-script unit a linked image came from.
//!
//! A cell's crate can have several units in one `release` dir: a changed profile or cargo
//! gives it a new hash and leaves the old unit beside the new. Dates do not say which one an
//! image was linked in, since a switch back reuses the older without running it. Cargo's own
//! records do, and this reads them.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// `-<16 hex>`: cargo's hash of a unit, at the end of its directory's name.
pub fn unit_hash<'a>(name: &'a str, krate: &str) -> Option<&'a str> {
    let hash = name.strip_prefix(krate)?.strip_prefix('-')?;
    (hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hash)
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let list = fs::read_dir(dir).into_iter().flatten().flatten();
    list.map(|e| e.path()).collect()
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The build-script run cargo linked `image` from, by cargo's own records: the image is a
/// hard link to (or, in a copied tree, the bytes of) `deps/<bin>-<hash>.<ext>`; the
/// fingerprint of `<crate>-<hash>` holds that of the build-script run it read; and the
/// run's own fingerprint is in `.fingerprint/<crate>-<unit>`. Ok(None): cargo has no record
/// of this image. Err: it has, and the run is not here, or there are two.
pub fn linked_unit(
    release: &Path,
    krate: &str,
    bin: &str,
    image: &Path,
) -> Result<Option<String>, String> {
    use std::os::unix::fs::MetadataExt;
    let prints: Vec<PathBuf> = entries(&release.join(".fingerprint"))
        .into_iter()
        .filter(|d| unit_hash(&file_name(d), krate).is_some())
        .collect();
    let ext = image.extension().unwrap_or_default().to_string_lossy();
    let id = |p: &Path| fs::metadata(p).map(|m| (m.dev(), m.ino(), m.len())).ok();
    let own = id(image);
    let (mut same, mut equal) = (Vec::new(), Vec::new());
    for d in &prints {
        let name = file_name(d);
        let hash = unit_hash(&name, krate).unwrap_or_default();
        let built = release.join(format!("deps/{}-{hash}.{ext}", bin.replace('-', "_")));
        let Some(theirs) = id(&built) else { continue };
        if Some(theirs) == own {
            same.push(d);
        } else if own.is_some_and(|o| o.2 == theirs.2)
            && fs::read(&built).ok() == fs::read(image).ok()
        {
            equal.push(d);
        }
    }
    let mut runs = BTreeSet::new();
    for d in if same.is_empty() { equal } else { same } {
        let print = d.join(format!("bin-{bin}.json"));
        let text = fs::read_to_string(&print).map_err(|e| format!("{}: {e}", print.display()))?;
        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", print.display()))?;
        // deps: [[package id, name, public, fingerprint], ...]
        let run = json["deps"].as_array().into_iter().flatten().find_map(|x| {
            (x[1] == "build_script_build")
                .then(|| x[3].as_u64())
                .flatten()
        });
        let run = run.ok_or_else(|| format!("{} names no build-script run", print.display()))?;
        // Cargo writes a fingerprint's file as the hex of its bytes, lowest first.
        runs.insert(
            run.to_le_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
        );
    }
    if runs.is_empty() {
        return Ok(None);
    }
    let units: BTreeSet<String> = prints
        .iter()
        .filter(|d| {
            fs::read_to_string(d.join("run-build-script-build-script-build"))
                .is_ok_and(|f| runs.contains(f.trim()))
        })
        .map(|d| file_name(d))
        .collect();
    match units.len() {
        1 => Ok(units.into_iter().next()),
        0 => Err("the build-script run its image was linked from is gone".into()),
        n => Err(format!("{n} build-script units match its image")),
    }
}
