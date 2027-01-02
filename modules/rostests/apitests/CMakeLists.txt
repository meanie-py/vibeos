
PROJECT(ApiTests)

include_directories(include)

# Real exception handlers for every apitest. The build's default, _USE_DUMMY_PSEH, turns
# _SEH2_EXCEPT into dead code: a test that faults on purpose (StartSeh ... EndSeh) then dies
# there, on Windows as well, and what comes after it is never tested. The test Handlers in
# kernel32 and shlwapi check that this works.
#
# -fasync-exceptions covers a fault in the __try block's own code; without it only one in a
# called function is caught. clang's driver drops the flag for windows-gnu, the compiler
# proper honours it, hence -Xclang (clang 19.1.7, amd64 and arm64, C and C++).
# i386 needs more, see the end of this file.
if(NOT ARCH STREQUAL "i386")
    add_compile_definitions(_USE_NATIVE_SEH)
    # Not for a target with C++ exceptions: there the flag crashes clang on any `try`. None of
    # those (atl, browseui, zipfldr) has a handler of its own.
    set(_async "$<NOT:$<BOOL:$<TARGET_PROPERTY:WITH_CXX_EXCEPTIONS>>>")
    add_compile_options("$<$<AND:$<COMPILE_LANGUAGE:C,CXX>,${_async}>:SHELL:-Xclang -fasync-exceptions>")
endif()

# The toolchain's libc++ (cpprt) calls snprintf. Our msvcrt.dll exports it, the one of
# Windows 11 has only _snprintf, and a program that imports it doesn't start there. This
# gives the program its own, which the linker takes before the import library's.
function(apitest_own_snprintf _target)
    set(_source ${ApiTests_SOURCE_DIR}/snprintf.c)
    target_sources(${_target} PRIVATE ${_source})
    set_source_files_properties(${_source} PROPERTIES SKIP_PRECOMPILE_HEADERS ON)
endfunction()

# For a program whose __try blocks call an inline function of the SDK (see seh_shims).
function(apitest_seh_shims _target)
    set(_source ${ApiTests_SOURCE_DIR}/seh_shims.c)
    target_sources(${_target} PRIVATE ${_source})
    set_source_files_properties(${_source} PROPERTIES SKIP_PRECOMPILE_HEADERS ON)
endfunction()

add_subdirectory(acpi)
add_subdirectory(advapi32)
add_subdirectory(advpack)
add_subdirectory(afd)
add_subdirectory(apisets)
add_subdirectory(apphelp)
add_subdirectory(appshim)
add_subdirectory(atl)
add_subdirectory(browseui)
add_subdirectory(cabinet)
add_subdirectory(cmd)
add_subdirectory(com)
add_subdirectory(comctl32)
add_subdirectory(comdlg32)
if (NOT USE_DUMMY_PSEH)
    add_subdirectory(compiler)
endif()
add_subdirectory(crt)
if(ARCH STREQUAL "i386")
    add_subdirectory(crtdll)
endif()
add_subdirectory(crypt32)
add_subdirectory(dbghelp)
add_subdirectory(dciman32)
add_subdirectory(dnsapi)
add_subdirectory(fontext)
add_subdirectory(gdi32)
add_subdirectory(gditools)
add_subdirectory(imm32)
add_subdirectory(iphlpapi)
add_subdirectory(kernel32)
add_subdirectory(loadconfig)
add_subdirectory(localspl)
add_subdirectory(mountmgr)
add_subdirectory(msgina)
add_subdirectory(mspatcha)
# Not on arm64: umkm, and all but a few tests of ntdll, have never built there (x86-only
# intrinsics, CONTEXT flags, XState). Each is owed in docs/product/vibeos-roadmap.md, under "The apitest corpus BUILD is
# ungated on i386 and arm64". The gate does not build this corpus on arm64, so nothing else
# would notice. msvcrt and ucrtbase build there since the float exports went non-x86 wide.
add_subdirectory(msvcrt)
add_subdirectory(netapi32)
add_subdirectory(netshell)
add_subdirectory(npfs)
add_subdirectory(ntdll)
add_subdirectory(ole32)
add_subdirectory(opengl32)
add_subdirectory(partmgr)
add_subdirectory(pefile)
add_subdirectory(mi)
add_subdirectory(powrprof)
add_subdirectory(rpcrt4)
add_subdirectory(rtl)
add_subdirectory(sdk)
add_subdirectory(setupapi)
add_subdirectory(sfc)
add_subdirectory(shdocvw)
add_subdirectory(shell32)
add_subdirectory(shlwapi)
add_subdirectory(spoolss)
add_subdirectory(psapi)
add_subdirectory(ucrtbase)
if(NOT ARCH STREQUAL "arm64") # see the note above add_subdirectory(netapi32)
    add_subdirectory(umkm)
endif()
add_subdirectory(user32)
add_subdirectory(user32_dynamic)
add_subdirectory(userenv)
add_subdirectory(utildll)
add_subdirectory(uxtheme)
add_subdirectory(version)
if(NOT CMAKE_BUILD_TYPE STREQUAL "Release")
    add_subdirectory(win32u)
endif()
add_subdirectory(winhttp)
add_subdirectory(wininet)
add_subdirectory(winprint)
add_subdirectory(winspool)
add_subdirectory(wlanapi)
add_subdirectory(ws2_32)
add_subdirectory(wscript)
add_subdirectory(zipfldr)

# i386 has frame-based handlers, which clang lowers for windows-msvc alone ("L__ehtable$...
# can not be undefined"). So there the C sources that use handlers are compiled for that
# target, without the precompiled header, which is for windows-gnu. C++ sources keep dead
# handlers: the msvc target would change their ABI.
if(ARCH STREQUAL "i386")
    function(apitest_native_seh _dir)
        get_directory_property(_subdirs DIRECTORY ${_dir} SUBDIRECTORIES)
        foreach(_subdir ${_subdirs})
            apitest_native_seh(${_subdir})
        endforeach()
        get_directory_property(_targets DIRECTORY ${_dir} BUILDSYSTEM_TARGETS)
        foreach(_target ${_targets})
            get_target_property(_sources ${_target} SOURCES)
            foreach(_source ${_sources})
                if(NOT _source MATCHES "\\.c$")
                    continue()
                endif()
                get_filename_component(_path ${_source} ABSOLUTE BASE_DIR ${_dir})
                if(NOT EXISTS ${_path})
                    continue()
                endif()
                file(STRINGS ${_path} _uses REGEX "StartSeh|_SEH2_TRY|_sntprintf\\.h|tcstoul\\.h" LIMIT_COUNT 1)
                if(_uses)
                    set_property(SOURCE ${_path} DIRECTORY ${_dir} APPEND PROPERTY COMPILE_DEFINITIONS _USE_NATIVE_SEH)
                    set_property(SOURCE ${_path} DIRECTORY ${_dir} APPEND PROPERTY COMPILE_OPTIONS --target=i686-pc-windows-msvc -fasync-exceptions)
                    set_property(SOURCE ${_path} DIRECTORY ${_dir} PROPERTY SKIP_PRECOMPILE_HEADERS ON)
                endif()
            endforeach()
        endforeach()
    endfunction()
    apitest_native_seh(${CMAKE_CURRENT_SOURCE_DIR})
endif()
