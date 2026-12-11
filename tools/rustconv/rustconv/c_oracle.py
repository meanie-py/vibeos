"""The pre-flip C of a cohab-flipped module, as an opt-in sibling target: the runtime oracle.

A flip comments every translated TU out of the module's CMakeLists
(`# partlist.c  # replaced by Rust (...)`) and links the Rust archive instead, so the C
stays on disk but is never built again. That C is the best oracle the Rust will ever have:
run both on the same input and diff. This writes `c_oracle.cmake` beside the CMakeLists
and includes it from there:

    add_executable(diskpart_c EXCLUDE_FROM_ALL <the C sources> diskpart.rc)
    set_module_type(diskpart_c win32cui UNICODE)  ...

Every command that configures a flipped target is replayed against `<target>_c`, with the
Rust pieces (`rust_*`, `${x_rust_LIB}`) dropped and the source variables swapped for the
pre-flip lists. A target that LINKS a flipped target gets an oracle too (setuplib.dll
links setuplib_static), so the whole chain is C. `EXCLUDE_FROM_ALL`: nothing builds or
ships it unless asked (`ninja diskpart_c`), and it is a separate file so the source-list
parsers (cohab census, profile_derive) still see only what the module ships.

    python -m rustconv.c_oracle base/system/diskpart [--check]

A module cargo links (`add_cargo_module`, tools/cargo_cell_gen.py) keeps its flipped-TU
comments but no longer says how cmake built it: the importlibs, module type and defines moved
into the cargo cell. Its oracle is generated from the CMakeLists as it stood just before the
commit that introduced `add_cargo_module` (`git log -S`), the last text that did, with the
current text's flipped TUs commented out in it (a flip in that same commit left none).
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ORACLE_FILE = "c_oracle.cmake"
INCLUDE_LINE = (
    f"include({ORACLE_FILE})  # the pre-flip C as <target>_c: python -m rustconv.c_oracle"
)
# Both spellings the tree uses: `# x.c  # replaced by Rust` and `# x.c — replaced by Rust`
# (advapi32, setupapi and ~450 other lines; the em-dash form read as "nothing flipped").
# A Rust piece names "rust" as a whole component (`rust_x`, `${X_RUST_LIB}`, `x-rust`). A
# bare substring test also dropped setupapi's `wintrust` delay import.
_RUST_WORD = re.compile(r"(?i)(?:^|[_${}-])rust(?:[_${}-]|$)")
_FLIPPED = re.compile(r"^\s*#\s*(\S+\.(?:c|cc|cpp|cxx|S|s))\s+(?:#|—)\s*replaced by Rust\b")
_CONTROL = ("if", "elseif", "else", "endif")
# Commands that only ship, package or precompile; an oracle needs none of them.
_SKIP = {
    "add_cd_file",
    "add_rostests_file",
    "add_pch",
    "add_registry_inf",
    # The module already converts and ships its .inf; a second utf16le_convert of the same
    # output is a duplicate custom rule (hdaudbus_c).
    "add_driver_inf",
    "set_cpp",
}


class OracleError(RuntimeError):
    pass


@dataclass
class Command:
    name: str
    args: str  # the raw text between the parentheses
    text: str  # the whole command, as written
    # Flipped TUs in top-level comments since the previous command (orphans of a list the
    # flip took away: `cargo-cell --interface` leaves them ahead of `add_library(x INTERFACE)`).
    orphans: tuple[str, ...] = ()


def commands(text: str) -> list[Command]:
    """The top-level commands of a CMakeLists, comments dropped, parentheses balanced."""
    out: list[Command] = []
    orphans: list[str] = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == "#":
            end = text.find("\n", i)
            end = n if end < 0 else end
            line_start = text.rfind("\n", 0, i) + 1
            f = _FLIPPED.match(text[line_start:end])
            if f and not text[line_start:i].strip():
                orphans.append(f.group(1))
            i = end
            continue
        m = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)\s*\(").match(text, i)
        if not m:
            i += 1
            continue
        depth, j = 1, m.end()
        quoted = False
        while j < n and depth:
            ch = text[j]
            if ch == '"' and text[j - 1] != "\\":
                quoted = not quoted
            elif not quoted and ch == "#":
                k = text.find("\n", j)
                j = n if k < 0 else k
                continue
            elif not quoted and ch == "(":
                depth += 1
            elif not quoted and ch == ")":
                depth -= 1
            j += 1
        if depth:
            raise OracleError(f"unbalanced parentheses in {m.group(1)}(")
        out.append(
            Command(m.group(1).lower(), text[m.end() : j - 1], text[m.start() : j], tuple(orphans))
        )
        orphans = []
        i = j
    return out


def _words(args: str) -> list[str]:
    return re.findall(r'"[^"]*"|[^\s"]+', re.sub(r"#[^\n]*", "", args))


def source_lists(
    text: str,
    *,
    all_lists: bool = False,
    conditional: dict[int, tuple[str, list[str]]] | None = None,
) -> dict[str, list[str]]:
    """Each `list(APPEND V ..)` / `set(V ..)` holding a flipped TU -> its pre-flip entries
    (every such list with `all_lists`).

    `conditional`: an APPEND inside an `if()` is NOT merged into the result (which the
    oracle states unconditionally) but recorded here, by its index in `commands(text)`, so
    the oracle can append it in place under the same condition. Merging it hoisted
    uxtheme's `if(DLL_EXPORT_VERSION GREATER_EQUAL 0x600) list(APPEND SOURCE pngsup.cpp)`
    out of its `if`: uxtheme_c compiled pngsup.cpp on a 0x502 build, whose import branch
    has no gdiplus, and failed to link on GdipAlloc."""
    lists: dict[str, list[str]] = {}
    flipped: set[str] = set()
    depth = 0
    for index, cmd in enumerate(commands(text)):
        if cmd.name == "if":
            depth += 1
        elif cmd.name == "endif":
            depth -= 1
        m = re.match(r"\s*(?:APPEND\s+)?([A-Za-z_]\w*)", cmd.args)
        if cmd.name not in ("list", "set") or m is None:
            continue
        if cmd.name == "list" and not cmd.args.lstrip().upper().startswith("APPEND"):
            continue
        var = m.group(1)
        entries: list[str] = []
        for line in cmd.args[m.end() :].splitlines():
            f = _FLIPPED.match(line)
            if f:
                entries.append(f.group(1))
                flipped.add(var)
                continue
            # All of the flip's rust_*.c scaffolding: netsh's oracle compiled
            # rust_varargs_shim.c, whose trampolines redefine netsh.c's own variadics.
            entries += [w for w in _words(line) if not Path(w).name.startswith("rust_")]
        if conditional is not None and depth > 0 and cmd.name == "list":
            conditional[index] = (var, entries)
            lists.setdefault(var, [])
            continue
        lists.setdefault(var, []).extend(entries)
    return {v: lists[v] for v in lists if v in flipped or all_lists}


def _target_of(cmd: Command) -> str | None:
    w = _words(cmd.args)
    return w[0] if w else None


def inline_sources(text: str) -> dict[str, list[str]]:
    """Targets whose flipped TUs sit in the `add_executable(..)` itself -> those TUs.

    `port flip` writes a single-list module that way (find, sort, and every other batch C
    and D1 tool): `add_executable(find\n    # find.c  # replaced by Rust (..)\n ..)`. With
    only `list(APPEND ..)` understood, none of them could be oracled."""
    out: dict[str, list[str]] = {}
    for cmd in commands(text):
        if cmd.name not in ("add_executable", "add_library"):
            continue
        entries = [f.group(1) for line in cmd.args.splitlines() if (f := _FLIPPED.match(line))]
        target = _target_of(cmd)
        if entries and target:
            out[target] = entries
    return out


# add_idl_reg_scripts' TYPE -> the suffix widl-support.cmake gives its .o and custom target.
_REG_SUFFIX = {"registry": "_r", "regtypelib": "_t", "winrt": "_w"}


_GENEX_TARGET = re.compile(r"(\$<TARGET_(?:OBJECTS|PROPERTY|FILE):)(\w+)")


def _defined_targets(text: str) -> set[str]:
    return {
        w[0]
        for cmd in commands(text)
        if cmd.name in ("add_executable", "add_library") and (w := _words(cmd.args))
    }


def interface_sources(text: str) -> dict[str, list[str]]:
    """`add_library(x INTERFACE)` targets over a Rust archive -> the TUs they were built from.

    `cargo-cell --interface` turns an all-Rust static library into an INTERFACE library and
    leaves its flipped TUs as bare comments ahead of it, outside any list (setuplib_static).
    Those comments are the only record of the C library, so they are its source list: read
    as nothing flipped, the oracle silently lost setuplib_static_c and setuplib_probe_c and
    linked setuplib_c against the Rust."""
    out: dict[str, list[str]] = {}
    pending: list[str] = []
    for cmd in commands(text):
        pending += cmd.orphans
        words = _words(cmd.args)
        if cmd.name in ("add_library", "add_executable"):
            if cmd.name == "add_library" and words[1:] == ["INTERFACE"] and pending:
                out[words[0]] = pending
            pending = []
    return out


def generate(cml: str, current: str | None = None, foreign: frozenset[str] = frozenset()) -> str:
    """The `c_oracle.cmake` text for a module's CMakeLists (refuses an unflipped one).

    `current`: the module's CMakeLists as it stands, when `cml` is an older text (a cargo
    module's pre-cargo CMakeLists). An OBJECT library the oracle links through
    `$<TARGET_OBJECTS:x>` that `current` no longer defines -- the flip removed it, as
    shlwapi's C++ flip removed `shlwapi_autocomp` -- is oracled too, from `cml`'s definition;
    otherwise the oracle names a target that no longer exists and the whole configure fails.

    `foreign`: static libraries OTHER modules oracle (`cicero` has `cicero_c`). An oracled
    target linking one links its C copy: msctf_c linked `cicero`, whose TUs are all Rust now
    and export no C++ symbols, and failed on `operator new(.., CicNoThrow const&)`."""
    conditional: dict[int, tuple[str, list[str]]] = {}
    lists = source_lists(cml, conditional=conditional)
    inline = inline_sources(cml)
    interface = interface_sources(cml)
    for target, entries in interface.items():
        lists[f"{target}_SOURCE"] = entries
    if not lists and not inline:
        raise OracleError(
            "no `# x.c  # replaced by Rust` lines: nothing flipped, nothing to oracle"
        )
    cmds = commands(cml)
    oracle: dict[str, str] = {t: f"{t}_c" for t in [*inline, *interface]}
    for cmd in cmds:  # targets built from a flipped list
        if cmd.name in ("add_executable", "add_library"):
            words = _words(cmd.args)
            if any(f"${{{v}}}" in w for w in words[1:] for v in lists):
                oracle[words[0]] = f"{words[0]}_c"
    if not oracle:
        raise OracleError(f"no add_executable/add_library uses the flipped list(s) {sorted(lists)}")
    gone = _defined_targets(cml) - _defined_targets(current) if current is not None else set()
    grew = True
    while grew:  # ... and targets linking one of them
        grew = False
        for cmd in cmds:
            words = _words(cmd.args)
            if cmd.name == "target_link_libraries":
                if words and words[0] not in oracle and any(w in oracle for w in words[1:]):
                    oracle[words[0]] = f"{words[0]}_c"
                    grew = True
            elif _target_of(cmd) in oracle:
                # ... and the removed OBJECT libraries they consume.
                for m in re.finditer(r"\$<TARGET_OBJECTS:(\w+)>", cmd.args):
                    if m.group(1) in gone and m.group(1) not in oracle:
                        oracle[m.group(1)] = f"{m.group(1)}_c"
                        grew = True

    # A list the oracle names that the flip did NOT touch is copied too: the cargo flip
    # deletes `list(APPEND PCH_SKIP_SOURCE .._stubs.c)` along with the sources, so imagehlp_c
    # read an empty ${PCH_SKIP_SOURCE}, lost spec2def's stubs, and failed to link.
    every = source_lists(cml, all_lists=True, conditional=conditional)
    used = {
        v
        for cmd in cmds
        if _target_of(cmd) in oracle
        for v in re.findall(r"\$\{(\w+)\}", cmd.args)
        if v in every and v not in lists
    }
    lists = {**lists, **{v: every[v] for v in used}}
    # ... and, transitively, a list one of THOSE names: rpcrt4's PCH_SKIP_SOURCE holds
    # ${RPCRT4_SEH_SOURCE}, which the flip emptied, so the oracle lost cstub.c, ndr_stubless.c
    # and rpc_server.c while still configuring and linking (the C was simply absent).
    grew = True
    while grew:
        grew = False
        for entries in list(lists.values()):
            for e in entries:
                for v in re.findall(r"\$\{(\w+)\}", e):
                    if v in every and v not in lists:
                        lists[v] = every[v]
                        grew = True

    defined = _defined_targets(cml)

    own = {t.lower() for t in oracle}

    def foreign_rust(word: str) -> bool:
        """Another crate's Rust the C itself linked: rshell's pre-flip C took CMenuBand from
        `${MENUBAND_RUST_LIB}` (after `add_dependencies(rshell rust_menuband)`), and without it
        rshell_c cannot link RSHELL_CStartMenu_CreateInstance. Only the two spellings of a
        crate's library are judged; the module's own (`${x_rust_LIB}`, `rust_x_rust`) names
        one of its targets and still goes."""
        m = re.fullmatch(r"\$\{(\w+?)_RUST_LIB\}|rust_(\w+)", word, re.I)
        if not m:
            return False
        name = (m.group(1) or m.group(2)).lower()
        return not own & set(re.split(r"[_-]", name))

    def rewrite(word: str) -> str | None:
        if _RUST_WORD.search(word):
            return word if foreign_rust(word) else None
        for v in lists:
            word = word.replace(f"${{{v}}}", f"${{{v}_C_ORACLE}}")
        # `$<TARGET_OBJECTS:x>` / `$<TARGET_PROPERTY:x,..>` of an oracled target name its _c.
        word = _GENEX_TARGET.sub(lambda m: m.group(1) + oracle.get(m.group(2), m.group(2)), word)
        if word in foreign and word not in defined:
            return f"{word}_c"
        return oracle.get(word, word)

    body: list[str] = []
    for index, cmd in enumerate(cmds):
        if cmd.name in _CONTROL:
            body.append(f"{cmd.name}({cmd.args.strip()})")
            continue
        if index in conditional:
            var, entries = conditional[index]
            if var in lists and entries:
                body.append(f"list(APPEND {var}_C_ORACLE {' '.join(entries)})")
            continue
        target = _target_of(cmd)
        if cmd.name == "set_source_files_properties" and any(
            f"${{{v}}}" in cmd.args for v in lists
        ):
            # Per-SOURCE configuration of a copied list names no target, so the target filter
            # below dropped it: rpcrt4's oracle compiled its RPC-contract TUs without
            # _USE_NATIVE_SEH, i.e. with every __EXCEPT dead -- not the C that shipped.
            words = [r for w in _words(cmd.args) if (r := rewrite(w)) is not None]
            body.append(f"{cmd.name}({' '.join(words)})")
            continue
        if cmd.name in _SKIP or cmd.name.startswith("rust_") or target not in oracle:
            continue
        raw = _words(cmd.args)
        if cmd.name == "add_idl_reg_scripts" and len(raw) > 2 and raw[1] in _REG_SUFFIX:
            # The module's own call already generates <idl><suffix>.o under the custom target
            # <module><suffix>; a second call declares the same OUTPUT and CMake refuses the
            # whole configure (sti, wmiutils). The oracle links the object the module made.
            suffix = _REG_SUFFIX[raw[1]]
            objs = " ".join(
                f"${{CMAKE_CURRENT_BINARY_DIR}}/{Path(i).stem}{suffix}.o" for i in raw[2:]
            )
            body.append(f"target_sources({oracle[target]} PRIVATE {objs})")
            body.append(f"add_dependencies({oracle[target]} {target}{suffix})")
            continue
        words = [r for w in raw if (r := rewrite(w)) is not None]
        if cmd.name == "add_library" and target in interface and words[1:] == ["INTERFACE"]:
            # The C library the INTERFACE one replaced: static, over its orphaned TUs.
            words = [words[0], "STATIC", f"${{{target}_SOURCE_C_ORACLE}}"]
        if cmd.name in ("add_executable", "add_library"):
            at = 2 if len(words) > 1 and words[1] in ("STATIC", "SHARED", "MODULE", "OBJECT") else 1
            # add_executable's own keywords precede EXCLUDE_FROM_ALL and the sources: testgui's
            # `add_executable(testgui WIN32 ..)` became `testgui_c EXCLUDE_FROM_ALL testgui.c
            # WIN32`, and CMake looked for a source file named WIN32.
            while at < len(words) and words[at] in ("WIN32", "MACOSX_BUNDLE"):
                at += 1
            if "EXCLUDE_FROM_ALL" not in words:
                words.insert(at, "EXCLUDE_FROM_ALL")
            if target in inline:
                words[at + 1 : at + 1] = inline[target]
        elif len(words) < len(raw) and not [
            w for w in words[1:] if w not in ("PUBLIC", "PRIVATE", "INTERFACE")
        ]:
            # Only Rust pieces were configured (add_dependencies(x rust_x)). A command that
            # takes the target ALONE is real configuration: comctl32's oracle dropped
            # set_wine_module_FIXME(comctl32) this way and lost Wine's ARRAY_SIZE.
            continue
        if cmd.name == "set_target_properties" and "OUTPUT_NAME" in words:
            # cmd_help's `OUTPUT_NAME "help"` copied as-is: two rules generated help.exe and
            # ninja refused the whole tree. The oracle's file is suffixed like its target.
            at = words.index("OUTPUT_NAME") + 1
            if at < len(words):
                q = words[at].endswith('"')
                words[at] = words[at][:-1] + '_c"' if q else words[at] + "_c"
        body.append(f"{cmd.name}({' '.join(words)})")
    body = _prune_empty_ifs(body)
    head = [
        "# GENERATED by `python -m rustconv.c_oracle` -- do not edit; re-run it after the",
        "# CMakeLists changes. The module's pre-flip C as "
        + ", ".join(sorted(oracle.values()))
        + ":",
        "# the runtime oracle the Rust is diffed against (tools/payloads/modrun). Built only",
        "# on request (`ninja <target>_c`), never shipped.",
    ]
    # Dependency order, then by name: CMake expands ${X} when set() runs, so a list naming
    # another must come after it (PCH_SKIP_SOURCE after RPCRT4_SEH_SOURCE, not before).
    order: list[str] = []

    def visit(v: str) -> None:
        if v in order:
            return
        order.append("")  # placeholder against a cycle
        for e in lists[v]:
            for w in re.findall(r"\$\{(\w+)\}", e):
                if w in lists and w != v:
                    visit(w)
        order.remove("")
        order.append(v)

    for v in sorted(lists):
        visit(v)
    for v, entries in ((v, lists[v]) for v in order):
        head.append(f"set({v}_C_ORACLE")
        head += [f"    {rewrite(e) or e}" for e in entries]
        head.append(")")
    return "\n".join(head + body) + "\n"


def _prune_empty_ifs(lines: list[str]) -> list[str]:
    changed = True
    while changed:
        changed = False
        for i in range(len(lines) - 1):
            a, b = lines[i].split("(")[0], lines[i + 1].split("(")[0]
            if a in ("if", "elseif", "else") and b in ("elseif", "else", "endif"):
                if a == "if" and b == "endif":
                    del lines[i : i + 2]
                elif a != "if":
                    del lines[i]
                else:
                    continue
                changed = True
                break
    return lines


def _rust_root(module_dir: Path) -> Path:
    """sdk/lib/rust of the checkout `module_dir` is in."""
    return Path(_git(module_dir, "rev-parse", "--show-toplevel").strip()) / "sdk/lib/rust"


def _git(cwd: Path, *args: str) -> str:
    cp = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)
    if cp.returncode:
        raise OracleError(f"git {' '.join(args)}: {cp.stderr.strip()}")
    return cp.stdout


def pre_cargo(cml_path: Path) -> str:
    """The CMakeLists text from before the module went to `add_cargo_module`: the parent of
    the oldest commit that changed how often that string occurs in the file."""
    where = cml_path.resolve().parent
    rel = _git(where, "ls-files", "--full-name", cml_path.name).strip()
    shas = _git(
        where, "log", "--reverse", "--format=%H", "-S", "add_cargo_module", "--", cml_path.name
    )
    if not rel or not shas.split():
        # The walk reads HISTORY. A working tree that already says add_cargo_module while
        # HEAD's copy does not is an uncommitted flip or an unfinished merge, not a module
        # born cargo, and the answer is to commit first. A lane once read the old "born
        # cargo?" guess, mid-merge, as a defect in the tool.
        try:
            committed = _git(where, "show", f"HEAD:{rel}") if rel else ""
        except OracleError:
            committed = ""
        if "add_cargo_module" not in committed:
            raise OracleError(
                f"{cml_path}: add_cargo_module is in the working tree but not in HEAD's copy "
                "(an uncommitted change or an unfinished merge): commit it, then re-run"
            )
        raise OracleError(f"{cml_path}: no commit introduced add_cargo_module (born cargo?)")
    try:
        return _git(where, "show", f"{shas.split()[0]}^:{rel}")
    except OracleError:
        raise OracleError(f"{cml_path}: born in cargo form, no C build to oracle") from None


_ONE_LINE_TARGET = re.compile(r"^(\s*)(add_executable|add_library)\(([^()#]*)\)\s*$")


def reflip(old: str, cml: str, *, split_one_line: bool = False) -> str:
    """`old` with the TUs `cml` marks flipped commented out the same way. A module flipped and
    moved to cargo in ONE commit (cscript) has no flipped line before that commit: its text is
    the plain C build, and this is the flip the cargo commit made."""
    flipped = {f.group(1) for line in cml.splitlines() if (f := _FLIPPED.match(line))}
    live = _defined_targets(cml)  # still built from its own sources: not the cargo flip's
    out = []
    for line in old.splitlines():
        one = _ONE_LINE_TARGET.match(line)
        if (
            split_one_line
            and one
            and flipped & set(one.group(3).split()[1:])
            and one.group(3).split()[0] not in live
        ):
            # `add_executable(tftpd tftpd.cpp)`: a pre-cargo text with the whole source list on
            # the command's own line, which the per-line pass below cannot mark. Split it one
            # entry per line. Only for the cargo path, and only for a target the cargo flip
            # REMOVED: dinput's live `add_library(dinput_data_formats data_formats.c)` is
            # still built from its own source, and all_flipped's pre-flip text keeps
            # one-line targets unmarked, as the flip itself leaves them.
            indent, cmd, args = one.group(1), one.group(2), one.group(3).split()
            out.append(f"{indent}{cmd}({args[0]}")
            for word in args[1:]:
                mark = f"# {word}  # replaced by Rust" if word in flipped else word
                out.append(f"{indent}    {mark}")
            out.append(f"{indent})")
            continue
        entry = line.strip().rstrip(")").strip()
        if entry in flipped and not line.lstrip().startswith("#"):
            indent = line[: len(line) - len(line.lstrip())]
            closes = line.rstrip().endswith(")")
            line = f"{indent}# {entry}  # replaced by Rust"
            if closes:
                # The list's `)` on a line of its own: after the comment it would be part of
                # it, and the list never closes (imagehlp's `modify.c)`, its last entry).
                out.append(line)
                line = f"{indent})"
        out.append(line)
    # A TU flipped BEFORE the text being reflipped was written has no source-list entry to
    # mark: jscript's decode.c was already Rust (linked as `${JSCRIPT_RUST_LIB}`, a Rust
    # piece the oracle drops) when it went to cargo, so jscript_c linked without
    # decode_source. Put it back, flipped, at the head of the first flipped list.
    named = {f.group(1) for ln in old.splitlines() if (f := _FLIPPED.match(ln))}
    for ln in old.splitlines():
        if not ln.lstrip().startswith("#"):
            named |= set(re.findall(r"[\w./${}-]+", ln))
    missing = sorted(flipped - named)
    first = next((i for i, ln in enumerate(out) if _FLIPPED.match(ln)), None)
    if missing and first is not None:
        indent = out[first][: len(out[first]) - len(out[first].lstrip())]
        out[first:first] = [f"{indent}# {m}  # replaced by Rust" for m in missing]
    return "\n".join(out) + "\n"


_SOURCE_NAME = re.compile(r"^[\w.+-]+\.(?:c|cc|cpp|cxx|s|S|asm|idl|rc|l|y)$")
_GRAMMAR_RULE = re.compile(r"^\s*(FLEX_TARGET|BISON_TARGET)\(\s*(\w+)\s+([\w.+-]+)")


def drop_deleted(text: str, module_dir: Path) -> str:
    """`text` without the sources an upstream sync DELETED from `module_dir`.

    The cargo path replays the pre-cargo CMakeLists, which still lists every TU the module
    had then. msxml3's wine-11.23 sync deleted xmlelem.c and the xslpattern grammar, and the
    oracle went on naming them -- a source CMake cannot find fails the whole configure, even
    for a target built only on request. Only a bare file name absent from the module dir is
    dropped, together with the FLEX_TARGET/BISON_TARGET whose input is gone and every
    `${FLEX_x_OUTPUTS}` / `${BISON_x_OUTPUTS}` (and ADD_FLEX_BISON_DEPENDENCY) naming one."""
    gone_rules: set[str] = set()
    for line in text.splitlines():
        m = _GRAMMAR_RULE.match(line)
        if m and not (module_dir / m.group(3)).exists():
            gone_rules.add(m.group(2))
    out = []
    for line in text.splitlines():
        m = _GRAMMAR_RULE.match(line)
        if m and m.group(2) in gone_rules:
            continue
        if (
            gone_rules
            and re.search(r"ADD_FLEX_BISON_DEPENDENCY\(\s*(\w+)\s+(\w+)", line)
            and set(re.findall(r"\w+", line.split("(", 1)[1])) & gone_rules
        ):
            continue
        flipped = _FLIPPED.match(line)
        entry = flipped.group(1) if flipped else line.strip().rstrip(")").strip()
        closes = not flipped and line.rstrip().endswith(")")
        if _SOURCE_NAME.match(entry) and not (module_dir / entry).exists():
            if closes:
                out.append(line[: len(line) - len(line.lstrip())] + ")")
            continue
        kept = line
        for rule in gone_rules:
            kept = re.sub(rf"\s*\$\{{(?:FLEX|BISON)_{rule}_OUTPUTS\}}", "", kept)
        if kept != line and not kept.strip():
            continue  # the line named only a removed grammar's outputs
        out.append(kept)
    return "\n".join(out) + "\n"


def all_flipped(cml: str) -> str:
    """`cml` as its full flip would leave it: every TU of every source list (and of every
    `add_executable`/`add_library` itself) commented out as replaced by Rust.

    The pre-flip oracle. A module paid for as one big translation (wined3d, 86K lines) wants
    its oracle wired, staged and shown to agree with itself BEFORE the purchase; once the
    flip lands both sides of a suite would otherwise load the same Rust DLL and agree
    vacuously. Marking every TU yields exactly the text the real flip's oracle will be, so
    the regeneration `port flip` runs is a no-op."""
    tus = {
        w
        for cmd in commands(cml)
        if cmd.name in ("list", "set", "add_executable", "add_library")
        for w in _words(cmd.args)
        # `${DINPUT_SOURCE_FOLDER}/config.c`: dinput8 compiles dinput's sources by a variable.
        if re.fullmatch(r"(?:\$\{\w+\}/)?[\w./-]+\.(?:c|cc|cpp|cxx)", w)
        and not Path(w).name.startswith("rust_")
    }
    marks = "\n".join(f"# {t}  # replaced by Rust" for t in sorted(tus))
    return reflip(cml, marks)


_STATIC_ORACLE = re.compile(r"^add_library\((\w+)_c\s+(?:STATIC|OBJECT)\b", re.M)


def foreign_oracles(module_dir: Path) -> frozenset[str]:
    """Static/OBJECT libraries some module's c_oracle.cmake oracles, by their shipped name
    (tracked or not yet committed: a new oracle is untracked until its commit)."""
    probe = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], cwd=module_dir, capture_output=True, text=True
    )
    if probe.returncode != 0 and "not a git repository" in probe.stderr:
        return frozenset()  # a module outside any checkout (a test's tmp dir): no siblings
    files = _git(
        module_dir,
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "--full-name",
        ":/*c_oracle.cmake",
    ).split()
    root = Path(_git(module_dir, "rev-parse", "--show-toplevel").strip())
    return frozenset(
        m.group(1)
        for f in files
        if (root / f).is_file()
        for m in _STATIC_ORACLE.finditer((root / f).read_text())
    )


_CARGO_MODULE = re.compile(r"add_cargo_module\(\s*(\w+)\s+([\w-]+)")
_CELL_IMPORT = re.compile(r'\.(delay_)?import_lib\(\s*"[^"]+"\s*,\s*"[^"]+"\s*,\s*"([^"]+)"\s*\)')


def cell_imports(cml: str, rust_root: Path) -> tuple[str, list[str], list[str]] | None:
    """(target, imports, delay imports) as the module's cargo cell links them, or None.

    Once a module is cargo-linked its CMakeLists no longer says what it imports: the cell's
    build.rs does, and it is the list a Wine sync edits (crypt32 at wine-11.19 gained ncrypt
    and rpcrt4). The oracle is generated from the pre-cargo CMakeLists, frozen at the flip,
    so without this it kept the old list and stopped linking the moment the C needed more."""
    m = _CARGO_MODULE.search(cml)
    if not m:
        return None
    build = rust_root / m.group(2) / "build.rs"
    if not build.is_file():
        raise OracleError(f"{m.group(1)}: cargo cell {build} not found")
    imports: list[str] = []
    delay: list[str] = []
    for d, name in _CELL_IMPORT.findall(build.read_text()):
        (delay if d else imports).append(name)
    return m.group(1), imports, delay


# What a cargo cell links for the RUST side's own runtime, never because the C needed it:
# 23 cells add ntdll and 12 add kernel32_vista that their pre-flip C link did not name.
RUST_RUNTIME_IMPORTS = frozenset({"ntdll", "kernel32_vista"})


def apply_cell_imports(text: str, target: str, imports: list[str], delay: list[str]) -> str:
    """`text` with the cell's imports that the oracle `<target>_c` lacks appended to its lines.

    Only additions: the generated lists are how cmake linked this C, and the cell spells some
    names its own way (`winspool` for `winspool.drv`) and adds RUST_RUNTIME_IMPORTS. So an
    unchanged module's oracle is unchanged, and a Wine sync that adds an import to the cell
    reaches the C copy too."""
    lines = text.split("\n")

    def at(kind: str) -> int | None:
        pat = re.compile(rf"^\s*{kind}\(\s*{re.escape(target)}_c\b")
        hits = [i for i, line in enumerate(lines) if pat.match(line)]
        return hits[0] if hits else None

    have: set[str] = set()
    for kind in ("add_importlibs", "add_delay_importlibs"):
        i = at(kind)
        if i is not None:
            body = lines[i].split("(", 1)[1].rsplit(")", 1)[0].split()[1:]
            have |= {w.removesuffix(".drv") for w in body}
    for kind, names in (("add_importlibs", imports), ("add_delay_importlibs", delay)):
        extra = [n for n in names if n not in have and n not in RUST_RUNTIME_IMPORTS]
        if not extra:
            continue
        i = at(kind)
        if i is None:
            anchor = at("add_importlibs")
            if anchor is None:
                raise OracleError(f"{target}_c has no add_importlibs line to extend")
            lines.insert(anchor, f"{kind}({target}_c {' '.join(extra)})")
        else:
            head, tail = lines[i].rsplit(")", 1)
            lines[i] = f"{head} {' '.join(extra)}){tail}"
    return "\n".join(lines)


def write(module_dir: Path, *, check: bool = False, pre_flip: bool = False) -> bool:
    """Write (or with check, compare) the module's oracle. True when already current.

    `pre_flip` oracles a module nothing of which is flipped yet (see all_flipped). Once its
    oracle is included, an unflipped CMakeLists keeps regenerating that way, so `--check`
    stays meaningful through the window between wiring the oracle and buying the Rust."""
    cml_path = module_dir / "CMakeLists.txt"
    cml = cml_path.read_text()
    text = (
        drop_deleted(reflip(pre_cargo(cml_path), cml, split_one_line=True), module_dir)
        if "add_cargo_module(" in cml
        else cml
    )
    unflipped = not source_lists(text) and not inline_sources(text)
    if unflipped and (pre_flip or f"include({ORACLE_FILE})" in cml):
        text = all_flipped(text)
    want = generate(text, cml, foreign_oracles(module_dir))
    cell = cell_imports(cml, _rust_root(module_dir)) if _CARGO_MODULE.search(cml) else None
    if cell:
        want = apply_cell_imports(want, *cell)
    path = module_dir / ORACLE_FILE
    current = path.is_file() and path.read_text() == want and f"include({ORACLE_FILE})" in cml
    if check or current:
        return current
    path.write_text(want)
    if f"include({ORACLE_FILE})" not in cml:
        cml_path.write_text(cml.rstrip("\n") + "\n\n" + INCLUDE_LINE + "\n")
    return False


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument(
        "module", nargs="+", type=Path, help="module directory (holding CMakeLists.txt)"
    )
    ap.add_argument("--check", action="store_true", help="exit 1 if an oracle is missing or stale")
    ap.add_argument(
        "--pre-flip",
        action="store_true",
        help="oracle a module before its flip: the C it ships now, as the full flip will leave it",
    )
    args = ap.parse_args(argv)
    stale = 0
    for module in args.module:
        try:
            ok = write(module, check=args.check, pre_flip=args.pre_flip)
        except OracleError as e:
            print(f"c_oracle: {module}: {e}", file=sys.stderr)
            return 1
        if args.check and not ok:
            print(f"c_oracle: {module}/{ORACLE_FILE} is missing or stale", file=sys.stderr)
            stale += 1
        elif not args.check:
            print(f"c_oracle: {module}/{ORACLE_FILE} {'current' if ok else 'written'}")
    return 1 if stale else 0


if __name__ == "__main__":
    raise SystemExit(main())
