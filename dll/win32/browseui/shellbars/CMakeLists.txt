
PROJECT(SHELL)

add_definitions(-DUNICODE -D_UNICODE)

list(APPEND SOURCE
    CBandSite.cpp
    CBandSiteMenu.cpp
    CBaseBar.cpp
    CISFBand.cpp
    CSHEnumClassesOfCategories.cpp
    shellbars.h)

# These are Rust (sdk/lib/rust/shellbars-rust), linked as `engine:shellbars_rust` by both
# rshell-cargo and browseui-cargo. The C++ still compiles here only for rshell's c_oracle,
# which links this library as the pre-flip C its modrun suite diffs against.
add_library(shellbars OBJECT ${SOURCE})
target_link_libraries(shellbars PRIVATE atl_classes)

if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    target_compile_options(shellbars PRIVATE -Wno-unused-but-set-variable)
endif()

add_pch(shellbars shellbars.h SOURCE)
add_dependencies(shellbars xdk psdk)
