"""Two ATL contracts a cppapp worker's Rust can get wrong without a compile error.

`CComPtr<T> p(new T(..))` AddRefs, so `CComPtr::from_raw` (Attach) is never its translation:
shlwapi's five property-bag factories each returned an object their own `pBag` drop had
already freed. And ATL's `CSimpleMap<K, V, TEqual>` third parameter is a class of statics
that atl_rust spells as a trait, so cppapp renders the impl that forwards to it.
"""

from rustconv import cpp_app


def test_a_fresh_new_handed_to_ccomptr_addrefs():
    rust = (
        "let mut pBag: CComPtr<CMemPropertyBag> = "
        "CComPtr::from_raw(CMemPropertyBag__new_0(dwMode));\n"
        "let p = CComPtr::<CFoo>::from_raw(CFoo__new_12());\n"
    )
    out = cpp_app.ccomptr_new_addrefs(rust)
    assert "from_raw" not in out
    assert "CComPtr::from_addref(CMemPropertyBag__new_0(dwMode))" in out
    assert "CComPtr::<CFoo>::from_addref(CFoo__new_12())" in out


def test_adopting_an_existing_pointer_is_left_alone():
    # CFolder bridges a guarded raw local into a CComPtr and Detaches it after: no fresh
    # object, no AddRef owed. Only a `__new_N` constructor call is rewritten.
    rust = "let mut psf_com: CComPtr<IShellFolder> = CComPtr::from_raw(psfCurrent);\n"
    assert cpp_app.ccomptr_new_addrefs(rust) == rust


def test_a_module_class_used_as_tequal_gets_the_trait_impl():
    rendered = (
        "pub struct CMemPropertyBag {\n"
        "    pub m_PropMap: CSimpleMap<CStringW, CComVariant, CPropMapEqual>,\n"
        "    pub m_Other: CSimpleMap<UINT, *mut CSnapin>,\n"
        "}\n"
    )
    impls = cpp_app._simple_map_equal_impls(rendered, frozenset({"CPropMapEqual", "CSnapin"}))
    assert impls == [
        "impl atl_rust::CSimpleMapEqual<CStringW> for CPropMapEqual {\n"
        "    fn IsEqualKey(k1: &CStringW, k2: &CStringW) -> bool {\n"
        "        unsafe { CPropMapEqual::IsEqualKey(k1, k2) }\n"
        "    }\n"
        "}\n"
    ]


def test_tequal_from_outside_the_module_renders_nothing():
    # An ATL helper (or anything the module does not own) is atl_rust's to provide.
    rendered = "pub m: CSimpleMap<CStringW, CStringW, CSimpleMapEqualHelper<A, B>>,\n"
    assert cpp_app._simple_map_equal_impls(rendered, frozenset({"CPropMapEqual"})) == []


def test_an_extern_c_global_keeps_its_bare_symbol():
    # propbag.cpp's `extern "C" CRITICAL_SECTION g_csBagCacheLock;` is shlwapi_main.c's to
    # initialize: mangled by rustc, the flipped shlwapi.dll failed to link.
    from rustconv import cpp_model

    model = cpp_model.ModuleModel()
    model.globals = [
        cpp_model.GlobalVar("g_lock", "CRITICAL_SECTION", "a.cpp", None, c_linkage=True),
        cpp_model.GlobalVar("g_cpp", "int", "a.cpp", None),
    ]
    rust = (
        "pub static mut g_lock: CRITICAL_SECTION = unsafe { core::mem::zeroed() };\n"
        "static mut g_cpp: i32 = 0;\n"
    )
    out = cpp_app.c_linkage_statics(rust, model)
    assert out.startswith("#[no_mangle]\npub static mut g_lock:")
    assert "#[no_mangle]\nstatic mut g_cpp" not in out
    assert cpp_app.c_linkage_statics(out, model) == out  # idempotent
