
start_module_group(rostests)

# upstream added a linker script here to give the tests their own section. Our
# llvm-mingw lld rejects it outright ("lld: error: unknown argument: -T") on every
# rostests link, so it is off for Clang. Nothing depends on the section today.
if(NOT CMAKE_C_COMPILER_ID STREQUAL "Clang")
    add_link_options("-Wl,-T,${CMAKE_CURRENT_SOURCE_DIR}/test-section.lds")
endif()

add_definitions(-DHAVE_APITEST)

# Upstream excluded kmtests on GCC-amd64 ("broken with new x64 PSEH") — moot for us:
# llvm-mingw uses USE_DUMMY_PSEH on every arch, so build it everywhere. kmtests is
# outside the ENABLE_ROSTESTS guard so ENABLE_ROSTESTS_KMTESTS can build it alone.
# Not on i386: it is user mode only (no HAL to link a driver against, no kernel to load one),
# and kmtest.exe has nothing to do without its drivers. ENABLE_ROSTESTS_KMTESTS may stay on.
if(NOT ARCH STREQUAL "i386")
    add_subdirectory(kmtests)
elseif(ENABLE_ROSTESTS_KMTESTS)
    message(STATUS "ENABLE_ROSTESTS_KMTESTS has no effect on i386: there is no i386 kernel to test")
endif()

if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    add_compile_options("-Wno-misleading-indentation") # Cause by todo_wine, etc.
endif()

# apitests is outside the ENABLE_ROSTESTS guard for the same reason kmtests is:
# ENABLE_ROSTESTS_APITESTS builds it alone, so the apitest conformance payload
# does not depend on the winetests linking. winetestlib comes with it -- it is a
# one-file static lib (winetestlib.c), and the acpi and crtdll apitests link it.
if(ENABLE_ROSTESTS OR ENABLE_ROSTESTS_APITESTS)
add_subdirectory(winetestlib)
add_subdirectory(apitests)
endif()

if(ENABLE_ROSTESTS)
#add_subdirectory(dibtests)
add_subdirectory(drivers)
#add_subdirectory(dxtest)
#add_subdirectory(regtests)
add_subdirectory(rosautotest)
add_subdirectory(tests)
add_subdirectory(unittests)
add_subdirectory(win32)
add_subdirectory(winetests)
elseif(ROSTESTS_WINETESTS)
    # Only the named suites (modules/CMakeLists.txt, ROSTESTS_WINETESTS). winetests/
    # CMakeLists.txt is a bare add_subdirectory list, so adding one directly is the same
    # target at the same binary path the full corpus builds.
    # Some suites link winetestlib (jscript, bcrypt, dwrite); without the apitests it is
    # not otherwise configured, and the link fell back to a bare `-lwinetestlib`.
    if(NOT TARGET winetestlib)
        add_subdirectory(winetestlib)
    endif()
    string(REPLACE " " ";" _winetest_suites "${ROSTESTS_WINETESTS}")
    foreach(_suite ${_winetest_suites})
        if(NOT EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/winetests/${_suite}/CMakeLists.txt)
            message(FATAL_ERROR "ROSTESTS_WINETESTS: no winetest suite '${_suite}' (modules/rostests/winetests/${_suite})")
        endif()
        add_subdirectory(winetests/${_suite})
    endforeach()
endif()


## Extra files needed for the various tests can be added into the "testdata" subdirectory.
if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/testdata/)
    file(GLOB_RECURSE TESTDATA_FILES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR}/testdata/ ${CMAKE_CURRENT_SOURCE_DIR}/testdata/*)
    foreach(item ${TESTDATA_FILES})
        # Keep the file's own subdirectory: testdata/old/test.ttf and testdata/test.ttf
        # used to land on the same reactos/bin/testdata/test.ttf, and which copy a test
        # saw depended on how the media builder resolved the duplicate.
        get_filename_component(_subdir ${item} DIRECTORY)
        if(_subdir)
            add_rostests_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/testdata/${item} SUBDIR testdata/${_subdir})
        else()
            add_rostests_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/testdata/${item} SUBDIR testdata)
        endif()
    endforeach(item)
endif()

end_module_group()
