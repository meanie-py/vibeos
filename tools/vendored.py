#!/usr/bin/env python3
"""vendored — the reader and gate for `vendor.yaml`, the not-our-C registry.

WHY THIS EXISTS
---------------
The project's goal is Rust, so every progress number is a fraction whose denominator
is "C that is ours". Nothing computed that denominator: "vendored by policy" was prose
in `rust-port-status.md`, a good-but-single-tree manifest in `external/README-fex-vendor.md`
(now `vendor-patches/fex.md`), and a 6-entry hardcoded tuple in `verify_conv_macros.py`
that covered 5 of the 19 directories under `sdk/include/reactos/libs/` and carried one
entry (`libs/libxml`) matching nothing at all. Three lists, three contents, no source of truth.

The registry itself is `vendor.yaml`; this module is how code asks it questions.

THE REGISTRY HAS TWO HALVES
---------------------------
`trees:` is the foreign code we do NOT translate. `ours:` is foreign-COPYRIGHT code that
we DO — Microsoft-derived storage class drivers, say, which ReactOS has owned and diverged
for years. Without the second half a "this one is ours" decision has nowhere to live: it
stays prose in a commit message, `--suspects` asks the same question again next month, and
the answer gets re-derived from scratch by whoever looks next. Recording both verdicts is
what turns `--suspects` from a standing question into a RATCHET — `--check` now fails on a
foreign-copyright directory that is in NEITHER list, so a newly-imported tree has to be
classified before it can pass, exactly as a new tree in a container does.

Being in `ours:` is not a claim that the code is ReactOS-authored. It is a claim about
SCOPE: this is code the project intends to own and translate, so it belongs in the
denominator. That is why the entries carry a reason and not just a path.

TWO THINGS THIS DELIBERATELY DOES NOT DO
----------------------------------------
**It does not glob.** `sdk/include/reactos/libs/` holds `zlib` and `mbedtls` next to
`audiosrv`, `samsrv`, `umpnpmgr`, `syssetup`, `fslib`, `fmifs`, `epsapi`, `cportlib`
and `fast486` — all ReactOS's own. No path convention separated foreign code from ours
when this was written (ACPICA under `drivers/`, FreeType under `sdk/lib/3rdparty/`, FEX
under `external/`); the 2026-09 relocation gathered all but the CRT-coupled trees into
`vendor/<lib>`, but the list stays explicit and `--check` refuses an unregistered
directory under a container rather than inferring one.

**It does not store versions.** An entry says WHERE its version lives and `resolve_version`
reads it. A copied literal is a second source of truth that goes stale silently at the
next re-vendor, which is how 78K lines of Microsoft ucrt came to sit in this tree with
no version stamp anywhere. A probe that stops matching is a HARD FAILURE, not a shrug:
it means the file moved or the macro was renamed, and a stale probe reporting a stale
version is worse than reporting nothing.

USAGE
-----
    ./vibeos-cli check                       # the registry audit (Rust rule vendored_registry)
    tools/codegen vendored --emit            # the table: path, version, licence, LOC — both halves
    tools/codegen vendored --write-stamps    # (re)generate the VENDORED marker in each tree
    tools/codegen vendored --suspects        # foreign-copyright dirs in NEITHER half (undecided)
    tools/codegen vendored --notices [PATH]  # generate THIRD-PARTY-NOTICES.md (default: stdout)
    tools/codegen vendored --write-crates    # regenerate tools/rust-crates.yaml (needs cargo)

THIS FILE IS NOW THE REGISTRY MODEL AND A FACADE
------------------------------------------------
The audit, the writers and the reports are native: the audit is vibeos_codegen::vendor_audit
(run by the lint rule), the writers and reports `tools/codegen vendored`
(vibeos_codegen::vendored_cli). Both were proven byte-identical against this file's last
full version (f7a30e39536). What stays here is the model -- `load`, `Registry`, `Tree`,
`OurTree`, `is_vendored`, `RegistryError`, the stamp template -- because Python tools
(upstream_triage, vendor_move_plan, rustconv's port, the scanner controls) read the
registry through it. Running this file execs `tools/codegen vendored` with its arguments.

THE NOTICES FILE IS GENERATED, AND CHECKED IN ANYWAY
----------------------------------------------------
Distribution needs licence TEXT, not licence names, and a hand-maintained notices file
is one that goes stale the first time a tree is added. So it is derived from the
registry — which already knows every tree, its upstream, its version probe, its extra
licences and where its grant lives. It is *also* committed at the repo root, because a
distributor should not have to run our tooling to get it; `check()` therefore
regenerates and compares, so a checked-in generated file cannot rot.

Two shapes of grant, both handled: a standalone `license_file`, quoted whole, and a
`license_ref` — a source file whose HEADER COMMENT is the only copy of the grant, which
is the case for 8 of the trees (ACPICA, mbedtls, libtiff and friends carry no separate
licence file at all). Where neither exists the tree must carry a `license_note` saying
why, and that note is what the notices reproduce: the two Microsoft drops (WDF, ucrt)
are in that shape, and ucrt's is the honest admission that it carries no grant at all.
An entry that claims a licence it cannot point at is a check failure, because the
alternative is a notices file with a silent hole in it.

Wired into `vibeos-cli check`. Consumed by `verify_conv_macros.py` via `is_vendored`.
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path
from typing import NoReturn

import yaml

REPO = Path(__file__).resolve().parent.parent
REGISTRY = REPO / "vendor.yaml"

#: What counts as source when reporting a tree's size.
_SRC_SUFFIXES = (".c", ".cpp", ".cxx", ".cc", ".h", ".hpp", ".hxx")

#: Translatable BODIES only. The distinction matters for the `ours:` table, whose whole
#: claim is "this much is in the translation denominator": sdk/include/psdk is 247K lines
#: of headers and exactly zero of them are a translation target, so counting it the same
#: way as a driver would report a quarter-million lines of debt that does not exist.
_BODY_SUFFIXES = (".c", ".cpp", ".cxx", ".cc")

#: Written into every registered tree by --write-stamps. The point is that an agent or
#: a human who walks into the directory trips over it without having to know the
#: registry exists — the mistake this guards against (sizing up 78K lines of vendored
#: ucrt as a translation prize) is one made from inside the directory, not from the root.
_STAMP_NAME = "VENDORED"
_STAMP_TEMPLATE = """\
{name} — VENDORED THIRD-PARTY CODE. NOT A TRANSLATION TARGET.

This tree is foreign code carried by the project. It is deliberately NOT part of the
C -> Rust effort and does not count toward translation progress.

  upstream: {upstream}
  licence:  {license}

Registered in vendor.yaml; see that file for the reason and tools/vendored.py for the
checks. Do not translate, and do not "clean up" this tree — local edits make the next
re-vendor a merge instead of a copy.

@generated by tools/vendored.py --write-stamps — do not hand-edit.
"""


class RegistryError(Exception):
    """The registry is malformed. Distinct from 'the registry disagrees with the tree'."""


class Tree:
    """One registered vendored tree."""

    def __init__(self, raw: dict, index: int):
        if not isinstance(raw, dict):
            raise RegistryError(f"trees[{index}] is not a mapping")
        for field in ("path", "name", "reason"):
            if not raw.get(field):
                raise RegistryError(f"trees[{index}] is missing required field `{field}`")
        self.path: str = raw["path"]
        self.name: str = raw["name"]
        self.reason: str = raw["reason"]
        self.upstream: str = raw.get("upstream", "unknown")
        self.license: str = raw.get("license", "unknown")
        self.license_file: str | None = raw.get("license_file")
        #: A file whose HEADER carries the licence grant, for a drop that shipped no
        #: standalone licence file. 15 of the 27 trees are in that shape — ACPICA's full
        #: BSD text and mbedtls's full Apache-2.0 notice live in every source header and
        #: nowhere else — so without this the registry can record a licence NAME it
        #: cannot point at, and a generated notices file would have nothing to quote.
        self.license_ref: str | None = raw.get("license_ref")
        #: Our delta from pristine upstream, as a patch file under vendor-patches/.
        #: Present ONLY where the edit cannot be expressed as a build flag — the
        #: preferred fix is always to make the source pristine and move the change into
        #: the build (libtiff needed no flag at all, libxslt one -D, mbedtls a -D plus
        #: a file of our own). A `patch:` here is an admission that was not possible,
        #: and it says why in its own header.
        self.patch: str | None = raw.get("patch")
        #: Licences present in the tree BESIDES `license`, as {spdx or name: why}. A
        #: single `license:` field on a mixed tree is not a rounding error: wdf is
        #: recorded MIT and carries 11 ReactOS-authored GPL-2.0-or-later files, and FEX
        #: is recorded MIT and carries LGPL-2.1-or-later and GPL-2.0-only. A notices
        #: file built from the headline licence alone would be wrong about all three.
        self.license_extra: dict = dict(raw.get("license_extra") or {})
        #: Why this tree's licence grant CANNOT be quoted from the tree itself. Required
        #: when there is neither a `license_file` nor a `license_ref`, because the
        #: alternative is a notices file with a silent hole in it — and a hole is
        #: indistinguishable from "we checked and it is fine". Both current users are
        #: Microsoft drops that arrived with a copyright line and no grant, which is
        #: precisely the case you want stated in the shipped notices rather than
        #: rounded off. `--notices` prints it verbatim in place of licence text and
        #: `check()` fails if it is missing.
        self.license_note: str | None = raw.get("license_note")
        self.modified: str = str(raw.get("modified", "unknown"))
        self.headers: list[str] = list(raw.get("headers", []))
        self.version: dict | None = raw.get("version")
        #: Free text marking a classification the author was NOT confident about.
        #: Surfaced by --emit so an open question cannot go quiet inside a data file.
        self.review: str | None = raw.get("review")
        #: WE WANT THIS GONE. Distinct from `review`, which is uncertainty about what a
        #: tree IS: this is a settled judgement that the tree should not be here, plus
        #: the exit. A registry that only records what we carry cannot express intent,
        #: so an entry everyone quietly dislikes looks identical to one nobody minds —
        #: and the dislike is exactly the thing that gets lost between sessions. It is
        #: deliberately NOT a check failure: shipping something unwelcome is a decision,
        #: not a defect, and a gate that went red would only teach people to delete the
        #: field.
        self.unwelcome: str | None = raw.get("unwelcome")
        #: How far behind upstream this drop is, as of a DATED audit. Distinct from
        #: `version`, which is probed live from the tree and so is always current about
        #: OURS while saying nothing about theirs. The gap is the security-relevant
        #: number and nothing computed it: the libtiff entry carried "stock 4.1.0 with
        #: no backported fixes" as prose for a day before anyone acted on it, and three
        #: other trees turned out to be further behind than that. Deliberately not
        #: checked against the network by any gate — a lint that needs the internet is
        #: a lint that fails on a train — so it is a dated human finding, and the date
        #: is what tells you whether to re-run the audit.
        self.staleness: str | None = raw.get("staleness")
        #: Whether we mean to OWN this code eventually: `planned` (translate it, and
        #: promote it to `ours:` when the work starts), `keep` (stay vendored and bump
        #: it from upstream), `undecided`, or `retired` (replaced by code of our own and
        #: built by nothing; the source stays only as a test oracle, e.g. adns for
        #: dns-wire-difftest). Not `no`: YAML reads a bare `no` as false.
        #: The owner's call, per tree. A `planned` tree stays OUT of the translation
        #: denominator until someone actually starts, so the progress figure never counts
        #: intent as work. `translate_note` carries
        #: any precondition ("bump to upstream's newest first").
        self.translate: str = str(raw.get("translate", "undecided"))
        self.translate_note: str | None = raw.get("translate_note")

    @property
    def prefixes(self) -> list[str]:
        """Every repo-relative path prefix this tree owns — its source and its headers."""
        return [self.path, *self.headers]


class OurTree:
    """One tree of foreign-COPYRIGHT code that IS ours to translate.

    Carries no version probe and gets no VENDORED stamp: both would be lies. The whole
    payload is the `reason` — a classification with no recorded argument is one the next
    reader has to make again.
    """

    def __init__(self, raw: dict, index: int):
        if not isinstance(raw, dict):
            raise RegistryError(f"ours[{index}] is not a mapping")
        for field in ("name", "reason"):
            if not raw.get(field):
                raise RegistryError(f"ours[{index}] is missing required field `{field}`")
        #: `path` for one directory, `paths` for ONE DECISION spanning many. The second
        #: exists because Wine is a single judgement — "this project translates
        #: Wine-derived code" — that happens to cover 24 shipped modules. Writing it out
        #: 24 times would make one settled argument look like 24 independent findings,
        #: and the payload of an `ours:` entry is the argument. It is NOT a licence to
        #: group unrelated directories: every path under one entry must be covered by
        #: that entry's single reason.
        self.paths: list[str] = [raw["path"]] if raw.get("path") else list(raw.get("paths") or [])
        if not self.paths:
            raise RegistryError(f"ours[{index}] needs `path` or `paths`")
        self.path: str = self.paths[0]
        self.name: str = raw["name"]
        self.reason: str = raw["reason"]
        self.origin: str = raw.get("origin", "unknown")
        #: Where this sits in the roadmap's translation plan, when it has a home there.
        self.tier: str | None = raw.get("tier")
        #: As on `trees:`. The two together are what the unwelcome-licence check accepts.
        self.license: str = raw.get("license", "unknown")
        self.license_file: str | None = raw.get("license_file")
        self.unwelcome: str | None = raw.get("unwelcome")
        self.review: str | None = raw.get("review")
        #: The Rust crates made from this tree.
        self.translations: list[str] = list(raw.get("translations") or [])

    @property
    def prefixes(self) -> list[str]:
        return list(self.paths)


class Registry:
    def __init__(self, repo: Path, raw: dict):
        self.repo = repo
        if not isinstance(raw, dict):
            raise RegistryError("vendor.yaml is not a mapping")
        self.containers: list[str] = list(raw.get("containers", []))
        self.trees = [Tree(t, i) for i, t in enumerate(raw.get("trees", []))]
        self.ours = [OurTree(o, i) for i, o in enumerate(raw.get("ours", []))]
        if not self.trees:
            raise RegistryError("vendor.yaml registers no trees")
        seen: dict[str, int] = {}
        for i, t in enumerate(self.trees):
            if t.path in seen:
                raise RegistryError(f"duplicate path `{t.path}` (trees[{seen[t.path]}] and [{i}])")
            seen[t.path] = i
        # A path in BOTH halves is not a duplicate to shrug at — it is the registry
        # asserting a thing is and is not a translation target, so every consumer's
        # answer would depend on which list it happens to consult.
        ours_seen: dict[str, int] = {}
        for i, o in enumerate(self.ours):
            if o.path in ours_seen:
                raise RegistryError(
                    f"duplicate path `{o.path}` (ours[{ours_seen[o.path]}] and [{i}])"
                )
            ours_seen[o.path] = i
            if self.is_vendored(o.path):
                raise RegistryError(
                    f"ours[{i}] `{o.path}` is also covered by a `trees:` entry — "
                    f"it cannot be both vendored and a translation target"
                )

    def is_vendored(self, rel: str) -> bool:
        """Is this repo-relative path inside a registered tree?

        Prefix match on a path boundary, so `sdk/lib/ucrtx` is not swallowed by an
        entry for `sdk/lib/ucrt`.
        """
        rel = rel.replace("\\", "/")
        for t in self.trees:
            for p in t.prefixes:
                if rel == p or rel.startswith(p + "/"):
                    return True
        return False

    def tree_for(self, rel: str) -> Tree | None:
        """The registered tree owning this path, if any. Same boundary rule as
        `is_vendored`; the longest matching prefix wins so a nested entry beats
        the container it sits in."""
        rel = rel.replace("\\", "/")
        best: Tree | None = None
        best_len = -1
        for t in self.trees:
            for pfx in t.prefixes:
                if (rel == pfx or rel.startswith(pfx + "/")) and len(pfx) > best_len:
                    best, best_len = t, len(pfx)
        return best

    def is_declared_ours(self, rel: str) -> bool:
        """Is this path inside a tree explicitly classified as OURS to translate?

        Not the negation of `is_vendored`: the overwhelming majority of the repo is ours
        and appears in neither list. This answers the narrower question "was this foreign
        code deliberately kept in the denominator", which is what stops `--suspects` from
        re-asking a settled question.
        """
        rel = rel.replace("\\", "/")
        for o in self.ours:
            for p in o.prefixes:
                if rel == p or rel.startswith(p + "/"):
                    return True
        return False

    def is_classified(self, rel: str) -> bool:
        """Has SOMEBODY decided about this path, either way?"""
        return self.is_vendored(rel) or self.is_declared_ours(rel)

    def loc(self, tree: Tree | OurTree, suffixes: tuple[str, ...] = _SRC_SUFFIXES) -> int:
        """Source lines carried by a tree, for the --emit table only."""
        return sum(self.loc_path(p, suffixes) for p in tree.prefixes[:1])

    def loc_path(self, rel: str, suffixes: tuple[str, ...] = _SRC_SUFFIXES) -> int:
        """Source lines under one repo-relative directory, or in one registered file."""
        root = self.repo / rel
        if root.is_file():
            try:
                return root.read_text(errors="replace").count("\n")
            except OSError:
                return 0
        if not root.is_dir():
            return 0
        total = 0
        for f in root.rglob("*"):
            if f.suffix.lower() in suffixes and f.is_file():
                try:
                    total += f.read_text(errors="replace").count("\n")
                except OSError:
                    pass
        return total

    def resolve_version(self, tree: Tree) -> tuple[str, str | None]:
        """`(version, error)` — derived from the probe, never stored.

        `error` is non-None when a DECLARED probe failed to resolve, which is a check
        failure rather than an unknown: the macro moved or was renamed, and the entry
        is now lying about where to look.
        """
        spec = tree.version
        if not spec:
            return ("unknown", None)
        if "literal" in spec:
            return (str(spec["literal"]), None)
        rel = spec.get("file")
        if not rel:
            return ("unknown", f"{tree.name}: version probe has neither `literal` nor `file`")
        path = self.repo / rel
        if not path.is_file():
            return ("unknown", f"{tree.name}: version probe file is missing: {rel}")
        text = path.read_text(errors="replace")
        pats = spec.get("patterns") or ([spec["pattern"]] if spec.get("pattern") else [])
        if not pats:
            return ("unknown", f"{tree.name}: version probe names no `pattern`/`patterns`")
        parts: list[str] = []
        for p in pats:
            m = re.search(p, text)
            if not m:
                return ("unknown", f"{tree.name}: version probe found no match for /{p}/ in {rel}")
            parts.append(m.group(1))
        return (str(spec.get("join", "")).join(parts), None)


def load(repo: Path = REPO) -> Registry:
    path = repo / "vendor.yaml"
    if not path.is_file():
        # HARD FAIL rather than "nothing is vendored". A missing registry that reads as
        # an empty one would silently move every vendored tree back into the translation
        # denominator and un-exclude 1.7M lines from the scanners that consult it.
        raise RegistryError(f"vendor.yaml not found at {path}")
    return Registry(repo, yaml.safe_load(path.read_text()) or {})


def is_vendored(rel: str, repo: Path = REPO) -> bool:
    """Module-level convenience for scanners; see Registry.is_vendored."""
    return load(repo).is_vendored(rel)


#: The values `translate:` may take; see Tree.translate.
TRANSLATE_VALUES = ("planned", "keep", "undecided", "retired")

#: The generated notices file and the Rust-crate snapshot, both written by
#: `tools/codegen vendored` (`--notices` / `--write-crates`).
NOTICES_PATH = "THIRD-PARTY-NOTICES.md"
CRATES_PATH = "tools/rust-crates.yaml"


def main() -> NoReturn:
    tool = REPO / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "vendored", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
