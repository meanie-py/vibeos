//! `vibeos-cli check` in the native front door: Python's `debugcmd.check` and the parts of
//! `lints.py` / `rustlints.py` it drives. The plan (`debugcmd::check_plan`) and every
//! verdict (`vibeos-lint --verdicts`) were already native; this hosts the rest: provisioning
//! the lint binary, the one shared source-rule run, stale-configure refresh, the strict
//! per-arch guards and baseline capture. Every source rule is native, so the shared run is a
//! single `vibeos-lint` process and needs no worker pool.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{Seek, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::cli_run::{Run, Stage};
use crate::debugcmd::{check_needs_inventory, check_plan, CheckArgs};

/// Audited scanners that may run beside the builds (`lints.EARLY_SOURCE_CHECKS`; a test
/// holds the two equal).
pub const EARLY_SOURCE_CHECKS: [&str; 9] = [
    "scan_invented_constants",
    "scan_extern_decl_drift",
    "scan_octal_literals",
    "scan_byte_step_one",
    "scan_loop_invariant_cond",
    "scan_type_alias_contradictions",
    "scan_irql_balance",
    "scan_ob_refcount",
    "scan_rawdylib_linkname",
];

/// Post-link plugins, in stage order (`rustlints.BINARY_RULES`).
pub const BINARY_RULES: [&str; 12] = [
    "freeldr_size",
    "scan_ud2",
    "sacred_primitives",
    "rust_ub_deny",
    "scan_self_recursive",
    "scan_mem_self_calls",
    "scan_flex_array_panic",
    "scan_export_thunks",
    "scan_xchg_ebx_deref",
    "scan_unresolved_imports",
    "boot_drivers_installed",
    "wow64_layer_binding",
];

/// The post-link rules about the kernel or its boot media, for an arch that has a kernel. The
/// others read programs and DLLs too, so they judge i386 (user mode under WoW64) as before.
pub const KERNEL_RULES: [&str; 2] = ["sacred_primitives", "boot_drivers_installed"];

/// Post-link rules that run ONLY in `check --strict --scope arch` (the gate's arch lint lane),
/// never in plain `build`'s post-build lint step, and in their own vibeos-lint process that
/// starts BEFORE the shared BINARY_RULES invocation and is collected after it, so the two
/// overlap instead of adding up (`rustlints.STRICT_BINARY_RULES`). scan_import_shadows reads
/// every cell's link line and archives: ~350 s per arch at one CPU on a cold extraction cache,
/// ~30 s warm (2026-12-20), too much for every cached build.
pub const STRICT_BINARY_RULES: [&str; 1] = ["scan_import_shadows"];

/// Host-broker width for a strict-only invocation: these rules parallelise inside (rayon over
/// cells), so they hold more than the one CPU `lint_width` grants a single rule.
const STRICT_BINARY_WIDTH: usize = 4;

/// Binary lints whose finding is a boot that cannot succeed, so a non-strict (warm) build
/// FAILS on them instead of warning (the Python door's ALWAYS_STRICT_BINARY, which the port
/// dropped). freeldr_size: an image over MAX_FREELDR_PE_SIZE bug-checks every BIOS boot;
/// boot_drivers_installed: an uncopied boot-start driver stops the installed disk's first
/// boot at a message box; wow64_layer_binding: every 32-bit program dies at start.
const ALWAYS_STRICT_BINARY: [&str; 3] =
    ["freeldr_size", "boot_drivers_installed", "wow64_layer_binding"];

/// A finished process, as the verdict protocol carries it.
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub returncode: i64,
    pub stdout: String,
    pub stderr: String,
}

impl Done {
    fn fatal(message: String) -> Self {
        Self {
            returncode: 2,
            stdout: String::new(),
            stderr: message,
        }
    }
    fn from_value(v: &Value) -> Self {
        Self {
            returncode: v["returncode"].as_i64().unwrap_or(1),
            stdout: v["stdout"].as_str().unwrap_or("").into(),
            stderr: v["stderr"].as_str().unwrap_or("").into(),
        }
    }
}

// ---- provisioning ------------------------------------------------------------------------

/// Python's `os.walk`-based `source_files`: every file under `root` matching `*.rs` (or
/// everything), never entering a `target` dir, symlinked dirs not followed.
fn source_files(root: &Path, all: bool, out: &mut Vec<PathBuf>) -> Result<()> {
    if root.components().any(|c| c.as_os_str() == "target") {
        return Ok(());
    }
    let meta = fs::metadata(root)?;
    if !meta.is_dir() {
        return Err(Error::new(format!("{} is not a directory", root.display())));
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let is_link = entry.file_type()?.is_symlink();
        let is_dir = fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
        if is_dir {
            if !is_link && entry.file_name() != "target" {
                source_files(&path, all, out)?;
            }
        } else if all || entry.file_name().to_string_lossy().ends_with(".rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// The key `rustlints.ensure` stamps the lint binary with. Byte-identical to Python's, so
/// the two doors share one `.cache/vibeos-lint` build instead of rebuilding in turns.
pub fn lint_fingerprint(repo: &Path) -> Result<String> {
    let source = repo.join("tools/vibeos-lint");
    let codegen = repo.join("tools/vibeos-codegen");
    let library = repo.join("tools/vibeos-build");
    let walk = |root: PathBuf, all: bool| -> Result<Vec<PathBuf>> {
        let mut v = Vec::new();
        source_files(&root, all, &mut v)?;
        v.sort();
        Ok(v)
    };
    let mut files = vec![
        source.join("Cargo.toml"),
        source.join("Cargo.lock"),
        codegen.join("Cargo.toml"),
        library.join("Cargo.toml"),
        library.join("Cargo.lock"),
        repo.join("tools/host-jobs/src/build_policy.rs"),
        repo.join("tools/gate-arches.txt"),
    ];
    files.extend(walk(library.join("src"), true)?);
    files.extend(walk(codegen.join("src"), true)?);
    files.extend([
        repo.join("rust-toolchain.toml"),
        repo.join("tools/rustconv/rustconv/conventions.py"),
        repo.join("tools/vendor-grants.json"),
        repo.join("tools/cargo_cell_gen.py"),
    ]);
    files.extend(walk(source.join("src"), false)?);
    let mut digest = Sha256::new();
    for path in files {
        let rel = path.strip_prefix(repo).unwrap_or(&path);
        digest.update(rel.to_string_lossy().as_bytes());
        digest.update(b"\0");
        digest.update(fs::read(&path)?);
        digest.update(b"\0");
    }
    Ok(format!("{:x}", digest.finalize()))
}

/// Make cargo rebuild our own `crates` in `target_dir`. Cargo judges a path crate by file
/// dates, and `build --seed` dates every unchanged source to 2001: after a merge and a seed
/// it called a linter built from the old sources fresh, and the bootstrap stamped and
/// published that binary under the new sources' key, one rule short (2026-12-21). Callers
/// run cargo only when the source hash changed, so the dates have nothing to add.
fn drop_own_fingerprints(target_dir: &Path, crates: &[&str]) -> Result<()> {
    for unit in vibeos_build::cell_manifest::cargo_unit::units(&target_dir.join("release"))? {
        if crates.contains(&unit.pkg.as_str()) {
            fs::remove_dir_all(unit.fingerprint)?;
        }
    }
    Ok(())
}

/// Fail unless the linter at `bin` was built from the sources `key` names. Its digest only
/// proves the copy is whole.
fn require_source_key(bin: &Path, key: &str, what: &str) -> Result<()> {
    // The copy was just written: a child another thread forked meanwhile may hold its write
    // descriptor until it execs, and running the file then fails with ETXTBSY.
    let mut tries = 0;
    let out = loop {
        match Command::new(bin).arg("--source-key").stdin(Stdio::null()).output() {
            Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && tries < 50 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            out => break out?,
        }
    };
    let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() && said == key {
        return Ok(());
    }
    let said = if said.is_empty() { "nothing" } else { &said };
    Err(Error::new(format!("vibeos-lint: {what} was not built from these sources (key {key}, it says {said})")))
}

fn flock(file: &fs::File, mode: libc::c_int) -> bool {
    // SAFETY: flock on a descriptor we own for the duration of the call.
    unsafe { libc::flock(file.as_raw_fd(), mode) == 0 }
}

/// `rustlints.ensure`: this checkout's vibeos-lint, rebuilt under the shared lock when its
/// sources moved, through the host-jobs broker.
pub fn lint_binary(repo: &Path) -> Result<PathBuf> {
    lint_binary_with(repo, lint_store(), vibeos_build::cargo_orchestrate::ensure_host_jobs)
}

fn lint_binary_with(repo: &Path, store: Option<PathBuf>, broker: fn(&Path) -> Result<PathBuf>) -> Result<PathBuf> {
    let source = repo.join("tools/vibeos-lint");
    let target = repo.join(".cache/vibeos-lint/vibeos-lint");
    fs::create_dir_all(target.parent().unwrap())?;
    let stamp = target.with_file_name("vibeos-lint.sha256");
    let lock = fs::File::create(target.with_file_name("vibeos-lint.lock"))?;
    if !flock(&lock, libc::LOCK_EX) {
        return Err(Error::new("vibeos-lint: cannot lock the build cache"));
    }
    let key = lint_fingerprint(repo)?;
    if target.is_file() && fs::read_to_string(&stamp).is_ok_and(|s| s == key) {
        return Ok(target);
    }
    if let Some(store) = &store {
        if lint_store_fetch(store, &key, &target)? {
            fs::write(&stamp, &key)?;
            return Ok(target);
        }
    }
    let broker = broker(repo)?;
    let build = target.with_file_name("target");
    drop_own_fingerprints(&build, &["vibeos-lint", "vibeos-codegen", "vibeos-build"])?;
    let mut cmd = Command::new(broker);
    // Four slots: a rebuild took 104 s on four jobs, 345 s on one, for the same CPU
    // (2026-12-21). Elastic, so it starts on two when four are not free.
    cmd.args([
        "--kind",
        "lint",
        "--cpus",
        "2-4",
        "--",
        "cargo",
        "build",
        "--offline",
        "--locked",
        "--release",
    ])
    .args(["--jobs", "@HOST_JOB_CPUS@", "--manifest-path"])
    .arg(source.join("Cargo.toml"))
    .arg("--target-dir")
    .arg(&build)
    .current_dir(repo)
    .env("VIBEOS_SOURCE_KEY", &key)
    .stdin(Stdio::null());
    for k in [
        "RUSTUP_TOOLCHAIN",
        "RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_TARGET",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTC_BOOTSTRAP",
    ] {
        cmd.env_remove(k);
    }
    let started = std::time::SystemTime::now();
    let out = cmd.output()?;
    let artifact = build.join("release/vibeos-lint");
    if !out.status.success() || !artifact.is_file() {
        return Err(Error::new(format!(
            "vibeos-lint bootstrap failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    if lint_fingerprint(repo)? != key {
        return Err(Error::new(
            "vibeos-lint sources changed during bootstrap; rerun after edits finish",
        ));
    }
    require_source_key(&artifact, &key, "the binary cargo just built")?;
    let temporary = target.with_file_name(format!("vibeos-lint.{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        fs::copy(&artifact, &temporary)?;
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755))?;
        fs::rename(&temporary, &target)?;
        fs::write(&stamp, &key)?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result?;
    if let Some(store) = &store {
        record_lint_build(store, &key, repo, started)?;
        lint_store_publish(store, &key, &target)?;
    }
    Ok(target)
}

/// The host's built vibeos-lint binaries, one per source fingerprint, so a new or seeded
/// worktree does not compile it again (442 s of a seeded i386 build, 2026-12-20). The binary
/// names no worktree path outside its tests, and the fingerprint covers every file it embeds,
/// so one built anywhere is the one this worktree would build. `VIBEOS_LINT_BIN_STORE`, else
/// `~/.cache/vibeos/lint-bin`; `0` turns it off.
fn lint_store() -> Option<PathBuf> {
    match std::env::var_os("VIBEOS_LINT_BIN_STORE") {
        Some(v) if v == "0" => None,
        Some(v) if !v.is_empty() => Some(v.into()),
        _ => std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(|h| Path::new(&h).join(".cache/vibeos/lint-bin")),
    }
}

/// Keep this many binaries (about 23 MB each), most recently used first. At 8, with about
/// 100 compiles a day, 29 worktrees ran 22 different linters and the store held 5 of them
/// (2026-12-21), so a lane coming back to an older one compiled it again.
const LINT_STORE_KEEP: usize = 100;

/// One line per compile, `<store>/.builds.jsonl`: the fingerprint of the sources it built
/// (uncommitted edits included), the worktree, when it started and how long it took, queue
/// included. A repeated key is a compile the store should have saved.
fn record_lint_build(store: &Path, key: &str, repo: &Path, started: std::time::SystemTime) -> Result<()> {
    let at = started.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let took = started.elapsed().unwrap_or_default().as_secs();
    let row = json!({"key": key, "repo": repo, "started_s": at, "seconds_with_queue": took, "door": "rust"});
    fs::create_dir_all(store)?;
    let mut log = fs::File::options().create(true).append(true).open(store.join(".builds.jsonl"))?;
    std::io::Write::write_all(&mut log, format!("{row}\n").as_bytes())?;
    Ok(())
}

fn sha256_file(p: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(p)?)))
}

/// Copy the stored binary for `key` to `target`. Ok(false) when none is stored; an entry
/// whose bytes do not match its recorded digest fails loud, naming what to delete.
fn lint_store_fetch(store: &Path, key: &str, target: &Path) -> Result<bool> {
    let entry = store.join(key);
    let (bin, sum) = (entry.join("vibeos-lint"), entry.join("vibeos-lint.sha256"));
    if !entry.exists() {
        return Ok(false);
    }
    let want = fs::read_to_string(&sum).map_err(|e| {
        Error::new(format!("vibeos-lint store entry {} has no digest ({e}); delete it", entry.display()))
    })?;
    let temporary = target.with_file_name(format!("vibeos-lint.{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        fs::copy(&bin, &temporary)?;
        if sha256_file(&temporary)? != want.trim() {
            return Err(Error::new(format!(
                "vibeos-lint store entry {} does not match its digest; delete it",
                entry.display()
            )));
        }
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755))?;
        require_source_key(&temporary, key, &format!("store entry {} (delete it)", entry.display()))?;
        fs::rename(&temporary, target)?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result?;
    let _ = fs::File::options()
        .write(true)
        .open(&sum)
        .and_then(|f| f.set_modified(std::time::SystemTime::now()));
    Ok(true)
}

/// Store `built` under `key` (atomically: a whole entry or none), then drop all but the
/// `LINT_STORE_KEEP` most recently used.
fn lint_store_publish(store: &Path, key: &str, built: &Path) -> Result<()> {
    fs::create_dir_all(store)?;
    let entry = store.join(key);
    if !entry.exists() {
        let staging = store.join(format!(".{key}.{}.tmp", std::process::id()));
        let _ = fs::remove_dir_all(&staging);
        fs::create_dir_all(&staging)?;
        fs::copy(built, staging.join("vibeos-lint"))?;
        fs::write(staging.join("vibeos-lint.sha256"), sha256_file(built)?)?;
        if fs::rename(&staging, &entry).is_err() {
            let _ = fs::remove_dir_all(&staging); // another worktree published it first
        }
    }
    let mut entries: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(store)?
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| {
            let used = fs::metadata(e.path().join("vibeos-lint.sha256"))
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (used, e.path())
        })
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, old) in entries.into_iter().skip(LINT_STORE_KEEP) {
        let _ = fs::remove_dir_all(old);
    }
    Ok(())
}

/// Every source rule in stage order: the registry, from `--list-rules`.
pub fn registry_order(runner: &Path) -> Result<Vec<String>> {
    let out = Command::new(runner)
        .arg("--list-rules")
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "vibeos-lint --list-rules failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(str::to_owned)
        .collect())
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|d| d.join(name))
            .find(|p| {
                p.is_file()
                    && fs::metadata(p).is_ok_and(|m| {
                        use std::os::unix::fs::PermissionsExt;
                        m.permissions().mode() & 0o111 != 0
                    })
            })
    })
}

/// `lints._shellcheck_bin`: PATH, the venv beside the interpreter, then shellcheck-py's
/// bundled binary.
pub fn shellcheck_bin(python: &str) -> Option<PathBuf> {
    if let Some(p) = which("shellcheck") {
        return Some(p);
    }
    let bin = Path::new(python).parent()?;
    let cand = bin.join("shellcheck");
    if cand.exists() {
        return Some(cand);
    }
    let lib = bin.parent()?.join("lib");
    for entry in fs::read_dir(lib).ok()?.flatten() {
        let cand = entry
            .path()
            .join("site-packages/shellcheck_py/resources/shellcheck");
        if cand.exists() {
            return Some(cand);
        }
    }
    None
}

/// `lints._ruff_bin`: ruff from the venv beside the interpreter.
fn ruff_bin(python: &str) -> Option<PathBuf> {
    Some(Path::new(python).parent()?.join("ruff")).filter(|p| p.is_file())
}

/// One source rule as `source_lint_specs` lists it: shellcheck alone can be MISSING (not
/// installed: coverage lost, loud) or NOCHECK (no shell sources: nothing to do).
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub name: String,
    pub kind: &'static str,
}

pub fn source_specs(repo: &Path, order: &[String], python: &str) -> Vec<Spec> {
    let sh = ["qemu", "qemu/lib"].iter().any(|d| {
        fs::read_dir(repo.join(d)).is_ok_and(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with(".sh"))
        })
    });
    let shellcheck = shellcheck_bin(python).is_some();
    order
        .iter()
        .map(|name| {
            let kind = match (name.as_str(), shellcheck, sh) {
                ("shellcheck", false, _) => "missing",
                ("shellcheck", true, false) => "nocheck",
                _ => "run",
            };
            Spec {
                name: name.clone(),
                kind,
            }
        })
        .collect()
}

// ---- the shared run ----------------------------------------------------------------------

/// Python's `str.splitlines()`.
fn splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let brk = matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if brk {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && chars.peek().is_some_and(|&(_, n)| n == '\n') {
                chars.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Python's `repr()` of a str (the quoting and the escapes a scanner line can carry).
fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// `rustlints.split_output`: a shared failure invalidates every requested rule, even with
/// partial output.
pub fn split_output(cp: &Done, names: &[String]) -> HashMap<String, Done> {
    let mut lines: HashMap<&str, Vec<&str>> = names.iter().map(|n| (n.as_str(), vec![])).collect();
    let mut error = String::new();
    if cp.returncode != 0
        || splitlines(&cp.stderr)
            .iter()
            .any(|l| l.starts_with("FATAL:") || l.starts_with("Traceback (most recent call last):"))
    {
        error = if cp.stderr.is_empty() {
            format!("shared scanner exited {}", cp.returncode)
        } else {
            cp.stderr.clone()
        };
    } else {
        for line in splitlines(&cp.stdout) {
            let (name, finding) = match line.split_once('\t') {
                Some(p) => p,
                None => {
                    error = format!("invalid tagged output: {}", py_repr(line));
                    break;
                }
            };
            match lines.get_mut(name) {
                Some(v) if !finding.is_empty() => v.push(finding),
                _ => {
                    error = format!("invalid tagged output: {}", py_repr(line));
                    break;
                }
            }
        }
    }
    names
        .iter()
        .map(|n| {
            let done = if error.is_empty() {
                Done {
                    returncode: 0,
                    stdout: lines[n.as_str()].join("\n"),
                    stderr: String::new(),
                }
            } else {
                Done::fatal(format!("FATAL: vibeos-lint: {error}"))
            };
            (n.clone(), done)
        })
        .collect()
}

fn command(run: &mut Run, repo: &Path, argv: &[String], cwd: &Path, stage: &str) -> Result<Done> {
    let r = run.command(repo, &json!({"argv": argv, "cwd": cwd, "stage": stage}))?;
    Ok(Done::from_value(&r))
}

/// `rustlints.run_many`: every named rule in ONE vibeos-lint process through the broker.
fn run_many(
    run: Option<&mut Run>,
    repo: &Path,
    names: &[String],
    python: &str,
) -> HashMap<String, Done> {
    let attempt = || -> Result<Vec<String>> {
        let runner = lint_binary(repo)?;
        let mut argv = vec![
            runner.display().to_string(),
            "--root".into(),
            repo.display().to_string(),
            "--rules".into(),
            names.join(","),
        ];
        if names.iter().any(|n| n == "py-syntax") {
            argv.extend(["--python".into(), python.into()]);
        }
        if names.iter().any(|n| n == "ruff") {
            let ruff = ruff_bin(python).ok_or_else(|| {
                Error::new("ruff is unavailable (not in the venv beside this python)")
            })?;
            argv.extend(["--ruff".into(), ruff.display().to_string()]);
        }
        if names.iter().any(|n| n == "shellcheck") {
            let sc =
                shellcheck_bin(python).ok_or_else(|| Error::new("shellcheck is unavailable"))?;
            argv.extend(["--shellcheck".into(), sc.display().to_string()]);
        }
        brokered_lint(repo, argv)
    };
    let cp = match attempt() {
        Ok(argv) => match run {
            Some(run) => command(run, repo, &argv, repo, "lint:vibeos-lint")
                .unwrap_or_else(|e| Done::fatal(format!("FATAL: {}", e.message))),
            None => match Command::new(&argv[0])
                .args(&argv[1..])
                .current_dir(repo)
                .output()
            {
                Ok(o) => Done {
                    returncode: o.status.code().unwrap_or(-1).into(),
                    stdout: String::from_utf8_lossy(&o.stdout).into(),
                    stderr: String::from_utf8_lossy(&o.stderr).into(),
                },
                Err(e) => Done::fatal(format!("FATAL: {e}")),
            },
        },
        Err(e) => Done::fatal(format!("FATAL: {}", e.message)),
    };
    split_output(&cp, names)
}

/// One `vibeos-lint --verdicts` request (`lints._verdicts`).
fn verdicts(repo: &Path, op: &str, items: &[Value]) -> Result<Value> {
    let runner = lint_binary(repo)?;
    let mut child = Command::new(runner)
        .arg("--root")
        .arg(repo)
        .arg("--verdicts")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let request = json!({"op": op, "items": items}).to_string();
    child.stdin.take().unwrap().write_all(request.as_bytes())?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        let err = err.strip_prefix("FATAL: ").unwrap_or(err);
        return Err(Error::new(if err.is_empty() {
            format!(
                "vibeos-lint --verdicts exited {}",
                out.status.code().unwrap_or(-1)
            )
        } else {
            err.to_owned()
        }));
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|e| Error::new(format!("vibeos-lint --verdicts: {e}")))
}

/// The verdict item `_lint_stage` sends for one rule.
fn item(
    name: &str,
    kind: &str,
    strict: bool,
    new_fail: Option<bool>,
    by_exit_code: bool,
    cp: Option<&Done>,
    unjudged_ok: bool,
) -> Value {
    let mut v = json!({"kind": kind, "name": name, "strict": strict, "findings_from": "stdout",
                       "by_exit_code": by_exit_code});
    if let Some(nf) = new_fail {
        v["new_fail"] = json!(nf);
    }
    if unjudged_ok {
        v["unjudged_ok"] = json!(true);
    }
    if let (Some(cp), "run") = (cp, kind) {
        v["returncode"] = json!(cp.returncode);
        v["stdout"] = json!(cp.stdout);
        v["stderr"] = json!(cp.stderr);
    }
    v
}

/// Record verdicts in order: a classification sets the run's, as `_lint_stage` does.
fn record(run: &mut Run, names: &[String], verdicts: &[Value], clear_salient: &BTreeSet<String>) {
    for (name, v) in names.iter().zip(verdicts) {
        if let Some(c) = v["classification"].as_str().filter(|c| !c.is_empty()) {
            run.classification = c.into();
        }
        let salient = if clear_salient.contains(name) {
            json!([])
        } else {
            v["salient"].clone()
        };
        run.add_value(
            json!({"name": name, "exit": v.get("exit").cloned().unwrap_or(json!(0)),
                             "status": v["status"], "detail": v["detail"], "salient": salient}),
        );
    }
}

/// `_headline_shared_fatal`: when the one shared run failed every rule with the same error,
/// say why once, last, instead of ~170 times.
fn shared_cause(ported: &[String], done: &HashMap<String, Done>) -> Option<(String, i64)> {
    let failed: Vec<&Done> = ported
        .iter()
        .filter_map(|n| done.get(n))
        .filter(|d| d.returncode != 0)
        .collect();
    if failed.len() < 2 || failed.len() != ported.len() {
        return None;
    }
    let errors: BTreeSet<&str> = failed.iter().map(|d| d.stderr.as_str()).collect();
    if errors.len() != 1 {
        return None;
    }
    let text = *errors.iter().next().unwrap();
    let cause = splitlines(text)
        .iter()
        .map(|l| l.trim())
        .find(|l| l.starts_with("FATAL:"))
        .map(str::to_owned)
        .unwrap_or_else(|| {
            splitlines(text.trim())
                .last()
                .map_or("shared scanner failed".into(), |l| (*l).to_owned())
        });
    Some((cause, failed[0].returncode))
}

// ---- stale configures --------------------------------------------------------------------

fn configure_stale(repo: &Path, build: &Path) -> Option<String> {
    vibeos_build::ninja::require_configured(build, repo)
        .err()
        .map(|e| e.to_string())
}

fn newer_count(why: &str) -> String {
    regex::Regex::new(r"older than (\d+)")
        .unwrap()
        .captures(why)
        .map_or("some".into(), |m| m[1].to_owned())
}

fn regen_wait() -> f64 {
    std::env::var("VIBEOS_CHECK_REGEN_WAIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300.0)
}

/// Python's `{x:g}` for the wait seconds.
fn fmt_g(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e16 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

/// `hostlock.acquire_build_dir(build, timeout=0)`: the build dir's lock, without waiting.
fn try_build_dir_lock(env: &Environment, build: &Path, arch: &str) -> Result<Option<fs::File>> {
    use sha1::Digest as _;
    let key = build
        .canonicalize()
        .unwrap_or_else(|_| build.to_path_buf())
        .display()
        .to_string();
    let dir = crate::cli_front::hostlock_dir(env);
    fs::create_dir_all(&dir)?;
    let slug = format!("{:x}", sha1::Sha1::digest(key.as_bytes()));
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(format!("builddir-{}", &slug[..16])))?;
    if !flock(&file, libc::LOCK_EX | libc::LOCK_NB) {
        return Ok(None);
    }
    let argv: String = std::env::args()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(200)
        .collect();
    let meta = json!({"v": 1, "kind": "builddir", "pid": std::process::id(), "argv": argv,
        "cwd": std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default(),
        "job_class": crate::hostlock::job_class(env.get("VIBEOS_JOB_CLASS").map(String::as_str)),
        "build_dir": key, "arch": arch, "wait_seconds": 0.0});
    let _ = file.set_len(0).and_then(|_| file.rewind()).and_then(|_| {
        file.write_all(meta.to_string().as_bytes())?;
        file.sync_all()
    });
    Ok(Some(file))
}

/// What came of a stale configure whose build dir may belong to a running build.
enum Owned {
    Lock(fs::File),
    /// Its owner regenerated it.
    Fresh,
    /// It is still owned, and still stale for this reason.
    Busy(String),
}

/// The build dir's lock, or what its owner does meanwhile. The lock is tried every time: its
/// owner may end without regenerating anything, and a `host-status` that looks at it, or a
/// process its last owner was starting, holds it for a moment. One try took such a moment for
/// a build, and check waited 300 s for it and failed.
fn own_or_wait(
    mut lock: impl FnMut() -> Result<Option<fs::File>>,
    mut stale: impl FnMut() -> Option<String>,
    wait: Duration,
    poll: Duration,
) -> Result<Owned> {
    let deadline = Instant::now() + wait;
    loop {
        if let Some(held) = lock()? {
            return Ok(Owned::Lock(held));
        }
        match stale() {
            None => return Ok(Owned::Fresh),
            Some(why) if Instant::now() >= deadline => return Ok(Owned::Busy(why)),
            Some(_) => std::thread::sleep(poll),
        }
    }
}

/// `refresh_stale_configures`: regenerate each build-*/build.ninja older than its cmake
/// inputs before a scanner reads it, never against a running build (which regenerates it
/// itself, first; check waits for that, bounded). False when one could not be refreshed.
fn refresh_stale_configures(run: &mut Run, repo: &Path, env: &Environment) -> Result<bool> {
    let mut ok = true;
    let mut builds: Vec<PathBuf> = fs::read_dir(repo)?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("build-"))
        .map(|e| e.path())
        .filter(|p| p.join("build.ninja").exists())
        .collect();
    builds.sort();
    for build in builds {
        let Some(_) = configure_stale(repo, &build) else {
            continue;
        };
        let dname = build.file_name().unwrap().to_string_lossy().into_owned();
        let name = format!("reconfigure:{dname}");
        let arch = dname.trim_start_matches("build-").to_owned();
        let wait = regen_wait();
        let owned = own_or_wait(
            || try_build_dir_lock(env, &build, &arch),
            || configure_stale(repo, &build),
            Duration::from_secs_f64(wait.max(0.0)),
            Duration::from_secs(2),
        )?;
        let Owned::Lock(lock) = owned else {
            match owned {
                Owned::Lock(_) | Owned::Fresh => run.add(Stage::new(
                    &name,
                    "ok",
                    "regenerated by the build that owns it",
                )),
                Owned::Busy(why) => {
                    ok = false;
                    run.add(
                        Stage::new(
                            &name,
                            "fail",
                            format!(
                                "a running build owns {dname} and had not regenerated it after \
                                 {}s; every scanner reading it would refuse. Re-run check once \
                                 that build is past its configure.",
                                fmt_g(wait)
                            ),
                        )
                        .salient(vec![why]),
                    );
                }
            }
            continue;
        };
        // A build may have finished reconfiguring it while we looked.
        let Some(why) = configure_stale(repo, &build) else {
            drop(lock);
            continue;
        };
        let argv: Vec<String> = vec![
            "bash".into(),
            repo.join("tools/canon-run.sh").display().to_string(),
            "ninja".into(),
            "build.ninja".into(),
        ];
        let cp = command(run, repo, &argv, &build, &name);
        let after = configure_stale(repo, &build);
        drop(lock);
        let cp = cp?;
        let fresh = cp.returncode == 0 && after.is_none();
        ok &= fresh;
        let out = format!("{}{}", cp.stdout, cp.stderr);
        let mut stage = if fresh {
            Stage::new(
                &name,
                "ok",
                format!("refreshed ({} cmake inputs were newer)", newer_count(&why)),
            )
        } else {
            let lines: Vec<String> = splitlines(&out)
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .map(str::to_owned)
                .collect();
            let mut salient = vec![after.clone().unwrap_or_default()];
            salient.extend(lines[lines.len().saturating_sub(4)..].iter().cloned());
            Stage::new(&name, "fail", "still stale after regeneration").salient(salient)
        };
        stage.exit = cp.returncode;
        run.add(stage);
    }
    Ok(ok)
}

// ---- the source lints --------------------------------------------------------------------

// A build holds its directory lock while queued for disk. Reconfiguring
// there would serialize source-only checks behind a producer they never read.
fn needs_configure(only: Option<&BTreeSet<String>>) -> bool {
    !only.is_some_and(|set| {
        !set.is_empty() && set.iter().all(|n| EARLY_SOURCE_CHECKS.contains(&n.as_str()))
    })
}

/// `run_source_lints`: refresh stale configures, run the selected rules in one shared
/// process, classify them in registry order, headline a shared failure.
pub fn source_lints(
    run: &mut Run,
    repo: &Path,
    env: &Environment,
    specs: &[Spec],
    strict: bool,
    only: Option<&BTreeSet<String>>,
    new_fail: Option<bool>,
    python: &str,
    unjudged_ok: bool,
) -> Result<()> {
    if needs_configure(only) && !refresh_stale_configures(run, repo, env)? {
        // Every build-dir reader would refuse the same stale configure; say it once.
        run.classification = "SCANNER_ERROR".into();
        return Ok(());
    }
    if let Some(only) = only {
        let known: BTreeSet<&str> = specs.iter().map(|s| s.name.as_str()).collect();
        let unknown: Vec<&String> = only
            .iter()
            .filter(|n| !known.contains(n.as_str()))
            .collect();
        if only.is_empty() || !unknown.is_empty() {
            return Err(Error::new(format!(
                "empty or unknown scanner selection: {unknown:?}"
            )));
        }
    }
    let todo: Vec<&Spec> = specs
        .iter()
        .filter(|s| only.is_none_or(|o| o.contains(&s.name)))
        .collect();
    let ported: Vec<String> = todo
        .iter()
        .filter(|s| s.kind == "run")
        .map(|s| s.name.clone())
        .collect();
    let done = if ported.is_empty() {
        HashMap::new()
    } else {
        run_many(Some(run), repo, &ported, python)
    };
    let names: Vec<String> = todo.iter().map(|s| s.name.clone()).collect();
    // A gate whose build of an arch failed names it here (gate_child::check), so a rule
    // that cannot judge that build is not a second, misleading red (verdict::classify).
    let unbuilt = unbuilt_arches(env);
    let items: Vec<Value> = todo
        .iter()
        .map(|s| {
            let mut v = item(&s.name, s.kind, strict, new_fail, false, done.get(&s.name), unjudged_ok);
            if !unbuilt.is_empty() {
                v["unjudged_arches"] = json!(unbuilt);
            }
            v
        })
        .collect();
    let verdicts = verdicts(repo, "classify", &items)?;
    let verdicts = verdicts.as_array().cloned().unwrap_or_default();
    let cause = shared_cause(&ported, &done);
    let failing: BTreeSet<String> = names
        .iter()
        .zip(&verdicts)
        .filter(|(n, v)| ported.contains(n) && v["status"] == "fail")
        .map(|(n, _)| n.clone())
        .collect();
    let headline = cause.filter(|_| !failing.is_empty());
    let clear = if headline.is_some() {
        failing.clone()
    } else {
        BTreeSet::new()
    };
    record(run, &names, &verdicts, &clear);
    if let Some((cause, rc)) = headline {
        run.extra["scanner_error_cause"] = json!(cause);
        let mut st = Stage::new(
            "scanner-cause",
            "fail",
            format!("{} scanners did not run", ported.len()),
        )
        .salient(vec![cause]);
        st.exit = rc;
        run.add(st);
    }
    Ok(())
}

// ---- strict per-arch guards --------------------------------------------------------------

fn binary_names(arch: &str) -> Vec<String> {
    BINARY_RULES
        .iter()
        .filter(|n| vibeos_build::provenance::has_kernel(arch) || !KERNEL_RULES.contains(n))
        .filter(|n| {
            (**n != "scan_export_thunks" || arch == "amd64")
                && (**n != "scan_xchg_ebx_deref" || arch == "i386")
        })
        .map(|n| (*n).to_owned())
        .collect()
}

/// `rustlints.split_binary_output`: refuse a malformed or partial envelope whole.
pub(crate) fn split_binary_output(cp: &Done, names: &[String]) -> Result<HashMap<String, Done>> {
    if cp.returncode != 0 {
        let msg = if !cp.stderr.is_empty() {
            cp.stderr.clone()
        } else if !cp.stdout.is_empty() {
            cp.stdout.clone()
        } else {
            format!("shared scanner exited {}", cp.returncode)
        };
        return Err(Error::new(msg));
    }
    let records: Value = serde_json::from_str(&cp.stdout).map_err(|e| Error::new(e.to_string()))?;
    let obj = records
        .as_object()
        .ok_or("binary scanner returned incomplete or unexpected coverage")?;
    let keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
    let want: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    if keys != want {
        return Err(Error::new(
            "binary scanner returned incomplete or unexpected coverage",
        ));
    }
    let mut out = HashMap::new();
    for name in names {
        let r = &obj[name];
        let fields: BTreeSet<&str> = r
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        let rc = r["returncode"].as_i64();
        if fields != BTreeSet::from(["stdout", "stderr", "returncode"])
            || !r["stdout"].is_string()
            || !r["stderr"].is_string()
            || !r["returncode"].is_i64()
            || !matches!(rc, Some(0..=3))
        {
            return Err(Error::new(format!(
                "invalid binary scanner record for {name}"
            )));
        }
        out.insert(name.clone(), Done::from_value(r));
    }
    Ok(out)
}

/// Slots a vibeos-lint run can use: a whole-tree run averaged 5 to 7 cores on its 8, but a
/// binary rule is one worker. Over 10 hours of 2026-12-19, 191 binary runs held 20.5 slot-hours
/// and used 4.7; one rule took 12.2 s on one slot and 13.8 s on eight (amd64 medians).
fn lint_width(argv: &[String], cpus: usize) -> usize {
    let binary = argv
        .iter()
        .position(|a| a == "--binary-rules")
        .and_then(|i| argv.get(i + 1));
    let wide = binary.is_some_and(|names| {
        names.split(',').all(|n| STRICT_BINARY_RULES.contains(&n))
    });
    if wide {
        return cpus.min(STRICT_BINARY_WIDTH);
    }
    if argv.iter().any(|a| a == "--store-owners") {
        return cpus.min(6); // vibeos-lint's READERS: more would only wait for the disk
    }
    cpus.min(binary.map_or(8, |names| names.split(',').count().min(3)))
}

/// The broker's `--cpus` for a vibeos-lint `argv`. The binary rules are a few seconds of work
/// on a warm tree (3.8-11.8 s, 2026-12-21), yet a fixed-width ticket waited 18-75 s under
/// build load to gather three slots at once, so they are elastic (`1-N`): they start on
/// whatever is free, up to their width.
///
/// The whole-tree source lint starts on two (`2-8`) and grows (`--grow`). It kept a fixed width
/// while a narrow start was for the whole run; beside two builds it then waited out the 120 s
/// aging line before its first slot (2026-12-25).
fn lint_cpus_arg(argv: &[String], cpus: usize) -> String {
    let width = lint_width(argv, cpus);
    if argv.iter().any(|a| a == "--binary-rules") && width > 1 {
        format!("1-{width}")
    } else if width > 2 {
        format!("2-{width}")
    } else {
        width.to_string()
    }
}

/// `argv` (a vibeos-lint invocation) under the host broker as a `lint` job holding the width
/// it can use (`lint_width`), so the broker admits against load it
/// can see; vibeos-lint sizes its pools to the grant (VIBEOS_HOST_JOB_CPUS). EVERY launch
/// goes through here: the binary rules ran unbrokered at full host width until 2026-12-08.
pub(crate) fn brokered_lint(repo: &Path, argv: Vec<String>) -> Result<Vec<String>> {
    let broker = vibeos_build::cargo_orchestrate::ensure_host_jobs(repo)?;
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    Ok(lint_ticket(broker.display().to_string(), argv, cpus))
}

fn lint_ticket(broker: String, argv: Vec<String>, cpus: usize) -> Vec<String> {
    let width = lint_cpus_arg(&argv, cpus);
    let mut full = vec![
        broker,
        "--kind".into(),
        "lint".into(),
        "--cpus".into(),
        width,
    ];
    // The whole-tree lint runs for minutes, so one started narrow widens as slots free up
    // (vibeos-lint's `width`). A binary rule is over too soon.
    if !argv.iter().any(|a| a == "--binary-rules") {
        full.push("--grow".into());
    }
    full.push("--".into());
    full.extend(argv);
    full
}

/// `rustlints.run_binary`.
fn run_binary(
    run: &mut Run,
    repo: &Path,
    arch: &str,
    names: &[String],
    python: &str,
    stage: &str,
) -> HashMap<String, Done> {
    let attempt = |run: &mut Run| -> Result<HashMap<String, Done>> {
        let runner = lint_binary(repo)?;
        let argv = vec![
            runner.display().to_string(),
            "--root".into(),
            repo.display().to_string(),
            "--binary-rules".into(),
            names.join(","),
            "--arch".into(),
            arch.into(),
            "--python".into(),
            python.into(),
        ];
        let argv = brokered_lint(repo, argv)?;
        let cp = command(run, repo, &argv, repo, stage)?;
        split_binary_output(&cp, names)
    };
    attempt(run).unwrap_or_else(|e| {
        names
            .iter()
            .map(|n| {
                (
                    n.clone(),
                    Done::fatal(format!("FATAL: vibeos-lint: {}", e.message)),
                )
            })
            .collect()
    })
}

/// `run_committed_drift_guard` + `_record_committed_drift`.
fn committed_drift(run: &mut Run, repo: &Path, arch: Option<&str>, python: &str) {
    let names = vec!["committed_drift".to_owned()];
    let cp = run_binary(
        run,
        repo,
        arch.unwrap_or("all"),
        &names,
        python,
        "lint:committed_drift:shared",
    )
    .remove("committed_drift")
    .unwrap();
    let tail: Vec<&str> = splitlines(cp.stdout.trim());
    let summary = tail
        .iter()
        .rev()
        .map(|l| l.trim())
        .find(|l| l.contains(" OK,"))
        .unwrap_or("");
    if cp.returncode == 0 {
        if summary.contains("0 OK,") && summary.contains("skipped") {
            run.add(Stage::new("committed_drift", "skip", "no build dir"));
            return;
        }
        // A per-artifact SKIP is NOT a pass: that fallback was never verified.
        let skipped = regex::Regex::new(r"(\d+) skipped")
            .unwrap()
            .captures(summary)
            .and_then(|m| m[1].parse::<u64>().ok())
            .unwrap_or(0);
        if skipped > 0 {
            let lines: Vec<String> = tail
                .iter()
                .filter(|l| l.to_uppercase().contains("SKIP"))
                .take(5)
                .map(|l| l.trim().to_owned())
                .collect();
            run.add(
                Stage::new(
                    "committed_drift",
                    "warn",
                    format!("{summary} — skipped artifacts are UNVERIFIED, not OK"),
                )
                .salient(lines),
            );
            return;
        }
        run.add(Stage::new(
            "committed_drift",
            "ok",
            if summary.is_empty() {
                "no drift"
            } else {
                summary
            },
        ));
        return;
    }
    let mut st = Stage::new(
        "committed_drift",
        "fail",
        if summary.is_empty() { "DRIFT" } else { summary },
    );
    st.exit = cp.returncode;
    run.add(st);
}

/// The stage for what `vibeos-lint --store-owners` answered. Only a whole answer that read this
/// tree's own references is a proof; a run that was cut off gives none.
fn store_owners_stage(cp: &Done) -> Stage {
    const NAME: &str = "store_owners";
    let red = |detail: String, salient: Vec<String>| {
        let mut st = Stage::new(NAME, "fail", detail).salient(salient);
        st.exit = if cp.returncode == 0 { 1 } else { cp.returncode };
        st
    };
    let r: Value = match serde_json::from_str(cp.stdout.trim()) {
        Ok(r) if cp.returncode == 0 => r,
        _ => {
            let said = splitlines(&cp.stderr);
            let tail = said[said.len().saturating_sub(3)..].iter().map(|l| (*l).to_owned()).collect();
            return red(format!("no proof: vibeos-lint exited {}", cp.returncode), tail);
        }
    };
    let (Some(read), Some(own), Some(errors)) =
        (r["read"].as_u64(), r["own"].as_u64(), r["errors"].as_array())
    else {
        return red("no proof: an answer without counts".into(), vec![]);
    };
    if !errors.is_empty() {
        let mut lines: Vec<String> =
            errors.iter().take(5).map(|e| e.as_str().unwrap_or("?").to_owned()).collect();
        lines.push("delete the ref-owners-v1 and store-refs-v1 folders and report this".into());
        return red(format!("{} of {read} references are on file wrongly", errors.len()), lines);
    }
    if r["store"] == false {
        return Stage::new(NAME, "ok", "this host has no artifact store");
    }
    if own == 0 {
        return red(format!("no proof: none of the {read} references is this tree's"), vec![]);
    }
    let of = |a: &str| r["arches"][a].as_u64().unwrap_or(0);
    let arches = ["i386", "amd64", "arm64"].map(|a| format!("{a} {}", of(a))).join(", ");
    Stage::new(NAME, "ok", format!("{read} references read, {own} of this tree ({arches})"))
}

/// The arches whose build this gate already reported as failed (gate_child::check).
fn unbuilt_arches(env: &Environment) -> Vec<&str> {
    env.get("VIBEOS_GATE_UNBUILT")
        .map(|v| v.split(',').filter(|a| !a.is_empty()).collect())
        .unwrap_or_default()
}

/// `vibeos_build::provenance::built_image`, relative to the repo.
fn built_image(arch: &str) -> String {
    format!(
        "build-{arch}/{}",
        vibeos_build::provenance::built_image(arch)
    )
}

/// The post-link rules of an arch that is not built (`built_image`). `check --strict` was asked
/// to judge that arch, so this fails, unless the gate says its build failed: that is one red,
/// not two. A build that makes no such image (`--usermode`, a test tree) skips them.
fn not_built(run: &mut Run, arch: &str, names: &[&str], strict: bool, unbuilt: bool) {
    let kernel = built_image(arch);
    for name in names {
        run.add(if !strict {
            Stage::new(name, "skip", format!("no {kernel}"))
        } else if unbuilt {
            Stage::new(name, "skip", format!("the gate's {arch} build failed"))
        } else {
            let mut st = Stage::new(
                name,
                "fail",
                format!("no {kernel}: nothing was judged. fix: ./vibeos-cli build --arch {arch}"),
            );
            st.exit = 2;
            st
        });
    }
}

/// `run_binary_lints`: post-link plugins in one invocation, judged by their exit codes.
pub(crate) fn binary_lints(run: &mut Run, repo: &Path, arch: &str, strict: bool, python: &str) -> Result<()> {
    if !repo.join(built_image(arch)).is_file() {
        // A build knows what it made; only `check --strict` was asked to judge the arch.
        not_built(run, arch, &BINARY_RULES, false, false);
        return Ok(());
    }
    let names = binary_names(arch);
    let results = run_binary(run, repo, arch, &names, python, "lint:binary:shared");
    for name in BINARY_RULES {
        let Some(cp) = results.get(name) else {
            let reason =
                if !vibeos_build::provenance::has_kernel(arch) && KERNEL_RULES.contains(&name) {
                    "this arch has no kernel"
                } else if name == "scan_export_thunks" {
                "amd64-only scan"
            } else {
                "i386-only scan"
            };
            run.add(Stage::new(name, "skip", reason));
            continue;
        };
        record_binary(run, repo, name, cp, strict)?;
    }
    Ok(())
}

/// One binary rule's verdict: its output logged, classified and recorded as a stage.
fn record_binary(run: &mut Run, repo: &Path, name: &str, cp: &Done, strict: bool) -> Result<()> {
    run.log(
        &format!("{}{}", cp.stdout, cp.stderr),
        Some(&format!("native binary lint: {name}")),
    )?;
    let v = verdicts(
        repo,
        "classify",
        &[item(
            name,
            "run",
            strict || ALWAYS_STRICT_BINARY.contains(&name),
            None,
            true,
            Some(cp),
            false,
        )],
    )?;
    let mut v = v.as_array().cloned().unwrap_or_default();
    // A rule that read only part of its input and found nothing: `land` passes this on.
    let part = splitlines(&cp.stdout).iter().find_map(|l| l.strip_prefix("JUDGED ONLY ").map(str::to_owned));
    if let (Some(part), Some(v)) = (part, v.first_mut().filter(|v| v["status"] == "ok")) {
        v["detail"] = json!(format!("judged only {part}"));
        let notes = run.extra["notes"].as_array().cloned().unwrap_or_default();
        run.extra["notes"] = notes.into_iter().chain([json!(format!("{name}: judged only {part}"))]).collect();
    }
    record(run, &[name.to_owned()], &v, &BTreeSet::new());
    Ok(())
}

/// Start the STRICT_BINARY_RULES in their own brokered vibeos-lint process; `join` it after
/// the shared invocation. Its output is captured here, not through `Run::command`, which
/// needs the `&mut Run` the shared invocation is holding.
fn spawn_strict_binary(
    repo: &Path,
    arch: &str,
    python: &str,
) -> std::thread::JoinHandle<HashMap<String, Done>> {
    let names: Vec<String> = STRICT_BINARY_RULES.iter().map(|n| (*n).to_owned()).collect();
    let argv = lint_binary(repo).and_then(|runner| {
        brokered_lint(
            repo,
            vec![
                runner.display().to_string(),
                "--root".into(),
                repo.display().to_string(),
                "--binary-rules".into(),
                names.join(","),
                "--arch".into(),
                arch.into(),
                "--python".into(),
                python.into(),
            ],
        )
    });
    let repo = repo.to_path_buf();
    std::thread::spawn(move || {
        let attempt = || -> Result<HashMap<String, Done>> {
            let argv = argv?;
            let out = std::process::Command::new(&argv[0])
                .args(&argv[1..])
                .current_dir(&repo)
                .output()
                .map_err(|e| Error::new(format!("{}: {e}", argv[0])))?;
            let cp = Done {
                returncode: i64::from(out.status.code().unwrap_or(2)),
                stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            };
            split_binary_output(&cp, &names)
        };
        attempt().unwrap_or_else(|e| {
            names
                .iter()
                .map(|n| (n.clone(), Done::fatal(format!("FATAL: vibeos-lint: {}", e.message))))
                .collect()
        })
    })
}

fn strict_arch_checks(
    run: &mut Run,
    repo: &Path,
    env: &Environment,
    arch: Option<&str>,
    python: &str,
) -> Result<()> {
    committed_drift(run, repo, arch, python);
    if let Some(arch) = arch {
        let built = repo.join(built_image(arch)).is_file();
        if !built {
            let unbuilt = unbuilt_arches(env).contains(&arch);
            not_built(run, arch, &BINARY_RULES, true, unbuilt);
            not_built(run, arch, &STRICT_BINARY_RULES, true, unbuilt);
            return Ok(());
        }
        let strict_only = spawn_strict_binary(repo, arch, python);
        binary_lints(run, repo, arch, true, python)?;
        let results = strict_only
            .join()
            .map_err(|_| Error::new("strict binary lints: worker panicked"))?;
        for name in STRICT_BINARY_RULES {
            let cp = results.get(name).cloned().unwrap_or_else(|| {
                Done::fatal(format!("FATAL: vibeos-lint returned no {name} result"))
            });
            record_binary(run, repo, name, &cp, true)?;
        }
    }
    Ok(())
}

// ---- baselines ---------------------------------------------------------------------------

/// `write_baselines`: capture current findings; the native capture refuses the whole update
/// if any scan did not complete.
fn write_baselines(
    repo: &Path,
    specs: &[Spec],
    only: Option<&BTreeSet<String>>,
    python: &str,
) -> Result<Value> {
    let selected: Vec<&Spec> = specs
        .iter()
        .filter(|s| only.is_none_or(|o| o.contains(&s.name)))
        .collect();
    let ported: Vec<String> = selected
        .iter()
        .filter(|s| s.kind == "run")
        .map(|s| s.name.clone())
        .collect();
    let shared = if ported.is_empty() {
        HashMap::new()
    } else {
        run_many(None, repo, &ported, python)
    };
    let items: Vec<Value> = selected
        .iter()
        .filter(|s| s.kind == "run")
        .filter_map(|s| shared.get(&s.name).map(|cp| (s, cp)))
        .map(|(s, cp)| {
            json!({"name": s.name, "findings_from": "stdout", "returncode": cp.returncode,
                              "stdout": cp.stdout, "stderr": cp.stderr})
        })
        .collect();
    verdicts(repo, "capture", &items)
}

// ---- the command -------------------------------------------------------------------------

/// `vibeos-cli check`, the native door.
pub fn check(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    // Rules that read the toolchain's headers (scan_mingw_c_vtable) need the link a build
    // makes; on a fresh worktree check is often the first command, so make it here too. A
    // tree with no sibling toolchain still gets each rule's own fix line.
    vibeos_build::cli_canon::ensure_toolchain(repo, env)?;
    let python = crate::cli_controller::python(repo, env);
    let text = |k: &str| args[k].as_str().filter(|s| !s.is_empty());
    let request = json!({"update_baseline": args["update_baseline"], "only": args["only"],
                         "scope": args["scope"], "strict": args["strict"] == true,
                         "arch": args["arch"]});
    let runner = lint_binary(repo)?;
    let order = registry_order(&runner)?;
    let specs = source_specs(repo, &order, &python);
    let known: BTreeSet<String> = if check_needs_inventory(&request) {
        specs.iter().map(|s| s.name.clone()).collect()
    } else {
        BTreeSet::new()
    };
    let plan = check_plan(&CheckArgs {
        update_baseline: text("update_baseline"),
        only: text("only"),
        scope: text("scope"),
        strict: args["strict"] == true,
        arch: text("arch"),
        known: &known,
    });
    if let Some(rc) = plan["rc"].as_u64() {
        for line in plan["lines"].as_array().into_iter().flatten() {
            println!("{}", line.as_str().unwrap_or(""));
        }
        return Ok(rc as u8);
    }
    let names_of = |v: &Value| -> BTreeSet<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect()
    };
    let mode = plan["mode"].as_str().unwrap_or("full");
    if mode == "update_baseline" {
        let only = (!plan["only"].is_null()).then(|| names_of(&plan["only"]));
        let counts = write_baselines(repo, &specs, only.as_ref(), &python)?;
        let counts = counts.as_object().cloned().unwrap_or_default();
        for (name, d) in &counts {
            let (added, removed) = (
                d["added"].as_u64().unwrap_or(0),
                d["removed"].as_u64().unwrap_or(0),
            );
            let delta = if added > 0 || removed > 0 {
                format!("+{added}/-{removed}")
            } else {
                "unchanged".into()
            };
            println!("  baseline {name}: {} findings ({delta})", d["count"]);
        }
        let scope = match &only {
            None => "ALL tools".to_owned(),
            Some(o) => o.iter().cloned().collect::<Vec<_>>().join(", "),
        };
        println!(
            "wrote {} baseline(s) [{scope}] to tools/lint-baseline/ — review the +added lines \
             before committing (each is a NEW finding now accepted as debt)",
            counts.len()
        );
        return Ok(0);
    }
    let mut run = Run::new(
        plan["run"].as_str().unwrap_or("check"),
        plan["arch"].as_str().unwrap_or("all"),
    )?;
    for (k, v) in plan["extra"].as_object().into_iter().flatten() {
        run.extra[k] = v.clone();
    }
    if let Some(st) = plan.get("stage").filter(|s| s.is_object()) {
        run.add_value(st.clone());
    }
    let arch = text("arch");
    // The modes that run every build-dir reader. `--only` keeps each rule's own fix line.
    let reads_builds = match mode {
        "scope" => matches!(plan["scope"].as_str(), Some("source" | "source-deferred")),
        "partial" => false,
        _ => true,
    };
    let seed = if reads_builds {
        crate::headers::ready(&mut run, repo)?
    } else {
        Some(crate::cli_seed::worktree_lock(repo, true).map_err(Error::new)?)
    };
    let Some(_seed) = seed else {
        run.classification = "SCANNER_ERROR".into();
        return run.finalize(repo);
    };
    match mode {
        "scope" => match plan["scope"].as_str().unwrap_or("") {
            scope @ ("source-early" | "source-deferred") => {
                // source_partition_specs: disjoint, exhaustive views; unknown work waits.
                let all: BTreeSet<&str> = specs.iter().map(|s| s.name.as_str()).collect();
                if all.len() != specs.len() || EARLY_SOURCE_CHECKS.iter().any(|n| !all.contains(n))
                {
                    return Err(Error::new(
                        "source inventory has duplicate names or missing audited checks",
                    ));
                }
                let early = scope == "source-early";
                let expected: Vec<String> = specs
                    .iter()
                    .filter(|s| EARLY_SOURCE_CHECKS.contains(&s.name.as_str()) == early)
                    .map(|s| s.name.clone())
                    .collect();
                let only: BTreeSet<String> = expected.iter().cloned().collect();
                source_lints(
                    &mut run,
                    repo,
                    env,
                    &specs,
                    true,
                    Some(&only),
                    None,
                    &python,
                    false,
                )?;
                // Not the reconfigure stages: a stale build.ninja regenerated first is not a
                // check (20261108-020815-xRELnn).
                let actual: Vec<String> = run.state()["stages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|s| s["name"].as_str())
                    .filter(|n| *n != "partial" && !n.starts_with("reconfigure:") && !n.starts_with("headers:"))
                    .map(str::to_owned)
                    .collect();
                let unchecked: Vec<String> = specs
                    .iter()
                    .map(|s| s.name.clone())
                    .filter(|n| !only.contains(n))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                run.extra["checked_source_checks"] = json!(actual);
                run.extra["unchecked_source_checks"] = json!(unchecked);
                run.extra["unchecked_categories"] = json!([
                    "architecture guards",
                    "builds",
                    "smokes",
                    "tooling",
                    "difftests"
                ]);
                if actual != expected {
                    run.add(Stage::new(
                        "coverage-inventory",
                        "fail",
                        "executed checks differ from required partition",
                    ));
                }
            }
            "source" => source_lints(&mut run, repo, env, &specs, true, None, None, &python, false)?,
            "store-owners" => {
                let argv = vec![
                    runner.display().to_string(),
                    "--root".into(),
                    repo.display().to_string(),
                    "--store-owners".into(),
                ];
                let argv = brokered_lint(repo, argv)?;
                let cp = command(&mut run, repo, &argv, repo, "lint:store-owners")?;
                run.add(store_owners_stage(&cp));
            }
            _ => strict_arch_checks(&mut run, repo, env, arch, &python)?,
        },
        "partial" => {
            let only = names_of(&plan["only"]);
            source_lints(
                &mut run,
                repo,
                env,
                &specs,
                plan["strict"] == true,
                Some(&only),
                Some(true),
                &python,
                true,
            )?;
        }
        _ => {
            // NEW findings fail with or without --strict; --strict adds the coverage rule
            // and the per-arch guards.
            let strict = plan["strict"] == true;
            source_lints(
                &mut run,
                repo,
                env,
                &specs,
                strict,
                None,
                Some(true),
                &python,
                true,
            )?;
            if strict {
                strict_arch_checks(&mut run, repo, env, arch, &python)?;
            } else {
                run.extra["notes"] = json!([crate::land_lints::after_check()]);
            }
        }
    }
    run.finalize(repo)
}

#[cfg(test)]
mod tests {
    /// i386 has no kernel: its rules wait for ntdll, and only the two about a kernel are out.
    #[test]
    fn an_arch_without_a_kernel_is_judged_by_its_programs() {
        assert_eq!(built_image("i386"), "build-i386/dll/ntdll/ntdll.dll");
        assert_eq!(built_image("amd64"), "build-amd64/ntoskrnl/ntoskrnl.exe");
        let (i386, amd64) = (binary_names("i386"), binary_names("amd64"));
        for rule in KERNEL_RULES {
            assert!(
                !i386.iter().any(|n| n == rule) && amd64.iter().any(|n| n == rule),
                "{rule}"
            );
        }
        for rule in [
            "scan_ud2",
            "scan_unresolved_imports",
            "scan_xchg_ebx_deref",
            "rust_ub_deny",
        ] {
            assert!(i386.iter().any(|n| n == rule), "{rule}");
        }
    }

    #[test]
    fn only_a_whole_answer_about_this_trees_references_proves_the_owners() {
        let stage = |returncode, stdout: &str| {
            let cp = Done { returncode, stdout: stdout.into(), stderr: "FATAL: x".into() };
            let st = store_owners_stage(&cp);
            (st.status, st.exit != 0, st.detail)
        };
        let whole = r#"{"store":true,"read":9,"own":3,"errors":[],"arches":{"i386":1,"amd64":2,"arm64":0}}"#;
        assert_eq!(
            stage(0, whole),
            ("ok", false, "9 references read, 3 of this tree (i386 1, amd64 2, arm64 0)".into())
        );
        for (rc, answer) in [
            (0, ""),
            (0, "{}"),
            (0, &whole[..30]),
            (-9, ""),
            (2, whole),
            (0, r#"{"store":true,"read":9,"own":0,"errors":[]}"#),
            (0, r#"{"store":true,"read":9,"own":3,"errors":["store ref a: wrong"]}"#),
        ] {
            let (status, exits, detail) = stage(rc, answer);
            assert!(status == "fail" && exits, "{rc} {answer}: {status} {detail}");
        }
    }

    /// An arch that was to be judged and is not built is a failure, never a quiet skip.
    #[test]
    fn an_arch_that_is_not_built_is_not_a_pass() {
        let status = |strict, unbuilt| {
            let mut run = Run::new("check-test", "i386").unwrap();
            not_built(&mut run, "i386", &["scan_ud2"], strict, unbuilt);
            run.state()["stages"][0]["status"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        assert_eq!(status(true, false), "fail");
        assert_eq!(
            status(true, true),
            "skip",
            "the gate already reported that build"
        );
        assert_eq!(status(false, false), "skip", "a build that makes no kernel");
        let env: Environment = [("VIBEOS_GATE_UNBUILT".to_owned(), "arm64,i386".to_owned())].into();
        assert_eq!(unbuilt_arches(&env), ["arm64", "i386"]);
        assert!(unbuilt_arches(&Environment::default()).is_empty());
    }

    /// The whole step, with a real lock that no build holds: gone after half a second.
    #[test]
    fn a_stale_configure_is_regenerated_though_its_lock_was_taken_for_a_moment() {
        let tmp = tempfile::tempdir().unwrap();
        let (repo, build) = (tmp.path().join("r"), tmp.path().join("r/build-i386"));
        fs::create_dir_all(&build).unwrap();
        let input = repo.join("CMakeLists.txt");
        fs::write(&input, "").unwrap();
        fs::write(build.join("build.ninja"), format!("build build.ninja: RERUN | {}\n", input.display())).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(60);
        fs::File::options().write(true).open(build.join("build.ninja")).unwrap().set_modified(old).unwrap();
        assert!(configure_stale(&repo, &build).is_some());
        let mut env: Environment = std::env::vars().collect();
        env.insert("VIBEOS_HOSTLOCK_DIR".into(), tmp.path().join("locks").display().to_string());
        let looked_at = try_build_dir_lock(&env, &build, "i386").unwrap().unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            looked_at.unlock().unwrap();
        });
        let mut run = Run::new("check-test", "all").unwrap();
        refresh_stale_configures(&mut run, &repo, &env).unwrap();
        // Its command goes through this program, which is no vibeos-test here, so only that
        // check started the regeneration can be seen, not what it did.
        let said = run.state()["stages"].to_string();
        assert!(!said.contains("a running build owns"), "check blamed a build that was not there: {said}");
        assert!(said.contains("reconfigure:build-i386"), "{said}");
    }

    #[test]
    fn a_build_dir_that_only_looked_owned_is_taken_on_a_later_try() {
        use super::{own_or_wait, Owned};
        use std::time::Duration;
        let ms = Duration::from_millis;
        let file = || std::fs::File::open("/dev/null").unwrap();
        let mut tries = 0;
        let mut second = || {
            tries += 1;
            Ok((tries == 2).then(file))
        };
        let stale = || Some("older than 3 inputs".to_owned());
        assert!(matches!(own_or_wait(&mut second, stale, Duration::from_secs(60), ms(1)).unwrap(), Owned::Lock(_)));
        assert_eq!(tries, 2);
        assert!(matches!(own_or_wait(|| Ok(None), || None, ms(0), ms(1)).unwrap(), Owned::Fresh));
        let busy = own_or_wait(|| Ok(None), stale, ms(5), ms(1)).unwrap();
        assert!(matches!(busy, Owned::Busy(why) if why == "older than 3 inputs"));
    }

    #[test]
    fn a_stored_lint_binary_is_reused_verified_and_bounded() {
        let dir = std::env::temp_dir().join(format!("vibeos-lint-store-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (store, a, b) = (dir.join("store"), dir.join("a"), dir.join("b"));
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        // `built` says the key it was built from, as the linter's --source-key does. A child
        // writes it, so no other test's fork can hold its write descriptor.
        let linter = |at: &Path, key: &str| {
            let script = format!("#!/bin/sh\necho {key}\n");
            let put = ["-c", "printf %s \"$1\" > \"$0\" && chmod 755 \"$0\""];
            assert!(Command::new("sh").args(put).arg(at).arg(&script).status().unwrap().success());
            script
        };
        let built = linter(&a.join("vibeos-lint"), "k1");
        assert!(!lint_store_fetch(&store, "k1", &b.join("vibeos-lint")).unwrap(), "nothing stored yet");
        lint_store_publish(&store, "k1", &a.join("vibeos-lint")).unwrap();
        assert!(lint_store_fetch(&store, "k1", &b.join("vibeos-lint")).unwrap());
        assert_eq!(fs::read_to_string(b.join("vibeos-lint")).unwrap(), built);
        assert!(!lint_store_fetch(&store, "k2", &b.join("vibeos-lint")).unwrap(), "another key misses");

        fs::write(store.join("k1/vibeos-lint"), "tampered").unwrap();
        let e = lint_store_fetch(&store, "k1", &b.join("vibeos-lint")).unwrap_err();
        assert!(e.message.contains("does not match its digest"), "{}", e.message);
        assert_eq!(fs::read_to_string(b.join("vibeos-lint")).unwrap(), built, "target untouched");

        // Whole and correctly digested, but filed under sources it was not built from: what
        // the fleet shared on 2026-12-21.
        lint_store_publish(&store, "k3", &a.join("vibeos-lint")).unwrap();
        let e = lint_store_fetch(&store, "k3", &b.join("vibeos-lint")).unwrap_err();
        assert!(e.message.contains("was not built from these sources (key k3, it says k1)"), "{}", e.message);
        fs::remove_dir_all(store.join("k3")).unwrap();

        let started = std::time::SystemTime::now() - Duration::from_secs(5);
        record_lint_build(&store, "k1", &a, started).unwrap();
        record_lint_build(&store, "k1", &b, started).unwrap();
        for i in 0..LINT_STORE_KEEP + 3 {
            lint_store_publish(&store, &format!("n{i}"), &a.join("vibeos-lint")).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(fs::read_dir(&store).unwrap().count(), LINT_STORE_KEEP + 1, "and the build log");
        let log = fs::read_to_string(store.join(".builds.jsonl")).unwrap();
        let rows: Vec<Value> = log.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(rows.len(), 2, "pruning keeps the build log");
        assert!(rows.iter().all(|r| r["key"] == "k1" && r["seconds_with_queue"].as_u64() >= Some(5)));
        assert_ne!(rows[0]["repo"], rows[1]["repo"]);
        let _ = fs::remove_dir_all(dir);
    }

    /// Real cargo, the three real crate names, every file dated 2001 as a seed leaves it.
    #[test]
    fn a_linter_whose_sources_changed_without_a_newer_date_is_rebuilt() {
        fn broker(repo: &Path) -> Result<PathBuf> {
            let path = repo.join("broker");
            let script = "#!/bin/bash\nwhile [[ $1 != -- ]]; do shift; done; shift\nexec \"${@//@HOST_JOB_CPUS@/1}\"\n";
            let put = ["-c", "printf %s \"$1\" > \"$0\" && chmod 755 \"$0\""];
            assert!(Command::new("sh").args(put).arg(&path).arg(script).status()?.success());
            Ok(path)
        }
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("repo");
        let write = |rel: &str, text: &str| {
            let path = repo.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            let seeded = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
            fs::File::options().write(true).open(&path).unwrap().set_modified(seeded).unwrap();
        };
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        write("rust-toolchain.toml", &fs::read_to_string(real.join("rust-toolchain.toml")).unwrap());
        for f in ["tools/gate-arches.txt", "tools/host-jobs/src/build_policy.rs", "tools/rustconv/rustconv/conventions.py", "tools/vendor-grants.json", "tools/cargo_cell_gen.py"] {
            write(f, "{}");
        }
        let head = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\n");
        write("tools/vibeos-build/Cargo.toml", &head("vibeos-build"));
        write("tools/vibeos-build/Cargo.lock", "version = 4\n");
        write("tools/vibeos-codegen/Cargo.toml", &(head("vibeos-codegen") + "vibeos-build = { path = \"../vibeos-build\" }\n"));
        write("tools/vibeos-codegen/src/lib.rs", "pub use vibeos_build::ANSWER;\n");
        write("tools/vibeos-lint/Cargo.toml", &(head("vibeos-lint") + "vibeos-codegen = { path = \"../vibeos-codegen\" }\n"));
        write(
            "tools/vibeos-lint/Cargo.lock",
            "version = 4\n[[package]]\nname = \"vibeos-build\"\nversion = \"0.1.0\"\n[[package]]\nname = \"vibeos-codegen\"\nversion = \"0.1.0\"\ndependencies = [\"vibeos-build\"]\n[[package]]\nname = \"vibeos-lint\"\nversion = \"0.1.0\"\ndependencies = [\"vibeos-codegen\"]\n",
        );
        write(
            "tools/vibeos-lint/src/main.rs",
            "fn main() { let key = std::env::args().any(|a| a == \"--source-key\"); println!(\"{}\", if key { env!(\"VIBEOS_SOURCE_KEY\") } else { vibeos_codegen::ANSWER }); }\n",
        );
        let store = tmp.path().join("store");
        for answer in ["old", "new", "old"] {
            write("tools/vibeos-build/src/lib.rs", &format!("pub const ANSWER: &str = \"{answer}\";\n"));
            let linter = lint_binary_with(&repo, Some(store.clone()), broker).unwrap();
            let said = Command::new(linter).output().unwrap().stdout;
            assert_eq!(String::from_utf8_lossy(&said).trim(), answer);
        }
        let log = fs::read_to_string(store.join(".builds.jsonl")).unwrap();
        assert_eq!(log.lines().count(), 2, "the third came from the store");
    }

    use super::*;

    #[test]
    fn only_audited_source_checks_can_skip_configure() {
        let mut early = EARLY_SOURCE_CHECKS.map(String::from).into_iter().collect();
        assert!(!needs_configure(Some(&early)));
        early.insert("scan_struct_vs_clang".into());
        assert!(needs_configure(Some(&early)));
        assert!(needs_configure(None));
    }

    #[test]
    fn splitlines_is_pythons() {
        assert_eq!(splitlines("a\nb\r\nc\rd\n"), vec!["a", "b", "c", "d"]);
        assert_eq!(splitlines(""), Vec::<&str>::new());
        assert_eq!(splitlines("x\n\ny"), vec!["x", "", "y"]);
    }

    #[test]
    fn a_shared_failure_or_a_bad_line_fails_every_rule() {
        let names = vec!["a".to_owned(), "b".to_owned()];
        let ok = split_output(
            &Done {
                returncode: 0,
                stdout: "a\tx\nb\ty\na\tz".into(),
                stderr: String::new(),
            },
            &names,
        );
        assert_eq!(ok["a"].stdout, "x\nz");
        assert_eq!(ok["b"].returncode, 0);
        let bad = split_output(
            &Done {
                returncode: 0,
                stdout: "c\tx".into(),
                stderr: String::new(),
            },
            &names,
        );
        assert_eq!(
            bad["a"].stderr,
            "FATAL: vibeos-lint: invalid tagged output: 'c\\tx'"
        );
        let fatal = split_output(
            &Done {
                returncode: 0,
                stdout: String::new(),
                stderr: "FATAL: boom".into(),
            },
            &names,
        );
        assert_eq!(fatal["b"].stderr, "FATAL: vibeos-lint: FATAL: boom");
        assert_eq!(fatal["b"].returncode, 2);
    }

    #[test]
    fn the_shared_cause_needs_every_rule_failed_the_same_way() {
        let names = vec!["a".to_owned(), "b".to_owned()];
        let same: HashMap<String, Done> = names
            .iter()
            .map(|n| {
                (
                    n.clone(),
                    Done::fatal("x\nFATAL: vibeos-lint: no build\n".into()),
                )
            })
            .collect();
        assert_eq!(
            shared_cause(&names, &same),
            Some(("FATAL: vibeos-lint: no build".into(), 2))
        );
        let mut mixed = same.clone();
        mixed.insert("b".into(), Done::fatal("other".into()));
        assert_eq!(shared_cause(&names, &mixed), None);
    }
}

#[test]
fn a_binary_rule_run_holds_no_more_slots_than_it_has_rules() {
    let width = |args: &[&str], cpus| {
        lint_width(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), cpus)
    };
    assert_eq!(width(&["lint", "--rules", "a"], 18), 8);
    assert_eq!(width(&["lint", "--binary-rules", "a", "--arch", "i386"], 18), 1);
    assert_eq!(width(&["lint", "--binary-rules", "a,b"], 18), 2);
    assert_eq!(width(&["lint", "--binary-rules", "a,b,c,d,e,f,g,h,i"], 18), 3);
    assert_eq!(width(&["lint", "--rules", "a"], 2), 2);
}

#[test]
fn the_binary_rules_start_on_any_slot_and_the_source_lint_on_two_and_grows() {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let binary = v(&["vibeos-lint", "--binary-rules", "a,b,c,d", "--arch", "i386"]);
    assert_eq!(lint_cpus_arg(&binary, 18), "1-3");
    assert_eq!(lint_cpus_arg(&binary, 1), "1", "one CPU: nothing to stretch");
    let source = v(&["vibeos-lint", "--root", "/r"]);
    assert_eq!(lint_cpus_arg(&source, 18), "2-8");
    assert_eq!(lint_cpus_arg(&source, 2), "2");
    // Only the lint that reads its width again from the ticket may be given more slots.
    let ticket = |argv| lint_ticket("host-jobs".into(), argv, 18).join(" ");
    assert!(ticket(source).starts_with("host-jobs --kind lint --cpus 2-8 --grow -- vibeos-lint"));
    assert!(ticket(binary).starts_with("host-jobs --kind lint --cpus 1-3 -- vibeos-lint"));
}
