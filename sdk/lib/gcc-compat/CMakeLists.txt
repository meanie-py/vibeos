
include_directories(
    ${REACTOS_SOURCE_DIR}/sdk/lib/crt/include)

# Every C file here is Rust now (sdk/lib/rust/gcc-compat-rust); they stay on disk:
# __mingw_vsprintf.c  # replaced by Rust (sdk/lib/rust/gcc-compat-rust/src/mingw_vsprintf.rs)
# StringCchCopyNA.c  # replaced by Rust (sdk/lib/rust/gcc-compat-rust/src/string_cch_copy_na.rs)
# guard_check_icall.c  # replaced by Rust (sdk/lib/rust/gcc-compat-rust/src/guard_check_icall.rs)
# ucrt_compat.c  # replaced by Rust (sdk/lib/rust/gcc-compat-rust/src/ucrt_compat.rs)
# rand_s.c  # replaced by Rust (sdk/lib/rust/gcc-compat-rust/src/rand_s.rs, feature `rand_s`)
# The cargo cells that link this library take the Rust as engine:crate:gcc-compat-rust.
list(APPEND SOURCE
    rust_cohab_stub.c)

# __throw_out_of_range_fmt is a GCC libstdc++ internal function, not needed for Clang/libc++
if(NOT CMAKE_C_COMPILER_ID STREQUAL "Clang")
    list(APPEND SOURCE __throw_out_of_range_fmt.cpp)
endif()

# msvcrt has no rand_s before NT6, so the Rust supplies it (its `rand_s` feature) below that.
if(DLL_EXPORT_VERSION LESS 0x600)
    rust_staticlib_variant(gcc_compat_rust gcc-compat-rust "" TRUE)
else()
    rust_staticlib_variant(gcc_compat_rust gcc-compat-rust "" FALSE)
endif()

add_library(stdc++compat ${SOURCE})
add_dependencies(stdc++compat rust_gcc_compat_rust)
target_link_libraries(stdc++compat ${gcc_compat_rust_LIB})
if(NOT CMAKE_C_COMPILER_ID STREQUAL "Clang")
    set_target_cpp_properties(stdc++compat WITH_EXCEPTIONS)
    target_link_libraries(stdc++compat libmsvcrt cppstl)
    # Note: linking with cppstl prevents -nostdinc from being added for C++ files
    target_compile_definitions(stdc++compat PRIVATE "$<$<COMPILE_LANGUAGE:CXX>:PAL_STDCPP_COMPAT>" _CRT_DECLARE_NONSTDC_NAMES=1)
else()
    # libc++ threading uses Vista+ APIs (SRW locks, condition variables)
    target_link_libraries(stdc++compat libmsvcrt libkernel32_vista)
endif()
add_dependencies(stdc++compat xdk)
