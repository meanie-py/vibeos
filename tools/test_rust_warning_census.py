"""The warnings census: lint attribution, tiering, and coverage honesty."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import rust_warning_census as c

# The real shape, from a vibeos-cli build log: only the FIRST occurrence of a lint in a
# crate carries its `#[warn(..)]` note.
LOG = """\
   Compiling kernel32-rust v0.1.0 (/tmp/vibeos/sdk/lib/rust/kernel32-rust)
warning: comparison is useless due to type limits
    --> kernel32-rust/src/client/path.rs:1606:28
     |
1606 |                         if Result > 0xFFFFFFFF {
     |                            ^^^^^^^^^^^^^^^^^^^
     |
     = note: `#[warn(unused_comparisons)]` on by default

warning: comparison is useless due to type limits
    --> kernel32-rust/src/client/path.rs:1669:32
     |
1669 | ...                   if Result > 0xFFFFFFFF {
     |                          ^^^^^^^^^^^^^^^^^^^

warning: path statement with no effect
   --> kernel32-rust/src/client/loader.rs:141:5
    |
141 |     UNIMPLEMENTED;
    |     ^^^^^^^^^^^^^^
    |
    = note: `#[warn(path_statements)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `FOO`
 --> kernel32-rust/src/a.rs:1:5
  |
1 | use x::FOO;
  |     ^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused imports: `BAR`, `BAZ`, and `QUX`
 --> kernel32-rust/src/b.rs:2:5
  |
2 | use x::{BAR, BAZ, QUX};
  |         ^^^

warning: `kernel32-rust` (lib) generated 5 warnings
"""


def _sites(text: str = LOG) -> list[c.Site]:
    sites, _ = c.parse_log(text)
    c.attribute(sites)
    return sites


def test_an_unannotated_block_takes_the_lint_its_template_was_taught():
    """rustc names the lint once per crate; the second `Result > 0xFFFFFFFF` has no note
    and must still be counted as unused_comparisons, not dropped or left unnamed."""
    got = [(s.path.rsplit("/", 1)[-1], s.line, s.lint) for s in _sites()]
    assert ("path.rs", 1669, "unused_comparisons") in got


def test_a_group_note_names_the_specific_lint_not_the_group():
    """`#[warn(path_statements)]` (part of `#[warn(unused)]`) is path_statements --
    which is LOGIC -- not `unused`, which would read as noise."""
    s = next(s for s in _sites() if s.line == 141)
    assert s.lint == "path_statements"
    assert c.tier_of(s.lint) == "LOGIC"


def test_a_list_and_a_plural_fold_into_one_template():
    """`unused imports: `A`, `B`, and `C`` is the same shape as `unused import: `D``."""
    s = next(s for s in _sites() if s.path.endswith("b.rs"))
    assert s.lint == "unused_imports"


def test_the_crate_summary_is_a_claim_not_a_site():
    sites, claimed = c.parse_log(LOG)
    assert claimed == {"kernel32-rust": 5}
    assert all("generated" not in s.msg for s in sites)
    assert len(sites) == 5


def test_a_template_taught_two_lints_attributes_neither():
    """Guessing between two lints a template was taught would be a confident wrong
    answer, so the site stays unattributed -- and therefore UNCLASSIFIED."""
    log = (
        "warning: same words\n --> a-rust/src/x.rs:1:1\n  |\n"
        "  = note: `#[warn(dead_code)]` on by default\n\n"
        "warning: same words\n --> b-rust/src/x.rs:1:1\n  |\n"
        "  = note: `#[warn(invalid_value)]` on by default\n\n"
        "warning: same words\n --> c-rust/src/x.rs:1:1\n  |\n"
    )
    sites = _sites(log)
    assert next(s for s in sites if s.path.startswith("c-rust")).lint is None


def test_an_unknown_lint_is_unclassified_never_noise():
    """A rustc upgrade brings new lints unranked; defaulting one to harmless is how a
    real one would hide."""
    assert c.tier_of("some_lint_from_rustc_2027") == "UNCLASSIFIED"


def test_the_tiers_are_disjoint():
    assert not (c.UB & c.LOGIC) and not (c.UB & c.NOISE) and not (c.LOGIC & c.NOISE)


def test_the_same_site_on_two_arches_is_one_site_seen_twice():
    a, b = _sites(), _sites()
    merged = c.merge({"i386": a, "arm64": b})
    assert len(merged) == len(a)
    assert all(s.arches == {"i386", "arm64"} for s in merged)


def test_the_arch_is_read_from_the_run_dir():
    log = Path("/tmp/vibeos-cli/20261008-011558-ngiwyrng-build-arm64/full.log")
    assert c.arch_of(log) == "arm64"


def _diag(path: str, line: int, lint: str, msg: str) -> str:
    import json

    return json.dumps(
        {
            "$message_type": "diagnostic",
            "message": msg,
            "code": {"code": lint, "explanation": None},
            "level": "warning",
            "spans": [
                {
                    "file_name": path,
                    "line_start": line,
                    "column_start": 5,
                    "is_primary": True,
                    "text": [{"text": "    x = 0;"}],
                }
            ],
            "children": [],
        }
    )


def _unit(target: Path, crate: str, h: str, deps: list[str], output: list[str] | None):
    fp = target / ".fingerprint" / f"{crate}-{h}"
    fp.mkdir(parents=True)
    lib = crate.replace("-", "_")
    (fp / f"lib-{lib}.json").write_text("{}")
    if output is not None:
        (fp / f"output-lib-{lib}").write_text("\n".join(output) + "\n")
    (target / "deps").mkdir(exist_ok=True)
    (target / "deps" / f"{lib}-{h}.d").write_text(
        f"/tmp/vibeos/build-i386/x/deps/{lib}-{h}.d: {' '.join(deps)}\n\n"
    )
    (fp / "invoked.timestamp").write_text("")
    return fp


def test_a_build_dir_reports_fresh_units_and_refuses_edited_ones(tmp_path):
    import os

    repo = tmp_path / "repo"
    src = repo / "sdk" / "lib" / "rust"
    for f in ("good-rust/src/lib.rs", "clean-rust/src/lib.rs", "edited-rust/src/lib.rs"):
        (src / f).parent.mkdir(parents=True, exist_ok=True)
        (src / f).write_text("")
        os.utime(src / f, (1000, 1000))
    target = repo / "build-i386" / "t" / "i686" / "release"
    good = _unit(
        target,
        "good-rust",
        "0" * 16,
        ["good-rust/src/lib.rs"],
        [
            _diag(
                "good-rust/src/lib.rs",
                7,
                "unused_assignments",
                "value assigned to `x` is never read",
            )
        ],
    )
    clean = _unit(target, "clean-rust", "1" * 16, ["clean-rust/src/lib.rs"], None)
    edited = _unit(target, "edited-rust", "2" * 16, ["edited-rust/src/lib.rs"], [])
    for fp in (good, clean, edited):
        os.utime(fp / "invoked.timestamp", (2000, 2000))
    os.utime(src / "edited-rust/src/lib.rs", (3000, 3000))  # edited after its build

    units = {u.crate: u for u in c.read_build_dir(repo / "build-i386", repo)}
    assert [(s.path, s.line, s.lint) for s in units["good-rust"].sites] == [
        ("good-rust/src/lib.rs", 7, "unused_assignments")
    ]
    assert units["clean-rust"].sites == [] and not units["clean-rust"].stale
    fresh, stale = c.coverage(list(units.values()))
    assert fresh == {"good-rust", "clean-rust"}
    assert "changed since the build" in stale["edited-rust"]
    assert c.main([str(repo / "build-i386")]) == 3  # refuses a total missing a crate
    os.utime(src / "edited-rust/src/lib.rs", (1000, 1000))
    assert c.main([str(repo / "build-i386")]) == 0


# --- store-served crates (`--recheck-store-hits`) ---------------------------------------

ACTION = {
    "action_key": "ab" * 32,
    "configuration": {
        "environment": {
            "RUSTFLAGS": "-C force-frame-pointers=yes -C dlltool=/native-tools/bin/llvm-dlltool"
        }
    },
    "descriptor": {
        "context": {
            "effective_config": {
                "argv": [
                    "/toolchain/bin/cargo",
                    "build",
                    "--release",
                    "--target",
                    "x86_64-pc-windows-gnu",
                    "-p",
                    "acpi-rust",
                    "--manifest-path",
                    "/tmp/vibeos/sdk/lib/rust/Cargo.toml",
                    "--lib",
                    "--locked",
                    "--offline",
                    "--jobs",
                    "1",
                    "-vv",
                    "--features",
                    "smp",
                    "--no-default-features",
                ]
            }
        }
    },
}


def test_the_recheck_runs_the_actions_own_argv_as_a_check(tmp_path):
    argv, flags = c.check_command(ACTION, tmp_path / "Cargo.toml")
    assert argv == [
        "cargo",
        "check",
        "--release",
        "--target",
        "x86_64-pc-windows-gnu",
        "-p",
        "acpi-rust",
        "--manifest-path",
        str(tmp_path / "Cargo.toml"),
        "--lib",
        "--locked",
        "--offline",
        "--features",
        "smp",
        "--no-default-features",
        "--message-format=json",
    ]
    assert flags == ACTION["configuration"]["environment"]["RUSTFLAGS"]


def test_an_action_without_argv_is_refused_not_guessed(tmp_path):
    import pytest

    with pytest.raises(c.StoreError):
        c.check_command({"action_key": "x", "configuration": {}}, tmp_path / "Cargo.toml")
    bad = {**ACTION, "descriptor": {"context": {"effective_config": {"argv": ["cargo", "test"]}}}}
    with pytest.raises(c.StoreError):
        c.check_command(bad, tmp_path / "Cargo.toml")


def test_lane_actions_read_the_arch_from_the_cell_dir_and_only_this_lane(tmp_path):
    import json

    import pytest

    lane = tmp_path / "lane"
    lane.mkdir()
    refs = tmp_path / "store" / "v1" / "refs"
    refs.mkdir(parents=True)

    def ref(name, lane_path, out_dir, body, key):
        consumer = f"cargo:x-cargo|{out_dir}|{body}|[]|true|false"
        (refs / name).write_text(
            json.dumps({"lane": str(lane_path), "consumer": consumer, "action_key": key})
        )

    # A kernel cell links on i686-kernel; the body is still the i386 one.
    ref(
        "a.json",
        lane,
        "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-i386-15/i686-kernel/release/build/x/out",
        "hid-rust",
        "k1",
    )
    ref(
        "b.json",
        lane,
        "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-14/x86_64-pc-windows-gnu/release/build/x/out",
        "hid-rust",
        "k2",
    )
    ref(
        "c.json",
        tmp_path / "other-lane",
        "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-14/x/out",
        "hid-rust",
        "k3",
    )
    assert c.lane_actions(tmp_path / "store", lane) == {
        ("i386", "hid-rust"): {"k1"},
        ("amd64", "hid-rust"): {"k2"},
    }
    ref("d.json", lane, "/somewhere/else/out", "hid-rust", "k4")
    with pytest.raises(c.StoreError):
        c.lane_actions(tmp_path / "store", lane)


def test_store_hits_are_read_from_the_actions_published_diagnostics(tmp_path):
    import json
    import subprocess

    import pytest

    lane = tmp_path / "lane"
    # a package whose NAME differs from its dir (delayimp-rust/hooks/failure is really
    # delayimp-failure-hook) must still count as a workspace package
    for rel, name in (
        ("beep-rust", "beep-rust"),
        ("old-rust", "old-rust"),
        ("deps/hooks/dep", "dep-rust"),
    ):
        (lane / "sdk/lib/rust" / rel).mkdir(parents=True)
        (lane / "sdk/lib/rust" / rel / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "0.1.0"\n\n[dependencies]\nname = "x"\n'
        )
    subprocess.run(["git", "init", "-q", str(lane)], check=True)
    subprocess.run(["git", "-C", str(lane), "add", "sdk"], check=True)
    assert c.workspace_packages(lane) == {"beep-rust", "old-rust", "dep-rust"}
    store = tmp_path / "store"
    for d in ("v1/refs", "v1/actions"):
        (store / d).mkdir(parents=True)
    out = (
        "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-3/"
        "x86_64-pc-windows-gnu/release/build/b/out"
    )

    def serve(name, body, key, diagnostics):
        consumer = f"cargo:beep-cargo|{out}|{body}|[]|true|false"
        (store / "v1/refs" / name).write_text(
            json.dumps({"lane": str(lane), "consumer": consumer, "action_key": key})
        )
        outputs = [{"name": "body.a", "role": "archive", "sha256": "0" * 64}]
        if diagnostics is not None:
            sha = "ab" + str(len(name)) * 62
            blob = store / "v1/blobs/sha256" / sha[:2] / sha
            blob.parent.mkdir(parents=True, exist_ok=True)
            blob.write_text("".join(json.dumps(row) + "\n" for row in diagnostics))
            outputs.append({"name": "diagnostics.jsonl", "role": "diagnostics", "sha256": sha})
        (store / "v1/actions" / f"{key}.json").write_text(json.dumps({"outputs": outputs}))

    ub = json.loads(_diag("beep-rust/src/lib.rs", 7, "static_mut_refs", "creating a reference"))
    serve(
        "a.json",
        "beep-rust",
        "k1",
        [
            {"unit": "beep-rust-0123456789abcdef", "messages": [ub]},
            {"unit": "dep-rust-fedcba9876543210", "messages": []},
            {"unit": "libc-0123456789abcdef", "messages": [ub]},  # registry: not ours
        ],
    )
    # every served body AND its workspace deps count, minus what fresh local units cover
    found, n = c.store_diagnostics(lane, "amd64", set(), store)
    assert n == 1
    assert sorted(found) == ["beep-rust", "dep-rust"]  # a clean unit still counts as seen
    assert [(s.lint, s.line) for s in found["beep-rust"]] == [("static_mut_refs", 7)]
    assert found["dep-rust"] == []
    found, _ = c.store_diagnostics(lane, "amd64", {"beep-rust"}, store)
    assert sorted(found) == ["dep-rust"]  # beep-rust is covered by a fresh local unit
    # an action published before the store kept diagnostics fails loud, never "0 warnings"
    serve("bb.json", "old-rust", "k2", None)
    with pytest.raises(c.StoreError, match="no diagnostics record"):
        c.store_diagnostics(lane, "amd64", set(), store)


def test_check_output_counts_a_crate_only_when_cargo_compiled_it():
    import json

    def art(pkg, kind):
        return json.dumps(
            {"reason": "compiler-artifact", "package_id": pkg, "target": {"kind": [kind]}}
        )

    def msg(pkg):
        return json.dumps(
            {
                "reason": "compiler-message",
                "package_id": pkg,
                "message": json.loads(
                    _diag("acpi-rust/src/osl.rs", 3, "dead_code", "function `f` is never used")
                ),
            }
        )

    out = "\n".join(
        [
            msg("path+file:///r/sdk/lib/rust/acpi-rust#0.1.0"),
            art("path+file:///r/sdk/lib/rust/acpi-rust#0.1.0", "staticlib"),
            art("path+file:///r/sdk/lib/rust/ntkrnl-sys#ntkrnl-sys@0.1.0", "lib"),
            art("path+file:///r/sdk/lib/rust/other-rust#0.1.0", "custom-build"),
            "not json",
        ]
    )
    found, compiled = c.parse_check_output(out, {"acpi-rust", "ntkrnl-sys", "other-rust"})
    assert compiled == {"acpi-rust", "ntkrnl-sys"}  # a build script is not the crate
    assert [(s.path, s.lint) for s in found["acpi-rust"]] == [("acpi-rust/src/osl.rs", "dead_code")]


def test_check_output_without_a_list_keeps_every_workspace_crate_and_no_registry_one():
    # The store recheck passes None: a store-served body's dependencies (amd64
    # ntoskrnl-rust inside `kernel-rust`) were compiled nowhere else, so they count.
    import json

    def art(pkg):
        return json.dumps(
            {"reason": "compiler-artifact", "package_id": pkg, "target": {"kind": ["lib"]}}
        )

    out = "\n".join(
        [
            art("path+file:///r/sdk/lib/rust/kernel-rust#0.1.0"),
            art("path+file:///r/sdk/lib/rust/ntoskrnl-rust#0.1.0"),
            art("registry+https://github.com/rust-lang/crates.io-index#bitflags@2.6.0"),
        ]
    )
    _found, compiled = c.parse_check_output(out, None)
    assert compiled == {"kernel-rust", "ntoskrnl-rust"}


def test_cell_target_dirs_follow_the_list_the_deny_gate_reads(tmp_path):
    target = tmp_path / "sdk" / "lib" / "rust" / "target"
    for d in (
        "body-storage-v1-amd64-64ad-0-rustlib",
        "body-storage-v1-arm64-04a7-3-rustlib",
        "cell-link-v1-amd64-14",
        "cell-link-v1-amd64x-1",
        "release",
    ):
        (target / d).mkdir(parents=True)
    assert [d.name for d in c.cell_target_dirs(tmp_path, "amd64")] == [
        "body-storage-v1-amd64-64ad-0-rustlib",
        "cell-link-v1-amd64-14",
    ]
    assert c.cell_target_dirs(tmp_path / "empty", "amd64") == []


def test_the_recheck_target_is_outside_every_dir_the_deny_gate_reads(tmp_path):
    # rust_ub_deny reads build-<arch> plus cargo_unit_dirs.json. The recheck's units must
    # be in neither, or the gate's verdict would depend on whether the census had run.
    target = tmp_path / "sdk" / "lib" / "rust" / "target"
    (target / "census-check-amd64").mkdir(parents=True)
    assert c.cell_target_dirs(tmp_path, "amd64") == []


def test_a_unit_on_a_custom_target_is_a_nightly_unit(tmp_path):
    def fp(*parts):
        return tmp_path.joinpath(*parts, "release", ".fingerprint", "x-rust-0000000000000000")

    assert c.unit_toolchain(fp("body-storage-v1-i386-ab-1-rustlib", "i686-kernel")) == "nightly"
    assert (
        c.unit_toolchain(fp("body-storage-v1-i386-ab-1-rustlib", "i686-pc-windows-gnu")) == "stable"
    )
    assert c.unit_toolchain(fp("rust-shared-2-target")) == "stable"  # host build


def test_a_lint_no_toolchain_knows_is_refused_not_counted_as_zero(tmp_path, monkeypatch):
    import os

    repo = tmp_path / "repo"
    src = repo / "sdk" / "lib" / "rust" / "a-rust" / "src"
    src.mkdir(parents=True)
    (src / "lib.rs").write_text("")
    os.utime(src / "lib.rs", (1000, 1000))
    target = repo / "build-i386" / "t" / "i686-pc-windows-gnu" / "release"
    fp = _unit(target, "a-rust", "0" * 16, ["a-rust/src/lib.rs"], None)
    os.utime(fp / "invoked.timestamp", (2000, 2000))
    (repo / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.92.0"\n')
    monkeypatch.setattr(c, "known_lints", lambda tc: frozenset({"dead_code"}))
    assert c.main(["--lint", "function_casts_as_integer", str(repo / "build-i386")]) == 2
    assert c.main(["--lint", "dead_code", str(repo / "build-i386")]) == 0


def test_a_shadowed_label_has_no_rustc_lint_name_but_is_ranked_logic():
    import json

    diag = json.loads(_diag("imm32-rust/src/imm32/win3.rs", 1637, "dead_code", "x"))
    diag["code"] = None
    diag["message"] = "label name `'FINALIZE` shadows a label name that is already in scope"
    site = c._site_of(diag)
    assert site is not None and site.lint == "shadowed_label"
    assert c.tier_of("shadowed_label") == "LOGIC"
