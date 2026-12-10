#!/usr/bin/env python3
"""Read-only allocated-block/content inventory of explicit local Rust output roots.

THIS FILE IS NOW A FACADE. The inventory is native: `vibeos-cli artifact-store inventory`
(vibeos-test `cli_inventory.rs`; `--arch A` surveys build-A as a build tree, `--output`
writes the detailed report, otherwise a bounded summary goes to stdout). Its report was
proven byte-identical to this file's last full version (as of 8998778e073) on a build tree, a
workspace target with and without hashing, --build-root, a missing root and the detailed
report -- everything except the five wall-clock fields.

Kept here for callers that import it: `measure()` (the artifact-store Python door and the
economics tests), answered by the native `inventory_measure` op, and the old command line,
whose stdout and exit status are unchanged.

What the inventory guarantees: paths label roles, never content identity. SHA-256 reads
every archive/rlib/rmeta once per inode, checks metadata around the read, and revalidates
aliases at the end. Live trees are not an atomic snapshot: detected races exclude whole
inodes from content claims and make coverage incomplete. No symlinks are followed,
including root ancestors and directory replacements during traversal.
"""

from __future__ import annotations

import argparse
import json
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools import qemu_infra_compat as native  # noqa: E402


def measure(
    root: Path,
    *,
    hash_content: bool = True,
    build_roots: Sequence[Path] = (),
    detailed: bool = False,
    root_kind: str = "workspace",
) -> dict[str, Any]:
    """Survey an explicit workspace target and optional build dirs, globally deduping inodes."""
    if root_kind not in {"workspace", "build"}:
        raise ValueError(f"invalid root kind: {root_kind}")
    # The op answers with the report's text, so its key order survives (a native map sorts).
    text = native.call(
        "inventory_measure",
        {
            "root": str(root),
            "root_kind": root_kind,
            "hash_content": hash_content,
            "build_roots": [str(p) for p in build_roots],
            "detailed": detailed,
        },
    )
    return json.loads(text)


def summary(report: dict[str, Any]) -> dict[str, Any]:
    """The bounded stdout form: no per-inode detail, coverage errors capped at ten."""
    out = {k: v for k, v in report.items() if k not in {"inventory", "content_groups"}}
    out["coverage"] = {
        **report["coverage"],
        "errors": report["coverage"]["errors"][:10],
        "error_count": len(report["coverage"]["errors"]),
    }
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    scope = parser.add_mutually_exclusive_group(required=True)
    scope.add_argument("--arch", choices=("i386", "amd64", "arm64"))
    scope.add_argument("--workspace", action="store_true")
    scope.add_argument("--root", type=Path, help="explicit workspace target root")
    parser.add_argument("--repo", type=Path, default=ROOT)
    parser.add_argument("--build-root", action="append", type=Path, default=[])
    parser.add_argument("--no-hash", action="store_true")
    parser.add_argument("--json", type=Path, help="write report; must be outside surveyed roots")
    parser.add_argument(
        "--detailed", action="store_true", help="include inode/path/content groups in JSON"
    )
    args = parser.parse_args()
    if args.detailed and not args.json:
        parser.error("--detailed requires --json; stdout is a bounded summary")
    root = args.root or args.repo / "sdk/lib/rust/target"
    if args.arch:
        root = args.repo / f"build-{args.arch}"
    for surveyed in [root, *args.build_root]:
        if args.json:
            output = args.json.resolve()
            source = surveyed.resolve()
            if output == source or source in output.parents:
                parser.error("--json must be outside every surveyed root")
    report = measure(
        root,
        hash_content=not args.no_hash,
        build_roots=args.build_root,
        detailed=args.detailed,
        root_kind="build" if args.arch else "workspace",
    )
    if args.json:
        with args.json.open("x", encoding="utf-8") as stream:
            json.dump(report, stream, indent=2)
            stream.write("\n")
    print(json.dumps(summary(report), indent=2))
    return 0 if report["coverage"]["complete"] else 2


if __name__ == "__main__":
    sys.exit(main())
