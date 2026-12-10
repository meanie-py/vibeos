function(add_bootvid _target _configfile)
    cmake_parse_arguments(_bviddata "RUST" "NAME_ON_CD" "SOURCES" ${ARGN})

    # Handle the spec file for the dll name
    spec2def(${_target}.dll bootvid.spec ADD_IMPORTLIB)

    # Set default values for the version resource file
    set(REACTOS_STR_INTERNAL_NAME "$<TARGET_NAME:${_target}>")
    set(REACTOS_STR_ORIGINAL_FILENAME "$<TARGET_FILE_NAME:${_target}>")

    # ------------------------------------------------------------------------
    # Rust cohabitation flip — cargo-driven final link (bootvid-cargo)
    # ------------------------------------------------------------------------
    # framebuf/bootvid.c (+ included <drivers/bootvid/framebuf.c>) and the
    # shared common.c/console.c/fontdata.c are translated to Rust
    # (sdk/lib/rust/bootvid-rust, kept on disk per never-delete). The 11
    # bootvid.spec Vid* exports come from libbootvid_rust.a. With RUST set, the
    # final bootvid.dll link is driven by cargo (bootvid-cargo's build.rs →
    # reactos-link, ModuleKind::KernelDll) rather than cmake's
    # add_library(MODULE) — add_cargo_kernel_dll builds bootvid-rust + links it
    # with memcmp + the ntoskrnl/hal import libs into the shipping PE and
    # applies the kernel-dll post-link. The spec2def above keeps the import lib
    # (ntoskrnl/ntkrnlmp import bootvid). cmake's link for this DLL is retired.
    if(_bviddata_RUST)
        if(NOT _bviddata_NAME_ON_CD)
            set(_bviddata_NAME_ON_CD ${_target}.dll)
        endif()
        # ZERO cmake .a: libmemcmp.a dropped (bootvid.sys has no memcmp call;
        # compiler-builtins-mem covers it). EXTRA_DEPENDS empty.
        add_cargo_kernel_dll(${_target} bootvid-cargo ${_target}.dll
            BODY_CRATE bootvid-rust NAME_ON_CD ${_bviddata_NAME_ON_CD})
        return()
    endif()

    message(FATAL_ERROR "add_bootvid(${_target}): only the RUST form remains; a C bootvid is written out at top level (see lfbbvid below)")
endfunction()

# All architectures now boot via UEFI and drive the GOP linear framebuffer, so
# bootvid uses the framebuffer (lfb) path everywhere. The legacy i386/pc VGA
# INT10h bootvid (i386/pc/vgabvid.cmake) is dead under UEFI (no VGA BIOS / the
# card is in a linear GOP mode) and was removed with the BIOS prune.
# bootvid.dll is flipped to Rust (sdk/lib/rust/bootvid-rust). lfbbvid.dll (a
# vestigial alias not loaded by INBV) links the same body since 2026-12-09.
add_bootvid(bootvid framebuf/lfbbvid.cmake RUST)

# lfbbvid.dll: what add_bootvid()'s C branch did, written out at top level so the
# cargo-cell generator can model it (it refuses a target made inside a function).
# The function's C branch had no other caller once bootvid went Rust. Its version
# resource, which configure_file() made from bootvid.rc, is the committed lfbbvid.rc.
spec2def(lfbbvid.dll bootvid.spec ADD_IMPORTLIB)

# NO_VIDEO_GRAPHICS, COMPILE_DEFINITIONS, MODULE_HEADER, and SOURCE
include(framebuf/lfbbvid.cmake)

# The module-specific header for precomp.h
file(RELATIVE_PATH MODULE_HEADER "${CMAKE_CURRENT_SOURCE_DIR}" "${MODULE_HEADER}")
file(TO_CMAKE_PATH "${MODULE_HEADER}" MODULE_HEADER)
list(APPEND COMPILE_DEFINITIONS "MODULE_HEADER=\"${MODULE_HEADER}\"")

# lfbbvid.dll: cargo links bootvid-rust, the body bootvid.dll ships, since its C
# (framebuf/bootvid.c, console.c, common.c, fontdata.c under the definitions above)
# is exactly what bootvid-rust translates: sdk/lib/rust/lfbbvid-cargo. No C compiled.
add_cargo_module(lfbbvid lfbbvid-cargo lfbbvid.dll
    KIND kerneldll
    BODY_CRATE bootvid-rust
    DESTINATION reactos/system32
    NAME_ON_CD lfbbvid.dll
    NO_CAB
    EXTRA_DEPENDS psdk)
