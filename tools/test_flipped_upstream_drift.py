"""Unit tests for tools/flipped_upstream_drift.py's pure parts (the git walk is not mocked)."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flipped_upstream_drift as f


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


def test_a_cmake_dated_row_dates_from_the_flip_not_the_last_comment_edit(tmp_path, monkeypatch):
    # rtl's locale.c: splitting its neighbour onto its own line re-dated the row to that day.
    import subprocess

    def run(*a):
        subprocess.run(["git", "-C", str(tmp_path), *a], check=True, capture_output=True)

    run("init", "-q")
    run("config", "user.email", "t@t")
    run("config", "user.name", "t")
    for text in (
        "    locale.c\n",  # compiled
        "    # condvar.c / locale.c — replaced by Rust\n",  # the flip
        "    # condvar.c — replaced by Rust\n    # locale.c — replaced by Rust\n",  # an edit
    ):
        (tmp_path / "CMakeLists.txt").write_text(text)
        run("add", "CMakeLists.txt")
        run("commit", "-qm", "x")
    monkeypatch.setattr(f, "REPO", tmp_path)
    newest_first = f.git("log", "--format=%H", "--", "CMakeLists.txt").split()
    assert f.cmake_point("CMakeLists.txt", "locale.c") == newest_first[1]
