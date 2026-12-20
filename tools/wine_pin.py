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
    python3 tools/wine_pin.py baseline dll/win32/oleaut32 --rust sdk/lib/rust/oleaut32-rust/src \
        [--c-was wine-10.0]

`drift` reports, per function: changed, new in the pin (new surface), and only in our copy
(a ReactOS-ism, or something the pin dropped). `sync` copies the pin's files over ours, and
REFUSES a file that would lose something of ours (an `__REACTOS__` block, a function the pin
lacks, or for a file without functions any line the pin lacks) instead of resolving it
silently: `--accept FILE` takes the pin's anyway, `--keep FILE` keeps ours, each after a read.
`--merge` instead three-way merges each such file, with Wine at the tag WINESYNC says our C
was synced to (`--base TAG` overrides) as the base: our changes and Wine's both survive, a
clean merge is taken, and a CONFLICT is written with git's markers for a hand to resolve
(the module stays unrecorded until it is). Without --write it only says what it would do.

`baseline` answers what `drift` cannot once a module is already Rust: WHICH Wine the Rust
follows. Our Rust was not necessarily translated from the C we flipped away from -- each file
was ported from its own Wine snapshot (oleaut32's typelib from ~wine-11.0 while our C said
10.0; ole32's stg_prop from a snapshot OLDER than the C), so "old C -> pin" miscounts the
work in both directions. For each C file it fetches the file at every tag up to the pin,
takes the function names that some tags have and others lack, and scores each tag by how
many of those disagree with the `fn` names in the Rust. The lowest-scoring tag range is the
baseline; the changed-function count is measured from its newest tag to the pin, and a
baseline older than `--c-was` is flagged OLDER_THAN_C (that Rust shipped missing fixes our
C had). Names are evidence, not proof: the deciding names are printed so you can check.
"""

from __future__ import annotations

import argparse
import itertools
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request
from collections.abc import Callable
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
_COMMENT_OR_LITERAL = re.compile(
    r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'|/\*.*?\*/|//[^\n]*', re.S
)


def strip_c_comments(text: str) -> str:
    """C comments replaced by a space, with string and char literals lexed first: a bare
    `//` pattern ate the rest of `L"http://xml.org/sax/features/..."` in msxml3's
    saxreader.c (wine-11.23), and with it the line's closing brace."""
    return _COMMENT_OR_LITERAL.sub(lambda m: m.group(0) if m.group(0)[0] in "\"'" else " ", text)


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
            code = strip_c_comments(sig)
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
                # `static HRESULT WINAPI foo(...)`: the first identifier before `(` is the name,
                # unless it is an ALL-CAPS attribute macro with more of the signature after it:
                # `static void PRINTF_ATTR(4, 5) declare_in_varying(...)` named three
                # glsl_shader.c functions PRINTF_ATTR, one overwriting the next.
                while len(names) > 1 and re.fullmatch(r"[A-Z_][A-Z0-9_]*", names[0]):
                    names = names[1:]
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


# Wine's mechanical respellings, which change bytes and not meaning. Used only to COUNT
# changed functions (what a re-buy would be paid for); `sync` still copies on any byte
# difference. heap_alloc/heap_free -> malloc/free counted every allocator-touching function
# in ole32 as changed; DOUBLE -> double (wine-10.12) counted 24 of vartype.c's.
_COSMETIC = (
    (re.compile(r"\bDOUBLE\b"), "double"),
    (re.compile(r"\bheap_free\b"), "free"),
    (re.compile(r"\bheap_alloc\b"), "malloc"),
    (re.compile(r"\bheap_realloc\b"), "realloc"),
    (re.compile(r"[ \t]+"), " "),
)


def _semantic(body: str) -> str:
    out = _norm(body)
    for pat, rep in _COSMETIC:
        out = pat.sub(rep, out)
    return "\n".join(ln.strip() for ln in out.splitlines())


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


def _eol(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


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
            # CRLF-insensitive: .gitattributes checks some of ours out as CRLF (a .manifest)
            report["data"][name] = _eol((module / name).read_bytes()) == _eol(
                (upstream / name).read_bytes()
            )
    for name in sorted(ours_files & pin_files):
        if Path(name).suffix not in SOURCE_EXT:
            continue
        a = (module / name).read_text(errors="replace")
        b = (upstream / name).read_text(errors="replace")
        fa, fb = functions(a), functions(b)
        report["files"][name] = {
            "identical": _norm(a) == _norm(b),
            "reactos_blocks": a.count("__REACTOS__"),
            "changed": sorted(
                n for n in fa.keys() & fb.keys() if _semantic(fa[n]) != _semantic(fb[n])
            ),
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
            refused.append((name, f"{name} ({'; '.join(why)})"))
        else:
            take.append(name)
    for name in take:
        print(f"  take {name}")
    for name in take + take_quietly:
        if args.write:
            (module / name).write_bytes((upstream / name).read_bytes())
    # Data (a test's media): the pin's bytes, new or changed. Nothing of ours lives in it.
    data = [n for n, same in r["data"].items() if not same]
    # A file only the pin has is a test's new media in a winetests dir. In a module it is
    # Wine's resource layout (comdlg32's icons; ours live in res/), so it is only reported.
    new_data = [n for n in r["pin_only_files"] if Path(n).suffix not in SOURCE_EXT]
    if args.module.parent.name == "winetests":
        data += new_data
    else:
        for name in new_data:
            print(f"  NEW data in the pin, not copied (ours has its own resource layout): {name}")
    for name in sorted(data):
        print(f"  take {name} (data)")
        if args.write:
            (module / name).write_bytes((upstream / name).read_bytes())
    for name in r["pin_only_files"]:
        if Path(name).suffix in SOURCE_EXT:
            print(
                f"  NEW in the pin, not copied (add it to CMakeLists if the build wants it): {name}"
            )
    if args.merge and refused:
        _, conflicted = _merge_refused(args, upstream, [n for n, _ in refused])
        refused = [(n, f"{n} (conflicts)") for n in conflicted]
    for _, why in refused:
        print(f"  REFUSED {why}: merge by hand, then re-run", file=sys.stderr)
    if args.write and not refused:
        _record(module, version)
    elif args.write:
        print(
            f"wine_pin: WINESYNC.txt not updated: {len(refused)} file(s) still unsynced",
            file=sys.stderr,
        )
    return 1 if refused else 0


def merge3(ours: str, base: str, theirs: str) -> tuple[str, int]:
    """git merge-file of (ours, base, theirs): the merged text and its conflict count."""
    import tempfile

    with tempfile.TemporaryDirectory() as d:
        paths = []
        for name, text in (("ours", ours), ("base", base), ("theirs", theirs)):
            f = Path(d) / name
            f.write_text(text)
            paths.append(str(f))
        r = subprocess.run(
            ["git", "merge-file", "-p", "-L", "ours", "-L", "base", "-L", "wine", *paths],
            capture_output=True,
            text=True,
        )
    if r.returncode < 0 or r.returncode > 127:
        raise SystemExit(f"wine_pin: git merge-file failed: {r.stderr.strip()}")
    return r.stdout, r.returncode


# `dll/directx/wine/d3dx9_24 => 43 # Synced to wine-10.1-dev (b00c7619f1b)`: one line for a
# numbered family (d3dx9_24 .. d3dx9_43 build one source), and a version that may be a dev
# snapshot named by its commit.
_WINESYNC_LINE = re.compile(
    r"^(?P<path>\S+?)/?(?:\s*=>\s*(?P<hi>\d+))?\s+#\s*Synced to\s+(?P<ver>.+?)\s*$", re.M
)
_SNAPSHOT = re.compile(r"\(([0-9a-f]{7,40})\)")


def _winesync_line(rel: str, text: str) -> re.Match | None:
    """The WINESYNC line covering module `rel`, its own or its family's `X_lo => hi` line."""
    for m in _WINESYNC_LINE.finditer(text):
        path, hi = m.group("path"), m.group("hi")
        if path == rel:
            return m
        fam = re.fullmatch(r"(.*_)(\d+)", path)
        mine = re.fullmatch(r"(.*_)(\d+)", rel)
        if (
            hi
            and fam
            and mine
            and fam.group(1) == mine.group(1)
            and int(fam.group(2)) <= int(mine.group(2)) <= int(hi)
        ):
            return m
    return None


def synced_tag(module: Path) -> str | None:
    """The Wine ref WINESYNC says the module's C was synced to: the snapshot commit of a
    `wine-X.Y-dev (sha)` line (exact, where the next tag would not be), else the tag."""
    rel = module.resolve().relative_to(REPO).as_posix()
    m = _winesync_line(rel, WINESYNC.read_text())
    if m is None:
        return None
    snap = _SNAPSHOT.search(m.group("ver"))
    return snap.group(1) if snap else c_was_tag(m.group("ver"))


def _merge_refused(args, upstream: Path, names: list[str]) -> tuple[list[str], list[str]]:
    """Three-way merge each refused file; (cleanly merged, still conflicted) names."""
    base_tag = args.base or synced_tag(args.module)
    if base_tag is None:
        raise SystemExit(
            f"wine_pin: no WINESYNC tag for {args.module} to merge from; pass --base wine-X.Y"
        )
    sub = upstream.resolve().relative_to(args.pin.resolve()).as_posix()
    clean, conflicted = [], []
    for name in names:
        base = fetch_tag_file(base_tag, f"{sub}/{name}")
        if base is None:
            print(f"  CONFLICT {name}: not in {base_tag}, nothing to merge from", file=sys.stderr)
            conflicted.append(name)
            continue
        ours = (args.module / name).read_text(errors="replace")
        theirs = (upstream / name).read_text(errors="replace")
        text, n = merge3(ours, base, theirs)
        if n:
            print(
                f"  CONFLICT {name}: {n} hunk(s) vs {base_tag}"
                + (", markers written" if args.write else ""),
                file=sys.stderr,
            )
            conflicted.append(name)
        else:
            print(f"  merged {name} (3-way vs {base_tag}, clean)")
            clean.append(name)
        if args.write:
            (args.module / name).write_text(text)
    return clean, conflicted


def _record(module: Path, version: str) -> None:
    rel = module.resolve().relative_to(REPO).as_posix()
    if module.parent.name == "winetests":
        print(f"  WINESYNC.txt: {rel} rides its module's line (sync the module too)")
        return
    text = WINESYNC.read_text()
    m = _winesync_line(rel, text)
    if m is None:
        raise SystemExit(f"wine_pin: {rel} has no line in {WINESYNC.relative_to(REPO)}")
    WINESYNC.write_text(text[: m.start("ver")] + version + text[m.end("ver") :])
    print(f"  WINESYNC.txt: {m.group('path')} (covers {rel}) -> {version}")


# ---- baseline: which Wine tag a module's RUST follows -------------------------------------

WINE_REMOTE = "https://gitlab.winehq.org/wine/wine.git"
WINE_RAW = "https://gitlab.winehq.org/wine/wine/-/raw/{tag}/{path}"
TAG_CACHE = Path.home() / ".cache/vibeos/wine-tags"
_TAG_RE = re.compile(r"refs/tags/(wine-(\d+)\.(\d+))$")
_RUST_FN = re.compile(r"\bfn\s+([A-Za-z_]\w*)")
_RUST_LINE_COMMENT = re.compile(r"//[^\n]*")

Fetch = Callable[[str, str], "str | None"]


def _tag_key(tag: str) -> tuple[int, int]:
    major, minor = tag.removeprefix("wine-").split(".")
    return int(major), int(minor)


def release_tags(since: str, until: str) -> list[str]:
    """Wine's release tags in [since, until], oldest first (from the remote: the pin is a
    shallow clone that holds only its own tag)."""
    r = subprocess.run(
        ["git", "ls-remote", "--tags", WINE_REMOTE], capture_output=True, text=True, timeout=120
    )
    if r.returncode != 0:
        raise SystemExit(f"wine_pin: cannot list Wine's tags: {r.stderr.strip()}")
    tags = {m.group(1) for ln in r.stdout.splitlines() if (m := _TAG_RE.search(ln))}
    lo, hi = _tag_key(since), _tag_key(until)
    return sorted((t for t in tags if lo <= _tag_key(t) <= hi), key=_tag_key)


def fetch_tag_file(tag: str, path: str) -> str | None:
    """`path` (relative to Wine's root) at `tag`, or None when the tag lacks it. Cached:
    a tag's contents never change. A network failure is fatal, never a silent "absent"."""
    cache = TAG_CACHE / tag / path
    missing = cache.with_name(cache.name + ".absent")
    if cache.is_file():
        return cache.read_text(errors="replace")
    if missing.is_file():
        return None
    try:
        with urllib.request.urlopen(WINE_RAW.format(tag=tag, path=path), timeout=60) as resp:
            data = resp.read()
    except urllib.error.HTTPError as e:
        if e.code != 404:
            raise SystemExit(f"wine_pin: fetching {path} at {tag}: HTTP {e.code}") from e
        missing.parent.mkdir(parents=True, exist_ok=True)
        missing.touch()
        return None
    except urllib.error.URLError as e:
        raise SystemExit(f"wine_pin: fetching {path} at {tag}: {e.reason}") from e
    cache.parent.mkdir(parents=True, exist_ok=True)
    cache.write_bytes(data)
    return data.decode(errors="replace")


def rust_fn_names(rust_dir: Path) -> set[str]:
    names: set[str] = set()
    # prune cargo `target` dirs BEFORE descending into them
    for root, dirs, files in os.walk(rust_dir):
        dirs[:] = [d for d in dirs if d != "target"]
        for f in files:
            if f.endswith(".rs"):
                text = (Path(root) / f).read_text(errors="replace")
                names.update(_RUST_FN.findall(_RUST_LINE_COMMENT.sub("", text)))
    return names


def file_baseline(
    path: str,
    tags: list[str],
    rust: set[str],
    fetch: Fetch,
    pin_text: str,
    floor: str | None = None,
    elsewhere: dict[str, set[str]] | None = None,
) -> dict:
    """Score every tag's version of one C file against the Rust's fn names.

    The names place the Rust in a RANGE of tags; a body that changed inside that range
    without adding or dropping a name is invisible to them. So the worklist (`changed_to_pin`)
    is measured from the OLDEST tag in the range at or after *floor* (the tag our C was synced
    from), never from the newest: crypt32's cert.rs placed at wine-9.0..11.12, and measuring
    from 11.12 silently dropped four functions changed in 10.13-11.10 from the work.

    *elsewhere* maps a tag to the names the module's OTHER files define there. A name that
    leaves this file while another file defines it was moved, not dropped, and says nothing
    about the Rust's age: rpcrt4's delegating_* moved cstub.c -> thunks.c at wine-9.8, the
    Rust followed, and the crate-wide name set pinned cstub.rs to wine-9.0..9.7, a false
    OLDER_THAN_C."""
    per_tag: dict[str, dict[str, str]] = {}
    for tag in tags:
        text = fetch(tag, path)
        if text is not None:
            per_tag[tag] = functions(text)
    if not per_tag:
        return {"file": path, "verdict": "NOT_IN_TAGS"}
    sets = {t: set(f) for t, f in per_tag.items()}
    informative = set.union(*sets.values()) - set.intersection(*sets.values())
    present = [t for t in tags if t in sets]  # `tags` is in release order
    moved: set[str] = set()
    if elsewhere:
        moved = {
            n
            for n in informative
            if any(n not in sets[t] and n in elsewhere.get(t, ()) for t in present)
        }
        informative -= moved
    # When the body of a function last changed, over the tags that have the file: for a
    # file whose names never move this is the whole answer -- the short list to check
    # against the Rust by hand, instead of every function the old C differs in.
    last_changed: dict[str, str] = {}
    for prev, cur in itertools.pairwise(present):
        for fn_name, body in per_tag[cur].items():
            old = per_tag[prev].get(fn_name)
            if old is None or _semantic(old) != _semantic(body):
                last_changed[fn_name] = cur
    if not informative:
        return {
            "file": path,
            "verdict": "INDISTINGUISHABLE",
            "tags": [present[0], present[-1]],
            "last_changed": last_changed,
        }
    score = {t: sum((n in sets[t]) != (n in rust) for n in informative) for t in present}
    best = min(score.values())
    best_tags = [t for t in present if score[t] == best]
    newest = best_tags[-1]
    at_or_after = [t for t in best_tags if floor is None or _tag_key(t) >= _tag_key(floor)]
    base = at_or_after[0] if at_or_after else newest
    pin_fns = functions(pin_text)
    base_fns = per_tag[base]
    changed = sorted(
        n for n in pin_fns if n not in base_fns or _semantic(base_fns[n]) != _semantic(pin_fns[n])
    )
    return {
        "file": path,
        "verdict": "MATCH" if best == 0 else "BEST_FIT",
        "mismatches": best,
        "tags": [best_tags[0], newest],
        "base": base,
        # the names that decide it: present in the Rust and in the baseline, or in neither
        "evidence_has": sorted(n for n in informative if n in rust and n in sets[base]),
        "evidence_lacks": sorted(n for n in informative if n not in rust and n not in sets[base]),
        "disagree": sorted(n for n in informative if (n in sets[base]) != (n in rust)),
        "changed_to_pin": changed,
        # dropped upstream after the baseline: the Rust still carries it
        "removed_in_pin": sorted(base_fns.keys() - pin_fns.keys() - moved),
        # left this file for another of the module's files: not evidence, not owed here
        "moved": sorted(moved),
        "last_changed": last_changed,
    }


def baseline(
    module: Path,
    pin: Path,
    rust_dir: Path,
    tags: list[str],
    fetch: Fetch,
    floor: str | None = None,
) -> list[dict]:
    upstream = pin_dir(module, pin)
    rel = upstream.relative_to(pin)
    rust = rust_fn_names(rust_dir)
    files = [c for c in sorted(upstream.glob("*.c")) if (module / c.name).is_file()]
    # Every file's names at every tag (the fetch is cached on disk), so a function that moved
    # between two of the module's files is told apart from one that was dropped.
    names: dict[str, dict[str, set[str]]] = {}
    for c in sorted(upstream.glob("*.c")):
        per: dict[str, set[str]] = {}
        for tag in tags:
            text = fetch(tag, f"{rel}/{c.name}")
            if text is not None:
                per[tag] = set(functions(text))
        names[c.name] = per
    out = []
    for c in files:
        elsewhere = {
            t: set().union(*(per.get(t, set()) for n, per in names.items() if n != c.name))
            for t in tags
        }
        out.append(
            file_baseline(
                f"{rel}/{c.name}",
                tags,
                rust,
                fetch,
                c.read_text(errors="replace"),
                floor,
                elsewhere,
            )
        )
    return out


def _pin_tag(pin: Path) -> str:
    tag = pin_version(pin)
    if not _TAG_RE.search("refs/tags/" + tag):
        raise SystemExit(f"wine_pin: the pin is at {tag}, not a release tag")
    return tag


def measure(
    module: Path, rust: Path, pin: Path, tags: list[str], c_was: str | None, fetch: Fetch
) -> list[dict]:
    """baseline(), plus each placed file's `older_than_c` against the tag our C was at."""
    rows = baseline(module, pin, rust, tags, fetch, c_was)
    floor = _tag_key(c_was) if c_was else None
    for r in rows:
        if floor and "tags" in r and r["verdict"] in ("MATCH", "BEST_FIT"):
            r["older_than_c"] = _tag_key(r["tags"][1]) < floor
    return rows


def late_changes(row: dict, floor: str) -> list[tuple[str, str]]:
    """An INDISTINGUISHABLE file's functions that changed after `floor`, as (tag, name)."""
    key = _tag_key(floor)
    return sorted((t, f) for f, t in row["last_changed"].items() if _tag_key(t) > key)


def cmd_baseline(args) -> int:
    if args.c_was:
        # Take --c-was as WINESYNC spells it too (WineStaging-4.0, Wine-10.0): an unmapped
        # spelling crashed deep in the tag sort instead of saying what was wrong.
        tag = c_was_tag(args.c_was)
        if tag is None:
            sys.exit(f"wine_pin baseline: --c-was {args.c_was!r} is not a Wine tag (wine-X.Y)")
        args.c_was = tag
    pin_tag = _pin_tag(args.pin)
    tags = release_tags(args.since, pin_tag)
    rows = measure(args.module, args.rust, args.pin, tags, args.c_was, fetch_tag_file)
    if args.json:
        print(json.dumps({"pin": pin_tag, "files": rows}, indent=1))
        return 0
    print(f"{args.module}: Rust {args.rust} vs Wine {args.since}..{pin_tag}")
    for r in rows:
        name = r["file"].rsplit("/", 1)[-1]
        if r["verdict"] == "NOT_IN_TAGS":
            print(f"  {name}: NOT_IN_TAGS")
            continue
        if r["verdict"] == "INDISTINGUISHABLE":
            # names cannot place it: list what changed after the C we flipped from
            late = late_changes(r, args.c_was or args.since)
            print(
                f"  {name}: INDISTINGUISHABLE by names; {len(late)} changed after "
                f"{args.c_was or args.since} (check each against the Rust)"
            )
            for t, f in late:
                print(f"    {t}  {f}")
            continue
        lo, hi = r["tags"]
        span = lo if lo == hi else f"{lo}..{hi}"
        flag = "  OLDER_THAN_C" if r.get("older_than_c") else ""
        print(
            f"  {name}: {r['verdict']} {span} ({r['mismatches']} mismatch)"
            f" -> {len(r['changed_to_pin'])} changed, {len(r['removed_in_pin'])} removed"
            f" to {pin_tag}{flag}"
        )
        if r["removed_in_pin"]:
            print(f"    removed: {' '.join(r['removed_in_pin'])}")
        if r["disagree"]:
            print(f"    disagree: {' '.join(r['disagree'][:12])}")
        if args.verbose:
            print(f"    changed: {' '.join(r['changed_to_pin'])}")
    return 0


_SYNCED = re.compile(r"^((?:dll|base|win32ss)/\S+?)/?\s+#\s*Synced to\s+(.+?)\s*$", re.M)
_CELL_BODY = re.compile(r'"([\w-]+-rust)"')


_C_TABLE = re.compile(
    r"^[^\n;{}()#]*?\b(\w+)\s*\[[^\]]*\](?:\s*\[[^\]]*\])*\s*(?:\)\s*\([^)]*\))?\s*=\s*\{", re.M
)
_C_FPTR_TABLE = re.compile(
    r"^[^\n;{}#]*\(\s*\*\s*(?:const\s+)?(\w+)\s*\[[^\]]*\]\s*\)\s*\([^)]*\)\s*=\s*\{", re.M
)


def _balanced(text: str, i: int, open_: str, close: str) -> int:
    """Index just past the bracket that closes the one at text[i]."""
    depth = 0
    for j in range(i, len(text)):
        depth += (text[j] == open_) - (text[j] == close)
        if depth == 0:
            return j + 1
    raise ValueError("unbalanced")


_C_LITERAL = re.compile(r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'')


def c_tables(text: str) -> dict[str, str]:
    """Top-level array initializers by name -> the `{...}` body, comments removed.

    Brackets are matched on a copy with string and char literals blanked to the same
    length: msxml3's wine-11.23 xpath.c and xmlregexp.c are parsers full of `'{'` and
    `"}"`, and counting those crashed `residue` with "unbalanced". The body is still
    sliced from the real text, so a table of strings compares by its strings."""
    text = strip_c_comments(text)
    scan = _C_LITERAL.sub(lambda m: " " * len(m.group(0)), text)
    out: dict[str, str] = {}
    for rx in (_C_TABLE, _C_FPTR_TABLE):
        for m in rx.finditer(scan):
            i = m.end() - 1
            out[m.group(1)] = text[i : _balanced(scan, i, "{", "}")]
    return out


def rust_table(text: str, name: str) -> str | None:
    """The initializer of `static [mut] NAME: [..] = ..;` (a `const` inside a fn counts too)."""
    m = re.search(rf"\b(?:static(?:\s+mut)?|const)\s+{re.escape(name)}\s*:", text)
    if m is None:
        return None
    eq = text.index("=", text.index("]", m.end()))
    i = text.index("[", eq)
    return text[i : _balanced(text, i, "[", "]")]


_DEFINE = re.compile(r"^[ \t]*#[ \t]*define[ \t]+(\w+)((?:.*\\\r?\n)*.*)$", re.M)
_WORD = re.compile(r"\b[A-Za-z_]\w*\b")
_RUST_BRACE_LITERAL = re.compile(r'"(?:\\.|[^"\\])*"|b?\'[{}]\'')


def _defines(files: dict[str, str]) -> dict[str, set[str]]:
    """Macro name -> its definitions (parameters included), whitespace and comments normalized."""
    out: dict[str, set[str]] = {}
    for text in files.values():
        for m in _DEFINE.finditer(strip_c_comments(text)):
            out.setdefault(m.group(1), set()).add(" ".join(m.group(2).replace("\\", " ").split()))
    return out


def moved_macros(base_c: dict[str, str], c: dict[str, str]) -> set[str]:
    """Macros defined on both sides whose definition changed, plus every macro built on one."""
    old, new = _defines(base_c), _defines(c)
    moved = {n for n, d in new.items() if n in old and old[n] != d}
    uses = {n: {w for d in ds for w in _WORD.findall(d)} - {n} for n, ds in new.items()}
    grew = True
    while grew:
        more = {n for n, w in uses.items() if n not in moved and n in old and w & moved}
        moved |= more
        grew = bool(more)
    return moved


def rust_fn(text: str, name: str) -> str | None:
    """`fn NAME`'s body, or None when the Rust has no such function with a body."""
    scan = _RUST_BRACE_LITERAL.sub(lambda m: " " * len(m.group(0)), text)
    for m in re.finditer(rf"\bfn\s+{re.escape(name)}\b[^;{{]*\{{", scan):
        return text[m.end() - 1 : _balanced(scan, m.end() - 1, "{", "}")]
    return None


def stale_expansions(base_c: dict[str, str], c: dict[str, str], rust: dict[str, str]) -> list[dict]:
    """C whose text the sync left alone while a macro in it moved, and whose Rust lost the name.

    wine-11.23 dropped STATE_CLIPPLANE, so every later STATE_* moved down by 8. The rows of
    wined3d's misc_state_template_* still read `STATE_BLEND`, so nothing compared as changed,
    and the Rust kept the 10.0 arithmetic it had been expanded to: index 390 in a 385-entry
    table, a panic in every Direct3D create on a real GL. A twin that spells the macro's name
    follows the header; one that does not is read by hand."""
    moved = moved_macros(base_c, c)
    if not moved:
        return []
    rtext = _RUST_LINE_COMMENT.sub("", "\n".join(rust.values()))
    out = []
    for f in sorted(c):
        for kind, items, twin in (("table", c_tables, rust_table), ("fn", functions, rust_fn)):
            base = items(base_c.get(f, ""))
            for name, body in sorted(items(c[f]).items()):
                if name not in base or _norm(base[name]) != _norm(body):
                    continue  # new or changed: the sync's own buy list has it
                used = set(_WORD.findall(body)) & moved
                rbody = twin(rtext, name) if used else None
                if rbody is None:
                    continue
                lost = sorted(used - set(_WORD.findall(rbody)))
                if lost:
                    out.append({"file": f, "kind": kind, "name": name, "macros": lost})
    return out


def residue(base_c: dict[str, str], c: dict[str, str], rust: dict[str, str]) -> dict:
    """What a C sync leaves behind in Rust that no compile error and no purchase covers.

    `removed`: a function the base C defined, the synced C does not, and the Rust still
    does -- wine-11.23 dropped 31 from wined3d and the buy list (changed + added) never
    named them. `tables`: an array whose entries name the module's functions in an order the
    Rust twin does not follow. wined3d_cs_op_handlers is indexed by opcode; 11.23 inserted
    DISCARD_RESOURCE at 3 and the 11.19 table compiled fine while dispatching every later op
    to the wrong handler. `stale`: see stale_expansions. Both inputs are {file: text}."""
    base_fns = set().union(*(functions(t) for t in base_c.values())) if base_c else set()
    fns: set[str] = set().union(*(functions(t) for t in c.values())) if c else set()
    fns.discard("sizeof")  # `static const BYTE fmt[sizeof(HEADER)] = {` parses as a definition
    rtext = "\n".join(rust.values())
    rust_fns = set(_RUST_FN.findall(_RUST_LINE_COMMENT.sub("", rtext)))
    removed = sorted((base_fns - fns) & rust_fns)
    tables = []
    for f in sorted(c):
        for name, body in sorted(c_tables(c[f]).items()):
            # Not the words inside literals: jscript's {L"stringify", JSON_stringify} also names
            # a C function called stringify, which read as missing from the Rust.
            want = [t for t in _WORD.findall(_C_LITERAL.sub("", body)) if t in fns]
            if not want:
                continue
            rbody = rust_table(rtext, name)
            if rbody is None:
                continue
            got = [t for t in _WORD.findall(_RUST_BRACE_LITERAL.sub("", rbody)) if t in fns]
            if got != want:
                tables.append(
                    {
                        "file": f,
                        "table": name,
                        "c": len(want),
                        "rust": len(got),
                        "missing": sorted(set(want) - set(got)),
                        "extra": sorted(set(got) - set(want)),
                    }
                )
    return {"removed": removed, "tables": tables, "stale": stale_expansions(base_c, c, rust)}


def _rust_sources(root: Path) -> list[Path]:
    """Every .rs under `root`, never descending into a cargo `target/` (pruned BEFORE descent)."""
    out = []
    for d, dirs, files in os.walk(root):
        dirs[:] = [x for x in dirs if x != "target"]
        out += [Path(d) / f for f in files if f.endswith(".rs")]
    return out


def cmd_residue(args) -> int:
    rel = args.module.resolve().relative_to(REPO)

    def at(rev: str) -> dict[str, str]:
        names = subprocess.run(
            ["git", "-C", str(REPO), "ls-tree", "--name-only", f"{rev}:{rel}"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.split()
        return {
            n: subprocess.run(
                ["git", "-C", str(REPO), "show", f"{rev}:{rel}/{n}"],
                capture_output=True,
                text=True,
                errors="replace",
                check=True,
            ).stdout
            for n in names
            if n.endswith((".c", ".h"))
        }

    c = {p.name: p.read_text(errors="replace") for p in sorted(args.module.glob("*.[ch]"))}
    base = at(args.base)
    for h in args.header:  # a shared header lives outside the module
        key = str(h.resolve().relative_to(REPO))
        c[key] = h.read_text(errors="replace")
        old = subprocess.run(
            ["git", "-C", str(REPO), "show", f"{args.base}:{key}"],
            capture_output=True,
            text=True,
            errors="replace",
        )
        if old.returncode:
            raise SystemExit(f"wine_pin: {key} does not exist at {args.base}")
        base[key] = old.stdout
    rust = {str(p): p.read_text(errors="replace") for p in sorted(_rust_sources(args.rust))}
    out = residue(base, c, rust)
    if args.json:
        print(json.dumps(out, indent=1))
    else:
        for n in out["removed"]:
            print(f"REMOVED  {n}: the C no longer defines it; the Rust still does")
        for t in out["tables"]:
            print(
                f"TABLE    {t['file']}:{t['table']}: C names {t['c']} functions, Rust {t['rust']}"
                f"; missing {t['missing'][:6]} extra {t['extra'][:6]}"
            )
        for t in out["stale"]:
            print(
                f"STALE    {t['file']}:{t['name']} ({t['kind']}): unchanged C, but the value of "
                f"{', '.join(t['macros'][:6])} moved and the Rust does not name it"
            )
        print(
            f"residue: {len(out['removed'])} removed, {len(out['tables'])} table(s) out of order, "
            f"{len(out['stale'])} stale expansion(s)"
        )
    return 1 if any(out.values()) else 0


def flipped_modules(repo: Path = REPO) -> list[tuple[Path, str, Path | None]]:
    """(module, synced-to, Rust crate src) for every WINESYNC module whose C is cohab-flipped.

    The crate is the one the module's cargo cell links (dinput8's cell builds dinput-rust),
    falling back to `<name>-rust`; None when neither exists.
    """
    out = []
    for rel, ver in _SYNCED.findall((repo / "media/doc/WINESYNC.txt").read_text()):
        module = repo / rel
        if not (module / "rust_cohab_stub.c").is_file():
            continue
        name = module.name
        crate = None
        build = repo / "sdk/lib/rust" / f"{name}-cargo" / "build.rs"
        if build.is_file():
            hit = _CELL_BODY.search(build.read_text(errors="replace"))
            crate = hit and repo / "sdk/lib/rust" / hit.group(1) / "src"
        if crate is None or not crate.is_dir():
            crate = repo / "sdk/lib/rust" / f"{name}-rust" / "src"
        out.append((module, ver, crate if crate.is_dir() else None))
    return out


def c_was_tag(synced: str) -> str | None:
    """WINESYNC's `Wine-10.0`, `wine-10.1-dev (..)`, `WineStaging-4.18` -> `wine-X.Y`."""
    m = re.match(r"wine(?:staging)?-(\d+)\.(\d+)", synced, re.I)
    return m and f"wine-{m.group(1)}.{m.group(2)}"


def summarize(rows: list[dict], c_was: str | None, since: str) -> dict:
    floor = c_was or since
    out = {"files": len(rows), "changed": 0, "removed": 0, "to_check": 0, "older_than_c": []}
    for r in rows:
        if r["verdict"] == "INDISTINGUISHABLE":
            out["to_check"] += len(late_changes(r, floor))
        elif "changed_to_pin" in r:
            out["changed"] += len(r["changed_to_pin"])
            out["removed"] += len(r["removed_in_pin"])
            if r.get("older_than_c"):
                out["older_than_c"].append(r["file"].rsplit("/", 1)[-1])
    return out


def cmd_sweep(args) -> int:
    """Every flipped Wine DLL not at the pin, measured from the tag its Rust follows."""
    pin_tag = _pin_tag(args.pin)
    tags = release_tags(args.since, pin_tag)
    table = []
    for module, synced, crate in flipped_modules():
        rel = str(module.relative_to(REPO))
        c_was = c_was_tag(synced)
        if c_was == pin_tag:
            continue
        row: dict = {"module": rel, "synced": synced, "c_was": c_was}
        if crate is None:
            row["error"] = "no Rust crate found (cargo cell body or <name>-rust)"
        else:
            try:
                rows = measure(module, crate, args.pin, tags, c_was, fetch_tag_file)
                if rows:
                    row.update(summarize(rows, c_was, args.since))
                else:
                    # twain_32 and usp10 are spec-only in Wine 11: a "0 files, 0 changed" row
                    # would read as up to date when there is nothing upstream to follow.
                    row["error"] = "no C file of ours is in the pin (spec-only upstream?)"
            except (SystemExit, OSError) as e:
                row["error"] = str(e)
        table.append(row)
        print(f"  measured {rel}", file=sys.stderr, flush=True)
    if args.json:
        print(json.dumps({"pin": pin_tag, "modules": table}, indent=1))
        return 0
    work = sorted(
        (r for r in table if "error" not in r), key=lambda r: -(r["changed"] + r["to_check"])
    )
    print(f"{'module':40} {'synced':16} files changed removed to_check  older_than_c")
    for r in work:
        print(
            f"{r['module']:40} {r['c_was'] or '?':16} {r['files']:5} {r['changed']:7} "
            f"{r['removed']:7} {r['to_check']:8}  {' '.join(r['older_than_c'])}"
        )
    for r in table:
        if "error" in r:
            print(f"{r['module']:40} ERROR: {r['error']}")
    return 0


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
                "--merge",
                action="store_true",
                help="three-way merge each file that would lose something of ours, against "
                "Wine at the module's WINESYNC tag; conflicts are written with markers",
            )
            p.add_argument("--base", help="the merge base's Wine tag (default: from WINESYNC)")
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
    p = sub.add_parser("baseline", help="which Wine tag the module's Rust follows")
    p.add_argument("module", type=Path, help="our module directory (its C)")
    p.add_argument("--rust", type=Path, required=True, help="the Rust crate's src directory")
    p.add_argument("--pin", type=Path, default=Path.home() / "src/wine", help="the Wine checkout")
    p.add_argument("--since", default="wine-9.0", help="oldest tag to consider")
    p.add_argument("--c-was", help="the tag our C was synced to when the Rust was flipped")
    p.add_argument("--json", action="store_true")
    p.add_argument("-v", "--verbose", action="store_true", help="list the changed functions")
    p.set_defaults(fn=cmd_baseline)
    p = sub.add_parser(
        "residue",
        help="after a C sync: functions the C dropped, tables out of order, stale macro values",
    )
    p.add_argument("module", type=Path, help="our module directory (its synced C)")
    p.add_argument("--rust", type=Path, required=True, help="the Rust crate's src directory")
    p.add_argument("--base", required=True, help="git revision of the C before the sync")
    p.add_argument(
        "--header",
        type=Path,
        action="append",
        default=[],
        help="a shared header outside the module whose macros count too (repeatable)",
    )
    p.add_argument("--json", action="store_true")
    p.set_defaults(fn=cmd_residue)
    p = sub.add_parser("sweep", help="baseline every flipped Wine DLL not at the pin")
    p.add_argument("--pin", type=Path, default=Path.home() / "src/wine", help="the Wine checkout")
    p.add_argument("--since", default="wine-9.0", help="oldest tag to consider")
    p.add_argument("--json", action="store_true")
    p.set_defaults(fn=cmd_sweep, module=None)
    args = ap.parse_args(argv)
    if args.module is not None and not args.module.is_dir():
        raise SystemExit(f"wine_pin: {args.module} is not a directory")
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
