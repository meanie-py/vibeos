# nettest.exe is all Rust (nettest-rust, hand-ported) and cargo links it:
# sdk/lib/rust/nettest-cargo (reactos-link).
# The C stays on disk, uncompiled:
# nettest.c  # replaced by Rust (sdk/lib/rust/nettest-rust/src/lib.rs)
add_cargo_module(nettest nettest-cargo nettest.exe
    KIND win32exe
    BODY_CRATE nettest-rust
    DESTINATION reactos/system32)
