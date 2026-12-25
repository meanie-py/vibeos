"""The copyright notice of its C at the top of a translated .rs file.

`tools/codegen rust-notices` (tools/vibeos-codegen/src/rust_notices.rs) writes it: the C's
leading comment as `//` lines, then `// Translated to Rust from <c path>`. rustconv only says
which C a file came from, once the file is in the tree.
"""

from __future__ import annotations

import re
import subprocess
from collections.abc import Sequence
from pathlib import Path

MARKER = "// Translated to Rust from "
_BLOCK = re.compile(rf"\A\ufeff?(?://(?![/!]).*\n|////.*\n)*?{re.escape(MARKER)}.*\n(?:\r?\n)?")


def after(text: str) -> str:
    """The file without its notice, for whatever looks for a mark in the first lines."""
    return _BLOCK.sub("", text, count=1)


def _in_tree(repo: Path, path: Path) -> str | None:
    """`path` relative to the tree, or None for a file outside it or in a hidden folder
    (.responses, .cache: a port's synthetic headers)."""
    try:
        rel = path.resolve().relative_to(repo.resolve())
    except ValueError:
        return None
    return None if any(p.startswith(".") for p in rel.parts) else rel.as_posix()


def add(repo: Path, rs: Path, sources: Sequence[Path]) -> bool:
    """List `rs` as translated from `sources` and write their notice. Output outside the
    crates, or from C that is not in the tree, gets none until it is integrated."""
    out = _in_tree(repo, rs)
    names = [_in_tree(repo, s) for s in sources]
    if out is None or not out.startswith("sdk/lib/rust/") or not names or None in names:
        return False
    subprocess.run(
        [str(repo / "tools" / "codegen"), "rust-notices", "--add", out, *filter(None, names)],
        cwd=repo,
        check=True,
    )
    return True
