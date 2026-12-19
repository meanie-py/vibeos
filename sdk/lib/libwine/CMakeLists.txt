
# libwine is Rust (sdk/lib/rust/wine-rust); the C stays on disk. Only the four C-variadic
# entry points stay C, in rust_varargs_shim.c (stable Rust cannot define one).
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
list(APPEND SOURCE
    rust_varargs_shim.c
)

rust_staticlib_variant(wine_rust wine-rust "" TRUE)
rust_staticlib_variant(wine_dll_register_rust wine-dll-register-rust "" TRUE)
rust_staticlib_variant(wine_dll_canunload_rust wine-dll-canunload-rust "" TRUE)

add_library(wine ${SOURCE})
add_dependencies(wine rust_wine_rust)
target_link_libraries(wine ${wine_rust_LIB})
add_dependencies(wine psdk)
target_compile_definitions(wine PRIVATE __WINESRC__ _WINE)
target_include_directories(wine BEFORE PRIVATE ${REACTOS_SOURCE_DIR}/sdk/include/wine)

add_library(wineldr rust_cohab_stub.c)  # loader.c: replaced by Rust (wine-rust/src/loader.rs)
add_dependencies(wineldr rust_wine_rust)
target_link_libraries(wineldr ${wine_rust_LIB})
add_dependencies(wineldr xdk)
target_compile_definitions(wineldr PRIVATE __WINESRC__)
target_include_directories(wineldr BEFORE PRIVATE ${REACTOS_SOURCE_DIR}/sdk/include/wine)

# dll_register.c  # replaced by Rust (sdk/lib/rust/wine-dll-register-rust/src/lib.rs)
add_library(wine_dll_register ${SOURCE})
add_dependencies(wine_dll_register rust_wine_dll_register_rust rust_wine_rust)
target_link_libraries(wine_dll_register ${wine_dll_register_rust_LIB} ${wine_rust_LIB})
add_dependencies(wine_dll_register psdk)
target_compile_definitions(wine_dll_register PRIVATE __WINESRC__ _WINE)
target_include_directories(wine_dll_register BEFORE PRIVATE ${REACTOS_SOURCE_DIR}/sdk/include/wine)

# dll_canunload.c  # replaced by Rust (sdk/lib/rust/wine-dll-canunload-rust/src/lib.rs)
add_library(wine_dll_canunload ${SOURCE})
add_dependencies(wine_dll_canunload rust_wine_dll_canunload_rust rust_wine_rust)
target_link_libraries(wine_dll_canunload ${wine_dll_canunload_rust_LIB} ${wine_rust_LIB})
add_dependencies(wine_dll_canunload psdk)
target_compile_definitions(wine_dll_canunload PRIVATE __WINESRC__ _WINE)
target_include_directories(wine_dll_canunload BEFORE PRIVATE ${REACTOS_SOURCE_DIR}/sdk/include/wine)
