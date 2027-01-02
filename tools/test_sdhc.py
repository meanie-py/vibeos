"""Host-run the SD card driver's tests (sdhc-rust, on sdhci-rust).

A card reports a write that it couldn't store only in the status of its next answer,
and no card here does so on demand. QEMU's never does: it prints a line on the host and
answers that all is well. So the transfers run against a simulated controller and card
(sdhc-rust/src/sim.rs). The kernel side (pnp.rs, irq.rs) is compiled out under test.
"""

import os
import shutil
import subprocess
from pathlib import Path

CRATES = Path(__file__).resolve().parents[1] / "sdk/lib/rust"


def _run(args: list[str]) -> str:
    env = os.environ.copy()
    env.pop("RUSTC_WRAPPER", None)
    env.pop("RUSTC_WORKSPACE_WRAPPER", None)
    ran = subprocess.run(args, capture_output=True, text=True, env=env, timeout=180, check=False)
    assert ran.returncode == 0, ran.stdout + ran.stderr
    return ran.stdout


def test_sdhc(tmp_path: Path) -> None:
    rustc = shutil.which("rustc")
    assert rustc, "rustc is required for the SD card driver's tests"
    externs = []
    for crate in ("sdhci", "scsidisk"):
        name = {"sdhci": "sdhci_rust", "scsidisk": "scsidisk"}[crate]
        rlib = tmp_path / f"lib{name}.rlib"
        source = str(CRATES / f"{crate}-rust/src/lib.rs")
        lib = ["--crate-type=rlib", f"--crate-name={name}"]
        _run([rustc, "--edition=2021", *lib, source, "-o", str(rlib)])
        externs += ["--extern", f"{name}={rlib}"]
    binary = tmp_path / "tests"
    source = str(CRATES / "sdhc-rust/src/lib.rs")
    _run([rustc, "--edition=2021", "--test", source, *externs, "-o", str(binary)])
    ran = _run([str(binary)])
    assert "test host::tests::a_write_the_card_failed_is_repeated ... ok" in ran, ran
