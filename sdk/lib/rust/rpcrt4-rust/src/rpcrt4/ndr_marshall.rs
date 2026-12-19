use crate::rpcrt4::ndr_contexthandle::NDRCContextMarshall;
use crate::rpcrt4::ndr_contexthandle::NDRCContextUnmarshall;
use crate::rpcrt4::ndr_contexthandle::NDRSContextMarshall2;
use crate::rpcrt4::ndr_contexthandle::NDRSContextUnmarshall2;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerFree;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerInsertRefId;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerQueryPointer;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerQueryRefId;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut NdrMarshaller: [NDR_MARSHALL; 128] =
    [
        None,
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrPointerMarshall,
        ),
        Some(
            NdrPointerMarshall,
        ),
        Some(
            NdrPointerMarshall,
        ),
        Some(
            NdrPointerMarshall,
        ),
        Some(
            NdrSimpleStructMarshall,
        ),
        Some(
            NdrSimpleStructMarshall,
        ),
        Some(
            NdrConformantStructMarshall,
        ),
        Some(
            NdrConformantStructMarshall,
        ),
        Some(
            NdrConformantVaryingStructMarshall,
        ),
        Some(
            NdrComplexStructMarshall,
        ),
        Some(
            NdrConformantArrayMarshall,
        ),
        Some(
            NdrConformantVaryingArrayMarshall,
        ),
        Some(
            NdrFixedArrayMarshall,
        ),
        Some(
            NdrFixedArrayMarshall,
        ),
        Some(
            NdrVaryingArrayMarshall,
        ),
        Some(
            NdrVaryingArrayMarshall,
        ),
        Some(
            NdrComplexArrayMarshall,
        ),
        Some(
            NdrConformantStringMarshall,
        ),
        None,
        None,
        Some(
            NdrConformantStringMarshall,
        ),
        Some(
            NdrNonConformantStringMarshall,
        ),
        None,
        None,
        None,
        Some(
            NdrEncapsulatedUnionMarshall,
        ),
        Some(
            NdrNonEncapsulatedUnionMarshall,
        ),
        Some(
            NdrByteCountPointerMarshall,
        ),
        Some(
            NdrXmitOrRepAsMarshall,
        ),
        Some(
            NdrXmitOrRepAsMarshall,
        ),
        Some(
            NdrInterfacePointerMarshall,
        ),
        Some(
            NdrContextHandleMarshall,
        ),
        None,
        None,
        None,
        Some(
            NdrUserMarshalMarshall,
        ),
        None,
        None,
        Some(
            NdrRangeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        Some(
            NdrBaseTypeMarshall,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

#[no_mangle]
pub static mut NdrUnmarshaller: [NDR_UNMARSHALL; 128] =
    [
        None,
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrPointerUnmarshall,
        ),
        Some(
            NdrPointerUnmarshall,
        ),
        Some(
            NdrPointerUnmarshall,
        ),
        Some(
            NdrPointerUnmarshall,
        ),
        Some(
            NdrSimpleStructUnmarshall,
        ),
        Some(
            NdrSimpleStructUnmarshall,
        ),
        Some(
            NdrConformantStructUnmarshall,
        ),
        Some(
            NdrConformantStructUnmarshall,
        ),
        Some(
            NdrConformantVaryingStructUnmarshall,
        ),
        Some(
            NdrComplexStructUnmarshall,
        ),
        Some(
            NdrConformantArrayUnmarshall,
        ),
        Some(
            NdrConformantVaryingArrayUnmarshall,
        ),
        Some(
            NdrFixedArrayUnmarshall,
        ),
        Some(
            NdrFixedArrayUnmarshall,
        ),
        Some(
            NdrVaryingArrayUnmarshall,
        ),
        Some(
            NdrVaryingArrayUnmarshall,
        ),
        Some(
            NdrComplexArrayUnmarshall,
        ),
        Some(
            NdrConformantStringUnmarshall,
        ),
        None,
        None,
        Some(
            NdrConformantStringUnmarshall,
        ),
        Some(
            NdrNonConformantStringUnmarshall,
        ),
        None,
        None,
        None,
        Some(
            NdrEncapsulatedUnionUnmarshall,
        ),
        Some(
            NdrNonEncapsulatedUnionUnmarshall,
        ),
        Some(
            NdrByteCountPointerUnmarshall,
        ),
        Some(
            NdrXmitOrRepAsUnmarshall,
        ),
        Some(
            NdrXmitOrRepAsUnmarshall,
        ),
        Some(
            NdrInterfacePointerUnmarshall,
        ),
        Some(
            NdrContextHandleUnmarshall,
        ),
        None,
        None,
        None,
        Some(
            NdrUserMarshalUnmarshall,
        ),
        None,
        None,
        Some(
            NdrRangeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        Some(
            NdrBaseTypeUnmarshall,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

#[no_mangle]
pub static mut NdrBufferSizer: [NDR_BUFFERSIZE; 128] =
    [
        None,
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrPointerBufferSize,
        ),
        Some(
            NdrPointerBufferSize,
        ),
        Some(
            NdrPointerBufferSize,
        ),
        Some(
            NdrPointerBufferSize,
        ),
        Some(
            NdrSimpleStructBufferSize,
        ),
        Some(
            NdrSimpleStructBufferSize,
        ),
        Some(
            NdrConformantStructBufferSize,
        ),
        Some(
            NdrConformantStructBufferSize,
        ),
        Some(
            NdrConformantVaryingStructBufferSize,
        ),
        Some(
            NdrComplexStructBufferSize,
        ),
        Some(
            NdrConformantArrayBufferSize,
        ),
        Some(
            NdrConformantVaryingArrayBufferSize,
        ),
        Some(
            NdrFixedArrayBufferSize,
        ),
        Some(
            NdrFixedArrayBufferSize,
        ),
        Some(
            NdrVaryingArrayBufferSize,
        ),
        Some(
            NdrVaryingArrayBufferSize,
        ),
        Some(
            NdrComplexArrayBufferSize,
        ),
        Some(
            NdrConformantStringBufferSize,
        ),
        None,
        None,
        Some(
            NdrConformantStringBufferSize,
        ),
        Some(
            NdrNonConformantStringBufferSize,
        ),
        None,
        None,
        None,
        Some(
            NdrEncapsulatedUnionBufferSize,
        ),
        Some(
            NdrNonEncapsulatedUnionBufferSize,
        ),
        Some(
            NdrByteCountPointerBufferSize,
        ),
        Some(
            NdrXmitOrRepAsBufferSize,
        ),
        Some(
            NdrXmitOrRepAsBufferSize,
        ),
        Some(
            NdrInterfacePointerBufferSize,
        ),
        Some(
            NdrContextHandleBufferSize,
        ),
        None,
        None,
        None,
        Some(
            NdrUserMarshalBufferSize,
        ),
        None,
        None,
        Some(
            NdrRangeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        Some(
            NdrBaseTypeBufferSize,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

#[no_mangle]
pub static mut NdrMemorySizer: [NDR_MEMORYSIZE; 128] =
    [
        None,
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrPointerMemorySize,
        ),
        Some(
            NdrPointerMemorySize,
        ),
        Some(
            NdrPointerMemorySize,
        ),
        Some(
            NdrPointerMemorySize,
        ),
        Some(
            NdrSimpleStructMemorySize,
        ),
        Some(
            NdrSimpleStructMemorySize,
        ),
        Some(
            NdrConformantStructMemorySize,
        ),
        Some(
            NdrConformantStructMemorySize,
        ),
        Some(
            NdrConformantVaryingStructMemorySize,
        ),
        Some(
            NdrComplexStructMemorySize,
        ),
        Some(
            NdrConformantArrayMemorySize,
        ),
        Some(
            NdrConformantVaryingArrayMemorySize,
        ),
        Some(
            NdrFixedArrayMemorySize,
        ),
        Some(
            NdrFixedArrayMemorySize,
        ),
        Some(
            NdrVaryingArrayMemorySize,
        ),
        Some(
            NdrVaryingArrayMemorySize,
        ),
        Some(
            NdrComplexArrayMemorySize,
        ),
        Some(
            NdrConformantStringMemorySize,
        ),
        None,
        None,
        Some(
            NdrConformantStringMemorySize,
        ),
        Some(
            NdrNonConformantStringMemorySize,
        ),
        None,
        None,
        None,
        Some(
            NdrEncapsulatedUnionMemorySize,
        ),
        Some(
            NdrNonEncapsulatedUnionMemorySize,
        ),
        Some(
            NdrByteCountPointerMemorySize,
        ),
        Some(
            NdrXmitOrRepAsMemorySize,
        ),
        Some(
            NdrXmitOrRepAsMemorySize,
        ),
        Some(
            NdrInterfacePointerMemorySize,
        ),
        None,
        None,
        None,
        None,
        Some(
            NdrUserMarshalMemorySize,
        ),
        None,
        None,
        Some(
            NdrRangeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        Some(
            NdrBaseTypeMemorySize,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

#[no_mangle]
pub static mut NdrFreer: [NDR_FREE; 128] =
    [
        None,
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrPointerFree,
        ),
        Some(
            NdrPointerFree,
        ),
        Some(
            NdrPointerFree,
        ),
        Some(
            NdrPointerFree,
        ),
        Some(
            NdrSimpleStructFree,
        ),
        Some(
            NdrSimpleStructFree,
        ),
        Some(
            NdrConformantStructFree,
        ),
        Some(
            NdrConformantStructFree,
        ),
        Some(
            NdrConformantVaryingStructFree,
        ),
        Some(
            NdrComplexStructFree,
        ),
        Some(
            NdrConformantArrayFree,
        ),
        Some(
            NdrConformantVaryingArrayFree,
        ),
        Some(
            NdrFixedArrayFree,
        ),
        Some(
            NdrFixedArrayFree,
        ),
        Some(
            NdrVaryingArrayFree,
        ),
        Some(
            NdrVaryingArrayFree,
        ),
        Some(
            NdrComplexArrayFree,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(
            NdrEncapsulatedUnionFree,
        ),
        Some(
            NdrNonEncapsulatedUnionFree,
        ),
        None,
        Some(
            NdrXmitOrRepAsFree,
        ),
        Some(
            NdrXmitOrRepAsFree,
        ),
        Some(
            NdrInterfacePointerFree,
        ),
        None,
        None,
        None,
        None,
        Some(
            NdrUserMarshalFree,
        ),
        None,
        None,
        Some(
            NdrRangeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        Some(
            NdrBaseTypeFree,
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

// WINE_DEFAULT_DEBUG_CHANNEL(ole); -- debug-channel macro, no Rust declaration emitted.
/// ndr_marshall.c `NDR_LOCAL_UINT32_READ` (every target here is little-endian): an unaligned
/// 32-bit load from the wire buffer. Returns the UINT32 the name promises: the C's 64-bit form
/// builds it with MAKELONG, a signed LONG that sign-extends into a ULONG_PTR count for values
/// >= 2^31, while its i386 form is a plain UINT32 read. This follows the i386 form.
#[inline(always)]
unsafe fn NDR_LOCAL_UINT32_READ(pchar: *const u8) -> u32 {
    core::ptr::read_unaligned(pchar as *const u32)
}

/// ndr_marshall.c `NDR_LOCAL_UINT32_WRITE`: an unaligned little-endian 32-bit store.
#[inline(always)]
unsafe fn NDR_LOCAL_UINT32_WRITE(pchar: *mut u8, uint32: u32) {
    core::ptr::write_unaligned(pchar as *mut u32, uint32);
}

// Function-like macros LITTLE_ENDIAN_UINT32_{READ,WRITE}, BIG_ENDIAN_UINT32_{READ,WRITE},
// NDR_LOCAL_UINT32_{READ,WRITE}, STD_OVERFLOW_CHECK, NDR_POINTER_ID are skipped (inlined by the functions).
// NDR_LOCAL_IS_BIG_ENDIAN is undefined, so NDR_LOCAL_UINT32_* resolve to the LITTLE_ENDIAN variants (non-i386 branch).
// Static function prototypes and the NdrMarshaller/NdrUnmarshaller/NdrBufferSizer/NdrMemorySizer/NdrFreer
// data are not declarations emitted here (prototypes are satisfied by the function definitions themselves).

pub const NDR_POINTER_ID_BASE: u32 = 0x20000;

pub const NDR_TABLE_SIZE: u32 = 128;

pub const NDR_TABLE_MASK: u32 = 127;

#[repr(C)]
pub struct NDR_MEMORY_LIST {
    pub magic: ULONG,
    pub size: ULONG,
    pub reserved: ULONG,
    pub next: *mut NDR_MEMORY_LIST,
}

pub const MEML_MAGIC: u32 = 0x4D454D4C; // ('M' << 24 | 'E' << 16 | 'M' << 8 | 'L')

// ndr_marshall.c declares this inside pshpack1.h: it overlays the MIDL format string.
#[repr(C, packed)]
pub struct NDR_RANGE {
    pub type_: u8,
    pub flags_type: u8, // flags in upper nibble, type in lower nibble
    pub low_value: ULONG,
    pub high_value: ULONG,
}

pub const USER_MARSHAL_PTR_PREFIX: DWORD = 0x72657355; // 'U' | 's'<<8 | 'e'<<16 | 'r'<<24

// ndr_marshall.c declares this inside pshpack1.h: it overlays the MIDL format string.
#[repr(C, packed)]
pub struct NDR_CSTRUCT_FORMAT {
    pub type_: u8,
    pub alignment: u8,
    pub memory_size: u16,
    pub offset_to_array_description: i16,
}

pub type NDR_CVSTRUCT_FORMAT = NDR_CSTRUCT_FORMAT;

// The C sizes under pshpack1: a natural-alignment layout moved NDR_RANGE's bounds and
// NDR_LGFARRAY_FORMAT's total_size to offset 4, so every range check read garbage bounds.
const _: () = assert!(core::mem::size_of::<NDR_RANGE>() == 10);
const _: () = assert!(core::mem::size_of::<NDR_CSTRUCT_FORMAT>() == 6);
const _: () = assert!(core::mem::size_of::<NDR_LGFARRAY_FORMAT>() == 6);

// ndr_marshall.c declares this inside pshpack1.h: it overlays the MIDL format string.
#[repr(C, packed)]
pub struct NDR_SMFARRAY_FORMAT {
    pub type_: u8,
    pub alignment: u8,
    pub total_size: u16,
}

// ndr_marshall.c declares this inside pshpack1.h: it overlays the MIDL format string.
#[repr(C, packed)]
pub struct NDR_LGFARRAY_FORMAT {
    pub type_: u8,
    pub alignment: u8,
    pub total_size: ULONG,
}

#[inline]



unsafe extern "C" fn align_length(len: *mut ULONG, align: ::core::ffi::c_uint) {
    *len = (*len).wrapping_add(align as ULONG).wrapping_sub(1 as ULONG)
        & !(align.wrapping_sub(1 as ::core::ffi::c_uint) as ULONG);
}

unsafe extern "C" fn align_pointer(ptr: *mut *mut ::core::ffi::c_uchar, align: ::core::ffi::c_uint) {
    let mut mask: ULONG_PTR = align.wrapping_sub(1 as ::core::ffi::c_uint) as ULONG_PTR;
    *ptr = ((*ptr as ULONG_PTR).wrapping_add(mask) & !mask) as *mut ::core::ffi::c_uchar;
}

unsafe extern "C" fn align_pointer_clear(ptr: *mut *mut ::core::ffi::c_uchar, align: ::core::ffi::c_uint) {
    let mut mask: ULONG_PTR = align.wrapping_sub(1) as ULONG_PTR;
    memset(
        *ptr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (((align as ULONG_PTR).wrapping_sub(*ptr as ULONG_PTR)) & mask) as _,
    );
    *ptr = (((*ptr as ULONG_PTR).wrapping_add(mask)) & !mask) as *mut ::core::ffi::c_uchar;
}

unsafe extern "C" fn align_pointer_offset(
    ptr: *mut *mut ::core::ffi::c_uchar,
    base: *mut ::core::ffi::c_uchar,
    align: ::core::ffi::c_uint,
) {
    let mut mask: ULONG_PTR = (align as ULONG_PTR).wrapping_sub(1 as ULONG_PTR);
    *ptr = base.offset(
        (((*ptr).offset_from(base) as ULONG_PTR).wrapping_add(mask) & !mask) as isize,
    );
}

unsafe extern "C" fn align_pointer_offset_clear(
    ptr: *mut *mut ::core::ffi::c_uchar,
    base: *mut ::core::ffi::c_uchar,
    align: ::core::ffi::c_uint,
) {
    let mut mask: ULONG_PTR = align.wrapping_sub(1 as ::core::ffi::c_uint) as ULONG_PTR;
    memset(
        *ptr as *mut ::core::ffi::c_void,
        (0) as ::core::ffi::c_int,
        (((align as ULONG_PTR).wrapping_sub((*ptr).offset_from(base) as ULONG_PTR)) & mask) as _,
    );
    *ptr = base.offset(
        ((((*ptr).offset_from(base) as ULONG_PTR).wrapping_add(mask)) & !mask) as isize,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrAllocate(pStubMsg: *mut MIDL_STUB_MESSAGE, len: SIZE_T) -> *mut core::ffi::c_void {
    let mut aligned_len: SIZE_T;
    let mut adjusted_len: SIZE_T;
    let mut p: *mut core::ffi::c_void;
    let mut mem_list: *mut NDR_MEMORY_LIST;

    aligned_len = (len + 7) & !7;
    adjusted_len = aligned_len + (core::mem::size_of::<NDR_MEMORY_LIST>()) as SIZE_T;
    /* check for overflow */
    if adjusted_len < len {
        ERR!("overflow of adjusted_len %Id, len %Id\n", adjusted_len, len);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    p = ((*pStubMsg).pfnAllocate.unwrap_unchecked())(adjusted_len);
    if p.is_null() {
        RpcRaiseException(RPC_X_NO_MEMORY as RPC_STATUS);
    }

    mem_list = (p as *mut u8).offset(aligned_len as isize) as *mut NDR_MEMORY_LIST;
    (*mem_list).magic = MEML_MAGIC;
    (*mem_list).size = aligned_len as ULONG;
    (*mem_list).reserved = 0;
    (*mem_list).next = (*pStubMsg).pMemoryList as *mut NDR_MEMORY_LIST;
    (*pStubMsg).pMemoryList = mem_list as *mut core::ffi::c_void;

    return p;
}

unsafe extern "C" fn NdrAllocateZero(stubmsg: *mut MIDL_STUB_MESSAGE, len: SIZE_T) -> *mut core::ffi::c_void {
    let mem: *mut core::ffi::c_void = NdrAllocate(stubmsg, len);
    memset(mem, 0, (len) as _);
    return mem;
}

unsafe extern "C" fn NdrFree(pStubMsg: *mut MIDL_STUB_MESSAGE, Pointer: *mut u8) {
    (*pStubMsg).pfnFree.unwrap_unchecked()(Pointer as *mut core::ffi::c_void);
}

unsafe extern "C" fn IsConformanceOrVariancePresent(pFormat: PFORMAT_STRING) -> BOOL {
    return (*(pFormat as *const ULONG) != (1 as ULONG).wrapping_neg()) as BOOL;
}

unsafe extern "C" fn SkipConformance(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> PFORMAT_STRING {
    return pFormat.offset(4 as isize).offset((*pStubMsg).CorrDespIncrement as isize);
}

unsafe extern "C" fn ReadConformance(pStubMsg: *mut MIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> PFORMAT_STRING {
    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
    if (*pStubMsg).Buffer.add(4) > (*pStubMsg).BufferEnd {
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }
    (*pStubMsg).MaxCount = NDR_LOCAL_UINT32_READ((*pStubMsg).Buffer) as ULONG_PTR;
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4);
    return SkipConformance(pStubMsg, pFormat);
}

unsafe extern "C" fn ReadVariance(pStubMsg: *mut MIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING, MaxValue: ULONG) -> PFORMAT_STRING {
    'done: {
        if !pFormat.is_null() && IsConformanceOrVariancePresent(pFormat) == 0 {
            (*pStubMsg).Offset = 0;
            (*pStubMsg).ActualCount = ((*pStubMsg).MaxCount) as u32;
            break 'done;
        }

        align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
        if (*pStubMsg).Buffer.add(8) > (*pStubMsg).BufferEnd {
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
        (*pStubMsg).Offset = NDR_LOCAL_UINT32_READ((*pStubMsg).Buffer);
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4);

        (*pStubMsg).ActualCount = NDR_LOCAL_UINT32_READ((*pStubMsg).Buffer);
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4);

        if (*pStubMsg).ActualCount > MaxValue
            || (*pStubMsg).ActualCount.wrapping_add((*pStubMsg).Offset) > MaxValue
        {
            ERR!(
                "invalid array bound(s): ActualCount = %ld, Offset = %ld, MaxValue = %ld\n",
                (*pStubMsg).ActualCount,
                (*pStubMsg).Offset,
                MaxValue
            );
            RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
            return core::ptr::null_mut();
        }
    }
    return SkipConformance(pStubMsg, pFormat);
}

unsafe extern "C" fn WriteConformance(pStubMsg: *mut MIDL_STUB_MESSAGE) {
    align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
    if (*pStubMsg).Buffer.add(4) > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize) {
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }
    NDR_LOCAL_UINT32_WRITE((*pStubMsg).Buffer, (*pStubMsg).MaxCount as u32);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4);
}

unsafe extern "C" fn WriteVariance(pStubMsg: *mut MIDL_STUB_MESSAGE) {
    align_pointer_clear(&raw mut (*pStubMsg).Buffer, 4 as ::core::ffi::c_uint);
    if (*pStubMsg).Buffer.offset(8 as isize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar)
            .offset((*pStubMsg).BufferLength as isize)
    {
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }
    NDR_LOCAL_UINT32_WRITE((*pStubMsg).Buffer, (*pStubMsg).Offset);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(4 as isize);
    NDR_LOCAL_UINT32_WRITE((*pStubMsg).Buffer, (*pStubMsg).ActualCount);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(4 as isize);
}

unsafe extern "C" fn SizeConformance(pStubMsg: *mut MIDL_STUB_MESSAGE) {
    align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), 4 as core::ffi::c_uint);
    if (*pStubMsg).BufferLength.wrapping_add(4 as ULONG) < (*pStubMsg).BufferLength {
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }
    (*pStubMsg).BufferLength = (*pStubMsg).BufferLength.wrapping_add(4 as ULONG);
}

unsafe extern "C" fn SizeVariance(pStubMsg: *mut MIDL_STUB_MESSAGE) {
    align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), 4 as ::core::ffi::c_uint);
    if (*pStubMsg).BufferLength.wrapping_add(8 as ULONG) < (*pStubMsg).BufferLength {
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }
    (*pStubMsg).BufferLength = (*pStubMsg).BufferLength.wrapping_add(8 as ULONG);
}
#[no_mangle]
pub unsafe extern "C" fn ComputeConformanceOrVariance(
    pStubMsg: *mut MIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
    def: ULONG_PTR,
    pCount: *mut ULONG_PTR,
) -> PFORMAT_STRING {
    let dtype: BYTE = (*pFormat.offset(0 as isize) & 0xf) as BYTE;
    let ofs: i16 = *(pFormat.offset(2 as isize) as *const i16);
    let mut ptr: LPVOID = core::ptr::null_mut();
    let mut data: ULONG_PTR = 0 as ULONG_PTR;

    'finish_conf: {
        if IsConformanceOrVariancePresent(pFormat) == 0 {
            /* null descriptor */
            *pCount = def;
            break 'finish_conf;
        }

        'done_conf_grab: {
            match (*pFormat.offset(0 as isize) & 0xf0) as i32 {
                __c if __c == FC_NORMAL_CONFORMANCE as _ => {
                    TRACE!("normal conformance, ofs=%d\n", ofs as i32);
                    ptr = pMemory as LPVOID;
                }
                __c if __c == FC_POINTER_CONFORMANCE as _ => {
                    TRACE!("pointer conformance, ofs=%d\n", ofs as i32);
                    ptr = (*pStubMsg).Memory as LPVOID;
                }
                __c if __c == FC_TOP_LEVEL_CONFORMANCE as _ => {
                    TRACE!("toplevel conformance, ofs=%d\n", ofs as i32);
                    if !(*pStubMsg).StackTop.is_null() {
                        ptr = (*pStubMsg).StackTop as LPVOID;
                    } else {
                        /* -Os mode, *pCount is already set */
                        break 'finish_conf;
                    }
                }
                __c if __c == FC_CONSTANT_CONFORMANCE as _ => {
                    data = (ofs as DWORD
                        | ((*pFormat.offset(1 as isize) as DWORD) << 16))
                        as ULONG_PTR;
                    TRACE!("constant conformance, val=%Id\n", data);
                    *pCount = data;
                    break 'finish_conf;
                }
                __c if __c == FC_TOP_LEVEL_MULTID_CONFORMANCE as _ => {
                    FIXME!("toplevel multidimensional conformance, ofs=%d\n", ofs as i32);
                    if !(*pStubMsg).StackTop.is_null() {
                        ptr = (*pStubMsg).StackTop as LPVOID;
                    } else {
                        /* ? */
                        break 'done_conf_grab;
                    }
                }
                _ => {
                    FIXME!(
                        "unknown conformance type %x, expect crash.\n",
                        (*pFormat.offset(0 as isize) & 0xf0) as i32
                    );
                    break 'finish_conf;
                }
            }

            match (*pFormat.offset(1 as isize) as i32) as u32 {
                FC_DEREFERENCE => {
                    ptr = *((ptr as *mut u8).offset(ofs as isize) as *mut LPVOID);
                }
                FC_CALLBACK => {
                    let old_stack_top: *mut u8 = (*pStubMsg).StackTop;
                    let mut max_count: ULONG_PTR = 0;
                    let old_max_count: ULONG_PTR = (*pStubMsg).MaxCount;

                    (*pStubMsg).StackTop = ptr as *mut u8;

                    /* ofs is index into StubDesc->apfnExprEval */
                    TRACE!("callback conformance into apfnExprEval[%d]\n", ofs as i32);
                    (*(*(*pStubMsg).StubDesc).apfnExprEval.offset(ofs as isize))
                        .unwrap_unchecked()(pStubMsg);

                    (*pStubMsg).StackTop = old_stack_top;

                    /* the callback function always stores the computed value in MaxCount */
                    max_count = (*pStubMsg).MaxCount;
                    (*pStubMsg).MaxCount = old_max_count;
                    *pCount = max_count;
                    break 'finish_conf;
                }
                _ => {
                    ptr = ((ptr as *mut u8).offset(ofs as isize)) as LPVOID;
                }
            }

            match (dtype as i32) as u32 {
                FC_LONG | FC_ULONG => {
                    data = *(ptr as *mut DWORD) as ULONG_PTR;
                }
                FC_SHORT => {
                    data = *(ptr as *mut SHORT) as ULONG_PTR;
                }
                FC_USHORT => {
                    data = *(ptr as *mut USHORT) as ULONG_PTR;
                }
                FC_CHAR | FC_SMALL => {
                    data = *(ptr as *mut CHAR) as ULONG_PTR;
                }
                FC_BYTE | FC_USMALL => {
                    data = *(ptr as *mut UCHAR) as ULONG_PTR;
                }
                FC_HYPER => {
                    data = *(ptr as *mut ULONGLONG) as ULONG_PTR;
                }
                _ => {
                    FIXME!("unknown conformance data type %x\n", dtype as i32);
                    break 'done_conf_grab;
                }
            }
        }

        /* done_conf_grab */
        match (*pFormat.offset(1 as isize) as i32) as u32 {
            FC_DEREFERENCE | 0 => {
                /* already handled / no op */
                *pCount = data;
            }
            FC_ADD_1 => {
                *pCount = data.wrapping_add(1 as ULONG_PTR);
            }
            FC_SUB_1 => {
                *pCount = data.wrapping_sub(1 as ULONG_PTR);
            }
            FC_MULT_2 => {
                *pCount = data.wrapping_mul(2 as ULONG_PTR);
            }
            FC_DIV_2 => {
                *pCount = data.wrapping_div(2 as ULONG_PTR);
            }
            _ => {
                FIXME!("unknown conformance op %d\n", *pFormat.offset(1 as isize) as i32);
                break 'finish_conf;
            }
        }
    }

    /* finish_conf */
    TRACE!("resulting conformance is %Id\n", *pCount);

    return SkipConformance(pStubMsg, pFormat);
}

unsafe extern "C" fn SkipVariance(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> PFORMAT_STRING {
    SkipConformance(pStubMsg, pFormat)
}

unsafe extern "C" fn safe_multiply(a: ULONG, b: ULONG) -> ULONG {
    let mut ret: ULONGLONG = (a as ULONGLONG) * (b as ULONGLONG);
    if ret > 0xffffffff {
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
        return 0;
    }
    return ret as ULONG;
}

/// Whether `size` bytes from `buffer` stay at or below `end`.
///
/// The arithmetic is on addresses, not pointers. `Buffer.add(size) < Buffer` is UB once it
/// leaves the allocation, and in release builds the wraparound guard did not hold: a hostile
/// wire size near the top of the address space wrapped below `end` and passed. Wine
/// 967ad7b0 / validate_size fixed the same thing in the C by comparing as ULONG_PTR.
pub(crate) fn size_fits(buffer: *const u8, end: *const u8, size: ULONG) -> bool {
    matches!((buffer as usize).checked_add(size as usize), Some(last) if last <= end as usize)
}

macro_rules! validate_size {
    ($msg:expr, $end:expr, $size:expr) => {{
        let (msg, end, size): (*mut MIDL_STUB_MESSAGE, *mut u8, ULONG) = ($msg, $end, $size);
        if !size_fits((*msg).Buffer, end, size) {
            ERR!("buffer overflow - Buffer = %p, end = %p, size = %lu\n", (*msg).Buffer, end, size);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    }};
}

unsafe extern "C" fn safe_buffer_increment(pStubMsg: *mut MIDL_STUB_MESSAGE, size: ULONG) {
    let end = ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).wrapping_add((*pStubMsg).BufferLength as usize);
    validate_size!(pStubMsg, end, size);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(size as usize);
}

unsafe extern "C" fn safe_buffer_length_increment(pStubMsg: *mut MIDL_STUB_MESSAGE, size: ULONG) {
    if (*pStubMsg).BufferLength.wrapping_add(size) < (*pStubMsg).BufferLength {
        ERR!(
            "buffer length overflow - BufferLength = %lu, size = %lu\n",
            (*pStubMsg).BufferLength,
            size
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }
    (*pStubMsg).BufferLength = (*pStubMsg).BufferLength.wrapping_add(size);
}

unsafe extern "C" fn safe_copy_from_buffer(pStubMsg: *mut MIDL_STUB_MESSAGE, p: *mut core::ffi::c_void, size: ULONG) {
    validate_size!(pStubMsg, (*pStubMsg).BufferEnd, size);
    if p == (*pStubMsg).Buffer as *mut core::ffi::c_void {
        ERR!("pointer is the same as the buffer\n");
    }
    memcpy(p, (*pStubMsg).Buffer as *const core::ffi::c_void, size as usize);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(size as usize);
}

// Marshalling does NOT validate the buffer: Windows doesn't. Wine 2df4819d dropped the check
// with a conformance test that marshals into RpcMsg->Buffer = 0xdeadbeef, BufferLength = 1 and
// expects success. The check raised RPC_X_BAD_STUB_DATA where Windows succeeds. The sizing pass
// is what bounds this buffer; unmarshalling keeps its checks.
unsafe extern "C" fn copy_to_buffer(pStubMsg: *mut MIDL_STUB_MESSAGE, p: *const core::ffi::c_void, size: ULONG) {
    memcpy((*pStubMsg).Buffer as *mut core::ffi::c_void, p, size as usize);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(size as usize);
}

unsafe extern "C" fn validate_string_data(pStubMsg: *mut MIDL_STUB_MESSAGE, bufsize: ULONG, esize: ULONG) {
    let mut i: ULONG;

    /* verify the buffer is safe to access */
    validate_size!(pStubMsg, (*pStubMsg).BufferEnd, bufsize);

    /* strings must always have null terminating bytes */
    if bufsize < esize {
        ERR!("invalid string length of %ld\n", bufsize / esize);
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
    }

    i = bufsize.wrapping_sub(esize);
    while i < bufsize {
        if *(*pStubMsg).Buffer.offset(i as isize) as i32 != 0 {
            ERR!(
                "string not null-terminated at byte position %ld, data is 0x%x\n",
                i,
                *(*pStubMsg).Buffer.offset(i as isize) as i32
            );
            RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn dump_pointer_attr(mut attr: ::core::ffi::c_uchar) {
    if attr as ::core::ffi::c_int & (FC_ALLOCATE_ALL_NODES as i32) != 0 {
        TRACE!(" FC_ALLOCATE_ALL_NODES");
    }
    if attr as ::core::ffi::c_int & (FC_DONT_FREE as i32) != 0 {
        TRACE!(" FC_DONT_FREE");
    }
    if attr as ::core::ffi::c_int & (FC_ALLOCED_ON_STACK as i32) != 0 {
        TRACE!(" FC_ALLOCED_ON_STACK");
    }
    if attr as ::core::ffi::c_int & (FC_SIMPLE_POINTER as i32) != 0 {
        TRACE!(" FC_SIMPLE_POINTER");
    }
    if attr as ::core::ffi::c_int & (FC_POINTER_DEREF as i32) != 0 {
        TRACE!(" FC_POINTER_DEREF");
    }
    TRACE!("\n");
}

unsafe extern "C" fn PointerMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    Buffer: *mut ::core::ffi::c_uchar,
    mut Pointer: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut type_0: ::core::ffi::c_uint =
        *pFormat.add(0 as usize) as ::core::ffi::c_uint;
    let mut attr: ::core::ffi::c_uint =
        *pFormat.add(1 as usize) as ::core::ffi::c_uint;
    let mut desc: PFORMAT_STRING = ::core::ptr::null_mut();
    let mut m: NDR_MARSHALL = None;
    let mut pointer_id: ULONG = 0;
    let mut pointer_needs_marshaling: BOOL = 0;

    dump_pointer_attr(attr as ::core::ffi::c_uchar);
    pFormat = pFormat.add(2 as usize);
    if attr & FC_SIMPLE_POINTER as ::core::ffi::c_uint != 0 {
        desc = pFormat;
    } else {
        desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }

    let t = type_0;
    if t == FC_RP as ::core::ffi::c_uint {
        /* ref pointer (always non-null) */
        if Pointer.is_null() {
            ERR!("NULL ref pointer is not allowed\n");
            RpcRaiseException(RPC_X_NULL_REF_POINTER as RPC_STATUS);
        }
        pointer_needs_marshaling = TRUE as BOOL;
    } else if t == FC_UP as ::core::ffi::c_uint
        || t == FC_OP as ::core::ffi::c_uint
    {
        /* unique pointer / object pointer - same as unique here */
        if !Pointer.is_null() {
            pointer_needs_marshaling = TRUE as BOOL;
        } else {
            pointer_needs_marshaling = FALSE as BOOL;
        }
        pointer_id = if !Pointer.is_null() {
            NDR_POINTER_ID!(pStubMsg) as ULONG
        } else {
            0 as ULONG
        };
        NDR_LOCAL_UINT32_WRITE(Buffer, pointer_id);
    } else if t == FC_FP as ::core::ffi::c_uint {
        pointer_needs_marshaling = (NdrFullPointerQueryPointer(
            (*pStubMsg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES,
            Pointer as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_uchar,
            ::core::ptr::addr_of_mut!(pointer_id),
        ) == 0) as ::core::ffi::c_int as BOOL;
        NDR_LOCAL_UINT32_WRITE(Buffer, pointer_id);
    } else {
        FIXME!("unhandled ptr type=%02x\n", type_0);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        return;
    }

    if pointer_needs_marshaling != 0 {
        if attr & FC_POINTER_DEREF as ::core::ffi::c_uint != 0 {
            Pointer = *(Pointer as *mut *mut ::core::ffi::c_uchar);
        }
        m = NdrMarshaller[(*desc & NDR_TABLE_MASK as ::core::ffi::c_uchar) as usize];
        if m.is_some() {
            (m.unwrap_unchecked())(pStubMsg, Pointer, desc);
        } else {
            FIXME!("no marshaller for data type=%02x\n", *desc as ::core::ffi::c_int);
        }
    }

    STD_OVERFLOW_CHECK!(pStubMsg);
}

unsafe extern "C" fn PointerUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    Buffer: *mut u8,
    pPointer: *mut *mut u8,
    pSrcPointer: *mut u8,
    mut pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) {
    let mut type_: u32 = *pFormat.add(0 as usize) as u32;
    let mut attr: u32 = *pFormat.add(1 as usize) as u32;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_UNMARSHALL = None;
    let mut pointer_id: DWORD = 0;
    let mut pointer_needs_unmarshaling: BOOL = 0;
    let mut need_alloc: BOOL = (FALSE) as BOOL;
    let mut inner_must_alloc: BOOL = (FALSE) as BOOL;

    TRACE!("(%p,%p,%p,%p,%p,%d)\n", pStubMsg, Buffer, pPointer, pSrcPointer, pFormat, fMustAlloc as i32);
    TRACE!("type=0x%x, attr=", type_);
    dump_pointer_attr(attr as u8);
    pFormat = pFormat.add(2 as usize);
    if attr & FC_SIMPLE_POINTER != 0 {
        desc = pFormat;
    } else {
        desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }

    match type_ {
        FC_RP => {
            pointer_needs_unmarshaling = (TRUE) as BOOL;
        }
        FC_UP => {
            pointer_id = NDR_LOCAL_UINT32_READ(Buffer);
            TRACE!("pointer_id is 0x%08lx\n", pointer_id);
            if pointer_id != 0 {
                pointer_needs_unmarshaling = (TRUE) as BOOL;
            } else {
                *pPointer = core::ptr::null_mut();
                pointer_needs_unmarshaling = (FALSE) as BOOL;
            }
        }
        FC_OP => {
            pointer_id = NDR_LOCAL_UINT32_READ(Buffer);
            TRACE!("pointer_id is 0x%08lx\n", pointer_id);

            /* An object pointer always allocates new memory (it cannot point to the
             * buffer). */
            inner_must_alloc = (TRUE) as BOOL;

            if !pSrcPointer.is_null() {
                FIXME!("free object pointer %p\n", pSrcPointer);
            }
            if pointer_id != 0 {
                pointer_needs_unmarshaling = (TRUE) as BOOL;
            } else {
                *pPointer = core::ptr::null_mut();
                pointer_needs_unmarshaling = (FALSE) as BOOL;
            }
        }
        FC_FP => {
            pointer_id = NDR_LOCAL_UINT32_READ(Buffer);
            TRACE!("pointer_id is 0x%08lx\n", pointer_id);
            pointer_needs_unmarshaling = (NdrFullPointerQueryRefId(
                (*pStubMsg).FullPtrXlatTables,
                pointer_id,
                1,
                pPointer as *mut *mut core::ffi::c_void,
            ) == 0) as BOOL;
        }
        _ => {
            FIXME!("unhandled ptr type=%02x\n", type_);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            return;
        }
    }

    if pointer_needs_unmarshaling != 0 {
        let mut current_ptr: *mut *mut u8 = pPointer;
        if (*pStubMsg).IsClient != 0 {
            TRACE!("client\n");
            if !pSrcPointer.is_null() {
                TRACE!("setting *pPointer to %p\n", pSrcPointer);
                *pPointer = pSrcPointer;
            } else {
                inner_must_alloc = (TRUE) as BOOL;
                need_alloc = inner_must_alloc;
            }
        } else {
            TRACE!("server\n");
            if attr & FC_POINTER_DEREF != 0 {
                if !pSrcPointer.is_null() && (attr & FC_ALLOCED_ON_STACK) != 0 {
                    *pPointer = pSrcPointer;
                } else {
                    need_alloc = (TRUE) as BOOL;
                }
            } else {
                *pPointer = core::ptr::null_mut();
            }
        }

        if attr & FC_ALLOCATE_ALL_NODES != 0 {
            FIXME!("FC_ALLOCATE_ALL_NODES not implemented\n");
        }

        if attr & FC_POINTER_DEREF != 0 {
            if need_alloc != 0 {
                *pPointer = NdrAllocateZero(pStubMsg, core::mem::size_of::<*mut core::ffi::c_void>() as SIZE_T) as *mut u8;
            }
            current_ptr = *(current_ptr as *mut *mut *mut u8);
            TRACE!("deref => %p\n", current_ptr);
        }
        m = NdrUnmarshaller[(*desc as u32 & NDR_TABLE_MASK) as usize];
        if let Some(m) = m {
            m(pStubMsg, current_ptr, desc, inner_must_alloc as u8);
        } else {
            FIXME!("no unmarshaller for data type=%02x\n", *desc as i32);
        }

        if type_ == FC_FP {
            NdrFullPointerInsertRefId((*pStubMsg).FullPtrXlatTables, pointer_id, (*pPointer).cast());
        }
    }

    TRACE!("pointer=%p\n", *pPointer);
}

unsafe extern "C" fn PointerBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut Pointer: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut type_: u32 = *pFormat.offset(0 as isize) as u32;
    let mut attr: u32 = *pFormat.offset(1 as isize) as u32;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_BUFFERSIZE = None;
    let mut pointer_needs_sizing: BOOL = 0;
    let mut pointer_id: ULONG = 0;

    dump_pointer_attr(attr as u8);
    pFormat = pFormat.offset(2 as isize);
    if attr & FC_SIMPLE_POINTER as u32 != 0 {
        desc = pFormat;
    } else {
        desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }

    match type_ {
        FC_RP => {
            if Pointer.is_null() {
                ERR!("NULL ref pointer is not allowed\n");
                RpcRaiseException((RPC_X_NULL_REF_POINTER) as RPC_STATUS);
            }
        }
        FC_OP | FC_UP => {
            /* NULL pointer has no further representation */
            if Pointer.is_null() {
                return;
            }
        }
        FC_FP => {
            pointer_needs_sizing = (NdrFullPointerQueryPointer(
                (*pStubMsg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES,
                Pointer as *mut core::ffi::c_void,
                0 as u8,
                core::ptr::addr_of_mut!(pointer_id),
            ) == 0) as BOOL;
            if pointer_needs_sizing == 0 {
                return;
            }
        }
        _ => {
            FIXME!("unhandled ptr type=%02x\n", type_);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            return;
        }
    }

    if attr & FC_POINTER_DEREF as u32 != 0 {
        Pointer = *(Pointer as *mut *mut u8);
    }

    m = NdrBufferSizer[(*desc & (NDR_TABLE_MASK as u8)) as usize];
    if m.is_some() {
        let m = m.unwrap_unchecked();
        m(pStubMsg, Pointer, desc);
    } else {
        FIXME!("no buffersizer for data type=%02x\n", *desc as i32);
    }
}

unsafe extern "C" fn PointerMemorySize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut Buffer: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut type_: ::core::ffi::c_uint =
        *pFormat.add(0 as usize) as ::core::ffi::c_uint;
    let mut attr: ::core::ffi::c_uint =
        *pFormat.add(1 as usize) as ::core::ffi::c_uint;
    let mut desc: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_MEMORYSIZE = None;
    let mut pointer_id: DWORD = 0 as DWORD;
    let mut pointer_needs_sizing: BOOL;

    TRACE!("(%p,%p,%p)\n", pStubMsg, Buffer, pFormat);
    TRACE!("type=0x%x, attr=", type_);
    dump_pointer_attr(attr as ::core::ffi::c_uchar);
    pFormat = pFormat.add(2 as usize);
    if (attr & FC_SIMPLE_POINTER as ::core::ffi::c_uint) != 0 {
        desc = pFormat;
    } else {
        desc = pFormat.offset(
            *(pFormat as *const SHORT) as ::core::ffi::c_int as isize,
        );
    }

    match type_ {
        FC_RP => {
            pointer_needs_sizing = TRUE as BOOL;
        }
        FC_UP | FC_OP => {
            pointer_id = NDR_LOCAL_UINT32_READ(Buffer);
            TRACE!("pointer_id is 0x%08lx\n", pointer_id);
            if pointer_id != 0 {
                pointer_needs_sizing = TRUE as BOOL;
            } else {
                pointer_needs_sizing = FALSE as BOOL;
            }
        }
        FC_FP => {
            let mut pointer: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
            pointer_id = NDR_LOCAL_UINT32_READ(Buffer);
            TRACE!("pointer_id is 0x%08lx\n", pointer_id);
            pointer_needs_sizing = (NdrFullPointerQueryRefId(
                (*pStubMsg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES,
                pointer_id as ULONG,
                1 as ::core::ffi::c_uchar,
                core::ptr::addr_of_mut!(pointer),
            ) == 0) as ::core::ffi::c_int as BOOL;
        }
        _ => {
            FIXME!("unhandled ptr type=%02x\n", type_);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            return 0;
        }
    }

    if (attr & FC_POINTER_DEREF as ::core::ffi::c_uint) != 0 {
        align_length(
            core::ptr::addr_of_mut!((*pStubMsg).MemorySize),
            core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint,
        );
        (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(
            core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG,
        );
        TRACE!("deref\n");
    }

    if pointer_needs_sizing != 0 {
        m = NdrMemorySizer[((*desc as ::core::ffi::c_int) & (NDR_TABLE_MASK as i32)) as usize];
        if m.is_some() {
            (m.unwrap_unchecked())(pStubMsg, desc);
        } else {
            FIXME!("no memorysizer for data type=%02x\n", *desc as ::core::ffi::c_int);
        }
    }

    return (*pStubMsg).MemorySize;
}

unsafe extern "C" fn PointerFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    Pointer: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut type_0: ::core::ffi::c_uint =
        *pFormat.offset(0 as isize) as ::core::ffi::c_uint;
    let mut attr: ::core::ffi::c_uint =
        *pFormat.offset(1 as isize) as ::core::ffi::c_uint;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_FREE = None;
    let mut current_pointer: *mut ::core::ffi::c_uchar = Pointer;

    TRACE!("(%p,%p,%p)\n", pStubMsg, Pointer, pFormat);
    TRACE!("type=0x%x, attr=", type_0);

    dump_pointer_attr(attr as ::core::ffi::c_uchar);
    if attr & (FC_DONT_FREE as ::core::ffi::c_uint) != 0 {
        return;
    }
    pFormat = pFormat.offset(2 as isize);
    if attr & (FC_SIMPLE_POINTER as ::core::ffi::c_uint) != 0 {
        desc = pFormat;
    } else {
        desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }

    if Pointer.is_null() {
        return;
    }

    if type_0 == (FC_FP as ::core::ffi::c_uint) {
        let mut pointer_needs_freeing: ::core::ffi::c_int = NdrFullPointerFree(
            (*pStubMsg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES,
            Pointer as *mut ::core::ffi::c_void,
        );
        if pointer_needs_freeing == 0 {
            return;
        }
    }

    if attr & (FC_POINTER_DEREF as ::core::ffi::c_uint) != 0 {
        current_pointer = *(Pointer as *mut *mut ::core::ffi::c_uchar);
        TRACE!("deref => %p\n", current_pointer);
    }

    m = NdrFreer[(*desc as ::core::ffi::c_int & NDR_TABLE_MASK as ::core::ffi::c_int) as usize];
    if m.is_some() {
        (m.unwrap_unchecked())(pStubMsg, current_pointer, desc);
    }

    /* this check stops us from trying to free buffer memory. we don't have to
     * worry about clients, since they won't call this function.
     * we don't have to check for the buffer being reallocated because
     * BufferStart and BufferEnd won't be reset when allocating memory for
     * sending the response. we don't have to check for the new buffer here as
     * it won't be used a type memory, only for buffer memory */
    'notfree: {
        if Pointer >= (*pStubMsg).BufferStart && Pointer <= (*pStubMsg).BufferEnd {
            break 'notfree;
        }

        if attr & (FC_ALLOCED_ON_STACK as ::core::ffi::c_uint) != 0 {
            TRACE!("not freeing stack ptr %p\n", Pointer);
            return;
        }
        TRACE!("freeing %p\n", Pointer);
        NdrFree(pStubMsg, Pointer);
        return;
    }
    TRACE!("not freeing %p\n", Pointer);
}

unsafe extern "C" fn EmbeddedPointerMarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let mut Mark: *mut ::core::ffi::c_uchar = (*pStubMsg).BufferMark;
    let mut rep: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;
    let mut stride: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut saved_buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut();

    TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);

    if *pFormat as ::core::ffi::c_int != FC_PP as ::core::ffi::c_int {
        return ::core::ptr::null_mut();
    }
    pFormat = pFormat.offset(2 as isize);

    if !(*pStubMsg).PointerBufferMark.is_null() {
        saved_buffer = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut();
    }

    while *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_END as ::core::ffi::c_int
    {
        match (*pFormat.offset(0 as isize) as ::core::ffi::c_int) as u32 {
            FC_NO_REPEAT => {
                rep = 1 as ::core::ffi::c_uint;
                stride = 0 as ::core::ffi::c_uint;
                count = 1 as ::core::ffi::c_uint;
                pFormat = pFormat.offset(2 as isize);
            }
            FC_FIXED_REPEAT => {
                rep = *(pFormat.offset(2 as isize)
                    as *const WORD) as ::core::ffi::c_uint;
                stride = *(pFormat.offset(4 as isize)
                    as *const WORD) as ::core::ffi::c_uint;
                count = *(pFormat.offset(8 as isize)
                    as *const WORD) as ::core::ffi::c_uint;
                pFormat = pFormat.offset(10 as isize);
            }
            FC_VARIABLE_REPEAT => {
                rep = (if *pFormat.offset(1 as isize) as ::core::ffi::c_int
                    == FC_VARIABLE_OFFSET as ::core::ffi::c_int
                {
                    (*pStubMsg).ActualCount as ::core::ffi::c_uint
                } else {
                    (*pStubMsg).MaxCount as ::core::ffi::c_uint
                }) as ::core::ffi::c_uint;
                stride = *(pFormat.offset(2 as isize)
                    as *const WORD) as ::core::ffi::c_uint;
                count = *(pFormat.offset(6 as isize)
                    as *const WORD) as ::core::ffi::c_uint;
                pFormat = pFormat.offset(8 as isize);
            }
            _ => {
                FIXME!(
                    "unknown repeat type %d; assuming no repeat\n",
                    *pFormat.offset(0 as isize) as ::core::ffi::c_int
                );
                rep = 1 as ::core::ffi::c_uint;
                stride = 0 as ::core::ffi::c_uint;
                count = 1 as ::core::ffi::c_uint;
                pFormat = pFormat.offset(2 as isize);
            }
        }

        i = 0 as ::core::ffi::c_uint;
        while i < rep {
            let mut info: PFORMAT_STRING = pFormat;
            let membase: *mut ::core::ffi::c_uchar =
                pMemory.offset(i.wrapping_mul(stride) as isize);
            let bufbase: *mut ::core::ffi::c_uchar =
                Mark.offset(i.wrapping_mul(stride) as isize);
            let mut u: ::core::ffi::c_uint;

            u = 0 as ::core::ffi::c_uint;
            while u < count {
                let memptr: *mut ::core::ffi::c_uchar = membase.offset(
                    *(info.offset(0 as isize)
                        as *const SHORT) as isize,
                );
                let bufptr: *mut ::core::ffi::c_uchar = bufbase.offset(
                    *(info.offset(2 as isize)
                        as *const SHORT) as isize,
                );
                let saved_memory: *mut ::core::ffi::c_uchar = (*pStubMsg).Memory;

                (*pStubMsg).Memory = membase;
                PointerMarshall(
                    pStubMsg,
                    bufptr,
                    *(memptr as *mut *mut ::core::ffi::c_uchar),
                    info.offset(4 as isize),
                );
                (*pStubMsg).Memory = saved_memory;

                u = u.wrapping_add(1);
                info = info.offset(8 as isize);
            }
            i = i.wrapping_add(1);
        }
        pFormat = pFormat.offset(
            (8 as ::core::ffi::c_uint).wrapping_mul(count) as isize,
        );
    }

    if !saved_buffer.is_null() {
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = saved_buffer;
    }

    STD_OVERFLOW_CHECK!(pStubMsg);

    return ::core::ptr::null_mut();
}

unsafe extern "C" fn EmbeddedPointerUnmarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pDstBuffer: *mut ::core::ffi::c_uchar,
    mut pSrcMemoryPtrs: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    let mut Mark: *mut ::core::ffi::c_uchar = (*pStubMsg).BufferMark;
    let mut rep: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut saved_buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    WINE_TRACE!("(%p,%p,%p,%p,%d)\n", pStubMsg, pDstBuffer, pSrcMemoryPtrs, pFormat, fMustAlloc as ::core::ffi::c_int);
    if *pFormat as ::core::ffi::c_int != FC_PP as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    pFormat = pFormat.offset(2 as isize);

    if !(*pStubMsg).PointerBufferMark.is_null() {
        saved_buffer = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }

    while *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_END as ::core::ffi::c_int
    {
        let case_val: ::core::ffi::c_int =
            *pFormat.offset(0 as isize) as ::core::ffi::c_int;
        if case_val == FC_FIXED_REPEAT as ::core::ffi::c_int {
            rep = *(pFormat.offset(2 as isize)
                as *const WORD) as ::core::ffi::c_uint;
            stride = *(pFormat.offset(4 as isize)
                as *const WORD) as ::core::ffi::c_uint;
            count = *(pFormat.offset(8 as isize)
                as *const WORD) as ::core::ffi::c_uint;
            pFormat = pFormat.offset(10 as isize);
        } else if case_val == FC_VARIABLE_REPEAT as ::core::ffi::c_int {
            rep = (if *pFormat.offset(1 as isize) as ::core::ffi::c_int
                == FC_VARIABLE_OFFSET as ::core::ffi::c_int
            {
                (*pStubMsg).ActualCount as ULONG_PTR
            } else {
                (*pStubMsg).MaxCount
            }) as ::core::ffi::c_uint;
            stride = *(pFormat.offset(2 as isize)
                as *const WORD) as ::core::ffi::c_uint;
            count = *(pFormat.offset(6 as isize)
                as *const WORD) as ::core::ffi::c_uint;
            pFormat = pFormat.offset(8 as isize);
        } else if case_val == FC_NO_REPEAT as ::core::ffi::c_int {
            rep = 1 as ::core::ffi::c_uint;
            stride = 0 as ::core::ffi::c_uint;
            count = 1 as ::core::ffi::c_uint;
            pFormat = pFormat.offset(2 as isize);
        } else {
            WINE_FIXME!("unknown repeat type %d; assuming no repeat\n", *pFormat.offset(0 as isize) as ::core::ffi::c_int);
            rep = 1 as ::core::ffi::c_uint;
            stride = 0 as ::core::ffi::c_uint;
            count = 1 as ::core::ffi::c_uint;
            pFormat = pFormat.offset(2 as isize);
        }

        i = 0 as ::core::ffi::c_uint;
        while i < rep {
            let mut info: PFORMAT_STRING = pFormat;
            let mut bufdstbase: *mut ::core::ffi::c_uchar =
                pDstBuffer.offset(i.wrapping_mul(stride) as isize);
            let mut memsrcbase: *mut ::core::ffi::c_uchar =
                pSrcMemoryPtrs.offset(i.wrapping_mul(stride) as isize);
            let mut bufbase: *mut ::core::ffi::c_uchar =
                Mark.offset(i.wrapping_mul(stride) as isize);
            let mut u: ::core::ffi::c_uint = 0;
            u = 0 as ::core::ffi::c_uint;
            while u < count {
                let mut bufdstptr: *mut *mut ::core::ffi::c_uchar = bufdstbase.offset(
                    *(info.offset(2 as isize)
                        as *const SHORT) as ::core::ffi::c_int as isize,
                ) as *mut *mut ::core::ffi::c_uchar;
                let mut memsrcptr: *mut *mut ::core::ffi::c_uchar = memsrcbase.offset(
                    *(info.offset(0 as isize)
                        as *const SHORT) as ::core::ffi::c_int as isize,
                ) as *mut *mut ::core::ffi::c_uchar;
                let mut bufptr: *mut ::core::ffi::c_uchar = bufbase.offset(
                    *(info.offset(2 as isize)
                        as *const SHORT) as ::core::ffi::c_int as isize,
                );
                PointerUnmarshall(
                    pStubMsg,
                    bufptr,
                    bufdstptr,
                    *memsrcptr,
                    info.offset(4 as isize),
                    fMustAlloc,
                );
                // One pointer per pass, the descriptor 8 bytes on (ndr_marshall.c:
                // `u++, info += 8`). Stepping `u` by 8 as well unmarshalled only the
                // first pointer of each element, so any struct with two (i386's
                // LSAPR_TRUST_INFORMATION: Name.Buffer and Sid) desynced the buffer and
                // raised RPC_X_BAD_STUB_DATA. 64-bit never got here: widl describes the
                // same structs as FC_BOGUS_STRUCT, with no FC_PP repeat.
                u = u.wrapping_add(1);
                info = info.offset(8 as isize);
            }
            i = i.wrapping_add(1);
        }
        pFormat = pFormat.offset(
            (8 as ::core::ffi::c_uint).wrapping_mul(count) as isize,
        );
    }

    if !saved_buffer.is_null() {
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = saved_buffer;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
}

unsafe extern "C" fn EmbeddedPointerBufferSize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut rep: u32 = 0;
    let mut count: u32 = 0;
    let mut stride: u32 = 0;
    let mut i: u32 = 0;
    let mut saved_buffer_length: ULONG = 0;

    if (*pStubMsg).IgnoreEmbeddedPointers != 0 {
        return;
    }

    if (*pFormat) as u32 != FC_PP {
        return;
    }
    pFormat = pFormat.offset(2 as isize);

    if (*pStubMsg).PointerLength != 0 {
        saved_buffer_length = (*pStubMsg).BufferLength;
        (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
        (*pStubMsg).PointerLength = 0;
    }

    while (*pFormat.offset(0 as isize)) as u32 != FC_END {
        let fmt_kind = *pFormat.offset(0 as isize);
        if (fmt_kind) as u32 == FC_FIXED_REPEAT {
            rep = *(pFormat.offset(2 as isize) as *const WORD) as u32;
            stride = *(pFormat.offset(4 as isize) as *const WORD) as u32;
            count = *(pFormat.offset(8 as isize) as *const WORD) as u32;
            pFormat = pFormat.offset(10 as isize);
        } else if (fmt_kind) as u32 == FC_VARIABLE_REPEAT {
            rep = (if (*pFormat.offset(1 as isize)) as u32 == FC_VARIABLE_OFFSET {
                (*pStubMsg).ActualCount as u32
            } else {
                (*pStubMsg).MaxCount as u32
            });
            stride = *(pFormat.offset(2 as isize) as *const WORD) as u32;
            count = *(pFormat.offset(6 as isize) as *const WORD) as u32;
            pFormat = pFormat.offset(8 as isize);
        } else {
            if (fmt_kind) as u32 != FC_NO_REPEAT {
                FIXME!("unknown repeat type %d; assuming no repeat\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
            }
            rep = 1;
            stride = 0;
            count = 1;
            pFormat = pFormat.offset(2 as isize);
        }

        i = 0;
        while i < rep {
            let mut info: PFORMAT_STRING = pFormat;
            let membase: *mut u8 = pMemory.offset(i.wrapping_mul(stride) as isize);
            let mut u: u32 = 0;

            u = 0;
            while u < count {
                let memptr: *mut u8 = membase.offset(
                    *(info.offset(0 as isize) as *const SHORT) as isize,
                );
                let saved_memory: *mut u8 = (*pStubMsg).Memory;

                (*pStubMsg).Memory = membase;
                PointerBufferSize(
                    pStubMsg,
                    *(memptr as *mut *mut u8),
                    info.offset(4 as isize),
                );
                (*pStubMsg).Memory = saved_memory;

                u = u.wrapping_add(1);
                info = info.offset(8 as isize);
            }
            i = i.wrapping_add(1);
        }
        pFormat = pFormat.offset((8 * count) as isize);
    }

    if saved_buffer_length != 0 {
        (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
        (*pStubMsg).BufferLength = saved_buffer_length;
    }
}

unsafe extern "C" fn EmbeddedPointerMemorySize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut Mark: *mut ::core::ffi::c_uchar = (*pStubMsg).BufferMark;
    let mut rep: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut saved_buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();

    if (*pStubMsg).IgnoreEmbeddedPointers != 0 {
        return 0 as ULONG;
    }

    if !(*pStubMsg).PointerBufferMark.is_null() {
        saved_buffer = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }

    if *pFormat as ::core::ffi::c_int != FC_PP as ::core::ffi::c_int {
        return 0 as ULONG;
    }
    pFormat = pFormat.offset(2 as isize);

    while *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_END as ::core::ffi::c_int
    {
        match (*pFormat.offset(0 as isize) as ::core::ffi::c_int) as u32 {
            FC_FIXED_REPEAT => {
                rep = *(pFormat.offset(2 as isize)
                    as *const ::core::ffi::c_uchar as *const WORD)
                    as ::core::ffi::c_uint;
                stride = *(pFormat.offset(4 as isize)
                    as *const ::core::ffi::c_uchar as *const WORD)
                    as ::core::ffi::c_uint;
                count = *(pFormat.offset(8 as isize)
                    as *const ::core::ffi::c_uchar as *const WORD)
                    as ::core::ffi::c_uint;
                pFormat = pFormat.offset(10 as isize);
            }
            FC_VARIABLE_REPEAT => {
                rep = (if *pFormat.offset(1 as isize) as ::core::ffi::c_int
                    == FC_VARIABLE_OFFSET as ::core::ffi::c_int
                {
                    (*pStubMsg).ActualCount as ULONG_PTR
                } else {
                    (*pStubMsg).MaxCount
                }) as ::core::ffi::c_uint;
                stride = *(pFormat.offset(2 as isize)
                    as *const ::core::ffi::c_uchar as *const WORD)
                    as ::core::ffi::c_uint;
                count = *(pFormat.offset(6 as isize)
                    as *const ::core::ffi::c_uchar as *const WORD)
                    as ::core::ffi::c_uint;
                pFormat = pFormat.offset(8 as isize);
            }
            FC_NO_REPEAT => {
                rep = 1 as ::core::ffi::c_uint;
                stride = 0 as ::core::ffi::c_uint;
                count = 1 as ::core::ffi::c_uint;
                pFormat = pFormat.offset(2 as isize);
            }
            _ => {
                FIXME!(
                    "unknown repeat type %d; assuming no repeat\n",
                    *pFormat.offset(0 as isize) as ::core::ffi::c_int
                );
                rep = 1 as ::core::ffi::c_uint;
                stride = 0 as ::core::ffi::c_uint;
                count = 1 as ::core::ffi::c_uint;
                pFormat = pFormat.offset(2 as isize);
            }
        }
        i = 0 as ::core::ffi::c_uint;
        while i < rep {
            let mut info: PFORMAT_STRING = pFormat;
            let mut bufbase: *mut ::core::ffi::c_uchar =
                Mark.offset(i.wrapping_mul(stride) as isize);
            let mut u: ::core::ffi::c_uint = 0;
            u = 0 as ::core::ffi::c_uint;
            while u < count {
                let mut bufptr: *mut ::core::ffi::c_uchar = bufbase.offset(
                    *(info.offset(2 as isize) as *const ::core::ffi::c_uchar
                        as *const SHORT) as ::core::ffi::c_int as isize,
                );
                PointerMemorySize(
                    pStubMsg,
                    bufptr,
                    info.offset(4 as isize),
                );
                u = u.wrapping_add(1);
                info = info.offset(8 as isize);
            }
            i = i.wrapping_add(1);
        }
        pFormat = pFormat.offset(
            (8 as ::core::ffi::c_uint).wrapping_mul(count) as isize,
        );
    }

    if !saved_buffer.is_null() {
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = saved_buffer;
    }

    return 0 as ULONG;
}

unsafe extern "C" fn EmbeddedPointerFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut rep: u32 = 0;
    let mut count: u32 = 0;
    let mut stride: u32 = 0;
    let mut i: u32 = 0;
    TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    if (*pFormat) as u32 != FC_PP {
        return;
    }
    pFormat = pFormat.add(2);
    while (*pFormat.add(0)) as u32 != FC_END {
        match (*pFormat.add(0)) as u32 {
            FC_NO_REPEAT => {
                rep = 1;
                stride = 0;
                count = 1;
                pFormat = pFormat.add(2);
            }
            FC_FIXED_REPEAT => {
                rep = *(pFormat.add(2) as *const WORD) as u32;
                stride = *(pFormat.add(4) as *const WORD) as u32;
                count = *(pFormat.add(8) as *const WORD) as u32;
                pFormat = pFormat.add(10);
            }
            FC_VARIABLE_REPEAT => {
                rep = (if (*pFormat.add(1)) as u32 == FC_VARIABLE_OFFSET {
                    (*pStubMsg).ActualCount as usize
                } else {
                    (*pStubMsg).MaxCount as usize
                }) as u32;
                stride = *(pFormat.add(2) as *const WORD) as u32;
                count = *(pFormat.add(6) as *const WORD) as u32;
                pFormat = pFormat.add(8);
            }
            _ => {
                FIXME!(
                    "unknown repeat type %d; assuming no repeat\n",
                    *pFormat.add(0) as core::ffi::c_uint
                );
                rep = 1;
                stride = 0;
                count = 1;
                pFormat = pFormat.add(2);
            }
        }
        i = 0;
        while i < rep {
            let mut info: PFORMAT_STRING = pFormat;
            let membase: *mut u8 = pMemory.add((i as usize).wrapping_mul(stride as usize));
            let mut u: u32 = 0;
            u = 0;
            while u < count {
                let memptr: *mut u8 = membase.offset(
                    *(info.add(0) as *const SHORT) as isize,
                );
                let saved_memory: *mut u8 = (*pStubMsg).Memory;
                (*pStubMsg).Memory = membase;
                PointerFree(
                    pStubMsg,
                    *(memptr as *mut *mut u8),
                    info.add(4),
                );
                (*pStubMsg).Memory = saved_memory;
                u = u.wrapping_add(1);
                info = info.add(8);
            }
            i = i.wrapping_add(1);
        }
        pFormat = pFormat.add((8 as usize).wrapping_mul(count as usize));
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrPointerMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let mut Buffer: *mut u8;

    /* Increment the buffer here instead of in PointerMarshall,
     * as that is used by embedded pointers which already handle the incrementing
     * the buffer, and shouldn't write any additional pointer data to the wire */
    if (*pFormat) as u32 != FC_RP {
        align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
        Buffer = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4); // unchecked, as on Windows (Wine 2df4819d)
    } else {
        Buffer = (*pStubMsg).Buffer;
    }

    PointerMarshall(pStubMsg, Buffer, pMemory, pFormat);

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrPointerUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    let mut Buffer: *mut u8;

    if (*pFormat) as u32 == FC_RP {
        Buffer = (*pStubMsg).Buffer;
        /* Do the NULL ref pointer check here because embedded pointers can be
         * NULL if the type the pointer is embedded in was allocated rather than
         * being passed in by the client */
        if (*pStubMsg).IsClient != 0 && (*ppMemory).is_null() {
            ERR!("NULL ref pointer is not allowed\n");
            RpcRaiseException((RPC_X_NULL_REF_POINTER) as RPC_STATUS);
        }
    } else {
        /* Increment the buffer here instead of in PointerUnmarshall,
         * as that is used by embedded pointers which already handle the incrementing
         * the buffer, and shouldn't read any additional pointer data from the
         * buffer */
        align_pointer(&raw mut (*pStubMsg).Buffer, 4);
        Buffer = (*pStubMsg).Buffer;
        safe_buffer_increment(pStubMsg, 4);
    }

    PointerUnmarshall(pStubMsg, Buffer, ppMemory, *ppMemory, pFormat, fMustAlloc);

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrPointerBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) {
    WINE_TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    if (*pFormat) as u32 != FC_RP {
        align_length(&raw mut (*pStubMsg).BufferLength, 4);
        safe_buffer_length_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, 4);
    }
    PointerBufferSize(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrPointerMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    let mut Buffer: *mut u8 = (*pStubMsg).Buffer;
    if (*pFormat) as u32 != FC_RP {
        align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
        safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, 4);
    }
    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).MemorySize),
        core::mem::size_of::<*mut core::ffi::c_void>() as ::core::ffi::c_uint,
    );
    return PointerMemorySize(pStubMsg, Buffer, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrPointerFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // TRACE("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    PointerFree(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleTypeMarshall(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, mut FormatChar: u8) {
    NdrBaseTypeMarshall(pStubMsg, pMemory, core::ptr::addr_of_mut!(FormatChar) as PFORMAT_STRING);
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleTypeUnmarshall(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, FormatChar: u8) {
    match (FormatChar) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UCHAR>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut UCHAR) = *((*pStubMsg).Buffer as *mut UCHAR);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<UCHAR>());
            TRACE!("value: 0x%02x\n", *pMemory as i32);
        }
        FC_WCHAR | FC_SHORT | FC_USHORT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut USHORT) = *((*pStubMsg).Buffer as *mut USHORT);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<USHORT>());
            TRACE!("value: 0x%04x\n", *(pMemory as *mut USHORT) as i32);
        }
        FC_LONG | FC_ULONG | FC_ERROR_STATUS_T | FC_ENUM32 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONG>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut ULONG) = *((*pStubMsg).Buffer as *mut ULONG);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<ULONG>());
            TRACE!("value: 0x%08lx\n", *(pMemory as *mut ULONG));
        }
        FC_FLOAT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f32>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut f32) = *((*pStubMsg).Buffer as *mut f32);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<f32>());
            TRACE!("value: %f\n", *(pMemory as *mut f32) as f64);
        }
        FC_DOUBLE => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f64>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut f64) = *((*pStubMsg).Buffer as *mut f64);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<f64>());
            TRACE!("value: %f\n", *(pMemory as *mut f64));
        }
        FC_HYPER => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONGLONG>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            *(pMemory as *mut ULONGLONG) = *((*pStubMsg).Buffer as *mut ULONGLONG);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<ULONGLONG>());
            TRACE!("value: %s\n", wine_dbgstr_longlong(*(pMemory as *mut ULONGLONG)));
        }
        FC_ENUM16 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as u32);
            TRACE!("pMemory: %p\n", pMemory);
            /* 16-bits on the wire, but int in memory */
            *(pMemory as *mut UINT) = *((*pStubMsg).Buffer as *mut USHORT) as UINT;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<USHORT>());
            TRACE!("value: 0x%08x\n", *(pMemory as *mut UINT));
        }
        FC_INT3264 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<INT>() as u32);
            /* 32-bits on the wire, but int_ptr in memory */
            *(pMemory as *mut INT_PTR) = *((*pStubMsg).Buffer as *mut INT) as INT_PTR;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<INT>());
            TRACE!("value: 0x%08Ix\n", *(pMemory as *mut INT_PTR));
        }
        FC_UINT3264 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UINT>() as u32);
            /* 32-bits on the wire, but int_ptr in memory */
            *(pMemory as *mut UINT_PTR) = *((*pStubMsg).Buffer as *mut UINT) as UINT_PTR;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(core::mem::size_of::<UINT>());
            TRACE!("value: 0x%08Ix\n", *(pMemory as *mut UINT_PTR));
        }
        FC_IGNORE => {}
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", FormatChar as i32);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleStructMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let size: u32 = *(pFormat.offset(2 as isize) as *const WORD) as u32;
    WINE_TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    align_pointer_clear(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pFormat.offset(1 as isize) as i32 + 1 as i32) as u32,
    );

    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    copy_to_buffer(pStubMsg as *mut MIDL_STUB_MESSAGE, pMemory as *const core::ffi::c_void, size as ULONG);

    if *pFormat.offset(0 as isize) as i32 != FC_STRUCT as i32 {
        EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat.offset(4 as isize));
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleStructUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    let size: u32 = *(pFormat.add(2) as *const WORD) as u32;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();

    TRACE!("(%p,%p,%p,%d)\n", pStubMsg, ppMemory, pFormat, fMustAlloc as core::ffi::c_uint);

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        *pFormat.add(1) as u32 + 1,
    );

    if fMustAlloc != 0 {
        *ppMemory = NdrAllocateZero(pStubMsg as *mut MIDL_STUB_MESSAGE, (size) as SIZE_T) as *mut u8;
    } else {
        if (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
            /* for servers, we just point straight into the RPC buffer */
            *ppMemory = (*pStubMsg).Buffer;
        }
    }

    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    saved_buffer = (*pStubMsg).BufferMark;
    safe_buffer_increment(pStubMsg, size);
    if (*pFormat.add(0)) as u32 == FC_PSTRUCT {
        EmbeddedPointerUnmarshall(
            pStubMsg,
            saved_buffer,
            *ppMemory,
            pFormat.add(4),
            fMustAlloc,
        );
    }

    TRACE!("copying %p to %p\n", saved_buffer, *ppMemory);

    if *ppMemory != saved_buffer {
        memcpy(
            *ppMemory as *mut core::ffi::c_void,
            saved_buffer as *const core::ffi::c_void,
            size as usize,
        );
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleStructBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    let size: ::core::ffi::c_uint =
        *(pFormat.offset(2 as isize) as *const WORD) as ::core::ffi::c_uint;

    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
        (*pFormat.offset(1 as isize) as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
    );

    safe_buffer_length_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, size as ULONG);
    if *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_STRUCT as ::core::ffi::c_int
    {
        EmbeddedPointerBufferSize(
            pStubMsg,
            pMemory,
            pFormat.offset(4 as isize),
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleStructMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    let mut size: u16 = *(pFormat.add(2) as *const WORD);

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), ((*pFormat.add(1) as i32) + 1) as u32);
    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(size as ULONG);
    safe_buffer_increment(pStubMsg, size as ULONG);

    if ((*pFormat.add(0) as i32)) as u32 != FC_STRUCT {
        EmbeddedPointerMemorySize(pStubMsg, pFormat.add(4));
    }
    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrSimpleStructFree(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, pFormat: PFORMAT_STRING) {
    if *pFormat.offset(0 as isize) != FC_STRUCT as u8 {
        EmbeddedPointerFree(pStubMsg, pMemory, pFormat.offset(4 as isize));
    }
}

unsafe extern "C" fn array_compute_and_size_conformance(
    fc: u8,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut count: DWORD = 0;

    match (fc) as u32 {
        FC_CARRAY => {
            ComputeConformance(pStubMsg, pMemory, pFormat.offset(4 as isize), 0 as ULONG);
            SizeConformance(pStubMsg);
        }
        FC_CVARRAY => {
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat.offset(4 as isize), 0 as ULONG);
            pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, 0 as ULONG);
            SizeConformance(pStubMsg);
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if (fc) as u32 == FC_C_CSTRING {
                (*pStubMsg).ActualCount = strlen(pMemory as *const i8).wrapping_add(1 as usize) as ULONG;
            } else {
                (*pStubMsg).ActualCount = (lstrlenW(pMemory as LPCWSTR) + 1 as i32) as ULONG;
            }

            if ((*pFormat.offset(1 as isize))) as u32 == FC_STRING_SIZED {
                pFormat = ComputeConformance(pStubMsg, pMemory, pFormat.offset(2 as isize), 0 as ULONG);
            } else {
                (*pStubMsg).MaxCount = (*pStubMsg).ActualCount as ULONG_PTR;
            }

            SizeConformance(pStubMsg);
        }
        FC_BOGUS_ARRAY => {
            count = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            pFormat = pFormat.offset(4 as isize);
            if IsConformanceOrVariancePresent(pFormat) != 0 {
                SizeConformance(pStubMsg);
            }
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, count as ULONG);
            pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, (*pStubMsg).MaxCount as ULONG);
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }
}

unsafe extern "C" fn array_buffer_size(
    fc: u8,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
    fHasPointers: u8,
) {
    let mut pFormat = pFormat;
    let mut pMemory = pMemory;
    let mut i: DWORD = 0;
    let mut size: DWORD = 0;
    let mut esize: DWORD = 0;
    let mut alignment: u8 = 0;

    match (fc as i32) as u32 {
        FC_CARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as i32 + 1) as u8;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));

            align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), alignment as u32);

            size = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG) as DWORD;
            /* conformance value plus array */
            safe_buffer_length_increment(pStubMsg, size as ULONG);

            if fHasPointers != 0 {
                EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
            }
        }
        FC_CVARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as i32 + 1) as u8;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));
            pFormat = SkipVariance(pStubMsg, pFormat);

            SizeVariance(pStubMsg);

            align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), alignment as u32);

            size = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG) as DWORD;
            safe_buffer_length_increment(pStubMsg, size as ULONG);

            if fHasPointers != 0 {
                EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
            }
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if (fc as i32) as u32 == FC_C_CSTRING {
                esize = 1;
            } else {
                esize = 2;
            }

            SizeVariance(pStubMsg);

            size = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG) as DWORD;
            safe_buffer_length_increment(pStubMsg, size as ULONG);
        }
        FC_BOGUS_ARRAY => {
            alignment = (*pFormat.offset(1 as isize) as i32 + 1) as u8;
            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));
            if IsConformanceOrVariancePresent(pFormat) != 0 {
                SizeVariance(pStubMsg);
            }
            pFormat = SkipVariance(pStubMsg, pFormat);

            align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), alignment as u32);

            size = (*pStubMsg).ActualCount as DWORD;
            i = 0;
            while i < size {
                pMemory = ComplexBufferSize(pStubMsg, pMemory, pFormat, core::ptr::null_mut());
                i = i.wrapping_add(1);
            }
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }
}

unsafe extern "C" fn array_compute_and_write_conformance(
    fc: ::core::ffi::c_uchar,
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut def: ULONG = 0;
    let mut conformance_present: BOOL = 0;

    match (fc) as u32 {
        FC_CARRAY => {
            ComputeConformance(
                pStubMsg,
                pMemory,
                pFormat.add(4 as usize),
                0 as ULONG,
            );
            WriteConformance(pStubMsg as *mut MIDL_STUB_MESSAGE);
        }
        FC_CVARRAY => {
            pFormat = ComputeConformance(
                pStubMsg,
                pMemory,
                pFormat.add(4 as usize),
                0 as ULONG,
            );
            pFormat = ComputeVariance(
                pStubMsg,
                pMemory,
                pFormat,
                0 as ULONG,
            );
            WriteConformance(pStubMsg as *mut MIDL_STUB_MESSAGE);
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if (fc) as u32 == FC_C_CSTRING {
                (*pStubMsg).ActualCount = (strlen(pMemory as *const i8) as ULONG)
                    .wrapping_add(1 as ULONG);
            } else {
                (*pStubMsg).ActualCount =
                    (lstrlenW(pMemory as LPCWSTR) + 1) as ULONG;
            }
            if (*pFormat.add(1 as usize)) as u32 == FC_STRING_SIZED {
                pFormat = ComputeConformance(
                    pStubMsg,
                    pMemory,
                    pFormat.add(2 as usize),
                    0 as ULONG,
                );
            } else {
                (*pStubMsg).MaxCount = (*pStubMsg).ActualCount as ULONG_PTR;
            }
            (*pStubMsg).Offset = 0 as ULONG;
            WriteConformance(pStubMsg as *mut MIDL_STUB_MESSAGE);
        }
        FC_BOGUS_ARRAY => {
            def = *(pFormat.add(2 as usize) as *const WORD)
                as ULONG;
            pFormat = pFormat.add(4 as usize);
            conformance_present = IsConformanceOrVariancePresent(pFormat);
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, def);
            pFormat = ComputeVariance(
                pStubMsg,
                pMemory,
                pFormat,
                (*pStubMsg).MaxCount as ULONG,
            );
            if conformance_present != 0 {
                WriteConformance(pStubMsg as *mut MIDL_STUB_MESSAGE);
            }
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as ::core::ffi::c_int);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }
}

unsafe extern "C" fn array_write_variance_and_marshall(
    mut fc: ::core::ffi::c_uchar,
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut fHasPointers: ::core::ffi::c_uchar,
) {
    let mut i: DWORD = 0;
    let mut size: DWORD = 0;
    let mut esize: DWORD = 0;
    let mut alignment: ::core::ffi::c_uchar = 0;
    match (fc as ::core::ffi::c_int) as u32 {
        FC_CARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));

            align_pointer_clear(&raw mut (*pStubMsg).Buffer, alignment as ::core::ffi::c_uint);

            size = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG) as DWORD;
            if fHasPointers != 0 {
                (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
            }
            copy_to_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                pMemory as *const ::core::ffi::c_void,
                size as ULONG,
            );

            if fHasPointers != 0 {
                EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat);
            }
        }
        FC_CVARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));
            pFormat = SkipVariance(pStubMsg, pFormat);

            WriteVariance(pStubMsg);

            align_pointer_clear(&raw mut (*pStubMsg).Buffer, alignment as ::core::ffi::c_uint);

            size = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG) as DWORD;

            if fHasPointers != 0 {
                (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
            }
            copy_to_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                pMemory.offset((*pStubMsg).Offset as isize) as *const ::core::ffi::c_void,
                size as ULONG,
            );

            if fHasPointers != 0 {
                EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat);
            }
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if fc as ::core::ffi::c_int == FC_C_CSTRING as ::core::ffi::c_int {
                esize = 1 as DWORD;
            } else {
                esize = 2 as DWORD;
            }

            WriteVariance(pStubMsg as *mut MIDL_STUB_MESSAGE);

            size = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG) as DWORD;
            copy_to_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                pMemory as *const ::core::ffi::c_void,
                size as ULONG,
            ); /* the string itself */
        }
        FC_BOGUS_ARRAY => {
            alignment = (*pFormat.offset(1 as isize) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));
            if IsConformanceOrVariancePresent(pFormat) != 0 {
                WriteVariance(pStubMsg as *mut MIDL_STUB_MESSAGE);
            }
            pFormat = SkipVariance(pStubMsg, pFormat);

            align_pointer_clear(&raw mut (*pStubMsg).Buffer, alignment as ::core::ffi::c_uint);

            size = (*pStubMsg).ActualCount as DWORD;
            i = 0 as DWORD;
            while i < size {
                pMemory = ComplexMarshall(
                    pStubMsg,
                    pMemory,
                    pFormat,
                    ::core::ptr::null::<::core::ffi::c_uchar>(),
                );
                i = i.wrapping_add(1);
            }
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    };
}

unsafe extern "C" fn array_read_conformance(
    mut fc: ::core::ffi::c_uchar,
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut def: DWORD = 0;
    let mut esize: DWORD = 0;
    match (fc as ::core::ffi::c_int) as u32 {
        FC_CARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            pFormat = ReadConformance(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                pFormat.offset(4 as isize),
            );
            return safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
        }
        FC_CVARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            pFormat = ReadConformance(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                pFormat.offset(4 as isize),
            );
            return safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if fc as ::core::ffi::c_int == FC_C_CSTRING as ::core::ffi::c_int {
                esize = 1 as DWORD;
            } else {
                esize = 2 as DWORD;
            }
            if *pFormat.offset(1 as isize) as ::core::ffi::c_int
                == FC_STRING_SIZED as ::core::ffi::c_int
            {
                ReadConformance(
                    pStubMsg as *mut MIDL_STUB_MESSAGE,
                    pFormat.offset(2 as isize),
                );
            } else {
                ReadConformance(
                    pStubMsg as *mut MIDL_STUB_MESSAGE,
                    ::core::ptr::null::<::core::ffi::c_uchar>(),
                );
            }
            return safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
        }
        FC_BOGUS_ARRAY => {
            def = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            pFormat = pFormat.offset(4 as isize);
            if IsConformanceOrVariancePresent(pFormat) != 0 {
                pFormat = ReadConformance(pStubMsg as *mut MIDL_STUB_MESSAGE, pFormat);
            } else {
                (*pStubMsg).MaxCount = def as ULONG_PTR;
                pFormat = SkipConformance(pStubMsg, pFormat);
            }
            pFormat = SkipVariance(pStubMsg, pFormat);
            esize = ComplexStructSize(pStubMsg, pFormat) as DWORD;
            return safe_multiply((*pStubMsg).MaxCount as ULONG, esize as ULONG);
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    };
    0
}

unsafe extern "C" fn array_read_variance_and_unmarshall(
    fc: u8,
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
    fUseBufferMemoryServer: u8,
    fUnmarshall: u8,
) -> ULONG {
    let mut bufsize: ULONG = 0;
    let mut memsize: ULONG = 0;
    let mut esize: WORD = 0;
    let mut alignment: u8 = 0;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();
    let mut pMemory: *mut u8 = core::ptr::null_mut();
    let mut i: ULONG = 0;
    let mut offset: ULONG = 0;
    let mut count: ULONG = 0;

    match (fc as i32) as u32 {
        FC_CARRAY => {
            esize = *(pFormat.add(2 as usize) as *const WORD);
            alignment = (*pFormat.add(1 as usize) as i32
                + 1 as i32) as u8;

            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
            bufsize = memsize;

            pFormat = SkipConformance(pStubMsg, pFormat.add(4 as usize));

            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), alignment as u32);

            if fUnmarshall != 0 {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocateZero(
                        pStubMsg as *mut MIDL_STUB_MESSAGE,
                        memsize as SIZE_T,
                    ) as *mut u8;
                } else {
                    if fUseBufferMemoryServer != 0
                        && (*pStubMsg).IsClient == 0
                        && (*ppMemory).is_null()
                    {
                        /* for servers, we just point straight into the RPC buffer */
                        *ppMemory = (*pStubMsg).Buffer;
                    }
                }

                saved_buffer = (*pStubMsg).Buffer;
                safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, bufsize);

                (*pStubMsg).BufferMark = saved_buffer;
                EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc);

                if *ppMemory != saved_buffer {
                    TRACE!("copying %p to %p\n", saved_buffer, *ppMemory);
                    memcpy(
                        *ppMemory as *mut core::ffi::c_void,
                        saved_buffer as *const core::ffi::c_void,
                        bufsize as usize,
                    );
                }
            }
            return bufsize;
        }
        FC_CVARRAY => {
            esize = *(pFormat.add(2 as usize) as *const WORD);
            alignment = (*pFormat.add(1 as usize) as i32
                + 1 as i32) as u8;

            pFormat = SkipConformance(pStubMsg, pFormat.add(4 as usize));

            pFormat = ReadVariance(pStubMsg, pFormat, (*pStubMsg).MaxCount as ULONG);

            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), alignment as u32);

            bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG);
            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);

            if fUnmarshall != 0 {
                offset = (*pStubMsg).Offset as ULONG;

                if fMustAlloc == 0 && (*ppMemory).is_null() {
                    fMustAlloc = TRUE as u8;
                }
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocateZero(
                        pStubMsg as *mut MIDL_STUB_MESSAGE,
                        memsize as SIZE_T,
                    ) as *mut u8;
                }
                saved_buffer = (*pStubMsg).Buffer;
                safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, bufsize);

                (*pStubMsg).BufferMark = saved_buffer;
                EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc);

                memcpy(
                    (*ppMemory).add(offset as usize) as *mut core::ffi::c_void,
                    saved_buffer as *const core::ffi::c_void,
                    bufsize as usize,
                );
            }
            return bufsize;
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if fc as i32 == FC_C_CSTRING as i32 {
                esize = 1 as WORD;
            } else {
                esize = 2 as WORD;
            }

            ReadVariance(pStubMsg, core::ptr::null_mut(), (*pStubMsg).MaxCount as ULONG);

            if *pFormat.add(1 as usize) as i32 != FC_STRING_SIZED as i32
                && ((*pStubMsg).MaxCount as ULONG_PTR != (*pStubMsg).ActualCount as ULONG_PTR)
            {
                ERR!(
                    "buffer size %ld must equal memory size %Id for non-sized conformant strings\n",
                    (*pStubMsg).ActualCount,
                    (*pStubMsg).MaxCount
                );
                RpcRaiseException(RPC_S_INVALID_BOUND as RPC_STATUS);
            }
            if (*pStubMsg).Offset != 0 {
                ERR!(
                    "conformant strings can't have Offset (%ld)\n",
                    (*pStubMsg).Offset
                );
                RpcRaiseException(RPC_S_INVALID_BOUND as RPC_STATUS);
            }

            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
            bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount as ULONG);

            validate_string_data(pStubMsg as *mut MIDL_STUB_MESSAGE, bufsize, esize as ULONG);

            if fUnmarshall != 0 {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(
                        pStubMsg as *mut MIDL_STUB_MESSAGE,
                        memsize as SIZE_T,
                    ) as *mut u8;
                } else {
                    if fUseBufferMemoryServer != 0
                        && (*pStubMsg).IsClient == 0
                        && (*ppMemory).is_null()
                        && ((*pStubMsg).MaxCount as ULONG_PTR == (*pStubMsg).ActualCount as ULONG_PTR)
                    {
                        /* if the data in the RPC buffer is big enough, we just point
                         * straight into it */
                        *ppMemory = (*pStubMsg).Buffer;
                    } else if (*ppMemory).is_null() {
                        *ppMemory = NdrAllocate(
                            pStubMsg as *mut MIDL_STUB_MESSAGE,
                            memsize as SIZE_T,
                        ) as *mut u8;
                    }
                }

                if *ppMemory == (*pStubMsg).Buffer {
                    safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, bufsize);
                } else {
                    safe_copy_from_buffer(
                        pStubMsg as *mut MIDL_STUB_MESSAGE,
                        *ppMemory as *mut core::ffi::c_void,
                        bufsize,
                    );
                }

                if *pFormat as i32 == FC_C_CSTRING as i32 {
                    TRACE!(
                        "string=%s\n",
                        debugstr_a(*ppMemory as *mut i8)
                    );
                } else {
                    TRACE!(
                        "string=%s\n",
                        debugstr_w(*ppMemory as *mut u16)
                    );
                }
            }
            return bufsize;
        }

        FC_BOGUS_ARRAY => {
            alignment = (*pFormat.add(1 as usize) as i32
                + 1 as i32) as u8;
            pFormat = SkipConformance(pStubMsg, pFormat.add(4 as usize));
            pFormat = ReadVariance(pStubMsg, pFormat, (*pStubMsg).MaxCount as ULONG);

            esize = ComplexStructSize(pStubMsg, pFormat) as WORD;
            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);

            assert!(fUnmarshall != 0);

            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = TRUE as u8;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocateZero(
                    pStubMsg as *mut MIDL_STUB_MESSAGE,
                    memsize as SIZE_T,
                ) as *mut u8;
            }

            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), alignment as u32);
            saved_buffer = (*pStubMsg).Buffer;

            pMemory = *ppMemory;
            count = (*pStubMsg).ActualCount as ULONG;
            i = 0 as ULONG;
            while i < count {
                pMemory = ComplexUnmarshall(
                    pStubMsg,
                    pMemory,
                    pFormat,
                    core::ptr::null_mut(),
                    fMustAlloc,
                );
                i += 1;
            }
            return (*pStubMsg).Buffer.offset_from(saved_buffer) as ULONG;
        }

        _ => {
            ERR!("unknown array format 0x%x\n", fc as i32);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }
    0
}

unsafe extern "C" fn array_memory_size(
    fc: ::core::ffi::c_uchar,
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
    fHasPointers: ::core::ffi::c_uchar,
) {
    let mut i: ULONG = 0;
    let mut count: ULONG = 0;
    let mut SavedMemorySize: ULONG = 0;
    let mut bufsize: ULONG = 0;
    let mut memsize: ULONG = 0;
    let mut esize: DWORD = 0;
    let mut alignment: ::core::ffi::c_uchar = 0;

    match (fc as i32) as u32 {
        FC_CARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as i32 + 1 as i32) as ::core::ffi::c_uchar;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));

            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
            bufsize = memsize;
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(memsize);

            align_pointer(
                core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                alignment as ::core::ffi::c_uint,
            );
            if fHasPointers != 0 {
                (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
            }
            safe_buffer_increment(pStubMsg, bufsize);

            if fHasPointers != 0 {
                EmbeddedPointerMemorySize(pStubMsg, pFormat);
            }
        }
        FC_CVARRAY => {
            esize = *(pFormat.offset(2 as isize) as *const WORD) as DWORD;
            alignment = (*pFormat.offset(1 as isize) as i32 + 1 as i32) as ::core::ffi::c_uchar;

            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));

            pFormat = ReadVariance(pStubMsg, pFormat, (*pStubMsg).MaxCount as ULONG);

            bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount);
            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(memsize);

            align_pointer(
                core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                alignment as ::core::ffi::c_uint,
            );
            if fHasPointers != 0 {
                (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
            }
            safe_buffer_increment(pStubMsg, bufsize);

            if fHasPointers != 0 {
                EmbeddedPointerMemorySize(pStubMsg, pFormat);
            }
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if fc as i32 == FC_C_CSTRING as i32 {
                esize = 1 as DWORD;
            } else {
                esize = 2 as DWORD;
            }

            ReadVariance(pStubMsg, core::ptr::null(), (*pStubMsg).MaxCount as ULONG);

            if *pFormat.offset(1 as isize) as i32 != FC_STRING_SIZED as i32
                && ((*pStubMsg).MaxCount != (*pStubMsg).ActualCount as _)
            {
                ERR!(
                    "buffer size %ld must equal memory size %Id for non-sized conformant strings\n",
                    (*pStubMsg).ActualCount,
                    (*pStubMsg).MaxCount
                );
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
            }
            if (*pStubMsg).Offset != 0 {
                ERR!(
                    "conformant strings can't have Offset (%ld)\n",
                    (*pStubMsg).Offset
                );
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
            }

            memsize = safe_multiply(esize as ULONG, (*pStubMsg).MaxCount as ULONG);
            bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount);

            validate_string_data(pStubMsg, bufsize, esize as ULONG);

            safe_buffer_increment(pStubMsg, bufsize);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(memsize);
        }
        FC_BOGUS_ARRAY => {
            alignment = (*pFormat.offset(1 as isize) as i32 + 1 as i32) as ::core::ffi::c_uchar;
            pFormat = SkipConformance(pStubMsg, pFormat.offset(4 as isize));
            pFormat = ReadVariance(pStubMsg, pFormat, (*pStubMsg).MaxCount as ULONG);

            align_pointer(
                core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                alignment as ::core::ffi::c_uint,
            );

            SavedMemorySize = (*pStubMsg).MemorySize;

            esize = ComplexStructSize(pStubMsg, pFormat) as DWORD;
            memsize = safe_multiply((*pStubMsg).MaxCount as ULONG, esize as ULONG);

            count = (*pStubMsg).ActualCount;
            i = 0 as ULONG;
            while i < count {
                ComplexStructMemorySize(pStubMsg, pFormat, core::ptr::null());
                i = i.wrapping_add(1);
            }

            (*pStubMsg).MemorySize = SavedMemorySize.wrapping_add(memsize);
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as i32);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    }
}

unsafe extern "C" fn array_free(
    fc: u8,
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
    fHasPointers: u8,
) {
    let mut i: DWORD = 0;
    let mut count: DWORD = 0;
    match (fc) as u32 {
        FC_CARRAY => {
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat.offset(4), 0);
            if fHasPointers != 0 {
                EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
            }
        }
        FC_CVARRAY => {
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat.offset(4), 0);
            pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, 0);
            if fHasPointers != 0 {
                EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
            }
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            /* No embedded pointers so nothing to do */
        }
        FC_BOGUS_ARRAY => {
            count = *(pFormat.offset(2) as *const WORD) as DWORD;
            pFormat = ComputeConformance(pStubMsg, pMemory, pFormat.offset(4), count);
            pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, ((*pStubMsg).MaxCount) as ULONG);

            count = (*pStubMsg).ActualCount;
            i = 0;
            while i < count {
                pMemory = ComplexFree(pStubMsg, pMemory, pFormat, core::ptr::null_mut());
                i = i.wrapping_add(1);
            }
        }
        _ => {
            ERR!("unknown array format 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStringMarshall(
    pStubMsg: *mut MIDL_STUB_MESSAGE,
    pszMessage: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    if (*pFormat.offset(0 as isize)) as u32 != FC_C_CSTRING
        && (*pFormat.offset(0 as isize)) as u32 != FC_C_WSTRING
    {
        ERR!(
            "Unhandled string type: %#x\n",
            *pFormat.offset(0 as isize) as core::ffi::c_uint
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    /* allow compiler to optimise inline function by passing constant into
     * these functions */
    if (*pFormat.offset(0 as isize)) as u32 == FC_C_CSTRING {
        array_compute_and_write_conformance(
            (FC_C_CSTRING) as u8,
            pStubMsg,
            pszMessage,
            pFormat,
        );
        array_write_variance_and_marshall(
            (FC_C_CSTRING) as u8,
            pStubMsg,
            pszMessage,
            pFormat,
            (TRUE as u8), /* fHasPointers */
        );
    } else {
        array_compute_and_write_conformance(
            (FC_C_WSTRING) as u8,
            pStubMsg,
            pszMessage,
            pFormat,
        );
        array_write_variance_and_marshall(
            (FC_C_WSTRING) as u8,
            pStubMsg,
            pszMessage,
            pFormat,
            (TRUE as u8), /* fHasPointers */
        );
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStringBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    if (*pFormat.offset(0 as isize) as i32) != (FC_C_CSTRING as i32)
        && (*pFormat.offset(0 as isize) as i32) != (FC_C_WSTRING as i32)
    {
        ERR!("Unhandled string type: %#x\n", *pFormat.offset(0 as isize) as i32);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    /* allow compiler to optimise inline function by passing constant into
     * these functions */
    if (*pFormat.offset(0 as isize) as i32) == (FC_C_CSTRING as i32) {
        array_compute_and_size_conformance(FC_C_CSTRING as u8, pStubMsg, pMemory, pFormat);
        array_buffer_size(
            FC_C_CSTRING as u8,
            pStubMsg,
            pMemory,
            pFormat,
            TRUE as u8, /* fHasPointers */
        );
    } else {
        array_compute_and_size_conformance(FC_C_WSTRING as u8, pStubMsg, pMemory, pFormat);
        array_buffer_size(
            FC_C_WSTRING as u8,
            pStubMsg,
            pMemory,
            pFormat,
            TRUE as u8, /* fHasPointers */
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStringMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    if (*pFormat.offset(0 as isize)) as i32 != FC_C_CSTRING as i32 && (*pFormat.offset(0 as isize)) as i32 != FC_C_WSTRING as i32 {
        ERR!("Unhandled string type: %#x\n", (*pFormat.offset(0 as isize)) as i32);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    /* allow compiler to optimise inline function by passing constant into
     * these functions */
    if (*pFormat.offset(0 as isize)) as i32 == FC_C_CSTRING as i32 {
        array_read_conformance(FC_C_CSTRING as u8, pStubMsg, pFormat);
        array_memory_size(FC_C_CSTRING as u8, pStubMsg, pFormat,
                      TRUE as u8 /* fHasPointers */);
    } else {
        array_read_conformance(FC_C_WSTRING as u8, pStubMsg, pFormat);
        array_memory_size(FC_C_WSTRING as u8, pStubMsg, pFormat,
                      TRUE as u8 /* fHasPointers */);
    }

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStringUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
    fMustAlloc: ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    if (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_C_CSTRING as ::core::ffi::c_int)
        && (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_C_WSTRING as ::core::ffi::c_int)
    {
        ERR!("Unhandled string type: %#x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    /* allow compiler to optimise inline function by passing constant into
     * these functions */
    if *pFormat.offset(0 as isize) as ::core::ffi::c_int == FC_C_CSTRING as ::core::ffi::c_int {
        array_read_conformance(FC_C_CSTRING as ::core::ffi::c_uchar, pStubMsg, pFormat);
        array_read_variance_and_unmarshall(
            FC_C_CSTRING as ::core::ffi::c_uchar,
            pStubMsg,
            ppMemory,
            pFormat,
            fMustAlloc,
            TRUE as ::core::ffi::c_uchar, /* fUseBufferMemoryServer */
            TRUE as ::core::ffi::c_uchar, /* fUnmarshall */
        );
    } else {
        array_read_conformance(FC_C_WSTRING as ::core::ffi::c_uchar, pStubMsg, pFormat);
        array_read_variance_and_unmarshall(
            FC_C_WSTRING as ::core::ffi::c_uchar,
            pStubMsg,
            ppMemory,
            pFormat,
            fMustAlloc,
            TRUE as ::core::ffi::c_uchar, /* fUseBufferMemoryServer */
            TRUE as ::core::ffi::c_uchar, /* fUnmarshall */
        );
    }

    return ::core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn NdrNonConformantStringMarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let mut esize: ULONG = 0;
    let mut size: ULONG = 0;
    let mut maxsize: ULONG = 0;

    maxsize = *(pFormat.offset(2 as isize) as *const USHORT) as ULONG;

    if (*pFormat as ::core::ffi::c_int) as u32 == FC_CSTRING {
        let mut i: ULONG = 0;
        let mut str: *const ::core::ffi::c_char = pMemory as *const ::core::ffi::c_char;
        while i < maxsize && *str.offset(i as isize) as ::core::ffi::c_int != 0 {
            i = i.wrapping_add(1);
        }
        (*pStubMsg).ActualCount = i.wrapping_add(1 as ULONG);
        esize = 1 as ULONG;
    } else if (*pFormat as ::core::ffi::c_int) as u32 == FC_WSTRING {
        let mut i_0: ULONG = 0;
        let mut str_0: *const WCHAR = pMemory as *const WCHAR;
        while i_0 < maxsize && *str_0.offset(i_0 as isize) as ::core::ffi::c_int != 0 {
            i_0 = i_0.wrapping_add(1);
        }
        (*pStubMsg).ActualCount = i_0.wrapping_add(1 as ULONG);
        esize = 2 as ULONG;
    } else {
        ERR!("Unhandled string type: %#x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    (*pStubMsg).Offset = 0 as ULONG;
    WriteVariance(pStubMsg as *mut MIDL_STUB_MESSAGE);

    size = safe_multiply(esize, (*pStubMsg).ActualCount);
    copy_to_buffer(
        pStubMsg as *mut MIDL_STUB_MESSAGE,
        pMemory as *const ::core::ffi::c_void,
        size,
    ); /* the string itself */

    return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonConformantStringUnmarshall(pStubMsg: PMIDL_STUB_MESSAGE, ppMemory: *mut *mut u8, pFormat: PFORMAT_STRING, mut fMustAlloc: u8) -> *mut u8 {
    let mut bufsize: ULONG;
    let mut memsize: ULONG;
    let mut esize: ULONG;
    let mut maxsize: ULONG;

    TRACE!("(pStubMsg == %p, *pMemory == %p, pFormat == %p, fMustAlloc == %u)\n", pStubMsg, *ppMemory, pFormat, fMustAlloc as i32);

    maxsize = *(pFormat.offset(2 as isize) as *const USHORT) as ULONG;

    ReadVariance(pStubMsg, core::ptr::null_mut(), maxsize);
    if (*pStubMsg).Offset != 0 {
        ERR!("non-conformant strings can't have Offset (%ld)\n", (*pStubMsg).Offset);
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
    }

    if (*pFormat as i32) as u32 == FC_CSTRING {
        esize = 1 as ULONG;
    } else if (*pFormat as i32) as u32 == FC_WSTRING {
        esize = 2 as ULONG;
    } else {
        ERR!("Unhandled string type: %#x\n", *pFormat as i32);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    memsize = esize.wrapping_mul(maxsize);
    bufsize = safe_multiply(esize, (*pStubMsg).ActualCount);

    validate_string_data(pStubMsg, bufsize, esize);

    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = TRUE as u8;
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocate(pStubMsg, memsize as SIZE_T) as *mut u8;
    }

    safe_copy_from_buffer(pStubMsg, *ppMemory as *mut core::ffi::c_void, bufsize);

    if (*pFormat as i32) as u32 == FC_CSTRING {
        TRACE!("string=%s\n", debugstr_an(*ppMemory as *mut i8, (*pStubMsg).ActualCount as i32));
    }
    else if (*pFormat as i32) as u32 == FC_WSTRING {
        TRACE!("string=%s\n", debugstr_wn(*ppMemory as *mut u16 as *const u16, (*pStubMsg).ActualCount as i32));
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonConformantStringBufferSize(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, pFormat: PFORMAT_STRING) {
    let mut esize: ULONG = 0;
    let mut maxsize: ULONG;

    maxsize = *(pFormat.offset(2 as isize) as *const USHORT) as ULONG;

    SizeVariance(pStubMsg);

    if (*pFormat as i32) as u32 == FC_CSTRING {
        let mut i: ULONG = 0 as ULONG;
        let str = pMemory as *const u8;
        while i < maxsize && *str.offset(i as isize) != 0 {
            i = i.wrapping_add(1);
        }

        (*pStubMsg).ActualCount = i.wrapping_add(1 as ULONG);
        esize = 1 as ULONG;
    } else if (*pFormat as i32) as u32 == FC_WSTRING {
        let mut i: ULONG = 0 as ULONG;
        let str = pMemory as *const WCHAR;
        while i < maxsize && *str.offset(i as isize) != 0 {
            i = i.wrapping_add(1);
        }

        (*pStubMsg).ActualCount = i.wrapping_add(1 as ULONG);
        esize = 2 as ULONG;
    } else {
        ERR!("Unhandled string type: %#x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    safe_buffer_length_increment(pStubMsg, safe_multiply(esize, (*pStubMsg).ActualCount));
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonConformantStringMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut bufsize: ULONG;
    let mut memsize: ULONG;
    let mut esize: ULONG;
    let mut maxsize: ULONG;

    maxsize = *(pFormat.offset(2 as isize) as *const USHORT) as ULONG;

    ReadVariance(pStubMsg, core::ptr::null_mut(), maxsize);

    if (*pStubMsg).Offset != 0 {
        ERR!("non-conformant strings can't have Offset (%ld)\n", (*pStubMsg).Offset);
        RpcRaiseException(RPC_S_INVALID_BOUND as RPC_STATUS);
    }

    if (*pFormat) as u32 == FC_CSTRING {
        esize = 1;
    } else if (*pFormat) as u32 == FC_WSTRING {
        esize = 2;
    } else {
        ERR!("Unhandled string type: %#x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    memsize = esize.wrapping_mul(maxsize);
    bufsize = safe_multiply(esize, (*pStubMsg).ActualCount);

    validate_string_data(pStubMsg, bufsize, esize);

    safe_buffer_increment(pStubMsg, bufsize);
    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(memsize);

    return (*pStubMsg).MemorySize;
}

unsafe extern "C" fn EmbeddedComplexSize(mut pStubMsg: *mut MIDL_STUB_MESSAGE, mut pFormat: PFORMAT_STRING) -> ULONG {
    match (*pFormat as i32) as u32 {
        FC_STRUCT | FC_PSTRUCT | FC_CSTRUCT | FC_BOGUS_STRUCT | FC_SMFARRAY | FC_SMVARRAY | FC_CSTRING => {
            return *(pFormat.offset(2 as isize) as *const WORD) as ULONG;
        }
        FC_LGFARRAY | FC_LGVARRAY => {
            return *(pFormat.offset(2 as isize) as *const ULONG);
        }
        FC_USER_MARSHAL => {
            return *(pFormat.offset(4 as isize) as *const WORD) as ULONG;
        }
        FC_RANGE => {
            match ((*(pFormat as *const NDR_RANGE)).flags_type as i32 & 0xf as i32) as u32 {
                FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                    return ::core::mem::size_of::<UCHAR>() as ULONG;
                }
                FC_WCHAR | FC_SHORT | FC_USHORT => {
                    return ::core::mem::size_of::<USHORT>() as ULONG;
                }
                FC_LONG | FC_ULONG | FC_ENUM32 => {
                    return ::core::mem::size_of::<ULONG>() as ULONG;
                }
                FC_FLOAT => {
                    return ::core::mem::size_of::<f32>() as ULONG;
                }
                FC_DOUBLE => {
                    return ::core::mem::size_of::<f64>() as ULONG;
                }
                FC_HYPER => {
                    return ::core::mem::size_of::<ULONGLONG>() as ULONG;
                }
                FC_ENUM16 => {
                    return ::core::mem::size_of::<UINT>() as ULONG;
                }
                _ => {
                    ERR!("unknown type 0x%x\n", (*(pFormat as *const NDR_RANGE)).flags_type as i32 & 0xf as i32);
                    RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
                }
            }
        }
        FC_NON_ENCAPSULATED_UNION => {
            pFormat = pFormat.offset(2 as isize);
            pFormat = SkipConformance(pStubMsg, pFormat);
            pFormat = pFormat.offset(*(pFormat as *const SHORT) as isize);
            return *(pFormat as *const SHORT) as ULONG;
        }
        FC_IP => {
            return ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ULONG;
        }
        FC_WSTRING => {
            return (*(pFormat.offset(2 as isize) as *const WORD) as ULONG)
                * (2 as ULONG);
        }
        _ => {
            FIXME!("unhandled embedded type %02x\n", *pFormat as i32);
        }
    }
    return 0 as ULONG;
}

unsafe extern "C" fn EmbeddedComplexMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    let m: NDR_MEMORYSIZE = NdrMemorySizer[(*pFormat as usize) & (NDR_TABLE_MASK as usize)];

    if m.is_none() {
        return 0;
    }

    return (m.unwrap_unchecked())(pStubMsg, pFormat);
}

unsafe extern "C" fn ComplexMarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut pPointer: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let mut mem_base: *mut ::core::ffi::c_uchar = pMemory;
    let mut desc: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_MARSHALL = None;
    let mut size: ULONG = 0;

    'outer: while (*pFormat as ::core::ffi::c_int) as u32 != FC_END {
        'sw: {
            match (*pFormat as ::core::ffi::c_int) as u32 {
                FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                    TRACE!("byte=%d <= %p\n", *(pMemory as *mut WORD) as core::ffi::c_uint, pMemory);
                    copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, 1);
                    pMemory = pMemory.offset(1 as isize);
                    break 'sw;
                }
                FC_WCHAR | FC_SHORT | FC_USHORT => {
                    TRACE!("short=%d <= %p\n", *(pMemory as *mut WORD) as core::ffi::c_uint, pMemory);
                    copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, 2);
                    pMemory = pMemory.offset(2 as isize);
                    break 'sw;
                }
                FC_ENUM16 => {
                    let mut val: USHORT = *(pMemory as *mut DWORD) as USHORT;
                    if 32767 < *(pMemory as *mut DWORD) {
                        RpcRaiseException((RPC_X_ENUM_VALUE_OUT_OF_RANGE) as RPC_STATUS);
                    }
                    copy_to_buffer(
                        pStubMsg,
                        core::ptr::addr_of_mut!(val) as *const ::core::ffi::c_void,
                        2,
                    );
                    pMemory = pMemory.offset(4 as isize);
                    break 'sw;
                }
                FC_LONG | FC_ULONG | FC_ENUM32 => {
                    TRACE!("long=%ld <= %p\n", *(pMemory as *mut DWORD), pMemory);
                    copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, 4);
                    pMemory = pMemory.offset(4 as isize);
                    break 'sw;
                }
                FC_INT3264 | FC_UINT3264 => {
                    let mut val_0: UINT = *(pMemory as *mut UINT_PTR) as UINT;
                    TRACE!("int3264=%Id <= %p\n", *(pMemory as *mut UINT_PTR), pMemory);
                    copy_to_buffer(
                        pStubMsg,
                        core::ptr::addr_of_mut!(val_0) as *const ::core::ffi::c_void,
                        core::mem::size_of::<UINT>() as ULONG,
                    );
                    pMemory = pMemory.offset(core::mem::size_of::<UINT_PTR>() as isize);
                    break 'sw;
                }
                FC_FLOAT => {
                    TRACE!("float=%f <= %p\n", *(pMemory as *mut f32) as f64, pMemory);
                    copy_to_buffer(
                        pStubMsg,
                        pMemory as *const ::core::ffi::c_void,
                        core::mem::size_of::<f32>() as ULONG,
                    );
                    pMemory = pMemory.offset(core::mem::size_of::<f32>() as isize);
                    break 'sw;
                }
                FC_HYPER => {
                    TRACE!(
                        "longlong=%s <= %p\n",
                        wine_dbgstr_longlong(*(pMemory as *mut ULONGLONG)),
                        pMemory
                    );
                    copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, 8);
                    pMemory = pMemory.offset(8 as isize);
                    break 'sw;
                }
                FC_DOUBLE => {
                    TRACE!("double=%f <= %p\n", *(pMemory as *mut f64), pMemory);
                    copy_to_buffer(
                        pStubMsg,
                        pMemory as *const ::core::ffi::c_void,
                        core::mem::size_of::<f64>() as ULONG,
                    );
                    pMemory = pMemory.offset(core::mem::size_of::<f64>() as isize);
                    break 'sw;
                }
                FC_RP | FC_UP | FC_OP | FC_FP | FC_POINTER => {
                    let mut saved_buffer: *mut ::core::ffi::c_uchar =
                        ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                    let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
                    TRACE!("pointer=%p <= %p\n", *(pMemory as *mut *mut ::core::ffi::c_uchar), pMemory);
                    TRACE!("pStubMsg->Buffer before %p\n", (*pStubMsg).Buffer);
                    if (*pFormat as ::core::ffi::c_int) as u32 != FC_POINTER {
                        pPointer = pFormat;
                    }
                    if (*pPointer as ::core::ffi::c_int) as u32 != FC_RP {
                        align_pointer_clear(
                            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                            4,
                        );
                    }
                    saved_buffer = (*pStubMsg).Buffer;
                    if !(*pStubMsg).PointerBufferMark.is_null() {
                        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
                        (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                        pointer_buffer_mark_set = (TRUE) as BOOL;
                    } else if (*pPointer as ::core::ffi::c_int) as u32 != FC_RP {
                        safe_buffer_increment(pStubMsg, 4); /* for pointer ID */
                    }
                    PointerMarshall(
                        pStubMsg,
                        saved_buffer,
                        *(pMemory as *mut *mut ::core::ffi::c_uchar),
                        pPointer,
                    );
                    if pointer_buffer_mark_set != 0 {
                        TRACE!("buffer=%Id/%ld\n", (*pStubMsg).Buffer.offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar) as ::core::ffi::c_longlong, (*pStubMsg).BufferLength);
                        if (*pStubMsg).Buffer
                            > ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar)
                                .offset((*pStubMsg).BufferLength as isize)
                        {
                            ERR!(
                                "buffer overflow %Id bytes\n",
                                (*pStubMsg).Buffer.offset_from(
                                    ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar)
                                        .offset((*pStubMsg).BufferLength as isize),
                                ) as ::core::ffi::c_longlong
                            );
                        }
                        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
                        (*pStubMsg).Buffer = saved_buffer;
                        if (*pPointer as ::core::ffi::c_int) as u32 != FC_RP {
                            safe_buffer_increment(pStubMsg, 4); /* for pointer ID */
                        }
                    }
                    TRACE!("pStubMsg->Buffer after %p\n", (*pStubMsg).Buffer);
                    if (*pFormat as ::core::ffi::c_int) as u32 == FC_POINTER {
                        pPointer = pPointer.offset(4 as isize);
                    } else {
                        pFormat = pFormat.offset(4 as isize);
                    }
                    pMemory = pMemory.offset(core::mem::size_of::<*mut ::core::ffi::c_void>() as isize);
                    break 'sw;
                }
                FC_ALIGNM2 => {
                    align_pointer_offset(
                        core::ptr::addr_of_mut!(pMemory),
                        mem_base,
                        2,
                    );
                    break 'sw;
                }
                FC_ALIGNM4 => {
                    align_pointer_offset(
                        core::ptr::addr_of_mut!(pMemory),
                        mem_base,
                        4,
                    );
                    break 'sw;
                }
                FC_ALIGNM8 => {
                    align_pointer_offset(
                        core::ptr::addr_of_mut!(pMemory),
                        mem_base,
                        8,
                    );
                    break 'sw;
                }
                FC_STRUCTPAD1 | FC_STRUCTPAD2 | FC_STRUCTPAD3 | FC_STRUCTPAD4 | FC_STRUCTPAD5 | FC_STRUCTPAD6 | FC_STRUCTPAD7 => {
                    pMemory = pMemory.offset(
                        (*pFormat as ::core::ffi::c_int - (FC_STRUCTPAD1) as i32 + 1) as isize,
                    );
                    break 'sw;
                }
                FC_EMBEDDED_COMPLEX => {
                    pMemory = pMemory.offset(*pFormat.offset(1 as isize) as isize);
                    pFormat = pFormat.offset(2 as isize);
                    desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
                    size = EmbeddedComplexSize(pStubMsg, desc);
                    TRACE!("embedded complex (size=%ld) <= %p\n", size, pMemory);
                    m = NdrMarshaller[(*desc as ::core::ffi::c_int & (NDR_TABLE_MASK as i32)) as usize];
                    if m.is_some() {
                        /* for some reason interface pointers aren't generated as
                         * FC_POINTER, but instead as FC_EMBEDDED_COMPLEX, yet
                         * they still need the dereferencing treatment that pointers are
                         * given */
                        if (*desc as ::core::ffi::c_int) as u32 == FC_IP {
                            (m.unwrap_unchecked())(pStubMsg, *(pMemory as *mut *mut ::core::ffi::c_uchar), desc);
                        } else {
                            (m.unwrap_unchecked())(pStubMsg, pMemory, desc);
                        }
                    } else {
                        FIXME!("no marshaller for embedded type %02x\n", *desc as ::core::ffi::c_int);
                    }
                    pMemory = pMemory.offset(size as isize);
                    pFormat = pFormat.offset(2 as isize);
                    continue 'outer;
                }
                FC_PAD => {
                    break 'sw;
                }
                _ => {
                    FIXME!("unhandled format 0x%02x\n", *pFormat as ::core::ffi::c_int);
                }
            }
        }
        pFormat = pFormat.offset(1);
    }

    return pMemory;
}

unsafe extern "C" fn ComplexUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
    pPointer: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    let mut pMemory = pMemory;
    let mut pFormat = pFormat;
    let mut pPointer = pPointer;
    let mem_base: *mut u8 = pMemory;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_UNMARSHALL = None;
    let mut size: ULONG = 0;

    while (*pFormat as i32) as u32 != FC_END {
        match (*pFormat as i32) as u32 {
            FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                safe_copy_from_buffer(pStubMsg, (pMemory).cast(), 1 as ULONG);
                pMemory = pMemory.offset(1 as isize);
                // break
            }
            FC_WCHAR | FC_SHORT | FC_USHORT => {
                safe_copy_from_buffer(pStubMsg, (pMemory).cast(), 2 as ULONG);
                pMemory = pMemory.offset(2 as isize);
            }
            FC_ENUM16 => {
                let mut val: WORD = 0;
                safe_copy_from_buffer(
                    pStubMsg,
                    core::ptr::addr_of_mut!(val) as *mut core::ffi::c_void,
                    2 as ULONG,
                );
                *(pMemory as *mut DWORD) = val as DWORD;
                if 32767 < *(pMemory as *mut DWORD) {
                    RpcRaiseException((RPC_X_ENUM_VALUE_OUT_OF_RANGE) as RPC_STATUS);
                }
                pMemory = pMemory.offset(4 as isize);
            }
            FC_LONG | FC_ULONG | FC_ENUM32 => {
                safe_copy_from_buffer(pStubMsg, (pMemory).cast(), 4 as ULONG);
                pMemory = pMemory.offset(4 as isize);
            }
            FC_INT3264 => {
                let mut val: INT = 0;
                safe_copy_from_buffer(
                    pStubMsg,
                    core::ptr::addr_of_mut!(val) as *mut core::ffi::c_void,
                    4 as ULONG,
                );
                *(pMemory as *mut INT_PTR) = val as INT_PTR;
                pMemory = pMemory.offset(core::mem::size_of::<INT_PTR>() as isize);
            }
            FC_UINT3264 => {
                let mut val: UINT = 0;
                safe_copy_from_buffer(
                    pStubMsg,
                    core::ptr::addr_of_mut!(val) as *mut core::ffi::c_void,
                    4 as ULONG,
                );
                *(pMemory as *mut UINT_PTR) = val as UINT_PTR;
                pMemory = pMemory.offset(core::mem::size_of::<UINT_PTR>() as isize);
            }
            FC_FLOAT => {
                safe_copy_from_buffer(
                    pStubMsg,
                    (pMemory).cast(),
                    core::mem::size_of::<f32>() as ULONG,
                );
                pMemory = pMemory.offset(core::mem::size_of::<f32>() as isize);
            }
            FC_HYPER => {
                safe_copy_from_buffer(pStubMsg, (pMemory).cast(), 8 as ULONG);
                pMemory = pMemory.offset(8 as isize);
            }
            FC_DOUBLE => {
                safe_copy_from_buffer(
                    pStubMsg,
                    (pMemory).cast(),
                    core::mem::size_of::<f64>() as ULONG,
                );
                pMemory = pMemory.offset(core::mem::size_of::<f64>() as isize);
            }
            FC_RP | FC_UP | FC_OP | FC_FP | FC_POINTER => {
                let mut saved_buffer: *mut u8 = core::ptr::null_mut();
                let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
                if (*pFormat as i32) as u32 != FC_POINTER {
                    pPointer = pFormat;
                }
                if (*pPointer as i32) as u32 != FC_RP {
                    align_pointer(
                        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                        4 as u32,
                    );
                }
                saved_buffer = (*pStubMsg).Buffer;
                if !(*pStubMsg).PointerBufferMark.is_null() {
                    (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
                    (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
                    pointer_buffer_mark_set = (TRUE) as BOOL;
                } else if (*pPointer as i32) as u32 != FC_RP {
                    safe_buffer_increment(pStubMsg, 4 as ULONG); /* for pointer ID */
                }

                PointerUnmarshall(
                    pStubMsg,
                    saved_buffer,
                    pMemory as *mut *mut u8,
                    *(pMemory as *mut *mut u8),
                    pPointer,
                    fMustAlloc,
                );
                if pointer_buffer_mark_set != 0 {
                    STD_OVERFLOW_CHECK!(pStubMsg);
                    (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
                    (*pStubMsg).Buffer = saved_buffer;
                    if (*pPointer as i32) as u32 != FC_RP {
                        safe_buffer_increment(pStubMsg, 4 as ULONG); /* for pointer ID */
                    }
                }
                if (*pFormat as i32) as u32 == FC_POINTER {
                    pPointer = pPointer.offset(4 as isize);
                } else {
                    pFormat = pFormat.offset(4 as isize);
                }
                pMemory = pMemory.offset(core::mem::size_of::<*mut core::ffi::c_void>() as isize);
            }
            FC_ALIGNM2 => {
                align_pointer_offset_clear(core::ptr::addr_of_mut!(pMemory), mem_base, 2 as u32);
            }
            FC_ALIGNM4 => {
                align_pointer_offset_clear(core::ptr::addr_of_mut!(pMemory), mem_base, 4 as u32);
            }
            FC_ALIGNM8 => {
                align_pointer_offset_clear(core::ptr::addr_of_mut!(pMemory), mem_base, 8 as u32);
            }
            FC_STRUCTPAD1 | FC_STRUCTPAD2 | FC_STRUCTPAD3 | FC_STRUCTPAD4 | FC_STRUCTPAD5 | FC_STRUCTPAD6 | FC_STRUCTPAD7 => {
                memset(
                    pMemory as *mut core::ffi::c_void,
                    0,
                    (*pFormat as i32 - (FC_STRUCTPAD1) as i32 + 1) as usize,
                );
                pMemory = pMemory.offset((*pFormat as i32 - (FC_STRUCTPAD1) as i32 + 1) as isize);
            }
            FC_EMBEDDED_COMPLEX => {
                pMemory = pMemory.offset(*pFormat.offset(1 as isize) as isize);
                pFormat = pFormat.offset(2 as isize);
                desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
                size = EmbeddedComplexSize(pStubMsg, desc);
                if fMustAlloc != 0 {
                    /* we can't pass fMustAlloc=TRUE into the marshaller for this type
                     * since the type is part of the memory block that is encompassed by
                     * the whole complex type. Memory is forced to allocate when pointers
                     * are set to NULL, so we emulate that part of fMustAlloc=TRUE by
                     * clearing the memory we pass in to the unmarshaller */
                    memset(
                        pMemory as *mut core::ffi::c_void,
                        0,
                        size as usize,
                    );
                }
                m = NdrUnmarshaller[(*desc as i32 & (NDR_TABLE_MASK as i32)) as usize];
                if m.is_some() {
                    /* for some reason interface pointers aren't generated as
                     * FC_POINTER, but instead as FC_EMBEDDED_COMPLEX, yet
                     * they still need the dereferencing treatment that pointers are
                     * given */
                    if (*desc as i32) as u32 == FC_IP {
                        (m.unwrap_unchecked())(
                            pStubMsg,
                            pMemory as *mut *mut u8,
                            desc,
                            FALSE as u8,
                        );
                    } else {
                        (m.unwrap_unchecked())(
                            pStubMsg,
                            core::ptr::addr_of_mut!(pMemory),
                            desc,
                            FALSE as u8,
                        );
                    }
                } else {
                    FIXME!("no unmarshaller for embedded type %02x\n", *desc as i32);
                }
                pMemory = pMemory.offset(size as isize);
                pFormat = pFormat.offset(2 as isize);
                continue;
            }
            FC_PAD => {
                // break
            }
            _ => {
                FIXME!("unhandled format %d\n", *pFormat as i32);
            }
        }
        pFormat = pFormat.offset(1);
    }

    return pMemory;
}

unsafe extern "C" fn ComplexBufferSize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut pPointer: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let mut mem_base: *mut ::core::ffi::c_uchar = pMemory;
    let mut desc: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_BUFFERSIZE = None;
    let mut size: ULONG = 0;
    while *pFormat as ::core::ffi::c_int != FC_END as ::core::ffi::c_int {
        match (*pFormat as ::core::ffi::c_int) as u32 {
            FC_BYTE
            | FC_CHAR
            | FC_SMALL
            | FC_USMALL => {
                safe_buffer_length_increment(pStubMsg, 1 as ULONG);
                pMemory = pMemory.offset(1 as isize);
            }
            FC_WCHAR
            | FC_SHORT
            | FC_USHORT => {
                safe_buffer_length_increment(pStubMsg, 2 as ULONG);
                pMemory = pMemory.offset(2 as isize);
            }
            FC_ENUM16 => {
                safe_buffer_length_increment(pStubMsg, 2 as ULONG);
                pMemory = pMemory.offset(4 as isize);
            }
            FC_LONG
            | FC_ULONG
            | FC_ENUM32
            | FC_FLOAT => {
                safe_buffer_length_increment(pStubMsg, 4 as ULONG);
                pMemory = pMemory.offset(4 as isize);
            }
            FC_INT3264
            | FC_UINT3264 => {
                safe_buffer_length_increment(pStubMsg, 4 as ULONG);
                pMemory = pMemory.offset(
                    ::core::mem::size_of::<INT_PTR>() as usize as isize,
                );
            }
            FC_HYPER
            | FC_DOUBLE => {
                safe_buffer_length_increment(pStubMsg, 8 as ULONG);
                pMemory = pMemory.offset(8 as isize);
            }
            FC_RP
            | FC_UP
            | FC_OP
            | FC_FP
            | FC_POINTER => {
                if *pFormat as ::core::ffi::c_int != FC_POINTER as ::core::ffi::c_int {
                    pPointer = pFormat;
                }
                if (*pStubMsg).IgnoreEmbeddedPointers == 0 {
                    let mut saved_buffer_length: ::core::ffi::c_int =
                        (*pStubMsg).BufferLength as ::core::ffi::c_int;
                    (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
                    (*pStubMsg).PointerLength = 0 as ULONG;
                    if (*pStubMsg).BufferLength == 0 {
                        ERR!("BufferLength == 0??\n");
                    }
                    PointerBufferSize(
                        pStubMsg,
                        *(pMemory as *mut *mut ::core::ffi::c_uchar),
                        pPointer,
                    );
                    (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
                    (*pStubMsg).BufferLength = saved_buffer_length as ULONG;
                }
                if *pPointer as ::core::ffi::c_int != FC_RP as ::core::ffi::c_int {
                    align_length(
                        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
                        4 as ::core::ffi::c_uint,
                    );
                    safe_buffer_length_increment(pStubMsg, 4 as ULONG);
                }
                if *pFormat as ::core::ffi::c_int == FC_POINTER as ::core::ffi::c_int {
                    pPointer = pPointer.offset(4 as isize);
                } else {
                    pFormat = pFormat.offset(4 as isize);
                }
                pMemory = pMemory.offset(
                    ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as isize,
                );
            }
            FC_ALIGNM2 => {
                align_pointer_offset(
                    core::ptr::addr_of_mut!(pMemory),
                    mem_base,
                    2 as ::core::ffi::c_uint,
                );
            }
            FC_ALIGNM4 => {
                align_pointer_offset(
                    core::ptr::addr_of_mut!(pMemory),
                    mem_base,
                    4 as ::core::ffi::c_uint,
                );
            }
            FC_ALIGNM8 => {
                align_pointer_offset(
                    core::ptr::addr_of_mut!(pMemory),
                    mem_base,
                    8 as ::core::ffi::c_uint,
                );
            }
            FC_STRUCTPAD1
            | FC_STRUCTPAD2
            | FC_STRUCTPAD3
            | FC_STRUCTPAD4
            | FC_STRUCTPAD5
            | FC_STRUCTPAD6
            | FC_STRUCTPAD7 => {
                pMemory = pMemory.offset(
                    (*pFormat as ::core::ffi::c_int
                        - FC_STRUCTPAD1 as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int) as isize,
                );
            }
            FC_EMBEDDED_COMPLEX => {
                pMemory = pMemory.offset(
                    *pFormat.offset(1 as isize) as ::core::ffi::c_int as isize,
                );
                pFormat = pFormat.offset(2 as isize);
                desc = pFormat.offset(
                    *(pFormat as *const SHORT) as ::core::ffi::c_int as isize,
                );
                size = EmbeddedComplexSize(pStubMsg, desc);
                m = NdrBufferSizer[(*desc as ::core::ffi::c_int
                    & NDR_TABLE_MASK as ::core::ffi::c_int) as usize];
                if m.is_some() {
                    /* for some reason interface pointers aren't generated as
                     * FC_POINTER, but instead as FC_EMBEDDED_COMPLEX, yet
                     * they still need the dereferencing treatment that pointers are
                     * given */
                    if *desc as ::core::ffi::c_int == FC_IP as ::core::ffi::c_int {
                        (m.unwrap_unchecked())(
                            pStubMsg,
                            *(pMemory as *mut *mut ::core::ffi::c_uchar),
                            desc,
                        );
                    } else {
                        (m.unwrap_unchecked())(pStubMsg, pMemory, desc);
                    }
                } else {
                    FIXME!("no buffersizer for embedded type %02x\n", *desc as core::ffi::c_uint);
                }
                pMemory = pMemory.offset(size as isize);
                pFormat = pFormat.offset(2 as isize);
                continue;
            }
            FC_PAD => {}
            _ => {
                FIXME!("unhandled format 0x%02x\n", *pFormat as core::ffi::c_uint);
            }
        }
        pFormat = pFormat.offset(1);
    }

    return pMemory;
}

unsafe extern "C" fn ComplexFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut pPointer: PFORMAT_STRING,
) -> *mut u8 {
    let mut mem_base: *mut u8 = pMemory;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_FREE = None;
    let mut size: ULONG = 0;
    while (*pFormat) as u32 != FC_END {
        match (*pFormat) as u32 {
            FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                pMemory = pMemory.offset(1 as isize);
            }
            FC_WCHAR | FC_SHORT | FC_USHORT => {
                pMemory = pMemory.offset(2 as isize);
            }
            FC_LONG | FC_ULONG | FC_ENUM16 | FC_ENUM32 | FC_FLOAT => {
                pMemory = pMemory.offset(4 as isize);
            }
            FC_INT3264 | FC_UINT3264 => {
                pMemory = pMemory.offset(core::mem::size_of::<INT_PTR>() as isize);
            }
            FC_HYPER | FC_DOUBLE => {
                pMemory = pMemory.offset(8 as isize);
            }
            FC_RP | FC_UP | FC_OP | FC_FP | FC_POINTER => {
                if (*pFormat) as u32 != FC_POINTER {
                    pPointer = pFormat;
                }
                NdrPointerFree(
                    pStubMsg,
                    *(pMemory as *mut *mut u8),
                    pPointer,
                );
                if (*pFormat) as u32 == FC_POINTER {
                    pPointer = pPointer.offset(4 as isize);
                } else {
                    pFormat = pFormat.offset(4 as isize);
                }
                pMemory = pMemory.offset(core::mem::size_of::<*mut core::ffi::c_void>() as isize);
            }
            FC_ALIGNM2 => {
                align_pointer_offset(core::ptr::addr_of_mut!(pMemory), mem_base, 2);
            }
            FC_ALIGNM4 => {
                align_pointer_offset(core::ptr::addr_of_mut!(pMemory), mem_base, 4);
            }
            FC_ALIGNM8 => {
                align_pointer_offset(core::ptr::addr_of_mut!(pMemory), mem_base, 8);
            }
            FC_STRUCTPAD1 | FC_STRUCTPAD2 | FC_STRUCTPAD3 | FC_STRUCTPAD4 | FC_STRUCTPAD5 | FC_STRUCTPAD6 | FC_STRUCTPAD7 => {
                pMemory = pMemory.offset(
                    (*pFormat as isize) - (FC_STRUCTPAD1 as isize) + (1 as isize),
                );
            }
            FC_EMBEDDED_COMPLEX => {
                pMemory = pMemory.offset(*pFormat.offset(1 as isize) as isize);
                pFormat = pFormat.offset(2 as isize);
                desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
                size = EmbeddedComplexSize(pStubMsg, desc);
                m = NdrFreer[((*desc as u32) & (NDR_TABLE_MASK as u32)) as usize];
                if m.is_some() {
                    /* for some reason interface pointers aren't generated as
                     * FC_POINTER, but instead as FC_EMBEDDED_COMPLEX, yet
                     * they still need the dereferencing treatment that pointers are
                     * given */
                    if (*desc) as u32 == FC_IP {
                        (m.unwrap_unchecked())(pStubMsg, *(pMemory as *mut *mut u8), desc);
                    } else {
                        (m.unwrap_unchecked())(pStubMsg, pMemory, desc);
                    }
                }
                pMemory = pMemory.offset(size as isize);
                pFormat = pFormat.offset(2 as isize);
                continue;
            }
            FC_PAD => {}
            _ => {
                FIXME!("unhandled format 0x%02x\n", *pFormat as core::ffi::c_uint);
            }
        }
        pFormat = pFormat.offset(1);
    }

    return pMemory;
}

unsafe extern "C" fn ComplexStructMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING, pPointer: PFORMAT_STRING) -> ULONG {
    let mut pFormat = pFormat;
    let mut pPointer = pPointer;
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut size: ULONG = 0 as ULONG;

    while (*pFormat as i32) as u32 != FC_END {
        match (*pFormat as i32) as u32 {
            FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                size = size.wrapping_add(1 as ULONG);
                safe_buffer_increment(pStubMsg, 1);
            }
            FC_WCHAR | FC_SHORT | FC_USHORT => {
                size = size.wrapping_add(2 as ULONG);
                safe_buffer_increment(pStubMsg, 2);
            }
            FC_ENUM16 => {
                size = size.wrapping_add(4 as ULONG);
                safe_buffer_increment(pStubMsg, 2);
            }
            FC_LONG | FC_ULONG | FC_ENUM32 | FC_FLOAT => {
                size = size.wrapping_add(4 as ULONG);
                safe_buffer_increment(pStubMsg, 4);
            }
            FC_INT3264 | FC_UINT3264 => {
                size = size.wrapping_add(core::mem::size_of::<INT_PTR>() as ULONG);
                safe_buffer_increment(pStubMsg, 4);
            }
            FC_HYPER | FC_DOUBLE => {
                size = size.wrapping_add(8 as ULONG);
                safe_buffer_increment(pStubMsg, 8);
            }
            FC_RP | FC_UP | FC_OP | FC_FP | FC_POINTER => {
                let mut saved_buffer: *mut u8;
                let mut pointer_buffer_mark_set: BOOL = FALSE as BOOL;
                if (*pFormat as i32) as u32 != FC_POINTER {
                    pPointer = pFormat;
                }
                if (*pPointer as i32) as u32 != FC_RP {
                    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
                }
                saved_buffer = (*pStubMsg).Buffer;
                if !(*pStubMsg).PointerBufferMark.is_null() {
                    (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
                    (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
                    pointer_buffer_mark_set = TRUE as BOOL;
                } else if (*pPointer as i32) as u32 != FC_RP {
                    safe_buffer_increment(pStubMsg, 4); /* for pointer ID */
                }

                if (*pStubMsg).IgnoreEmbeddedPointers == 0 {
                    PointerMemorySize(pStubMsg, saved_buffer, pPointer);
                }
                if pointer_buffer_mark_set != 0 {
                    STD_OVERFLOW_CHECK!(pStubMsg);
                    (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
                    (*pStubMsg).Buffer = saved_buffer;
                    if (*pPointer as i32) as u32 != FC_RP {
                        safe_buffer_increment(pStubMsg, 4); /* for pointer ID */
                    }
                }
                if (*pFormat as i32) as u32 == FC_POINTER {
                    pPointer = pPointer.offset(4 as isize);
                } else {
                    pFormat = pFormat.offset(4 as isize);
                }
                size = size.wrapping_add(core::mem::size_of::<*mut core::ffi::c_void>() as ULONG);
                // C `break` leaves the switch, not the while: fall through to pFormat++
            }
            FC_ALIGNM2 => {
                align_length(core::ptr::addr_of_mut!(size), 2);
            }
            FC_ALIGNM4 => {
                align_length(core::ptr::addr_of_mut!(size), 4);
            }
            FC_ALIGNM8 => {
                align_length(core::ptr::addr_of_mut!(size), 8);
            }
            FC_STRUCTPAD1 | FC_STRUCTPAD2 | FC_STRUCTPAD3 | FC_STRUCTPAD4 | FC_STRUCTPAD5 | FC_STRUCTPAD6 | FC_STRUCTPAD7 => {
                size = size.wrapping_add((*pFormat as i32 - (FC_STRUCTPAD1) as i32 + 1) as ULONG);
            }
            FC_EMBEDDED_COMPLEX => {
                size = size.wrapping_add(*pFormat.offset(1 as isize) as ULONG);
                pFormat = pFormat.offset(2 as isize);
                desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
                size = size.wrapping_add(EmbeddedComplexMemorySize(pStubMsg, desc));
                pFormat = pFormat.offset(2 as isize);
                continue;
            }
            FC_PAD => {
                // C `break` leaves the switch, not the while
            }
            _ => {
                FIXME!("unhandled format 0x%02x\n", *pFormat as i32);
            }
        }
        pFormat = pFormat.offset(1);
    }

    return size;
}
#[no_mangle]
pub unsafe extern "C" fn ComplexStructSize(pStubMsg: PMIDL_STUB_MESSAGE, mut pFormat: PFORMAT_STRING) -> ULONG {
    let mut desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut size: ULONG = 0 as ULONG;

    while *pFormat as ::core::ffi::c_int != FC_END as ::core::ffi::c_int {
        match (*pFormat as ::core::ffi::c_int) as u32 {
            FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
                size = size.wrapping_add(1 as ULONG);
            }
            FC_WCHAR | FC_SHORT | FC_USHORT => {
                size = size.wrapping_add(2 as ULONG);
            }
            FC_LONG | FC_ULONG | FC_ENUM16 | FC_ENUM32 | FC_FLOAT => {
                size = size.wrapping_add(4 as ULONG);
            }
            FC_INT3264 | FC_UINT3264 => {
                size = (size as ::core::ffi::c_ulonglong).wrapping_add(
                    core::mem::size_of::<INT_PTR>() as usize as ::core::ffi::c_ulonglong,
                ) as ULONG;
            }
            FC_HYPER | FC_DOUBLE => {
                size = size.wrapping_add(8 as ULONG);
            }
            FC_RP | FC_UP | FC_OP | FC_FP | FC_POINTER => {
                size = (size as ::core::ffi::c_ulonglong).wrapping_add(
                    core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as ::core::ffi::c_ulonglong,
                ) as ULONG;
                if *pFormat as ::core::ffi::c_int != FC_POINTER as ::core::ffi::c_int {
                    pFormat = pFormat.offset(4 as isize);
                }
            }
            FC_ALIGNM2 => {
                align_length(core::ptr::addr_of_mut!(size), 2 as ::core::ffi::c_uint);
            }
            FC_ALIGNM4 => {
                align_length(core::ptr::addr_of_mut!(size), 4 as ::core::ffi::c_uint);
            }
            FC_ALIGNM8 => {
                align_length(core::ptr::addr_of_mut!(size), 8 as ::core::ffi::c_uint);
            }
            FC_STRUCTPAD1 | FC_STRUCTPAD2 | FC_STRUCTPAD3 | FC_STRUCTPAD4 | FC_STRUCTPAD5 | FC_STRUCTPAD6 | FC_STRUCTPAD7 => {
                size = size.wrapping_add(
                    (*pFormat as ::core::ffi::c_int - FC_STRUCTPAD1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as ULONG,
                );
            }
            FC_EMBEDDED_COMPLEX => {
                size = size.wrapping_add(*pFormat.offset(1 as isize) as ULONG);
                pFormat = pFormat.offset(2 as isize);
                desc = pFormat.offset(*(pFormat as *const SHORT) as isize);
                size = size.wrapping_add(EmbeddedComplexSize(pStubMsg, desc));
                pFormat = pFormat.offset(2 as isize);
                continue;
            }
            FC_PAD => {
                // C `break` leaves the switch, not the while
            }
            _ => {
                FIXME!("unhandled format 0x%02x\n", *pFormat as ::core::ffi::c_int);
            }
        }
        pFormat = pFormat.offset(1);
    }

    return size;
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexStructMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let mut pMemory = pMemory;
    let mut pFormat = pFormat;
    let mut conf_array: PFORMAT_STRING = core::ptr::null_mut();
    let mut pointer_desc: PFORMAT_STRING = core::ptr::null_mut();
    let OldMemory: *mut u8 = (*pStubMsg).Memory;
    let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
    let mut count: ULONG = 0;
    let mut max_count: ULONG = 0;
    let mut offset: ULONG = 0;

    if (*pStubMsg).PointerBufferMark.is_null() {
        let saved_ignore_embedded: i32 = (*pStubMsg).IgnoreEmbeddedPointers;
        /* save buffer length */
        let saved_buffer_length: ULONG = (*pStubMsg).BufferLength;

        /* get the buffer pointer after complex array data, but before
         * pointer data */
        (*pStubMsg).BufferLength = (*pStubMsg)
            .Buffer
            .offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut u8) as i64 as ULONG;
        (*pStubMsg).IgnoreEmbeddedPointers = 1;
        NdrComplexStructBufferSize(pStubMsg, pMemory, pFormat);
        (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerBufferMark =
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize);

        pointer_buffer_mark_set = (TRUE) as BOOL;

        /* restore the original buffer length */
        (*pStubMsg).BufferLength = saved_buffer_length;
    }

    align_pointer_clear(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pFormat.offset(1 as isize) as u32 + 1) as u32,
    );

    pFormat = pFormat.offset(4 as isize);
    if *(pFormat as *const SHORT) != 0 {
        conf_array = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }
    pFormat = pFormat.offset(2 as isize);
    if *(pFormat as *const WORD) != 0 {
        pointer_desc = pFormat.offset(*(pFormat as *const WORD) as isize);
    }
    pFormat = pFormat.offset(2 as isize);

    (*pStubMsg).Memory = pMemory;

    if !conf_array.is_null() {
        let struct_size: ULONG = ComplexStructSize(pStubMsg, pFormat);
        array_compute_and_write_conformance(
            *conf_array.offset(0 as isize),
            pStubMsg,
            pMemory.offset(struct_size as isize),
            conf_array,
        );
        /* these could be changed in ComplexMarshall so save them for later */
        max_count = (*pStubMsg).MaxCount as ULONG;
        count = (*pStubMsg).ActualCount;
        offset = (*pStubMsg).Offset;
    }

    pMemory = ComplexMarshall(pStubMsg, pMemory, pFormat, pointer_desc);

    if !conf_array.is_null() {
        (*pStubMsg).MaxCount = max_count as ULONG_PTR;
        (*pStubMsg).ActualCount = count;
        (*pStubMsg).Offset = offset;
        array_write_variance_and_marshall(
            *conf_array.offset(0 as isize),
            pStubMsg,
            pMemory,
            conf_array,
            TRUE as u8, /* fHasPointers */
        );
    }

    (*pStubMsg).Memory = OldMemory;

    if pointer_buffer_mark_set != 0 {
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
    }

    STD_OVERFLOW_CHECK!(pStubMsg);

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexStructUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let mut size: u32 = *(pFormat.add(2) as *const WORD) as u32;
    let mut conf_array: PFORMAT_STRING = core::ptr::null_mut();
    let mut pointer_desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut pMemory: *mut u8;
    let mut pointer_buffer_mark_set: BOOL = FALSE as BOOL;
    let mut count: ULONG = 0 as ULONG;
    let mut max_count: ULONG = 0 as ULONG;
    let mut offset: ULONG = 0 as ULONG;
    let mut array_size: ULONG = 0 as ULONG;

    if !(*pStubMsg).PointerBufferMark.is_null() {
        // nothing: the mark is already set
    } else {
        let mut saved_ignore_embedded: i32 = (*pStubMsg).IgnoreEmbeddedPointers;
        /* save buffer pointer */
        let mut saved_buffer: *mut u8 = (*pStubMsg).Buffer;

        /* get the buffer pointer after complex array data, but before
         * pointer data */
        (*pStubMsg).IgnoreEmbeddedPointers = 1 as i32;
        NdrComplexStructMemorySize(pStubMsg, pFormat);
        (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;

        pointer_buffer_mark_set = TRUE as BOOL;

        /* restore the original buffer */
        (*pStubMsg).Buffer = saved_buffer;
    }

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pFormat.add(1) as u32 + 1 as u32) as u32,
    );

    pFormat = pFormat.add(4);
    if *(pFormat as *const SHORT) != 0 {
        conf_array = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }
    pFormat = pFormat.add(2);
    if *(pFormat as *const WORD) != 0 {
        pointer_desc = pFormat.offset(*(pFormat as *const WORD) as isize);
    }
    pFormat = pFormat.add(2);

    if !conf_array.is_null() {
        array_size = array_read_conformance(*conf_array.add(0), pStubMsg, conf_array) as ULONG;
        size = size.wrapping_add(array_size);

        /* these could be changed in ComplexMarshall so save them for later */
        max_count = (*pStubMsg).MaxCount as ULONG;
        count = (*pStubMsg).ActualCount;
        offset = (*pStubMsg).Offset;
    }

    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = TRUE as u8;
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocateZero(pStubMsg, size as SIZE_T) as *mut u8;
    }

    pMemory = ComplexUnmarshall(pStubMsg, *ppMemory, pFormat, pointer_desc, fMustAlloc);

    if !conf_array.is_null() {
        (*pStubMsg).MaxCount = max_count as ULONG_PTR;
        (*pStubMsg).ActualCount = count;
        (*pStubMsg).Offset = offset;
        if fMustAlloc != 0 {
            memset(
                pMemory as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                array_size as usize,
            );
        }
        array_read_variance_and_unmarshall(
            *conf_array.add(0),
            pStubMsg,
            core::ptr::addr_of_mut!(pMemory),
            conf_array,
            FALSE as u8,
            FALSE as u8, /* fUseBufferMemoryServer */
            TRUE as u8, /* fUnmarshall */
        );
    }

    if pointer_buffer_mark_set != 0 {
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexStructBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut conf_array: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut pointer_desc: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let OldMemory: *mut ::core::ffi::c_uchar = (*pStubMsg).Memory;
    let mut pointer_length_set: ::core::ffi::c_int = 0;
    let mut count: ULONG = 0;
    let mut max_count: ULONG = 0;
    let mut offset: ULONG = 0;

    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
        (*pFormat.offset(1 as isize) as ::core::ffi::c_int
            + 1) as ::core::ffi::c_uint,
    );

    if (*pStubMsg).IgnoreEmbeddedPointers == 0 && (*pStubMsg).PointerLength == 0 {
        let saved_ignore_embedded: ::core::ffi::c_int = (*pStubMsg).IgnoreEmbeddedPointers;
        let saved_buffer_length: ULONG = (*pStubMsg).BufferLength;

        /* get the buffer length after complex struct data, but before
         * pointer data */
        (*pStubMsg).IgnoreEmbeddedPointers = 1;
        NdrComplexStructBufferSize(pStubMsg, pMemory, pFormat);
        (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
        pointer_length_set = 1;

        /* restore the original buffer length */
        (*pStubMsg).BufferLength = saved_buffer_length;
    }

    pFormat = pFormat.offset(4 as isize);
    if *(pFormat as *const SHORT) != 0 {
        conf_array = pFormat.offset(
            *(pFormat as *const SHORT) as ::core::ffi::c_int as isize,
        );
    }
    pFormat = pFormat.offset(2 as isize);
    if *(pFormat as *const WORD) != 0 {
        pointer_desc = pFormat.offset(
            *(pFormat as *const WORD) as ::core::ffi::c_int as isize,
        );
    }
    pFormat = pFormat.offset(2 as isize);

    (*pStubMsg).Memory = pMemory;

    if !conf_array.is_null() {
        let struct_size: ULONG = ComplexStructSize(pStubMsg, pFormat);
        array_compute_and_size_conformance(
            *conf_array.offset(0 as isize),
            pStubMsg,
            pMemory.offset(struct_size as isize),
            conf_array,
        );

        /* these could be changed in ComplexMarshall so save them for later */
        max_count = (*pStubMsg).MaxCount as ULONG;
        count = (*pStubMsg).ActualCount;
        offset = (*pStubMsg).Offset;
    }

    pMemory = ComplexBufferSize(pStubMsg, pMemory, pFormat, pointer_desc);

    if !conf_array.is_null() {
        (*pStubMsg).MaxCount = max_count as ULONG_PTR;
        (*pStubMsg).ActualCount = count;
        (*pStubMsg).Offset = offset;
        array_buffer_size(
            *conf_array.offset(0 as isize),
            pStubMsg,
            pMemory,
            conf_array,
            TRUE as ::core::ffi::c_uchar, /* fHasPointers */
        );
    }

    (*pStubMsg).Memory = OldMemory;

    if pointer_length_set != 0 {
        (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
        (*pStubMsg).PointerLength = 0;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexStructMemorySize(mut pStubMsg: PMIDL_STUB_MESSAGE, mut pFormat: PFORMAT_STRING) -> ULONG {
    let mut size: core::ffi::c_uint = *(pFormat.add(2) as *const WORD) as core::ffi::c_uint;
    let mut conf_array: PFORMAT_STRING = core::ptr::null_mut();
    let mut pointer_desc: PFORMAT_STRING = core::ptr::null_mut();
    let mut count: ULONG = 0;
    let mut max_count: ULONG = 0;
    let mut offset: ULONG = 0;

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), (*pFormat.add(1) as core::ffi::c_uint) + 1);

    pFormat = pFormat.add(4);
    if *(pFormat as *const SHORT) != 0 {
        conf_array = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }
    pFormat = pFormat.add(2);
    if *(pFormat as *const WORD) != 0 {
        pointer_desc = pFormat.offset(*(pFormat as *const WORD) as isize);
    }
    pFormat = pFormat.add(2);

    if !conf_array.is_null() {
        array_read_conformance(*conf_array.add(0), pStubMsg, conf_array);

        /* these could be changed in ComplexStructMemorySize so save them for
         * later */
        max_count = (*pStubMsg).MaxCount as ULONG;
        count = (*pStubMsg).ActualCount;
        offset = (*pStubMsg).Offset;
    }

    ComplexStructMemorySize(pStubMsg, pFormat, pointer_desc);

    if !conf_array.is_null() {
        (*pStubMsg).MaxCount = max_count as ULONG_PTR;
        (*pStubMsg).ActualCount = count;
        (*pStubMsg).Offset = offset;
        array_memory_size(*conf_array.add(0), pStubMsg, conf_array,
                          (TRUE as u8) /* fHasPointers */);
    }

    return size as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexStructFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut conf_array: PFORMAT_STRING = core::ptr::null();
    let mut pointer_desc: PFORMAT_STRING = core::ptr::null();
    let mut OldMemory: *mut u8 = (*pStubMsg).Memory;

    pFormat = pFormat.offset(4 as isize);
    if *(pFormat as *const SHORT) != 0 {
        conf_array = pFormat.offset(*(pFormat as *const SHORT) as isize);
    }
    pFormat = pFormat.offset(2 as isize);
    if *(pFormat as *const WORD) != 0 {
        pointer_desc = pFormat.offset(*(pFormat as *const WORD) as isize);
    }
    pFormat = pFormat.offset(2 as isize);

    (*pStubMsg).Memory = pMemory;

    pMemory = ComplexFree(pStubMsg, pMemory, pFormat, pointer_desc);

    if !conf_array.is_null() {
        array_free(
            *conf_array.offset(0 as isize),
            pStubMsg,
            pMemory,
            conf_array,
            TRUE as u8, /* fHasPointers */
        );
    }

    (*pStubMsg).Memory = OldMemory;
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantArrayMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    if (*pFormat.add(0)) as u32 != FC_CARRAY {
        ERR!("invalid format = 0x%x\n", *pFormat.add(0) as core::ffi::c_uint);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    array_compute_and_write_conformance((FC_CARRAY) as u8, pStubMsg, pMemory, pFormat);
    array_write_variance_and_marshall(
        (FC_CARRAY) as u8,
        pStubMsg,
        pMemory,
        pFormat,
        (TRUE as u8) /* fHasPointers */,
    );

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantArrayUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    if *pFormat.offset(0 as isize) != FC_CARRAY as u8 {
        ERR!("invalid format = 0x%x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    array_read_conformance(FC_CARRAY as u8, pStubMsg, pFormat);
    array_read_variance_and_unmarshall(
        FC_CARRAY as u8,
        pStubMsg,
        ppMemory,
        pFormat,
        fMustAlloc,
        TRUE as u8, /* fUseBufferMemoryServer */
        TRUE as u8, /* fUnmarshall */
    );

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantArrayBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    if (*pFormat.offset(0 as isize)) as u32 != FC_CARRAY {
        ERR!("invalid format = 0x%x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    array_compute_and_size_conformance(FC_CARRAY as u8, pStubMsg, pMemory, pFormat);
    array_buffer_size(
        FC_CARRAY as u8,
        pStubMsg,
        pMemory,
        pFormat,
        TRUE as u8, /* fHasPointers */
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantArrayMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    if (*pFormat.offset(0 as isize)) as u32 != FC_CARRAY {
        ERR!("invalid format = 0x%x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    array_read_conformance((FC_CARRAY) as u8, pStubMsg, pFormat);
    array_memory_size((FC_CARRAY) as u8, pStubMsg, pFormat, (TRUE as u8));

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantArrayFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    if *pFormat.offset(0 as isize) != FC_CARRAY as u8 {
        ERR!("invalid format = 0x%x\n", *pFormat.offset(0 as isize) as i32);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    array_free(
        FC_CARRAY as u8,
        pStubMsg,
        pMemory,
        pFormat,
        TRUE as u8, /* fHasPointers */
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingArrayMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    if (*pFormat.offset(0 as isize)) as u32 != FC_CVARRAY {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    array_compute_and_write_conformance((FC_CVARRAY) as u8, pStubMsg, pMemory, pFormat);
    array_write_variance_and_marshall((FC_CVARRAY) as u8, pStubMsg, pMemory, pFormat, TRUE as u8);

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingArrayUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    if *pFormat.offset(0 as isize) != FC_CVARRAY as u8 {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }

    array_read_conformance(FC_CVARRAY as u8, pStubMsg, pFormat);
    array_read_variance_and_unmarshall(
        FC_CVARRAY as u8,
        pStubMsg,
        ppMemory,
        pFormat,
        fMustAlloc,
        TRUE as u8,
        TRUE as u8,
    );

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingArrayFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) {
    if *pFormat.offset(0 as isize) != FC_CVARRAY as ::core::ffi::c_uchar {
        ERR!(
            "invalid format type %x\n",
            *pFormat.offset(0 as isize) as ::core::ffi::c_int
        );
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    array_free(
        FC_CVARRAY as ::core::ffi::c_uchar,
        pStubMsg,
        pMemory,
        pFormat,
        TRUE as ::core::ffi::c_uchar,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingArrayBufferSize(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, pFormat: PFORMAT_STRING) {
    TRACE!("(%p, %p, %p)\n", pStubMsg, pMemory, pFormat);
    if *pFormat.offset(0 as isize) != FC_CVARRAY as u8 {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    array_compute_and_size_conformance(FC_CVARRAY as u8, pStubMsg, pMemory, pFormat);
    array_buffer_size(FC_CVARRAY as u8, pStubMsg, pMemory, pFormat, TRUE as u8);
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingArrayMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    if *pFormat.offset(0 as isize) != FC_CVARRAY as u8
    {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return (*pStubMsg).MemorySize;
    }

    array_read_conformance(FC_CVARRAY as u8, pStubMsg, pFormat);
    array_memory_size(
        FC_CVARRAY as u8,
        pStubMsg,
        pFormat,
        TRUE as u8, /* fHasPointers */
    );

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexArrayMarshall(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut u8, pFormat: PFORMAT_STRING) -> *mut u8 {
    let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;

    if *pFormat.offset(0 as isize) != FC_BOGUS_ARRAY as u8
    {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    if (*pStubMsg).PointerBufferMark.is_null()
    {
        /* save buffer fields that may be changed by buffer sizer functions
         * and that may be needed later on */
        let mut saved_ignore_embedded: i32 = (*pStubMsg).IgnoreEmbeddedPointers;
        let mut saved_buffer_length: ULONG = (*pStubMsg).BufferLength;
        let mut saved_max_count: ULONG_PTR = (*pStubMsg).MaxCount;
        let mut saved_offset: ULONG = (*pStubMsg).Offset;
        let mut saved_actual_count: ULONG = (*pStubMsg).ActualCount;

        /* get the buffer pointer after complex array data, but before
         * pointer data */
        (*pStubMsg).BufferLength = (*pStubMsg).Buffer.offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut u8) as ULONG;
        (*pStubMsg).IgnoreEmbeddedPointers = 1;
        NdrComplexArrayBufferSize(pStubMsg, pMemory, pFormat);
        (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerBufferMark = ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize);

        pointer_buffer_mark_set = (TRUE) as BOOL;

        /* restore fields */
        (*pStubMsg).ActualCount = saved_actual_count;
        (*pStubMsg).Offset = saved_offset;
        (*pStubMsg).MaxCount = saved_max_count;
        (*pStubMsg).BufferLength = saved_buffer_length;
    }

    array_compute_and_write_conformance(FC_BOGUS_ARRAY as u8, pStubMsg, pMemory, pFormat);
    array_write_variance_and_marshall(FC_BOGUS_ARRAY as u8, pStubMsg, pMemory, pFormat, TRUE as u8 /* fHasPointers */);

    STD_OVERFLOW_CHECK!(pStubMsg);

    if pointer_buffer_mark_set != 0
    {
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexArrayUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();
    let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
    let mut saved_ignore_embedded: i32 = 0;

    if *pFormat.offset(0 as isize) as i32 != FC_BOGUS_ARRAY as i32 {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    saved_ignore_embedded = (*pStubMsg).IgnoreEmbeddedPointers;
    /* save buffer pointer */
    saved_buffer = (*pStubMsg).Buffer;
    /* get the buffer pointer after complex array data, but before
     * pointer data */
    (*pStubMsg).IgnoreEmbeddedPointers = 1;
    (*pStubMsg).MemorySize = 0;
    NdrComplexArrayMemorySize(pStubMsg, pFormat);
    (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

    if (*pStubMsg).PointerBufferMark.is_null() {
        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        pointer_buffer_mark_set = (TRUE) as BOOL;
    }
    /* restore the original buffer */
    (*pStubMsg).Buffer = saved_buffer;

    array_read_conformance((FC_BOGUS_ARRAY) as u8, pStubMsg, pFormat);
    array_read_variance_and_unmarshall(
        (FC_BOGUS_ARRAY) as u8,
        pStubMsg,
        ppMemory,
        pFormat,
        fMustAlloc,
        (TRUE as u8), /* fUseBufferMemoryServer */
        (TRUE as u8), /* fUnmarshall */
    );

    if pointer_buffer_mark_set != 0 {
        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
        (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexArrayBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    let mut pointer_length_set: i32 = 0;

    if (*pFormat.offset(0 as isize)) as u32 != FC_BOGUS_ARRAY {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    if (*pStubMsg).IgnoreEmbeddedPointers == 0 && (*pStubMsg).PointerLength == 0 {
        /* save buffer fields that may be changed by buffer sizer functions
         * and that may be needed later on */
        let saved_ignore_embedded: i32 = (*pStubMsg).IgnoreEmbeddedPointers;
        let saved_buffer_length: ULONG = (*pStubMsg).BufferLength;
        let saved_max_count: ULONG_PTR = (*pStubMsg).MaxCount;
        let saved_offset: ULONG = (*pStubMsg).Offset;
        let saved_actual_count: ULONG = (*pStubMsg).ActualCount;

        /* get the buffer pointer after complex array data, but before
         * pointer data */
        (*pStubMsg).IgnoreEmbeddedPointers = 1;
        NdrComplexArrayBufferSize(pStubMsg, pMemory, pFormat);
        (*pStubMsg).IgnoreEmbeddedPointers = saved_ignore_embedded;

        /* save it for use by embedded pointer code later */
        (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
        pointer_length_set = 1;

        /* restore fields */
        (*pStubMsg).ActualCount = saved_actual_count;
        (*pStubMsg).Offset = saved_offset;
        (*pStubMsg).MaxCount = saved_max_count;
        (*pStubMsg).BufferLength = saved_buffer_length;
    }

    array_compute_and_size_conformance((FC_BOGUS_ARRAY) as u8, pStubMsg, pMemory, pFormat);
    array_buffer_size((FC_BOGUS_ARRAY) as u8, pStubMsg, pMemory, pFormat, (TRUE as u8) /* fHasPointers */);

    if pointer_length_set != 0 {
        (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
        (*pStubMsg).PointerLength = 0;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexArrayMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    if *pFormat.offset(0 as isize) != FC_BOGUS_ARRAY as u8 {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as u32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return 0;
    }

    array_read_conformance(FC_BOGUS_ARRAY as u8, pStubMsg, pFormat);
    array_memory_size(FC_BOGUS_ARRAY as u8, pStubMsg, pFormat, TRUE as u8 /* fHasPointers */);
    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrComplexArrayFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut i: ULONG;
    let mut count: ULONG;
    let mut def: ULONG;

    if (*pFormat.offset(0 as isize)) as u32 != FC_BOGUS_ARRAY {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    def = *(pFormat.offset(2 as isize) as *const WORD) as ULONG;
    pFormat = pFormat.offset(4 as isize);

    pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, def);

    pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, (*pStubMsg).MaxCount as ULONG);

    count = (*pStubMsg).ActualCount;
    i = 0 as ULONG;
    while i < count {
        pMemory = ComplexFree(
            pStubMsg,
            pMemory,
            pFormat,
            core::ptr::null(),
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn UserMarshalCB(pStubMsg: PMIDL_STUB_MESSAGE, cbtype: USER_MARSHAL_CB_TYPE, pFormat: PFORMAT_STRING, umcb: *mut USER_MARSHAL_CB) {
    (*umcb).Flags = MAKELONG!((*pStubMsg).dwDestContext, (*(*pStubMsg).RpcMsg).DataRepresentation) as ULONG;
    (*umcb).pStubMsg = pStubMsg;
    (*umcb).pReserve = core::ptr::null_mut();
    (*umcb).Signature = USER_MARSHAL_CB_SIGNATURE as ULONG;
    (*umcb).CBType = cbtype;
    (*umcb).pFormat = pFormat;
    (*umcb).pTypeFormat = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrUserMarshalMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let flags: u32 = *pFormat.offset(1 as isize) as u32;
    let index: u32 = *(pFormat.offset(2 as isize) as *const WORD) as u32;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();
    let mut umcb: USER_MARSHAL_CB = core::mem::zeroed();

    TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    TRACE!("index=%d\n", index);

    UserMarshalCB(pStubMsg, USER_MARSHAL_CB_MARSHALL, pFormat, core::ptr::addr_of_mut!(umcb));

    if flags & USER_MARSHAL_POINTER != 0 {
        align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
        NDR_LOCAL_UINT32_WRITE((*pStubMsg).Buffer, USER_MARSHAL_PTR_PREFIX);
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(4 as isize);
        if !(*pStubMsg).PointerBufferMark.is_null() {
            saved_buffer = (*pStubMsg).Buffer;
            (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
            (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
        }
        align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 8);
    } else {
        align_pointer_clear(
            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
            (flags & 0xf).wrapping_add(1),
        );
    }

    (*pStubMsg).Buffer = ((*(*(*pStubMsg).StubDesc).aUserMarshalQuadruple.offset(index as isize))
        .pfnMarshall
        .unwrap_unchecked())(
        core::ptr::addr_of_mut!(umcb.Flags),
        (*pStubMsg).Buffer,
        pMemory as *mut core::ffi::c_void,
    );

    if !saved_buffer.is_null() {
        STD_OVERFLOW_CHECK!(pStubMsg);
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = saved_buffer;
    }

    STD_OVERFLOW_CHECK!(pStubMsg);

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrUserMarshalUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let flags: u32 = *pFormat.add(1 as usize) as u32;
    let index: u32 = *(pFormat.add(2 as usize) as *const WORD) as u32;
    let memsize: DWORD = *(pFormat.add(4 as usize) as *const WORD) as DWORD;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();
    let mut umcb: USER_MARSHAL_CB = core::mem::zeroed();

    TRACE!("(%p,%p,%p,%d)\n", pStubMsg, ppMemory, pFormat, fMustAlloc as i32);
    TRACE!("index=%d\n", index);

    UserMarshalCB(pStubMsg, USER_MARSHAL_CB_UNMARSHALL, pFormat, core::ptr::addr_of_mut!(umcb));

    if (flags & USER_MARSHAL_POINTER as u32) != 0 {
        align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4 as u32);
        /* skip pointer prefix */
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(4 as usize);
        if !(*pStubMsg).PointerBufferMark.is_null() {
            saved_buffer = (*pStubMsg).Buffer;
            (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
            (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
        }
        align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 8 as u32);
    } else {
        align_pointer(
            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
            (flags & 0xf as u32).wrapping_add(1 as u32),
        );
    }

    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = TRUE as u8;
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocate(pStubMsg, (memsize) as SIZE_T) as *mut u8;
        memset(*ppMemory as *mut core::ffi::c_void, 0 as i32, memsize as usize);
    }

    (*pStubMsg).Buffer = (*(*(*pStubMsg).StubDesc)
        .aUserMarshalQuadruple
        .add(index as usize))
    .pfnUnmarshall
    .unwrap_unchecked()(
        core::ptr::addr_of_mut!(umcb.Flags),
        (*pStubMsg).Buffer,
        *ppMemory as *mut core::ffi::c_void,
    );

    if !saved_buffer.is_null() {
        TRACE!(
            "buffer=%Id/%ld\n",
            (*pStubMsg).Buffer.offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut u8) as isize,
            (*pStubMsg).BufferLength
        );
        if (*pStubMsg).Buffer > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize) {
            ERR!(
                "buffer overflow %Id bytes\n",
                (*pStubMsg).Buffer.offset_from(
                    ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
                ) as isize
            );
        }
        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).Buffer = saved_buffer;
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrUserMarshalBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) {
    let mut flags: u32 = *pFormat.offset(1 as isize) as u32;
    let mut index: u32 =
        *(pFormat.offset(2 as isize) as *const WORD) as u32;
    let mut bufsize: DWORD =
        *(pFormat.offset(6 as isize) as *const WORD) as DWORD;
    let mut umcb: USER_MARSHAL_CB = core::mem::zeroed();
    let mut saved_buffer_length: ULONG = 0 as ULONG;

    UserMarshalCB(
        pStubMsg,
        USER_MARSHAL_CB_BUFFER_SIZE,
        pFormat,
        core::ptr::addr_of_mut!(umcb),
    );

    if (flags & USER_MARSHAL_POINTER) != 0 {
        align_length(
            core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
            4,
        );
        /* skip pointer prefix */
        safe_buffer_length_increment(pStubMsg, 4);
        if (*pStubMsg).IgnoreEmbeddedPointers != 0 {
            return;
        }
        if (*pStubMsg).PointerLength != 0 {
            saved_buffer_length = (*pStubMsg).BufferLength;
            (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
            (*pStubMsg).PointerLength = 0 as ULONG;
        }
        align_length(
            core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
            8,
        );
    } else {
        align_length(
            core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
            (flags & 0xf) + 1,
        );
    }

    if bufsize != 0 {
        safe_buffer_length_increment(pStubMsg, bufsize);
    } else {
        (*pStubMsg).BufferLength = (*(*(*pStubMsg).StubDesc)
            .aUserMarshalQuadruple
            .offset(index as isize))
        .pfnBufferSize
        .unwrap_unchecked()(
            core::ptr::addr_of_mut!(umcb.Flags),
            (*pStubMsg).BufferLength,
            pMemory as *mut ::core::ffi::c_void,
        );
    }

    if saved_buffer_length != 0 {
        (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
        (*pStubMsg).BufferLength = saved_buffer_length;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrUserMarshalMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut flags: u32 = *pFormat.offset(1 as isize) as u32;
    let mut index: u32 = *(pFormat.offset(2 as isize) as *const WORD) as u32;
    let mut memsize: DWORD = *(pFormat.offset(4 as isize) as *const WORD) as DWORD;
    let mut bufsize: DWORD = *(pFormat.offset(6 as isize) as *const WORD) as DWORD;

    TRACE!("(%p,%p)\n", pStubMsg, pFormat);
    TRACE!("index=%d\n", index);

    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(memsize) as ULONG;

    if (flags & (USER_MARSHAL_POINTER as u32)) != 0 {
        align_pointer(
            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
            4 as u32,
        );
        /* skip pointer prefix */
        (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(4 as isize);
        if (*pStubMsg).IgnoreEmbeddedPointers != 0 {
            return (*pStubMsg).MemorySize;
        }
        align_pointer(
            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
            8 as u32,
        );
    } else {
        align_pointer(
            core::ptr::addr_of_mut!((*pStubMsg).Buffer),
            (flags & (0xf as u32)).wrapping_add(1 as u32),
        );
    }

    if bufsize == 0 {
        FIXME!("not implemented for varying buffer size\n");
    }

    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(bufsize as isize);

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrUserMarshalFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    /*  unsigned flags = pFormat[1]; */
    let index: u32 = *(pFormat.add(2) as *const WORD) as u32;
    let mut umcb: USER_MARSHAL_CB = core::mem::zeroed();

    UserMarshalCB(
        pStubMsg,
        USER_MARSHAL_CB_FREE,
        pFormat,
        core::ptr::addr_of_mut!(umcb),
    );

    (*(*(*pStubMsg).StubDesc).aUserMarshalQuadruple.add(index as usize))
        .pfnFree
        .unwrap_unchecked()(
        core::ptr::addr_of_mut!(umcb.Flags),
        pMemory as *mut ::core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrGetUserMarshalInfo(
    flags: *mut ULONG,
    level: ULONG,
    umi: *mut NDR_USER_MARSHAL_INFO,
) -> RPC_STATUS {
    let umcb: *mut USER_MARSHAL_CB = CONTAINING_RECORD!(flags, USER_MARSHAL_CB, Flags);

    if level != 1 {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    memset(
        core::ptr::addr_of_mut!((*umi).__bindgen_anon_1.Level1) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<NDR_USER_MARSHAL_INFO_LEVEL1>(),
    );
    (*umi).InformationLevel = level;

    if (*umcb).Signature != USER_MARSHAL_CB_SIGNATURE {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    (*umi).__bindgen_anon_1.Level1.pfnAllocate = (*(*umcb).pStubMsg).pfnAllocate;
    (*umi).__bindgen_anon_1.Level1.pfnFree = (*(*umcb).pStubMsg).pfnFree;
    (*umi).__bindgen_anon_1.Level1.pRpcChannelBuffer = (*(*umcb).pStubMsg).pRpcChannelBuffer;

    match (*umcb).CBType {
        USER_MARSHAL_CB_MARSHALL | USER_MARSHAL_CB_UNMARSHALL => {
            let msg: *mut RPC_MESSAGE = (*(*umcb).pStubMsg).RpcMsg;
            let buffer_start: *mut u8 = (*msg).Buffer as *mut u8;
            let buffer_end: *mut u8 = ((*msg).Buffer as *mut u8).add((*msg).BufferLength as usize);

            if (*(*umcb).pStubMsg).Buffer < buffer_start as *mut _
                || (*(*umcb).pStubMsg).Buffer > buffer_end as *mut _
            {
                return (RPC_X_INVALID_BUFFER) as RPC_STATUS;
            }

            (*umi).__bindgen_anon_1.Level1.Buffer = ((*(*umcb).pStubMsg).Buffer).cast();
            (*umi).__bindgen_anon_1.Level1.BufferSize =
                buffer_end.offset_from((*(*umcb).pStubMsg).Buffer as *mut u8) as ULONG;
        }
        USER_MARSHAL_CB_BUFFER_SIZE | USER_MARSHAL_CB_FREE => {}
        _ => {
            WARN!("unrecognised CBType %d\n", (*umcb).CBType);
        }
    }

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn NdrClearOutParameters(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
    ArgAddr: *mut core::ffi::c_void,
) {
    // FIXME("(%p,%p,%p): stub\n", pStubMsg, pFormat, ArgAddr);
}

#[no_mangle]
pub unsafe extern "system" fn NdrConvert(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("(pStubMsg == ^%p, pFormat == ^%p): stub.\n", pStubMsg, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrConvert2(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
    NumberParams: LONG,
) {
    // FIXME("(pStubMsg == ^%p, pFormat == ^%p, NumberParams == %ld): stub.\n", pStubMsg, pFormat, NumberParams);
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStructMarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let pCStructFormat: *const NDR_CSTRUCT_FORMAT = pFormat as *const NDR_CSTRUCT_FORMAT;
    let mut pCArrayFormat: PFORMAT_STRING;
    let mut esize: ULONG;
    let mut bufsize: ULONG;

    pFormat = pFormat.add(core::mem::size_of::<NDR_CSTRUCT_FORMAT>());
    if (((*pCStructFormat).type_) as u32 != FC_CPSTRUCT) && (((*pCStructFormat).type_) as u32 != FC_CSTRUCT)
    {
        ERR!("invalid format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    pCArrayFormat = ((&raw const (*pCStructFormat).offset_to_array_description) as *const u8)
        .offset((*pCStructFormat).offset_to_array_description as isize) as PFORMAT_STRING;
    if (*pCArrayFormat) as u32 != FC_CARRAY {
        ERR!("invalid array format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }
    esize = *(pCArrayFormat.add(2) as *const WORD) as ULONG;

    ComputeConformance(
        pStubMsg,
        pMemory.offset((*pCStructFormat).memory_size as isize),
        pCArrayFormat.add(4),
        0,
    );

    WriteConformance(pStubMsg);

    align_pointer_clear(
        &raw mut (*pStubMsg).Buffer,
        ((*pCStructFormat).alignment as u32) + 1,
    );

    bufsize = safe_multiply(esize, (*pStubMsg).MaxCount as ULONG);
    if ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize) < (*pCStructFormat).memory_size as ULONG
    {
        ERR!(
            "integer overflow of memory_size %u with bufsize %lu\n",
            (*pCStructFormat).memory_size as u32,
            bufsize
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }
    /* copy constant sized part of struct */
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    copy_to_buffer(
        pStubMsg,
        pMemory as *const core::ffi::c_void,
        ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize),
    );

    if ((*pCStructFormat).type_) as u32 == FC_CPSTRUCT {
        EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat);
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStructUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    let pCStructFormat: *const NDR_CSTRUCT_FORMAT = pFormat as *const NDR_CSTRUCT_FORMAT;
    let mut pCArrayFormat: PFORMAT_STRING = core::ptr::null_mut();
    let mut esize: ULONG = 0;
    let mut bufsize: ULONG = 0;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();

    TRACE!("(%p, %p, %p, %d)\n", pStubMsg, ppMemory, pFormat, fMustAlloc as i32);

    pFormat = pFormat.offset(core::mem::size_of::<NDR_CSTRUCT_FORMAT>() as isize);
    if ((*pCStructFormat).type_ as i32 != FC_CPSTRUCT as i32)
        && ((*pCStructFormat).type_ as i32 != FC_CSTRUCT as i32)
    {
        ERR!("invalid format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }
    pCArrayFormat = (core::ptr::addr_of!((*pCStructFormat).offset_to_array_description)
        as *const u8)
        .offset((*pCStructFormat).offset_to_array_description as isize)
        as PFORMAT_STRING;
    if *pCArrayFormat as i32 != FC_CARRAY as i32 {
        ERR!("invalid array format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }
    esize = *(pCArrayFormat.offset(2 as isize) as *const WORD)
        as ULONG;

    pCArrayFormat = ReadConformance(
        pStubMsg,
        pCArrayFormat.offset(4 as isize),
    );

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pCStructFormat).alignment as u32 + 1 as u32,
    );

    TRACE!("memory_size = %d\n", (*pCStructFormat).memory_size as i32);

    bufsize = safe_multiply(esize, (*pStubMsg).MaxCount as ULONG);
    if ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize)
        < (*pCStructFormat).memory_size as ULONG
    {
        ERR!(
            "integer overflow of memory_size %u with bufsize %lu\n",
            (*pCStructFormat).memory_size as u32,
            bufsize
        );
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    if fMustAlloc != 0 {
        let size: SIZE_T =
            ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize) as SIZE_T;
        *ppMemory = NdrAllocateZero(pStubMsg, size) as *mut u8;
    } else if (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
        *ppMemory = (*pStubMsg).Buffer;
    }

    saved_buffer = {
        (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
        (*pStubMsg).BufferMark
    };
    safe_buffer_increment(
        pStubMsg,
        ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize),
    );
    if (*pCStructFormat).type_ as i32 == FC_CPSTRUCT as i32 {
        EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc);
    }

    TRACE!("copying %p to %p\n", saved_buffer, *ppMemory);

    if *ppMemory != saved_buffer {
        memcpy(
            *ppMemory as *mut core::ffi::c_void,
            saved_buffer as *const core::ffi::c_void,
            ((*pCStructFormat).memory_size as ULONG).wrapping_add(bufsize) as usize,
        );
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStructBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let pCStructFormat: *const NDR_CSTRUCT_FORMAT = pFormat as *const NDR_CSTRUCT_FORMAT;
    let mut pCArrayFormat: PFORMAT_STRING = core::ptr::null_mut();
    let mut esize: ULONG = 0;

    pFormat = pFormat.add(core::mem::size_of::<NDR_CSTRUCT_FORMAT>());
    if ((*pCStructFormat).type_) as u32 != FC_CPSTRUCT && ((*pCStructFormat).type_) as u32 != FC_CSTRUCT
    {
        ERR!("invalid format type %x\n", (*pCStructFormat).type_ as u32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }
    pCArrayFormat = (core::ptr::addr_of!((*pCStructFormat).offset_to_array_description) as *const u8)
        .offset((*pCStructFormat).offset_to_array_description as isize) as PFORMAT_STRING;
    if (*pCArrayFormat) as u32 != FC_CARRAY {
        ERR!("invalid array format type %x\n", (*pCStructFormat).type_ as u32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }
    esize = *(pCArrayFormat.add(2) as *const WORD) as ULONG;

    pCArrayFormat = ComputeConformance(
        pStubMsg,
        pMemory.offset((*pCStructFormat).memory_size as isize),
        pCArrayFormat.add(4),
        0,
    );
    SizeConformance(pStubMsg);

    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
        (*pCStructFormat).alignment as u32 + 1,
    );

    safe_buffer_length_increment(pStubMsg, (*pCStructFormat).memory_size as ULONG);
    safe_buffer_length_increment(
        pStubMsg,
        safe_multiply((*pStubMsg).MaxCount as ULONG, esize),
    );

    if ((*pCStructFormat).type_) as u32 == FC_CPSTRUCT {
        EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStructMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    // FIXME("stub\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantStructFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let pCStructFormat = pFormat as *const NDR_CSTRUCT_FORMAT;
    let mut pCArrayFormat: PFORMAT_STRING;

    TRACE!("(%p, %p, %p)\n", pStubMsg, pMemory, pFormat);

    pFormat = pFormat.offset(core::mem::size_of::<NDR_CSTRUCT_FORMAT>() as isize);
    if (((*pCStructFormat).type_ as i32) as u32 != FC_CPSTRUCT)
        && (((*pCStructFormat).type_ as i32) as u32 != FC_CSTRUCT)
    {
        ERR!("invalid format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    pCArrayFormat = (core::ptr::addr_of!((*pCStructFormat).offset_to_array_description)
        as *const u8)
        .offset((*pCStructFormat).offset_to_array_description as isize)
        as PFORMAT_STRING;
    if ((*pCArrayFormat as i32)) as u32 != FC_CARRAY {
        ERR!("invalid array format type %x\n", (*pCStructFormat).type_ as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    ComputeConformance(
        pStubMsg,
        pMemory.offset((*pCStructFormat).memory_size as isize),
        pCArrayFormat.offset(4 as isize),
        0 as ULONG,
    );

    TRACE!("memory_size = %d\n", (*pCStructFormat).memory_size as i32);

    /* copy constant sized part of struct */
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;

    if ((*pCStructFormat).type_ as i32) as u32 == FC_CPSTRUCT {
        EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingStructMarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let pCVStructFormat: *const NDR_CVSTRUCT_FORMAT = pFormat as *const NDR_CVSTRUCT_FORMAT;
    let mut pCVArrayFormat: PFORMAT_STRING = core::ptr::null_mut();

    TRACE!("(%p, %p, %p)\n", pStubMsg, pMemory, pFormat);

    pFormat = pFormat.offset(core::mem::size_of::<NDR_CVSTRUCT_FORMAT>() as isize);
    if (*pCVStructFormat).type_ as i32 != FC_CVSTRUCT as i32 {
        ERR!("invalid format type %x\n", (*pCVStructFormat).type_ as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    pCVArrayFormat = (core::ptr::addr_of!((*pCVStructFormat).offset_to_array_description)
        as *const u8)
        .offset((*pCVStructFormat).offset_to_array_description as i32 as isize)
        as PFORMAT_STRING;

    array_compute_and_write_conformance(
        *pCVArrayFormat,
        pStubMsg,
        pMemory.offset((*pCVStructFormat).memory_size as i32 as isize),
        pCVArrayFormat,
    );

    align_pointer_clear(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        ((*pCVStructFormat).alignment as i32 + 1 as i32) as u32,
    );

    /* write constant sized part */
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    copy_to_buffer(
        pStubMsg,
        pMemory as *const core::ffi::c_void,
        (*pCVStructFormat).memory_size as ULONG,
    );

    array_write_variance_and_marshall(
        *pCVArrayFormat,
        pStubMsg,
        pMemory.offset((*pCVStructFormat).memory_size as i32 as isize),
        pCVArrayFormat,
        FALSE as u8, /* fHasPointers */
    );

    EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat);

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingStructUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let pCVStructFormat: *const NDR_CVSTRUCT_FORMAT = pFormat as *const NDR_CVSTRUCT_FORMAT;
    let mut pCVArrayFormat: PFORMAT_STRING = core::ptr::null_mut();
    let mut memsize: ULONG;
    let mut bufsize: ULONG;
    let mut saved_buffer: *mut u8;
    let mut saved_array_buffer: *mut u8;
    let mut offset: ULONG;
    let mut array_memory: *mut u8;

    pFormat = pFormat.offset(core::mem::size_of::<NDR_CVSTRUCT_FORMAT>() as isize);
    if ((*pCVStructFormat).type_) as u32 != FC_CVSTRUCT {
        ERR!("invalid format type %x\n", (*pCVStructFormat).type_ as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }

    pCVArrayFormat = (core::ptr::addr_of!((*pCVStructFormat).offset_to_array_description) as *const u8)
        .offset((*pCVStructFormat).offset_to_array_description as isize)
        as PFORMAT_STRING;

    memsize = array_read_conformance(*pCVArrayFormat, pStubMsg, pCVArrayFormat);

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        ((*pCVStructFormat).alignment as u32 + 1) as u32,
    );

    /* work out how much memory to allocate if we need to do so */
    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = (TRUE as u8);
    }
    if fMustAlloc != 0 {
        let size: SIZE_T = ((*pCVStructFormat).memory_size as ULONG + memsize) as SIZE_T;
        *ppMemory = NdrAllocateZero(pStubMsg, size) as *mut u8;
    }

    /* mark the start of the constant data */
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    saved_buffer = (*pStubMsg).BufferMark;
    safe_buffer_increment(pStubMsg, (*pCVStructFormat).memory_size as ULONG);

    array_memory = (*ppMemory).offset((*pCVStructFormat).memory_size as isize);
    bufsize = array_read_variance_and_unmarshall(
        *pCVArrayFormat,
        pStubMsg,
        core::ptr::addr_of_mut!(array_memory),
        pCVArrayFormat,
        (FALSE as u8), /* fMustAlloc */
        (FALSE as u8), /* fUseServerBufferMemory */
        (FALSE as u8), /* fUnmarshall */
    );

    /* save offset in case unmarshalling pointers changes it */
    offset = (*pStubMsg).Offset;

    /* mark the start of the array data */
    saved_array_buffer = (*pStubMsg).Buffer;
    safe_buffer_increment(pStubMsg, bufsize);

    EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc);

    /* copy the constant data */
    memcpy(
        *ppMemory as *mut core::ffi::c_void,
        saved_buffer as *const core::ffi::c_void,
        (*pCVStructFormat).memory_size as usize,
    );
    /* copy the array data */
    memcpy(
        (*ppMemory)
            .offset((*pCVStructFormat).memory_size as isize)
            .offset(offset as isize) as *mut core::ffi::c_void,
        saved_array_buffer as *const core::ffi::c_void,
        bufsize as usize,
    );

    if (*pCVArrayFormat) as u32 == FC_C_CSTRING {
        TRACE!(
            "string=%s\n",
            debugstr_a((*ppMemory).offset((*pCVStructFormat).memory_size as isize) as *mut i8)
        );
    } else if (*pCVArrayFormat) as u32 == FC_C_WSTRING {
        TRACE!(
            "string=%s\n",
            debugstr_w((*ppMemory).offset((*pCVStructFormat).memory_size as isize) as *mut WCHAR)
        );
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingStructBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let pCVStructFormat: *const NDR_CVSTRUCT_FORMAT = pFormat as *const NDR_CVSTRUCT_FORMAT;
    let mut pCVArrayFormat: PFORMAT_STRING = core::ptr::null_mut();

    pFormat = pFormat.add(core::mem::size_of::<NDR_CVSTRUCT_FORMAT>() as usize);
    if ((*pCVStructFormat).type_) as u32 != FC_CVSTRUCT {
        ERR!("invalid format type %x\n", (*pCVStructFormat).type_ as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    pCVArrayFormat = (core::ptr::addr_of!((*pCVStructFormat).offset_to_array_description) as *const u8)
        .offset((*pCVStructFormat).offset_to_array_description as isize)
        as PFORMAT_STRING;
    array_compute_and_size_conformance(
        *pCVArrayFormat,
        pStubMsg,
        pMemory.add((*pCVStructFormat).memory_size as usize),
        pCVArrayFormat,
    );

    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
        (*pCVStructFormat).alignment as u32 + 1,
    );

    safe_buffer_length_increment(pStubMsg, (*pCVStructFormat).memory_size as ULONG);

    array_buffer_size(
        *pCVArrayFormat,
        pStubMsg,
        pMemory.add((*pCVStructFormat).memory_size as usize),
        pCVArrayFormat,
        (FALSE as u8), /* fHasPointers */
    );

    EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingStructMemorySize(mut pStubMsg: PMIDL_STUB_MESSAGE, mut pFormat: PFORMAT_STRING) -> ULONG {
    let mut pCVStructFormat: *const NDR_CVSTRUCT_FORMAT = pFormat as *const NDR_CVSTRUCT_FORMAT;
    let mut pCVArrayFormat: PFORMAT_STRING;

    pFormat = pFormat.offset(::core::mem::size_of::<NDR_CVSTRUCT_FORMAT>() as usize as isize);
    if ((*pCVStructFormat).type_) as u32 != FC_CVSTRUCT {
        ERR!("invalid format type %x\n", (*pCVStructFormat).type_ as ::core::ffi::c_int);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return 0;
    }

    pCVArrayFormat = (core::ptr::addr_of!((*pCVStructFormat).offset_to_array_description) as *const u8)
        .offset((*pCVStructFormat).offset_to_array_description as isize) as PFORMAT_STRING;
    array_read_conformance(*pCVArrayFormat, pStubMsg, pCVArrayFormat);

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pCVStructFormat).alignment as ::core::ffi::c_uint + 1,
    );

    safe_buffer_increment(pStubMsg, (*pCVStructFormat).memory_size as ULONG);
    array_memory_size(
        *pCVArrayFormat,
        pStubMsg,
        pCVArrayFormat,
        (FALSE as u8) /* fHasPointers */,
    );

    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add((*pCVStructFormat).memory_size as ULONG);

    EmbeddedPointerMemorySize(pStubMsg, pFormat);

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrConformantVaryingStructFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let pCVStructFormat: *const NDR_CVSTRUCT_FORMAT = pFormat as *const NDR_CVSTRUCT_FORMAT;
    let mut pCVArrayFormat: PFORMAT_STRING = core::ptr::null_mut();

    pFormat = pFormat.offset(core::mem::size_of::<NDR_CVSTRUCT_FORMAT>() as isize);
    if ((*pCVStructFormat).type_) as u32 != FC_CVSTRUCT {
        ERR!("invalid format type %x\n", (*pCVStructFormat).type_ as i32);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    pCVArrayFormat = (core::ptr::addr_of!((*pCVStructFormat).offset_to_array_description)
        as *const u8)
        .offset((*pCVStructFormat).offset_to_array_description as isize)
        as PFORMAT_STRING;
    array_free(
        *pCVArrayFormat,
        pStubMsg,
        pMemory.offset((*pCVStructFormat).memory_size as isize),
        pCVArrayFormat,
        FALSE as u8, /* fHasPointers */
    );

    EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrFixedArrayMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let mut pFormat = pFormat;
    let pSmFArrayFormat: *const NDR_SMFARRAY_FORMAT = pFormat as *const NDR_SMFARRAY_FORMAT;
    let mut total_size: ULONG = 0;

    if (*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_SMFARRAY as ::core::ffi::c_int
        && (*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_LGFARRAY as ::core::ffi::c_int
    {
        ERR!("invalid format type %x\n", (*pSmFArrayFormat).type_ as ::core::ffi::c_int);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }

    align_pointer_clear(
        &raw mut (*pStubMsg).Buffer,
        ((*pSmFArrayFormat).alignment as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint,
    );

    if (*pSmFArrayFormat).type_ as ::core::ffi::c_int == FC_SMFARRAY as ::core::ffi::c_int {
        total_size = (*pSmFArrayFormat).total_size as ULONG;
        pFormat = pSmFArrayFormat.offset(1 as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
    } else {
        let pLgFArrayFormat: *const NDR_LGFARRAY_FORMAT = pFormat as *const NDR_LGFARRAY_FORMAT;
        total_size = (*pLgFArrayFormat).total_size;
        pFormat = pLgFArrayFormat.offset(1 as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
    }

    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, total_size);

    pFormat = EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat) as PFORMAT_STRING;

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrFixedArrayUnmarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut ppMemory: *mut *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    let mut pSmFArrayFormat: *const NDR_SMFARRAY_FORMAT =
        pFormat as *const NDR_SMFARRAY_FORMAT;
    let mut total_size: ULONG = 0;
    let mut saved_buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut();

    if ((*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_SMFARRAY as ::core::ffi::c_int)
        && ((*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_LGFARRAY as ::core::ffi::c_int)
    {
        ERR!("invalid format type %x\n", (*pSmFArrayFormat).type_ as ::core::ffi::c_int);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return ::core::ptr::null_mut();
    }

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        ((*pSmFArrayFormat).alignment as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint,
    );

    if (*pSmFArrayFormat).type_ as ::core::ffi::c_int == FC_SMFARRAY as ::core::ffi::c_int {
        total_size = (*pSmFArrayFormat).total_size as ULONG;
        pFormat = pSmFArrayFormat.offset(1 as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
    } else {
        let mut pLgFArrayFormat: *const NDR_LGFARRAY_FORMAT =
            pFormat as *const NDR_LGFARRAY_FORMAT;
        total_size = (*pLgFArrayFormat).total_size;
        pFormat = pLgFArrayFormat.offset(1 as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
    }

    if fMustAlloc != 0 {
        *ppMemory = NdrAllocateZero(pStubMsg as *mut MIDL_STUB_MESSAGE, total_size as SIZE_T)
            as *mut ::core::ffi::c_uchar;
    } else {
        if (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
            /* for servers, we just point straight into the RPC buffer */
            *ppMemory = (*pStubMsg).Buffer;
        }
    }

    saved_buffer = (*pStubMsg).BufferMark;
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    saved_buffer = (*pStubMsg).BufferMark;
    safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, total_size);
    pFormat = EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc)
        as PFORMAT_STRING;

    if *ppMemory != saved_buffer {
        memcpy(
            *ppMemory as *mut ::core::ffi::c_void,
            saved_buffer as *const ::core::ffi::c_void,
            total_size as size_t,
        );
    }

    return ::core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrFixedArrayBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut pSmFArrayFormat: *const NDR_SMFARRAY_FORMAT = pFormat as *const NDR_SMFARRAY_FORMAT;
    let mut total_size: ULONG;

    TRACE!("(%p, %p, %p)\n", pStubMsg, pMemory, pFormat);

    if ((*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_SMFARRAY as ::core::ffi::c_int)
        && ((*pSmFArrayFormat).type_ as ::core::ffi::c_int != FC_LGFARRAY as ::core::ffi::c_int)
    {
        ERR!("invalid format type %x\n", (*pSmFArrayFormat).type_ as ::core::ffi::c_int);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return;
    }

    align_length(
        &raw mut (*pStubMsg).BufferLength,
        ((*pSmFArrayFormat).alignment as ::core::ffi::c_uint) + 1 as ::core::ffi::c_uint,
    );

    if (*pSmFArrayFormat).type_ as ::core::ffi::c_int == FC_SMFARRAY as ::core::ffi::c_int {
        total_size = (*pSmFArrayFormat).total_size as ULONG;
        pFormat = pSmFArrayFormat.offset(1 as isize) as *const ::core::ffi::c_uchar
            as PFORMAT_STRING;
    } else {
        let pLgFArrayFormat: *const NDR_LGFARRAY_FORMAT = pFormat as *const NDR_LGFARRAY_FORMAT;
        total_size = (*pLgFArrayFormat).total_size as ULONG;
        pFormat = pLgFArrayFormat.offset(1 as isize) as *const ::core::ffi::c_uchar
            as PFORMAT_STRING;
    }
    safe_buffer_length_increment(pStubMsg, total_size);

    EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrFixedArrayMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut pSmFArrayFormat: *const NDR_SMFARRAY_FORMAT = pFormat as *const NDR_SMFARRAY_FORMAT;
    let mut total_size: ULONG;

    if (*pSmFArrayFormat).type_ as u32 != FC_SMFARRAY
        && (*pSmFArrayFormat).type_ as u32 != FC_LGFARRAY
    {
        ERR!("invalid format type %x\n", (*pSmFArrayFormat).type_ as u32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return 0;
    }

    align_pointer(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        (*pSmFArrayFormat).alignment as u32 + 1,
    );

    if (*pSmFArrayFormat).type_ as u32 == FC_SMFARRAY {
        total_size = (*pSmFArrayFormat).total_size as ULONG;
        pFormat = pSmFArrayFormat.add(1) as *const u8 as PFORMAT_STRING;
    } else {
        let pLgFArrayFormat: *const NDR_LGFARRAY_FORMAT =
            pFormat as *const NDR_LGFARRAY_FORMAT;
        total_size = (*pLgFArrayFormat).total_size;
        pFormat = pLgFArrayFormat.add(1) as *const u8 as PFORMAT_STRING;
    }
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    safe_buffer_increment(pStubMsg, total_size);
    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(total_size);

    EmbeddedPointerMemorySize(pStubMsg, pFormat);

    return total_size;
}

#[no_mangle]
pub unsafe extern "system" fn NdrFixedArrayFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let pSmFArrayFormat: *const NDR_SMFARRAY_FORMAT = pFormat as *const NDR_SMFARRAY_FORMAT;

    if (((*pSmFArrayFormat).type_ as i32) as u32 != FC_SMFARRAY)
        && (((*pSmFArrayFormat).type_ as i32) as u32 != FC_LGFARRAY)
    {
        ERR!("invalid format type %x\n", (*pSmFArrayFormat).type_ as u32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    if ((*pSmFArrayFormat).type_ as i32) as u32 == FC_SMFARRAY {
        pFormat = pSmFArrayFormat.add(1 as usize) as *const u8 as PFORMAT_STRING;
    } else {
        let pLgFArrayFormat: *const NDR_LGFARRAY_FORMAT = pFormat as *const NDR_LGFARRAY_FORMAT;
        pFormat = pLgFArrayFormat.add(1 as usize) as *const u8 as PFORMAT_STRING;
    }

    EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrVaryingArrayMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let mut alignment: u8;
    let mut elements: DWORD;
    let mut esize: DWORD;
    let mut bufsize: ULONG;

    if (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_SMVARRAY as ::core::ffi::c_int)
        && (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_LGVARRAY as ::core::ffi::c_int)
    {
        ERR!("invalid format type %x\n", *pFormat.offset(0 as isize) as ::core::ffi::c_int);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }

    alignment = (*pFormat.offset(1 as isize) as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as u8;

    if *pFormat.offset(0 as isize) as ::core::ffi::c_int == FC_SMVARRAY as ::core::ffi::c_int {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
        elements = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
    } else {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
        elements = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
    }

    esize = *(pFormat as *const WORD) as DWORD;
    pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);

    pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, 0 as ULONG);
    if ((*pStubMsg).ActualCount > elements)
        || ((*pStubMsg).ActualCount.wrapping_add((*pStubMsg).Offset) > elements)
    {
        RpcRaiseException(RPC_S_INVALID_BOUND as RPC_STATUS);
        return core::ptr::null_mut();
    }

    WriteVariance(pStubMsg);

    align_pointer_clear(
        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
        alignment as ::core::ffi::c_uint,
    );

    bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount);
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    copy_to_buffer(
        pStubMsg,
        pMemory.offset((*pStubMsg).Offset as isize) as *const ::core::ffi::c_void,
        bufsize,
    );

    EmbeddedPointerMarshall(pStubMsg, pMemory, pFormat);

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn NdrVaryingArrayUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let mut alignment: u8 = 0;
    let mut size: DWORD = 0;
    let mut elements: DWORD = 0;
    let mut esize: DWORD = 0;
    let mut bufsize: ULONG = 0;
    let mut saved_buffer: *mut u8 = core::ptr::null_mut();
    let mut offset: ULONG = 0;

    if (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_SMVARRAY as ::core::ffi::c_int)
        && (*pFormat.offset(0 as isize) as ::core::ffi::c_int != FC_LGVARRAY as ::core::ffi::c_int)
    {
        ERR!(
            "invalid format type %x\n",
            *pFormat.offset(0 as isize) as ::core::ffi::c_int
        );
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }

    alignment = (*pFormat.offset(1 as isize) as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as u8;

    if *pFormat.offset(0 as isize) as ::core::ffi::c_int == FC_SMVARRAY as ::core::ffi::c_int
    {
        pFormat = pFormat.offset(2 as isize);
        size = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
        elements = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
    } else {
        pFormat = pFormat.offset(2 as isize);
        size = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
        elements = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
    }

    esize = *(pFormat as *const WORD) as DWORD;
    pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);

    pFormat = ReadVariance(pStubMsg as *mut MIDL_STUB_MESSAGE, pFormat, elements as ULONG);

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), alignment as ::core::ffi::c_uint);

    bufsize = safe_multiply(esize as ULONG, (*pStubMsg).ActualCount);
    offset = (*pStubMsg).Offset;

    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = TRUE as u8;
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocateZero(pStubMsg as *mut MIDL_STUB_MESSAGE, size as SIZE_T) as *mut u8;
    }
    (*pStubMsg).BufferMark = (*pStubMsg).Buffer;
    saved_buffer = (*pStubMsg).BufferMark;
    safe_buffer_increment(pStubMsg as *mut MIDL_STUB_MESSAGE, bufsize);

    EmbeddedPointerUnmarshall(pStubMsg, saved_buffer, *ppMemory, pFormat, fMustAlloc);

    memcpy(
        (*ppMemory).offset(offset as isize) as *mut ::core::ffi::c_void,
        saved_buffer as *const ::core::ffi::c_void,
        bufsize as usize,
    );

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrVaryingArrayBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut alignment: u8 = 0;
    let mut elements: DWORD = 0;
    let mut esize: DWORD = 0;

    if (*pFormat.offset(0 as isize) as i32 != FC_SMVARRAY as i32)
        && (*pFormat.offset(0 as isize) as i32 != FC_LGVARRAY as i32)
    {
        ERR!(
            "invalid format type %x\n",
            *pFormat.offset(0 as isize) as i32
        );
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    alignment = (*pFormat.offset(1 as isize) as i32
        + 1 as i32) as u8;

    if *pFormat.offset(0 as isize) as i32 == FC_SMVARRAY as i32 {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
        elements = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
    } else {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
        elements = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
    }

    esize = *(pFormat as *const WORD) as DWORD;
    pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);

    pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, 0 as ULONG);
    if ((*pStubMsg).ActualCount > elements)
        || ((*pStubMsg).ActualCount.wrapping_add((*pStubMsg).Offset) > elements)
    {
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
        return;
    }

    SizeVariance(pStubMsg);

    align_length(
        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
        alignment as u32,
    );

    safe_buffer_length_increment(
        pStubMsg,
        safe_multiply(esize as ULONG, (*pStubMsg).ActualCount),
    );

    EmbeddedPointerBufferSize(pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrVaryingArrayMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut alignment: u8;
    let mut size: DWORD;
    let mut elements: DWORD;
    let mut esize: DWORD;

    if (*pFormat.offset(0 as isize) as u32 != FC_SMVARRAY as u32)
        && (*pFormat.offset(0 as isize) as u32 != FC_LGVARRAY as u32)
    {
        ERR!(
            "invalid format type %x\n",
            *pFormat.offset(0 as isize) as u32
        );
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return 0;
    }

    alignment = ((*pFormat.offset(1 as isize) as u32)
        .wrapping_add(1 as u32)) as u8;

    if *pFormat.offset(0 as isize) as u32 == FC_SMVARRAY as u32 {
        pFormat = pFormat.offset(2 as isize);
        size = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
        elements = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
    } else {
        pFormat = pFormat.offset(2 as isize);
        size = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
        elements = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
    }

    esize = *(pFormat as *const WORD) as DWORD;
    pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);

    pFormat = ReadVariance(pStubMsg as *mut MIDL_STUB_MESSAGE, pFormat, elements as ULONG);

    align_pointer(&raw mut (*pStubMsg).Buffer, alignment as core::ffi::c_uint);

    safe_buffer_increment(
        pStubMsg as *mut MIDL_STUB_MESSAGE,
        safe_multiply(esize as ULONG, (*pStubMsg).ActualCount),
    );
    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(size as ULONG);

    EmbeddedPointerMemorySize(pStubMsg, pFormat);

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrVaryingArrayFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) {
    let mut elements: DWORD = 0;

    if *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_SMVARRAY as ::core::ffi::c_int
        && *pFormat.offset(0 as isize) as ::core::ffi::c_int
            != FC_LGVARRAY as ::core::ffi::c_int
    {
        ERR!(
            "invalid format type %x\n",
            *pFormat.offset(0 as isize) as ::core::ffi::c_int
        );
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return;
    }

    if *pFormat.offset(0 as isize) as ::core::ffi::c_int
        == FC_SMVARRAY as ::core::ffi::c_int
    {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
        elements = *(pFormat as *const WORD) as DWORD;
        pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);
    } else {
        pFormat = pFormat.offset(2 as isize);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
        elements = *(pFormat as *const DWORD);
        pFormat = pFormat.offset(core::mem::size_of::<DWORD>() as isize);
    }

    pFormat = pFormat.offset(core::mem::size_of::<WORD>() as isize);

    pFormat = ComputeVariance(pStubMsg, pMemory, pFormat, 0 as ULONG);
    if (*pStubMsg).ActualCount > elements
        || (*pStubMsg).ActualCount.wrapping_add((*pStubMsg).Offset) > elements
    {
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
        return;
    }

    EmbeddedPointerFree(pStubMsg, pMemory, pFormat);
}

unsafe extern "C" fn get_discriminant(fc: u8, pMemory: *const u8) -> ULONG {
    match (fc) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            return *pMemory as ULONG;
        }
        FC_WCHAR | FC_SHORT | FC_USHORT | FC_ENUM16 => {
            return *(pMemory as *const USHORT) as ULONG;
        }
        FC_LONG | FC_ULONG | FC_ENUM32 => {
            return *(pMemory as *const ULONG);
        }
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", fc as core::ffi::c_uint);
            return 0;
        }
    }
}

unsafe extern "C" fn get_arm_offset_from_union_arm_selector(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut discriminant: ULONG,
    mut pFormat: PFORMAT_STRING,
) -> PFORMAT_STRING {
    let mut num_arms: u16;
    let mut arm: u16;
    let mut type_0: u16;
    num_arms = ((*(pFormat as *const SHORT) as i32) & (0x0fff as i32)) as u16;
    pFormat = pFormat.offset(2 as isize);
    arm = 0 as u16;
    while (arm as i32) < (num_arms as i32) {
        if discriminant == *(pFormat as *const ULONG) {
            pFormat = pFormat.offset(4 as isize);
            break;
        }
        pFormat = pFormat.offset(6 as isize);
        arm = arm.wrapping_add(1);
    }

    type_0 = *(pFormat as *const u16);

    if arm as i32 == num_arms as i32 {
        if type_0 as i32 == 0xffff as i32 {
            ERR!("no arm for 0x%lx and no default case\n", discriminant);
            RpcRaiseException(RPC_S_INVALID_TAG as RPC_STATUS);
            return core::ptr::null_mut();
        }
        if type_0 as i32 == 0 as i32 {
            return core::ptr::null_mut();
        }
    }
    return pFormat;
}

unsafe extern "C" fn union_arm_marshall(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: *mut ::core::ffi::c_uchar, discriminant: ULONG, pFormat: PFORMAT_STRING) -> *mut ::core::ffi::c_uchar {
    let mut type_0: ::core::ffi::c_ushort = 0;
    let mut pFormat = pFormat;
    pFormat = pFormat.offset(2 as isize);
    pFormat = get_arm_offset_from_union_arm_selector(pStubMsg, discriminant, pFormat);
    if pFormat.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    type_0 = *(pFormat as *const ::core::ffi::c_ushort);
    if (type_0 as ::core::ffi::c_int & 0xff00) == 0x8000 {
        let mut basetype: ::core::ffi::c_uchar = LOBYTE!(type_0) as ::core::ffi::c_uchar;
        return NdrBaseTypeMarshall(pStubMsg, pMemory, ::core::ptr::addr_of_mut!(basetype) as PFORMAT_STRING);
    } else {
        let mut desc: PFORMAT_STRING = pFormat.offset(*(pFormat as *const SHORT) as isize);
        let mut m: NDR_MARSHALL = NdrMarshaller[((*desc as ULONG) & NDR_TABLE_MASK) as usize];
        if m.is_some() {
            let m = m.unwrap_unchecked();
            let mut saved_buffer: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
            let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
            match (*desc as ::core::ffi::c_int) as u32 {
                FC_RP | FC_UP | FC_OP | FC_FP => {
                    align_pointer_clear(::core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);
                    saved_buffer = (*pStubMsg).Buffer;
                    if !(*pStubMsg).PointerBufferMark.is_null() {
                        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
                        (*pStubMsg).PointerBufferMark = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                        pointer_buffer_mark_set = (TRUE) as BOOL;
                    } else {
                        safe_buffer_increment(pStubMsg, 4); /* for pointer ID */
                    }

                    PointerMarshall(pStubMsg, saved_buffer, *(pMemory as *mut *mut ::core::ffi::c_uchar), desc);
                    if pointer_buffer_mark_set != 0 {
                        STD_OVERFLOW_CHECK!(pStubMsg);
                        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
                        if saved_buffer.offset(4 as isize)
                            > ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar).offset((*pStubMsg).BufferLength as isize)
                        {
                            ERR!(
                                "buffer overflow - saved_buffer = %p, BufferEnd = %p\n",
                                saved_buffer,
                                ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar).offset((*pStubMsg).BufferLength as isize)
                            );
                            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
                        }
                        (*pStubMsg).Buffer = saved_buffer.offset(4 as isize);
                    }
                }
                FC_IP => {
                    /* must be dereferenced first */
                    m(pStubMsg, *(pMemory as *mut *mut ::core::ffi::c_uchar), desc);
                }
                _ => {
                    m(pStubMsg, pMemory, desc);
                }
            }
        } else if *desc != 0 {
            FIXME!("no marshaller for embedded type %02x\n", *desc as ::core::ffi::c_int);
        }
    }
    return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
}

unsafe extern "C" fn union_arm_unmarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut ppMemory: *mut *mut u8,
    mut discriminant: ULONG,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let mut type_0: u16 = 0;

    pFormat = pFormat.offset(2 as isize);

    pFormat = get_arm_offset_from_union_arm_selector(pStubMsg, discriminant, pFormat);
    if pFormat.is_null() {
        return core::ptr::null_mut();
    }

    type_0 = *(pFormat as *const u16);
    if (type_0 as i32 & 0xff00) == 0x8000 {
        let mut basetype: u8 = LOBYTE!(type_0);
        return NdrBaseTypeUnmarshall(
            pStubMsg,
            ppMemory,
            core::ptr::addr_of_mut!(basetype) as PFORMAT_STRING,
            (FALSE as u8),
        );
    } else {
        let mut desc: PFORMAT_STRING =
            pFormat.offset(*(pFormat as *const SHORT) as isize);
        let mut m: NDR_UNMARSHALL =
            NdrUnmarshaller[(*desc as i32 & (NDR_TABLE_MASK as i32)) as usize];
        if m.is_some() {
            let mut saved_buffer: *mut u8 = core::ptr::null_mut();
            let mut pointer_buffer_mark_set: BOOL = (FALSE) as BOOL;
            match (*desc as i32) as u32 {
                FC_RP
                | FC_UP
                | FC_OP
                | FC_FP => {
                    align_pointer(
                        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                        4,
                    );
                    saved_buffer = (*pStubMsg).Buffer;
                    if !(*pStubMsg).PointerBufferMark.is_null() {
                        (*pStubMsg).Buffer = (*pStubMsg).PointerBufferMark;
                        (*pStubMsg).PointerBufferMark = core::ptr::null_mut();
                        pointer_buffer_mark_set = (TRUE) as BOOL;
                    } else {
                        (*pStubMsg).Buffer =
                            (*pStubMsg).Buffer.offset(4 as isize);
                    }

                    if saved_buffer.offset(4 as isize) > (*pStubMsg).BufferEnd {
                        ERR!(
                            "buffer overflow - saved_buffer = %p, BufferEnd = %p\n",
                            saved_buffer,
                            (*pStubMsg).BufferEnd
                        );
                        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
                    }

                    PointerUnmarshall(
                        pStubMsg,
                        saved_buffer,
                        *(ppMemory as *mut *mut *mut u8),
                        **(ppMemory as *mut *mut *mut u8),
                        desc,
                        fMustAlloc,
                    );
                    if pointer_buffer_mark_set != 0 {
                        STD_OVERFLOW_CHECK!(pStubMsg);
                        (*pStubMsg).PointerBufferMark = (*pStubMsg).Buffer;
                        (*pStubMsg).Buffer =
                            saved_buffer.offset(4 as isize);
                    }
                }
                FC_IP => {
                    /* must be dereferenced first */
                    (m.unwrap_unchecked())(
                        pStubMsg,
                        *(ppMemory as *mut *mut *mut u8),
                        desc,
                        fMustAlloc,
                    );
                }
                _ => {
                    (m.unwrap_unchecked())(pStubMsg, ppMemory, desc, fMustAlloc);
                }
            }
        } else if *desc != 0 {
            FIXME!(
                "no marshaller for embedded type %02x\n",
                *desc as i32
            );
        }
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn union_arm_buffer_size(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut discriminant: ULONG,
    mut pFormat: PFORMAT_STRING,
) {
    let mut type_0: ::core::ffi::c_ushort = 0;
    pFormat = pFormat.offset(2 as isize);
    pFormat = get_arm_offset_from_union_arm_selector(pStubMsg, discriminant, pFormat);
    if pFormat.is_null() {
        return;
    }
    type_0 = *(pFormat as *const ::core::ffi::c_ushort);
    if (type_0 as u32 & 0xff00) == 0x8000 {
        let mut basetype: ::core::ffi::c_uchar = LOBYTE!(type_0) as ::core::ffi::c_uchar;
        NdrBaseTypeBufferSize(
            pStubMsg,
            pMemory,
            core::ptr::addr_of_mut!(basetype) as PFORMAT_STRING,
        );
    } else {
        let mut desc: PFORMAT_STRING =
            pFormat.offset(*(pFormat as *const SHORT) as isize);
        let mut m: NDR_BUFFERSIZE =
            NdrBufferSizer[(*desc as usize) & (NDR_TABLE_MASK as usize)];
        if m.is_some() {
            match (*desc as i32) as u32 {
                FC_RP | FC_UP | FC_OP
                | FC_FP => {
                    align_length(
                        core::ptr::addr_of_mut!((*pStubMsg).BufferLength),
                        4,
                    );
                    safe_buffer_length_increment(pStubMsg, 4);
                    if (*pStubMsg).IgnoreEmbeddedPointers == 0 {
                        let mut saved_buffer_length: ::core::ffi::c_int =
                            (*pStubMsg).BufferLength as ::core::ffi::c_int;
                        (*pStubMsg).BufferLength = (*pStubMsg).PointerLength;
                        (*pStubMsg).PointerLength = 0;
                        if (*pStubMsg).BufferLength == 0 {
                            ERR!("BufferLength == 0??\n");
                        }
                        PointerBufferSize(
                            pStubMsg,
                            *(pMemory as *mut *mut ::core::ffi::c_uchar),
                            desc,
                        );
                        (*pStubMsg).PointerLength = (*pStubMsg).BufferLength;
                        (*pStubMsg).BufferLength = (*pStubMsg)
                            .BufferLength
                            .wrapping_add(saved_buffer_length as ULONG);
                    }
                }
                FC_IP => {
                    /* must be dereferenced first */
                    (m.unwrap_unchecked())(
                        pStubMsg,
                        *(pMemory as *mut *mut ::core::ffi::c_uchar),
                        desc,
                    );
                }
                _ => {
                    (m.unwrap_unchecked())(pStubMsg, pMemory, desc);
                }
            }
        } else if *desc != 0 {
            FIXME!("no buffersizer for embedded type %02x\n", *desc as ::core::ffi::c_int);
        }
    }
}

unsafe extern "C" fn union_arm_memory_size(
    pStubMsg: PMIDL_STUB_MESSAGE,
    discriminant: ULONG,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut type_: u16;
    let mut size: u16;
    size = *(pFormat as *const u16);
    (*pStubMsg).Memory = (*pStubMsg).Memory.offset(size as isize);
    pFormat = pFormat.offset(2 as isize);

    pFormat = get_arm_offset_from_union_arm_selector(pStubMsg, discriminant, pFormat);
    if pFormat.is_null() {
        return 0;
    }

    type_ = *(pFormat as *const u16);
    if (type_ & 0xff00) == 0x8000 {
        return NdrBaseTypeMemorySize(pStubMsg, pFormat);
    } else {
        let mut desc: PFORMAT_STRING =
            pFormat.offset(*(pFormat as *const SHORT) as isize);
        let m: NDR_MEMORYSIZE =
            NdrMemorySizer[((*desc as usize) & (NDR_TABLE_MASK as usize))];
        let mut saved_buffer: *mut u8 = core::ptr::null_mut();
        if m.is_some() {
            match (*desc) as u32 {
                FC_RP
                | FC_UP
                | FC_OP
                | FC_FP => {
                    align_pointer(
                        core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                        4,
                    );
                    saved_buffer = (*pStubMsg).Buffer;
                    safe_buffer_increment(pStubMsg, 4);
                    align_length(
                        core::ptr::addr_of_mut!((*pStubMsg).MemorySize),
                        core::mem::size_of::<*mut core::ffi::c_void>() as u32,
                    );
                    (*pStubMsg).MemorySize += core::mem::size_of::<*mut core::ffi::c_void>() as ULONG;
                    if (*pStubMsg).IgnoreEmbeddedPointers == 0 {
                        PointerMemorySize(pStubMsg, saved_buffer, pFormat);
                    }
                }
                _ => {
                    let m = m.unwrap_unchecked();
                    return m(pStubMsg, desc);
                }
            }
        } else if *desc != 0 {
            FIXME!("no marshaller for embedded type %02x\n", *desc as core::ffi::c_uint);
        }
    }

    TRACE!("size %d\n", size as core::ffi::c_uint);
    return size as ULONG;
}

unsafe extern "C" fn union_arm_free(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut discriminant: ULONG,
    mut pFormat: PFORMAT_STRING,
) {
    let mut type_0: ::core::ffi::c_ushort = 0;
    pFormat = pFormat.offset(2 as isize);
    pFormat = get_arm_offset_from_union_arm_selector(pStubMsg, discriminant, pFormat);
    if pFormat.is_null() {
        return;
    }
    type_0 = *(pFormat as *const ::core::ffi::c_ushort);
    if (type_0 as ::core::ffi::c_int & 0xff00) != 0x8000 {
        let mut desc: PFORMAT_STRING = pFormat
            .offset(*(pFormat as *const SHORT) as ::core::ffi::c_int as isize);
        let mut m: NDR_FREE =
            NdrFreer[(*desc as ::core::ffi::c_int & (NDR_TABLE_MASK as i32)) as usize];
        if m.is_some() {
            match (*desc as ::core::ffi::c_int) as u32 {
                FC_RP
                | FC_UP
                | FC_OP
                | FC_FP => {
                    PointerFree(
                        pStubMsg,
                        *(pMemory as *mut *mut ::core::ffi::c_uchar),
                        desc,
                    );
                }
                FC_IP => {
                    /* must be dereferenced first */
                    (m.unwrap_unchecked())(
                        pStubMsg,
                        *(pMemory as *mut *mut ::core::ffi::c_uchar),
                        desc,
                    );
                }
                _ => {
                    (m.unwrap_unchecked())(pStubMsg, pMemory, desc);
                }
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrEncapsulatedUnionMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let mut switch_type: u8 = 0;
    let mut increment: u8 = 0;
    let mut switch_value: ULONG = 0;
    let mut pMemory = pMemory;
    let mut pFormat = pFormat;

    pFormat = pFormat.add(1);

    switch_type = (*pFormat & 0xf) as u8;
    increment = ((*pFormat & 0xf0) >> 4) as u8;
    pFormat = pFormat.add(1);

    align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), increment as u32);

    switch_value = get_discriminant(switch_type, pMemory);

    NdrBaseTypeMarshall(
        pStubMsg,
        pMemory,
        core::ptr::addr_of_mut!(switch_type) as PFORMAT_STRING,
    );
    pMemory = pMemory.offset(increment as isize);

    return union_arm_marshall(pStubMsg, pMemory, switch_value, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrEncapsulatedUnionUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let mut switch_type: u8;
    let mut increment: u8;
    let mut switch_value: ULONG;
    let mut size: u16;
    let mut pMemoryArm: *mut u8;

    pFormat = pFormat.offset(1);

    switch_type = *pFormat & 0xf;
    increment = (*pFormat & 0xf0) >> 4;
    pFormat = pFormat.offset(1);

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), increment as u32);
    switch_value = get_discriminant(switch_type, (*pStubMsg).Buffer);

    size = (*(pFormat as *const u16) as i32 + increment as i32) as u16;
    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = (TRUE as u8);
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocate(pStubMsg, (size) as SIZE_T) as *mut u8;
    }

    /* we can't pass fMustAlloc=TRUE into the marshaller for the arm
     * since the arm is part of the memory block that is encompassed by
     * the whole union. Memory is forced to allocate when pointers
     * are set to NULL, so we emulate that part of fMustAlloc=TRUE by
     * clearing the memory we pass in to the unmarshaller */
    if fMustAlloc != 0 {
        memset(
            *ppMemory as *mut core::ffi::c_void,
            0,
            size as usize,
        );
    }

    NdrBaseTypeUnmarshall(
        pStubMsg,
        ppMemory,
        core::ptr::addr_of_mut!(switch_type) as PFORMAT_STRING,
        (FALSE as u8),
    );
    pMemoryArm = (*ppMemory).offset(increment as isize);

    return union_arm_unmarshall(
        pStubMsg,
        core::ptr::addr_of_mut!(pMemoryArm),
        switch_value,
        pFormat,
        (FALSE as u8),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrEncapsulatedUnionBufferSize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut switch_type: u8;
    let mut increment: u8;
    let mut switch_value: ULONG;

    pFormat = pFormat.offset(1);

    switch_type = *pFormat & 0xf;
    increment = (*pFormat & 0xf0) >> 4;
    pFormat = pFormat.offset(1);

    align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), increment as u32);
    switch_value = get_discriminant(switch_type, pMemory);

    /* Add discriminant size */
    NdrBaseTypeBufferSize(
        pStubMsg,
        core::ptr::addr_of_mut!(switch_value) as *mut u8,
        core::ptr::addr_of_mut!(switch_type) as PFORMAT_STRING,
    );
    pMemory = pMemory.offset(increment as isize);

    union_arm_buffer_size(pStubMsg, pMemory, switch_value, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrEncapsulatedUnionMemorySize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut switch_type: ::core::ffi::c_uchar = 0;
    let mut increment: ::core::ffi::c_uchar = 0;
    let mut switch_value: ULONG = 0;

    switch_type = (*pFormat & 0xf) as ::core::ffi::c_uchar;
    increment = ((*pFormat & 0xf0) >> 4) as ::core::ffi::c_uchar;
    pFormat = pFormat.offset(1);

    align_pointer(&raw mut (*pStubMsg).Buffer, increment as ::core::ffi::c_uint);
    switch_value = get_discriminant(switch_type, (*pStubMsg).Buffer);

    (*pStubMsg).Memory = (*pStubMsg).Memory.offset(increment as ::core::ffi::c_int as isize);

    return (increment as ULONG).wrapping_add(union_arm_memory_size(
        pStubMsg,
        switch_value,
        pFormat.offset(*(pFormat as *const SHORT) as ::core::ffi::c_int as isize),
    ));
}

#[no_mangle]
pub unsafe extern "system" fn NdrEncapsulatedUnionFree(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut switch_type: u8 = 0;
    let mut increment: u8 = 0;
    let mut switch_value: ULONG = 0;

    pFormat = pFormat.offset(1);

    switch_type = (*pFormat & 0xf) as u8;
    increment = ((*pFormat & 0xf0) >> 4) as u8;
    pFormat = pFormat.offset(1);

    switch_value = get_discriminant(switch_type, pMemory);

    pMemory = pMemory.offset(increment as isize);

    union_arm_free(pStubMsg, pMemory, switch_value, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonEncapsulatedUnionMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) -> *mut u8 {
    let mut switch_type: u8 = 0;

    pFormat = pFormat.offset(1);

    switch_type = *pFormat;
    pFormat = pFormat.offset(1);

    pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, 0);

    /* Marshall discriminant */
    NdrBaseTypeMarshall(
        pStubMsg,
        core::ptr::addr_of_mut!((*pStubMsg).MaxCount) as *mut u8,
        core::ptr::addr_of_mut!(switch_type) as *mut u8,
    );

    return union_arm_marshall(
        pStubMsg,
        pMemory,
        (*pStubMsg).MaxCount as ULONG,
        pFormat.offset(*(pFormat as *const SHORT) as isize),
    );
}

unsafe extern "C" fn unmarshall_discriminant(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppFormat: *mut PFORMAT_STRING,
) -> LONG {
    let mut discriminant: LONG = 0 as LONG;
    match (**ppFormat as ::core::ffi::c_int) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            let mut d: UCHAR = 0;
            safe_copy_from_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                core::ptr::addr_of_mut!(d) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<UCHAR>() as ULONG,
            );
            discriminant = d as LONG;
        }
        FC_WCHAR | FC_SHORT | FC_USHORT | FC_ENUM16 => {
            let mut d_0: USHORT = 0;
            align_pointer(
                core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                core::mem::size_of::<USHORT>() as ::core::ffi::c_uint,
            );
            safe_copy_from_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                core::ptr::addr_of_mut!(d_0) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<USHORT>() as ULONG,
            );
            discriminant = d_0 as LONG;
        }
        FC_LONG | FC_ULONG => {
            let mut d_1: ULONG = 0;
            align_pointer(
                core::ptr::addr_of_mut!((*pStubMsg).Buffer),
                ::core::mem::size_of::<ULONG>() as ::core::ffi::c_uint,
            );
            safe_copy_from_buffer(
                pStubMsg as *mut MIDL_STUB_MESSAGE,
                core::ptr::addr_of_mut!(d_1) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<ULONG>() as ULONG,
            );
            discriminant = d_1 as LONG;
        }
        _ => {
            WINE_FIXME!("Unhandled base type: 0x%02x\n", **ppFormat as ::core::ffi::c_int);
        }
    }
    *ppFormat = (*ppFormat).offset(1);
    *ppFormat = SkipConformance(pStubMsg, *ppFormat);
    return discriminant;
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonEncapsulatedUnionUnmarshall(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut ppMemory: *mut *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
    mut fMustAlloc: ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    let mut discriminant: LONG = 0;
    let mut size: ::core::ffi::c_ushort = 0;

    pFormat = pFormat.offset(1);

    /* Unmarshall discriminant */
    discriminant = unmarshall_discriminant(pStubMsg, core::ptr::addr_of_mut!(pFormat));

    pFormat = pFormat.offset(
        *(pFormat as *const SHORT) as ::core::ffi::c_int as isize,
    );

    size = *(pFormat as *const ::core::ffi::c_ushort);

    if fMustAlloc == 0 && (*ppMemory).is_null() {
        fMustAlloc = TRUE as ::core::ffi::c_uchar;
    }
    if fMustAlloc != 0 {
        *ppMemory = NdrAllocate(
            pStubMsg as *mut MIDL_STUB_MESSAGE,
            size as SIZE_T,
        ) as *mut ::core::ffi::c_uchar;
    }

    /* we can't pass fMustAlloc=TRUE into the marshaller for the arm
     * since the arm is part of the memory block that is encompassed by
     * the whole union. Memory is forced to allocate when pointers
     * are set to NULL, so we emulate that part of fMustAlloc=TRUE by
     * clearing the memory we pass in to the unmarshaller */
    if fMustAlloc != 0 {
        memset(
            *ppMemory as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            size as usize,
        );
    }

    return union_arm_unmarshall(
        pStubMsg,
        ppMemory,
        discriminant as ULONG,
        pFormat,
        FALSE as ::core::ffi::c_uchar,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonEncapsulatedUnionBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    mut pFormat: PFORMAT_STRING,
) {
    let mut switch_type: u8 = 0;

    pFormat = pFormat.add(1);

    switch_type = *pFormat;
    pFormat = pFormat.add(1);

    pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, 0);

    /* Add discriminant size */
    NdrBaseTypeBufferSize(
        pStubMsg,
        core::ptr::addr_of_mut!((*pStubMsg).MaxCount) as *mut u8,
        core::ptr::addr_of_mut!(switch_type) as PFORMAT_STRING,
    );

    union_arm_buffer_size(
        pStubMsg,
        pMemory,
        (*pStubMsg).MaxCount as ULONG,
        pFormat.offset(*(pFormat as *const SHORT) as isize),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonEncapsulatedUnionMemorySize(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
) -> ULONG {
    let mut discriminant: ULONG;

    pFormat = pFormat.add(1);
    /* Unmarshall discriminant */
    discriminant = unmarshall_discriminant(pStubMsg, core::ptr::addr_of_mut!(pFormat)) as ULONG;

    return union_arm_memory_size(
        pStubMsg,
        discriminant,
        pFormat.offset(*(pFormat as *const SHORT) as isize),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrNonEncapsulatedUnionFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    let mut pFormat = pFormat;
    pFormat = pFormat.offset(1);
    pFormat = pFormat.offset(1);

    pFormat = ComputeConformance(pStubMsg, pMemory, pFormat, 0);

    union_arm_free(
        pStubMsg,
        pMemory,
        (*pStubMsg).MaxCount as ULONG,
        pFormat.offset(*(pFormat as *const SHORT) as isize),
    );
}
#[no_mangle]
pub unsafe extern "system" fn NdrByteCountPointerMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    // FIXME("stub\n");
    (NULL).cast()
}
#[no_mangle]
pub unsafe extern "system" fn NdrByteCountPointerUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    // FIXME("stub\n");
    (NULL).cast()
}

#[no_mangle]
pub unsafe extern "system" fn NdrByteCountPointerBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("stub\n");
}
unsafe extern "system" fn NdrByteCountPointerMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    // FIXME("stub\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn NdrByteCountPointerFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("stub\n");
}
#[no_mangle]
pub unsafe extern "system" fn NdrXmitOrRepAsMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    // FIXME("stub\n");
    (NULL).cast()
}
#[no_mangle]
pub unsafe extern "system" fn NdrXmitOrRepAsUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    // FIXME("stub\n");
    (NULL).cast()
}

#[no_mangle]
pub unsafe extern "system" fn NdrXmitOrRepAsBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("stub\n");
}

#[no_mangle]
pub unsafe extern "system" fn NdrXmitOrRepAsMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    // FIXME("stub\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn NdrXmitOrRepAsFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("stub\n");
}
unsafe extern "system" fn NdrRangeMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let pRange: *const NDR_RANGE = pFormat as *const NDR_RANGE;
    let mut base_type: ::core::ffi::c_uchar = 0;

    if ((*pRange).type_ as ::core::ffi::c_int) as u32 != FC_RANGE {
        ERR!("invalid format type %x\n", (*pRange).type_ as ::core::ffi::c_int);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        return core::ptr::null_mut();
    }

    base_type = (((*pRange).flags_type as ::core::ffi::c_int) & 0xf)
        as ::core::ffi::c_uchar;

    return NdrBaseTypeMarshall(
        pStubMsg,
        pMemory,
        core::ptr::addr_of_mut!(base_type) as PFORMAT_STRING,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrRangeUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    let pRange: *const NDR_RANGE = pFormat as *const NDR_RANGE;
    let mut base_type: u8 = 0;

    TRACE!("pStubMsg: %p, ppMemory: %p, type: 0x%02x, fMustAlloc: %s\n", pStubMsg, ppMemory, *pFormat as i32, if fMustAlloc != 0 { b"true\0".as_ptr() as *const i8 } else { b"false\0".as_ptr() as *const i8 });

    if ((*pRange).type_) as u32 != FC_RANGE {
        ERR!("invalid format type %x\n", (*pRange).type_ as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return core::ptr::null_mut();
    }
    base_type = (*pRange).flags_type & 0xf;

    TRACE!("base_type = 0x%02x, low_value = %ld, high_value = %ld\n", base_type as i32, (*pRange).low_value, (*pRange).high_value);

    match (base_type) as u32 {
        // FC_CHAR / FC_SMALL are SIGNED: the C had CHAR and UCHAR swapped between these two
        // arms, so a range like -10..10 rejected every negative value (Wine 8023acff).
        FC_CHAR | FC_SMALL => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<CHAR>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<CHAR>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<CHAR>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if (*((*pStubMsg).Buffer as *mut CHAR) as CHAR) < ((*pRange).low_value as CHAR)
                || (*((*pStubMsg).Buffer as *mut CHAR) as CHAR) > ((*pRange).high_value as CHAR)
            {
                ERR!("value exceeded bounds: %d, low: %d, high: %d\n", *((*pStubMsg).Buffer as *mut CHAR) as i32, (*pRange).low_value as CHAR as i32, (*pRange).high_value as CHAR as i32);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut CHAR) = *((*pStubMsg).Buffer as *mut CHAR) as CHAR;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<CHAR>() as usize as isize);
            TRACE!("value: 0x%02x\n", **ppMemory as i32);
        }
        FC_BYTE | FC_USMALL => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UCHAR>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UCHAR>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<UCHAR>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if (*((*pStubMsg).Buffer as *mut UCHAR) as UCHAR) < ((*pRange).low_value as UCHAR)
                || (*((*pStubMsg).Buffer as *mut UCHAR) as UCHAR) > ((*pRange).high_value as UCHAR)
            {
                ERR!("value exceeded bounds: %u, low: %u, high: %u\n", *((*pStubMsg).Buffer as *mut UCHAR) as i32, (*pRange).low_value as UCHAR as i32, (*pRange).high_value as UCHAR as i32);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut UCHAR) = *((*pStubMsg).Buffer as *mut UCHAR) as UCHAR;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<UCHAR>() as usize as isize);
            TRACE!("value: 0x%02x\n", **ppMemory as i32);
        }
        FC_WCHAR | FC_USHORT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<USHORT>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<USHORT>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if (*((*pStubMsg).Buffer as *mut USHORT) as USHORT) < ((*pRange).low_value as USHORT)
                || (*((*pStubMsg).Buffer as *mut USHORT) as USHORT) > ((*pRange).high_value as USHORT)
            {
                ERR!("value exceeded bounds: %u, low: %u, high: %u\n", *((*pStubMsg).Buffer as *mut USHORT) as i32, (*pRange).low_value as USHORT as i32, (*pRange).high_value as USHORT as i32);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut USHORT) = *((*pStubMsg).Buffer as *mut USHORT) as USHORT;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<USHORT>() as usize as isize);
            TRACE!("value: 0x%04x\n", **(ppMemory as *mut *mut USHORT) as i32);
        }
        FC_SHORT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<SHORT>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<SHORT>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<SHORT>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if (*((*pStubMsg).Buffer as *mut SHORT) as SHORT) < ((*pRange).low_value as SHORT)
                || (*((*pStubMsg).Buffer as *mut SHORT) as SHORT) > ((*pRange).high_value as SHORT)
            {
                ERR!("value exceeded bounds: %d, low: %d, high: %d\n", *((*pStubMsg).Buffer as *mut SHORT) as i32, (*pRange).low_value as SHORT as i32, (*pRange).high_value as SHORT as i32);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut SHORT) = *((*pStubMsg).Buffer as *mut SHORT) as SHORT;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<SHORT>() as usize as isize);
            TRACE!("value: 0x%04x\n", **(ppMemory as *mut *mut SHORT) as i32);
        }
        FC_LONG | FC_ENUM32 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<LONG>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<LONG>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<LONG>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if *((*pStubMsg).Buffer as *mut LONG) < (*pRange).low_value as LONG
                || *((*pStubMsg).Buffer as *mut LONG) > (*pRange).high_value as LONG
            {
                ERR!("value exceeded bounds: %ld, low: %ld, high: %ld\n", *((*pStubMsg).Buffer as *mut LONG), (*pRange).low_value as LONG, (*pRange).high_value as LONG);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut LONG) = *((*pStubMsg).Buffer as *mut LONG);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<LONG>() as usize as isize);
            TRACE!("value: 0x%08lx\n", **(ppMemory as *mut *mut ULONG));
        }
        FC_ULONG => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONG>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<ULONG>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<ULONG>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if *((*pStubMsg).Buffer as *mut ULONG) < (*pRange).low_value
                || *((*pStubMsg).Buffer as *mut ULONG) > (*pRange).high_value
            {
                ERR!("value exceeded bounds: %lu, low: %lu, high: %lu\n", *((*pStubMsg).Buffer as *mut ULONG), (*pRange).low_value, (*pRange).high_value);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut ULONG) = *((*pStubMsg).Buffer as *mut ULONG);
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<ULONG>() as usize as isize);
            TRACE!("value: 0x%08lx\n", **(ppMemory as *mut *mut ULONG));
        }
        FC_ENUM16 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as u32);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = 1;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UINT>() as SIZE_T) as *mut u8;
            }
            if (*pStubMsg).Buffer.offset(core::mem::size_of::<USHORT>() as usize as isize) > (*pStubMsg).BufferEnd {
                ERR!("buffer overflow - Buffer = %p, BufferEnd = %p\n", (*pStubMsg).Buffer, ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize));
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
            if (*((*pStubMsg).Buffer as *mut USHORT) as UINT) < ((*pRange).low_value as UINT)
                || (*((*pStubMsg).Buffer as *mut USHORT) as UINT) > ((*pRange).high_value as UINT)
            {
                ERR!("value exceeded bounds: %u, low: %u, high: %u\n", *((*pStubMsg).Buffer as *mut USHORT) as i32, (*pRange).low_value as UINT, (*pRange).high_value as UINT);
                RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
                return core::ptr::null_mut();
            }
            TRACE!("*ppMemory: %p\n", *ppMemory);
            **(ppMemory as *mut *mut UINT) = *((*pStubMsg).Buffer as *mut USHORT) as UINT;
            (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(core::mem::size_of::<USHORT>() as usize as isize);
            TRACE!("value: 0x%08x\n", **(ppMemory as *mut *mut UINT));
        }
        FC_FLOAT | FC_DOUBLE | FC_HYPER | _ => {
            ERR!("invalid range base type: 0x%02x\n", base_type as i32);
            RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        }
    }

    return core::ptr::null_mut();
}
unsafe extern "system" fn NdrRangeBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) {
    let pRange: *const NDR_RANGE = pFormat as *const NDR_RANGE as *const NDR_RANGE;
    let mut base_type: core::ffi::c_uchar = 0;

    if ((*pRange).type_) as u32 != FC_RANGE {
        ERR!("invalid format type %x\n", (*pRange).type_ as core::ffi::c_int);
        RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
    }
    base_type = (((*pRange).flags_type as core::ffi::c_int) & 0xf as core::ffi::c_int) as core::ffi::c_uchar;

    NdrBaseTypeBufferSize(pStubMsg, pMemory, core::ptr::addr_of_mut!(base_type) as PFORMAT_STRING);
}

unsafe extern "system" fn NdrRangeMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    let pRange: *const NDR_RANGE = pFormat as *const NDR_RANGE;
    let mut base_type: core::ffi::c_uchar = 0;

    if ((*pRange).type_) as u32 != FC_RANGE {
        ERR!("invalid format type %x\n", (*pRange).type_ as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
        return 0;
    }
    base_type = (*pRange).flags_type & 0xf;

    return NdrBaseTypeMemorySize(pStubMsg, core::ptr::addr_of_mut!(base_type) as PFORMAT_STRING);
}
unsafe extern "system" fn NdrRangeFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // TRACE("pStubMsg %p pMemory %p type 0x%02x\n", pStubMsg, pMemory, *pFormat);
}
unsafe extern "system" fn NdrBaseTypeMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    match (*pFormat as ::core::ffi::c_int) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<UCHAR>() as ULONG);
        }
        FC_WCHAR | FC_SHORT | FC_USHORT => {
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ULONG);
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<USHORT>() as ULONG);
        }
        FC_LONG | FC_ULONG | FC_ERROR_STATUS_T | FC_ENUM32 => {
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONG>() as ULONG);
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<ULONG>() as ULONG);
        }
        FC_FLOAT => {
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f32>() as ULONG);
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<f32>() as ULONG);
        }
        FC_DOUBLE => {
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f64>() as ULONG);
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<f64>() as ULONG);
        }
        FC_HYPER => {
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONGLONG>() as ULONG);
            copy_to_buffer(pStubMsg, pMemory as *const ::core::ffi::c_void, core::mem::size_of::<ULONGLONG>() as ULONG);
        }
        FC_ENUM16 => {
            let mut val: USHORT = *(pMemory as *mut UINT) as USHORT;
            /* only 16-bits on the wire, so do a sanity check */
            if *(pMemory as *mut UINT) > SHRT_MAX as UINT {
                RpcRaiseException((RPC_X_ENUM_VALUE_OUT_OF_RANGE) as RPC_STATUS);
            }
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ULONG);
            copy_to_buffer(pStubMsg, core::ptr::addr_of_mut!(val) as *const ::core::ffi::c_void, core::mem::size_of::<USHORT>() as ULONG);
        }
        FC_INT3264 | FC_UINT3264 => {
            let mut val: UINT = *(pMemory as *mut UINT_PTR) as UINT;
            align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UINT>() as ULONG);
            copy_to_buffer(pStubMsg, core::ptr::addr_of_mut!(val) as *const ::core::ffi::c_void, core::mem::size_of::<UINT>() as ULONG);
        }
        FC_IGNORE => {}
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", *pFormat as core::ffi::c_uint);
        }
    }

    /* FIXME: what is the correct return value? */
    core::ptr::null_mut()
}
unsafe extern "system" fn NdrBaseTypeUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    mut fMustAlloc: u8,
) -> *mut u8 {
    match (*pFormat as i32) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UCHAR>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<UCHAR>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UCHAR>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<UCHAR>() as ULONG);
            }
        }
        FC_WCHAR | FC_SHORT | FC_USHORT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<USHORT>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<USHORT>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<USHORT>() as ULONG);
            }
        }
        FC_LONG | FC_ULONG | FC_ERROR_STATUS_T | FC_ENUM32 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONG>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<ULONG>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<ULONG>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<ULONG>() as ULONG);
            }
        }
        FC_FLOAT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f32>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<f32>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<f32>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<f32>() as ULONG);
            }
        }
        FC_DOUBLE => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f64>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<f64>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<f64>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<f64>() as ULONG);
            }
        }
        FC_HYPER => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONGLONG>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                *ppMemory = (*pStubMsg).Buffer;
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_buffer_increment(pStubMsg, core::mem::size_of::<ULONGLONG>() as ULONG);
            } else {
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<ULONGLONG>() as SIZE_T) as *mut u8;
                }
                TRACE!("*ppMemory: %p\n", *ppMemory);
                safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<ULONGLONG>() as ULONG);
            }
        }
        FC_ENUM16 => {
            let mut val: USHORT = 0;
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            if fMustAlloc == 0 && (*ppMemory).is_null() {
                fMustAlloc = TRUE as u8;
            }
            if fMustAlloc != 0 {
                *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UINT>() as SIZE_T) as *mut u8;
            }
            safe_copy_from_buffer(pStubMsg, core::ptr::addr_of_mut!(val) as *mut ::core::ffi::c_void, core::mem::size_of::<USHORT>() as ULONG);
            /* 16-bits on the wire, but int in memory */
            **(ppMemory as *mut *mut UINT) = val as UINT;
        }
        FC_INT3264 => {
            if core::mem::size_of::<INT_PTR>() == core::mem::size_of::<INT>() {
                align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<INT>() as ::core::ffi::c_uint);
                if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                    *ppMemory = (*pStubMsg).Buffer;
                    TRACE!("*ppMemory: %p\n", *ppMemory);
                    safe_buffer_increment(pStubMsg, core::mem::size_of::<INT>() as ULONG);
                } else {
                    if fMustAlloc != 0 {
                        *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<INT>() as SIZE_T) as *mut u8;
                    }
                    TRACE!("*ppMemory: %p\n", *ppMemory);
                    safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<INT>() as ULONG);
                }
            } else {
                let mut val: INT = 0;
                align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<INT>() as ::core::ffi::c_uint);
                if fMustAlloc == 0 && (*ppMemory).is_null() {
                    fMustAlloc = TRUE as u8;
                }
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<INT_PTR>() as SIZE_T) as *mut u8;
                }
                safe_copy_from_buffer(pStubMsg, core::ptr::addr_of_mut!(val) as *mut ::core::ffi::c_void, core::mem::size_of::<INT>() as ULONG);
                **(ppMemory as *mut *mut INT_PTR) = val as INT_PTR;
            }
        }
        FC_UINT3264 => {
            if core::mem::size_of::<UINT_PTR>() == core::mem::size_of::<UINT>() {
                align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UINT>() as ::core::ffi::c_uint);
                if fMustAlloc == 0 && (*pStubMsg).IsClient == 0 && (*ppMemory).is_null() {
                    *ppMemory = (*pStubMsg).Buffer;
                    TRACE!("*ppMemory: %p\n", *ppMemory);
                    safe_buffer_increment(pStubMsg, core::mem::size_of::<UINT>() as ULONG);
                } else {
                    if fMustAlloc != 0 {
                        *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UINT>() as SIZE_T) as *mut u8;
                    }
                    TRACE!("*ppMemory: %p\n", *ppMemory);
                    safe_copy_from_buffer(pStubMsg, *ppMemory as *mut ::core::ffi::c_void, core::mem::size_of::<UINT>() as ULONG);
                }
            } else {
                let mut val: UINT = 0;
                align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UINT>() as ::core::ffi::c_uint);
                if fMustAlloc == 0 && (*ppMemory).is_null() {
                    fMustAlloc = TRUE as u8;
                }
                if fMustAlloc != 0 {
                    *ppMemory = NdrAllocate(pStubMsg, core::mem::size_of::<UINT_PTR>() as SIZE_T) as *mut u8;
                }
                safe_copy_from_buffer(pStubMsg, core::ptr::addr_of_mut!(val) as *mut ::core::ffi::c_void, core::mem::size_of::<UINT>() as ULONG);
                **(ppMemory as *mut *mut UINT_PTR) = val as UINT_PTR;
            }
        }
        FC_IGNORE => {}
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", *pFormat as core::ffi::c_uint);
        }
    }

    /* FIXME: what is the correct return value? */

    return core::ptr::null_mut();
}

unsafe extern "system" fn NdrBaseTypeBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    match (*pFormat) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            safe_buffer_length_increment(pStubMsg, core::mem::size_of::<UCHAR>() as ULONG);
        }
        FC_WCHAR | FC_SHORT | FC_USHORT | FC_ENUM16 => {
            align_length(&raw mut (*pStubMsg).BufferLength, core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, core::mem::size_of::<USHORT>() as ULONG);
        }
        FC_LONG | FC_ULONG | FC_ENUM32 | FC_INT3264 | FC_UINT3264 => {
            align_length(&raw mut (*pStubMsg).BufferLength, ::core::mem::size_of::<ULONG>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, ::core::mem::size_of::<ULONG>() as ULONG);
        }
        FC_FLOAT => {
            align_length(&raw mut (*pStubMsg).BufferLength, ::core::mem::size_of::<f32>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, ::core::mem::size_of::<f32>() as ULONG);
        }
        FC_DOUBLE => {
            align_length(&raw mut (*pStubMsg).BufferLength, ::core::mem::size_of::<f64>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, ::core::mem::size_of::<f64>() as ULONG);
        }
        FC_HYPER => {
            align_length(&raw mut (*pStubMsg).BufferLength, core::mem::size_of::<ULONGLONG>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, core::mem::size_of::<ULONGLONG>() as ULONG);
        }
        FC_ERROR_STATUS_T => {
            align_length(&raw mut (*pStubMsg).BufferLength, ::core::mem::size_of::<error_status_t>() as ::core::ffi::c_uint);
            safe_buffer_length_increment(pStubMsg, ::core::mem::size_of::<error_status_t>() as ULONG);
        }
        FC_IGNORE => {}
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", *pFormat as core::ffi::c_uint);
        }
    }
}

unsafe extern "system" fn NdrBaseTypeMemorySize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> ULONG {
    match (*pFormat as i32) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            safe_buffer_increment(pStubMsg, core::mem::size_of::<UCHAR>() as ULONG);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<UCHAR>() as ULONG);
            return core::mem::size_of::<UCHAR>() as ULONG;
        }
        FC_WCHAR | FC_SHORT | FC_USHORT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<USHORT>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<USHORT>() as ULONG);
            return core::mem::size_of::<USHORT>() as ULONG;
        }
        FC_LONG | FC_ULONG | FC_ENUM32 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONG>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<ULONG>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<ULONG>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<ULONG>() as ULONG);
            return core::mem::size_of::<ULONG>() as ULONG;
        }
        FC_FLOAT => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f32>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<f32>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<f32>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<f32>() as ULONG);
            return core::mem::size_of::<f32>() as ULONG;
        }
        FC_DOUBLE => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<f64>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<f64>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<f64>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<f64>() as ULONG);
            return core::mem::size_of::<f64>() as ULONG;
        }
        FC_HYPER => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<ULONGLONG>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<ULONGLONG>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<ULONGLONG>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<ULONGLONG>() as ULONG);
            return core::mem::size_of::<ULONGLONG>() as ULONG;
        }
        FC_ERROR_STATUS_T => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<error_status_t>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<error_status_t>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<error_status_t>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<error_status_t>() as ULONG);
            return core::mem::size_of::<error_status_t>() as ULONG;
        }
        FC_ENUM16 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<USHORT>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<USHORT>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<UINT>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<UINT>() as ULONG);
            return core::mem::size_of::<UINT>() as ULONG;
        }
        FC_INT3264 | FC_UINT3264 => {
            align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), core::mem::size_of::<UINT>() as ::core::ffi::c_uint);
            safe_buffer_increment(pStubMsg, core::mem::size_of::<UINT>() as ULONG);
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<UINT_PTR>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<UINT_PTR>() as ULONG);
            return core::mem::size_of::<UINT_PTR>() as ULONG;
        }
        FC_IGNORE => {
            align_length(core::ptr::addr_of_mut!((*pStubMsg).MemorySize), core::mem::size_of::<*mut core::ffi::c_void>() as ::core::ffi::c_uint);
            (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(core::mem::size_of::<*mut core::ffi::c_void>() as ULONG);
            return core::mem::size_of::<*mut core::ffi::c_void>() as ULONG;
        }
        _ => {
            FIXME!("Unhandled base type: 0x%02x\n", *pFormat as core::ffi::c_uint);
            return 0;
        }
    };
}
unsafe extern "system" fn NdrBaseTypeFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // TRACE("pStubMsg %p pMemory %p type 0x%02x\n", pStubMsg, pMemory, *pFormat);
}

unsafe extern "system" fn NdrContextHandleBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    if (*pFormat) as u32 != FC_BIND_CONTEXT {
        ERR!("invalid format type %x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
    }
    align_length(core::ptr::addr_of_mut!((*pStubMsg).BufferLength), 4);
    safe_buffer_length_increment(pStubMsg, 20 as ULONG); // cbNDRContext
}
unsafe extern "system" fn NdrContextHandleMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) -> *mut u8 {
    if (*pFormat) as u32 != FC_BIND_CONTEXT {
        ERR!("invalid format type %x\n", *pFormat as i32);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
    }

    if (*pStubMsg).IsClient != 0 {
        if (*pFormat.add(1 as usize) as i32 & (HANDLE_PARAM_IS_VIA_PTR as i32)) != 0 {
            NdrClientContextMarshall(
                pStubMsg,
                *(pMemory as *mut NDR_CCONTEXT),
                (FALSE as i32),
            );
        } else {
            NdrClientContextMarshall(pStubMsg, pMemory as NDR_CCONTEXT, (FALSE as i32));
        }
    } else {
        let mut ctxt: NDR_SCONTEXT = (pMemory as ULONG_PTR).wrapping_sub(
            core::mem::offset_of!(_NDR_SCONTEXT, userContext) as ULONG_PTR,
        ) as NDR_SCONTEXT;
        let mut rundown: NDR_RUNDOWN = *(*(*pStubMsg).StubDesc)
            .apfnNdrRundownRoutines
            .offset(*pFormat.add(2 as usize) as isize);
        NdrServerContextNewMarshall(pStubMsg, ctxt, rundown, pFormat);
    }

    core::ptr::null_mut()
}
unsafe extern "system" fn NdrContextHandleUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut u8,
    pFormat: PFORMAT_STRING,
    fMustAlloc: u8,
) -> *mut u8 {
    if (*pFormat) as u32 != FC_BIND_CONTEXT {
        ERR!("invalid format type %x\n", *pFormat as core::ffi::c_uint);
        RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
    }

    if (*pStubMsg).IsClient != 0 {
        let mut ccontext: *mut NDR_CCONTEXT = core::ptr::null_mut();
        if (*pFormat.add(1 as usize) as i32) & (HANDLE_PARAM_IS_VIA_PTR as i32) != 0 {
            ccontext = *(ppMemory as *mut *mut NDR_CCONTEXT);
        } else {
            ccontext = ppMemory as *mut NDR_CCONTEXT;
        }
        /* [out]-only or [ret] param */
        if ((*pFormat.add(1 as usize) as i32)
            & ((HANDLE_PARAM_IS_IN | HANDLE_PARAM_IS_OUT) as i32))
            == (HANDLE_PARAM_IS_OUT as i32)
        {
            *ccontext = core::ptr::null_mut();
        }
        NdrClientContextUnmarshall(pStubMsg, ccontext, (*(*pStubMsg).RpcMsg).Handle);
    } else {
        let mut ctxt: NDR_SCONTEXT = core::ptr::null_mut();
        ctxt = NdrServerContextNewUnmarshall(pStubMsg, pFormat);
        if (*pFormat.add(1 as usize) as i32) & (HANDLE_PARAM_IS_VIA_PTR as i32) != 0 {
            // `*(void **)ppMemory = NDRSContextValue(ctxt)`: the ADDRESS of userContext, so a
            // routine taking the handle by pointer (LsarClose(&h)) updates the server's copy.
            *(ppMemory as *mut *mut core::ffi::c_void) = NDRSContextValue!(ctxt) as *mut core::ffi::c_void;
        } else {
            *(ppMemory as *mut *mut core::ffi::c_void) =
                *(NDRSContextValue!(ctxt) as *const *mut core::ffi::c_void);
        }
    }

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn NdrClientContextMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ContextHandle: NDR_CCONTEXT,
    fCheck: i32,
) {
    TRACE!("(%p, %p, %d)\n", pStubMsg, ContextHandle, fCheck);

    align_pointer_clear(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);

    if (*pStubMsg).Buffer.offset(cbNDRContext as isize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize)
    {
        ERR!(
            "buffer overflow - Buffer = %p, BufferEnd = %p\n",
            (*pStubMsg).Buffer,
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize)
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    /* FIXME: what does fCheck do? */
    NDRCContextMarshall(
        ContextHandle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
    );

    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(cbNDRContext as isize);
}

#[no_mangle]
pub unsafe extern "system" fn NdrClientContextUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pContextHandle: *mut NDR_CCONTEXT,
    BindHandle: RPC_BINDING_HANDLE,
) {
    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);

    if (*pStubMsg).Buffer.offset(cbNDRContext as isize) > (*pStubMsg).BufferEnd {
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    NDRCContextUnmarshall(
        pContextHandle,
        BindHandle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
        (*(*pStubMsg).RpcMsg).DataRepresentation,
    );

    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(cbNDRContext as isize);
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerContextMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ContextHandle: NDR_SCONTEXT,
    RundownRoutine: NDR_RUNDOWN,
) {
    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);

    if (*pStubMsg).Buffer.add(cbNDRContext as usize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
    {
        ERR!(
            "buffer overflow - Buffer = %p, BufferEnd = %p\n",
            (*pStubMsg).Buffer,
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    NDRSContextMarshall2(
        (*(*pStubMsg).RpcMsg).Handle,
        ContextHandle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
        RundownRoutine,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS,
    );
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(cbNDRContext as usize);
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerContextUnmarshall(pStubMsg: PMIDL_STUB_MESSAGE) -> NDR_SCONTEXT {
    let mut ContextHandle: NDR_SCONTEXT = core::ptr::null_mut();

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4 as u32);

    if (*pStubMsg).Buffer.add(cbNDRContext as usize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
    {
        ERR!(
            "buffer overflow - Buffer = %p, BufferEnd = %p\n",
            (*pStubMsg).Buffer,
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
        );
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    ContextHandle = NDRSContextUnmarshall2(
        (*(*pStubMsg).RpcMsg).Handle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
        (*(*pStubMsg).RpcMsg).DataRepresentation,
        core::ptr::null_mut(),
        RPC_CONTEXT_HANDLE_DEFAULT_FLAGS as ULONG,
    );
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(cbNDRContext as usize);

    return ContextHandle;
}

#[no_mangle]
pub unsafe extern "system" fn NdrContextHandleSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    // FIXME("(%p, %p, %p): stub\n", pStubMsg, pMemory, pFormat);
}

#[no_mangle]
pub unsafe extern "system" fn NdrContextHandleInitialize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> NDR_SCONTEXT {
    let mut if_id: *mut RPC_SYNTAX_IDENTIFIER = core::ptr::null_mut();
    let mut flags: ULONG = RPC_CONTEXT_HANDLE_DEFAULT_FLAGS;

    if ((*pFormat.offset(1 as isize)) as ULONG & (NDR_CONTEXT_HANDLE_SERIALIZE)) != 0 {
        flags |= RPC_CONTEXT_HANDLE_SERIALIZE;
    }
    if ((*pFormat.offset(1 as isize)) as ULONG & (NDR_CONTEXT_HANDLE_NOSERIALIZE)) != 0 {
        flags |= RPC_CONTEXT_HANDLE_DONT_SERIALIZE;
    }
    if ((*pFormat.offset(1 as isize)) as ULONG & (NDR_STRICT_CONTEXT_HANDLE)) != 0 {
        let mut sif: *mut RPC_SERVER_INTERFACE =
            (*(*pStubMsg).StubDesc).RpcInterfaceInformation as *mut RPC_SERVER_INTERFACE;
        if_id = &raw mut (*sif).InterfaceId;
    }

    return NDRSContextUnmarshall2(
        (*(*pStubMsg).RpcMsg).Handle,
        core::ptr::null_mut(),
        (*(*pStubMsg).RpcMsg).DataRepresentation,
        if_id as *mut core::ffi::c_void,
        flags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerContextNewMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ContextHandle: NDR_SCONTEXT,
    RundownRoutine: NDR_RUNDOWN,
    pFormat: PFORMAT_STRING,
) {
    let mut if_id: *mut RPC_SYNTAX_IDENTIFIER = core::ptr::null_mut();
    let mut flags: ULONG = RPC_CONTEXT_HANDLE_DEFAULT_FLAGS;

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);

    if (*pStubMsg).Buffer.offset(cbNDRContext as isize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize)
    {
        ERR!(
            "buffer overflow - Buffer = %p, BufferEnd = %p\n",
            (*pStubMsg).Buffer,
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).offset((*pStubMsg).BufferLength as isize)
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    if *pFormat.offset(1 as isize) & (NDR_CONTEXT_HANDLE_SERIALIZE as u8) != 0 {
        flags |= RPC_CONTEXT_HANDLE_SERIALIZE;
    }
    if *pFormat.offset(1 as isize) & (NDR_CONTEXT_HANDLE_NOSERIALIZE as u8) != 0 {
        flags |= RPC_CONTEXT_HANDLE_DONT_SERIALIZE;
    }
    if *pFormat.offset(1 as isize) & (NDR_STRICT_CONTEXT_HANDLE as u8) != 0 {
        let sif: *mut RPC_SERVER_INTERFACE =
            (*(*pStubMsg).StubDesc).RpcInterfaceInformation as *mut RPC_SERVER_INTERFACE;
        if_id = core::ptr::addr_of_mut!((*sif).InterfaceId);
    }

    NDRSContextMarshall2(
        (*(*pStubMsg).RpcMsg).Handle,
        ContextHandle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
        RundownRoutine,
        if_id as *mut core::ffi::c_void,
        flags,
    );
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(cbNDRContext as isize);
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerContextNewUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
) -> NDR_SCONTEXT {
    let mut ContextHandle: NDR_SCONTEXT = core::ptr::null_mut();
    let mut if_id: *mut RPC_SYNTAX_IDENTIFIER = core::ptr::null_mut();
    let mut flags: ULONG = RPC_CONTEXT_HANDLE_DEFAULT_FLAGS as ULONG;

    align_pointer(core::ptr::addr_of_mut!((*pStubMsg).Buffer), 4);

    if (*pStubMsg).Buffer.add(cbNDRContext as usize)
        > ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
    {
        ERR!(
            "buffer overflow - Buffer = %p, BufferEnd = %p\n",
            (*pStubMsg).Buffer,
            ((*(*pStubMsg).RpcMsg).Buffer as *mut u8).add((*pStubMsg).BufferLength as usize)
        );
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    if ((*pFormat.add(1 as usize) as u32) & (NDR_CONTEXT_HANDLE_SERIALIZE as u32)) != 0 {
        flags |= RPC_CONTEXT_HANDLE_SERIALIZE as ULONG;
    }
    if ((*pFormat.add(1 as usize) as u32) & (NDR_CONTEXT_HANDLE_NOSERIALIZE as u32)) != 0 {
        flags |= RPC_CONTEXT_HANDLE_DONT_SERIALIZE as ULONG;
    }
    if ((*pFormat.add(1 as usize) as u32) & (NDR_STRICT_CONTEXT_HANDLE as u32)) != 0 {
        let sif: *mut RPC_SERVER_INTERFACE =
            (*(*pStubMsg).StubDesc).RpcInterfaceInformation as *mut RPC_SERVER_INTERFACE;
        if_id = core::ptr::addr_of_mut!((*sif).InterfaceId);
    }

    ContextHandle = NDRSContextUnmarshall2(
        (*(*pStubMsg).RpcMsg).Handle,
        (*pStubMsg).Buffer as *mut core::ffi::c_void,
        (*(*pStubMsg).RpcMsg).DataRepresentation,
        if_id as *mut core::ffi::c_void,
        flags,
    );
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.add(cbNDRContext as usize);

    return ContextHandle;
}

#[no_mangle]
pub unsafe extern "system" fn NdrCorrelationInitialize(pStubMsg: PMIDL_STUB_MESSAGE, pMemory: LPVOID, CacheSize: ULONG, Flags: ULONG) {
    if (*pStubMsg).CorrDespIncrement == 0 {
        (*pStubMsg).CorrDespIncrement = 2; /* size of the normal (non-range) /robust payload */
    }

    (*pStubMsg).set_fHasNewCorrDesc(TRUE);
    (*pStubMsg).pCorrInfo = pMemory as PNDR_CORRELATION_INFO;
}

#[no_mangle]
pub unsafe extern "system" fn NdrCorrelationPass(pStubMsg: PMIDL_STUB_MESSAGE) {
    // FIXME("(%p): stub\n", pStubMsg);
}

#[no_mangle]
pub unsafe extern "system" fn NdrCorrelationFree(pStubMsg: PMIDL_STUB_MESSAGE) {}
