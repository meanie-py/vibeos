
add_subdirectory(redirptest)

add_message_headers(ANSI FormatMessage.mc)

list(APPEND SOURCE
    BoolResults.c
    ConsoleCP.c
    CreateProcess.c
    DefaultActCtx.c
    DeviceIoControl.c
    DnsHostnameToComputerName.c
    dosdev.c
    EnumSystemCodePages.c
    FindActCtxSectionStringW.c
    FindFiles.c
    FLS.c
    FormatMessage.c
    GetComputerNameEx.c
    GetCPInfo.c
    GetCurrentDirectory.c
    GetDriveType.c
    GetEnvironmentVariable.c
    GetFinalPathNameByHandle.c
    GetLocaleInfo.c
    GetModuleFileName.c
    GetStringTypeW.c
    GetVolumeInformation.c
    Handlers.c
    InitOnce.c
    IoCancelEx.c
    interlck.c
    IsDBCSLeadByteEx.c
    JapaneseCalendar.c
    JapaneseEras.c
    JobObject.c
    LCMapString.c
    LoadLibraryExW.c
    LocaleNameToLCID.c
    lstrcpynW.c
    lstrlen.c
    Mailslot.c
    MultiByteToWideChar.c
    Pipes.c
    PrivMoveFileIdentityW.c
    QueueUserAPC.c
    ReadFile.c
    SetComputerNameExW.c
    SetConsoleWindowInfo.c
    SetCurrentDirectory.c
    SetSearchPathMode.c
    SystemFirmware.c
    TerminateProcess.c
    TunnelCache.c
    UEFIFirmware.c
    WideCharToMultiByte.c
    Win10Surface.c
    Win8Surface.c
    WriteFile.c
)

if(ARCH STREQUAL "i386" OR ARCH STREQUAL "amd64")
    # x86 only: SSE exceptions and an Eip/Rip fixup (`#error Architecture not handled`).
    list(APPEND SOURCE SetUnhandledExceptionFilter.c)
endif()

list(APPEND PCH_SKIP_SOURCE
    testlist.c)

add_executable(kernel32_apitest
    ${SOURCE}
    ${PCH_SKIP_SOURCE}
    kernel32_apitest.rc)

target_link_libraries(kernel32_apitest wine ${PSEH_LIB})
set_module_type(kernel32_apitest win32cui)
add_delay_importlibs(kernel32_apitest advapi32 shlwapi)
add_importlibs(kernel32_apitest netapi32 user32 gdi32 msvcrt kernel32 ntdll)
add_dependencies(kernel32_apitest FormatMessage)
add_pch(kernel32_apitest precomp.h "${PCH_SKIP_SOURCE}")
add_rostests_file(TARGET kernel32_apitest)

list(APPEND MANIFEST_FILES
    classtest.manifest
    classtest2.manifest
    comctl32dep.manifest
    dep1.manifest
    deptest.manifest
    xmlns.manifest)

foreach(item ${MANIFEST_FILES})
    add_rostests_file(FILE "${CMAKE_CURRENT_SOURCE_DIR}/${item}")
endforeach(item)
