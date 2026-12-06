"""Opt-in disagreement report: the native `module-facts` answer vs rustconv's re-derivers.

    python -m rustconv.module_facts_check [--stem STEM ...] [--json]

For each port module (`~/vibeos-rust-staging/port/*/state.json`, or the named stems) this
asks `tools/codegen module-facts` once and compares it with what rustconv computes TODAY:

- the -sys crate: `profile_derive.resolve_sys_crate` (port derive's audit) and
  `targets._resolve_sys_name` (what the translate it runs imports);
- "is it flipped": port.derive's `"# replaced by Rust ("` substring test;
- "does a cell still compile a translated TU": `port._cell_compiles_translated_tus`;
- UNICODE: `port._module_is_unicode` (its TCHAR block and `#if UNICODE` liveness).
  `cpp_com.module_is_unicode` now queries the native answer, so it should never disagree;
  it stays in the comparison as a check on the query path.

It changes nothing and is $0. It exists so the lanes that own port.py can see where two
answers already disagree before anyone migrates a caller
(docs/engineering/rustconv-module-facts-design.md). Exit 1 when any disagreement is found.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from . import cpp_com, port
from .profile_derive import resolve_sys_crate
from .projects.reactos import targets as T

REPO = Path(__file__).resolve().parents[3]
CODEGEN = REPO / "tools" / "codegen"


def native(state: dict) -> dict:
    target = state.get("target") or state["stem"]
    argv = ["bash", str(CODEGEN), "module-facts", target, "--output-crate", state["crate"]]
    argv += ["--tus", ",".join(state.get("tus", []))]
    if state.get("module_dir"):
        argv += ["--dir", state["module_dir"]]
    out = subprocess.run(argv, capture_output=True, text=True, cwd=REPO, timeout=600)
    if out.returncode not in (0, 2):
        raise RuntimeError(f"module-facts {target} exited {out.returncode}: {out.stderr.strip()}")
    return json.loads(out.stdout)


def translate_sys(state: dict) -> str:
    if not state.get("usermode", True):
        known = T.TARGETS.get(state["stem"])
        sys_crate = getattr(known, "sys_crate", None) if known else None
        return str(sys_crate).replace("_", "-") if sys_crate else "REFUSED: no TARGETS entry"
    crate = REPO / "sdk/lib/rust" / state["crate"]
    try:
        return T._resolve_sys_name(crate, crate.is_dir(), None)
    except T.TargetResolveError as e:
        return f"REFUSED: {str(e).splitlines()[0]}"


#: Native states in which some of the module's C has been replaced by Rust.
FLIPPED = {"partial", "flipped", "cell", "cell_live_tus", "interrupted", "reported_elsewhere"}


def check(state: dict) -> list[str]:
    """Each comparison is one decision port.py makes today, against the native answer."""
    target = state.get("target") or state["stem"]
    n = native(state)
    if "unknown" in n:
        return [f"native refuses: {n['unknown']}"]
    out = []
    # (1) the -sys crate. A crate that does not exist yet is translate's `ntdll-sys`
    # default for a NEW module; native refuses that (no Cargo.toml to read) by design, so
    # it is not counted as a disagreement.
    sys_native = n["crates"]["sys"]
    derive = resolve_sys_crate(REPO, target, state.get("usermode", True))
    trans = translate_sys(state)
    if isinstance(sys_native, str):
        if len({sys_native, derive, trans}) > 1:
            out.append(f"sys: native={sys_native} derive={derive} translate={trans}")
    elif "does not exist yet" not in sys_native["unknown"] and derive != trans:
        why = sys_native["unknown"]
        out.append(f"sys: native refuses ({why}) derive={derive} translate={trans}")
    cml = (REPO / n["cmake"]).read_text(errors="replace")
    nat = n["flip"]["state"]
    # (2) port.derive's flipped test: the substring, anywhere in the file.
    if ("# replaced by Rust (" in cml) != (nat in FLIPPED):
        out.append(f"flipped: native={nat} port.derive substring={'# replaced by Rust (' in cml}")
    # (3) stage_flip's "a cell still compiles a translated TU" test.
    py_live = port._cell_compiles_translated_tus(cml, state)
    nat_live = bool(n["flip"]["live_translated_tus"]) and nat != "c"
    if py_live != nat_live:
        out.append(f"live-translated: native={nat_live} ({nat}) port.py={py_live}")
    # (4) UNICODE. A native refusal is reported only where a Python reader answered anyway.
    if state.get("tus"):
        uni = n["unicode"]["value"]
        cc = cpp_com.module_is_unicode((REPO / state["tus"][0]).resolve())
        db = port._module_is_unicode(state)
        said = {"cpp_com": cc, "port": db}
        wrong = {k: v for k, v in said.items() if isinstance(v, bool) and v != uni}
        if wrong:
            votes = ", ".join(n["unicode"]["from"]) or "nothing"
            shown = uni if isinstance(uni, bool) else f"refuses ({uni['unknown']})"
            rest = " ".join(f"{k}={v}" for k, v in wrong.items())
            out.append(f"unicode: native={shown} from [{votes}]; {rest}")
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--stem", action="append", default=[])
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    paths = (
        [port._state_path(s) for s in a.stem]
        if a.stem
        else sorted(port.STATE_ROOT.glob("*/state.json"))
    )
    report: dict[str, list[str]] = {}
    for p in paths:
        state = json.loads(p.read_text())
        try:
            found = check(state)
        except (RuntimeError, OSError, ValueError) as e:
            found = [f"error: {e}"]
        if found:
            report[state["stem"]] = found
    if a.json:
        print(json.dumps({"modules": len(paths), "disagree": report}, indent=2))
    else:
        for stem, lines in report.items():
            for ln in lines:
                print(f"{stem}: {ln}")
        print(f"{len(report)} of {len(paths)} modules disagree")
    return 1 if report else 0


if __name__ == "__main__":
    sys.exit(main())
