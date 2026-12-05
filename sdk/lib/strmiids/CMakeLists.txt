
# strmiids is Rust: sdk/lib/rust/strmiids-rust, whose src/defs.rs `tools/codegen guid-lib`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja strmiids_c`); `strmiids` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libstrmiids.a.
add_library(strmiids_c STATIC EXCLUDE_FROM_ALL strmiids.c evr.c)
add_dependencies(strmiids_c psdk)
guid_data_library(strmiids)
