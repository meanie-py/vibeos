//! Lets byte-identical files share their disk blocks, across all worktrees, seeds and the
//! artifact store. Two worktrees held 14.0 GiB of identical files twice (2026-12-25), and the
//! host's duperemove service never saw them: it goes by a database of files it once read.
//! This keeps none. Files that already share every block need no reading at all, so what a
//! pass has shared costs the next one only a look at the block map.
//!
//! The kernel does the sharing (FIDEDUPERANGE): it compares the bytes itself with both files
//! locked, so a file that changes meanwhile is left alone. It needs neither root nor a
//! writable file, works on a running program, and leaves contents and dates as they are, so
//! neither ninja nor cargo notices.
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    collections::{BTreeMap, HashMap},
    fs::File,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::MetadataExt},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

/// Upper limits of the size classes the report counts by; the last class is open.
pub const CLASSES: [u64; 3] = [16 << 10, 128 << 10, 1 << 20];
/// One FIDEDUPERANGE call; XFS takes at most 16 MiB at a time. Small, for `read_ahead`.
const RANGE: u64 = 1 << 20;
const HEAD: usize = 16 << 10;
/// Of the shared files, every how many-th is read again and compared with its old hash.
const CHECKED: u64 = 20;

/// The pieces of a file on the disk: start and length.
type Extents = Vec<(u64, u64)>;
/// The same with each piece's place in the file first: with holes, the same blocks can hold
/// different contents.
type Layout = Vec<(u64, u64, u64)>;

struct Found {
    dir: u32,
    name: Box<std::ffi::OsStr>,
    size: u64,
    /// Its ctime in nanoseconds: when it was written, renamed or linked last.
    changed: i64,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Class {
    pub files: u64,
    /// Files that would give up blocks of their own.
    pub to_share: u64,
    pub bytes: u64,
}

#[derive(Default, Debug)]
pub struct Report {
    pub classes: [Class; 4],
    /// The same bytes by where the files that give them up lie: `place`.
    pub places: BTreeMap<String, u64>,
    /// Pieces the shared files lie in, before and after. Many small ones make reading slow.
    pub pieces: (u64, u64),
    pub unreadable: u64,
    /// Read to compare: of files that then matched another, and of files that did not. The
    /// next pass reads only the second kind again.
    pub read_matched: u64,
    pub read_unmatched: u64,
    /// Really read from the files; the rest was known from an earlier run.
    pub read: u64,
    pub walk_s: f64,
    pub maps_s: f64,
    pub read_s: f64,
    pub share_s: f64,
    /// With `apply`: bytes the kernel shared, and files it left alone because they had changed.
    pub shared: u64,
    /// Why it stopped sharing before the end.
    pub stopped: Option<String>,
    pub refused: u64,
    /// Files left alone because their worktree was in use just then.
    pub left: u64,
    /// Shared files read again: as before, changed by somebody else meanwhile, and wrong.
    pub checked: u64,
    pub changed: u64,
    pub wrong: Vec<PathBuf>,
}
impl Report {
    pub fn total(&self) -> u64 {
        self.classes.iter().map(|c| c.bytes).sum()
    }
}

/// A thread's share of the sign that a round is at work: a shared lock on one file. Whoever gets
/// that file's lock alone knows that every thread has stopped, in the middle of a file too; a killed
/// round holds none (`share_nightly::SIGN`).
///
/// For that to be true, a thread lets go only to wait or to end, not merely to ask, and after it
/// has taken the lock an older answer doesn't count: `since` says from when on one does.
pub struct Working {
    file: Option<File>,
    since: Cell<Option<Instant>>,
}
impl Working {
    pub fn new(sign: Option<&Path>) -> std::io::Result<Self> {
        let open = |p| File::options().create(true).append(true).open(p);
        Ok(Self { file: sign.map(open).transpose()?, since: Cell::new(None) })
    }
    /// Since when it has been at work, or None while it rests.
    pub fn since(&self) -> Option<Instant> {
        self.since.get()
    }
    /// Before it waits. Closing the file, at the latest, lets go of the lock too.
    pub fn rest(&self) {
        self.since.set(None);
        let _ = self.file.as_ref().map(File::unlock);
    }
    /// Takes the lock, unless it has it. What it asks from here on may let it work.
    pub fn start(&self) -> std::io::Result<()> {
        if self.since.get().is_none() {
            self.file.as_ref().map_or(Ok(()), File::lock_shared)?;
            self.since.set(Some(Instant::now()));
        }
        Ok(())
    }
    /// True: stop, and it rests. Else it is at work.
    fn asks(&self, stop: impl FnOnce() -> bool) -> bool {
        let stop = stop() || self.start().is_err();
        if stop {
            self.rest();
        }
        stop
    }
}

/// Asks whether a round may go on: None, or why it ends. It may take its time, for as long as
/// something has the right of way. It rests before it waits, starts again before its last look, and
/// so returns None at work.
pub type Ask<'a> = dyn Fn(&Working) -> Option<String> + 'a;
/// The same, for the threads that search.
pub type AskAll<'a> = dyn Fn(&Working) -> Option<String> + Sync + 'a;

/// How often the searching threads ask.
const EVERY: Duration = Duration::from_secs(if cfg!(test) { 0 } else { 2 });

/// How long the others work on while one of them asks. Longer, and it has to wait.
const MEANWHILE: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 1000 });

/// Asked by the threads that look for identical files: whether to stop there, every 2 s at most.
/// While one of them has to wait, all do, and what they have found so far stays.
struct Halt<'a> {
    ask: Option<&'a AskAll<'a>>,
    sign: Option<&'a Path>,
    /// Held by the one that asks.
    asking: Mutex<()>,
    answered: Mutex<Option<Instant>>,
    why: std::sync::OnceLock<String>,
}
impl<'a> Halt<'a> {
    fn new(ask: Option<&'a AskAll<'a>>, sign: Option<&'a Path>) -> Self {
        Self { ask, sign, asking: Mutex::new(()), answered: Mutex::new(None), why: std::sync::OnceLock::new() }
    }
    fn now(&self, working: &Working) -> bool {
        let Some(ask) = self.ask else { return false };
        loop {
            if self.why.get().is_some() {
                return true;
            }
            let answered = *self.answered.lock().unwrap();
            let holds = |time| matches!((answered, working.since()), (Some(a), Some(s)) if a >= s && a.elapsed() < time);
            if holds(EVERY) {
                return false;
            }
            let Ok(_asking) = self.asking.try_lock() else {
                // Another thread asks. This one works on meanwhile, unless that takes long: then
                // the other one waits, and so must this one.
                if holds(EVERY + MEANWHILE) {
                    return false;
                }
                working.rest();
                drop(self.asking.lock().unwrap());
                if let Err(e) = working.start() {
                    let _ = self.why.set(format!("the sign that it works can't be given: {e}"));
                }
                continue;
            };
            let why = ask(working);
            *self.answered.lock().unwrap() = Some(Instant::now());
            return why.is_some_and(|w| self.why.set(w).is_ok());
        }
    }
}

/// Runs `work` over 0..n on `threads` threads and collects what it returns, up to a halt. Work that
/// takes long asks the question it gets with the number: true means stop.
fn each<T: Send>(halt: &Halt, threads: usize, n: usize, work: impl Fn(usize, &dyn Fn() -> bool) -> Option<T> + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let all = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut mine = vec![];
                let working = match Working::new(halt.sign) {
                    Ok(w) => w,
                    Err(e) => {
                        let _ = halt.why.set(format!("the sign that it works can't be given: {e}"));
                        return;
                    }
                };
                let stop = || working.asks(|| halt.now(&working));
                loop {
                    let at = next.fetch_add(64, Ordering::Relaxed);
                    if at >= n {
                        break;
                    }
                    mine.extend((at..n.min(at + 64)).take_while(|_| !stop()).filter_map(|i| work(i, &stop)));
                }
                all.lock().unwrap().extend(mine);
            });
        }
    });
    all.into_inner().unwrap()
}

/// Every regular file under `roots`, once per inode. Symlinks and other file systems are left out.
fn walk(
    halt: &Halt,
    roots: &[PathBuf],
    skip: &[PathBuf],
    min: u64,
    threads: usize,
) -> (Vec<PathBuf>, Vec<Found>) {
    let dev = roots
        .iter()
        .find_map(|r| r.metadata().ok())
        .map(|m| m.dev());
    let mut dirs: Vec<PathBuf> = roots
        .iter()
        .filter(|r| !skip.contains(r))
        .cloned()
        .collect();
    let mut files = vec![];
    let mut level = 0..dirs.len();
    let mut inodes = std::collections::HashSet::new();
    while !level.is_empty() {
        let now = &dirs[level.clone()];
        let found = each(halt, threads, now.len(), |i, _| {
            let mut sub = vec![];
            let mut here = vec![];
            for e in std::fs::read_dir(&now[i]).ok()?.flatten() {
                let Ok(m) = e.metadata() else { continue };
                if Some(m.dev()) != dev {
                    continue;
                }
                if m.is_dir() {
                    let p = e.path();
                    if !skip.contains(&p) {
                        sub.push(p);
                    }
                } else if m.is_file() && m.len() >= min.max(1) {
                    here.push((
                        m.ino(),
                        Found {
                            dir: (level.start + i) as u32,
                            name: e.file_name().into_boxed_os_str(),
                            size: m.len(),
                            changed: m.ctime() * 1_000_000_000 + m.ctime_nsec(),
                        },
                    ));
                }
            }
            Some((sub, here))
        });
        let start = dirs.len();
        for (sub, here) in found {
            dirs.extend(sub);
            files.extend(
                here.into_iter()
                    .filter(|(ino, _)| inodes.insert(*ino))
                    .map(|(_, f)| f),
            );
        }
        level = start..dirs.len();
    }
    (dirs, files)
}

/// Where `f` lies on the disk, and how many of its bytes there other files use too; None when part of it is not there yet or it has no plain blocks.
fn layout(f: &File) -> Option<(Layout, u64)> {
    // Unknown, delayed, encoded, encrypted, not aligned, inline, tail, unwritten.
    pieces(f, 0x2 | 0x4 | 0x8 | 0x80 | 0x100 | 0x200 | 0x400 | 0x800)
}

/// `layout`, but only of blocks that are already there, and also of a file with space it has
/// reserved and not written (a disk image): that space is taken too.
pub(crate) fn taken(f: &File) -> Option<Layout> {
    // Unknown, delayed, inline.
    pieces(f, 0x2 | 0x4 | 0x200).map(|(map, _)| map)
}

/// The pieces of `f`, and how many of its bytes other files use too; None if one has a flag of `odd`.
fn pieces(f: &File, odd: u32) -> Option<(Layout, u64)> {
    const FS_IOC_FIEMAP: u64 = 0xC020_660B;
    const SHARED: u32 = 0x2000;
    let mut all: Layout = vec![];
    let (mut from, mut shared) = (0u64, 0u64);
    loop {
        // struct fiemap (4 words) and room for 32 struct fiemap_extent (7 words each).
        let mut b = [0u64; 4 + 7 * 32];
        b[0] = from;
        b[1] = u64::MAX - from;
        b[3] = 32;
        // SAFETY: the buffer has the room its extent count says.
        if unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_FIEMAP as _, b.as_mut_ptr()) } != 0 {
            return None;
        }
        let n = (b[2] >> 32) as usize;
        for e in b[4..].chunks(7).take(n) {
            let flags = e[5] as u32;
            if flags & odd != 0 {
                return None;
            }
            if flags & SHARED != 0 {
                shared += e[2];
            }
            match all.last_mut() {
                Some((pos, at, len)) if *pos + *len == e[0] && *at + *len == e[1] => *len += e[2],
                _ => all.push((e[0], e[1], e[2])),
            }
            from = e[0] + e[2];
            if flags & 1 != 0 {
                return Some((all, shared));
            }
        }
        if n == 0 {
            return (!all.is_empty()).then_some((all, shared));
        }
    }
}

/// A file as it was when it was read: inode, size, time of its last change (ctime, which no
/// program can set), and whether all of it was read or only its head.
type Seen = (u64, u64, i64, bool);

/// Hashes from earlier runs. A wrong one costs a needless comparison and nothing else: the
/// kernel compares the bytes again before it shares anything.
#[derive(Default)]
struct Memory {
    old: HashMap<Seen, [u8; 32]>,
    now: Mutex<HashMap<Seen, [u8; 32]>>,
    read: std::sync::atomic::AtomicU64,
}
impl Memory {
    const RECORD: usize = 57;

    /// A missing file is an empty memory, and so is one of another length than whole records.
    fn load(at: Option<&Path>) -> Self {
        let bytes = at.and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        let mut m = Self::default();
        if bytes.len() % Self::RECORD == 0 {
            for r in bytes.chunks_exact(Self::RECORD) {
                let word = |i: usize| u64::from_le_bytes(r[i..i + 8].try_into().unwrap());
                let seen = (word(0), word(8), word(16) as i64, r[24] == 1);
                m.old.insert(seen, r[25..].try_into().unwrap());
            }
        }
        m
    }

    /// Writes what this run used, and with `keep_rest` also what it did not come across.
    fn save(&self, at: &Path, keep_rest: bool) -> std::io::Result<()> {
        let now = self.now.lock().unwrap();
        let rest = self.old.iter().filter(|(k, _)| keep_rest && !now.contains_key(k));
        let mut new = tempfile::NamedTempFile::new_in(at.parent().unwrap_or(Path::new(".")))?;
        let mut w = std::io::BufWriter::new(&mut new);
        for ((ino, size, changed, whole), hash) in now.iter().chain(rest) {
            w.write_all(&ino.to_le_bytes())?;
            w.write_all(&size.to_le_bytes())?;
            w.write_all(&changed.to_le_bytes())?;
            w.write_all(&[u8::from(*whole)])?;
            w.write_all(hash)?;
        }
        w.flush()?;
        drop(w);
        new.persist(at)?;
        Ok(())
    }

    /// The hash of a file's first bytes (`limit`) or of all of it, from memory if the file has
    /// not changed since. None as well when `stop` says so on the way.
    fn hash(&self, path: &Path, limit: Option<usize>, stop: &dyn Fn() -> bool) -> Option<[u8; 32]> {
        let mut f = File::open(path).ok()?;
        let seen = |f: &File| {
            let m = f.metadata().ok()?;
            let changed = m.ctime() * 1_000_000_000 + m.ctime_nsec();
            Some((m.ino(), m.len(), changed, limit.is_none()))
        };
        let before = seen(&f)?;
        if let Some(h) = self.old.get(&before) {
            self.now.lock().unwrap().insert(before, *h);
            return Some(*h);
        }
        let mut h = Sha256::new();
        let mut buf = vec![0u8; limit.unwrap_or(1 << 20)];
        loop {
            let n = f.read(&mut buf).ok()?;
            h.update(&buf[..n]);
            self.read.fetch_add(n as u64, Ordering::Relaxed);
            if n == 0 || limit.is_some() {
                break;
            }
            if stop() {
                return None;
            }
        }
        let h = h.finalize().into();
        if seen(&f)? == before {
            self.now.lock().unwrap().insert(before, h);
        }
        Some(h)
    }
}

/// Disk blocks seen so far: start -> end, none of them touching.
#[derive(Default)]
struct Blocks(BTreeMap<u64, u64>);
impl Blocks {
    /// Adds `new` and returns how many of its bytes were not in yet.
    fn add(&mut self, new: &Extents) -> u64 {
        let mut fresh = 0;
        for &(at, len) in new {
            let (mut start, mut end, mut had) = (at, at + len, 0);
            while let Some((s, e)) = self.0.range(..=end).next_back().map(|(s, e)| (*s, *e)) {
                if e < start {
                    break;
                }
                had += e.min(at + len).saturating_sub(s.max(at));
                self.0.remove(&s);
                (start, end) = (start.min(s), end.max(e));
            }
            self.0.insert(start, end);
            fresh += len - had;
        }
        fresh
    }
}

fn on_disk(l: &Layout) -> Extents {
    l.iter().map(|&(_, at, len)| (at, len)).collect()
}

/// Which part of a worktree, or which shared folder, `file` belongs to, for the report.
fn place(file: &Path) -> &'static str {
    let text = file.to_string_lossy();
    [
        ("/vibeos-artifact-store/", "store"),
        ("/vibeos/seeds/", "seeds"),
        ("/cell-link-v1-", "cell-link"),
        ("/body-storage-v1-", "bodies"),
        ("/sdk/lib/rust/target/", "other cargo output"),
        ("/.cache/", ".cache"),
        ("/build-", "build-*"),
        ("/.git/", ".git"),
    ]
    .iter()
    .find(|(part, _)| text.contains(part))
    .map_or("sources and the rest", |(_, name)| name)
}

/// Asks for the bytes at `at` in both files at once. The kernel's comparison reads one page after
/// the other: a pair of 1 MiB files that was not in memory took 105 ms, and takes 4 this way.
fn read_ahead(files: [&File; 2], at: u64) {
    for f in files {
        // SAFETY: a hint on a descriptor we hold; when it fails the comparison is only slower.
        unsafe {
            libc::posix_fadvise(
                f.as_raw_fd(),
                at as libc::off_t,
                (2 * RANGE) as libc::off_t,
                libc::POSIX_FADV_WILLNEED,
            )
        };
    }
}

/// Whether `path` still has the contents `want`; None when somebody changed it since `began`.
/// `read` runs between reading and the second look at the dates: without that look, a build
/// that replaced a file while others were being hashed was reported as damage (2026-12-26).
fn as_before(path: &Path, began: i64, want: &[u8; 32], read: impl Fn(), stop: &dyn Fn() -> bool) -> Option<bool> {
    let seen = || {
        let m = std::fs::metadata(path).ok()?;
        Some((m.ino(), m.len(), m.ctime() * 1_000_000_000 + m.ctime_nsec()))
    };
    let before = seen().filter(|s| s.2 < began)?;
    let same = Memory::default().hash(path, None, stop)? == *want;
    read();
    (seen()? == before).then_some(same)
}

#[cfg(test)]
fn share(from: &File, to: &File, size: u64) -> std::io::Result<u64> {
    share_while(from, to, size, &|| true)
}

/// Makes `to` use the blocks of `from`, as far as the kernel finds the bytes equal and `go_on`,
/// asked between two pieces, lets it.
fn share_while(from: &File, to: &File, size: u64, go_on: &dyn Fn() -> bool) -> std::io::Result<u64> {
    const FIDEDUPERANGE: u64 = 0xC018_9436;
    let mut at = 0;
    while at < size {
        if at > 0 && !go_on() {
            break;
        }
        read_ahead([from, to], at);
        // struct file_dedupe_range (3 words) with one file_dedupe_range_info (4 words).
        let mut b = [at, RANGE.min(size - at), 1, to.as_raw_fd() as u64, at, 0, 0];
        // SAFETY: the buffer holds the one destination it announces.
        if unsafe { libc::ioctl(from.as_raw_fd(), FIDEDUPERANGE as _, b.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let (done, status) = (b[5], b[6] as u32 as i32);
        if status < 0 {
            return Err(std::io::Error::from_raw_os_error(-status));
        }
        if status != 0 || done == 0 {
            break;
        }
        at += done;
    }
    Ok(at)
}

pub struct Options<'a> {
    /// Folders to leave out, with all they hold.
    pub skip: &'a [PathBuf],
    /// Folders whose files stay as they are, but whose blocks count: one that a file in there uses
    /// too doesn't become free. Without them 12.5 of 167 GiB were counted that stayed (2026-12-26).
    pub beside: &'a [PathBuf],
    /// Smaller files are left out.
    pub min: u64,
    pub threads: usize,
    /// Share the files, not only count them. Called before each file and each MiB of
    /// it: it can wait, or say why to stop there. A stopped or killed run leaves nothing half done; the next one goes on.
    pub apply: Option<&'a Ask<'a>>,
    /// Takes one JSON line per group of identical files that do not share all blocks yet:
    /// its size, and its files by the place on the disk they use.
    pub log: Option<&'a mut dyn Write>,
    /// Where hashes are kept between runs, and whether files that this run does not come
    /// across stay in there: yes when it looks at a part of the trees only.
    pub memory: Option<(&'a Path, bool)>,
    /// Only groups with a file that changed at or after this time (nanoseconds since 1970): the
    /// rest was looked at by the round that began then.
    pub since: Option<i64>,
    /// Asked while it still looks for identical files: why to end there, if so.
    pub halt: Option<&'a AskAll<'a>>,
    /// Files to leave alone at this moment: their worktree is in use.
    pub in_use: Option<&'a dyn Fn(&Path) -> bool>,
    /// The file whose lock its threads share while they read or share files, and not while they wait.
    pub sign: Option<&'a Path>,
}

/// Finds identical files under `roots` and, if asked to, shares them.
pub fn run(roots: &[PathBuf], o: Options) -> std::io::Result<Report> {
    let Options {
        skip,
        beside,
        min,
        threads,
        apply,
        mut log,
        memory,
        since,
        halt,
        in_use,
        sign,
    } = o;
    let halt = Halt::new(halt, sign);
    let working = Working::new(sign)?;
    let stopped = std::cell::RefCell::new(None::<String>);
    // Before each piece it shares: true ends the round.
    let stop = || {
        working.asks(|| {
            let mut stopped = stopped.borrow_mut();
            if stopped.is_none() {
                *stopped = apply.and_then(|ask| ask(&working));
            }
            stopped.is_some()
        })
    };
    let in_use = |p: &Path| in_use.is_some_and(|f| f(p));
    let known = Memory::load(memory.map(|m| m.0));
    let mut r = Report::default();
    let began = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as i64);
    let t = Instant::now();
    let (dirs, files) = walk(&halt, roots, skip, min, threads);
    r.walk_s = t.elapsed().as_secs_f64();
    if let Some(why) = halt.why.get() {
        r.stopped = Some(why.clone());
        return Ok(r);
    }
    let class = |size: u64| {
        CLASSES
            .iter()
            .position(|c| size < *c)
            .unwrap_or(CLASSES.len())
    };
    let mut by_size: HashMap<u64, u32> = HashMap::new();
    for f in &files {
        r.classes[class(f.size)].files += 1;
        *by_size.entry(f.size).or_default() += 1;
    }
    let path = |f: &Found| dirs[f.dir as usize].join(&*f.name);
    let is_new = |f: &Found| since.is_none_or(|s| f.changed >= s);
    let new_sizes: std::collections::HashSet<u64> = files.iter().filter(|f| is_new(f)).map(|f| f.size).collect();
    let twins: Vec<Found> = files.into_iter().filter(|f| by_size[&f.size] > 1 && new_sizes.contains(&f.size)).collect();

    // Files beside ours: their places count, below.
    let t = Instant::now();
    let (their_dirs, theirs) = walk(&halt, beside, &[], min, threads);
    r.walk_s += t.elapsed().as_secs_f64();
    if let Some(why) = halt.why.get() {
        r.stopped = Some(why.clone());
        return Ok(r);
    }
    // The largest files first, each class up to its end: a file of a MiB gives as much as sixty
    // small ones, so a round that has to stop has done the better part.
    let mut classes: [Vec<Found>; 4] = Default::default();
    for f in twins {
        classes[class(f.size)].push(f);
    }
    let mut done = 0;
    for twins in classes.into_iter().rev() {
        if twins.is_empty() {
            continue;
        }
        let t = Instant::now();
        let maps = each(&halt, threads, twins.len(), |i, _| {
            Some((i, File::open(path(&twins[i])).ok().and_then(|f| layout(&f))))
        });
        // One group per place on the disk: its files are identical without reading them.
        let mut places: HashMap<(u64, Layout), Vec<usize>> = HashMap::new();
        let mut shared = HashMap::new();
        for (i, map) in maps {
            match map {
                Some((map, bytes)) => {
                    shared.insert(i, bytes);
                    places.entry((twins[i].size, map)).or_default().push(i);
                }
                None => r.unreadable += 1,
            }
        }
        let mut sizes: HashMap<u64, u32> = HashMap::new();
        for (size, _) in places.keys() {
            *sizes.entry(*size).or_default() += 1;
        }
        let mut places: Vec<_> = places
            .into_iter()
            .filter(|((size, _), _)| sizes[size] > 1)
            .collect();
        // The first file of a place is the one that gets read: always the same, so that the next
        // run finds its hash.
        for (_, users) in &mut places {
            users.sort_by_cached_key(|i| path(&twins[*i]));
        }
        // Places that a file beside ours uses. The block map says "shared", but not with whom.
        let ours: HashMap<&(u64, Layout), usize> = places.iter().enumerate().map(|(n, (place, _))| (place, n)).collect();
        let taken: std::collections::HashSet<usize> = each(&halt, threads, theirs.len(), |i, _| {
            let f = &theirs[i];
            if sizes.get(&f.size).is_none_or(|n| *n < 2) {
                return None;
            }
            let (map, _) = layout(&File::open(their_dirs[f.dir as usize].join(&*f.name)).ok()?)?;
            ours.get(&&(f.size, map)).copied()
        })
        .into_iter()
        .collect();
        drop(ours);
        r.maps_s += t.elapsed().as_secs_f64();
        if halt.why.get().is_some() {
            break;
        }

        let t = Instant::now();
        let file = |p: usize| &twins[places[p].1[0]];
        // Large files are told apart by their first bytes where that is enough.
        let heads: HashMap<usize, [u8; 32]> = each(&halt, threads, places.len(), |p, stop| {
            Some((
                p,
                if file(p).size > CLASSES[1] {
                    known.hash(&path(file(p)), Some(HEAD), stop)?
                } else {
                    [0; 32]
                },
            ))
        })
        .into_iter()
        .collect();
        let mut like: HashMap<(u64, [u8; 32]), u32> = HashMap::new();
        for (p, h) in &heads {
            *like.entry((file(*p).size, *h)).or_default() += 1;
        }
        let hashes = each(&halt, threads, places.len(), |p, stop| {
            let head = heads.get(&p)?;
            (like[&(file(p).size, *head)] > 1).then(|| Some((p, known.hash(&path(file(p)), None, stop)?)))?
        });
        let mut same: HashMap<(u64, [u8; 32]), Vec<usize>> = HashMap::new();
        for (p, h) in hashes {
            same.entry((file(p).size, h)).or_default().push(p);
        }
        r.read_s += t.elapsed().as_secs_f64();
        if halt.why.get().is_some() {
            break;
        }

        let t = Instant::now();
        // What gives the most comes first.
        let mut same: Vec<_> = same.into_iter().collect();
        same.sort_by_key(|((size, hash), g)| (std::cmp::Reverse(size * (g.len() as u64 - 1)), *hash));
        for ((size, hash), mut group) in same {
            if group.len() < 2 {
                r.read_unmatched += size;
                continue;
            }
            if !group.iter().flat_map(|p| &places[*p].1).any(|i| is_new(&twins[*i])) {
                continue;
            }
            r.read_matched += size * group.len() as u64;
            // A place that one of our files uses, and some file that is not among ours: the store's,
            // or another worktree's. Taking ours off it frees nothing. Where two of ours lie together
            // with an outsider, the block map does not tell: only the files `beside` ours do.
            let outside = |p: usize| match places[p].1[..] {
                [only] => shared[&only],
                [first, ..] if taken.contains(&p) => shared[&first],
                _ => 0,
            };
            // Kept: such a place, since only the others' blocks become free (two worktrees gave
            // 19.1 GiB without this rule and 22.9 with it, 2026-12-26); then the one most files
            // use already, then the one in the fewest pieces, then by name.
            group.sort_by_cached_key(|p| {
                (
                    std::cmp::Reverse(outside(*p)),
                    std::cmp::Reverse(places[*p].1.len()),
                    places[*p].0 .1.len(),
                    path(file(*p)),
                )
            });
            if let Some(log) = &mut log {
                let files: Vec<Vec<PathBuf>> = group
                    .iter()
                    .map(|p| places[*p].1.iter().map(|i| path(&twins[*i])).collect())
                    .collect();
                writeln!(log, "{}", serde_json::json!({"size": size, "files": files}))?;
            }
            let kept = &places[group[0]].0 .1;
            let mut seen = Blocks::default();
            seen.add(&on_disk(kept));
            for p in &group[1..] {
                let ((_, map), users) = &places[*p];
                let bytes = seen.add(&on_disk(map)).saturating_sub(outside(*p));
                let users = users.len() as u64;
                let c = &mut r.classes[class(size)];
                c.bytes += bytes;
                c.to_share += users;
                *r.places
                    .entry(place(&path(file(*p))).to_owned())
                    .or_default() += bytes;
                r.pieces.0 += users * map.len() as u64;
                r.pieces.1 += users * kept.len() as u64;
            }
            if apply.is_none() || stopped.borrow().is_some() {
                continue;
            }
            let kept = path(file(group[0]));
            let Ok(from) = File::open(&kept) else {
                r.refused += group[1..].iter().map(|p| places[*p].1.len() as u64).sum::<u64>();
                continue;
            };
            let is_still = |p: &Path, f: &File| std::fs::metadata(p).is_ok_and(|m| f.metadata().is_ok_and(|f| f.ino() == m.ino()));
            for i in group[1..].iter().flat_map(|p| &places[*p].1) {
                let other = path(&twins[*i]);
                let busy = std::cell::Cell::new(false);
                // Each question may have been a pause of hours, so both files and their worktrees
                // are looked at again after it. A kept file that is gone would keep its blocks only
                // for those that join it.
                let go_on = || {
                    if stop() {
                        return false;
                    }
                    busy.set(in_use(&kept) || in_use(&other));
                    !busy.get() && is_still(&kept, &from)
                };
                let n = if go_on() {
                    File::open(&other).and_then(|to| share_while(&from, &to, size, &|| go_on() && is_still(&other, &to))).unwrap_or(0)
                } else {
                    0
                };
                r.shared += n;
                if n < size {
                    if stopped.borrow().is_some() {
                        break;
                    }
                    *(if busy.get() { &mut r.left } else { &mut r.refused }) += 1;
                    continue;
                }
                done += 1;
                if done % CHECKED == 1 {
                    match as_before(&other, began, &hash, || (), &stop) {
                        Some(true) => r.checked += 1,
                        None if stopped.borrow().is_some() => break,
                        None => r.changed += 1,
                        Some(false) => {
                            *stopped.borrow_mut() = Some(format!("{} has other contents than before", other.display()));
                            r.wrong.push(other);
                            break;
                        }
                    }
                }
            }
            working.rest();
        }
        r.share_s += t.elapsed().as_secs_f64();
        if stopped.borrow().is_some() {
            break;
        }
    }
    r.stopped = stopped.take().or_else(|| halt.why.get().cloned());
    r.read = known.read.load(Ordering::Relaxed);
    if let Some((at, keep_rest)) = memory {
        // A round that stopped came across a part of the files only.
        known.save(at, keep_rest || r.stopped.is_some())?;
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, SystemTime};

    fn write(p: &Path, bytes: &[u8]) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
        File::open(p).unwrap().sync_all().unwrap();
    }
    fn at_disk(p: &Path) -> Layout {
        layout(&File::open(p).unwrap()).unwrap().0
    }

    #[test]
    fn a_halt_ends_the_search_and_a_busy_tree_keeps_its_files() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let big: Vec<u8> = (0..100_000u32).map(|i| (i * 7 % 251) as u8).collect();
        for n in ["a/x", "b/x", "c/x"] {
            write(&at(n), &big);
        }
        let memory = at("hashes");
        let go = |halt, in_use, keep| {
            run(&[at("a"), at("b"), at("c")], Options {
                skip: &[], beside: &[], min: 1, threads: 2, apply: Some(&|_| None), log: None, memory: Some((&memory, keep)), since: None, halt, in_use, sign: None,
            })
            .unwrap()
        };
        let before = ["a/x", "b/x", "c/x"].map(|n| at_disk(&at(n)));
        let r = go(Some(&|_| Some("a hold".into())), None, false);
        assert_eq!((r.stopped.as_deref(), r.shared), (Some("a hold"), 0));
        // Everything in use: nothing is touched, and the report counts what it left.
        let r = go(None, Some(&|_| true), false);
        assert_eq!((r.stopped, r.left, r.shared), (None, 2, 0));
        assert_eq!(before, ["a/x", "b/x", "c/x"].map(|n| at_disk(&at(n))));
        if share(&File::open(at("a/x")).unwrap(), &File::open(at("b/x")).unwrap(), 1).is_err() {
            return; // no shared blocks on this file system
        }
        let busy = at("c");
        let r = go(None, Some(&|p: &Path| p.starts_with(&busy)), false);
        assert_eq!(at_disk(&at("c/x")), before[2], "c is in use");
        assert!(r.left > 0);
    }

    #[test]
    fn large_files_come_first_and_a_wait_loses_nothing() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let bytes = |n: usize| (0..n).map(|i| (i * 7 % 251) as u8).collect::<Vec<u8>>();
        for (n, size) in [("small", 50_000), ("large", 2_000_000)] {
            for d in ["a", "b"] {
                write(&at(&format!("{d}/{n}")), &bytes(size));
            }
        }
        let places = |n: &str| ["a", "b"].map(|d| at_disk(&at(&format!("{d}/{n}"))));
        // The question waits, one thread at a time, and then lets the search go on.
        let (asked, waiting) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let wait = |_: &Working| {
            assert_eq!(waiting.fetch_add(1, Ordering::SeqCst), 0);
            std::thread::sleep(Duration::from_millis(2));
            waiting.fetch_sub(1, Ordering::SeqCst);
            asked.fetch_add(1, Ordering::SeqCst);
            None
        };
        // Sharing may take one file, which is two pieces, then it has to stop.
        let files = AtomicUsize::new(0);
        let one = |_: &Working| (files.fetch_add(1, Ordering::SeqCst) > 1).then(|| "enough".to_owned());
        let r = run(&[at("a"), at("b")], Options {
            skip: &[], beside: &[], min: 1, threads: 4, apply: Some(&one), log: None, memory: None, since: None, halt: Some(&wait), in_use: None, sign: None,
        })
        .unwrap();
        assert!(asked.load(Ordering::SeqCst) > 0);
        if share(&File::open(at("a/large")).unwrap(), &File::open(at("b/large")).unwrap(), 1).is_err() {
            return; // no shared blocks on this file system
        }
        assert_eq!((r.stopped.as_deref(), r.shared), (Some("enough"), 2_000_000));
        let [a, b] = places("large");
        assert_eq!(a, b);
        let [a, b] = places("small");
        assert_ne!(a, b);
    }

    #[test]
    fn after_a_pause_it_goes_by_what_is_there_then() {
        let big: Vec<u8> = (0..200_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let changed = vec![7u8; big.len()];
        // What happens in the first pause, and then how many files it shares, leaves and refuses.
        // The kept file is a's: of equal places the first one stays.
        type During<'a> = &'a dyn Fn(&Path);
        let cases: [(&str, During, Option<&str>, (u64, u64, u64)); 6] = [
            ("nothing", &|_| (), None, (3, 0, 0)),
            ("one is deleted", &|t| std::fs::remove_file(t.join("b/x")).unwrap(), None, (2, 0, 1)),
            ("one is rewritten", &|t| std::fs::write(t.join("b/x"), &changed).unwrap(), None, (2, 0, 1)),
            ("the kept one is deleted", &|t| std::fs::remove_file(t.join("a/x")).unwrap(), None, (0, 0, 3)),
            ("one tree starts to build", &|_| (), Some("b"), (2, 1, 0)),
            ("the kept one's tree starts to build", &|_| (), Some("a"), (0, 3, 0)),
        ];
        for (what, during, busy, want) in cases {
            let t = tempfile::tempdir().unwrap();
            let at = |n: &str| t.path().join(n);
            let trees = ["a", "b", "c", "d"];
            for n in trees {
                write(&at(n).join("x"), &big);
            }
            let (probe, other) = (at("probe"), at("other"));
            write(&probe, &big);
            write(&other, &big);
            if share(&File::open(&probe).unwrap(), &File::open(&other).unwrap(), 1).is_err() {
                return; // no shared blocks on this file system
            }
            let paused = std::cell::Cell::new(false);
            let pause = |_: &Working| {
                if !paused.replace(true) {
                    during(t.path());
                }
                None
            };
            let in_use = |p: &Path| paused.get() && busy.is_some_and(|b| p.starts_with(at(b)));
            let r = run(&trees.map(at), Options {
                skip: &[], beside: &[], min: 1, threads: 2, apply: Some(&pause), log: None, memory: None, since: None, halt: None, in_use: Some(&in_use), sign: None,
            })
            .unwrap();
            assert_eq!((r.stopped, r.wrong), (None, vec![]), "{what}: it goes on to the end");
            assert_eq!((r.shared / big.len() as u64, r.left, r.refused), want, "{what}");
            for n in trees {
                match std::fs::read(at(n).join("x")) {
                    Ok(now) => assert!(now == big || (what == "one is rewritten" && now == changed), "{what}: {n}"),
                    Err(_) => assert!(what.contains("deleted"), "{what}: {n}"),
                }
            }
        }
    }

    /// What comes up in the middle of a large file counts at once, and while the round waits no
    /// thread of it works.
    #[test]
    fn it_waits_in_the_middle_of_a_file_and_goes_by_what_is_there_then() {
        const PIECES: usize = 6;
        let big: Vec<u8> = (0..PIECES << 20).map(|i| (i * 7 % 251) as u8).collect();
        let changed = vec![7u8; big.len()];
        type During<'a> = &'a dyn Fn(&Path);
        // What happens after two pieces; why it ends; what it left and refused.
        let cases: [(&str, During, Option<&str>, Option<&str>, (u64, u64)); 6] = [
            ("nothing", &|_| (), None, None, (0, 0)),
            ("its tree starts to build", &|_| (), Some("b"), None, (1, 0)),
            ("the kept one's tree starts to build", &|_| (), Some("a"), None, (1, 0)),
            ("it is replaced", &|t| {
                write(&t.join("new"), &changed);
                std::fs::rename(t.join("new"), t.join("b/x")).unwrap();
            }, None, None, (0, 1)),
            ("it is rewritten", &|t| std::fs::write(t.join("b/x"), &changed).unwrap(), None, None, (0, 1)),
            ("the round is to end", &|_| (), None, Some("stopped for good"), (0, 0)),
        ];
        for (what, during, busy, end, want) in cases {
            let t = tempfile::tempdir().unwrap();
            let at = |n: &str| t.path().join(n);
            for n in ["a/x", "b/x", "probe", "other"] {
                write(&at(n), &big);
            }
            if share(&File::open(at("probe")).unwrap(), &File::open(at("other")).unwrap(), 1).is_err() {
                return; // no shared blocks on this file system
            }
            let sign = at("sign");
            // Whether somebody else can have the sign's lock alone.
            let at_rest = || File::options().create(true).append(true).open(&sign).unwrap().try_lock().is_ok();
            // The threads that search are in the middle of a file when one of them is told to wait.
            let (asked, rested) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let search = |w: &Working| {
                asked.fetch_add(1, Ordering::SeqCst);
                w.rest();
                let mut budget = test_budget::fixed(Duration::from_secs(30));
                while !at_rest() {
                    budget.check(|| "a thread works on while the round waits".into());
                    std::thread::sleep(Duration::from_millis(1));
                }
                rested.fetch_add(1, Ordering::SeqCst);
                w.start().unwrap();
                None
            };
            let pieces = std::cell::Cell::new(0);
            let pause = |w: &Working| {
                assert!(pieces.get() == 0 || !at_rest(), "{what}: it let go merely to ask");
                w.rest();
                assert!(at_rest(), "{what}: it waits and still says that it works");
                pieces.set(pieces.get() + 1);
                if pieces.get() == 3 {
                    during(t.path());
                    return end.map(str::to_owned);
                }
                w.start().unwrap();
                None
            };
            let in_use = |p: &Path| {
                assert!(!at_rest(), "{what}: it works and doesn't say so");
                pieces.get() >= 3 && busy.is_some_and(|b| p.starts_with(at(b)))
            };
            let r = run(&[at("a"), at("b")], Options {
                skip: &[], beside: &[], min: 1, threads: 2, apply: Some(&pause), log: None, memory: None, since: None, halt: Some(&search), in_use: Some(&in_use), sign: Some(&sign),
            })
            .unwrap();
            assert!(asked.load(Ordering::SeqCst) > PIECES, "{what}: it asks within a file");
            assert_eq!(asked.load(Ordering::SeqCst), rested.load(Ordering::SeqCst));
            assert_eq!((r.stopped.as_deref(), r.left, r.refused), (end, want.0, want.1), "{what}");
            assert_eq!(r.shared, if what == "nothing" { big.len() as u64 } else { 2 << 20 }, "{what}");
            assert!(r.wrong.is_empty() && at_rest(), "{what}");
            let now = std::fs::read(at("b/x")).unwrap();
            assert!(now == if what.starts_with("it is") { &changed[..] } else { &big[..] }, "{what}: every byte is right");
        }
    }

    /// The one that asks waits until all rest. A thread that held on would hang it.
    #[test]
    fn while_one_searching_thread_waits_the_others_let_go_too() {
        let t = tempfile::tempdir().unwrap();
        let sign = t.path().join("sign");
        let asked = AtomicUsize::new(0);
        let ask = |w: &Working| {
            asked.fetch_add(1, Ordering::SeqCst);
            w.rest();
            let all = File::options().create(true).append(true).open(&sign).unwrap();
            let mut budget = test_budget::fixed(Duration::from_secs(30));
            while all.try_lock().is_err() {
                budget.check(|| "a thread holds on while another one waits".into());
                std::thread::sleep(Duration::from_millis(1));
            }
            drop(all);
            w.start().unwrap();
            None
        };
        let halt = Halt::new(Some(&ask), Some(&sign));
        let both = std::sync::Barrier::new(2);
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| {
                    let working = Working::new(halt.sign).unwrap();
                    both.wait();
                    for _ in 0..20 {
                        assert!(!halt.now(&working));
                        assert!(working.since().is_some(), "it may go on, so it has the lock");
                        std::thread::sleep(Duration::from_millis(2));
                    }
                });
            }
        });
        assert!(asked.load(Ordering::SeqCst) >= 2);
    }

    #[test]
    fn identical_files_share_and_nothing_else_about_them_changes() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let big: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let mut other = big.clone();
        other[200_000] ^= 1;
        for (n, b) in [
            ("a/x", &big),
            ("b/deep/x", &big),
            ("b/other", &other),
            ("out/x", &big),
        ] {
            write(&at(n), b);
        }
        write(&at("a/small"), b"seven b");
        write(&at("b/small"), b"seven b");
        std::fs::hard_link(at("a/x"), at("a/link")).unwrap();
        std::os::unix::fs::symlink(at("out/x"), at("a/sym")).unwrap();
        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        File::open(at("b/deep/x"))
            .unwrap()
            .set_modified(old)
            .unwrap();
        std::fs::set_permissions(at("b/deep/x"), std::fs::Permissions::from_mode(0o444)).unwrap();
        if share(
            &File::open(at("a/x")).unwrap(),
            &File::open(at("out/x")).unwrap(),
            1,
        )
        .is_err()
        {
            eprintln!("no shared blocks on {}: nothing tested", t.path().display());
            return;
        }
        let roots = [at("a"), at("b")];

        let go = |skip: &[PathBuf], min, apply| {
            let o = Options {
                skip,
                beside: &[],
                min,
                threads: 2,
                apply: if apply { Some(&|_| None) } else { None },
                log: None,
                memory: None,
                since: None,
                halt: None,
                in_use: None, sign: None,
            };
            run(&roots, o).unwrap()
        };
        let mut log = vec![];
        let o = Options {
            skip: &[],
            beside: &[],
            min: 1000,
            threads: 2,
            apply: None,
            log: Some(&mut log),
            memory: None,
            since: None,
            halt: None,
            in_use: None, sign: None,
        };
        run(&roots, o).unwrap();
        let line: serde_json::Value = serde_json::from_slice(&log).unwrap();
        assert_eq!(
            (&line["size"], line["files"].as_array().unwrap().len()),
            (&300_000.into(), 2)
        );
        let dry = go(&[], 1, false);
        assert_ne!(
            at_disk(&at("a/x")),
            at_disk(&at("b/deep/x")),
            "a dry run changes nothing"
        );
        assert_eq!(
            (dry.classes[0].files, dry.classes[2].files),
            (2, 3),
            "a hard link is one file"
        );
        assert_eq!((dry.classes[0].to_share, dry.classes[2].to_share), (1, 1));
        assert!(dry.total() >= 300_000, "{dry:?}");
        assert_eq!(dry.places.values().sum::<u64>(), dry.total());
        assert_eq!(
            go(&[], 1000, false).classes[0],
            Class::default(),
            "the lower limit"
        );
        assert_eq!(go(&[at("b")], 1, false).total(), 0, "a tree to leave out");

        let done = go(&[], 1, true);
        assert_eq!((done.shared, done.refused), (300_007, 0), "{done:?}");
        assert_eq!((done.checked, done.changed, done.wrong.len()), (1, 0, 0), "{done:?}");
        assert_eq!(at_disk(&at("a/x")), at_disk(&at("b/deep/x")));
        assert_ne!(
            at_disk(&at("a/x")),
            at_disk(&at("out/x")),
            "outside the roots"
        );
        let m = std::fs::metadata(at("b/deep/x")).unwrap();
        assert_eq!(
            (m.modified().unwrap(), m.permissions().mode() & 0o777),
            (old, 0o444)
        );
        assert_eq!(std::fs::read(at("b/other")).unwrap(), other);

        let again = go(&[], 1, false);
        assert_eq!(
            (again.total(), again.read_matched),
            (0, 0),
            "shared files are not read again: {again:?}"
        );
    }

    #[test]
    fn a_file_somebody_replaces_while_it_is_read_is_no_damage() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("x");
        write(&p, b"old contents");
        let hash = |b: &[u8]| -> [u8; 32] { Sha256::digest(b).into() };
        let (old, later, m) = (hash(b"old contents"), i64::MAX, std::fs::metadata(&p).unwrap());
        assert_eq!(as_before(&p, later, &old, || (), &|| false), Some(true));
        assert_eq!(as_before(&p, later, &hash(b"others"), || (), &|| false), Some(false));
        let replace = || {
            write(&t.path().join("new"), b"new contents");
            std::fs::rename(t.path().join("new"), &p).unwrap();
        };
        assert_eq!(as_before(&p, later, &hash(b"others"), replace, &|| false), None);
        let ctime = m.ctime() * 1_000_000_000 + m.ctime_nsec();
        assert_eq!(as_before(&p, ctime, &old, || (), &|| false), None, "changed since the run began");
        std::fs::remove_file(&p).unwrap();
        assert_eq!(as_before(&p, later, &old, || (), &|| false), None);
    }

    /// Pairs of identical files; the whole test binary run again on `dir` kills itself midway.
    #[test]
    fn a_run_killed_midway_leaves_every_file_whole_and_the_next_one_goes_on() {
        const CHILD: &str = "SHARE_BLOCKS_TEST_DIR";
        let all = |dir: &Path, apply: &Ask| {
            let o = Options {
                skip: &[],
                beside: &[],
                min: 1,
                threads: 1,
                apply: Some(apply),
                log: None,
                memory: None,
                since: None,
                halt: None,
                in_use: None, sign: None,
            };
            run(&[dir.to_owned()], o).unwrap()
        };
        if let Some(dir) = std::env::var_os(CHILD) {
            let asked = std::cell::Cell::new(0);
            all(Path::new(&dir), &|_| {
                asked.set(asked.get() + 1);
                // The first file is read again, which asks as well.
                if asked.get() == 5 {
                    // SAFETY: ends this process, a child made for it.
                    unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
                }
                None
            });
            unreachable!("killed before the fourth file");
        }
        let t = tempfile::tempdir().unwrap();
        let file = |i: usize, twin: &str| t.path().join(format!("{twin}{i}"));
        let bytes = |i: usize| vec![i as u8 + 1; 40_000 + i];
        for (i, twin) in (0..8).flat_map(|i| [(i, "a"), (i, "b")]) {
            write(&file(i, twin), &bytes(i));
        }
        if share(
            &File::open(file(0, "a")).unwrap(),
            &File::open(file(0, "b")).unwrap(),
            1,
        )
        .is_err()
        {
            eprintln!("no shared blocks on {}: nothing tested", t.path().display());
            return;
        }
        let name = std::thread::current().name().unwrap().to_owned();
        let end = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name.as_str(), "--exact"])
            .env(CHILD, t.path())
            .output()
            .unwrap();
        assert_eq!(
            std::os::unix::process::ExitStatusExt::signal(&end.status),
            Some(libc::SIGKILL),
            "{end:?}"
        );
        let state = || {
            (0..8)
                .filter(|i| {
                    let (a, b) = (file(*i, "a"), file(*i, "b"));
                    assert!(
                        std::fs::read(&a).unwrap() == bytes(*i)
                            && std::fs::read(&b).unwrap() == bytes(*i)
                    );
                    at_disk(&a) == at_disk(&b)
                })
                .count()
        };
        assert_eq!(state(), 3);
        let halt = all(t.path(), &|_| Some("a gate started".into()));
        assert_eq!(
            (halt.shared, halt.stopped.as_deref()),
            (0, Some("a gate started"))
        );
        assert_eq!(state(), 3);
        all(t.path(), &|_| None);
        assert_eq!(state(), 8);
    }

    #[test]
    fn a_block_that_a_left_out_tree_uses_too_does_not_count_as_freed() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let bytes: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 251) as u8).collect();
        // Two places, each used by two of our files and one in a tree that is left out.
        for n in ["a/1", "a/2", "out/a", "b/1", "b/2", "out/b"] {
            write(&at(n), &bytes);
        }
        for (from, to) in [
            ("out/a", "a/1"),
            ("out/a", "a/2"),
            ("out/b", "b/1"),
            ("out/b", "b/2"),
        ] {
            let (from, to) = (File::open(at(from)).unwrap(), File::open(at(to)).unwrap());
            if share(&from, &to, 300_000).is_err() {
                eprintln!("no shared blocks on {}: nothing tested", t.path().display());
                return;
            }
        }
        let count = |beside: &[PathBuf]| {
            let o = Options {
                skip: &[],
                beside,
                min: 1,
                threads: 2,
                apply: None,
                log: None,
                memory: None,
                since: None,
                halt: None,
                in_use: None, sign: None,
            };
            run(&[at("a"), at("b")], o).unwrap().total()
        };
        assert!(count(&[]) >= 300_000, "the block map alone doesn't tell");
        assert_eq!(count(&[at("out")]), 0);
        std::fs::remove_file(at("out/b")).unwrap();
        assert!(count(&[at("out")]) >= 300_000, "now that place becomes free");
        assert!(at("out/a").exists() && at_disk(&at("out/a")) == at_disk(&at("a/1")));
    }

    #[test]
    fn the_next_run_reads_only_what_changed_and_a_wrong_memory_harms_nothing() {
        let t = tempfile::tempdir().unwrap();
        let (dir, at) = (t.path().join("files"), t.path().join("hashes"));
        let big = vec![7u8; 200_000];
        for (name, last) in [("a", 1), ("b", 1), ("c", 2)] {
            let mut bytes = big.clone();
            bytes.push(last);
            write(&dir.join(name), &bytes);
        }
        let go = |apply: Option<&Ask>, keep_rest| {
            let o = Options {
                skip: &[],
                beside: &[],
                min: 1,
                threads: 2,
                apply,
                log: None,
                memory: Some((&at, keep_rest)),
                since: None,
                halt: None,
                in_use: None, sign: None,
            };
            run(&[dir.clone()], o).unwrap()
        };
        let first = go(None, false);
        assert!(first.read >= 3 * 200_001, "{first:?}");
        assert!(first.total() > 0);
        let second = go(None, false);
        assert_eq!((second.read, second.total()), (0, first.total()));

        // Files that share their blocks are one place, read through the same file every time,
        // whichever thread sees it first (each takes 64 files at a time).
        for i in 0..300 {
            let (from, to) = (dir.join("c"), dir.join(format!("c{i}")));
            write(&to, &std::fs::read(&from).unwrap());
            let (from, to) = (File::open(from).unwrap(), File::open(to).unwrap());
            share(&from, &to, 200_001).unwrap();
        }
        go(None, false);
        for _ in 0..10 {
            assert_eq!(go(None, false).read, 0);
        }
        for i in 0..300 {
            std::fs::remove_file(dir.join(format!("c{i}"))).unwrap();
        }

        let mut other = big.clone();
        other.push(3);
        write(&dir.join("b"), &other);
        let third = go(None, false);
        assert_eq!((third.read, third.total()), (HEAD as u64 + 200_001, 0));

        // Every remembered hash made the same: the kernel sees that the files differ.
        let mut bytes = std::fs::read(&at).unwrap();
        assert_eq!(bytes.len() % Memory::RECORD, 0);
        for r in bytes.chunks_exact_mut(Memory::RECORD) {
            r[25..].fill(9);
        }
        std::fs::write(&at, &bytes).unwrap();
        let wrong = go(Some(&|_| None), false);
        assert_eq!(wrong.read, 0);
        for (name, last) in [("a", 1), ("b", 3), ("c", 2)] {
            let is = std::fs::read(dir.join(name)).unwrap();
            assert!(is.len() == 200_001 && is[200_000] == last, "{name}");
        }

        // Cut short: an empty memory. And a run over other files drops the rest or keeps it.
        std::fs::write(&at, &bytes[1..]).unwrap();
        assert!(go(None, false).read > 0);
        let len = || std::fs::metadata(&at).unwrap().len();
        let all = len();
        std::fs::remove_file(dir.join("c")).unwrap();
        std::fs::remove_file(dir.join("b")).unwrap();
        go(None, true);
        assert_eq!(len(), all);
        go(None, false);
        assert_eq!(len(), 0);
    }

    #[test]
    fn a_later_round_takes_only_groups_with_a_new_file() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let changed = |n: &str| at(n).metadata().map(|m| m.ctime() * 1_000_000_000 + m.ctime_nsec()).unwrap();
        // Two old pairs of one size, told apart only by reading them; then a third copy of one.
        for (n, b) in [("a1", 1u8), ("a2", 1), ("b1", 2), ("b2", 2)] {
            write(&at(n), &vec![b; 50_000]);
        }
        let last = ["a1", "a2", "b1", "b2"].map(changed).into_iter().max().unwrap();
        let round = |since| {
            let mut log = vec![];
            let o = Options { skip: &[], beside: &[], min: 1, threads: 1, apply: None, log: Some(&mut log), memory: None, since: Some(since), halt: None, in_use: None, sign: None, };
            let r = run(&[t.path().to_owned()], o).unwrap();
            (r.read, String::from_utf8(log).unwrap())
        };
        assert_eq!(round(last + 1), (0, String::new()), "nothing new, nothing read");
        while changed("a1") <= last {
            write(&at("a1"), &vec![1; 50_000]);
        }
        let (_, log) = round(last + 1);
        assert!(log.lines().count() == 1 && log.contains("/a1") && log.contains("/a2"), "{log}");
        assert_eq!(round(0).1.lines().count(), 2);

        // A new copy that carries an old date, as cp -p and rsync leave it, is new all the same.
        let last = ["a1", "a2", "b1", "b2"].map(changed).into_iter().max().unwrap();
        while std::fs::metadata(at("b3")).is_err() || changed("b3") <= last {
            write(&at("b3"), &vec![2; 50_000]);
            File::open(at("b3")).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000)).unwrap();
        }
        let (_, log) = round(last + 1);
        assert!(log.lines().count() == 1 && log.contains("/b3"), "{log}");

        // Sharing leaves ctime alone, so a round does not make its own files new, and the next one
        // can start where this one began: nothing written meanwhile is missed.
        let before = ["a1", "a2", "b1", "b2", "b3"].map(changed);
        let o = Options { skip: &[], beside: &[], min: 1, threads: 1, apply: Some(&|_| None), log: None, memory: None, since: None, halt: None, in_use: None, sign: None, };
        let r = run(&[t.path().to_owned()], o).unwrap();
        if r.shared == 0 {
            eprintln!("no shared blocks on {}: ctime after sharing not tested", t.path().display());
            return;
        }
        assert_eq!(["a1", "a2", "b1", "b2", "b3"].map(changed), before);
    }

    #[test]
    fn a_file_of_several_ranges_is_shared_whole_up_to_the_first_difference() {
        let t = tempfile::tempdir().unwrap();
        let (a, b, c) = (t.path().join("a"), t.path().join("b"), t.path().join("c"));
        let bytes: Vec<u8> = (0..3 * RANGE as u32 / 4 + 100)
            .flat_map(u32::to_le_bytes)
            .collect();
        let mut other = bytes.clone();
        other[2 * RANGE as usize + 9000] ^= 1;
        for (p, b) in [(&a, &bytes), (&b, &bytes), (&c, &other)] {
            write(p, b);
        }
        let to = |p: &Path| {
            share(
                &File::open(&a).unwrap(),
                &File::open(p).unwrap(),
                bytes.len() as u64,
            )
        };
        let Ok(n) = to(&b) else {
            return; // this file system does not share blocks
        };
        assert_eq!((n, at_disk(&b)), (bytes.len() as u64, at_disk(&a)));
        assert_eq!(to(&c).unwrap(), 2 * RANGE);
        assert!(std::fs::read(&c).unwrap() == other);
    }

    #[test]
    fn a_file_that_differs_is_left_alone() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a"), t.path().join("b"));
        write(&a, &[1; 50_000]);
        write(&b, &[2; 50_000]);
        if let Ok(n) = share(&File::open(&a).unwrap(), &File::open(&b).unwrap(), 50_000) {
            assert_eq!(n, 0);
        }
        assert_eq!(std::fs::read(&b).unwrap(), [2; 50_000]);
    }

    #[test]
    fn the_same_blocks_at_other_places_are_another_file() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a"), t.path().join("b"));
        const BLOCK: u64 = 4096;
        for (p, at) in [(&a, 0), (&b, BLOCK)] {
            use std::os::unix::fs::FileExt;
            let f = File::create(p).unwrap();
            f.set_len(3 * BLOCK).unwrap();
            f.write_all_at(&[7; BLOCK as usize], at).unwrap();
            f.sync_all().unwrap();
        }
        let first = |p: &Path| at_disk(p).first().map(|e| e.0);
        assert_eq!((first(&a), first(&b)), (Some(0), Some(BLOCK)));
    }

    #[test]
    fn a_copy_stays_on_blocks_that_somebody_outside_uses_too() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        for (n, bytes) in [
            ("store/x", [1u8; 65_536]),
            ("a/x", [1; 65_536]),
            ("a/link-y", [1; 65_536]),
        ] {
            write(&at(n), &bytes);
        }
        std::fs::create_dir(at("b")).unwrap();
        if !crate::cell_cache::clone_file(&File::open(at("store/x")).unwrap(), &at("b/x")).unwrap()
        {
            return; // this file system does not share blocks
        }
        let store = at_disk(&at("store/x"));
        // Two files of ours have a place of their own together, and still go to the store's.
        std::fs::remove_file(at("a/link-y")).unwrap();
        assert!(
            crate::cell_cache::clone_file(&File::open(at("a/x")).unwrap(), &at("a/link-y"))
                .unwrap()
        );
        let options = |apply| Options {
            skip: &[],
            beside: &[],
            min: 1,
            threads: 2,
            memory: None,
            since: None,
            halt: None,
            in_use: None,
            sign: None,
            apply,
            log: None,
        };
        let roots = [at("a"), at("b")];
        let plan = run(&roots, options(None)).unwrap();
        assert_eq!((plan.total(), plan.classes[1].to_share), (65_536, 2));
        run(&roots, options(Some(&|_| None))).unwrap();
        for n in ["a/x", "a/link-y", "b/x", "store/x"] {
            assert_eq!(at_disk(&at(n)), store, "{n}");
        }
        // Ours lies with one outsider, its twin with another: moving it frees nothing.
        write(&at("other/z"), &[1; 65_536]);
        std::fs::remove_file(at("a/link-y")).unwrap();
        std::fs::remove_file(at("a/x")).unwrap();
        assert!(
            crate::cell_cache::clone_file(&File::open(at("other/z")).unwrap(), &at("a/x")).unwrap()
        );
        assert_eq!(run(&roots, options(None)).unwrap().total(), 0);
    }

    #[test]
    fn a_block_is_counted_once() {
        let mut b = Blocks::default();
        let adds: [(Extents, u64); 6] = [
            (vec![(0, 10)], 10),
            (vec![(100, 10)], 10),
            (vec![(100, 5), (0, 5)], 0),
            (vec![(5, 100)], 90),
            (vec![(0, 200)], 90),
            (vec![(300, 1), (400, 1), (250, 200)], 200),
        ];
        for (new, fresh) in adds {
            assert_eq!(b.add(&new), fresh, "{new:?}");
        }
    }
}
