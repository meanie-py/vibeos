
# dxguid is Rust: sdk/lib/rust/dxguid-rust, whose src/defs.rs `tools/codegen guid-lib`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja dxguid_c`); `dxguid` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libdxguid.a.
add_library(dxguid_c STATIC EXCLUDE_FROM_ALL dxguid-mingw.c)
add_dependencies(dxguid_c psdk)
guid_data_library(dxguid)

# dx10guid is Rust: sdk/lib/rust/dx10guid-rust, generated from the C below by `tools/codegen guid-lib`.
# The C is that generator's input only (`dx10guid_c`, EXCLUDE_FROM_ALL); see guid_data_library.
add_library(dx10guid_c STATIC EXCLUDE_FROM_ALL dx10guid.c)
add_dependencies(dx10guid_c psdk d3d_idl_headers)
guid_data_library(dx10guid)
