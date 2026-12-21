
list(APPEND LIBCNTPT_MISC_SOURCE
    misc/fltused.c
)

if(ARCH STREQUAL "i386")
    list(APPEND LIBCNTPR_ASM_SOURCE
        misc/i386/readcr4.S
    )
endif()

list(APPEND CRT_MISC_SOURCE
    ${LIBCNTPT_MISC_SOURCE}
    misc/__crt_MessageBoxA.c
    misc/amsg.c
    misc/assert.c
    misc/crt_init.c
    misc/dbgrpt.cpp
    misc/environ.c
    misc/getargs.c
    misc/i10output.c
    misc/initterm.c
    misc/lock.c
    misc/purecall.c
    misc/stubs.c
    misc/tls.c
)

# getopt is all Rust (getopt-rust, `rustconv port`); the C stays on disk. An INTERFACE
# library over the Rust archive, which also defines warnx (a varargs-rust va_entry! thunk,
# getopt-rust/src/va_entries.rs; rust_varargs_shim.c and its getopt_varargs OBJECT library
# until 2026-12-21).
# add_library(getopt misc/getopt.c)  # replaced by Rust (sdk/lib/rust/getopt-rust/src/getopt/getopt.rs)
rust_staticlib_variant(getopt_rust getopt-rust "" TRUE)
add_library(getopt INTERFACE)
add_dependencies(getopt rust_getopt_rust)
target_link_libraries(getopt INTERFACE ${getopt_rust_LIB})
