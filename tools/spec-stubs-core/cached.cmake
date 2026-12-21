# cmake -DNIGHTLY=<toolchain> -DSRC=<this dir> -DJSON=<target json> -DTARGET_DIR=<cargo dir>
#       -DSYSROOT=<dir> -P cached.cmake
#
# The spec2def stubs' i386 sysroot, from a host-wide store when one with the same key was
# built anywhere: the `-Z build-std` run below costs 2-4 minutes of every fresh i386 tree's
# ninja-prime (3m29s, 2026-12-20), and its output depends only on the key's inputs. Key: the
# toolchain (its name and `rustc -vV`), and the bytes of this crate, its target json and
# these scripts. A stored rlib that no longer matches its recorded digest fails the build.
# Store: $VIBEOS_SPEC_STUBS_STORE, else ~/.cache/vibeos/spec-stubs-core; 0 turns it off.
# It keeps the 4 most recently used sysroots. Retires with the i386 kernel cut (step 7).
cmake_minimum_required(VERSION 3.20)
foreach(_v NIGHTLY SRC JSON TARGET_DIR SYSROOT)
    if(NOT DEFINED ${_v})
        message(FATAL_ERROR "spec-stubs-core: -D${_v}= is required")
    endif()
endforeach()
set(_target i686-kernel)
set(_libdir "${SYSROOT}/lib/rustlib/${_target}/lib")

# Fresh sysroot from a store entry, every rlib checked against the entry's manifest.
function(_lay_out entry)
    file(STRINGS "${entry}/manifest" _rows)
    if(NOT _rows)
        message(FATAL_ERROR "spec-stubs-core: store entry ${entry} has an empty manifest; delete it")
    endif()
    file(REMOVE_RECURSE "${SYSROOT}")
    file(MAKE_DIRECTORY "${_libdir}")
    foreach(_row IN LISTS _rows)
        string(REPLACE " " ";" _row "${_row}")
        list(GET _row 0 _want)
        list(GET _row 1 _name)
        file(SHA256 "${entry}/${_name}" _got)
        if(NOT _got STREQUAL _want)
            message(FATAL_ERROR "spec-stubs-core: ${entry}/${_name} does not match its digest; delete ${entry}")
        endif()
        file(COPY "${entry}/${_name}" DESTINATION "${_libdir}")
    endforeach()
endfunction()

set(_store "$ENV{VIBEOS_SPEC_STUBS_STORE}")
if(_store STREQUAL "")
    if("$ENV{HOME}" STREQUAL "")
        set(_store 0)
    else()
        set(_store "$ENV{HOME}/.cache/vibeos/spec-stubs-core")
    endif()
endif()

if(NOT _store STREQUAL "0")
    execute_process(
        COMMAND ${CMAKE_COMMAND} -E env RUSTUP_TOOLCHAIN=${NIGHTLY} rustc -vV
        OUTPUT_VARIABLE _rustc RESULT_VARIABLE _rc)
    if(NOT _rc EQUAL 0)
        message(FATAL_ERROR "spec-stubs-core: rustc -vV for ${NIGHTLY} failed (${_rc})")
    endif()
    set(_key "spec-stubs-core-v1\n${NIGHTLY}\n${_rustc}")
    foreach(_f "${SRC}/Cargo.toml" "${SRC}/Cargo.lock" "${SRC}/src/lib.rs"
               "${SRC}/sysroot.cmake" "${SRC}/cached.cmake" "${JSON}")
        file(SHA256 "${_f}" _h)
        string(APPEND _key "${_h}\n")
    endforeach()
    string(SHA256 _key "${_key}")
    set(_entry "${_store}/${_key}")
    if(EXISTS "${_entry}/manifest")
        _lay_out("${_entry}")
        file(TOUCH "${_entry}/manifest") # eviction goes by last use
        message(STATUS "spec-stubs-core: sysroot from the host store (${_key})")
        return()
    endif()
endif()

execute_process(
    COMMAND ${CMAKE_COMMAND} -E env RUSTUP_TOOLCHAIN=${NIGHTLY} CARGO_TARGET_DIR=${TARGET_DIR}
        cargo build --release --locked --target ${JSON} -Z build-std=core
        --manifest-path ${SRC}/Cargo.toml
    RESULT_VARIABLE _rc)
if(NOT _rc EQUAL 0)
    message(FATAL_ERROR "spec-stubs-core: cargo build failed (${_rc})")
endif()
set(DEPS "${TARGET_DIR}/${_target}/release/deps")
set(TARGET ${_target})
include("${SRC}/sysroot.cmake")

if(NOT _store STREQUAL "0")
    # Publish whole or not at all: build the entry beside the store, then rename it in.
    string(RANDOM LENGTH 12 _nonce)
    set(_staging "${_store}/.${_key}.${_nonce}.tmp")
    file(MAKE_DIRECTORY "${_staging}")
    file(GLOB _rlibs "${_libdir}/*.rlib")
    set(_manifest "")
    foreach(_r IN LISTS _rlibs)
        get_filename_component(_name "${_r}" NAME)
        file(SHA256 "${_r}" _h)
        file(COPY "${_r}" DESTINATION "${_staging}")
        string(APPEND _manifest "${_h} ${_name}\n")
    endforeach()
    file(WRITE "${_staging}/manifest" "${_manifest}")
    file(RENAME "${_staging}" "${_entry}" RESULT _moved)
    if(NOT _moved EQUAL 0)
        file(REMOVE_RECURSE "${_staging}") # another tree published it first
    endif()
    # Keep the 4 most recently used.
    file(GLOB _entries LIST_DIRECTORIES true "${_store}/*/manifest")
    list(LENGTH _entries _n)
    if(_n GREATER 4)
        set(_dated "")
        foreach(_m IN LISTS _entries)
            file(TIMESTAMP "${_m}" _t "%Y%m%d%H%M%S" UTC)
            list(APPEND _dated "${_t}|${_m}")
        endforeach()
        list(SORT _dated ORDER DESCENDING)
        list(SUBLIST _dated 4 -1 _old)
        foreach(_o IN LISTS _old)
            string(REGEX REPLACE "^[0-9]+\\|" "" _m "${_o}")
            get_filename_component(_d "${_m}" DIRECTORY)
            file(REMOVE_RECURSE "${_d}")
        endforeach()
    endif()
endif()
