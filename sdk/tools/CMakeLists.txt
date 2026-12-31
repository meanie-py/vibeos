
function(add_host_tool _tool)
    add_executable(${_tool} ${ARGN})
    set_target_properties(${_tool} PROPERTIES RUNTIME_OUTPUT_DIRECTORY ${TOOLS_FOLDER})
endfunction()

function(add_host_module _module)
    add_library(${_module} MODULE ${ARGN})
    set_target_properties(${_module} PROPERTIES LIBRARY_OUTPUT_DIRECTORY ${TOOLS_FOLDER})
endfunction()

add_host_tool(bin2c bin2c.c)
add_host_tool(geninc geninc/geninc.c)

add_host_tool(obj2bin obj2bin/obj2bin.c)
target_link_libraries(obj2bin PRIVATE host_includes)

# spec2def is Rust (tools/spec2def). spec2def/spec2def.c stays only as the reference its
# oracle grades the port against (`spec2def-oracle`, byte equality on every invocation).
# Its own target dir, so host-tools never shares cargo's lock with a lane's dev builds.
set(_spec2def_target ${CMAKE_CURRENT_BINARY_DIR}/spec2def-cargo)
file(GLOB_RECURSE _spec2def_srcs CONFIGURE_DEPENDS ${CMAKE_SOURCE_DIR}/tools/spec2def/src/*.rs)
add_custom_command(
    OUTPUT ${TOOLS_FOLDER}/spec2def${CMAKE_EXECUTABLE_SUFFIX}
    COMMAND cargo build --release --locked --offline --quiet --bin spec2def
            --manifest-path ${CMAKE_SOURCE_DIR}/tools/spec2def/Cargo.toml
            --target-dir ${_spec2def_target}
    COMMAND ${CMAKE_COMMAND} -E copy ${_spec2def_target}/release/spec2def${CMAKE_EXECUTABLE_SUFFIX}
            ${TOOLS_FOLDER}/spec2def${CMAKE_EXECUTABLE_SUFFIX}
    DEPENDS ${RUST_TOOLCHAIN_INPUTS} ${_spec2def_srcs}
            ${CMAKE_SOURCE_DIR}/tools/spec2def/Cargo.toml
            ${CMAKE_SOURCE_DIR}/tools/spec2def/Cargo.lock
    COMMENT "cargo: spec2def"
    VERBATIM)
add_custom_target(spec2def ALL DEPENDS ${TOOLS_FOLDER}/spec2def${CMAKE_EXECUTABLE_SUFFIX})
add_host_tool(utf16le utf16le/utf16le.cpp)

add_subdirectory(asmpp)
add_subdirectory(cabman)
add_subdirectory(fatten)
add_subdirectory(hhpcomp)
add_subdirectory(hpp)
add_subdirectory(isohybrid)
add_subdirectory(kbdtool)
if(ARCH STREQUAL "i386")
    add_subdirectory(log2lines)
endif()
add_subdirectory(mkhive)
add_subdirectory(mkisofs)
add_subdirectory(mkshelllink)
if(ARCH STREQUAL "i386")
    add_subdirectory(rsym)
endif()
add_subdirectory(txt2nls)
add_subdirectory(unicode)
add_subdirectory(widl)
add_subdirectory(wpp)
add_subdirectory(xml2sdb)

if ((ARCH STREQUAL "amd64") AND (TARGET_COMPILER_ID STREQUAL "GNU"))
    add_subdirectory(gcc_plugin_seh)
endif()

if (TARGET_BUILD_TYPE)
    # Silence warning about unused variable
endif()

add_host_tool(pefixup pefixup.c)
if (ARCH STREQUAL "amd64" OR ARCH STREQUAL "arm64")
    target_compile_definitions(pefixup PRIVATE _TARGET_PE64)
endif()
target_link_libraries(pefixup PRIVATE host_includes)
