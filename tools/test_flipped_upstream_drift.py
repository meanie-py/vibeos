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


def test_a_flip_comment_naming_its_rs_is_the_owner(tmp_path, monkeypatch):
    """port cppapp writes `<Stem>_cpp_h.rs` and names it in the flip comment. The stem search
    knew neither, so every C++ app came out `?` and dated by cmake, which hid rapps'
    certificate-pinning rework."""
    monkeypatch.setattr(f, "REPO", tmp_path)
    rs = tmp_path / "sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs"
    rs.parent.mkdir(parents=True)
    rs.write_text("// rust\n")
    cm = tmp_path / "base/applications/rapps/CMakeLists.txt"
    cm.parent.mkdir(parents=True)
    cm.write_text(
        "list(APPEND SOURCE\n"
        "# loaddlg.cpp  # replaced by Rust (sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs)\n"
        ")\n"
    )
    c = "base/applications/rapps/loaddlg.cpp"
    assert f.rust_files(c, "base/applications/rapps/CMakeLists.txt", {}) == [
        "sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs"
    ]
    # Without the path in the comment, the crate search still finds `<stem>_cpp_h.rs`.
    cm.write_text("# loaddlg.cpp  # replaced by Rust (rapps-rust)\n")
    assert f.rust_files(c, "base/applications/rapps/CMakeLists.txt", {}) == [
        "sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs"
    ]
