//! Stable command identities and peak-memory observations that age out.
//!
//! The profile filename is derived only from a validated hexadecimal key. The
//! lock and temporary directories use that same key as their only filename.

use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const FNV_OFFSET_A: u64 = 0xcbf29ce484222325;
const FNV_OFFSET_B: u64 = 0x84222325cbf29ce4;
const FNV_PRIME: u64 = 0x100000001b3;

/// Build a deterministic profile key for a command.
///
/// The complete argument vector is retained, so target triples, flags,
/// compiler inputs and outputs remain part of the identity. Repository roots
/// and the canonical `/tmp/vibeos` root are normalized to a common token so
/// equivalent invocations can share history across worktrees.
///
/// The repository is `VIBEOS_JOB_REPO`, else the worktree holding the cwd: lint tickets
/// (check, check-tooling) never set the variable, so every worktree learned its own copy of
/// each command. And a per-run temporary is not part of what a command IS: pytest's
/// `--basetemp /tmp/pytest-tooling-<random>/run` made every check-tooling ticket a key never
/// seen before, so no pytest profile ever matched (2026-12-08: 225,107 profiles on disk, and
/// 51 of 53 queued lint tickets reserving exactly the 6 GiB default).
pub fn identity(kind: &str, args: &[std::ffi::OsString]) -> String {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let repo = env::var_os("VIBEOS_JOB_REPO")
        .filter(|r| !r.is_empty())
        .map(PathBuf::from)
        .or_else(|| worktree_of(&cwd));
    let normalized_cwd = normalize_path(&cwd.to_string_lossy(), repo.as_deref());

    let mut a = FNV_OFFSET_A;
    let mut b = FNV_OFFSET_B;
    // An edge's profile holds compile peaks only (telemetry::edge_records). Profiles written
    // before its workers were measured hold cargo + the sccache client (0.26 GiB where a
    // compile is 1-2 GiB), so edges start over under a key of their own.
    let kind = if kind == "edge" { "edge+workers" } else { kind };
    feed(&mut a, &mut b, kind.as_bytes());
    feed(&mut a, &mut b, normalized_cwd.as_bytes());
    let mut temp_value = false;
    for arg in args {
        let arg = arg.to_string_lossy();
        let normalized = if std::mem::take(&mut temp_value) {
            "$TMP".to_owned()
        } else if let Some(flag) = PER_RUN_TEMP.iter().find(|f| arg.as_ref() == **f) {
            temp_value = true;
            (*flag).to_owned()
        } else if let Some(flag) = PER_RUN_TEMP
            .iter()
            .find(|f| arg.strip_prefix(**f).is_some_and(|v| v.starts_with('=')))
        {
            format!("{flag}=$TMP")
        } else {
            normalize_path(&arg, repo.as_deref())
        };
        feed(&mut a, &mut b, normalized.as_bytes());
    }
    format!("{a:016x}{b:016x}")
}

/// Flags whose value is a fresh temporary each run, so never part of a command's identity.
const PER_RUN_TEMP: &[&str] = &["--basetemp"];

/// The nearest ancestor of `dir` holding `.git` (a directory, or a worktree's file).
fn worktree_of(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

fn feed(a: &mut u64, b: &mut u64, bytes: &[u8]) {
    let len = (bytes.len() as u64).to_le_bytes();
    for byte in len.iter().chain(bytes) {
        *a ^= u64::from(*byte);
        *a = a.wrapping_mul(FNV_PRIME);
        *b ^= u64::from(*byte);
        *b = b.wrapping_mul(FNV_PRIME);
    }
}

fn normalize_path(value: &str, repo: Option<&Path>) -> String {
    let mut out = value.to_owned();
    if let Some(repo) = repo {
        let repo = repo.to_string_lossy();
        if !repo.is_empty() {
            out = replace_prefix_occurrences(&out, &repo, "$REPO");
        }
    }
    replace_prefix_occurrences(&out, "/tmp/vibeos", "$REPO")
}

fn replace_prefix_occurrences(value: &str, prefix: &str, replacement: &str) -> String {
    if prefix.is_empty() {
        return value.to_owned();
    }
    let mut result = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(index) = rest.find(prefix) {
        let end = index + prefix.len();
        let boundary = rest[end..]
            .chars()
            .next()
            .is_none_or(|c| c == '/' || c == '\\' || c == ':' || c == '=');
        result.push_str(&rest[..index]);
        if boundary {
            result.push_str(replacement);
        } else {
            result.push_str(prefix);
        }
        rest = &rest[end..];
    }
    result.push_str(rest);
    result
}

fn validate_key(key: &str) -> io::Result<()> {
    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "profile key must be 32 hexadecimal characters",
        ));
    }
    Ok(())
}

fn lock_for(root: &Path, key: &str) -> io::Result<File> {
    validate_key(key)?;
    fs::create_dir_all(root.join(".locks"))?;
    let file = super::open(&root.join(".locks").join(key))?;
    super::lock(&file, false)?;
    Ok(file)
}

fn parse_peak(text: &str) -> io::Result<usize> {
    let value = text.strip_suffix('\n').unwrap_or(text);
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "corrupt memory profile value",
        ));
    }
    let peak = value
        .parse::<usize>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "corrupt memory profile value"))?;
    if peak == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "corrupt zero memory profile value",
        ));
    }
    Ok(peak)
}

fn read_peak(path: &Path) -> io::Result<Option<usize>> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    parse_peak(&text).map(Some)
}

/// Read a recorded peak in KiB. Invalid on-disk values are reported as errors.
/// A key's current profile and its run window, oldest first. Reads only.
pub fn show(root: &Path, key: &str) -> io::Result<(Option<usize>, Vec<usize>)> {
    validate_key(key)?;
    if !root.exists() {
        return Ok((None, Vec::new()));
    }
    let _lock = lock_for(root, key)?;
    Ok((
        read_peak(&root.join(key))?,
        read_history(&history_path(root, key))?,
    ))
}

/// Delete a key's profile and history, under the key's lock, returning what was there. The
/// next run of that command reserves its kind's floor and learns its peak afresh. This is
/// the sanctioned correction for a profile learned from bad measurements (the pre-f81f4559dfc
/// vfork double count left full-lint windows holding peaks of twice the real RSS): delete
/// only, never a hand-written value.
pub fn forget(root: &Path, key: &str) -> io::Result<(Option<usize>, Vec<usize>)> {
    validate_key(key)?;
    if !root.exists() {
        return Ok((None, Vec::new()));
    }
    let _lock = lock_for(root, key)?;
    let had = (
        read_peak(&root.join(key))?,
        read_history(&history_path(root, key))?,
    );
    for path in [
        root.join(key),
        history_path(root, key),
        tool_path(root, key),
        wide_path(root, key),
        durations_path(root, key),
    ] {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(had)
}

pub fn load_peak(root: &Path, key: &str) -> io::Result<Option<usize>> {
    validate_key(key)?;
    if !root.exists() {
        return Ok(None);
    }
    let _lock = lock_for(root, key)?;
    Ok(read_peak(&root.join(key))?.max(wide_peak(root, key, super::now())?))
}

/// How many recent runs the estimate covers: a peak not seen again in this many runs ages out.
pub const WINDOW: usize = 5;

/// The profile a run's peak leads to: the largest of the last WINDOW peaks, but never more
/// than `max_step_down` below the previous profile. So a one-off spike (a cold cache's first
/// run: 31.7 GiB, then 7.0 GiB warm, 2026-12-08) ages out instead of reserving forever, and
/// a run that repeats the old profile is under-reserved by at most `max_step_down` — the
/// host's memory headroom, which exists to absorb exactly that.
pub fn next_profile(previous: Option<usize>, window: &[usize], max_step_down: usize) -> usize {
    let target = window.iter().copied().max().unwrap_or(0);
    match previous {
        Some(old) if old > target => target.max(old.saturating_sub(max_step_down)),
        _ => target,
    }
}

fn history_path(root: &Path, key: &str) -> PathBuf {
    root.join(".history").join(key)
}

/// Peaks of a command that runs at different widths, one per line: `peak_kib width ms later`.
/// Beside the profile, not in it: older brokers read and lower that file by their own rule.
fn wide_path(root: &Path, key: &str) -> PathBuf {
    root.join(".wide").join(key)
}

/// One run's peak, the most slots it held, when, and how many runs since could have shown it
/// again.
struct WidePeak {
    peak: usize,
    width: usize,
    at_ms: u64,
    later: usize,
}

/// The peaks that still count at `now_ms`. A damaged line is forgotten, as in the history.
fn read_wide(root: &Path, key: &str, now_ms: u64) -> io::Result<Vec<WidePeak>> {
    let text = match fs::read_to_string(wide_path(root, key)) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let line = |l: &str| -> Option<WidePeak> {
        let n: Vec<u64> = l
            .split(' ')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let [peak, width, at_ms, later] = n[..] else {
            return None;
        };
        Some(WidePeak {
            peak: peak as usize,
            width: width as usize,
            at_ms,
            later: later as usize,
        })
    };
    let recent = |w: &WidePeak| now_ms.saturating_sub(w.at_ms) <= MAX_AGE.as_millis() as u64;
    Ok(text.lines().filter_map(line).filter(recent).collect())
}

fn wide_peak(root: &Path, key: &str, now_ms: u64) -> io::Result<Option<usize>> {
    Ok(read_wide(root, key, now_ms)?.iter().map(|w| w.peak).max())
}

/// Record the peak of a run that started on `from` slots and ended on `to`. Call it before
/// `record_peak`, which then keeps the profile at or above it.
///
/// A peak ages out after WINDOW runs that started at least as wide as it was, or after MAX_AGE:
/// a narrow run says nothing about a wide one. Five narrow runs of test_scanner_controls once
/// left 1,378 MiB reserved for an 8-wide run that used 5,235 (2026-12-22). A run that grew
/// ages out only what its first width could have shown: it may have widened for a moment.
pub fn record_wide(
    root: &Path,
    key: &str,
    peak: usize,
    (from, to): (usize, usize),
    now_ms: u64,
) -> io::Result<()> {
    validate_key(key)?;
    fs::create_dir_all(root.join(".wide"))?;
    let _lock = lock_for(root, key)?;
    let mut kept = read_wide(root, key, now_ms)?;
    for w in kept.iter_mut().filter(|w| from >= w.width) {
        w.later += 1;
    }
    // One that the new peak covers, in size and in width, can never decide anything again.
    kept.retain(|w| w.later < WINDOW && !(peak >= w.peak && to >= w.width));
    kept.push(WidePeak {
        peak,
        width: to,
        at_ms: now_ms,
        later: 0,
    });
    let text: String = kept
        .iter()
        .map(|w| format!("{} {} {} {}\n", w.peak, w.width, w.at_ms, w.later))
        .collect();
    replace(root, key, &wide_path(root, key), &text)
}

fn tool_path(root: &Path, key: &str) -> PathBuf {
    root.join(".tool").join(key)
}

fn durations_path(root: &Path, key: &str) -> PathBuf {
    root.join(".durations").join(key)
}

/// Runs of a command kept to judge whether it is short (`is_short`).
pub const DURATION_WINDOW: usize = 20;
/// Fewer runs than this and a command is not known to be short: a new kind of job cannot
/// jump the queue on no evidence.
pub const SHORT_MIN_SAMPLES: usize = 5;
/// A command whose p90 run is at most this is short.
pub const SHORT_P90_MS: u64 = 30_000;

/// Record one run's wall time in ms, keeping the last `DURATION_WINDOW`.
pub fn record_duration(root: &Path, key: &str, elapsed_ms: u64) -> io::Result<()> {
    validate_key(key)?;
    fs::create_dir_all(root.join(".durations"))?;
    let _lock = lock_for(root, key)?;
    let path = durations_path(root, key);
    // A zero-ms run is a real (instant) run: read_history drops zeros, so store at least 1.
    let mut window = read_history(&path)?;
    window.push(usize::try_from(elapsed_ms.max(1)).unwrap_or(usize::MAX));
    let excess = window.len().saturating_sub(DURATION_WINDOW);
    window.drain(..excess);
    let line: Vec<String> = window.iter().map(usize::to_string).collect();
    replace(root, key, &path, &format!("{}\n", line.join(" ")))
}

/// The p90 of `key`'s recorded run times, once it has `SHORT_MIN_SAMPLES`.
pub fn duration_p90(root: &Path, key: &str) -> Option<u64> {
    validate_key(key).ok()?;
    let mut window = read_history(&durations_path(root, key)).ok()?;
    if window.len() < SHORT_MIN_SAMPLES {
        return None;
    }
    window.sort_unstable();
    let at = (window.len() * 9).div_ceil(10) - 1;
    Some(window[at] as u64)
}

/// Whether `key` is a short job: learned, with a p90 run of at most `SHORT_P90_MS`. Unknown
/// is long.
pub fn is_short(root: &Path, key: &str) -> bool {
    duration_p90(root, key).is_some_and(|p| p <= SHORT_P90_MS)
}

/// Which build of the program a run used: dev, inode, size and mtime of `args[0]`
/// (resolved through PATH). Cheap, no hashing: this runs on admission.
///
/// A rebuild of an UNCHANGED binary still changes mtime, so this reads "changed" more often
/// than the tool really changed. That is fine, because it is consulted only for an oversize
/// head about to drain the fleet (main.rs reestimate). Don't "fix" it by hashing the binary
/// on this hot path.
pub fn tool_identity(args: &[std::ffi::OsString]) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let first = Path::new(args.first()?);
    let path = if first.components().count() > 1 {
        first.to_path_buf()
    } else {
        env::split_paths(&env::var_os("PATH")?)
            .map(|d| d.join(first))
            .find(|p| p.is_file())?
    };
    let m = fs::metadata(path).ok()?;
    Some(format!(
        "{}:{}:{}:{}.{}",
        m.dev(),
        m.ino(),
        m.size(),
        m.mtime(),
        m.mtime_nsec()
    ))
}

/// Remember which build of the tool wrote `key`'s latest reading.
pub fn record_tool(root: &Path, key: &str, args: &[std::ffi::OsString]) -> io::Result<()> {
    validate_key(key)?;
    let Some(id) = tool_identity(args) else {
        return Ok(());
    };
    let _lock = lock_for(root, key)?;
    fs::create_dir_all(root.join(".tool"))?;
    fs::write(tool_path(root, key), id)
}

/// Whether `key`'s profile was learned from a different build of the tool than `args`
/// would run now. Unknown on either side is "not changed": only a positive difference
/// may discount a learned profile.
pub fn tool_changed(root: &Path, key: &str, args: &[std::ffi::OsString]) -> bool {
    if validate_key(key).is_err() {
        return false;
    }
    match (
        fs::read_to_string(tool_path(root, key)),
        tool_identity(args),
    ) {
        (Ok(recorded), Some(now)) => recorded != now,
        _ => false,
    }
}

fn read_history(path: &Path) -> io::Result<Vec<usize>> {
    match fs::read_to_string(path) {
        // A damaged history only forgets the window; the profile itself still guards.
        Ok(text) => Ok(text
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .filter(|&v| v > 0)
            .collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// Write `text` to `target` through a same-filesystem temporary. The per-key lock makes a
/// fixed hex filename safe and lets a later writer recover from one that died mid-write.
fn replace(root: &Path, key: &str, target: &Path, text: &str) -> io::Result<()> {
    let temp_dir = root.join(".tmp");
    fs::create_dir_all(&temp_dir)?;
    let temp = temp_dir.join(key);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temp)?;
    file.write_all(text.as_bytes())?;
    fs::rename(&temp, target)
}

/// Record a run's peak in KiB (`next_profile`). The profile file stays ONE number, the
/// format every older broker reads; the window lives beside it in `.history/<key>`. An older
/// broker sharing the directory still only ever raises the number, which is safe.
/// Returns the profile before and after this run, so the run's record can say what it did.
pub fn record_peak(
    root: &Path,
    key: &str,
    peak_kib: usize,
    max_step_down: usize,
) -> io::Result<(Option<usize>, usize)> {
    validate_key(key)?;
    if peak_kib == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "peak memory must be positive",
        ));
    }
    fs::create_dir_all(root.join(".history"))?;
    let _lock = lock_for(root, key)?;
    let target = root.join(key);
    let history = history_path(root, key);
    let mut window = read_history(&history)?;
    window.push(peak_kib);
    let excess = window.len().saturating_sub(WINDOW);
    window.drain(..excess);
    let previous = read_peak(&target)?;
    let mut counted = window.clone();
    counted.extend(wide_peak(root, key, super::now())?);
    let next = next_profile(previous, &counted, max_step_down);
    let line: Vec<String> = window.iter().map(usize::to_string).collect();
    replace(root, key, &history, &format!("{}\n", line.join(" ")))?;
    if previous != Some(next) {
        replace(root, key, &target, &format!("{next}\n"))?;
    }
    Ok((previous, next))
}

/// A profile untouched this long is gone: its command changed or stopped running. The
/// history file is rewritten on every recorded run, so its mtime is the key's last use.
pub const MAX_AGE: std::time::Duration = std::time::Duration::from_secs(7 * 24 * 3600);

/// Delete every profile (with its history and lock) last used before `max_age` ago; returns
/// how many. Each key is re-checked under its own lock, so a run recording it meanwhile wins.
pub fn prune(root: &Path, max_age: std::time::Duration) -> io::Result<usize> {
    let stale = |key: &str| -> bool {
        let used = fs::metadata(history_path(root, key))
            .or_else(|_| fs::metadata(root.join(key)))
            .and_then(|m| m.modified());
        used.is_ok_and(|t| t.elapsed().is_ok_and(|age| age > max_age))
    };
    let mut removed = 0;
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let name = entry?.file_name();
        let Some(key) = name.to_str() else { continue };
        if validate_key(key).is_err() || !stale(key) {
            continue;
        }
        let _lock = lock_for(root, key)?;
        if !stale(key) {
            continue;
        }
        for path in [
            root.join(key),
            history_path(root, key),
            tool_path(root, key),
            wide_path(root, key),
            durations_path(root, key),
            root.join(".locks").join(key),
        ] {
            match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        removed += 1;
    }
    Ok(removed)
}

/// Run `prune` on about one recorded run in 256 (the keys are uniform hashes), so the scan
/// costs nothing per job and the directory cannot grow without bound again.
pub fn maybe_prune(root: &Path, key: &str) {
    if key.starts_with("00") {
        let _ = prune(root, MAX_AGE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            // A counter, not just the clock: parallel test threads can read the same instant.
            static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = env::temp_dir().join(format!(
                "memory-profile-{}-{unique}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_command_is_short_only_once_learned_and_judged_by_its_p90() {
        let f = Fixture::new();
        let key = "ab".repeat(16);
        assert!(!is_short(&f.0, &key), "no history: long");
        for _ in 0..SHORT_MIN_SAMPLES - 1 {
            record_duration(&f.0, &key, 2_000).unwrap();
        }
        assert!(!is_short(&f.0, &key), "too few runs: long");
        record_duration(&f.0, &key, 0).unwrap(); // an instant run still counts
        assert!(is_short(&f.0, &key));
        assert_eq!(duration_p90(&f.0, &key), Some(2_000));
        // Two slow runs in ten put the p90 over the line.
        for ms in [1_000, 1_000, 1_000, 90_000, 90_000] {
            record_duration(&f.0, &key, ms).unwrap();
        }
        assert_eq!(duration_p90(&f.0, &key), Some(90_000));
        assert!(!is_short(&f.0, &key));
        // The window forgets: twenty quick runs make it short again.
        for _ in 0..DURATION_WINDOW {
            record_duration(&f.0, &key, 500).unwrap();
        }
        assert!(is_short(&f.0, &key));
        forget(&f.0, &key).unwrap();
        assert!(!is_short(&f.0, &key), "forget drops the durations too");
    }

    #[test]
    fn profile_rises_at_once_and_keyed_by_hex_name() {
        let fixture = Fixture::new();
        let key = "0123456789abcdef0123456789abcdef";
        assert_eq!(load_peak(&fixture.0, key).unwrap(), None);
        record_peak(&fixture.0, key, 1024, 0).unwrap();
        record_peak(&fixture.0, key, 768, 0).unwrap();
        assert_eq!(
            load_peak(&fixture.0, key).unwrap(),
            Some(1024),
            "no headroom: no decay"
        );
        record_peak(&fixture.0, key, 2048, 0).unwrap();
        assert_eq!(load_peak(&fixture.0, key).unwrap(), Some(2048));
        assert!(fixture.0.join(key).is_file());
    }

    #[test]
    fn a_one_off_spike_leaves_the_window_then_decays_no_faster_than_the_headroom() {
        // Tonight's shape in GiB: a 31.7 cold run, then warm runs at 7, headroom 6.
        let fixture = Fixture::new();
        let key = "fedcba9876543210fedcba9876543210";
        record_peak(&fixture.0, key, 317, 60).unwrap();
        let mut seen = vec![load_peak(&fixture.0, key).unwrap().unwrap()];
        for _ in 0..WINDOW + 3 {
            record_peak(&fixture.0, key, 70, 60).unwrap();
            seen.push(load_peak(&fixture.0, key).unwrap().unwrap());
        }
        // Held while the spike is in the window, then down by at most the headroom per run.
        assert_eq!(seen, [317, 317, 317, 317, 317, 257, 197, 137, 77]);
        record_peak(&fixture.0, key, 70, 60).unwrap();
        assert_eq!(load_peak(&fixture.0, key).unwrap(), Some(70));
        // The file stays the one number older brokers parse.
        assert_eq!(fs::read_to_string(fixture.0.join(key)).unwrap(), "70\n");
        // A spike that recurs inside the window keeps the profile up.
        record_peak(&fixture.0, key, 300, 60).unwrap();
        for _ in 0..WINDOW - 1 {
            record_peak(&fixture.0, key, 70, 60).unwrap();
        }
        assert_eq!(load_peak(&fixture.0, key).unwrap(), Some(300));
    }

    #[test]
    fn a_legacy_profile_with_no_history_decays_from_its_value() {
        let fixture = Fixture::new();
        let key = "00112233445566778899aabbccddeeff";
        fs::write(fixture.0.join(key), "317\n").unwrap();
        record_peak(&fixture.0, key, 70, 60).unwrap();
        assert_eq!(load_peak(&fixture.0, key).unwrap(), Some(257));
    }

    #[test]
    fn forget_deletes_profile_and_window_and_show_only_reads() {
        let fixture = Fixture::new();
        let key = "0123456789abcdef0123456789abcdef";
        const GIB: usize = 1 << 20;
        for peak in [9 * GIB, 18 * GIB, 9 * GIB] {
            record_peak(&fixture.0, key, peak, 0).unwrap();
        }
        let shown = show(&fixture.0, key).unwrap();
        assert_eq!(shown, (Some(18 * GIB), vec![9 * GIB, 18 * GIB, 9 * GIB]));
        assert_eq!(
            show(&fixture.0, key).unwrap(),
            shown,
            "show must not change anything"
        );
        assert_eq!(forget(&fixture.0, key).unwrap(), shown);
        assert_eq!(load_peak(&fixture.0, key).unwrap(), None);
        assert!(!history_path(&fixture.0, key).exists());
        // The next run learns afresh: its peak is the whole window.
        record_peak(&fixture.0, key, 9 * GIB, 0).unwrap();
        assert_eq!(load_peak(&fixture.0, key).unwrap(), Some(9 * GIB));
        forget(&fixture.0, key).unwrap();
        assert_eq!(
            forget(&fixture.0, key).unwrap(),
            (None, Vec::new()),
            "idempotent"
        );
        assert_eq!(
            forget(&fixture.0, "../escape").unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    #[test]
    fn corrupt_profiles_and_keys_are_rejected() {
        let fixture = Fixture::new();
        let key = "abcdef0123456789abcdef0123456789";
        fs::write(fixture.0.join(key), "2 GiB\n").unwrap();
        assert_eq!(
            load_peak(&fixture.0, key).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            load_peak(&fixture.0, "../escape").unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            record_peak(&fixture.0, key, 0, 0).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn command_identity_separates_kind_target_and_options() {
        let base = vec![
            "rustc".into(),
            "--crate-name".into(),
            "fixture".into(),
            "--target".into(),
            "aarch64-pc-windows-gnu".into(),
            "src/lib.rs".into(),
            "-o".into(),
            "target/libfixture.rlib".into(),
        ];
        let first = identity("compile", &base);
        assert_eq!(first, identity("compile", &base));
        assert_ne!(first, identity("link", &base));

        let mut other_target = base.clone();
        other_target[4] = "x86_64-pc-windows-gnu".into();
        assert_ne!(first, identity("compile", &other_target));

        let mut other_option = base.clone();
        other_option.push("-Copt-level=2".into());
        assert_ne!(first, identity("compile", &other_option));
    }

    #[test]
    fn repository_and_canonical_prefixes_share_normalized_spelling() {
        let repo = Path::new("/worktree/agent-17");
        assert_eq!(
            normalize_path("/worktree/agent-17/sdk/lib.rs", Some(repo)),
            "$REPO/sdk/lib.rs"
        );
        assert_eq!(
            normalize_path("/tmp/vibeos/sdk/lib.rs", Some(repo)),
            "$REPO/sdk/lib.rs"
        );
        assert_eq!(
            normalize_path("/worktree/agent-170/sdk/lib.rs", Some(repo)),
            "/worktree/agent-170/sdk/lib.rs"
        );
    }

    #[test]
    fn a_per_run_temporary_is_not_part_of_the_identity() {
        let id = |v: &[&str]| {
            identity(
                "lint",
                &v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>(),
            )
        };
        let a = id(&[
            "python",
            "-m",
            "pytest",
            "tools/test_a.py",
            "--basetemp",
            "/tmp/pytest-tooling-CHsiV5/run",
        ]);
        let b = id(&[
            "python",
            "-m",
            "pytest",
            "tools/test_a.py",
            "--basetemp",
            "/tmp/pytest-tooling-Q2x9Zk/run",
        ]);
        assert_eq!(a, b);
        let c = id(&[
            "python",
            "-m",
            "pytest",
            "tools/test_a.py",
            "--basetemp=/tmp/pytest-tooling-CHsiV5/run",
        ]);
        let d = id(&[
            "python",
            "-m",
            "pytest",
            "tools/test_a.py",
            "--basetemp=/tmp/x/run",
        ]);
        assert_eq!(c, d);
        // What the command runs still distinguishes it.
        assert_ne!(
            a,
            id(&[
                "python",
                "-m",
                "pytest",
                "tools/test_b.py",
                "--basetemp",
                "/tmp/y/run"
            ])
        );
        // A value is only skipped right after the flag.
        assert_ne!(id(&["x", "--basetemp"]), id(&["x", "--basetemp", "y"]));
    }

    #[test]
    fn the_worktree_is_found_from_any_directory_inside_it() {
        let fixture = Fixture::new();
        let top = fixture.0.join("wt");
        fs::create_dir_all(top.join("tools/sub")).unwrap();
        assert_eq!(
            worktree_of(&top.join("tools/sub")).filter(|p| p.starts_with(&fixture.0)),
            None
        );
        fs::write(top.join(".git"), "gitdir: elsewhere\n").unwrap(); // a worktree's .git file
        assert_eq!(worktree_of(&top.join("tools/sub")), Some(top.clone()));
        assert_eq!(
            normalize_path(&top.join("tools/x.py").to_string_lossy(), Some(&top)),
            "$REPO/tools/x.py"
        );
    }

    const KEY: &str = "0123456789abcdef0123456789abcdef";
    /// A run as telemetry records it.
    fn run(root: &Path, peak: usize, from: usize, to: usize) -> usize {
        record_wide(root, KEY, peak, (from, to), crate::now()).unwrap();
        record_peak(root, KEY, peak, 60).unwrap();
        load_peak(root, KEY).unwrap().unwrap()
    }

    #[test]
    fn a_narrow_run_raises_a_wide_peak_but_never_ages_it_out() {
        let f = Fixture::new();
        assert_eq!(run(&f.0, 5000, 8, 8), 5000);
        for _ in 0..20 {
            assert_eq!(run(&f.0, 1000, 1, 1), 5000);
            assert_eq!(
                run(&f.0, 1100, 7, 7),
                5000,
                "nearly as wide is still narrower"
            );
            assert_eq!(
                run(&f.0, 1200, 1, 8),
                5000,
                "one that grew was wide for a moment"
            );
        }
        assert_eq!(run(&f.0, 6000, 1, 1), 6000);
        // Any five runs age out the narrow record; the wide one takes five as wide.
        for _ in 0..4 {
            assert!(run(&f.0, 900, 8, 8) >= 5000);
        }
        let after: Vec<usize> = (0..120).map(|_| run(&f.0, 900, 8, 8)).collect();
        assert!(
            after.windows(2).all(|w| w[0] - w[1] <= 60),
            "faster than the headroom: {after:?}"
        );
        assert_eq!(after.last(), Some(&900));
        let lines = fs::read_to_string(wide_path(&f.0, KEY))
            .unwrap()
            .lines()
            .count();
        assert!(lines <= WINDOW, "{lines}");
    }

    #[test]
    fn a_wide_peak_expires_after_a_week_without_a_wide_run() {
        let f = Fixture::new();
        let week = MAX_AGE.as_millis() as u64;
        record_wide(&f.0, KEY, 5000, (8, 8), crate::now() - week + 60_000).unwrap();
        assert_eq!(load_peak(&f.0, KEY).unwrap(), Some(5000));
        forget(&f.0, KEY).unwrap();
        assert!(!wide_path(&f.0, KEY).exists());
        record_wide(&f.0, KEY, 5000, (8, 8), crate::now() - week - 1000).unwrap();
        assert_eq!(load_peak(&f.0, KEY).unwrap(), None);
        assert_eq!(run(&f.0, 1000, 1, 1), 1000);
    }

    #[test]
    fn an_older_broker_reads_the_profile_and_cannot_lower_the_wide_peak() {
        let f = Fixture::new();
        run(&f.0, 5000, 8, 8);
        assert_eq!(run(&f.0, 1000, 1, 1), 5000);
        // One number, the wide peak in it: what an older broker reads and reserves by.
        assert_eq!(fs::read_to_string(f.0.join(KEY)).unwrap(), "5000\n");
        // It records narrow runs by its own rule, to the same two files.
        fs::write(f.0.join(KEY), "1000\n").unwrap();
        fs::write(history_path(&f.0, KEY), "1000 1000 1000 1000 1000\n").unwrap();
        assert_eq!(load_peak(&f.0, KEY).unwrap(), Some(5000));
        assert_eq!(run(&f.0, 1000, 1, 1), 5000);
        assert_eq!(
            fs::read_to_string(f.0.join(KEY)).unwrap(),
            "5000\n",
            "put right for it too"
        );
        fs::write(wide_path(&f.0, KEY), "5000 8 x 0\n7\n\n").unwrap();
        assert_eq!(
            load_peak(&f.0, KEY).unwrap(),
            Some(5000),
            "a damaged file leaves the profile"
        );
    }

    #[test]
    fn stale_profiles_are_pruned_and_recent_ones_kept() {
        let fixture = Fixture::new();
        let (old, new) = (
            "00112233445566778899aabbccddee00",
            "00112233445566778899aabbccddee01",
        );
        record_peak(&fixture.0, old, 100, 0).unwrap();
        record_peak(&fixture.0, new, 100, 0).unwrap();
        let ago = std::time::SystemTime::now() - MAX_AGE - std::time::Duration::from_secs(60);
        for p in [fixture.0.join(old), history_path(&fixture.0, old)] {
            File::options()
                .write(true)
                .open(p)
                .unwrap()
                .set_modified(ago)
                .unwrap();
        }
        assert_eq!(prune(&fixture.0, MAX_AGE).unwrap(), 1);
        assert!(!fixture.0.join(".locks").join(old).exists()); // before load_peak re-locks it
        assert!(!history_path(&fixture.0, old).exists());
        assert_eq!(load_peak(&fixture.0, old).unwrap(), None);
        assert_eq!(load_peak(&fixture.0, new).unwrap(), Some(100));
        // Non-key files in the directory are never touched.
        assert!(fixture.0.join(".history").is_dir());
    }
}
