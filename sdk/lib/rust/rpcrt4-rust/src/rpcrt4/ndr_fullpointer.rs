use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerXlatInit(
    mut NumberOfPointers: ULONG,
    mut XlatSide: XLAT_SIDE,
) -> PFULL_PTR_XLAT_TABLES {
    let mut NumberOfBuckets: ULONG = 0;
    let mut pXlatTables: *mut FULL_PTR_XLAT_TABLES = malloc(
        ::core::mem::size_of::<FULL_PTR_XLAT_TABLES>() as size_t,
    ) as *mut FULL_PTR_XLAT_TABLES;
    WINE_TRACE!("(%ld, %d)\n", NumberOfPointers, XlatSide as ::core::ffi::c_uint);
    if NumberOfPointers == 0 {
        NumberOfPointers = 512 as ULONG;
    }
    NumberOfBuckets = (NumberOfPointers.wrapping_add(3 as ULONG)
        & !(3 as ULONG))
        .wrapping_sub(1 as ULONG);
    (*pXlatTables).RefIdToPointer.XlatTable = calloc(
        (NumberOfPointers as size_t) as _,
        (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t) as _,
    ) as *mut *mut ::core::ffi::c_void;
    (*pXlatTables).RefIdToPointer.StateTable = calloc(
        (NumberOfPointers as size_t) as _,
        (::core::mem::size_of::<::core::ffi::c_uchar>() as size_t) as _,
    ) as *mut ::core::ffi::c_uchar;
    (*pXlatTables).RefIdToPointer.NumberOfEntries = NumberOfPointers;
    WINE_TRACE!("NumberOfBuckets = %ld\n", NumberOfBuckets);
    (*pXlatTables).PointerToRefId.XlatTable = calloc(
        (NumberOfBuckets as size_t) as _,
        (::core::mem::size_of::<*mut FULL_PTR_TO_REFID_ELEMENT>() as size_t) as _,
    ) as *mut PFULL_PTR_TO_REFID_ELEMENT;
    (*pXlatTables).PointerToRefId.NumberOfBuckets = NumberOfBuckets;
    (*pXlatTables).PointerToRefId.HashMask =
        NumberOfBuckets.wrapping_sub(1 as ULONG);
    (*pXlatTables).NextRefId = 1 as ULONG;
    (*pXlatTables).XlatSide = XlatSide;
    return pXlatTables as PFULL_PTR_XLAT_TABLES;
}

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerXlatFree(pXlatTables: PFULL_PTR_XLAT_TABLES) {
    let mut i: ULONG;

    /* free the entries in the table */
    i = 0;
    while i < (*pXlatTables).PointerToRefId.NumberOfBuckets {
        let mut XlatTableEntry: PFULL_PTR_TO_REFID_ELEMENT;
        XlatTableEntry = *(*pXlatTables).PointerToRefId.XlatTable.offset(i as isize);
        while !XlatTableEntry.is_null() {
            let Next: PFULL_PTR_TO_REFID_ELEMENT = (*XlatTableEntry).Next;
            free(XlatTableEntry as *mut core::ffi::c_void);
            XlatTableEntry = Next;
        }
        i = i.wrapping_add(1);
    }

    free((*pXlatTables).RefIdToPointer.XlatTable as *mut core::ffi::c_void);
    free((*pXlatTables).RefIdToPointer.StateTable as *mut core::ffi::c_void);
    free((*pXlatTables).PointerToRefId.XlatTable as *mut core::ffi::c_void);

    free(pXlatTables as *mut core::ffi::c_void);
}

unsafe extern "C" fn expand_pointer_table_if_necessary(pXlatTables: PFULL_PTR_XLAT_TABLES, RefId: ULONG) {
    if RefId >= (*pXlatTables).RefIdToPointer.NumberOfEntries {
        let mut ptrNew: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        if false {
            (*pXlatTables).RefIdToPointer.XlatTable = realloc(
                (*pXlatTables).RefIdToPointer.XlatTable as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    .wrapping_mul(RefId as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_void;
            (*pXlatTables).RefIdToPointer.StateTable = realloc(
                (*pXlatTables).RefIdToPointer.StateTable as *mut ::core::ffi::c_void,
                RefId.wrapping_mul(2) as size_t,
            ) as *mut ::core::ffi::c_uchar;
        }
        ptrNew = realloc(
            (*pXlatTables).RefIdToPointer.XlatTable as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                .wrapping_mul(RefId as size_t)
                .wrapping_mul(2 as size_t),
        );
        if ptrNew.is_null() {
            ERR!(
                "Couldn't reallocate RefIdToPointer.XlatTable from %lu to %lu entries\n",
                (*pXlatTables).RefIdToPointer.NumberOfEntries,
                RefId.wrapping_mul(2)
            );
            free((*pXlatTables).RefIdToPointer.XlatTable as *mut ::core::ffi::c_void);
        }
        (*pXlatTables).RefIdToPointer.XlatTable = ptrNew as *mut *mut ::core::ffi::c_void;
        if !ptrNew.is_null() {
            ptrNew = realloc(
                (*pXlatTables).RefIdToPointer.StateTable as *mut ::core::ffi::c_void,
                RefId.wrapping_mul(2) as size_t,
            );
            if ptrNew.is_null() {
                ERR!(
                    "Couldn't reallocate RefIdToPointer.StateTable from %lu to %lu entries\n",
                    (*pXlatTables).RefIdToPointer.NumberOfEntries,
                    RefId.wrapping_mul(2)
                );
                free((*pXlatTables).RefIdToPointer.StateTable as *mut ::core::ffi::c_void);
            }
            (*pXlatTables).RefIdToPointer.StateTable = ptrNew as *mut ::core::ffi::c_uchar;
        }
        if (*pXlatTables).RefIdToPointer.XlatTable.is_null()
            || (*pXlatTables).RefIdToPointer.StateTable.is_null()
        {
            free((*pXlatTables).RefIdToPointer.XlatTable as *mut ::core::ffi::c_void);
            free((*pXlatTables).RefIdToPointer.StateTable as *mut ::core::ffi::c_void);
            (*pXlatTables).RefIdToPointer.XlatTable =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
            (*pXlatTables).RefIdToPointer.StateTable =
                ::core::ptr::null_mut::<::core::ffi::c_uchar>();
            (*pXlatTables).RefIdToPointer.NumberOfEntries = 0 as ULONG;
            return;
        }
        memset(
            (*pXlatTables)
                .RefIdToPointer
                .XlatTable
                .offset((*pXlatTables).RefIdToPointer.NumberOfEntries as isize)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (RefId
                .wrapping_mul(2)
                .wrapping_sub((*pXlatTables).RefIdToPointer.NumberOfEntries)
                as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        );
        memset(
            (*pXlatTables)
                .RefIdToPointer
                .StateTable
                .offset((*pXlatTables).RefIdToPointer.NumberOfEntries as isize)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            RefId
                .wrapping_mul(2)
                .wrapping_sub((*pXlatTables).RefIdToPointer.NumberOfEntries) as size_t,
        );
        (*pXlatTables).RefIdToPointer.NumberOfEntries = RefId.wrapping_mul(2);
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerQueryPointer(
    pXlatTables: PFULL_PTR_XLAT_TABLES,
    mut pPointer: *mut ::core::ffi::c_void,
    QueryType: ::core::ffi::c_uchar,
    pRefId: *mut ULONG,
) -> ::core::ffi::c_int {
    let mut Hash: ULONG = 0;
    let mut i: ::core::ffi::c_uint;
    let mut XlatTableEntry: PFULL_PTR_TO_REFID_ELEMENT = core::ptr::null_mut();

    if pPointer.is_null() {
        *pRefId = 0;
        return 1;
    }

    /* simple hashing algorithm, don't know whether it matches native */
    i = 0;
    while (i as usize) < ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize {
        Hash = Hash.wrapping_mul(3)
            ^ *(core::ptr::addr_of_mut!(pPointer) as *mut ::core::ffi::c_uchar).offset(i as isize)
                as ULONG;
        i = i.wrapping_add(1);
    }

    XlatTableEntry = *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize);
    while !XlatTableEntry.is_null() {
        if pPointer == (*XlatTableEntry).Pointer {
            *pRefId = (*XlatTableEntry).RefId;
            if (*XlatTableEntry).State as ::core::ffi::c_int & QueryType as ::core::ffi::c_int != 0
            {
                return 1;
            }
            (*XlatTableEntry).State = ((*XlatTableEntry).State as ::core::ffi::c_int
                | QueryType as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
            return 0;
        }
        XlatTableEntry = (*XlatTableEntry).Next as PFULL_PTR_TO_REFID_ELEMENT;
    }

    XlatTableEntry = malloc(
        ::core::mem::size_of::<_FULL_PTR_TO_REFID_ELEMENT>() as size_t,
    ) as PFULL_PTR_TO_REFID_ELEMENT;
    (*XlatTableEntry).Next = *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize)
        as *mut _FULL_PTR_TO_REFID_ELEMENT;
    (*XlatTableEntry).Pointer = pPointer;
    let fresh15 = (*pXlatTables).NextRefId;
    (*pXlatTables).NextRefId = (*pXlatTables).NextRefId.wrapping_add(1);
    *pRefId = fresh15;
    (*XlatTableEntry).RefId = *pRefId;
    (*XlatTableEntry).State = QueryType;
    *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize) = XlatTableEntry;

    /* insert pointer into mapping table */
    expand_pointer_table_if_necessary(pXlatTables, (*XlatTableEntry).RefId);
    if (*pXlatTables).RefIdToPointer.NumberOfEntries > (*XlatTableEntry).RefId {
        *(*pXlatTables)
            .RefIdToPointer
            .XlatTable
            .offset((*XlatTableEntry).RefId as isize) = pPointer;
        *(*pXlatTables)
            .RefIdToPointer
            .StateTable
            .offset((*XlatTableEntry).RefId as isize) = QueryType;
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerQueryRefId(
    pXlatTables: PFULL_PTR_XLAT_TABLES,
    RefId: ULONG,
    QueryType: ::core::ffi::c_uchar,
    ppPointer: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    TRACE!(
        "(%p, 0x%lx, %d, %p)\n",
        pXlatTables,
        RefId,
        QueryType as ::core::ffi::c_int,
        ppPointer
    );

    if RefId == 0 {
        return 1;
    }

    expand_pointer_table_if_necessary(pXlatTables, RefId);

    (*pXlatTables).NextRefId = max!(RefId + 1, (*pXlatTables).NextRefId);

    if (*pXlatTables).RefIdToPointer.NumberOfEntries > RefId {
        *ppPointer = *(*pXlatTables)
            .RefIdToPointer
            .XlatTable
            .offset(RefId as isize);
        if QueryType != 0 {
            if *(*pXlatTables)
                .RefIdToPointer
                .StateTable
                .offset(RefId as isize)
                & QueryType
                != 0
            {
                return 1;
            }
            *(*pXlatTables)
                .RefIdToPointer
                .StateTable
                .offset(RefId as isize) |= QueryType;
            return 0;
        } else {
            return 0;
        }
    }
    *ppPointer = core::ptr::null_mut();
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerInsertRefId(
    mut pXlatTables: PFULL_PTR_XLAT_TABLES,
    mut RefId: ULONG,
    mut pPointer: *mut ::core::ffi::c_void,
) {
    let mut Hash: ULONG = 0 as ULONG;
    let mut i: ::core::ffi::c_uint = 0;
    let mut XlatTableEntry: PFULL_PTR_TO_REFID_ELEMENT =
        ::core::ptr::null_mut::<_FULL_PTR_TO_REFID_ELEMENT>();
    WINE_TRACE!("(%p, 0x%lx, %p)\n", pXlatTables, RefId, pPointer);
    /* simple hashing algorithm, don't know whether it matches native */
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize {
        Hash = Hash.wrapping_mul(3 as ULONG)
            ^ *(core::ptr::addr_of_mut!(pPointer) as *mut ::core::ffi::c_uchar).offset(i as isize)
                as ULONG;
        i = i.wrapping_add(1);
    }
    XlatTableEntry = malloc(
        ::core::mem::size_of::<_FULL_PTR_TO_REFID_ELEMENT>() as size_t,
    ) as PFULL_PTR_TO_REFID_ELEMENT;
    (*XlatTableEntry).Next = *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize)
        as *mut _FULL_PTR_TO_REFID_ELEMENT;
    (*XlatTableEntry).Pointer = pPointer;
    (*XlatTableEntry).RefId = RefId;
    (*XlatTableEntry).State = 0 as ::core::ffi::c_uchar;
    *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize) = XlatTableEntry;

    /* insert pointer into mapping table */
    expand_pointer_table_if_necessary(pXlatTables, RefId);
    if (*pXlatTables).RefIdToPointer.NumberOfEntries > RefId {
        *(*pXlatTables)
            .RefIdToPointer
            .XlatTable
            .offset((*XlatTableEntry).RefId as isize) = pPointer;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NdrFullPointerFree(pXlatTables: PFULL_PTR_XLAT_TABLES, mut Pointer: *mut c_void) -> i32 {
    let mut Hash: ULONG = 0;
    let mut i: u32;
    let mut XlatTableEntry: PFULL_PTR_TO_REFID_ELEMENT = core::ptr::null_mut();
    let mut RefId: ULONG = 0;

    WINE_TRACE!("(%p, %p)\n", pXlatTables, Pointer);

    if Pointer.is_null() {
        return 1;
    }

    /* simple hashing algorithm, don't know whether it matches native */
    i = 0;
    while (i as usize) < core::mem::size_of::<*mut c_void>() {
        Hash = Hash.wrapping_mul(3)
            ^ *(core::ptr::addr_of_mut!(Pointer) as *mut u8).offset(i as isize) as ULONG;
        i = i.wrapping_add(1);
    }

    XlatTableEntry = *(*pXlatTables)
        .PointerToRefId
        .XlatTable
        .offset((Hash & (*pXlatTables).PointerToRefId.HashMask) as isize);
    while !XlatTableEntry.is_null() {
        if Pointer == (*XlatTableEntry).Pointer {
            if (*XlatTableEntry).State as i32 & 0x20 != 0 {
                return 0;
            }
            (*XlatTableEntry).State =
                ((*XlatTableEntry).State as i32 | 0x20) as u8;
            RefId = (*XlatTableEntry).RefId;
            break;
        } else {
            XlatTableEntry = (*XlatTableEntry).Next as PFULL_PTR_TO_REFID_ELEMENT;
        }
    }

    if XlatTableEntry.is_null() {
        return 0;
    }

    if (*pXlatTables).RefIdToPointer.NumberOfEntries > RefId {
        let st: *mut u8 = (*pXlatTables).RefIdToPointer.StateTable.offset(RefId as isize);
        *st = (*st as i32 | 0x20) as u8;
        return 1;
    }

    return 0;
}
