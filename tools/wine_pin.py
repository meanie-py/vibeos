#!/usr/bin/env python3
"""Bring a Wine-derived module's C up to the pinned upstream Wine, before it is translated.

The intake plan (docs/engineering/wine-upstream-intake-plan.md, Phase 1) wants the function
bodies from the pin and the island and compile flags from OUR build. Re-syncing the module's
C to the pin gives exactly that with no second source path through rustconv: the C we
translate is the C we build, so `profile_derive`, the seals, `--target`, the c_oracle and the
modrun suites all keep working unchanged, and the synced C is built and booted BEFORE anything
is paid for.

    python3 tools/wine_pin.py drift dll/directx/wine/quartz [--pin ~/src/wine]
    python3 tools/wine_pin.py sync  dll/directx/wine/quartz [--pin ~/src/wine] [--write]

`drift` reports, per function: changed, new in the pin (new surface), and only in our copy
(a ReactOS-ism, or something the pin dropped). `sync` copies the pin's files over ours, and
REFUSES a file that would lose something of ours (an `__REACTOS__` block, a function the pin
lacks, or for a file without functions any line the pin lacks) instead of resolving it
silently: `--accept FILE` takes the pin's anyway, `--keep FILE` keeps ours, each after a read.
Without --write it only says what it would do.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
WINESYNC = REPO / "media/doc/WINESYNC.txt"
SOURCE_EXT = {".c", ".h", ".idl", ".rc", ".rgs", ".spec"}
# Wine's build files, which our CMakeLists replaces.
PIN_BUILD = {"Makefile.in"}
# Ours alone: the build's own files, never in a Wine directory (testlist.c is the winetest
# runner's table, which Wine's makefiles generate).
OURS_ONLY = {"CMakeLists.txt", "c_oracle.cmake", "rust_cohab_stub.c", "precomp.h", "testlist.c"}

_IDENT = re.compile(r"([A-Za-z_]\w*)\s*\(")


_COMMENT = re.compile(r"/\*.*?\*/|//[^\n]*", re.S)
_MACRO_CALL = re.compile(r"^[A-Z_][A-Z0-9_]*\(.*\)\s*$")


def functions(text: str) -> dict[str, str]:
    """Top-level function definitions by name -> body text (signature included).

    Wine's style is reliable enough for a line scanner: a definition's `{` and `}` sit in
    column 0. A name is the last identifier before `(` on the lines since the previous item."""
    out: dict[str, str] = {}
    lines = text.splitlines()
    start = 0
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("{"):
            # A column-0 macro call above the definition (`DEFINE_THISCALL_WRAPPER(f, 8)`) is
            # not its name: it named every thiscall function after the macro.
            sig_lines = lines[start:i]
            while len(sig_lines) > 1 and _MACRO_CALL.match(sig_lines[0]):
                sig_lines = sig_lines[1:]
            sig = "\n".join(sig_lines)
            # Name it from code only: a comment block above the definition ("perform the
            # conversion (rounding ...") named variant.c/vartype.c functions after words in it.
            code = _COMMENT.sub(" ", sig)
            names = _IDENT.findall(code.split("=")[0]) if "(" in code else []
            j = i
            while j < len(lines) and not lines[j].startswith("}"):
                j += 1
            # A struct/union/enum DEFINITION has no parameter list; a function whose parameter
            # is `const struct read_buffer *buffer` does. Testing only for a `struct` keyword
            # with no `(` after it dropped every such function, which hid ole32's whole
            # wine-11 property-read rewrite from the drift count.
            is_function = sig.rstrip().endswith(")")
            if names and (is_function or not re.search(r"\b(struct|union|enum)\b[^(]*$", sig)):
                # `static HRESULT WINAPI foo(...)`: the first identifier before `(` is the name.
                name = names[0]
                out[name] = "\n".join(lines[start : j + 1])
            i = j + 1
            start = i
            continue
        if (
            not line.strip()
            or line.rstrip().endswith(";")
            or line.startswith("#")
            or line.startswith("}")
        ):
            start = i + 1
        i += 1
    return out


def _norm(body: str) -> str:
    return "\n".join(ln.rstrip() for ln in body.splitlines() if ln.strip())


def _ours_lines(ours: str, pin: str) -> list[str]:
    theirs = {ln.strip() for ln in pin.splitlines()}
    return [ln.strip() for ln in ours.splitlines() if ln.strip() and ln.strip() not in theirs]


def pin_dir(module: Path, pin: Path) -> Path:
    """The pin's directory for `module` (dll/directx/wine/quartz -> <pin>/dlls/quartz;
    sdk/lib/strmbase -> <pin>/libs/strmbase)."""
    if module.parent.name == "winetests":  # modules/rostests/winetests/quartz
        d = pin / "dlls" / module.name / "tests"
        if d.is_dir():
            return d
    for sub in ("dlls", "libs", "programs"):
        d = pin / sub / module.name
        if d.is_dir():
            return d
    raise SystemExit(f"wine_pin: {module.name} is not in {pin} (dlls/, libs/, programs/)")


def pin_version(pin: Path) -> str:
    r = subprocess.run(
        ["git", "-C", str(pin), "describe", "--tags"], capture_output=True, text=True
    )
    if r.returncode != 0:
        raise SystemExit(f"wine_pin: cannot name the pin's version: {r.stderr.strip()}")
    return r.stdout.strip()


def drift(module: Path, upstream: Path) -> dict:
    """Every file both sides have (sources by function, anything else by bytes: a test's
    .avi/.mpg/.wav that its .rc embeds), and the files only one side has."""
    ours_files = {p.name for p in module.iterdir() if p.is_file() and p.name not in OURS_ONLY}
    pin_files = {p.name for p in upstream.iterdir() if p.is_file() and p.name not in PIN_BUILD}
    report = {
        "files": {},
        "ours_only_files": sorted(ours_files - pin_files),
        "pin_only_files": sorted(pin_files - ours_files),
        "data": {},
    }
    for name in sorted(ours_files & pin_files):
        if Path(name).suffix not in SOURCE_EXT:
            report["data"][name] = (module / name).read_bytes() == (upstream / name).read_bytes()
    for name in sorted(ours_files & pin_files):
        if Path(name).suffix not in SOURCE_EXT:
            continue
        a = (module / name).read_text(errors="replace")
        b = (upstream / name).read_text(errors="replace")
        fa, fb = functions(a), functions(b)
        report["files"][name] = {
            "identical": _norm(a) == _norm(b),
            "reactos_blocks": a.count("__REACTOS__"),
            "changed": sorted(n for n in fa.keys() & fb.keys() if _norm(fa[n]) != _norm(fb[n])),
            "pin_only": sorted(fb.keys() - fa.keys()),
            "ours_only": sorted(fa.keys() - fb.keys()),
            "functions": len(fb),
            # A file with no functions (.h/.rc/.spec/.idl) loses OUR LINES, not functions: a
            # ReactOS spec entry, the version block Wine's Makefile generates and we write.
            "ours_lines": [] if fa else _ours_lines(a, b),
        }
    return report


def cmd_drift(args) -> int:
    module, upstream = args.module, pin_dir(args.module, args.pin)
    r = drift(module, upstream)
    print(f"{module} vs {upstream} ({pin_version(args.pin)})")
    for name, f in r["files"].items():
        if f["identical"]:
            continue
        print(
            f"  {name}: {len(f['changed'])} changed of {f['functions']}"
            + (f", {f['reactos_blocks']} __REACTOS__" if f["reactos_blocks"] else "")
        )
        for k in ("pin_only", "ours_only"):
            if f[k]:
                print(f"    {k}: {' '.join(f[k])}")
    for k in ("pin_only_files", "ours_only_files"):
        if r[k]:
            print(f"  {k}: {' '.join(r[k])}")
    return 0


def _what(f: dict) -> str:
    parts = []
    if f["reactos_blocks"]:
        parts.append(f"{f['reactos_blocks']} __REACTOS__")
    if f["ours_only"]:
        parts.append("functions " + " ".join(f["ours_only"]))
    if f["ours_lines"]:
        parts.append(f"{len(f['ours_lines'])} line(s)")
    return ", ".join(parts)


def cmd_sync(args) -> int:
    module, upstream = args.module, pin_dir(args.module, args.pin)
    version = pin_version(args.pin)
    r = drift(module, upstream)
    refused, take, take_quietly = [], [], []
    for name, f in r["files"].items():
        if f["identical"]:
            continue
        loses = f["reactos_blocks"] or f["ours_only"] or f["ours_lines"]
        if name in args.keep:
            print(f"  keep {name} (ours, reviewed)")
            continue
        if loses and name in args.accept:
            print(f"  take {name} (accepted: drops {_what(f)})")
            take_quietly.append(name)
            continue
        if loses:
            why = []
            if f["reactos_blocks"]:
                why.append(f"{f['reactos_blocks']} __REACTOS__")
            if f["ours_only"]:
                why.append("ours only: " + " ".join(f["ours_only"]))
            if f["ours_lines"]:
                why.append(f"{len(f['ours_lines'])} line(s) of ours: {f['ours_lines'][0]!r}…")
            refused.append(f"{name} ({'; '.join(why)})")
        else:
            take.append(name)
    for name in take:
        print(f"  take {name}")
    for name in take + take_quietly:
        if args.write:
            (module / name).write_bytes((upstream / name).read_bytes())
    # Data (a test's media): the pin's bytes, new or changed. Nothing of ours lives in it.
    data = [n for n, same in r["data"].items() if not same]
    data += [n for n in r["pin_only_files"] if Path(n).suffix not in SOURCE_EXT]
    for name in sorted(data):
        print(f"  take {name} (data)")
        if args.write:
            (module / name).write_bytes((upstream / name).read_bytes())
    for name in r["pin_only_files"]:
        if Path(name).suffix in SOURCE_EXT:
            print(
                f"  NEW in the pin, not copied (add it to CMakeLists if the build wants it): {name}"
            )
    for name in refused:
        print(f"  REFUSED {name}: merge by hand, then re-run", file=sys.stderr)
    if args.write and not refused:
        _record(module, version)
    elif args.write:
        print(
            f"wine_pin: WINESYNC.txt not updated: {len(refused)} file(s) still unsynced",
            file=sys.stderr,
        )
    return 1 if refused else 0


def _record(module: Path, version: str) -> None:
    rel = module.resolve().relative_to(REPO).as_posix()
    if module.parent.name == "winetests":
        print(f"  WINESYNC.txt: {rel} rides its module's line (sync the module too)")
        return
    text = WINESYNC.read_text()
    pat = re.compile(rf"^({re.escape(rel)}\s+# Synced to )\S.*$", re.M)
    if not pat.search(text):
        raise SystemExit(f"wine_pin: {rel} has no line in {WINESYNC.relative_to(REPO)}")
    WINESYNC.write_text(pat.sub(lambda m: m.group(1) + version, text, count=1))
    print(f"  WINESYNC.txt: {rel} -> {version}")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name, fn in (("drift", cmd_drift), ("sync", cmd_sync)):
        p = sub.add_parser(name)
        p.add_argument("module", type=Path, help="our module directory")
        p.add_argument(
            "--pin", type=Path, default=Path.home() / "src/wine", help="the Wine checkout"
        )
        if name == "sync":
            p.add_argument("--write", action="store_true", help="copy the files (default: report)")
            p.add_argument(
                "--accept",
                action="append",
                default=[],
                metavar="FILE",
                help="take the pin's FILE although it drops something of ours: you have read "
                "what it drops and it is dead (say why in the commit)",
            )
            p.add_argument(
                "--keep",
                action="append",
                default=[],
                metavar="FILE",
                help="keep OUR FILE: you have read the pin's version and ours already has "
                "what matters (say why in the commit)",
            )
        p.set_defaults(fn=fn)
    args = ap.parse_args(argv)
    if not args.module.is_dir():
        raise SystemExit(f"wine_pin: {args.module} is not a directory")
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
