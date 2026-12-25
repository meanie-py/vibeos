
PROJECT(SHELL)

add_definitions(-DUNICODE -D_UNICODE)

list(APPEND SOURCE
    # CSearchBar.cpp  # replaced by Rust (sdk/lib/rust/shellfind-rust/src/shellfind/CSearchBar_cpp_h.rs)
    # CFindFolder.cpp  # replaced by Rust (sdk/lib/rust/shellfind-rust/src/shellfind/CFindFolder_cpp_h.rs)
    rust_cohab_stub.cpp
    shellfind.h)

# Every translation unit is Rust now (shellfind-rust, `rustconv port`); the C stays on
# disk. The target keeps a stub TU and links the Rust archive.
rust_staticlib_variant(shellfind_rust shellfind-rust "" TRUE)
add_library(shellfind OBJECT ${SOURCE})
add_dependencies(shellfind rust_shellfind_rust)
target_link_libraries(shellfind PRIVATE ${shellfind_rust_LIB})
target_link_libraries(shellfind PRIVATE atl_classes)

if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    target_compile_options(shellfind PRIVATE -Wno-unused-but-set-variable)
endif()

add_pch(shellfind shellfind.h SOURCE)
add_dependencies(shellfind psdk)
