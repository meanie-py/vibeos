"""prelude_resolve: copy only what the tree agrees on, never a guess."""

from rustconv import prelude_resolve as pr
from rustconv.prelude_resolve import Item, consensus, existing_block, render


def C(text, path="a.rs"):
    return Item("const", text, None, path)


def F(text, abi='"C"', path="a.rs"):
    return Item("fn", text, abi, path)


def test_constants_agree_by_value_not_spelling():
    pick, _ = consensus(
        "FILE_SHARE_READ",
        [
            C("const FILE_SHARE_READ: DWORD = 0x00000001;"),
            C("const FILE_SHARE_READ: DWORD = 0x00000001;", "b.rs"),
            C("const FILE_SHARE_READ: ULONG = 0x0000_0001;", "c.rs"),
            C("const FILE_SHARE_READ: u32 = 1u32 as u32;", "d.rs"),
        ],
    )
    assert pick is not None and pick.text == "const FILE_SHARE_READ: DWORD = 0x00000001;"


def test_constants_with_different_values_are_refused():
    pick, why = consensus("X", [C("const X: u32 = 1;"), C("const X: u32 = 2;")])
    assert pick is None and "different values" in why


def test_an_unevaluated_expression_neither_vetoes_nor_is_copied():
    pick, _ = consensus(
        "IOCTL",
        [
            C("const IOCTL: u32 = 0x74004;"),
            C(
                "const IOCTL: DWORD = CTL_CODE(FILE_DEVICE_DISK, 1, METHOD_BUFFERED, FILE_READ_ACCESS);"
            ),
        ],
    )
    assert pick is not None and "0x74004" in pick.text


def test_a_lone_literal_cannot_outvote_the_trees_type():
    """crypt32 got `HKEY_LOCAL_MACHINE: usize` from rapps while a dozen crates say HKEY."""
    hkey = "const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY;"
    pick, why = consensus(
        "HKEY_LOCAL_MACHINE",
        [
            C("const HKEY_LOCAL_MACHINE: usize = 0x8000_0002;"),
            C(hkey, "b.rs"),
            C(hkey, "c.rs"),
        ],
    )
    assert pick is None and "type disagreement" in why


def test_extern_abi_class_must_agree():
    pick, why = consensus(
        "RtlFreeHeap",
        [
            F("fn RtlFreeHeap(h: HANDLE, f: ULONG, p: PVOID) -> BOOLEAN;", '"system"'),
            F("fn RtlFreeHeap(h: HANDLE, f: ULONG, p: PVOID) -> BOOLEAN;", '"C"'),
        ],
    )
    assert pick is None and "ABI" in why
    pick, _ = consensus(
        "RtlFreeHeap",
        [
            F("fn RtlFreeHeap(h: HANDLE, f: ULONG, p: PVOID) -> BOOLEAN;", '"system"'),
            F("fn RtlFreeHeap(h: HANDLE, f: ULONG, p: PVOID) -> BOOLEAN;", '"stdcall"'),
            F("fn RtlFreeHeap(_: usize, _: usize, _: usize);", '"C"'),  # a link stub, not evidence
        ],
    )
    assert pick is not None


def test_types_are_never_copied():
    pick, why = consensus("HANDLE", [Item("type", "type HANDLE = *mut c_void;", None, "a.rs")])
    assert pick is None and "island" in why


def test_rendered_block_round_trips(tmp_path):
    block = render(
        {
            "X": C("const X: u32 = 1;"),
            "_wcsicmp": F("fn _wcsicmp(a: *const u16, b: *const u16) -> c_int;"),
        }
    )
    assert 'extern "C" {' in block and '""C""' not in block
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("pub use crate::types::*;\n\n" + block)
    back = existing_block(prelude)
    assert set(back) == {"X", "_wcsicmp"} and back["_wcsicmp"].abi == '"C"'


def test_a_widl_anonymous_enumerator_is_aliased(tmp_path):
    # msxml3: urlmon.idl's anonymous Uri_PROPERTY enum, wrapped by rustfmt.
    for arch in ("i386", "amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(
            "pub const __WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_ABSOLUTE_URI:\n"
            "    __WIDL_urlmon_generated_name_0000001A = 0;\n"
        )
    got = pr.island_enum_aliases({"Uri_PROPERTY_ABSOLUTE_URI"}, tmp_path)
    assert got["Uri_PROPERTY_ABSOLUTE_URI"].text == (
        "const Uri_PROPERTY_ABSOLUTE_URI: __WIDL_urlmon_generated_name_0000001A = "
        "__WIDL_urlmon_generated_name_0000001A_Uri_PROPERTY_ABSOLUTE_URI;"
    )


def test_a_struct_nested_anonymous_enumerator_is_aliased(tmp_path):
    # winhlp32: `struct tagHlpFileLink { enum {hlp_link_link, ..} cookie; .. }`.
    for arch in ("i386", "amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(
            "pub const tagHlpFileLink_hlp_link_popup: tagHlpFileLink__bindgen_ty_1 = 1;\n"
        )
    got = pr.island_enum_aliases({"hlp_link_popup"}, tmp_path)
    assert got["hlp_link_popup"].text == (
        "const hlp_link_popup: tagHlpFileLink__bindgen_ty_1 = tagHlpFileLink_hlp_link_popup;"
    )


def test_a_struct_defined_inside_another_is_aliased_to_bindgens_name(tmp_path):
    # wined3d_private.h: `struct wined3d_texture { struct wined3d_texture_sub_resource {..} *p; }`
    island = (
        "pub struct wined3d_texture {\n}\n"
        "pub struct wined3d_texture_wined3d_texture_sub_resource {\n}\n"
        "pub struct nope_wined3d_dc_info {\n}\n"  # no `nope` struct: not an enclosing one
    )
    for arch in ("i386", "amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(island)
    wanted = {"wined3d_texture_sub_resource", "wined3d_dc_info"}
    got = pr.island_nested_type_aliases(wanted, tmp_path)
    assert set(got) == {"wined3d_texture_sub_resource"}
    assert got["wined3d_texture_sub_resource"].text == (
        "type wined3d_texture_sub_resource = wined3d_texture_wined3d_texture_sub_resource;"
    )


def test_bare_enumerator_aliases_the_island_constant(tmp_path):
    for arch in ("i386", "amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(
            "pub const _BOOT_STORE_TYPE_FreeLdr: _BOOT_STORE_TYPE = 0;\n"
            "pub const _A_Dup: _A = 0;\npub const _B_Dup: _B = 1;\n"
        )
    got = pr.island_enum_aliases({"FreeLdr", "Dup", "Nothing"}, tmp_path)
    assert set(got) == {"FreeLdr"}  # Dup is ambiguous, Nothing is absent
    assert got["FreeLdr"].text == "const FreeLdr: _BOOT_STORE_TYPE = _BOOT_STORE_TYPE_FreeLdr;"
    # and it round-trips through the generated block
    block = pr.render(got)
    p = tmp_path / "prelude.rs"
    p.write_text(block)
    assert pr.existing_block(p)["FreeLdr"].text == got["FreeLdr"].text


def test_shared_macro_list_is_refreshed_in_place(tmp_path):
    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\n#[macro_export]\nmacro_rules! NEWONE {}\n"
        # A function-local helper (wine_dbgstr_variant's `at!`) is not the crate's to export.
        "fn f() { macro_rules! at { () => {} } }\n"
    )
    p = tmp_path / "prelude.rs"
    p.write_text("// x\npub use win32macros_rust::{LOWORD};\n// y\n")
    assert pr.refresh_shared_macros(p, src)
    assert "pub use win32macros_rust::{LOWORD, NEWONE};" in p.read_text()
    assert not pr.refresh_shared_macros(p, src)


def test_assert_is_never_reexported_by_name(tmp_path):
    """`pub use win32macros_rust::{assert}` is E0659 against core's `assert!` in every crate;
    preludes forward it with a textual `macro_rules!` instead."""
    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! assert {}\n#[macro_export]\nmacro_rules! LOWORD {}\n"
    )
    p = tmp_path / "prelude.rs"
    p.write_text("pub use win32macros_rust::{assert, LOWORD, OLD};\n")
    assert pr.refresh_shared_macros(p, src)
    assert "pub use win32macros_rust::{LOWORD};" in p.read_text()


def test_a_local_macro_in_a_shared_crate_is_not_reexported(tmp_path):
    """Only `#[macro_export]` macros are importable from a shared crate's root.
    win32macros-rust's `wine_dbgstr_variant` defines a function-local `at!`; listed by name
    it was E0432 in every prelude that refreshed (wscript, 2026-10-16)."""
    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text(
        "#[macro_export]\n// why\n#[doc(hidden)]\nmacro_rules! LOWORD {}\n"
        "pub fn f() {\n    macro_rules! at { () => {} }\n}\n"
    )
    p = tmp_path / "prelude.rs"
    p.write_text("pub use win32macros_rust::{OLD};\n")
    assert pr.refresh_shared_macros(p, src)
    assert "pub use win32macros_rust::{LOWORD};" in p.read_text()


def test_a_core_prelude_macro_is_forwarded_not_reexported(tmp_path):
    """win32macros-rust's `assert` (2026-12-06) listed in the by-name `pub use` reaches every
    module through `use crate::prelude::*`, a glob, which is ambiguous with core's `assert!`:
    dxgi's first check had ten E0659s. It gets a textual `macro_rules!` forwarder instead,
    once -- the second refresh sees the forwarder as the prelude's own and changes nothing."""
    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\n#[macro_export]\nmacro_rules! assert {}\n"
    )
    p = tmp_path / "prelude.rs"
    p.write_text("pub use win32macros_rust::{LOWORD};\n")
    assert pr.refresh_shared_macros(p, src)
    text = p.read_text()
    assert "pub use win32macros_rust::{LOWORD};" in text
    assert (
        "macro_rules! assert {\n    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };" in text
    )
    assert not pr.refresh_shared_macros(p, src)
    assert p.read_text() == text


def test_a_const_assert_names_core_under_the_forwarder(tmp_path):
    """The forwarder calls the CRT's `_assert`: E0015 in msi suminfo.rs's layout checks."""
    body = "fn f(p: *const u8) { assert!(!p.is_null()); }\n"
    (tmp_path / "m.rs").write_text(
        "// don't open a \"string\n"
        "const _: () = {\n    assert!(A == 1);\n    core::assert!(B == 2);\n};\n"
        "const T: [u8; 2] = { assert!(C == ';' as u8); [0; 2] };\n"
        "fn g() { const { assert!(D) }; assert!(x); }\n" + body
    )
    assert pr.qualify_crate_const_asserts(tmp_path) == []  # no forwarder, nothing to fix
    (tmp_path / "prelude.rs").write_text("macro_rules! assert {\n    () => {};\n}\n")
    assert pr.qualify_crate_const_asserts(tmp_path) == [tmp_path / "m.rs"]
    text = (tmp_path / "m.rs").read_text()
    for const in ("A == 1", "B == 2", "C == ';' as u8", "D"):
        assert f" core::assert!({const})" in text
    assert "}; assert!(x); }" in text and body in text
    assert pr.qualify_crate_const_asserts(tmp_path) == []


def test_a_sibling_definition_is_imported_and_promoted(tmp_path):
    mods = tmp_path / "setuplib"
    mods.mkdir()
    (mods / "infsupp.rs").write_text(
        'pub unsafe extern "C" fn INF_GetData() {}\nunsafe extern "C" fn Hidden() {}\n'
    )
    (mods / "a.rs").write_text('unsafe extern "C" {\n    fn INF_GetData();\n}\nfn Twin() {}\n')
    (mods / "b.rs").write_text("fn Twin() {}\n")
    found = pr.sibling_definitions({"INF_GetData", "Hidden", "Twin", "Nope"}, mods)
    assert found["INF_GetData"] == [
        ("infsupp", True)
    ]  # the extern decl in a.rs is not a definition
    assert found["Hidden"] == [("infsupp", False)]
    assert sorted(m for m, _ in found["Twin"]) == ["a", "b"]
    assert pr.promote_pub(mods / "infsupp.rs", "Hidden")
    assert 'pub unsafe extern "C" fn Hidden' in (mods / "infsupp.rs").read_text()
    p = tmp_path / "prelude.rs"
    p.write_text("// x\n")
    block = pr.render_siblings({"INF_GetData": "infsupp"}, "setuplib")
    assert pr.write_siblings(p, block) and not pr.write_siblings(p, block)
    assert pr.existing_siblings(p) == {"INF_GetData": "infsupp"}


def test_a_sibling_struct_is_found_for_a_hoisted_alias(tmp_path):
    # cmd: the prelude's LPDIRSWITCHFLAGS = *mut _DirSwitchesFlags, the struct in dir.rs.
    mods = tmp_path / "cmd"
    mods.mkdir()
    (mods / "dir.rs").write_text("#[repr(C)]\npub struct _DirSwitchesFlags {\n    pub b: i32,\n}\n")
    (mods / "vol.rs").write_text("#[repr(C)]\nstruct Private {\n    x: i32,\n}\n")
    found = pr.sibling_definitions({"_DirSwitchesFlags", "Private"}, mods)
    assert found == {"_DirSwitchesFlags": [("dir", True)], "Private": [("vol", False)]}
    assert pr.promote_pub(mods / "vol.rs", "Private")
    assert "pub struct Private" in (mods / "vol.rs").read_text()


def test_shared_constants_are_reexported_unless_the_prelude_defines_them(tmp_path):
    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\npub const INVALID_HANDLE_VALUE: HANDLE = 0;\n"
        "pub const UNICODE_NULL: WCHAR = 0;\n"
    )
    p = tmp_path / "prelude.rs"
    p.write_text("pub use win32macros_rust::{LOWORD};\npub const UNICODE_NULL: u16 = 0;\n")
    assert pr.refresh_shared_macros(p, src)
    assert "pub use win32macros_rust::{INVALID_HANDLE_VALUE, LOWORD};" in p.read_text()


def test_shared_crates_are_reexported_by_path_and_depended_on(tmp_path):
    ws = tmp_path
    (ws / "win32macros-rust" / "src").mkdir(parents=True)
    (ws / "win32macros-rust" / "src" / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\n"
    )
    (ws / "strsafe-rust" / "src").mkdir(parents=True)
    (ws / "strsafe-rust" / "src" / "lib.rs").write_text(
        '#[macro_export]\nmacro_rules! StringCchPrintfW {}\npub unsafe extern "system" fn StringCchCopyW() {}\n'
    )
    (ws / "strsafe-rust" / "src" / "ntstrsafe.rs").write_text(
        "pub unsafe fn RtlStringCchCopyW() {}\n#[macro_export]\nmacro_rules! RtlStringCchPrintfW {}\n"
    )
    crate = ws / "x-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[package]\nname = "x"\n\n[dependencies]\nfoo = "1"\n')
    (crate / "src" / "prelude.rs").write_text("pub use win32macros_rust::{LOWORD};\n")
    changed = pr.refresh_shared_crates(crate, ws)
    text = (crate / "src" / "prelude.rs").read_text()
    assert "pub use strsafe_rust::{RtlStringCchPrintfW, StringCchCopyW, StringCchPrintfW};" in text
    assert "pub use strsafe_rust::ntstrsafe::{RtlStringCchCopyW};" in text
    assert set(changed) == {"strsafe_rust", "strsafe_rust::ntstrsafe"}
    assert 'strsafe-rust = { path = "../strsafe-rust" }' in (crate / "Cargo.toml").read_text()
    assert pr.refresh_shared_crates(crate, ws) == []


def test_a_core_prelude_macro_is_forwarded_not_named(tmp_path):
    """d3d8's 11.23 resolve named win32macros' `assert` in the glob-imported prelude: E0659
    against core's `assert!` at every call. It must arrive as a textual forwarder, once."""
    ws = tmp_path
    (ws / "win32macros-rust" / "src").mkdir(parents=True)
    (ws / "win32macros-rust" / "src" / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\n#[macro_export]\nmacro_rules! assert {}\n"
    )
    crate = ws / "x-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[package]\nname = "x"\n\n[dependencies]\n')
    (crate / "src" / "prelude.rs").write_text("pub use win32macros_rust::{LOWORD};\n")
    pr.refresh_shared_crates(crate, ws)
    text = (crate / "src" / "prelude.rs").read_text()
    assert "pub use win32macros_rust::{LOWORD};" in text
    assert text.count("macro_rules! assert {") == 1
    assert "::win32macros_rust::assert!($($t)*)" in text
    assert pr.refresh_shared_crates(crate, ws) == []


def test_a_shared_const_fn_is_a_function_not_a_const_named_fn(tmp_path):
    # kmixer's `_byteswap_ulong` is `pub const fn`; the const pattern read it as a const `fn`.
    ws = tmp_path
    (ws / "win32macros-rust" / "src").mkdir(parents=True)
    (ws / "win32macros-rust" / "src" / "lib.rs").write_text(
        "pub const fn _byteswap_ulong(v: u32) -> u32 { v }\npub const UNICODE_NULL: u16 = 0;\n"
    )
    crate = ws / "x-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[package]\nname = "x"\n\n[dependencies]\n')
    (crate / "src" / "prelude.rs").write_text("pub use win32macros_rust::{UNICODE_NULL};\n")
    pr.refresh_shared_crates(crate, ws)
    text = (crate / "src" / "prelude.rs").read_text()
    assert "pub use win32macros_rust::{UNICODE_NULL, _byteswap_ulong};" in text


def test_winelist_is_taken_only_by_a_crate_that_calls_it(tmp_path):
    # wine/list.h's helpers are opt-in: every crate getting `list_*` and a winelist-rust
    # dependency would be noise, but a crate that calls one must import it, never copy it
    # (rpcss got cabinet-rust's #[no_mangle] copies as externs, which do not link).
    ws = tmp_path
    (ws / "winelist-rust" / "src").mkdir(parents=True)
    (ws / "winelist-rust" / "src" / "lib.rs").write_text(
        "pub struct list {}\npub unsafe fn list_init() {}\npub unsafe fn list_add_tail() {}\n"
    )
    for name, body in (
        ("quiet-rust", "fn f() {}\n"),
        ("walker-rust", "fn f() { list_init(h); }\n"),
    ):
        crate = ws / name
        (crate / "src").mkdir(parents=True)
        (crate / "Cargo.toml").write_text('[package]\nname = "x"\n\n[dependencies]\n')
        (crate / "src" / "prelude.rs").write_text("// prelude\n")
        (crate / "src" / "m.rs").write_text(body)
        pr.refresh_shared_crates(crate, ws)
    assert "winelist" not in (ws / "quiet-rust" / "src" / "prelude.rs").read_text()
    assert "winelist" not in (ws / "quiet-rust" / "Cargo.toml").read_text()
    walker = (ws / "walker-rust" / "src" / "prelude.rs").read_text()
    assert "pub use winelist_rust::{list_add_tail, list_init};" in walker
    assert "winelist-rust = " in (ws / "walker-rust" / "Cargo.toml").read_text()


def test_a_shared_name_the_prelude_already_imports_is_not_imported_again(tmp_path):
    ws = tmp_path
    (ws / "win32macros-rust" / "src").mkdir(parents=True)
    (ws / "win32macros-rust" / "src" / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! LOWORD {}\npub unsafe fn heap_alloc() {}\n"
    )
    crate = ws / "x-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[package]\nname = "x"\n\n[dependencies]\n')
    (crate / "src" / "prelude.rs").write_text("pub use crate::x::m::heap_alloc;\n")
    pr.refresh_shared_crates(crate, ws)
    assert "pub use win32macros_rust::{LOWORD};" in (crate / "src" / "prelude.rs").read_text()


def test_facts_block_round_trips_and_types_by_typedef(tmp_path):
    facts = {
        "STATUS_PARTITION_FAILURE": ("NTSTATUS", -1073741454, "fsutil.c"),
        "MAX_PATH": ("i32", 260, "x.c"),
        "ONE": ("u32", 1, "x.c"),
    }
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("use crate::types::*;\n")
    assert pr.write_facts(prelude, pr.render_facts(facts))
    text = prelude.read_text()
    assert "pub const STATUS_PARTITION_FAILURE: NTSTATUS = 0xC0000172_u32 as NTSTATUS;" in text
    assert pr.existing_facts(prelude) == facts
    assert not pr.write_facts(prelude, pr.render_facts(facts))
    known = {"NTSTATUS"}
    assert pr.fact_rust_type("NTSTATUS|long", -1, known) == "NTSTATUS"
    # Unknown typedef: its LLP64 canonical type -- C long is 32-bit on Windows.
    assert pr.fact_rust_type("ULONG|unsigned long", 1, set()) == "u32"
    assert pr.fact_rust_type("int", 1, set()) == "i32"
    # Kernel crates spell a bare non-negative `int` macro the way bindgen does.
    assert pr.fact_rust_type("int", 1, set(), bare_int_unsigned=True) == "u32"
    assert pr.fact_rust_type("int", -1, set(), bare_int_unsigned=True) == "i32"
    assert pr.looks_constant("STATUS_X") and not pr.looks_constant("Foo")


def test_local_types_block_round_trips(tmp_path):
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("use crate::types::*;\n")
    item = "#[repr(C)]\npub struct _T {\n    pub a: UCHAR,\n}"
    assert pr.write_local_types(prelude, {"_T": (item, "x.c"), "T": ("pub type T = _T;", "x.c")})
    assert pr.existing_local_types(prelude) == {"_T", "T"}
    assert not pr.write_local_types(
        prelude, {"_T": (item, "x.c"), "T": ("pub type T = _T;", "x.c")}
    )


def test_externs_block_groups_by_abi_and_keeps_aliases(tmp_path):
    sigs = {
        "VfatFormat": (
            "system",
            "fn VfatFormat(\n        A: ULONG,\n    ) -> BOOLEAN;",
            "fsutil.c",
        ),
        "iswspace": ("C", "fn iswspace(c: wint_t) -> c_int;", "arcname.c"),
        "InstallFat12BootCode": (
            "use",
            "pub use crate::m::fsutil::InstallFatBootCode as InstallFat12BootCode;",
            "fsutil.h",
        ),
    }
    text = pr.render_externs(sigs)
    assert 'extern "system" {\n    pub fn VfatFormat(\n        A: ULONG,\n    ) -> BOOLEAN;' in text
    assert 'extern "C" {\n    pub fn iswspace(c: wint_t) -> c_int; // arcname.c\n}' in text
    assert "pub use crate::m::fsutil::InstallFatBootCode as InstallFat12BootCode;" in text
    prelude = tmp_path / "prelude.rs"
    prelude.write_text("")
    assert pr.write_externs(prelude, text)
    assert pr.existing_externs(prelude) == {"VfatFormat", "iswspace", "InstallFat12BootCode"}


def test_unresolved_keeps_the_namespace(monkeypatch, tmp_path):
    import json as _json
    import subprocess as _sp

    msgs = [
        "cannot find type `FILE_SYSTEM` in this scope",
        "expected type, found constant `PFOO`",
        "cannot find value `STATUS_X` in this scope",
        "cannot find struct, variant or union type `_ROOT_KEY` in this scope",
        "expected function, found struct `wined3d_context_gl`",
    ]
    out = "\n".join(
        _json.dumps({"reason": "compiler-message", "message": {"message": m}}) for m in msgs
    )
    monkeypatch.setattr(
        _sp, "run", lambda *a, **k: _sp.CompletedProcess(a, 101, stdout=out, stderr="")
    )
    got = pr.unresolved("c", "t", tmp_path, tmp_path)
    assert got == {
        "FILE_SYSTEM": {"type"},
        "PFOO": {"type"},
        "STATUS_X": {"value"},
        "_ROOT_KEY": {"type"},
        "wined3d_context_gl": {"value"},
    }


def test_an_exported_rust_definition_gives_its_extern_declaration():
    from rustconv.prelude_resolve import exported_definitions

    src = (
        '#[no_mangle]\npub unsafe extern "system" fn GetListEntryData(mut Entry: PGENERIC_LIST_ENTRY)'
        " -> PVOID {\n    (*Entry).Data\n}\n"
        '#[no_mangle]\npub unsafe extern "C" fn Other(a: *mut u8) {}\n'
        "pub unsafe fn NotExported() {}\n"
    )
    got = exported_definitions(src, {"GetListEntryData", "Other", "NotExported"})
    assert got == [
        (
            "GetListEntryData",
            "pub fn GetListEntryData(Entry: PGENERIC_LIST_ENTRY) -> PVOID;",
            '"system"',
        ),
        ("Other", "pub fn Other(a: *mut u8);", '"C"'),
    ]


def test_a_zero_argument_function_is_not_a_placeholder():
    from rustconv.prelude_resolve import Item, consensus

    item = Item("fn", "fn CreatePartitionList() -> *mut PARTLIST;", "system", "x.rs")
    assert consensus("CreatePartitionList", [item])[0] is item
    stub = Item("fn", "fn NtClose(_: usize);", "system", "y.rs")
    assert consensus("NtClose", [stub])[0] is None


def test_char_pointee_split_is_not_consensus():
    # winhlp32 got ucrt-rust's `*const u8` strrchr by count; `i8` vs `u8` vs `c_char` differ
    # on some target, so the prototype route decides.
    u8s = [
        F("pub fn strrchr(s: *const u8, c: c_int) -> *mut u8;", '"C"', f"u{n}.rs") for n in range(3)
    ]
    i8s = [F("pub fn strrchr(s: *const i8, c: i32) -> *mut i8;", '"C"', "i.rs")]
    pick, why = consensus("strrchr", u8s + i8s)
    assert pick is None and why.startswith("signature disagreement")
    # The PSTR family is c_char, and agrees with an explicit c_char.
    a = F("pub fn strchr(s: PCSTR, c: i32) -> PSTR;", '"C"', "a.rs")
    b = F("pub fn strchr(s: *const c_char, c: c_int) -> *mut c_char;", '"C"', "b.rs")
    assert consensus("strchr", [a, b])[0] is not None
    # A BYTE* beside a char* in one agreed declaration is not a split.
    m = F("pub fn mix(b: *const u8, s: *const c_char);", '"C"', "m.rs")
    assert consensus("mix", [m, m])[0] is not None


def test_same_name_different_arity_is_not_consensus():
    # diskpart's command handler and setuplib's partlist function share a name and an ABI;
    # the shorter text used to win and usetup called setuplib's with diskpart's signature.
    a = F("pub fn SelectPartition(argc: INT, argv: *mut PWSTR) -> EXIT_CODE;", '"C"', "d.rs")
    b = F(
        "pub fn SelectPartition(List: PPARTLIST, DiskNumber: ULONG, PartitionNumber: ULONG,) "
        "-> PPARTENTRY;",
        '"C"',
        "s.rs",
    )
    pick, why = consensus("SelectPartition", [a, b])
    assert pick is None and why.startswith("signature disagreement")
    assert pr._arity('pub fn g(cb: Option<unsafe extern "C" fn(a: i32, b: i32)>, ...);') == 2


def test_a_per_arch_crt_time_function_is_never_copied_at_a_fixed_width():
    # msvcrt's `time` is _time32 on win32: finger's `-> i64` copy read EDX garbage on i386 in
    # syssetup and winmine, and was about to be copied into tftpd.
    assert {"time", "mktime", "localtime", "_utime"} <= pr.crt_time_remapped()
    bad = [F("pub fn time(t: *mut i64) -> i64;", '"C"', f"{c}.rs") for c in "abc"]
    pick, why = consensus("time", bad)
    assert pick is None and "per arch" in why
    good = F("pub fn time(t: *mut time_t) -> time_t;", '"C"', "d.rs")
    pick, _ = consensus("time", [*bad, good])
    assert pick is good
    # a name outside the family is untouched
    assert consensus("Sleep", [F("pub fn Sleep(ms: u32);", '"C"', "e.rs")])[0] is not None


def test_clang_param_count_reads_past_the_calling_convention():
    from rustconv.sdk_facts import param_count

    assert param_count("PPARTLIST (*)(void) __attribute__((stdcall))") == 0
    assert (
        param_count("BOOLEAN (*)(PPARTLIST, PPARTENTRY, PPARTENTRY *) __attribute__((stdcall))")
        == 3
    )
    assert param_count("void (*)(SHORT, SHORT, LPCSTR, ...)") == 4
    assert param_count("int (*)(int (*)(int, int), char)") == 2


def test_a_crate_local_path_is_not_copied_into_another_crate():
    """shell32's `IDC_WAIT: crate::island::LPCWSTR` named shell32's own module; copied into
    notepad it resolved to nothing."""
    assert pr._norm(
        "pub const IDC_WAIT: crate::island::LPCWSTR = 32514isize as crate::island::LPCWSTR;"
    ) == ("const IDC_WAIT: LPCWSTR = 32514isize as LPCWSTR;")


def test_bindgen_declarations_outvote_a_hand_written_extern():
    """One crate's `extern "C" { fn CloseHandle }` (a stdcall import) vetoed every module."""
    pick, why = consensus(
        "CloseHandle",
        [
            F("fn CloseHandle(hObject: HANDLE) -> BOOL;", '"C"', "x-rust/src/prelude.rs"),
            F("fn CloseHandle(arg1: HANDLE) -> BOOL;", '"system"', "w-sys/src/bindgen_i386.rs"),
            F("fn CloseHandle(arg1: HANDLE) -> BOOL;", '"C"', "y-rust/src/types_amd64.rs"),
        ],
    )
    assert pick is not None and pick.abi == '"system"', why
    # a 64-bit island's "C" is not evidence: it has no stdcall to write
    pick, why = consensus(
        "HeapFree",
        [
            F("fn HeapFree(a: HANDLE) -> BOOL;", '"system"', "x-rust/src/prelude.rs"),
            F("fn HeapFree(a: HANDLE) -> BOOL;", '"C"', "y-rust/src/types_amd64.rs"),
        ],
    )
    assert pick is not None and pick.abi == '"system"', why
    # without bindgen evidence the disagreement still refuses
    pick, why = consensus("F", [F("fn F();", '"C"', "a.rs"), F("fn F();", '"system"', "b.rs")])
    assert pick is None and "ABI disagreement" in why


def test_long_ptr_aliases_are_winapi_even_when_clang_saw_a_macro():
    block = pr.render_externs(
        {
            "GetWindowLongPtrW": (
                "C",
                "fn GetWindowLongPtrW(arg1: HWND, arg2: c_int) -> LONG_PTR;",
                "x",
            )
        }
    )
    assert 'extern "system" {' in block and 'extern "C"' not in block
    assert 'link_name = "GetWindowLongW"' in block


def test_sibling_definitions_finds_a_type_a_module_defines(tmp_path):
    """msctf: `LPFNCONSTRUCTOR` is a typedef in msctf.cpp's unit that cpp_classes.rs names."""
    from rustconv.prelude_resolve import sibling_definitions

    (tmp_path / "msctf_cpp_h.rs").write_text(
        'pub type LPFNCONSTRUCTOR = unsafe extern "C" fn() -> i32;\n'
        "pub struct ClassesTableEntry {\n    pub clsid: u32,\n}\n"
    )
    found = sibling_definitions({"LPFNCONSTRUCTOR", "ClassesTableEntry", "Nope"}, tmp_path)
    assert found == {
        "LPFNCONSTRUCTOR": [("msctf_cpp_h", True)],
        "ClassesTableEntry": [("msctf_cpp_h", True)],
    }


def test_an_extern_static_is_copied_from_the_island():
    """uuid's GUID_NULL: an island `static GUID_NULL: GUID;` beats a crate's const copy."""
    from rustconv.prelude_resolve import Item, consensus, render

    items = [
        Item("static", "static GUID_NULL: GUID;", '"C"', "audiosrv-rust/src/types_i386.rs"),
        Item("const", "const GUID_NULL: GUID = GUID { Data1: 0 };", None, "x-rust/src/lib.rs"),
    ]
    pick, why = consensus("GUID_NULL", items)
    assert pick is items[0], why
    assert 'extern "C" {\n    pub static GUID_NULL: GUID;' in render({"GUID_NULL": pick})


def test_iid_and_guid_spell_one_extern_static_type():
    """sendmail's IID_IDropTarget: shell32 declares it `: IID` in some files, `: GUID` in
    others -- guiddef.h's typedef, not a disagreement."""
    from rustconv.prelude_resolve import Item, consensus

    items = [
        Item("static", "static IID_IDropTarget: IID;", '"C"', "shell32-rust/src/a.rs"),
        Item("static", "static IID_IDropTarget: IID;", '"C"', "shell32-rust/src/b.rs"),
        Item("static", "static IID_IDropTarget: GUID;", '"C"', "ole32-rust/src/iids.rs"),
    ]
    pick, why = consensus("IID_IDropTarget", items)
    assert pick is not None, why
    items.append(Item("static", "static IID_IDropTarget: u32;", '"C"', "x-rust/src/c.rs"))
    assert consensus("IID_IDropTarget", items)[0] is None


def test_a_bare_long_ptr_with_only_64bit_link_names_gets_the_i386_alias():
    """mspaint's prelude copied `GetWindowLongPtr` with x86_64/aarch64 link_names only, and
    i386 linked the literal macro name: `undefined symbol: _GetWindowLongPtr@8`."""
    from rustconv.prelude_resolve import _x86_alias

    sig = (
        '#[cfg_attr(target_arch = "x86_64", link_name = "GetWindowLongPtrW")]\n'
        "fn GetWindowLongPtr(hwnd: HWND, index: INT) -> LONG_PTR;"
    )
    assert _x86_alias(sig) == '    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]\n'
    assert (
        _x86_alias("fn SetClassLongPtrA(h: HWND, i: INT, v: LONG_PTR) -> ULONG_PTR;").count(
            '"SetClassLongA"'
        )
        == 1
    )
    done = '#[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]\n' + sig
    assert _x86_alias(done) == ""


def test_a_kernel_sys_constant_is_wired_from_the_one_module_that_defines_it(tmp_path):
    """NTSTATUS values live in ntkrnl-sys's hand `base`/`constants`, which the island's `ddk`
    glob does not reach; globbing `base` instead made 215 names ambiguous."""
    from rustconv.prelude_resolve import substrate_constants

    src = tmp_path / "src"
    src.mkdir()
    (src / "lib.rs").write_text("pub mod base;\npub mod constants;\npub mod bindgen_amd64;\n")
    (src / "base.rs").write_text(
        "pub const STATUS_SUCCESS: NTSTATUS = 0;\npub const TWICE: u32 = 1;\n"
        "    pub const NESTED: u32 = 2;\n"
    )
    (src / "constants.rs").write_text(
        "pub const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000000D_u32 as i32;\n"
        "pub const TWICE: u32 = 1;\n"
    )
    (src / "bindgen_amd64.rs").write_text("pub const FROM_GLOB: u32 = 3;\n")
    found, why = substrate_constants(
        {"STATUS_SUCCESS", "STATUS_INVALID_PARAMETER", "TWICE", "NESTED", "FROM_GLOB"}, src
    )
    assert set(found["STATUS_SUCCESS"].values()) == {"base"}
    assert set(found["STATUS_INVALID_PARAMETER"].values()) == {"constants"}
    assert "TWICE" not in found and "base" in why["TWICE"] and "constants" in why["TWICE"]
    assert "NESTED" not in found  # not top level
    assert "FROM_GLOB" not in found  # the glob is the island's own


def test_an_integer_width_split_is_the_prototypes_to_settle():
    """fc got the vote's `towupper(c: c_int) -> c_int` for the CRT's `wint_t towupper(wint_t)`."""
    int_ = [F("pub fn towupper(c: c_int) -> c_int;", path=f"{c}.rs") for c in "abc"]
    wint = F("pub fn towupper(c: wint_t) -> wint_t;", path="d.rs")
    pick, why = consensus("towupper", [*int_, wint])
    assert pick is None and why == "signature disagreement (integer width)"
    # Same widths spelled differently are one signature; pointers never vote.
    same = [
        F("pub fn f(a: DWORD, p: *mut u16) -> BOOL;"),
        F("pub fn f(a: u32, p: *mut WCHAR) -> i32;", path="b.rs"),
    ]
    assert consensus("f", same)[0] is not None


def test_a_count_form_swprintf_binds_the_function_its_inline_calls():
    # msvcrt's exported `swprintf` is the legacy (buf, fmt, ...): a copied count-form
    # declaration read `n` as the format pointer and cscript crashed on a script error.
    from rustconv.prelude_resolve import _crt_inline_alias

    count = "fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int;"
    assert _crt_inline_alias(count) == '    #[link_name = "_snwprintf"]\n'
    vcount = "fn vswprintf(s: *mut u16, n: usize, fmt: *const u16, a: va_list) -> c_int;"
    assert _crt_inline_alias(vcount) == '    #[link_name = "_vsnwprintf"]\n'
    assert _crt_inline_alias("fn swprintf(buf: *mut u16, fmt: *const u16, ...) -> i32;") == ""
    assert _crt_inline_alias("fn vswprintf(b: *mut u16, f: *const u16, a: va_list) -> i32;") == ""
    assert _crt_inline_alias('#[link_name = "_snwprintf"]\n' + count) == ""
    assert _crt_inline_alias("fn sprintf(s: *mut i8, n: usize, f: *const i8, ...) -> c_int;") == ""


def test_a_kernel_crate_never_takes_the_console_crate(tmp_path):
    # storport-rust (on ntkrnl-sys) was handed all of conutils-h and the dependency.
    ws = tmp_path / "ws"
    (ws / "conutils-h" / "src").mkdir(parents=True)
    (ws / "conutils-h" / "src" / "lib.rs").write_text("pub unsafe fn ConPuts() {}\n")
    for name, dep in (("kern", "ntkrnl-sys"), ("user", "ntdll-sys")):
        crate = ws / name
        (crate / "src").mkdir(parents=True)
        (crate / "src" / "prelude.rs").write_text("// x\n")
        (crate / "Cargo.toml").write_text(f'[dependencies]\n{dep} = {{ path = "../{dep}" }}\n')
    pr.refresh_shared_crates(ws / "kern", ws)
    assert "conutils" not in (ws / "kern" / "src" / "prelude.rs").read_text()
    assert "conutils" not in (ws / "kern" / "Cargo.toml").read_text()
    pr.refresh_shared_crates(ws / "user", ws)
    assert "pub use conutils_h::{ConPuts};" in (ws / "user" / "src" / "prelude.rs").read_text()


def test_the_ddk_macros_go_to_a_kernel_crate_that_calls_them_and_nowhere_else(tmp_path):
    # ddk-macros-rust expands to ntkrnl-sys calls: a user-mode crate must never take it, and a
    # kernel crate takes it only when it calls one of its names (it is opt-in).
    ws = tmp_path / "ws"
    (ws / "ddk-macros-rust" / "src").mkdir(parents=True)
    (ws / "ddk-macros-rust" / "src" / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! NdisAcquireSpinLock { ($l:expr) => {} }\n"
    )
    for name, dep, body in (
        ("caller", "ntkrnl-sys", "fn f() { NdisAcquireSpinLock(l); }\n"),
        ("idle", "ntkrnl-sys", "fn f() {}\n"),
        ("user", "ntdll-sys", "fn f() { NdisAcquireSpinLock(l); }\n"),
    ):
        crate = ws / name
        (crate / "src").mkdir(parents=True)
        (crate / "src" / "prelude.rs").write_text("// x\n")
        (crate / "src" / "m.rs").write_text(body)
        (crate / "Cargo.toml").write_text(f'[dependencies]\n{dep} = {{ path = "../{dep}" }}\n')
    for name in ("caller", "idle", "user"):
        pr.refresh_shared_crates(ws / name, ws)
    assert "ddk_macros_rust::{NdisAcquireSpinLock}" in (ws / "caller/src/prelude.rs").read_text()
    assert "ddk_macros" not in (ws / "idle/src/prelude.rs").read_text()
    assert "ddk_macros" not in (ws / "user/src/prelude.rs").read_text()


def test_a_delay_imported_library_is_an_export_authority(tmp_path):
    # reactos.exe took setuplib with add_delay_importlibs, and resolve refused SelectPartition
    # & co. as "no import library this module links exports it". A fixture, not the real
    # tree: that CMakeLists became a cargo cell and no longer names its import libraries.
    import subprocess

    repo = tmp_path / "repo"
    (repo / "app").mkdir(parents=True)
    (repo / "lib").mkdir()
    (repo / "app" / "CMakeLists.txt").write_text(
        "add_executable(app app.c)\nset_module_type(app win32gui UNICODE)\n"
        "add_importlibs(app kernel32)\nadd_delay_importlibs(app setupx)\n"
    )
    (repo / "lib" / "kernel32.spec").write_text("@ stdcall Sleep(long)\n")
    (repo / "lib" / "setupx.spec").write_text("@ stdcall SelectPartition(ptr long)\n")
    subprocess.run(["git", "init", "-q", str(repo)], check=True)
    subprocess.run(["git", "-C", str(repo), "add", "-A"], check=True)
    names = pr.module_exports(repo / "app", repo)
    assert names is not None and {"Sleep", "SelectPartition"} <= names


def test_a_cargo_cells_delay_import_is_an_export_authority(tmp_path):
    # ...and the same once the module is a cargo cell: devenum's build.rs delay-imports
    # msvfw32, and resolve refused ICInfo/ICOpen/ICGetInfo/ICClose as "a header inline".
    repo = tmp_path / "repo"
    (repo / "app").mkdir(parents=True)
    (repo / "lib").mkdir()
    cell = repo / "sdk" / "lib" / "rust" / "app-cargo"
    cell.mkdir(parents=True)
    (repo / "app" / "CMakeLists.txt").write_text(
        "add_cargo_module(app app-cargo app.dll KIND win32dll)\n"
    )
    (cell / "build.rs").write_text(
        '.delay_import_lib("lib/msvfw32.spec", "msvfw32.dll", "msvfw32")\n'
        '.import_lib("lib/kernel32.spec", "kernel32.dll", "kernel32")\n'
    )
    (repo / "lib" / "kernel32.spec").write_text("@ stdcall Sleep(long)\n")
    (repo / "lib" / "msvfw32.spec").write_text("@ stdcall ICClose(long)\n")
    names = pr.module_exports(repo / "app", repo)
    assert names is not None and {"Sleep", "ICClose"} <= names


def test_a_consensus_copy_nothing_names_is_not_live(tmp_path):
    from rustconv.prelude_resolve import BEGIN, END, Item, live_copies

    src = tmp_path / "src"
    (src / "m").mkdir(parents=True)
    prelude = src / "prelude.rs"
    prelude.write_text(
        f"{BEGIN}\npub const HEIGHT: u32 = 1;\npub type PT = *mut T;\npub struct T;\n{END}\n"
    )
    (src / "m" / "a.rs").write_text("fn f(p: PT) {}\n")

    def item(text: str) -> Item:
        return Item(kind="const", text=text, abi=None, path="x")

    copied = {
        "HEIGHT": item("pub const HEIGHT: u32 = 1;"),
        "PT": item("pub type PT = *mut T;"),
        "T": item("pub struct T;"),
    }
    # PT is named by a body, T only through PT's own text; HEIGHT only by its own block line.
    assert live_copies(copied, src, prelude) == {"PT", "T"}


def test_a_copy_a_dependency_macro_expands_to_is_live(tmp_path):
    from rustconv.prelude_resolve import Item, live_copies

    dep = tmp_path / "macros" / "src"
    dep.mkdir(parents=True)
    (dep / "lib.rs").write_text(
        "macro_rules! WINE_FIXME { ($($t:tt)*) => {{ ros_dbg_log(0, $($t)*) }} }\n"
        "pub fn not_a_macro() { never_expanded(); }\n"
    )
    crate = tmp_path / "m-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[dependencies]\nmacros = { path = "../macros" }\n')
    prelude = crate / "src" / "prelude.rs"
    prelude.write_text("")
    copied = {
        n: Item(kind="fn", text=f"pub fn {n}();", abi="C", path="x")
        for n in ("ros_dbg_log", "never_expanded")
    }
    assert live_copies(copied, crate / "src", prelude) == {"ros_dbg_log"}


def test_an_incomplete_array_extern_is_found_in_the_island(tmp_path):
    # wined3d_private.h: `extern const struct wined3d_vec4 wined3d_srgb_const[];` -> `[T; 0]`.
    (tmp_path / "types_amd64.rs").write_text(
        'extern "C" {\n    pub static wined3d_srgb_const: [wined3d_vec4; 0usize];\n'
        "    pub static sized: [u32; 4usize];\n}\n"
    )
    assert pr.island_zero_length_statics(tmp_path) == {"wined3d_srgb_const"}


def test_a_grammar_the_module_compiles_counts_as_its_own_definitions(tmp_path):
    # msxml3: xslpattern.l defines XSLPattern_to_XPath; the flipped module still compiles it.
    (tmp_path / "xslpattern.l").write_text(
        "%{\nstatic int helper(void) { return 0; }\n%}\n%%\n%%\n"
        "xmlChar* XSLPattern_to_XPath(xmlXPathContextPtr, xmlChar const*);\n"
        "xmlChar* XSLPattern_to_XPath(xmlXPathContextPtr ctxt, xmlChar const* s)\n{\n}\n"
    )
    cmake = "FLEX_TARGET(xslpattern_scanner xslpattern.l ${CMAKE_CURRENT_BINARY_DIR}/x.yy.c)\n"
    assert pr._grammar_definitions(tmp_path, cmake) == {"XSLPattern_to_XPath"}


def test_math_h_float_inlines_render_as_wrappers_not_externs():
    """gdiplus: sinf/cosf/powf/fmodf/hypotf copied as externs from cnt-rust (which IMPLEMENTS
    them) linked on 64-bit and were undefined on i386, where msvcrt exports none of them and
    math.h makes each an inline over the double function."""
    copied = {
        "sinf": Item("fn", "fn sinf(x: f32) -> f32;", "C", "cnt-rust/src/cabi/math.rs"),
        "hypotf": Item("fn", "fn hypotf(x: f32, y: f32) -> f32;", "C", "x"),
        "sin": Item("fn", "fn sin(x: f64) -> f64;", "C", "calc-rust/src/prelude.rs"),
    }
    out = render(copied)
    # extern "C": the i686 cells build -sse,-sse2, where the Rust ABI refuses an f32.
    assert 'pub unsafe extern "C" fn sinf(x: f32) -> f32' in out
    assert "unsafe { sin(x as f64) as f32 }" in out
    assert "unsafe { _hypot(x as f64, y as f64) as f32 }" in out
    assert "pub fn sin(x: f64) -> f64;" in out
    assert "pub fn sinf(" not in out and "pub fn hypotf(" not in out


def test_rtl_byteswap_is_the_intrinsic_not_an_import():
    """dbghelp: RtlUlongByteSwap copied from the byteswap crate was undefined at link."""
    copied = {
        "RtlUlongByteSwap": Item(
            "fn", "fn RtlUlongByteSwap(source: u32) -> u32;", "C", "byteswap/src/lib.rs"
        )
    }
    out = render(copied)
    assert "pub fn RtlUlongByteSwap(source: u32) -> u32 {\n    source.swap_bytes()\n}" in out
    assert 'extern "C"' not in out


def test_a_kernel_driver_without_a_spec_exports_nothing(tmp_path):
    """cdrom-rust's own WDF_*_INIT bodies were copied into ucx01000 as imports (8 link errors)."""
    import subprocess

    from rustconv.prelude_resolve import crate_exports_nothing

    rust = tmp_path / "sdk" / "lib" / "rust"
    for name, spec in (("drv", ""), ("lib", "spec2def(lib.sys lib.spec)\n")):
        crate = rust / f"{name}-rust"
        (crate / "src").mkdir(parents=True)
        (crate / "Cargo.toml").write_text('[dependencies]\nntkrnl-sys = { path = "x" }\n')
        mod = tmp_path / "drivers" / name
        mod.mkdir(parents=True)
        (mod / "CMakeLists.txt").write_text(
            f"{spec}add_cargo_module({name} {name}-cargo {name}.sys\n    BODY_CRATE {name}-rust)\n"
        )
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tmp_path, check=True)
    assert crate_exports_nothing(rust / "drv-rust") is True
    assert crate_exports_nothing(rust / "lib-rust") is False


def test_a_cargo_cell_s_engine_libs_are_its_static_links_but_never_its_own_c(tmp_path):
    # fusion: CMake links only `oldnames`; the cell's build.rs links `engine:wine`, which
    # defines ros_dbg_log (every WINE_TRACE!'s callee).
    from rustconv.prelude_resolve import _cargo_cell_static_libs

    cell = tmp_path / "sdk" / "lib" / "rust" / "fusion-cargo"
    cell.mkdir(parents=True)
    (cell / "build.rs").write_text(
        '"x86" => &["engine:c:fusion_common", "engine:uuid", "engine:wine", "import:ntdll",'
        ' "engine:oldnames", "body"],\n'
    )
    cmake = "add_cargo_module(fusion fusion-cargo fusion.dll\n    KIND win32dll)\n"
    assert _cargo_cell_static_libs(cmake, tmp_path) == ["oldnames", "uuid", "wine"]
    assert _cargo_cell_static_libs("add_library(x STATIC a.c)\n", tmp_path) == []


def test_static_lib_symbols_read_the_cohab_rust_half_and_undecorate_i386(tmp_path):
    # qcap links strmbase, which is cohab-flipped: libstrmbase.a is only the stub, and the
    # API lives in libstrmbase_rust.a beside it. On i386 a stdcall export is `_Name@N`.
    nm = tmp_path / ".build-tools" / "llvm-mingw" / "bin" / "llvm-nm"
    nm.parent.mkdir(parents=True)
    nm.write_text(
        "#!/bin/sh\n"
        'for a in "$@"; do case "$a" in\n'
        '  *libstrmbase.a) echo "00000000 T _rust_cohab_stub" ;;\n'
        '  *libstrmbase_rust.a) echo "00000000 T _CopyMediaType@8"; '
        'echo "00000000 T _strmbase_filter_init"; echo "00000000 T @FastOne@4" ;;\n'
        "esac; done\n"
    )
    nm.chmod(0o755)
    lib = tmp_path / "build-i386" / "sdk" / "lib" / "strmbase"
    lib.mkdir(parents=True)
    (lib / "libstrmbase.a").write_bytes(b"")
    (lib / "libstrmbase_rust.a").write_bytes(b"")
    got = pr._static_lib_symbols("target_link_libraries(x PRIVATE strmbase)", tmp_path, "i386")
    assert {"CopyMediaType", "strmbase_filter_init", "FastOne", "rust_cohab_stub"} <= got


def test_a_bit31_status_clang_read_unsigned_still_renders_as_ntstatus():
    # wine-11.23 d3dwine: `NTSTATUS = 0xC000000D` is out of range for i32 (deny lint).
    from rustconv.prelude_resolve import render_facts

    block = render_facts(
        {
            "STATUS_INVALID_PARAMETER": ("NTSTATUS", 0xC000000D, "directx.c"),
            "E_FAIL": ("HRESULT", -2147467259, "x.c"),
            "SMALL": ("i32", 16, "x.c"),
        }
    )
    assert "STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000000D_u32 as NTSTATUS;" in block
    assert "E_FAIL: HRESULT = 0x80004005_u32 as HRESULT;" in block
    assert "SMALL: i32 = 0x10;" in block


def test_shared_provides_counts_a_submodule_only_for_its_exported_macros(tmp_path):
    """win32macros' `pub mod c_arith;` holds `pub fn c_neg`: reachable as
    `win32macros_rust::c_arith::c_neg`, not from the root. Re-exporting it from the root
    broke every crate `port resolve` touched (E0432); a glob re-export and an exported
    macro DO reach the root."""
    src = tmp_path / "win32macros-rust" / "src"
    src.mkdir(parents=True)
    (src / "lib.rs").write_text(
        "pub mod c_arith;\nmod crt_math;\npub use crt_math::*;\npub fn debugstr_w() {}\n"
    )
    (src / "c_arith.rs").write_text(
        "pub fn c_neg() {}\n#[macro_export]\nmacro_rules! C_SHOUT { () => {} }\n"
    )
    (src / "crt_math.rs").write_text("pub fn ceilf() {}\n")
    names = pr.shared_provides(tmp_path)[("win32macros_rust", "")]
    assert {"debugstr_w", "ceilf", "C_SHOUT"} <= names
    assert "c_neg" not in names


def test_oldnames_aliases_count_as_linked(tmp_path):
    """oldnames is a dlltool import lib built from a .def (no lib<name>.a, no .spec).
    Missing it, `port resolve` dropped msi's wcsdup/wcsupr externs as unlinkable."""
    d = tmp_path / "sdk" / "lib" / "crt"
    d.mkdir(parents=True)
    (d / "moldname-msvcrt.def").write_text(
        "LIBRARY msvcrt.dll\n\nEXPORTS\nwcsdup==_wcsdup\ndaylight==_daylight DATA\n; c\n"
    )
    syms = pr._static_lib_symbols(
        "target_link_libraries(msi_shims PRIVATE uuid oldnames)", tmp_path, "amd64"
    )
    assert {"wcsdup", "daylight"} <= syms
