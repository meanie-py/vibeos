import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import cell_manifest as m

B = "/tmp/vibeos/build-i386"
T = "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-i386-3"
COMMAND = " && ".join(
    [
        "cd /tmp/vibeos/sdk/lib/rust",
        '/usr/bin/cmake -E env "RUSTFLAGS=-C force-frame-pointers=yes" '
        f"CARGO_TARGET_DIR={T} CARGO_BUILD_JOBS=1 VIBEOS_ARTIFACT_STORE_MODE=ON "
        "cargo build --release --target i686-pc-windows-gnu -p beep-cargo --bin beep "
        "--manifest-path /tmp/vibeos/sdk/lib/rust/Cargo.toml",
        f"/usr/bin/cmake -E copy {T}/i686-pc-windows-gnu/release/beep.exe "
        f"{B}/drivers/beep/beep.sys",
        f"{B}/host-tools/bin/pefixup --kernelmodedriver {B}/drivers/beep/beep.sys",
        f"/tmp/vibeos/tools/build-infra fix-lld-forwarding {B}/drivers/beep/beep.sys",
        f"/usr/bin/cmake -E env python3 /tmp/vibeos/tools/retarget_cargo_depfile.py --source x "
        f"--output {B}/drivers/beep/beep.sys.d",
    ]
)


def test_a_cell_command_reads_back_as_data():
    c = m.parse_cell("drivers/beep/beep.sys ", COMMAND, "i386")
    assert c == {
        "crate": "beep-cargo",
        "target": "i686-pc-windows-gnu",
        "build_std": False,
        # The cell's env, not the host's (the artifact store's stays out).
        "env": {"RUSTFLAGS": "-C force-frame-pointers=yes"},
        "target_dir": "cell-link-v1-i386-3",
        "bins": ["beep"],
        "outputs": [
            {
                "bin": "beep",
                "out": "drivers/beep/beep.sys",
                "post": ["pefixup --kernelmodedriver", "fix_lld_forwarding"],
            }
        ],
    }


def test_the_edge_broker_ticket_is_not_cell_data():
    # host-jobs.cmake's VIBEOS_EDGE_LAUNCHER sits between the env and cargo.
    edge = COMMAND.replace(
        "VIBEOS_ARTIFACT_STORE_MODE=ON cargo build",
        "VIBEOS_ARTIFACT_STORE_MODE=ON /tmp/vibeos/.cache/host-jobs/host-jobs --kind edge -- "
        "cargo build",
    )
    assert edge != COMMAND
    plain = m.parse_cell("drivers/beep/beep.sys ", COMMAND, "i386")
    assert m.parse_cell("drivers/beep/beep.sys ", edge, "i386") == plain
    # Anything else there is still refused as a malformed env.
    odd = edge.replace("--kind edge", "--kind lint")
    with pytest.raises(m.ManifestError, match="invalid cargo env"):
        m.parse_cell("drivers/beep/beep.sys ", odd, "i386")


def test_the_cell_cache_wrapper_is_not_cell_data():
    # gcc.cmake puts the whole-cell cache (artifact_cell.rs) before the broker launcher.
    cached = COMMAND.replace(
        "VIBEOS_ARTIFACT_STORE_MODE=ON cargo build",
        "VIBEOS_ARTIFACT_STORE_MODE=ON /tmp/vibeos/tools/build-infra cell-cache --spec "
        "/tmp/vibeos/build-i386/drivers/beep/beep.cell-cache -- "
        "/tmp/vibeos/.cache/host-jobs/host-jobs --kind edge -- cargo build",
    )
    assert cached != COMMAND
    plain = m.parse_cell("drivers/beep/beep.sys ", COMMAND, "i386")
    assert m.parse_cell("drivers/beep/beep.sys ", cached, "i386") == plain


def test_an_unknown_post_link_step_is_refused():
    bad = COMMAND.replace("/tmp/vibeos/tools/build-infra fix-lld", "mystery")
    with pytest.raises(m.ManifestError, match="unmodelled post-link"):
        m.parse_cell("drivers/beep/beep.sys ", bad, "i386")


def test_an_output_the_command_does_not_copy_is_refused():
    with pytest.raises(m.ManifestError, match="declared outputs"):
        m.parse_cell("drivers/beep/beep.sys drivers/beep/other.sys ", COMMAND, "i386")


def test_drift_counts_one_new_cell_as_one():
    a = {"crate": "a-cargo", "outputs": []}
    b = {"crate": "b-cargo", "outputs": []}
    changed = {"crate": "a-cargo", "outputs": [{"out": "x"}]}
    assert m.drift([a], [a, b]) == ["+ b-cargo"]
    assert m.drift([a, b], [changed]) == ["- b-cargo", "~ a-cargo"]


def test_a_configured_graph_wins_over_the_committed_copy(tmp_path):
    path = m.manifest_path("amd64", tmp_path)
    path.parent.mkdir(parents=True)
    path.write_text('{"crate": "committed"}\n')
    assert m.current("amd64", tmp_path) == [{"crate": "committed"}]
    build = tmp_path / "build-amd64"
    build.mkdir()
    command = COMMAND.replace("build-i386", "build-amd64")
    (build / "build.ninja").write_text(
        "\nbuild drivers/beep/beep.sys: CUSTOM_COMMAND\n"
        f"  COMMAND = {command}\n  DESC = Cargo-linking beep\n"
    )
    assert [c["crate"] for c in m.current("amd64", tmp_path)] == ["beep-cargo"]
