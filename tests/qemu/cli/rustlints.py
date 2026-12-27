"""Provision the host linter and demultiplex its single shared invocation."""

from __future__ import annotations

import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
from collections.abc import Callable
from pathlib import Path

from tools.source_walk import source_files

from . import hostjobs, land

SENTINEL = "VIBEOS_LINT"

# Waiting on another process's linter build: name it after this long, give up after this long
# (below pytest's 600 s timeout, so the failure says who held it).
LOCK_REPORT_S = 60.0
LOCK_GIVE_UP_S = 480.0


def lock_holders(path: Path) -> list[str]:
    """`pid command` of each process holding a lock on `path`, from /proc/locks."""
    try:
        st = path.stat()
        rows = Path("/proc/locks").read_text().splitlines()
    except OSError:
        return []
    want = f"{os.major(st.st_dev):02x}:{os.minor(st.st_dev):02x}:{st.st_ino}"
    held = []
    for row in rows:
        fields = row.split()
        if "->" in fields:  # a waiter, not a holder
            continue
        if len(fields) >= 6 and fields[5] == want:
            pid = fields[4]
            try:
                cmd = (
                    Path(f"/proc/{pid}/cmdline").read_bytes().replace(b"\0", b" ").decode().strip()
                )
            except OSError:
                cmd = "?"
            held.append(f"{pid} {cmd[:300]}")
    return held


def at_work(holders: list[str]) -> bool:
    """Whether a holder has a child process: the build it holds the lock for, or its place in the
    queue for one. On a full host a `check` queued 8 minutes there (2026-12-26)."""
    for holder in holders:
        for task in Path("/proc", holder.split()[0], "task").glob("*/children"):
            try:
                if task.read_text().strip():
                    return True
            except OSError:
                continue  # it ended meanwhile
    return False


def lock_exclusive(lock, path: Path) -> None:
    """flock(LOCK_EX) that names its holder after LOCK_REPORT_S and fails loud at LOCK_GIVE_UP_S,
    unless the holder is at work."""
    start = time.monotonic()
    reported = False
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return
        except BlockingIOError:
            pass
        waited = time.monotonic() - start
        if waited >= LOCK_GIVE_UP_S and not at_work(lock_holders(path)):
            raise RuntimeError(
                f"vibeos-lint: waited {waited:.0f} s for {path}; held by: "
                f"{'; '.join(lock_holders(path)) or 'unknown'}"
            )
        if waited >= LOCK_REPORT_S and not reported:
            reported = True
            holders = lock_holders(path)
            work = " (building the lint tool, or waiting for a slot to)" if at_work(holders) else ""
            print(
                f"[rustlints] waiting {waited:.0f} s for {path}; held by: "
                f"{'; '.join(holders) or 'unknown'}{work}",
                file=sys.stderr,
                flush=True,
            )
        time.sleep(0.5)


def lint_store() -> Path | None:
    """The host's built vibeos-lint binaries by source fingerprint (cli_check.rs lint_store):
    `VIBEOS_LINT_BIN_STORE`, else ~/.cache/vibeos/lint-bin; `0` turns it off."""
    v = os.environ.get("VIBEOS_LINT_BIN_STORE")
    if v == "0":
        return None
    if v:
        return Path(v)
    home = os.environ.get("HOME")
    return Path(home) / ".cache/vibeos/lint-bin" if home else None


def drop_own_fingerprints(target_dir: Path) -> None:
    """Make cargo rebuild our own crates whatever their dates (cli_check.rs
    drop_own_fingerprints has the incident)."""
    for crate in ("vibeos-lint", "vibeos-codegen", "vibeos-build"):
        # cargo 1.92's folders, and 1.100's
        for units in (f".fingerprint/{crate}-*", f"build/{crate}/*/fingerprint"):
            for entry in (target_dir / "release").glob(units):
                shutil.rmtree(entry)


def require_source_key(binary: Path, key: str, what: str) -> None:
    """Fail unless `binary` was built from the sources `key` names (cli_check.rs)."""
    cp = subprocess.run([str(binary), "--source-key"], capture_output=True, text=True)
    said = cp.stdout.strip()
    if cp.returncode or said != key:
        raise RuntimeError(
            f"vibeos-lint: {what} was not built from these sources "
            f"(key {key}, it says {said or 'nothing'})"
        )


def store_fetch(store: Path, key: str, target: Path) -> bool:
    """Copy the stored binary for `key` to `target` (cli_check.rs lint_store_fetch)."""
    entry = store / key
    if not entry.exists():
        return False
    try:
        want = (entry / "vibeos-lint.sha256").read_text().strip()
    except OSError as e:
        raise RuntimeError(f"vibeos-lint store entry {entry} has no digest ({e}); delete it") from e
    data = (entry / "vibeos-lint").read_bytes()
    if hashlib.sha256(data).hexdigest() != want:
        raise RuntimeError(f"vibeos-lint store entry {entry} does not match its digest; delete it")
    temporary = target.with_suffix(f".{os.getpid()}.tmp")
    try:
        temporary.write_bytes(data)
        temporary.chmod(0o755)
        require_source_key(temporary, key, f"store entry {entry} (delete it)")
        temporary.replace(target)
    finally:
        temporary.unlink(missing_ok=True)
    os.utime(entry / "vibeos-lint.sha256")  # most recently used
    return True


def store_publish(store: Path, key: str, built: Path) -> None:
    """Store `built` under `key`, whole or not at all (cli_check.rs lint_store_publish; the
    Rust side keeps the store to its size)."""
    store.mkdir(parents=True, exist_ok=True)
    entry = store / key
    if entry.exists():
        return
    staging = store / f".{key}.{os.getpid()}.py.tmp"
    try:
        staging.mkdir()
        data = built.read_bytes()
        (staging / "vibeos-lint").write_bytes(data)
        (staging / "vibeos-lint.sha256").write_text(hashlib.sha256(data).hexdigest())
        try:
            staging.rename(entry)
        except OSError:
            pass  # another worktree published it first
    finally:
        if staging.exists():
            for f in staging.iterdir():
                f.unlink()
            staging.rmdir()


def record_build(store: Path, key: str, repo: Path, started: float) -> None:
    """One line per compile (cli_check.rs record_lint_build)."""
    row = {
        "key": key,
        "repo": str(repo),
        "started_s": int(started),
        "seconds_with_queue": int(time.time() - started),
        "door": "python",
    }
    store.mkdir(parents=True, exist_ok=True)
    with (store / ".builds.jsonl").open("a") as log:
        log.write(json.dumps(row) + "\n")


def ensure(repo: Path) -> Path:
    source = repo / "tools/vibeos-lint"
    codegen = repo / "tools/vibeos-codegen"
    build_library = repo / "tools/vibeos-build"
    target = repo / ".cache/vibeos-lint/vibeos-lint"
    target.parent.mkdir(parents=True, exist_ok=True)

    def fingerprint() -> str:
        files = [
            source / "Cargo.toml",
            source / "Cargo.lock",
            codegen / "Cargo.toml",
            build_library / "Cargo.toml",
            build_library / "Cargo.lock",
            repo / "tools/host-jobs/src/build_policy.rs",
            repo / "tools/gate-arches.txt",
            *sorted(source_files(build_library / "src", "*")),
            *sorted(source_files(codegen / "src", "*")),
            repo / "rust-toolchain.toml",
            repo / "tools/rustconv/rustconv/conventions.py",
            repo / "tools/vendor-grants.json",
            repo / "tools/cargo_cell_gen.py",
            *sorted(source_files(source / "src")),
        ]
        digest = hashlib.sha256()
        for path in files:
            digest.update(str(path.relative_to(repo)).encode() + b"\0" + path.read_bytes() + b"\0")
        return digest.hexdigest()

    stamp = target.with_suffix(".sha256")
    with target.with_suffix(".lock").open("w") as lock:
        lock_exclusive(lock, target.with_suffix(".lock"))
        key = fingerprint()
        if target.is_file() and stamp.is_file() and stamp.read_text() == key:
            return target
        store = lint_store()
        if store is not None and store_fetch(store, key, target):
            stamp.write_text(key)
            return target
        env = {
            k: v
            for k, v in os.environ.items()
            if k
            not in {
                "RUSTUP_TOOLCHAIN",
                "RUSTC_WRAPPER",
                "CARGO_BUILD_RUSTC_WRAPPER",
                "CARGO_BUILD_TARGET",
                "RUSTFLAGS",
                "CARGO_ENCODED_RUSTFLAGS",
                "RUSTC_BOOTSTRAP",
            }
        }
        env["VIBEOS_SOURCE_KEY"] = key
        build = target.parent / "target"
        drop_own_fingerprints(build)
        cmd = [
            str(hostjobs.ensure(repo)),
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
            "--jobs",
            "@HOST_JOB_CPUS@",
            "--manifest-path",
            str(source / "Cargo.toml"),
            "--target-dir",
            str(build),
        ]
        started = time.time()
        cp = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
        artifact = build / "release/vibeos-lint"
        if cp.returncode or not artifact.is_file():
            raise RuntimeError(f"vibeos-lint bootstrap failed: {cp.stderr}")
        if fingerprint() != key:
            raise RuntimeError(
                "vibeos-lint sources changed during bootstrap; rerun after edits finish"
            )
        require_source_key(artifact, key, "the binary cargo just built")
        temporary = target.with_suffix(f".{os.getpid()}.tmp")
        try:
            temporary.write_bytes(artifact.read_bytes())
            temporary.chmod(0o755)
            temporary.replace(target)
            stamp.write_text(key)
        finally:
            temporary.unlink(missing_ok=True)
        if store is not None:
            record_build(store, key, repo, started)
            store_publish(store, key, target)
    return target


def prebuild(test_files: list[Path], repo: Path) -> None:
    """Build the linter once, at collection, when any collected test file uses it.

    `ensure` builds on first use, which made the FIRST test to ask pay the bootstrap inside
    its own pytest-timeout budget (300 s): under host load the queued release build ran
    past it and that one test failed, three times on 2026-12-13, while every later test
    passed in milliseconds. Collection hooks run before any test's timer starts, and the
    file lock already makes concurrent xdist workers build once. A failed build is left for
    the tests to report (each calls `ensure` and fails loud with the cargo error).
    """
    if not any(
        f.is_file() and "rustlints" in f.read_text(errors="replace") for f in set(test_files)
    ):
        return
    try:
        ensure(repo)
    except RuntimeError as e:
        print(f"vibeos-lint prebuild failed; the tests that need it will report it: {e}")


_REGISTRY: dict[Path, frozenset[str]] = {}


def registry(repo: Path) -> frozenset[str]:
    """The native rules, as the binary's own registry lists them (`--list-rules`). The one
    source: a hand-kept copy here (PORTED) went stale for every new rule, and missing it
    red-lit check-tooling for rules that passed check (282, 2026-12-06)."""
    repo = repo.resolve()
    if repo not in _REGISTRY:
        listed = subprocess.run(
            [str(ensure(repo)), "--list-rules"], check=True, capture_output=True, text=True
        ).stdout.split()
        _REGISTRY[repo] = frozenset(listed)
    return _REGISTRY[repo]


def split_output(
    cp: subprocess.CompletedProcess, names: list[str]
) -> dict[str, subprocess.CompletedProcess]:
    """A shared failure invalidates all requested plugins, even with partial output."""
    lines: dict[str, list[str]] = {name: [] for name in names}
    error = ""
    if cp.returncode or any(
        line.startswith(("FATAL:", "Traceback (most recent call last):"))
        for line in cp.stderr.splitlines()
    ):
        error = cp.stderr or f"shared scanner exited {cp.returncode}"
    else:
        for line in cp.stdout.splitlines():
            name, tab, finding = line.partition("\t")
            if not tab or name not in lines or not finding:
                error = f"invalid tagged output: {line!r}"
                break
            lines[name].append(finding)
    return {
        name: subprocess.CompletedProcess(
            [SENTINEL, name],
            2 if error else 0,
            "" if error else "\n".join(findings),
            f"FATAL: vibeos-lint: {error}" if error else "",
        )
        for name, findings in lines.items()
    }


def run_many(
    repo: Path, names: list[str], invoke: Callable[[list[str]], subprocess.CompletedProcess]
) -> dict[str, subprocess.CompletedProcess]:
    try:
        runner = ensure(repo)
        command = [str(runner), "--root", str(repo), "--rules", ",".join(names)]
        if "py-syntax" in names:
            command.extend(["--python", sys.executable])
        if "ruff" in names:
            from .lints import _ruff_bin

            ruff = _ruff_bin()
            if ruff is None:
                raise RuntimeError("ruff is unavailable (not in the venv beside this python)")
            command.extend(["--ruff", ruff])
        if "shellcheck" in names:
            from .lints import _shellcheck_bin

            shellcheck = _shellcheck_bin()
            if shellcheck is None:
                raise RuntimeError("shellcheck is unavailable")
            command.extend(["--shellcheck", shellcheck])
        cp = invoke([str(hostjobs.ensure(repo)), "--kind", "lint", "--", *command])
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        cp = subprocess.CompletedProcess([], 2, "", f"FATAL: {error}")
    return split_output(cp, names)


BINARY_RULES = (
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
)

# The rules about the kernel or its boot media (cli_check.rs KERNEL_RULES).
KERNEL_RULES = ("sacred_primitives", "boot_drivers_installed")

# Post-link rules only `check --strict --scope arch` runs, never build's post-build step
# (cli_check.rs STRICT_BINARY_RULES).
STRICT_BINARY_RULES = ("scan_import_shadows",)


def has_kernel(arch: str) -> bool:
    """Exactly the arches that boot (vibeos_build::has_kernel); i386 is user mode only."""
    return arch in land.FULL_ARCHES


def built_image(arch: str) -> str:
    """The image under build-<arch> that says it is built (vibeos_build::built_image)."""
    return "ntoskrnl/ntoskrnl.exe" if has_kernel(arch) else "dll/ntdll/ntdll.dll"


def binary_names(arch: str) -> list[str]:
    return [
        name
        for name in BINARY_RULES
        if (name != "scan_export_thunks" or arch == "amd64")
        and (name != "scan_xchg_ebx_deref" or arch == "i386")
        and (name not in KERNEL_RULES or has_kernel(arch))
    ]


def run_binary(
    repo: Path,
    arch: str,
    names: list[str],
    invoke: Callable[[list[str]], subprocess.CompletedProcess],
) -> dict[str, subprocess.CompletedProcess]:
    """Validate the complete native response before publishing any stage coverage."""
    try:
        runner = ensure(repo)
        cmd = [
            str(runner),
            "--root",
            str(repo),
            "--binary-rules",
            ",".join(names),
            "--arch",
            arch,
            "--python",
            sys.executable,
        ]
        cp = invoke(cmd)
        return split_binary_output(cp, names)
    except (OSError, RuntimeError, subprocess.SubprocessError, ValueError, TypeError) as error:
        return {
            name: subprocess.CompletedProcess(
                [SENTINEL, name], 2, "", f"FATAL: vibeos-lint: {error}"
            )
            for name in names
        }


def split_binary_output(
    cp: subprocess.CompletedProcess, names: list[str]
) -> dict[str, subprocess.CompletedProcess]:
    """Reject malformed or partial envelopes before publishing any coverage."""
    if cp.returncode:
        raise RuntimeError(cp.stderr or cp.stdout or f"shared scanner exited {cp.returncode}")
    records = json.loads(cp.stdout)
    if not isinstance(records, dict) or set(records) != set(names):
        raise ValueError("binary scanner returned incomplete or unexpected coverage")
    result = {}
    for name in names:
        record = records[name]
        if (
            not isinstance(record, dict)
            or set(record) != {"stdout", "stderr", "returncode"}
            or not isinstance(record["stdout"], str)
            or not isinstance(record["stderr"], str)
            or type(record["returncode"]) is not int
            or record["returncode"] not in {0, 1, 2, 3}
        ):
            raise ValueError(f"invalid binary scanner record for {name}")
        result[name] = subprocess.CompletedProcess(
            [SENTINEL, name], record["returncode"], record["stdout"], record["stderr"]
        )
    return result


def standalone(args, repo: Path) -> int:
    """Bootstrap and display native diagnostics without duplicating check logic."""
    if not args.list_rules and (not args.rules or not args.arch):
        print("lint requires --rules and --arch, or --list-rules", file=sys.stderr)
        return 2
    try:
        runner = ensure(repo)
        if args.list_rules:
            return subprocess.run([str(runner), "--list-binary-rules"], check=False).returncode
        from .archcfg import base_arch

        names = args.rules.split(",")
        cmd = [
            str(runner),
            "--root",
            str(repo),
            "--binary-rules",
            args.rules,
            "--arch",
            base_arch(args.arch),
            "--python",
            sys.executable,
        ]
        for path in args.path:
            cmd += ["--path", path]
        if args.build_dir:
            cmd += ["--build-dir", str(Path(args.build_dir).absolute())]
        if args.crates:
            cmd += ["--crates", args.crates]
        if args.target:
            cmd += ["--target", args.target]
        for package in args.package:
            cmd += ["--package", package]
        if args.include_declarations:
            cmd += ["--include-declarations"]
        if getattr(args, "update_baseline", False):
            cmd += ["--update-baseline"]
        if args.explain is not None:
            cmd += ["--explain", args.explain]
            return subprocess.run(cmd, cwd=repo, check=False).returncode
        results = split_binary_output(
            subprocess.run(cmd, cwd=repo, capture_output=True, text=True), names
        )
        for result in results.values():
            print(result.stdout, end="")
            print(result.stderr, end="", file=sys.stderr)
        return max((r.returncode for r in results.values()), default=2)
    except (OSError, RuntimeError, subprocess.SubprocessError, ValueError, TypeError) as error:
        print(f"FATAL: native lint: {error}", file=sys.stderr)
        return 2
