
# mfuuid is Rust: sdk/lib/rust/mfuuid-rust, whose src/defs.rs `tools/codegen guid-lib`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja mfuuid_c`); `mfuuid` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libmfuuid.a.
add_library(mfuuid_c STATIC EXCLUDE_FROM_ALL mfuuid.c mfplay.c)
add_dependencies(mfuuid_c psdk wineheaders)
guid_data_library(mfuuid)
