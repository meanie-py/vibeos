
include_directories(BEFORE ${REACTOS_SOURCE_DIR}/sdk/include/wine)
# Without USE_WINE_TODOS, what Wine's own dwrite fails is reported as our failure.
add_compile_definitions(USE_WINE_TODOS WINETEST_USE_DBGSTR_LONGLONG CONST_VTABLE)

list(APPEND SOURCE
    analyzer.c
    font.c
    layout.c
    resource.rc)

add_executable(dwrite_winetest ${SOURCE})

if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    target_compile_options(dwrite_winetest PRIVATE -Wno-sequence-point -Wno-discarded-qualifiers)
endif()

target_link_libraries(dwrite_winetest winetestlib uuid dxguid)
add_importlibs(dwrite_winetest ole32 gdi32 kernel32_vista dwrite user32 msvcrt kernel32 ntdll)
set_module_type(dwrite_winetest win32cui)
add_rostests_file(TARGET dwrite_winetest)
