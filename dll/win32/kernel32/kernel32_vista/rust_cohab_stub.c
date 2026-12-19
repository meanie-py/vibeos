/* kernel32_vista.dll is all Rust (kernel32-vista-rust, with its `dllmain` feature for the
 * entry point); a CMake target needs one TU. DllMain.c stays on disk, uncompiled. */
typedef int kernel32_vista_rust_cohab_placeholder;
