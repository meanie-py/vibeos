"""rustconv.com_vtables: a C++ island's COM interfaces get their header's C layout."""

from rustconv import com_vtables

CXX_ISLAND = """\
#[repr(C)]
pub struct IUnknown__bindgen_vtable(::core::ffi::c_void);
#[repr(C)]
#[derive(Debug)]
pub struct IUnknown {
    pub vtable_: *const IUnknown__bindgen_vtable,
}
#[repr(C)]
#[derive(Debug)]
pub struct IFoo {
    pub _base: IUnknown,
}
pub type HRESULT = i32;
#[repr(C)]
pub struct NotAnInterface {
    pub x: i32,
}
"""

C_PASS = """\
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct IFooVtbl {
    pub QueryInterface: ::core::option::Option<
        unsafe extern "system" fn(
            This: *mut IFoo,
            riid: *const IID,
            ppvObject: *mut *mut ::core::ffi::c_void,
        ) -> HRESULT,
    >,
    pub Release: ::core::option::Option<unsafe extern "system" fn(This: *mut IFoo) -> ULONG>,
    pub Ping: ::core::option::Option<unsafe extern "system" fn(This: *mut IFoo, n: DWORD)>,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct IFoo {
    pub lpVtbl: *mut IFooVtbl,
}
pub type HRESULT = ::core::ffi::c_long;
"""


def test_interfaces_are_the_cxx_shaped_structs():
    assert com_vtables.interfaces(CXX_ISLAND) == ["IFoo", "IUnknown"]


def test_merge_swaps_the_body_and_adds_only_new_names():
    text, missing = com_vtables.merge(CXX_ISLAND, C_PASS)
    assert "pub struct IFoo {\n    pub lpVtbl: *mut IFooVtbl,\n}" in text
    assert "pub _base: IUnknown" not in text
    assert "pub struct IFooVtbl {" in text
    # The island's own HRESULT stays; the C pass's duplicate is not appended.
    assert text.count("pub type HRESULT") == 1
    assert "pub struct NotAnInterface {" in text
    # No C section was bound for IUnknown here: it is reported, not silently dropped.
    assert missing == ["IUnknown"]


def test_methods_dispatch_through_the_slot_with_this_first():
    text, _ = com_vtables.merge(CXX_ISLAND, C_PASS)
    impls = com_vtables.methods(text)
    assert "impl IFoo {" in impls
    assert (
        "pub unsafe fn QueryInterface(&mut self, riid: *const IID, "
        "ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT {"
    ) in impls
    assert "Some(f) => f(self, riid, ppvObject)," in impls
    assert "pub unsafe fn Release(&mut self) -> ULONG {" in impls
    # A `void` slot: no return type, and the `->` of a sibling never unbalances the split.
    assert "pub unsafe fn Ping(&mut self, n: DWORD) {" in impls
    assert "Some(f) => f(self, n)," in impls


def test_an_imported_bindgen_helper_is_not_shadowed_by_the_c_pass_copy():
    from rustconv.com_vtables import merge

    island = (
        "pub struct IFoo {\n    pub vtable_: *const IFoo__bindgen_vtable,\n}\n"
        "pub struct S {\n    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 4usize]>,\n}\n"
    )
    c_pass = (
        "pub struct __BindgenBitfieldUnit<Storage> {\n    storage: Storage,\n}\n"
        "pub struct IFoo {\n    pub lpVtbl: *mut IFooVtbl,\n}\n"
        "pub struct IFooVtbl {\n    pub x: u32,\n}\n"
    )
    text, _ = merge(island, c_pass)
    assert "pub struct __BindgenBitfieldUnit" not in text
    assert "pub struct IFooVtbl" in text


def test_a_slot_declared_without_this_gets_it_back():
    from rustconv.com_vtables import merge

    island = "pub struct IFoo {\n    pub vtable_: *const IFoo__bindgen_vtable,\n}\n"
    c_pass = (
        "pub struct IFoo {\n    pub lpVtbl: *mut IFooVtbl,\n}\n"
        "pub struct IFooVtbl {\n"
        '    pub Release: Option<unsafe extern "system" fn(This: *mut IFoo) -> ULONG>,\n'
        '    pub Init: Option<unsafe extern "system" fn(flags: ULONG) -> HRESULT>,\n'
        "}\n"
    )
    text, _ = merge(island, c_pass)
    assert "fn(This: *mut IFoo) -> ULONG" in text
    assert "fn(This: *mut IFoo, flags: ULONG) -> HRESULT" in text


def test_a_capitalized_parameter_cannot_be_read_as_a_constant_pattern():
    island = (
        "pub struct IFoo {\n    pub lpVtbl: *mut IFooVtbl,\n}\n"
        "pub struct IFooVtbl {\n"
        '    pub Help: Option<unsafe extern "system" fn(This: *mut IFoo, Unknown: ULONG) '
        "-> HRESULT>,\n"
        "}\n"
    )
    impls = com_vtables.methods(island)
    assert "pub unsafe fn Help(&mut self, Unknown_: ULONG) -> HRESULT {" in impls
    assert "Some(f) => f(self, Unknown_)," in impls


def test_a_parameter_named_f_does_not_shadow_the_slot():
    island = (
        "#[repr(C)]\npub struct IFoo {\n    pub lpVtbl: *mut IFooVtbl,\n}\n"
        "#[repr(C)]\npub struct IFooVtbl {\n"
        "    pub QueryInterface: ::core::option::Option<unsafe extern \"system\" fn(This: *mut IFoo, riid: *const IID, ppvObject: *mut *mut c_void) -> HRESULT>,\n"
        "    pub AllowViewResize: ::core::option::Option<unsafe extern \"system\" fn(This: *mut IFoo, f: BOOL) -> HRESULT>,\n"
        "}\n"
    )
    impls = com_vtables.methods(island)
    assert "Some(__slot) => __slot(self, f)," in impls
    assert "Some(f) => f(self, riid, ppvObject)," in impls


def test_an_enum_typedef_the_c_pass_brings_keeps_its_alias():
    """`typedef enum tagINVOKEKIND {..} INVOKEKIND;` is `pub type tagINVOKEKIND` plus
    `pub use self::tagINVOKEKIND as INVOKEKIND;`. When only the C pass has the enum, both
    must come over: rapps lost INVOKEKIND, TYPEKIND and five more (24 E0412)."""
    c_pass = C_PASS + (
        "pub const tagINVOKEKIND_INVOKE_FUNC: tagINVOKEKIND = 1;\n"
        "pub type tagINVOKEKIND = ::core::ffi::c_uint;\n"
        "pub use self::tagINVOKEKIND as INVOKEKIND;\n"
        "pub use self::tagHR as HRESULT;\n"
    )
    text, _ = com_vtables.merge(CXX_ISLAND, c_pass)
    assert "pub type tagINVOKEKIND = ::core::ffi::c_uint;" in text
    assert "pub use self::tagINVOKEKIND as INVOKEKIND;" in text
    # An alias for a name the island already defines is still not appended.
    assert "as HRESULT;" not in text
