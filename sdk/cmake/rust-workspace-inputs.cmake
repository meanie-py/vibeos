# What a Rust edge depends on in place of the workspace's Cargo.toml and Cargo.lock.
#
# Both files change whenever anyone adds a crate, and every cell depended on them whole, so
# each such merge rebuilt ~707 cells per arch in every lane. vibeos-build `workspace-inputs`
# projects the parts that can change an output (workspace_inputs.rs says which and why) and
# rewrites the projection only when those change. It must be a BYPRODUCT: that gives the edge
# restat, so Ninja re-checks its consumers after it runs instead of trusting the mtimes the
# edit left. The OUTPUT, `raw`, is the exact bytes it was made from.

# Declare the edge for <workspace>. Call once, before anything asks for its inputs.
function(reactos_project_rust_workspace workspace)
    get_filename_component(_ws "${workspace}" ABSOLUTE)
    set(_dir "${CMAKE_BINARY_DIR}/CMakeFiles/rust-workspace-inputs")
    set(_tool "${REACTOS_SOURCE_DIR}/tools/vibeos-build/src")
    add_custom_command(
        OUTPUT "${_dir}/raw"
        BYPRODUCTS "${_dir}/inputs.json"
        COMMAND "${REACTOS_SOURCE_DIR}/tools/build-infra" workspace-inputs
            --workspace "${_ws}" --dir "${_dir}"
        DEPENDS "${_ws}/Cargo.toml" "${_ws}/Cargo.lock"
            "${REACTOS_SOURCE_DIR}/tools/build-infra" "${_tool}/workspace_inputs.rs"
        COMMENT "Projecting the Rust workspace's build inputs"
        VERBATIM)
    add_custom_target(vibeos_rust_workspace_inputs DEPENDS "${_dir}/raw")
    set_property(GLOBAL PROPERTY _VIBEOS_RUST_WORKSPACE "${_ws}")
    set_property(GLOBAL PROPERTY _VIBEOS_RUST_WORKSPACE_INPUTS "${_dir}/inputs.json")
endfunction()

# <out> = the projection if <workspace> has one, else the existing files of <fallback...>.
function(reactos_rust_workspace_inputs out workspace)
    get_filename_component(_ws "${workspace}" ABSOLUTE)
    get_property(_projected GLOBAL PROPERTY _VIBEOS_RUST_WORKSPACE)
    if(_projected AND _ws STREQUAL _projected)
        get_property(_inputs GLOBAL PROPERTY _VIBEOS_RUST_WORKSPACE_INPUTS)
    else()
        set(_inputs)
        foreach(_name IN LISTS ARGN)
            if(EXISTS "${_ws}/${_name}")
                list(APPEND _inputs "${_ws}/${_name}")
            endif()
        endforeach()
    endif()
    set(${out} ${_inputs} PARENT_SCOPE)
endfunction()
