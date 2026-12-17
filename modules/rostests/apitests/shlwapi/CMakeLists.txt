
add_subdirectory(shlwapi_resource_dll)

# Ensure the resource compiler can find the dll
include_directories($<TARGET_FILE_DIR:shlwapi_resource_dll>)

list(APPEND SOURCE
    AssocQueryKey.c
    AssocQueryString.c
    CharUpperNoDBCS.cpp
    IShellFolderHelpers.cpp
    IsOS.c
    IsQSForward.cpp
    IStreamPidl.cpp
    MapWin32ErrorToSTG.c
    NextPath.c
    PathFileExistsDefExtAndAttributesW.c
    PathFindOnPath.c
    PathIsUNC.c
    PathIsUNCServer.c
    PathIsUNCServerShare.c
    PathUnExpandEnvStrings.c
    PathUnExpandEnvStringsForUser.c
    QuerySourceCreateFromKey.cpp
    SHAreIconsEqual.c
    SHGetFileDescription.c
    SHGetRestriction.c
    SHInvokeCommandsOnContextMenu.cpp
    SHLoadIndirectString.c
    SHLoadRegUIString.c
    SHPropertyBag.cpp
    StrDup.c
    StrFormatByteSizeW.c
    StrToInt.c
    testdata.rc
    testlist.c)

# Add a dependency from the resource to the dll
add_rc_deps(testdata.rc ${CMAKE_CURRENT_BINARY_DIR}/shlwapi_resource_dll/shlwapi_resource_dll.dll)

# These catch an exception they provoke on purpose (a NULL out-pointer, a bad
# pcchOut) in _SEH2_EXCEPT. Under the default _USE_DUMMY_PSEH that handler is dead
# code, so the expected exception killed the whole suite (AssocQueryKey once GetKey
# was implemented, AssocQueryString since the merge). Real SEH the gdi32 apitests'
# way: _USE_NATIVE_SEH plus the -windows-msvc retarget. The IsQSForward suite also uses
# _SEH2, but it is C++, where the msvc retarget changes the ABI; it stays dummy.
list(APPEND SHLWAPI_APITEST_NATIVE_SEH
    AssocQueryKey.c
    AssocQueryString.c
    PathFindOnPath.c
    SHAreIconsEqual.c
    SHLoadIndirectString.c)
set_source_files_properties(${SHLWAPI_APITEST_NATIVE_SEH} PROPERTIES COMPILE_DEFINITIONS _USE_NATIVE_SEH)
if(ARCH STREQUAL "i386")
    set_source_files_properties(${SHLWAPI_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=i686-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "amd64")
    set_source_files_properties(${SHLWAPI_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=x86_64-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "arm64")
    set_source_files_properties(${SHLWAPI_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=aarch64-pc-windows-msvc;-fasync-exceptions")
endif()

add_executable(shlwapi_apitest ${SOURCE})
set_module_type(shlwapi_apitest win32cui)
# cpprt for __cxa_pure_virtual: the merge added C++ suites here
# (CharUpperNoDBCS / IStreamPidl / QuerySourceCreateFromKey /
# SHInvokeCommandsOnContextMenu) without it, and clang emits that symbol for any
# class with a pure virtual. shell32_apitest already links cpprt for the same reason.
target_link_libraries(shlwapi_apitest ${PSEH_LIB} uuid cpprt)
add_importlibs(shlwapi_apitest shlwapi oleaut32 ole32 user32 gdi32 advapi32 msvcrt kernel32)
add_dependencies(shlwapi_apitest shlwapi_resource_dll)
add_rostests_file(TARGET shlwapi_apitest)
