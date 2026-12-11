
PROJECT(SHELL)

add_definitions(-DUNICODE -D_UNICODE)

list(APPEND SOURCE
    CBandSite.cpp
    CBandSiteMenu.cpp
    CBaseBar.cpp
    CISFBand.cpp
    CSHEnumClassesOfCategories.cpp
    shellbars.h)

# These are Rust for rshell.dll (sdk/lib/rust/shellbars-rust, linked there as
# `engine:shellbars_rust`), and still compiled here for browseui.dll: its object map
# (OBJECT_ENTRY(CLSID_RebarBandSite, CBandSite), CBandSiteMenu, CISFBand) instantiates the C++
# classes, which no Rust export can stand in for until browseui itself is ported. rshell's
# c_oracle links this library too, as the pre-flip C its modrun suite diffs against.
add_library(shellbars OBJECT ${SOURCE})
target_link_libraries(shellbars PRIVATE atl_classes)

if(CMAKE_C_COMPILER_ID STREQUAL "GNU")
    target_compile_options(shellbars PRIVATE -Wno-unused-but-set-variable)
endif()

add_pch(shellbars shellbars.h SOURCE)
add_dependencies(shellbars xdk psdk)
