#!/usr/bin/env python3
"""Census of the rustc warnings a build emitted, sorted by whether they can be a BUG.

Most of the workspace's warnings are translation noise -- dead helpers, FFI names that
are not snake_case, unused imports -- and a raw count buries the few that are not. This
tool reads the warnings out of `vibeos-cli build` logs (`/tmp/vibeos-cli/<ts>-build-<arch>/
full.log`) and sorts every one into a RISK tier, so the work starts at the top:

  UB      the program as written is undefined or miscompiles (`invalid_value` on a struct
          left uninitialized, `deref_nullptr`, a self-recursive body, an FFI type with no
          stable layout).
  LOGIC   the code does something its author plainly did not intend: a statement with no
          effect (`STATUS;` where `STATUS()` was meant), a comparison that is always true or
          discarded (`FAILED(hr);` with its `if` lost), a pointer null-check that can never
          fire, an extern redeclared with a different signature.
  NOISE   style and dead code. Real cleanup, no behaviour.

A lint this file has not classified is reported as UNCLASSIFIED, never folded into NOISE:
a new rustc lint arrives unranked, and defaulting it to "harmless" is how a real one
would hide.

WHAT A LOG CAN AND CANNOT TELL YOU. A warm build recompiles only what changed, so its log
carries warnings for those crates alone -- cargo replays a fresh unit's cached diagnostics
only when cargo is invoked for it, and ninja does not invoke it. The census therefore
reports which crates it SAW; a crate missing from the log is missing coverage, not a
clean crate. Even a `--clean` build's log is not complete: msvcrt-crt-rust's 355 warnings
were absent from one clean log and present in the next, for the same content.

SO PASS A BUILD DIR INSTEAD (`build-<arch>`). Cargo keeps every unit's diagnostics, as
rustc's JSON, in `<target>/.fingerprint/<crate>-<hash>/output-lib-*` -- the file it replays
when the unit is fresh -- and the lint name is in each one, so nothing is inferred. A unit
counts only if no source in its dep-info (`deps/<crate>-<hash>.d`) is newer than the
unit's `invoked.timestamp`, which is cargo's own freshness rule. A crate whose every unit
is stale was edited since that build and is refused (exit 3; `--allow-stale` reports the
rest and names it). A fresh unit with no output file compiled clean.

Bodies a cell builds privately compile in `sdk/lib/rust/target/body-storage-v1-<arch>-*`,
not build-<arch>, and are read from there too. A body the ARTIFACT STORE served never ran
cargo in this lane at all: its fingerprint is whatever the last private compile left.
Each store action publishes `diagnostics.jsonl` beside its archive (cargo's replay files
for every unit the worker built), and `--recheck-store-hits` reads those: the same rustc
messages rust_ub_deny reads. An action published before the store kept diagnostics is an
error; `--cargo-recheck` re-derives those with `cargo check` using the action's exact argv
and RUSTFLAGS (see "crates the artifact store served").

WHY THE LINT NAME IS INFERRED. rustc attaches the `#[warn(lint)]` note to the FIRST
occurrence of each lint per crate only, so most blocks carry no name. The name is
recovered from the message: every annotated block teaches its message TEMPLATE (backticked
spans and numbers blanked), and an un-annotated block takes the lint its template was
taught. A template no annotated block taught is UNATTRIBUTED and reported as such.
"""

from __future__ import annotations

import argparse
import functools
import json
import os
import posixpath
import re
import subprocess
import sys
from collections import defaultdict
from dataclasses import dataclass, field
from pathlib import Path

UB = {
    "invalid_value",
    "deref_nullptr",
    "unconditional_recursion",
    "invalid_reference_casting",
    "dangling_pointers_from_temporaries",
    "dangling_pointers_from_locals",
    "improper_ctypes",
    "improper_ctypes_definitions",
    "static_mut_refs",
    "invalid_null_arguments",
    "ptr_to_integer_transmute_in_consts",
    "integer_to_ptr_transmutes",
    "invalid_from_utf8",
    "uninhabited_static",
    "undefined_naked_function_abi",
}
LOGIC = {
    # `transmute(f as usize)` into a callback slot (ObjectTypeInitializer.DeleteProcedure,
    # 2026-11-22 sample: 159 sites, nearly all this shape). The usize round trip means
    # rustc never compares `f`'s signature or ABI with the slot's type: an ABI smell,
    # not style.
    "function_casts_as_integer",
    "path_statements",
    "shadowed_label",  # no lint name from rustc; see _UNNAMED
    # A sub-register operand formatted as the full register: classpnp's `lock cmpxchg
    # [m], {src}` with an i32 became an 8-byte compare-and-store into a 4-byte LONG on
    # amd64 (2026-11-29). Memory corruption, but kept out of UB: the UB set is what the
    # rust_ub_deny ratchet keys on.
    "asm_sub_register",
    # `extern "stdcall"`/"fastcall" compiled for a target without that ABI: a future
    # hard error today, and "fastcall" off x86 silently means something else.
    "unsupported_calling_conventions",
    "unused_comparisons",
    "unused_must_use",
    "useless_ptr_null_checks",
    "unreachable_code",
    "unreachable_patterns",
    "clashing_extern_declarations",
    # A cfg rustc has never heard of is always false, so the gated branch silently never
    # compiles: cdfs's `cfg!(not(reactos))` (a feature spelled as a cfg) shipped the
    # non-ReactOS answer, and desk's `feature = "unicode"` ran the ANSI branch in a UNICODE
    # module (2026-10-17). An intentionally-off gate is declared in the crate's Cargo.toml.
    "unexpected_cfgs",
    "unpredictable_function_pointer_comparisons",
    "ambiguous_wide_pointer_comparisons",
    "overflowing_literals",
    "unused_assignments",
    "dropping_references",
    "dropping_copy_types",
    "forgetting_references",
    "forgetting_copy_types",
    "invalid_nan_comparisons",
    "let_underscore_drop",
    "while_true",
    "irrefutable_let_patterns",
    "bindings_with_variant_name",
    "no_mangle_generic_items",
    "overlapping_range_endpoints",
    "non_contiguous_range_endpoints",
    "unused_results",
    "arithmetic_overflow",
    "unconditional_panic",
}
NOISE = {
    "dead_code",
    "unused_imports",
    "unused_variables",
    "unused_mut",
    "unused_labels",
    "unused_macros",
    "unused_doc_comments",
    "unused_unsafe",
    "unused_parens",
    "unused_braces",
    "unused_attributes",
    "unused_features",
    "unused_allocation",
    "unused_macro_rules",
    "non_snake_case",
    "non_camel_case_types",
    "non_upper_case_globals",
    "bad_asm_style",
    "unnecessary_transmutes",
    "private_interfaces",
    "private_bounds",
    "hidden_glob_reexports",
    "ambiguous_glob_reexports",
    "special_module_name",
    "redundant_semicolons",
    "ellipsis_inclusive_range_patterns",
    "deprecated",
    "unstable_name_collisions",
    "non_local_definitions",
    "renamed_and_removed_lints",
    "unknown_lints",
    "stable_features",
    "unused_qualifications",
    "repr_transparent_external_private_fields",
    "missing_abi",
    "uncommon_codepoints",
    "confusable_idents",
    "mixed_script_confusables",
}
TIERS = ("UB", "LOGIC", "NOISE", "UNCLASSIFIED")


def tier_of(lint: str) -> str:
    if lint in UB:
        return "UB"
    if lint in LOGIC:
        return "LOGIC"
    if lint in NOISE:
        return "NOISE"
    return "UNCLASSIFIED"


_HEAD = re.compile(r"^warning: (?P<msg>.+)$")
_SUMMARY = re.compile(
    r"^warning: `(?P<crate>[^`]+)` \((?P<kind>[^)]+)\) generated (?P<n>\d+) warnings?"
)
_LOC = re.compile(r"^\s*--> (?P<path>[^:\s]+):(?P<line>\d+):(?P<col>\d+)")
_NOTE = re.compile(r"#\[warn\((?P<lint>[a-z0-9_]+)\)\]")
_BACKTICK = re.compile(r"`[^`]*`")
_NUM = re.compile(r"\b\d+\b")


_LIST = re.compile(r"`_`(?:(?:, | and |, and | or |, or )`_`)+")
_PLURAL = re.compile(
    r"\b(import|variant|field|function|method|constant|associated item|macro|label)s\b"
)


def template(msg: str) -> str:
    """The message with its specifics blanked: `unused imports: `A`, `B`, and `C`` and
    `unused import: `D`` are one shape, so a list collapses and a plural folds."""
    t = _NUM.sub("N", _BACKTICK.sub("`_`", msg))
    return _PLURAL.sub(r"\1", _LIST.sub("`_`", t)).strip()


# Messages whose first occurrence in a log may carry no note at all (the note went to an
# earlier invocation of the same crate, or the shape varies by pluralization in a way no
# template catches). Consulted ONLY when no annotated block taught the template -- a
# taught template always wins, so this cannot override what rustc itself said.
_FALLBACK = [
    (re.compile(r"^unused imports?: "), "unused_imports"),
    (re.compile(r" is never read$"), "unused_assignments"),
    (re.compile(r"should have an upper camel case name$"), "non_camel_case_types"),
    (re.compile(r"should have a snake case name$"), "non_snake_case"),
    (re.compile(r"should have an upper case name$"), "non_upper_case_globals"),
    (re.compile(r" (is|are) never (used|constructed|read)"), "dead_code"),
    (re.compile(r"^unnecessary parentheses"), "unused_parens"),
    (re.compile(r"^unnecessary braces"), "unused_braces"),
    (re.compile(r"^unused variables?: "), "unused_variables"),
    (re.compile(r"^variable does not need to be mutable$"), "unused_mut"),
    (re.compile(r"^unnecessary `unsafe` block$"), "unused_unsafe"),
    (re.compile(r"^unused label$"), "unused_labels"),
    (re.compile(r"^unnecessary transmute$"), "unnecessary_transmutes"),
]


@dataclass
class Site:
    path: str
    line: int
    col: int
    msg: str
    lint: str | None
    snippet: str = ""
    arches: set[str] = field(default_factory=set)

    @property
    def crate(self) -> str:
        return self.path.split("/", 1)[0]

    def key(self) -> tuple:
        return (self.path, self.line, self.col, template(self.msg))


def parse_log(text: str) -> tuple[list[Site], dict[str, int]]:
    """(warning sites in order, {crate: warnings rustc says it generated})."""
    sites: list[Site] = []
    claimed: dict[str, int] = {}
    cur: Site | None = None
    want_snippet = False
    for raw in text.splitlines():
        line = raw.rstrip()
        m = _SUMMARY.match(line)
        if m:
            cur = None
            # The same crate is reported once per cargo invocation that builds it; keep
            # the largest claim rather than summing repeats of one crate.
            claimed[m["crate"]] = max(claimed.get(m["crate"], 0), int(m["n"]))
            continue
        m = _HEAD.match(line)
        if m:
            cur = Site("", 0, 0, m["msg"], None)
            want_snippet = False
            continue
        if line.startswith("error"):
            cur = None
            continue
        if cur is None:
            continue
        if not cur.path:
            m = _LOC.match(line)
            if m:
                cur.path, cur.line, cur.col = m["path"], int(m["line"]), int(m["col"])
                sites.append(cur)
                want_snippet = True
            continue
        if want_snippet:
            sm = re.match(rf"^\s*{cur.line}\s+\|\s?(.*)$", line)
            if sm:
                cur.snippet = sm.group(1).strip()[:160]
                want_snippet = False
        if cur.lint is None:
            m = _NOTE.search(line)
            if m:
                cur.lint = m["lint"]
    return sites, claimed


def attribute(sites: list[Site]) -> None:
    """Fill each un-annotated site's lint from the template an annotated one taught.

    A template taught two DIFFERENT lints is ambiguous and teaches nothing: guessing
    between them would be a confident wrong answer."""
    taught: dict[str, set[str]] = defaultdict(set)
    for s in sites:
        if s.lint:
            taught[template(s.msg)].add(s.lint)
    for s in sites:
        if s.lint is None:
            lints = taught.get(template(s.msg), set())
            if len(lints) == 1:
                s.lint = next(iter(lints))
            elif not lints:
                s.lint = next((lint for rx, lint in _FALLBACK if rx.search(s.msg)), None)


def merge(per_arch: dict[str, list[Site]]) -> list[Site]:
    out: dict[tuple, Site] = {}
    for arch, sites in per_arch.items():
        for s in sites:
            k = s.key()
            if k not in out:
                out[k] = Site(s.path, s.line, s.col, s.msg, s.lint, s.snippet)
            elif out[k].lint is None and s.lint:
                out[k].lint = s.lint
            out[k].arches.add(arch)
    return sorted(out.values(), key=lambda s: (s.path, s.line, s.col))


# Builds run at this canonical path (tools/canon-run.sh), so dep-info names it.
CANON = "/tmp/vibeos/"
_FP_HASH = re.compile(r"^(?P<crate>.+)-(?P<hash>[0-9a-f]{16})$")


def _dep_paths(dfile: Path) -> list[str]:
    """The prerequisites of a make-style dep-info file's first rule."""
    first = dfile.read_text(errors="replace").split("\n", 1)[0]
    _, _, deps = first.partition(": ")
    return [d.replace("\\ ", " ") for d in re.split(r"(?<!\\) ", deps.strip()) if d]


_NAME_RE = re.compile(r'(?m)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"')


@functools.lru_cache(maxsize=4)
def _package_dirs(repo: Path) -> dict[str, Path]:
    """{package name: its manifest dir} for every tracked Cargo.toml. Dep-info paths are
    relative to the directory cargo ran in, which for a crate built on its own (the i386
    `spec-stubs-core`, under tools/) is the crate itself, not the sdk/lib/rust workspace."""
    try:
        out = subprocess.run(
            ["git", "-C", str(repo), "ls-files", "-z", "*Cargo.toml"],
            capture_output=True,
            check=True,
        ).stdout.decode()
    except (OSError, subprocess.CalledProcessError):
        return {}
    dirs = {}
    for rel in filter(None, out.split("\0")):
        try:
            m = _NAME_RE.search((repo / rel).read_text(errors="replace"))
        except OSError:
            continue
        if m:
            dirs.setdefault(m.group(1), (repo / rel).parent)
    return dirs


def _resolve(dep: str, repo: Path, crate: str = "") -> Path | None:
    if dep.startswith(CANON):
        return repo / dep[len(CANON) :]
    if os.path.isabs(dep):
        return Path(dep)
    own = _package_dirs(repo).get(crate)
    for base in (own, repo / "sdk" / "lib" / "rust", repo):
        if base is not None and (base / dep).exists():
            return base / dep
    return None


@dataclass
class Unit:
    crate: str
    fpdir: Path
    stale: str = ""  # why it cannot be trusted; empty when fresh
    sites: list[Site] = field(default_factory=list)


def dep_info(fpdir: Path) -> Path:
    """A fingerprint dir's `deps/<lib>-<hash>.d`. It is named after the LIB target, which a
    `[lib] name =` can rename (atlclasses-rust builds `atl_rust`); the fingerprint records it
    as `lib-<name>`."""
    m = _FP_HASH.match(fpdir.name)
    assert m, fpdir
    libs = [f.name[4:] for f in fpdir.glob("lib-*") if not f.name.endswith(".json")]
    stem = libs[0] if len(libs) == 1 else m["crate"].replace("-", "_")
    return fpdir.parent.parent / "deps" / f"{stem}-{m['hash']}.d"


def unit_staleness(fpdir: Path, repo: Path) -> str:
    stamp = fpdir / "invoked.timestamp"
    m = _FP_HASH.match(fpdir.name)
    if not stamp.is_file() or not m:
        return "no invoked.timestamp"
    dfile = dep_info(fpdir)
    if not dfile.is_file():
        return f"no dep-info {dfile.name}"
    built = stamp.stat().st_mtime
    # The manifest is not in the dep-info, yet a `[features]` or `[lints]` change alters the
    # diagnostics: conutils' newly declared `USE_CRT` read as fresh, still warning, because no
    # consumer was rebuilt (2026-10-17).
    manifest = _package_dirs(repo).get(m["crate"])
    if manifest is not None:
        toml = manifest / "Cargo.toml"
        if toml.is_file() and toml.stat().st_mtime > built:
            return f"{toml.relative_to(repo).as_posix()} changed since the build"
    for dep in _dep_paths(dfile):
        src = _resolve(dep, repo, m["crate"])
        if src is None or not src.exists():
            return f"source gone: {dep}"
        if src.stat().st_mtime > built:
            return f"{dep} changed since the build"
    return ""


# rustc warnings that carry no lint name, given one so they can be ranked. A shadowed
# label is a C `goto` whose target a translation re-opened as an inner labelled block:
# imm32's `break 'FINALIZE` left only the inner block and fell through to a second
# WM_IME_REPORT send (2026-11-29).
_UNNAMED = (("shadowed_label", re.compile(r"^label name `[^`]+` shadows a label name")),)


def _unnamed_lint(message: str) -> str | None:
    return next((name for name, rx in _UNNAMED if rx.match(message)), None)


def _site_of(diag: dict) -> Site | None:
    if diag.get("level") != "warning":
        return None
    span = next((sp for sp in diag.get("spans", []) if sp.get("is_primary")), None)
    if span is None:  # "N warnings emitted" and friends
        return None
    path = span["file_name"]
    if path.startswith(CANON):
        path = path[len(CANON) :]
    # One spelling per file (menuband reaches shell32's island through `../../`).
    path = posixpath.normpath(path.removeprefix("sdk/lib/rust/"))
    text = span.get("text") or [{}]
    code = diag.get("code") or {}
    return Site(
        path,
        span["line_start"],
        span["column_start"],
        diag["message"],
        code.get("code") or _unnamed_lint(diag["message"]),
        (text[0].get("text") or "").strip()[:160],
    )


def read_build_dir(build_dir: Path, repo: Path) -> list[Unit]:
    """Every library unit cargo built under `build_dir`, with its cached warnings."""
    units = []
    for root, dirs, _ in os.walk(build_dir):
        if ".fingerprint" not in dirs:
            continue
        dirs.remove(".fingerprint")
        for fp in sorted((Path(root) / ".fingerprint").iterdir()):
            m = _FP_HASH.match(fp.name)
            if not m or not any(fp.glob("lib-*.json")):
                continue  # build scripts and run-custom-build units
            u = Unit(m["crate"], fp, unit_staleness(fp, repo))
            for out in fp.glob("output-lib-*"):
                for line in out.read_text(errors="replace").splitlines():
                    try:
                        site = _site_of(json.loads(line))
                    except (json.JSONDecodeError, KeyError):
                        continue
                    if site:
                        u.sites.append(site)
            units.append(u)
    return units


def coverage(units: list[Unit]) -> tuple[set[str], dict[str, str]]:
    """(crates with a fresh unit, {crate: why stale} for crates with none)."""
    fresh = {u.crate for u in units if not u.stale}
    stale: dict[str, str] = {}

    # Old-hash units of a crate linger beside the current one; name the newest one's reason.
    def built(u: Unit) -> float:
        stamp = u.fpdir / "invoked.timestamp"
        return stamp.stat().st_mtime if stamp.is_file() else 0.0

    for u in sorted(units, key=built):
        if u.stale and u.crate not in fresh:
            stale[u.crate] = u.stale
    return fresh, stale


# --- crates the artifact store served ---------------------------------------------------
#
# A body the immutable artifact store already holds is linked from its archive, and cargo
# never runs for it in the lane. Its fingerprint keeps whatever the last private compile
# left, which the staleness rule above then (correctly) refuses. The store keeps only
# `body.a`, never rustc's diagnostics, so the census re-derives them itself:
# `--recheck-store-hits` runs `cargo check` with the EXACT argv and RUSTFLAGS the store's
# action recorded for this lane's build, into sdk/lib/rust/target/census-check-<arch>. That
# dir is deliberately in NEITHER build-<arch> nor cargo_unit_dirs.json: rust_ub_deny judges
# what the build compiled, and a gate whose verdict changed with whether someone had run
# the census would not be a gate.
# It refuses rather than guesses: an unreadable ref or action is a hard error, never a
# fallback to default features. A check misses the few lints rustc emits only during
# codegen, so the coverage line says which crates were checked rather than built.

TRIPLE_ARCH = {
    "i686-pc-windows-gnu": "i386",
    "x86_64-pc-windows-gnu": "amd64",
    "aarch64-pc-windows-gnullvm": "arm64",
}


LIB_KINDS = {"lib", "rlib", "staticlib", "cdylib", "dylib"}


class StoreError(Exception):
    """A store ref or action the recheck needs could not be read. Never degraded."""


def store_root() -> Path:
    # Same default as tests/qemu/cli/provenance.py and vibeos-build's cargo_orchestrate.
    env = os.environ.get("VIBEOS_ARTIFACT_STORE_ROOT")
    return Path(env) if env else Path.home() / "vibeos-artifact-store"


def lane_actions(store: Path, lane: Path) -> dict[tuple[str, str], set[str]]:
    """{(arch, body): {action key}} for the refs this lane's builds recorded. A ref is
    keyed by its consumer (cell OUT_DIR, body, features), and is rewritten each time that
    consumer is served, so every live ref names what the lane's latest build linked."""
    refs = store / "v1" / "refs"
    if not refs.is_dir():
        raise StoreError(f"no artifact store refs at {refs}")
    lane_s = str(lane.resolve())
    out: dict[tuple[str, str], set[str]] = defaultdict(set)
    for f in refs.glob("*.json"):
        try:
            ref = json.loads(f.read_text())
        except (OSError, json.JSONDecodeError) as e:
            raise StoreError(f"unreadable store ref {f}: {e}") from e
        if ref.get("lane") != lane_s:
            continue
        fields = str(ref.get("consumer", "")).split("|")
        key = ref.get("action_key")
        if len(fields) < 3 or not key:
            raise StoreError(f"malformed store ref {f}: {ref!r}")
        # The arch is the consuming cell's (`target/cell-link-v1-<arch>-N/`). Its triple
        # is no use: a kernel cell links on `i686-kernel` while the store built the body
        # on the builtin `i686-pc-windows-gnu`.
        m = re.search(r"/cell-link-v1-(i386|amd64|arm64)-\d+/", fields[1])
        if m is None:
            raise StoreError(f"store ref {f} names no cell-link arch dir: {fields[1]}")
        arch = m.group(1)
        out[(arch, fields[2])].add(key)
    return out


def check_command(action: dict, manifest: Path) -> tuple[list[str], str]:
    """The action's recorded `cargo build` argv as a `cargo check` emitting rustc JSON,
    and its recorded RUSTFLAGS. Only the verb, the manifest path (the worker's canonical
    mount), the output format and the worker's `-vv --jobs 1` change; package, target,
    profile, features and default-features are the action's own."""
    try:
        argv = list(action["descriptor"]["context"]["effective_config"]["argv"])
        flags = action["configuration"]["environment"]["RUSTFLAGS"]
    except (KeyError, TypeError) as e:
        raise StoreError(f"action {action.get('action_key')} has no argv/RUSTFLAGS: {e}") from e
    if len(argv) < 2 or not argv[0].endswith("cargo") or argv[1] != "build":
        raise StoreError(f"action {action.get('action_key')} is not a cargo build: {argv}")
    out = ["cargo", "check"]
    rest = iter(argv[2:])
    for a in rest:
        if a == "--manifest-path":
            next(rest, None)
            out += ["--manifest-path", str(manifest)]
        elif a == "--jobs":
            next(rest, None)
        elif a == "-vv":
            continue
        else:
            out.append(a)
    if "--manifest-path" not in out:
        raise StoreError(f"action {action.get('action_key')} argv has no --manifest-path")
    return [*out, "--message-format=json"], flags


def _pkg_name(package_id: str) -> str:
    # "path+file:///…/acpi-rust#0.1.0" or "…#acpi-rust@0.1.0"
    tail = package_id.rsplit("#", 1)[-1]
    if "@" in tail:
        return tail.split("@", 1)[0]
    return package_id.rsplit("#", 1)[0].rstrip("/").rsplit("/", 1)[-1]


def recheck(
    build_dir: Path, repo: Path, arch: str, covered: set[str], store: Path
) -> tuple[dict[str, list[Site]], int]:
    """({crate: sites} for every workspace crate the lane's store actions compile that
    `covered` (the crates with a fresh local unit) does not already account for, actions
    run).

    EVERY store-served body of `arch` is re-derived, not only crates with a stale local
    unit: a body the store served from a cold build has no local unit at all, so a
    stale-only selection skipped it silently -- amd64/arm64 ntoskrnl-rust (inside the
    store-served `kernel-rust` body) was never counted. Its dependencies count too: the
    check compiles them, and they were built nowhere else."""
    actions = lane_actions(store, repo)
    keys = sorted({k for (a, _body), ks in actions.items() if a == arch for k in ks})
    target_dir = repo / "sdk" / "lib" / "rust" / "target" / f"census-check-{arch}"
    manifest = repo / "sdk" / "lib" / "rust" / "Cargo.toml"
    found: dict[str, list[Site]] = defaultdict(list)
    compiled: set[str] = set()
    for key in keys:
        path = store / "v1" / "actions" / f"{key}.json"
        try:
            action = json.loads(path.read_text())
        except (OSError, json.JSONDecodeError) as e:
            raise StoreError(f"unreadable store action {path}: {e}") from e
        argv, flags = check_command(action, manifest)
        env = dict(
            os.environ, RUSTFLAGS=flags, CARGO_TARGET_DIR=str(target_dir), CARGO_INCREMENTAL="0"
        )
        env.pop("CARGO_ENCODED_RUSTFLAGS", None)
        # cwd = the build dir: inside the worktree (its rust-toolchain.toml pins rustc) but
        # outside sdk/lib/rust, whose .cargo/config.toml the store's worker never read.
        cp = subprocess.run(argv, cwd=build_dir, env=env, capture_output=True, text=True)
        if cp.returncode != 0:
            tail = "\n".join(cp.stderr.splitlines()[-15:])
            raise StoreError(
                f"cargo check for store action {key} failed (rc={cp.returncode}):\n{tail}"
            )
        c_found, c_compiled = parse_check_output(cp.stdout, None)
        c_compiled -= covered
        compiled |= c_compiled
        for crate, sites in c_found.items():
            found[crate].extend(sites)
    # Only a crate cargo reported compiling counts as covered; the same site from two
    # feature configurations of one body is one site (merge() dedupes per arch anyway).
    return {c: found.get(c, []) for c in compiled}, len(keys)


UNIT_HASH = re.compile(r"^(?P<crate>.+)-[0-9a-f]{16}$")
PACKAGE_NAME = re.compile(r'^\s*name\s*=\s*"([^"]+)"', re.M)


def workspace_packages(repo: Path) -> set[str]:
    """Every path package's NAME under sdk/lib/rust, from each tracked Cargo.toml's
    `[package]` table. A diagnostics unit carries no package_id, so this stands in for the
    cargo recheck's `path+file` filter. It reads names, not directories: 3 of 1333 packages
    live where their dir name differs (delayimp-rust/hooks/failure is
    delayimp-failure-hook), and a dir test would drop them."""
    cp = subprocess.run(
        ["git", "-C", str(repo), "ls-files", "-z", "--", "sdk/lib/rust/*Cargo.toml"],
        capture_output=True,
        check=False,
    )
    if cp.returncode != 0:
        raise StoreError(f"cannot list workspace manifests: {cp.stderr.decode(errors='replace')}")
    names: set[str] = set()
    for rel in filter(None, cp.stdout.decode().split("\0")):
        try:
            text = (repo / rel).read_text(errors="replace")
        except OSError:
            continue  # a deleted-but-tracked manifest names no package
        _, sep, table = text.partition("[package]")
        if sep:
            table = table.split("\n[", 1)[0]  # the [package] table only
            m = PACKAGE_NAME.search(table)
            if m:
                names.add(m.group(1))
    return names


def store_diagnostics(
    repo: Path, arch: str, covered: set[str], store: Path
) -> tuple[dict[str, list[Site]], int]:
    """({crate: sites} for every workspace crate the lane's store actions built that
    `covered` (the crates with a fresh local unit) does not already account for, actions
    read), from the `diagnostics.jsonl` each store action publishes beside its archive:
    cargo's replay cache of every unit the worker built, so the same rustc messages
    rust_ub_deny reads, and the same selection as the cargo recheck (EVERY store-served
    body of `arch` and its workspace dependencies). No compile. An action with no
    diagnostics record (published before the store kept them) is a hard error, never
    "0 warnings"."""
    actions = lane_actions(store, repo)
    keys = sorted({k for (a, _body), ks in actions.items() if a == arch for k in ks})
    workspace = workspace_packages(repo)
    found: dict[str, list[Site]] = defaultdict(list)
    compiled: set[str] = set()
    for key in keys:
        path = store / "v1" / "actions" / f"{key}.json"
        try:
            action = json.loads(path.read_text())
        except (OSError, json.JSONDecodeError) as e:
            raise StoreError(f"unreadable store action {path}: {e}") from e
        record = next(
            (o for o in action.get("outputs", []) if o.get("role") == "diagnostics"), None
        )
        if record is None or not record.get("sha256"):
            raise StoreError(
                f"store action {key} has no diagnostics record (published before the store "
                "kept them): rebuild this lane so the store re-publishes it, or pass "
                "--cargo-recheck to re-derive it with `cargo check`"
            )
        sha = str(record["sha256"])
        blob = store / "v1" / "blobs" / "sha256" / sha[:2] / sha
        try:
            rows = [json.loads(line) for line in blob.read_text().splitlines() if line.strip()]
        except (OSError, json.JSONDecodeError) as e:
            raise StoreError(f"unreadable store diagnostics {blob}: {e}") from e
        for row in rows:
            m = UNIT_HASH.match(str(row.get("unit", "")))
            crate = m.group("crate") if m else ""
            # workspace packages only, as the cargo recheck's `path+file` filter: registry
            # and vendored crates are not ours to count (cargo caps their lints anyway)
            if not crate or crate in covered or crate not in workspace:
                continue
            compiled.add(crate)
            for msg in row.get("messages") or []:
                site = _site_of(msg)
                if site:
                    found[crate].append(site)
    return {c: found.get(c, []) for c in compiled}, len(keys)


def parse_check_output(
    stdout: str, wanted: set[str] | None
) -> tuple[dict[str, list[Site]], set[str]]:
    """`cargo check --message-format=json` lines → ({crate: sites}, {crates compiled}),
    restricted to `wanted` (None: every workspace -- `path+file` -- package; registry and
    vendored crates are not ours to count). Cargo replays a fresh unit's diagnostics, so
    a warm second run reports the same sites."""
    found: dict[str, list[Site]] = defaultdict(list)
    compiled: set[str] = set()
    for line in stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        pkg = str(msg.get("package_id", ""))
        name = _pkg_name(pkg)
        if wanted is None:
            if not pkg.startswith("path+file://"):
                continue
        elif name not in wanted:
            continue
        kinds = set(msg.get("target", {}).get("kind", []))
        # Store bodies are `staticlib` crates; a build script's artifact is not the crate.
        if msg.get("reason") == "compiler-artifact" and kinds & LIB_KINDS:
            compiled.add(name)
        elif msg.get("reason") == "compiler-message":
            site = _site_of(msg.get("message", {}))
            if site:
                found[name].append(site)
    return found, compiled


UNIT_DIRS_JSON = Path(__file__).resolve().parent / "vibeos-lint/src/binary/cargo_unit_dirs.json"


def cell_target_dirs(repo: Path, arch: str) -> list[Path]:
    """This worktree's per-arch cargo target dirs outside build-<arch>: the SAME list
    vibeos-lint's rust_ub_deny reads (`unit_dirs`), from one shared JSON, so the census
    and the deny gate cannot disagree about which units exist."""
    spec = json.loads(UNIT_DIRS_JSON.read_text())
    dirs = []
    for pattern in spec["patterns"]:
        pattern = pattern.replace("{arch}", arch)
        if not pattern.endswith("*"):
            raise ValueError(f"{UNIT_DIRS_JSON.name}: {pattern!r} must end in '*'")
        full = repo / pattern[:-1]
        if full.parent.is_dir():
            dirs += [
                d for d in full.parent.iterdir() if d.name.startswith(full.name) and d.is_dir()
            ]
    return sorted(dirs)


# --- which rustc could have emitted a lint ---------------------------------------------
#
# A lint exists only in the rustc versions that have it. function_casts_as_integer is in
# the nightly the i386 kernel cells build with (.rust-nightly, `-Z build-std`,
# i686-kernel) and NOT in the pinned stable (rust-toolchain.toml) every other cell uses,
# so a count of it over stable units is a vacuous 0. A count reported as "0 sites"
# from `cargo check` on stable once went out as a verified result
# (2026-11-22). `--lint` therefore asks each toolchain whose units it read whether it
# knows the lint, reports N/A for those that do not, and refuses outright when none do.


class LintListError(Exception):
    """A toolchain's lint list could not be read. Never treated as "lint unknown"."""


def toolchain_names(repo: Path) -> dict[str, str]:
    """{"stable": <rust-toolchain.toml channel>, "nightly": <.rust-nightly>} for this tree."""
    out = {}
    tc = repo / "rust-toolchain.toml"
    m = re.search(r'(?m)^channel\s*=\s*"([^"]+)"', tc.read_text()) if tc.is_file() else None
    if m:
        out["stable"] = m.group(1)
    nightly = repo / ".rust-nightly"
    if nightly.is_file() and nightly.read_text().strip():
        out["nightly"] = nightly.read_text().strip()
    return out


def unit_toolchain(fpdir: Path) -> str:
    """`nightly` for a unit built on a custom target JSON, `stable` otherwise. A unit sits at
    `<target dir>/<triple>/release/.fingerprint/<unit>`, or `<target dir>/release/..` for
    the host. Only the build-std kernel cells use a non-builtin triple (i686-kernel), and
    they run the nightly."""
    triple = fpdir.parents[2].name
    builtin = set(TRIPLE_ARCH) | {"x86_64-unknown-linux-gnu", "i686-unknown-linux-gnu"}
    if triple not in builtin and re.match(r"(i686|x86_64|aarch64)-", triple):
        return "nightly"
    return "stable"


_LINT_ROW = re.compile(r"^\s+([a-z0-9][a-z0-9-]*)\s+(allow|warn|deny|forbid)\s")


@functools.lru_cache(maxsize=8)
def known_lints(toolchain: str) -> frozenset[str]:
    """The lint names `rustc -W help` lists under RUSTUP_TOOLCHAIN=<toolchain>."""
    try:
        cp = subprocess.run(
            ["rustc", "-W", "help"],
            capture_output=True,
            text=True,
            env=dict(os.environ, RUSTUP_TOOLCHAIN=toolchain),
        )
    except OSError as e:
        raise LintListError(f"rustc for {toolchain}: {e}") from e
    names = {
        m.group(1).replace("-", "_") for m in map(_LINT_ROW.match, cp.stdout.splitlines()) if m
    }
    if cp.returncode != 0 or not names:
        raise LintListError(
            f"`rustc -W help` under {toolchain} failed (rc={cp.returncode}): {cp.stderr[-300:]}"
        )
    return frozenset(names)


def arch_of_build_dir(d: Path) -> str:
    m = re.search(r"build-(i386|amd64|arm64)$", str(d.resolve()))
    return m.group(1) if m else d.name


def arch_of(log: Path) -> str:
    m = re.search(r"-build-(i386|amd64|arm64)", str(log))
    return m.group(1) if m else log.parent.name


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "logs",
        nargs="+",
        type=Path,
        help="build dir(s) (build-<arch>, read from cargo's cache: preferred) or "
        "vibeos-cli build full.log file(s)",
    )
    ap.add_argument(
        "--allow-stale",
        action="store_true",
        help="report even when a build dir has crates edited since it was built",
    )
    ap.add_argument(
        "--recheck-store-hits",
        action="store_true",
        help="for crates refused as stale because the artifact store served them, read the "
        "diagnostics.jsonl their store action published (the same rustc messages "
        "rust_ub_deny reads); an action without one is an error",
    )
    ap.add_argument(
        "--cargo-recheck",
        action="store_true",
        help="with --recheck-store-hits, instead run `cargo check` with each store action's "
        "exact argv/RUSTFLAGS (target dir sdk/lib/rust/target/census-check-<arch>): only "
        "for actions published before the store kept diagnostics",
    )
    ap.add_argument("--tier", choices=TIERS, help="list the sites of one tier")
    ap.add_argument("--lint", help="list the sites of one lint")
    ap.add_argument("--crate", help="restrict to one crate (path prefix, e.g. kernel32-rust)")
    ap.add_argument("--json", action="store_true", help="machine-readable sites")
    ap.add_argument(
        "--deny",
        help="comma-separated lints that must have NO site: list them and exit 1 if any do "
        "(the post-build gate for lints burned to zero, e.g. invalid_value,deref_nullptr)",
    )
    args = ap.parse_args(argv)
    if args.deny:
        ap.error("--deny moved to Rust: ./vibeos-cli lint --arch <arch> --rules rust_ub_deny")

    per_arch: dict[str, list[Site]] = defaultdict(list)
    claimed_all: dict[str, int] = {}
    stale_all: dict[str, str] = {}
    fresh_all: set[str] = set()
    checked_all: set[str] = set()
    actions_run = 0
    units_by_toolchain: dict[str, int] = defaultdict(int)
    lint_repo: Path | None = None
    from_logs = False
    for log in args.logs:
        if log.is_dir():
            # build-<arch> sits at its worktree's root; its sources are that tree's.
            repo = log.resolve().parent
            arch = arch_of_build_dir(log)
            units = read_build_dir(log, repo)
            # Bodies a cell builds privately (store-ineligible, or the store off) compile
            # in the workspace's per-arch body-storage target dirs, not build-<arch>; the
            # cells' own link crates in cell-link-v1-<arch>-N. Both are this worktree's.
            for extra in sorted(cell_target_dirs(repo, arch)):
                units += read_build_dir(extra, repo)
            if not units:
                print(f"NO CARGO UNITS under {log}: not a build dir?", file=sys.stderr)
                return 2
            fresh, stale = coverage(units)
            lint_repo = repo
            for u in units:
                if not u.stale:
                    units_by_toolchain[unit_toolchain(u.fpdir)] += 1
            if args.recheck_store_hits:
                try:
                    if args.cargo_recheck:
                        rechecked, n = recheck(log, repo, arch, set(fresh), store_root())
                    else:
                        rechecked, n = store_diagnostics(repo, arch, set(fresh), store_root())
                except StoreError as e:
                    print(f"STORE RECHECK FAILED ({arch}): {e}", file=sys.stderr)
                    return 2
                actions_run += n
                units_by_toolchain["stable"] += len(rechecked)
                for crate, crate_sites in rechecked.items():
                    stale.pop(crate, None)
                    checked_all.add(f"{arch}:{crate}")
                    per_arch[arch].extend(crate_sites)
            fresh_all |= {f"{arch}:{c}" for c in fresh}
            stale_all.update({f"{arch}:{c}": why for c, why in stale.items()})
            for u in units:
                if not u.stale:
                    per_arch[arch].extend(u.sites)
            continue
        from_logs = True
        if not log.is_file():
            print(f"MISSING LOG: {log}", file=sys.stderr)
            return 2
        sites, claimed = parse_log(log.read_text(errors="replace"))
        attribute(sites)
        per_arch[arch_of(log)].extend(sites)
        for c, n in claimed.items():
            claimed_all[c] = max(claimed_all.get(c, 0), n)
    if stale_all:
        print(f"STALE: {len(stale_all)} crate(s) edited since their build:", file=sys.stderr)
        for c, why in sorted(stale_all.items()):
            print(f"   {c}: {why}", file=sys.stderr)
        if not args.allow_stale:
            print(
                "refusing a total that would leave them out; rebuild "
                "(`./vibeos-cli build --arch <a>`) or pass --allow-stale",
                file=sys.stderr,
            )
            return 3
    sites = merge(per_arch)
    # Teach once more across arches: a template annotated only on amd64 still names
    # the lint of the same message on i386.
    attribute(sites)
    if args.crate:
        sites = [s for s in sites if s.crate == args.crate]

    def label(s: Site) -> str:
        return s.lint or "UNATTRIBUTED"

    if args.json:
        json.dump(
            [
                {
                    "path": s.path,
                    "line": s.line,
                    "col": s.col,
                    "lint": s.lint,
                    "tier": tier_of(s.lint) if s.lint else "UNCLASSIFIED",
                    "msg": s.msg,
                    "snippet": s.snippet,
                    "arches": sorted(s.arches),
                }
                for s in sites
            ],
            sys.stdout,
            indent=1,
        )
        print()
        return 0

    if args.lint and lint_repo is not None:
        names = toolchain_names(lint_repo)
        knows: dict[str, bool] = {}
        try:
            for tc in sorted(units_by_toolchain):
                knows[tc] = args.lint in known_lints(names.get(tc, tc))
        except LintListError as e:
            print(f"LINT LIST FAILED: {e}", file=sys.stderr)
            return 2
        if not any(knows.values()):
            print(
                f"`{args.lint}` is unknown to every toolchain these units were built with "
                f"({', '.join(f'{tc}={names.get(tc, tc)}' for tc in sorted(knows))}): "
                "any count would be a vacuous 0. Check the lint's name.",
                file=sys.stderr,
            )
            return 2
        for tc, known in sorted(knows.items()):
            if not known:
                print(
                    f"N/A (lint `{args.lint}` unknown to {tc} {names.get(tc, tc)}): its "
                    f"{units_by_toolchain[tc]} unit(s) cannot report it; the sites below are "
                    "from the others only."
                )
    if args.tier or args.lint:
        for s in sites:
            t = tier_of(s.lint) if s.lint else "UNCLASSIFIED"
            if (args.tier and t != args.tier) or (args.lint and s.lint != args.lint):
                continue
            arches = ",".join(sorted(s.arches))
            print(f"{s.path}:{s.line}:{s.col}  [{label(s)}] [{arches}]  {s.msg}")
            if s.snippet:
                print(f"      | {s.snippet}")
        return 0

    by_tier: dict[str, dict[str, list[Site]]] = {t: defaultdict(list) for t in TIERS}
    for s in sites:
        t = tier_of(s.lint) if s.lint else "UNCLASSIFIED"
        by_tier[t][label(s)].append(s)
    print(f"{len(sites)} distinct warning sites across {', '.join(sorted(per_arch))}\n")
    for t in TIERS:
        lints = by_tier[t]
        total = sum(len(v) for v in lints.values())
        print(f"== {t}: {total}")
        for lint, ss in sorted(lints.items(), key=lambda kv: -len(kv[1])):
            crates = sorted({s.crate for s in ss})
            more = f" +{len(crates) - 4}" if len(crates) > 4 else ""
            print(f"   {len(ss):6d}  {lint:44s} {', '.join(crates[:4])}{more}")
        print()
    if checked_all and args.cargo_recheck:
        print(
            f"GAP: {len(checked_all)} arch:crate unit(s) were seen ONLY via --cargo-recheck "
            "(the artifact store served them before it published diagnostics). rust_ub_deny "
            "does not see these until this lane rebuilds and the store re-publishes them."
        )
    if fresh_all:
        print(
            f"coverage (cargo cache): {len(fresh_all)} fresh arch:crate unit(s) read"
            + (
                (
                    f", {len(checked_all)} store-served unit(s) re-derived by `cargo check` "
                    f"({actions_run} store action(s); codegen-time lints not covered)"
                    if args.cargo_recheck
                    else f", {len(checked_all)} store-served unit(s) read from the store's "
                    f"published diagnostics ({actions_run} store action(s))"
                )
                if checked_all
                else ""
            )
            + (f", {len(stale_all)} STALE and left out" if stale_all else "")
            + ".",
            file=sys.stderr,
        )
    if from_logs:
        seen = {s.crate for s in sites}
        print(
            f"coverage (logs): {len(seen)} crate(s) emitted warnings in these logs; "
            f"{len(claimed_all)} crate summaries read. A crate absent here may simply not "
            "have been replayed -- pass the build-<arch> dirs for a verified census.",
            file=sys.stderr,
        )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
