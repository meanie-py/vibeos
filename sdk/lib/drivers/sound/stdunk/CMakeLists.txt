# cunknown.cpp is Rust (stdunk-rust, hand-ported; the .cpp stays on disk, inert). It defines
# the same 14 Itanium symbols, vtable and layout the C++ object did, for ac97/cmipci's C++.
# The target is an INTERFACE library over the Rust archive (`cargo-cell --interface`).
rust_staticlib_variant(stdunk_rust stdunk-rust "" TRUE)
# add_library(stdunk cunknown.cpp)  # replaced by Rust (sdk/lib/rust/stdunk-rust/src/lib.rs)
add_library(stdunk INTERFACE)
add_dependencies(stdunk rust_stdunk_rust)
target_link_libraries(stdunk INTERFACE ${stdunk_rust_LIB})
add_dependencies(stdunk xdk)
