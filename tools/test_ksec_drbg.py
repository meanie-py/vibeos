"""Host known-answer tests for ksecdd's system DRBG (the shipping drbg.rs)."""

import subprocess
from pathlib import Path


def test_ksec_drbg(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    binary = tmp_path / "ksec-drbg-tests"
    subprocess.run(
        [
            "rustc",
            "--edition=2021",
            "--test",
            str(repo / "tests/host/ksec_drbg.rs"),
            "-o",
            str(binary),
        ],
        cwd=repo,
        check=True,
        capture_output=True,
        text=True,
    )
    result = subprocess.run([str(binary)], check=True, capture_output=True, text=True)
    assert "10 passed; 0 failed" in result.stdout
