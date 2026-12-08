
# ioevent is Rust: sdk/lib/rust/ioevent-rust, generated from the C below by `tools/codegen guid-lib`.
# The C is that generator's input only (`ioevent_c`, EXCLUDE_FROM_ALL); see guid_data_library.
# The kernel's copy is guids-rust, generated from this same C.
add_library(ioevent_c STATIC EXCLUDE_FROM_ALL ioevent.c)
add_dependencies(ioevent_c xdk)
guid_data_library(ioevent)
