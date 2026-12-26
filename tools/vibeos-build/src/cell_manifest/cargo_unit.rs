//! Which build-script unit a linked image came from.
//!
//! A cell's crate can have several units in one `release` dir: a changed profile or cargo
//! gives it a new hash and leaves the old unit beside the new. Dates do not say which one an
//! image was linked in, since a switch back reuses the older without running it. Cargo's own
//! records do, and this reads them.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Sixteen hex digits, cargo's hash of a unit.
fn is_hash(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// One unit of a profile, as cargo keeps it. Up to 1.99 a unit's fingerprint is in
/// `.fingerprint/<pkg>-<hash>`, what it compiled in `deps/`, by hash, and a build script's
/// output in `build/<pkg>-<hash>`. From 1.100 on one dir, `build/<pkg>/<hash>`, holds it all.
#[derive(Debug, Clone)]
pub struct Unit {
    pub pkg: String,
    pub hash: String,
    pub fingerprint: PathBuf,
    /// 1.100: the unit's own dir.
    pub own_dir: Option<PathBuf>,
}

impl Unit {
    /// The unit's path below `build/`, which names it in every depfile.
    pub fn id(&self) -> String {
        let sep = if self.own_dir.is_some() { '/' } else { '-' };
        format!("{}{sep}{}", self.pkg, self.hash)
    }
    /// The files it may have compiled to a binary `bin` with this extension.
    fn binaries(&self, release: &Path, bin: &str, ext: &str) -> Vec<PathBuf> {
        let stem = bin.replace('-', "_");
        match &self.own_dir {
            None => vec![release.join(format!("deps/{stem}-{}.{ext}", self.hash))],
            Some(own) => [stem.as_str(), bin]
                .map(|b| own.join(format!("out/{b}.{ext}")))
                .into(),
        }
    }
    /// The dep-info rustc wrote for it, if it is there.
    pub fn dep_info(&self, release: &Path) -> Option<PathBuf> {
        match &self.own_dir {
            None => {
                let end = format!("-{}.d", self.hash);
                entries(&release.join("deps"))
                    .into_iter()
                    .find(|p| file_name(p).ends_with(&end))
            }
            Some(own) => entries(&own.join("out"))
                .into_iter()
                .find(|p| p.extension().is_some_and(|x| x == "d")),
        }
    }
}

/// 1.100's unit dirs `build/<pkg>/<hash>` of a profile, with or without a fingerprint in them.
pub fn unit_dirs(release: &Path) -> Vec<(String, PathBuf)> {
    let real_dir = |p: &PathBuf| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let mut out = Vec::new();
    for pkg in entries(&release.join("build")).into_iter().filter(real_dir) {
        let name = file_name(&pkg);
        if split_id(&name).is_none() {
            let units = entries(&pkg)
                .into_iter()
                .filter(|u| is_hash(&file_name(u)) && real_dir(u));
            out.extend(units.map(|u| (name.clone(), u)));
        }
    }
    out.sort();
    out
}

/// Every unit cargo has registered in a profile, in either layout.
pub fn units(release: &Path) -> std::io::Result<Vec<Unit>> {
    let register = release.join(".fingerprint");
    let old = match fs::read_dir(&register) {
        // Beside a target dir's triples lies the file CACHEDIR.TAG.
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            vec![]
        }
        Err(e) => {
            return Err(std::io::Error::new(
                e.kind(),
                format!("{}: {e}", register.display()),
            ))
        }
        Ok(list) => list
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect(),
    };
    let old = old.into_iter().filter_map(|fingerprint| {
        let name = file_name(&fingerprint);
        let (pkg, hash) = split_id(&name)?;
        Some(Unit {
            pkg: pkg.into(),
            hash: hash.into(),
            fingerprint,
            own_dir: None,
        })
    });
    let new = unit_dirs(release).into_iter().map(|(pkg, dir)| Unit {
        pkg,
        hash: file_name(&dir),
        fingerprint: dir.join("fingerprint"),
        own_dir: Some(dir),
    });
    Ok(old.chain(new.filter(|u| u.fingerprint.is_dir())).collect())
}

/// `<pkg>-<hash>` or `<pkg>/<hash>`, taken apart.
pub fn split_id(id: &str) -> Option<(&str, &str)> {
    let at = id.len().checked_sub(17)?;
    let (pkg, hash) = (id.get(..at)?, id.get(at + 1..)?);
    let sep = matches!(id.as_bytes()[at], b'-' | b'/');
    (sep && !pkg.is_empty() && !pkg.contains('/') && is_hash(hash)).then_some((pkg, hash))
}

/// The unit of `krate` that a path names, given what follows its `/build/`.
pub fn named_in<'a>(below_build: &'a str, krate: &str) -> Option<&'a str> {
    let id = below_build.get(..krate.len() + 17)?;
    let ends = below_build[id.len()..]
        .chars()
        .next()
        .is_none_or(|c| c == '/');
    (ends && split_id(id)?.0 == krate).then_some(id)
}

/// Every build script that ran in a profile: its package, its id, and what it printed.
pub fn script_runs(release: &Path) -> Vec<(String, String, PathBuf)> {
    let build = release.join("build");
    let old = entries(&build).into_iter().filter_map(|d| {
        let id = file_name(&d);
        Some((split_id(&id)?.0.to_owned(), id.clone(), d.join("output")))
    });
    let new = unit_dirs(release).into_iter().map(|(pkg, d)| {
        let id = format!("{pkg}/{}", file_name(&d));
        (pkg, id, d.join("run/stdout"))
    });
    let mut out: Vec<_> = old
        .chain(new)
        .filter(|(_, _, output)| output.is_file())
        .collect();
    out.sort();
    out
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

/// The id of the build-script run cargo linked `image` from, by cargo's own records: the image
/// is a hard link to (or, in a copied tree, the bytes of) what one unit of the crate compiled;
/// that unit's fingerprint holds that of the build-script run it read; and the run is another
/// unit, with a fingerprint of its own. Ok(None): cargo has no record
/// of this image. Err: it has, and the run is not here, or there are two.
pub fn linked_unit(
    release: &Path,
    krate: &str,
    bin: &str,
    image: &Path,
) -> Result<Option<String>, String> {
    use std::os::unix::fs::MetadataExt;
    let mut units = units(release).map_err(|e| e.to_string())?;
    units.retain(|u| u.pkg == krate);
    let ext = image.extension().unwrap_or_default().to_string_lossy();
    let id = |p: &Path| fs::metadata(p).map(|m| (m.dev(), m.ino(), m.len())).ok();
    let own = id(image);
    let (mut same, mut equal) = (Vec::new(), Vec::new());
    for unit in &units {
        for built in unit.binaries(release, bin, &ext) {
            let Some(theirs) = id(&built) else { continue };
            if Some(theirs) == own {
                same.push(unit);
            } else if own.is_some_and(|o| o.2 == theirs.2)
                && fs::read(&built).ok() == fs::read(image).ok()
            {
                equal.push(unit);
            }
        }
    }
    let mut runs = BTreeSet::new();
    for unit in if same.is_empty() { equal } else { same } {
        let print = unit.fingerprint.join(format!("bin-{bin}.json"));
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
    let units: BTreeSet<String> = units
        .iter()
        .filter(|u| {
            fs::read_to_string(u.fingerprint.join("run-build-script-build-script-build"))
                .is_ok_and(|f| runs.contains(f.trim()))
        })
        .map(Unit::id)
        .collect();
    match units.len() {
        1 => Ok(units.into_iter().next()),
        0 => Err("the build-script run its image was linked from is gone".into()),
        n => Err(format!("{n} build-script units match its image")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbb";
    const RUN: &str = "0000000000000001";
    const OTHER_RUN: &str = "0000000000000002";

    fn put(root: &Path, rel: &str, text: &str) -> PathBuf {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, text).unwrap();
        p
    }

    /// Two links of `x-cargo`, each from its own build-script run, in one layout.
    fn release(own_dirs: bool) -> (tempfile::TempDir, [String; 2]) {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        let sep = if own_dirs { '/' } else { '-' };
        let ids = [RUN, OTHER_RUN].map(|h| format!("x-cargo{sep}{h}"));
        for (link, run, n) in [(A, RUN, 1u64), (B, OTHER_RUN, 2)] {
            let print = |h: &str| match own_dirs {
                true => format!("build/x-cargo/{h}/fingerprint"),
                false => format!(".fingerprint/x-cargo-{h}"),
            };
            let deps = format!(r#"{{"deps":[[0,"build_script_build",false,{n}]]}}"#);
            put(r, &format!("{}/bin-x-y.json", print(link)), &deps);
            let hex = format!("{n:02x}00000000000000");
            put(
                r,
                &format!("{}/run-build-script-build-script-build", print(run)),
                &hex,
            );
            let (built, dep, said) = match own_dirs {
                true => {
                    let own = format!("build/x-cargo/{link}/out");
                    (
                        format!("{own}/x_y.exe"),
                        format!("{own}/x_y.d"),
                        format!("build/x-cargo/{run}/run/stdout"),
                    )
                }
                false => (
                    format!("deps/x_y-{link}.exe"),
                    format!("deps/x_y-{link}.d"),
                    format!("build/x-cargo-{run}/output"),
                ),
            };
            put(r, &built, &format!("image {n}"));
            put(r, &dep, "x: y");
            put(r, &said, "cargo:x");
        }
        (t, ids)
    }

    #[test]
    fn a_linked_image_names_its_build_script_run_in_either_layout() {
        for own_dirs in [false, true] {
            let (t, ids) = release(own_dirs);
            let image = put(t.path(), "x-y.exe", "image 2");
            let of = |image: &Path| linked_unit(t.path(), "x-cargo", "x-y", image);
            assert_eq!(of(&image).unwrap().as_ref(), Some(&ids[1]), "{own_dirs}");
            fs::write(&image, "image 3").unwrap();
            assert_eq!(of(&image).unwrap(), None, "{own_dirs}: not linked here");
            fs::write(&image, "image 1").unwrap();
            let run = t.path().join(if own_dirs {
                "build/x-cargo"
            } else {
                ".fingerprint"
            });
            let run = run.join(if own_dirs { RUN.into() } else { ids[0].clone() });
            fs::remove_dir_all(run).unwrap();
            assert!(of(&image).unwrap_err().contains("is gone"), "{own_dirs}");

            let runs: Vec<String> = script_runs(t.path()).into_iter().map(|r| r.1).collect();
            assert_eq!(
                runs,
                if own_dirs {
                    ids[1..].to_vec()
                } else {
                    ids.to_vec()
                }
            );
            let units = units(t.path()).unwrap();
            assert_eq!(units.len(), 3, "{own_dirs}");
            let tag = put(t.path(), "CACHEDIR.TAG", "");
            assert!(super::units(&tag.join("release")).unwrap().is_empty());
            let link = units.iter().find(|u| u.hash == A).unwrap();
            assert!(link.dep_info(t.path()).is_some(), "{own_dirs}");
        }
    }

    #[test]
    fn an_id_is_read_from_a_path_only_whole_and_only_for_its_crate() {
        for id in [format!("x-cargo-{A}"), format!("x-cargo/{A}")] {
            assert_eq!(split_id(&id), Some(("x-cargo", A)));
            for rest in ["", "/out/objs/a.o"] {
                assert_eq!(
                    named_in(&format!("{id}{rest}"), "x-cargo"),
                    Some(id.as_str())
                );
                assert_eq!(named_in(&format!("{id}{rest}"), "cargo"), None);
            }
            assert_eq!(named_in(&format!("{id}0/out"), "x-cargo"), None);
        }
        for no in [
            "",
            "x",
            A,
            "x-cargo-aaaa",
            "a/b/aaaaaaaaaaaaaaaa",
            "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
        ] {
            assert_eq!(split_id(no), None, "{no}");
        }
    }
}
