//! `VfatChkdsk` on damaged volumes, compared with dosfstools' own fsck.fat, a newer release
//! than the vendored checker. mkfs.fat and mcopy (also needed to build boot media) make them.
use std::path::{Path, PathBuf};
use std::process::Command;

const CORRUPT: &str = "ANSWER 1 c0000032";
const DIRTY: &str = "ANSWER 1 c0000806";
const OK: &str = "ANSWER 1 00000000";
const WRITE_FAILED: &str = "ANSWER 0 c0000185";
const LOCK_REFUSED: &str = "ANSWER 0 c0000022";

fn run(program: &str, args: &[&str]) -> (i32, String) {
    let out = Command::new(program)
        .args(args)
        .env("MTOOLS_SKIP_CHECK", "1")
        .output()
        .unwrap_or_else(|e| panic!("{program}: {e} (install dosfstools and mtools)"));
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), text.into_owned())
}

/// The bytes of file `n`: several clusters, different everywhere.
fn content(n: u32) -> Vec<u8> {
    (0..20_000 + n * 3000)
        .flat_map(|i| (i.wrapping_mul(2654435761) ^ n).to_le_bytes())
        .take(20_000 + n as usize * 3000)
        .collect()
}

struct Volume {
    path: PathBuf,
    bits: u32,
    fat: usize,
    fat_size: usize,
    data: usize,
    cluster: usize,
    root: usize,
}

const FILES: [&str; 4] = ["A.BIN", "B.BIN", "SUB/C.BIN", "SUB/a long name.bin"];

impl Volume {
    fn new(test: &str, bits: u32) -> Volume {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{test}-{bits}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("volume.img");
        let size = if bits == 32 { 40 << 20 } else { 16 << 20 };
        std::fs::File::create(&path).unwrap().set_len(size).unwrap();
        let image = path.to_str().unwrap();
        let (code, text) = run(
            "mkfs.fat",
            &[
                "-F",
                &bits.to_string(),
                "-s",
                if bits == 32 { "1" } else { "4" },
                image,
            ],
        );
        assert_eq!(code, 0, "{text}");
        assert_eq!(run("mmd", &["-i", image, "::SUB"]).0, 0);
        for (n, name) in FILES.iter().enumerate() {
            let source = dir.join("source");
            std::fs::write(&source, content(n as u32)).unwrap();
            let (code, text) = run(
                "mcopy",
                &["-i", image, source.to_str().unwrap(), &format!("::{name}")],
            );
            assert_eq!(code, 0, "{text}");
        }
        let b = std::fs::read(&path).unwrap();
        let word = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize;
        let long = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
        let (sector, cluster) = (word(11), word(11) * b[13] as usize);
        let fat = word(14) * sector;
        let fat_size = if word(22) != 0 { word(22) } else { long(36) } * sector;
        let after_fats = fat + fat_size * b[16] as usize;
        let data = after_fats + word(17) * 32;
        let root = if bits == 32 {
            data + (long(44) - 2) * cluster
        } else {
            after_fats
        };
        Volume {
            path,
            bits,
            fat,
            fat_size,
            data,
            cluster,
            root,
        }
    }
    fn bytes(&self) -> Vec<u8> {
        std::fs::read(&self.path).unwrap()
    }
    fn edit(&self, change: impl FnOnce(&mut Vec<u8>)) {
        let mut b = self.bytes();
        change(&mut b);
        std::fs::write(&self.path, b).unwrap();
    }
    fn image(&self) -> &str {
        self.path.to_str().unwrap()
    }
    fn set_dirty(&self, b: &mut [u8]) {
        b[if self.bits == 32 { 0x41 } else { 0x25 }] |= 1;
    }
    /// The dirty bit, and ours beside it: a repair has begun.
    fn is_tried(&self) -> bool {
        self.bytes()[if self.bits == 32 { 0x41 } else { 0x25 }] & 0x80 != 0
    }
    /// What fastfat leaves on a volume in use: the boot sector's bit, and FAT entry 1's top bit.
    fn set_in_use(&self, b: &mut [u8]) {
        self.set_dirty(b);
        let value = self.next(b, 1) & !(1usize << (self.bits - 1))
            | if self.bits == 32 { 0x7000_0000 } else { 0 };
        self.set_next(b, 1, value, 2);
    }
    fn is_dirty(&self) -> bool {
        self.bytes()[if self.bits == 32 { 0x41 } else { 0x25 }] & 1 != 0
    }
    fn next(&self, b: &[u8], cluster: usize) -> usize {
        let o = self.fat + cluster * self.bits as usize / 8;
        if self.bits == 32 {
            u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize & 0xFFF_FFFF
        } else {
            u16::from_le_bytes([b[o], b[o + 1]]) as usize
        }
    }
    /// Writes an entry in the first `copies` FATs.
    fn set_next(&self, b: &mut [u8], cluster: usize, value: usize, copies: usize) {
        let width = self.bits as usize / 8;
        for copy in 0..copies {
            let o = self.fat + copy * self.fat_size + cluster * width;
            b[o..o + width].copy_from_slice(&(value as u32).to_le_bytes()[..width]);
        }
    }
    /// Offset of a directory entry by its 8.3 name in the root directory's first cluster.
    fn entry(&self, b: &[u8], name: &[u8; 11]) -> usize {
        (self.root..)
            .step_by(32)
            .take(16)
            .find(|&o| &b[o..o + 11] == name)
            .unwrap()
    }
    fn start(&self, b: &[u8], entry: usize) -> usize {
        u16::from_le_bytes([b[entry + 26], b[entry + 27]]) as usize
            | (u16::from_le_bytes([b[entry + 20], b[entry + 21]]) as usize) << 16
    }
    fn vfchk(&self, args: &[&str]) -> String {
        let mut all = vec![self.image()];
        all.extend(args);
        let (code, text) = run(env!("CARGO_BIN_EXE_vfchk"), &all);
        assert_eq!(code, 0, "vfchk {args:?} did not finish:\n{text}");
        assert!(
            !text.contains("UNLOCKED"),
            "wrote to a volume it had not locked:\n{text}"
        );
        text
    }
    fn intact(&self, name: &str) -> bool {
        let n = FILES.iter().position(|f| *f == name).unwrap();
        let out = self.path.with_file_name("out");
        let _ = std::fs::remove_file(&out);
        run(
            "mcopy",
            &[
                "-n",
                "-i",
                self.image(),
                &format!("::{name}"),
                out.to_str().unwrap(),
            ],
        );
        std::fs::read(&out).is_ok_and(|b| b == content(n as u32))
    }
}

/// Checks that looking finds the damage and writes nothing, that a repair satisfies fsck.fat
/// and our own second look, and that the files outside the damage are byte for byte the same.
fn damaged(v: &Volume, found: &str, safe: bool, lost: &[&str]) {
    let before = v.bytes();
    let (reference, text) = run("fsck.fat", &["-n", v.image()]);
    assert_eq!(reference, 1, "fsck.fat finds no damage:\n{text}");

    let look = v.vfchk(&["check"]);
    assert!(
        look.contains(found),
        "fsck.fat finds damage, VfatChkdsk answers otherwise:\n{look}\n{text}"
    );
    assert!(
        !look.contains("NT: write") && !look.contains("open rw"),
        "{look}"
    );
    assert!(before == v.bytes(), "a check changed the volume");

    let refused = v.vfchk(&["fix", "nolock"]);
    assert!(
        refused.contains(LOCK_REFUSED) && refused.contains("callback VOLUMEINUSE"),
        "{refused}"
    );
    assert!(
        before == v.bytes(),
        "a repair without the lock changed the volume"
    );

    // The disk goes away at every single write in turn: no claim of a repair, the volume stays
    // marked, no undamaged file has changed, and a later repair still succeeds.
    v.edit(|b| v.set_in_use(b));
    let marked = v.bytes();
    for how in if safe { &["fix", "auto"][..] } else { &["fix"] } {
        for n in 1.. {
            std::fs::write(&v.path, &marked).unwrap();
            let text = v.vfchk(&[how, &format!("failwrite={n}")]);
            let intact = |when: &str| {
                for name in FILES {
                    assert!(
                        lost.contains(&name) || v.intact(name),
                        "{name} changed {when} {n}:\n{text}"
                    );
                }
            };
            if text.contains(OK) {
                assert!(n > 2 && !v.is_dirty() && !v.is_tried(), "{text}");
                let b = v.bytes();
                let entry = v.fat + v.bits as usize / 8;
                assert!(b[entry..entry + v.bits as usize / 8]
                    .iter()
                    .all(|b| *b == 0xFF));
                break;
            }
            assert!(
                text.contains(WRITE_FAILED) && v.is_dirty(),
                "write {n} failed:\n{text}"
            );
            assert_eq!(v.is_tried(), n > 1, "write {n}");
            intact("after write");
            if n > 1 {
                let before = v.bytes();
                let auto = v.vfchk(&["auto"]);
                assert!(
                    auto.contains(CORRUPT) && before == v.bytes(),
                    "repaired again unasked:\n{auto}"
                );
            }
            let again = v.vfchk(&["fix"]);
            assert!(
                again.contains(OK) && !v.is_dirty() && !v.is_tried(),
                "{again}"
            );
            assert_eq!(
                run("fsck.fat", &["-n", v.image()]).0,
                0,
                "after write {n}, repaired:\n{again}"
            );
            intact("after the repair of write");
        }
    }
    std::fs::write(&v.path, &marked).unwrap();
    let auto = v.vfchk(&["auto"]);
    if safe {
        assert!(auto.contains(OK), "{auto}");
    } else {
        assert!(
            auto.contains(CORRUPT) && marked == v.bytes(),
            "risky, but repaired unasked:\n{auto}"
        );
    }

    system_volume(v, &marked, safe, lost);
    std::fs::write(&v.path, &marked).unwrap();

    // A sector that cannot be read, wherever it is: said so, and nothing written.
    for how in ["check", "fix"] {
        for n in 1.. {
            std::fs::write(&v.path, &marked).unwrap();
            let text = v.vfchk(&[how, &format!("failread={n}")]);
            if !text.contains("NT: unreadable") {
                assert!(n > 1 && text.contains("ANSWER 1"), "{text}");
                break;
            }
            assert!(
                text.contains("ANSWER 0") && text.contains("NT: close"),
                "{how}, read {n} failed:\n{text}"
            );
            assert!(
                text.contains("NT: write") || marked == v.bytes(),
                "{how}, read {n} failed:\n{text}"
            );
        }
    }
    std::fs::write(&v.path, &before).unwrap();

    let fix = v.vfchk(&["fix"]);
    assert!(
        fix.contains(OK) && fix.contains("NT: write locked"),
        "{fix}"
    );
    let again = v.vfchk(&["check"]);
    assert!(again.contains(OK), "after the repair:\n{fix}\n{again}");
    let (code, text) = run("fsck.fat", &["-n", v.image()]);
    assert_eq!(code, 0, "fsck.fat after the repair:\n{fix}\n{text}");
    for name in FILES {
        assert!(
            lost.contains(&name) || v.intact(name),
            "{name} changed:\n{fix}"
        );
    }
}

/// The system volume can't be locked, so its other writers are stopped, and it takes a restart
/// once it has been written to. Never without the mark on the disk, or the machine would restart
/// again and again.
fn system_volume(v: &Volume, marked: &[u8], safe: bool, lost: &[&str]) {
    let run_on = |image: &[u8], args: &[&str]| {
        std::fs::write(&v.path, image).unwrap();
        let mut all = vec!["auto", "system"];
        all.extend(args);
        v.vfchk(&all)
    };
    let text = run_on(marked, &[]);
    if !safe {
        assert!(
            text.contains(CORRUPT) && !text.contains("stop writes") && marked == v.bytes(),
            "{text}"
        );
        return;
    }
    assert!(
        text.contains(OK) && text.contains("RESTART") && !text.contains("NT: close"),
        "{text}"
    );
    assert!(!v.is_dirty() && !v.is_tried(), "{text}");
    assert_eq!(run("fsck.fat", &["-n", v.image()]).0, 0, "{text}");
    let repaired = v.bytes();
    let next = run_on(&repaired, &[]);
    assert!(
        next.contains(OK) && !next.contains("RESTART") && repaired == v.bytes(),
        "the next boot:\n{next}"
    );

    power_cuts(v, marked);

    let refused = run_on(marked, &["nostop"]);
    assert!(
        refused.contains("ANSWER 0 c0000184")
            && refused.contains("callback VOLUMEINUSE")
            && !refused.contains("RESTART")
            && marked == v.bytes(),
        "{refused}"
    );

    for n in 1.. {
        let text = run_on(marked, &[&format!("failwrite={n}")]);
        if text.contains(OK) {
            assert!(n > 2);
            break;
        }
        assert!(text.contains(WRITE_FAILED) && v.is_dirty(), "{text}");
        if n == 1 {
            assert!(
                !text.contains("RESTART")
                    && text.contains("NT: allow writes")
                    && marked == v.bytes(),
                "{text}"
            );
            continue;
        }
        assert!(text.contains("RESTART") && v.is_tried(), "{text}");
        let left = v.bytes();
        let next = run_on(&left, &[]);
        assert!(
            next.contains(CORRUPT) && !next.contains("RESTART") && left == v.bytes(),
            "the boot after write {n} failed:\n{next}"
        );
        for name in FILES {
            assert!(lost.contains(&name) || v.intact(name), "{name}, write {n}");
        }
    }

    // A disk that takes every write and keeps none from the n-th on.
    for n in 1.. {
        let text = run_on(marked, &[&format!("dropwrite={n}")]);
        if text.contains(OK) {
            assert!(n > 2 && !v.is_dirty() && !v.is_tried(), "{text}");
            break;
        }
        assert!(text.contains("ANSWER 0") && v.is_dirty(), "{text}");
        assert_eq!(text.contains("RESTART"), n > 1, "{text}");
        assert_eq!(v.is_tried(), n > 1, "{text}");
        if n == 1 {
            assert!(text.contains("NT: allow writes") && marked == v.bytes());
        }
    }
}

/// Every state in which a power cut can leave the disk: all that was flushed is on it, and of the
/// writes since, any one may be missing, or be the only one that made it, or any number of them
/// may have been too late.
fn power_cuts(v: &Volume, marked: &[u8]) {
    std::fs::write(&v.path, marked).unwrap();
    let record = v.path.with_file_name("record");
    let out = Command::new(env!("CARGO_BIN_EXE_vfchk"))
        .args([v.image(), "auto", "system"])
        .env("VFCHK_RECORD", &record)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("RESTART"));
    let b = std::fs::read(&record).unwrap();
    let (mut epochs, mut at) = (vec![vec![]], 0);
    while at < b.len() {
        let to = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
        let size = u32::from_le_bytes(b[at + 8..at + 12].try_into().unwrap()) as usize;
        at += 12 + size;
        if size == 0 {
            epochs.push(vec![]);
        } else {
            epochs.last_mut().unwrap().push((to, &b[at - size..at]));
        }
    }
    assert!(
        epochs.len() == 4 && epochs[3].is_empty(),
        "mark, repairs, clean"
    );
    let mut flushed = marked.to_vec();
    for epoch in &epochs {
        let n = epoch.len();
        let some = |keep: &dyn Fn(usize) -> bool| (0..n).filter(|i| keep(*i)).collect::<Vec<_>>();
        let mut cuts: Vec<Vec<usize>> = (0..=n).map(|late| some(&|i| i < late)).collect();
        for one in 0..n {
            cuts.push(some(&|i| i == one));
            cuts.push(some(&|i| i != one));
        }
        for cut in cuts {
            let mut disk = flushed.clone();
            for i in &cut {
                let (to, data) = epoch[*i];
                disk[to..to + data.len()].copy_from_slice(data);
            }
            std::fs::write(&v.path, &disk).unwrap();
            let (dirty, tried) = (v.is_dirty(), v.is_tried());
            let next = v.vfchk(&["auto", "system", "ifdirty"]);
            let sound = run("fsck.fat", &["-n", v.image()]).0 == 0;
            assert!(
                match (dirty, tried) {
                    // Not begun: the next boot repairs it.
                    (true, false) => next.contains(OK) && next.contains("RESTART") && sound,
                    // Begun: reported, and left as it is.
                    (true, true) => next.contains(CORRUPT) && disk == v.bytes(),
                    (false, false) => sound && disk == v.bytes(),
                    (false, true) => false,
                } && (!tried || !next.contains("RESTART")),
                "after a cut with writes {cut:?} of {n}:\n{next}"
            );
        }
        for (to, data) in epoch {
            flushed[*to..to + data.len()].copy_from_slice(data);
        }
    }
}

/// What the file system still had to write when it was stopped can change what is on the disk:
/// the repair goes by the second look.
#[test]
fn damage_shows_when_writes_stop() {
    each("late", |v| {
        v.edit(|b| v.set_in_use(b));
        let before = v.bytes();
        v.edit(|b| {
            let (a, c) = (
                v.start(b, v.entry(b, b"A       BIN")),
                v.start(b, v.entry(b, b"B       BIN")),
            );
            let (from, to) = (v.next(b, c), v.next(b, a));
            v.set_next(b, from, to, 2);
        });
        let damaged = v.bytes();
        let late = v.path.with_file_name("late");
        std::fs::write(&late, &damaged).unwrap();
        std::fs::write(&v.path, &before).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vfchk"))
            .args([v.image(), "auto", "system"])
            .env("VFCHK_LATE", &late)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(CORRUPT)
                && text.contains("NT: allow writes")
                && !text.contains("RESTART"),
            "{text}"
        );
        assert!(damaged == v.bytes(), "{text}");
    });
}

fn each(test: &str, case: impl Fn(Volume)) {
    for bits in [16, 32] {
        case(Volume::new(test, bits));
    }
}

#[test]
fn clean() {
    each("clean", |v| {
        let before = v.bytes();
        assert_eq!(run("fsck.fat", &["-n", v.image()]).0, 0);
        for args in [
            &["check"][..],
            &["check", "ifdirty"],
            &["fix"],
            &["fix", "ifdirty"],
        ] {
            let text = v.vfchk(args);
            assert!(
                text.contains(OK) && !text.contains("NT: write"),
                "{args:?}\n{text}"
            );
        }
        assert!(before == v.bytes());
        assert!(
            !v.vfchk(&["check", "ifdirty"]).contains("Starting"),
            "a clean volume was scanned"
        );
    });
}

/// At boot every read waits for the disk. One read for each 32-byte entry made the check of a
/// fresh install take 40 seconds.
#[test]
fn few_reads() {
    each("reads", |v| {
        for n in 0..40 {
            let dir = format!("::SUB/a directory with a long name {n}");
            assert_eq!(run("mmd", &["-i", v.image(), &dir]).0, 0);
        }
        let text = v.vfchk(&["check"]);
        let reads = text
            .split("after ")
            .nth(1)
            .and_then(|t| t.split(' ').next());
        let reads: u32 = reads.unwrap().parse().unwrap();
        assert!(text.contains(OK) && reads < 30, "{text}");
    });
}

#[test]
fn dirty_bit_only() {
    each("dirty", |v| {
        v.edit(|b| v.set_dirty(b));
        let quick = v.vfchk(&["check", "ifdirty"]);
        assert!(
            quick.contains(CORRUPT) && !quick.contains("Starting"),
            "{quick}"
        );
        damaged(&v, DIRTY, true, &[]);
        assert!(!v.is_dirty());
    });
}

#[test]
fn lost_clusters() {
    each("lost", |v| {
        v.edit(|b| {
            // Delete A.BIN's entry, but leave its chain allocated.
            let entry = v.entry(b, b"A       BIN");
            b[entry] = 0xE5;
        });
        damaged(&v, CORRUPT, true, &["A.BIN"]);
        // They come back as a file, whole.
        let out = v.path.with_file_name("rec");
        run(
            "mcopy",
            &[
                "-n",
                "-i",
                v.image(),
                "::FSCK0000.REC",
                out.to_str().unwrap(),
            ],
        );
        assert!(std::fs::read(&out).unwrap().starts_with(&content(0)));
    });
}

#[test]
fn cross_linked() {
    each("crosslink", |v| {
        v.edit(|b| {
            let (a, c) = (
                v.start(b, v.entry(b, b"A       BIN")),
                v.start(b, v.entry(b, b"B       BIN")),
            );
            let (from, to) = (v.next(b, c), v.next(b, a));
            v.set_next(b, from, to, 2);
        });
        // Both claim the same clusters: only one of the two can stay whole.
        damaged(&v, CORRUPT, false, &["A.BIN", "B.BIN"]);
    });
}

#[test]
fn fats_differ() {
    each("fats", |v| {
        v.edit(|b| {
            // The second copy lost an entry, as when power fails between the two writes.
            let a = v.start(b, v.entry(b, b"A       BIN"));
            let o = v.fat + v.fat_size + a * v.bits as usize / 8;
            b[o..o + v.bits as usize / 8].fill(0);
        });
        damaged(&v, CORRUPT, false, &[]);
    });
}

/// Only one copy has a valid first entry, so the checker goes by that copy.
#[test]
fn one_fat_without_media() {
    each("media", |v| {
        v.edit(|b| b[v.fat + v.fat_size..][..v.bits as usize / 8].fill(0));
        damaged(&v, CORRUPT, true, &[]);
    });
    // The copy with the valid entry has a cut chain, and the other the whole one: going by the
    // first would cost A.BIN its end, so a repair at boot must leave both alone.
    each("media_chain", |v| {
        v.edit(|b| {
            b[v.fat + v.fat_size..][..v.bits as usize / 8].fill(0);
            let a = v.start(b, v.entry(b, b"A       BIN"));
            let second = v.next(b, a);
            v.set_next(b, second, 0, 1);
        });
        damaged(&v, CORRUPT, false, &["A.BIN"]);
    });
}

#[test]
fn damaged_directory() {
    each("directory", |v| {
        v.edit(|b| {
            let sub = v.start(b, v.entry(b, b"SUB        "));
            let o = v.data + (sub - 2) * v.cluster;
            // The entry after "." and "..": C.BIN's size and start.
            assert_eq!(&b[o + 64..o + 75], b"C       BIN");
            b[o + 64 + 28..o + 96].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
            b[o + 64 + 26..o + 64 + 28].copy_from_slice(&[0, 0]);
        });
        damaged(&v, CORRUPT, false, &["SUB/C.BIN"]);
    });
}

#[test]
fn free_count_wrong() {
    let v = Volume::new("freecount", 32);
    v.edit(|b| b[512 + 488] ^= 0x55);
    damaged(&v, DIRTY, true, &[]);
}

#[test]
fn cannot_be_opened() {
    let (code, text) = run(env!("CARGO_BIN_EXE_vfchk"), &["/nonexistent", "check"]);
    assert_eq!(code, 0, "the checker ended the whole process:\n{text}");
    assert!(
        text.contains("ANSWER 0 c0000034") && !text.contains("NT: close"),
        "{text}"
    );
}
