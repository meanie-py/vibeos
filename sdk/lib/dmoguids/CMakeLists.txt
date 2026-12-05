
# dmoguids is Rust: sdk/lib/rust/dmoguids-rust, whose src/defs.rs `tools/codegen guid-lib`
# generates from the C below. The C is that generator's input and nothing else, so it is built on
# demand only (`ninja dmoguids_c`); `dmoguids` (consumers link and depend on it as before) is the Rust
# archive, at the path the C one had, libdmoguids.a.
add_library(dmoguids_c STATIC EXCLUDE_FROM_ALL dmoguids.c)
add_dependencies(dmoguids_c psdk)
guid_data_library(dmoguids)
