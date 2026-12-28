
# Console Configuration library
add_subdirectory(concfg)

include_directories(
    ${REACTOS_SOURCE_DIR}/sdk/include/reactos/subsys
    ${REACTOS_SOURCE_DIR}/win32ss/include)

spec2def(winsrv.dll winsrv.spec)

# The components' include dirs and defines (consrv + usersrv are all Rust, in
# winsrv-rust; neither has a cmake target any more).
include(consrv.cmake)
include(usersrv.cmake)

# CARGO-DRIVEN LINK + PARTIAL Rust flip (winsrv-rust). winsrv.dll's link is now
# driven by cargo (winsrv-cargo → reactos-link ModuleKind::Win32Dll, subsystem
# console:5.01) instead of cmake add_library(MODULE) — the seventh (and last of
# the SMSS/CSRSS spine) of OUR translated spine binaries moved cmake→cargo
# (after lsass + userinit + winlogon + services + smss + csrsrv). init.c is
# flipped to Rust (winsrv-rust, winsrv_dll_only: ShutdownSettings + GetTimeouts
# + DllMain); libwinsrv_rust.a is now built by cargo (.rust_staticlib) — the
# cmake add_custom_command that used to build it is retired.
#
# Axis B: no component lib<x>.a and no import lib<dll>.a is reused here: the 8
# import libs are self-hosted from each .spec via .import_lib. consrv and usersrv
# are all Rust and have no cmake target (2026-12-12); concfg's target stays for
# console.dll.

# The link reads no cmake-built winsrv library (winsrv-cargo/build.rs, `.static_libs(&[])`), so none
# is an input here: libconcfg_rust.a stayed listed after the link had dropped it, and every change
# of its bytes rebuilt winsrv for nothing. psdk and xdk: the generated headers come first.
add_cargo_module(winsrv winsrv-cargo winsrv.dll
    KIND win32dll
    BODY_CRATE winsrv-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk xdk)
