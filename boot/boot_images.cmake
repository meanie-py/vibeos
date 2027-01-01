## efisys.bin

# EFI platform ID, used in environ/CMakelists.txt for bootmgfw filename naming also.
if(ARCH STREQUAL "amd64")
    set(EFI_PLATFORM_ID "x64")
elseif(ARCH STREQUAL "arm64")
    set(EFI_PLATFORM_ID "aa64")
elseif(NOT ARCH STREQUAL "i386") # user mode only: no loader, no boot media
    message(FATAL_ERROR "Unknown ARCH '" ${ARCH} "', cannot generate a valid UEFI boot filename.")
endif()

if(DEFINED EFI_PLATFORM_ID)
    # uefildr.efi is now a cargo-driven custom_target (no $<TARGET_FILE:>), so
    # reference its known output path. boot_images.cmake is include()'d from
    # boot/CMakeLists.txt, so CMAKE_CURRENT_BINARY_DIR == build-<arch>/boot and
    # the loader lands at freeldr/freeldr/uefildr.efi under it.
    #
    # A command with an OUTPUT, not a bare custom_target: an output-less target runs
    # on EVERY ninja invocation, and the ISO that carries efisys.bin rebuilt after it,
    # so a warm build's ninja-reaffirm could never read no-op ("relinked 2 target(s)"
    # on an otherwise idle tree). The file DEPENDS (both are custom-command outputs
    # with rules) re-run it exactly when the boot sector or the loader changes.
    add_custom_command(
        OUTPUT ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin
        COMMAND native-fatten ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin -format 2880 EFIBOOT
            -boot ${CMAKE_CURRENT_BINARY_DIR}/freeldr/bootsect/fat.bin
            -mkdir EFI -mkdir EFI/BOOT
            -add ${CMAKE_CURRENT_BINARY_DIR}/freeldr/freeldr/uefildr.efi EFI/BOOT/boot${EFI_PLATFORM_ID}.efi
        DEPENDS native-fatten fat uefildr
            ${CMAKE_CURRENT_BINARY_DIR}/freeldr/bootsect/fat.bin
            ${CMAKE_CURRENT_BINARY_DIR}/freeldr/freeldr/uefildr.efi
        VERBATIM)
    add_custom_target(efisys DEPENDS ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin)
endif()

# ISO image EFI boot parameters
set(ISO_EFI_BOOT_PARAMS)

# Create an 'empty' directory (guaranteed to be empty) to be able to add
# arbitrary empty directories to the ISO image using mkisofs.
file(MAKE_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/empty)

# x86 ISOs boot from BOTH firmwares: a BIOS El Torito entry (isoboot.bin, which
# loads freeldr.sys) is the primary, and the EFI entry (efisys.bin, uefildr.efi) is
# the alternate. arm64 is UEFI-only, so its EFI entry is the primary and must NOT
# carry -eltorito-alt-boot (that flag separates a second entry from a first).
# BIOS boot was pruned 2026-05-29 and restored 2026-10-05 for Libreboot/SeaBIOS
# machines; see docs/engineering/bios-boot.md.
set(ISO_BIOS_BOOT_PARAMS)
set(ISO_BIOS_REGTEST_BOOT_PARAMS)
set(_iso_bios FALSE)
if(ARCH STREQUAL "amd64")
    set(_iso_bios TRUE)
    set(_isombr_file  ${CMAKE_CURRENT_BINARY_DIR}/freeldr/bootsect/isombr.bin)
    set(_isoboot_file ${CMAKE_CURRENT_BINARY_DIR}/freeldr/bootsect/isoboot.bin)
    set(_isobtrt_file ${CMAKE_CURRENT_BINARY_DIR}/freeldr/bootsect/isobtrt.bin)
    set(ISO_BIOS_BOOT_PARAMS -eltorito-boot loader/isoboot.bin -no-emul-boot -boot-load-size 4)
    set(ISO_BIOS_REGTEST_BOOT_PARAMS -eltorito-boot loader/isobtrt.bin -no-emul-boot -boot-load-size 4)
endif()
if(DEFINED EFI_PLATFORM_ID)
    set(_efisys_file  ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin) # get_target_property(_efisys_file  efisys  LOCATION)
    if(_iso_bios)
        list(APPEND ISO_EFI_BOOT_PARAMS -eltorito-alt-boot)
    endif()
    list(APPEND ISO_EFI_BOOT_PARAMS -eltorito-platform efi -eltorito-boot loader/efisys.bin -no-emul-boot)
endif()

# isohybrid: an MBR in front of the ISO so a BIOS boots it from a USB stick. Spliced
# into each image target as `${ISO_HYBRID_<name>}`; empty where there is no BIOS boot.
foreach(_img bootcd bootcdregtest livecd hybridcd)
    set(ISO_HYBRID_${_img})
    if(_iso_bios)
        set(ISO_HYBRID_${_img}
            COMMAND native-isohybrid -b ${_isombr_file} -t 0x96 ${REACTOS_BINARY_DIR}/${_img}.iso)
    endif()
endforeach()
set(ISO_HYBRID_DEPENDS)
if(_iso_bios)
    set(ISO_HYBRID_DEPENDS isombr native-isohybrid)
endif()

# Create a mkisofs sort file to specify an explicit ordering for the boot files
# to place them at the beginning of the image (makes ISO image analysis easier).
# See vendor/schilytools/mkisofs/README.sort for more details.
# As the default file sort weight is '0', give the boot files sort weights >= 1.
# Note that it is sad that '-sort' does not work using grafted points, and as a
# result we need in particular to use the boot catalog file "path" mkisofs that
# mkisofs expects, that is, the boot catalog file name is appended to the first
# host-system path listed in the file list, whatever it is, and that does not
# work well if the first item is a graft point (and especially if it's a file
# and not a directory). To fix that, the trick is to use as the first file item
# the empty directory created earlier. This ensures that:
# - the boot catalog file path is meaningful;
# - since its contents are included by mkisofs in the root of the ISO image,
#   using the empty directory ensures that no extra unwanted files are added.
#
set(ISO_SORT_FILE_DATA "\
${CMAKE_CURRENT_BINARY_DIR}/empty/boot.catalog 4
")
if(_iso_bios)
    string(APPEND ISO_SORT_FILE_DATA "${_isoboot_file} 3\n${_isobtrt_file} 2\n")
endif()
if(DEFINED EFI_PLATFORM_ID)
    string(APPEND ISO_SORT_FILE_DATA "${_efisys_file} 1\n")
endif()
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/bootfiles.sort ${ISO_SORT_FILE_DATA})

# ISO image identifier names
set(ISO_MANUFACTURER "ReactOS Project") # For both the publisher and the preparer
set(ISO_VOLNAME      "ReactOS")         # For both the Volume ID and the Volume set ID


# Create user profile directories in the LiveImage
function(add_allusers_profile_dirs _image_filelist _rootdir)
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Music=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Pictures=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Videos=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Favorites=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Documents=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/Public/Templates=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
endfunction()
function(add_user_profile_dirs _image_filelist _rootdir _username)
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Internet Explorer/Quick Launch=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/Network Shortcuts=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/Printer Shortcuts=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Local/Microsoft/Windows/INetCookies=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Local/Microsoft/Windows/INetCache=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Desktop=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Favorites=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Local/Microsoft/Windows/History=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Music=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Pictures=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Videos=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/Start Menu/Programs=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/SendTo=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/AppData/Roaming/Microsoft/Windows/Recent=${CMAKE_CURRENT_BINARY_DIR}/empty\n")

    file(APPEND ${_image_filelist} "${_rootdir}/${_username}/Templates=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
endfunction()


## BootCD
# Create the file list
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/bootcd.cmake.lst "")
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/bootcd.cmake.lst "${CMAKE_CURRENT_BINARY_DIR}/empty\n")

# What a CD holds: 80 minutes, 360000 sectors of 2048 bytes.
set(_cd_bytes 737280000)

# The licence texts every image must hold (bootdata/CMakeLists.txt writes them).
set(_licence_dir ${CMAKE_CURRENT_BINARY_DIR}/bootdata/licenses)

# Same debug-strip pass as livecd below; reactos.cab's files get it before they are packed
# (sdk/cmake/CMakeMacros.cmake).
add_custom_target(bootcd
    COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra strip-cd-media
        --lst ${CMAKE_CURRENT_BINARY_DIR}/bootcd.$<CONFIG>.lst
        --out ${CMAKE_CURRENT_BINARY_DIR}/bootcd.stripped.lst
        --cache ${CMAKE_CURRENT_BINARY_DIR}/stripped
        --objcopy ${CMAKE_OBJCOPY}
    COMMAND native-mkisofs -quiet -o ${REACTOS_BINARY_DIR}/bootcd.iso -iso-level 4
        -publisher ${ISO_MANUFACTURER} -preparer ${ISO_MANUFACTURER} -volid ${ISO_VOLNAME} -volset ${ISO_VOLNAME}
        ${ISO_BIOS_BOOT_PARAMS} ${ISO_EFI_BOOT_PARAMS} -hide boot.catalog
        -sort ${CMAKE_CURRENT_BINARY_DIR}/bootfiles.sort
        -no-cache-inodes -graft-points -path-list ${CMAKE_CURRENT_BINARY_DIR}/bootcd.stripped.lst
    ${ISO_HYBRID_bootcd}
    COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra media-limit ${REACTOS_BINARY_DIR}/bootcd.iso ${_cd_bytes}
    COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra media-licences ${REACTOS_BINARY_DIR}/bootcd.iso ${_licence_dir}
    DEPENDS native-mkisofs ${ISO_HYBRID_DEPENDS}
    VERBATIM)

## BootCDRegTest
# Create the file list
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/bootcdregtest.cmake.lst "")
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/bootcdregtest.cmake.lst "${CMAKE_CURRENT_BINARY_DIR}/empty\n")

add_custom_target(bootcdregtest
    COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra strip-cd-media
        --lst ${CMAKE_CURRENT_BINARY_DIR}/bootcdregtest.$<CONFIG>.lst
        --out ${CMAKE_CURRENT_BINARY_DIR}/bootcdregtest.stripped.lst
        --cache ${CMAKE_CURRENT_BINARY_DIR}/stripped
        --objcopy ${CMAKE_OBJCOPY}
    COMMAND native-mkisofs -quiet -o ${REACTOS_BINARY_DIR}/bootcdregtest.iso -iso-level 4
        -publisher ${ISO_MANUFACTURER} -preparer ${ISO_MANUFACTURER} -volid ${ISO_VOLNAME} -volset ${ISO_VOLNAME}
        ${ISO_BIOS_REGTEST_BOOT_PARAMS} ${ISO_EFI_BOOT_PARAMS} -hide boot.catalog
        -sort ${CMAKE_CURRENT_BINARY_DIR}/bootfiles.sort
        -no-cache-inodes -graft-points -path-list ${CMAKE_CURRENT_BINARY_DIR}/bootcdregtest.stripped.lst
    ${ISO_HYBRID_bootcdregtest}
    COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra media-limit ${REACTOS_BINARY_DIR}/bootcdregtest.iso ${_cd_bytes}
    DEPENDS native-mkisofs ${ISO_HYBRID_DEPENDS}
    VERBATIM)

## LiveCD
# Create the file list
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "")
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "${CMAKE_CURRENT_BINARY_DIR}/empty\n")

# Create TEMP dir
file(APPEND ${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "reactos/TEMP=${CMAKE_CURRENT_BINARY_DIR}/empty\n")

# Create the program directories, which syssetup can't on a read-only medium
foreach(_program_files "Program Files" "Program Files (x86)")
    file(APPEND ${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "${_program_files}/Common Files=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
endforeach()

# Create user profile directories
file(APPEND ${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "ProgramData/Microsoft/Windows/Start Menu/Programs/Startup=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
add_allusers_profile_dirs(${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "Users")
add_user_profile_dirs(${CMAKE_CURRENT_BINARY_DIR}/livecd.cmake.lst "Users" "Default")

# Graft debug-stripped PE twins onto the CD instead of the build binaries:
# the boot set is 70-92% DWARF that the PE loader never maps but freeldr
# streams off the CD at ~2.2MB/s (see docs/engineering/performance-investigation.md).
# The build tree keeps full DWARF — every sym tool reads build-dir binaries.
if(ARCH STREQUAL "arm64" OR ARCH STREQUAL "i386")
    # i386 makes no media: its `livecd` is the dependency list `usermode` is picked from.
    # arm64 boots a FAT ramdisk, not an ISO: qemu/mkramdisk.sh lays this same
    # livecd.$<CONFIG>.lst out into ramdisk.img (tools/ramdisk_tree.py), so here
    # `livecd` only has to BUILD everything the list names. Every add_cd_file(FOR
    # livecd) adds its target as a dependency of this one, exactly as on x86.
    add_custom_target(livecd)
else()
    add_custom_target(livecd
        COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra strip-cd-media
            --lst ${CMAKE_CURRENT_BINARY_DIR}/livecd.$<CONFIG>.lst
            --out ${CMAKE_CURRENT_BINARY_DIR}/livecd.stripped.lst
            --cache ${CMAKE_CURRENT_BINARY_DIR}/stripped
            --objcopy ${CMAKE_OBJCOPY}
        COMMAND native-mkisofs -quiet -o ${REACTOS_BINARY_DIR}/livecd.iso -iso-level 4
            -publisher ${ISO_MANUFACTURER} -preparer ${ISO_MANUFACTURER} -volid ${ISO_VOLNAME} -volset ${ISO_VOLNAME}
            ${ISO_BIOS_BOOT_PARAMS} ${ISO_EFI_BOOT_PARAMS} -hide boot.catalog
            -sort ${CMAKE_CURRENT_BINARY_DIR}/bootfiles.sort
            -no-cache-inodes -graft-points -path-list ${CMAKE_CURRENT_BINARY_DIR}/livecd.stripped.lst
        ${ISO_HYBRID_livecd}
        COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra media-licences ${REACTOS_BINARY_DIR}/livecd.iso ${_licence_dir}
        DEPENDS native-mkisofs ${ISO_HYBRID_DEPENDS}
        VERBATIM)
endif()
# The C GUID reference archives (sdk/cmake/rust-crate-deps.cmake guid_c_reference) ship
# nothing, but guid_libs_fresh reads them, and vibeos-cli builds `livecd`, not ALL: poguid_c,
# ioevent_c and mfuuid_c have no consumer on the media, so nothing else builds them. The
# target is created while sdk/include configures, before boot; later additions still count.
if(TARGET guid_c_references)
    add_dependencies(livecd guid_c_references)
endif()
# Likewise the hard disk boot sectors: tests/qemu/test_loader_fat.py puts them on its disks.
# Defined later (boot/freeldr); CMake resolves the names when it generates.
if(ARCH STREQUAL "amd64")
    add_dependencies(livecd dosmbr fat fat32)
endif()


## HybridCD
# Create the file list
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/hybridcd.cmake.lst "")
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/hybridcd.cmake.lst "${CMAKE_CURRENT_BINARY_DIR}/empty\n")

# Create user profile directories
file(APPEND ${CMAKE_CURRENT_BINARY_DIR}/hybridcd.cmake.lst "livecd/ProgramData/Microsoft/Windows/Start Menu/Programs/Startup=${CMAKE_CURRENT_BINARY_DIR}/empty\n")
add_allusers_profile_dirs(${CMAKE_CURRENT_BINARY_DIR}/hybridcd.cmake.lst "livecd/Users")
add_user_profile_dirs(${CMAKE_CURRENT_BINARY_DIR}/hybridcd.cmake.lst "livecd/Users" "Default")

add_custom_target(hybridcd
    COMMAND native-mkisofs -quiet -o ${REACTOS_BINARY_DIR}/hybridcd.iso -iso-level 4
        -publisher ${ISO_MANUFACTURER} -preparer ${ISO_MANUFACTURER} -volid ${ISO_VOLNAME} -volset ${ISO_VOLNAME}
        ${ISO_BIOS_BOOT_PARAMS} ${ISO_EFI_BOOT_PARAMS} -hide boot.catalog
        -sort ${CMAKE_CURRENT_BINARY_DIR}/bootfiles.sort
        -duplicates-once -no-cache-inodes -graft-points -path-list ${CMAKE_CURRENT_BINARY_DIR}/hybridcd.$<CONFIG>.lst
    ${ISO_HYBRID_hybridcd}
    DEPENDS bootcd livecd ${ISO_HYBRID_DEPENDS}
    VERBATIM)

if(DEFINED EFI_PLATFORM_ID)
    # For things like flashing USB drives, we also add the efi file into efi/boot. The bootcd
    # carries it too: a UEFI install copies it to the system partition from there (setuplib
    # InstallUefiLoaderToPartition).
    # The El Torito EFI image is for CD boot; the arm64 ramdisk's boot.img carries
    # BOOTAA64.EFI itself, and efisys needs the BIOS FAT boot sector arm64 never builds.
    if(ARCH STREQUAL "arm64")
        add_cd_file(TARGET efisys FILE ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin DESTINATION loader NO_CAB NOT_IN_HYBRIDCD FOR bootcd regtest hybridcd)
    else()
        add_cd_file(TARGET efisys FILE ${CMAKE_CURRENT_BINARY_DIR}/efisys.bin DESTINATION loader NO_CAB NOT_IN_HYBRIDCD FOR bootcd regtest livecd hybridcd)
    endif()

    # uefildr is a cargo-driven custom_target (no $<TARGET_FILE:>); pass TARGET
    # for the build dependency AND FILE for the explicit path (same pattern as
    # the efisys add_cd_file above).
    add_cd_file(
        TARGET uefildr
        FILE ${CMAKE_CURRENT_BINARY_DIR}/freeldr/freeldr/uefildr.efi
        DESTINATION efi/boot
        NO_CAB
        NAME_ON_CD boot${EFI_PLATFORM_ID}.efi
        FOR bootcd regtest livecd hybridcd)
endif()
