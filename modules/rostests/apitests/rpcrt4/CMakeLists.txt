
add_executable(rpcrt4_apitest NDRCContext.c testlist.c)

# The test catches the exceptions that rpcrt4 raises, so it gets real SEH the way gdi32's tests do.
set_source_files_properties(NDRCContext.c PROPERTIES COMPILE_DEFINITIONS _USE_NATIVE_SEH)
if(ARCH STREQUAL "i386")
    set_source_files_properties(NDRCContext.c PROPERTIES COMPILE_OPTIONS "--target=i686-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "amd64")
    set_source_files_properties(NDRCContext.c PROPERTIES COMPILE_OPTIONS "--target=x86_64-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "arm64")
    set_source_files_properties(NDRCContext.c PROPERTIES COMPILE_OPTIONS "--target=aarch64-pc-windows-msvc;-fasync-exceptions")
endif()

target_link_libraries(rpcrt4_apitest ${PSEH_LIB})
set_module_type(rpcrt4_apitest win32cui)
add_importlibs(rpcrt4_apitest rpcrt4 msvcrt kernel32)
add_rostests_file(TARGET rpcrt4_apitest)
