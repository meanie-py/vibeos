function(add_d3dx10_forwarder VERSION)
    set(_target d3dx10_${VERSION})

    spec2def(${_target}.dll ${_target}.spec ADD_IMPORTLIB)

    # ${_target}_main.c is Rust: sdk/lib/rust/${_target}-rust, hand-ported. Its only code is
    # D3DX10CheckVersion; every other export forwards to d3dx10_43 or is a spec stub. The .c
    # stays on disk, inert. The C used to compile here into ${_target}_shims, an OBJECT library
    # whose compile the cargo link replayed:
    # add_library(${_target}_shims OBJECT ${REACTOS_SOURCE_DIR}/dll/directx/wine/${_target}/${_target}_main.c)
    # target_link_libraries(${_target}_shims PRIVATE wine libmsvcrt libkernel32 libntdll)
    # target_compile_definitions(${_target}_shims PRIVATE __WINESRC__ __ROS_LONG64__)
    # target_include_directories(${_target}_shims BEFORE PRIVATE
    #     ${REACTOS_SOURCE_DIR}/sdk/include/wine ${REACTOS_BINARY_DIR}/sdk/include/wine
    #     ${CMAKE_CURRENT_BINARY_DIR})
    # add_dependencies(${_target}_shims wineheaders d3d_idl_headers)
    add_cargo_module(${_target} ${_target}-cargo ${_target}.dll
    KIND win32dll
    BODY_CRATE ${_target}-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk)
endfunction()
