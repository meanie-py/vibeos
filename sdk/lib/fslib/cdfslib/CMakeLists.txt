# cdfslib.c  # replaced by Rust (sdk/lib/rust/cdfslib-rust/src/lib.rs)

# Every translation unit is Rust now (cdfslib-rust); the C stays on disk. The target is an
# INTERFACE library over the Rust archive, as vfatxlib's is.
rust_staticlib_variant(cdfslib_rust cdfslib-rust "" TRUE)
add_library(cdfslib INTERFACE)
add_dependencies(cdfslib rust_cdfslib_rust)
target_link_libraries(cdfslib INTERFACE ${cdfslib_rust_LIB})
add_dependencies(cdfslib psdk)
