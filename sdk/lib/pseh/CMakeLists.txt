
# dummy.c's two _SEH2_Volatile* globals, as Rust: one file, which the cells' engine:pseh
# (reactos-link) and pseh-rt also build, so the copies cannot drift.
add_rust_object(_seh2_volatile_obj ${CMAKE_SOURCE_DIR}/sdk/lib/rust/seh2-volatile/seh2_volatile.rs)

if(ARCH STREQUAL "i386")
    list(APPEND ASM_SOURCE
        i386/seh.s
        i386/seh_prolog.s)
endif()

if(USE_NATIVE_SEH OR ((CMAKE_C_COMPILER_ID STREQUAL "Clang") AND (ARCH STREQUAL "amd64")))
    # dummy.c  # replaced by Rust (sdk/lib/rust/seh2-volatile/seh2_volatile.rs)
    list(APPEND SOURCE ${_seh2_volatile_obj})
    add_asm_files(pseh_asm ${ASM_SOURCE})
    add_library(pseh ${SOURCE} ${pseh_asm})
    # No C source left to infer it from (the Rust object is EXTERNAL_OBJECT).
    set_target_properties(pseh PROPERTIES LINKER_LANGUAGE C)
    add_dependencies(pseh asm)
elseif((CMAKE_C_COMPILER_ID STREQUAL "GNU") AND (ARCH STREQUAL "amd64"))
    # for GCC amd64 this is just an interface library, with our home-made plugin
    add_library(pseh INTERFACE)
    if (CMAKE_HOST_WIN32)
        target_compile_options(pseh INTERFACE
            $<$<COMPILE_LANGUAGE:C>:-fplugin=$<TARGET_FILE:native-gcc_plugin_seh>>
            $<$<COMPILE_LANGUAGE:CXX>:-fplugin=$<TARGET_FILE:native-g++_plugin_seh>>)
    else()
        target_compile_options(pseh INTERFACE $<$<COMPILE_LANGUAGE:C,CXX>:-fplugin=$<TARGET_FILE:native-gcc_plugin_seh>>)
    endif()
else()

    if(USE_PSEH3)
        include_directories(${REACTOS_SOURCE_DIR}/sdk/include/reactos/libs/pseh)
        list(APPEND SOURCE
            i386/pseh3.c
            i386/pseh3_i386.S)
    elseif(USE_PSEH_CLANG)
        list(APPEND SOURCE
            i386/pseh_clang.c
            i386/pseh_clang_asm.S)
    elseif(USE_DUMMY_PSEH)
        # dummy.c  # replaced by Rust (sdk/lib/rust/seh2-volatile/seh2_volatile.rs)
        list(APPEND SOURCE ${_seh2_volatile_obj})
    elseif(ARCH STREQUAL "i386")
        list(APPEND SOURCE
            i386/framebased.S
            i386/framebased-gcchack.c
            i386/framebased-gcchack-asm.S)
    endif()

    add_library(pseh ${SOURCE} ${ASM_SOURCE})
    set_target_properties(pseh PROPERTIES LINKER_LANGUAGE C)
    target_link_libraries(pseh chkstk)
    add_dependencies(pseh psdk)

    target_include_directories(pseh PRIVATE include/pseh)
endif()

target_include_directories(pseh INTERFACE include)

# Make it clear that we are using PSEH2
if ((CMAKE_C_COMPILER_ID STREQUAL "GNU") OR
    ((CMAKE_C_COMPILER_ID STREQUAL "Clang") AND (NOT (ARCH STREQUAL "amd64"))))
endif()

# The user-mode SEH runtime (seh.s's, + the volatile symbols via seh2-volatile) is pseh-rt, the same Rust
# the kernel links through pseh-rust; the CRT DLLs carry it inside their own Rust archive
# (msvcrt-crt-cargo, crt-shared-cargo) and compile no PSEH C or asm.
