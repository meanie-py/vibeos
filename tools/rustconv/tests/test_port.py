"""rustconv port: the hand-offs it automates are idempotent and land where they should."""

import json
import shutil
from pathlib import Path

import pytest

from rustconv import port

SCRIPT = """case "$DRIVER" in
  alpha)
    USERMODE=1
    DRIVER_DIR="${SRC}/dll/win32/alpha"
    ;;
  *) echo "unknown driver: $DRIVER" >&2; exit 2 ;;
esac
"""

ARM = """  beta)
    USERMODE=1
    DRIVER_DIR="${SRC}/base/setup/lib"
    ;;
"""


def test_profile_arm_is_inserted_before_the_default_and_replaced_in_place():
    once = port.upsert_profile_arm(SCRIPT, ARM, "beta")
    assert once.index("  beta)") < once.index("  *) echo")
    assert once.count("  alpha)") == 1
    # idempotent: the same arm again changes nothing
    assert port.upsert_profile_arm(once, ARM, "beta") == once
    # a re-derived arm REPLACES the old one rather than adding a second
    changed = port.upsert_profile_arm(once, ARM.replace("base/setup/lib", "base/setup/x"), "beta")
    assert (
        changed.count("  beta)") == 1 and "base/setup/x" in changed and "setup/lib" not in changed
    )


def test_a_multi_island_arm_is_replaced_not_appended_again():
    multi = ARM.replace("  beta)", "  beta|beta-types_1)")
    script = port.upsert_profile_arm(SCRIPT, multi, "beta")
    script = script.replace("  *) echo", multi + "  *) echo")  # the duplicate derives left
    once = port.upsert_profile_arm(script, ARM, "beta")
    assert once.count("  beta)") == 1 and "beta|beta-types_1" not in once
    assert once.count("  alpha)") == 1


def test_a_dead_ifndef_reactos_case_arm_is_dropped(tmp_path):
    c = tmp_path / "m.c"
    c.write_text(
        "BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r)\n{\n    switch (reason)\n    {\n"
        "#ifndef __REACTOS__\n        case DLL_WINE_PREATTACH:\n            return FALSE;\n#endif\n"
        "        case DLL_PROCESS_ATTACH:\n            hcpl = h;\n    }\n    return TRUE;\n}\n"
    )
    rs = tmp_path / "m.rs"
    rs.write_text(
        "fn DllMain(reason: DWORD) -> BOOL {\n    match reason {\n"
        "        DLL_WINE_PREATTACH => {\n            return FALSE;\n        }\n"
        "        DLL_PROCESS_ATTACH | DLL_WINE_PREATTACH => {\n            hcpl = h;\n        }\n"
        "        _ => {}\n    }\n    return TRUE;\n}\n"
    )
    assert port._drop_dead_arms(rs, c) == ["DLL_WINE_PREATTACH", "DLL_WINE_PREATTACH"]
    out = rs.read_text()
    assert "DLL_WINE_PREATTACH" not in out and "return FALSE" not in out
    assert "        DLL_PROCESS_ATTACH => {" in out
    assert port._drop_dead_arms(rs, c) == []


_PREATTACH_C = (
    "BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r)\n{\n    switch (reason)\n    {\n"
    "#ifndef __REACTOS__\n        case DLL_WINE_PREATTACH:\n            return FALSE;\n#endif\n"
    "        case DLL_PROCESS_ATTACH:\n            hInst = h;\n    }\n    return TRUE;\n}\n"
)


def test_a_dropped_arms_gate_goes_with_it(tmp_path):
    # mstask: the Wine-only arm went, its `#[cfg(any())]` stayed and gated DLL_PROCESS_ATTACH.
    c = tmp_path / "m.c"
    c.write_text(_PREATTACH_C)
    rs = tmp_path / "m.rs"
    rs.write_text(
        "fn DllMain(reason: DWORD) -> BOOL {\n    match reason {\n"
        "        #[cfg(not(__REACTOS__))]\n        DLL_WINE_PREATTACH => return FALSE,\n"
        "        DLL_PROCESS_ATTACH => {\n            hInst = h;\n        }\n"
        "        _ => {}\n    }\n    return TRUE;\n}\n"
    )
    assert port._reactos_gates(rs) == 1
    assert port._drop_dead_arms(rs, c) == ["DLL_WINE_PREATTACH"]
    out = rs.read_text()
    assert "match reason {\n        DLL_PROCESS_ATTACH => {" in out and "cfg" not in out
    port._refuse_gated_live_arms(rs, c)


@pytest.mark.parametrize(
    "attrs",
    [
        "#[cfg(any())] /* C: #ifndef __REACTOS__ */\n",
        "#[allow(unreachable_code)]\n        #[cfg(any())]\n",
        "#[cfg(any())]\n        // prefer native version\n",
        '#[cfg(all(\n            target_arch = "x86",\n            not(test)\n        ))]\n',
        "#[allow(unreachable_patterns)] // Wine only\n",
    ],
)
def test_a_dropped_arm_takes_every_attribute_with_it(tmp_path, attrs):
    c = tmp_path / "m.c"
    c.write_text(_PREATTACH_C)
    rs = tmp_path / "m.rs"
    before = "        // the live comment of the match\n        A => {}\n"
    after = "        DLL_PROCESS_ATTACH => {\n            hInst = h;\n        }\n"
    rs.write_text(
        f"    match reason {{\n{before}        {attrs}        DLL_WINE_PREATTACH => return FALSE,\n{after}    }}\n"
    )
    assert port._drop_dead_arms(rs, c) == ["DLL_WINE_PREATTACH"]
    assert rs.read_text() == f"    match reason {{\n{before}{after}    }}\n"


def test_a_gate_on_a_case_the_c_compiles_is_refused(tmp_path):
    c = tmp_path / "m.c"
    c.write_text(_PREATTACH_C)
    rs = tmp_path / "m.rs"
    gated = (
        "    match reason {{\n        #[cfg(any())] /* C: #ifndef __REACTOS__ */\n"
        "        {} => {{}}\n{}"
    )
    rs.write_text(gated.format("DLL_PROCESS_ATTACH", ""))
    with pytest.raises(port.PortError, match=r"m\.rs:3: DLL_PROCESS_ATTACH"):
        port._refuse_gated_live_arms(rs, c)
    rs.write_text(gated.format("DLL_WINE_PREATTACH", ""))
    port._refuse_gated_live_arms(rs, c)
    # The dead half of an #ifdef pair: the live half is there too.
    rs.write_text(gated.format("DLL_PROCESS_ATTACH", "        DLL_PROCESS_ATTACH => {}\n"))
    port._refuse_gated_live_arms(rs, c)


def test_a_translations_own_wine_debug_channel_storage_is_dropped(tmp_path):
    rs = tmp_path / "security.rs"
    rs.write_text(
        "use crate::prelude::*;\n"
        'pub static __wine_dbch___default: [u8; 8] = *b"inetcpl\\0";\n'
        "fn f() {\n    if __wine_dbch___default[0] as c_int & 8 != 0 {}\n}\n"
    )
    assert port._wine_debug_storage(rs) == ["__wine_dbch___default", "[0] -> .flags x1"]
    out = rs.read_text()
    assert "static" not in out and "(*__wine_dbch___default).flags as c_int" in out
    assert port._wine_debug_storage(rs) == []


def test_a_translations_multiline_channel_and_own_struct_are_dropped(tmp_path):
    """pdh_main.c: the channel as a struct literal over four lines (flags 0, every class off)
    plus a TU copy of the struct that then disagreed with the prelude's at each TRACE."""
    rs = tmp_path / "pdh_main.rs"
    rs.write_text(
        "use crate::prelude::*;\n"
        "pub static mut __wine_dbch_pdh: __wine_debug_channel = __wine_debug_channel {\n"
        "    flags: 0,\n"
        "    name: [b'p', b'd', b'h', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],\n"
        "};\n"
        "\n"
        "#[repr(C)]\n"
        "pub struct __wine_debug_channel {\n"
        "    pub flags: u8,\n"
        "    pub name: [u8; 15],\n"
        "}\n"
        "pub type __wine_debug_class = c_int;\n"
        "#[repr(C)]\npub union value {\n    pub longvalue: LONG,\n}\n"
    )
    assert port._wine_debug_storage(rs) == [
        "__wine_dbch_pdh",
        "__wine_debug_channel",
        "__wine_debug_class",
    ]
    out = rs.read_text()
    assert "__wine_debug" not in out and "__wine_dbch" not in out
    assert "pub union value {" in out
    assert port._wine_debug_storage(rs) == []


def test_a_wine_critical_section_debug_static_becomes_const(tmp_path):
    # credui/pdh: the label's address cast to DWORD_PTR (refused by const eval) and `&raw mut`
    # of statics outside unsafe.
    rs = tmp_path / "credui_main.rs"
    rs.write_text(
        "static mut critsect_debug: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {\n"
        "        CriticalSection: &raw mut cs,\n"
        "        ProcessLocksList: _LIST_ENTRY {\n"
        "            Flink: &raw mut critsect_debug.ProcessLocksList,\n"
        "        },\n"
        '        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { WineDebugString: b"x.c: cs\\0"\n'
        "                as *const u8 as *const ::core::ffi::c_char as DWORD_PTR,\n"
        "        },\n"
        "    };\n"
        "static mut cs: CRITICAL_SECTION = unsafe { zeroed() };\n"
    )
    assert port._wine_critsec_debug(rs) == ["critsect_debug"]
    out = rs.read_text()
    assert "= unsafe { _RTL_CRITICAL_SECTION_DEBUG {" in out
    assert "WineDebugString" not in out and "{ Spare: [0; 1] }" in out
    assert "    }};\nstatic mut cs:" in out
    assert port._wine_critsec_debug(rs) == []


def test_script_without_a_default_arm_is_refused():
    with pytest.raises(port.PortError):
        port.upsert_profile_arm("case x in\nesac\n", ARM, "beta")


def test_run_cost_reads_the_last_running_total():
    log = "  [1/3] A... OK  [running $0.02]\n  [2/3] B... OK  [running $0.06]\n  [3/3] C... CACHED ($0)\n"
    assert port._run_cost(log) == pytest.approx(0.06)
    assert port._run_cost("nothing paid") == 0.0


def test_workspace_member_is_added_once(tmp_path, monkeypatch):
    manifest = tmp_path / "sdk" / "lib" / "rust" / "Cargo.toml"
    manifest.parent.mkdir(parents=True)
    manifest.write_text('[workspace]\nmembers = [\n    "a-rust",\n]\n')
    monkeypatch.setattr(port, "REPO", tmp_path)
    assert port.add_workspace_member("b-rust")
    assert not port.add_workspace_member("b-rust")
    text = manifest.read_text()
    assert text.count('"b-rust"') == 1 and text.index('"a-rust"') < text.index('"b-rust"')


def test_to_buy_sums_the_resume_cache_lines():
    log = (
        "  Resume cache: 0 banked ($0 replay), 19 to buy   [x]\n"
        "  Resume cache: 3 banked ($0 replay), 2 to buy   [y]\n"
    )
    assert port._to_buy(log) == 21
    assert port._to_buy("Resumed 8 unit(s) from cache") == 0


def test_tokens_reads_both_log_formats():
    log = "  [3] A OK (6118/16287)  [running $0.07]\n  [4/9] B... OK (6736 in / 1312 out)\n"
    assert port._tokens(log) == (2, 12854, 17599)


def test_type_defined_in_finds_typedef_shapes():
    from rustconv.port import _type_defined_in

    hdr = (
        "typedef struct _MOUNTDEV_NAME {\n  USHORT NameLength;\n  WCHAR Name[1];\n"
        "} MOUNTDEV_NAME, *PMOUNTDEV_NAME;\ntypedef ULONG FOO_ID;\n"
        "struct BAR { int x; };\nVOID Use(MOUNTDEV_NAME *p);\n"
    )
    assert _type_defined_in(hdr, "MOUNTDEV_NAME") and _type_defined_in(hdr, "PMOUNTDEV_NAME")
    assert _type_defined_in(hdr, "FOO_ID") and _type_defined_in(hdr, "BAR")
    assert not _type_defined_in("VOID Use(MOUNTDEV_NAME *p);", "MOUNTDEV_NAME")


def test_a_banked_hand_function_survives_a_replay(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    bought = 'fn A() {\n    x();\n}\n\npub unsafe extern "C" fn V(a: u32, args: ...) {}\n'
    hand = 'pub unsafe extern "C" fn V_body(a: u32, ap: *mut c_void) {\n    y();\n}'
    (mods / "f.rs").write_text(
        bought.replace('pub unsafe extern "C" fn V(a: u32, args: ...) {}', hand)
    )
    port.stage_hand("m", ["f.rs:V_body=V"])
    (mods / "f.rs").write_text(bought)  # a replay rebuilt the module from the bank
    assert port.apply_hand("m") == 1
    assert "fn V_body(a: u32, ap: *mut c_void)" in (mods / "f.rs").read_text()
    assert "args: ..." not in (mods / "f.rs").read_text()


def test_a_whole_module_bank_loses_a_table_cppapp_now_renders(tmp_path, monkeypatch):
    """acppage's whole-module bank kept a model-written g_AllowedExtensions beside the one
    cppapp later rendered, because apply_hand runs after integrate's duplicate drop."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "cpp_classes.rs").write_text("pub static mut g_Table: [*const u16; 2] = [X, Y];\n")
    banked = (
        "// Mutable only so it can be a plain static.\n"
        "pub static mut g_Table: [PCWSTR; 2] = [\n    A,\n    core::ptr::null(),\n];\n\n"
        "pub fn use_it() {}\n"
    )
    (mods / "f.rs").write_text(banked)
    port.stage_hand("m", ["f.rs:*"])
    assert port.apply_hand("m") == 1
    text = (mods / "f.rs").read_text()
    assert "g_Table" not in text and "pub fn use_it() {}" in text
    assert "Mutable only" not in text  # its comment goes with it
    assert port.apply_hand("m") == 1  # idempotent: the bank's copy is dropped again
    assert "g_Table" not in (mods / "f.rs").read_text()


def test_a_whole_module_bank_over_changed_c_is_refused(tmp_path, monkeypatch):
    """d3dwine's 29 whole-module banks (`f.rs:*`) were exempt from the C pin: integrate after
    the wine-11.23 sync would have put every module's 11.19 text back, silently."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": [], "tus": ["m/f.c"]}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    (tmp_path / "m").mkdir()
    c = tmp_path / "m" / "f.c"
    c.write_text("int A(int x)\n{\n    return x;\n}\nint B(void) { return A(1); }\n")
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "f.rs").write_text("fn A(x: i32) -> i32 {\n    x\n}\n")
    port.stage_hand("m", ["f.rs:*"])
    bank = json.loads((tmp_path / "state" / "m" / "hand" / "f.*.json").read_text())
    assert bank["c_sha"]
    assert port.apply_hand("m") == 1
    c.write_text(c.read_text().replace("return A(1);", "return A(2);"))  # ANY item changed
    with pytest.raises(port.PortError, match=r"changed: f\.rs:\*"):
        port.apply_hand("m")


def test_a_legacy_whole_module_bank_with_a_newer_purchase_is_refused(tmp_path, monkeypatch):
    """A `*` bank from before c_sha: a purchase for ANY function of its unit since capture
    means replaying it would overwrite that purchase."""
    import os

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    monkeypatch.setenv("RUSTCONV_RESPONSES_DIR", str(tmp_path / "responses"))
    state = {"stem": "m", "crate": "m-rust", "stages": [], "tus": ["m/f.c"], "module_dir": "m"}
    hand = tmp_path / "state" / "m" / "hand"
    hand.mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    (tmp_path / "m").mkdir()
    (tmp_path / "m" / "f.c").write_text("int A(void)\n{\n    return 1;\n}\n")
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "f.rs").write_text("fn A() -> i32 { 2 }\n")
    entry = hand / "f.*.json"
    entry.write_text(json.dumps({"file": "f.rs", "name": "*", "text": "fn A() -> i32 { 1 }\n"}))
    os.utime(entry, (1_000_000, 1_000_000))
    assert port.apply_hand("m") == 1  # nothing bought since: applied as before
    run = tmp_path / "responses" / "20261209-f.c-run-1"
    run.mkdir(parents=True)
    (run / "123_A.rs").write_text("fn A() -> i32 { 2 }\n")
    with pytest.raises(port.PortError, match=r"f\.rs:\* \(bought since"):
        port.apply_hand("m")


def test_a_hand_bank_over_changed_c_is_refused(tmp_path, monkeypatch):
    """mmc_new's CAddDialog::OnCommand bank kept `new CSnapin(CacheEntry)` through the sync
    that added the node id: a bank replays by NAME, so its C is pinned at capture."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": [], "tus": ["m/f.c"]}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    (tmp_path / "m").mkdir()
    c = tmp_path / "m" / "f.c"
    c.write_text(
        "int A(int x);\nint\nA(int x)\n{\n    return x; /* why */\n}\nint B(void) { return A(1); }\n"
    )
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "f.rs").write_text("fn A(x: i32) -> i32 {\n    x\n}\n")
    port.stage_hand("m", ["f.rs:A"])
    bank = json.loads((tmp_path / "state" / "m" / "hand" / "f.A.json").read_text())
    assert bank["c_sha"]
    # A comment or whitespace change is not a change of the C.
    c.write_text(c.read_text().replace("/* why */", "").replace("    return", "  return"))
    assert port.apply_hand("m") == 1
    c.write_text(c.read_text().replace("return x;", "return x + 1;"))
    with pytest.raises(port.PortError, match=r"changed: f\.rs:A"):
        port.apply_hand("m")
    port.stage_hand("m", ["f.rs:A"])  # re-captured after porting the change by hand
    assert port.apply_hand("m") == 1


def test_a_legacy_hand_bank_with_a_newer_purchase_is_refused(tmp_path, monkeypatch):
    """storport's October banks predate c_sha; after upstream 0375a3de742 the translate
    bought PortSendReportLuns again for its new signature, and apply_hand put the old
    two-argument body back over it. A purchase newer than the bank is the C-changed signal."""
    import os

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    responses = tmp_path / "tools" / "rustconv" / ".responses"
    monkeypatch.setenv("RUSTCONV_RESPONSES_DIR", str(responses))
    state = {"stem": "m", "crate": "m-rust", "stages": [], "tus": ["m/f.c"]}
    (tmp_path / "state" / "m" / "hand").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    (tmp_path / "m").mkdir()
    (tmp_path / "m" / "f.c").write_text("int A(int x)\n{\n    return x;\n}\n")
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "f.rs").write_text("fn A(x: i32, y: i32) -> i32 {\n    x + y\n}\n")
    entry = tmp_path / "state" / "m" / "hand" / "f.A.json"
    entry.write_text(
        json.dumps({"file": "f.rs", "name": "A", "text": "fn A(x: i32) -> i32 {\n    x\n}"})
    )
    os.utime(entry, (1000, 1000))
    run = responses / "20261204-061931-f.c-run-abc"
    run.mkdir(parents=True)
    (run / "123_Other_A.rs").write_text("fn Other_A() {}")  # another function's purchase
    assert port.apply_hand("m") == 1  # nothing of A's was bought since: applied as before
    (mods / "f.rs").write_text("fn A(x: i32, y: i32) -> i32 {\n    x + y\n}\n")
    (run / "456_A.rs").write_text("fn A(x: i32, y: i32) -> i32 { x + y }")
    with pytest.raises(port.PortError, match=r"f\.rs:A \(bought since"):
        port.apply_hand("m")
    assert "x + y" in (mods / "f.rs").read_text()  # refused before anything is written


def test_pin_records_c_sha_only_where_git_proves_the_c_unchanged(tmp_path, monkeypatch):
    """cicero's 2026-10 banks predate c_sha and were re-bought by cppapp re-renders with no C
    change; pinning them from git history keeps the newer-purchase refusal for real cases."""
    import datetime
    import os
    import subprocess

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    git = lambda *a, **kw: subprocess.run(  # noqa: E731
        ["git", "-C", str(tmp_path), *a], check=True, capture_output=True, **kw
    )
    git("init", "-q")
    (tmp_path / "m").mkdir()
    c = tmp_path / "m" / "f.c"
    c.write_text("int A(int x)\n{\n    return x;\n}\nint B(void)\n{\n    return 1;\n}\n")
    env = {
        **os.environ,
        "GIT_AUTHOR_DATE": "2026-10-01T00:00:00",
        "GIT_COMMITTER_DATE": "2026-10-01T00:00:00",
    }
    git("add", "-A")
    git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "c", env=env)
    state = {"stem": "m", "crate": "m-rust", "stages": [], "tus": ["m/f.c"], "module_dir": "m"}
    hand = tmp_path / "state" / "m" / "hand"
    hand.mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    for n in ("A", "B"):
        e = hand / f"f.{n}.json"
        e.write_text(json.dumps({"file": "f.rs", "name": n, "text": f"fn {n}() {{}}"}))
        t = datetime.datetime(2026, 10, 3).timestamp()  # after the commit
        os.utime(e, (t, t))
    # Upstream then changes B (committed after the banks were captured).
    c.write_text(c.read_text().replace("return 1;", "return 2;"))
    env = {
        **os.environ,
        "GIT_AUTHOR_DATE": "2026-11-01T00:00:00",
        "GIT_COMMITTER_DATE": "2026-11-01T00:00:00",
    }
    git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qam", "b", env=env)
    out = port.pin_legacy_hand("m")
    assert out["pinned"] == ["f.rs:A"]
    assert len(out["stale"]) == 1 and out["stale"][0].startswith("f.rs:B (C changed")
    assert json.loads((hand / "f.A.json").read_text())["c_sha"]
    assert "c_sha" not in json.loads((hand / "f.B.json").read_text())
    # apply_hand runs the same proof itself: B (changed C) is refused with no purchase at all.
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "f.rs").write_text("fn A() { x }\n\nfn B() { y }\n")
    with pytest.raises(port.PortError, match=r"f\.rs:B \(C changed"):
        port.apply_hand("m")
    (hand / "f.B.json").unlink()
    assert port.apply_hand("m") == 1  # A, pinned, applies even if re-bought since


def test_a_c_variadic_hand_port_is_banked_as_one_piece(tmp_path, monkeypatch):
    # The extern decl, the va_entry! mod and the comments above each are one hand item: a
    # replay must put all three back over the one bought `args: ...` function.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    bought = 'fn A() {}\n\n#[no_mangle]\npub unsafe extern "C" fn P(fmt: PCSTR, args: ...) {}\n'
    hand = (
        'extern "C" {\n    /// declared so callers pass varargs\n'
        "    pub fn P(fmt: PCSTR, ...);\n}\n\n"
        "// defined through the naked thunk\nmod P_export {\n    use super::*;\n"
        "    varargs_rust::va_entry!(P => |a| -> () {\n        x(a.get(0));\n    });\n}"
    )
    (mods / "f.rs").write_text(
        bought.replace('#[no_mangle]\npub unsafe extern "C" fn P(fmt: PCSTR, args: ...) {}', hand)
    )
    port.stage_hand("m", ["f.rs:P"])
    banked = json.loads((tmp_path / "state" / "m" / "hand" / "f.P.json").read_text())
    assert banked["text"] == hand
    (mods / "f.rs").write_text(bought)
    assert port.apply_hand("m") == 1
    assert (mods / "f.rs").read_text() == "fn A() {}\n\n" + hand + "\n"


def test_a_banked_cppapp_method_covers_its_synthetic_unit_name(tmp_path, monkeypatch):
    # devmgr banked `CDeviceView::RefreshThread`; replay refused it as
    # `CDeviceView__RefreshThread`.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "v.rs").write_text(
        "impl CDeviceView {\n"
        '    pub unsafe extern "system" fn RefreshThread(p: *mut c_void) -> u32 {\n'
        "        0\n"
        "    }\n"
        "}\n"
    )
    port.stage_hand("m", ["v.rs:CDeviceView::RefreshThread"])
    assert "CDeviceView__RefreshThread" in port._hand_covered("m")


def test_an_added_method_goes_into_its_class_impl():
    item = (
        '    pub unsafe extern "system" fn RefreshThread(p: *mut c_void) -> u32 {\n        0\n    }'
    )
    text = "impl CDeviceView {\n    pub unsafe fn A(&mut self) {}\n}\n\nfn after() {}\n"
    out = port._insert_added(text, "CDeviceView::RefreshThread", item)
    assert out.startswith("impl CDeviceView {\n    pub unsafe fn A(&mut self) {}\n" + item + "\n}")
    assert out.endswith("fn after() {}\n")
    lo, hi = port.hand_span(out, "CDeviceView::RefreshThread", where="t")
    assert out[lo:hi] == item
    # No impl of the class in the file: the method gets one of its own.
    alone = port._insert_added("fn x() {}\n", "CDeviceView::RefreshThread", item)
    assert alone.endswith("impl CDeviceView {\n" + item + "\n}\n")
    # A free function is appended as before.
    assert port._insert_added("fn x() {}\n", "F", "fn F() {}") == "fn x() {}\n\nfn F() {}\n"


def test_a_hand_twin_over_a_skipped_body_goes_in_like_an_added_item(tmp_path, monkeypatch):
    # wscript's print_resource was bought from cscript's preprocess and no longer replays;
    # translate skips it (skip_fn), so the banked `_v` twin has nothing to replace.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    hand = 'unsafe extern "C" fn P_v(id: u32, ap: *mut c_void) {\n    y();\n}'
    (mods / "f.rs").write_text("fn A() {}\n\n" + hand + "\n")
    port.stage_hand("m", ["f.rs:P_v"])
    assert port._hand_covered("m") == {"P_v", "P"}
    (mods / "f.rs").write_text("fn A() {}\n")  # replayed with P skipped
    with pytest.raises(port.PortError):
        port.apply_hand("m")  # not recorded as skipped: stale, and loud about it
    state = json.loads((tmp_path / "state" / "m" / "state.json").read_text())
    state["skip_fn"] = ["P"]
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    assert port.apply_hand("m", early_only=True) == 1
    assert hand in (mods / "f.rs").read_text()


def test_the_replay_refusal_names_the_function():
    out = "x/.responses/m__main: print_resource already has purchased output which did not replay."
    assert port._no_replay_names(out) == {"print_resource"}
    # The C++ synthetic path's refusal (acppage's DllMain after its unit text changed).
    assert port._no_replay_names(
        "ValueError: --replay-only: no accepted cached body for DllMain"
    ) == {"DllMain"}


def test_a_whole_module_is_banked_and_replayed_verbatim(tmp_path, monkeypatch):
    # fc's text.h: the bought W bodies made generic by hand, around a trait and its impls.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "stages": []}
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    hand = "pub trait TChar {}\nimpl TChar for u16 {}\nunsafe fn F<T: TChar>() {}\n"
    (mods / "t.rs").write_text(hand)
    port.stage_hand("m", ["t.rs:*"])
    (mods / "t.rs").write_text("unsafe fn F() {}\n")  # the replay's bought, non-generic F
    assert port.apply_hand("m") == 1
    assert (mods / "t.rs").read_text() == hand


def test_hand_span_finds_an_import_renamed_in_rust_only():
    text = (
        "fn A() {}\n\n"
        '#[cfg(target_arch = "x86")]\nextern "C" {\n    #[link_name = "Tag"]\n'
        "    static Tag_dll: u8;\n}\n"
        '#[cfg(target_arch = "x86_64")]\nextern "C" {\n    #[link_name = "__imp_Tag"]\n'
        "    static Tag_imp: *const u8;\n}\n"
    )
    lo, hi = port.hand_span(text, "Tag", where="t")
    assert text[lo:hi] == text[len("fn A() {}\n\n") :].rstrip("\n")


def test_hand_span_finds_an_extern_system_method_in_an_impl():
    # devmgr's CDeviceView::RefreshThread, a thread proc: `pub unsafe extern "system" fn`.
    text = (
        "impl CDeviceView {\n"
        "    pub unsafe fn Other(&mut self) {}\n"
        '    pub unsafe extern "system" fn RefreshThread(p: *mut c_void) -> u32 {\n'
        "        0\n"
        "    }\n"
        "}\n"
    )
    lo, hi = port.hand_span(text, "CDeviceView::RefreshThread", where="t")
    assert text[lo:hi].strip().startswith('pub unsafe extern "system" fn RefreshThread')
    assert text[lo:hi].rstrip().endswith("}") and "Other" not in text[lo:hi]


def test_hand_span_refuses_pieces_with_other_code_between():
    text = 'extern "C" {\n    fn P(...);\n}\nfn Other() {}\nmod P_export {\n}\n'
    with pytest.raises(port.PortError, match="other code between"):
        port.hand_span(text, "P", where="t")


def test_a_defined_callback_gets_the_c_calling_convention(tmp_path, monkeypatch):
    from rustconv import sdk_facts

    monkeypatch.setattr(port, "REPO", tmp_path)
    mods = tmp_path / "sdk" / "lib" / "rust" / "m-rust" / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "a.rs").write_text(
        'unsafe extern "C" fn QueryRoutine(a: u32) -> i32 { 0 }\n'
        '#[no_mangle]\npub unsafe extern "C" fn Helper(t: unsafe extern "C" fn(u32)) {}\n'
    )
    monkeypatch.setattr(
        sdk_facts,
        "function_abis",
        lambda repo, tu, names: {"QueryRoutine": "system", "Helper": "C"},
    )
    state = {"stem": "m", "crate": "m-rust", "tus": ["x/a.c"]}
    assert port.align_definition_abis(state) == {"a.rs": ["QueryRoutine"]}
    text = (mods / "a.rs").read_text()
    assert 'unsafe extern "system" fn QueryRoutine(' in text
    assert 'pub unsafe extern "C" fn Helper(t: unsafe extern "C" fn(u32))' in text


def test_a_replay_reassembles_every_tu_and_never_buys(tmp_path, monkeypatch):
    import subprocess

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    tus = ["m/a.c", "m/b.c"]
    for tu in tus:
        (tmp_path / tu).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / tu).write_text("int f(void) { return 0; }\n")
    (tmp_path / "state" / "m").mkdir(parents=True)
    state = {"stem": "m", "crate": "m-rust", "module_dir": "m", "tus": tus, "stages": []}
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    runs: list[list[str]] = []

    def fake_run(cmd, **kw):
        runs.append(cmd)
        out = "parallel translation completed with rejected bodies\n"
        return subprocess.CompletedProcess(cmd, 0, stdout=out, stderr="")

    monkeypatch.setattr(port.subprocess, "run", fake_run)
    port.stage_translate(
        "m", model="deepseek", cost_cap=0.0, only=[], dry_run=False, replay_only=True
    )
    assert len(runs) == 2, "every TU is reassembled even at cost cap 0"
    assert all("--replay-only" in c and "--rebuy-rejected" not in c for c in runs)


def test_a_dry_run_estimates_every_tu_at_cost_cap_zero(tmp_path, monkeypatch):
    import subprocess

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    monkeypatch.setattr(port, "_arch_only_tus", lambda state, tus: {})
    tus = ["m/a.c", "m/b.c"]
    for tu in tus:
        (tmp_path / tu).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / tu).write_text("int f(void) { return 0; }\n")
    (tmp_path / "state" / "m").mkdir(parents=True)
    state = {"stem": "m", "crate": "m-rust", "module_dir": "m", "tus": tus, "stages": []}
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(state))
    runs: list[list[str]] = []

    def fake_run(cmd, **kw):
        runs.append(cmd)
        return subprocess.CompletedProcess(cmd, 0, stdout="", stderr="")

    monkeypatch.setattr(port.subprocess, "run", fake_run)
    port.stage_translate("m", model="deepseek", cost_cap=0.0, only=[], dry_run=True)
    assert len(runs) == 2 and all("--dry-run" in c for c in runs)


def test_base_header_case_constants_are_recorded_not_blocking():
    from types import SimpleNamespace

    from rustconv import profile_derive as pd

    dp = SimpleNamespace(
        errors=[
            pd.Finding("error", "SWITCH_CONST_IN_BASE_HEADER", "`STD_INPUT_HANDLE` is owned"),
            pd.Finding("error", "SWITCH_CONST_IN_BASE_HEADER", "`STATUS_X` is owned"),
        ]
    )
    assert port.switch_facts(dp) == ["STATUS_X", "STD_INPUT_HANDLE"]  # type: ignore[arg-type]


def test_a_second_port_run_on_one_module_is_refused(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path)
    first = port._hold("m")
    with pytest.raises(port.PortError, match="another `rustconv port` run holds m"):
        port._hold("m")
    first.close()
    port._hold("m").close()


def test_the_models_type_twin_gives_way_to_c2rusts(tmp_path):
    mods = tmp_path / "m"
    mods.mkdir()
    (mods / "registry.rs").write_text(
        "use crate::prelude::*;\n#[repr(C)]\npub struct HIVE_LIST_ENTRY {\n    pub a: u32,\n}\n"
        "pub type PHIVE_LIST_ENTRY = *mut HIVE_LIST_ENTRY;\nfn f() {}\n"
    )
    dropped = port.drop_model_type_twins(mods, {"HIVE_LIST_ENTRY", "_HIVE_LIST_ENTRY"})
    assert dropped == {"HIVE_LIST_ENTRY": ["registry.rs"]}
    text = (mods / "registry.rs").read_text()
    assert "struct HIVE_LIST_ENTRY" not in text and "pub type PHIVE_LIST_ENTRY" in text
    assert "fn f() {}" in text


def test_item_spans_find_types_statics_and_macros():
    text = (
        'pub type POPEN = Option<unsafe extern "system" fn(a: u32)>;\n'
        "#[macro_export]\nmacro_rules! DoesFileExist {\n    ($a:expr) => { f($a, TRUE) };\n}\n"
        "#[repr(C)]\npub struct S {\n    pub a: u32,\n}\n"
        "static mut T: [u32; 2] = [1, 2];\nfn g() {}\n"
    )
    for name, starts, ends in (
        ("POPEN", "pub type POPEN", "fn(a: u32)>;"),
        ("DoesFileExist", "#[macro_export]", "TRUE) };\n}"),
        ("S", "#[repr(C)]", "pub a: u32,\n}"),
        ("T", "static mut T", "[1, 2];"),
        ("g", "fn g", "fn g() {}"),
    ):
        ((lo, hi),) = port.item_spans(text, name)
        assert text[lo:hi].startswith(starts) and text[lo:hi].endswith(ends), name


def test_a_macro_name_inside_a_string_is_not_a_call():
    from rustconv.crate_integrate import fix_macro_calls

    src = (
        "fn f() {\n    if SpInfFindFirstLine(a, b) == 0 {\n"
        '        DPRINT1(b"SpInfFindFirstLine(\\"x\\") failed\\n\\0");\n'
        "    } // SpInfFindFirstLine(old)\n}\n"
    )
    out, fixed = fix_macro_calls(src, {"SpInfFindFirstLine", "DPRINT1"}, set())
    assert "if SpInfFindFirstLine!(a, b)" in out and "DPRINT1!(" in out
    assert 'b"SpInfFindFirstLine(\\"x\\")' in out and "// SpInfFindFirstLine(old)" in out


def test_seeded_switch_facts_already_in_the_prelude_pass(tmp_path, monkeypatch):
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("")
    monkeypatch.setattr(port, "_resolve_facts", lambda state, p, names: names)
    monkeypatch.setattr(
        port.prelude_resolve, "existing_facts", lambda p: {"STD_INPUT_HANDLE": ("DWORD", 1, "x")}
    )
    port._seed_switch_facts({"switch_facts": ["STD_INPUT_HANDLE"]}, prelude)
    with pytest.raises(port.PortError):
        port._seed_switch_facts({"switch_facts": ["STD_INPUT_HANDLE", "MISSING_X"]}, prelude)


def test_an_initguid_tu_is_lowered_from_its_header(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    inc = tmp_path / "sdk" / "include" / "psdk"
    inc.mkdir(parents=True)
    (inc / "diskguid.h").write_text(
        "DEFINE_GUID(PARTITION_SYSTEM_GUID, 0xC12A7328, 0xF81F, 0x11D2, 0xBA, 0x4B, 0x00, "
        "0xA0, 0xC9, 0x3E, 0xC9, 0x3B);    // EFI\n"
    )
    tu = tmp_path / "guid.c"
    tu.write_text("/* x */\n#define INITGUID\n#include <guiddef.h>\n#include <diskguid.h>\n")
    out = port.initguid_module(tu)
    assert out is not None and "Data1: 0xC12A7328" in out and "0xC9, 0x3B]" in out
    tu.write_text("#define INITGUID\n#include <diskguid.h>\nint x;\n")
    assert port.initguid_module(tu) is None, "real code goes to translate"


def test_an_initguid_tu_finds_a_quoted_header_beside_it(tmp_path, monkeypatch):
    """ifmon's guid.c: `#include "guid.h"`, a module-private header no SDK search finds."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "sdk" / "include").mkdir(parents=True)
    mod = tmp_path / "dll" / "ifmon"
    mod.mkdir(parents=True)
    (mod / "guid.h").write_text(
        "DEFINE_GUID(GUID_IFMON_IP, 0x725588AC, 0x7A11, 0x4220, 0xA1, 0x21, 0xC9, 0x2C, "
        "0x91, 0x5E, 0x8B, 0x73);\n"
    )
    tu = mod / "guid.c"
    tu.write_text('#define INITGUID\n#include <guiddef.h>\n\n#include "guid.h"\n')
    out = port.initguid_module(tu)
    assert out is not None and "Data1: 0x725588AC" in out and "0x8B, 0x73]" in out


def test_a_wine_initguid_include_tu_is_a_stub(tmp_path):
    """sti's guid.c: <initguid.h> then SDK headers; resolve's GUID block holds the storage."""
    tu_text = (
        "/* DO NOT USE THE PRECOMPILED HEADER FOR THIS FILE! */\n#include <stdarg.h>\n"
        "#define WIN32_NO_STATUS\n#define _INC_WINDOWS\n#include <windef.h>\n"
        "#include <initguid.h>\n#include <sti.h>\n/* NO CODE HERE */\n"
    )
    tu = tmp_path / "guid.c"
    tu.write_text(tu_text)
    out = port.initguid_module(tu)
    assert out is not None and "INITGUID block" in out and "pub static" not in out
    tu.write_text(tu_text + "#define FOO 1\n")
    assert port.initguid_module(tu) is None, "a valued define is real code"
    tu.write_text(tu_text.replace("#include <initguid.h>\n", ""))
    assert port.initguid_module(tu) is None, "no initguid, no storage TU"


def test_split_top_keeps_fn_pointer_types_whole():
    got = port._split_top(
        'a: u32, cb: Option<unsafe extern "C" fn(x: i32, y: u8) -> u32>, z: *mut u16'
    )
    assert got == [
        "a: u32",
        'cb: Option<unsafe extern "C" fn(x: i32, y: u8) -> u32>',
        "z: *mut u16",
    ]


def test_flip_comments_each_tu_and_links_the_archive(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    state = {
        "stem": "m",
        "crate": "m-rust",
        "target": "m",
        "module_dir": "m",
        "tus": ["m/a.c", "m/sub/b.c"],
    }
    cml = "list(APPEND SOURCE\n    a.c\n    sub/b.c\n    m.h)\n\nadd_executable(m ${SOURCE} m.rc)\nset_module_type(m win32cui)\n"
    out = port.flip_cmake(cml, state)
    assert "    # a.c  # replaced by Rust (sdk/lib/rust/m-rust/src/m/a.rs)" in out
    assert "    # sub/b.c  # replaced by Rust (sdk/lib/rust/m-rust/src/m/b.rs)" in out
    assert "    rust_cohab_stub.c\n    m.h)" in out
    assert 'rust_staticlib_variant(m_rust m-rust "" TRUE)\nadd_executable(m' in out
    assert "m.rc)\nadd_dependencies(m rust_m_rust)\ntarget_link_libraries(m ${m_rust_LIB})\n" in out
    assert port.flip_cmake(out, state) == out, "idempotent"
    import pytest as _pytest

    with _pytest.raises(port.PortError):
        port.flip_cmake(cml.replace("    a.c\n", ""), state)


def test_an_anonymous_type_is_matched_by_shape_in_its_own_tu(tmp_path, monkeypatch):
    # via.c's bridge-table struct is C2RustUnnamed_154/_162/_163 on i386/amd64/arm64, and
    # amd64's _163 is a different struct: the number identifies nothing, the fields do.
    from rustconv import c2rust_anchor

    def item(n, fields):
        body = "".join(f"    pub {f}: {ty},\n" for f, ty in fields)
        return f"#[derive(Copy, Clone)]\n#[repr(C)]\npub struct {n} {{\n{body}}}\n"

    bridge = [("DeviceID", "USHORT"), ("MinimumRevisionID", "UCHAR"), ("Flags", "UCHAR")]
    other = [("DeviceID", "USHORT"), ("Flags", "USHORT")]
    texts = {
        "i386": item("C2RustUnnamed_154", bridge) + item("C2RustUnnamed_155", other),
        "amd64": item("C2RustUnnamed_162", bridge) + item("C2RustUnnamed_163", other),
        "arm64": item("C2RustUnnamed_163", bridge) + item("C2RustUnnamed_164", other),
    }
    monkeypatch.setattr(c2rust_anchor, "_native_text", lambda f, arch: texts[arch])
    code = (
        "static mut L: [C2RustUnnamed_163; 1] = [C2RustUnnamed_163 {\n"
        "    DeviceID: 1 as USHORT, MinimumRevisionID: f(0, 1), Flags: 3 as UCHAR,\n}];\n"
    )
    fields = port._literal_fields(code, "C2RustUnnamed_163")
    assert fields == {"DeviceID", "MinimumRevisionID", "Flags"}
    agreed, differs = c2rust_anchor.anonymous_types(
        tmp_path / "via.c", {"C2RustUnnamed_163": fields}
    )
    assert differs == {}
    assert "pub struct C2RustUnnamed_163 {" in agreed["C2RustUnnamed_163"]
    assert "MinimumRevisionID: UCHAR" in agreed["C2RustUnnamed_163"]
    # No struct of that shape on one arch: refused, never guessed.
    texts["arm64"] = item("C2RustUnnamed_164", other)
    agreed, differs = c2rust_anchor.anonymous_types(
        tmp_path / "via.c", {"C2RustUnnamed_163": fields}
    )
    assert agreed == {} and "C2RustUnnamed_163" in differs


def test_an_invented_const_for_a_function_like_macro_is_dropped(tmp_path):
    from rustconv.local_macros import CMacro

    mods = tmp_path / "m"
    mods.mkdir()
    (mods / "intel.rs").write_text(
        "pub const PIIX_REG_UDMATIM: u8 = 0x4A;\npub const KEEP: u8 = 1;\n"
        "fn f() { PciRead8(c, PIIX_REG_UDMATIM(Channel)); }\n"
    )
    defs = {
        "PIIX_REG_UDMATIM": CMacro(
            "PIIX_REG_UDMATIM", ("Channel",), "(0x4A + (Channel))", "intel.c"
        ),
        "KEEP": CMacro("KEEP", None, "1", "intel.c"),
    }
    assert port._drop_invented_macro_consts(mods, defs) == {"PIIX_REG_UDMATIM"}
    text = (mods / "intel.rs").read_text()
    assert "const PIIX_REG_UDMATIM" not in text and "const KEEP" in text


def test_definition_signatures_read_a_static_function_from_its_own_definition(monkeypatch):
    # PataEnableInterrupts is `static`: no header declares it, so only its definition can
    # give the fn-pointer slot its exact type (`Enable: BOOLEAN`, not the model's `i32`).
    from rustconv import c2rust_anchor

    text = (
        'unsafe extern "C" fn PataEnableInterrupts(\n    mut ChannelContext: PVOID,\n'
        "    mut Enable: BOOLEAN,\n) {\n}\n"
        'pub unsafe extern "C" fn PataStartIo(mut c: PVOID, mut r: PATA_DEVICE_REQUEST)'
        " -> BOOLEAN {\n    0\n}\n"
    )
    monkeypatch.setattr(c2rust_anchor, "_native_text", lambda f, arch: text)
    sigs = c2rust_anchor.definition_signatures(
        Path("pata.c"), {"PataEnableInterrupts", "PataStartIo"}
    )
    assert sigs["PataEnableInterrupts"] == (
        "fn PataEnableInterrupts(ChannelContext: PVOID, Enable: BOOLEAN);"
    )
    assert sigs["PataStartIo"] == "fn PataStartIo(c: PVOID, r: PATA_DEVICE_REQUEST) -> BOOLEAN;"


def test_a_constant_used_only_as_a_match_pattern_is_found(tmp_path):
    # `BusQueryDeviceID =>` and atapi's `IOCTL_SCSI_RESCAN_BUS =>` were bindings that matched
    # everything: a name used only as a pattern is never "unresolved", so resolve never saw it.
    src = tmp_path / "src"
    mods = src / "m"
    mods.mkdir(parents=True)
    (src / "prelude.rs").write_text("pub const IOCTL_KNOWN: u32 = 1;\n")
    (mods / "a.rs").write_text(
        "fn f(c: u32) {\n    match c {\n        IOCTL_KNOWN => {}\n"
        "        IOCTL_A | IOCTL_B => {}\n        BusQueryDeviceID => {}\n"
        "        _ => {}\n    }\n}\n"
    )
    found = port._pattern_idents(mods)
    assert found == {"IOCTL_KNOWN", "IOCTL_A", "IOCTL_B", "BusQueryDeviceID"}
    assert port._undefined_pattern_constants(src, mods, None) == {"IOCTL_A", "IOCTL_B"}


def test_an_arch_comparison_never_counts_a_fallback_transpile(monkeypatch):
    # notepad's main.c fails c2rust on i386 and anchored from build-amd64; extern_signatures
    # then compared amd64 with itself and declared `wcslen -> c_ulonglong` for i386.
    from rustconv import c2rust_anchor

    sig = "    pub fn wcslen(_Str: *const wchar_t) -> ::core::ffi::c_ulonglong;\n"
    narrow = "    pub fn wcsncpy(_Dest: *mut wchar_t, _Source: *const wchar_t, _Count: size_t) -> *mut wchar_t;\n"
    texts = {
        "i386": None,
        "amd64": f'extern "C" {{\n{sig}{narrow}}}\n',
        "arm64": f'extern "C" {{\n{sig}{narrow}}}\n',
    }
    monkeypatch.setattr(c2rust_anchor, "_native_text", lambda f, arch: texts[arch])
    got = c2rust_anchor.extern_signatures(Path("main.c"), {"wcslen", "wcsncpy"})
    assert "wcslen" not in got  # a 64-bit width with i386 unheard is not agreement
    assert "wcsncpy" in got


def test_a_definition_spelled_with_an_sdk_alias_exports_the_real_name(tmp_path, monkeypatch):
    # notepad defines `_tWinMain`; tchar.h makes it `wWinMain`, which the CRT startup calls.
    from rustconv import macro_authority

    rs = tmp_path / "main.rs"
    rs.write_text(
        '#[no_mangle]\npub unsafe extern "system" fn _tWinMain(h: HINSTANCE) -> i32 {\n    0\n}\n'
        '#[no_mangle]\npub unsafe extern "C" fn Helper() {}\n'
    )
    monkeypatch.setattr(
        macro_authority, "identifier_aliases", lambda _r, _c: {"_tWinMain": "wWinMain"}
    )
    assert port._aw_export_names(rs, tmp_path / "main.c") == ["_tWinMain -> wWinMain"]
    out = rs.read_text()
    assert '#[export_name = "wWinMain"]\npub unsafe extern "system" fn _tWinMain(' in out
    assert '#[no_mangle]\npub unsafe extern "C" fn Helper()' in out


def test_a_struct_holding_a_non_copy_struct_is_not_copy():
    from rustconv.port import drop_impossible_copy

    island = (
        "#[repr(C)]\n#[derive(Debug)]\npub struct ATL_IAtlStringMgr {\n"
        "    pub vtable_: *const u8,\n}\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ATL_CAtlStringMgr {\n"
        "    pub _base: ATL_IAtlStringMgr,\n    pub m_MemMgr: *mut ATL_IAtlMemMgr,\n}\n"
        "#[derive(Debug, Copy, Clone)]\npub struct Holder {\n    pub m: ATL_CAtlStringMgr,\n}\n"
        "#[derive(Debug, Copy, Clone)]\npub struct ByPtr {\n    pub p: *mut ATL_IAtlStringMgr,\n}\n"
    )
    out = drop_impossible_copy(island)
    assert "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ATL_CAtlStringMgr" not in out
    assert "#[derive(Debug)]\npub struct Holder" in out
    assert "#[derive(Debug, Copy, Clone)]\npub struct ByPtr" in out
    assert drop_impossible_copy(out) == out


def test_flip_lists_the_variadic_shim_when_integrate_wrote_one(tmp_path, monkeypatch):
    """mspaint's flip commented out the C++ and left rust_varargs_shim.c out of the target:
    ShowError's trampoline would never have been compiled."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    (tmp_path / "m" / "rust_varargs_shim.c").write_text("/* shim */\n")
    state = {"stem": "m", "crate": "m-rust", "target": "m", "module_dir": "m", "tus": ["m/a.c"]}
    cml = "list(APPEND SOURCE\n    a.c\n    m.h)\n\nadd_executable(m ${SOURCE} m.rc)\n"
    out = port.flip_cmake(cml, state)
    assert "    rust_cohab_stub.c\n    rust_varargs_shim.c\n    m.h)" in out
    assert port.flip_cmake(out, state) == out, "idempotent"


def test_flip_lists_every_rust_shim_beside_the_varargs_one(tmp_path, monkeypatch):
    """windowscodecs keeps libpng/libjpeg's setjmp guards in rust_setjmp_shim.c: a jmp_buf
    cannot live in a Rust frame. flip must list it exactly like the variadic shim."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    for n in ("rust_varargs_shim.c", "rust_setjmp_shim.c"):
        (tmp_path / "m" / n).write_text("/* shim */\n")
    state = {"stem": "m", "crate": "m-rust", "target": "m", "module_dir": "m", "tus": ["m/a.c"]}
    cml = "list(APPEND SOURCE\n    a.c\n    m.h)\n\nadd_executable(m ${SOURCE} m.rc)\n"
    out = port.flip_cmake(cml, state)
    assert "    rust_cohab_stub.c\n    rust_setjmp_shim.c\n    rust_varargs_shim.c\n    m.h)" in out
    assert port.flip_cmake(out, state) == out, "idempotent"


def test_shims_list_closing_on_its_last_source_still_names_every_live_source():
    """windowscodecs: the list's `)` rode on a generated widl proxy, so the flip found no live
    source at all and refused the cell half."""
    cml = (
        "add_library(windowscodecs_shims OBJECT\n"
        "    # bitmap.c  # replaced by Rust (windowscodecs-rust/src/windowscodecs/bitmap.rs)\n"
        "    rust_cohab_stub.c\n"
        "    rust_setjmp_shim.c\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/proxy.dlldata.c\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/windowscodecs_wincodec_p.c)\n"
        "target_link_libraries(windowscodecs_shims PRIVATE wine)\n"
    )
    assert port._live_shim_sources(cml, "windowscodecs") == [
        "rust_cohab_stub.c",
        "rust_setjmp_shim.c",
        "proxy.dlldata.c",
        "windowscodecs_wincodec_p.c",
    ]
    own_line = "add_library(m_shims OBJECT\n    # a.c  # replaced by Rust (m-rust/src/a.rs)\n    rust_cohab_stub.c\n)\n"
    assert port._live_shim_sources(own_line, "m") == ["rust_cohab_stub.c"]


def test_a_cell_declared_inside_an_if_block_is_still_recognized():
    """dbghelp's cell sits indented under `if(NOT (NOT CMAKE_CROSSCOMPILING))`: column-0
    anchors missed it, so flip called a cell that compiled every TU 'already flipped'."""
    cml = (
        "if(NOT (NOT CMAKE_CROSSCOMPILING))\n"
        "    add_library(dbghelp_shims OBJECT coff.c dbghelp.c rosstubs.c)\n"
        "    add_cargo_module(dbghelp dbghelp-cargo dbghelp.dll\n"
        "        KIND win32dll)\n"
        "endif()\n"
    )
    state = {"stem": "dbghelp", "target": "dbghelp", "tus": ["dll/win32/dbghelp/coff.c"]}
    assert port._body_less_cell(cml, "dbghelp") == "dbghelp-cargo"
    assert port._cell_compiles_translated_tus(cml, state)
    assert port._live_shim_sources(cml, "dbghelp") == ["coff.c", "dbghelp.c", "rosstubs.c"]
    exploded = port._explode_inline_sources(cml, "dbghelp_shims")
    assert (
        "    add_library(dbghelp_shims OBJECT\n        coff.c\n        dbghelp.c\n        rosstubs.c)"
        in exploded
    )


def test_flip_comments_the_targets_own_list_not_a_host_list_naming_the_same_tu():
    """dbghelp: the host `dbghelphost` SOURCE list (stays C) names dbghelp.c before the cell's
    shims do; the flip commented the host list and left the shims compiling the C."""
    cml = (
        "if(NOT CMAKE_CROSSCOMPILING)\n"
        "    list(APPEND SOURCE\n"
        "        dbghelp.c\n"
        "        )\n"
        "    add_library(dbghelphost ${SOURCE})\n"
        "else()\n"
        "    add_library(dbghelp_shims OBJECT\n"
        "        dbghelp.c\n"
        "        rosstubs.c)\n"
        "endif()\n"
    )
    state = {
        "stem": "dbghelp",
        "target": "dbghelp",
        "module_dir": "dll/win32/dbghelp",
        "crate": "dbghelp-rust",
        "tus": ["dll/win32/dbghelp/dbghelp.c"],
    }
    out = port._comment_out_tus(cml, state, "dbghelp_shims")
    host, cell = out.split("else()")
    assert "        dbghelp.c\n" in host and "# dbghelp.c" not in host
    assert "# dbghelp.c  # replaced by Rust" in cell


def test_crt_data_is_read_through_its_accessor(tmp_path):
    # clipbrd/mplay32: `__argc`/`__wargv` are dllimport data, reachable only via the IAT slot.
    rs = tmp_path / "main.rs"
    rs.write_text(
        "fn f() {\n    let n = __argc;\n    let a = *__wargv.offset(1);\n    __p___argc();\n}\n"
    )
    assert port._crt_data_globals(rs) == ["__argc x1", "__wargv x1"]
    out = rs.read_text()
    assert "let n = (*__p___argc());" in out and "*(*__p___wargv()).offset(1)" in out
    assert "    __p___argc();" in out  # an existing accessor call is untouched
    local = tmp_path / "local.rs"
    local.write_text("fn f(__argc: i32) -> i32 { __argc }\n")
    assert port._crt_data_globals(local) == []


def test_trace_on_names_the_channel_static(tmp_path):
    # TRACE_ON(ch) pastes `&__wine_dbch_##ch`, which macro_rules cannot.
    rs = tmp_path / "x.rs"
    rs.write_text("fn f() { if TRACE_ON(extrac32) != 0 {} if WINE_WARN_ON(foo) != 0 {} }\n")
    port._wine_debug_storage(rs)
    out = rs.read_text()
    assert "TRACE_ON!(__wine_dbch_extrac32)" in out and "WARN_ON!(__wine_dbch_foo)" in out


def test_stdio_streams_are_the_iob_entries(tmp_path):
    rs = tmp_path / "f.rs"
    rs.write_text("fn f() { fprintf(stderr, m); fgetws(b, 9, stdin); }\n")
    assert port._crt_data_globals(rs) == ["stdin x1", "stderr x1"]
    assert "fprintf(__iob_func().add(2), m)" in rs.read_text()
    assert "fgetws(b, 9, __iob_func().add(0))" in rs.read_text()


def test_an_all_zero_array_field_takes_its_length_from_the_type(tmp_path):
    # mplay32: c2rust froze amd64's 6-byte TBBUTTON.bReserved; i386's is 2.
    rs = tmp_path / "t.rs"
    rs.write_text(
        "static B: [T; 1] = [T { a: 1, bReserved: [0 as ::core::ffi::c_int as BYTE, 0, 0, 0, 0, 0], c: [1, 0] }];\n"
    )
    assert port._zero_array_literals(rs) == ["bReserved"]
    out = rs.read_text()
    assert "bReserved: unsafe { ::core::mem::zeroed() }" in out and "c: [1, 0]" in out


def test_c2rust_prelude_field_renames_are_undone(tmp_path):
    rs = tmp_path / "e.rs"
    rs.write_text("fn f(d: *mut D) { if (*d).Option_0 == 1 { Option_0(); } }\n")
    assert port._c2rust_prelude_fields(rs) == 1
    assert "(*d).Option == 1 { Option_0(); }" in rs.read_text()


def test_long_double_is_f64_on_every_reactos_target(tmp_path):
    # calc: c2rust's c_longdouble, an invented placeholder and an f128 crate; -mlong-double-64.
    rs = tmp_path / "r.rs"
    rs.write_text(
        "fn f() { a = (x & y) as core::ffi::c_longdouble; b = z as core::ffi::c_longdouble_placeholder;\n"
        "  c = ::f128::f128::new(!n.i).to_f64().unwrap(); }\n"
    )
    assert port._long_double_f64(rs) == 3
    out = rs.read_text()
    assert "(x & y) as f64" in out and "z as f64" in out and "((!n.i) as f64)" in out


def test_c2rust_anonymous_members_take_bindgen_names(tmp_path):
    island = (
        "pub struct _NID {\n    pub cbSize: u32,\n    pub __bindgen_anon_1: _NID__bindgen_ty_1,\n}\n"
        "pub union _NID__bindgen_ty_1 {\n    pub uTimeout: u32,\n    pub uVersion: u32,\n}\n"
    )
    rs = tmp_path / "m.rs"
    rs.write_text(
        "static mut nid: NID = _NID { cbSize: 0, c2rust_unnamed: C2RustUnnamed { uTimeout: 0 }, };\n"
        "fn f() { let a = si.c2rust_unnamed.c2rust_unnamed.wProcessorArchitecture; }\n"
    )
    port._c2rust_unnamed(rs, island)
    out = rs.read_text()
    assert "__bindgen_anon_1: _NID__bindgen_ty_1 { uTimeout: 0 }" in out
    assert "let a = si.wProcessorArchitecture;" in out


def test_an_anonymous_type_no_arch_finds_is_not_agreed(tmp_path, monkeypatch):
    # mmc: every arch found 0 matches, the miss was recorded as the string "0 candidates",
    # the set held one string -- "agreed" -- and it was written into mscfile.rs.
    from rustconv import c2rust_anchor

    monkeypatch.setattr(
        c2rust_anchor, "_native_text", lambda f, arch: "pub struct Other { pub a: i32 }\n"
    )
    agreed, differs = c2rust_anchor.anonymous_types(
        tmp_path / "x.c", {"C2RustUnnamed_7": frozenset({"x", "y"})}
    )
    assert agreed == {} and "C2RustUnnamed_7" in differs


def test_a_rust_str_passed_to_c_gets_its_nul(tmp_path):
    # magnify: "1".as_ptr() to CB_ADDSTRING read on past the literal.
    rs = tmp_path / "m.rs"
    rs.write_text(
        'fn f() { g("1".as_ptr()); MessageBox(h, TEXT!("Help").as_ptr() as LPCSTR); '
        'k(b"ok\\0".as_ptr()); j("done\\0".as_ptr()); }\n'
    )
    assert port._c_str_literals(rs) == ["1", "Help"]
    out = rs.read_text()
    assert 'g(b"1\\0".as_ptr())' in out and 'MessageBox(h, b"Help\\0".as_ptr() as LPCSTR)' in out
    assert 'k(b"ok\\0".as_ptr())' in out and 'j("done\\0".as_ptr())' in out


def test_a_derive_mode_override_is_remembered_for_later_stages(tmp_path, monkeypatch):
    # winegdi links into gdi32 from another CMakeLists, so derive cannot infer its mode;
    # the --usermode given once must reach every later re-derive without being repeated.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    mod = tmp_path / "win32ss" / "gdi" / "gdi32" / "wine"
    mod.mkdir(parents=True)
    for stem, target, extra in (
        ("winegdi", "winegdi", {"mode_override": True}),
        ("other", "other", {"usermode": False}),
    ):
        (tmp_path / "state" / stem).mkdir(parents=True)
        state = {"stem": stem, "module_dir": "win32ss/gdi/gdi32/wine", "target": target}
        (tmp_path / "state" / stem / "state.json").write_text(json.dumps({**state, **extra}))
    assert port.recorded_mode(mod, "winegdi") is True
    assert port.recorded_mode(mod, "other") is None  # an inferred mode is not an override
    assert port.recorded_mode(mod, None) is True  # the CLI omits --target for a lone target


def test_derive_reads_a_64bit_only_module_on_an_arch_that_builds_it(tmp_path, monkeypatch):
    """wow64.dll's whole target sits inside `if(ARCH STREQUAL "arm64" OR ARCH STREQUAL
    "amd64")`; derive was hard-wired to i386 and refused it as having no add_library()."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    mod = tmp_path / "dll" / "w64"
    mod.mkdir(parents=True)
    (mod / "CMakeLists.txt").write_text(
        'if(ARCH STREQUAL "arm64" OR ARCH STREQUAL "amd64")\n'
        "add_library(w64 MODULE a.c)\nset_module_type(w64 win32dll)\nendif()\n"
    )
    (mod / "a.c").write_text("int a(void) { return 0; }\n")
    assert port._home_arch(mod, None) == "amd64"
    (mod / "CMakeLists.txt").write_text("set(X 1)\n")
    with pytest.raises(port.pd.ProfileDeriveError, match="no add_library"):
        port._home_arch(mod, None)


def test_keep_c_tus_are_split_out_before_the_island_is_derived(tmp_path, monkeypatch):
    """A kept-C TU must not shape the island: wow64_thunks.c #includes a codegen table whose
    typedefs broke the whole wrapper when it was derived over every compiled TU."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    tus = [tmp_path / "dll/w64" / n for n in ("a.c", "thunks.c", "win32k.c")]
    rest, stay = port._keep_c_split(tus, {"thunks.c", "dll/w64/win32k.c"}, "w64")
    assert [p.name for p in rest] == ["a.c"]
    assert [p.name for p in stay] == ["thunks.c", "win32k.c"]
    with pytest.raises(port.PortError, match="names no compiled TU"):
        port._keep_c_split(tus, {"gone.c"}, "w64")


def test_token_pasting_macros_and_their_callers_are_hand_ports():
    from types import SimpleNamespace as M

    macros = {
        "CS_StrA": M(body="((LPCSTR)(pCS) + (pCS)->dw##Name##Offset)"),
        "CS_StrW": M(body="((LPCWSTR)CS_StrA(pCS, Name))"),
        "CS_Wrap": M(body="CS_StrW(p, n)"),
        "ALIGN_DWORD": M(body="(((len) + 3) & ~3)"),
        # cmd's console.h: GNU's comma swallow, not pasting.
        "ConOutPrintf": M(body="ConPrintf(StdOut, (szStr), ##__VA_ARGS__)"),
    }
    kept, pasting = port._without_token_pasting(macros)
    assert list(kept) == ["ALIGN_DWORD", "ConOutPrintf"]
    assert pasting == ["CS_StrA", "CS_StrW", "CS_Wrap"]


def test_each_source_list_gets_its_own_stub():
    lines = [
        "list(APPEND VISTA_SOURCE",
        "     # wine/win.c  # replaced by Rust (x.rs)",
        "     )",
        "list(APPEND SOURCE",
        "    # dpi.c  # replaced by Rust (y.rs)",
        "    rust_cohab_stub.c",
        "    )",
    ]
    assert not port._list_has_stub(lines, 1)
    assert port._list_has_stub(lines, 4)


def test_flip_links_with_the_targets_own_link_signature():
    state = {
        "stem": "winegdi",
        "crate": "winegdi-rust",
        "target": "winegdi",
        "module_dir": "win32ss/gdi/gdi32/wine",
        "tus": [],
    }
    cml = "add_library(winegdi STATIC ${SOURCE})\ntarget_link_libraries(winegdi PRIVATE pseh)\n"
    out = port.flip_cmake(cml, state)
    assert "target_link_libraries(winegdi PRIVATE ${winegdi_rust_LIB})" in out


def test_flipping_a_cpp_module_drops_the_cpp_standard_library():
    """drwtsn32: cppstl pulled libmingwex in beside the Rust CRT startup (duplicate symbol)."""
    state = {
        "stem": "drwtsn32",
        "crate": "drwtsn32-rust",
        "target": "drwtsn32",
        "module_dir": "base/applications/drwtsn32",
        "tus": [],
        "cpp_tus": ["base/applications/drwtsn32/main.cpp"],
    }
    cml = (
        "add_executable(drwtsn32 ${CPP_SOURCE} drwtsn32.rc)\n"
        "target_link_libraries(drwtsn32 udmihelp cppstl atl_classes)\n"
    )
    out = port.flip_cmake(cml, state)
    assert "target_link_libraries(drwtsn32 udmihelp atl_classes)" in out
    assert "cppstl" not in out


def test_a_cpp_module_gets_a_cpp_stub_tu():
    """The stub is the module's last compile command once every TU flips; a C stub of a C++
    module lacks the C++-only include directories the tools borrow (msutb's ATL)."""
    from rustconv.port import _stub_name

    assert _stub_name({"cpp_tus": ["base/ctf/msutb/msutb.cpp"]}) == "rust_cohab_stub.cpp"
    assert _stub_name({"tus": ["dll/win32/x/x.c"]}) == "rust_cohab_stub.c"


def test_a_copy_naming_its_source_crates_private_type_is_refused(tmp_path, monkeypatch):
    # regedit got ucrt-rust's `qsort(.., comp: Compare)`; `Compare` is ucrt's own alias.
    rust = tmp_path / "sdk" / "lib" / "rust"
    (rust / "ucrt-rust" / "src").mkdir(parents=True)
    (rust / "ucrt-rust" / "src" / "q.rs").write_text("type Compare = Option<fn()>;\n")
    monkeypatch.setattr(port, "REPO", tmp_path)
    from rustconv.prelude_resolve import Item

    priv = Item(
        "fn", "pub fn qsort(b: *mut c_void, n: usize, comp: Compare);", None, "ucrt-rust/src/q.rs"
    )
    ok = Item(
        "fn", "pub fn qsort(b: *mut c_void, n: usize, comp: PFN);", None, "ucrt-rust/src/q.rs"
    )
    assert port._private_types(priv, {"PFN"}) == {"Compare"}
    assert port._private_types(ok, {"PFN"}) == set()
    rel = Item(
        "fn",
        "pub fn qsort(b: *mut c_void, cmp: super::super::CntCmpFn);",
        None,
        "cnt-rust/src/g.rs",
    )
    assert port._private_types(rel, set()) == {"super::super::CntCmpFn"}


def test_a_copy_naming_a_crate_the_target_lacks_is_refused(tmp_path):
    # msi got shell32's `RegisterTypeLib(tlib: *mut com_sys::ITypeLib, ..)`: E0433.
    from rustconv.prelude_resolve import Item

    item = Item(
        "fn",
        "pub fn RegisterTypeLib(tlib: *mut com_sys::ITypeLib, n: ::core::ffi::c_int);",
        '"system"',
        "shell32-rust/src/registration.rs",
    )
    (tmp_path / "Cargo.toml").write_text(
        '[package]\nname = "x"\n[dependencies]\nntdll-sys = { path = "../ntdll-sys" }\n'
    )
    deps = port._dependency_idents(tmp_path)
    assert deps == {"ntdll_sys"}
    assert port._private_types(item, {"ITypeLib"}, deps) == {"com_sys::ITypeLib"}
    assert port._private_types(item, {"ITypeLib"}, deps | {"com_sys"}) == set()


def test_a_negative_fact_of_an_unsigned_type_is_its_bit_pattern():
    # calc: clang evaluated _UI64_MAX to -1; `pub const _UI64_MAX: u64 = -1;` is E0600.
    from rustconv.prelude_resolve import render_facts

    out = render_facts({"_UI64_MAX": ("u64", -1, "fun_ieee.c")})
    assert "pub const _UI64_MAX: u64 = 0xFFFFFFFFFFFFFFFF; // clang, fun_ieee.c" in out


def test_a_const_rewriting_an_sdk_macro_from_memory_is_dropped(tmp_path, monkeypatch):
    # regedit's regproc.rs: `HKEY_CLASSES_ROOT = 0x80000000usize as HKEY` zero-extends what
    # winreg.h sign-extends. The module's own #define (MAX_X) is not the header's.
    from rustconv import sdk_macros

    rs, c = tmp_path / "regproc.rs", tmp_path / "regproc.c"
    rs.write_text(
        "pub const HKEY_CLASSES_ROOT: HKEY = 0x80000000usize as HKEY;\n"
        "pub const MAX_X: u32 = 4;\nconst LOCAL: u32 = 1;\nfn f() {}\n"
    )
    c.write_text("#define MAX_X 4\n")
    monkeypatch.setattr(
        sdk_macros,
        "object_expansions",
        lambda repo, src, names: {n: "x" for n in names if n.startswith("HKEY_") or n == "MAX_X"},
    )
    assert port._drop_sdk_macro_shadows(rs, c) == ["HKEY_CLASSES_ROOT"]
    out = rs.read_text()
    assert "HKEY_CLASSES_ROOT" not in out and "MAX_X" in out and "LOCAL" in out


def test_reactos_gates_are_settled_to_the_live_arm(tmp_path):
    # regedit's regproc.rs: both arms, gated on things Rust never sets -> Wine's arm compiled.
    rs = tmp_path / "regproc.rs"
    rs.write_text(
        'fn a() {\n    if cfg!(feature = "reactos") {\n        live1();\n    } else {\n        wine1(x, 1);\n    }\n}\n'
        'fn b() {\n    #[cfg(feature = "reactos")]\n    live2();\n    #[cfg(not(feature = "reactos"))]\n    wine2();\n}\n'
        "fn c() {\n    const REACTOS: bool = false;\n    if REACTOS {\n        live3();\n    } else {\n        wine3();\n    }\n}\n"
        "fn d() {\n    #[cfg(not(reactos))]\n    {\n        wine4();\n    }\n    if true { keep(); }\n}\n"
    )
    assert port._reactos_gates(rs) > 0
    out = rs.read_text()
    for live in ("live1()", "live2()", "live3()", "keep()"):
        assert live in out
    assert "wine1" not in out and "wine3" not in out
    gate = "#[cfg(any())] /* C: #ifndef __REACTOS__ */"
    assert f"{gate}\n    wine2();" in out and f"{gate}\n    {{\n        wine4();" in out
    assert 'feature = "reactos"' not in out


def test_file_inside_concat_stays_a_literal(tmp_path):
    # dsound: C's `__FILE__ ": DirectSoundDevice.mixlock"` -> concat!(__FILE__, ".."), and the
    # pointer form of file!() inside it is "expected a literal".
    rs = tmp_path / "s.rs"
    rs.write_text('fn f() { x = concat!(__FILE__, ": lock\\0").as_ptr(); g(__FILE__, h(1)); }\n')
    assert port._builtin_location_macros(rs) == 2
    out = rs.read_text()
    assert 'concat!(file!(), ": lock\\0").as_ptr()' in out
    assert 'g(concat!(file!(), "\\0").as_ptr(), h(1))' in out


def test_file_and_line_are_rusts_own(tmp_path):
    # regedit: `pub const __LINE__: i32 = 7` came from the clang facts probe.
    rs = tmp_path / "s.rs"
    rs.write_text('fn f() { DbgPrint(b"%s:%d\\0".as_ptr(), __FILE__, __LINE__); } // __FILE__\n')
    assert port._builtin_location_macros(rs) == 3
    out = rs.read_text()
    assert (
        'DbgPrint(b"%s:%d\\0".as_ptr(), concat!(file!(), "\\0").as_ptr(), (line!() as ::core::ffi::c_int))'
        in out
    )
    assert "__LINE__" in port._COMPILER_BUILTIN_MACROS


def test_the_iob_array_is_reached_through_its_accessor(tmp_path):
    # regedit: `(&raw mut _iob as *mut FILE).offset(1)` -> undefined `_iob` at link.
    rs = tmp_path / "r.rs"
    rs.write_text("fn f() { file = (&raw mut _iob as *mut FILE).offset(1) as *mut FILE; }\n")
    assert port._crt_data_globals(rs) == ["_iob x1"]
    assert "(__iob_func() as *mut FILE).offset(1)" in rs.read_text()


def test_a_static_the_c_only_declares_extern_is_not_a_second_definition(tmp_path):
    # regedit's framewnd.c: `extern WCHAR Suggestions[256];` -- childwnd.c defines it.
    rs, c = tmp_path / "framewnd.rs", tmp_path / "framewnd.c"
    rs.write_text(
        "pub static mut Suggestions: [WCHAR; 256] = [0; 256];\n"
        "static mut hMenuFrame: HMENU = core::ptr::null_mut();\nfn f() {}\n"
    )
    c.write_text("extern WCHAR Suggestions[256];\nHMENU hMenuFrame;\n")
    assert port._extern_only_statics(rs, c) == ["Suggestions"]
    assert "Suggestions" not in rs.read_text() and "hMenuFrame" in rs.read_text()


def test_a_stale_import_of_a_variadic_entry_is_dropped(tmp_path):
    # cmd: dir.rs had `use crate::cmd::console::ConOutPrintfPaging;` (E0603 once console.rs's
    # extern block moved to the prelude); an ordinary sibling import stays.
    rs = tmp_path / "dir.rs"
    rs.write_text(
        "use crate::cmd::console::ConOutPrintfPaging;\n"
        "use crate::cmd::console::ConOutResPaging;\n"
        "use crate::prelude::*;\n"
    )
    port._drop_stale_variadic_imports([rs], {"ConOutPrintfPaging", "ErrorMessage"})
    assert rs.read_text() == "use crate::cmd::console::ConOutResPaging;\nuse crate::prelude::*;\n"


def test_a_derived_arm_keeps_the_old_arms_hand_section():
    old = (
        'case "$DRIVER" in\n'
        "  cmd)\n    BLOCKLIST_FUNCS=0\n"
        "    # >>> hand\n    EXTRA_BL_ITEMS=( _CON_STREAM )\n    # <<< hand\n"
        "    ;;\n"
        '  *) echo "unknown driver"\n'
    )
    new_arm = "  cmd)\n    BLOCKLIST_FUNCS=1\n    ;;\n"
    out = port.upsert_profile_arm(old, new_arm, "cmd")
    assert "BLOCKLIST_FUNCS=1\n    # >>> hand\n    EXTRA_BL_ITEMS=( _CON_STREAM )\n" in out
    assert "BLOCKLIST_FUNCS=0" not in out and out.count("# >>> hand") == 1
    assert port.upsert_profile_arm(out, new_arm, "cmd") == out  # stable on re-derive


def _dep_tree(tmp_path):
    """msutb-rust depending on cicero-rust, whose cppapp rendered CUIFWindow."""
    dep = tmp_path / "cicero-rust"
    (dep / "src" / "cicero").mkdir(parents=True)
    (dep / "src" / "cicero" / "cpp_classes.rs").write_text(
        "#[repr(C)]\npub struct CUIFWindow {\n    pub m_hWnd: HWND,\n}\n"
    )
    (dep / "src" / "cicero" / "cicbase.rs").write_text(
        "pub unsafe fn cicMemFree(p: *mut c_void) {}\nfn private_one() {}\n"
    )
    crate = tmp_path / "msutb-rust"
    (crate / "src" / "msutb").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[dependencies]\ncicero-rust = { path = "../cicero-rust" }\n')
    return crate


def test_an_island_copy_of_a_dependencys_class_becomes_its_re_export(tmp_path):
    crate = _dep_tree(tmp_path)
    island = crate / "src" / "types_msutb.rs"
    island.write_text(
        "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct CUIFWindow {\n"
        "    pub vtable_: *const CUIFWindow__bindgen_vtable,\n}\npub struct KEEP { pub x: i32 }\n"
    )
    done = port._defer_island_classes(crate / "src", "msutb", "")
    assert done == ["CUIFWindow"]
    text = island.read_text()
    assert "pub use cicero_rust::cicero::cpp_classes::CUIFWindow;" in text
    assert "vtable_" not in text and "#[derive" not in text and "KEEP" in text


def test_the_islands_call_wrappers_go_with_an_interface_cppapp_lays_out(tmp_path):
    # rshell: cppapp lays out IWinEventHandler from its DECLARE_INTERFACE_, wrappers too;
    # the island's `impl IWinEventHandler` beside them was E0592 for every method.
    src = tmp_path / "src"
    src.mkdir()
    island = src / "types_amd64.rs"
    island.write_text(
        "pub struct IWinEventHandler {\n    pub lpVtbl: *mut IWinEventHandlerVtbl,\n}\n"
        "impl IWinEventHandler {\n    pub unsafe fn AddRef(&mut self) -> ULONG {\n"
        "        match x { Some(f) => f(self), None => panic!() }\n    }\n}\n"
        "impl KEEP {\n    pub fn k() {}\n}\n"
    )
    generated = (
        "pub struct IWinEventHandler {\n    pub lpVtbl: *mut IWinEventHandlerVtbl,\n}\n"
        "impl IWinEventHandler {\n}\n"
    )
    assert port._defer_island_classes(src, "rshell", generated) == ["IWinEventHandler"]
    text = island.read_text()
    assert "AddRef" not in text and "impl KEEP {" in text
    assert "pub use crate::rshell::cpp_classes::IWinEventHandler;" in text


def test_an_island_reexport_follows_a_static_cppapp_now_renders(tmp_path):
    # rshell: CLSID_QuickLaunchBand moved from the unit into cpp_classes.rs, and the island
    # still re-exported the unit's copy, which drop_generated_statics had removed (E0603).
    src = tmp_path / "src"
    src.mkdir()
    island = src / "types_amd64.rs"
    island.write_text(
        "pub use crate::rshell::CQuickLaunchBand_cpp_h::CLSID_QuickLaunchBand;\n"
        "pub use crate::rshell::misc_cpp_h::KeepMe;\n"
    )
    generated = "pub static mut CLSID_QuickLaunchBand: GUID = GUID { Data1: 0 };\n"
    assert port._defer_island_classes(src, "rshell", generated) == ["CLSID_QuickLaunchBand"]
    assert island.read_text() == (
        "pub use crate::rshell::cpp_classes::CLSID_QuickLaunchBand; // port cppapp owns it\n"
        "pub use crate::rshell::misc_cpp_h::KeepMe;\n"
    )


def test_resolve_wires_a_dependencys_pub_definitions_once(tmp_path):
    crate = _dep_tree(tmp_path)
    found = port._dep_definitions({"cicMemFree", "private_one", "Nowhere"}, crate)
    assert found == {"cicMemFree": "cicero_rust::cicero::cicbase"}
    prelude = crate / "src" / "prelude.rs"
    prelude.write_text("use core::ffi::c_void;\n")
    port._write_dep_block(prelude, found)
    port._write_dep_block(prelude, found)  # a later pass rewrites the block in place
    text = prelude.read_text()
    assert text.count(port._DEP_BEGIN) == 1
    assert "pub use cicero_rust::cicero::cicbase::{cicMemFree};" in text


def test_a_cxx_overload_of_a_crt_name_is_not_exported(tmp_path):
    """drwtsn32's `int abort(FILE*, int)`: an unmangled Rust `abort` would replace the CRT's."""
    from rustconv import port

    f = tmp_path / "main_cpp_h.rs"
    f.write_text(
        '#[no_mangle]\npub unsafe extern "C" fn abort(output: *mut FILE, err: i32) -> i32 { err }\n'
        '#[no_mangle]\npub unsafe extern "C" fn PrintBugreport(output: *mut FILE) {}\n'
    )
    assert port._cxx_unexport_crt_overloads(f) == ["abort"]
    text = f.read_text()
    assert '#[no_mangle]\npub unsafe extern "C" fn abort' not in text
    assert '#[no_mangle]\npub unsafe extern "C" fn PrintBugreport' in text


def test_iob_stream_indexing_becomes_the_crt_accessor(tmp_path):
    """drwtsn32's `stdout`: `addr_of_mut!(_iob[1])` on a `[FILE; 0]` is an unconditional panic."""
    from rustconv import port

    f = tmp_path / "main_cpp_h.rs"
    f.write_text(
        "if output != (core::ptr::addr_of_mut!(_iob[1]) as *mut FILE) {}\n"
        "fputs(s, &mut _iob[2 as usize]);\n"
    )
    assert port._iob_streams(f) == 2
    assert f.read_text() == (
        "if output != (__iob_func().add(1)) {}\nfputs(s, __iob_func().add(2));\n"
    )


def test_a_translated_fn_pointer_typedef_becomes_nullable(tmp_path):
    """msctf's LPFNCONSTRUCTOR as a bare `fn`: zeroing its holder is invalid_value UB."""
    from rustconv import port

    f = tmp_path / "msctf_cpp_h.rs"
    f.write_text(
        "pub type LPFNCONSTRUCTOR =\n"
        '    unsafe extern "C" fn(pUnkOuter: *mut IUnknown, ppvOut: *mut *mut IUnknown) -> HRESULT;\n'
        "pub struct E { pub constructor: Option<LPFNCONSTRUCTOR>, }\n"
        "pub type PAtsEntry = *mut AtsEntry;\n"
    )
    assert port._option_fn_aliases(f) == ["LPFNCONSTRUCTOR"]
    text = f.read_text()
    assert 'pub type LPFNCONSTRUCTOR =\n    Option<unsafe extern "C" fn(' in text
    assert "-> HRESULT>;" in text
    assert "pub constructor: LPFNCONSTRUCTOR," in text
    assert "pub type PAtsEntry = *mut AtsEntry;" in text
    assert port._option_fn_aliases(f) == []  # idempotent: Option<..> no longer matches


def test_an_sdk_aliased_import_links_the_real_symbol(tmp_path, monkeypatch):
    """mmc_new declared `DefMDIChildProc`, which only exists as DefMDIChildProcW."""
    from rustconv import macro_authority, port

    monkeypatch.setattr(
        macro_authority,
        "identifier_aliases",
        lambda repo, src: {"DefMDIChildProc": "DefMDIChildProcW"},
    )
    f = tmp_path / "CConsoleWnd_cpp_h.rs"
    f.write_text(
        'extern "system" {\n'
        "    fn DefMDIChildProc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;\n"
        "    fn GetTickCount() -> DWORD;\n"
        "}\n"
    )
    assert port._aw_extern_link_names(f, tmp_path / "CConsoleWnd.cpp") == [
        "DefMDIChildProc -> DefMDIChildProcW"
    ]
    text = f.read_text()
    assert '    #[link_name = "DefMDIChildProcW"]\n    fn DefMDIChildProc(' in text
    assert "    fn GetTickCount() -> DWORD;" in text
    assert port._aw_extern_link_names(f, tmp_path / "CConsoleWnd.cpp") == []  # idempotent


def test_gen_arm_write_is_locked_and_atomic(tmp_path, monkeypatch):
    # Three integration agents re-derived concurrently; a running bash read a half-rewritten
    # gen_driver_types.sh. The writer re-reads under a lock and swaps the inode.
    gen = tmp_path / "gen_driver_types.sh"
    gen.write_text(
        'case "$1" in\n  a)\n    X=1\n    ;;\n  *) echo "unknown driver $1"; exit 1 ;;\nesac\n'
    )
    monkeypatch.setattr(port, "GEN", gen)
    ino = gen.stat().st_ino
    port._write_gen_arm("  b)\n    Y=2\n    ;;\n", "b")
    text = gen.read_text()
    assert "  a)\n    X=1" in text and "  b)\n    Y=2" in text
    assert gen.stat().st_ino != ino  # replaced, not rewritten in place
    port._write_gen_arm("  b)\n    Y=2\n    ;;\n", "b")  # idempotent
    assert gen.read_text() == text


def test_conutils_streams_are_values_not_places(tmp_path):
    rs = tmp_path / "n.rs"
    rs.write_text(
        "fn f() { ConPuts((addr_of_mut!(StdOut)).cast(), s); ConPrintf(&raw mut StdErr, f); "
        "ConPuts(StdOut, s); let csStdOut_p = addr_of_mut!(csStdOut); }\n"
    )
    assert port._con_stream_values(rs) == 2
    out = rs.read_text()
    assert "ConPuts(StdOut, s); ConPrintf(StdErr, f); ConPuts(StdOut, s);" in out
    assert "addr_of_mut!(csStdOut)" in out


def test_an_ansi_t_literal_gets_its_nul_too(tmp_path):
    # arp (ANSI): `_T!("%s").as_ptr()` -- printf read on through rodata.
    rs = tmp_path / "arp.rs"
    rs.write_text(
        'fn f() { printf(_T!("%s").as_ptr(), s); sprintf(b, _T!(" %02X").as_ptr(), c); }\n'
    )
    assert port._c_str_literals(rs) == ["%s", " %02X"]
    assert 'printf(b"%s\\0".as_ptr(), s); sprintf(b, b" %02X\\0".as_ptr(), c);' in rs.read_text()


def test_a_const_array_whose_pointer_escapes_becomes_static(tmp_path):
    # attrib: `pszFileName = (ALL_FILES_PATTERN).as_mut_ptr();` -- a dangling temporary.
    rs = tmp_path / "attrib.rs"
    rs.write_text(
        "pub const ALL_FILES_PATTERN: [u16; 4] = [42, 46, 42, 0];\n"
        "const RO: [u16; 2] = [1, 0];\nconst SIZES: [u32; 2] = [1, 2];\n"
        "fn f() { p = (ALL_FILES_PATTERN).as_mut_ptr(); q = RO.as_ptr(); n = SIZES[1]; }\n"
    )
    assert port._pointed_const_arrays(rs) == ["ALL_FILES_PATTERN", "RO"]
    out = rs.read_text()
    assert "pub static mut ALL_FILES_PATTERN: [u16; 4]" in out and "static RO: [u16; 2]" in out
    assert "const SIZES: [u32; 2]" in out


def test_an_extern_iob_declaration_goes_with_its_uses(tmp_path):
    # finger's net.rs: `extern { static mut _iob: FILE; }` + addr_of_mut!(_iob).offset(2).
    rs = tmp_path / "net.rs"
    rs.write_text(
        'extern "C" {\n    static mut _iob: FILE;\n}\n'
        "fn f() { fprintf((core::ptr::addr_of_mut!(_iob)).offset(2) as *mut FILE, s); }\n"
    )
    assert port._crt_data_globals(rs) == ["_iob x1"]
    out = rs.read_text()
    assert (
        "static mut _iob" not in out and "fprintf((__iob_func()).offset(2) as *mut FILE, s)" in out
    )


def test_translate_sees_a_placeholder_island(tmp_path, monkeypatch):
    # wscript's IArguments2Vtbl lives only in its own island; translating before `port
    # island` bought every body and then refused at stitching.
    monkeypatch.setattr(port, "REPO", tmp_path)
    src = tmp_path / "sdk/lib/rust/x-rust/src"
    src.mkdir(parents=True)
    (src / "types_amd64.rs").write_text('compile_error!("types_amd64.rs is a placeholder: run x");')
    assert port._island_is_placeholder({"crate": "x-rust"})
    (src / "types_amd64.rs").write_text("pub struct IArguments2Vtbl {}")
    assert not port._island_is_placeholder({"crate": "x-rust"})


def test_a_bare_ansi_t_literal_gets_a_nul_terminated_pointer(tmp_path):
    # nslookup (ANSI): `_tprintf(_T!("..."))` with no `.as_ptr()` -- 50 E0308s whose
    # obvious hand fix ships the string NUL-less.
    crate = tmp_path / "x-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "src/prelude.rs").write_text(
        "#[macro_export] macro_rules! _T { ($p0:expr $(,)?) => { $p0 }; }\n"
    )
    assert port._ansi_t_identity(crate)
    rs = tmp_path / "n.rs"
    src = 'fn f() { _tprintf(_T!("len %d\\n"), n); _tprintf(_T!("ok\\0").as_ptr()); }\n'
    rs.write_text(src)
    assert port._c_str_literals(rs, ansi_t=True) == ["len %d\\n"]
    assert '_tprintf(b"len %d\\n\\0".as_ptr() as *const ::core::ffi::c_char, n)' in rs.read_text()
    rs.write_text(src)
    assert port._c_str_literals(rs) == []  # a UNICODE module's `_T!` is left to fail loudly


def test_replay_leaves_one_trailing_newline(tmp_path):
    # fsutil's prelude and netsh.rs ended in a blank line after every replay, which
    # `git diff --check` refuses.
    (tmp_path / "a.rs").write_text("fn a() {}\n\n")
    (tmp_path / "b.rs").write_text("fn b() {}\n")
    assert port._one_trailing_newline(tmp_path) == 1
    assert (tmp_path / "a.rs").read_text() == "fn a() {}\n"


def test_a_hand_fixed_twin_keeps_its_trampoline(tmp_path):
    # netsh's banked PrintMessage_v is still `F_v(.., ap_list)`: dropping its trampoline left
    # every caller of PrintMessage unresolved after a replay. ndis banked a plain fixed-arity
    # NdisWriteErrorLogEntry under the twin's name, which replaces it.
    twin = 'pub unsafe extern "C" fn PrintMessage_v(f: LPCWSTR, ap_list: *mut c_void) -> DWORD {}'
    plain = 'pub unsafe extern "C" fn NdisWriteErrorLogEntry(h: PVOID, c: ULONG) {}'
    (tmp_path / "a.json").write_text(json.dumps({"name": "PrintMessage_v", "text": twin}))
    (tmp_path / "b.json").write_text(
        json.dumps({"name": "NdisWriteErrorLogEntry_v", "text": plain})
    )
    assert port._hand_replaced_twins(tmp_path) == {"NdisWriteErrorLogEntry_v"}


def test_extern_declared_crt_streams_take_the_accessor(tmp_path):
    # fsutil's fsinfo.rs: `extern { static mut stdout: *mut FILE; static mut _iob: [u8; 0]; }`
    # -- msvcrt exports neither name, and the link failed on all three arches.
    rs = tmp_path / "fsinfo.rs"
    rs.write_text(
        'extern "C" {\n    static mut stdout: *mut FILE;\n    static mut _iob: [u8; 0];\n}\n'
        "fn f() { _ftprintf(stdout, s); g((&raw mut _iob as *mut FILE).offset(1)); }\n"
    )
    assert port._crt_data_globals(rs) == ["stdout x1", "_iob x1"]
    out = rs.read_text()
    assert "static mut" not in out
    assert "_ftprintf(__iob_func().add(1), s)" in out and "(__iob_func() as *mut FILE)" in out


def test_a_c_function_pointer_typedef_becomes_option_fn(tmp_path):
    # rundll32's `typedef int (WINAPI *DllWinMainW)(..)` came back as a bare `fn` type.
    rs = tmp_path / "rundll32.rs"
    rs.write_text(
        'pub type DllWinMainW = unsafe extern "system" fn(\n    hWnd: HWND,\n) -> i32;\n'
        'pub type CALLBACK_TYPE = unsafe extern "C" fn(x: i32);\n'
    )
    got = port._option_fn_pointer_typedefs(rs, {"DllWinMainW"})
    assert got == ["DllWinMainW"]
    out = rs.read_text()
    assert (
        'pub type DllWinMainW = Option<unsafe extern "system" fn(\n    hWnd: HWND,\n) -> i32>;'
        in out
    )
    # A function TYPE typedef (not in the pointer set) is left alone.
    assert 'pub type CALLBACK_TYPE = unsafe extern "C" fn(x: i32);' in out


def test_flip_refuses_a_tu_with_no_rust(tmp_path, monkeypatch):
    # expand: the stitch was refused, no expand.rs was written, and the flip went ahead.
    import pytest as _pytest

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    state = {"stem": "m", "crate": "m-rust", "module_dir": "m", "tus": ["m/a.c", "m/b.c"]}
    monkeypatch.setattr(port, "load_state", lambda _s: state)
    monkeypatch.setattr(port, "_crate_dir", lambda _s: tmp_path / "m-rust")
    src = tmp_path / "m-rust" / "src" / "m"
    src.mkdir(parents=True)
    (src / "a.rs").write_text("")
    with _pytest.raises(port.PortError, match="no Rust for b.c"):
        port.stage_flip("m")


def test_flip_and_data_refuse_while_this_tree_builds(tmp_path, monkeypatch):
    # normaliz: `port data` commented nameprep.c out under a running arm64 build -> LINK_FAIL.
    import pytest as _pytest
    from tests.qemu.cli import hostlock

    monkeypatch.setattr(port, "REPO", tmp_path)
    held = [{"held": True, "holder": {"build_dir": str(tmp_path / "build-arm64")}}]
    monkeypatch.setattr(hostlock, "status", lambda: {"builddir": held})
    for stage, call in (
        ("flip", lambda: port.stage_flip("m")),
        ("data", lambda: port.stage_data("m", "t.c")),
    ):
        with _pytest.raises(port.PortError, match=f"port {stage} rewrites CMake inputs"):
            call()
    # Another worktree's build, or a released lock, is not ours to wait for.
    held[:] = [
        {"held": True, "holder": {"build_dir": str(tmp_path.parent / "other" / "build-arm64")}},
        {"held": False, "holder": {"build_dir": str(tmp_path / "build-i386")}},
    ]
    port._refuse_while_this_tree_builds("flip")


def test_a_flip_that_keeps_c_repoints_cells_to_both(tmp_path, monkeypatch):
    # shimlib: its variadic trampoline stays C, so consumers need the target AND the crate.
    monkeypatch.setattr(port, "REPO", tmp_path)
    cell = tmp_path / "sdk/lib/rust/x-cargo/build.rs"
    cell.parent.mkdir(parents=True)
    cell.write_text('&["body", "engine:c:shimlib", "import:ntdll"]')
    cml = "list(APPEND SOURCE\n    # a.c  # replaced by Rust\n    rust_cohab_stub.c\n    rust_varargs_shim.c\n    a.h)\n"
    assert port._kept_c_sources(cml) == ["rust_varargs_shim.c"]
    assert port._kept_c_sources(cml.replace("    rust_varargs_shim.c\n", "")) == []
    port._repoint_cargo_cells("shimlib", "shimlib-rust", keeps_c=True)
    want = '&["body", "engine:c:shimlib", "engine:crate:shimlib-rust::TRUE", "import:ntdll"]'
    assert cell.read_text() == want
    port._repoint_cargo_cells("shimlib", "shimlib-rust", keeps_c=True)  # idempotent
    assert cell.read_text() == want


def test_flip_finds_a_cppapp_tus_rust_in_its_synthetic_unit(tmp_path, monkeypatch):
    # rapps: `appdb.cpp`'s Rust is `appdb_cpp_h.rs`; the preflight looked for `appdb.rs`.
    import pytest as _pytest

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    hpp = str(tmp_path / "state" / "m" / "cppapp" / "a_cpp.hpp")
    state = {
        "stem": "m",
        "crate": "m-rust",
        "module_dir": "m",
        "tus": ["m/a.cpp"],
        "cpp_tus": ["m/a.cpp"],
        "cppapp": {"model": "x"},
        "header_tus": {hpp: "m/a.cpp"},
    }
    monkeypatch.setattr(port, "load_state", lambda _s: state)
    monkeypatch.setattr(port, "_crate_dir", lambda _s: tmp_path / "m-rust")
    src = tmp_path / "m-rust" / "src" / "m"
    src.mkdir(parents=True)
    with _pytest.raises(port.PortError, match="no Rust for a.cpp"):
        port.stage_flip("m")
    (src / "a_cpp_h.rs").write_text("")
    with _pytest.raises(FileNotFoundError, match="CMakeLists"):  # past the preflight
        port.stage_flip("m")


def test_a_dotted_tu_name_becomes_an_identifier_module():
    assert port._module_name("apisets.table.c") == "apisets_table"
    assert port._module_name("enum.c") == "enum"
    assert port._module_name("identify_funcs.h") == "identify_funcs_h"


def test_a_sys_substrate_dependency_is_left_to_the_substrate_step(tmp_path):
    """ntkrnl-sys's inline helpers were wired here AND by the substrate step: E0252."""
    sys_crate = tmp_path / "ntkrnl-sys" / "src" / "inline"
    sys_crate.mkdir(parents=True)
    (sys_crate / "common.rs").write_text("pub unsafe fn PsGetCurrentThread() -> u32 { 0 }\n")
    crate = tmp_path / "sptilib-rust"
    crate.mkdir()
    (crate / "Cargo.toml").write_text('[dependencies]\nntkrnl-sys = { path = "../ntkrnl-sys" }\n')
    assert port._dep_definitions({"PsGetCurrentThread"}, crate) == {}


def test_an_empty_dep_wiring_drops_the_stale_block(tmp_path):
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("use x;\n")
    port._write_dep_block(prelude, {"cicMemFree": "cicero_rust::cicero::cicbase"})
    assert port._DEP_BEGIN in prelude.read_text()
    port._write_dep_block(prelude, {})
    assert prelude.read_text() == "use x;\n"


def test_wine_list_fields_typed_as_nt_list_entry_are_rewritten(tmp_path):
    # mfreadwrite: `struct list entry;` came back as `entry: LIST_ENTRY` (Flink/Blink, so every
    # `->next` was E0609) and wine/list.h's container-of as a call of the NT type alias.
    crate = tmp_path / "m-rust"
    crate.mkdir()
    (crate / "Cargo.toml").write_text('[dependencies]\nwinelist-rust = { path = "../w" }\n')
    mod = tmp_path / "m"
    mod.mkdir()
    (mod / "a.c").write_text('#include "wine/list.h"\nstruct t { struct list entry; };\n')
    rs = tmp_path / "a.rs"
    rs.write_text(
        "pub struct t { pub entry: LIST_ENTRY, pub p: PLIST_ENTRY, pub q: _LIST_ENTRY }\n"
        "fn f(p: *mut LIST_ENTRY) { let e = LIST_ENTRY(p, t, entry); let g = LIST_ENTRY!(p, t, entry); }\n"
    )
    assert port._wine_list_entry(rs, mod, crate) == 5
    out = rs.read_text()
    assert (
        "entry: list," in out
        and "q: list }" in out
        and "p: *mut list" in out
        and "f(p: *mut list)" in out
    )
    assert out.count("LIST_ENTRY!(p, t, entry)") == 2
    assert port._wine_list_entry(rs, mod, crate) == 0


def test_an_nt_list_entry_literal_survives_the_wine_list_rewrite(tmp_path):
    # pdh: Wine's critical-section initializer expands to a CRITICAL_SECTION_DEBUG whose
    # ProcessLocksList is an NT `_LIST_ENTRY { Flink, Blink }`; `list` has no such fields.
    crate = tmp_path / "m-rust"
    crate.mkdir()
    (crate / "Cargo.toml").write_text('[dependencies]\nwinelist-rust = { path = "../w" }\n')
    mod = tmp_path / "m"
    mod.mkdir()
    (mod / "a.c").write_text('#include "wine/list.h"\nstruct t { struct list entry; };\n')
    rs = tmp_path / "a.rs"
    rs.write_text(
        "pub struct t { pub entry: LIST_ENTRY }\n"
        "static mut d: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {\n"
        "    ProcessLocksList: _LIST_ENTRY {\n        Flink: &raw mut x,\n        Blink: &raw mut x,\n    },\n};\n"
    )
    assert port._wine_list_entry(rs, mod, crate) == 1
    out = rs.read_text()
    assert "entry: list }" in out and "ProcessLocksList: _LIST_ENTRY {" in out


def test_nt_list_entry_is_left_alone_where_the_c_uses_it(tmp_path):
    crate = tmp_path / "m-rust"
    crate.mkdir()
    (crate / "Cargo.toml").write_text("winelist-rust\n")
    mod = tmp_path / "m"
    mod.mkdir()
    (mod / "a.c").write_text('#include "wine/list.h"\nLIST_ENTRY Head;\n')
    rs = tmp_path / "a.rs"
    rs.write_text("static mut Head: LIST_ENTRY = zeroed();\n")
    assert port._wine_list_entry(rs, mod, crate) == 0


def test_c_struct_tag_spelled_struct_name_becomes_the_crates_type(tmp_path):
    src = tmp_path / "src"
    (src / "m").mkdir(parents=True)
    (src / "m" / "a.rs").write_text("pub struct buffer { x: u32 }\n")
    rs = src / "m" / "b.rs"
    rs.write_text("fn f(b: *mut struct_buffer, s: *mut struct_other) {}\n")
    assert port._c_struct_tag_names(rs, src) == ["buffer"]
    assert "b: *mut buffer, s: *mut struct_other" in rs.read_text()


def test_a_function_the_crate_defines_is_never_declared_extern(tmp_path):
    # fc: texta.rs defines TextCompareA; an `extern` for it beside the sibling `use` is E0255.
    (tmp_path / "texta.rs").write_text(
        '#[no_mangle]\npub unsafe extern "C" fn TextCompareA(p: *mut F) -> i32 { 0 }\n'
        "pub unsafe fn TextCompare<T: TChar>() {}\nunsafe fn Private() {}\n"
    )
    assert port._crate_defined_fns(tmp_path) == {"TextCompareA", "TextCompare"}


def test_an_invalid_stem_is_offered_a_valid_one():
    """`3dtext` and `wdmaud.drv` are CMake targets that cannot name a crate."""
    assert port._stem_hint("3dtext") == "dtext3"
    assert port._stem_hint("wdmaud.drv") == "wdmaud_drv"


def test_split_island_groups_names_each_ignored_group_and_its_tus():
    script = (
        "  mfplat|mfplat-types_1|mfplat-types_2)\n"
        '    case "$DRIVER" in\n'
        "      # island types_1 — 1 TU(s):\n"
        "      # mediatype.c\n"
        "      mfplat-types_1)\n"
        "        ;;\n"
        "      # island types_2 — 2 TU(s):\n"
        "      # sample.c other.c\n"
        "      mfplat-types_2)\n"
        "        ;;\n"
        "    esac\n"
    )
    assert port.split_island_groups(script, "mfplat") == [
        ("types_1", ["mediatype.c"]),
        ("types_2", ["sample.c", "other.c"]),
    ]
    assert port.split_island_groups(script, "mf") == []


def test_guid_libraries_are_every_sdk_lib_the_target_links(tmp_path):
    # mfplat's link line as it stood before cargo-drive wave 13 made it a cargo cell
    # (which left the live CMakeLists with no target_link_libraries to read).
    cm = tmp_path / "CMakeLists.txt"
    cm.write_text(
        "target_link_libraries(mfplat ${mfplat_rust_LIB})\n"
        "target_link_libraries(mfplat wine uuid dmoguids mfuuid strmiids dxguid oldnames)\n"
    )
    libs = port.guid_libraries(cm)
    assert {"uuid", "dmoguids", "mfuuid", "strmiids", "dxguid"} <= set(libs)
    # libwine's C lives in sdk/lib/libwine (no sdk/lib/wine), but `wine` is Rust now:
    # sdk/lib/rust/wine-rust defines the registrar GUIDs register.c's ATL_INITGUID include
    # used to, so a module linking it must not define them again.
    assert "wine" in libs
    assert "oldnames" not in libs  # neither sdk/lib/oldnames nor oldnames-rust exists


def test_an_object_librarys_guid_libraries_are_its_consumers(tmp_path, monkeypatch):
    # shellbars is an OBJECT library; uuid comes from browseui, which links it. Reading only
    # shellbars' own CMakeLists found no GUID library, so its IID copies shipped #[no_mangle].
    for lib in ("uuid", "atl_classes"):
        (tmp_path / "sdk" / "lib" / lib).mkdir(parents=True)
    obj = tmp_path / "dll" / "win32" / "browseui" / "shellbars"
    obj.mkdir(parents=True)
    (obj / "CMakeLists.txt").write_text(
        "add_library(shellbars OBJECT ${SOURCE})\n"
        "target_link_libraries(shellbars PRIVATE atl_classes)\n"
    )
    (obj.parent / "CMakeLists.txt").write_text(
        "# target_link_libraries(unrelated PRIVATE shellbars dxguid)\n"
        "target_link_libraries(browseui_shims PRIVATE shellbars uuid wine)\n"
    )
    (tmp_path / "build-amd64" / "dll").mkdir(parents=True)
    (tmp_path / "build-amd64" / "dll" / "CMakeLists.txt").write_text(
        "target_link_libraries(stale PRIVATE shellbars strmiids)\n"
    )
    (tmp_path / "sdk" / "lib" / "dxguid").mkdir()
    (tmp_path / "sdk" / "lib" / "strmiids").mkdir()
    # Its own Rust crate is the one being integrated, not a GUID library it links.
    (tmp_path / "sdk" / "lib" / "rust" / "shellbars-rust" / "src").mkdir(parents=True)
    monkeypatch.setattr(port, "REPO", tmp_path)
    port._target_links_index.cache_clear()
    assert port.guid_libraries(obj / "CMakeLists.txt") == ["atl_classes", "uuid"]
    port._target_links_index.cache_clear()


def test_a_guid_library_ported_to_rust_is_still_a_guid_library(tmp_path, monkeypatch):
    # dx10guid exists only as sdk/lib/rust/dx10guid-rust: without this, d3d11's INITGUID block
    # defined 72 GUIDs dx10guid also exports and link-guard refused d3d11.dll (2026-12-06).
    crate = tmp_path / "sdk" / "lib" / "rust" / "dx10guid-rust" / "src"
    crate.mkdir(parents=True)
    (crate / "defs.rs").write_text(
        "    #[no_mangle]\n    pub static IID_IDXGIDevice: crate::Guid = crate::Guid { data1: 1 };\n"
        "    pub static NOT_EXPORTED: u32 = 0;\n"
    )
    (tmp_path / ".build-tools" / "llvm-mingw" / "bin").mkdir(parents=True)
    (tmp_path / ".build-tools" / "llvm-mingw" / "bin" / "x86_64-w64-mingw32-nm").touch()
    (tmp_path / "build-amd64").mkdir()
    cm = tmp_path / "CMakeLists.txt"
    cm.write_text("target_link_libraries(d3d11_shims PRIVATE wine dx10guid)\n")
    monkeypatch.setattr(port, "REPO", tmp_path)
    libs = port.guid_libraries(cm)
    assert libs == ["dx10guid"]
    assert port.guid_library_symbols(libs) == {"IID_IDXGIDevice"}


def test_drop_guid_library_copies_cuts_only_what_a_linked_library_defines(tmp_path):
    guid = (
        "#[no_mangle]\npub static mut {n}: GUID = _GUID {{\n    Data1: 1,\n    Data2: 2,\n"
        "    Data3: 3,\n    Data4: [0; 8],\n}};\n\n"
    )
    f = tmp_path / "main.rs"
    f.write_text(guid.format(n="EVRConfig_ForceBob") + guid.format(n="MY_OWN") + "fn x() {}\n")
    assert port.drop_guid_library_copies(f, {"EVRConfig_ForceBob"}) == ["EVRConfig_ForceBob"]
    text = f.read_text()
    assert "EVRConfig_ForceBob" not in text
    assert "pub static mut MY_OWN: GUID" in text and text.endswith("fn x() {}\n")


def test_a_one_line_guid_copy_is_dropped_and_an_island_const_becomes_storage(tmp_path):
    # fontext: CFontExt.cpp's model-written IID copies are one-liners; fontext.cpp's
    # `const GUID CLSID_CFontExt = {..}` came back `pub const`, which no extern can name.
    f = tmp_path / "u.rs"
    f.write_text(
        "#[no_mangle]\npub static IID_IShellView: IID = GUID { Data1: 0x000214E3, Data2: 0, "
        "Data3: 0, Data4: [0; 8] };\npub const CLSID_CFontExt: GUID = GUID {\n    Data1: 1,\n};\n"
    )
    assert port.drop_guid_library_copies(f, {"IID_IShellView"}) == ["IID_IShellView"]
    assert port._export_island_statics(f, {"CLSID_CFontExt"}) == ["CLSID_CFontExt"]
    text = f.read_text()
    assert "IID_IShellView" not in text
    assert "#[no_mangle]\npub static CLSID_CFontExt: GUID = GUID {" in text
    # ntobjshex spelled its copy through the IID alias.
    f.write_text("pub static IID_IShellFolder: IID = IID { Data1: 0x000214E6, Data4: [0; 8] };\n")
    assert port.drop_guid_library_copies(f, {"IID_IShellFolder"}) == ["IID_IShellFolder"]


def test_com_method_names_are_the_islands_vtable_slots(tmp_path):
    (tmp_path / "types_amd64.rs").write_text(
        "#[repr(C)]\npub struct IStreamVtbl {\n    pub QueryInterface: Option<fn()>,\n"
        "    pub Read: Option<fn()>,\n}\npub struct NotAVtable {\n    pub x: u32,\n}\n"
    )
    assert port.com_method_names(tmp_path) == {"IStream_QueryInterface", "IStream_Read"}


def test_a_module_flipped_around_a_data_tu_is_derived_from_its_commented_list(
    tmp_path, monkeypatch
):
    # storport keeps guid.c compiled beside its commented-out list, so the "already
    # flipped" refusal never fired and derive recorded guid.c as the ONE unit.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "require_built", lambda _m: None)
    monkeypatch.setattr(port, "recorded_mode", lambda _m, _t: False)
    mod = tmp_path / "drivers" / "x"
    mod.mkdir(parents=True)
    for c in ("guid.c", "fdo.c"):
        (mod / c).write_text("")
    (mod / "CMakeLists.txt").write_text(
        "list(APPEND SOURCE\n    #fdo.c\n    )\nadd_library(x MODULE ${SOURCE} guid.c)\n"
    )
    seen = {}

    def fake(*_a, **kw):
        seen.update(kw)
        from types import SimpleNamespace as M

        return M(errors=[])

    monkeypatch.setattr(port.pd, "derive", fake)
    port.derive(mod, None)
    assert seen["flipped_sources"] is True


def test_switch_facts_are_collected_on_every_built_arch(tmp_path, monkeypatch):
    # CmResourceTypeDma reaches i386/amd64 through the HAL island; arm64 has none.
    from types import SimpleNamespace as M

    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "build-arm64").mkdir()
    per_arch = {"i386": ["A"], "arm64": ["A", "CmResourceTypeDma"]}
    monkeypatch.setattr(port, "switch_facts", lambda dp: dp.facts)
    monkeypatch.setattr(port, "derive", lambda *_a, arch, **_k: M(facts=per_arch[arch]))
    dp = M(facts=per_arch["i386"], module=M(is_usermode=False))
    monkeypatch.setattr(port.pd, "configured_targets", lambda *_a: {"x"})
    assert port._switch_facts_all_arches(dp, tmp_path, None, "x") == ["A", "CmResourceTypeDma"]
    # Built, but not THIS module (installfreeldr on arm64): that arch is not derived at all.
    monkeypatch.setattr(port.pd, "configured_targets", lambda *_a: set())
    assert port._switch_facts_all_arches(dp, tmp_path, None, "x") == ["A"]


def test_an_enumerator_the_crate_also_binds_is_spelled_prefixed(tmp_path):
    # storport: `fn f(FdoExtension: PFDO_DEVICE_EXTENSION)` read as a constant pattern once a
    # `const FdoExtension` was in scope (prelude alias, or the model's own file-scope const).
    from types import SimpleNamespace as M

    mods = tmp_path / "m"
    mods.mkdir()
    (mods / "a.rs").write_text(
        "const FdoExtension: u32 = 2;\n"
        'pub unsafe extern "C" fn f(FdoExtension: PFDO) {\n    (*FdoExtension).X = 1;\n}\n'
        'pub unsafe extern "C" fn g(D: PDEV) {\n'
        "    (*D).ExtensionType = FdoExtension;\n    (*D).FdoExtension = D;\n}\n"
    )
    assert port._module_consts(mods) == {"FdoExtension"}
    assert port._bound_idents(mods, {"FdoExtension", "Other"}) == {"FdoExtension"}
    port._drop_module_const(mods, "FdoExtension")
    item = M(text="const FdoExtension: EXTENSION_TYPE = EXTENSION_TYPE_FdoExtension;")
    port._spell_enumerator_prefixed(mods, "FdoExtension", item)
    out = (mods / "a.rs").read_text()
    assert "const FdoExtension" not in out
    assert "(*FdoExtension).X = 1;" in out  # f binds it: the parameter
    assert "(*D).ExtensionType = EXTENSION_TYPE_FdoExtension;" in out
    assert "(*D).FdoExtension = D;" in out  # a field, never the enumerator


def test_a_module_with_no_functions_has_no_fn_chunks():
    assert port._fn_chunks("pub const A: u32 = 1;\n") == []


def test_a_substrate_import_counts_as_declared(tmp_path):
    """wdfldr: `#define ObDereferenceObject ObfDereferenceObject` was aliased on top of the
    substrate block's `ntkrnl_sys::ob::ObDereferenceObject` (E0252), and every later resolve
    kept the duplicate. A name the substrate imports is already declared."""
    from rustconv import prelude_resolve

    prelude = tmp_path / "prelude.rs"
    prelude.write_text(
        "pub use crate::types::*;\n\n"
        f"{prelude_resolve.SUBSTRATE_BEGIN}\n"
        "pub use ntkrnl_sys::ob::ObDereferenceObject;\n"
        f"{prelude_resolve.SUBSTRATE_END}\n"
    )
    assert "ObDereferenceObject" in port._prelude_declared_fns(prelude)


def test_a_replay_names_the_unbanked_functions_it_changed():
    """wscript's Host_Echo fix (BSTR-sized array) was never banked; a replay reverted it and
    still compiled on all three arches. The replay now names what it changed unbanked."""
    from rustconv.port import unbanked_changes

    before = {
        "host.rs": (
            'unsafe extern "system" fn Host_Echo() {\n    calloc(n, size_of::<BSTR>());\n}\n\n'
            "fn kept() {}\n\npub unsafe fn banked() { 1 }\n\nfn lost() {}\n"
        ),
        "main.rs": "fn whole() { 1 }\n",
    }
    after = {
        "host.rs": (
            'unsafe extern "system" fn Host_Echo() {\n    calloc(n, size_of::<OLECHAR>());\n}\n\n'
            "fn kept() {}\n\npub unsafe fn banked() { 2 }\n"
        ),
        "main.rs": "fn whole() { 2 }\n",
    }
    banked = {("host.rs", "banked"), ("main.rs", "*")}
    assert unbanked_changes(before, after, banked) == ["host.rs:Host_Echo", "host.rs:lost"]
    assert unbanked_changes(before, before, set()) == []


def test_flipping_a_static_library_repoints_the_cargo_cells_that_replay_it(tmp_path, monkeypatch):
    # timedate.cpl's cell linked `engine:c:tzlib` after tzlib's flip left only a stub in it,
    # and every arch's link failed until it was pointed at the Rust archive by hand.
    monkeypatch.setattr(port, "REPO", tmp_path)
    cells = tmp_path / "sdk" / "lib" / "rust"
    for name, body in {
        "a-cargo": '&["body", "engine:c:tzlib", "engine:c:tzlibx"],',
        "b-cargo": '&["body", "engine:pseh"],',
    }.items():
        (cells / name).mkdir(parents=True)
        (cells / name / "build.rs").write_text(f"let x = {body}\n")
    changed = port._repoint_cargo_cells("tzlib", "tzlib-rust")
    assert changed == [cells / "a-cargo" / "build.rs"]
    text = (cells / "a-cargo" / "build.rs").read_text()
    assert '"engine:crate:tzlib-rust::TRUE"' in text and '"engine:c:tzlibx"' in text
    assert port._repoint_cargo_cells("tzlib", "tzlib-rust") == [], "idempotent"


def test_whole_module_banks_name_their_files(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path)
    hand = tmp_path / "m" / "hand"
    hand.mkdir(parents=True)
    (hand / "a.json").write_text(json.dumps({"file": "a_cpp_h.rs", "name": "*", "text": ""}))
    (hand / "b.json").write_text(json.dumps({"file": "b_cpp_h.rs", "name": "F", "text": ""}))
    assert port._whole_module_banks("m") == {"a_cpp_h.rs"}


def test_c2rust_unnamed_named_member_takes_bindgen_type(tmp_path):
    """inetmib1: `u: C2RustUnnamed_6 { dwForwarding: 0 }`; four island structs have a `u`."""
    island = (
        "pub struct _MIB_IPSTATS {\n    pub u: _MIB_IPSTATS__bindgen_ty_1,\n}\n"
        "pub union _MIB_IPSTATS__bindgen_ty_1 {\n    pub dwForwarding: DWORD,\n}\n"
        "pub struct _MIB_TCPSTATS {\n    pub u: _MIB_TCPSTATS__bindgen_ty_1,\n}\n"
        "pub union _MIB_TCPSTATS__bindgen_ty_1 {\n    pub dwRtoAlgorithm: DWORD,\n}\n"
    )
    f = tmp_path / "m.rs"
    f.write_text(
        "static A: X = X { u: C2RustUnnamed_6 { dwForwarding: 0 } };\n"
        "static B: Y = Y { u: C2RustUnnamed_2 { dwRtoAlgorithm: 0 } };\n"
        "static C: Z = Z { u: C2RustUnnamed_9 { nobody: 0 } };\n"
    )
    port._c2rust_unnamed(f, island)
    out = f.read_text()
    assert "u: _MIB_IPSTATS__bindgen_ty_1 { dwForwarding:" in out
    assert "u: _MIB_TCPSTATS__bindgen_ty_1 { dwRtoAlgorithm:" in out
    assert "C2RustUnnamed_9 { nobody" in out, "no owning type: left alone"


def test_an_invented_module_method_extern_becomes_a_method_call(tmp_path):
    # fontext/netshell: `gModule.DllRegisterServer(FALSE)` came back as an extern nothing defines.
    f = tmp_path / "netshell_cpp_h.rs"
    f.write_text(
        'extern "system" {\n    fn gModule_DllRegisterServer(bRegTypeLib: i32) -> HRESULT;\n'
        "    fn gModule_DllUnregisterServer(this: *mut u8, arg0: i32) -> HRESULT;\n}\n"
        "fn f() { hr = gModule_DllRegisterServer(0); "
        "hr = gModule_DllUnregisterServer(core::ptr::addr_of_mut!(gModule), 0); }\n"
    )
    done = port._module_method_calls(f, ["gModule"])
    assert sorted(done) == ["gModule_DllRegisterServer", "gModule_DllUnregisterServer"]
    text = f.read_text()
    assert "gModule.DllRegisterServer(0)" in text and "gModule.DllUnregisterServer(0)" in text
    assert "extern" not in text


def test_a_spec_stub_keeps_its_export_from_a_same_named_cpp_function(tmp_path):
    # netshell: lanstatusui.cpp's C++-linkage RepairConnection beside `32 stub RepairConnection`.
    f = tmp_path / "lanstatusui_cpp_h.rs"
    f.write_text(
        '#[no_mangle]\npub unsafe extern "C" fn RepairConnection(p: *mut c_void) -> HRESULT { 0 }\n'
        '#[no_mangle]\npub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT { 0 }\n'
    )
    assert port._unexport_spec_stubs(f, {"RepairConnection"}) == ["RepairConnection"]
    text = f.read_text()
    assert text.startswith('pub unsafe extern "C" fn RepairConnection(')
    assert '#[no_mangle]\npub unsafe extern "system" fn DllCanUnloadNow' in text


def test_c2rust_unnamed_accepts_the_typedef_spelling_and_nested_members(tmp_path):
    """xinput1_3: `HIDP_VALUE_CAPS { c2rust_unnamed: C2RustUnnamed_21 { Range: C2RustUnnamed_23
    { UsageMin: 0 } } }`. The literal names the typedef, and `Range` with a `UsageMin` field
    exists in two island unions, so only the enclosing literal can pick one."""
    island = (
        "pub struct _HIDP_VALUE_CAPS {\n    pub __bindgen_anon_1: _HIDP_VALUE_CAPS__bindgen_ty_1,\n}\n"
        "pub union _HIDP_VALUE_CAPS__bindgen_ty_1 {\n"
        "    pub Range: _HIDP_VALUE_CAPS__bindgen_ty_1__bindgen_ty_1,\n}\n"
        "pub struct _HIDP_VALUE_CAPS__bindgen_ty_1__bindgen_ty_1 {\n    pub UsageMin: u16,\n}\n"
        "pub struct _HIDP_BUTTON_CAPS {\n    pub __bindgen_anon_1: _HIDP_BUTTON_CAPS__bindgen_ty_1,\n}\n"
        "pub union _HIDP_BUTTON_CAPS__bindgen_ty_1 {\n"
        "    pub Range: _HIDP_BUTTON_CAPS__bindgen_ty_1__bindgen_ty_1,\n}\n"
        "pub struct _HIDP_BUTTON_CAPS__bindgen_ty_1__bindgen_ty_1 {\n    pub UsageMin: u16,\n}\n"
    )
    f = tmp_path / "m.rs"
    f.write_text(
        "static V: X = HIDP_VALUE_CAPS {\n    c2rust_unnamed: C2RustUnnamed_21 {\n"
        "        Range: C2RustUnnamed_23 {\n            UsageMin: 0,\n        },\n    },\n};\n"
    )
    port._c2rust_unnamed(f, island)
    out = f.read_text()
    assert "__bindgen_anon_1: _HIDP_VALUE_CAPS__bindgen_ty_1 {" in out
    assert "Range: _HIDP_VALUE_CAPS__bindgen_ty_1__bindgen_ty_1 {" in out
    assert "BUTTON" not in out


def test_links_oldnames_reads_the_link_edge(tmp_path, monkeypatch):
    """msvcrtex lists oldnames as an INTERFACE lib, so the CMakeLists rarely names it."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    mod = tmp_path / "dll" / "win32" / "xi"
    mod.mkdir(parents=True)
    (mod / "CMakeLists.txt").write_text("add_library(xi MODULE main.c)\n")
    b = tmp_path / "build-amd64"
    b.mkdir()
    (b / "build.ninja").write_text(
        "build dll/win32/xi/xi.dll: C_MODULE_LIBRARY_LINKER__xi_Debug a.obj | "
        "sdk/lib/crt/CMakeFiles/oldnames.dir/oldnames.a\n"
    )
    assert port._links_oldnames(mod)
    (b / "build.ninja").write_text("build dll/win32/xi/xi.dll: C_MODULE_LIBRARY_LINKER__xi a.obj\n")
    assert not port._links_oldnames(mod)


def test_early_errors_names_what_stops_rustc_before_name_resolution(monkeypatch, tmp_path):
    """macros lowered 0 SDK macros behind such an error (activeds) and said "nothing to port"."""
    import json as _json
    import subprocess as _sp

    from rustconv import prelude_resolve

    def msg(level, text, code=None, file="src/a.rs", line=3):
        m = {
            "level": level,
            "message": text,
            "code": {"code": code} if code else None,
            "spans": [{"is_primary": True, "file_name": file, "line_start": line}],
        }
        return _json.dumps({"reason": "compiler-message", "message": m})

    def fake(lines):
        return lambda *a, **k: _sp.CompletedProcess(a, 101, stdout="\n".join(lines), stderr="")

    monkeypatch.setattr(
        prelude_resolve.subprocess,
        "run",
        fake(
            [
                msg("error", "expected one of `,` or `}`, found `x`"),
                msg("error", "file not found for module `stubs`", "E0583", line=20),
                msg("error", "mismatched types", "E0308"),
                msg("error", "not automatically applying `DerefMut` on `ManuallyDrop` union field"),
                msg("error", "aborting due to 3 previous errors"),
                msg("warning", "unused variable", None),
            ]
        ),
    )
    got = prelude_resolve.early_errors("c", "t", tmp_path, tmp_path)
    assert got == [
        "src/a.rs:3: expected one of `,` or `}`, found `x`",
        "src/a.rs:20: file not found for module `stubs`",
    ]
    monkeypatch.setattr(
        prelude_resolve.subprocess, "run", fake([msg("error", "mismatched types", "E0308")])
    )
    assert prelude_resolve.early_errors("c", "t", tmp_path, tmp_path) == []


def test_a_recalled_sdk_constant_is_dropped_and_the_modules_own_kept(tmp_path):
    # zipfldr: `PID_STG_NAME = 2` from memory (10); COL_NAME is the module's own enum member.
    f = tmp_path / "CZipFolder_cpp_h.rs"
    f.write_text(
        "pub const PID_STG_NAME: u32 = 0x0000_0002;\n"
        "pub const COL_NAME: i32 = 0;\n"
        "fn f() { let x = PID_STG_NAME; }\n"
    )
    assert port._drop_recalled_constants(f, {"COL_NAME"}) == ["PID_STG_NAME"]
    text = f.read_text()
    assert "PID_STG_NAME: u32" not in text and "pub const COL_NAME" in text
    assert "let x = PID_STG_NAME" in text


def test_a_helper_passing_an_atl_class_gets_the_rust_abi(tmp_path):
    # zipfldr: `unsafe extern "C" fn DoGetZipName(..) -> CStringW` failed rust_ub_deny
    # (improper_ctypes_definitions) at the gate on every arch.
    f = tmp_path / "CZipCreator_cpp_h.rs"
    f.write_text(
        'unsafe extern "C" fn DoGetZipName(filename: PCWSTR) -> CStringW {\n    todo()\n}\n'
        'unsafe extern "C" fn Crc(name: PCSTR) -> DWORD {\n    0\n}\n'
        '#[no_mangle]\npub unsafe extern "C" fn Exported(s: &CStringW) -> HRESULT {\n    0\n}\n'
        'unsafe extern "C" fn Callback(s: &CStringW) -> i32 {\n    0\n}\n'
        "fn user() { DoGetZipName(p); register(Callback); }\n"
    )
    done = port._rust_abi_helpers(f, f.read_text())
    assert done == ["DoGetZipName"]
    text = f.read_text()
    assert "unsafe fn DoGetZipName(filename: PCWSTR) -> CStringW {" in text
    assert 'unsafe extern "C" fn Crc(' in text, "no ATL class: untouched"
    assert 'pub unsafe extern "C" fn Exported(' in text, "an export keeps its ABI"
    assert 'unsafe extern "C" fn Callback(' in text, "taken as a fn pointer: kept"


def test_identical_anonymous_twins_agree_and_differing_twins_refuse(tmp_path, monkeypatch):
    # dsound.c's two debug-dump flags[] tables: two anonymous structs, the same text.
    from rustconv import c2rust_anchor

    twin = (
        "pub struct C2RustUnnamed_{n} {{\n    pub mask: DWORD,\n    pub name: *const c_char,\n}}\n"
    )
    texts = {"i386": twin.format(n=11) + twin.format(n=12)}
    texts["amd64"] = twin.format(n=30) + twin.format(n=31)
    texts["arm64"] = twin.format(n=29) + twin.format(n=30)
    monkeypatch.setattr(c2rust_anchor, "_native_text", lambda f, arch: texts[arch])
    want = {
        "C2RustUnnamed_30": frozenset({"mask", "name"}),
        "C2RustUnnamed_31": frozenset({"mask", "name"}),
    }
    agreed, differs = c2rust_anchor.anonymous_types(tmp_path / "dsound.c", want)
    assert differs == {}
    assert "pub struct C2RustUnnamed_31 {" in agreed["C2RustUnnamed_31"]
    assert "pub mask: DWORD" in agreed["C2RustUnnamed_30"]
    # Same field NAMES, different types: which one was meant is a guess, so refuse.
    texts["amd64"] = twin.format(n=30) + twin.format(n=31).replace("DWORD", "ULONG")
    agreed, differs = c2rust_anchor.anonymous_types(tmp_path / "dsound.c", want)
    assert agreed == {} and set(differs) == set(want)


def test_a_guid_the_island_defers_to_the_prelude_gets_storage(tmp_path, monkeypatch):
    # dsound: the island said `pub use crate::prelude::IID_IDsDriverNotify;` and nothing was
    # ever written there (E0432). A deferred name that is not a GUID is skipped, not refused.
    import subprocess

    monkeypatch.setattr(port, "REPO", tmp_path)
    mod = tmp_path / "dll" / "ds"
    mod.mkdir(parents=True)
    (mod / "guid.c").write_text("#include <initguid.h>\n#include <dsdriver.h>\n")
    (tmp_path / "dsdriver.h").write_text(
        "DEFINE_GUID(IID_IDsDriverNotify, 0x00363EF44, 0x3B57, 0x11D3, "
        "0xAC, 0x79, 0x00, 0x10, 0x5A, 0x01, 0x7f, 0xe1);\n"
    )
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tmp_path, check=True)
    crate = tmp_path / "ds-rust"
    (crate / "src" / "ds").mkdir(parents=True)
    (crate / "src" / "types_amd64.rs").write_text(
        "pub use crate::prelude::IID_IDsDriverNotify;\npub use crate::prelude::__wine_dbch_ds;\n"
    )
    (crate / "src" / "ds" / "capture.rs").write_text(
        "fn f() { q(&IID_IDsDriverNotify); g(__wine_dbch_ds); }\n"
    )
    block, refused = port.initguid_storage({"module_dir": "dll/ds"}, crate, crate / "src" / "ds")
    assert "pub static IID_IDsDriverNotify: GUID = GUID { Data1: 0x363EF44" in block
    assert refused == []


def test_a_spec_exported_guid_and_a_user_mode_iunknown_get_storage(tmp_path, monkeypatch):
    # avifil32: `@ extern CLSID_AVISimpleUnMarshal` (no Rust names it), and IID_IUnknown had
    # two values because the DDK's punknown.h spells its Data4 differently -- a user-mode
    # module never includes it. Both failed avifil32's link on every arch.
    import subprocess

    monkeypatch.setattr(port, "REPO", tmp_path)
    mod = tmp_path / "dll" / "avi"
    mod.mkdir(parents=True)
    (mod / "guid.c").write_text("#include <initguid.h>\n#include <vfw.h>\n")
    (mod / "avi.spec").write_text("@ stdcall AVIFileInit()\n@ extern CLSID_AVISimpleUnMarshal\n")
    inc = tmp_path / "sdk" / "include"
    (inc / "psdk").mkdir(parents=True)
    (inc / "ddk").mkdir(parents=True)
    (inc / "psdk" / "vfw.h").write_text(
        "#define DEFINE_AVIGUID(name, l, w1, w2) \\\n"
        "    DEFINE_GUID(name, l, w1, w2, 0xC0,0,0,0,0,0,0,0x46)\n"
        "DEFINE_AVIGUID(CLSID_AVISimpleUnMarshal,0x00020009, 0, 0);\n"
    )
    (inc / "psdk" / "unknown.h").write_text(
        "DEFINE_GUID(IID_IUnknown, 0x00000000, 0x0000, 0x0000, "
        "0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46);\n"
    )
    (inc / "ddk" / "punknown.h").write_text(
        "DEFINE_GUID(IID_IUnknown, 0x00000000, 0x0000, 0x0000, "
        "0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x46);\n"
    )
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tmp_path, check=True)
    crate = tmp_path / "avi-rust"
    (crate / "src" / "avi").mkdir(parents=True)
    (crate / "src" / "types_amd64.rs").write_text("    pub static IID_IUnknown: GUID;\n")
    (crate / "src" / "avi" / "api.rs").write_text("fn f() { q(&IID_IUnknown); }\n")
    state = {"module_dir": "dll/avi", "usermode": True}
    block, refused = port.initguid_storage(state, crate, crate / "src" / "avi")
    assert "pub static CLSID_AVISimpleUnMarshal: GUID = GUID { Data1: 0x20009" in block
    assert "Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };" in block.split("IID_IUnknown")[1]
    assert refused == []


def test_a_body_less_module_flips_into_its_cargo_cell(tmp_path, monkeypatch):
    # dsound was made body-less (cargo links its C from dsound_shims) BEFORE it was
    # translated: the classic flip found no add_library(dsound MODULE ..) list and refused.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_crate_uses_float", lambda crate: True)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: tmp_path / f"r/{Path(tu).stem}.rs")
    (tmp_path / "dll/ds").mkdir(parents=True)
    state = {
        "stem": "ds",
        "crate": "ds-rust",
        "target": "ds",
        "module_dir": "dll/ds",
        "tus": ["dll/ds/a.c", "dll/ds/b.c"],
        "usermode": True,
    }
    cml = (
        "# ds.dll is C, and cargo compiles and links it:\n"
        "add_library(ds_shims OBJECT a.c b.c)\n"
        "add_cargo_module(ds ds-cargo ds.dll\n    KIND win32dll\n    DESTINATION x)\n"
    )
    new = port.flip_cmake(cml, state)
    assert "# ds.dll is all Rust (ds-rust) and cargo links it:" in new
    assert "    # a.c  # replaced by Rust (r/a.rs)" in new and "    rust_cohab_stub.c" in new
    assert "    KIND win32dll\n    BODY_CRATE ds-rust\n" in new
    assert port.flip_cmake(new, state) == new  # idempotent
    build_rs = (
        "//! The module is C, compiled and linked by reactos-link: there is no Rust body.\n"
        '        "x86" => &["engine:uuid", "import:ntdll", "body", "engine:oldnames"],\n'
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("ds_shims", &["dll/ds/a.c", "dll/ds/b.c"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert (
        '.rust_staticlib("ds-rust")' in out
        and '"x86" => Some("-C target-feature=+sse,+sse2")' in out
    )
    assert '.c_from_compile_db("ds_shims", &["dll/ds/rust_cohab_stub.c"])' in out
    assert '&["engine:uuid", "body", "import:ntdll", "engine:oldnames"]' in out
    assert port._flip_cell_build_rs(out, state, new) == out


def test_a_cell_already_linking_its_body_still_drops_the_flipped_c(tmp_path, monkeypatch):
    # jscript-cargo linked jscript-rust (for decode_source) while replaying every C TU; the
    # "already links the crate" early return left all 26 flipped TUs in the cell's compile.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_crate_uses_float", lambda crate: False)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: tmp_path / f"r/{Path(tu).stem}.rs")
    (tmp_path / "dll/js").mkdir(parents=True)
    state = {
        "stem": "js",
        "crate": "js-rust",
        "target": "js",
        "module_dir": "dll/js",
        "tus": ["dll/js/a.c"],
        "usermode": True,
    }
    cml = (
        "add_library(js_shims OBJECT a.c ${CMAKE_CURRENT_BINARY_DIR}/gen.tab.c)\n"
        "add_cargo_module(js js-cargo js.dll\n    KIND win32dll\n    BODY_CRATE js-rust\n"
        "    DESTINATION x)\n"
    )
    new = port.flip_cmake(cml, state)
    build_rs = (
        '        "x86" => &["x.o", "body", "engine:uuid"],\n'
        "    Linker::new(target_json)\n"
        '        .rust_staticlib("js-rust")\n'
        '        .c_from_compile_db("js_shims", &["dll/js/a.c", "dll/js/gen.tab.c"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert (
        '.c_from_compile_db("js_shims", &["dll/js/rust_cohab_stub.c", "dll/js/gen.tab.c"])' in out
    )
    assert out.count('.rust_staticlib("js-rust")') == 1
    assert '&["x.o", "body", "engine:uuid"]' in out
    assert "body_rustflags" not in out
    assert port._flip_cell_build_rs(out, state, new) == out


def test_a_cell_gaining_a_body_reports_panics_through_panic_common():
    # wininet-cargo kept panic-lean after its flip, so the body's first panic printed no
    # message and no location.
    toml = (
        '[[bin]]\nname = "w"\n\n[dependencies]\npanic-lean = { path = "../panic-lean" }\n'
        '[build-dependencies]\nreactos-link = { path = "../reactos-link" }\n'
    )
    main = (
        "#[panic_handler]\nfn panic(info: &core::panic::PanicInfo) -> ! {\n"
        '    panic_lean::panic_lean(b"w-cargo\\0", info)\n}\n'
    )
    t, m = port._flip_cell_panic_handler(toml, main, usermode=True)
    assert 'panic-common = { path = "../panic-common", features = ["user"] }' in t
    assert "panic-lean" not in t
    assert "reactos-link" in t
    assert 'panic_common::panic_common(env!("CARGO_PKG_NAME"), info)' in m
    assert "panic_lean" not in m
    assert port._flip_cell_panic_handler(t, m, usermode=True) == (t, m)
    kt, _ = port._flip_cell_panic_handler(toml, main, usermode=False)
    assert 'features = ["kernel"]' in kt


def test_a_kept_source_from_another_module_dir_stays_live(tmp_path, monkeypatch):
    # d3d10 keeps d3dcompiler_43's blob.c etc. as C, spelled ${REACTOS_SOURCE_DIR}/dll/...:
    # the flip refused "lists no live source" and left the CMakeLists half-flipped.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_crate_uses_float", lambda crate: False)
    state = {"stem": "ds", "crate": "ds-rust", "target": "ds", "module_dir": "dll/ds"}
    state |= {"tus": ["dll/ds/a.c"], "usermode": True}
    new = (
        "add_library(ds_shims OBJECT\n    # a.c  # replaced by Rust (r/a.rs)\n"
        "    ${REACTOS_SOURCE_DIR}/dll/other/blob.c)\n"
    )
    build_rs = (
        '        "x86" => &["engine:uuid", "body"],\n'
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("ds_shims", &["dll/ds/a.c", "dll/other/blob.c"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert '.c_from_compile_db("ds_shims", &["dll/other/blob.c"])' in out


def test_a_tu_listed_twice_leaves_every_list(tmp_path, monkeypatch):
    # rpcrt4 names cstub.c in a SEH-flags set() AND in its shims list. Commenting only the
    # first mention left the C live in the shims list beside its Rust: a duplicate link.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_crate_uses_float", lambda crate: False)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: tmp_path / f"r/{Path(tu).stem}.rs")
    (tmp_path / "dll/ds").mkdir(parents=True)
    state = {
        "stem": "ds",
        "crate": "ds-rust",
        "target": "ds",
        "module_dir": "dll/ds",
        "tus": ["dll/ds/a.c", "dll/ds/b.c"],
        "usermode": True,
    }
    cml = (
        "set(DS_SEH_SOURCE\n    a.c)\n"
        "# ds.dll is C, and cargo compiles and links it:\n"
        "add_library(ds_shims OBJECT\n    b.c\n    a.c)\n"
        "add_cargo_module(ds ds-cargo ds.dll\n    KIND win32dll\n    DESTINATION x)\n"
    )
    new = port.flip_cmake(cml, state)
    assert new.count("# a.c  # replaced by Rust (r/a.rs)") == 2
    assert port._live_shim_sources(new, "ds") == ["rust_cohab_stub.c"]
    assert port.flip_cmake(new, state) == new  # idempotent


def test_a_body_less_flip_keeps_generated_sources_and_a_closing_paren_on_the_last_line(
    tmp_path, monkeypatch
):
    # quartz: the shims list is one line, ends `quartz_strmif_p.c)`, and holds two GENERATED
    # sources. The build.rs half refused it ("lists no live source"), leaving the CMake half
    # flipped and build.rs still compiling every C TU.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_crate_uses_float", lambda crate: False)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: tmp_path / f"r/{Path(tu).stem}.rs")
    state = {
        "stem": "q",
        "crate": "q-rust",
        "target": "q",
        "module_dir": "dll/q",
        "tus": ["dll/q/a.c", "dll/q/b.c"],
        "usermode": True,
    }
    cml = (
        "add_library(q_shims OBJECT a.c b.c ${CMAKE_CURRENT_BINARY_DIR}/proxy.dlldata.c "
        "${CMAKE_CURRENT_BINARY_DIR}/q_p.c)\n"
        "add_cargo_module(q q-cargo q.dll\n    KIND win32dll\n    DESTINATION x)\n"
    )
    assert port._cell_compiles_translated_tus(cml, state)
    new = port.flip_cmake(cml, state)
    assert not port._cell_compiles_translated_tus(new, state)
    build_rs = (
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("q_shims", &["dll/q/a.c", "dll/q/b.c", '
        '"dll/q/proxy.dlldata.c", "dll/q/q_p.c"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert '.rust_staticlib("q-rust")' in out
    assert (
        '.c_from_compile_db("q_shims", &["dll/q/rust_cohab_stub.c", '
        '"dll/q/proxy.dlldata.c", "dll/q/q_p.c"])'
    ) in out


def test_a_body_less_kernel_driver_flips_with_its_body_linked(tmp_path, monkeypatch):
    # hdaudbus: a cargo-linked KMDF-era driver. Its generated link order had no "body" at all
    # (reactos-link links the Rust archive only there), and a kernel body needs i386's no-SSE
    # flags on the standard target, as beep-cargo's does.
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: tmp_path / f"r/{Path(tu).stem}.rs")
    (tmp_path / "drivers/h").mkdir(parents=True)
    # a.cpp IS translated (a flip runs only after stage_flip proved its .rs exists); without
    # the file a C port's .cpp reads as the C++ lane's and stays compiled (_cxx_lane_tus).
    (tmp_path / "r").mkdir()
    (tmp_path / "r/a.rs").write_text("")
    state = {
        "stem": "h",
        "crate": "h-rust",
        "target": "h",
        "module_dir": "drivers/h",
        "tus": ["drivers/h/a.cpp"],
        "usermode": False,
    }
    cml = (
        "# h.sys is C, and cargo compiles and links it:\n"
        "add_library(h_shims OBJECT a.cpp)\n"
        "add_cargo_module(h h-cargo h.sys\n    KIND kernelmodedriver\n    DESTINATION x)\n"
    )
    new = port.flip_cmake(cml, state)
    assert "    KIND kernelmodedriver\n    BODY_CRATE h-rust\n" in new
    build_rs = (
        "//! The module is C, compiled and linked by reactos-link: there is no Rust body.\n"
        "    let link_order: &[&str] = match arch.as_str() {\n"
        '        "x86" => &["engine:c:libcntpr", "import:ntoskrnl"],\n'
        '        "x86_64" => &["engine:c:libcntpr", "import:ntoskrnl"],\n'
        "        _ => unreachable!(),\n"
        "    };\n"
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("h_shims", &["drivers/h/a.cpp"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert '"x86" => &["engine:c:libcntpr", "body", "import:ntoskrnl"]' in out
    assert '"x86_64" => &["engine:c:libcntpr", "body", "import:ntoskrnl"]' in out
    assert '"x86" => Some("-C target-feature=-sse,-sse2")' in out
    assert '.rust_staticlib("h-rust")\n        .rust_user_target()\n' in out
    assert port._flip_cell_build_rs(out, state, new) == out


def test_a_kernel_body_imports_ntoskrnl_even_when_its_c_did_not(tmp_path, monkeypatch):
    # dxgthk: the C imported only win32k; the Rust body's panic handler and memcpy bind in
    # ntoskrnl, so the flipped link had KeBugCheckEx/DbgPrint/RtlWalkFrameChain undefined.
    monkeypatch.setattr(port, "REPO", tmp_path)
    state = {"stem": "x", "crate": "x-rust", "target": "x", "module_dir": "win32ss/x"}
    state |= {"tus": ["win32ss/x/main.c"], "usermode": False}
    new = "add_library(x_shims OBJECT\n    # main.c  # replaced by Rust (r)\n    rust_cohab_stub.c\n    )\n"
    build_rs = (
        "    let link_order: &[&str] = match arch.as_str() {\n"
        '        "x86" => &["import:win32k"],\n'
        "        _ => unreachable!(),\n"
        "    };\n"
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("x_shims", &["win32ss/x/main.c"])\n'
        '        .import_lib("win32ss/win32k.spec", "win32k.sys", "win32k")\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, new)
    assert '"x86" => &["body", "import:ntoskrnl", "import:win32k"]' in out
    assert '.import_lib("ntoskrnl/ntoskrnl.spec", "ntoskrnl.exe", "ntoskrnl")' in out
    assert port._flip_cell_build_rs(out, state, new) == out
    # ...and a re-flip repairs a cell an earlier flip left without it.
    broken = out.replace(port._NTOSKRNL_IMPORT, "").replace('"import:ntoskrnl", ', "")
    assert port._flip_cell_build_rs(broken, state, new) == out


def test_an_assembly_shim_stays_in_the_cell():
    # win32u: sys-stubs.S is every export; the flip's live list held only C and dropped it.
    cml = (
        "add_library(win32u_shims OBJECT\n    # main.c  # replaced by Rust (r)\n"
        "    rust_cohab_stub.c\n    sys-stubs.S)\n"
    )
    assert port._live_shim_sources(cml, "win32u") == ["rust_cohab_stub.c", "sys-stubs.S"]


def test_a_dead_tu_is_recorded_not_a_module_wide_refusal(capsys):
    # dinput: four joystick/effect TUs >90% inside a FALSE `#if`. translate already scoped
    # DEAD_TU to its own file (24dad9bc219); derive refused every TU in the module.
    from types import SimpleNamespace

    from rustconv.profile_derive import Finding

    dead = Finding("error", "DEAD_TU", "j.c is 92% dead", subject="dll/x/j.c")
    port._gate_derive_errors(SimpleNamespace(errors=[dead]))
    assert "NOT BLOCKING" in capsys.readouterr().out
    other = Finding("error", "MISSING_CONST", "boom")
    with pytest.raises(port.PortError, match="MISSING_CONST|boom"):
        port._gate_derive_errors(SimpleNamespace(errors=[dead, other]))


def test_a_fact_the_first_tu_cannot_evaluate_is_retried_in_the_next(tmp_path, monkeypatch):
    # dinput's DIJOFS_X: data_formats.c (a data TU, two targets) said "not an integer
    # constant expression"; joystick.c evaluates it. Code TUs are tried first.
    from types import SimpleNamespace

    from rustconv import sdk_facts

    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    (tmp_path / "m/data.c").write_text("int a = DIJOFS_X;\n")
    (tmp_path / "m/joy.c").write_text("int b = DIJOFS_X;\n")
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("")
    asked: list[str] = []

    def fake(repo, tu, names):
        asked.append(Path(tu).name)
        if Path(tu).name == "joy.c":
            fact = SimpleNamespace(name="DIJOFS_X", value=0, c_type="LONG|long", literal=None)
            return SimpleNamespace(facts=[fact], unresolved={})
        return SimpleNamespace(facts=[], unresolved={"DIJOFS_X": "not an integer constant"})

    monkeypatch.setattr(sdk_facts, "resolve", fake)
    monkeypatch.setattr(port, "_island_constants", lambda state: set())
    monkeypatch.setattr(port, "_own_object_macros", lambda state: set())
    monkeypatch.setattr(port, "_known_types", lambda state: set())
    state = {"tus": ["m/data.c", "m/joy.c"], "data_tus": ["m/data.c"], "usermode": True}
    assert port._resolve_facts(state, prelude, ["DIJOFS_X"]) == []
    assert asked == ["joy.c"]  # the code TU first, so the data TU is never needed
    assert "DIJOFS_X" in prelude.read_text()
    state["data_tus"] = []
    (tmp_path / "m/joy.c").write_text("int b = DIJOFS_X;\n")
    prelude.write_text("")
    asked.clear()
    assert port._resolve_facts(state, prelude, ["DIJOFS_X"]) == []
    assert asked == ["data.c", "joy.c"]  # refused in the first, answered by the next


def test_a_fact_the_island_now_defines_is_not_probed_back_in(tmp_path, monkeypatch):
    # vbscript: the stale pass dropped 12 VT_* facts the consensus block aliases to the
    # island's VARENUM, and the switch-fact seed asked for them again -- re-written every run.
    from rustconv import sdk_facts

    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    (tmp_path / "m/a.c").write_text("int b = VT_BOOL;\n")
    prelude = tmp_path / "prelude.rs"
    prelude.write_text(
        port.prelude_resolve.render_facts({"VT_BOOL": ("i32", 11, "a.c")})
        + "pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum\n"
    )
    asked: list[str] = []
    monkeypatch.setattr(sdk_facts, "resolve", lambda repo, tu, names: asked.append(names))
    monkeypatch.setattr(port, "_island_constants", lambda state: {"VT_BOOL"})
    monkeypatch.setattr(port, "_own_object_macros", lambda state: set())
    monkeypatch.setattr(port, "_known_types", lambda state: set())
    state = {"tus": ["m/a.c"], "data_tus": [], "usermode": True}
    port._resolve_facts(state, prelude, ["VT_BOOL"])
    assert asked == []
    assert prelude.read_text().count("pub const VT_BOOL") == 1


def test_an_array_size_compare_against_a_widened_index_is_widened(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_crate_dir", lambda state: tmp_path)
    m = tmp_path / "src" / "d"
    m.mkdir(parents=True)
    (m / "a.rs").write_text(
        "while (i as usize) < ARRAY_SIZE!(devs) { }\n"
        "if (j as usize) >= ARRAY_SIZE!(t) as usize { }\n"
        "while (k as usize) < ARRAY_SIZE!((*state).textures) { }\n"
        "if state as usize >= ARRAY_SIZE!(tss_lookup) { }\n"
    )
    assert port._widen_array_size_compares({"stem": "d"}) == 3
    text = (m / "a.rs").read_text()
    assert "(i as usize) < ARRAY_SIZE!(devs) as usize" in text
    assert "ARRAY_SIZE!(t) as usize as usize" not in text
    assert "(k as usize) < ARRAY_SIZE!((*state).textures) as usize" in text
    assert "state as usize >= ARRAY_SIZE!(tss_lookup) as usize" in text


def test_a_module_list_twin_of_winelist_is_dropped(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_crate_dir", lambda state: tmp_path)
    (tmp_path / "Cargo.toml").write_text('winelist-rust = { path = "../winelist-rust" }\n')
    m = tmp_path / "src" / "d"
    m.mkdir(parents=True)
    (m / "a.rs").write_text(
        "use x;\n#[repr(C)]\npub struct list {\n    pub next: *mut list,\n"
        "    pub prev: *mut list,\n}\n\npub struct Keep;\n"
    )
    assert port._drop_wine_list_twins({"stem": "d"}) == ["a"]
    assert (m / "a.rs").read_text() == "use x;\npub struct Keep;\n"


def test_c_adjacent_string_literals_are_joined(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "a.rs"])
    (tmp_path / "a.rs").write_text(
        'WARN!("used with VIDEOMEMORY "\n        "or SYSTEMMEMORY.\\n");\n'
        'f("a", "b"); g(b"x" ); h("one" "two" "three");\n'
    )
    assert port._join_adjacent_strings({}) == 3
    out = (tmp_path / "a.rs").read_text()
    assert 'WARN!("used with VIDEOMEMORY or SYSTEMMEMORY.\\n");' in out
    assert 'f("a", "b")' in out and 'h("onetwothree")' in out


def test_a_struct_tag_named_like_its_static_is_imported_as_tag(tmp_path, monkeypatch):
    # ddraw's `static const struct tss_lookup {..} tss_lookup[]`: one name, two C namespaces.
    from rustconv import c2rust_anchor

    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_tu_output", lambda state, tu: tmp_path / "device.rs")
    (tmp_path / "device.rs").write_text(
        "use crate::prelude::*;\npub union C2RustUnnamed_72 { pub a: i32 }\n"
        "pub static mut tss_lookup: [tss_lookup; 2] = [tss_lookup { s: 0 }, tss_lookup { s: 1 }];\n"
        "fn f() { let l: *const tss_lookup = addr_of!(tss_lookup[1]); g(ARRAY_SIZE!(tss_lookup)); }\n"
    )
    per = (
        "amd64:pub struct tss_lookup {\n    pub u: C2RustUnnamed_72,\n}\0"
        "i386:pub struct tss_lookup {\n    pub u: C2RustUnnamed_70,\n}"
    )
    monkeypatch.setattr(c2rust_anchor, "local_types", lambda c, n: ({}, {"tss_lookup": per}))
    assert port._resolve_tag_value_collisions({"tus": ["dll/device.c"]}) == ["tss_lookup"]
    out = (tmp_path / "device.rs").read_text()
    assert "pub struct tss_lookup_tag {\n    pub u: C2RustUnnamed_72," in out
    assert "pub static mut tss_lookup: [tss_lookup_tag; 2] = [tss_lookup_tag { s: 0 }" in out
    assert "let l: *const tss_lookup_tag = addr_of!(tss_lookup[1])" in out
    assert "ARRAY_SIZE!(tss_lookup)" in out


def test_named_channel_debug_calls_take_the_channel_static(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "a.rs"])
    (tmp_path / "a.rs").write_text(
        'ERR_!(winediag, "no 3d\\n");\nTRACE_(fps, "%p\\n", d);\nTRACE!("keep\\n");\n'
        'WARN_(d3d_perf)(\n    "slow\\n");\n'
        'WARN!(\n    d3d_perf,\n    "BO %p\\n", bo);\nWARN!(fmt, x);\n'
    )
    assert port._named_channel_debug({}) == 4
    out = (tmp_path / "a.rs").read_text()
    assert 'WINE_ERR_!(__wine_dbch_winediag, "no 3d\\n");' in out
    assert 'WINE_TRACE_!(__wine_dbch_fps, "%p\\n", d);' in out and 'TRACE!("keep\\n")' in out
    assert 'WINE_WARN_!(__wine_dbch_d3d_perf,\n    "slow\\n");' in out
    assert 'WINE_WARN_!(__wine_dbch_d3d_perf,\n    "BO %p\\n", bo);' in out
    assert "WARN!(fmt, x);" in out  # a non-literal format is not a channel


def test_a_quoted_named_channel_takes_the_channel_static(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "a.rs"])
    (tmp_path / "a.rs").write_text('TRACE_("chain", "cbSize = %ld\\n", n);\n')
    assert port._named_channel_debug({}) == 1
    assert (tmp_path / "a.rs").read_text() == (
        'WINE_TRACE_!(__wine_dbch_chain, "cbSize = %ld\\n", n);\n'
    )


def test_a_parenthesised_c_or_case_becomes_a_value_guard(tmp_path, monkeypatch):
    (tmp_path / "m.c").write_text(
        "switch (m) { case A: break; case (A | B): break; case C: case D: break; }"
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "a.rs"])
    (tmp_path / "a.rs").write_text(
        "match m {\n    A => {}\n    (A | B) => {}\n    (C | D) => {}\n    _ => {}\n}\n"
    )
    assert port._or_case_values({"module_dir": "."}) == 1
    out = (tmp_path / "a.rs").read_text()
    assert "    __or_case if __or_case == (A | B) => {}" in out
    assert "    (C | D) => {}" in out  # `case C: case D:` is a real alternation


def test_c_tag_keywords_in_type_positions_are_dropped():
    src = (
        "pub unsafe fn f(t: D3DDEVTYPE) -> enum wined3d_device_type { x as enum foo }\n"
        "pub struct S { pub p: *mut struct list, pub q: Option<union U> }\n"
    )
    out = port._strip_c_tag_keywords(src)
    assert "-> wined3d_device_type {" in out and "x as foo" in out
    assert "pub struct S {" in out and "*mut list" in out and "Option<U>" in out


def test_an_anonymous_literal_takes_the_named_field_type(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "d.rs"])
    (tmp_path / "d.rs").write_text(
        "pub union C2RustUnnamed_19 {\n    pub texture_state: i32,\n    pub sampler_state: i32,\n}\n"
        "pub union tss_lookup_u {\n    pub texture_state: i32,\n    pub sampler_state: i32,\n}\n"
        "pub struct tss_lookup {\n    pub sampler_state: BOOL,\n    pub u: tss_lookup_u,\n}\n"
        "static mut T: [tss_lookup; 1] = [tss_lookup { sampler_state: 0, u: C2RustUnnamed_19 {"
        " texture_state: 1 } }];\n"
    )
    assert port._anon_literals_to_named({}) == 1
    assert "u: tss_lookup_u { texture_state: 1 }" in (tmp_path / "d.rs").read_text()


def test_never_rust_type_spellings_are_fixed(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "d.rs"])
    (tmp_path / "d.rs").write_text(
        "if (u & (X as core)) != 0 {}\nfn f(s: *const float, d: double) -> float { core::ffi::c_int }\n"
        "let floaty = float_value(2);\n"
    )
    assert port._never_rust_types({}) == 4
    out = (tmp_path / "d.rs").read_text()
    assert "(X as _)" in out and "s: *const f32, d: f64) -> f32 { core::ffi::c_int }" in out
    assert "let floaty = float_value(2);" in out


def test_a_module_twin_of_an_island_enum_constant_is_dropped(tmp_path, monkeypatch, capsys):
    monkeypatch.setattr(port, "_crate_dir", lambda state: tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "src/d/device.rs"])
    (tmp_path / "src/d").mkdir(parents=True)
    (tmp_path / "src/types_i386.rs").write_text(
        "pub const wined3d_texture_stage_state_WINED3D_TSS_COLOR_OP: wined3d_texture_stage_state = 0;\n"
        "pub const wined3d_texture_stage_state_WINED3D_TSS_INVALID: wined3d_texture_stage_state = 4294967295;\n"
    )
    (tmp_path / "src/d/device.rs").write_text(
        "pub const WINED3D_TSS_COLOR_OP: i32 = 0;\npub const WINED3D_TSS_INVALID: i32 = 18;\n"
        "pub const MY_OWN: i32 = 3;\n"
    )
    assert port._drop_island_enum_twins({}) == ["WINED3D_TSS_COLOR_OP", "WINED3D_TSS_INVALID"]
    assert (tmp_path / "src/d/device.rs").read_text() == "pub const MY_OWN: i32 = 3;\n"
    assert "WINED3D_TSS_INVALID = 18 recalled by the model" in capsys.readouterr().out


def test_an_island_constant_that_is_no_enum_member_is_no_twin(tmp_path, monkeypatch, capsys):
    """lpk: bidi.c's own enum (`B` = 13, `ON` = 0) against wingdi's plain `#define`s."""
    monkeypatch.setattr(port, "_crate_dir", lambda state: tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [tmp_path / "src/l/bidi.rs"])
    (tmp_path / "src/l").mkdir(parents=True)
    (tmp_path / "src/types_i386.rs").write_text(
        "pub const ILLUMINANT_B: u32 = 2;\npub const ICM_ON: u32 = 2;\n"
    )
    own = "pub const ON: i32 = 0;\npub const B: i32 = 13;\n"
    (tmp_path / "src/l/bidi.rs").write_text(own)
    assert port._drop_island_enum_twins({}) == []
    assert (tmp_path / "src/l/bidi.rs").read_text() == own
    assert "recalled" not in capsys.readouterr().out


def test_a_dangling_sibling_import_is_dropped(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "_crate_dir", lambda state: tmp_path)
    m = tmp_path / "src" / "d3d9"
    m.mkdir(parents=True)
    (m / "buffer.rs").write_text("pub unsafe fn real() {}\n")
    (m / "vd.rs").write_text(
        "use crate::d3d9::buffer::__wine_dbch_default;\nuse crate::d3d9::buffer::real;\nfn f() {}\n"
    )
    monkeypatch.setattr(port, "_stem_sources", lambda state: [m / "vd.rs"])
    assert port._drop_dangling_sibling_uses({}) == ["vd: buffer::__wine_dbch_default"]
    assert (m / "vd.rs").read_text() == "use crate::d3d9::buffer::real;\nfn f() {}\n"


def test_a_module_own_cast_macro_is_not_left_to_the_sdk_lowering(monkeypatch):
    # d3d8_private.h: `#define D3DFMT_RESZ MAKEFOURCC('R','E','S','Z')`.
    from rustconv import sdk_macros

    monkeypatch.setattr(
        sdk_macros,
        "object_expansions",
        lambda repo, tu, names: {n: "((HKEY)(LONG_PTR)(LONG)0x80000000)" for n in names},
    )
    # The cast is judged by the same parse the macros stage makes, against the crate's island.
    monkeypatch.setattr(sdk_macros, "island_types", lambda src: {"HKEY", "LONG_PTR", "LONG"})
    monkeypatch.setattr(port, "_module_own_defines", lambda state: {"D3DFMT_RESZ"})
    state = {"tus": ["m/a.c"], "module_dir": "m", "crate": "m-rust"}
    assert port._cast_topped_sdk_macros(state, {"D3DFMT_RESZ", "HKEY_CURRENT_USER"}) == {
        "HKEY_CURRENT_USER"
    }


def test_resolve_names_cast_macros_even_after_the_macros_stage_ran():
    # svchost: `port macros` ran before security.rs existed, so the HKEY_LOCAL_MACHINE and
    # E_FAIL it used were cast macros resolve would not copy -- and nothing named them.
    names = {"HKEY_LOCAL_MACHINE", "E_FAIL"}
    never = port._cast_macro_report("svchost", {"stages": []}, names)
    ran = port._cast_macro_report("svchost", {"stages": [{"stage": "macros"}]}, names)
    for line in (never, ran):
        assert "E_FAIL" in line and "HKEY_LOCAL_MACHINE" in line
        assert "port macros svchost" in line
    assert "never run" in never and "re-run" in ran
    # fleet9: a macros pass made before the last integrate saw no bodies.
    stale = port._cast_macro_report(
        "svchost", {"stages": [{"stage": "macros"}, {"stage": "integrate"}]}, names
    )
    assert "since the last integrate" in stale


def test_a_multiline_signature_with_the_same_types_is_not_rewritten():
    # svchost: every resolve flattened ScDomainIdToSid's three-line signature to one line.
    multi = "\n    SourceSid: PSID,\n    DomainId: ULONG,\n    DestinationSid: *mut PSID,\n"
    one = "SourceSid: PSID, DomainId: ULONG, DestinationSid: *mut PSID"
    assert port._same_signature(one, "NTSTATUS", multi, "NTSTATUS")
    assert not port._same_signature(one.replace("ULONG", "DWORD"), "NTSTATUS", multi, "NTSTATUS")
    assert not port._same_signature(one, "BOOL", multi, "NTSTATUS")


def test_resolve_reports_what_its_last_round_left():
    line = port._still_unresolved_report({"HKEY_LOCAL_MACHINE", "E_FAIL"})
    assert "STILL UNRESOLVED" in line and "E_FAIL, HKEY_LOCAL_MACHINE" in line


def test_a_macros_pass_made_before_integrate_does_not_count_as_ran():
    # fleet9: translate -> macros ("nothing to port": no bodies yet) -> integrate -> resolve.
    # A bare ever-ran test was satisfied, and every HRESULT stayed unresolved in silence.
    st = lambda *names: [{"stage": n} for n in names]  # noqa: E731
    assert not port._macros_ran_since_integrate(st("translate", "macros", "integrate", "resolve"))
    assert not port._macros_ran_since_integrate(st("translate", "integrate", "resolve"))
    assert port._macros_ran_since_integrate(st("integrate", "resolve", "macros", "resolve"))
    assert port._macros_ran_since_integrate(st("resolve", "macros"))  # replay, mid-sequence
    assert not port._macros_ran_since_integrate([])


def test_a_c_port_does_not_buy_its_cxx_lane(tmp_path, monkeypatch):
    # shimgvw: derive kept loader.cpp out of the C island, and translate bought it anyway.
    state = {"stem": "shimgvw", "tus": ["m/loader.cpp", "m/util.c", "m/old.cpp"]}
    monkeypatch.setattr(port, "_tu_output", lambda st, tu: tmp_path / Path(tu).name)
    (tmp_path / "old.cpp").write_text("x")  # already has output: nothing to buy, not skipped
    monkeypatch.setattr(port, "_has_body", lambda p: p.is_file())
    picked = list(state["tus"])
    assert port._without_cxx_lane(state, picked, None) == ["m/util.c", "m/old.cpp"]
    # Naming it is the request that is wrong: refused, never quietly dropped.
    with pytest.raises(port.PortError, match="cppapp"):
        port._without_cxx_lane(state, ["m/loader.cpp"], ["loader.cpp"])
    # A cppapp port owns its C++ TUs.
    assert port._without_cxx_lane({**state, "cppapp": True}, picked, None) == picked


def test_a_fn_pointer_alias_takes_its_c_typedefs_convention(tmp_path, monkeypatch):
    # dsound: `typedef HRESULT (*FnCreateInstance)(..)` is cdecl; it came back extern "system".
    mod = tmp_path / "dll" / "m"
    mod.mkdir(parents=True)
    (mod / "a.c").write_text(
        "typedef  HRESULT (*FnCreateInstance)(REFIID riid, LPVOID *ppobj);\n"
        "typedef void (CALLBACK *Notify)(DWORD);\n"
        "typedef int (WINAPIV *Vararg)(const char *, ...);\n"
        "#ifdef X\ntypedef int (*Both)(void);\n#else\ntypedef int (WINAPI *Both)(void);\n#endif\n"
    )
    rs = tmp_path / "a.rs"
    rs.write_text(
        'pub type FnCreateInstance = Option<unsafe extern "system" fn(riid: REFIID) -> HRESULT>;\n'
        'pub type Notify = Option<unsafe extern "C" fn(DWORD)>;\n'
        'type Vararg = unsafe extern "C" fn(*const i8) -> i32;\n'
        'pub type Both = Option<unsafe extern "C" fn() -> i32>;\n'
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [rs])
    fixed = port._fix_fnptr_alias_abis({"module_dir": "dll/m"})
    assert fixed == [
        'a: FnCreateInstance extern "system" -> "C"',
        'a: Notify extern "C" -> "system"',
    ]
    out = rs.read_text()
    assert 'FnCreateInstance = Option<unsafe extern "C" fn' in out
    assert 'Notify = Option<unsafe extern "system" fn' in out
    assert 'type Vararg = unsafe extern "C" fn' in out  # WINAPIV is cdecl: already right
    assert 'Both = Option<unsafe extern "C" fn' in out  # two ways in the C: left alone


def test_a_header_static_is_never_exported_as_an_island_extern(tmp_path, monkeypatch):
    # wined3d_private.h: bindgen declares this `static const` as an extern, but each TU owns
    # a private copy -- exporting every unit's copy was a duplicate symbol at link.
    (tmp_path / "wined3d_private.h").write_text(
        "static const struct color_fixup_desc COLOR_FIXUP_IDENTITY =\n    {0, 1, 0, 2};\n"
        "extern const struct wined3d_vec4 wined3d_srgb_const[];\n"
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    assert port._header_internal_statics({"module_dir": "."}) == {"COLOR_FIXUP_IDENTITY"}


def test_a_linked_librarys_undefined_guids_get_initguid_storage(tmp_path, monkeypatch):
    # wined3d_main.c includes <initguid.h> before d3d12.h; vkd3d, linked into d3dwine,
    # references IID_ID3D12Device -- the C TU was its only definition.
    (tmp_path / "m").mkdir()
    (tmp_path / "m" / "CMakeLists.txt").write_text("target_link_libraries(d3dwine wine vkd3d)\n")
    lib = tmp_path / "build-amd64" / "sdk" / "lib" / "vkd3d"
    lib.mkdir(parents=True)
    (lib / "libvkd3d.a").write_bytes(b"")
    nm = tmp_path / ".build-tools" / "llvm-mingw" / "bin" / "x86_64-w64-mingw32-nm"
    nm.parent.mkdir(parents=True)
    nm.write_text("")
    monkeypatch.setattr(port, "REPO", tmp_path)

    class R:
        stdout = "device.c.obj:\n                 U IID_ID3D12Device\n                 U memcpy\n"

    monkeypatch.setattr(port.subprocess, "run", lambda *a, **k: R())
    assert port.linked_library_guid_refs(tmp_path / "m" / "CMakeLists.txt") == {"IID_ID3D12Device"}


def test_flip_refuses_a_target_already_converted_to_a_cargo_cell(tmp_path, monkeypatch):
    mod = tmp_path / "m"
    mod.mkdir()
    (mod / "CMakeLists.txt").write_text("add_cargo_module(d3dwine d3dwine-cargo d3dwine.dll)\n")
    (mod / "a.rs").write_text("")
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_refuse_while_this_tree_builds", lambda what: None)
    monkeypatch.setattr(
        port,
        "load_state",
        lambda stem: {"stem": stem, "target": "d3dwine", "module_dir": "m", "tus": []},
    )
    with pytest.raises(port.PortError, match="already a cargo cell"):
        port.stage_flip("d3dwine")


def _stub_only_cell(tmp_path, monkeypatch, build_rs: str, crate: str) -> None:
    """wined3d's converted shape: shims hold only the stub, the cell names its body."""
    mod = tmp_path / "m"
    mod.mkdir()
    (mod / "CMakeLists.txt").write_text(
        "add_library(d3dwine_shims OBJECT rust_cohab_stub.c rust_varargs_shim.c)\n"
        "add_cargo_module(d3dwine d3dwine-cargo d3dwine.dll\n    KIND win32dll\n"
        "    BODY_CRATE d3dwine-rust\n    DESTINATION x)\n"
    )
    cell = tmp_path / "sdk/lib/rust/d3dwine-cargo"
    cell.mkdir(parents=True)
    (cell / "build.rs").write_text(build_rs)
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_refuse_while_this_tree_builds", lambda what: None)
    monkeypatch.setattr(port, "_flip_output", lambda state, tu: mod / "a.rs")
    (mod / "a.rs").write_text("")
    monkeypatch.setattr(
        port,
        "load_state",
        lambda stem: {
            "stem": stem,
            "target": "d3dwine",
            "crate": crate,
            "module_dir": "m",
            "tus": ["m/a.c"],
        },
    )


def test_flip_refuses_a_stub_only_cell_whose_build_rs_links_a_body(tmp_path, monkeypatch):
    # The interrupted-flip exception must not open wined3d's refusal: a re-port under ANOTHER
    # crate name finds a build.rs linking d3dwine-rust, which is a finished flip, not a
    # half-done one.
    _stub_only_cell(
        tmp_path,
        monkeypatch,
        '    Linker::new(t)\n        .rust_staticlib("d3dwine-rust")\n',
        crate="wined3d-rust",
    )
    with pytest.raises(port.PortError, match="already a cargo cell"):
        port.stage_flip("d3dwine")


def test_a_reflip_resyncs_a_build_rs_that_dropped_kept_c(tmp_path, monkeypatch):
    # dmband, 2026-12-07: the flip wrote build.rs from a shims list whose kept-C TU was spelled
    # `${REACTOS_SOURCE_DIR}/..`, dropped it, and the cell linked without band.c. A re-flip of
    # the finished cell rewrites build.rs's C list and nothing else.
    _stub_only_cell(
        tmp_path,
        monkeypatch,
        '    Linker::new(t)\n        .rust_staticlib("d3dwine-rust")\n'
        '        .c_from_compile_db("d3dwine_shims", &["m/rust_cohab_stub.c"])\n',
        crate="d3dwine-rust",
    )
    cml = tmp_path / "m" / "CMakeLists.txt"
    cml.write_text(
        cml.read_text().replace("rust_varargs_shim.c)", "${REACTOS_SOURCE_DIR}/k/kept.c)")
    )
    before = cml.read_text()
    port.stage_flip("d3dwine")
    rs = (tmp_path / "sdk/lib/rust/d3dwine-cargo/build.rs").read_text()
    assert '&["m/rust_cohab_stub.c", "k/kept.c"]' in rs
    assert cml.read_text() == before


def test_flip_resumes_when_build_rs_links_no_body_yet(tmp_path, monkeypatch):
    # quartz: the CMake half flipped, build.rs still compiles the C and links no Rust body.
    # stage_flip goes past the refusal (it then reaches flip_cmake; stop it there).
    _stub_only_cell(
        tmp_path,
        monkeypatch,
        '    Linker::new(t)\n        .c_from_compile_db("d3dwine_shims", &[])\n',
        crate="d3dwine-rust",
    )

    class Reached(Exception):
        pass

    def stop(*a, **k):
        raise Reached

    monkeypatch.setattr(port, "flip_cmake", stop)
    with pytest.raises(Reached):
        port.stage_flip("d3dwine")


def test_flip_takes_a_cell_whose_shims_still_compile_translated_tus():
    # usp10 was converted body-less BEFORE it was translated: its cell's shims list every
    # TU live, which is `_flip_cell_cmake`'s job -- the converted-cell refusal must not fire.
    state = {"stem": "usp10", "target": "usp10", "tus": ["dll/win32/usp10/bidi.c"]}
    live = (
        "add_library(usp10_shims OBJECT bidi.c usp10.c)\n"
        "add_cargo_module(usp10 usp10-cargo usp10.dll\n    KIND win32dll)\n"
    )
    assert port._cell_compiles_translated_tus(live, state)
    flipped = (
        "add_library(usp10_shims OBJECT\n"
        "    # bidi.c  # replaced by Rust (x.rs)\n"
        "    rust_cohab_stub.c\n    )\n"
        "add_cargo_module(usp10 usp10-cargo usp10.dll\n    KIND win32dll)\n"
    )
    assert not port._cell_compiles_translated_tus(flipped, state)
    # wined3d's shape: only the stub left -- still refused.
    stub_only = (
        "add_library(d3dwine_shims OBJECT rust_cohab_stub.c rust_varargs_shim.c)\n"
        "add_cargo_module(d3dwine d3dwine-cargo d3dwine.dll)\n"
    )
    assert not port._cell_compiles_translated_tus(
        stub_only, {"stem": "d3dwine", "target": "d3dwine", "tus": ["m/device.c"]}
    )


def test_a_model_struct_under_the_typedef_name_becomes_an_alias_of_c2rusts_tag(tmp_path):
    # usp10's shape.c: `typedef struct tagVowelComponents {..} VowelComponents;` -- c2rust's
    # tables are `tagVowelComponents` literals while the model declared `VowelComponents`.
    c = (
        "typedef struct tagVowelComponents\n{\n    WCHAR base;\n    WCHAR parts[3];\n}"
        "VowelComponents;\n"
        "typedef struct ScriptShapeDataTag { int a; struct { int b; } in; } ScriptShapeData, "
        "*PSSD;\n"
    )
    assert port.c_typedef_aliases(c) == {
        "VowelComponents": "tagVowelComponents",
        "ScriptShapeData": "ScriptShapeDataTag",
    }
    mods = tmp_path / "src"
    mods.mkdir()
    (mods / "shape.rs").write_text(
        "#[repr(C)]\npub struct VowelComponents {\n    pub base: WCHAR,\n}\npub type Keep = u32;\n"
    )
    got = port.alias_model_type_twins(mods, {"VowelComponents": "tagVowelComponents"})
    assert got == {"VowelComponents": ["shape.rs"]}
    text = (mods / "shape.rs").read_text()
    assert "pub type VowelComponents = tagVowelComponents;" in text
    assert "pub struct VowelComponents" not in text and "pub type Keep = u32;" in text


def test_flip_leaves_an_untranslated_cpp_tu_of_a_c_port_compiled(tmp_path, monkeypatch):
    # comdlg32: nine .c TUs are Rust, autocomp.cpp is the C++ lane's and stays in the shims.
    monkeypatch.setattr(port, "REPO", tmp_path)
    mod = tmp_path / "dll" / "comdlg32"
    mod.mkdir(parents=True)
    state = {
        "stem": "comdlg32",
        "target": "comdlg32",
        "crate": "comdlg32-rust",
        "module_dir": "dll/comdlg32",
        "tus": ["dll/comdlg32/autocomp.cpp", "dll/comdlg32/cdlg32.c"],
    }
    monkeypatch.setattr(
        port, "_flip_output", lambda st, tu: tmp_path / "rs" / (Path(tu).stem + ".rs")
    )
    (tmp_path / "rs").mkdir()
    (tmp_path / "rs" / "cdlg32.rs").write_text("")
    assert port._cxx_lane_tus(state) == ["dll/comdlg32/autocomp.cpp"]
    out = port._comment_out_tus(
        "add_library(comdlg32_shims OBJECT autocomp.cpp cdlg32.c)\n", state, "comdlg32_shims"
    )
    assert "    autocomp.cpp" in out and "# cdlg32.c  # replaced by Rust" in out
    # A C TU with no Rust is never kept, and a cppapp port owns its .cpp TUs.
    assert port._cxx_lane_tus({**state, "cppapp": True}) == []
    (tmp_path / "rs" / "cdlg32.rs").unlink()
    assert port._cxx_lane_tus(state) == ["dll/comdlg32/autocomp.cpp"]


def test_dprint1_goes_back_to_the_c_macro(tmp_path, monkeypatch):
    """crypt32's CertOpenStore TRACE came back as DPRINT1!, which always prints."""
    c = tmp_path / "store.c"
    c.write_text(
        'TRACE("(%s, %08lx)\\n", debugstr_w(p), f);\n'
        'FIXME("unimplemented type %d\\n", t);\n'
        'TRACE("both\\n"); WARN("both\\n");\n'
        'DPRINT1("kept\\n");\n'
    )
    rs = tmp_path / "store.rs"
    rs.write_text(
        'DPRINT1!("(%s, %08lx)\\n", debugstr_w(p), f);\n'
        'DPRINT1!(\n    "unimplemented type %d\\n",\n    t,\n);\n'
        'DPRINT1!("both\\n");\n'
        'DPRINT1!("kept\\n");\n'
        'DPRINT1!("not in the C\\n");\n'
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [rs])
    assert port._dprint1_as_c_macro({"tus": ["store.c"]}) == 2
    out = rs.read_text()
    assert 'TRACE!("(%s, %08lx)\\n"' in out
    assert 'FIXME!(\n    "unimplemented type %d\\n"' in out
    assert 'DPRINT1!("both' in out and 'DPRINT1!("kept' in out and 'DPRINT1!("not in' in out


def test_sealed_cast_macro_residue_is_dropped(tmp_path, monkeypatch):
    """msxml3: the seal made the model plant libxml2's `BAD_CAST` (a cast) as a value."""
    rs = tmp_path / "xdr.rs"
    rs.write_text(
        "fn f() {\n"
        "    let _fact_0005 = BAD_CAST;\n"
        "        { BAD_CAST };\n"
        '    g(concat!(BAD_CAST, "dt\\0").as_ptr() as *mut xmlChar);\n'
        "    let kept = OTHER;\n"
        "}\n"
    )
    monkeypatch.setattr(port, "_stem_sources", lambda state: [rs])
    assert port._sealed_cast_macro_residue({}) == 3
    out = rs.read_text()
    assert "BAD_CAST" not in out
    assert 'g("dt\\0".as_ptr() as *mut xmlChar);' in out
    assert "let kept = OTHER;" in out


def test_header_const_redeclared_in_two_modules_goes_to_consensus(tmp_path, monkeypatch):
    """msxml3: two modules re-declared wine/debug.h's __WINE_DBCL_TRACE; main.c USES it."""
    mods = tmp_path / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "a.rs").write_text("const __WINE_DBCL_TRACE: u32 = 3;\nconst xmlns: u8 = 0;\n")
    (mods / "b.rs").write_text("pub const __WINE_DBCL_TRACE: i32 = 3;\nconst xmlns: u8 = 0;\n")
    (mods / "c.rs").write_text("static TWIN: u8 = 0;\n")
    (mods / "d.rs").write_text("static TWIN: u8 = 0;\n")
    cdir = tmp_path / "dll" / "m"
    cdir.mkdir(parents=True)
    (cdir / "main.c").write_text(
        'static const xmlChar xmlns[] = "xmlns";\n'
        "void f(int c) { switch (c) { case __WINE_DBCL_TRACE: dbcl = __WINE_DBCL_TRACE; } }\n"
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    state = {"module_dir": "dll/m"}
    assert port._header_const_redeclared("__WINE_DBCL_TRACE", ["a", "b"], mods, state)
    # A real C static twin is DEFINED in the module's C: still ambiguous.
    assert not port._header_const_redeclared("xmlns", ["a", "b"], mods, state)
    # Not a const in every module: never a header value.
    assert not port._header_const_redeclared("TWIN", ["c", "d"], mods, state)


def test_drop_guid_library_copy_stops_at_its_own_commented_closer(tmp_path):
    """msxml3's xmldoc.rs: `}; // CLSID_XMLDocument`, then 700 lines of functions -- the old
    pattern ran to the next bare `};` and deleted all of them on every integrate."""
    f = tmp_path / "xmldoc.rs"
    f.write_text(
        "#[no_mangle]\npub static CLSID_XMLDocument: CLSID = CLSID {\n"
        "    Data1: 0xcfc399af,\n    Data4: [0x9c, 0x10],\n}; // CLSID_XMLDocument\n\n"
        'unsafe extern "C" fn kept() -> u32 {\n    0\n}\n'
        "static T: V = V {\n    a: 1,\n};\n"
    )
    assert port.drop_guid_library_copies(f, {"CLSID_XMLDocument"}) == ["CLSID_XMLDocument"]
    out = f.read_text()
    assert "CLSID_XMLDocument" not in out
    assert "fn kept()" in out and "static T: V" in out


def test_static_variadic_twins_are_qualified_per_module():
    """msxml3: domdoc.c and schema.c each define a `static` validate_error(.., ...)."""
    text = (
        'unsafe extern "C" fn validate_error_v(ctx: *mut c_void, msg: *const c_char, '
        "ap_list: *mut c_void) {\n"
        '    TRACE!("validate_error %s\\n", msg);\n}\n'
        "fn setup(v: *mut V) { (*v).error = Some(validate_error); }\n"
        "fn other() { validate_errors(); }\n"
    )
    out = port._qualify_static_twins(text, "domdoc", ["validate_error"])
    assert "fn domdoc__validate_error_v(" in out
    assert "Some(domdoc__validate_error)" in out
    assert '"validate_error %s\\n"' in out  # a string literal is left alone
    assert "validate_errors()" in out  # a longer identifier is not this name


def test_guid_values_read_a_generated_idl_header(tmp_path):
    """msxml3: CLSID_XMLParser's only DEFINE_GUID is in the build dir's widl xmlparser.h."""
    h = tmp_path / "xmlparser.h"
    h.write_text(
        "DEFINE_GUID(CLSID_XMLParser, 0xf5078f19, 0xc551, 0x11d3, "
        "0x89,0xb9, 0x00,0x00,0xf8,0x1f,0xe2,0x21);\n"
    )
    named_only = tmp_path / "msxml2.h"
    named_only.write_text("/* CLSID_XMLParser is in xmlparser.h */\n")
    assert port._guid_values("CLSID_XMLParser", [named_only]) == set()
    assert port._guid_values("CLSID_XMLParser", [named_only, h]) == {
        ("0xF5078F19", "0xC551", "0x11D3", "0x89, 0xB9, 0x0, 0x0, 0xF8, 0x1F, 0xE2, 0x21")
    }


def test_dprint1_with_a_shared_format_is_settled_by_the_enclosing_function(tmp_path, monkeypatch):
    """msxml3: "(%p)->(%s %p)\\n" is TRACE in putFeature and FIXME in another function."""
    c = tmp_path / "saxreader.c"
    c.write_text(
        "static HRESULT WINAPI saxxmlreader_putFeature(ISAXXMLReader *iface, BSTR f, VARIANT_BOOL v)\n{\n"
        '    TRACE("(%p)->(%s %p)\\n", This, debugstr_w(f), v);\n}\n'
        "static HRESULT WINAPI other(ISAXXMLReader *iface, BSTR f, VARIANT_BOOL v)\n{\n"
        '    FIXME("(%p)->(%s %p)\\n", This, debugstr_w(f), v);\n}\n'
    )
    rs = tmp_path / "saxreader.rs"
    rs.write_text(
        'unsafe extern "system" fn saxxmlreader_putFeature(iface: *mut I) -> HRESULT {\n'
        '    DPRINT1!("(%p)->(%s %p)\\n", This, debugstr_w(f), v);\n}\n'
        'unsafe extern "system" fn other(iface: *mut I) -> HRESULT {\n'
        '    DPRINT1!("(%p)->(%s %p)\\n", This, debugstr_w(f), v);\n}\n'
        'unsafe extern "system" fn not_in_c(iface: *mut I) -> HRESULT {\n'
        '    DPRINT1!("(%p)->(%s %p)\\n", This, debugstr_w(f), v);\n}\n'
    )
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [rs])
    assert port._dprint1_as_c_macro({"tus": ["saxreader.c"]}) == 2
    out = rs.read_text()
    assert out.count("TRACE!(") == 1 and out.count("FIXME!(") == 1 and out.count("DPRINT1!(") == 1


def test_a_plain_tu_whose_c_changed_is_stale(tmp_path, monkeypatch):
    # storport's upstream sync rewrote 33 functions across eight TUs that already had output;
    # only cppapp units were ever judged stale, so translate skipped all eight as done.
    monkeypatch.setattr(port, "REPO", tmp_path)
    tu = "drivers/x/a.c"
    (tmp_path / "drivers" / "x").mkdir(parents=True)
    (tmp_path / tu).write_text("int f(void) { return 1; }\n")
    state: dict = {}
    assert not port._unit_stale(state, tu)  # no recorded hash: an older port, use --revisit
    state["c_hash"] = {tu: port._c_hash(tu)}
    assert not port._unit_stale(state, tu)
    (tmp_path / tu).write_text("int f(void) { return 2; }\n")
    assert port._unit_stale(state, tu)


def test_guid_values_reads_decimal_fields(tmp_path):
    """gdiplusimaging.h spells Data4 bytes as bare `0`: a hex-only pattern found no value, so
    ImageFormatEMF/WMF got no storage and gdiplus failed to link."""
    h = tmp_path / "g.h"
    h.write_text(
        "DEFINE_GUID(ImageFormatEMF,       0xb96b3cac, 0x728, 0x11d3, "
        "0x9d, 0x7b, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e);\n"
        "DEFINE_GUID(IID_X, 0x1UL, 2, 0x3, 0x4, 5, 6, 7, 8, 9, 10, 11);\n"
    )
    assert port._guid_values("ImageFormatEMF", [h]) == {
        ("0xB96B3CAC", "0x728", "0x11D3", "0x9D, 0x7B, 0x0, 0x0, 0xF8, 0x1E, 0xF3, 0x2E")
    }
    assert port._guid_values("IID_X", [h]) == {
        ("0x1", "0x2", "0x3", "0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0xA, 0xB")
    }


def test_a_c2rust_wide_literal_address_becomes_a_const_block(tmp_path):
    # wbemprox: `&raw const transmute::<[u8; N], [u16; M]>(*b"..")` in a static initializer
    # is the address of a temporary (E0745 x53).
    from rustconv.port import _raw_wide_literal_consts

    f = tmp_path / "b.rs"
    f.write_text(
        "static mut T: [t; 1] = [t { name: &raw const ::core::mem::transmute::<\n"
        '    [u8; 6],\n    [::core::ffi::c_ushort; 3],\n>(\n    *b"A\\0\\"\\0\\0\\0",\n)'
        " as *const WCHAR }];\n"
    )
    assert _raw_wide_literal_consts(f) == 1
    out = f.read_text()
    assert "&raw const" not in out
    assert out.count("const { &unsafe { ::core::mem::transmute::<") == 1
    assert "} } as *const WCHAR" in out


def test_array_size_of_a_sealed_literal_counts_the_array_not_its_pointer(tmp_path):
    from rustconv.port import _array_size_of_sealed_literal

    f = tmp_path / "c.rs"
    f.write_text("let n = ARRAY_SIZE!(RUSTCONV_WSTR_9CF50532822D.as_ptr()) as usize;\n")
    assert _array_size_of_sealed_literal(f) == 1
    assert f.read_text() == "let n = ARRAY_SIZE!(RUSTCONV_WSTR_9CF50532822D) as usize;\n"


def test_a_flipped_shims_list_ending_in_a_generated_source_keeps_it_live():
    # wbemprox: the list closes on `${CMAKE_CURRENT_BINARY_DIR}/wql.tab.c)`, after 14
    # `# x.c  # replaced by Rust (..rs)` comments that also end in `)`.
    from rustconv.port import _live_shim_sources

    cml = (
        "add_library(wbemprox_shims OBJECT\n"
        "    # builtin.c  # replaced by Rust (sdk/lib/rust/wbemprox-rust/src/builtin.rs)\n"
        "    rust_cohab_stub.c\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/wql.tab.c)\n"
        "target_link_libraries(wbemprox_shims PRIVATE uuid)\n"
    )
    assert _live_shim_sources(cml, "wbemprox") == ["rust_cohab_stub.c", "wql.tab.c"]
    one_line = "add_library(x_shims OBJECT a.c b.c)\nadd_library(y OBJECT c.c)\n"
    assert _live_shim_sources(one_line, "x") == ["a.c", "b.c"]
    bare = "add_library(x_shims OBJECT\n    # a.c  # replaced by Rust (a.rs)\n    s.c\n)\n"
    assert _live_shim_sources(bare, "x") == ["s.c"]
    # dmband keeps dmusic's band.c C (`port derive --keep-c`), spelled from the source root.
    kept = (
        "add_library(dmband_shims OBJECT\n"
        "    # bandtrack.c  # replaced by Rust (bandtrack.rs)\n"
        "    rust_cohab_stub.c\n"
        "    ${REACTOS_SOURCE_DIR}/dll/directx/wine/dmusic/band.c)\n"
    )
    assert _live_shim_sources(kept, "dmband") == [
        "rust_cohab_stub.c",
        "${REACTOS_SOURCE_DIR}/dll/directx/wine/dmusic/band.c",
    ]


def test_a_flipped_modules_tchar_block_survives_a_re_resolve(tmp_path, monkeypatch):
    """A flipped module's TUs have no compile command. Reading that as "not UNICODE" deleted
    the TCHAR=WCHAR block from 126 shipped preludes on any re-resolve, bringing back
    `RegEnumValueW` writing 128 WCHARs into a 128-byte array. No command is no verdict."""
    from rustconv import macro_authority, port

    prelude = tmp_path / "prelude.rs"
    block = f"{port._TCHAR_BEGIN}\npub type TCHAR = WCHAR;\n{port._TCHAR_END}\n"
    prelude.write_text("use x::*;\n\n" + block)
    state = {"tus": ["dll/cpl/access/access.c", "dll/cpl/access/display.c"]}

    monkeypatch.setattr(macro_authority, "compile_argv", lambda *_a, **_k: None)
    assert port._module_is_unicode(state) is None
    assert port._unicode_tchar(state, prelude) is True
    assert block in prelude.read_text()

    # One TU still compiled and one not: still no verdict.
    argv = {"dll/cpl/access/access.c": ["cc", "-DUNICODE"]}
    monkeypatch.setattr(
        macro_authority,
        "compile_argv",
        lambda _r, _a, p: next((v for k, v in argv.items() if str(p).endswith(k)), None),
    )
    assert port._module_is_unicode(state) is None

    # Every TU judged and none UNICODE: the block goes, as before.
    monkeypatch.setattr(macro_authority, "compile_argv", lambda *_a, **_k: ["cc"])
    assert port._module_is_unicode(state) is False
    assert port._unicode_tchar(state, prelude) is False
    assert port._TCHAR_BEGIN not in prelude.read_text()


def test_flip_cell_keeps_generated_sources_and_a_same_line_close(tmp_path, monkeypatch):
    # installfreeldr: the shims list closes on its last source's line, the flipped TUs' comments
    # carry `(...rs)` parens of their own, and bin2c's fat.c is a live GENERATED source.
    monkeypatch.setattr(port, "REPO", tmp_path)
    state = {
        "stem": "ifl",
        "crate": "ifl-rust",
        "target": "ifl",
        "module_dir": "boot/i",
        "tus": [],
        "usermode": True,
    }
    cml = (
        "add_library(ifl_shims OBJECT\n"
        "    # install.c  # replaced by Rust (sdk/lib/rust/ifl-rust/src/install.rs)\n"
        "    rust_cohab_stub.c\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/fat.c)\n"
        "add_cargo_module(ifl ifl-cargo ifl.exe\n    KIND win32exe\n    BODY_CRATE ifl-rust)\n"
    )
    build_rs = (
        "//! The module is C, compiled and linked by reactos-link: there is no Rust body.\n"
        "    let link_order: &[&str] = match arch.as_str() {\n"
        '        "x86" => &["import:msvcrt", "body"],\n'
        "        _ => unreachable!(),\n"
        "    };\n"
        "    Linker::new(target_json)\n"
        '        .c_from_compile_db("ifl_shims", &["boot/i/install.c", "boot/i/fat.c"])\n'
    )
    out = port._flip_cell_build_rs(build_rs, state, cml)
    assert '.c_from_compile_db("ifl_shims", &["boot/i/rust_cohab_stub.c", "boot/i/fat.c"])' in out


def test_a_per_module_hand_file_targets_only_its_module(tmp_path):
    # mshtml: `impl_from_IEnumVARIANT` is a static in two TUs over two types; a crate-wide
    # hand/<Fn>.rs could only ever replace the first module's copy.
    crate = tmp_path / "m-rust"
    mods = crate / "src" / "m"
    mods.mkdir(parents=True)
    (mods / "a.rs").write_text("fn impl_from_X() -> *mut A {\n    bought_a()\n}\n")
    (mods / "b.rs").write_text("fn impl_from_X() -> *mut B {\n    bought_b()\n}\n")
    (crate / "hand" / "b").mkdir(parents=True)
    (crate / "hand" / "b" / "impl_from_X.rs").write_text(
        "fn impl_from_X() -> *mut B {\n    hand_b()\n}\n"
    )
    assert port.apply_hand_bodies(crate, "m") == ["b::impl_from_X"]
    assert "bought_a()" in (mods / "a.rs").read_text()
    assert "hand_b()" in (mods / "b.rs").read_text()
    (crate / "hand" / "c").mkdir()
    (crate / "hand" / "c" / "impl_from_X.rs").write_text("fn impl_from_X() {}\n")
    with pytest.raises(port.PortError, match="has no module `c`"):
        port.apply_hand_bodies(crate, "m")


def test_a_skipped_hand_body_is_added_where_it_is_called(tmp_path):
    # `translate --skip-fn comp_value` leaves no item for hand/comp_value.rs to replace
    # (mshtml G1 and G2 both ended on that error). It belongs to the one module calling it.
    crate = tmp_path / "x-rust"
    src = crate / "src" / "x"
    src.mkdir(parents=True)
    (src / "body.rs").write_text("unsafe fn get() -> i32 {\n    comp_value(1)\n}\n")
    (src / "other.rs").write_text("fn other() {}\n")
    (crate / "hand").mkdir()
    (crate / "hand" / "comp_value.rs").write_text("fn comp_value(v: i32) -> i32 {\n    v\n}\n")
    assert port.apply_hand_bodies(crate, "x") == ["comp_value (added to body)"]
    assert "fn comp_value(v: i32)" in (src / "body.rs").read_text()
    assert "comp_value" not in (src / "other.rs").read_text()

    # A name nothing calls is a typo, not a skip.
    (crate / "hand" / "comp_value.rs").rename(crate / "hand" / "comp_valeu.rs")
    with pytest.raises(port.PortError, match="none calls it"):
        port.apply_hand_bodies(crate, "x")
    (crate / "hand" / "comp_valeu.rs").unlink()

    # Two callers: the per-module form must say which one owns it.
    (src / "other.rs").write_text("fn other() -> i32 {\n    helper(2)\n}\n")
    (src / "body.rs").write_text("fn get() -> i32 {\n    helper(1)\n}\n")
    (crate / "hand" / "helper.rs").write_text("fn helper(v: i32) -> i32 {\n    v\n}\n")
    with pytest.raises(port.PortError, match="2 call it"):
        port.apply_hand_bodies(crate, "x")
    (crate / "hand" / "helper.rs").unlink()
    (crate / "hand" / "body").mkdir()
    (crate / "hand" / "body" / "helper.rs").write_text("fn helper(v: i32) -> i32 {\n    v\n}\n")
    assert port.apply_hand_bodies(crate, "x") == ["body::helper (added)"]
    assert "fn helper" not in (src / "other.rs").read_text()


def test_a_kept_layout_define_is_found_for_an_unrenamed_module(tmp_path, monkeypatch):
    """crypt32's `port derive --layout-define CERT_CHAIN_PARA_HAS_EXTRA_FIELDS`: the derive
    that has to honour it runs before the stem is known (an un-renamed module), so the set is
    looked up by module_dir -- keyed by stem alone it silently came back empty."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    mod = tmp_path / "dll" / "win32" / "m"
    mod.mkdir(parents=True)
    st = {
        "stem": "m",
        "module_dir": "dll/win32/m",
        "target": "m",
        "stages": [],
        "layout_keep": ["X_HAS_EXTRA_FIELDS"],
    }
    (tmp_path / "state" / "m").mkdir(parents=True)
    (tmp_path / "state" / "m" / "state.json").write_text(json.dumps(st))
    assert port._layout_keep(mod, None, None) == {"X_HAS_EXTRA_FIELDS"}
    assert port._layout_keep(mod, "m", None) == {"X_HAS_EXTRA_FIELDS"}
    assert port._layout_keep(mod, "other", None) == frozenset()
    assert port._layout_keep(mod, None, "m") == {"X_HAS_EXTRA_FIELDS"}
    other = tmp_path / "dll" / "win32" / "n"
    other.mkdir()
    assert port._layout_keep(other, None, None) == frozenset()


def test_a_rederive_keeps_the_hand_block_and_names_a_knob_it_drops(capsys):
    old = SCRIPT.replace(
        '    DRIVER_DIR="${SRC}/dll/win32/alpha"\n',
        '    DRIVER_DIR="${SRC}/dll/win32/alpha"\n'
        '    UNBLOCK="IStream"\n'
        "    # >>> hand\n    REAL_UNIONS=1\n    # <<< hand\n",
    )
    arm = '  alpha)\n    USERMODE=1\n    DRIVER_DIR="${SRC}/dll/win32/alpha"\n    ;;\n'
    new = port.upsert_profile_arm(old, arm, "alpha")
    assert "    # >>> hand\n    REAL_UNIONS=1\n    # <<< hand\n    ;;" in new
    assert "UNBLOCK" not in new
    err = capsys.readouterr().err
    assert "DROPS UNBLOCK," in err and "REAL_UNIONS" not in err
    port.upsert_profile_arm(new, arm, "alpha")
    assert "WARNING" not in capsys.readouterr().err


def test_require_built_accepts_add_subdirectory_arguments(tmp_path):
    # dll/win32 configures the declined combase as `add_subdirectory(combase EXCLUDE_FROM_ALL)`
    # under VIBEOS_PORT_UNBUILT; a commented-out one (`#add_subdirectory(liccpa)`) still refuses.
    (tmp_path / "CMakeLists.txt").write_text(
        "#add_subdirectory(liccpa)\nif(X)\n    add_subdirectory(combase EXCLUDE_FROM_ALL)\nendif()\n"
        "add_subdirectory(combasex)\n"
    )
    for d in ("combase", "liccpa", "comb"):
        (tmp_path / d).mkdir()
    port.require_built(tmp_path / "combase")
    for d in ("liccpa", "comb"):
        with pytest.raises(port.PortError):
            port.require_built(tmp_path / d)


def test_wine_debug_storage_takes_every_attribute_of_the_struct(tmp_path):
    # vbscript_main.rs: derive_copy had put `#[derive(Copy, Clone)]` between `#[repr(C)]` and
    # the struct, and the strip left both on the next item -- E0774 on a `pub const`.
    rs = tmp_path / "m.rs"
    rs.write_text(
        "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct __wine_debug_channel {\n"
        "    pub flags: u8,\n}\n\npub const MIN_BLOCK_SIZE: i32 = 128;\n"
    )
    assert "__wine_debug_channel" in port._wine_debug_storage(rs)
    assert rs.read_text().lstrip() == "pub const MIN_BLOCK_SIZE: i32 = 128;\n"


def test_guid_storage_a_kept_c_file_defines_is_read_from_its_object(tmp_path, monkeypatch):
    # vbscript: parser.tab.c stays C, and vbscript.h includes <initguid.h>, so its object
    # defines CLSID_VBScript; the translated TUs' objects are not consulted.
    monkeypatch.setattr(port, "REPO", tmp_path)
    d = tmp_path / "build-amd64/dll/win32/vb/CMakeFiles/vb_shims.dir"
    d.mkdir(parents=True)
    (d / "parser.tab.c.obj").write_text("CLSID_VBScript\nparser_parse\n")
    (d / "main.c.obj").write_text("CLSID_Translated\n")
    (d / "vb.rc.obj").write_text("CLSID_Resource\n")
    nm = tmp_path / ".build-tools/llvm-mingw/bin/x86_64-w64-mingw32-nm"
    nm.parent.mkdir(parents=True)
    # Fake nm: every line of the object is a defined read-only symbol.
    nm.write_text('#!/bin/sh\nsed "s/^/00000000 R /" "$3"\n')
    nm.chmod(0o755)
    (tmp_path / "dll/win32/vb").mkdir(parents=True)
    (tmp_path / "dll/win32/vb/CMakeLists.txt").write_text(
        "add_library(vb_shims OBJECT main.c ${CMAKE_CURRENT_BINARY_DIR}/parser.tab.c)\n"
    )
    state = {"module_dir": "dll/win32/vb", "tus": ["dll/win32/vb/main.c"]}
    assert port.kept_c_guid_symbols(state) == {"CLSID_VBScript"}


def test_kept_c_guid_storage_refuses_without_a_build(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "x").mkdir()
    (tmp_path / "x/CMakeLists.txt").write_text("add_library(x OBJECT kept.c)\n")
    with pytest.raises(port.PortError, match="build-amd64"):
        port.kept_c_guid_symbols({"module_dir": "x", "tus": []})


def test_kept_c_sources_are_the_cmake_files_the_port_does_not_translate(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    m = tmp_path / "dll/vb"
    m.mkdir(parents=True)
    (m / "CMakeLists.txt").write_text(
        "add_library(vb_shims OBJECT\n    # lex.c  # replaced by Rust\n    main.c\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/parser.tab.c)\n"
    )
    state = {"module_dir": "dll/vb", "tus": ["dll/vb/main.c", "dll/vb/lex.c"]}
    assert port.kept_c_sources(state) == ["parser.tab.c"]
    assert port.kept_c_guid_symbols({**state, "tus": state["tus"] + ["x/parser.tab.c"]}) == set()


def test_a_camel_case_sdk_constant_the_c_names_is_evaluated(tmp_path, monkeypatch):
    # vfw.h's `#define streamtypeVIDEO mmioFOURCC('v','i','d','s')`: integrate drops the
    # model's copy for clang to answer, so the UPPER_CASE test must not keep clang from it.
    from types import SimpleNamespace

    from rustconv import sdk_facts

    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "m").mkdir()
    (tmp_path / "m/a.c").write_text(
        'if (t == streamtypeVIDEO) f(); /* inCommentOnly */ s = "inStringOnly";\n'
    )
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("")
    asked: list[list[str]] = []

    def fake(repo, tu, names):
        asked.append(sorted(names))
        fact = SimpleNamespace(
            name="streamtypeVIDEO", value=0x73646976, c_type="DWORD|unsigned long", literal=None
        )
        return SimpleNamespace(facts=[fact], unresolved={})

    monkeypatch.setattr(sdk_facts, "resolve", fake)
    monkeypatch.setattr(port, "_island_constants", lambda state: set())
    monkeypatch.setattr(port, "_own_object_macros", lambda state: set())
    monkeypatch.setattr(port, "_known_types", lambda state: set())
    state = {"tus": ["m/a.c"], "usermode": True}
    left = port._resolve_facts(state, prelude, ["streamtypeVIDEO", "inCommentOnly", "inStringOnly"])
    assert asked == [["streamtypeVIDEO"]]
    assert left == ["inCommentOnly", "inStringOnly"]
    assert "streamtypeVIDEO" in prelude.read_text()


def test_a_call_in_a_define_body_is_not_a_c_definition(tmp_path):
    """dbgeng: `#define EnumProcessModulesEx(a, ..) EnumProcessModules(a, ..)` made the
    definition scan run past the line to the next function's `{`, so resolve refused to
    import psapi's EnumProcessModules as "defined by this module's C"."""
    tu = tmp_path / "m.c"
    tu.write_text(
        "#define EnumProcessModulesEx(a, b, c, d, e) EnumProcessModules(a, b, c, d)\n"
        "#define WRAP(x) \\\n    Inner(x)\n\n"
        "static int helper(void)\n{\n    return EnumProcessModulesEx(0, 0, 0, 0, 0);\n}\n"
    )
    assert port._c_defined_names([tu]) == {"helper"}


def test_replay_never_names_a_model_its_caller_did_not(monkeypatch):
    """`port replay dbgeng --fix-cap 0` opened a deepseek-v4-pro run dir on a Haiku lane:
    its translate and first macros passes hardcoded "deepseek"."""
    seen: list[str] = []

    def record(*_a, model=None, **_k):
        seen.append(model)

    monkeypatch.setattr(port, "stage_translate", record)
    monkeypatch.setattr(port, "stage_macros", record)
    monkeypatch.setattr(port, "stage_fix", record, raising=False)
    for name in ("apply_hand", "stage_resolve", "stage_integrate", "_module_texts"):
        monkeypatch.setattr(port, name, lambda *a, **k: {})
    monkeypatch.setattr(port, "load_state", lambda *_a: {"crate": "x-rust"})
    monkeypatch.setattr(port, "_repair", lambda *_a: "ok")
    try:
        port.stage_replay("x", model="haiku")
    except Exception:
        pass  # the later stages are not this test's business
    assert seen and set(seen) == {"haiku"}, seen


def test_live_shim_sources_keeps_assembly():
    """wow64cpu's flipped shims keep wow64cpu.S; the flipped build.rs must compile it too."""
    cml = (
        'if(ARCH STREQUAL "amd64")\n'
        "    add_library(wow64cpu_shims OBJECT\n"
        "        # wow64cpu.c  # replaced by Rust (sdk/lib/rust/wow64cpu-rust/src/wow64cpu/"
        "wow64cpu.rs)\n"
        "        rust_cohab_stub.c\n"
        "        wow64cpu.S)\n"
        "endif()\n"
    )
    assert port._live_shim_sources(cml, "wow64cpu") == ["rust_cohab_stub.c", "wow64cpu.S"]


def test_island_struct_over_a_non_copy_template_loses_its_copy_derive():
    island = (
        "#[repr(C)]\n#[derive(Debug)]\npub struct ATL_CComHeapPtr<T> {\n"
        "    pub _base: CHeapPtr<T>,\n}\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct CNSCBand_CItemData {\n"
        "    pub absolutePidl: ATL_CComHeapPtr<ITEMIDLIST>,\n    pub expanded: BOOL,\n}\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct Holder {\n"
        "    pub d: CNSCBand_CItemData,\n}\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct Plain {\n    pub x: BOOL,\n}\n"
    )
    out = port._drop_copy_over_non_copy(island)
    assert "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct CNSCBand_CItemData" not in out
    assert "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct Holder" not in out
    assert "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct Plain" in out
    assert "#[repr(C)]\npub struct CNSCBand_CItemData" in out


def test_a_c_port_of_a_mixed_module_islands_only_its_c_tus():
    # shimgvw: four C TUs and loader.cpp. Islanded -x c++, gdiplus.h took its C++ branch and
    # GpImage/Status vanished; the C port buys only the C, and loader.cpp stays C++.
    d = port.REPO / "dll/win32/shimgvw"
    tus = [d / n for n in ("anime.c", "comsup.c", "loader.cpp", "shimgvw.c", "util.c")]
    island, cxx = port._island_tus(tus, cppapp=False, stem="shimgvw")
    assert [p.name for p in cxx] == ["loader.cpp"]
    assert [p.name for p in island] == ["anime.c", "comsup.c", "shimgvw.c", "util.c"]


def test_a_pure_module_keeps_its_own_island_language():
    d = port.REPO / "base/applications/sndrec"
    cxx_only = [d / "sndrec.cpp", d / "audio.cpp"]
    assert port._island_tus(cxx_only, cppapp=True, stem="sndrec") == (cxx_only, [])
    c_only = [d / "a.c", d / "b.c"]
    assert port._island_tus(c_only, cppapp=False, stem="x") == (c_only, [])


def test_a_cppapp_port_that_would_buy_c_too_is_refused():
    d = port.REPO / "dll/win32/shimgvw"
    with pytest.raises(port.PortError, match="keep-c"):
        port._island_tus([d / "util.c", d / "loader.cpp"], cppapp=True, stem="shimgvw")


def _lock_workspace(root):
    """A workspace shaped like the flip's: a cell depending on panic-lean, locked."""
    import subprocess

    for name in ("panic-lean", "panic-common"):
        (root / name / "src").mkdir(parents=True)
        (root / name / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n'
        )
        (root / name / "src" / "lib.rs").write_text("")
    (root / "inseng-cargo" / "src").mkdir(parents=True)
    (root / "inseng-cargo" / "src" / "lib.rs").write_text("")
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["panic-lean", "panic-common", "inseng-cargo"]\nresolver = "2"\n'
    )
    _cell_manifest(root, "panic-lean")
    subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--offline"],
        cwd=root,
        check=True,
        capture_output=True,
    )


def _cell_manifest(root, panic):
    (root / "inseng-cargo" / "Cargo.toml").write_text(
        '[package]\nname = "inseng-cargo"\nversion = "0.1.0"\nedition = "2021"\n\n'
        f'[dependencies]\n{panic} = {{ path = "../{panic}" }}\n'
    )


@pytest.mark.skipif(shutil.which("cargo") is None, reason="needs cargo")
def test_a_manifest_the_lock_disagrees_with_is_caught_and_the_flip_resyncs_it(tmp_path):
    # The inseng flip rewrote panic-lean -> panic-common in the cell's manifest and left the
    # lock naming panic-lean; every build rewrote the lock mid-run and voided itself.
    _lock_workspace(tmp_path)
    assert port.cargo_lock_drift(tmp_path) is None
    _cell_manifest(tmp_path, "panic-common")
    drift = port.cargo_lock_drift(tmp_path)
    assert drift and "lock" in drift.lower(), drift
    assert port.sync_cargo_lock(tmp_path) is True
    assert port.cargo_lock_drift(tmp_path) is None
    assert '"panic-common"' in (tmp_path / "Cargo.lock").read_text()
    assert port.sync_cargo_lock(tmp_path) is False  # settled: a second sync changes nothing


_SHDOCVW_CML = """add_library(shdocvw_sublib OBJECT
    CNSCBand.cpp
    utility.cpp)
target_link_libraries(shdocvw_sublib PRIVATE atl_classes)

add_library(shdocvw_shims OBJECT shdocvw_main.c shlinstobj.c)
add_cargo_module(shdocvw shdocvw-cargo shdocvw.dll
    KIND win32dll
    DESTINATION reactos/system32
    DELAY_IMPORTS
    EXTRA_DEPENDS shdocvw_shims psdk shdocvw_sublib)
"""

_SHDOCVW_RS = """//! The module is C, compiled and linked by reactos-link: there is no Rust body.
fn main() {
    let link_order: &[&str] = match arch.as_str() {
        "x86" => &["engine:uuid", "import:shell32", "import:kernel32", "engine:oldnames"],
        _ => unreachable!(),
    };
    Linker::new(target_json)
        .c_from_compile_db("shdocvw_shims", &["dll/win32/shdocvw/shdocvw_main.c", "dll/win32/shdocvw/shlinstobj.c"])
        .whole_c_objects("shdocvw_shims")
        .c_from_compile_db("shdocvw_sublib", &["dll/win32/shdocvw/CNSCBand.cpp", "dll/win32/shdocvw/utility.cpp"])
        .whole_c_objects("shdocvw_sublib")
        .link_order(link_order)
}
"""


def _sublib_state():
    return {
        "stem": "shdocvw_sublib",
        "crate": "shdocvw_sublib-rust",
        "target": "shdocvw_sublib",
        "module_dir": "dll/win32/shdocvw",
        "tus": ["dll/win32/shdocvw/CNSCBand.cpp", "dll/win32/shdocvw/utility.cpp"],
        "cppapp": True,
        "cpp_tus": ["dll/win32/shdocvw/CNSCBand.cpp", "dll/win32/shdocvw/utility.cpp"],
    }


def test_a_sublib_of_a_cargo_cell_flips_into_the_cell_as_a_sibling_body(tmp_path, monkeypatch):
    """shdocvw_sublib: the classic flip wrote rust_staticlib_variant on an OBJECT library the
    cell replays, and the cell went on compiling C++ that was no longer listed."""
    monkeypatch.setattr(port, "REPO", tmp_path)
    (tmp_path / "dll/win32/shdocvw").mkdir(parents=True)
    state = _sublib_state()
    assert port._hosting_cell(_SHDOCVW_CML, "shdocvw_sublib") == ("shdocvw", "shdocvw-cargo")
    assert port._hosting_cell(_SHDOCVW_CML, "shdocvw_shims") is None
    cml = port.flip_cmake(_SHDOCVW_CML, state)
    assert "rust_staticlib_variant" not in cml
    assert "# CNSCBand.cpp  # replaced by Rust" in cml
    assert "    rust_cohab_stub.cpp\n" in cml
    assert "    DELAY_IMPORTS\n    BODY_CRATES shdocvw_sublib-rust\n" in cml
    assert port.flip_cmake(cml, state) == cml, "idempotent"
    rs = port._flip_sublib_build_rs(_SHDOCVW_RS, state, cml)
    assert '.rust_lib("shdocvw_sublib-rust", &[], true)' in rs
    assert ".rust_staticlib(" not in rs, "the module's own body slot stays free"
    assert '.c_from_compile_db("shdocvw_sublib", &["dll/win32/shdocvw/rust_cohab_stub.cpp"])' in rs
    assert '"engine:uuid", "body", "import:shell32"' in rs
    assert port._flip_sublib_build_rs(rs, state, cml) == rs, "idempotent"
    # The module's own port (iedlls's shdocvw-rust) then takes BODY_CRATE beside it.
    own = {
        **_sublib_state(),
        "stem": "shdocvw",
        "crate": "shdocvw-rust",
        "target": "shdocvw",
        "tus": ["dll/win32/shdocvw/shdocvw_main.c", "dll/win32/shdocvw/shlinstobj.c"],
    }
    both = port._flip_cell_cmake(cml, own)
    assert "BODY_CRATE shdocvw-rust" in both and "BODY_CRATES shdocvw_sublib-rust" in both


def test_a_guest_crate_gains_the_atl_features_it_links_with(tmp_path):
    toml = tmp_path / "Cargo.toml"
    toml.write_text(
        '[dependencies]\natlclasses-rust = { path = "../atlclasses-rust", features = ["com", '
        '"variant"] }\nx = 1\n'
    )
    assert port._add_atl_features(toml, ("dll", "guest-module-lock"))
    assert (
        'atlclasses-rust = { path = "../atlclasses-rust", features = ["com", "dll", '
        '"guest-module-lock", "variant"] }\nx = 1\n' in toml.read_text()
    )
    assert not port._add_atl_features(toml, ("dll",))


def test_regenerating_cpp_classes_keeps_struct_waivers():
    old = (
        "// ---- CA (a.cpp)\n"
        "// nolint: struct-vs-clang (Rust-only: a.cpp is not compiled)\n"
        "#[repr(C)]\n"
        "pub struct CA {\n    pub a: u32,\n}\n"
        "// nolint: struct-vs-clang (gone)\n"
        "#[repr(C)]\n"
        "pub struct CGone {\n}\n"
    )
    new = (
        "// ---- CA (a.cpp)\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\n"
        "pub struct CA {\n    pub a: u32,\n    pub b: u32,\n}\n"
        "#[repr(C)]\npub struct CB {\n}\n"
    )
    got = port.keep_struct_waivers(old, new)
    assert got.splitlines()[1] == "// nolint: struct-vs-clang (Rust-only: a.cpp is not compiled)"
    assert got.count("nolint") == 1  # CGone's waiver has no type left; CB never had one
    assert port.keep_struct_waivers(got, got) == got  # idempotent
