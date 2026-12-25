//! Split compile_commands.json into per-target shards, so a cargo cell depends only on
//! the compile commands it replays.
//!
//! reactos-link looks every entry up by its cmake object dir (`CMakeFiles/<target>.dir`),
//! but it used to declare the whole database as an input. Every configure that adds or
//! drops a target therefore relinked all ~540 cells that replay anything: switching
//! `--winetests msi` to `wininet` queued 568 edges and outran a two-hour build budget
//! (run 20261211-200245-j6AYsk), although no cell's own commands had changed.
//!
//! The shard of target `T` is `<dir>/<shard_name(T)>.json`: every entry whose strings
//! mention `CMakeFiles/T.dir`, in database order. That is a superset of what any
//! `CMakeFiles/T.dir` substring lookup can match, so a lookup gives the same answer from
//! the shard as from the whole database. Targets share a shard only by hash collision,
//! which costs a spurious relink, never a wrong one. Every file is written only when its
//! bytes change, so Ninja's restat stops at the shards that did not.
//!
//! reactos-link's `ccdb_for_target` is the reader and carries its own copy of
//! `shard_name`: the test vectors below are shared with it and must stay equal.
use crate::{Error, Result};
use std::{fs, path::Path};

/// Buckets per database. ~600 targets in 4096 buckets: a cell reading two targets
/// shares a shard with some changed target about once per 200 changed targets.
pub const SHARD_COUNT: u64 = 4096;

/// FNV-1a 64 of the target name, as three lowercase hex digits for 4096 buckets.
pub fn shard_name(target: &str, count: u64) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in target.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:03x}", h % count)
}

/// The raw text of each top-level object in a compile_commands array, and the
/// unescaped string values inside it (cmake writes only flat string-valued objects).
fn objects(text: &str) -> Result<Vec<(&str, Vec<String>)>> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut start = None;
    let mut strings = Vec::new();
    while i < b.len() {
        match b[i] {
            b'{' if start.is_none() => {
                start = Some(i);
                strings = Vec::new();
                i += 1;
            }
            b'{' => return Err("nested object in compile_commands.json".into()),
            b'}' => {
                let s = start.take().ok_or("unbalanced } in compile_commands.json")?;
                out.push((&text[s..=i], std::mem::take(&mut strings)));
                i += 1;
            }
            b'"' => {
                let (s, next) = string_at(text, i)?;
                if start.is_some() {
                    strings.push(s);
                }
                i = next;
            }
            _ => i += 1,
        }
    }
    if start.is_some() {
        return Err("unterminated object in compile_commands.json".into());
    }
    Ok(out)
}

fn string_at(text: &str, open: usize) -> Result<(String, usize)> {
    let b = text.as_bytes();
    let mut i = open + 1;
    let mut s = String::new();
    while i < b.len() {
        match b[i] {
            b'"' => return Ok((s, i + 1)),
            b'\\' => {
                let e = *b.get(i + 1).ok_or("truncated escape")?;
                match e {
                    b'u' => {
                        let hex = text.get(i + 2..i + 6).ok_or("truncated \\u escape")?;
                        let c = u32::from_str_radix(hex, 16).map_err(|e| Error::new(e.to_string()))?;
                        s.push(char::from_u32(c).unwrap_or('\u{fffd}'));
                        i += 6;
                        continue;
                    }
                    b'n' => s.push('\n'),
                    b't' => s.push('\t'),
                    b'r' => s.push('\r'),
                    b'b' => s.push('\u{8}'),
                    b'f' => s.push('\u{c}'),
                    other => s.push(other as char),
                }
                i += 2;
            }
            _ => {
                let ch = text[i..].chars().next().ok_or("bad UTF-8")?;
                s.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    Err("unterminated string in compile_commands.json".into())
}

/// Every `T` for which `CMakeFiles/T.dir` is a substring of `value`. A cmake target
/// name holds no `/`, quote, backslash or space, so `T` runs from just past
/// `CMakeFiles/` to some `.dir` before the next of those.
fn targets_in(value: &str, into: &mut Vec<String>) {
    const DIR: &str = "CMakeFiles/";
    let mut from = 0;
    while let Some(at) = value[from..].find(DIR) {
        let seg_start = from + at + DIR.len();
        let rest = &value[seg_start..];
        let seg_end = rest
            .find(|c: char| c == '/' || c == '"' || c == '\\' || c.is_whitespace())
            .unwrap_or(rest.len());
        let seg = &rest[..seg_end];
        let mut k = 0;
        while let Some(d) = seg[k..].find(".dir") {
            let t = &seg[..k + d];
            if !t.is_empty() && !into.iter().any(|x| x == t) {
                into.push(t.to_string());
            }
            k += d + 1;
        }
        from = seg_start;
    }
}

/// Shard file contents, indexed by bucket: a JSON array of the raw entries.
pub fn shard(text: &str, count: u64) -> Result<Vec<String>> {
    let mut buckets: Vec<Vec<&str>> = vec![Vec::new(); count as usize];
    for (raw, strings) in objects(text)? {
        let mut targets = Vec::new();
        for s in &strings {
            targets_in(s, &mut targets);
        }
        let mut seen: Vec<usize> = Vec::new();
        for t in &targets {
            let n = usize::from_str_radix(&shard_name(t, count), 16).expect("hex shard name");
            if !seen.contains(&n) {
                seen.push(n);
                buckets[n].push(raw);
            }
        }
    }
    Ok(buckets
        .into_iter()
        .map(|entries| {
            if entries.is_empty() {
                "[]\n".to_string()
            } else {
                format!("[\n{}\n]\n", entries.join(",\n"))
            }
        })
        .collect())
}

pub(crate) fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<bool> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(false);
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(true)
}

/// Refresh the whole-database snapshot and every shard from `source`, touching only the
/// files whose bytes change. The snapshot keeps `check_compile_snapshot` (refuse to boot
/// a tree reconfigured since its links) and the readers' staleness test working.
/// Returns how many files were rewritten.
pub fn refresh(source: &Path, snapshot: &Path, dir: &Path) -> Result<usize> {
    let text = fs::read_to_string(source)
        .map_err(|e| Error::new(format!("read {}: {e}", source.display())))?;
    let shards = shard(&text, SHARD_COUNT)?;
    fs::create_dir_all(dir)?;
    let mut changed = 0;
    for (n, body) in shards.iter().enumerate() {
        let name = format!("{n:03x}.json");
        changed += usize::from(write_if_changed(&dir.join(name), body.as_bytes())?);
    }
    changed += usize::from(write_if_changed(&dir.join("count"), format!("{SHARD_COUNT}\n").as_bytes())?);
    // Last: a reader trusts the shards only while this equals compile_commands.json.
    changed += usize::from(write_if_changed(snapshot, text.as_bytes())?);
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shared with reactos-link's `ccdb_for_target` tests: both sides must agree.
    #[test]
    fn shard_names_match_the_reader() {
        assert_eq!(shard_name("", 4096), "325");
        assert_eq!(shard_name("aclui_shims", 4096), "ecc");
        assert_eq!(shard_name("msi_winetest", 4096), "180");
        assert_eq!(shard_name("wdf01000_shims", 4096), "46c");
    }

    #[test]
    fn a_lookup_sees_the_same_entries_from_its_shard() {
        let db = r#"[
{ "directory": "/b", "command": "cc -o dll/a/CMakeFiles/a_shims.dir/x.c.obj -c /s/x.c", "file": "/s/x.c" },
{ "directory": "/b", "command": "cc -include /b/CMakeFiles/pch_owner.dir/cmake_pch.h -o dll/b/CMakeFiles/b.dir/y.c.obj -c /s/y.c", "file": "/s/y.c" },
{ "directory": "/b", "command": "cc -o dll/a/CMakeFiles/a_shims.dir/z.c.obj -c \"/s/z \\\"q\\\".c\"", "file": "/s/z.c" }
]"#;
        let shards = shard(db, SHARD_COUNT).unwrap();
        let get = |t: &str| &shards[usize::from_str_radix(&shard_name(t, SHARD_COUNT), 16).unwrap()];
        let a = get("a_shims");
        assert!(a.contains("/s/x.c") && a.contains("/s/z.c") && !a.contains("/s/y.c"));
        // A PCH borrowed from another target mentions that target's dir too: the entry
        // must be in both shards, since a substring lookup for either matches it.
        assert!(get("b").contains("/s/y.c"));
        assert!(get("pch_owner").contains("/s/y.c"));
        // `x.dir.d` style names: every `.dir` prefix is a candidate.
        let mut t = Vec::new();
        targets_in("CMakeFiles/foo.dir.bar.dir/x", &mut t);
        assert_eq!(t, ["foo", "foo.dir.bar"]);
    }

    #[test]
    fn unchanged_shards_keep_their_mtime() {
        let root = std::env::temp_dir().join(format!("ccdb-shards-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let src = root.join("compile_commands.json");
        let snap = root.join("snap.json");
        let dir = root.join("shards");
        let one = r#"[{"command":"cc -o CMakeFiles/a.dir/x.o","file":"x.c"}]"#;
        fs::write(&src, one).unwrap();
        assert_eq!(refresh(&src, &snap, &dir).unwrap(), SHARD_COUNT as usize + 2);
        fs::write(&src, format!("{}{}", &one[..one.len() - 1], r#",{"command":"cc -o CMakeFiles/b.dir/y.o","file":"y.c"}]"#)).unwrap();
        // b's shard and the snapshot change; a's shard and the rest do not.
        assert_eq!(refresh(&src, &snap, &dir).unwrap(), 2);
        assert_eq!(refresh(&src, &snap, &dir).unwrap(), 0);
        fs::remove_dir_all(&root).unwrap();
    }
}
