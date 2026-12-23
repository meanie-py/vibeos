"""Cached per-binary lint findings must equal recomputed ones, on a real build dir.

The binary rules memoize each binary's raw findings (vibeos-lint `BinaryContext::memo`,
keyed by the content of every extraction they read). This is the equivalence proof:
`VIBEOS_LINT_FINDINGS_CACHE=0` recomputes everything, and the cache, both while filling
and when hit, must reproduce it byte for byte. If a binary lint ever looks stale, run this
test, or the rule with the variable set to 0.
"""

import errno
import fcntl
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

import pytest

from tests.qemu.cli import rustlints

REPO = Path(__file__).resolve().parents[1]
MEMOIZED = ["scan_ud2", "scan_self_recursive", "scan_flex_array_panic", "scan_export_thunks"]


def _invoke(cache: str, root: Path):
    def run(cmd):
        cmd = list(cmd)
        cmd[cmd.index("--root") + 1] = str(root)
        env = dict(os.environ, VIBEOS_LINT_FINDINGS_CACHE=cache)
        return subprocess.run(cmd, cwd=REPO, env=env, capture_output=True, text=True, timeout=2400)

    return run


# The build tree is live: inside `gate`, check-tooling runs while the same worktree's
# builds rewrite build-<arch>. The passes used to run on it and start over, up to three
# times, when a binary moved under them. Beside three builds that made this one test the
# length of the gate's whole check-tooling stage (988 of 1,174 s, batch 497). So the passes
# read a copy nobody writes, a reflink where the filesystem has them, and any difference
# between them is the cache's.
SETTLED_S = 5.0
FREEZE_WITHIN_S = 900.0
FICLONE = 0x40049409
# What no binary rule opens under build-<arch>. The rest is copied: a list of what they do open
# missed the .cpl and .ocx files one of them reads.
LEFTOVERS = (
    ".obj",
    ".o",
    ".d",
    ".rlib",
    ".rmeta",
    ".h",
    ".c",
    ".cell-cache",
    ".timestamp",
    # A running build writes these the whole time, which would keep the test waiting.
    ".ninja_log",
    ".ninja_deps",
)
# The images flex scans outside it, as the build graph names them (binary/flex.rs).
DECLARED = re.compile(
    r"sdk/lib/rust/target/[\w-]+/[\w.-]+/release/[\w.-]+\.(?:exe|dll|sys|efi)\b", re.ASCII
)


def _stamp(path: Path) -> tuple[int, int, int] | None:
    try:
        st = path.stat()
    except FileNotFoundError:
        return None
    return st.st_ino, st.st_mtime_ns, st.st_size


def _copy(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    with src.open("rb") as r, dst.open("wb") as w:
        try:
            fcntl.ioctl(w.fileno(), FICLONE, r.fileno())
        except OSError as e:
            if e.errno not in (errno.EOPNOTSUPP, errno.EXDEV, errno.EINVAL, errno.ENOTTY):
                raise
            shutil.copyfileobj(r, w)


def _copy_whole(src: Path, dst: Path) -> bool:
    """Copy `src`, unless a build is still writing it: it has the same identity before and
    after, and was last written a while ago."""
    before = _stamp(src)
    if before is None or time.time() - before[1] / 1e9 < SETTLED_S:
        return False
    try:
        _copy(src, dst)
    except FileNotFoundError:
        return False
    return _stamp(src) == before


def _outputs(build: Path) -> list[Path]:
    found = []
    for top, dirs, files in os.walk(build):
        # Cargo's own bookkeeping, thousands of small files.
        dirs[:] = [d for d in dirs if d not in (".fingerprint", "incremental")]
        found += [Path(top, name) for name in files if not name.lower().endswith(LEFTOVERS)]
    return found


def _freeze(repo: Path, arch: str, frozen: Path) -> Path:
    """A root at `frozen` that the binary rules read as they would `repo`, holding still.

    Each file is copied whole, and only a file being written is copied again. Two files may
    come from different moments of a build: every rule judges one binary at a time, and all
    the passes see the same ones. A file a build removes and does not bring back is left out.
    """
    build = Path(f"build-{arch}")
    for shared in ("tools", ".build-tools"):
        frozen.joinpath(shared).symlink_to(repo / shared, target_is_directory=True)
    for manifest in (repo / "sdk/lib/rust").glob("*/Cargo.toml"):
        _copy(manifest, frozen / manifest.relative_to(repo))
    waiting = {build / "build.ninja", *(p.relative_to(repo) for p in _outputs(repo / build))}
    named = False
    deadline = time.monotonic() + FREEZE_WITHIN_S
    while True:
        waiting = {rel for rel in waiting if not _copy_whole(repo / rel, frozen / rel)}
        if not named and build / "build.ninja" not in waiting:
            named = True
            graph = (frozen / build / "build.ninja").read_text(errors="replace")
            images = {Path(rel) for rel in DECLARED.findall(graph)}
            waiting |= {rel for rel in images if (repo / rel).is_file()}
            continue
        if not waiting:
            return frozen
        if time.monotonic() > deadline:
            break
        time.sleep(1)
    gone = {rel for rel in waiting if not (repo / rel).exists()}
    for rel in gone:
        (frozen / rel).unlink(missing_ok=True)
    assert waiting == gone, f"still being written: {sorted(map(str, waiting - gone))[:5]}"
    return frozen


def _triple(cp: subprocess.CompletedProcess):
    return (cp.returncode, cp.stdout, cp.stderr)


# Three passes of four rules over a whole build dir (about 3 min on three slots), the wait
# for a build to finish writing a file, and a possible vibeos-lint bootstrap.
@pytest.mark.timeout(7200)
def test_cached_binary_findings_equal_uncached(tmp_path):
    # A built tree, not just a build dir: `build --headers-only` (which `check` needs)
    # makes build-<arch> with no binaries, and every binary rule then dies FATAL.
    built = [a for a in ("amd64", "i386", "arm64") if (REPO / f"build-{a}/ntoskrnl").is_dir()]
    arch = next((a for a in built if (REPO / f"build-{a}/ntoskrnl/ntoskrnl.exe").is_file()), None)
    assert arch, "needs a built tree (ntoskrnl.exe): ./vibeos-cli build --arch amd64"
    names = [n for n in MEMOIZED if n in rustlints.binary_names(arch)]
    root = tmp_path / "frozen"
    root.mkdir()
    _freeze(REPO, arch, root)
    uncached = rustlints.run_binary(REPO, arch, names, _invoke("0", root))
    for name in names:
        assert "FATAL" not in uncached[name].stderr, uncached[name].stderr
    for state in ("filling", "hitting"):
        cached = rustlints.run_binary(REPO, arch, names, _invoke("1", root))
        for name in names:
            assert _triple(cached[name]) == _triple(uncached[name]), (
                f"{arch} {name}: cached findings differ from uncached ({state})"
            )


def _fixture(tmp_path) -> Path:
    repo = tmp_path / "repo"
    old = time.time() - 60
    for rel, data in {
        "build-amd64/ntoskrnl/ntoskrnl.exe": b"MZ kernel",
        "build-amd64/sdk/libx.a": b"!<arch>",
        "build-amd64/dll/cpl/desk.cpl": b"MZ desk",
        "build-amd64/sdk/x.obj": b"a leftover",
        "build-amd64/build.ninja": b"build sdk/lib/rust/target/smss-cargo/x64/release/smss.exe:\n",
        "sdk/lib/rust/target/smss-cargo/x64/release/smss.exe": b"MZ smss",
        "sdk/lib/rust/smss-rust/Cargo.toml": b"[package]\n",
        "tools/allow.txt": b"",
        ".build-tools/tool": b"",
    }.items():
        path = repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        os.utime(path, (old, old))
    return repo


def _passes(tmp_path, monkeypatch, second_pass):
    """The real test over a stand-in lint that prints the kernel it reads; `second_pass` runs
    before its second pass and returns what that pass writes to stderr."""
    repo = _fixture(tmp_path)
    kernel = repo / "build-amd64/ntoskrnl/ntoskrnl.exe"
    passes = []

    def run_binary(_repo, _arch, names, invoke):
        passes.append(1)
        stderr = second_pass(kernel) if len(passes) == 2 else ""
        with monkeypatch.context() as m:
            m.setattr(subprocess, "run", lambda cmd, **_kw: cmd)
            root = Path(invoke(["lint", "--root", str(repo)])[2])
        out = (root / "build-amd64/ntoskrnl/ntoskrnl.exe").read_text()
        return {n: subprocess.CompletedProcess([], 0, out, stderr) for n in names}

    monkeypatch.setattr(sys.modules[__name__], "REPO", repo)
    monkeypatch.setattr(rustlints, "binary_names", lambda _arch: MEMOIZED)
    monkeypatch.setattr(rustlints, "run_binary", run_binary)
    test_cached_binary_findings_equal_uncached(tmp_path)
    return len(passes)


def test_a_build_that_writes_during_the_passes_changes_nothing(tmp_path, monkeypatch):
    # In place, as ld writes, and replaced, as lld and the artifact store do.
    def rebuild(kernel):
        kernel.write_bytes(b"MZ half")
        (kernel.parent / "new").write_bytes(b"MZ other kernel")
        (kernel.parent / "new").rename(kernel)
        return ""

    assert _passes(tmp_path, monkeypatch, rebuild) == 3


def test_a_wrong_cached_result_is_a_cache_bug(tmp_path, monkeypatch):
    with pytest.raises(AssertionError, match="cached findings differ"):
        _passes(tmp_path, monkeypatch, lambda _kernel: "stale\n")


def test_the_copy_holds_what_the_rules_read_and_waits_for_a_file_being_written(
    tmp_path, monkeypatch
):
    repo = _fixture(tmp_path)
    kernel = repo / "build-amd64/ntoskrnl/ntoskrnl.exe"
    archive = repo / "build-amd64/sdk/libx.a"
    kernel.write_bytes(b"MZ ha")
    sleeps = []

    def sleep(_s):
        # The link ends, and settles; meanwhile a file copied already is rebuilt.
        sleeps.append(kernel.exists())
        old = time.time() - 60
        kernel.write_bytes(b"MZ whole")
        os.utime(kernel, (old, old))
        archive.write_bytes(b"newer")

    monkeypatch.setattr(time, "sleep", sleep)
    frozen = tmp_path / "frozen"
    frozen.mkdir()
    _freeze(repo, "amd64", frozen)
    assert len(sleeps) == 1
    assert (frozen / "build-amd64/ntoskrnl/ntoskrnl.exe").read_bytes() == b"MZ whole"
    assert (frozen / "build-amd64/sdk/libx.a").read_bytes() == b"!<arch>"
    assert (frozen / "build-amd64/dll/cpl/desk.cpl").read_bytes() == b"MZ desk"
    assert not (frozen / "build-amd64/sdk/x.obj").exists()
    smss = "sdk/lib/rust/target/smss-cargo/x64/release/smss.exe"
    assert (frozen / smss).read_bytes() == b"MZ smss"
    assert (frozen / "sdk/lib/rust/smss-rust/Cargo.toml").is_file()
    assert (frozen / "tools/allow.txt").is_file() and (frozen / ".build-tools/tool").is_file()


def test_a_file_that_is_never_whole_is_named(tmp_path, monkeypatch):
    repo = _fixture(tmp_path)
    (repo / "build-amd64/ntoskrnl/ntoskrnl.exe").write_bytes(b"MZ ha")
    monkeypatch.setattr(sys.modules[__name__], "FREEZE_WITHIN_S", 0.0)
    frozen = tmp_path / "frozen"
    frozen.mkdir()
    with pytest.raises(AssertionError, match=r"still being written.*ntoskrnl\.exe"):
        _freeze(repo, "amd64", frozen)
