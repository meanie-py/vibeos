
include(boot_images.cmake)

add_subdirectory(bootdata)
if(NOT ARCH STREQUAL "i386")
    add_subdirectory(freeldr)
    add_subdirectory(rtl)
endif()

add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/remaster.cmd DESTINATION loader NO_CAB FOR bootcd)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/remaster.sh DESTINATION loader NO_CAB FOR bootcd)
