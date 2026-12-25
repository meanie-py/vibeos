
# libwine is Rust (sdk/lib/rust/wine-rust); the C stays on disk. Its four C-variadic entry
# points are va_entry! thunks (wine-rust/src/va_entries.rs; rust_varargs_shim.c until
# 2026-12-21), so no C is compiled: wine, wine_dll_register and wine_dll_canunload are
# INTERFACE names over the Rust archives, for their CMake consumers.
# config.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/config.rs)
# debug_ros.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/debug.rs, with debug.c)
# loader.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/loader.rs)
# path.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/path.rs)
# register.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/register.rs + guids.rs)
# isinf.c, isfinite.c, isnan.c compile to nothing here (msvcrt has all three), so they
# have no Rust counterpart and nothing to build.
# ${REACTOS_SOURCE_DIR}/sdk/lib/crt/string/wctype.c -- replaced by Rust: its one shipped
# reader is kernel32, whose get_char_typeW reads kernel32-rust string/wine_wctype_table.rs
# (`tools/codegen wine-wctype`, byte-identical to the C object on all three arches).
#    string.c implements _stricmp, already shipped with crt

rust_staticlib_variant(wine_rust wine-rust "" TRUE)
rust_staticlib_variant(wine_dll_register_rust wine-dll-register-rust "" TRUE)
rust_staticlib_variant(wine_dll_canunload_rust wine-dll-canunload-rust "" TRUE)

add_library(wine INTERFACE)
add_dependencies(wine rust_wine_rust)
target_link_libraries(wine INTERFACE ${wine_rust_LIB})

# loader.c  # replaced by Rust (sdk/lib/rust/wine-rust/src/loader.rs). wineldr has no C
# left: it is an INTERFACE name for the Rust staticlib, for its CMake consumers (oleaut32).
add_library(wineldr INTERFACE)
add_dependencies(wineldr rust_wine_rust)
target_link_libraries(wineldr INTERFACE ${wine_rust_LIB})

# dll_register.c  # replaced by Rust (sdk/lib/rust/wine-dll-register-rust/src/lib.rs)
add_library(wine_dll_register INTERFACE)
add_dependencies(wine_dll_register rust_wine_dll_register_rust rust_wine_rust)
target_link_libraries(wine_dll_register INTERFACE ${wine_dll_register_rust_LIB} ${wine_rust_LIB})

# dll_canunload.c  # replaced by Rust (sdk/lib/rust/wine-dll-canunload-rust/src/lib.rs)
add_library(wine_dll_canunload INTERFACE)
add_dependencies(wine_dll_canunload rust_wine_dll_canunload_rust rust_wine_rust)
target_link_libraries(wine_dll_canunload INTERFACE ${wine_dll_canunload_rust_LIB} ${wine_rust_LIB})
