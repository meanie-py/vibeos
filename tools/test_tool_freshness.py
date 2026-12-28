"""Our tools are rebuilt when their sources change, even when every file is dated 2001.

`build --seed` dates unchanged sources to 2001 and cargo judges a path crate by file dates, so
after a merge and a seed cargo kept a vibeos-lint built from the old sources. The bootstrap
stamped it with the new sources' key and published it to every worktree, one rule short
(2026-12-21). Real cargo runs here, on crates small enough to build in a second.
"""

from __future__ import annotations

import fcntl
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

import pytest

from tests.qemu.cli import rustlints
from tools.source_walk import source_files

REPO = Path(__file__).resolve().parents[1]
CRATES = ("vibeos-build", "vibeos-bench", "vibeos-codegen", "vibeos-lint", "vibeos-test")
SEEDED = 1_000_000_000  # cli_seed.rs OLD


def date_all_old(repo: Path) -> None:
    for path in repo.rglob("*"):
        if ".cache" not in path.parts:
            os.utime(path, (SEEDED, SEEDED))


def set_answer(repo: Path, answer: str) -> None:
    """Change only a library, as a merge would, then seed. vibeos-bench has its own; the
    others print vibeos-build's, so a stale dependency shows as well as a stale tool."""
    for crate in ("vibeos-build", "vibeos-bench"):
        lib = repo / "tools" / crate / "src/lib.rs"
        lib.write_text(f'pub const ANSWER: &str = "{answer}";\n')
    date_all_old(repo)


@pytest.fixture
def repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    for name in (
        "VIBEOS_LINT_BIN_STORE",
        "VIBEOS_TEST_BIN_STORE",
        "VIBEOS_CODEGEN_BIN_STORE",
        "VIBEOS_BUILD_BIN_STORE",
    ):
        monkeypatch.setenv(name, str(tmp_path / "store" / name))
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.setenv("VIBEOS_IN_HOLD", "1")  # not the host's quiet time, but the test's own
    root = tmp_path / "repo"
    for name in ("rust-toolchain.toml", "tools/vendor-grants.json", "tools/gate-arches.txt"):
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_bytes((REPO / name).read_bytes())
    for name in (
        "tools/host-jobs/src/build_policy.rs",
        "tools/rustconv/rustconv/conventions.py",
        "tools/cargo_cell_gen.py",
    ):
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text("{}")
    for name in ("test-infra", "build-infra", "bench-infra", "codegen"):
        (root / "tools" / name).write_bytes((REPO / "tools" / name).read_bytes())
        (root / "tools" / name).chmod(0o755)
    for crate in CRATES:
        (root / "tools" / crate / "src").mkdir(parents=True)
    set_answer(root, "old")
    for crate in CRATES:
        home = root / "tools" / crate
        own = crate in ("vibeos-build", "vibeos-bench")
        lib = crate.replace("-", "_") if own else "vibeos_build"
        dep = "" if own else 'vibeos-build = { path = "../vibeos-build" }\n'
        (home / "Cargo.toml").write_text(
            f'[package]\nname = "{crate}"\nversion = "0.1.0"\nedition = "2021"\n'
            f"[workspace]\n[dependencies]\n{dep}"
        )
        (home / "src/main.rs").write_text(
            "fn main() {\n"
            '    let key = std::env::args().any(|a| a == "--source-key");\n'
            '    let built = option_env!("VIBEOS_SOURCE_KEY").unwrap_or("none");\n'
            f'    println!("{{}}", if key {{ built }} else {{ {lib}::ANSWER }});\n}}\n'
        )
        subprocess.run(
            ["cargo", "generate-lockfile", "--offline", "--manifest-path", home / "Cargo.toml"],
            cwd=root,
            check=True,
            capture_output=True,
        )
    date_all_old(root)
    return root


def answer(*cmd: str | Path) -> str:
    cp = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    assert cp.returncode == 0, cp.stderr
    return cp.stdout.strip()


@pytest.mark.parametrize("launcher", ["test-infra", "build-infra", "bench-infra", "codegen"])
def test_a_launcher_rebuilds_sources_that_changed_without_a_newer_date(
    repo: Path, launcher: str
) -> None:
    tool = repo / "tools" / launcher
    assert answer(tool) == "old"
    set_answer(repo, "new")
    assert answer(tool) == "new"
    set_answer(repo, "old")
    assert answer(tool) == "old", "and back again, whether built or taken from a store"


def test_launchers_sharing_a_target_dir_build_one_at_a_time(repo: Path) -> None:
    """Each removes fingerprints there first, which cargo's own lock does not cover."""
    held = repo / ".cache/vibeos-build/target.lock"
    held.parent.mkdir(parents=True, exist_ok=True)
    tools = [repo / "tools" / name for name in ("test-infra", "build-infra")]
    with held.open("w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        waiting = [subprocess.Popen([t], stdout=subprocess.PIPE, text=True) for t in tools]
        time.sleep(2)
        assert [p.poll() for p in waiting] == [None, None]
        assert not (repo / ".cache/vibeos-build/target/release").exists()
    assert [p.communicate(timeout=120)[0].strip() for p in waiting] == ["old", "old"]


@pytest.mark.parametrize("launcher", ["test-infra", "build-infra", "codegen"])
def test_an_embedded_file_from_outside_the_crate_is_in_the_key(repo: Path, launcher: str) -> None:
    lib = repo / "tools/vibeos-build/src/lib.rs"
    lib.write_text('pub const ANSWER: &str = include_str!("../../gate-arches.txt");\n')
    for arch in ("amd64", "arm64"):
        (repo / "tools/gate-arches.txt").write_text(arch)
        date_all_old(repo)
        assert answer(repo / "tools" / launcher) == arch


def test_codegen_stops_when_a_file_its_key_names_is_missing(repo: Path) -> None:
    """Skipping it left the key blind to that file, with only a line on stderr."""
    (repo / "tools/vendor-grants.json").unlink()
    run = subprocess.run([repo / "tools/codegen"], capture_output=True, text=True, timeout=120)
    assert run.returncode != 0 and "vendor-grants.json" in run.stderr


def broker(repo: Path) -> Path:
    """host-jobs, reduced to running its command on one slot."""
    path = repo / ".cache/broker"
    path.parent.mkdir(exist_ok=True)
    path.write_text(
        '#!/bin/bash\nwhile [[ $1 != -- ]]; do shift; done; shift\nexec "${@//@HOST_JOB_CPUS@/1}"\n'
    )
    path.chmod(0o755)
    return path


def test_the_linter_is_rebuilt_and_a_store_entry_from_other_sources_is_refused(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(rustlints.hostjobs, "ensure", broker)
    store = Path(os.environ["VIBEOS_LINT_BIN_STORE"])
    linter = rustlints.ensure(repo)
    assert answer(linter) == "old"
    old_key = answer(linter, "--source-key")
    set_answer(repo, "new")
    assert answer(rustlints.ensure(repo)) == "new"
    new_key = answer(linter, "--source-key")
    assert old_key != new_key
    rows = [json.loads(r) for r in (store / ".builds.jsonl").read_text().splitlines()]
    assert [r["key"] for r in rows] == [old_key, new_key]

    # The published fault: a whole, correctly digested binary, filed under other sources.
    for name in ("vibeos-lint", "vibeos-lint.sha256"):
        (store / new_key / name).write_bytes((store / old_key / name).read_bytes())
    linter.unlink()
    with pytest.raises(RuntimeError, match="was not built from these sources"):
        rustlints.ensure(repo)
    assert not linter.exists()


def no_cargo(tmp_path: Path) -> dict[str, str]:
    """An environment in which building anything fails."""
    stub = tmp_path / "no-cargo/cargo"
    stub.parent.mkdir()
    stub.write_text("#!/bin/sh\necho 'cargo ran' >&2\nexit 1\n")
    stub.chmod(0o755)
    return dict(os.environ, PATH=f"{stub.parent}:{os.environ['PATH']}")


@pytest.mark.parametrize("launcher", ["test-infra", "build-infra", "bench-infra", "codegen"])
def test_in_a_quiet_time_a_launcher_compiles_only_for_the_lane_whose_slot_it_is(
    repo: Path, tmp_path: Path, launcher: str
) -> None:
    """A `fmt` in a tree just moved to a new master compiled the CLI in a measurement."""
    tool = repo / "tools" / launcher
    assert answer(tool) == "old"
    hold = tmp_path / "home/vibeos-rust-staging/handoff/BUILD-HOLD"
    hold.parent.mkdir(parents=True)
    hold.write_text("quiet until CRT is done\nmore\n")
    set_at = time.time() - (3 * 60 + 25) * 60 - 5
    os.utime(hold, (set_at, set_at))
    env = no_cargo(tmp_path) | {"HOME": str(tmp_path / "home"), "VIBEOS_IN_HOLD": ""}

    def call(*args: str, **more: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run([tool, *args], env=env | more, capture_output=True, text=True)

    built = call()
    assert (built.returncode, built.stdout.strip()) == (0, "old"), built.stderr
    set_answer(repo, "new")
    refused = call()
    assert refused.returncode == 2 and "cargo ran" not in refused.stderr
    assert "quiet until CRT is done" in refused.stderr and "VIBEOS_IN_HOLD=1" in refused.stderr
    assert re.search(r"set 3 h 2[5-9] min ago", refused.stderr), refused.stderr
    assert "cargo ran" not in call("cli", "fmt").stderr
    for command in ("kill", "ps", "host-status"):  # boots go on during a gate
        assert ("cargo ran" in call("cli", command).stderr) == (launcher == "test-infra")
    assert "cargo ran" in call(VIBEOS_IN_HOLD="1").stderr, "the lane with the slot"
    hold.unlink()
    assert "cargo ran" in call().stderr, "the hold is over"


def test_a_worktree_takes_the_generator_another_built(repo: Path, tmp_path: Path) -> None:
    assert answer(repo / "tools/codegen") == "old"
    other = tmp_path / "other"
    shutil.copytree(repo, other, ignore=shutil.ignore_patterns(".cache"))
    cp = subprocess.run(
        [other / "tools/codegen"], env=no_cargo(tmp_path), capture_output=True, text=True
    )
    assert (cp.returncode, cp.stdout.strip()) == (0, "old"), cp.stderr


def test_the_generator_is_not_rebuilt_for_newer_dates_alone(repo: Path, tmp_path: Path) -> None:
    """Switching a branch away and back dates its files now; the sources are the same."""
    tool = repo / "tools/codegen"
    assert answer(tool) == "old"
    for path in source_files(repo / "tools"):
        os.utime(path)
    env = no_cargo(tmp_path) | {"VIBEOS_CODEGEN_BIN_STORE": "0"}
    cp = subprocess.run([tool], env=env, capture_output=True, text=True)
    assert (cp.returncode, cp.stdout.strip()) == (0, "old"), cp.stderr


def test_a_generator_store_entry_that_is_wrong_is_refused(repo: Path) -> None:
    tool, store = repo / "tools/codegen", Path(os.environ["VIBEOS_CODEGEN_BIN_STORE"])
    answer(tool)
    (old_key,) = (p.name for p in store.iterdir())
    set_answer(repo, "new")
    answer(tool)
    (new_key,) = (p.name for p in store.iterdir() if p.name != old_key)
    for name in ("vibeos-codegen", "vibeos-codegen.sha256"):
        (store / new_key / name).write_bytes((store / old_key / name).read_bytes())
    for path in (repo / ".cache/vibeos-codegen/bin").iterdir():
        path.unlink()
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode == 2 and "was not built from the sources it is filed under" in cp.stderr
    (store / new_key / "vibeos-codegen").write_bytes(b"cut short")
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode == 2 and "does not match its digest" in cp.stderr


def test_a_generator_store_entry_pruned_while_it_is_copied_is_built_instead(
    repo: Path, tmp_path: Path
) -> None:
    tool, store = repo / "tools/codegen", Path(os.environ["VIBEOS_CODEGEN_BIN_STORE"])
    answer(tool)
    (key,) = (p.name for p in store.iterdir())
    (copy,) = (repo / ".cache/vibeos-codegen/bin").iterdir()
    copy.unlink()
    # Another worktree's pruning, between the launcher's look at the entry and its copy.
    stub, ran = tmp_path / "pruned/cp", tmp_path / "pruned/ran"
    stub.parent.mkdir()
    stub.write_text(
        f"#!/bin/sh\nif [ ! -e '{ran}' ]; then touch '{ran}'; rm -r '{store / key}'; fi\n"
        f'exec {shutil.which("cp")} "$@"\n'
    )
    stub.chmod(0o755)
    env = dict(os.environ, PATH=f"{stub.parent}:{os.environ['PATH']}")
    cp = subprocess.run([tool], env=env, capture_output=True, text=True)
    assert (cp.returncode, cp.stdout.strip()) == (0, "old"), cp.stderr
    assert ran.exists() and (store / key / "vibeos-codegen").is_file(), "published again"


def test_a_generator_source_missing_from_the_key_is_an_error(repo: Path) -> None:
    tool = repo / "tools/codegen"
    answer(tool)
    (repo / "tools/vibeos-build/Cargo.lock").unlink()
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode != 0 and "vibeos-build/Cargo.lock" in cp.stderr


def test_the_real_generator_serves_the_checkout_that_calls_it(tmp_path: Path) -> None:
    """A stored copy was compiled in some other worktree, whose path is baked into it. Every
    command must read the caller's files, `winetest-pair` too, which ignored `--root`."""
    subprocess.run([REPO / "tools/codegen", "--help"], check=True, capture_output=True, timeout=900)
    (binary,) = (REPO / ".cache/vibeos-codegen/bin").glob("vibeos-codegen-*")
    pairs = tmp_path / "tools/payloads/winetest-pairs.toml"
    pairs.parent.mkdir(parents=True)
    pairs.write_text("this is not toml: it is the caller's own file")
    env = dict(os.environ, VIBEOS_CODEGEN_CHECKOUT=str(tmp_path))
    cp = subprocess.run(
        [binary, "winetest-pair", "--all", "--check"], env=env, capture_output=True, text=True
    )
    assert cp.returncode != 0 and "winetest-pairs.toml" in cp.stderr, cp.stdout + cp.stderr


def test_no_generator_command_falls_back_to_the_worktree_that_compiled_it() -> None:
    """Outside tests, only `checkout` may name the compile-time path."""
    found = []
    for path in sorted(source_files(REPO / "tools/vibeos-codegen/src")):
        if path.name == "tests.rs":
            continue
        text = re.split(
            r"#\[cfg\(test\)\]\n(?:#\[.*\]\n)*(?:mod|(?:pub(?:\(crate\))? )?fn) ", path.read_text()
        )[0]
        found += [path.name] * text.count('env!("CARGO_MANIFEST_DIR")')
    assert found == ["lib.rs"]


def test_a_harness_store_entry_from_other_sources_is_refused(repo: Path) -> None:
    tool, store = repo / "tools/test-infra", Path(os.environ["VIBEOS_TEST_BIN_STORE"])
    old_key = answer(tool, "--source-key")
    set_answer(repo, "new")
    new_key = answer(tool, "--source-key")
    for name in ("vibeos-test", "vibeos-test.sha256"):
        (store / new_key / name).write_bytes((store / old_key / name).read_bytes())
    (repo / ".cache/vibeos-test/vibeos-test").unlink()
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode == 2 and "was not built from the sources it is filed under" in cp.stderr


def test_a_worktree_takes_the_build_tool_another_built_and_refuses_a_wrong_entry(
    repo: Path, tmp_path: Path
) -> None:
    tool, store = repo / "tools/build-infra", Path(os.environ["VIBEOS_BUILD_BIN_STORE"])
    old_key = answer(tool, "--source-key")
    other = tmp_path / "other"
    shutil.copytree(repo, other, ignore=shutil.ignore_patterns(".cache"))
    cp = subprocess.run(
        [other / "tools/build-infra"], env=no_cargo(tmp_path), capture_output=True, text=True
    )
    assert (cp.returncode, cp.stdout.strip()) == (0, "old"), cp.stderr

    set_answer(repo, "new")
    new_key = answer(tool, "--source-key")
    assert sorted(p.name for p in store.iterdir()) == sorted([old_key, new_key])
    for name in ("vibeos-build", "vibeos-build.sha256"):
        (store / new_key / name).write_bytes((store / old_key / name).read_bytes())
    (repo / ".cache/vibeos-build/vibeos-build").unlink()
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode == 2 and "was not built from the sources it is filed under" in cp.stderr
    (store / new_key / "vibeos-build").write_bytes(b"cut short")
    cp = subprocess.run([tool], capture_output=True, text=True)
    assert cp.returncode == 2 and "does not match its digest" in cp.stderr
