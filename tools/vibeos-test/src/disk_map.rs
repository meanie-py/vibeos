//! `vibeos-cli disk-status --map`: who holds the disk, read-only. Files share blocks here (hard links,
//! seeds, `prune --share`), so sizes added up count the same bytes many times. This reads the block
//! map of every file and counts each block once, with everybody who uses it: what only one place
//! uses is what a deletion there gives back.
use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::{Path, PathBuf},
    sync::{Condvar, Mutex},
};

use serde_json::{json, Value};

const BLOCK: u64 = 4096;

/// A folder with a name of its own in the report. Known by device and inode: the home folder is
/// reached by more than one path.
pub(crate) struct Place {
    pub name: String,
    pub at: PathBuf,
    /// A worktree is broken down by what a build leaves in it, anything else by its first folders.
    pub parts: Parts,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Parts {
    Worktree,
    /// So many levels of folders.
    Folders(usize),
    /// A run's folder counts as its command: `<date>-<time>-<id>-smoke-amd64`.
    Runs,
}

/// What a file is within its place; `rel` is its path from there.
fn kind(parts: Parts, rel: &str) -> String {
    let folders: Vec<&str> = rel.split('/').collect();
    let folders = &folders[..folders.len() - 1];
    let Some(&first) = folders.first() else { return "files".into() };
    match parts {
        Parts::Worktree => {}
        Parts::Folders(n) => return folders[..n.min(folders.len())].join("/"),
        Parts::Runs => {
            let command = first.splitn(4, '-').nth(3).filter(|_| first.starts_with("20"));
            return command.unwrap_or(first).into();
        }
    }
    if let Some(r) = rel.strip_prefix("sdk/lib/rust/target/") {
        let known = ["cell-link", "body-storage"].into_iter().find(|k| r.starts_with(k));
        return format!("target:{}", known.unwrap_or("rest"));
    }
    match first {
        ".cache" => rel.split('/').take(2).collect::<Vec<_>>().join("/"),
        "qemu" => "qemu".into(),
        f if f.starts_with("build-") || f.starts_with('.') => f.into(),
        _ if rel.contains("/target/") => "other target".into(),
        _ => "sources".into(),
    }
}

/// Which place and kind a file belongs to, and whether it is new.
type Label = (String, String, bool);

#[derive(Default)]
struct Walked {
    /// First block, number of blocks, label.
    pieces: Vec<(u64, u64, u32)>,
    files: u64,
    unreadable: (u64, u64),
}

/// The folders still to be read, each with the place it lies in, and how many are being read.
type Queue = (Vec<(PathBuf, usize, PathBuf)>, usize);

/// Every block used by a file under `root`, with all its users: bytes per set of labels.
fn sets(root: &Path, places: &[Place], since: i64, threads: usize) -> std::io::Result<(HashMap<Vec<u32>, u64>, Vec<Label>, Walked)> {
    let dev = root.metadata()?.dev();
    let known: HashMap<(u64, u64), usize> =
        places.iter().enumerate().filter_map(|(i, p)| p.at.metadata().ok().map(|m| ((m.dev(), m.ino()), i))).collect();
    let queue: Mutex<Queue> = Mutex::new((vec![(root.to_owned(), usize::MAX, root.to_owned())], 0));
    let more = Condvar::new();
    let labels: Mutex<(HashMap<Label, u32>, Vec<Label>)> = Mutex::default();
    let all = Mutex::new(Walked::default());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut mine = Walked::default();
                let mut ids: HashMap<Label, u32> = HashMap::new();
                loop {
                    let next = {
                        let mut q = queue.lock().unwrap();
                        loop {
                            if let Some(d) = q.0.pop() {
                                q.1 += 1;
                                break Some(d);
                            }
                            if q.1 == 0 {
                                break None;
                            }
                            q = more.wait(q).unwrap();
                        }
                    };
                    let Some((dir, mut place, mut from)) = next else { break };
                    let mut sub = vec![];
                    if let Ok(m) = dir.metadata() {
                        if let Some(i) = known.get(&(m.dev(), m.ino())) {
                            (place, from) = (*i, dir.clone());
                        }
                    }
                    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                        // Of the entry itself: a link is not followed.
                        let Ok(m) = e.metadata() else { continue };
                        if m.dev() != dev || m.file_type().is_fifo() {
                            continue;
                        }
                        let path = e.path();
                        if m.is_dir() {
                            sub.push((path, place, from.clone()));
                            continue;
                        }
                        if !m.is_file() || m.blocks() == 0 {
                            continue;
                        }
                        mine.files += 1;
                        let Some(map) = File::open(&path).ok().and_then(|f| crate::share_blocks::taken(&f)) else {
                            mine.unreadable.0 += 1;
                            mine.unreadable.1 += m.blocks() * 512;
                            continue;
                        };
                        let rel = path.strip_prefix(&from).unwrap_or(&path).to_string_lossy().into_owned();
                        let (name, kind) = match places.get(place) {
                            Some(p) => (p.name.clone(), kind(p.parts, &rel)),
                            None => {
                                let up: Vec<&str> = rel.split('/').collect();
                                ("elsewhere".into(), up[..up.len().saturating_sub(1).min(4)].join("/"))
                            }
                        };
                        let born = m.created().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
                        let label = (name, kind, born.max(m.mtime()) >= since);
                        let id = *ids.entry(label).or_insert_with_key(|l| {
                            let mut g = labels.lock().unwrap();
                            let (by, list) = &mut *g;
                            *by.entry(l.clone()).or_insert_with(|| {
                                list.push(l.clone());
                                list.len() as u32 - 1
                            })
                        });
                        mine.pieces.extend(map.iter().map(|&(_, at, len)| (at / BLOCK, len.div_ceil(BLOCK), id)));
                    }
                    let mut q = queue.lock().unwrap();
                    q.0.extend(sub);
                    q.1 -= 1;
                    drop(q);
                    more.notify_all();
                }
                let mut a = all.lock().unwrap();
                a.pieces.extend(mine.pieces);
                a.files += mine.files;
                a.unreadable = (a.unreadable.0 + mine.unreadable.0, a.unreadable.1 + mine.unreadable.1);
            });
        }
    });
    let mut walked = all.into_inner().unwrap();
    // Along the disk: at each start or end of a piece, the set of users changes.
    let mut events: Vec<(u64, bool, u32)> =
        std::mem::take(&mut walked.pieces).into_iter().flat_map(|(at, n, id)| [(at, true, id), (at + n, false, id)]).collect();
    events.sort_unstable();
    let mut users: BTreeMap<u32, u32> = BTreeMap::new();
    let mut sets: HashMap<Vec<u32>, u64> = HashMap::new();
    let mut at = 0;
    for (here, starts, id) in events {
        if here > at && !users.is_empty() {
            *sets.entry(users.keys().copied().collect()).or_default() += (here - at) * BLOCK;
        }
        at = here;
        if starts {
            *users.entry(id).or_default() += 1;
        } else if let Some(n) = users.get_mut(&id) {
            *n -= 1;
            if *n == 0 {
                users.remove(&id);
            }
        }
    }
    Ok((sets, labels.into_inner().unwrap().1, walked))
}

/// The report: every place with what it holds, what only it holds, and what of that is new.
pub(crate) fn report(root: &Path, places: &[Place], since: i64, threads: usize) -> std::io::Result<Value> {
    #[derive(Default)]
    struct Sum {
        held: u64,
        only: u64,
        new: u64,
        kinds: BTreeMap<String, u64>,
    }
    let (sets, labels, walked) = sets(root, places, since, threads)?;
    let mut by: BTreeMap<&str, Sum> = BTreeMap::new();
    let (mut total, mut between, mut new) = (0, 0, 0);
    for (ids, bytes) in &sets {
        let users: Vec<&Label> = ids.iter().map(|i| &labels[*i as usize]).collect();
        let mut names: Vec<&str> = users.iter().map(|u| u.0.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        // New are blocks that no older file uses: a copy that shares an old file's is not.
        let fresh = if users.iter().all(|u| u.2) { *bytes } else { 0 };
        total += bytes;
        new += fresh;
        for name in &names {
            by.entry(name).or_default().held += bytes;
        }
        if let [name] = names[..] {
            let s = by.entry(name).or_default();
            s.only += bytes;
            s.new += fresh;
            let mut kinds: Vec<&str> = users.iter().map(|u| u.1.as_str()).collect();
            kinds.sort_unstable();
            kinds.dedup();
            let kind = if let [k] = kinds[..] { k } else { "several of these" };
            *s.kinds.entry(kind.to_owned()).or_default() += bytes;
        } else {
            between += bytes;
        }
    }
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by_key(|(name, s)| (std::cmp::Reverse(s.only), *name));
    Ok(json!({
        "root": root, "files": walked.files, "total": total, "shared_between_places": between, "new": new,
        "unreadable_files": walked.unreadable.0, "unreadable_bytes": walked.unreadable.1,
        "places": rows.iter().map(|(name, s)| json!({
            "name": name, "held": s.held, "only_here": s.only, "new_only_here": s.new, "kinds": s.kinds,
        })).collect::<Vec<_>>(),
    }))
}

/// The report as a table: places of at least half a GiB, each with its largest parts.
pub(crate) fn table(r: &Value, since: &str) -> String {
    let gib = |v: &Value| v.as_u64().unwrap_or(0) as f64 / (1u64 << 30) as f64;
    let mut out = format!(
        "{:.1} GiB in {} files; {:.1} of it used by more than one place; {:.1} written since {since}\n",
        gib(&r["total"]), r["files"], gib(&r["shared_between_places"]), gib(&r["new"])
    );
    if r["unreadable_files"] != 0 {
        out += &format!("not counted: {} files, {:.1} GiB, which this user may not read or which are not on the disk yet\n", r["unreadable_files"], gib(&r["unreadable_bytes"]));
    }
    out += &format!("\n{:<34}{:>9}{:>9}{:>9}   GiB; largest parts of \"only here\", which is what a deletion frees\n", "", "only here", "in all", "new");
    for p in r["places"].as_array().into_iter().flatten().filter(|p| gib(&p["held"]) >= 0.5) {
        let mut kinds: Vec<_> = p["kinds"].as_object().into_iter().flatten().map(|(k, v)| (gib(v), k)).filter(|k| k.0 >= 0.1).collect();
        kinds.sort_by(|a, b| b.0.total_cmp(&a.0));
        let kinds: Vec<String> = kinds.iter().take(6).map(|(n, k)| if k.is_empty() { format!("{n:.1}") } else { format!("{k} {n:.1}") }).collect();
        out += &format!("{:<34}{:>9.1}{:>9.1}{:>9.1}   {}\n", p["name"].as_str().unwrap_or(""), gib(&p["only_here"]), gib(&p["held"]), gib(&p["new_only_here"]), kinds.join(", "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: &Path, blocks: usize) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, vec![7u8; blocks * BLOCK as usize]).unwrap();
        File::open(p).unwrap().sync_all().unwrap();
    }

    #[test]
    fn a_block_counts_once_and_only_its_sole_user_gets_it_back() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        write(&at("a/build-amd64/x"), 10);
        write(&at("a/sdk/lib/rust/target/cell-link-v1-amd64/y"), 5);
        write(&at("b/build-amd64/z"), 3);
        std::fs::create_dir_all(at("b/qemu")).unwrap();
        std::fs::hard_link(at("a/build-amd64/x"), at("b/qemu/x")).unwrap();
        write(&at("loose/deep/w"), 2);
        std::os::unix::fs::symlink(at("a"), at("loose/link")).unwrap();
        if crate::share_blocks::taken(&File::open(at("a/build-amd64/x")).unwrap()).is_none() {
            eprintln!("no block maps on {}: nothing tested", t.path().display());
            return;
        }
        let place = |n: &str| Place { name: n.into(), at: at(n), parts: Parts::Worktree };
        let r = report(t.path(), &[place("a"), place("b")], i64::MAX, 3).unwrap();
        let n = |blocks: u64| json!(blocks * BLOCK);
        assert_eq!((&r["total"], &r["shared_between_places"], &r["new"]), (&n(20), &n(10), &n(0)));
        let rows = r["places"].as_array().unwrap();
        let get = |name: &str| rows.iter().find(|p| p["name"] == name).unwrap();
        assert_eq!((&get("a")["held"], &get("a")["only_here"]), (&n(15), &n(5)));
        assert_eq!(get("a")["kinds"], json!({"target:cell-link": 5 * BLOCK}));
        assert_eq!((&get("b")["held"], &get("b")["only_here"]), (&n(13), &n(3)));
        assert_eq!(get("elsewhere")["kinds"], json!({"loose/deep": 2 * BLOCK}));
        assert_eq!(report(t.path(), &[], 0, 1).unwrap()["new"], n(20));
        assert!(table(&r, "never").contains("used by more than one place"));
    }

    #[test]
    fn space_that_is_reserved_but_not_written_is_taken_too() {
        use std::os::fd::AsRawFd;
        let t = tempfile::tempdir().unwrap();
        let f = File::create(t.path().join("image")).unwrap();
        // SAFETY: a plain call on a descriptor we hold.
        if unsafe { libc::fallocate(f.as_raw_fd(), 0, 0, 8 * BLOCK as i64) } != 0 || crate::share_blocks::taken(&f).is_none() {
            eprintln!("no reserved space or block maps on {}: nothing tested", t.path().display());
            return;
        }
        let r = report(t.path(), &[], 0, 1).unwrap();
        assert_eq!((&r["total"], &r["unreadable_files"]), (&json!(8 * BLOCK), &json!(0)));
    }

    #[test]
    fn a_worktree_is_broken_down_by_what_a_build_leaves() {
        for (rel, want) in [
            ("build-i386/a/b", "build-i386"), (".cache/vibeos-lint/x", ".cache/vibeos-lint"), ("qemu/images/x", "qemu"),
            ("sdk/lib/rust/target/body-storage-v1-i386/x", "target:body-storage"), ("sdk/lib/rust/target/debug/x", "target:rest"),
            ("tools/x/target/debug/x", "other target"), ("ntoskrnl/ke/x.c", "sources"), ("README.md", "files"),
        ] {
            assert_eq!(kind(Parts::Worktree, rel), want, "{rel}");
        }
        assert_eq!(kind(Parts::Folders(1), "v1/blobs/x"), "v1");
        assert_eq!(kind(Parts::Folders(2), "v1/blobs/ab/x"), "v1/blobs");
        assert_eq!(kind(Parts::Folders(2), "v1/x"), "v1");
        assert_eq!(kind(Parts::Folders(0), "a/7/x"), "");
        assert_eq!(kind(Parts::Runs, "20261226-160009-evnXxT-smoke-amd64-bios/serial.log"), "smoke-amd64-bios");
        assert_eq!(kind(Parts::Runs, "gate-commands/a/x"), "gate-commands");
    }
}
