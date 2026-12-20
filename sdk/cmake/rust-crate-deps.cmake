include(${CMAKE_CURRENT_LIST_DIR}/rust-storage.cmake)
include(${CMAKE_CURRENT_LIST_DIR}/rust-workspace-inputs.cmake)

# rust-crate-deps.cmake — the source list a cargo module's ninja edge must depend on.
#
# WHY. Every `add_custom_command(OUTPUT lib<x>_rust.a ... DEPENDS ...)` used to list a
# `file(GLOB_RECURSE ... "<crate>/src/*.rs")` of the crate's OWN sources. Cargo tracks path
# dependencies correctly — but only if it is INVOKED, and ninja never invoked it when the
# change was in a dependency. So editing a shared crate (`ntdll-sys`, `ntkrnl-sys`,
# `win32macros-rust`, `strsafe-rust`, …) left every dependent .a "up to date" while being
# stale, and the build went green on a tree that does not compile.
#
# That is a FALSE GREEN, not a slow rebuild: normalizing the ntdll-sys islands to `extern
# "system"` broke kernel32-rust's `stdcall` fn-pointer typedefs on i386, and a warm build
# reported OK, minted a push stamp, and only the merge queue's fresh worktree — which has no
# stale outputs to be wrong about — caught it. Every one of the ~100 cargo edges had the same
# hole, and shared crates are becoming MORE common, not less.
#
# So: walk the crate's `path = "…"` dependency closure out of the Cargo.toml files and depend
# on all of their sources. Over-triggering here is correct — those crates really are stale.

function(rust_crate_sources out_var workspace crate)
    get_filename_component(_root "${workspace}/${crate}" ABSOLUTE)
    set(_pending "${_root}")
    set(_seen "")
    set(_srcs "")

    while(_pending)
        list(POP_FRONT _pending _dir)
        if("${_dir}" IN_LIST _seen)
            continue()
        endif()
        list(APPEND _seen "${_dir}")

        set(_toml "${_dir}/Cargo.toml")
        if(NOT EXISTS "${_toml}")
            # `path` also names FILES ([lib] path = "src/lib.rs") and crates outside the tree.
            # Neither has a manifest here, and neither is a source we can depend on.
            continue()
        endif()

        # CONFIGURE_DEPENDS: without it the glob is evaluated ONCE, at configure time, so a .rs
        # file ADDED later is never an input of this edge until something else forces a
        # reconfigure — and edits to it then leave the .a "up to date". Same false green as
        # above, one level down: a module added to shell32-rust for the COM-server port was
        # edited, the DLL did not rebuild, and smoke booted the stale media without a word.
        # With it, CMake's VerifyGlobs step (the "Re-checking globbed directories" line every
        # build already prints) re-runs this glob and reconfigures when the file set changes.
        # Project mode only: CMake rejects CONFIGURE_DEPENDS under `cmake -P`, which is how
        # test_cli_units exercises this function, and there is no rebuild to track there.
        if(CMAKE_SCRIPT_MODE_FILE)
            file(GLOB_RECURSE _rs "${_dir}/src/*.rs")
        else()
            file(GLOB_RECURSE _rs CONFIGURE_DEPENDS "${_dir}/src/*.rs")
        endif()
        list(APPEND _srcs ${_rs} "${_toml}")
        # A build script is an input to the crate exactly like its sources are, and the islands
        # some of them generate are what this whole function exists to track.
        if(EXISTS "${_dir}/build.rs")
            list(APPEND _srcs "${_dir}/build.rs")
        endif()

        file(STRINGS "${_toml}" _deplines REGEX "path[ \t]*=[ \t]*\"[^\"]+\"")
        foreach(_line IN LISTS _deplines)
            string(REGEX REPLACE ".*path[ \t]*=[ \t]*\"([^\"]+)\".*" "\\1" _rel "${_line}")
            get_filename_component(_dep "${_dir}/${_rel}" ABSOLUTE)
            if(NOT "${_dep}" IN_LIST _seen)
                list(APPEND _pending "${_dep}")
            endif()
        endforeach()
    endwhile()

    # The workspace's own manifest carries [profile] (per-package debug-assertions), and its
    # .cargo/config.toml the rustflags; neither is any crate's path dependency. Without them
    # an edit to the [profile] table left every .a whose sources did not change built with the
    # OLD flags: disarming cdrom-rust left cdrom.sys armed, its asserts firing, on a green
    # warm build. add_cargo_module's cells list these too (gcc.cmake).
    # Cargo.lock is left to callers: tools/test_build_invalidation.py's lockfile control
    # proves a missing lock edge is detectable, and path crates do not move with the lock.
    # In the real workspace both files are replaced by the parts that can change an output.
    reactos_rust_workspace_inputs(_ws_inputs "${workspace}" Cargo.toml)
    list(APPEND _srcs ${_ws_inputs})
    if(EXISTS "${workspace}/.cargo/config.toml")
        get_filename_component(_cfg "${workspace}/.cargo/config.toml" ABSOLUTE)
        list(APPEND _srcs "${_cfg}")
    endif()

    list(REMOVE_DUPLICATES _srcs)
    set(${out_var} ${_srcs} PARENT_SCOPE)
endfunction()

# rust_staticlib_variant(<name> <crate> "<features>" <defaults> [extra DEPENDS...]
#                        [ENV <VAR=value>...])
#
# One user-mode staticlib build of workspace crate <crate> with exactly <features>
# (cargo defaults off unless <defaults>), copied to ${CMAKE_CURRENT_BINARY_DIR}/lib<name>.a,
# with a `rust_<name>` target and `<name>_LIB` set in the caller. Each variant gets its own
# target dir: rust_storage_target allows one owner per crate artifact, and a crate built
# with several feature sets (crt-startup-rust's personalities) needs one per set. Extra
# arguments are extra DEPENDS, for sources the crate compiles from outside itself; after
# ENV, environment for cargo (`RUSTFLAGS=...`: i386 user code that needs SSE2, as the
# workspace config gives i686 -sse,-sse2).
function(rust_staticlib_variant name crate features defaults)
    cmake_parse_arguments(_V "" "" "ENV" ${ARGN})
    set(_ws "${CMAKE_SOURCE_DIR}/sdk/lib/rust")
    if(ARCH STREQUAL "i386")
        set(_triple "i686-pc-windows-gnu")
    elseif(ARCH STREQUAL "amd64")
        set(_triple "x86_64-pc-windows-gnu")
    elseif(ARCH STREQUAL "arm64")
        set(_triple "aarch64-pc-windows-gnullvm")
    endif()
    set(_dir "${CMAKE_CURRENT_BINARY_DIR}/rust-${name}-target")
    set(_lib "${CMAKE_CURRENT_BINARY_DIR}/lib${name}.a")
    string(REPLACE "-" "_" _artifact "${crate}")
    rust_crate_sources(_srcs "${_ws}" ${crate})
    set(_feat)
    if(NOT defaults)
        list(APPEND _feat --no-default-features)
    endif()
    if(features)
        list(APPEND _feat --features ${features})
    endif()
    add_custom_command(
        OUTPUT ${_lib}
        COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${_dir} ${_V_ENV}
            cargo build --release --target ${_triple} -p ${crate} ${_feat}
                --manifest-path ${_ws}/Cargo.toml
        COMMAND ${CMAKE_COMMAND} -E copy ${_dir}/${_triple}/release/lib${_artifact}.a ${_lib}
        DEPENDS ${_srcs} ${_ws}/${crate}/Cargo.toml ${_V_UNPARSED_ARGUMENTS}
        WORKING_DIRECTORY ${_ws}
        COMMENT "Building ${crate} [${features}] (${_triple})"
        VERBATIM)
    add_custom_target(rust_${name} DEPENDS ${_lib})
    set(${name}_LIB ${_lib} PARENT_SCOPE)
endfunction()

# guid_data_library(<name>)
#
# A GUID data library (uuid, dxguid, ...) whose code is the generated crate sdk/lib/rust/<name>-rust
# (`tools/codegen guid-lib`, vibeos_codegen::guidlib::CRATES). The caller declares the C as
# `<name>_c` EXCLUDE_FROM_ALL: the generator's input only, never linked, so port_audit does not
# count it as shipped C. `<name>` is an IMPORTED target at the Rust archive, lib<name>.a in the
# current binary dir (where the C archive used to be), so consumers link and depend on it as
# before. It depends on `<name>_c` too: any build that links a consumer then has the archive the
# guid_libs_fresh lint regenerates the crate from.
#
# The crate is an rlib (data only: no panic handler, no core), built here and copied to
# lib<name>.a; an rlib is an ordinary ar archive. Every `<name>_c` is also a dependency of the
# ALL target guid_c_references: cargo cells link these libraries by engine name rather than
# through the cmake target, so without it a build need not produce the archives the lint reads.
function(guid_data_library name)
    if(ARCH STREQUAL "i386")
        set(_triple "i686-pc-windows-gnu")
    elseif(ARCH STREQUAL "amd64")
        set(_triple "x86_64-pc-windows-gnu")
    elseif(ARCH STREQUAL "arm64")
        set(_triple "aarch64-pc-windows-gnullvm")
    endif()
    set(_ws "${CMAKE_SOURCE_DIR}/sdk/lib/rust")
    set(_dir "${CMAKE_CURRENT_BINARY_DIR}/rust-${name}-target")
    set(_lib "${CMAKE_CURRENT_BINARY_DIR}/lib${name}.a")
    string(REPLACE "-" "_" _artifact "${name}-rust")
    rust_crate_sources(_srcs "${_ws}" ${name}-rust)
    add_custom_command(
        OUTPUT ${_lib}
        COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${_dir}
            cargo build --release --target ${_triple} -p ${name}-rust
                --manifest-path ${_ws}/Cargo.toml
        COMMAND ${CMAKE_COMMAND} -E copy ${_dir}/${_triple}/release/lib${_artifact}.rlib ${_lib}
        DEPENDS ${_srcs} ${_ws}/${name}-rust/Cargo.toml
        WORKING_DIRECTORY ${_ws}
        COMMENT "Building GUID data ${name}-rust (${_triple})"
        VERBATIM)
    add_custom_target(rust_${name} DEPENDS ${_lib})
    add_library(${name} STATIC IMPORTED GLOBAL)
    set_target_properties(${name} PROPERTIES IMPORTED_LOCATION ${_lib})
    add_dependencies(${name} rust_${name} ${name}_c)
    guid_c_reference(${name}_c)
endfunction()

# guid_c_reference(<target>): build the EXCLUDE_FROM_ALL C reference <target> in every build
# (it stays undeclared as shipping C), for the guid_libs_fresh lint. `livecd` depends on
# guid_c_references (boot/boot_images.cmake): vibeos-cli builds livecd, not ALL.
function(guid_c_reference target)
    if(NOT TARGET guid_c_references)
        add_custom_target(guid_c_references ALL)
    endif()
    add_dependencies(guid_c_references ${target})
endfunction()

