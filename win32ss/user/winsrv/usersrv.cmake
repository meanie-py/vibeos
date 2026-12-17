
include_directories(usersrv)

list(APPEND USERSRV_SOURCE
    # --- Rust cohabitation (winsrv-rust/src/usersrv/) ---------------
    # All 4 usersrv .c are replaced by Rust; libwinsrv_rust.a provides
    # the symbols (pulled via the winsrv.def export roots). The .c stay
    # on disk — never delete the C. usersrv_rust_stub.c keeps the static
    # library a valid (non-empty) TU.
    # usersrv/usersrv_rust_stub.c  # a placeholder TU for the retired usersrv target
    # usersrv/harderror.c   — replaced by Rust (winsrv-rust/src/usersrv/harderror.rs)
    # usersrv/init.c        — replaced by Rust (winsrv-rust/src/usersrv/init.rs)
    # usersrv/register.c    — replaced by Rust (winsrv-rust/src/usersrv/register.rs)
    # usersrv/shutdown.c    — replaced by Rust (winsrv-rust/src/usersrv/shutdown.rs)
    # usersrv/usersrv.rc
    usersrv/usersrv.h)

# No usersrv target: every TU is Rust (winsrv-rust/src/usersrv/), linked into winsrv.dll
# by winsrv-cargo. libusersrv.a held only a placeholder stub and nothing linked it
# (2026-12-12).
