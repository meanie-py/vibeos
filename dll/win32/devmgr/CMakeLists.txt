PROJECT(DEVMGR)

spec2def(devmgr.dll devmgr.spec ADD_IMPORTLIB)

include_directories(
    ${REACTOS_SOURCE_DIR}/sdk/include/reactos/dll
    includes)

# devmgr.dll is Rust: every C++ TU is `port cppapp`'s, in sdk/lib/rust/devmgr-rust, linked by
# sdk/lib/rust/devmgr-cargo (reactos-link). The C++ stays on disk, uncompiled:
# api.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/api_cpp_h.rs)
# properties/advprop.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/advprop_cpp_h.rs)
# properties/devprblm.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/devprblm_cpp_h.rs)
# properties/hwpage.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/hwpage_cpp_h.rs)
# properties/hwresource.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/hwresource_cpp_h.rs)
# properties/misc.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/misc_cpp_h.rs)
# devmgmt/ClassNode.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/ClassNode_cpp_h.rs)
# devmgmt/DeviceNode.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/DeviceNode_cpp_h.rs)
# devmgmt/DeviceView.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/DeviceView_cpp_h.rs)
# devmgmt/MainWindow.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/MainWindow_cpp_h.rs)
# devmgmt/Node.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/Node_cpp_h.rs)
# devmgmt/ResourceNode.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/ResourceNode_cpp_h.rs)
# devmgmt/ResourceTypeNode.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/ResourceTypeNode_cpp_h.rs)
# devmgmt/RootNode.cpp  # replaced by Rust (sdk/lib/rust/devmgr-rust/src/devmgr/RootNode_cpp_h.rs)
include(c_oracle.cmake)  # the pre-flip C as <target>_c: python -m rustconv.c_oracle
# Only the generated C-variadic trampolines still compile, in an OBJECT library whose
# compile the cargo link replays.
add_library(devmgr_shims OBJECT rust_varargs_shim.c)
target_link_libraries(devmgr_shims PRIVATE uuid wine cpprt atl_classes libsetupapi libadvapi32 libshell32 libnewdev libuser32 libgdi32 libcomctl32 libversion libmsvcrt libkernel32 libole32 liboleaut32 libuxtheme libntdll)
target_compile_definitions(devmgr_shims PRIVATE UNICODE _UNICODE)
add_cargo_module(devmgr devmgr-cargo devmgr.dll
    KIND win32dll
    BODY_CRATE devmgr-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS devmgr_shims psdk uuid_sources xdk)
