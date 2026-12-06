
# wine2ros.c  # replaced by Rust (sdk/lib/rust/wine2ros-rust/src/wine2ros/wine2ros.rs)
# Every translation unit is Rust now (wine2ros-rust, `rustconv port`); the C stays on
# disk. The target is an INTERFACE library over the Rust archive (`cargo-cell --interface`).
rust_staticlib_variant(wine2ros_rust wine2ros-rust "" TRUE)
add_library(wine2ros INTERFACE)
add_dependencies(wine2ros rust_wine2ros_rust)
target_link_libraries(wine2ros INTERFACE ${wine2ros_rust_LIB})
add_dependencies(wine2ros psdk)
target_include_directories(wine2ros INTERFACE ${REACTOS_SOURCE_DIR}/sdk/lib/wine2ros)
