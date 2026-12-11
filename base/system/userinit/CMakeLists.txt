# FULL flip + CARGO-DRIVEN LINK. Both userinit .c files are replaced by Rust
# (userinit-rust), and the userinit.exe LINK is now driven by cargo
# (userinit-cargo → reactos-link ModuleKind::Win32Exe) instead of cmake
# add_executable — the second of OUR translated spine binaries moved cmake→cargo
# (after lsass). userinit.exe is the post-login shell launcher (winlogon →
# userinit → explorer.exe), so `shell ready` proves the cargo-linked userinit
# runs. Keep both .c on disk (never delete the C — translation philosophy).

# userinit.rc is LOAD-BEARING (application manifest + IDB_ROSLOGO logo bitmaps +
# localized dialogs), so unlike lsass it cannot be omitted. userinit-cargo compiles
# it in-cargo through reactos-link's .rc(); there is no cmake resource target and
# no committed .res.

# The CRT statics + libwine.a the cargo link reuses live in sdk/lib,
# which configure after base/, so DEPENDS on their .a FILE paths for
# parallel-build ordering. The 7 import libs are generated in-cargo from .spec.

add_cargo_module(userinit userinit-cargo userinit.exe
    KIND win32exe
    BODY_CRATE userinit-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk)
