//! Which worktree each store reference belongs to, kept once for the whole host.
//!
//! Every lane's references share `<store>/v1/refs`, and the lane is only in the content. A
//! reference is named hash([lane, consumer]), so a name has the same owner for good: once read,
//! another lane's reference needs neither a read nor a stat. On 2026-12-25 looking at all
//! 517,723 took rust_ub_deny 2 s on an idle host and 122 of its 169 s at load 45, and every
//! build start read them all under the store's one lock (median 25 s on 2026-12-24). The store
//! (`Store::restore_refs`, `list_refs`) and the lint each keep a file of their own.
//!
//! The file is a run of 56-byte records: name (32), sha256(lane)[..16], check (8). A record goes
//! in only if the name is the hash of the lane and consumer that were read, and counts only if
//! its check holds. A missing, damaged or foreign file therefore means more reading, never a
//! skipped reference.
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const REC: usize = 56;
pub type Name = [u8; 32];
pub type Lane = [u8; 16];

pub struct Owners {
    path: PathBuf,
    known: HashMap<Name, Lane>,
    /// Records in the file, whole or not.
    records: usize,
    /// How long to wait for another writer.
    patience: Duration,
}

pub fn lane_id(lane: &str) -> Lane {
    Sha256::digest(lane.as_bytes())[..16].try_into().unwrap()
}

/// The id a reference's file name spells, or None for a name the store does not give.
pub fn name_id(file_name: &str) -> Option<Name> {
    let hex = file_name.strip_suffix(".json")?;
    if hex.len() != 64 || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut id = [0; 32];
    for (i, byte) in id.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(id)
}

/// Whether `id` is the store's name for this lane and consumer (`Store::ref_id`).
pub fn names(id: &Name, lane: &str, consumer: &str) -> bool {
    crate::artifact_store::canonical(&serde_json::json!([lane, consumer]))
        .is_ok_and(|b| Sha256::digest(b)[..] == id[..])
}

fn check(name: &[u8], lane: &[u8]) -> [u8; 8] {
    let mut h = Sha256::new();
    h.update(b"vibeos-ref-owner-v1");
    h.update(name);
    h.update(lane);
    h.finalize()[..8].try_into().unwrap()
}

fn record(name: &Name, lane: &Lane) -> [u8; REC] {
    let mut r = [0; REC];
    r[..32].copy_from_slice(name);
    r[32..48].copy_from_slice(lane);
    r[48..].copy_from_slice(&check(name, lane));
    r
}

fn say(path: &std::path::Path, what: &str, e: &std::io::Error) {
    eprintln!(
        "[ref-owners] {} could not be {what} ({e}); going on without, which only costs time",
        path.display()
    );
}

impl Owners {
    pub fn load(path: PathBuf) -> Self {
        let bytes = fs::read(&path).unwrap_or_else(|e| {
            if e.kind() != std::io::ErrorKind::NotFound {
                say(&path, "read", &e);
            }
            vec![]
        });
        let whole = &bytes[..bytes.len() / REC * REC];
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
        let part = (whole.len() / REC).div_ceil(threads).max(1) * REC;
        let read = |part: &[u8]| -> Vec<(Name, Lane)> {
            part.chunks_exact(REC)
                .filter(|r| check(&r[..32], &r[32..48]) == r[48..])
                .map(|r| (r[..32].try_into().unwrap(), r[32..48].try_into().unwrap()))
                .collect()
        };
        let known = std::thread::scope(|scope| {
            let jobs: Vec<_> = whole.chunks(part).map(|p| scope.spawn(move || read(p))).collect();
            jobs.into_iter().flat_map(|j| j.join().expect("owner reader panicked")).collect()
        });
        Owners {
            path,
            known,
            records: bytes.len().div_ceil(REC),
            patience: Duration::from_secs(2),
        }
    }

    pub fn owner(&self, name: &Name) -> Option<&Lane> {
        self.known.get(name)
    }

    /// Add what this run read. `listed` is how many references there are: a file grown to more
    /// than twice that, or half unreadable, is written anew with `live` names only. Losing the
    /// write only costs the next run the same reads, so whatever goes wrong is said and no more:
    /// a full disk, a folder that cannot be written, another writer that holds the lock.
    pub fn learn(&mut self, new: Vec<(Name, Lane)>, listed: usize, live: impl Fn(&Name) -> bool) {
        let compact =
            self.records > 2 * listed + 1000 || self.records > 2 * self.known.len() + 1000;
        if new.is_empty() && !compact {
            return;
        }
        if let Err(e) = self.write(&new, compact, live) {
            say(&self.path, "extended", &e);
        }
        self.known.extend(new);
    }

    fn write(
        &self,
        new: &[(Name, Lane)],
        compact: bool,
        live: impl Fn(&Name) -> bool,
    ) -> std::io::Result<()> {
        fs::create_dir_all(self.path.parent().unwrap())?;
        // One writer at a time; the lock is a file of its own because the data file is replaced.
        let lock = fs::File::create(self.path.with_extension("lock"))?;
        let start = Instant::now();
        while let Err(e) = lock.try_lock() {
            match e {
                fs::TryLockError::Error(e) => return Err(e),
                fs::TryLockError::WouldBlock if start.elapsed() >= self.patience => {
                    return Err(std::io::Error::other("another process holds its lock"));
                }
                fs::TryLockError::WouldBlock => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        let mut bytes: Vec<u8> = new.iter().flat_map(|(n, l)| record(n, l)).collect();
        if compact {
            let old = self.known.iter().filter(|(n, _)| live(n));
            bytes.extend(old.flat_map(|(n, l)| record(n, l)));
            let tmp = self.path.with_extension("tmp");
            fs::write(&tmp, bytes)?;
            return fs::rename(&tmp, &self.path);
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        // A writer killed half-way leaves part of a record, which would shift all later ones.
        let len = file.metadata()?.len();
        file.set_len(len - len % REC as u64)?;
        file.write_all(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(lane: &str, consumer: &str) -> Name {
        let b = crate::artifact_store::canonical(&serde_json::json!([lane, consumer]));
        Sha256::digest(b.unwrap()).into()
    }

    #[test]
    fn a_name_is_the_stores_own_and_only_for_its_lane_and_consumer() {
        let root = std::env::temp_dir().join(format!("ref-owners-name-{}", std::process::id()));
        let store = crate::artifact_store::Store::new(&root).unwrap();
        let path = store.ref_path("/lane", "cargo:a|b").unwrap();
        let name = name_id(&path.file_name().unwrap().to_string_lossy()).unwrap();
        assert!(names(&name, "/lane", "cargo:a|b"));
        assert!(!names(&name, "/other", "cargo:a|b"));
        assert!(!names(&name, "/lane", "cargo:a|c"));
        for bad in [
            "served.json",
            "",
            ".json",
            &"a".repeat(64),
            &format!("{}.json", "A".repeat(64)),
        ] {
            assert_eq!(name_id(bad), None, "{bad}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_damaged_torn_or_missing_file_forgets_and_never_changes_an_owner() {
        let facts = std::env::temp_dir().join(format!("ref-owners-{}", std::process::id()));
        let file = facts.join("one.bin");
        let (a, b) = (lane_id("/a"), lane_id("/b"));
        let n: Vec<Name> = (0..4).map(|i| id("/a", &i.to_string())).collect();
        let load = || Owners::load(file.clone());
        assert!(load().known.is_empty());
        load().learn(vec![(n[0], a), (n[1], b)], 4, |_| true);
        let path = load().path;
        assert_eq!(
            (load().owner(&n[0]), load().owner(&n[1])),
            (Some(&a), Some(&b))
        );
        // Any one flipped byte drops that record and no other.
        let good = fs::read(&path).unwrap();
        for i in 0..REC {
            let mut bad = good.clone();
            bad[i] ^= 1;
            fs::write(&path, bad).unwrap();
            let got = load();
            assert_eq!(
                (got.known.len(), got.owner(&n[1])),
                (1, Some(&b)),
                "byte {i}"
            );
        }
        // Half a record at the end, as a killed writer leaves it: the next one still counts.
        fs::write(&path, &good[..REC + 20]).unwrap();
        assert_eq!(load().known.len(), 1);
        load().learn(vec![(n[2], a)], 4, |_| true);
        assert_eq!((load().known.len(), load().owner(&n[2])), (2, Some(&a)));
        // Grown past twice the references: written anew, without those that are gone.
        fs::write(&path, good.repeat(600)).unwrap();
        load().learn(vec![(n[3], a)], 3, |x| *x != n[1]);
        assert_eq!(fs::metadata(&path).unwrap().len(), 2 * REC as u64);
        assert_eq!(
            (
                load().owner(&n[0]),
                load().owner(&n[1]),
                load().owner(&n[3])
            ),
            (Some(&a), None, Some(&a))
        );
        // Something else entirely.
        fs::write(&path, "not this format".repeat(50)).unwrap();
        assert!(load().known.is_empty());
        fs::remove_dir_all(facts).unwrap();
    }

    #[test]
    fn several_builds_adding_at_once_lose_and_mix_nothing() {
        let dir = std::env::temp_dir().join(format!("ref-owners-many-{}", std::process::id()));
        let file = dir.join("many.bin");
        std::thread::scope(|scope| {
            for t in 0..8 {
                let file = &file;
                scope.spawn(move || {
                    let lane = format!("/{t}");
                    for i in 0..50 {
                        let new = (0..3).map(|j| (id(&lane, &format!("{i}.{j}")), lane_id(&lane)));
                        let mut owners = Owners::load(file.clone());
                        owners.patience = Duration::MAX; // none may give up here
                        owners.learn(new.collect(), usize::MAX / 4, |_| true);
                    }
                });
            }
        });
        assert_eq!(fs::metadata(&file).unwrap().len(), (8 * 50 * 3 * REC) as u64);
        let all = Owners::load(file);
        for t in 0..8 {
            let lane = format!("/{t}");
            for (i, j) in (0..50).flat_map(|i| (0..3).map(move |j| (i, j))) {
                assert_eq!(all.owner(&id(&lane, &format!("{i}.{j}"))), Some(&lane_id(&lane)));
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
