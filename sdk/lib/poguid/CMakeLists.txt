
# Only the kernel uses these, and it takes them from guids-rust, which `tools/codegen guid-lib`
# generates from this C. So the C is that generator's input only, built on demand.
add_library(poguid_c STATIC EXCLUDE_FROM_ALL poguid.c)
add_dependencies(poguid_c psdk)
guid_c_reference(poguid_c)
