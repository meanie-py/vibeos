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
    gone = [{"c": "sdk/lib/rtl/foo.c", "crates": ["rtl-rust"], "dated": "UNLOCATED"}]
    f.emit_doc(doc, [], "539b424a612", gone)
    text = doc.read_text()
    assert "## UNLOCATED: no Rust found (1 files)" in text
    assert "| `sdk/lib/rtl/foo.c` | `rtl-rust` |  |  |" in text
    doc.write_text(text.replace("| `rtl-rust` |  |  |", "| `rtl-rust` | mapped by hand | CRT |"))
    f.emit_doc(doc, [], "539b424a612", gone)
    assert "| `rtl-rust` | mapped by hand | CRT |" in doc.read_text()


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
    assert f.rust_files(c, "base/applications/rapps/CMakeLists.txt", {}) == (want, "rust")
    # Without the path in the comment, the crate search still finds `<stem>_cpp_h.rs`.
    cm.write_text("# loaddlg.cpp  # replaced by Rust (rapps-rust)\n")
    assert f.rust_files(c, "base/applications/rapps/CMakeLists.txt", {}) == (want, "rust")
