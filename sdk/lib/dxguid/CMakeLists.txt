
# dxguid is Rust: sdk/lib/rust/dxguid-rust, whose src/defs.rs `tools/codegen guid-lib dxguid/dxguid_c --per-object`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja dxguid_c`); `dxguid` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libdxguid.a.
add_library(dxguid_c STATIC EXCLUDE_FROM_ALL dxguid-mingw.c)
add_dependencies(dxguid_c psdk)
rust_staticlib_variant(dxguid dxguid-rust "" TRUE)
add_library(dxguid STATIC IMPORTED GLOBAL)
set_target_properties(dxguid PROPERTIES IMPORTED_LOCATION ${dxguid_LIB})
add_dependencies(dxguid rust_dxguid)

add_library(dx10guid dx10guid.c)
add_dependencies(dx10guid psdk d3d_idl_headers)
