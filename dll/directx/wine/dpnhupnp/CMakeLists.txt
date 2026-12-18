add_definitions(
    -D__WINESRC__
    -D__ROS_LONG64__)

spec2def(dpnhupnp.dll dpnhupnp.spec)

# main.c is Rust: sdk/lib/rust/dpnhupnp-rust, hand-ported. The .c stays on disk, inert. It used to
# compile here into dpnhupnp_shims, an OBJECT library whose compile the cargo link replayed:
# add_library(dpnhupnp_shims OBJECT main.c)
# target_link_libraries(dpnhupnp_shims PRIVATE wine wine_dll_register wine_dll_canunload dxguid uuid oldnames libole32 libmsvcrt libkernel32 libntdll)
# set_wine_module(dpnhupnp_shims)
# add_dependencies(dpnhupnp_shims wineheaders)
add_cargo_module(dpnhupnp dpnhupnp-cargo dpnhupnp.dll
    KIND win32dll
    BODY_CRATE dpnhupnp-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk uuid_sources)
