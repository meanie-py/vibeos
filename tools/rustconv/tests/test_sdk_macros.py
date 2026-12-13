"""sdk_macros: SDK header macros lowered from the preprocessor's own expansion."""

import re

import pytest

from rustconv import sdk_macros
from rustconv.sdk_macros import LowerError, lower_expansion, macro_params, render_macro


def low(text: str) -> str:
    return lower_expansion(text, set())


def test_makewparam_keeps_cs_integer_promotion():
    """MAKELONG ORs a WORD with a DWORD: the WORD promotes, so both sides are DWORD."""
    out = low(
        "((WPARAM)(DWORD)((LONG)(((WORD)(((DWORD_PTR)(__rcv_p0__)) & 0xffff)) | "
        "((DWORD)((WORD)(((DWORD_PTR)(__rcv_p1__)) & 0xffff))) << 16)))"
    )
    assert "as WORD)) as DWORD) |" in out
    assert out.endswith("as WPARAM)")


def test_a_narrow_left_shift_operand_is_promoted():
    """`(WORD)x << 16` is an int shift in C; a u16 shift in Rust would drop every bit."""
    assert low("((WORD)(__rcv_p0__)) << 16") == "((((($p0) as WORD)) as c_int) << 16)"


def test_an_untyped_shift_under_an_integer_cast_computes_in_the_casts_type():
    """d3d9types.h's D3DCOLOR_XRGB: C promotes each BYTE channel to int before `<< 24`; bare,
    Rust shifted the caller's u8 and the release build failed on arithmetic_overflow."""
    out = low(
        "((D3DCOLOR)((((0xff)&0xff)<<24)|(((__rcv_p0__)&0xff)<<16)|"
        "(((__rcv_p1__)&0xff)<<8)|((__rcv_p2__)&0xff)))"
    )
    assert out == (
        "(((((((((0xff & 0xff)) as D3DCOLOR) << 24) | (((($p0) as D3DCOLOR) & 0xff) << 16)) | "
        "(((($p1) as D3DCOLOR) & 0xff) << 8)) | ((($p2) as D3DCOLOR) & 0xff))) as D3DCOLOR)"
    )


def test_the_arithmetic_context_stops_at_a_call_or_comparison():
    """Only the arithmetic chain under the cast takes its type: a call argument and a
    comparison operand keep their own."""
    out = low("((DWORD)(f(__rcv_p0__ << 2) | ((__rcv_p1__ << 1) == 4)))")
    assert "f(((($p0 << 2)) as _))" in out
    assert "(($p1 << 1) == 4) as c_int" in out


def test_uncast_call_arguments_get_cs_implicit_conversion():
    out = low("SendMessageW(__rcv_p0__,(1024 +112),__rcv_p1__,0)")
    assert out == "SendMessageW((($p0) as _), (((1024 + 112)) as _), (($p1) as _), ((0) as _))"


def test_a_pointer_cast_under_an_integer_cast_is_dropped():
    out = low("(LPARAM)(const LVCOLUMNW *)(__rcv_p0__)")
    assert out == "(($p0) as LPARAM)"


def test_null_and_void():
    assert low("(HTREEITEM)((void *)0)") == "((core::ptr::null_mut::<c_void>()) as HTREEITEM)"
    assert low("((void)f(__rcv_p0__))") == "{ let _ = f((($p0) as _)); }"


def test_logical_operators_yield_a_c_int():
    out = low("((__rcv_p0__)->SystemS1 || (__rcv_p0__)->SystemS2)")
    assert out == (
        "((((((*$p0).SystemS1) as isize) != 0) || ((((*$p0).SystemS2) as isize) != 0)) as c_int)"
    )


@pytest.mark.parametrize(
    "text",
    [
        "L__rcv_p0__",  # TEXT's token pasting
        'f(L"x")',  # string literal
    ],
)
def test_out_of_grammar_is_refused(text):
    with pytest.raises(LowerError):
        low(text)


def test_an_object_like_alias_takes_its_targets_parameters():
    dump = (
        "#define MAKEINTRESOURCEW(i) ((LPWSTR)((ULONG_PTR)((WORD)(i))))\n"
        "#define MAKEINTRESOURCE MAKEINTRESOURCEW\n"
    )
    assert macro_params(dump)["MAKEINTRESOURCE"] == ["i"]


def test_render_accepts_a_trailing_comma():
    assert (
        render_macro("F", 1, "$p0")
        == "#[macro_export] macro_rules! F { ($p0:expr $(,)?) => { $p0 }; }"
    )


def test_text_call_sites_widen_with_a_nul():
    from rustconv.sdk_macros import widen_call_sites

    out, n = widen_call_sites("f(TEXT(\"ab\"), _T('0'))", {"TEXT", "_T"})
    assert n == 2
    assert out.startswith("f((&[0x0061, 0x0062, 0x0000u16]).as_ptr()")
    assert out.endswith("('0' as u16))")


def test_array_size_measures_the_object():
    out = low("(sizeof(__rcv_p0__) / sizeof((__rcv_p0__)[0]))")
    assert out == "(core::mem::size_of_val(&$p0) / core::mem::size_of_val(&$p0[(0) as usize]))"
    assert low("sizeof(RECT)") == "core::mem::size_of::<RECT>()"


def test_a_big_hex_literal_keeps_its_c_type_through_a_cast():
    """HKEY_CURRENT_USER: `(HKEY)(LONG_PTR)(LONG)0x80000001` -- sign-extended, not out of range."""
    assert low("((HKEY)(LONG_PTR)(LONG)0x80000001)") == (
        "((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY)"
    )


def test_a_statement_block_macro_declares_a_zeroed_local():
    out = low(
        "{ LVITEMW _ms_lvi; _ms_lvi.iSubItem = __rcv_p2__; "
        "SendMessageW((__rcv_p0__),(0x1000 +116),(WPARAM)(__rcv_p1__),"
        "(LPARAM)(LVITEMW *)&_ms_lvi);}"
    )
    assert out.startswith("{ let mut _ms_lvi: LVITEMW = core::mem::zeroed(); { _ms_lvi.iSubItem")
    assert "core::ptr::addr_of_mut!(_ms_lvi)) as LPARAM" in out


def test_a_character_literal_is_its_code():
    """mmsys SND_ALIAS_SYSTEMDEFAULT = sndAlias('S', 'D')."""
    out = low("(0 +((DWORD)(BYTE)('S')|((DWORD)(BYTE)('D')<<8)))")
    assert "((83) as BYTE)" in out and "((68) as BYTE)" in out


def test_text_around_an_already_wide_value_is_the_identity():
    from rustconv.sdk_macros import widen_call_sites

    out, n = widen_call_sites("f(TEXT(API_NAME.as_ptr()), x)", {"TEXT"})
    assert (out, n) == ("f((API_NAME.as_ptr()), x)", 1)


ISLAND_VTBL = """
#[repr(C)]
pub struct IZoneVtbl {
    pub QueryInterface: ::core::option::Option< unsafe extern "system" fn( This: *mut IZone, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void, ) -> HRESULT, >,
    pub Release: ::core::option::Option<unsafe extern "system" fn(This: *mut IZone) -> ULONG>,
    pub Destroy: ::core::option::Option<unsafe extern "system" fn(This: *mut IZone, dwEnum: DWORD)>,
}
"""


def test_widl_c_wrappers_come_from_the_island_vtbl(tmp_path):
    for arch in ("amd64", "arm64", "i386"):
        (tmp_path / f"types_{arch}.rs").write_text(ISLAND_VTBL)
    out = sdk_macros.com_wrappers(
        tmp_path, {"IZone_Release", "IZone_QueryInterface", "IZone_Destroy", "IZone_Nope", "x_y"}
    )
    assert set(out) == {"IZone_Release", "IZone_QueryInterface", "IZone_Destroy"}
    assert (
        "pub unsafe fn IZone_Release(This: *mut IZone) -> ULONG "
        "{ ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }" in out["IZone_Release"]
    )
    assert "(This, riid, ppvObject)" in out["IZone_QueryInterface"]
    assert "-> " not in out["IZone_Destroy"].split("{")[0]


def test_a_widl_wrapper_the_arches_disagree_on_is_generated_per_arch(tmp_path):
    for arch in ("amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(ISLAND_VTBL)
    (tmp_path / "types_i386.rs").write_text(ISLAND_VTBL.replace("dwEnum: DWORD", "dwEnum: u64"))
    out = sdk_macros.com_wrappers(tmp_path, {"IZone_Destroy", "IZone_Release"})
    assert "cfg" not in out["IZone_Release"]
    destroy = out["IZone_Destroy"]
    assert destroy.count("pub unsafe fn IZone_Destroy") == 3
    assert (
        '#[cfg(target_arch = "x86")]\n#[inline]\npub unsafe fn IZone_Destroy(This: *mut IZone, dwEnum: u64)'
        in destroy
    )


def test_a_callback_parameter_arrow_does_not_end_the_slot(tmp_path):
    vtbl = ISLAND_VTBL.replace(
        "dwEnum: DWORD)>",
        'cb: ::core::option::Option<unsafe extern "C" fn(x: DWORD) -> BOOL>, n: DWORD) -> HRESULT>',
    )
    for arch in ("amd64", "arm64", "i386"):
        (tmp_path / f"types_{arch}.rs").write_text(vtbl)
    out = sdk_macros.com_wrappers(tmp_path, {"IZone_Destroy"})["IZone_Destroy"]
    assert "(This, cb, n)" in out and out.split("{")[0].rstrip().endswith("-> HRESULT")


def test_pointer_typedef_arithmetic_steps_elements(monkeypatch):
    """ndis's NDIS_GET_PACKET_STATUS: `(PUCHAR)p + NdisPacketOobOffset` is pointer
    arithmetic; a bare `+` on `*mut u8` does not compile, and PUCHAR names no `*`."""
    monkeypatch.setattr(sdk_macros, "_POINTER_TYPES", {"PUCHAR", "PNDIS_PACKET_OOB_DATA"})
    out = lower_expansion(
        "((PNDIS_PACKET_OOB_DATA)((PUCHAR)(__rcv_p0__) + "
        "(__rcv_p0__)->Private.NdisPacketOobOffset))->Status",
        {"PUCHAR", "PNDIS_PACKET_OOB_DATA"},
    )
    assert ".wrapping_add(((*$p0).Private.NdisPacketOobOffset) as usize)" in out
    assert " + (*$p0)" not in out


def test_a_callback_cast_coerces_and_reaches_an_integer_through_its_bits(monkeypatch):
    """taskmgr's ListView_SortItems: `(LPARAM)(PFNLVCOMPARE)(pfn)`. `Some(F) as PFNLVCOMPARE`
    and `Option<fn> as LPARAM` are both E0605; a coercion and a transmute are not."""
    monkeypatch.setattr(sdk_macros, "_OPTION_TYPES", {"PFNLVCOMPARE"})
    out = lower_expansion("(LPARAM)(PFNLVCOMPARE)(__rcv_p0__)", {"PFNLVCOMPARE", "LPARAM"})
    assert "let __cb: PFNLVCOMPARE = $p0; __cb" in out
    assert "core::mem::transmute::<PFNLVCOMPARE, usize>(" in out and " as PFNLVCOMPARE" not in out


def test_an_integer_cast_to_a_callback_is_refused(monkeypatch):
    """wininet's INTERNET_INVALID_STATUS_CALLBACK, `(INTERNET_STATUS_CALLBACK)(-1L)`: a
    sentinel pointer, not a fn: no Rust constant can hold it (const eval rejects a fn pointer
    to no fn), and `let __cb: Option<fn> = -1` does not compile either."""
    monkeypatch.setattr(sdk_macros, "_OPTION_TYPES", {"INTERNET_STATUS_CALLBACK"})
    with pytest.raises(LowerError):
        lower_expansion("((INTERNET_STATUS_CALLBACK)(-1L))", {"INTERNET_STATUS_CALLBACK"})


def test_pointer_minus_pointer_is_refused(monkeypatch):
    monkeypatch.setattr(sdk_macros, "_POINTER_TYPES", {"PUCHAR"})
    with pytest.raises(LowerError):
        lower_expansion("(PUCHAR)(__rcv_p0__) - (PUCHAR)(__rcv_p1__)", {"PUCHAR"})


def test_object_expansion_needs_the_macro_on_every_arch(monkeypatch, tmp_path):
    """winuser.h makes `SetWindowLongPtrW` a macro on i386 only. One arch's expansion is not
    unanimity: notepad's 64-bit subclassing was routed through the 32-bit SetWindowLongW."""
    dumps = {
        "i386": "#define SetWindowLongPtrW SetWindowLongW\n#define StringCchCopy StringCchCopyW\n",
        "amd64": "#define StringCchCopy StringCchCopyW\n",
        "arm64": "#define StringCchCopy StringCchCopyW\n",
    }
    monkeypatch.setattr(sdk_macros, "compile_argv", lambda _r, arch, _s: [arch])
    monkeypatch.setattr(sdk_macros, "_dump", lambda argv: dumps[argv[0]])

    def preprocess(argv, _source, probe):
        defined = dict(sdk_macros._OBJ_DEFINE.findall(dumps[argv[0]]))
        return re.sub(
            r"(__RCV_BEGIN_\w+__) (\w+) (__RCV_END__)",
            lambda m: f"{m.group(1)} {defined.get(m.group(2), m.group(2))} {m.group(3)}",
            probe,
        )

    monkeypatch.setattr(sdk_macros, "_preprocess", preprocess)
    got = sdk_macros.object_expansions(
        tmp_path, tmp_path / "x.c", {"SetWindowLongPtrW", "StringCchCopy"}
    )
    assert got == {"StringCchCopy": "StringCchCopyW"}


def test_a_cpp_global_scope_qualifier_is_dropped():
    """windowsx.h's Edit_SetModify, expanded in a C++ TU: `::SendMessageW(..)`."""
    from rustconv.sdk_macros import lower_expansion

    out = lower_expansion("((void)::SendMessageW((h),185,(WPARAM)(UINT)(m),0))", {"WPARAM", "UINT"})
    assert "SendMessageW(" in out and "::SendMessageW" not in out


def test_a_parenthesized_callee_is_a_call_not_a_cast():
    """windowsx.h's SetWindowFont in a C++ TU: `(void)(::SendMessageW)((h),48,(WPARAM)(f),0)`."""
    from rustconv.sdk_macros import lower_expansion

    out = lower_expansion(
        "(void)(::SendMessageW)(((h)),48,(WPARAM)(HFONT)((f)),(LPARAM)(BOOL)((r)))",
        {"WPARAM", "LPARAM", "HFONT", "BOOL"},
    )
    assert "SendMessageW(" in out and "as SendMessageW" not in out, out


def test_a_vtable_call_goes_through_the_option_slot():
    out = low("(__rcv_p0__)->lpVtbl->Release(__rcv_p0__)")
    assert ".lpVtbl).Release).unwrap_unchecked()(" in out


def test_a_read_through_a_volatile_pointer_stays_volatile():
    """ndis.h's NdisReadRegisterUlong reads a device register through `volatile ULONG *`;
    a plain `*` is a load LLVM may merge or hoist out of a poll loop."""
    out = low("*(__rcv_p1__) = *((volatile ULONG * const) (__rcv_p0__))")
    assert out == "{ (*$p1) = ((core::ptr::read_volatile((($p0) as *mut ULONG))) as _); }"


def test_a_write_through_a_volatile_pointer_stays_volatile():
    out = low("*((volatile ULONG *)(__rcv_p0__)) = (__rcv_p1__)")
    assert out == "core::ptr::write_volatile((($p0) as *mut ULONG), (($p1) as _));"


def test_a_volatile_pointer_to_pointer_is_not_a_volatile_access():
    """`volatile T **`: the outer load reads an ordinary pointer."""
    assert "read_volatile" not in low("*((volatile ULONG **)(__rcv_p0__))")


def test_a_call_through_a_member_function_pointer_unwraps_the_option():
    """ndis.h's NdisMIndicateStatus calls `(*Block->StatusHandler)(..)`; bindgen types the
    field Option<fn>, which `*` cannot call."""
    out = low("(*((PNDIS_MINIPORT_BLOCK)(__rcv_p0__))->StatusHandler)(__rcv_p0__, __rcv_p1__)")
    assert out.startswith("((*(($p0) as PNDIS_MINIPORT_BLOCK)).StatusHandler).unwrap_unchecked()(")


def test_island_types_include_the_sys_crate_the_island_globs(tmp_path):
    """taskmgr: `LPWSTR` comes from `pub use ntdll_sys::nt::*;`, and without it
    `((LPWSTR)-1L)` parsed as a subtraction and LPSTR_TEXTCALLBACK was never lowered."""
    crate = tmp_path / "rust" / "x-rust" / "src"
    crate.mkdir(parents=True)
    (crate / "types_amd64.rs").write_text("pub use ntdll_sys::nt::*;\npub struct LOCAL { }\n")
    sys_src = tmp_path / "rust" / "ntdll-sys" / "src"
    sys_src.mkdir(parents=True)
    (sys_src / "bindgen_amd64.rs").write_text("pub type LPWSTR = *mut WCHAR;\n")
    types = sdk_macros.island_types(crate)
    assert {"LOCAL", "LPWSTR"} <= types
    node = sdk_macros._Parser(sdk_macros.tokenize("((LPWSTR)-1L)"), types).parse()
    while node.kind == "comma" and len(node.kids) == 1:
        node = node.kids[0]
    assert node.kind == "cast"


def test_a_callee_the_crate_does_not_declare_yet_is_read_from_a_sibling_island(tmp_path):
    """runonce's DialogBox was lowered before `port resolve` declared DialogBoxParamW, so
    the DLGPROC slot got `as _` (E0605 on a function item). Any island has the header's
    signature; the callback slot must be passed through."""
    mine = tmp_path / "runonce-rust" / "src"
    other = tmp_path / "aclui-rust" / "src"
    mine.mkdir(parents=True)
    other.mkdir(parents=True)
    (mine / "types_i386.rs").write_text(
        'pub type DLGPROC = ::core::option::Option<unsafe extern "system" fn(a: HWND) -> INT_PTR>;\n'
    )
    (other / "types_i386.rs").write_text(
        'extern "system" {\n    pub fn DialogBoxParamW(\n        arg1: HINSTANCE,\n'
        "        arg2: LPCWSTR,\n        arg3: HWND,\n        arg4: DLGPROC,\n"
        "        arg5: LPARAM,\n    ) -> INT_PTR;\n}\n"
    )
    sdk_macros.load_signatures(mine)
    out = lower_expansion(
        "DialogBoxParamW(__rcv_p0__, __rcv_p1__, __rcv_p2__, __rcv_p3__, 0L)",
        {"DLGPROC"},
    )
    assert ", $p3," in out and "($p3) as _" not in out


def test_offsetof_is_offset_of_not_read_as_a_call():
    """FIELD_OFFSET(UCXHUB_STACK_INTERFACE, DeviceGetTimestamp): a type and a member path."""
    out = low("((LONG)__builtin_offsetof(UCXHUB_STACK_INTERFACE, DeviceGetTimestamp))")
    assert "core::mem::offset_of!(UCXHUB_STACK_INTERFACE, DeviceGetTimestamp)" in out
    assert "as LONG" in out and "size_of" not in out
    nested = low("__builtin_offsetof(T, Policy . ExaminePolicy)")
    assert "offset_of!(T, Policy.ExaminePolicy)" in nested


def test_offsetof_through_an_anonymous_union_is_refused(tmp_path):
    from rustconv import sdk_macros

    (tmp_path / "types.rs").write_text(
        "pub struct _RDB {\n    pub ReparseTag: ULONG,\n    pub __bindgen_anon_1: U,\n}\n"
        "pub type REPARSE_DATA_BUFFER = _RDB;\n"
    )
    sdk_macros.load_signatures(tmp_path)
    try:
        with pytest.raises(LowerError, match="anonymous union"):
            low("__builtin_offsetof(REPARSE_DATA_BUFFER, GenericReparseBuffer)")
        assert "offset_of!(REPARSE_DATA_BUFFER, ReparseTag)" in low(
            "__builtin_offsetof(REPARSE_DATA_BUFFER, ReparseTag)"
        )
    finally:
        sdk_macros._STRUCT_FIELDS.clear()
        sdk_macros._TYPE_ALIASES.clear()


def test_offsetof_names_a_member_through_its_anonymous_union(tmp_path):
    """acpiioct.h's ACPI_METHOD_NEXT_ARGUMENT: `offsetof(ACPI_METHOD_ARGUMENT, Data)`, where
    Data sits in the anonymous union bindgen names `__bindgen_anon_1`."""
    from rustconv import sdk_macros

    (tmp_path / "types.rs").write_text(
        "pub struct _AMA {\n    pub Type: USHORT,\n    pub DataLength: USHORT,\n"
        "    pub __bindgen_anon_1: _AMA__bindgen_ty_1,\n}\n"
        "pub union _AMA__bindgen_ty_1 {\n    pub Argument: ULONG,\n"
        "    pub Data: [UCHAR; 1usize],\n}\n"
        "pub type ACPI_METHOD_ARGUMENT = _AMA;\n"
    )
    sdk_macros.load_signatures(tmp_path)
    try:
        assert "offset_of!(ACPI_METHOD_ARGUMENT, __bindgen_anon_1.Data)" in low(
            "__builtin_offsetof(ACPI_METHOD_ARGUMENT, Data)"
        )
    finally:
        sdk_macros._STRUCT_FIELDS.clear()
        sdk_macros._TYPE_ALIASES.clear()
        sdk_macros._ANON_FIELDS.clear()


def test_offsetof_through_an_array_index_is_still_refused():
    with pytest.raises(LowerError, match="offsetof"):
        low("__builtin_offsetof(SIDISH, SubAuthority[3])")


def test_a_cxx_reference_type_macro_is_a_pointer_alias():
    from rustconv.sdk_macros import cxx_ref_alias

    assert cxx_ref_alias("REFIID", "const IID &") == "pub type REFIID = *const IID;"
    assert cxx_ref_alias("REFCLSID", "const CLSID&") == "pub type REFCLSID = *const CLSID;"
    assert cxx_ref_alias("X", "const IID * const") is None


def test_a_parameter_used_as_a_member_name_is_an_ident_fragment():
    """oleaut32's `V_UNION(A,B) ((A)->n1.n2.n3.B)`: B is a field name, never an expression."""
    body = low("((__rcv_p0__)->n1.n2.n3.__rcv_p1__)")
    assert body.endswith(".n1.n2.n3.$p1")
    assert "$p0:expr, $p1:ident" in render_macro("V_UNION", 2, body)
    with pytest.raises(LowerError, match="both a field name"):
        render_macro("X", 1, "(*$p0).$p0")


def test_a_subscript_on_a_pointer_is_pointer_arithmetic():
    """commctrl's DPA_FastGetPtr: `DPA_GetPtrPtr(hdpa)[i]`, a pointer read through `**`."""
    out = low("(*((void * **)(((BYTE*)(__rcv_p0__)) + sizeof(void *))))[__rcv_p1__]")
    assert out.startswith("(*((*(") and out.endswith(
        " as *mut *mut *mut c_void))).add(($p1) as usize))"
    )


def test_a_braced_guid_macro_is_a_guid_const():
    from rustconv.sdk_macros import guid_initializer

    out = guid_initializer(
        "PSGUID_STORAGE",
        "{0xb725f130, 0x47ef, 0x101a, {0xa5, 0xf1, 0x02, 0x60, 0x8c, 0x9e, 0xeb, 0xac}}",
    )
    assert out == (
        "pub const PSGUID_STORAGE: GUID = GUID { Data1: 0xb725f130, Data2: 0x47ef, "
        "Data3: 0x101a, Data4: [0xa5, 0xf1, 0x02, 0x60, 0x8c, 0x9e, 0xeb, 0xac] };"
    )
    assert guid_initializer("X", "{1, 2}") is None


def test_a_bare_literal_beyond_int_is_cs_unsigned_int():
    """d3d8types.h D3DPS_VERSION: `0xFFFF0000` unsuffixed was inferred i32 at the call site."""
    out = low("((0xFFFF0000|((__rcv_p0__)<<8))|(__rcv_p1__))")
    assert "0xFFFF0000u32" in out
    assert "0xFFu32" not in low("(0xFF)")


def test_floating_casts_lower_to_rust_floats():
    # gdiplus `#define isnan(x) _isnan(x)`: the argument conversion came out `as double`.
    assert "as f64" in low("((double)(__rcv_p0__))")
    assert "as f32" in low("((float)(__rcv_p0__))")
    assert "double" not in low("((double)(__rcv_p0__))")


def test_an_or_of_casts_is_resolves_not_the_macros_stage():
    """mmioFOURCC LOOKS cast-topped and is an integer OR: resolve used to hand it to the
    macros stage by a text test, the macros stage handed it back, and both dropped it."""
    from rustconv.sdk_macros import lowers_as_cast

    fourcc = (
        "((DWORD)(BYTE)('L') | ((DWORD)(BYTE)('I') << 8) | "
        "((DWORD)(BYTE)('S') << 16) | ((DWORD)(BYTE)('T') << 24 ))"
    )
    assert not lowers_as_cast(fourcc, set())
    assert lowers_as_cast("((HKEY)(ULONG_PTR)((LONG)0x80000000))", {"HKEY"})


def test_a_macro_defined_as_one_call_to_a_shared_macro_forwards_to_it(monkeypatch, tmp_path):
    from rustconv import sdk_macros

    dump = (
        "#define SM_BREAK(Message) NT_ASSERTMSG(Message, FALSE)\n#define OTHER(x) helper((x) + 1)\n"
    )
    monkeypatch.setattr(sdk_macros, "compile_argv", lambda repo, arch, tu: ["clang"])
    monkeypatch.setattr(sdk_macros, "_dump", lambda argv: dump)
    out = sdk_macros.forwarding_macros(
        tmp_path,
        [tmp_path / "a.cpp"],
        {"SM_BREAK", "OTHER"},
        {"NT_ASSERTMSG": "ntkrnl_sys::NT_ASSERTMSG"},
    )
    assert list(out) == ["SM_BREAK"]
    assert "ntkrnl_sys::NT_ASSERTMSG!($p0, FALSE)" in out["SM_BREAK"]
    assert "($p0:expr $(,)?)" in out["SM_BREAK"]


def test_an_object_macro_that_is_a_sizeof_becomes_a_usize_const(monkeypatch, tmp_path):
    """ucx01000's hostctl.h: `#define UCX_CONFIG_SIZE_V4 sizeof(UCX_CONTROLLER_CONFIG)`."""
    dump = "#define UCX_CONFIG_SIZE_V4 sizeof(UCX_CONTROLLER_CONFIG)\n"
    monkeypatch.setattr(sdk_macros, "compile_argv", lambda _r, arch, _s: [arch])
    monkeypatch.setattr(sdk_macros, "_dump", lambda argv: dump)
    monkeypatch.setattr(
        sdk_macros,
        "_preprocess",
        lambda argv, src, probe: probe.replace(
            " UCX_CONFIG_SIZE_V4 ", " sizeof(UCX_CONTROLLER_CONFIG) "
        ),
    )
    monkeypatch.setattr(sdk_macros, "island_types", lambda _src: {"UCX_CONTROLLER_CONFIG"})
    out, refused = sdk_macros.object_items(
        tmp_path, [tmp_path / "hostctl.cpp"], tmp_path, {"UCX_CONFIG_SIZE_V4"}, set()
    )
    assert refused == {}
    assert out == {
        "UCX_CONFIG_SIZE_V4": (
            "pub const UCX_CONFIG_SIZE_V4: usize = core::mem::size_of::<UCX_CONTROLLER_CONFIG>();"
        )
    }


def test_an_untyped_operand_of_a_sizeof_converts_to_size_t():
    """usbdi.h's GET_SELECT_INTERFACE_REQUEST_SIZE with a ULONG count: `usize * u32` before."""
    out = lower_expansion(
        "(sizeof(struct _URB_SELECT_INTERFACE) + ((__rcv_p0__ - 1) * sizeof(USBD_PIPE_INFORMATION)))",
        {"USBD_PIPE_INFORMATION"},
    )
    assert "((($p0 - 1)) as usize) * core::mem::size_of::<USBD_PIPE_INFORMATION>()" in out
    # A literal still infers from the sizeof.
    assert lower_expansion("(sizeof(USBD_PIPE_INFORMATION) * 2)", {"USBD_PIPE_INFORMATION"}) == (
        "(core::mem::size_of::<USBD_PIPE_INFORMATION>() * 2)"
    )


def test_an_untyped_operand_of_a_size_t_cast_converts_to_bindgen_size_t():
    """symcrypt's SYMCRYPT_ASYM_ALIGN_UP: the typed side is an explicit `(SIZE_T)` cast, which
    is bindgen's SIZE_T (u32/u64), not size_of's usize -- `u32 & usize` (E0277) before."""
    out = lower_expansion("((PBYTE) (((SIZE_T) (__rcv_p0__) + 16 - 1) & ~(16 - 1)))", set())
    assert "((!(16 - 1))) as SIZE_T)" in out
    assert "as usize" not in out


def test_a_cxx_functional_cast_is_a_cast():
    """portcls.h's `#define GTI_MILLISECONDS(t) (ULONGLONG(t) * 10000)`: read as a call it
    came out as `ULONGLONG((t) as _)`, a call of a type alias."""
    from rustconv import sdk_macros

    out = sdk_macros.lower_expansion("(ULONGLONG(__rcv_p0__) * 10000)", set())
    assert out == "((($p0) as ULONGLONG) * 10000)"
    # A function call keeps its shape.
    assert "as ULONGLONG" not in sdk_macros.lower_expansion("Foo(__rcv_p0__)", set())


def test_a_size_built_from_sizeof_is_a_per_target_usize():
    """portcls.h's `PORT_CLASS_DEVICE_EXTENSION_SIZE ( 64 * sizeof(ULONG_PTR) )`: 256 or 512
    by arch, which no single resolved value can hold."""
    from rustconv import sdk_macros as s

    n = s._Parser(s.tokenize("( 64 * sizeof(ULONG_PTR) )"), set()).parse()
    while n.kind == "comma" and len(n.kids) == 1:
        n = n.kids[0]
    assert s._size_arith(n) and s._has_sizeof(n)
    assert s._usize_arith(n) == "(64usize * core::mem::size_of::<ULONG_PTR>())"
    # A READ of anything is not a size: refused, left to resolve.
    m = s._Parser(s.tokenize("( 64 * Foo )"), set()).parse()
    while m.kind == "comma" and len(m.kids) == 1:
        m = m.kids[0]
    assert not s._size_arith(m)


def test_widl_struct_return_wrapper_hides_the_ret_out_param():
    """d2d1: `ID2D1RenderTarget_GetPixelFormat(This)` is a widl C inline that returns the
    struct by value; the vtable slot's trailing `__ret` must not leak into the signature."""
    from rustconv.sdk_macros import _render_wrapper

    got = _render_wrapper(
        "ID2D1RenderTarget_GetPixelFormat",
        "ID2D1RenderTarget",
        "GetPixelFormat",
        ([("__ret", "*mut D2D1_PIXEL_FORMAT")], "*mut D2D1_PIXEL_FORMAT"),
    )
    assert (
        "fn ID2D1RenderTarget_GetPixelFormat(This: *mut ID2D1RenderTarget) -> D2D1_PIXEL_FORMAT"
        in got
    )
    assert "let mut __ret: D2D1_PIXEL_FORMAT = core::mem::zeroed();" in got
    assert "*((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, &mut __ret)" in got
    # An ordinary method keeps the vtable's signature verbatim.
    plain = _render_wrapper("IUnknown_Release", "IUnknown", "Release", ([], "ULONG"))
    assert "fn IUnknown_Release(This: *mut IUnknown) -> ULONG" in plain
    assert "__ret" not in plain


def test_widl_overload_slot_is_preferred_over_the_inherited_one(tmp_path):
    """d2d1: IDWriteFactory2_CreateGlyphRunAnalysis must call the slot widl named
    `IDWriteFactory2_CreateGlyphRunAnalysis`, not the base CreateGlyphRunAnalysis."""
    from rustconv.sdk_macros import com_wrappers

    vt = """
#[repr(C)]
pub struct IFoo2Vtbl {
    pub Run: ::core::option::Option<unsafe extern "system" fn(This: *mut IFoo2, a: u32) -> HRESULT>,
    pub IFoo2_Run: ::core::option::Option<unsafe extern "system" fn(This: *mut IFoo2, a: u32, b: f32) -> HRESULT>,
}
#[repr(C)]
pub struct IFoo2 {
    pub lpVtbl: *const IFoo2Vtbl,
}
"""
    for arch in ("i386", "amd64", "arm64"):
        (tmp_path / f"types_{arch}.rs").write_text(vt)
    got = com_wrappers(tmp_path, {"IFoo2_Run"})["IFoo2_Run"]
    assert ".IFoo2_Run.unwrap_unchecked())(This, a, b)" in got
    assert "b: f32" in got


def test_a_macro_naming_a_different_island_type_per_arch_becomes_cfg_aliases():
    # activscp.h's `#ifdef _WIN64 #define IActiveScriptParse IActiveScriptParse64 #else ..32`.
    from rustconv.sdk_macros import per_arch_alias

    island = {"IActiveScriptParse32", "IActiveScriptParse64"}
    per = {
        "i386": "IActiveScriptParse32",
        "amd64": "IActiveScriptParse64",
        "arm64": "IActiveScriptParse64",
    }
    out = per_arch_alias("IActiveScriptParse", per, island)
    assert out == (
        '#[cfg(target_pointer_width = "64")]\npub type IActiveScriptParse = IActiveScriptParse64;\n'
        '#[cfg(target_pointer_width = "32")]\npub type IActiveScriptParse = IActiveScriptParse32;'
    )
    assert (
        per_arch_alias("X", {**per, "arm64": "Other"}, island | {"Other"}).count("target_arch") == 3
    )
    assert per_arch_alias("X", {**per, "arm64": "NotInIsland"}, island) is None
    assert per_arch_alias("X", {"i386": "IActiveScriptParse32"}, island) is None


def test_a_void_pointer_slot_takes_a_reference(monkeypatch):
    """guiddef.h's IsEqualIID is `!memcmp(riid1, riid2, sizeof(GUID))` and callers pass
    `&IID_IUnknown`: inetcomm hit E0606 at its 43 call sites from `(&IID_X) as _` into
    memcmp's `void *`. The reference casts to a pointer to its own type first; a literal NULL
    still infers in one step.
    """
    monkeypatch.setattr(
        sdk_macros,
        "_SIGS",
        {"memcmp": ["*const ::core::ffi::c_void", "*const ::core::ffi::c_void", "usize"]},
    )
    out = low("memcmp(__rcv_p0__,__rcv_p1__,16)")
    assert out == "memcmp(((($p0) as *const _) as _), ((($p1) as *const _) as _), ((16) as _))"
    assert low("memcmp(0,__rcv_p1__,16)").startswith("memcmp(((0) as _), ")


def test_a_self_referential_header_macro_is_refused_not_recursed():
    """winnt.h `#define WriteRelease(x, y) WriteRelease((volatile long*)(x), (y))`: the inner
    name is the function. Banged as a known macro it hit rustc's recursion limit."""
    from rustconv.sdk_macros import bang_macro_calls

    lowered = {
        "WriteRelease": "#[macro_export] macro_rules! WriteRelease { ($p0:expr, $p1:expr $(,)?) "
        "=> { WriteRelease((($p0) as *mut c_long), ($p1)) }; }",
        "IsEqualIID": "#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) "
        "=> { IsEqualGUID((($p0) as _), (($p1) as _)) }; }",
        "MyWrite": "#[macro_export] macro_rules! MyWrite { ($p0:expr $(,)?) "
        "=> { x::MyWrite($p0) }; }",
    }
    out, refused = bang_macro_calls(lowered, {"WriteRelease", "IsEqualGUID", "IsEqualIID"})
    assert set(refused) == {"WriteRelease"}
    assert "self-referential" in refused["WriteRelease"]
    # The ordinary case still gets its bang, and the `as _` casts go.
    assert "IsEqualGUID!(($p0), ($p1))" in out["IsEqualIID"]
    # A path-qualified call of the same name is not a self-reference.
    assert "x::MyWrite($p0)" in out["MyWrite"]


def test_a_surviving_probe_placeholder_is_refused():
    """d3d11's offsetof lowered to `core::mem::offset_of!(__rcv_p0__, __rcv_p1__)`."""
    from rustconv.sdk_macros import LowerError, render_macro

    with pytest.raises(LowerError, match="placeholder"):
        render_macro("offsetof", 2, "(core::mem::offset_of!(__rcv_p0__, __rcv_p1__))")
