
add_subdirectory(bootsect)
add_subdirectory(fdebug)
# i386 is user mode only: its loader is gone, fdebug and installfreeldr are 32-bit programs.
if(NOT ARCH STREQUAL "i386")
    add_subdirectory(freeldr)
endif()
# installfreeldr bin2c's bootsect's fat.bin/fat32.bin, which only i386/amd64 build
# (bootsect/CMakeLists.txt); on arm64 its `DEPENDS fat` named no target and ninja saw
# a self-dependency cycle on its generated FAT source, so it never built there.
if(ARCH STREQUAL "i386" OR ARCH STREQUAL "amd64")
    add_subdirectory(install)
endif()
