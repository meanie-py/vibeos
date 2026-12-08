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
pub fn identity(kind: &str, args: &[std::ffi::OsString]) -> String {
    let repo = env::var_os("VIBEOS_JOB_REPO").map(PathBuf::from);
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let normalized_cwd = normalize_path(&cwd.to_string_lossy(), repo.as_deref());

    let mut a = FNV_OFFSET_A;
    let mut b = FNV_OFFSET_B;
    feed(&mut a, &mut b, kind.as_bytes());
    feed(&mut a, &mut b, normalized_cwd.as_bytes());
    for arg in args {
        let normalized = normalize_path(&arg.to_string_lossy(), repo.as_deref());
        feed(&mut a, &mut b, normalized.as_bytes());
    }
    format!("{a:016x}{b:016x}")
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
pub fn load_peak(root: &Path, key: &str) -> io::Result<Option<usize>> {
    validate_key(key)?;
    if !root.exists() {
        return Ok(None);
    }
    let _lock = lock_for(root, key)?;
    read_peak(&root.join(key))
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
pub fn record_peak(
    root: &Path,
    key: &str,
    peak_kib: usize,
    max_step_down: usize,
) -> io::Result<()> {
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
    let next = next_profile(previous, &window, max_step_down);
    let line: Vec<String> = window.iter().map(usize::to_string).collect();
    replace(root, key, &history, &format!("{}\n", line.join(" ")))?;
    if previous != Some(next) {
        replace(root, key, &target, &format!("{next}\n"))?;
    }
    Ok(())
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
}
