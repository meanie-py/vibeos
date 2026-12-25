add_subdirectory(ncftp)
add_subdirectory(netreg)
add_subdirectory(niclist)
add_subdirectory(roshttpd)
# A driver, despite its place; i386 is user mode only.
if(NOT ARCH STREQUAL "i386")
    add_subdirectory(tditest)
endif()
