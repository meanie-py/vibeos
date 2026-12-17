"""Re-apply the render-time rewrites to macro blocks already in the tree, for $0.

`port macros` applies its deterministic post-processing (c_promotion.py, C's integer
promotion) when it RENDERS a block, so a re-run picks it up from the bank. But a re-run needs
the module's port state, a cargo check and, for the SDK block, the TU's preprocessor; a
crate shipped months ago may have none of those handy. The post-processing works on the
rendered Rust alone, so this applies it to each generated item in place:

- an item whose `gen:` stamp matches its text is rewritten and re-stamped -- exactly what the
  stage would write now (the rewrite is idempotent and runs last in both renders);
- an unstamped item (written before stamps) is rewritten and left unstamped, so the next stage
  run compares it with the same text and keeps it generated;
- an item whose stamp does NOT match was edited by hand: left alone and reported, as is
  everything outside the blocks (generated_items.py moves those out on the next stage run).

`rustconv port macros-rerender [crate ...] [--check]`.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from tools.source_walk import source_files

from . import generated_items, local_macros, sdk_macros
from .c_promotion import PromotionError, c_body_bitnot, c_result_cast, promote_macro_rules

_HEAD_C = re.compile(r"^// [^\s:]+:\d+: (.*?)(?:\s*// gen:[0-9a-f]{12})?\s*$")


@dataclass
class Result:
    prelude: Path
    changed: list[str] = field(default_factory=list)
    hand_edited: list[str] = field(default_factory=list)
    failed: dict[str, str] = field(default_factory=dict)


def _c_body(item: str) -> str:
    m = _HEAD_C.match(item.split("\n", 1)[0])
    return m.group(1) if m else ""


def _rerender_item(item: str, bitnot: bool, result_cast: str | None = None) -> str:
    stamped = generated_items._STAMP.search(item) is not None
    new = promote_macro_rules(generated_items.unstamp(item), bitnot, result_cast)
    if new == generated_items.unstamp(item):
        return item
    return generated_items.stamp(new) if stamped else new


def rerender_text(text: str, res: Result) -> str:
    for begin, end, split, sdk in (
        (local_macros.BEGIN, local_macros.END, local_macros.split_block, False),
        (sdk_macros.BEGIN, sdk_macros.END, sdk_macros.split_block, True),
    ):
        m = re.search(re.escape(begin) + r"(.*?)" + re.escape(end), text, re.S)
        if not m:
            continue
        body = m.group(1)
        for name, item in split(body).items():
            if "macro_rules!" not in item:
                continue
            if generated_items.edited(item, None):
                res.hand_edited.append(name)
                continue
            # The local block's provenance line carries the C `#define`; its body decides.
            c_def = re.sub(r"^#define\s+\w+(?:\([^)]*\))?\s*", "", _c_body(item))
            bitnot = True if sdk else c_body_bitnot(c_def)
            cast = None if sdk else c_result_cast(c_def)
            try:
                new = _rerender_item(item, bitnot, cast)
            except PromotionError as e:
                res.failed[name] = str(e)
                continue
            if new != item:
                body = body.replace(item, new, 1)
                res.changed.append(name)
        text = text[: m.start(1)] + body + text[m.end(1) :]
    return text


def rerender(prelude: Path, check: bool = False) -> Result:
    res = Result(prelude)
    text = prelude.read_text()
    new = rerender_text(text, res)
    if new != text and not check:
        prelude.write_text(new)
    return res


def preludes(root: Path, crates: list[str]) -> list[Path]:
    """Every `.rs` under the named crates (default: all of sdk/lib/rust) holding a block."""
    dirs = [root / c for c in crates] if crates else sorted(p for p in root.iterdir() if p.is_dir())
    out = []
    for d in dirs:
        if not (d / "src").is_dir():
            if crates:
                raise FileNotFoundError(f"{d}: no such crate")
            continue
        for rs in sorted(source_files(d / "src")):
            text = rs.read_text(errors="replace")
            if local_macros.BEGIN in text or sdk_macros.BEGIN in text:
                out.append(rs)
    return out


def main(root: Path, crates: list[str], check: bool) -> int:
    results = [rerender(p, check) for p in preludes(root, crates)]
    failed = 0
    for r in results:
        rel = r.prelude.relative_to(root)
        if r.changed:
            verb = "would rewrite" if check else "rewrote"
            print(f"{rel}: {verb} {len(r.changed)}: {', '.join(sorted(r.changed))}")
        if r.hand_edited:
            print(f"{rel}: hand-edited inside the block, left alone: {', '.join(r.hand_edited)}")
        for name, why in sorted(r.failed.items()):
            failed += 1
            print(f"{rel}: {name}: NOT rewritten, hand-port it: {why}")
    n = sum(len(r.changed) for r in results)
    print(f"macros-rerender: {n} item(s) {'to rewrite' if check else 'rewritten'}, {failed} failed")
    return 1 if failed or (check and n) else 0
