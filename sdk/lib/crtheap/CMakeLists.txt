# The C heap shims. Shipped shcore links their Rust port (sdk/lib/rust/crtheap-rust); this
# library is the shcore_c oracle's (dll/win32/shcore/c_oracle.cmake).

add_library(crtheap STATIC
    _msize.c
    _recalloc.c
    calloc.c
    free.c
    malloc.c
    realloc.c
)

target_compile_definitions(crtheap PRIVATE
    _CRTBLD
)

add_dependencies(crtheap xdk)
