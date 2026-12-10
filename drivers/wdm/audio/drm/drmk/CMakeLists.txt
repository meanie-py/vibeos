add_definitions(-DBUILDING_DRMK)
spec2def(drmk.sys drmk.spec ADD_IMPORTLIB)

# drmk.sys is linked by cargo: sdk/lib/rust/drmk-cargo (reactos-link).
# stubs.cpp (seven UNIMPLEMENTED stubs) is Rust since 2026-12-10: sdk/lib/rust/drmk-rust,
# hand-ported. The .cpp stays on disk per the never-delete rule; nothing here compiles C.
add_cargo_module(drmk drmk-cargo drmk.sys
    KIND kernelmodedriver
    BODY_CRATE drmk-rust
    DESTINATION reactos/system32/drivers
    EXTRA_DEPENDS psdk)
