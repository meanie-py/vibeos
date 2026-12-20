
list(APPEND INF_FILES
    audio.inf
    battery.inf
    bda.inf
    bth.inf
    c_image.inf
    display.inf
    fdc.inf
    flpydisk.inf
    hal.inf
    input.inf
    keyboard.inf
    ks.inf
    kscaptur.inf
    legcydrv.inf
    machine.inf
    monitor.inf
    msmouse.inf
    ndisuio.inf
    NET_NIC.inf
    nettcpip.inf
    ports.inf
    scsi.inf
    shortcuts.inf
    unknown.inf
    usb.inf
    usbport.inf
    volume.inf
    wdmaudio.inf
    wmiacpi.inf)

list(APPEND UTF8_INF_FILES
    defltwk.inf
    font.inf
    intl.inf
    layout.inf)

# module name is used for a custom target creation, so we can put any unique name here
add_driver_inf(media_inf ${INF_FILES})

# hdc.inf binds the IDE/SATA controllers for GUI setup. Upstream's rows install pciide (the new
# ATA stack); our default storage driver is uniata (drivers/storage/ide/CMakeLists.txt,
# VIBEOS_ATA_STACK off), and the controller must keep the driver text setup and the
# CriticalDeviceDatabase gave it. Otherwise the installed system's second boot puts pciide on
# the PCI function while uniata legacy-probes the same controller, and on AHCI (q35, every
# real PCH) the disk never starts.
set(_hdc_in ${CMAKE_CURRENT_SOURCE_DIR}/hdc.inf)
if(NOT VIBEOS_ATA_STACK)
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${_hdc_in})
    file(READ ${_hdc_in} _hdc)
    string(REPLACE "=PciIde_Inst," "=UniAta_Inst," _hdc "${_hdc}")
    string(REPLACE "=Atapi_Inst, *PNP0600" "=UniAta_Inst, *PNP0600" _hdc "${_hdc}")
    if(_hdc MATCHES "=PciIde_Inst,")
        message(FATAL_ERROR "hdc.inf: a controller row still installs pciide in a uniata build")
    endif()
    # file(READ) drops hdc.inf's CRs; CRLF puts them back (byte-identical to the source's
    # substitution). The INF has no '@', so @ONLY substitutes nothing else.
    file(CONFIGURE OUTPUT ${CMAKE_CURRENT_BINARY_DIR}/uniata/hdc.inf CONTENT "${_hdc}"
         @ONLY NEWLINE_STYLE CRLF)
    set(_hdc_in ${CMAKE_CURRENT_BINARY_DIR}/uniata/hdc.inf)
endif()
utf16le_convert(${_hdc_in} ${CMAKE_CURRENT_BINARY_DIR}/hdc.inf)
add_custom_target(hdc_inf_file DEPENDS ${CMAKE_CURRENT_BINARY_DIR}/hdc.inf)
add_cd_file(FILE ${CMAKE_CURRENT_BINARY_DIR}/hdc.inf TARGET hdc_inf_file DESTINATION reactos/inf FOR all)

foreach(item ${UTF8_INF_FILES})
    add_cd_file(FILE "${CMAKE_CURRENT_SOURCE_DIR}/${item}" DESTINATION reactos/inf FOR all)
endforeach(item)

add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/syssetup.inf DESTINATION reactos/inf FOR all)
