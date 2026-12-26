"""The shared scanner must retain per-rule baseline and coverage guarantees."""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

import pytest

from . import lints, rustlints
from .artifacts import Run


def _native_fixture(tmp_path, rule, *args):
    repo = Path(__file__).resolve().parents[3]
    return subprocess.run(
        [str(rustlints.ensure(repo)), "--root", str(tmp_path), "--rules", rule, *args],
        capture_output=True,
        text=True,
        check=False,
    )


def test_native_python_syntax_reports_invalid_source_and_accepts_repair(tmp_path):
    source = tmp_path / "tools/fixture.py"
    source.parent.mkdir()
    (tmp_path / "tests/qemu").mkdir(parents=True)
    source.write_text("def broken(:\n")
    result = _native_fixture(tmp_path, "py-syntax", "--python", sys.executable)
    assert result.returncode == 0, result.stderr
    assert "SyntaxError" in result.stdout
    source.write_text("def repaired():\n    return 1\n")
    result = _native_fixture(tmp_path, "py-syntax", "--python", sys.executable)
    assert result.returncode == 0 and not result.stdout, result.stderr


def test_native_shellcheck_checks_both_script_directories(tmp_path):
    checker = lints._shellcheck_bin()
    assert checker is not None, "shellcheck is required by check-tooling"
    script = tmp_path / "qemu/lib/fixture.sh"
    script.parent.mkdir(parents=True)
    script.write_text('#!/bin/sh\nprintf "%s\\n" $unquoted\n')
    result = _native_fixture(tmp_path, "shellcheck", "--shellcheck", checker)
    assert result.returncode == 0 and "SC2154" in result.stdout, result.stderr
    script.write_text('#!/bin/sh\nquoted=hello\nprintf "%s\\n" "$quoted"\n')
    result = _native_fixture(tmp_path, "shellcheck", "--shellcheck", checker)
    assert result.returncode == 0 and not result.stdout, result.stderr


@pytest.mark.parametrize("rule", ["verify_svc_numbering", "marshalgen_audit"])
def test_native_artifact_checks_preserve_missing_build_skips_without_a_workspace(tmp_path, rule):
    result = _native_fixture(tmp_path, rule)
    assert result.returncode == 0 and not result.stdout, result.stderr


def _table_row(name):
    """One row of the committed Rust thunk table (wow64-rust/src/wow64/gen/)."""
    entry = f'Name: c"{name}".as_ptr(), Thunk: None, Slots: 1'
    return f"    WOW64_THUNK_ENTRY {{ {entry} }}, // [0] MANUAL\n"


def test_native_svc_check_rejects_a_guest_syscall_routed_to_its_neighbor(tmp_path):
    def write(path, text):
        dest = tmp_path / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(text)
        return dest

    table = write(
        "sdk/lib/rust/wow64-rust/src/wow64/gen/wow64_win32k_thunks.rs",
        _table_row("NtUserFixture"),
    )
    for dll in ("win32ss/user/user32/user32.dll", "win32ss/gdi/gdi32/gdi32.dll"):
        write(f"build-i386/{dll}", "fixture PE; disassembly supplied by the test tool\n")
    objdump = write(
        ".build-tools/llvm-mingw/bin/llvm-objdump",
        "#!/bin/sh\nprintf '0000 <_ZwUserFixture@0>:\\n  movl $0x1000, %%eax\\n'\n",
    )
    objdump.chmod(0o755)
    result = _native_fixture(tmp_path, "verify_svc_numbering")
    assert result.returncode == 0 and not result.stdout, result.stderr
    table.write_text(_table_row("NtUserNeighbor"))
    result = _native_fixture(tmp_path, "verify_svc_numbering")
    assert result.returncode != 0 and "misrouted" in result.stderr
    assert "guest calls NtUserFixture" in result.stderr
    assert not result.stdout


def test_native_marshal_audit_checks_layouts_and_rejects_stale_table(tmp_path):
    def write(path, content):
        dest = tmp_path / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(content)
        return dest

    headers = [
        "win32ss/include/ntuser.h",
        "sdk/include/psdk/ntgdi.h",
        "win32ss/include/ntgdibad.h",
        *[
            f"sdk/include/ndk/{n}funcs.h"
            for n in ("cm", "dbgk", "ex", "io", "kd", "ke", "lpc", "mm", "ob", "po", "ps", "se")
        ],
    ]
    for header in headers:
        write(header, "")
    write(headers[0], "NTSTATUS NTAPI NtUserFixture(SIZE_T *count);\n")
    write("win32ss/win32u/win32u.spec", "@ stdcall NtUserFixture(ptr)\n")
    write("win32ss/w32ksvc32.h", "SVC_(UserFixture, 1)\n")
    write("dll/ntdll/def/ntdll.spec", "@ stdcall NtFixture(long)\n")
    write("ntoskrnl/include/sysfuncs.h", "SVC_(Fixture, 1)\n")
    for name in ("manual.txt", "manual-win32k.txt", "automarshal-win32k.txt"):
        write(f"tools/wow64gen/{name}", "")
    tus = [
        "user32_layout_probe.c",
        "gdi32/wine/gdi32_layout_probe.c",
        "ntdll/rtl/rtl_um_rust_stub.c",
    ]
    for arch in ("i386", "amd64"):
        write(
            f"build-{arch}/compile_commands.json",
            json.dumps(
                [
                    {"file": suffix, "command": "clang -I /tmp/vibeos/sdk/include -c " + suffix}
                    for suffix in tus
                ]
            ),
        )
    clang = write(
        ".build-tools/llvm-mingw/bin/clang",
        "#!/bin/sh\ncat <<'LAYOUT'\n"
        "*** Dumping AST Record Layout\n"
        "         0 | struct _FIXTURE\n"
        "         0 |   int value\n"
        "           | [sizeof=4, align=4]\nLAYOUT\n",
    )
    clang.chmod(0o755)
    result = _native_fixture(tmp_path, "marshalgen_audit")
    assert result.returncode == 0, result.stderr
    assert result.stdout.strip() == (
        "marshalgen_audit\tFLAT-DIVERGENT: win32k NtUserFixture(count) "
        "SCALAR_WIDEN -> SIZE_T: 4->8 scalar pointee"
    )
    generated = write(
        "sdk/lib/rust/wow64-rust/src/wow64/gen/wow64_win32k_thunks.rs",
        _table_row("NtUserFixture"),
    )
    result = _native_fixture(tmp_path, "marshalgen_audit")
    assert result.returncode != 0 and "stale" in result.stderr.lower()
    assert not result.stdout
    generated.unlink()
    write(headers[0], "NTSTATUS NTAPI NtUserFixture(PULONG count);\n")
    result = _native_fixture(tmp_path, "marshalgen_audit")
    assert result.returncode == 0 and not result.stdout, result.stderr


@pytest.mark.parametrize(
    "output,code",
    [
        ("a\tpartial\n", 2),
        ("other\tunknown\n", 0),
        ("untagged\n", 0),
        ("a\t\n", 0),
    ],
)
def test_bad_shared_output_fails_every_rule(output, code):
    result = rustlints.split_output(subprocess.CompletedProcess([], code, output, ""), ["a", "b"])
    assert all(lints._scanner_error(cp, "stdout") for cp in result.values())
    assert all(not cp.stdout for cp in result.values())


def test_empty_success_means_both_rules_completed():
    result = rustlints.split_output(
        subprocess.CompletedProcess([], 0, "a\tfinding\n", ""), ["a", "b"]
    )
    assert result["a"].stdout == "finding"
    assert result["b"].stdout == ""
    assert all(not lints._scanner_error(cp, "stdout") for cp in result.values())


def test_plugin_inventory_matches_gate():
    repo = Path(__file__).resolve().parents[3]
    binary = rustlints.ensure(repo)
    result = subprocess.run(
        [str(binary), "--list-rules"], capture_output=True, text=True, check=True
    )
    names = result.stdout.splitlines()
    registry = {name for name, _cmd, _stream in lints.source_lint_specs(repo)}
    assert set(names) == registry
    assert len(names) == len(set(names))


def test_native_shellcheck_routing_retains_missing_tool_coverage(monkeypatch, tmp_path):
    monkeypatch.setattr(lints, "_shellcheck_bin", lambda: None)
    specs = {name: cmd for name, cmd, _ in lints.source_lint_specs(tmp_path)}
    assert specs["shellcheck"] == ["MISSING"]
    monkeypatch.setattr(lints, "_shellcheck_bin", lambda: "/fixture/shellcheck")
    assert dict((n, c) for n, c, _ in lints.source_lint_specs(tmp_path))["shellcheck"] == [
        "NOCHECK"
    ]
    (tmp_path / "qemu").mkdir()
    (tmp_path / "qemu/example.sh").write_text("#!/bin/sh\n")
    assert dict((n, c) for n, c, _ in lints.source_lint_specs(tmp_path))["shellcheck"] == [
        rustlints.SENTINEL,
        "shellcheck",
    ]


@pytest.mark.parametrize("jobs", [1, 2, 4])
def test_shared_c_index_completes_with_nested_parallel_rules(tmp_path, jobs):
    repo = Path(__file__).resolve().parents[3]
    binary = rustlints.ensure(repo)
    rust = tmp_path / "sdk/lib/rust/demo/src"
    rust.mkdir(parents=True)
    (rust / "lib.rs").write_text("pub unsafe fn Shared(out: *mut u32) -> i32 { *out = 1; 0 }\n")
    source = tmp_path / "demo"
    source.mkdir()
    for name in ("one", "two"):
        (source / f"{name}.c").write_text(
            "int Shared(unsigned *out) { if (out) *out = 1; return 0; }\n"
        )
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    subprocess.run(["git", "-C", str(tmp_path), "add", "demo"], check=True)
    names = ["scan_dropped_null_guard", "scan_store_on_failure", "scan_ptr_byte_diff"]
    cp = subprocess.run(
        [str(binary), "--root", str(tmp_path), "--rules", ",".join(names)],
        env={**os.environ, "VIBEOS_LINT_JOBS": str(jobs)},
        capture_output=True,
        text=True,
        timeout=15,
        check=True,
    )
    results = rustlints.split_output(cp, names)
    assert "dropped-null-guard Shared(out)" in results[names[0]].stdout
    assert all(not results[name].stdout for name in names[1:])


def test_selected_plugins_run_once_and_keep_baselines(tmp_path, monkeypatch):
    monkeypatch.setattr(rustlints.hostjobs, "ensure", lambda repo: Path("/fixture/host-jobs"))
    monkeypatch.setattr(rustlints, "ensure", lambda repo: Path("/fixture/vibeos-lint"))
    monkeypatch.setattr(lints, "lint_jobs", lambda: 2)
    monkeypatch.setattr(
        lints,
        "source_lint_specs",
        lambda repo: [(name, [rustlints.SENTINEL, name], "stdout") for name in ("a", "b", "c")],
    )
    baseline = tmp_path / lints.BASELINE_DIR
    baseline.mkdir(parents=True)
    (baseline / "a.txt").write_text("source.rs:10: accepted\n")
    calls = []

    def invoke(self, cmd, **kwargs):
        calls.append(cmd)
        return subprocess.CompletedProcess(cmd, 0, "a\tsource.rs:20: accepted\n", "")

    monkeypatch.setattr(Run, "run", invoke)
    run = Run("check", "amd64")
    lints.run_source_lints(run, tmp_path, strict=True, only={"a", "b"})
    assert len(calls) == 1
    assert calls[0][-1] == "a,b"
    assert calls[0][:4] == ["/fixture/host-jobs", "--kind", "lint", "--"]
    assert [(s.name, s.status) for s in run.stages] == [("a", "ok"), ("b", "ok")]


def test_failed_shared_baseline_update_writes_nothing(tmp_path, monkeypatch):
    monkeypatch.setattr(rustlints.hostjobs, "ensure", lambda repo: Path("/fixture/host-jobs"))
    monkeypatch.setattr(rustlints, "ensure", lambda repo: Path("/fixture/vibeos-lint"))
    monkeypatch.setattr(
        lints, "source_lint_specs", lambda repo: [("a", [rustlints.SENTINEL, "a"], "stdout")]
    )
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda *args, **kwargs: subprocess.CompletedProcess([], 2, "a\tpartial\n", "FATAL: broken"),
    )
    baseline = tmp_path / lints.BASELINE_DIR
    baseline.mkdir(parents=True)
    path = baseline / "a.txt"
    path.write_text("keep me\n")
    with pytest.raises(RuntimeError, match="refusing baseline update"):
        lints.write_baselines(tmp_path)
    assert path.read_text() == "keep me\n"


def test_bootstrap_failure_is_scanner_error(tmp_path, monkeypatch):
    def broken(repo):
        raise RuntimeError("compiler unavailable")

    monkeypatch.setattr(rustlints, "ensure", broken)
    result = rustlints.run_many(tmp_path, ["a"], lambda cmd: pytest.fail("must not invoke"))
    assert lints._scanner_error(result["a"], "stdout")
    assert "compiler unavailable" in result["a"].stderr


@pytest.mark.parametrize(
    "changed_input",
    [
        "rust",
        "conventions",
        "grants",
        "engines",
        "codegen",
        "template",
        "build",
        "capacity",
        "arches",
    ],
)
def test_bootstrap_rejects_sources_changed_during_build(tmp_path, monkeypatch, changed_input):
    monkeypatch.setattr(rustlints.hostjobs, "ensure", lambda repo: Path("/fixture/host-jobs"))
    source = tmp_path / "tools/vibeos-lint"
    (source / "src").mkdir(parents=True)
    (source / "Cargo.toml").write_text("[package]\nname='test'\nversion='0.1.0'\n")
    (source / "Cargo.lock").write_text("")
    codegen = tmp_path / "tools/vibeos-codegen"
    (codegen / "src").mkdir(parents=True)
    (codegen / "Cargo.toml").write_text("[package]\nname='codegen'\nversion='0.1.0'\n")
    (codegen / "src/lib.rs").write_text("pub fn render() {}")
    (codegen / "src/preamble.txt").write_text("header")
    buildlib = tmp_path / "tools/vibeos-build"
    (buildlib / "src").mkdir(parents=True)
    (buildlib / "src/lib.rs").write_text("pub fn plan() {}")
    (buildlib / "Cargo.toml").write_text("[package]\nname='build'\nversion='0.1.0'\n")
    (buildlib / "Cargo.lock").write_text("")
    capacity = tmp_path / "tools/host-jobs/src/build_policy.rs"
    capacity.parent.mkdir(parents=True)
    capacity.write_text("pub const VERSION: u64 = 1;\n")
    arches = tmp_path / "tools/gate-arches.txt"
    arches.write_text("amd64\n")
    (tmp_path / "rust-toolchain.toml").write_text("[toolchain]\nchannel='stable'\n")
    conventions = tmp_path / "tools/rustconv/rustconv/conventions.py"
    conventions.parent.mkdir(parents=True)
    conventions.write_text('KW_TO_CONV = {"A": "system"}\n')
    grants = tmp_path / "tools/vendor-grants.json"
    grants.write_text("{}\n")
    engines = tmp_path / "tools/cargo_cell_gen.py"
    engines.write_text("ENGINE_LIBS = {}\n")
    rust = source / "src/main.rs"
    rust.write_text("fn main() {}")
    builds, keys = [], []

    def build(command, **kwargs):
        if command[1:] == ["--source-key"]:  # asked of the binary, which says what built it
            return subprocess.CompletedProcess(command, 0, keys[-1] + "\n", "")
        builds.append(command)
        keys.append(kwargs["env"]["VIBEOS_SOURCE_KEY"])
        artifact = tmp_path / ".cache/vibeos-lint/target/release/vibeos-lint"
        artifact.parent.mkdir(parents=True, exist_ok=True)
        artifact.write_bytes(b"compiled")
        if len(builds) == 1:
            # A new source file must invalidate the build too, not only edits.
            if changed_input == "rust":
                (source / "src/new.rs").write_text("fn newly_added() {}")
            elif changed_input == "conventions":
                conventions.write_text('KW_TO_CONV = {"B": "cdecl"}\n')
            elif changed_input == "grants":
                grants.write_text('{"ptr:fixture": "reviewed"}\n')
            elif changed_input == "engines":
                engines.write_text('ENGINE_LIBS = {"libfixture.a": "engine:fixture"}\n')
            elif changed_input == "codegen":
                (codegen / "src/lib.rs").write_text("pub fn changed() {}")
            elif changed_input == "capacity":
                capacity.write_text("pub const VERSION: u64 = 2;\n")
            elif changed_input == "arches":
                arches.write_text("arm64\n")
            elif changed_input == "build":
                (buildlib / "src/lib.rs").write_text("pub fn changed() {}")
            else:
                (codegen / "src/preamble.txt").write_text("changed header")
        return subprocess.CompletedProcess(command, 0, "", "")

    monkeypatch.setattr(rustlints.subprocess, "run", build)
    with pytest.raises(RuntimeError, match="sources changed during bootstrap"):
        rustlints.ensure(tmp_path)
    target = tmp_path / ".cache/vibeos-lint/vibeos-lint"
    assert not target.exists()
    assert not target.with_suffix(".sha256").exists()
    assert rustlints.ensure(tmp_path).read_bytes() == b"compiled"
    assert rustlints.ensure(tmp_path) == target
    assert len(builds) == 2
    conventions.write_text('KW_TO_CONV = {"C": "fastcall"}\n')
    assert rustlints.ensure(tmp_path) == target
    assert len(builds) == 3


def _native_binary(tmp_path, rule, arch="amd64"):
    repo = Path(__file__).resolve().parents[3]
    cp = subprocess.run(
        [
            str(rustlints.ensure(repo)),
            "--root",
            str(tmp_path),
            "--binary-rules",
            rule,
            "--arch",
            arch,
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert cp.returncode == 0, cp.stderr
    return json.loads(cp.stdout)[rule]


def test_an_arch_without_a_kernel_is_not_a_pass(tmp_path, monkeypatch):
    def statuses(**kwargs):
        run = Run("t", "i386")
        lints.run_binary_lints(run, tmp_path, "i386", strict=True, **kwargs)
        return {s.status for s in run.stages}

    monkeypatch.delenv("VIBEOS_GATE_UNBUILT", raising=False)
    assert statuses(asked=True) == {"fail"}
    assert statuses() == {"skip"}  # a build that makes no kernel
    monkeypatch.setenv("VIBEOS_GATE_UNBUILT", "i386")
    assert statuses(asked=True) == {"skip"}  # the gate already reported that build


def test_binary_architecture_coverage_is_explicit():
    assert "scan_export_thunks" in rustlints.binary_names("amd64")
    assert "scan_export_thunks" not in rustlints.binary_names("arm64")
    assert "scan_xchg_ebx_deref" in rustlints.binary_names("i386")
    assert "scan_xchg_ebx_deref" not in rustlints.binary_names("amd64")
    for arch in ("amd64", "i386", "arm64"):
        assert "scan_flex_array_panic" in rustlints.binary_names(arch)
        assert "scan_unresolved_imports" in rustlints.binary_names(arch)


@pytest.mark.parametrize(
    "body",
    [
        {},
        {"scan_ud2": {"stdout": "", "stderr": "", "returncode": False}},
        {"scan_ud2": {"stdout": "", "stderr": "", "returncode": 0}, "extra": {}},
        {"scan_ud2": {"stdout": None, "stderr": "", "returncode": 0}},
        {"scan_ud2": {"stdout": "", "returncode": 0}},
    ],
)
def test_binary_response_cannot_publish_partial_or_invalid_coverage(tmp_path, monkeypatch, body):
    monkeypatch.setattr(rustlints, "ensure", lambda _: Path("native"))
    results = rustlints.run_binary(
        tmp_path,
        "amd64",
        ["scan_ud2"],
        lambda cmd: subprocess.CompletedProcess(cmd, 0, json.dumps(body), ""),
    )
    assert results["scan_ud2"].returncode == 2
    assert "FATAL:" in results["scan_ud2"].stderr


def test_native_binary_rechecks_baseline_without_reextracting(tmp_path):
    build = tmp_path / "build-amd64"
    build.mkdir()
    binary = build / "fixture.exe"
    binary.write_text("bad")
    tool = tmp_path / ".build-tools/llvm-mingw/bin/llvm-objdump"
    tool.parent.mkdir(parents=True)
    calls = tmp_path / "calls"
    tool.write_text(
        f"#!{sys.executable}\nimport pathlib,sys\n"
        f"p=pathlib.Path({str(calls)!r})\np.write_text(p.read_text()+'x' if p.exists() else 'x')\n"
        "print('00001000 <loop>:\\n    1000: ' + "
        "('jmp 0x1000 <loop>' if pathlib.Path(sys.argv[-1]).read_text()=='bad' else 'nop'))\n"
    )
    tool.chmod(0o755)
    assert _native_binary(tmp_path, "scan_self_recursive")["returncode"] == 1
    baseline = tmp_path / "tools/lint-baseline/scan_self_recursive.txt"
    baseline.parent.mkdir(parents=True)
    baseline.write_text("amd64\tfixture.exe: loop\n")  # entries carry their arch
    assert _native_binary(tmp_path, "scan_self_recursive")["returncode"] == 0
    assert calls.read_text() == "x"
    baseline.write_text("")
    assert _native_binary(tmp_path, "scan_self_recursive")["returncode"] == 1
    before = binary.stat()
    binary.write_text("nop")
    os.utime(binary, ns=(before.st_atime_ns, before.st_mtime_ns))
    assert _native_binary(tmp_path, "scan_self_recursive")["returncode"] == 0
    assert calls.read_text() == "xx"


def test_native_binary_tool_failure_and_empty_corpus_are_not_clean(tmp_path):
    build = tmp_path / "build-amd64"
    build.mkdir()
    result = _native_binary(tmp_path, "scan_self_recursive")
    assert result["returncode"] == 2 and "no PE inputs" in result["stderr"]
    (build / "fixture.exe").write_bytes(b"invalid PE")
    tool = tmp_path / ".build-tools/llvm-mingw/bin/llvm-objdump"
    tool.parent.mkdir(parents=True)
    tool.write_text("#!/bin/sh\necho invalid PE >&2\nexit 1\n")
    tool.chmod(0o755)
    result = _native_binary(tmp_path, "scan_self_recursive")
    assert result["returncode"] == 2 and "invalid PE" in result["stderr"]
    assert "clean" not in result["stdout"]


def test_native_bindall_refuses_partial_cargo_diagnostics_and_isolates_compiler_flags(tmp_path):
    repo = Path(__file__).resolve().parents[3]
    runner = rustlints.ensure(repo)
    workspace = tmp_path / "sdk/lib/rust"
    workspace.mkdir(parents=True)
    (workspace / "Cargo.toml").write_text("[workspace]\nmembers=[]\n")
    fake = tmp_path / "bin/cargo"
    fake.parent.mkdir()
    mode = tmp_path / "mode"
    mode.write_text("fail")
    message = {
        "reason": "compiler-message",
        "message": {
            "code": {"code": "unreachable_patterns"},
            "message": "unreachable pattern",
            "spans": [{"is_primary": True, "file_name": "fixture/src/lib.rs", "line_start": 1}],
        },
    }
    fake.write_text(
        f"#!{sys.executable}\nimport os,pathlib,sys\n"
        "assert 'RUSTC_BOOTSTRAP' not in os.environ\n"
        "assert '--force-warn' in os.environ['RUSTFLAGS']\n"
        "assert os.environ['CARGO_TARGET_DIR'] == os.environ['SCAN_BINDALL_TARGET_DIR']\n"
        f"print({json.dumps(message)!r})\n"
        f"sys.exit(7 if pathlib.Path({str(mode)!r}).read_text()=='fail' else 0)\n"
    )
    fake.chmod(0o755)
    env = dict(
        os.environ,
        PATH=f"{fake.parent}:{os.environ['PATH']}",
        RUSTC_BOOTSTRAP="must-be-removed",
        SCAN_BINDALL_TARGET_DIR=str(tmp_path / "scratch"),
        # The fixture root IS the canonical path, so cargo runs directly, not via canon-run.
        VIBEOS_CANON=str(tmp_path),
    )
    cmd = [
        str(runner),
        "--root",
        str(tmp_path),
        "--binary-rules",
        "scan_bind_all_matches",
        "--arch",
        "amd64",
        "--package",
        "fixture",
    ]
    result = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
    record = json.loads(result.stdout)["scan_bind_all_matches"]
    assert record["returncode"] == 2 and "cargo check failed" in record["stderr"], record
    assert not record["stdout"], "a failed compile must not publish partial diagnostic coverage"
    mode.write_text("ok")
    result = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
    record = json.loads(result.stdout)["scan_bind_all_matches"]
    assert record["returncode"] == 1 and "[UNREACHABLE]" in record["stdout"], record
    # Anywhere else it must run at the canonical path (build scripts replay /tmp/vibeos
    # compile commands); without tools/canon-run.sh it says so instead of reading clean.
    away = dict(env, VIBEOS_CANON=str(tmp_path / "elsewhere"))
    result = subprocess.run(cmd, env=away, capture_output=True, text=True, check=True)
    record = json.loads(result.stdout)["scan_bind_all_matches"]
    assert record["returncode"] == 2 and "canonical path" in record["stderr"], record
    assert not record["stdout"]


def test_the_native_check_door_lists_the_same_partition_and_binary_rules():
    """The native `check` door (tools/vibeos-test/src/cli_check.rs) carries its own copy of
    EARLY_SOURCE_CHECKS and BINARY_RULES while both doors exist; they must not drift."""
    import re

    src = (Path(__file__).resolve().parents[3] / "tools/vibeos-test/src/cli_check.rs").read_text()

    def array(name: str) -> list[str]:
        m = re.search(rf"pub const {name}: \[&str; \d+\] = \[(.*?)\];", src, re.S)
        assert m, name
        return re.findall(r'"([^"]+)"', m.group(1))

    assert set(array("EARLY_SOURCE_CHECKS")) == set(lints.EARLY_SOURCE_CHECKS)
    assert array("BINARY_RULES") == list(rustlints.BINARY_RULES)
    assert array("KERNEL_RULES") == list(rustlints.KERNEL_RULES)


def test_an_arch_without_a_kernel_is_judged_by_its_programs():
    assert rustlints.built_image("i386") == "dll/ntdll/ntdll.dll"
    assert rustlints.built_image("amd64") == "ntoskrnl/ntoskrnl.exe"
    assert not set(rustlints.KERNEL_RULES) & set(rustlints.binary_names("i386"))
    assert set(rustlints.KERNEL_RULES) <= set(rustlints.binary_names("arm64"))
    assert "scan_ud2" in rustlints.binary_names("i386")


def test_freeldr_size_fails_even_a_non_strict_build(tmp_path, monkeypatch):
    """An over-size BIOS loader cannot boot and an uncopied boot driver stops the installed
    boot, and a wow64_layer_binding hit kills every 32-bit program, so all three are strict
    in every build; the other binary lints keep the caller's strictness."""
    ntos = tmp_path / "build-amd64/ntoskrnl/ntoskrnl.exe"
    ntos.parent.mkdir(parents=True)
    ntos.write_text("")
    names = rustlints.binary_names("amd64")
    monkeypatch.setattr(
        rustlints,
        "run_binary",
        lambda repo, arch, wanted, invoke: {
            n: subprocess.CompletedProcess([rustlints.SENTINEL, n], 1, "FAIL", "") for n in wanted
        },
    )
    seen: dict[str, bool] = {}

    def stage(run, repo, name, cmd, *, strict, **kwargs):
        seen[name] = strict

    monkeypatch.setattr(lints, "_lint_stage", stage)
    lints.run_binary_lints(Run("t", "amd64"), tmp_path, "amd64", strict=False)
    assert seen["freeldr_size"] is True
    assert {n for n, s in seen.items() if s} == {
        "freeldr_size",
        "boot_drivers_installed",
        "wow64_layer_binding",
    }
    assert set(seen) == set(names)


def test_each_compile_is_recorded_by_its_source_key(tmp_path: Path) -> None:
    store = tmp_path / "store"
    for key in ("k1", "k2"):
        rustlints.record_build(store, key, tmp_path / "wt", time.time() - 5)
    rows = [json.loads(line) for line in (store / ".builds.jsonl").read_text().splitlines()]
    assert [r["key"] for r in rows] == ["k1", "k2"]
    assert rows[0]["repo"] == str(tmp_path / "wt") and rows[0]["seconds_with_queue"] >= 5


def test_the_lint_bin_store_round_trips_and_refuses_a_damaged_entry(tmp_path: Path) -> None:

    store, built, target = tmp_path / "store", tmp_path / "built", tmp_path / "out/vibeos-lint"
    target.parent.mkdir()
    script = b"#!/bin/sh\necho k\n"  # the linter's --source-key
    built.write_bytes(script)
    assert not rustlints.store_fetch(store, "k", target)
    rustlints.store_publish(store, "k", built)
    rustlints.store_publish(store, "k", built)  # already there: a no-op
    assert rustlints.store_fetch(store, "k", target)
    assert target.read_bytes() == script and os.access(target, os.X_OK)
    (store / "k/vibeos-lint").write_bytes(b"damaged")
    with pytest.raises(RuntimeError, match="does not match its digest"):
        rustlints.store_fetch(store, "k", target)
    assert [p.name for p in store.iterdir()] == ["k"], "no staging dir left behind"


def test_a_held_linter_lock_names_its_holder_and_fails_loud(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:

    path = tmp_path / "vibeos-lint.lock"
    monkeypatch.setattr(rustlints, "LOCK_REPORT_S", 0.1)
    monkeypatch.setattr(rustlints, "LOCK_GIVE_UP_S", 1.0)
    # Holds the lock; with a child until the first line of input, then until the second.
    holder = """
import fcntl, subprocess, sys
lock = open(sys.argv[1], "w")
fcntl.flock(lock, fcntl.LOCK_EX)
child = subprocess.Popen(["cat"], stdin=subprocess.PIPE)
print("held", flush=True)
sys.stdin.readline()
child.stdin.close()
child.wait()
print("idle", flush=True)
sys.stdin.readline()
"""
    with subprocess.Popen(
        [sys.executable, "-c", holder, str(path)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
    ) as held:
        assert held.stdin and held.stdout
        assert held.stdout.readline() == "held\n"
        assert rustlints.at_work(rustlints.lock_holders(path))
        looked = []

        def at_work(holders: list[str], real=rustlints.at_work) -> bool:
            busy = real(holders)
            looked.append(busy)
            if len(looked) == 3:  # the report, then twice past the limit: now it idles
                assert held.stdin and held.stdout
                held.stdin.write("\n")
                held.stdin.flush()
                assert held.stdout.readline() == "idle\n"
            return busy

        monkeypatch.setattr(rustlints, "at_work", at_work)
        with path.open("a") as waiter:
            with pytest.raises(RuntimeError, match=f"held by: {held.pid} "):
                rustlints.lock_exclusive(waiter, path)
            assert looked == [True, True, True, False]
            said = capsys.readouterr().err
            assert f"held by: {held.pid} " in said
            assert said.endswith("(building the lint tool, or waiting for a slot to)\n")
            held.communicate("\n")
            rustlints.lock_exclusive(waiter, path)  # free: taken at once
