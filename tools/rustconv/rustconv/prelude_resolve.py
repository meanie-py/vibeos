"""Fill a new crate's prelude from what the rest of the tree already agrees on.

WHY THIS EXISTS
---------------
Every user-mode port meets the same unresolved names -- `_wcsicmp`, `UNICODE_NULL`,
`FILE_GENERIC_READ`, `FSCTL_LOCK_VOLUME`, `RtlStringCbCopyW` -- and every lane has
hand-declared them again in its own prelude: on 2026-10-05 `_wcsicmp` alone was declared
in advapi32, desk, dnsrslvr and more, `UNICODE_NULL` in a dozen crates. That hand work
is the "write the prelude" step a desk-sized port spent its afternoon on.

WHAT IT DOES
------------
Takes the names `cargo check` cannot find, finds every definition of each in the TRACKED
workspace (`git grep`, so the crate being built is never its own evidence), and copies
one into the prelude ONLY when every definition in the tree normalises to the same text:
a `pub const`, a `pub type`, or an extern `fn` declaration WITH its block's ABI (an
`extern "C"` copy of an `extern "system"` decl is an i386 link bug). Anything else is
reported, never guessed: definitions that disagree, names nothing defines, and names this
module's own C defines (a TU not translated yet -- an extern for it would shadow the real
body later). Re-run to a fixpoint: a copied constant can name another missing one.

The copies land between generated markers in src/prelude.rs, so a re-run replaces them.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from . import generated_items, variadic_shim
from .crate_integrate import _LITERAL_OR_COMMENT as _LITERAL_OR_COMMENT_RE
from .crate_integrate import extern_block_spans, split_decls
from .notices import after as after_notice

BEGIN = "// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ===="
END = "// ==== end port resolve ===="

# E0422 ("cannot find struct, variant or union type") is a struct LITERAL's type: registry.c's
# file-local `_ROOT_KEY` / `_HIVE_LIST_ENTRY` tables reach rustc only in that spelling.
_MISSING = re.compile(
    r"^cannot find (?:function|value|type|constant|macro|function, tuple struct or tuple variant"
    r"|struct, variant or union type)"
    r"(?: or [a-z ]+)? `([A-Za-z_][A-Za-z0-9_]*)` in this scope"
)


@dataclass(frozen=True)
class Item:
    kind: str  # const | type | fn
    text: str  # the item as written, normalised
    abi: str | None
    path: str


@dataclass
class Resolution:
    copied: dict[str, Item] = field(default_factory=dict)
    conflicting: dict[str, str] = field(default_factory=dict)  # name -> why not
    undefined: list[str] = field(default_factory=list)
    pending: list[str] = field(default_factory=list)


#: rustc found a VALUE where the code names a type: setuplib's `FILE_SYSTEM` typedef, after
#: tree consensus had copied bugcodes.h's `FILE_SYSTEM: ULONG = 0x22` for the missing name.
#: And a MACRO: setupapi parser.c's `struct line` is named like core's `line!`, so a missing
#: `line` type reads "expected type, found macro" and was never requested (E0573).
_VALUE_FOR_TYPE = re.compile(r"^expected type, found (?:constant|static|function|macro) `(\w+)`")
_TYPE_WORDS = ("cannot find type ", "cannot find struct, variant or union type ")
#: ...and the converse: a missing FUNCTION or value whose name a TYPE already has. wine names
#: its container-of helpers after their struct (wined3d_gl.h's `struct wined3d_context_gl`
#: and `wined3d_context_gl(context)`), so a missing helper reads "expected function, found
#: struct `wined3d_context_gl`" (E0423) and was never requested: 500-odd wined3d errors.
_TYPE_FOR_VALUE = re.compile(
    r"^expected (?:function|value)(?:, tuple struct or tuple variant)?, found "
    r"(?:struct|union|enum|type alias|builtin type) `(\w+)`"
)


def unresolved_names(crate: str, triple: str, workspace: Path, target_dir: Path) -> set[str]:
    return set(unresolved(crate, triple, workspace, target_dir))


_PARSE_ERROR = re.compile(
    r"(?:expected |unexpected |unclosed delimiter|mismatched closing delimiter|"
    r"this file contains an unclosed delimiter|unterminated |unknown start of token)"
)


def early_errors(crate: str, triple: str, workspace: Path, target_dir: Path) -> list[str]:
    """Errors that stop rustc BEFORE name resolution: a module file not found (E0583) or a
    parse error (no error code). Behind one, no name is reported unresolved at all, so a
    stage that lowers "what the crate cannot find" sees nothing and must not say so."""
    proc = subprocess.run(
        ["cargo", "check", "-p", crate, "--target", triple, "--message-format=json"],
        cwd=workspace,
        env=dict(os.environ, CARGO_TARGET_DIR=str(target_dir)),
        capture_output=True,
        text=True,
    )
    out: list[str] = []
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") != "compiler-message":
            continue
        m = msg.get("message") or {}
        if m.get("level") != "error":
            continue
        code = (m.get("code") or {}).get("code") if m.get("code") else None
        text = str(m.get("message") or "")
        if text.startswith(("aborting due to", "could not compile")):
            continue
        # A parse error carries no code, but neither do some later checks (shcore's
        # "not automatically applying `DerefMut` on `ManuallyDrop` union field", reported
        # AFTER resolution, aborted a replay): only the parser's own wording counts.
        if code == "E0583" or (code is None and _PARSE_ERROR.match(text)):
            spans = [sp for sp in m.get("spans") or [] if sp.get("is_primary")]
            where = f"{spans[0]['file_name']}:{spans[0]['line_start']}" if spans else "?"
            out.append(f"{where}: {text}")
    return out


def unresolved(crate: str, triple: str, workspace: Path, target_dir: Path) -> dict[str, set[str]]:
    """Each name rustc cannot find -> the namespaces it was wanted in ("type" / "value").

    The namespace matters: a missing TYPE is never satisfied by a constant that happens to
    share its name, which is what name-only resolution did to `FILE_SYSTEM`.
    """
    proc = subprocess.run(
        ["cargo", "check", "-p", crate, "--target", triple, "--message-format=json"],
        cwd=workspace,
        env=dict(os.environ, CARGO_TARGET_DIR=str(target_dir)),
        capture_output=True,
        text=True,
    )
    names: dict[str, set[str]] = {}
    suspects: set[str] = set()
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") != "compiler-message":
            continue
        # Only the crate's OWN diagnostics: a path dependency that fails to compile reports
        # its missing names under its own package, and copying them into THIS prelude fixes
        # nothing. A name inside a macro -- this prelude's `#[macro_export]` one expanded in
        # a module, or a dependency's (win32macros' WINE_FIXME! -> ros_dbg_log) -- is
        # reported under the package whose code EXPANDED it, so it stays this crate's.
        if not _own_package(msg, crate):
            continue
        text = str((msg.get("message") or {}).get("message") or "")
        m = _MISSING.match(text)
        if m:
            ns = "type" if text.startswith(_TYPE_WORDS) else "value"
            names.setdefault(m.group(1), set()).add(ns)
        m = _PROBE_MISSING.match(text)
        if m and _in_prelude(msg.get("message") or {}):
            names.setdefault(m.group(1), set()).add("value")
        m = _VALUE_FOR_TYPE.match(text)
        if m:
            names.setdefault(m.group(1), set()).add("type")
        m = _TYPE_FOR_VALUE.match(text)
        if m:
            names.setdefault(m.group(1), set()).add("value")
        for name in pattern_bindings(msg.get("message") or {}):
            names.setdefault(name, set()).add("value")
        suspects |= _shared_value_patterns(msg.get("message") or {})
    # Newer rustc words a catch-all arm among several as "matches SOME of the same values",
    # naming real constants and the binding alike. A real constant is DEFINED somewhere the
    # crate can see; the catch-all is not (input's TVN_ITEMEXPANDING, after TVN_SELCHANGED).
    if suspects:
        defined = _visible_value_names(workspace, crate)
        for name in suspects - defined:
            names.setdefault(name, set()).add("value")
    return names


def _package_name(package_id: str) -> str:
    """The package name in a cargo package id, old (`name 0.1.0 (path+file://..)`) or new
    (`path+file:///../dir#name@0.1.0`, or `..dir#0.1.0` when the name is the directory's)."""
    if "#" in package_id:
        head, frag = package_id.rsplit("#", 1)
        if "@" in frag:
            return frag.split("@", 1)[0]
        return head.rstrip("/").rsplit("/", 1)[-1]
    return package_id.split(" ", 1)[0]


def _own_package(msg: dict, crate: str) -> bool:
    pid = msg.get("package_id")
    return not pid or _package_name(str(pid)) == crate


def _in_prelude(diag: dict) -> bool:
    return any(
        sp.get("is_primary") and str(sp.get("file_name", "")).endswith("src/prelude.rs")
        for sp in diag.get("spans") or []
    )


def _shared_value_patterns(diag: dict) -> set[str]:
    """UPPER_CASE pattern names an `unreachable pattern` note labels "matches some of the
    same values"."""
    if not str(diag.get("message") or "").startswith("unreachable pattern"):
        return set()
    out: set[str] = set()
    for span in [
        *(diag.get("spans") or []),
        *(sp for c in diag.get("children") or [] for sp in c.get("spans") or []),
    ]:
        if "matches some of the same values" not in str(span.get("label") or ""):
            continue
        got = (span.get("text") or [{}])[0]
        line = str(got.get("text") or "")
        word = line[
            int(got.get("highlight_start") or 1) - 1 : int(got.get("highlight_end") or 1) - 1
        ]
        if re.fullmatch(r"[A-Z][A-Z0-9_]*", word.strip()):
            out.add(word.strip())
    return out


def _visible_value_names(workspace: Path, crate: str) -> set[str]:
    """`const`/`static` names in the crate, ntdll-sys's bindgen, and the shared crates."""
    try:
        from tools.source_walk import source_files
    except ModuleNotFoundError:
        import sys

        sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
        from tools.source_walk import source_files

    roots = [workspace / crate / "src", workspace / "ntdll-sys" / "src"]
    roots += [workspace / d / "src" for _ident, d, _paths in SHARED_CRATES]
    out: set[str] = set()
    for root in roots:
        for p in source_files(root, "*.rs") if root.is_dir() else []:
            text = p.read_text(errors="replace")
            out |= set(re.findall(r"\b(?:const|static(?:\s+mut)?)\s+([A-Z][A-Z0-9_]*)\s*:", text))
            if root == roots[0]:
                out |= _explicit_use_names(text)
    return out


def _explicit_use_names(text: str) -> set[str]:
    """UPPER_CASE names a crate imports BY NAME (`pub use ntkrnl_sys::driver_ddk::{IRP_MN_..}`).

    The kernel prelude brings wdm.h's IRP_MN_* in this way because the `ddk` glob does not
    carry them; without this every ndis/pciidex PnP switch read as a catch-all. A glob is
    deliberately NOT counted: a name a glob does not reach is exactly the catch-all.
    """
    out: set[str] = set()
    for m in re.finditer(r"\buse\s+[\w:]+::\{([^}]*)\}", text):
        out |= set(re.findall(r"\b([A-Z][A-Z0-9_]*)\b(?!\s*as\b)", m.group(1)))
        out |= set(re.findall(r"\bas\s+([A-Z][A-Z0-9_]*)\b", m.group(1)))
    for m in re.finditer(r"\buse\s+[\w:]+::([A-Z][A-Z0-9_]*)\s*;", text):
        out.add(m.group(1))
    for m in re.finditer(r"\buse\s+[\w:]+\s+as\s+([A-Z][A-Z0-9_]*)\s*;", text):
        out.add(m.group(1))
    return out


_UNBOUND = re.compile(r"^variable `([A-Za-z_]\w*)` is not bound in all patterns")


def pattern_bindings(diag: dict) -> set[str]:
    """Names a `match` arm BINDS where the C `case` named a constant.

    A constant missing from scope is never "cannot find" in a pattern: it silently becomes a
    fresh binding that matches everything (the shape that shipped BUGCHECK 0x1E). rustc only
    objects indirectly -- E0408 when an or-pattern's halves bind different names (atapi's
    `IOCTL_SCSI_PASS_THROUGH | IOCTL_SCSI_PASS_THROUGH_DIRECT`), or an `unreachable pattern`
    warning whose culprit "matches any value". Both are read as wanted VALUES; one that starts
    lowercase is a real Rust binding and is left alone.
    """
    text = str(diag.get("message") or "")
    out: set[str] = set()
    m = _UNBOUND.match(text)
    if m:
        out.add(m.group(1))
    if text.startswith("unreachable pattern"):
        for span in [
            *(diag.get("spans") or []),
            *(sp for c in diag.get("children") or [] for sp in c.get("spans") or []),
        ]:
            if "matches any value" in str(span.get("label") or ""):
                got = (span.get("text") or [{}])[0]
                line = str(got.get("text") or "")
                word = line[
                    int(got.get("highlight_start") or 1) - 1 : int(got.get("highlight_end") or 1)
                    - 1
                ]
                if re.fullmatch(r"[A-Z]\w*", word.strip()):
                    out.add(word.strip())
    return {n for n in out if n[:1].isupper()}


def _norm(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    text = re.sub(r"#\[[^\]]*\]", "", text)
    text = re.sub(r"\bpub(\([^)]*\))?\s+", "", text)
    # `crate::island::LPCWSTR` names the DEFINING crate's module; copied into another
    # crate it resolves to nothing (notepad got shell32's IDC_WAIT that way). Bare names
    # resolve through the receiving prelude's island glob.
    text = re.sub(r"\bcrate::(?:\w+::)+", "", text)
    return " ".join(text.split())


_CONST = r"^[ \t]*pub[ \t]+const[ \t]+{n}[ \t]*:[^=;]+=[^;]+;"
_TYPE = r"^[ \t]*pub[ \t]+type[ \t]+{n}[ \t]*=[^;]+;"
_CONST_ANY = re.compile(_CONST.replace("{n}", r"([A-Za-z_]\w*)"), re.M)
_TYPE_ANY = re.compile(_TYPE.replace("{n}", r"([A-Za-z_]\w*)"), re.M)


def is_test_source(rel: str) -> bool:
    """A test harness file (`tests/`, a `*-difftest` crate): never tree consensus."""
    return "/tests/" in f"/{rel}" or bool(re.search(r"(?:^|/)[\w-]*-difftest/", rel))


_CRT_IMPLEMENTATIONS = ("msvcrt-crt-rust/", "ucrt-rust/")


def is_crt_internal_fn(item: Item) -> bool:
    """A function declaration inside a CRT IMPLEMENTATION crate: its own internal spelling,
    not a consumer's view of the C header. msvcrt's printf shells and ucrt's formatter type
    `char` as `u8`, and as the tree's only extern declaration they won by default: autochk's
    vsprintf and vfatlib's _vsnprintf took `*const u8` where the header says `char *`
    (i8 on x86). Without them the name goes to the prototype route, which spells c_char."""
    return item.kind == "fn" and item.path.replace("\\", "/").startswith(_CRT_IMPLEMENTATIONS)


_EXE_MODULE_TYPE = re.compile(r"module type `(?:win32cui|win32gui|nativecui|nativegui)`")


def crate_exports_nothing(crate_dir: Path) -> bool:
    """A KERNEL crate whose module builds no export table: its `#[no_mangle]` bodies are for
    its own link, not for other binaries.

    cdrom-rust defines WDF_DRIVER_CONFIG_INIT & co. (header inlines) in ddk_shims.rs and
    extern-declares them in cdrom.rs to reach them; resolve copied that declaration into
    ucx01000's prelude as an import, and ucx01000.sys failed to link on all eight. A driver
    that exports (portcls, ks, usbd) runs spec2def in its CMakeLists. Kernel-only: user DLLs
    have other export routes, and a crate whose CMakeLists cannot be found is not judged."""
    if crate_mode(crate_dir) != "kernel" or not crate_dir.name.endswith("-rust"):
        return False
    repo = crate_dir.parents[3]
    stem = crate_dir.name[: -len("-rust")]
    proc = subprocess.run(
        [
            "git",
            "grep",
            "-l",
            "-E",
            rf"BODY_CRATE\s+{re.escape(crate_dir.name)}\b|"
            rf"add_cargo_module\(\s*\S+\s+{re.escape(stem)}-cargo\b",
            "--",
            "*CMakeLists.txt",
        ],
        cwd=repo,
        capture_output=True,
        text=True,
    )
    lists = [repo / rel for rel in proc.stdout.split()]
    if len(lists) != 1:
        return False
    try:
        return "spec2def" not in lists[0].read_text(errors="replace")
    except OSError:
        return False


def crate_is_executable(crate_dir: Path) -> bool:
    """The crate is cohab-linked into an EXECUTABLE (its lib.rs header says so).

    Its `#[no_mangle]` definitions are there for the cohab link, not exports: arp's private
    `PrintMessage(dwMessage)` was copied into ifmon as netsh's variadic
    `PrintMessage(LPCWSTR, ...)` -- a name collision with nothing to agree with."""
    try:
        head = after_notice((crate_dir / "src" / "lib.rs").read_text(errors="replace"))[:2000]
    except OSError:
        return False
    return _EXE_MODULE_TYPE.search(head) is not None


def crate_mode(crate_dir: Path) -> str | None:
    """ "kernel" / "user" from what the crate builds against; None for a mode-neutral crate."""
    if crate_dir.name == "ntkrnl-sys":
        return "kernel"
    if crate_dir.name == "ntdll-sys":
        return "user"
    try:
        manifest = (crate_dir / "Cargo.toml").read_text(errors="replace")
    except OSError:
        return None
    if re.search(r"^ntkrnl-sys\s*=", manifest, re.M):
        return "kernel"
    if re.search(r"^ntdll-sys\s*=", manifest, re.M):
        return "user"
    return None


_PSEH_NAME = re.compile(r"_?_SEH2_")


def _uncommitted(workspace: Path) -> frozenset[str]:
    """Paths under `workspace` (relative to it) whose working text differs from HEAD."""
    proc = subprocess.run(
        ["git", "diff", "--name-only", "--relative", "HEAD", "--", "."],
        cwd=workspace,
        capture_output=True,
        text=True,
    )
    return frozenset(proc.stdout.split())


#: What one committed tree answered, per name. Only the newest tree is kept (`_tree_key`).
_HARVESTED: dict[tuple, dict[str, list[Item]]] = {}


def _tree_key(
    workspace: Path, exclude: Path, links: set[str] | None, dirty: frozenset[str]
) -> tuple | None:
    """Everything `workspace_items` reads, so equal keys mean equal answers: only committed
    text outside `exclude` donates. None outside a git checkout (never cached)."""
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=workspace, capture_output=True, text=True
    )
    if head.returncode:
        return None
    others = frozenset(rel for rel in dirty if exclude not in (workspace / rel).parents)
    return (
        workspace,
        exclude,
        None if links is None else frozenset(links),
        head.stdout.strip(),
        others,
    )


def workspace_items(
    names: set[str], workspace: Path, exclude: Path, links: set[str] | None = None
) -> dict[str, list[Item]]:
    """`_harvest_items`, asking the tree about each name once per process.

    A resolve asks up to four times a pass, over several rounds, mostly for the names it
    asked before; each ask cost over a minute at mshtml's 2000 names.
    """
    dirty = _uncommitted(workspace)
    key = _tree_key(workspace, exclude, links, dirty)
    known = _HARVESTED.get(key) if key is not None else None
    if known is None:
        known = {}
        if key is not None:
            _HARVESTED.clear()
            _HARVESTED[key] = known
    known.update(_harvest_items(names - known.keys(), workspace, exclude, links, dirty))
    return {n: list(known[n]) for n in names if n in known}


def _harvest_items(
    names: set[str],
    workspace: Path,
    exclude: Path,
    links: set[str] | None,
    dirty: frozenset[str],
) -> dict[str, list[Item]]:
    """Every tracked definition of each name: consts, type aliases, extern fn decls.

    Never across the kernel/user line: gdi32_vista and opengl32 (user-mode DLLs) were handed
    `_InterlockedExchange` from disk-rust's DDK shims, an extern no user-mode image can link
    (i386 LINK_FAIL). A donor built against the other -sys crate is skipped; mode-neutral
    shared crates (win32macros-rust, strsafe-rust) donate to both.

    Never a PSEH name either: cdfs-rust exports DUMMY_PSEH no-op `_SEH2_TRY`/`_SEH2_END`
    functions, and donating them made sptilib's untranslated `_SEH2_TRY; { .. } _SEH2_END;`
    compile as a bare block, its MmProbeAndLockPages with no handler. Left unresolved, the
    name is a compile error that sends the site to a try_except / non-raising rewrite.
    """
    names = {n for n in names if not _PSEH_NAME.match(n)}
    if not names:
        return {}
    mine = crate_mode(exclude)
    modes: dict[str, str | None] = {}
    pattern = "|".join(sorted(names))
    proc = subprocess.run(
        ["git", "grep", "-l", "-w", "-E", pattern, "--", "*.rs"],
        cwd=workspace,
        capture_output=True,
        text=True,
    )
    found: dict[str, list[Item]] = {n: [] for n in names}
    aliases: dict[Path, dict[str, str]] = {}
    exes: dict[str, bool] = {}
    for rel in proc.stdout.split():
        path = workspace / rel
        if exclude in path.parents or "/target/" in rel:
            continue
        # Only COMMITTED text donates. `git grep` lists tracked files but reads the working
        # tree, so a crate mid-port in this worktree voted with its unreviewed edits: winhttp's
        # resolve took jscript-rust's in-flux `VT_UI1: i32 = 0x11` over VARTYPE's 17.
        if rel in dirty:
            continue
        # Test harnesses are not the tree's declarations: diskpart got `_wfopen` and `fgetws`
        # from msvcrt-difftest/tests/file.rs, typed with that file's private `FILEP`.
        if is_test_source(rel):
            continue
        top = rel.split("/", 1)[0]
        if top not in modes:
            modes[top] = crate_mode(workspace / top)
            exes[top] = crate_is_executable(workspace / top) or crate_exports_nothing(
                workspace / top
            )
        if mine is not None and modes[top] is not None and modes[top] != mine:
            continue
        try:
            src = path.read_text(errors="replace")
        except OSError:
            continue
        # One pass per KIND, not one per name: a bindgen island is megabytes and holds
        # hundreds of the wanted names, so the per-name regex was names x file size. comctl32
        # (825 unresolved names) spent most of a 30-minute resolve pass here.
        for kind, pat in (("const", _CONST_ANY), ("type", _TYPE_ANY)):
            hits: dict[str, list[Item]] = {}
            for m in pat.finditer(src):
                if m.group(1) in names:
                    hits.setdefault(m.group(1), []).append(Item(kind, _norm(m.group(0)), None, rel))
            for n, items in hits.items():  # per name: consts first, then types, as before
                found[n].extend(items)
        for _start, _end, body, abi in extern_block_spans(src):
            for decl in split_decls(body):
                m = re.search(r"\bfn\s+([A-Za-z_]\w*)\s*\(", decl)
                # A declaration of what its OWN crate defines (and does not export) is that
                # crate reaching its own body, not an import anyone else can link.
                if (
                    m
                    and m.group(1) in names
                    and not (exes[top] and m.group(1) in _own_definitions(workspace / top))
                ):
                    decl = _inline_core_aliases(decl, workspace / top, aliases)
                    found[m.group(1)].append(Item("fn", _norm(decl), abi, rel))
                    continue
                # An extern DATA symbol (uuid's `static GUID_NULL: GUID;`). Not one the declaring
                # crate DEFINES itself: ftp's `extern { static mut data: c_int; }` reaches ftp.rs's
                # own global, and copying it gave d3dwine a `data` extern that shadowed every
                # local of that name (E0530 x136) and would link to nothing.
                m = re.search(r"\bstatic\s+(?:mut\s+)?([A-Za-z_]\w*)\s*:[^;]+;", decl)
                if m and m.group(1) in names and m.group(1) not in _own_statics(workspace / top):
                    text = re.sub(r"^.*?\bstatic\b", "static", _norm(decl))
                    found[m.group(1)].append(Item("static", text, abi, rel))
        # A `#[no_mangle]` Rust body is the symbol itself only for a module that LINKS its crate
        # (usetup imports setuplib, whose exports are setuplib-rust's bodies). `links` is what
        # the target links (linked_libraries); dmime links ntdll, not byteswap-rust, and was
        # handed byteswap-rust's `RtlUshortByteSwap` as an extern: the wrong ABI on i386 (ntdll's
        # is fastcall) and no symbol at all on amd64/arm64. Left unresolved, such a name goes to
        # the substrate, which decides it per arch. None (unknowable) keeps every donor.
        provides = crate_libraries(workspace).get(top, {_crate_library(top)})
        donates = links is None or bool(provides & links)
        exported = [] if exes[top] or not donates else exported_definitions(src, names)
        for name, decl, abi in exported:
            decl = _inline_core_aliases(decl, workspace / top, aliases)
            found[name].append(Item("fn", _norm(decl), abi, rel))
    return found


_OWN_DEFS: dict[Path, set[str]] = {}
_OWN_STATICS: dict[Path, set[str]] = {}
_STATIC_DEF = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?static\s+(?:mut\s+)?([A-Za-z_]\w*)\s*:[^;=]*=", re.M
)


def _own_statics(crate_dir: Path) -> set[str]:
    """Names the crate DEFINES as statics (`static [mut] X: T = ...`, not an extern decl)."""
    if crate_dir not in _OWN_STATICS:
        names: set[str] = set()
        src = crate_dir / "src"
        files = src.rglob("*.rs") if src.is_dir() else []  # unpruned-walk: intentional (src/ only)
        for rs in files:
            try:
                names.update(_STATIC_DEF.findall(rs.read_text(errors="replace")))
            except OSError:
                continue
        _OWN_STATICS[crate_dir] = names
    return _OWN_STATICS[crate_dir]


def _own_definitions(crate_dir: Path) -> set[str]:
    """Names the crate DEFINES as `#[no_mangle]` fns (cached per crate)."""
    if crate_dir not in _OWN_DEFS:
        names: set[str] = set()
        src = crate_dir / "src"
        # A crate's own src/ only, never a tree: pruning has nothing to skip here.
        files = src.rglob("*.rs") if src.is_dir() else []  # unpruned-walk: intentional (src/ only)
        for rs in files:
            try:
                text = rs.read_text(errors="replace")
            except OSError:
                continue
            names.update(m.group(2) for m in _EXPORTED_FN.finditer(text))
        _OWN_DEFS[crate_dir] = names
    return _OWN_DEFS[crate_dir]


# Spelled entirely in `core` terms, so an alias of this shape means the same in any crate.
_CORE_ALIAS_RHS = re.compile(
    r"(?:\s|[(),<>*\-]|->|::|Option|unsafe|extern|\"(?:C|system)\"|fn|const|mut|core|ffi|"
    r"c_(?:void|char|schar|uchar|short|ushort|int|uint|long|ulong|longlong|ulonglong)|"
    r"[iu](?:8|16|32|64|size))*"
)


_ALIAS_DEF = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?type ([A-Za-z_]\w*)\s*=\s*([^;]+);", re.M)


def _inline_core_aliases(decl: str, crate_dir: Path, cache: dict[Path, dict[str, str]]) -> str:
    """A copied declaration names its source crate's private aliases: ucrt-rust's
    `qsort(.., comp: Compare)` reached cmd and net with `Compare` undefined, because types
    are never copied. Where the alias is spelled purely in `core` terms (`Option<unsafe
    extern "C" fn(*const c_void, *const c_void) -> c_int>`) it means the same everywhere, so
    it is substituted into the declaration; anything else is left for the island, as before.
    """
    if crate_dir not in cache:
        found: dict[str, str] = {}
        from tools.source_walk import source_files  # repo-root package: imported at use

        for rs in source_files(crate_dir / "src", "*.rs"):
            try:
                text = rs.read_text(errors="replace")
            except OSError:
                continue
            for m in _ALIAS_DEF.finditer(text):
                rhs = " ".join(m.group(2).split())
                if _CORE_ALIAS_RHS.fullmatch(rhs) and found.get(m.group(1), rhs) == rhs:
                    found[m.group(1)] = rhs
                else:
                    found[m.group(1)] = ""  # disagreeing or not core-only: never inline
        cache[crate_dir] = {k: v for k, v in found.items() if v}
    table = cache[crate_dir]
    if not table:
        return decl
    return re.sub(
        r"(:\s*)([A-Za-z_]\w*)\b(?!\s*::)",
        lambda m: m.group(1) + table.get(m.group(2), m.group(2)),
        decl,
    )


_EXPORTED_FN = re.compile(
    r"#\[no_mangle\]\s*(?:#\[[^\]]*\]\s*)*pub\s+(?:unsafe\s+)?extern\s+\"(\w+)\"\s+fn\s+"
    r"([A-Za-z_]\w*)\s*\("
)


def exported_definitions(src: str, names: set[str]) -> list[tuple[str, str, str]]:
    """``(name, extern decl, abi)`` for each ``#[no_mangle]`` Rust DEFINITION of a wanted name.

    A module that links a library already ported to Rust calls functions the tree only
    DEFINES: usetup imports setuplib.dll, whose 52 exports are bodies in setuplib-rust, and
    resolve found "no definition" for every one of them (it read only extern blocks). The
    exported definition is the symbol itself, so its signature and ABI are the declaration.
    """
    out = []
    for m in _EXPORTED_FN.finditer(src):
        abi, name = m.group(1), m.group(2)
        if name not in names:
            continue
        depth, i = 1, m.end()
        while i < len(src) and depth:
            depth += {"(": 1, ")": -1}.get(src[i], 0)
            i += 1
        params = src[m.end() : i - 1]
        ret = re.match(r"\s*(->\s*[^{]+?)\s*(?:where\b[^{]*)?\{", src[i:])
        if ret is None and not re.match(r"\s*\{", src[i:]):
            continue
        # A binding pattern (`mut x: T`) is not allowed in a foreign declaration.
        params = re.sub(r"(^|,)(\s*)mut\s+(?=[A-Za-z_]\w*\s*:)", r"\1\2", params)
        tail = f" {ret.group(1).strip()}" if ret else ""
        # Quoted, as extern_block_spans gives it: render writes `extern {abi} {`, and a bare
        # `C` there is a parse error that hid every name in diskpart (4,867 errors).
        out.append((name, f"pub fn {name}({params.strip()}){tail};", f'"{abi}"'))
    return out


_INT = re.compile(
    r"^\(?\s*(0[xX][0-9A-Fa-f_]+|[0-9][0-9_]*)(?:_?[iu](?:8|16|32|64|size))?\s*\)?"
    r"(?:\s+as\s+[A-Za-z_][\w:]*)?$"
)


def const_value(item: Item) -> int | None:
    """The integer a `const NAME: T = <literal>[ as T];` declares, else None."""
    m = re.search(r"=\s*(.+?)\s*;\s*$", item.text)
    if not m:
        return None
    lit = _INT.match(m.group(1))
    if not lit:
        return None
    digits = lit.group(1).replace("_", "")
    return int(digits, 16) if digits[:2] in ("0x", "0X") else int(digits)


def _const_type(item: Item) -> str:
    """The declared type of a `const NAME: T = ..;`, whitespace-free."""
    m = re.search(r":\s*(.+?)\s*=", item.text)
    return re.sub(r"\s+", "", m.group(1)) if m else ""


def _abi_class(abi: str | None) -> str:
    a = (abi or '"C"').strip('"')
    return "system" if a in ("system", "stdcall") else a


def _portable_abi(abi: str | None) -> str:
    """The ABI a prelude declaration is WRITTEN with. A declaration harvested from an i386-only
    bindgen island says `"stdcall"`, but the prelude compiles for every arch, and `"stdcall"`
    is unsupported off x86 (unsupported_calling_conventions, a future hard error: 20 preludes
    carried one). `"system"` is stdcall on i386 and the platform ABI elsewhere: the same thing."""
    a = abi or '"C"'
    return '"system"' if a.strip('"') == "stdcall" else a


def _placeholder_decl(item: Item) -> bool:
    """`fn NtClose(_: usize);` -- a link-only stub some crates keep. Not evidence of a signature."""
    params = re.search(r"\((.*)\)", item.text)
    if params is None:
        return False
    parts = [p for p in params.group(1).split(",") if p.strip()]
    # A function with NO parameters is not a placeholder: `all([])` called usetup's
    # CreatePartitionList() one, and every zero-argument extern was discarded as "mixed".
    return bool(parts) and all(re.fullmatch(r"\s*_\s*:\s*usize\s*", p) for p in parts)


_SIG_SKIP = frozenset(
    {
        "pub",
        "fn",
        "unsafe",
        "extern",
        "mut",
        "const",
        "Option",
        "dyn",
        "impl",
        "self",
        "c_void",
        "c_char",
        "c_schar",
        "c_uchar",
        "c_short",
        "c_ushort",
        "c_int",
        "c_uint",
        "c_long",
        "c_ulong",
        "c_longlong",
        "c_ulonglong",
        "c_float",
        "c_double",
        "i8",
        "i16",
        "i32",
        "i64",
        "i128",
        "isize",
        "u8",
        "u16",
        "u32",
        "u64",
        "u128",
        "usize",
        "f32",
        "f64",
        "bool",
        "char",
        "str",
    }
)


def foreign_types(text: str, visible: set[str]) -> set[str]:
    """Type names an extern fn's signature uses that `visible` does not have.

    A copy is the OTHER crate's text: ucrt-rust declares `qsort(.., comp: Compare)` with its
    own private `Compare`, and regedit got that line verbatim (E0412). Parameter names,
    path segments (`core::ffi::c_void`) and primitives are not candidates."""
    head = text.split("{", 1)[0]
    head = re.sub(r'"[^"]*"', "", head)
    head = re.sub(r"\bfn\s+[A-Za-z_]\w*", "fn", head, count=1)
    out = set()
    for m in re.finditer(r"(?<![\w:])([A-Za-z_]\w*)\b(?!\s*::)(?!\s*:(?!:))", head):
        word = m.group(1)
        if word not in _SIG_SKIP and word not in visible:
            out.add(word)
    return out


def _rs_files(root: Path) -> list[Path]:
    """`root`'s .rs files, never descending into a cargo target dir (tools.source_walk)."""
    try:
        from tools.source_walk import source_files
    except ModuleNotFoundError:
        import sys

        sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
        from tools.source_walk import source_files
    return list(source_files(root, "*.rs"))


def dependency_macro_bodies(crate_dir: Path) -> list[str]:
    """The `macro_rules!` definitions of every path dependency in `crate_dir`'s Cargo.toml:
    text that expands inside this crate, so a name it uses is this crate's to provide."""
    manifest = crate_dir / "Cargo.toml"
    if not manifest.is_file():
        return []
    out: list[str] = []
    for rel in re.findall(r'path\s*=\s*"([^"]+)"', manifest.read_text()):
        src = (crate_dir / rel / "src").resolve()
        for rs in sorted(_rs_files(src)) if src.is_dir() else []:
            out += [body for _name, body in macro_rules_bodies(rs.read_text(errors="replace"))]
    return out


_MACRO_RULES = re.compile(r"\bmacro_rules!\s*([A-Za-z_]\w*)\s*([{(\[])")
_CLOSER = {"{": "}", "(": ")", "[": "]"}


def macro_rules_bodies(text: str) -> list[tuple[str, str]]:
    """(name, body) of every `macro_rules!` in `text`, literals and comments blanked out so a
    bracket or a call inside a string (`FIXME!("f(x)")`) is never read as code."""
    masked = _LITERAL_OR_COMMENT_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    out: list[tuple[str, str]] = []
    for m in _MACRO_RULES.finditer(masked):
        opener = m.group(2)
        depth, i = 1, m.end()
        while i < len(masked) and depth:
            depth += (masked[i] == opener) - (masked[i] == _CLOSER[opener])
            i += 1
        out.append((m.group(1), masked[m.end() : i - 1]))
    return out


#: Value names every module sees with no import -- the std/core prelude -- and the keywords a
#: `kw (` spelling would otherwise read as a call. Neither is ever the crate's to declare (and
#: a `use self::Some` probe would report the prelude ones missing: they are not module items).
_NOT_FREE_CALLS = frozenset(
    {
        "Some", "None", "Ok", "Err", "drop", "size_of", "size_of_val", "align_of",
        "align_of_val", "Box", "Vec", "String", "Default",
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "fn", "for",
        "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe",
        "use", "where", "while", "async", "await", "dyn", "union",
    }
)  # fmt: skip
#: `name(` not reached through a path (`core::mem::size_of(`, `$crate::f(`), a method
#: (`.as_ptr(`), a metavariable (`$f(`), a label/lifetime, or a definition (`fn __elem(`).
_FREE_CALL = re.compile(r"(?<![\w$.:'])(?<!fn )(?<!fn\t)([A-Za-z_]\w*)\s*\(")


_ATTRIBUTE = re.compile(r"#!?\[[^\[\]]*(?:\[[^\[\]]*\][^\[\]]*)*\]")
#: A name a definition introduces; `const fn f` and `static mut X` name `f` and `X`.
_DEFINES = re.compile(r"\b(?:fn|let|static|const)\s+(?:mut\s+)?(?!fn\b|mut\b)([A-Za-z_]\w*)")


def macro_body_calls(text: str) -> dict[str, set[str]]:
    """Free functions the `macro_rules!` bodies in `text` CALL -> the macros that call them.

    A macro body is only text until it is expanded: rustc reports a missing callee at the
    call site of an INVOKED macro, and nothing at all for one no module calls yet. midimap's
    `strcmpW!`/`strcpyW!` (lowered from wine/unicode.h by `port macros`) expand to
    `wcscmp(..)`/`wcscpy(..)`, which resolve -- run before that stage -- never declared; a
    lane hand-wrote them. Names the body defines itself (`fn __elem`, `let f`, a closure's
    `|p|`) are the body's own, not the crate's to declare."""
    out: dict[str, set[str]] = {}
    for macro, body in macro_rules_bodies(text):
        body = _ATTRIBUTE.sub(" ", body)  # `#[allow(..)]`, `#[cfg(any(..))]` call nothing
        own = set(_DEFINES.findall(body))
        for params in re.findall(r"\|([^|]*)\|", body):
            own |= set(re.findall(r"\b([A-Za-z_]\w*)\b", params))
        for name in _FREE_CALL.findall(body):
            if name not in _NOT_FREE_CALLS and name not in own:
                out.setdefault(name, set()).add(macro)
    return out


def crate_names(crate_src: Path, exclude: Path | None = None) -> set[str]:
    """Every identifier the crate's sources spell, minus `exclude`'s (the prelude's) GENERATED
    blocks -- a declaration there is not a use, but a macro body there is (it expands in the
    crate). Over-approximate by design: any spelling is a use."""
    out: set[str] = set()
    for rs in _rs_files(crate_src):
        raw = rs.read_text(errors="replace")
        extra = ""
        if exclude is not None and rs == exclude:
            extra = " ".join(b for _n, b in macro_rules_bodies(raw))
            raw = re.sub(
                r"^// ==== (?!end)[^\n]*\n.*?^// ==== end [^\n]*\n?", "", raw, flags=re.S | re.M
            )
        text = _LITERAL_OR_COMMENT_RE.sub(" ", raw) + " " + extra
        out |= set(re.findall(r"\b[A-Za-z_]\w*\b", text))
    return out


def invoked_macros(crate_src: Path) -> set[str]:
    """Macro names something in the crate invokes (`NAME!(`, `NAME! {`): a module, or another
    macro's body. A re-export (`pub use crate::{NAME}`) is not an invocation."""
    out: set[str] = set()
    for rs in _rs_files(crate_src):
        masked = _LITERAL_OR_COMMENT_RE.sub(" ", rs.read_text(errors="replace"))
        out |= set(re.findall(r"(?<![\w$])([A-Za-z_]\w*)!\s*[({\[]", masked))
    return out - {"macro_rules"}


PROBE_BEGIN = "// ==== port resolve: macro-body probe (transient -- `port resolve` removes it) ===="
PROBE_END = "// ==== end macro-body probe ===="
#: rustc's answer to a probe line whose name the prelude cannot see.
_PROBE_MISSING = re.compile(r"^unresolved import `self::([A-Za-z_]\w*)`$")


def macro_probe_names(prelude: Path, with_island: bool = False) -> dict[str, set[str]]:
    """The prelude's macro-body callees no crate source DEFINES by name -- the ones worth
    asking rustc about. A name defined somewhere in the crate (a hand `fn`, a generated
    extern, a translated module's helper) resolves at the call site it was written for; the
    rest are probed, because only rustc sees through the island's and the -sys crates' globs.
    `with_island` counts the island's declarations as definitions too: a cheaper, coarser
    answer for a caller that cannot run rustc (`port macros`' owed-resolve hint)."""
    if not prelude.is_file():
        return {}
    calls = macro_body_calls(prelude.read_text(errors="replace"))
    defined: set[str] = set()
    for rs in _rs_files(prelude.parent):
        if rs.name.startswith("types_") and not with_island:
            continue  # the island is glob-imported: rustc decides (the probe), not a grep
        text = re.sub(
            re.escape(PROBE_BEGIN) + r".*?" + re.escape(PROBE_END),
            "",
            rs.read_text(errors="replace"),
            flags=re.S,
        )
        defined |= set(_DEFINES.findall(text))
        # ...and a name a `use` brings in by name (a glob is rustc's to answer: the probe).
        for m in re.finditer(r"\buse\s+([\w:]+(?:::\{[^}]*\})?(?:\s+as\s+\w+)?)\s*;", text):
            tail = m.group(1).rsplit("::", 1)[-1]
            for part in re.split(r"[{},]", tail):
                words = part.split()
                if words and words[-1] not in ("*", "_", "self"):
                    defined.add(words[-1])
    return {n: m for n, m in calls.items() if n not in defined}


def write_probe(prelude: Path, names: set[str]) -> None:
    """Ask rustc about each name as an import of the prelude's own scope (`use self::X as _`):
    a name it cannot see is E0432 `unresolved import `self::X``, which `unresolved` reads as a
    missing value. An import, not `let _ = X;`: name resolution only, so a struct, a generic fn
    or a `static mut` that IS visible costs no typeck error (rustc's `unreachable pattern`
    warning -- resolve's catch-all detector -- appears only in an error-free crate)."""
    clear_probe(prelude)
    if not names:
        return
    lines = [PROBE_BEGIN]
    lines += [f"#[allow(unused_imports)] use self::{n} as _;" for n in sorted(names)]
    lines.append(PROBE_END)
    text = prelude.read_text()
    sep = "" if text.endswith("\n") or not text else "\n"
    prelude.write_text(text + sep + "\n".join(lines) + "\n")


def clear_probe(prelude: Path) -> None:
    if not prelude.is_file():
        return
    text = prelude.read_text()
    new = re.sub(
        re.escape(PROBE_BEGIN) + r".*?" + re.escape(PROBE_END) + r"\n?", "", text, flags=re.S
    )
    if new != text:
        prelude.write_text(new)


def live_copies(copied: dict[str, Item], crate_src: Path, prelude: Path) -> set[str]:
    """The block's copies something still names: a crate source outside the block, or (to a
    fixpoint) another live copy's own text. A copy outlives the code that wanted it otherwise
    -- ddraw kept consensus HEIGHT/WIDTH consts long after the bodies stopped naming them,
    and a dead copy is still a wrong neighbour's value one edit away from being used.
    Over-approximate by design (a word in a comment keeps a copy). A path dependency's
    `macro_rules!` bodies count as the crate's own text: win32macros' WINE_FIXME! expands to
    `__wine_dbg_get_channel_flags(..)` and `ros_dbg_log(..)` at the call site, and without
    them dsound's every resolve round dropped both and re-copied them a pass later."""
    ident = re.compile(r"\b[A-Za-z_]\w*\b")
    words: set[str] = set()
    for body in dependency_macro_bodies(crate_src.parent):
        words |= set(ident.findall(body))
    for rs in _rs_files(crate_src):
        text = rs.read_text(errors="replace")
        if rs == prelude:
            text = re.sub(re.escape(BEGIN) + r".*?" + re.escape(END), "", text, flags=re.S)
        words |= set(ident.findall(text))
    live = {k for k in copied if k in words}
    todo = list(live)
    while todo:
        for w in set(ident.findall(copied[todo.pop()].text)):
            if w in copied and w not in live:
                live.add(w)
                todo.append(w)
    return live


_SPEC_WIN32 = re.compile(r"^@\s+\S+\s+((?:-\S+\s+)*)(\w+)\([^)]*\)\s+(\w+)\s*$")
_FIXED_WIDTH = re.compile(
    r"\b(?:i64|u64|i32|u32|isize|usize|c_long|c_ulong|c_longlong|c_ulonglong"
    r"|__time32_t|__time64_t|c_void)\b"
)
_crt_time_remapped_cache: frozenset[str] | None = None


def crt_time_remapped() -> frozenset[str]:
    """Names msvcrt.spec exports as `_X32` on win32 and `_X64` on win64 (`time`, `mktime`..).

    They are header inlines (no island declares them) whose width follows time_t, and
    `_USE_32BIT_TIME_T` is i386-only. A copied `fn time(*mut i64) -> i64` reads EDX garbage on
    i386: finger's spread that way to syssetup, winmine and (almost) tftpd. vibeos-lint's
    scan_crt_time_width reads the same spec."""
    global _crt_time_remapped_cache
    if _crt_time_remapped_cache is None:
        spec = Path(__file__).resolve().parents[3] / "dll/win32/msvcrt/msvcrt.spec"
        names = set()
        for line in spec.read_text(encoding="utf-8", errors="replace").splitlines():
            m = _SPEC_WIN32.match(line)
            if (
                m
                and "-arch=win32" in m.group(1).split()
                and m.group(3).endswith("32")
                and m.group(3) != m.group(2)
            ):
                names.add(m.group(2))
        if not names:
            raise RuntimeError(f"{spec}: no `-arch=win32 X(..) X32` lines; cannot judge")
        _crt_time_remapped_cache = frozenset(names)
    return _crt_time_remapped_cache


def consensus(name: str, items: list[Item]) -> tuple[Item | None, str]:
    """The definition the tree agrees on, or (None, why not).

    A constant needs every literal definition to agree on the VALUE (`0x80`, `0x0000_0080`
    and `128u32 as T` are one value); the most common declaration of it is copied. An extern
    fn needs every real declaration to agree on the ABI class -- `system`/`stdcall` vs `C` is
    an i386 link bug, not a spelling -- and the most common declaration is copied. Types are
    never copied: a missing type belongs in the bindgen island's allowlist.
    """
    consts = [i for i in items if i.kind == "const"]
    fns = [i for i in items if i.kind == "fn" and not _placeholder_decl(i)]
    statics = [i for i in items if i.kind == "static"]
    if statics and not fns:
        # An extern DATA symbol: the island's declaration is the header's own transcript. It
        # outranks a crate's `const GUID_NULL: GUID = ..` copy, which is not the symbol.
        voters = [i for i in statics if _is_bindgen(i.path)] or statics
        # guiddef.h's IID/CLSID/FMTID are typedefs of GUID: shell32 declares IID_IDropTarget
        # as IID in some files and GUID in others, which is one type, not a disagreement.
        types = {
            re.sub(r"\b(?:IID|CLSID|FMTID)\b", "GUID", re.sub(r"\s+", "", i.text.split(":", 1)[1]))
            for i in voters
        }
        if len(types) != 1:
            return None, f"extern static type disagreement ({len(types)} types)"
        return _most_common(voters), ""
    if consts and not fns:
        literal = [i for i in consts if const_value(i) is not None]
        values = {const_value(i) for i in literal}
        if len(values) != 1:
            return None, (f"{len(values)} different values" if values else "no literal definition")
        # An expression definition (`CTL_CODE(...)`) is not evaluated here; it neither
        # vetoes nor is copied -- the literals that agree are the evidence. But it does vote
        # on the TYPE. The predefined registry keys are pointer casts, `HKEY = 0x8000_0002u32
        # as i32 as isize as HKEY`, in a dozen crates, and a literal `usize = 0x8000_0002`
        # in one. The literal was the only voter, so crypt32 got a `usize` where 18 calls want
        # an HKEY, with a value that is also wrong on 64-bit, where the C sign-extends.
        types = [_const_type(i) for i in consts]
        top = max(set(types), key=lambda t: (types.count(t), t))
        if types.count(top) > len(types) - types.count(top) and top not in {
            _const_type(i) for i in literal
        }:
            return None, f"type disagreement (the tree says `{top}`, only by expression)"
        return _most_common(literal), ""
    if fns and name in crt_time_remapped():
        # Only a declaration over time_t (or no time-typed slot at all) is per-arch correct.
        fns = [i for i in fns if not _FIXED_WIDTH.search(i.text)]
        if not fns:
            return None, (
                "msvcrt exports it per arch (_32 on win32, _64 on win64) and every copy pins "
                "one width: declare it over the island's time_t"
            )
    if fns and not consts:
        # A bindgen island is the header's own transcript; a hand-written `extern` is a copy
        # someone typed. But only an i386 island KNOWS a calling convention: x86_64 and arm64
        # have one, so bindgen writes every WINAPI function there as `extern "C"`. So an i386
        # island declaration outvotes everything, and a 64-bit one never votes on the ABI.
        # Before this, one crate's `extern "C" { fn CloseHandle(..) }` (a stdcall import --
        # the i386 link bug) vetoed CloseHandle/GetLastError for every new module.
        # A C++ island (LANG_ARGS `-x c++`) transcribes the C++ overload set: the CRT's
        # `_CONST_RETURN char *strstr(const char *, ..)` is `const char *` there and `char *`
        # in C, so tftpd's island gave inetcomm a `-> *const c_char` strstr/strchr and 12
        # E0308s at `char *end = strstr(..)`. It never votes over a C declaration.
        c_fns = [i for i in fns if not _cxx_island(i.path)]
        if c_fns:
            fns = c_fns
        island32 = [i for i in fns if _is_bindgen(i.path) and "i386" in i.path]
        voters = island32 or [i for i in fns if not _is_bindgen(i.path)]
        if voters:
            fns = voters
        classes = {_abi_class(i.abi) for i in fns}
        if len(classes) != 1:
            return None, f"ABI disagreement ({', '.join(sorted(classes))})"
        # Same name, different functions: diskpart's `SelectPartition(argc, argv)` command
        # handler and setuplib's `SelectPartition(List, DiskNumber, PartitionNumber)` live in
        # different binaries, agree on the ABI, and the shorter text won -- usetup called
        # setuplib's with diskpart's signature. Only the module's own prototype can choose.
        arities = {_arity(i.text) for i in fns} - {None}
        if len(arities) > 1:
            return None, f"signature disagreement ({len(arities)} arities)"
        # Nor may a vote pick a C `char *`'s pointee: `i8`, `u8` and `c_char` differ on some
        # target (c_char is u8 on arm64), and crates hand-typed all three. winhlp32 got
        # ucrt-rust's `strrchr(s: *const u8, ..) -> *mut u8` by count and needed a `.cast()`
        # at every call. The prototype route spells the header's own `c_char`.
        # Compared position by position, so a `BYTE *` beside a `char *` is not a split.
        spellings = {_char_pointees(i.text) for i in fns}
        if len({len(s) for s in spellings}) == 1 and len(spellings) > 1:
            return None, "signature disagreement (char pointee: i8/u8/c_char)"
        if _width_split(fns):
            return None, "signature disagreement (integer width)"
        return _most_common(fns), ""
    if any(i.kind == "type" for i in items):
        return None, "a type: add its header to the island allowlist"
    return None, "mixed kinds"


_CXX_ARMS: set[str] | None = None


def _cxx_island(path: str) -> bool:
    """A bindgen island gen_driver_types.sh generates as C++ (its arm sets `LANG_ARGS=( -x
    c++ ..)`); the arm `<name>)` writes `sdk/lib/rust/<name>-rust/src`."""
    global _CXX_ARMS
    if not _is_bindgen(path):
        return False
    if _CXX_ARMS is None:
        gen = Path(__file__).resolve().parents[1] / "gen_driver_types.sh"
        arms: set[str] = set()
        arm = None
        for line in gen.read_text(errors="replace").splitlines() if gen.is_file() else []:
            m = re.match(r"^  ([A-Za-z0-9_.+-]+)\)\s*$", line)
            if m:
                arm = m.group(1)
            elif arm and re.match(r"^\s*LANG_ARGS=\(.*-x\s+c\+\+", line):
                arms.add(arm)
        _CXX_ARMS = arms
    m = re.search(r"(?:^|/)([^/]+)-rust/src/[^/]+$", path.replace("\\", "/"))
    return bool(m) and m.group(1) in _CXX_ARMS


def _is_bindgen(path: str) -> bool:
    name = path.replace("\\", "/").rsplit("/", 1)[-1]
    # shell32's islands are `island_<arch>.rs`; every other generator writes bindgen_/types_.
    return name.startswith(("bindgen_", "hal_bindgen_")) or bool(
        re.match(r"(?:types|island)_\w+\.rs$", name)
    )


def _arity(decl: str) -> int | None:
    """Parameter count of a `fn NAME(...)` declaration (`...` counts), None if unreadable."""
    m = re.search(r"\bfn\s+\w+\s*\(", decl)
    if m is None:
        return None
    depth, i, n = 1, m.end(), 0
    seen = False
    while i < len(decl) and depth:
        c = decl[i]
        if c in "([<":
            depth += 1
        elif c in ")]>" and not (c == ">" and decl[i - 1] == "-"):
            depth -= 1
        elif c == "," and depth == 1:
            n += 1
            seen = False
            i += 1
            continue
        if depth and not c.isspace():
            seen = True
        i += 1
    if depth:
        return None
    return n + (1 if seen else 0)


_CHAR_PTR = re.compile(
    r"\*\s*(?:const|mut)\s+(?:(?:::)?core::ffi::)?(i8|u8|c_char|CHAR)\b"
    r"|\b(L?P(?:C)?STR|PC?CHAR|PC?CH)\b"
)


_WIDTH = {
    **dict.fromkeys(("i8", "u8", "c_char", "c_uchar", "c_schar", "CHAR", "UCHAR", "BYTE"), 8),
    **dict.fromkeys(
        (
            "i16",
            "u16",
            "c_short",
            "c_ushort",
            "wint_t",
            "wchar_t",
            "WCHAR",
            "WORD",
            "USHORT",
            "SHORT",
            "wctype_t",
        ),
        16,
    ),
    **dict.fromkeys(
        ("i32", "u32", "c_int", "c_uint", "INT", "UINT", "BOOL", "DWORD", "LONG", "ULONG"), 32
    ),
    **dict.fromkeys(("i64", "u64", "c_longlong", "c_ulonglong", "LONGLONG", "ULONGLONG"), 64),
}


def _int_widths(decl: str) -> tuple[int | None, ...] | None:
    """The integer width of each by-value parameter and of the return, in order (None for a
    pointer or a type this table does not know), or None if the declaration is unreadable."""
    m = re.search(r"\bfn\s+\w+\s*\((.*)\)\s*(?:->\s*([^;{]+))?", decl, re.S)
    if m is None:
        return None
    params, depth, cur = [], 0, ""
    for c in m.group(1):
        if c in "(<[":
            depth += 1
        elif c in ")]" or (c == ">" and not cur.endswith("-")):
            depth -= 1
        if c == "," and depth == 0:
            params.append(cur)
            cur = ""
        else:
            cur += c
    params.append(cur)
    types = [p.split(":", 1)[1] if ":" in p else p for p in params if p.strip()]
    types.append(m.group(2) or "()")

    def width(t: str) -> int | None:
        t = t.strip().split("::")[-1]
        return None if "*" in t else _WIDTH.get(t)

    return tuple(width(t) for t in types)


def _width_split(fns: list[Item]) -> bool:
    """Two declarations that pass/return an integer of a different WIDTH at one position.

    Most crates had copied `towupper(c: c_int) -> c_int`, and the vote handed fc that
    signature for the CRT's `wint_t towupper(wint_t)`: reading the full eax of a function that
    returns an unsigned short trusts bits the callee never set. A width split is the module's
    own prototype's to settle, as an ABI or arity split is."""
    shapes = [w for w in (_int_widths(i.text) for i in fns) if w is not None]
    if len({len(w) for w in shapes}) != 1:
        return False
    return any(len({w[k] for w in shapes} - {None}) > 1 for k in range(len(shapes[0])))


def _char_pointees(decl: str) -> tuple[str, ...]:
    """The pointee spelling of each byte/char pointer in a declaration, in order: `i8`,
    `u8` or `c_char` (`CHAR` and the `PSTR` family are c_char)."""
    return tuple(
        "c_char" if m.group(2) or m.group(1) == "CHAR" else m.group(1)
        for m in _CHAR_PTR.finditer(decl)
    )


def _most_common(items: list[Item]) -> Item:
    counts: dict[tuple[str, str | None], int] = {}
    for i in items:
        counts[(i.text, i.abi)] = counts.get((i.text, i.abi), 0) + 1
    best = max(counts.items(), key=lambda kv: (kv[1], -len(kv[0][0])))[0]
    return next(i for i in items if (i.text, i.abi) == best)


def island_enum_aliases(
    names: set[str],
    src: Path,
    substrate: Path | None = None,
    scoped: frozenset[str] = frozenset(),
) -> dict[str, Item]:
    """`FreeLdr` -> `pub const FreeLdr: _BOOT_STORE_TYPE = _BOOT_STORE_TYPE_FreeLdr;`.

    bindgen prefixes every enumerator with its enum's name, while C code -- and so the
    sealed translation -- spells it bare. netid, samlib and others carried these aliases by
    hand. The island is the authority, so this is exact: a name gets an alias only when
    every arch's island has exactly one `<E>_<name>: <E>` constant, and the same E.

    `substrate`: the src dir of the -sys crate the island globs (a kernel island's
    `use ntkrnl_sys::ddk::*`). Its bindgen is part of each arch's island: atapi's
    `PowerSystemWorking`, `BusRelations` and `MmCached` are wdm.h enums, defined there and
    nowhere in the driver's own types, and fell through to "no literal definition".
    """
    islands = sorted(src.glob("types_*.rs"))
    if not islands or not names:
        return {}
    texts = [p.read_text(errors="replace") for p in islands]
    if substrate is not None:
        for k, p in enumerate(islands):
            arch = p.stem.removeprefix("types_")
            for extra in (substrate / f"bindgen_{arch}.rs", substrate / "bindgen_common.rs"):
                if extra.is_file():
                    texts[k] += "\n" + extra.read_text(errors="replace")
    out: dict[str, Item] = {}
    for name in sorted(names):
        # `_*`: widl names an anonymous IDL enum `__WIDL_<idl>_generated_name_<N>` (msxml3's
        # Uri_PROPERTY_ABSOLUTE_URI is `__WIDL_urlmon_generated_name_0000001A_..`).
        pat = re.compile(
            rf"^pub const (_*[A-Za-z][A-Za-z0-9_]*)_{re.escape(name)}\s*:\s*([A-Za-z_]\w*)\s*=",
            re.M,
        )
        enums: set[tuple[str, str]] = set()
        ok = True
        for text in texts:
            # ...or an anonymous enum nested in a struct: bindgen prefixes the STRUCT's name
            # and types it `<struct>__bindgen_ty_N` (winhlp32's `enum {hlp_link_link, ..}
            # cookie;` inside tagHlpFileLink).
            # ...but never a C++ `enum class` (`scoped`): its members are reached only as
            # `PortFlag::DeviceConnected`, so a bare `DeviceConnected` is the OTHER enum's
            # (usbhub3's USB_CONNECTION_STATUS) and the scoped one must not make it ambiguous.
            hits = {
                (m.group(1), m.group(2))
                for m in pat.finditer(text)
                if m.group(2) not in scoped
                and (
                    m.group(1) == m.group(2)
                    or re.fullmatch(rf"{re.escape(m.group(1))}__bindgen_ty_\d+", m.group(2))
                )
            }
            if len(hits) != 1:
                ok = False
                break
            enums |= hits
        if ok and len(enums) == 1:
            prefix, ty = enums.pop()
            out[name] = Item("const", f"const {name}: {ty} = {prefix}_{name};", None, "island enum")
    return out


def island_zero_length_statics(src: Path) -> set[str]:
    """Statics some arch's island declares as a zero-length array: a C `extern T x[];`."""
    out: set[str] = set()
    for p in sorted(src.glob("types_*.rs")):
        out |= set(
            re.findall(
                r"^\s*pub static (?:mut )?([A-Za-z_]\w*): \[[^;\]]+; 0usize\];",
                p.read_text(errors="replace"),
                re.M,
            )
        )
    return out


def island_nested_type_aliases(names: set[str], src: Path) -> dict[str, Item]:
    """`wined3d_texture_sub_resource` -> `type .. = wined3d_texture_wined3d_texture_sub_resource;`.

    A struct DEFINED inside another (wined3d_private.h's `struct wined3d_texture { ..
    struct wined3d_texture_sub_resource { .. } *sub_resources; }`) is a file-scope name in C,
    but bindgen prefixes the enclosing struct's: 69 E0412 per arch in wined3d. Exact, as for
    enums: every arch's island must have exactly one `<outer>_<name>` struct/union whose
    `<outer>` is itself a struct/union there, and the same one.
    """
    islands = sorted(src.glob("types_*.rs"))
    if not islands or not names:
        return {}
    texts = [p.read_text(errors="replace") for p in islands]
    out: dict[str, Item] = {}
    for name in sorted(names):
        pat = re.compile(rf"^pub (?:struct|union) ([A-Za-z_]\w*?)_{re.escape(name)} \{{", re.M)
        outers: set[str] = set()
        ok = True
        for text in texts:
            hits = {
                m.group(1)
                for m in pat.finditer(text)
                if re.search(rf"^pub (?:struct|union) {re.escape(m.group(1))} \{{", text, re.M)
            }
            if len(hits) != 1:
                ok = False
                break
            outers |= hits
        if ok and len(outers) == 1:
            outer = outers.pop()
            out[name] = Item("type", f"type {name} = {outer}_{name};", None, "island nested")
    return out


#: A macro another crate can import from a shared crate's root: only a `#[macro_export]` one (other
#: attributes and comments may sit between). A bare `macro_rules!` is local -- win32macros-rust's
#: `wine_dbgstr_variant` defines a function-scoped `at!`, which listed by name was E0432 in
#: every prelude that refreshed (wscript, 2026-10-16).
_EXPORTED_MACRO = (
    r"#\[macro_export\]\s*(?:#\[[^\]]*\]\s*|//[^\n]*\n\s*)*macro_rules!\s+([A-Za-z_]\w*)"
)

_WIN32MACROS_USE = re.compile(r"^pub use win32macros_rust::\{[^}]*\};$", re.M)


def refresh_shared_macros(prelude: Path, macro_src: Path) -> bool:
    """Re-list win32macros-rust's macros in a prelude's by-name re-export.

    Scaffold writes the list once; a macro added to the shared crate later (setuplib's port
    added RTL_NUMBER_OF_FIELD and InitializeObjectAttributes) would otherwise stay invisible
    to every crate scaffolded before it.
    """
    text = prelude.read_text()
    m = _WIN32MACROS_USE.search(text)
    # Its folded CONSTANTS too (INVALID_HANDLE_VALUE, UNICODE_NULL): setuplib called
    # INVALID_HANDLE_VALUE five times and the tree has no literal definition of it. A name the
    # prelude defines itself is left out -- a named import beside a definition is E0255.
    own = set(
        re.findall(r"^\s*(?:pub\s+)?(?:const|static|fn|type)\s+([A-Za-z_]\w*)", text, re.M)
    ) | set(re.findall(r"macro_rules!\s+([A-Za-z_]\w*)", text))
    names = sorted(
        {
            n
            for f in (macro_src.glob("*.rs") if macro_src.is_dir() else [])
            for n in re.findall(
                _EXPORTED_MACRO + r"|^pub const (?!fn\b)([A-Za-z_]\w*)",
                f.read_text(),
                re.M,
            )
            for n in n
            if n
        }
        - own
    )
    from .profile_derive import CORE_PRELUDE_MACROS, core_macro_forwarders

    # A core-prelude name (`assert`) by name is always E0659 against core's `assert!`: it is
    # forwarded with a `macro_rules!` instead, which a prelude without one gets here too (a
    # prelude that has one lists it in `own` above). See CORE_PRELUDE_MACROS.
    forward = core_macro_forwarders("win32macros_rust", names)
    names = [n for n in names if n not in CORE_PRELUDE_MACROS]
    if not m or not names:
        return False
    line = f"pub use win32macros_rust::{{{', '.join(names)}}};"
    if forward:
        line += "\n" + forward.rstrip("\n")
    if m.group(0) == line:
        return False
    prelude.write_text(text[: m.start()] + line + text[m.end() :])
    return True


#: Shared crates a usermode prelude re-exports BY NAME (a glob would also pull their type
#: aliases next to the island's: E0659). Each entry: Rust ident, crate dir, and per module
#: path ("" = crate root) the pattern whose groups name what it provides.
SHARED_CRATES: tuple[tuple[str, str, tuple[tuple[str, str], ...]], ...] = (
    (
        "win32macros_rust",
        "win32macros-rust",
        (
            (
                "",
                # `pub const fn` is a function (kmixer's `_byteswap_ulong`), not a const named `fn`.
                _EXPORTED_MACRO + r"|^pub const (?!fn\b)([A-Za-z_]\w*)"
                r"|^pub (?:const )?(?:unsafe )?fn ([A-Za-z_]\w*)",
            ),
        ),
    ),
    (
        "strsafe_rust",
        "strsafe-rust",
        (
            (
                "",
                _EXPORTED_MACRO + r'|^pub unsafe (?:extern "\w+" )?fn (String[A-Za-z]+)\b',
            ),
            ("ntstrsafe", r"^pub unsafe fn (RtlString[A-Za-z]+)\b"),
        ),
    ),
    (
        "conutils_h",
        "conutils-h",
        (
            (
                "",
                r"^\s*pub (?:unsafe )?fn ([A-Za-z_]\w*)|^\s*pub static mut ([A-Za-z_]\w*)"
                r"|^pub const ([A-Za-z_]\w*)|^pub type ([A-Za-z_]\w*)|^pub struct ([A-Za-z_]\w*)",
            ),
        ),
    ),
    (
        "winelist_rust",
        "winelist-rust",
        (("", r"^pub unsafe fn (list_\w+)\b"),),
    ),
    (
        "ddk_macros_rust",
        "ddk-macros-rust",
        (("", _EXPORTED_MACRO + r"|^pub const ([A-Za-z_]\w*)"),),
    ),
)

#: Shared crates a prelude takes only when the crate CALLS one of their names (or already
#: depends on them). wine/list.h's helpers operate on winelist-rust's `struct list`, so a
#: crate takes them together with that type: its island blocklists `list` and re-exports
#: `winelist_rust::*` (profile_derive emits both when wine/list.h is in the include closure).
#: Without the entry every wine-derived crate re-ported the header -- six copies -- and rpcss
#: got cabinet-rust's crate-internal #[no_mangle] copies as externs, which do not link.
OPT_IN_SHARED = frozenset({"winelist_rust", "ddk_macros_rust"})

#: Shared crates that are user mode by nature: a kernel crate (one on ntkrnl-sys) never takes
#: them. storport-rust's first resolve re-exported all of conutils-h -- console streams in a
#: storage driver -- and made it a dependency, from names it never used.
USERMODE_SHARED = frozenset({"conutils_h"})

#: ...and the converse: kernel by nature, so a user-mode crate never takes them. ddk-macros-rust
#: expands to ntkrnl-sys calls (the NDIS spin locks, MmGetSystemAddressForMdl).
KERNEL_SHARED = frozenset({"ddk_macros_rust"})


def _crate_calls(crate_dir: Path, names: set[str]) -> set[str]:
    """Which of `names` the crate's modules call (the prelude itself excluded)."""
    if not names:
        return set()
    call = re.compile(rf"(?<![\w:])({'|'.join(map(re.escape, sorted(names)))})\s*\(")
    from tools.source_walk import source_files

    out: set[str] = set()
    for rs in source_files(crate_dir / "src", "*.rs"):
        if rs.name == "prelude.rs":
            continue
        out |= set(call.findall(rs.read_text(errors="replace")))
    return out


def shared_provides(workspace: Path) -> dict[tuple[str, str], set[str]]:
    """`{(crate ident, module path): names}` the shared crates export, read from their source."""
    out: dict[tuple[str, str], set[str]] = {}
    for ident, dirname, paths in SHARED_CRATES:
        src = workspace / dirname / "src"
        files = sorted(src.glob("*.rs")) if src.is_dir() else []
        lib = src / "lib.rs"
        # What reaches the crate ROOT: lib.rs, and a file lib.rs glob-re-exports. Any other
        # file is a module (`pub mod c_arith;`): its items live at `crate::c_arith::x`, and
        # only its #[macro_export] macros reach the root. Counting its `pub fn`s re-exported
        # c_neg/c_not/c_shl... from the root, and every resolved crate stopped building (E0432).
        at_root = {"lib"}
        if lib.is_file():
            at_root |= set(re.findall(r"^pub use (\w+)::\*;", lib.read_text(), re.M))
        for module, pattern in paths:
            names = out.setdefault((ident, module), set())
            for f in files:
                if module and f.stem != module:
                    continue
                if not module and f.stem not in at_root:
                    pattern_here = _EXPORTED_MACRO
                else:
                    pattern_here = pattern
                for groups in re.findall(pattern_here, f.read_text(), re.M):
                    names.update(
                        g for g in (groups if isinstance(groups, tuple) else (groups,)) if g
                    )
    return out


def refresh_shared_crates(crate_dir: Path, workspace: Path) -> list[str]:
    """Write one `pub use <crate>[::module]::{...};` per shared path into the prelude.

    Re-lists what each shared crate provides NOW (a crate scaffolded before a macro was added
    would never see it), inserts a missing line, and adds the Cargo dependency it needs.
    A name the prelude defines itself is left out: a named import beside a definition is
    E0255. Returns the lines changed.
    """
    prelude = crate_dir / "src" / "prelude.rs"
    text = prelude.read_text()
    own = set(
        re.findall(r"^\s*(?:pub\s+)?(?:const|static|fn|type)\s+([A-Za-z_]\w*)", text, re.M)
    ) | set(re.findall(r"macro_rules!\s+([A-Za-z_]\w*)", text))
    # ...and a name the prelude already IMPORTS from somewhere else (a sibling module's own
    # `heap_alloc`, re-exported by the cross-TU block): a second named import is E0252.
    shared_idents = {ident for ident, _d, _p in SHARED_CRATES}
    imported: set[str] = set()
    for m in re.finditer(r"^\s*pub use ([\w:]+?)::(?:\{([^}]*)\}|(\w+));", text, re.M):
        if m.group(1).split("::")[0] in shared_idents:
            continue
        imported.update(n.strip().split(" as ")[-1] for n in (m.group(2) or m.group(3)).split(","))
    imported.discard("")
    own.discard("")
    changed: list[str] = []
    manifest = (crate_dir / "Cargo.toml").read_text()
    kernel = bool(re.search(r"^ntkrnl-sys\s*=", manifest, re.M))
    for (ident, module), names in shared_provides(workspace).items():
        # An import of a VALUE (a sibling module's fn) does not collide with a shared MACRO of
        # the same name -- different namespaces. Counting it did: ucx01000's exports unit
        # defined a no-op `fn UNREFERENCED_PARAMETER`, the cross-TU block imported it, and
        # this then dropped win32macros' macro, so every later translation had no macro to
        # call and wrote the no-op fn again.
        macros = _shared_crate_macro_names(workspace, ident)
        blocked = own | (imported - macros)
        if kernel and ident in USERMODE_SHARED:
            continue
        if not kernel and ident in KERNEL_SHARED:
            continue
        if (
            ident in OPT_IN_SHARED
            and not re.search(rf"^{re.escape(ident.replace('_', '-'))}\s*=", manifest, re.M)
            and not _crate_calls(crate_dir, names - blocked)
        ):
            continue
        # A core-prelude macro (`assert`) is never NAMED: a glob of this prelude beside core's
        # own is E0659 at every call (d3d8/d3d9 after the 11.23 resolve). It gets a textual
        # forwarder instead, as `refresh_shared_macros` and scaffold already do.
        from .profile_derive import CORE_PRELUDE_MACROS, core_macro_forwarders

        forward = core_macro_forwarders(ident, (names & macros) - blocked)
        keep = sorted(names - blocked - CORE_PRELUDE_MACROS)
        path = f"{ident}::{module}" if module else ident
        line_re = re.compile(rf"^pub use {re.escape(path)}::\{{[^}}]*\}};$", re.M)
        m = line_re.search(text)
        if not keep:
            continue
        line = f"pub use {path}::{{{', '.join(keep)}}};"
        if forward:
            line += "\n" + forward.rstrip("\n")
        if m:
            if m.group(0) == line:
                continue
            text = text[: m.start()] + line + text[m.end() :]
        else:
            text = text.rstrip("\n") + "\n" + line + "\n"
        changed.append(path)
        _ensure_dependency(crate_dir / "Cargo.toml", ident.replace("_", "-"))
    if changed:
        prelude.write_text(text)
    return changed


_CONST_CONTEXT = re.compile(r"\bconst\s+[A-Za-z_]\w*\s*:(?:\[[^\]]*\]|[^=;{\[])*=|\bconst\s*\{")
# One alternation, so a quote in a comment opens no string and `//` in a string no comment.
_RUST_NONCODE = re.compile(
    r"//[^\n]*|/\*.*?\*/|b?\"(?:[^\"\\]|\\.)*\"|b?'(?:[^'\\\n]|\\[^\n])'", re.S
)


def qualify_const_asserts(text: str) -> tuple[str, int]:
    """Bare `assert!` inside a const item or `const { .. }` block, spelled `core::assert!`.

    The prelude's textual `assert!` forwarder (CORE_PRELUDE_MACROS) reaches every module, and
    calls the CRT's `_assert`: right in a body, E0015 in a const (msi's suminfo.rs layout
    checks). A const assert is a Rust one, never the C's, so it names core's macro.
    """
    masked = _RUST_NONCODE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    sites: set[int] = set()
    for m in _CONST_CONTEXT.finditer(masked):
        block = m.group(0).endswith("{")
        depth, i = (1 if block else 0), m.end()
        while i < len(masked):
            c = masked[i]
            if c in "([{":
                depth += 1
            elif c in ")]}":
                depth -= 1
                if depth < 0 or (block and depth == 0):
                    break
            elif c == ";" and depth == 0:
                break
            i += 1
        sites |= {
            m.end() + a.start() for a in re.finditer(r"(?<![\w:])assert!", masked[m.end() : i])
        }
    for at in sorted(sites, reverse=True):
        text = text[:at] + "core::" + text[at:]
    return text, len(sites)


def qualify_crate_const_asserts(src: Path) -> list[Path]:
    """`qualify_const_asserts` over a crate whose prelude forwards `assert!`; files changed."""
    prelude = src / "prelude.rs"
    if not prelude.is_file() or not re.search(r"^macro_rules! assert\b", prelude.read_text(), re.M):
        return []
    changed = []
    for rs in sorted(src.rglob("*.rs")):  # unpruned-walk: intentional (src/ only)
        text = rs.read_text()
        fixed, n = qualify_const_asserts(text)
        if n:
            rs.write_text(fixed)
            changed.append(rs)
    return changed


def _shared_crate_macro_names(workspace: Path, ident: str) -> set[str]:
    src = workspace / ident.replace("_", "-") / "src"
    out: set[str] = set()
    rs = src.rglob("*.rs") if src.is_dir() else []  # unpruned-walk: intentional (src/ only)
    for f in sorted(rs):
        out |= set(re.findall(_EXPORTED_MACRO, f.read_text(errors="replace")))
    return out


def _ensure_dependency(manifest: Path, dep: str) -> None:
    text = manifest.read_text()
    if re.search(rf"^{re.escape(dep)}\s*=", text, re.M):
        return
    m = re.search(r"^\[dependencies\]\s*\n", text, re.M)
    if m is None:
        return
    manifest.write_text(text[: m.end()] + f'{dep} = {{ path = "../{dep}" }}\n' + text[m.end() :])


SIBLING_BEGIN = "// ==== port resolve: cross-TU definitions (generated) ===="
SIBLING_END = "// ==== end cross-TU definitions ===="
_DEF = re.compile(
    r"^(?P<pub>pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]+\"\s+)?"
    # Types too: a local-type alias resolve hoists into the prelude (cmd's LPDIRSWITCHFLAGS =
    # *mut _DirSwitchesFlags) names a struct one module defines, and was "defined nowhere".
    r"(?P<kind>fn|static(?:\s+mut)?|const|struct|union|enum|type)\s+(?P<name>[A-Za-z_]\w*)\b",
    re.M,
)


def sibling_definitions(names: set[str], modules_dir: Path) -> dict[str, list[tuple[str, bool]]]:
    """`{name: [(module, is_pub), ...]}` for each name a translated module DEFINES at top level.

    C has one namespace across TUs: `INF_GetData` is declared in infsupp.h and defined in
    infsupp.c, and every other TU just calls it. The translation keeps the call and nothing
    imports the definition -- setuplib had ~100 such errors once every TU was translated.
    Only column-0 items count (an `extern { fn X(); }` declaration is indented).
    """
    out: dict[str, list[tuple[str, bool]]] = {}
    for rs in sorted(modules_dir.glob("*.rs")):
        text = rs.read_text(errors="replace")
        for m in _DEF.finditer(text):
            if m.group("name") in names:
                out.setdefault(m.group("name"), []).append((rs.stem, bool(m.group("pub"))))
    return out


def defined_outside_siblings(prelude: Path) -> set[str]:
    """Names the prelude itself defines at top level, outside the cross-TU import block.

    A sibling import of such a name collides with it (E0255). It happens when resolve runs
    before a stage that defines the name in the prelude: e1000's replay resolved nic.h's
    inline helpers to the `port headers` module, then `port macros` defined the same names.
    """
    text = prelude.read_text()
    m = re.search(re.escape(SIBLING_BEGIN) + r".*?" + re.escape(SIBLING_END), text, re.S)
    if m:
        text = text[: m.start()] + text[m.end() :]
    names = {d.group("name") for d in _DEF.finditer(text)}
    # A NAMED re-export collides the same way (E0252): cppapp's block names every
    # cpp_classes item, and devmgr's `HARDWARE_PAGE_DATA` -- imported from cpp_classes once
    # while an unported macro made it read as a value -- stayed imported twice.
    for use in re.finditer(r"^\s*pub use [\w:]+::\{([^}]*)\}\s*;", text, re.M):
        names |= {n.strip() for n in use.group(1).split(",") if re.fullmatch(r"\s*\w+\s*", n)}
    names |= set(re.findall(r"^\s*pub use [\w:]+::(\w+)\s*;", text, re.M))
    return names


def promote_pub(path: Path, name: str) -> bool:
    """Make a top-level definition of `name` in `path` `pub`. True if it changed."""
    text = path.read_text()
    pat = re.compile(
        r"^(?!pub)((?:unsafe\s+)?(?:extern\s+\"[^\"]+\"\s+)?"
        r"(?:fn|static(?:\s+mut)?|const|struct|union|enum|type)\s+" + re.escape(name) + r"\b)",
        re.M,
    )
    new, n = pat.subn(r"pub \1", text, count=1)
    if n:
        path.write_text(new)
    return bool(n)


def _raw_ident(seg: str) -> str:
    from .profile_derive import _RUST_KEYWORDS

    return f"r#{seg}" if seg in _RUST_KEYWORDS else seg


def render_siblings(uses: dict[str, str], stem: str) -> str:
    lines = [SIBLING_BEGIN]
    for name in sorted(uses):
        # `enum.c` -> module `r#enum`: a keyword path segment must be a raw identifier.
        lines.append(f"pub use crate::{stem}::{_raw_ident(uses[name])}::{name};")
    lines.append(SIBLING_END)
    return "\n".join(lines) + "\n"


def existing_siblings(prelude: Path) -> dict[str, str]:
    m = re.search(
        re.escape(SIBLING_BEGIN) + r"(.*?)" + re.escape(SIBLING_END), prelude.read_text(), re.S
    )
    if not m:
        return {}
    return {
        name: mod
        for mod, name in re.findall(r"pub use crate::\w+::(?:r#)?(\w+)::(\w+);", m.group(1))
    }


def write_siblings(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(re.escape(SIBLING_BEGIN) + r".*?" + re.escape(SIBLING_END) + r"\n?", text, re.S)
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


SUBSTRATE_BEGIN = "// ==== port resolve: substrate helpers (generated) ===="
SUBSTRATE_END = "// ==== end substrate helpers ===="
#: Rust `target_arch` -> the island file suffix.
ARCHES = {"x86": "i386", "x86_64": "amd64", "aarch64": "arm64"}
_ALL_ARCHES = frozenset(ARCHES)
#: Generated layout/assert files are not helpers anyone imports by name.
# Not header ports: generated bindings and layout checks -- and `base`/`rtl`, ntoskrnl's own
# Rust-flavoured core (its own LIST_ENTRY/SLIST_HEADER, `bool` returns): atapi's
# `IsListEmpty(..) != 0` and `InitializeSListHead(&ddk_header)` stopped compiling on them.
_NOT_HELPERS = re.compile(r"^(?:hal_)?bindgen_|^size_check|^offset_check|^base$|^rtl$")
_SUBSTRATE_TOKEN = re.compile(
    r"(?P<cfg>#!?\[cfg\()"
    # Matched on MASKED text, where `extern "system" {` reads `extern          {`.
    r"|(?P<extern>\b(?:unsafe\s+)?extern\s*\{)"
    r"|(?P<export>#\[macro_export\])"
    r"|\bmacro_rules!\s*(?P<macro>[A-Za-z_]\w*)"
    r"|\bpub\s+(?:const\s+)?(?:unsafe\s+)?(?:extern\s+)?fn\s+(?P<fn>[A-Za-z_]\w*)"
    r"|(?P<open>\{)|(?P<close>\})|(?P<semi>;)"
)


def _split_top(text: str) -> list[str]:
    parts, depth, cur = [], 0, []
    for ch in text:
        depth += ch == "("
        depth -= ch == ")"
        if ch == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    if "".join(cur).strip():
        parts.append("".join(cur))
    return parts


def cfg_arches(expr: str, features: frozenset[str] = frozenset()) -> frozenset[str] | None:
    """The arches a `cfg(...)` predicate admits; None when it tests anything else.

    `feature = "x"` is decided by `features`, the dependency's DEFAULT feature set.
    """
    expr = expr.strip()
    m = re.fullmatch(r'target_arch\s*=\s*"(\w+)"', expr)
    if m:
        return frozenset({m.group(1)}) & _ALL_ARCHES
    m = re.fullmatch(r'feature\s*=\s*"([\w-]+)"', expr)
    if m:
        return _ALL_ARCHES if m.group(1) in features else frozenset()
    m = re.fullmatch(r"(not|any|all)\s*\((.*)\)", expr, re.S)
    if not m:
        return None
    parts = [cfg_arches(p, features) for p in _split_top(m.group(2))]
    if any(p is None for p in parts):
        return None
    sets = [p for p in parts if p is not None]
    if m.group(1) == "not":
        return _ALL_ARCHES - sets[0] if len(sets) == 1 else None
    if m.group(1) == "any":
        return frozenset().union(*sets)
    return _ALL_ARCHES.intersection(*sets)


def _balanced(text: str, start: int) -> int:
    """Index just past the `)` closing the `(` before `start`."""
    depth = 1
    i = start
    while i < len(text) and depth:
        depth += text[i] == "("
        depth -= text[i] == ")"
        i += 1
    return i


def substrate_items(
    text: str, features: frozenset[str] = frozenset()
) -> list[tuple[str, str, frozenset[str]]]:
    """`(name, kind, arches)` for each helper a substrate source file makes importable.

    Kind `fn`: a `pub fn` at the file's top level, or one declared in a top-level `extern`
    block. Kind `macro`: a `#[macro_export]` `macro_rules!` (it lives at the crate root).
    `arches` is what every enclosing `#[cfg(target_arch ...)]` admits, the file's own
    `#![cfg]` included. An item behind any other cfg (a feature) is left out: whether it
    exists is not a property of the target -- unless it is one of `features`, the -sys crate's
    DEFAULT features, which every plain path dependency gets (ntkrnl-sys's whole `inline`
    module is `#[cfg(feature = "inline_exports")]`).
    """
    masked = _LITERAL_OR_COMMENT_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    file_arches: frozenset[str] | None = _ALL_ARCHES
    stack: list[tuple[str, frozenset[str] | None]] = []
    pending: frozenset[str] | None = _ALL_ARCHES
    export = False
    out: list[tuple[str, str, frozenset[str]]] = []
    pos = 0
    while True:
        m = _SUBSTRATE_TOKEN.search(masked, pos)
        if m is None:
            break
        pos = m.end()
        here = stack[-1][1] if stack else file_arches
        if m.group("cfg"):
            end = _balanced(masked, m.end())
            # The predicate from the ORIGINAL text: masking blanked its `"x86"`.
            arches = cfg_arches(text[m.end() : end - 1], features)
            pos = end
            if m.group("cfg").startswith("#!"):
                file_arches = (
                    None if arches is None or file_arches is None else (file_arches & arches)
                )
            else:
                pending = None if arches is None or pending is None else pending & arches
            continue
        if m.group("export"):
            export = True
            continue
        both = None if here is None or pending is None else here & pending
        if m.group("extern"):
            stack.append(("extern", both))
        elif m.group("open"):
            stack.append(("other", both))
        elif m.group("close"):
            if stack:
                stack.pop()
        elif m.group("macro"):
            if export and both:
                out.append((m.group("macro"), "macro", both))
        elif m.group("fn"):
            if all(kind == "extern" for kind, _ in stack) and both:
                # "decl": declared in an extern block, no body -- another declaration of an
                # import, not a helper with an implementation of its own.
                out.append((m.group("fn"), "decl" if stack else "fn", both))
            # The body's `{` opens under the fn's own cfg, already applied.
            pending = _ALL_ARCHES
            export = False
            continue
        pending = _ALL_ARCHES
        export = False
    return out


def _module_paths(
    src: Path, features: frozenset[str] = frozenset()
) -> dict[Path, tuple[str, frozenset[str] | None]]:
    """Each `pub mod` source file -> (its path from the crate root, the arches it builds on)."""
    out: dict[Path, tuple[str, frozenset[str] | None]] = {}

    def walk(parent: Path, prefix: str, arches: frozenset[str] | None, here: Path) -> None:
        if not parent.is_file():
            return
        raw = parent.read_text(errors="replace")
        masked = _LITERAL_OR_COMMENT_RE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), raw)
        for m in re.finditer(r"((?:#\[cfg\([^\]]*\)\]\s*)*)pub\s+mod\s+([A-Za-z_]\w*)\s*;", masked):
            mod_arches = arches
            attrs = raw[m.start(1) : m.end(1)]  # the original: masking blanked `"x86"`
            for c in re.findall(r"#\[cfg\((.*?)\)\]\s*", attrs, re.S):
                a = cfg_arches(c, features)
                mod_arches = None if a is None or mod_arches is None else mod_arches & a
            name = m.group(2)
            path = f"{prefix}::{name}" if prefix else name
            for f in (here / f"{name}.rs", here / name / "mod.rs"):
                if f.is_file():
                    out[f] = (path, mod_arches)
                    walk(f, path, mod_arches, here / name)
                    break

    lib = src / "lib.rs"
    out[lib] = ("", _ALL_ARCHES)
    walk(lib, "", _ALL_ARCHES, src)
    return out


def default_features(manifest: Path) -> frozenset[str]:
    """A crate's `[features] default = [...]`, expanded through the features it names."""
    if not manifest.is_file():
        return frozenset()
    m = re.search(r"^\[features\](.*?)(?=^\[|\Z)", manifest.read_text(), re.M | re.S)
    if not m:
        return frozenset()
    table = {
        k: re.findall(r'"([\w-]+)"', v)
        for k, v in re.findall(r"^([\w-]+)\s*=\s*(\[[^\]]*\])", m.group(1), re.M | re.S)
    }
    out: set[str] = set()
    todo = list(table.get("default", []))
    while todo:
        f = todo.pop()
        if f not in out:
            out.add(f)
            todo += table.get(f, [])
    return frozenset(out)


def substrate_helpers(
    names: set[str], sys_src: Path, ident: str
) -> tuple[dict[str, dict[str, str | None]], dict[str, str]]:
    """Where a kernel -sys crate implements each wanted header helper, per arch.

    ntkrnl-sys ports wdm.h's inlines and macros in Rust outside its bindgen glob
    (`inline::mm::MmGetSystemAddressForMdlSafe`, `interlocked::InterlockedPushEntrySList`,
    `inline::ke::KeQuerySystemTime`), and a driver prelude used to re-export them by hand.
    Tree consensus cannot stand in: atapi's `InsertTailList` had 16 copies across the tree
    in two ABIs, so resolve refused it, and `MmGetMdlVirtualAddress` -- a C macro to the
    module -- was never even asked. The substrate is the authority, read per arch:

    - a module under `inline::` (the crate's documented home for these) beats any other;
    - two remaining paths for one arch is ambiguous, reported, never chosen;
    - an arch with no Rust helper is fine when its bindgen glob declares the name (i386's
      `KeQuerySystemTime` is a real export, wdm.h's macro is amd64/arm64-only) -> `None`;
    - otherwise the name is reported with the arch it is missing on.

    Returns `({name: {target_arch: module path | None}}, {name: why not})`.
    """
    features = default_features(sys_src.parent / "Cargo.toml")
    index: dict[str, list[tuple[str, frozenset[str]]]] = {}
    decls: set[tuple[str, str, str]] = set()  # (name, module, arch): an extern declaration
    bodied: set[tuple[str, str, str]] = set()  # ... an implementation (fn with a body, macro)
    for f, (mod, mod_arches) in _module_paths(sys_src, features).items():
        if mod_arches is None or _NOT_HELPERS.search(f.stem):
            continue
        for name, kind, arches in substrate_items(f.read_text(errors="replace"), features):
            if name in names and arches & mod_arches:
                path = "" if kind == "macro" else mod
                index.setdefault(name, []).append((path, arches & mod_arches))
                if kind == "decl":
                    for arch in arches & mod_arches:
                        decls.add((name, path, arch))
                else:
                    for arch in arches & mod_arches:
                        bodied.add((name, path, arch))
    globs = {
        arch: "\n".join(
            p.read_text(errors="replace")
            for p in (sys_src / f"bindgen_{suffix}.rs", sys_src / "bindgen_common.rs")
            if p.is_file()
        )
        for arch, suffix in ARCHES.items()
    }
    found: dict[str, dict[str, str | None]] = {}
    why: dict[str, str] = {}
    for name in sorted(set(index)):
        per: dict[str, str | None] = {}
        for arch in ARCHES:
            paths = {p for p, a in index[name] if arch in a}
            inline = {p for p in paths if p.startswith("inline::")}
            paths = inline or paths
            # A helper OUTSIDE inline:: for a function the bindgen glob already declares is
            # only a second extern declaration, written in ntkrnl-sys's hand `base` types
            # (`ULONG_PTR = usize`) where the glob, and so the island, has bindgen's
            # (`c_ulonglong` on amd64). Importing it over the glob made every `as SIZE_T` /
            # `as ULONG_PTR` argument the C wrote a mismatch (ndis: ExAllocatePoolWithTag,
            # KeBugCheckEx). The glob's declaration is the island's own universe: keep it.
            # (Only a DECLARATION: ke.rs's amd64 KeGetCurrentIrql is an implementation, `mov
            # cr8`, and the glob's extern of it links to nothing on amd64.)
            if (
                not inline
                and paths
                and all((name, p, arch) in decls and (name, p, arch) not in bodied for p in paths)
                and re.search(rf"^\s*pub\s+fn\s+{re.escape(name)}\b", globs[arch], re.M)
            ):
                paths = set()
            if len(paths) == 1:
                per[arch] = paths.pop()
            elif paths:
                why[name] = f"{ident} defines it in {', '.join(sorted(paths))} on {arch}"
                break
            elif re.search(
                rf"^\s*pub\s+(?:fn|const|static)\s+{re.escape(name)}\b", globs[arch], re.M
            ):
                per[arch] = None
            else:
                why[name] = f"{ident} has no {arch} definition"
                break
        else:
            found[name] = per
    return found, why


_TOP_CONST = re.compile(r"^pub const ([A-Za-z_]\w*)\s*:", re.M)


def substrate_constants(
    names: set[str], sys_src: Path
) -> tuple[dict[str, dict[str, str | None]], dict[str, str]]:
    """Where a kernel -sys crate defines each wanted CONSTANT, as substrate_helpers' shape.

    ntkrnl-sys keeps the NTSTATUS values in its hand-written `base` and `constants` modules,
    which the `ddk` glob a kernel island re-exports does not reach, and which substrate_helpers
    skips (it indexes helpers, and `base` is excluded for its hand-written extern decls).
    Every kernel lane met it: watchdog's `STATUS_SUCCESS`, arbiter's hand `pub use
    ntkrnl_sys::base::{..}`, atapi's transcribed values, and 36 + 39 missing STATUS_SUCCESS /
    STATUS_INVALID_PARAMETER across wdfldr, sptilib and ntoskrnl_vista. Globbing `base`
    instead made 215 names ambiguous with the island's glob. So: a top-level `pub const`
    (column 0, no cfg) in exactly one non-bindgen module is imported by name; one defined in
    two modules is reported, never chosen.
    """
    hits: dict[str, set[str]] = {}
    for f, (mod, mod_arches) in _module_paths(sys_src).items():
        if mod_arches != _ALL_ARCHES or re.match(
            r"(?:hal_)?bindgen_|size_check|offset_check", f.stem
        ):
            continue
        for name in _TOP_CONST.findall(f.read_text(errors="replace")):
            if name in names:
                hits.setdefault(name, set()).add(mod)
    found: dict[str, dict[str, str | None]] = {
        n: {arch: next(iter(ms)) for arch in ARCHES} for n, ms in hits.items() if len(ms) == 1
    }
    why = {n: f"defined in {', '.join(sorted(ms))}" for n, ms in hits.items() if len(ms) > 1}
    return found, why


_EXPLICIT_DDK = re.compile(r"^\s*use\s+\w+::ddk::\{([^}]*)\}", re.M)
# An extern-block declaration: no body, no initializer (a bindgen accessor method has a body).
_DECLARED = r"^\s*pub\s+(?:fn|static(?:\s+mut)?)\s+([A-Za-z_]\w*)\b[^{;=]*;"


# Delay imports count: reactos.exe takes setuplib with `add_delay_importlibs`, and resolve
# refused SelectPartition & co. as "no import library this module links exports it".
_IMPORTLIBS = re.compile(r"add_(?:delay_)?importlibs\(\s*\S+\s+([^)]*)\)")


_GRAMMAR_TARGET = re.compile(r"\b(?:FLEX|BISON)_TARGET\(\s*\w+\s+(\S+\.[ly])\b")
_C_DEFINITION = re.compile(
    r"^(?!static\b)[A-Za-z_][\w \t\*]*?\b([A-Za-z_]\w*)\s*\([^;{}()]*\)\s*\{", re.M
)


def _grammar_definitions(module_dir: Path, cmake_text: str) -> set[str]:
    """Non-static functions the module's flex/bison grammars define, which stay C after a
    flip and link into the module like any of its own TUs. msxml3's xslpattern.l defines
    XSLPattern_to_XPath; with no spec exporting it, resolve dropped selection.rs's extern
    as "a header inline" once the flipped CMakeLists made the export check authoritative."""
    out: set[str] = set()
    for rel in _GRAMMAR_TARGET.findall(cmake_text):
        src = module_dir / rel
        if src.is_file():
            out |= set(_C_DEFINITION.findall(src.read_text(errors="replace")))
    return out


_OBJECT_LIBRARY = re.compile(r"add_library\(\s*[\w-]+\s+OBJECT\b([^)]*)\)")


def own_c_object_symbols(module_dir: Path, repo: Path, translated: set[Path]) -> set[str]:
    """Functions the module's OWN still-compiled C objects define -- the `<m>_shims` OBJECT
    library a cargo module links: widl's proxy/dlldata (`${CMAKE_CURRENT_BINARY_DIR}/x_p.c`),
    guid.c, a cohab stub. They link into the same image as the Rust, so they are an authority
    for an extern exactly like an import library. avifil32's `avifil32_DllGetClassObject` is
    rpcproxy.h's DLLDATA_ROUTINES under ENTRY_PREFIX, in the generated proxy.dlldata.c: judged
    by import libraries alone, a re-run of resolve DELETED its extern (crate clean -> E0425);
    actxprxy's widl `*_Remote*_Proxy` functions read as "conflicting" the same way.

    Per source, the built object's symbol table (llvm-nm, the macro-generated ones included)
    when a build-<arch> has it, else the source text's plain definitions. A TU the module
    TRANSLATED (`translated`) never counts: its object, if any, is the pre-flip build's."""
    cmake = module_dir / "CMakeLists.txt"
    if not cmake.is_file():
        return set()
    text = re.sub(r"#[^\n]*", "", cmake.read_text(errors="replace"))
    sources = [
        w for m in _OBJECT_LIBRARY.finditer(text) for w in m.group(1).split() if w.endswith(".c")
    ]
    nm = repo / ".build-tools" / "llvm-mingw" / "bin" / "llvm-nm"
    out: set[str] = set()
    rel = module_dir.relative_to(repo) if module_dir.is_relative_to(repo) else None
    for src in sources:
        generated = src.startswith("${CMAKE_CURRENT_BINARY_DIR}/")
        name = src.split("/")[-1]
        if not generated and (module_dir / src).resolve() in {p.resolve() for p in translated}:
            continue
        found_obj = False
        for arch in ("i386", "amd64", "arm64"):
            if rel is None or not nm.is_file():
                break
            objs = sorted(
                (repo / f"build-{arch}" / rel / "CMakeFiles").glob(f"*_shims.dir/**/{name}.obj")
            )
            if not objs:
                continue
            res = subprocess.run(
                [str(nm), "--defined-only", "--extern-only", *map(str, objs)],
                capture_output=True,
                text=True,
                check=False,
            )
            for line in res.stdout.splitlines():
                parts = line.split()
                if len(parts) == 3 and parts[1] in ("T", "D", "R", "B"):
                    sym = parts[2]
                    if arch == "i386":
                        sym = re.sub(r"^[_@]|@\d+$", "", sym)
                    out.add(sym)
                    found_obj = True
        if found_obj:
            continue
        paths = (
            [repo / f"build-{a}" / rel / name for a in ("i386", "amd64", "arm64")]
            if generated and rel is not None
            else [module_dir / src]
        )
        for path in paths:
            if path.is_file():
                out |= set(_C_DEFINITION.findall(path.read_text(errors="replace")))
                break
    return out


def module_exports(module_dir: Path, repo: Path, every_arch: bool = True) -> set[str] | None:
    """Names the module's import libraries export on EVERY arch; None when unknowable.

    The authority for "can this be an extern at all". A wdm.h FORCEINLINE (InitializeListHead,
    ExAllocatePoolZero, KeGetCurrentIrql on amd64) is declared by the island like any export,
    resolves, compiles -- and is undefined at link, because no .spec exports it. atapi linked
    17 such names. A name some arch does not export is left to the substrate to decide per
    arch (RtlUlongByteSwap: a fastcall export on i386, an intrinsic elsewhere).
    """
    from .spec_parser import parse_spec

    cmake = module_dir / "CMakeLists.txt"
    if not cmake.is_file():
        return None
    libs = {w for m in _IMPORTLIBS.finditer(cmake.read_text()) for w in m.group(1).split()}
    cell_specs = _cargo_cell_specs(cmake.read_text(), repo)
    if cell_specs is not None:
        # A cargo-built module (`add_cargo_module`) has no add_importlibs: its cell's build.rs
        # names the .spec of every import library it links. ucx01000 read as "unknowable",
        # so its header inlines (RtlInitEmptyUnicodeString) stayed island externs, unlinked.
        specs = cell_specs
    elif not libs and "set_module_type(" not in cmake.read_text():
        # A static library imports nothing itself: what it may call is its CONSUMERS' link
        # (vfatlib's _vsnprintf comes from ntdll in usetup, msvcrt in fmifs). No authority.
        return None
    else:
        specs = []
    for lib in sorted(libs) if cell_specs is None else []:
        found = subprocess.run(
            ["git", "ls-files", f"*/{lib}.spec", f"{lib}.spec"],
            cwd=repo,
            capture_output=True,
            text=True,
            check=False,
        ).stdout.split()
        if not found:
            return None  # an import lib we cannot read: no authority, decide nothing
        specs += [repo / f for f in found]
    grammar = _grammar_definitions(module_dir, cmake.read_text())
    # A cargo cell links its static libraries as `engine:<lib>` in build.rs, not through
    # target_link_libraries: fusion's CMake names only `oldnames` (on fusion_common), and
    # `wine` -- ros_dbg_log, every WINE_TRACE!'s callee -- was refused as linked by nothing.
    cell_libs = _cargo_cell_static_libs(cmake.read_text(), repo)
    per_arch = [
        set().union(*(parse_spec(spec, arch).keys() for spec in specs))
        | _static_lib_symbols(cmake.read_text(), repo, arch, extra=cell_libs)
        | grammar
        for arch in ("i386", "amd64", "arm64")
    ]
    if not per_arch:
        return None
    # every_arch=False: exported on SOME arch -- i386's GetWindowLongPtrW is a user32.h macro
    # for GetWindowLongW, which the prelude's per-arch link_name settles.
    return set.intersection(*per_arch) if every_arch else set.union(*per_arch)


def _crate_library(top: str) -> str:
    """The library a `sdk/lib/rust` crate dir provides: `setuplib-rust` -> `setuplib`."""
    return _library_key(re.sub(r"-rust$", "", top))


_CRATE_LIBS: dict[Path, dict[str, set[str]]] = {}
_PATH_DEP = re.compile(r'path\s*=\s*"\.\./([\w.-]+)"')
_RUST_STATICLIB = re.compile(r'\.rust_staticlib\(\s*"([\w.-]+)"')


def crate_libraries(rust_dir: Path) -> dict[str, set[str]]:
    """crate dir name -> the libraries (`_library_key`s) whose code it is built into: its own
    name's library (a cohab `<name>_rust` staticlib), plus every `<lib>-cargo` cell that
    reaches it through path dependencies, transitively. ucrt-rust's bodies ARE ucrtbase's
    exports (ucrtbase-cargo -> crt-shared-cargo -> ucrt-rust), which its name never says."""
    if rust_dir not in _CRATE_LIBS:
        deps: dict[str, set[str]] = {}
        for manifest in rust_dir.glob("*/Cargo.toml"):
            try:
                text = manifest.read_text(errors="replace")
            except OSError:
                continue
            deps[manifest.parent.name] = set(_PATH_DEP.findall(text))
            # A cell also links a Rust staticlib by name in its build.rs
            # (`.rust_staticlib("crt-shared-cargo")`): that crate's code is in its DLL too.
            try:
                build = (manifest.parent / "build.rs").read_text(errors="replace")
            except OSError:
                continue
            deps[manifest.parent.name] |= set(_RUST_STATICLIB.findall(build))
        libs = {crate: {_crate_library(crate)} for crate in deps}
        for cell in (c for c in deps if c.endswith("-cargo")):
            lib = _library_key(cell.removesuffix("-cargo"))
            seen, todo = set(), [cell]
            while todo:
                crate = todo.pop()
                if crate in seen:
                    continue
                seen.add(crate)
                libs.setdefault(crate, {_crate_library(crate)}).add(lib)
                todo.extend(deps.get(crate, ()))
        _CRATE_LIBS[rust_dir] = libs
    return _CRATE_LIBS[rust_dir]


def _library_key(name: str) -> str:
    """One spelling for a library name: `libntdll`, `ntdll` and `ntdll_rust` alike."""
    name = name.lower().replace("-", "_")
    name = re.sub(r"_rust$", "", name)
    return name[3:] if name.startswith("lib") and len(name) > 3 else name


def linked_libraries(module_dir: Path, repo: Path) -> set[str] | None:
    """Every library the module links, as `_library_key`s: import and delay-import libs, its
    static libs (`target_link_libraries`), and a cargo cell's import specs and `engine:` libs.
    None when the module has no CMakeLists.txt (unknowable)."""
    cmake = module_dir / "CMakeLists.txt"
    try:
        text = cmake.read_text()
    except OSError:
        return None
    names = {w for m in _IMPORTLIBS.finditer(text) for w in m.group(1).split()}
    names |= {w for m in _LINKLIBS.finditer(text) for w in m.group(1).split()}
    names |= set(_cargo_cell_static_libs(text, repo))
    names |= {spec.stem for spec in _cargo_cell_specs(text, repo) or []}
    return {_library_key(n) for n in names if re.fullmatch(r"[\w-]+", n)}


_CARGO_CELL = re.compile(r"\badd_cargo_module\(\s*\S+\s+([\w-]+-cargo)\b")
# Delay imports count here too: cryptui's cell delay-imports wintrust and urlmon, and resolve
# refused WinVerifyTrust / HlinkSimpleNavigateToString as "no import library this module links".
# devenum's cell delay-imports msvfw32 (the CMake `add_delay_importlibs` it replaced), and
# resolve refused ICInfo/ICOpen/ICGetInfo/ICClose as "a header inline"; mshtml's wininet too.
_CELL_IMPORT = re.compile(r'\.(?:delay_)?import_lib\(\s*"([^"]+\.spec)"')


def _cargo_cell_specs(cmake_text: str, repo: Path) -> list[Path] | None:
    """The import specs a cargo cell's build.rs links, or None when the module has no cell (or
    its build.rs names no import lib, or one that does not exist -- no authority then)."""
    m = _CARGO_CELL.search(cmake_text)
    if m is None:
        return None
    build = repo / "sdk" / "lib" / "rust" / m.group(1) / "build.rs"
    try:
        rels = _CELL_IMPORT.findall(build.read_text(errors="replace"))
    except OSError:
        return None
    specs = [repo / r for r in rels]
    if not specs or not all(s.is_file() for s in specs):
        return None
    return specs


_LINKLIBS = re.compile(r"target_link_libraries\(\s*\S+\s+([^)]*)\)")


_CELL_ENGINE = re.compile(r'"engine:(?!c:)([\w-]+)"')


def _cargo_cell_static_libs(cmake_text: str, repo: Path) -> list[str]:
    """The static libraries a cargo cell's build.rs links (`engine:wine`), never the module's
    own C (`engine:c:<target>`)."""
    m = _CARGO_CELL.search(cmake_text)
    if m is None:
        return []
    build = repo / "sdk" / "lib" / "rust" / m.group(1) / "build.rs"
    try:
        return sorted(set(_CELL_ENGINE.findall(build.read_text(errors="replace"))))
    except OSError:
        return []


#: Link libraries dlltool builds from a .def (no `lib<name>.a`, no .spec): their exports are
#: the .def's EXPORTS. oldnames maps `wcsdup` -> msvcrt's `_wcsdup`; missing it, `port resolve`
#: dropped msi's wcsdup/wcsicmp/wcsnicmp/wcsupr externs as unlinkable and broke the crate.
_DEF_IMPORT_LIBS = {"oldnames": "sdk/lib/crt/moldname-msvcrt.def"}


def _def_exports(path: Path) -> set[str]:
    """The exported names of a .def file: `name`, `name==target`, `name = target`, `DATA`."""
    out: set[str] = set()
    in_exports = False
    for raw in path.read_text(errors="replace").splitlines():
        line = raw.split(";", 1)[0].strip()
        if not line:
            continue
        if re.fullmatch(r"EXPORTS", line, re.I):
            in_exports = True
            continue
        if re.match(r"(LIBRARY|NAME|SECTIONS|VERSION)\b", line, re.I):
            in_exports = False
            continue
        if in_exports and (m := re.match(r"([A-Za-z_]\w*)", line)):
            out.add(m.group(1))
    return out


def _static_lib_symbols(
    cmake_text: str, repo: Path, arch: str, extra: list[str] | None = None
) -> set[str]:
    """What the module's STATIC libraries define (`target_link_libraries(mspaint uuid ..)`):
    uuid's GUID_NULL is a data symbol no .spec exports, yet it links. Read off THIS tree's
    built archive with llvm-nm, never guessed; an archive not built yet contributes nothing
    (the name then stays unresolved, loudly)."""
    nm = repo / ".build-tools" / "llvm-mingw" / "bin" / "llvm-nm"
    out: set[str] = set()
    linked = [lib for m in _LINKLIBS.finditer(cmake_text) for lib in m.group(1).split()]
    for lib in [*linked, *(extra or [])]:
        if not re.fullmatch(r"[\w-]+", lib):
            continue
        if lib in _DEF_IMPORT_LIBS and (repo / _DEF_IMPORT_LIBS[lib]).is_file():
            out |= _def_exports(repo / _DEF_IMPORT_LIBS[lib])
            continue
        if not nm.is_file():
            continue  # an archive needs nm; a .def above does not
        libdir = repo / f"build-{arch}" / "sdk" / "lib"
        hits = sorted(libdir.glob(f"**/lib{lib}.a"))
        if not hits:
            continue
        # ...and a cohab-flipped library's Rust half, which the C archive links through
        # (`target_link_libraries(strmbase ${strmbase_rust_LIB})`). strmbase.a itself is
        # only the stub, so qcap's strmbase_filter_init & co. read as "a header inline".
        archives = [hits[0], *(p for p in hits[0].parent.glob(f"lib{lib}_rust.a"))]
        res = subprocess.run(
            [str(nm), "--defined-only", "--extern-only", *map(str, archives)],
            capture_output=True,
            text=True,
            check=False,
        )
        for line in res.stdout.splitlines():
            parts = line.split()
            if len(parts) == 3:
                sym = parts[2]
                # i386 decorates C symbols with one leading underscore, and stdcall ones
                # with `@<argbytes>` too (`_CopyMediaType@8`); fastcall is `@Name@N`.
                if arch == "i386":
                    sym = re.sub(r"^[_@]|@\d+$", "", sym)
                out.add(sym)
    return out


def unbuilt_static_libs(module_dir: Path, repo: Path) -> list[str]:
    """The module's static libraries with no built archive on ANY arch.

    `_static_lib_symbols` reads exports off the built archives, so in a tree that has only
    configured (`vibeos-cli build --headers-only`) libwine's `ros_dbg_log` is "exported by
    nothing" and resolve refused it as a header inline -- itss's 51 WINE_*! sites failed for
    a missing `ninja wine`. A refusal names these so the fix is a build, not a hand-port.
    `lib*` names are import libraries (read from their .spec), not archives."""
    cmake = module_dir / "CMakeLists.txt"
    if not cmake.is_file():
        return []
    out: list[str] = []
    for m in _LINKLIBS.finditer(cmake.read_text()):
        for lib in m.group(1).split():
            if not re.fullmatch(r"[\w-]+", lib) or lib.startswith("lib") or lib in out:
                continue
            if lib in ("PRIVATE", "PUBLIC", "INTERFACE"):
                continue
            # crt's oldnames builds as `oldnames.a`, not `liboldnames.a`.
            if not any(
                next((repo / f"build-{a}" / "sdk" / "lib").glob(f"**/{pre}{lib}.a"), None)
                for a in ("i386", "amd64", "arm64")
                for pre in ("lib", "")
            ):
                out.append(lib)
    return out


def unbuilt_ninja_archives(module_dir: Path, repo: Path) -> list[tuple[str, str, str]]:
    """[(lib, arch, ninja target)] for each of the module's static libraries that has NO
    built archive on any arch but IS a target of a configured build-<arch>/build.ninja.

    That is a `--headers-only` build dir: the library is part of the build, just not built
    yet, so its exports are invisible to resolve. libwine's ros_dbg_log, wine_dbg_sprintf and
    __wine_dbg_get_channel_flags were then refused as "header inlines", resolve still exited
    0, and wine lanes carried hundreds of errors from one missing `ninja`. One entry per
    library, for the first arch (amd64, i386, arm64) that has the target."""
    unbuilt = unbuilt_static_libs(module_dir, repo)
    if not unbuilt:
        return []
    out: list[tuple[str, str, str]] = []
    targets: dict[str, list[str]] = {}
    for arch in ("amd64", "i386", "arm64"):
        ninja = repo / f"build-{arch}" / "build.ninja"
        if not ninja.is_file():
            continue
        text = ninja.read_text(errors="replace")
        targets[arch] = re.findall(r"^build ([^\s:|]+\.a)(?=[\s:|])", text, re.M)
    for lib in unbuilt:
        names = (f"lib{lib}.a", f"{lib}.a")
        for arch, built in targets.items():
            hit = next((t for t in built if t.rsplit("/", 1)[-1] in names), None)
            if hit is not None:
                out.append((lib, arch, hit))
                break
    return out


def called_names(modules_dir: Path) -> set[str]:
    """Every identifier the translated modules CALL (`X(`, not `X!(`)."""
    out: set[str] = set()
    for rs in sorted(modules_dir.glob("*.rs")):
        out |= set(re.findall(r"(?<![!\w])([A-Za-z_]\w*)\s*\(", rs.read_text(errors="replace")))
    return out


def unpin_substrate(modules_dir: Path, names: set[str], ident: str) -> dict[str, int]:
    """Point every module at the prelude's substrate import of `names`. Returns {file: edits}.

    The translate stage wrote per-file `use ntkrnl_sys::ddk::{.., KeInitializeSpinLock, ..}`
    lists and some bodies call `ntkrnl_sys::ddk::KeGetCurrentIrql()` by path. Either one binds
    the bindgen EXTERN and beats the prelude's import of the real helper -- which for a header
    inline means an undefined symbol at link (atapi: 7 of them, after resolve had already
    imported every one).
    """
    out: dict[str, int] = {}
    if not names:
        return out
    alt = "|".join(sorted(map(re.escape, names), key=len, reverse=True))
    qualified = re.compile(rf"\b{re.escape(ident)}::ddk::({alt})\b")
    lists = re.compile(rf"^(\s*use\s+{re.escape(ident)}::ddk::\{{)([^}}]*)(\}};[ \t]*\n?)", re.M)
    for rs in sorted(modules_dir.glob("*.rs")):
        text = rs.read_text(errors="replace")
        n = 0

        def trim(m: re.Match[str]) -> str:
            nonlocal n
            items = [i.strip() for i in m.group(2).split(",") if i.strip()]
            kept = [i for i in items if i.split(" as ")[0].strip() not in names]
            n += len(items) - len(kept)
            return f"{m.group(1)}{', '.join(kept)}{m.group(3)}" if kept else ""

        new = lists.sub(trim, text)
        new, k = qualified.subn(r"\1", new)
        n += k
        if new != text:
            rs.write_text(new)
            out[rs.name] = n
    return out


def glob_ties(crate_src: Path, modules_dir: Path, sys_src: Path) -> dict[str, list[str]]:
    """Names two prelude globs both export on some arch -> the arches (E0659 there).

    The island (`crate::types::*`) and the kernel -sys glob (`ntkrnl_sys::ddk::*`) declare
    many of the same functions, and a use through both is ambiguous. Which ones collide is
    per ARCH: atapi's i386 island declares KeGetCurrentIrql (a real export there) where the
    amd64 island does not (an inline there), so resolve -- which compiles amd64 -- never saw
    it. Read from the islands rather than from rustc, because the import this produces
    removes the very error that would justify it: a diagnostic-driven rule would drop it on
    the next run and add it back on the one after. The -sys crate's declaration wins, the
    one every other arch already resolves to.
    """
    # A name the prelude already IMPORTS or DEFINES is settled there (a second explicit import
    # is E0252). Only those: a name the prelude merely CALLS -- pciidex's ATA_IO_WAIT macro
    # calling KeStallExecutionProcessor -- is a use, and ambiguous like any other.
    prelude = crate_src / "prelude.rs"
    settled: set[str] = set()
    used: set[str] = set()
    if prelude.is_file():
        text = prelude.read_text(errors="replace")
        m = re.search(re.escape(SUBSTRATE_BEGIN) + r".*?" + re.escape(SUBSTRATE_END), text, re.S)
        rest = text[: m.start()] + text[m.end() :] if m else text
        for imp in re.finditer(r"(?m)^\s*pub(?:\([^)]*\))?\s+use\s+([^;]+);", rest):
            body = imp.group(1)
            names = re.findall(r"\{([^}]*)\}", body)
            parts = names[0].split(",") if names else [body.rsplit("::", 1)[-1]]
            for part in parts:
                word = part.strip().split(" as ")[-1].strip()
                if word and word != "*":
                    settled.add(word)
        settled |= set(
            re.findall(
                r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]+\"\s+)?"
                r"(?:fn|const|static(?:\s+mut)?|struct|union|enum|type|trait)\s+([A-Za-z_]\w*)",
                rest,
            )
        )
        settled |= set(re.findall(r"macro_rules!\s+([A-Za-z_]\w*)", rest))
        used |= set(re.findall(r"\b([A-Za-z_]\w*)\s*\(", rest))
    for rs in sorted(modules_dir.glob("*.rs")):
        text = rs.read_text(errors="replace")
        explicit = {
            w.strip().split(" as ")[0]
            for m in _EXPLICIT_DDK.finditer(text)
            for w in m.group(1).split(",")
        }
        used |= set(re.findall(r"\b([A-Za-z_]\w*)\s*\(", text)) - explicit
    ties: dict[str, list[str]] = {}
    for arch, suffix in ARCHES.items():
        island = crate_src / f"types_{suffix}.rs"
        if not island.is_file():
            continue
        mine = set(re.findall(_DECLARED, island.read_text(errors="replace"), re.M)) & used - settled
        theirs: set[str] = set()
        for p in (sys_src / f"bindgen_{suffix}.rs", sys_src / "bindgen_common.rs"):
            if p.is_file():
                theirs |= set(re.findall(_DECLARED, p.read_text(errors="replace"), re.M))
        for name in sorted(mine & theirs):
            ties.setdefault(name, []).append(arch)
    return ties


def with_glob_ties(
    found: dict[str, dict[str, str | None]], ties: dict[str, list[str]]
) -> dict[str, dict[str, str | None]]:
    """`found` plus an explicit `ddk` import wherever a tie has no helper on that arch."""
    out = {k: dict(v) for k, v in found.items()}
    for name, arches in ties.items():
        per = out.setdefault(name, {a: None for a in ARCHES})
        for arch in arches:
            if per.get(arch) is None:
                per[arch] = "ddk"
    return out


def island_substrate(src: Path, workspace: Path) -> Path | None:
    """The src dir of the -sys crate a bindgen island globs (`use ntkrnl_sys::ddk::*;`)."""
    for island in sorted(src.glob("types_*.rs")):
        m = re.search(
            r"^(?:pub\s+)?use\s+(\w+)::\w+::\*;", island.read_text(errors="replace"), re.M
        )
        if m:
            sys_src = workspace / m.group(1).replace("_", "-") / "src"
            return sys_src if sys_src.is_dir() else None
    return None


def render_substrate(found: dict[str, dict[str, str | None]], ident: str) -> str:
    lines = [SUBSTRATE_BEGIN]
    for name in sorted(found):
        by_path: dict[str, list[str]] = {}
        for arch, path in found[name].items():
            if path is not None:
                by_path.setdefault(path, []).append(arch)
        for path, arches in sorted(by_path.items()):
            if len(arches) == 2:
                (other,) = set(ARCHES) - set(arches)
                lines.append(f'#[cfg(not(target_arch = "{other}"))]')
            elif len(arches) == 1:
                lines.append(f'#[cfg(target_arch = "{arches[0]}")]')
            lines.append(f"pub use {ident}::{path + '::' if path else ''}{name};")
    lines.append(SUBSTRATE_END)
    return "\n".join(lines) + "\n"


def existing_substrate(prelude: Path) -> set[str]:
    m = re.search(
        re.escape(SUBSTRATE_BEGIN) + r"(.*?)" + re.escape(SUBSTRATE_END), prelude.read_text(), re.S
    )
    return set(re.findall(r"pub use [\w:]+::(\w+);", m.group(1))) if m else set()


def write_substrate(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(
        re.escape(SUBSTRATE_BEGIN) + r".*?" + re.escape(SUBSTRATE_END) + r"\n?", text, re.S
    )
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


_LONG_PTR_ALIAS = re.compile(r"\bfn ((?:Get|Set)(?:Window|Class)Long)Ptr([AW]?)\b")


def _x86_alias(sig: str) -> str:
    """winuser.h `#define`s Get/SetWindowLongPtrW and Get/SetClassLongPtrW to the non-`Ptr`
    function on 32-bit, so i386 user32 exports no `_GetWindowLongPtrW@8`. A declaration copied
    from another crate loses that crate's `link_name`, and comctl32's i386 link failed on all
    four. The attribute line, indented for an extern block, or "" when none applies."""
    m = _LONG_PTR_ALIAS.search(sig)
    if m is None or re.search(
        r'target_arch\s*=\s*"x86"[^\]]*link_name|^\s*#\[link_name', sig, re.M
    ):
        return ""
    # The bare TCHAR spelling (`GetWindowLongPtr`, copied with only 64-bit link_names, as
    # mspaint's prelude got from shell32) is the W function in this tree's UNICODE modules.
    return f'    #[cfg_attr(target_arch = "x86", link_name = "{m.group(1)}{m.group(2) or "W"}")]\n'


#: <stdio.h>'s conforming `swprintf`/`vswprintf` (buffer, COUNT, format) are static inlines over
#: `_vsnwprintf`; msvcrt's EXPORTED names are the legacy (buffer, format) pair. A count-form
#: declaration bound to the export passes the count as the format pointer: wscript-rust's
#: OnScriptError crashed cscript on every script error, and recyclebin/msiexec had the same.
_CRT_COUNT_FORM = {"swprintf": "_snwprintf", "vswprintf": "_vsnwprintf"}


def _crt_inline_alias(sig: str) -> str:
    """The `link_name` a count-form `swprintf`/`vswprintf` declaration needs, or ""."""
    m = re.search(r"\bfn\s+(\w+)\s*\(([^)]*)\)", sig)
    if m is None or m.group(1) not in _CRT_COUNT_FORM or re.search(r"#\[link_name", sig):
        return ""
    fixed = [a for a in m.group(2).split(",") if a.strip() and a.strip() != "..."]
    if len(fixed) < 3 or (m.group(1) == "vswprintf" and len(fixed) < 4):
        return ""
    return f'    #[link_name = "{_CRT_COUNT_FORM[m.group(1)]}"]\n'


#: <math.h>'s float functions (sdk/include/crt/math.h, the `!defined(_CRTBLD)` block) are
#: `__CRT_INLINE` wrappers over the double ones on EVERY arch: `sinf(x)` is
#: `(float)sin((double)x)` and `hypotf` is `_hypotf`, `(float)_hypot(..)`. The C imports none
#: of them, and i386 msvcrt exports none of them (most are `-arch=!i386`), so an extern
#: declaration copied from a crate that IMPLEMENTS them (cnt-rust's cabi) links on 64-bit and
#: is an undefined symbol on i386 -- gdiplus: sinf, cosf, powf, fmodf, hypotf. Rendered as the
#: header's own inline instead, with the double callee declared inside the body so it cannot
#: collide with the crate's own declaration of it.
_CRT_MATH_INLINE: dict[str, tuple[str, int]] = {
    **{
        f"{n}f": (n, 1)
        for n in (
            "acos",
            "asin",
            "atan",
            "ceil",
            "cos",
            "cosh",
            "exp",
            "floor",
            "log",
            "log10",
            "sin",
            "sinh",
            "sqrt",
            "tan",
            "tanh",
        )
    },
    "atan2f": ("atan2", 2),
    "fmodf": ("fmod", 2),
    "powf": ("pow", 2),
    "hypotf": ("_hypot", 2),
    "_hypotf": ("_hypot", 2),
}


def _fn_name(text: str) -> str | None:
    m = re.search(r"\bfn\s+(\w+)", text)
    return m.group(1) if m else None


#: rtlfuncs.h:3222 `#define RtlUlongByteSwap(_x) _byteswap_ulong((_x))` (and the USHORT /
#: ULONGLONG pair): an intrinsic, never an import. dbghelp's copy came from the byteswap crate,
#: which IMPLEMENTS it, and was an undefined symbol at link on every arch.
_BYTESWAP_INLINE = {
    "RtlUshortByteSwap": "u16",
    "RtlUlongByteSwap": "u32",
    "RtlUlonglongByteSwap": "u64",
}


def crt_math_inline(name: str) -> str | None:
    """The Rust for a header inline the resolver must not declare extern: math.h's float
    wrappers (_CRT_MATH_INLINE) and rtlfuncs.h's byte swaps (_BYTESWAP_INLINE). None otherwise."""
    if name in _BYTESWAP_INLINE:
        t = _BYTESWAP_INLINE[name]
        return (
            f"#[inline(always)]\npub fn {name}(source: {t}) -> {t} {{\n    source.swap_bytes()\n}}"
        )
    if name not in _CRT_MATH_INLINE:
        return None
    callee, arity = _CRT_MATH_INLINE[name]
    params = ", ".join(f"{v}: f32" for v in "xy"[:arity])
    dparams = ", ".join(f"{v}: f64" for v in "xy"[:arity])
    args = ", ".join(f"{v} as f64" for v in "xy"[:arity])
    # extern "C", not the Rust ABI: the i686 cells build with `-sse,-sse2`, where rustc
    # refuses an f32 argument through the Rust ABI (it needs SSE); the C ABI passes it on the
    # x87 stack, as every translated REAL function already does.
    return (
        "#[inline(always)]\n"
        f'pub unsafe extern "C" fn {name}({params}) -> f32 {{\n'
        f'    unsafe extern "C" {{ fn {callee}({dparams}) -> f64; }}\n'
        f"    unsafe {{ {callee}({args}) as f32 }}\n"
        "}"
    )


def render(copied: dict[str, Item]) -> str:
    consts = [i for i in copied.values() if i.kind in ("const", "type")]
    fns: dict[str, list[Item]] = {}
    for i in copied.values():
        if i.kind in ("fn", "static"):
            fns.setdefault(_portable_abi(i.abi), []).append(i)
    # Each item is `gen:`-stamped, so a hand edit made inside the block is recognised and
    # moved out above it on the next run (`preserve_hand_edits`) instead of being
    # re-derived from the tree, which silently undid it.
    out = [BEGIN]
    for i in sorted(consts, key=lambda i: i.text):
        out.append(generated_items.stamp(f"pub {i.text}{_source(i)}"))
    header_inline = _CRT_MATH_INLINE.keys() | _BYTESWAP_INLINE.keys()
    inline = sorted(n for n, i in copied.items() if i.kind == "fn" and n in header_inline)
    for name in inline:
        out.append(generated_items.stamp(crt_math_inline(name) or ""))
    for abi, items in sorted(fns.items()):
        items = [i for i in items if not (i.kind == "fn" and _fn_name(i.text) in header_inline)]
        if not items:
            continue
        out.append(f"extern {abi} {{")
        for i in sorted(items, key=lambda i: i.text):
            text = (
                i.text
                if i.text.startswith(("fn", "static"))
                else re.sub(r"^.*?\bfn\b", "fn", i.text)
            )
            item = f"{_x86_alias(text)}{_crt_inline_alias(text)}    pub {text}{_source(i)}"
            out.append(_stamp_last_line(item))
        out.append("}")
    out.append(END)
    return "\n".join(out) + "\n"


def _source(i: Item) -> str:
    """The `// <path>` naming where a copy came from; none for an item with no path (an
    empty one rendered as a dangling `// ` that read back as part of the item)."""
    return f" // {i.path}" if i.path else ""


def _stamp_last_line(item: str) -> str:
    """Stamp an item whose first lines are attributes: the stamp digests the whole item
    but sits on its declaration line, where `existing_block` already strips comments."""
    head, nl, last = item.rpartition("\n")
    stamped = generated_items.stamp(last)
    digest = generated_items.digest(item)
    stamped = re.sub(r"// gen:[0-9a-f]{12}", f"// gen:{digest}", stamped)
    return f"{head}{nl}{stamped}"


_ITEM_NAME = re.compile(r"\b(?:const|type|fn|static(?:\s+mut)?)\s+([A-Za-z_]\w*)")


def split_block(body: str) -> dict[str, str]:
    """The block's items as {name: verbatim text}: a declaration line plus the attribute
    lines above it (`#[link_name]`), never the `extern "ABI" {` / `}` that wrap them."""
    out: dict[str, str] = {}
    pending: list[str] = []
    lines = body.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        s = line.strip()
        if s.startswith("#["):
            pending.append(line)
            continue
        if re.match(r'^extern "[^"]+" \{$', s) or s == "}":
            pending = []
            continue
        code = generated_items.unstamp(s).partition(" // ")[0]
        m = _ITEM_NAME.search(code)
        if m:
            item = [*pending, line]
            # A multi-line item (a consensus-copied `pub fn RtlUlongByteSwap(..) -> u32 {`
            # whose body follows) is ONE item through its closing brace. Split per line,
            # its header alone missed the whole-item stamp, was "hand-edited", and was moved
            # out of the block without its body (bluetoothapis: an unclosed delimiter).
            depth = code.count("{") - code.count("}")
            while depth > 0 and i < len(lines):
                nxt = lines[i]
                i += 1
                item.append(nxt)
                c = generated_items.unstamp(nxt.strip()).partition(" // ")[0]
                depth += c.count("{") - c.count("}")
            out[m.group(1)] = "\n".join(item)
        pending = []
    return out


def preserve_hand_edits(prelude: Path) -> list[str]:
    """Move hand-edited items out of the tree-consensus block before a run re-derives it.

    An unstamped item (written before stamps) is left in the block: with nothing to check
    it against, treating every legacy copy as a hand port would empty the block."""
    if not prelude.is_file():
        return []
    text = prelude.read_text()
    m = re.search(re.escape(BEGIN) + r"(.*?)" + re.escape(END), text, re.S)
    if not m:
        return []
    abis: dict[str, str] = {}
    abi = None
    for line in m.group(1).splitlines():
        ab = re.match(r'^extern ("[^"]+") \{$', line.strip())
        if ab:
            abi = ab.group(1)
        elif line.strip() == "}":
            abi = None
        elif abi is not None:
            n = _ITEM_NAME.search(line)
            if n:
                abis[n.group(1)] = abi
    before = set(split_block(m.group(1)))
    generated_items.preserve(
        prelude,
        BEGIN,
        END,
        split_block,
        {},
        outside=lambda n, t: f"extern {abis[n]} {{\n{t}\n}}" if n in abis else t,
    )
    after = existing_block(prelude)
    return sorted(before - set(after))


def write_block(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n?", text, re.S)
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


def existing_block(prelude: Path) -> dict[str, Item]:
    """Items a previous run copied, so a re-run keeps them (cargo no longer reports them)."""
    text = prelude.read_text()
    m = re.search(re.escape(BEGIN) + r"(.*?)" + re.escape(END), text, re.S)
    if not m:
        return {}
    out: dict[str, Item] = {}
    abi = None
    for line in m.group(1).splitlines():
        s = generated_items.unstamp(line).strip()
        ab = re.match(r'^extern ("[^"]+") \{$', s)
        if ab:
            abi = ab.group(1)
            continue
        if s == "}":
            abi = None
            continue
        body, _, src = s.partition(" // ")
        body = re.sub(r"^pub\s+", "", body)
        n = re.search(r"\b(?:const|type|fn|static(?:\s+mut)?)\s+([A-Za-z_]\w*)", body)
        if n:
            kind = "fn" if body.startswith("fn") else body.split()[0]
            out[n.group(1)] = Item(kind, body, abi, src)
    return out


# --------------------------------------------------------------------------------------
# constants the C headers define and no Rust in the tree does
# --------------------------------------------------------------------------------------

FACTS_BEGIN = (
    "// ==== port facts: constants evaluated by clang from the C headers "
    "(generated -- `rustconv port resolve`) ===="
)
FACTS_END = "// ==== end port facts ===="

_CONSTANT_NAME = re.compile(r"^_*[A-Z][A-Z0-9_]*$")
# Windows is LLP64: C `long` is 32-bit on every target we build.
_C_PRIMITIVE = {
    "int": "i32",
    "unsigned int": "u32",
    "long": "i32",
    "unsigned long": "u32",
    "long long": "i64",
    "unsigned long long": "u64",
    "short": "i16",
    "unsigned short": "u16",
    "char": "i8",
    "signed char": "i8",
    "unsigned char": "u8",
    "_Bool": "u8",
}


def looks_constant(name: str) -> bool:
    return bool(_CONSTANT_NAME.match(name))


def fact_rust_type(
    c_type: str | None, value: int, known_types: set[str], *, bare_int_unsigned: bool = False
) -> str:
    """The Rust spelling of a constant's C type: its typedef when the crate has it
    (`NTSTATUS`), else the LLP64 primitive, else (unprobed) the narrowest by value."""
    if c_type:
        sugar, _, canonical = c_type.partition("|")
        canonical = (canonical or sugar).removeprefix("const ").strip()
        if re.fullmatch(r"[A-Za-z_]\w*", sugar) and sugar in known_types:
            # A POINTER-typed constant (taskdialog.c's `TD_ERROR_ICON`, MAKEINTRESOURCEW(-2))
            # needs an int-to-pointer cast; the leading `*` tells render_facts so.
            return f"*{sugar}" if canonical.endswith("*") else sugar
        if bare_int_unsigned and sugar == "int" and value >= 0:
            # A bare `#define X 4` is an `int` to clang, and bindgen -- hence every island
            # and -sys constant these bodies mix it with -- spells the same macro `u32`.
            # Following the C type put atapi at 190 `u32 & i32` errors against flag fields;
            # an explicitly typed or negative constant still keeps its C type. Kernel crates
            # only (the caller decides): setuplib's banked fixes were made against `i32`.
            return "u32"
        if canonical in _C_PRIMITIVE:
            return _C_PRIMITIVE[canonical]
    if value < 0:
        return "i32" if value >= -(2**31) else "i64"
    return "u32" if value < 2**32 else "u64"


_UNSIGNED_BITS = {"u8": 8, "u16": 16, "u32": 32, "u64": 64}


def render_facts(facts: dict[str, tuple[str, int | str, str]]) -> str:
    """name -> (rust type, value, source TU)."""
    out = [FACTS_BEGIN]
    for name, (ty, value, src) in sorted(facts.items()):
        literal = str(value)
        if ty in ("f32", "f64"):
            out.append(f"pub const {name}: {ty} = {literal}; // clang, {src}")
            continue
        assert isinstance(value, int)  # only a floating fact carries its literal text
        if ty.startswith("*"):
            ty = ty[1:]
            literal = f"0x{value & 0xFFFFFFFFFFFFFFFF:X}usize as {ty}"
        elif ty in ("i32", "NTSTATUS", "LONG", "HRESULT") and (value < 0 or value >= 2**31):
            # Negative, or a bit-31 value clang read UNSIGNED: wine-11.23's d3dwine got
            # `NTSTATUS = 0xC000000D` (a TU whose STATUS_INVALID_PARAMETER has no
            # `(NTSTATUS)` cast), which is out of range for i32 and denies the crate.
            literal = f"0x{value & 0xFFFFFFFF:08X}_u32 as {ty}"
        elif value < 0 and ty in _UNSIGNED_BITS:
            # clang's evaluator answers in a signed 64-bit: calc's `_UI64_MAX`
            # (0xffffffffffffffffui64) came back -1, and `u64 = -1` does not compile.
            literal = f"0x{value & ((1 << _UNSIGNED_BITS[ty]) - 1):X}"
        elif value >= 10:
            literal = f"0x{value:X}"
        out.append(f"pub const {name}: {ty} = {literal}; // clang, {src}")
    out.append(FACTS_END)
    return "\n".join(out) + "\n"


def existing_facts(prelude: Path) -> dict[str, tuple[str, int | str, str]]:
    text = prelude.read_text()
    m = re.search(re.escape(FACTS_BEGIN) + r"(.*?)" + re.escape(FACTS_END), text, re.S)
    if not m:
        return {}
    out: dict = {}
    for line in m.group(1).splitlines():
        fl = re.match(r"^pub const (\w+): (f32|f64) = ([-+0-9.eE]+); // clang, (\S+)", line.strip())
        if fl:
            out[fl.group(1)] = (fl.group(2), fl.group(3), fl.group(4))
            continue
        f = re.match(
            r"^pub const (\w+): (\w+) = (0x[0-9A-F]+)?(?:_u32 as \w+|usize as \w+)?(-?\d+)?;"
            r" // clang, (\S+)",
            line.strip(),
        )
        if not f:
            continue
        name, ty, hexv, decv, src = f.groups()
        value = int(hexv, 16) if hexv else int(decv)
        if hexv and line.find("_u32 as") > 0 and value >= 2**31:
            value -= 2**32
        out[name] = (f"*{ty}" if "usize as" in line else ty, value, src)
    return out


def write_facts(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(re.escape(FACTS_BEGIN) + r".*?" + re.escape(FACTS_END) + r"\n?", text, re.S)
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


LOCAL_TYPES_BEGIN = (
    "// ==== port local types: types the module's .c files define, laid out by c2rust "
    "(generated -- `rustconv port resolve`) ===="
)
LOCAL_TYPES_END = "// ==== end port local types ===="


def existing_local_types(prelude: Path) -> set[str]:
    text = prelude.read_text()
    m = re.search(re.escape(LOCAL_TYPES_BEGIN) + r"(.*?)" + re.escape(LOCAL_TYPES_END), text, re.S)
    if not m:
        return set()
    # Indented too: an arch-dependent type (jscript's JScript) is written inside a
    # cfg(target_arch) module, and reading only column 0 made the next resolve forget it.
    return set(re.findall(r"(?m)^\s*pub (?:struct|union|type) (\w+)", m.group(1)))


def write_local_types(prelude: Path, items: dict[str, tuple[str, str]]) -> bool:
    """name -> (rust text, source TU)."""
    from .crate_repair import _BINDGEN_KEYWORDS

    out = [LOCAL_TYPES_BEGIN]
    for name, (text, src) in sorted(items.items()):
        out.append(f"// {name}: c2rust, {src}")
        # c2rust escapes a keyword-named C field as `type_0`, bindgen and crate-repair as
        # `type_`: reg.exe's `data_type` came out `type_0` while its body read `.type_`.
        text = re.sub(
            r"(\bpub\s+)(\w+)_0(\s*:)",
            lambda m: (
                m.group(1) + m.group(2) + "_" + m.group(3)
                if m.group(2) in _BINDGEN_KEYWORDS
                else m.group(0)
            ),
            text,
        )
        out.append(variadic_shim.lower_va_list_types(text)[0])
    out.append(LOCAL_TYPES_END)
    block = "\n".join(out) + "\n"
    text = prelude.read_text()
    m = re.search(
        re.escape(LOCAL_TYPES_BEGIN) + r".*?" + re.escape(LOCAL_TYPES_END) + r"\n?", text, re.S
    )
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


EXTERNS_BEGIN = (
    "// ==== port externs: C functions declared outside the island -- c2rust signature, "
    "clang calling convention (generated -- `rustconv port resolve`) ===="
)
EXTERNS_END = "// ==== end port externs ===="


def existing_externs(prelude: Path) -> set[str]:
    text = prelude.read_text()
    m = re.search(re.escape(EXTERNS_BEGIN) + r"(.*?)" + re.escape(EXTERNS_END), text, re.S)
    if not m:
        return set()
    # Both kinds, or a re-run drops the aliases its own first pass wrote.
    return set(re.findall(r"\bpub fn (\w+)\(", m.group(1))) | set(
        re.findall(r"\bpub use \S+ as (\w+);", m.group(1))
    )


def render_externs(sigs: dict[str, tuple[str, str, str]]) -> str:
    """name -> (abi, `fn ...;` signature, source TU); grouped by ABI. Aliases are `pub use`."""
    out = [EXTERNS_BEGIN]
    by_abi: dict[str, list[tuple[str, str, str]]] = {}
    for name, (abi, sig, src) in sorted(sigs.items()):
        if abi == "C" and _LONG_PTR_ALIAS.search(sig):
            # Get/SetWindowLongPtrW and Get/SetClassLongPtrW are WINAPI. On i386 they are
            # MACROS, so clang reports no calling convention for them and the default was "C":
            # sol and spider then imported `GetWindowLongW` -- stdcall -- as cdecl.
            abi = "system"
        by_abi.setdefault(abi, []).append((name, sig, src))
    for abi, items in sorted(by_abi.items()):
        if abi == "use":
            out += [f"{sig} // {src}" for _, sig, src in items]
            continue
        out.append(f'extern "{abi}" {{')
        for _, sig, src in items:
            # c2rust's text is already indented for an extern block (params at 8).
            out.append(f"{_x86_alias(sig)}    pub {sig} // {src}")
        out.append("}")
    out.append(EXTERNS_END)
    return "\n".join(out) + "\n"


def write_externs(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(re.escape(EXTERNS_BEGIN) + r".*?" + re.escape(EXTERNS_END) + r"\n?", text, re.S)
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


def hand_written_names(prelude: Path) -> set[str]:
    """Names the prelude defines OUTSIDE its generated `// ==== ... ====` blocks."""
    if not prelude.is_file():
        return set()
    from .profile_derive import prelude_provided_names

    text = re.sub(
        r"^// ==== (?!end)[^\n]*\n.*?^// ==== end [^\n]*\n?",
        "",
        prelude.read_text(),
        flags=re.S | re.M,
    )
    names: set[str] = set(re.findall(r"^\s*(?:pub\s+)?(?:unsafe\s+)?fn\s+(\w+)", text, re.M))
    names |= set(re.findall(r"macro_rules!\s+(\w+)", text))
    return names | prelude_provided_names(None, text)
