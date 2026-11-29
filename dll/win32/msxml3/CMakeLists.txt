

# <libxslt/...> used to resolve through the global sdk/include/reactos/libs root.
include_directories(${REACTOS_SOURCE_DIR}/vendor/libxslt/include)

add_definitions(
    -D__ROS_LONG64__
    -D_WINE
    -DLIBXML_STATIC
    -DCOM_NO_WINDOWS_H)

spec2def(msxml3.dll msxml3.spec ADD_IMPORTLIB NO_PRIVATE_WARNINGS)
add_typelib(msxml3_v1.idl)

list(APPEND SOURCE
    # attribute.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/attribute.rs)
    # bsc.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/bsc.rs)
    # cdata.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/cdata.rs)
    # comment.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/comment.rs)
    # dispex.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/dispex.rs)
    # docfrag.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/docfrag.rs)
    # doctype.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/doctype.rs)
    # domdoc.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/domdoc.rs)
    # domimpl.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/domimpl.rs)
    # element.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/element.rs)
    # entityref.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/entityref.rs)
    # httprequest.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/httprequest.rs)
    # main.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/main.rs)
    # mxnamespace.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/mxnamespace.rs)
    # mxwriter.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/mxwriter.rs)
    # node.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/node.rs)
    # nodelist.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/nodelist.rs)
    # nodemap.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/nodemap.rs)
    # parseerror.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/parseerror.rs)
    # pi.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/pi.rs)
    # reactos.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/reactos.rs)
    # saxreader.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/saxreader.rs)
    # schema.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/schema.rs)
    # selection.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/selection.rs)
    # stylesheet.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/stylesheet.rs)
    # text.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/text.rs)
    # xdr.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/xdr.rs)
    # xmldoc.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/xmldoc.rs)
    # xmlelem.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/xmlelem.rs)
    # xmlparser.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/xmlparser.rs)
    # xmlview.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/xmlview.rs)
    )

FLEX_TARGET(xslpattern_scanner xslpattern.l ${CMAKE_CURRENT_BINARY_DIR}/xslpattern.yy.c)
BISON_TARGET(xslpattern_parser xslpattern.y ${CMAKE_CURRENT_BINARY_DIR}/xslpattern.tab.c COMPILE_FLAGS "-p xslpattern_")
ADD_FLEX_BISON_DEPENDENCY(xslpattern_scanner xslpattern_parser)

list(APPEND PCH_SKIP_SOURCE
    # factory.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/factory.rs)
    # uuid.c  # replaced by Rust (sdk/lib/rust/msxml3-rust/src/msxml3/uuid.rs)
    rust_cohab_stub.c
    rust_varargs_shim.c
    ${FLEX_xslpattern_scanner_OUTPUTS}
    ${BISON_xslpattern_parser_OUTPUTS})

list(APPEND msxml3_rc_deps
    ${CMAKE_CURRENT_SOURCE_DIR}/msxml3.manifest
    ${CMAKE_CURRENT_SOURCE_DIR}/msxml3_v1.rgs
    ${CMAKE_CURRENT_SOURCE_DIR}/xmlparser.rgs
    ${CMAKE_CURRENT_BINARY_DIR}/msxml3_v1.tlb)

set_source_files_properties(version.rc PROPERTIES OBJECT_DEPENDS "${msxml3_rc_deps}")

# msxml3-rust passes floats by value: i386 user code needs SSE (see oleaut32).
set(MSXML3_RUST_ENV)
if(ARCH STREQUAL "i386")
    set(MSXML3_RUST_ENV ENV "RUSTFLAGS=-C target-feature=+sse,+sse2")
endif()
# Every translation unit is Rust now (msxml3-rust, `rustconv port`); the C stays on
# disk. The target keeps a stub TU and links the Rust archive.
rust_staticlib_variant(msxml3_rust msxml3-rust "" TRUE ${MSXML3_RUST_ENV})
add_library(msxml3 MODULE
    ${SOURCE}
    ${PCH_SKIP_SOURCE}
    version.rc
    ${CMAKE_CURRENT_BINARY_DIR}/msxml3_stubs.c
    ${CMAKE_CURRENT_BINARY_DIR}/msxml3.def)
add_dependencies(msxml3 rust_msxml3_rust)
target_link_libraries(msxml3 ${msxml3_rust_LIB})
add_pch(msxml3 precomp.h "${PCH_SKIP_SOURCE}")

add_idl_headers(xmlparser_idlheader xmlparser.idl)
set_module_type(msxml3 win32dll)
target_link_libraries(msxml3 libxml2 iconv-static uuid wine wine_dll_register zlib)

if(CMAKE_C_COMPILER_ID STREQUAL "Clang")
    target_compile_options(msxml3 PRIVATE -Wno-incompatible-function-pointer-types)
endif()

add_importlibs(msxml3 libxslt urlmon ws2_32 shlwapi bcrypt oleaut32 ole32 user32 msvcrt kernel32 ntdll)
add_dependencies(msxml3 xmlparser_idlheader stdole2) # msxml3_v1.tlb needs stdole2.tlb
add_cd_file(TARGET msxml3 DESTINATION reactos/system32 FOR all)
set_wine_module_FIXME(msxml3) # CORE-5743: No ARRAY_SIZE and CONST_VTABLE
