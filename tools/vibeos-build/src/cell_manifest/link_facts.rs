//! What scan_import_shadows needs of a cell's link beyond the image: the names its import
//! libraries offer that a Rust object file on the same link line defines too. The cell cache
//! keeps this extract with a cell, since a hit brings back neither the link line nor the
//! archives (1.0 to 1.7 GB an arch that the cache does not hold). It is input, not a
//! verdict: exceptions, baseline and the comparison with the image stay in the lint.
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The file under a restored cell's `cell-objs`.
pub const FILE: &str = "link-facts.tsv";
/// The first line's name. An extract of another version is not read.
const VERSION: &str = "vibeos-link-facts-v1";

/// What the link line's archives contribute, from `llvm-nm -A --defined-only --extern-only`:
/// each rustc member's strong definitions (`<archive>:<member>` -> its crate and symbols)
/// and the short-import thunks (symbol -> DLL).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Defs {
    pub members: BTreeMap<String, (String, BTreeSet<String>)>,
    pub thunks: BTreeMap<String, String>,
}

fn is_dll_member(member: &str) -> bool {
    let lower = member.to_ascii_lowercase();
    [
        ".dll", ".sys", ".exe", ".drv", ".cpl", ".ocx", ".efi", ".acm", ".ax", ".tsp",
    ]
    .iter()
    .any(|x| lower.ends_with(x))
}

pub fn add_defs(nm: &str, into: &mut Defs) {
    for line in nm.lines() {
        let Some((head, rest)) = line.rsplit_once(": ") else {
            continue;
        };
        let member = head.rsplit_once(':').map_or(head, |(_, m)| m);
        let mut f = rest.split_whitespace();
        let (Some(_addr), Some(kind), Some(sym), None) = (f.next(), f.next(), f.next(), f.next())
        else {
            continue;
        };
        if is_dll_member(member) {
            if kind == "T" {
                into.thunks
                    .entry(sym.to_string())
                    .or_insert_with(|| member.to_string());
            }
        } else if member.ends_with(".rcgu.o") && matches!(kind, "T" | "D" | "B" | "R") {
            let krate = member.split('-').next().unwrap_or(member).to_string();
            let entry = into
                .members
                .entry(head.to_string())
                .or_insert_with(|| (krate, BTreeSet::new()));
            entry.1.insert(sym.to_string());
        }
    }
}

/// The archives on a build script's link line, in order: `cargo:rustc-link-arg=` paths that
/// are archives (`.a`, `.lib`, or a content-addressed blob).
pub fn link_archives(output: &str) -> impl Iterator<Item = &str> {
    output
        .lines()
        .filter_map(|l| l.strip_prefix("cargo:rustc-link-arg="))
        .map(str::trim)
        .filter(|a| !a.starts_with('-'))
        .filter(|a| a.ends_with(".a") || a.ends_with(".lib") || a.contains("/blobs/"))
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Only what can matter: a finding needs a name on both sides, so the members that define one
/// some import library offers, with all their names (which tell whether the link loaded the
/// member), and those imports.
fn both_sides(defs: &Defs) -> Defs {
    let members: BTreeMap<_, _> = defs
        .members
        .iter()
        .filter(|(_, (_, syms))| syms.iter().any(|s| defs.thunks.contains_key(s)))
        .map(|(m, v)| (m.clone(), v.clone()))
        .collect();
    let named = |sym: &String| members.values().any(|(_, syms)| syms.contains(sym));
    let thunks = defs
        .thunks
        .iter()
        .filter(|(sym, _)| named(sym))
        .map(|(s, d)| (s.clone(), d.clone()))
        .collect();
    Defs { members, thunks }
}

/// The extract for `image`, the bytes that this link made.
pub fn write(defs: &Defs, image: &[u8]) -> String {
    let defs = both_sides(defs);
    let mut out = format!("{VERSION}\t{}\n", sha(image));
    for (sym, dll) in &defs.thunks {
        out += &format!("i\t{sym}\t{dll}\n");
    }
    // By content, without its archive: that path, and so the order, differs between trees.
    let mut members: Vec<_> = defs.members.values().collect();
    members.sort();
    for (krate, syms) in members {
        out += &format!("m\t{krate}\n");
        for sym in syms {
            out += &format!("s\t{sym}\n");
        }
    }
    out
}

/// The extract beside `image`, or why it says nothing about it.
pub fn read(text: &str, image: &[u8]) -> Result<Defs, String> {
    let mut lines = text.lines();
    match lines.next().and_then(|l| l.split_once('\t')) {
        Some((VERSION, of)) if of == sha(image) => {}
        Some((VERSION, _)) => return Err("its link facts are of another image".into()),
        _ => return Err("its link facts have another format".into()),
    }
    let mut defs = Defs::default();
    let mut member = None;
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        match (f.as_slice(), &member) {
            (["i", sym, dll], _) => {
                defs.thunks.insert((*sym).into(), (*dll).into());
            }
            (["m", krate], _) => {
                let name = format!("{:06}", defs.members.len());
                defs.members
                    .insert(name.clone(), ((*krate).into(), BTreeSet::new()));
                member = Some(name);
            }
            (["s", sym], Some(name)) => {
                if let Some((_, syms)) = defs.members.get_mut(name) {
                    syms.insert((*sym).into());
                }
            }
            _ => return Err(format!("its link facts have a line nobody wrote: {line}")),
        }
    }
    Ok(defs)
}

/// The definitions of `archives`, all of which must be there.
pub fn of_archives(nm: &Path, archives: &[PathBuf]) -> Result<Defs, String> {
    let mut defs = Defs::default();
    if archives.is_empty() {
        return Ok(defs);
    }
    let out = Command::new(nm)
        .args(["-A", "--defined-only", "--extern-only"])
        .args(archives)
        .output()
        .map_err(|e| format!("{}: {e}", nm.display()))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "llvm-nm: {}",
            said.lines().next().unwrap_or("failed")
        ));
    }
    add_defs(&String::from_utf8_lossy(&out.stdout), &mut defs);
    Ok(defs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NM: &str = "\
/t/libk.a:k.dll: 00000000 T Foo
/t/libk.a:k.dll: 00000000 T Bar
/t/libk.a:k.dll: 00000000 I __imp_Foo
/s/blobs/ab:x_rust-1.x.0.rcgu.o: 00000000 T Foo
/s/blobs/ab:x_rust-1.x.0.rcgu.o: 00000010 T own_name
/s/blobs/ab:x_rust-1.x.1.rcgu.o: 00000000 T unrelated
/s/blobs/ab:x_rust-1.x.1.rcgu.o: 00000000 U Bar
";

    #[test]
    fn the_extract_has_both_sides_of_a_name_and_nothing_else() {
        let mut defs = Defs::default();
        add_defs(NM, &mut defs);
        assert_eq!((defs.members.len(), defs.thunks.len()), (2, 2));
        let text = write(&defs, b"image");
        let got = read(&text, b"image").unwrap();
        assert_eq!(got.thunks, BTreeMap::from([("Foo".into(), "k.dll".into())]));
        let members: Vec<_> = got.members.into_values().collect();
        assert_eq!(
            members,
            [(
                "x_rust".into(),
                BTreeSet::from(["Foo".into(), "own_name".into()])
            )]
        );
        assert!(!text.contains("/s/") && !text.contains("unrelated"));
        // Two members whose archives sort the other way round in another tree.
        let of = |a: &str, b: &str| {
            let mut defs = Defs::default();
            add_defs("/t/libk.a:k.dll: 0 T Foo\n", &mut defs);
            add_defs(&format!("{a}:x.rcgu.o: 0 T Foo\n{b}:y.rcgu.o: 0 T Foo\n"), &mut defs);
            write(&defs, b"image")
        };
        assert_eq!(of("/a/1", "/b/2"), of("/b/1", "/a/2"));
    }

    #[test]
    fn an_extract_of_another_image_or_format_is_refused() {
        let text = write(&Defs::default(), b"image");
        assert_eq!(read(&text, b"image"), Ok(Defs::default()));
        assert!(read(&text, b"other").unwrap_err().contains("another image"));
        assert!(read(&text.replace("-v1", "-v0"), b"image")
            .unwrap_err()
            .contains("format"));
        assert!(read(&format!("{text}s\tx\n"), b"image")
            .unwrap_err()
            .contains("nobody wrote"));
        assert!(read("", b"image").is_err());
    }
}
