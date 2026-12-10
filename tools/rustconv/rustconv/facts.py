"""Python's one door to the native `module-facts` (tools/vibeos-codegen/src/module_facts.rs).

A fact about a module (its UNICODE-ness today; flip state, crates and per-TU flags as their
callers migrate) is computed once, natively, and every rustconv reader asks here instead of
re-deriving it. A refusal comes back as None: the native side declined to guess, and the
caller must not guess either. Any other failure of the query raises.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

CODEGEN = Path(__file__).resolve().parents[3] / "tools" / "codegen"
_UNICODE: dict[str, bool | None] = {}


def _repo_root(source: Path) -> Path | None:
    return next((p for p in source.resolve().parents if (p / "sdk/include").is_dir()), None)


def tu_facts(source: Path) -> dict | None:
    """`module-facts --tu <source>`: the owning module's facts, or None when it refuses."""
    root = _repo_root(source)
    if root is None:
        return None
    rel = str(source.resolve().relative_to(root.resolve()))
    out = subprocess.run(
        ["bash", str(CODEGEN), "module-facts", "--root", str(root), "--tu", rel],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if out.returncode not in (0, 2):
        raise RuntimeError(f"module-facts --tu {rel} exited {out.returncode}: {out.stderr.strip()}")
    facts = json.loads(out.stdout)
    return None if "unknown" in facts else facts


def module_unicode(source: Path) -> bool | None:
    """Whether the module owning ``source`` compiles with UNICODE; None when unsettled.

    Voted natively from the compile db, the C oracle, the target's own set_module_type, its
    UNICODE definitions and its pre-flip CMakeLists. NOT from a cell's build.rs, whose
    defines are the resource compile's (14 UNICODE cells carry none there).
    """
    key = str(source)
    if key not in _UNICODE:
        facts = tu_facts(source)
        value = (facts or {}).get("unicode", {}).get("value")
        _UNICODE[key] = value if isinstance(value, bool) else None
    return _UNICODE[key]


def tu_live(repo: Path, tu: str) -> bool:
    """`module-facts --tu <tu> --live`: whether a target still compiles ``tu``.

    The nearest CMakeLists naming the file decides, after splicing its literal
    ``include(x.cmake)`` files and expanding its source-list variables: live only when a
    target that list feeds names it as an uncommented source. A flip comment that names the
    file (``# x.c — replaced by Rust``) is not a source.
    """
    out = subprocess.run(
        ["bash", str(CODEGEN), "module-facts", "--root", str(repo), "--tu", tu, "--live"],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if out.returncode != 0:
        raise RuntimeError(
            f"module-facts --tu {tu} --live exited {out.returncode}: {out.stderr.strip()}"
        )
    return bool(json.loads(out.stdout)["live"])
