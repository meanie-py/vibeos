
add_subdirectory(packages)

# Common hives

add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/txtsetup.sif DESTINATION reactos NO_CAB FOR bootcd regtest)

add_custom_target(converted_caroots_inf DEPENDS ${CMAKE_CURRENT_BINARY_DIR}/caroots.inf)
utf16le_convert(${CMAKE_CURRENT_SOURCE_DIR}/caroots.inf ${CMAKE_CURRENT_BINARY_DIR}/caroots.inf)
add_cd_file(TARGET converted_caroots_inf FILE ${CMAKE_CURRENT_BINARY_DIR}/caroots.inf DESTINATION reactos NO_CAB FOR bootcd regtest)

set(_hivesys_infs
    hivecls.inf
    hivedef.inf
    hivesft.inf
    hivetz.inf      # generated (tools/codegen timezones); corrects hivesft.inf, so it follows it
    hivesys.inf
    hivebcd.inf)

if(ARCH STREQUAL "arm64")
    list(APPEND _hivesys_infs hivesys_arm64.inf)
endif()

add_registry_inf(${_hivesys_infs})


# Regtest
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/bootcdregtest/regtest.cmd DESTINATION reactos/bin FOR all)

# autorun.inf
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/autorun-bootcd.inf DESTINATION root NO_CAB NOT_IN_HYBRIDCD NAME_ON_CD autorun.inf FOR bootcd)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/autorun-livecd.inf DESTINATION root NO_CAB NOT_IN_HYBRIDCD NAME_ON_CD autorun.inf FOR livecd)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/autorun-hybridcd.inf DESTINATION root NO_CAB NOT_IN_HYBRIDCD NAME_ON_CD autorun.inf FOR hybridcd)

# icon.ico
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/icon.ico DESTINATION root NO_CAB NOT_IN_HYBRIDCD FOR all hybridcd)

# readme.txt
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/readme.txt DESTINATION root NO_CAB NOT_IN_HYBRIDCD FOR all hybridcd)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/readme.txt DESTINATION reactos FOR all)

# The licence texts: in the system on the live CD and in an installed one, and readable without
# the cabinet on an install CD. `build-infra media-licences` looks for them in the finished image.
set(_licence_dir ${CMAKE_CURRENT_BINARY_DIR}/licenses)
set(_licence_texts)
foreach(_text
        "THIRD-PARTY-NOTICES.txt=THIRD-PARTY-NOTICES.md"
        "GPL-2.0.txt=COPYING"
        "GPL-3.0.txt=COPYING3"
        "LGPL-2.1.txt=COPYING.LIB"
        "MS-PL.txt=drivers/filesystems/fastfat/LICENSE")
    string(REPLACE "=" ";" _text "${_text}")
    list(GET _text 0 _name)
    list(GET _text 1 _source)
    add_custom_command(
        OUTPUT ${_licence_dir}/${_name}
        COMMAND ${REACTOS_SOURCE_DIR}/tools/build-infra licence-text
            ${REACTOS_SOURCE_DIR}/${_source} ${_licence_dir}/${_name}
        DEPENDS ${REACTOS_SOURCE_DIR}/${_source}
        VERBATIM)
    list(APPEND _licence_texts ${_licence_dir}/${_name})
endforeach()
add_custom_target(licence_texts DEPENDS ${_licence_texts})
add_cd_file(TARGET licence_texts FILE ${_licence_texts} DESTINATION reactos/system32/licenses FOR all)
add_cd_file(TARGET licence_texts FILE ${_licence_texts} DESTINATION licenses NO_CAB FOR bootcd regtest)

# Welcome.exe optional custom configuration (only for HybridCD)
if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/welcome_config/)
    # Copy the main configuration file
    add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/welcome_config/welcome.ini DESTINATION bootcd/reactos NO_CAB FOR hybridcd)

    # Convert the translation files (name format: xx-YY.ini) into UTF-16
    file(MAKE_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/welcome_config)
    file(GLOB I18N_FILES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR}/welcome_config/ ${CMAKE_CURRENT_SOURCE_DIR}/welcome_config/*-*.ini)
    foreach(_file ${I18N_FILES})
        set(_converted_file ${CMAKE_CURRENT_BINARY_DIR}/welcome_config/${_file})
        set(_source_file ${CMAKE_CURRENT_SOURCE_DIR}/welcome_config/${_file})
        utf16le_convert(${_source_file} ${_converted_file})
        add_cd_file(TARGET converted_welcome_i18n_files FILE ${_converted_file} DESTINATION bootcd/reactos/welcome NO_CAB NAME_ON_CD ${_file} FOR hybridcd)
        list(APPEND _converted_welcome_i18n_files ${_converted_file})
    endforeach(_file)
    add_custom_target(converted_welcome_i18n_files DEPENDS ${_converted_welcome_i18n_files})
endif()

# freeldr.ini
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/bootcd.ini DESTINATION root NO_CAB NOT_IN_HYBRIDCD NAME_ON_CD freeldr.ini FOR bootcd regtest)
if(VIBEOS_UP_DEFAULT_BOOT)
    # UP OPT-OUT (`vibeos-cli build --up-kernel`). The shipped livecd.ini defaults
    # to LiveCD_SMP (ntkrnlmp.exe + halmp.dll) since 2026-09-12; this knob is the
    # only way to get media that boots the UP pair instead. Nothing automated
    # should set it -- gate, smoke and conformance all test MP, because UP is a
    # dead branch and a green UP run tells us nothing we are going to ship.
    # TimeOut=0 means the default entry is the one automated boots get.
    file(READ ${CMAKE_CURRENT_SOURCE_DIR}/livecd.ini _livecd_ini)
    string(REPLACE "DefaultOS=LiveCD_SMP" "DefaultOS=LiveCD_Debug" _livecd_ini "${_livecd_ini}")
    file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/livecd-up.ini "${_livecd_ini}")
    add_cd_file(FILE ${CMAKE_CURRENT_BINARY_DIR}/livecd-up.ini DESTINATION root NOT_IN_HYBRIDCD NAME_ON_CD freeldr.ini FOR livecd)
else()
    add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/livecd.ini DESTINATION root NOT_IN_HYBRIDCD NAME_ON_CD freeldr.ini FOR livecd)
endif()
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/hybridcd.ini DESTINATION root NAME_ON_CD freeldr.ini FOR hybridcd)

# Unattend
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/bootcdregtest/unattend.inf DESTINATION reactos NO_CAB FOR regtest)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/bootcd/unattend.inf DESTINATION reactos NO_CAB FOR bootcd)
add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/livecd/unattend.inf DESTINATION reactos NO_CAB FOR livecd)

# LiveCD shortcuts
macro(add_livecd_shortcut name app dest)
    add_link(NAME ${name} CMD_LINE_ARGS ${app} ICON ${app} PATH livecd_start.cmd GUID "{450D8FBA-AD25-11D0-98A8-0800361B1103}" MINIMIZE)
    list(APPEND LIVECD_SHORTCUTS "${CMAKE_CURRENT_BINARY_DIR}/${name}.lnk")
    add_cd_file(FILE "${CMAKE_CURRENT_BINARY_DIR}/${name}.lnk"
                TARGET livecd_links
                DESTINATION ${dest}
                FOR livecd)
endmacro(add_livecd_shortcut)

## NOTE: What would be nice is to create this list using /media/inf/shortcuts.inf
## and taking their default english translation!
add_cd_file(FILE "${CMAKE_CURRENT_SOURCE_DIR}/livecd_start.cmd" DESTINATION "Users/Default/Documents" FOR livecd)
# The settings of the user that the live CD logs on: the kernel has system32/config/default open.
add_cd_file(FILE ${CMAKE_BINARY_DIR}/boot/bootdata/default TARGET livecd_hives DESTINATION "Users/Default" NO_CAB NAME_ON_CD ntuser.dat FOR livecd)
add_livecd_shortcut("Read Me" readme.txt "Users/Public/Desktop")
add_livecd_shortcut("Command Prompt" cmd.exe "Users/Public/Desktop")
add_livecd_shortcut("Device Manager" devmgmt.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Administrative Tools")
add_livecd_shortcut("Event Viewer" eventvwr.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Administrative Tools")
add_livecd_shortcut("Service Manager" servman.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Administrative Tools")
add_livecd_shortcut("System Configuration" msconfig.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Administrative Tools")
add_livecd_shortcut("Accessibility Utility Manager" utilman.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Accessibility")
add_livecd_shortcut("Magnify" magnify.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Accessibility")
add_livecd_shortcut("On-Screen Keyboard" osk.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Accessibility")
add_livecd_shortcut("Remote Desktop Connection" mstsc.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Communications")
add_livecd_shortcut("Multimedia Player" mplay32.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Entertainment")
add_livecd_shortcut("Sound Recorder" sndrec32.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Entertainment")
add_livecd_shortcut("Volume Control" sndvol32.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Entertainment")
add_livecd_shortcut("Character Map" charmap.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("Clipboard Viewer" clipbrd.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("Keyboard Layout Switcher" kbswitch.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("ReactX Diagnostic" dxdiag.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("Registry Editor" regedit.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("Task Manager" taskmgr.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/System Tools")
add_livecd_shortcut("Calculator" calc.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories")
add_livecd_shortcut("Command Prompt" cmd.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories")
add_livecd_shortcut("Paint" mspaint.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories")
add_livecd_shortcut("Notepad" notepad.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories")
add_livecd_shortcut("WordPad" wordpad.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories")
add_livecd_shortcut("Solitaire" sol.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Games")
add_livecd_shortcut("Spider Solitaire" spider.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Games")
add_livecd_shortcut("WineMine" winmine.exe "ProgramData/Microsoft/Windows/Start Menu/Programs/Games")
add_livecd_shortcut("ReactOS Explorer" explorer.exe "ProgramData/Microsoft/Windows/Start Menu/Programs")
add_livecd_shortcut("Command Prompt" cmd.exe "Users/Default/AppData/Roaming/Microsoft/Internet Explorer/Quick Launch")
add_livecd_shortcut("ReactOS Explorer" explorer.exe "Users/Default/AppData/Roaming/Microsoft/Internet Explorer/Quick Launch")

add_custom_target(livecd_links DEPENDS ${LIVECD_SHORTCUTS})

# The NATIVE half of the winetest A/B (i386 only).
#
# winlogon runs the same i386 user32_winetest.exe twice: once as a WoW64 guest
# on amd64 media, and once here on bare i386. Subtracting the two is the only
# thing that makes a red Wine assertion attributable -- a failure present in
# both is our user32, a failure present only under WoW64 is the 32<->64 seam.
# Without the control every finding reads equally as either.
#
# Staged by `if(EXISTS)` on the build output rather than through
# add_rostests_file, deliberately: that macro adds the file `FOR all`, which
# makes the livecd target DEPEND on every other rostests target -- and two of
# them (rosautotest, interop_unittest) do not build, so the i386 livecd cannot
# be produced with ENABLE_ROSTESTS at all. This way the opt-in is still just
# "run an i386 build --rostests once", and the media that carries the control
# is an ordinary one.
# Not while ENABLE_ROSTESTS is on: then that path is also the user32_winetest
# target's OUTPUT, and naming it here (as a staged file OR as a configure
# dependency) makes ninja refuse the whole manifest ("multiple rules generate
# ..."), so the exe could never be rebuilt. The plain build that follows turns
# rostests back off and stages it. The same holds for `--winetests user32`
# (ROSTESTS_WINETESTS), which builds that one target without the rest.
string(REPLACE " " ";" _named_winetests "${ROSTESTS_WINETESTS}")
if(ARCH STREQUAL "i386" AND NOT ENABLE_ROSTESTS AND NOT "user32" IN_LIST _named_winetests)
    set(_native_winetest
        ${REACTOS_SOURCE_DIR}/build-i386/modules/rostests/winetests/user32/user32_winetest.exe)
    # Its CREATION must re-run configure, or a tree that builds it after the
    # last configure keeps the cached "absent" answer and stages nothing --
    # which reads as "the control did not run" rather than "was never staged".
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${_native_winetest})
    if(EXISTS ${_native_winetest})
        message(STATUS "winetest A/B: staging the native i386 user32_winetest onto livecd")
        add_cd_file(FILE ${_native_winetest} DESTINATION reactos/bin FOR livecd)
    endif()
endif()

# The winetest SWEEP marker (`vibeos-cli build --winetest-sweep`).
#
# Its mere presence on the media tells winlogon to run EVERY subtest of each
# staged Wine suite, enumerated from the binary's own `--list`, instead of the
# two hand-picked ones. A marker file rather than a compiled-in switch because
# the choice is per-MEDIA, not per-source-tree: the same winlogon binary has to
# serve a cheap gate boot and a minutes-long sweep, and rebuilding winlogon to
# change which tests run would make the sweep a code change instead of a run.
#
# Contents are documentation for whoever finds it on a mounted ISO and wonders
# why the boot is slow; winlogon only checks that it EXISTS.
if(VIBEOS_WINETEST_SWEEP)
    set(_sweep_marker ${CMAKE_CURRENT_BINARY_DIR}/winetest-sweep)
    file(WRITE ${_sweep_marker}
        "# Presence of this file makes winlogon run every subtest of each staged\n"
        "# Wine conformance suite (<suite>_winetest.exe --list, then one guest\n"
        "# process per name) instead of the two hand-picked subtests.\n"
        "# Staged by: vibeos-cli build --arch <a> --winetest-sweep\n"
        "# `skip <name>` lines quarantine a subtest; winlogon logs each as\n"
        "# QUARANTINED so an absent subtest never reads as a pass.\n"
        "# `only <name>` lines, if any, run just those subtests.\n")
    # One `skip` line per name from --winetest-skip. A subtest that BUGCHECKs
    # blinds every one after it, so this is how a sweep gets past a crasher.
    if(VIBEOS_WINETEST_SKIP)
        string(REPLACE " " ";" _sweep_skips "${VIBEOS_WINETEST_SKIP}")
        foreach(_s ${_sweep_skips})
            file(APPEND ${_sweep_marker} "skip ${_s}\n")
        endforeach()
        message(STATUS "winetest sweep: quarantined ${VIBEOS_WINETEST_SKIP}")
    endif()
    # One `only` line per name from --winetest-only: run just these. The
    # repro loop for a single crashing subtest, without a whole guest sweep.
    if(VIBEOS_WINETEST_ONLY)
        string(REPLACE " " ";" _sweep_onlys "${VIBEOS_WINETEST_ONLY}")
        foreach(_s ${_sweep_onlys})
            file(APPEND ${_sweep_marker} "only ${_s}\n")
        endforeach()
        message(STATUS "winetest sweep: narrowed to ${VIBEOS_WINETEST_ONLY}")
    endif()
    message(STATUS "winetest sweep: marker staged — winlogon will run EVERY subtest")
    add_cd_file(FILE ${_sweep_marker} DESTINATION reactos/bin FOR livecd)
endif()
