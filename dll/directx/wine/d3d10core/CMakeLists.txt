add_definitions(
    -D__WINESRC__
    -D__ROS_LONG64__)

spec2def(d3d10core.dll d3d10core.spec ADD_IMPORTLIB)

# d3d10core_main.c is Rust: sdk/lib/rust/d3d10core-rust, hand-ported. The .c stays on disk, inert. It used to
# compile here into d3d10core_shims, an OBJECT library whose compile the cargo link replayed:
# add_library(d3d10core_shims OBJECT d3d10core_main.c)
# target_link_libraries(d3d10core_shims PRIVATE wine dxguid dx10guid uuid libd3d11 libdxgi libmsvcrt libkernel32 libntdll)
# target_compile_definitions(d3d10core_shims PRIVATE UNICODE _UNICODE)
# set_wine_module(d3d10core_shims)
# add_dependencies(d3d10core_shims wineheaders d3d_idl_headers)
add_cargo_module(d3d10core d3d10core-cargo d3d10core.dll
    KIND win32dll
    BODY_CRATE d3d10core-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk d3d_idl_headers uuid_sources)
