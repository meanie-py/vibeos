
add_executable(rpcrt4_apitest NDRCContext.c testlist.c)
target_link_libraries(rpcrt4_apitest ${PSEH_LIB})
set_module_type(rpcrt4_apitest win32cui)
add_importlibs(rpcrt4_apitest rpcrt4 msvcrt kernel32)
add_rostests_file(TARGET rpcrt4_apitest)
