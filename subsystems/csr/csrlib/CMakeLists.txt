add_definitions(-D_NTSYSTEM_)

include_directories(${REACTOS_SOURCE_DIR}/sdk/include/reactos/subsys/csr)

# csrlib is all Rust (smss-csrss-rust, csrlib_only): the 16 client Csr* exports are
# libcsrlib_rust.a, which ntdll-cargo links. No cmake target is left (2026-12-12):
# the `csrlib` static library held only a placeholder stub and nothing linked it.
# The .c stay on disk.
#   api.c     — replaced by Rust (smss-csrss-rust/src/csrlib/api.rs)
#   capture.c — replaced by Rust (smss-csrss-rust/src/csrlib/capture.rs)
#   connect.c — replaced by Rust (smss-csrss-rust/src/csrlib/connect.rs)

# Compiles nothing: the flags csrlib's C had, for sdk/lib/rust/ntdll-sys/generate_bindings.sh
# and verify_sizes.py to take from build.ninja. EXCLUDE_FROM_ALL, and nothing links it.
add_library(ntdll_bindgen_flags OBJECT EXCLUDE_FROM_ALL
    ${REACTOS_SOURCE_DIR}/sdk/lib/rust/ntdll-sys/flags_probe.c)
add_dependencies(ntdll_bindgen_flags psdk)
