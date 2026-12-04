
add_subdirectory(bootsect)
add_subdirectory(fdebug)
add_subdirectory(freeldr)
# installfreeldr bin2c's bootsect's fat.bin/fat32.bin, which only i386/amd64 build
# (bootsect/CMakeLists.txt); on arm64 its `DEPENDS fat` named no target and ninja saw
# a self-dependency cycle on its generated FAT source, so it never built there.
if(ARCH STREQUAL "i386" OR ARCH STREQUAL "amd64")
    add_subdirectory(install)
endif()
