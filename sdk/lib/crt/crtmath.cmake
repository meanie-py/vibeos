
list(APPEND CRTMATH_SOURCE
    ${CRT_FLOAT_SOURCE}
    ${CRT_MATH_SOURCE}
)

list(APPEND CRTMATH_ASM_SOURCE
    ${CRT_FLOAT_ASM_SOURCE}
    ${CRT_MATH_ASM_SOURCE}
)

add_asm_files(crtmath_asm ${CRTMATH_ASM_SOURCE})

# No module links crtmath (or `crt`, which folds its objects in): msvcrt.dll's libm is
# cnt-rust's cabi math, and ucrtbase's is Rust. It is built only as an ORACLE -- the reference
# surface the ucrt Tier-2 difftest and cnt-difftest grade the Rust against -- which ucrtbase's
# add_dependencies() requests. EXCLUDE_FROM_ALL says so, and keeps its ~150 TUs out of
# port_audit's live-C count (`tools/link_pulls.py --linking libcrtmath.a`: none, all arches).
add_library(crtmath EXCLUDE_FROM_ALL ${CRTMATH_SOURCE} ${crtmath_asm})
target_compile_definitions(crtmath PRIVATE
    USE_MSVCRT_PREFIX
    __fma3_lib_init=__acrt_initialize_fma3
)
add_dependencies(crtmath psdk asm)
