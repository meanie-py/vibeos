"""Unit tests for tools/flipped_upstream_drift.py's pure parts (the git walk is not mocked)."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flipped_upstream_drift as f


@pytest.fixture(autouse=True)
def _no_table(monkeypatch):
    """The table is the real tree's; a test that needs one calls the function it saved."""
    monkeypatch.setattr(f, "c_map", lambda: ({}, {}))


_c_map = f.c_map


def test_comment_and_blank_lines_are_cosmetic_but_code_is_not():
    assert f._COMMENT_LINE_RE.match(" * Copyright 2026 someone")
    assert f._COMMENT_LINE_RE.match("    // a note")
    assert f._COMMENT_LINE_RE.match("/* header */")
    assert f._COMMENT_LINE_RE.match("")
    assert not f._COMMENT_LINE_RE.match("    case WM_APPCOMMAND:")
    assert not f._COMMENT_LINE_RE.match("    x = 1; /* trailing comments keep the code */")


def test_tiers_put_the_shell_first_and_wine_synced_dlls_last(monkeypatch):
    monkeypatch.setattr(f, "_WINE_SYNCED", {"dll/win32/ole32"})
    assert f.tier("base/shell/explorer/taskswnd.cpp") == 1
    assert f.tier("dll/win32/syssetup/wizard.c") == 1
    assert f.tier("win32ss/user/user32/windows/menu.c") == 1
    assert f.tier("drivers/input/mouclass/mouclass.c") == 2
    assert f.tier("ntoskrnl/ps/job.c") == 3
    assert f.tier("win32ss/gdi/ntgdi/dibobj.c") == 3
    assert f.tier("boot/freeldr/freeldr/disk/disk.c") == 4
    assert f.tier("dll/win32/ole32/moniker.c") == 5


def test_regenerating_the_doc_keeps_each_rows_status_and_owner(tmp_path, monkeypatch):
    monkeypatch.setattr(f, "REPO", tmp_path)
    monkeypatch.setattr(f, "_WINE_SYNCED", set())
    doc = tmp_path / "queue.md"
    row = {
        "c": "base/shell/explorer/taskswnd.cpp",
        "rs": ["sdk/lib/rust/explorer-rust/src/explorer/taskswnd.rs"],
        "dated": "rust",
        "commits": [("aba47033dd2" + "0" * 29, 85)],
        "cosmetic": 0,
        "lines": 85,
    }
    f.emit_doc(doc, [row], "539b424a612")
    text = doc.read_text()
    assert "| `base/shell/explorer/taskswnd.cpp` |" in text and "aba47033dd2" in text
    doc.write_text(text.replace("| rust |  |  |", "| rust | REAL (owed) | CRT |"))
    f.emit_doc(doc, [row], "539b424a612")
    assert "| rust | REAL (owed) | CRT |" in doc.read_text()


def test_a_commit_the_rust_cites_as_ported_leaves_the_queue(tmp_path, monkeypatch):
    # user32 edit.rs, 2026-12-12: its history cites the Wine 11.11 resync it hand-ported,
    # its text cites 1dc2e6de728; 19b19ec3056 (cited nowhere) really was missing.
    monkeypatch.setattr(f, "REPO", tmp_path)
    (tmp_path / "edit.rs").write_text(
        "// upstream 1dc2e6de728: past line 32767\nx = 0x1234567890;\n"
    )
    log = "user32-rust edit: port the Wine 11.11 resync (upstream 39fee16a692) by hand\n"
    monkeypatch.setattr(f, "git", lambda *a: log if a[0] == "log" else "")
    claimed = f.cited(["edit.rs"])
    assert f.is_cited("39fee16a69208687ca59e8cb2ae5bcdee18b070a", claimed)
    assert f.is_cited("1dc2e6de728" + "0" * 29, claimed)
    assert not f.is_cited("19b19ec305637be14f8e42e32b073268cbac81be", claimed)
    # A numeric constant is not a citation.
    assert not f.is_cited("1234567890" + "0" * 30, claimed)


def test_a_cited_commit_is_marked_not_dropped(tmp_path, monkeypatch):
    # c0302a551d8 cited 39fee16a692 AND recorded its IME rework as owed: dropping cited
    # commits would have hidden a real gap.
    monkeypatch.setattr(f, "REPO", tmp_path)
    monkeypatch.setattr(f, "_WINE_SYNCED", set())
    sha = "39fee16a692" + "0" * 29
    row = {
        "c": "win32ss/user/user32/controls/edit.c",
        "rs": ["sdk/lib/rust/user32-rust/src/controls/edit.rs"],
        "dated": "rust",
        "commits": [(sha, 931), ("19b19ec3056" + "0" * 29, 5)],
        "cited": [sha],
        "cosmetic": 0,
        "lines": 936,
    }
    doc = tmp_path / "queue.md"
    f.emit_doc(doc, [row], "539b424a612")
    text = doc.read_text()
    assert "39fee16a692(cited) 19b19ec3056 |" in text
    assert "| 936 |" in text


def test_c_definitions_take_bodies_not_prototypes_calls_or_keywords():
    text = """
static HRESULT Proto(int a);
/* static int Commented(void) { } */
NTSTATUS
NTAPI
RtlThing(IN PVOID p,
         IN ULONG n)
{
    if (n) { Call(p); }
    return 0;
}
HRESULT STDMETHODCALLTYPE CFolder::get_ParentFolder(Folder **ppsf) { return S_OK; }
CFolder::~CFolder() {}
static const int table[] = { 1 };
"""
    assert f.c_definitions(text) == {"RtlThing", "CFolder::get_ParentFolder", "CFolder::~CFolder"}


def test_rust_definitions_skip_extern_declarations():
    text = """
extern "system" { fn HeapFree(h: HANDLE, f: DWORD, m: *mut c_void) -> BOOL; }
pub unsafe fn GetClassKeyName(a: u32) -> HRESULT { 0 }
impl CImage { fn Attach(&mut self) {} }
"""
    fns, impls = f.rust_definitions(text)
    assert fns == {"GetClassKeyName", "Attach"} and impls == {"CImage"}


def test_a_cpp_method_matches_each_ported_spelling():
    assert f.defines("CFolder::Items", {"CFolder_Items_body"}, set())
    assert f.defines("CFolder::Items", {"CFolder_Folder2_Items"}, set())
    assert f.defines("CImage::Attach", {"Attach"}, {"CImage"})
    assert not f.defines("CImage::Attach", {"Attach"}, set())
    assert not f.defines("Free", {"FreeAll"}, set())


def test_symbols_pick_the_owning_file_not_a_stray_same_named_helper():
    syms = {"OpenClassKey", "GetClassKeyName", "SHELL32_AssocGetFileDescription", "Reset"}
    index = {
        "q.rs": ({"OpenClassKey", "GetClassKeyName", "SHELL32_AssocGetFileDescription"}, set()),
        "other.rs": ({"Reset"}, set()),
        "none.rs": ({"Unrelated"}, set()),
    }
    assert f.files_defining(syms, index) == ["q.rs"]
    assert f.files_defining(set(), index) == []


def test_unlocated_flips_get_their_own_section_and_keep_their_claims(tmp_path, monkeypatch):
    monkeypatch.setattr(f, "REPO", tmp_path)
    monkeypatch.setattr(f, "_WINE_SYNCED", set())
    doc = tmp_path / "queue.md"
    gone = [
        {
            "c": "sdk/lib/rtl/foo.c",
            "crates": ["rtl-rust"],
            "dated": "UNLOCATED",
            "commits": [("ed51a5d1e22" + "0" * 29, 12)],
            "lines": 12,
        }
    ]
    f.emit_doc(doc, [], "539b424a612", gone)
    text = doc.read_text()
    assert "## UNLOCATED: no Rust found (1 files)" in text
    assert "| `sdk/lib/rtl/foo.c` | `rtl-rust` | ed51a5d1e22 | 12 |  |  |" in text
    doc.write_text(text.replace("| 12 |  |  |", "| 12 | mapped by hand | CRT |"))
    f.emit_doc(doc, [], "539b424a612", gone)
    assert "| 12 | mapped by hand | CRT |" in doc.read_text()


def test_a_flip_comment_naming_its_rs_is_the_owner(tmp_path, monkeypatch):
    """port cppapp writes `<Stem>_cpp_h.rs` and names it in the flip comment. The stem search
    knew neither, which hid rapps' certificate-pinning rework (7772194f8f2)."""
    monkeypatch.setattr(f, "REPO", tmp_path)
    rs = tmp_path / "sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs"
    rs.parent.mkdir(parents=True)
    rs.write_text("// rust\n")
    cm = tmp_path / "base/applications/rapps/CMakeLists.txt"
    cm.parent.mkdir(parents=True)
    cm.write_text(
        "# loaddlg.cpp  # replaced by Rust (sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs)\n"
    )
    c = "base/applications/rapps/loaddlg.cpp"
    (tmp_path / c).write_text("void f(void) {}\n")
    want = ["sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs"]
    assert f.rust_files(c, [cm.read_text()], {}, str) == (want, "rust")
    # Without the path in the comment, the crate search still finds `<stem>_cpp_h.rs`.
    cm.write_text("# loaddlg.cpp  # replaced by Rust (rapps-rust)\n")
    assert f.rust_files(c, [cm.read_text()], {}, str) == (want, "rust")


def test_a_block_header_names_the_crate_and_a_short_rs_path_the_owner(tmp_path, monkeypatch):
    """ntos.cmake's `ke/i386/` block: only its first line says whose Rust the files became."""
    monkeypatch.setattr(f, "REPO", tmp_path)
    rs = "sdk/lib/rust/ntoskrnl-rust/src/ke/i386/patpge.rs"
    (tmp_path / rs).parent.mkdir(parents=True)
    (tmp_path / rs).write_text("// rust\n")
    (tmp_path / "sdk/lib/rust/other-rust").mkdir()
    c = "ntoskrnl/ke/i386/patpge.c"
    block = (
        "# other.c (other-rust)\nlist(APPEND SOURCE\n"
        "  # ke/i386/ - replaced by Rust (ntoskrnl-rust/src/ke/i386/)\n"
        "  #ke/i386/cpu.c\n  #ke/i386/patpge.c\n"
    )
    assert f.rust_files(c, [block], {}, str) == ([rs], "rust")
    # A header above real CMake code belongs to another block.
    assert f.header_crates(c, block.replace("  #ke/i386/cpu.c", "  live.c")) == []
    line = "# ke/i386/patpge.c - replaced by Rust (ntoskrnl-rust/src/ke/i386/patpge.rs)\n"
    assert f.rust_files(c, [line], {}, str) == ([rs], "rust")
    assert f.rust_files("ntoskrnl/ke/i386/ge.c", [line], {}, str) == ([], "unlocated")


def test_a_targets_only_body_crate_is_searched_last(tmp_path, monkeypatch):
    """pciidex's flip block names the crate in its header comment, not beside each file."""
    monkeypatch.setattr(f, "REPO", tmp_path)
    for crate in ("pciidex-rust", "other-rust"):
        (tmp_path / "sdk/lib/rust" / crate).mkdir(parents=True)
    cmake = tmp_path / "CMakeLists.txt"
    cmake.write_text("#     chipset/hpt.c\nrust_cell(pciidex\n    BODY_CRATE pciidex-rust\n)\n")
    found = f.candidate_crates("chipset/hpt.c", [cmake.read_text()], {})
    assert [r.name for r in found] == ["pciidex-rust"]
    # Two targets in one file: nothing says which one owns the C.
    cmake.write_text(cmake.read_text() + "rust_cell(o\n    BODY_CRATE other-rust\n)\n")
    assert f.candidate_crates("chipset/hpt.c", [cmake.read_text()], {}) == []


def test_an_unlocated_flip_counts_changes_since_the_first_rust(monkeypatch):
    monkeypatch.setattr(f, "rust_files", lambda *_: ([], "unlocated"))
    monkeypatch.setattr(f, "candidate_crates", lambda *_: [])
    monkeypatch.setattr(f, "first_rust", lambda: "first")
    monkeypatch.setattr(f, "real_lines", lambda h, _c: {"real": 7, "cosmetic": 0}[h])
    revs = {"a.c": "real\ncosmetic", "b.c": "cosmetic", "c.c": ""}

    def git(*args):
        assert args[:3] == ("rev-list", "--no-merges", "first..base")
        return revs[args[-1]]

    monkeypatch.setattr(f, "git", git)
    row = f.drift(("CMakeLists.txt",), "a.c", "base", {})
    assert row and (row["commits"], row["lines"], row["cosmetic"]) == ([("real", 7)], 7, 1)
    assert f.drift(("CMakeLists.txt",), "b.c", "base", {}) is None
    assert f.drift(("CMakeLists.txt",), "c.c", "base", {}) is None


def _commit(repo, message, files):
    """Write (or, for None, delete) `files` and commit them; returns the commit."""
    for name, text in files.items():
        path = repo / name
        if text is None:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"]
    for args in (["add", "-A"], [*who, "commit", "-q", "--no-verify", "-m", message]):
        subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True)
    return f.git("rev-parse", "HEAD")


@pytest.fixture
def repo(tmp_path, monkeypatch):
    monkeypatch.setattr(f, "REPO", tmp_path)
    monkeypatch.setattr(f, "QUEUE", Path("queue.md"))
    monkeypatch.setattr(f, "_WINE_SYNCED", set())
    monkeypatch.setattr(f, "registry", dict)
    monkeypatch.setattr(
        f.cohab_census, "cmake_files", lambda: sorted(tmp_path.rglob("CMakeLists.txt"))
    )
    for cache in (f.first_rust, f.deleted_sources, f._CRATE_INDEX):
        cache.clear() if isinstance(cache, dict) else cache.cache_clear()
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True, capture_output=True)
    yield tmp_path
    f.first_rust.cache_clear()
    f.deleted_sources.cache_clear()
    f._CRATE_INDEX.clear()


def _run(monkeypatch, *argv):
    monkeypatch.setattr(sys, "argv", ["drift", "--upstream", "up", *argv])
    return f.main()


def test_a_row_survives_the_deletion_of_its_c_and_of_the_comment(repo, monkeypatch, capsys):
    """8d3c33ee41e deleted win32k's C; its files left the queue that day, and no test failed.
    Only the comment links this C to its crate, which isn't named after its directory."""
    body = "int KeInit(int a)\n{\n    return a;\n}\n"
    rust = "pub fn KeInit(a: i32) -> i32 {\n    a\n}\n"
    _commit(repo, "start", {"ke/cpu.c": body, "ke/CMakeLists.txt": "# cpu.c (kernel-rust)\n"})
    # Found by symbols: the file has another name, so the C's text is needed.
    _commit(repo, "port", {"sdk/lib/rust/kernel-rust/src/processor.rs": rust})
    fix = _commit(repo, "upstream fix", {"ke/cpu.c": body.replace("return a", "return a + 1")})
    subprocess.run(["git", "-C", str(repo), "branch", "up"], check=True, capture_output=True)
    assert _run(monkeypatch, "--doc", "queue.md") == 0
    before = [x for x in (repo / "queue.md").read_text().splitlines() if x.startswith("| `ke/")]
    assert len(before) == 1 and fix[:11] in before[0] and "| symbols |" in before[0]

    kept = f.git("rev-parse", "HEAD")
    _commit(repo, "retire the C", {"ke/cpu.c": None, "ke/CMakeLists.txt": "# all Rust\n"})
    for tag in ([], ["--c-tag", kept]):
        f.deleted_sources.cache_clear()
        assert _run(monkeypatch, "--doc", "queue.md", *tag) == 0
        after = [x for x in (repo / "queue.md").read_text().splitlines() if x.startswith("| `ke/")]
        assert after == before
    assert "1 of the sources are no longer in our tree" in capsys.readouterr().out


def test_c_on_disk_keeps_the_rust_its_deleted_comment_named(repo, monkeypatch):
    """The i386 kernel's removal deleted rosload.cmake; headless.c and headless.rs stayed."""
    body = "int EmsInit(int a)\n{\n    return a;\n}\n"
    note = "# ems.c  # replaced by Rust (loader-rust/src/serial.rs)\n"
    _commit(repo, "start", {"boot/ems.c": body, "boot/rosload.cmake": note})
    _commit(repo, "port", {"sdk/lib/rust/loader-rust/src/serial.rs": "pub fn ems_init() {}\n"})
    _commit(repo, "upstream fix", {"boot/ems.c": body.replace("return a", "return a + 1")})
    subprocess.run(["git", "-C", str(repo), "branch", "up"], check=True, capture_output=True)
    kept = f.git("rev-parse", "HEAD")

    _commit(repo, "retire the loader", {"boot/rosload.cmake": None})
    assert _run(monkeypatch, "--doc", "queue.md", "--c-tag", kept) == 0
    rows = [x for x in (repo / "queue.md").read_text().splitlines() if x.startswith("| `boot/")]
    assert len(rows) == 1 and "serial.rs" in rows[0] and "| rust |" in rows[0]


def test_a_queue_row_that_would_vanish_is_an_error_and_nothing_is_written(
    repo, monkeypatch, capsys
):
    _commit(repo, "start", {"a.c": "int a;\n", "sdk/lib/rust/x/lib.rs": "\n"})
    subprocess.run(["git", "-C", str(repo), "branch", "up"], check=True, capture_output=True)
    old = "| `ke/nowhere.c` | `x.rs` | abc | 3 | rust |  |  |\n"
    (repo / "queue.md").write_text(old)
    for argv in ([], ["--doc", "queue.md"]):
        assert _run(monkeypatch, *argv) == 2
        assert "ke/nowhere.c" in capsys.readouterr().err
    assert (repo / "queue.md").read_text() == old


def test_a_failing_git_or_an_unknown_tag_is_an_error_not_an_empty_answer(repo, monkeypatch, capsys):
    _commit(repo, "start", {"a.c": "int a;\n", "sdk/lib/rust/x/lib.rs": "\n"})
    assert _run(monkeypatch) == 2  # no such upstream
    subprocess.run(["git", "-C", str(repo), "branch", "up"], check=True, capture_output=True)
    assert _run(monkeypatch, "--c-tag", "no-such-tag") == 2
    assert "no-such-tag" in capsys.readouterr().err
    with pytest.raises(f.DriftError, match=r"gone\.c"):
        f.c_text("gone.c", None, "HEAD")


def test_third_party_and_comment_prose_are_left_out_but_counted(repo):
    _commit(repo, "start", {"a.c": "int a;\n"})
    upstream = {"a.c", "ke/lost.c", "sdk/lib/3rdparty/ft/b.c"}
    commented = {"gen_s.c": ["CMakeLists.txt"], "ke/lost.c": ["CMakeLists.txt"]}
    sources, third_party, prose = f.flipped_sources(
        commented, ["reg/r.c"], upstream, set(), ({"a.c"}, set())
    )
    assert sources == {"ke/lost.c": ("CMakeLists.txt",), "reg/r.c": ()}
    assert third_party == ["sdk/lib/3rdparty/ft/b.c"] and prose == ["gen_s.c"]


def test_c_on_disk_that_no_live_cmake_line_names_is_a_source(repo):
    """ntoskrnl/io/pnpmgr: on disk, compiled by nothing, mentioned by no comment."""
    files = ["io/pnp/devnode.c", "io/built.c", "net/built.c", "lib/x.c", "lib/y.c"]
    cmake = "add_library(a\n    built.c # devnode.c is Rust\n    ${XDIR}/x.c)\n"
    _commit(repo, "start", {**dict.fromkeys(files, "int a;\n"), "io/CMakeLists.txt": cmake})
    live = f.live_sources()
    assert live == ({"io/built.c"}, {"x.c"})
    sources, _, _ = f.flipped_sources({}, [], set(files), set(), live)
    # Not net/built.c's namesake; x.c's directory is a variable, so any x.c may be the one.
    assert list(sources) == ["io/pnp/devnode.c", "lib/y.c", "net/built.c"]


def test_the_table_locates_a_file_or_says_why_it_is_left_out(tmp_path, monkeypatch):
    # 2026-12-23: 327 files had no known Rust; 13 were real gaps, hidden among ntfs.sys,
    # PC-98 and files that had only moved.
    monkeypatch.setattr(f, "REPO", tmp_path)
    (tmp_path / "tools").mkdir()
    (tmp_path / "sdk/lib/rust/smss-rust/src").mkdir(parents=True)
    (tmp_path / "sdk/lib/rust/smss-rust/src/a.rs").write_text("")
    table = tmp_path / f.C_MAP
    table.write_text(
        '[located]\n"base/smss/a.c" = "smss-rust/src/a.rs"\n'
        '[left_out]\n"drivers/ntfs/" = "removed"\n"lib/guid.c" = "no code"\n'
    )
    _c_map.cache_clear()
    monkeypatch.setattr(f, "c_map", _c_map)
    try:
        located, reasons = f.c_map()
        assert f.rust_files("base/smss/a.c", [], {}, str) == (
            ["sdk/lib/rust/smss-rust/src/a.rs"],
            "map",
        )
        assert f.left_out("drivers/ntfs/mft.c", reasons) == "drivers/ntfs/"
        assert f.left_out("drivers/ntfs2/mft.c", reasons) is None
        assert f.left_out("lib/guid.cpp", reasons) is None
        sources = ["base/smss/a.c", "drivers/ntfs/mft.c"]
        assert f.unused_entries(located, reasons, sources) == ["lib/guid.c"]
        assert f.unused_entries(located, reasons, sources[1:]) == ["base/smss/a.c", "lib/guid.c"]

        table.write_text('[located]\n"base/smss/a.c" = "smss-rust/src/b.rs"\n[left_out]\n')
        _c_map.cache_clear()
        with pytest.raises(f.DriftError, match=r"b\.rs"):
            f.c_map()
    finally:
        _c_map.cache_clear()


def test_a_file_that_grew_or_came_with_a_merge_is_dated_from_its_creation(tmp_path, monkeypatch):
    # hal-rust's apic.rs and kbdlayouts-rust's kbd101a: no commit touches half of the file,
    # so both were listed as if no Rust had been found.
    monkeypatch.setattr(f, "REPO", tmp_path)

    def git(*args):
        who = ("-c", "user.name=t", "-c", "user.email=t@t")
        cmd = ("git", "-C", str(tmp_path), *who, *args)
        return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout.strip()

    git("init", "-q", "-b", "main")
    grew = tmp_path / "grew.rs"
    commits = []
    for lines in (4, 7, 11, 16):
        grew.write_text("".join(f"line {n}\n" for n in range(lines)))
        git("add", ".")
        git("commit", "-qm", f"{lines} lines")
        commits.append(git("rev-parse", "HEAD"))
    assert f.port_point("grew.rs") == commits[0]

    git("checkout", "-qb", "side")
    git("commit", "-q", "--allow-empty", "-m", "side")
    git("checkout", "-q", "main")
    git("merge", "-q", "--no-ff", "--no-commit", "side")
    (tmp_path / "merged.rs").write_text("one\ntwo\n")
    git("add", ".")
    git("commit", "-qm", "merge")
    assert f.port_point("merged.rs") == git("rev-parse", "HEAD")
