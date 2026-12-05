
# wdmguid is Rust: sdk/lib/rust/wdmguid-rust, generated from the C below by `tools/codegen guid-lib`.
# The C is that generator's input only (`wdmguid_c`, EXCLUDE_FROM_ALL); see guid_data_library.
# The kernel's copy is guids-rust, generated from this same C.
add_library(wdmguid_c STATIC EXCLUDE_FROM_ALL wdmguid.c)
guid_data_library(wdmguid)
