import json
from pathlib import Path

import pytest

from rustconv import c2rust_anchor as anchor


def test_foreign_declaration_cannot_steal_next_anchor():
    text = 'extern "C" {\n fn Missing();\n}\npub unsafe fn Kept() { let s = "}"; }'
    assert set(anchor._parse_functions(text)) == {"Kept"}


def test_requested_arch_does_not_fall_back_to_another_build(tmp_path, monkeypatch):
    monkeypatch.setattr(anchor, "REACTOS_ROOT", tmp_path)
    source = tmp_path / "pilot.c"
    source.write_text("void Kept(void) {}")
    other = tmp_path / "build-amd64"
    other.mkdir()
    (other / "compile_commands.json").write_text(json.dumps([{"file": str(source)}]))
    assert anchor._find_db_entry(source, "i386") is None
    assert anchor._find_db_entry(source, "amd64") is not None


def test_strict_rejects_empty_extracted_map(monkeypatch):
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub static X: i32 = 0;")
    with pytest.raises(anchor.C2RustError, match="no extracted function"):
        anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Expected"})


def test_a_data_only_tu_needs_no_function_anchors(monkeypatch):
    # setuplib fileqsup.c: one file-scope global, no functions -- only a preamble to translate
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub static X: i32 = 0;")
    assert anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names=set()) == {}


def _elsewhere(found, failures):
    def fake(c_file, names, timeout):
        anchor._ANCHOR_FAILURES[c_file] = failures
        return dict(found), names - set(found)

    return fake


def test_strict_rejects_partial_map(monkeypatch):
    # Another arch could not settle the name (its c2rust and preprocessor both failed).
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub unsafe fn Kept() {}")
    monkeypatch.setattr(anchor, "_anchor_elsewhere", _elsewhere({}, ["build-i386: panic"]))
    with pytest.raises(anchor.C2RustError, match="Lost") as e:
        anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Kept", "Lost"})
    assert not isinstance(e.value, anchor.CompiledOut)


def test_a_body_only_another_arch_compiles_is_anchored_from_it(monkeypatch):
    # setuplib IsAcpiComputer: called only under `#ifndef _M_AMD64`
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub unsafe fn Kept() {}")
    monkeypatch.setattr(anchor, "_anchor_elsewhere", _elsewhere({"Acpi": "{ x }"}, []))
    got = anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Kept", "Acpi"})
    assert got["Acpi"] == "{ x }"


def test_a_body_no_arch_compiles_is_reported_compiled_out(monkeypatch):
    # partlist.c DumpPartitionTable under `#ifdef DUMP_PARTITION_TABLE`, defined nowhere
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub unsafe fn Kept() {}")
    monkeypatch.setattr(anchor, "_anchor_elsewhere", _elsewhere({}, []))
    with pytest.raises(anchor.CompiledOut) as e:
        anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Kept", "Dump"})
    assert e.value.names == {"Dump"}


def test_a_body_c2rust_refused_is_a_hard_error_not_compiled_out(monkeypatch):
    # ftp main.c `help`: c2rust logs "Failed to translate help: name not declared: 'cmdtab'"
    # and omits it, which looked exactly like a compiled-out function.
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub unsafe fn Kept() {}")
    monkeypatch.setattr(anchor, "_anchor_elsewhere", _elsewhere({}, []))
    monkeypatch.setitem(
        anchor._C2RUST_REFUSED, Path("pilot.c"), {"help": "name not declared: 'cmdtab'"}
    )
    with pytest.raises(anchor.C2RustError) as e:
        anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Kept", "help"})
    assert not isinstance(e.value, anchor.CompiledOut)
    assert "help (name not declared: 'cmdtab')" in str(e.value)


def test_the_refusal_line_is_read_from_c2rust_stderr():
    line = "\x1b[31merror:\x1b[0m Failed to translate help: name not declared: 'cmdtab'\n"
    assert anchor._REFUSED_RE.findall(line) == [("help", "name not declared: 'cmdtab'")]


def test_attached_isystem_is_kept():
    # the arm64 db spells `-isystem/…/crt` under -nostdinc
    flags = anchor._extract_clang_flags(
        {"arguments": ["cc", "-nostdinc", "-isystem/inc/crt", "-c", "x.c"]}
    )
    assert "-isystem/inc/crt" in flags


def test_complete_map_is_accepted(monkeypatch):
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: "pub unsafe fn Kept() {}")
    assert set(anchor.build_anchor_map(Path("pilot.c"), strict=True, required_names={"Kept"})) == {
        "Kept"
    }


def test_anchor_flags_preserve_preprocessor_order_and_quoted_paths():
    entry = {
        "arguments": [
            "clang",
            "-D",
            "WIN32",
            "-UWIN32",
            "-I",
            "/source with spaces",
            "-idirafter",
            "/late headers",
            "--target=x86_64-w64-mingw32",
            "-fshort-wchar",
            "-o",
            "out.obj",
            "-c",
            "file.c",
        ]
    }
    assert anchor._extract_clang_flags(entry) == entry["arguments"][1:-4]


def test_nested_sal_does_not_erase_cdfs_functions():
    from rustconv.function_coverage import require_c_plan
    from rustconv.scanner import _strip_sal, scan_file

    source = Path(__file__).resolve().parents[3] / "drivers/filesystems/cdfs/filobsup.c"
    scan = scan_file(source)
    names = {f.name for f in scan.functions}
    assert {"CdSetFileObject", "CdDecodeFileObject", "CdFastDecodeFileObject"} <= names
    require_c_plan(source.read_text(), names)
    diagnostic = 'void f() { log("IN _When_(x, (y))"); }'
    assert _strip_sal(diagnostic) == diagnostic


def test_compiler_panic_reason_keeps_payload_not_just_source_location():
    message = "thread 'main' panicked at convert_type.rs:518:25:\nunsupported calling convention\nnote: trace"
    assert "unsupported calling convention" in anchor._c2rust_reason(message, "")


# --- calling-convention guard ------------------------------------------------
# c2rust 0.22.1 panics in convert_type.rs whenever a pointer is formed to a function
# type carrying a calling-convention attribute. We erase __thiscall to get past it,
# but ONLY on 64-bit targets, where the compiler ignores the keyword anyway. Erasing
# it on i386 would silently change the ABI the anchor teaches.


@pytest.mark.parametrize(
    "flags",
    [
        ["--target=i686-w64-mingw32"],
        ["--target=i386-w64-mingw32"],
        ["--target", "i686-pc-windows-gnu"],
        ["-DFOO", "--target=i586-w64-mingw32", "-I/x"],
    ],
)
def test_targets_i386_true(flags):
    assert anchor._targets_i386(flags)


@pytest.mark.parametrize(
    "flags",
    [
        ["--target=x86_64-w64-mingw32"],
        ["--target=aarch64-w64-mingw32"],
        ["--target", "x86_64-pc-windows-gnu"],
        [],
        ["-DTARGET=i686-w64-mingw32"],  # a -D that merely MENTIONS i686 is not a target
    ],
)
def test_targets_i386_false(flags):
    assert not anchor._targets_i386(flags)


def test_db_entry_order_puts_the_pinned_arch_first(tmp_path, monkeypatch):
    """The fallback exists because a c2rust failure can belong to the ARCH, not the
    file — but the arch the caller asked for must still be tried first."""
    src = tmp_path / "x.c"
    src.write_text("int x;\n")
    for bd in ("build-amd64", "build-arm64", "build-i386"):
        d = tmp_path / bd
        d.mkdir()
        (d / "compile_commands.json").write_text(
            json.dumps([{"file": str(src), "command": "clang -c x.c", "directory": str(d)}])
        )
    monkeypatch.setattr(anchor, "REACTOS_ROOT", tmp_path)
    names = [bd.name for _, bd in anchor._find_db_entries(src, "i386")]
    assert names == ["build-i386", "build-amd64", "build-arm64"]
    assert [bd.name for _, bd in anchor._find_db_entries(src, None)] == [
        "build-amd64",
        "build-arm64",
        "build-i386",
    ]


def test_pseh_variants_are_tried_labelled_first():
    """Order matters: the labelled override is the only one that keeps _SEH2_LEAVE's
    goto target, and it only COMPILES when it is also correct (a second try block in
    the same function is a duplicate label), so trying it first can never anchor a
    file against control flow the C does not have."""
    labelled, labelfree = anchor._PSEH_VARIANTS
    assert any("__seh2_scope_end__:;" in d for d in labelled)
    assert not any("__seh2_scope_end__" in d for d in labelfree)
    for variant in anchor._PSEH_VARIANTS:
        names = {d.split("=", 1)[0] for d in variant}
        assert names == {"-D_SEH2_TRY", "-D_SEH2_FINALLY", "-D_SEH2_EXCEPT(...)", "-D_SEH2_END"}
        # _SEH2_LEAVE is deliberately NOT overridden — it must fail loudly, never quietly.
        assert not any(d.startswith("-D_SEH2_LEAVE") for d in variant)


def test_wide_temporaries_in_a_static_are_hoisted_to_named_statics():
    # setuplib mui.c: `{ L"Arial,186" }` in a file-scope table
    pre = (
        "pub static mut T: [S; 1] = unsafe { [S { F: ::core::mem::transmute::<\n"
        "    [u8; 6],\n    [::core::ffi::c_ushort; 3],\n"
        '>(*b"A\\0,\\0\\0\\0")\n    .as_ptr() as PCWSTR }] };'
    )
    out = anchor.hoist_wide_temporaries(pre)
    assert "transmute" not in out and ".as_ptr() as PCWSTR" in out
    name = out.split("pub static ")[1].split(":")[0]
    assert name.startswith("RUSTCONV_C2R_WSTR_")
    assert "[0x0041u16, 0x002C, 0x0000]" in out
    assert anchor.hoist_wide_temporaries(pre + "\n" + pre).count("pub static RUSTCONV") == 1


def test_type_items_reads_structs_and_aliases_from_c2rust_text():
    text = (
        "pub type UCHAR = ::core::ffi::c_uchar;\n"
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _MBR_PARTITION_TYPE {\n"
        "    pub Type: UCHAR,\n    pub Description: PCSTR,\n}\n"
        "pub type MBR_PARTITION_TYPE = _MBR_PARTITION_TYPE;\n"
    )
    items = anchor._type_items(text)
    assert items["MBR_PARTITION_TYPE"] == "pub type MBR_PARTITION_TYPE = _MBR_PARTITION_TYPE;"
    assert items["_MBR_PARTITION_TYPE"].startswith("#[derive(Copy, Clone)]\n#[repr(C)]\npub struct")
    assert items["_MBR_PARTITION_TYPE"].endswith("pub Description: PCSTR,\n}")


_C2R_INIT = """static mut Name: UNICODE_STRING = _UNICODE_STRING {
    Length: 0,
    MaximumLength: 0,
    Buffer: ::core::ptr::null_mut::<WCHAR>(),
};
unsafe extern "C" fn run_static_initializers() {
    Name = _UNICODE_STRING {
        Length: 2 as USHORT,
        MaximumLength: 4 as USHORT,
        Buffer: &raw const ::core::mem::transmute::<[u8; 4], [::core::ffi::c_ushort; 2]>(
            *b"A\\0\\0\\0",
        ) as *const ::core::ffi::c_ushort as PWSTR,
    };
}
#[used]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
"""


def test_startup_initialisers_fold_into_their_statics():
    # setuplib's `static UNICODE_STRING X = RTL_CONSTANT_STRING(L"...")` shipped EMPTY: the
    # zero-filled static was kept and c2rust's constructor that filled it was dropped.
    blocks = [_C2R_INIT.split("unsafe extern")[0].strip(), "static INIT_ARRAY: [x; 1] = [y];"]
    out = anchor.fold_static_initializers(_C2R_INIT, blocks)
    assert len(out) == 1 and "Length: 2 as USHORT" in out[0] and "null_mut" not in out[0]
    hoisted = anchor.hoist_wide_temporaries(out[0])
    assert "Buffer: RUSTCONV_C2R_WSTR_" in hoisted and ".as_ptr() as PWSTR" in hoisted
    assert ": [u16; 2] = [0x0041u16, 0x0000];" in hoisted


def test_a_startup_store_with_no_static_spelling_is_refused():
    text = _C2R_INIT.replace(
        "    Name = _UNICODE_STRING {", "    Name.Length = 2;\n    Name = _UNICODE_STRING {"
    )
    blocks = [_C2R_INIT.split("unsafe extern")[0].strip()]
    with pytest.raises(anchor.C2RustError, match="hand-port"):
        anchor.fold_static_initializers(text, blocks)


def test_an_extern_linkage_global_keeps_no_mangle(monkeypatch):
    # setuplib: SpInfExports / SpFileExports / ProcessHeap lost `#[no_mangle]` and the DLL
    # failed to link against main.c and the island's extern declarations.
    text = (
        "fn helper() {}\n#[no_mangle]\npub static mut SpInfExports: SPINF_EXPORTS = _SPINF_EXPORTS {\n"
        "    SpInfCloseInfFile: None,\n};\nstatic mut Local: u32 = 0;\n"
    )
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **k: text)
    out = anchor.build_preamble(Path("x.c"), verbose=False)
    assert "#[no_mangle]\npub static mut SpInfExports" in out
    assert "#[no_mangle]\nstatic mut Local" not in out


def test_a_second_definition_is_anchored_through_its_export_name(monkeypatch):
    # imagelist.c: internal bodies under the public spelling, then `#undef` and the real
    # export -- which c2rust names `ImageList_Add_0` and keeps as `#[export_name]`.
    text = (
        'pub unsafe extern "C" fn Internal_Add() { internal(); }\n'
        '#[export_name = "ImageList_Add"]\n'
        'pub unsafe extern "C" fn ImageList_Add_0() { wrapper(); }\n'
    )
    monkeypatch.setattr(anchor, "_transpile_text", lambda *a, **kw: text)
    got = anchor.build_anchor_map(
        Path("pilot.c"), strict=True, required_names={"Internal_Add", "ImageList_Add"}
    )
    assert "wrapper" in got["ImageList_Add"] and "internal" in got["Internal_Add"]


@pytest.mark.parametrize(
    ("target", "erased"),
    [
        ("x86_64-pc-windows-gnu", True),
        ("aarch64-pc-windows-gnu", True),
        ("i686-pc-windows-gnu", False),
    ],
)
def test_calling_conventions_erased_only_off_i386(monkeypatch, target, erased):
    # eventcreate.c: a pointer to a `__cdecl` function panics c2rust on every db; on a
    # 64-bit target the keyword is a no-op, on i386 it is real ABI.
    seen = []
    monkeypatch.setattr(anchor, "_extract_clang_flags", lambda entry: [f"--target={target}"])
    monkeypatch.setattr(
        anchor, "_transpile_attempt", lambda c, b, flags, extra, *a: seen.append(extra)
    )
    anchor._transpile_one(Path("x.c"), {}, Path("b"), 1, [], False)
    assert all(("-D__cdecl=" in extra) is erased for extra in seen)
    assert all(("-D__thiscall=" in extra) is erased for extra in seen)


def test_an_exported_global_folds_through_its_no_mangle():
    # ftp's cmdtab.c: `int NCMDS = sizeof(cmdtab)/sizeof(cmdtab[0]) - 1;` is a global, so
    # c2rust writes `#[no_mangle]` above the static it then fills at startup.
    text = (
        "#[no_mangle]\npub static mut NCMDS: ::core::ffi::c_int = 0;\n"
        'unsafe extern "C" fn run_static_initializers() {\n'
        "    NCMDS = (::core::mem::size_of::<[cmd; 73]>() as usize)\n"
        "        .wrapping_div(::core::mem::size_of::<cmd>() as usize)\n"
        "        .wrapping_sub(1 as usize) as ::core::ffi::c_int;\n}\n"
    )
    blocks = ["#[no_mangle]\npub static mut NCMDS: ::core::ffi::c_int = 0;"]
    out = anchor.fold_static_initializers(text, blocks)
    assert out[0].startswith("#[no_mangle]\npub static mut NCMDS")
    assert "wrapping_div" in out[0] and "= 0;" not in out[0]


def test_a_known_c2rust_panic_names_its_c_cause():
    """The prototype-arity assertion names a line of c2rust; the hint names the C to fix."""
    panic = (
        "build-amd64: exit 101: thread 'main' panicked at .../translator/mod.rs:3338:17: "
        "assertion failed: arg_tys.len() == exprs.len()"
    )
    assert "unprototyped K&R declaration" in anchor.known_panic_causes([panic])
    assert anchor.known_panic_causes(["build-amd64: exit 1: some other failure"]) == ""


_C2R_BITFIELD = """pub const CHANNEL_SOURCE_X: fixup_channel_source = 2;
pub const CHANNEL_SOURCE_W: fixup_channel_source = 5;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C, packed(2))]
pub struct color_fixup_desc {
    #[bitfield(name = "x_sign_fixup", ty = "::core::ffi::c_ushort", bits = "0..=0")]
    #[bitfield(name = "x_source", ty = "::core::ffi::c_ushort", bits = "1..=3")]
    #[bitfield(name = "w_source", ty = "::core::ffi::c_ushort", bits = "13..=15")]
    pub x_sign_fixup_x_source_w_source:
        [u8; 2],
}
static mut COLOR_FIXUP_IDENTITY: color_fixup_desc = color_fixup_desc {
    x_sign_fixup_x_source_w_source: [0; 2],
};
unsafe extern "C" fn run_static_initializers() {
    COLOR_FIXUP_IDENTITY = {
        let mut init = color_fixup_desc {
            x_sign_fixup_x_source_w_source: [0; 2],
        };
        init.set_x_sign_fixup(0 as ::core::ffi::c_ushort);
        init.set_x_source(CHANNEL_SOURCE_X as ::core::ffi::c_int as ::core::ffi::c_ushort);
        init.set_w_source(CHANNEL_SOURCE_W as ::core::ffi::c_int as ::core::ffi::c_ushort);
        init
    };
}
"""


def test_a_bitfield_static_is_packed_at_transpile_time():
    # wined3d_private.h's COLOR_FIXUP_IDENTITY: c2rust_bitfields setters are not const, so c2rust
    # fills the static at startup. x_source=2 at bits 1..=3, w_source=5 at 13..=15 -> 0xA004.
    blocks = [_C2R_BITFIELD.split("unsafe extern")[0].split("}\n", 1)[1].strip()]
    out = anchor.fold_static_initializers(_C2R_BITFIELD, blocks)
    assert out == [
        "static mut COLOR_FIXUP_IDENTITY: color_fixup_desc = unsafe { ::core::mem::transmute::"
        "<[u8; 2], color_fixup_desc>([0x04, 0xa0]) };"
    ]


def test_a_bitfield_setter_with_a_runtime_value_is_refused():
    text = _C2R_BITFIELD.replace("init.set_x_sign_fixup(0 as", "init.set_x_sign_fixup(f() as")
    blocks = [text.split("unsafe extern")[0].split("}\n", 1)[1].strip()]
    with pytest.raises(anchor.C2RustError, match="not a setter with a constant"):
        anchor.fold_static_initializers(text, blocks)


def test_a_header_static_this_tu_does_not_keep_needs_no_initialiser():
    # 25 of wined3d's 29 TUs include the header but never name COLOR_FIXUP_IDENTITY, so the
    # preamble keeps no block for it; its startup assignment is not this TU's to fold.
    assert anchor.fold_static_initializers(_C2R_BITFIELD, ["static mut Other: u32 = 0;"]) == [
        "static mut Other: u32 = 0;"
    ]


def test_a_copied_bitfield_struct_gets_its_accessors_written_out():
    # wined3d stateblock.c's wined3d_saved_states: nothing in the tree depends on
    # c2rust-bitfields, so its `BitfieldStruct` derive did not resolve.
    item = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct s {\n"
        '    #[bitfield(name = "textures", ty = "uint32_t", bits = "0..=19")]\n'
        '    #[bitfield(name = "neg", ty = "int32_t", bits = "20..=22")]\n'
        "    pub textures_neg:\n        [u8; 3],\n"
        "    #[bitfield(padding)]\n    pub c2rust_padding: [u8; 1],\n}"
    )
    out = anchor.plain_bitfields(item)
    assert "BitfieldStruct" not in out and "#[bitfield" not in out
    assert "#[derive(Copy, Clone)]" in out and "pub textures_neg:" in out
    assert "pub fn textures(&self) -> uint32_t" in out and "pub fn set_neg(&mut self" in out
    assert "!0u64 << 3" in out  # the signed member sign-extends from its 3 bits
    with pytest.raises(anchor.C2RustError, match="signedness unknown"):
        anchor.plain_bitfields(item.replace('ty = "int32_t"', 'ty = "MYSTERY"'))


def test_preamble_drops_a_hoisted_function_local_static(tmp_path, monkeypatch):
    """quartz's DllRegisterServer: c2rust hoists a local static whose initialiser takes the
    address of another LOCAL static, and fills it at startup from names only the function
    sees. The function's own translation carries the static; the preamble must not."""
    c = tmp_path / "main.c"
    c.write_text(
        "static const int file_table[] = {1};\n"
        "int reg(void)\n{\n"
        "    static const int inputs[] = {1}; /* { */\n"
        '    static const int *const pins[] = {inputs}; const char *s = "{";\n'
        "    return 0;\n}\n"
    )
    monkeypatch.setattr(
        anchor,
        "_transpile_text",
        lambda *a, **kw: "static mut pins: [*const i32; 1] = [0 as *const i32];\n"
        "static mut file_table: [i32; 1] = [1];\n",
    )
    out = anchor.build_preamble(c, verbose=False)
    assert "file_table" in out
    assert "pins" not in out
