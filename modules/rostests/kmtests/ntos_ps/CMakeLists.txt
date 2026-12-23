
include_directories(../include)

list(APPEND PSEXITTEB_DRV_SOURCE
    ../kmtest_drv/kmtest_standalone.c
    PsExitTeb_drv.c)

add_library(psexitteb_drv MODULE ${PSEXITTEB_DRV_SOURCE})
set_module_type(psexitteb_drv kernelmodedriver)
kmt_enable_native_seh(psexitteb_drv)
target_link_libraries(psexitteb_drv kmtest_printf ${PSEH_LIB})
add_importlibs(psexitteb_drv ntoskrnl hal)
target_compile_definitions(psexitteb_drv PRIVATE KMT_STANDALONE_DRIVER)
add_rostests_file(TARGET psexitteb_drv)
