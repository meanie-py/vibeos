
list(APPEND LIBCNTPR_MEM_SOURCE
    mem/memccpy.c
    mem/memcmp.c
    mem/memicmp.c
)

if(ARCH STREQUAL "i386")
    list(APPEND LIBCNTPR_MEM_ASM_SOURCE
        mem/i386/memchr_asm.s
        mem/i386/memmove_asm.s
        mem/i386/memset_asm.s
    )
    list(APPEND CRT_MEM_ASM_SOURCE
        ${LIBCNTPR_MEM_ASM_SOURCE}
    )
else()
    list(APPEND LIBCNTPR_MEM_SOURCE
        mem/memchr.c
        mem/memcpy.c
        mem/memmove.c
        mem/memset.c
    )
endif()

list(APPEND CRT_MEM_SOURCE
    ${LIBCNTPR_MEM_SOURCE}
)

# Needed by ext2fs. Should use RtlCompareMemory instead?
# The body is Rust (sdk/lib/rust/memcmp-rust/op/memcmp.rs, which the cargo cells link as
# engine:crate:memcmp-rust): one object, guarded against calling itself by scan_mem_self_calls.
add_rust_object(_memcmp_obj ${CMAKE_SOURCE_DIR}/sdk/lib/rust/memcmp-rust/op/memcmp.rs)
add_library(memcmp STATIC ${_memcmp_obj})
set_target_properties(memcmp PROPERTIES LINKER_LANGUAGE C)
add_dependencies(memcmp psdk)
