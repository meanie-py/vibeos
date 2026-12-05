
# mfuuid is Rust: sdk/lib/rust/mfuuid-rust, whose src/defs.rs `tools/codegen guid-lib mfuuid/mfuuid_c --per-object`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja mfuuid_c`); `mfuuid` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libmfuuid.a.
add_library(mfuuid_c STATIC EXCLUDE_FROM_ALL mfuuid.c mfplay.c)
add_dependencies(mfuuid_c psdk wineheaders)
rust_staticlib_variant(mfuuid mfuuid-rust "" TRUE)
add_library(mfuuid STATIC IMPORTED GLOBAL)
set_target_properties(mfuuid PROPERTIES IMPORTED_LOCATION ${mfuuid_LIB})
add_dependencies(mfuuid rust_mfuuid)
