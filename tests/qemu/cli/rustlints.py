"""Provision the host linter and demultiplex its single shared invocation."""

from __future__ import annotations

import fcntl
import hashlib
import json
import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

from tools.source_walk import source_files

from . import hostjobs

SENTINEL = "VIBEOS_LINT"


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
        fcntl.flock(lock, fcntl.LOCK_EX)
        key = fingerprint()
        if target.is_file() and stamp.is_file() and stamp.read_text() == key:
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
        build = target.parent / "target"
        cmd = [
            str(hostjobs.ensure(repo)),
            "--kind",
            "lint",
            "--",
            "cargo",
            "build",
            "--offline",
            "--locked",
            "--release",
            "--jobs",
            "1",
            "--manifest-path",
            str(source / "Cargo.toml"),
            "--target-dir",
            str(build),
        ]
        cp = subprocess.run(cmd, cwd=repo, env=env, capture_output=True, text=True)
        artifact = build / "release/vibeos-lint"
        if cp.returncode or not artifact.is_file():
            raise RuntimeError(f"vibeos-lint bootstrap failed: {cp.stderr}")
        if fingerprint() != key:
            raise RuntimeError(
                "vibeos-lint sources changed during bootstrap; rerun after edits finish"
            )
        temporary = target.with_suffix(f".{os.getpid()}.tmp")
        try:
            temporary.write_bytes(artifact.read_bytes())
            temporary.chmod(0o755)
            temporary.replace(target)
            stamp.write_text(key)
        finally:
            temporary.unlink(missing_ok=True)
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
)

# Post-link rules only `check --strict --scope arch` runs, never build's post-build step
# (cli_check.rs STRICT_BINARY_RULES).
STRICT_BINARY_RULES = ("scan_import_shadows",)


def binary_names(arch: str) -> list[str]:
    return [
        name
        for name in BINARY_RULES
        if (name != "scan_export_thunks" or arch == "amd64")
        and (name != "scan_xchg_ebx_deref" or arch == "i386")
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
