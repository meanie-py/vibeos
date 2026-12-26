use ntkrnl_sys::token::{with_token, BelowDispatch, RunToken};
use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::mm::*;
use ntkrnl_sys::ex::*;

use ntkrnl_sys::ddk::{
    CLONG, PBASE_MCB, PLARGE_MCB, PLONGLONG, PRTL_GENERIC_TABLE,
    NPAGED_LOOKASIDE_LIST, _PAGED_LOOKASIDE_LIST,
    RtlDeleteElementGenericTable, RtlEnumerateGenericTable,
    RtlGetElementGenericTable, RtlInitializeGenericTable,
    RtlInsertElementGenericTable, RtlLookupElementGenericTable,
    RtlNumberGenericTableElements,
    ExInitializeNPagedLookasideList, ExInitializePagedLookasideList,
    RTL_GENERIC_COMPARE_RESULTS, RTL_GENERIC_TABLE,
    _RTL_GENERIC_COMPARE_RESULTS_GenericEqual,
    _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan,
    _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan,
};
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

extern "system" {
    fn ExAllocateFromPagedLookasideList(Lookaside: *mut ntkrnl_sys::ddk::_PAGED_LOOKASIDE_LIST) -> PVOID;
    fn ExFreeToPagedLookasideList(Lookaside: *mut ntkrnl_sys::ddk::_PAGED_LOOKASIDE_LIST, Entry: PVOID);
}

extern "C" {
    fn ExAllocateFromNPagedLookasideList(Lookaside: *mut ntkrnl_sys::ddk::_NPAGED_LOOKASIDE_LIST) -> PVOID;
    fn ExFreeToNPagedLookasideList(Lookaside: *mut ntkrnl_sys::ddk::_NPAGED_LOOKASIDE_LIST, Entry: PVOID);
}

static mut FsRtlFirstMappingLookasideList: _PAGED_LOOKASIDE_LIST = unsafe { core::mem::zeroed() };
static mut FsRtlFastMutexLookasideList: NPAGED_LOOKASIDE_LIST = unsafe { core::mem::zeroed() };

#[repr(C)]
struct LARGE_MCB_MAPPING_ENTRY {
    RunStartVbn: LARGE_INTEGER,
    RunEndVbn: LARGE_INTEGER,
    StartingLbn: LARGE_INTEGER,
}

type PLARGE_MCB_MAPPING_ENTRY = *mut LARGE_MCB_MAPPING_ENTRY;

#[repr(C)]
struct LARGE_MCB_MAPPING {
    Table: RTL_GENERIC_TABLE,
}

/// What an MCB's `Mapping` really points to: the C's structure and, behind it, the memory for the
/// table's next entry, see `reserve`.
#[repr(C)]
struct RUN_LIST {
    Mapping: LARGE_MCB_MAPPING,
    Spare: PVOID,
    /// Room for one entry. File systems count on it that the first entry of an empty list never
    /// fails (FatAllocateDiskSpace says so) and add it where they can't clean up.
    BuiltIn: [u64; SPARE_BYTES / 8],
}

type PLARGE_MCB_MAPPING = *mut LARGE_MCB_MAPPING;

#[repr(C)]
struct BASE_MCB_INTERNAL {
    MaximumPairCount: ULONG,
    PairCount: ULONG,
    PoolType: USHORT,
    Flags: USHORT,
    Mapping: PLARGE_MCB_MAPPING,
}

type PBASE_MCB_INTERNAL = *mut BASE_MCB_INTERNAL;

const MAXIMUM_PAIR_COUNT: ULONG = 0xF; // ntoskrnl/include/internal/fsrtl.h (15)
const IFS_POOL_TAG: ULONG = 0x74725346;

unsafe extern "system" fn McbMappingAllocate(Table: PRTL_GENERIC_TABLE, Bytes: CLONG) -> PVOID {
    let mcb = (*Table).TableContext as PBASE_MCB;
    if Bytes as usize <= SPARE_BYTES {
        // `Table` is the first member of the run list.
        let spare = &raw mut (*Table.cast::<RUN_LIST>()).Spare;
        let spare = core::ptr::replace(spare, core::ptr::null_mut());
        if !spare.is_null() {
            return spare;
        }
    }
    ExAllocatePoolWithTag((*mcb).PoolType as u32, Bytes as usize, 0x4C4D4342)
}

/// An entry with the table's own header: three splay links, two list links, and the entry behind
/// them on a multiple of eight bytes.
const SPARE_BYTES: usize = (5 * core::mem::size_of::<PVOID>()).next_multiple_of(8)
    + core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>();

unsafe fn spare_of(mcb: PBASE_MCB_INTERNAL) -> *mut PVOID {
    &raw mut (*(*mcb).Mapping.cast::<RUN_LIST>()).Spare
}

/// Gets the memory for one new entry before a change begins. No change needs more than one, so
/// after this none can fail halfway and lose runs. The C changes first and ignores a failure.
unsafe fn reserve(mcb: PBASE_MCB_INTERNAL) -> Result<(), NoMemory> {
    let spare = spare_of(mcb);
    if (*spare).is_null() {
        *spare = ExAllocatePoolWithTag((*mcb).PoolType as u32, SPARE_BYTES, 0x4C4D4342);
    }
    if (*spare).is_null() {
        // In an empty table no entry uses the built-in room.
        if RtlNumberGenericTableElements(&mut (*(*mcb).Mapping).Table) != 0 {
            return Err(NoMemory);
        }
        *spare = built_in_of(&raw mut (*(*mcb).Mapping).Table);
    }
    Ok(())
}

/// `table` is the first member of the run list.
unsafe fn built_in_of(table: PRTL_GENERIC_TABLE) -> PVOID {
    (&raw mut (*table.cast::<RUN_LIST>()).BuiltIn).cast()
}

unsafe fn free_entry(table: PRTL_GENERIC_TABLE, entry: PVOID) {
    if entry != built_in_of(table) {
        ExFreePoolWithTag(entry, 0x4C4D4342);
    }
}

/// The run list is as it was. The exported functions raise STATUS_INSUFFICIENT_RESOURCES for it,
/// as on Windows, once they hold no lock any more.
struct NoMemory;

unsafe fn or_raise<R>(result: Result<R, NoMemory>) -> R {
    match result {
        Ok(value) => value,
        Err(NoMemory) => ExRaiseStatus(STATUS_INSUFFICIENT_RESOURCES as NTSTATUS),
    }
}

unsafe extern "system" fn McbMappingFree(Table: PRTL_GENERIC_TABLE, Buffer: PVOID) {
    free_entry(Table, Buffer);
}

unsafe extern "system" fn McbMappingCompare(
    _Table: PRTL_GENERIC_TABLE,
    PtrA: PVOID,
    PtrB: PVOID,
) -> RTL_GENERIC_COMPARE_RESULTS {
    let a = PtrA as PLARGE_MCB_MAPPING_ENTRY;
    let b = PtrB as PLARGE_MCB_MAPPING_ENTRY;

    if (*a).RunStartVbn.QuadPart == (*b).RunStartVbn.QuadPart
        && (*a).RunEndVbn.QuadPart == (*b).RunEndVbn.QuadPart
    {
        _RTL_GENERIC_COMPARE_RESULTS_GenericEqual
    } else if (*a).RunEndVbn.QuadPart <= (*b).RunStartVbn.QuadPart {
        _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan
    } else if (*a).RunEndVbn.QuadPart >= (*b).RunStartVbn.QuadPart {
        _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan
    } else {
        _RTL_GENERIC_COMPARE_RESULTS_GenericEqual
    }
}

unsafe extern "system" fn McbMappingIntersectCompare(
    _Table: PRTL_GENERIC_TABLE,
    PtrA: PVOID,
    PtrB: PVOID,
) -> RTL_GENERIC_COMPARE_RESULTS {
    let a = PtrA as PLARGE_MCB_MAPPING_ENTRY;
    let b = PtrB as PLARGE_MCB_MAPPING_ENTRY;

    if (*a).RunStartVbn.QuadPart <= (*b).RunStartVbn.QuadPart
        && (*a).RunEndVbn.QuadPart > (*b).RunStartVbn.QuadPart
    {
        _RTL_GENERIC_COMPARE_RESULTS_GenericEqual
    } else if (*a).RunStartVbn.QuadPart >= (*b).RunStartVbn.QuadPart
        && (*b).RunEndVbn.QuadPart > (*a).RunStartVbn.QuadPart
    {
        _RTL_GENERIC_COMPARE_RESULTS_GenericEqual
    } else if (*a).RunStartVbn.QuadPart < (*b).RunStartVbn.QuadPart {
        _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan
    } else if (*a).RunStartVbn.QuadPart > (*b).RunStartVbn.QuadPart {
        _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan
    } else {
        _RTL_GENERIC_COMPARE_RESULTS_GenericEqual
    }
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlAddBaseMcbEntry(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    Lbn: LONGLONG,
    SectorCount: LONGLONG,
) -> BOOLEAN {
    or_raise(add(OpaqueMcb, Vbn, Lbn, SectorCount))
}

unsafe fn add(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    Lbn: LONGLONG,
    SectorCount: LONGLONG,
) -> Result<BOOLEAN, NoMemory> {
    let mut result = 1u8;
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    let mut node: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
    let mut needle_run: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
    let mut new_element: BOOLEAN = 0;
    let mut int_lbn: LONGLONG = 0;
    let mut int_sector_count: LONGLONG = 0;

    if Vbn < 0 {
        result = 0;
        return Ok(result);
    }

    if SectorCount <= 0 {
        result = 0;
        return Ok(result);
    }

    let int_result = FsRtlLookupBaseMcbEntry(
        OpaqueMcb,
        Vbn,
        &mut int_lbn,
        &mut int_sector_count,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if int_result != 0 {
        if int_lbn != -1 && int_lbn != Lbn {
            result = 0;
            return Ok(result);
        }

        if (int_lbn != -1) && (int_sector_count >= SectorCount) {
            return Ok(result);
        }
    }

    // This splits no run: one that holds all the sectors has just been answered.
    reserve(mcb)?;
    remove(OpaqueMcb, Vbn, SectorCount)?;

    node.RunStartVbn.QuadPart = Vbn;
    node.RunEndVbn.QuadPart = Vbn + SectorCount;
    node.StartingLbn.QuadPart = Lbn;

    needle_run.RunStartVbn.QuadPart = node.RunStartVbn.QuadPart - 1;
    needle_run.RunEndVbn.QuadPart = needle_run.RunStartVbn.QuadPart + 1;
    needle_run.StartingLbn.QuadPart = !0u64 as i64;
    (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
    let lower_run =
        RtlLookupElementGenericTable(&mut (*(*mcb).Mapping).Table, &needle_run as *const _ as PVOID)
            as PLARGE_MCB_MAPPING_ENTRY;
    if !lower_run.is_null()
        && ((*lower_run).StartingLbn.QuadPart
            + ((*lower_run).RunEndVbn.QuadPart - (*lower_run).RunStartVbn.QuadPart)
            == node.StartingLbn.QuadPart)
    {
        node.RunStartVbn.QuadPart = (*lower_run).RunStartVbn.QuadPart;
        node.StartingLbn.QuadPart = (*lower_run).StartingLbn.QuadPart;
        (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);
        RtlDeleteElementGenericTable(&mut (*(*mcb).Mapping).Table, lower_run as PVOID);
        (*mcb).PairCount -= 1;
    }

    needle_run.RunStartVbn.QuadPart = node.RunEndVbn.QuadPart;
    needle_run.RunEndVbn.QuadPart = needle_run.RunStartVbn.QuadPart + 1;
    (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
    let higher_run =
        RtlLookupElementGenericTable(&mut (*(*mcb).Mapping).Table, &needle_run as *const _ as PVOID)
            as PLARGE_MCB_MAPPING_ENTRY;
    // Only neighbours on the disk are one run. The C asks for a lower position alone, and then a
    // piece moved to an earlier place on the disk takes the rest of the file along.
    if !higher_run.is_null()
        && (node.StartingLbn.QuadPart + (node.RunEndVbn.QuadPart - node.RunStartVbn.QuadPart)
            == (*higher_run).StartingLbn.QuadPart)
    {
        node.RunEndVbn.QuadPart = (*higher_run).RunEndVbn.QuadPart;
        (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);
        RtlDeleteElementGenericTable(&mut (*(*mcb).Mapping).Table, higher_run as PVOID);
        (*mcb).PairCount -= 1;
    }
    (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);

    RtlInsertElementGenericTable(
        &mut (*(*mcb).Mapping).Table,
        &node as *const _ as PVOID,
        core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() as ULONG,
        &mut new_element,
    );
    (*mcb).PairCount += 1;

    Ok(result)
}

// Large MCB operations require a live, initialized MCB at <= APC_LEVEL.
// The caller excludes uninitialization. Use that MCB's own nonpaged mutex
// and pass only its base to the synchronous operation while held.
#[inline]
unsafe fn with_locked_base<R>(
    token: &mut RunToken<'_, BelowDispatch>,
    mcb: PLARGE_MCB,
    body: impl FnOnce(PBASE_MCB) -> R,
) -> R {
    token.with_guarded_mutex((*mcb).GuardedMutex.cast(), || {
        body(&raw mut (*mcb).BaseMcb)
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlAddLargeMcbEntry(
    Mcb: PLARGE_MCB,
    Vbn: LONGLONG,
    Lbn: LONGLONG,
    SectorCount: LONGLONG,
) -> BOOLEAN {
    or_raise(with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| add(base, Vbn, Lbn, SectorCount))
    }))
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlGetNextBaseMcbEntry(
    OpaqueMcb: PBASE_MCB,
    RunIndex: ULONG,
    Vbn: PLONGLONG,
    Lbn: PLONGLONG,
    SectorCount: PLONGLONG,
) -> BOOLEAN {
    let mut result = 0u8;
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    let mut current_index: ULONG = 0;
    let mut last_vbn: ULONGLONG = 0;
    let mut last_sector_count: ULONGLONG = 0;

    let mut run =
        RtlEnumerateGenericTable(&mut (*(*mcb).Mapping).Table, 1u8) as PLARGE_MCB_MAPPING_ENTRY;
    while !run.is_null() {
        if (*run).RunStartVbn.QuadPart as u64 > (last_vbn + last_sector_count) {
            if RunIndex == current_index {
                *Vbn = (last_vbn + last_sector_count) as i64;
                *Lbn = -1;
                *SectorCount = (*run).RunStartVbn.QuadPart - *Vbn;

                result = 1;
                return result;
            }

            current_index += 1;
        }

        if RunIndex == current_index {
            *Vbn = (*run).RunStartVbn.QuadPart;
            *Lbn = (*run).StartingLbn.QuadPart;
            *SectorCount = (*run).RunEndVbn.QuadPart - (*run).RunStartVbn.QuadPart;

            result = 1;
            return result;
        }

        current_index += 1;
        last_vbn = (*run).RunStartVbn.QuadPart as u64;
        last_sector_count = ((*run).RunEndVbn.QuadPart - (*run).RunStartVbn.QuadPart) as u64;

        run = RtlEnumerateGenericTable(&mut (*(*mcb).Mapping).Table, 0u8) as PLARGE_MCB_MAPPING_ENTRY;
    }

    result
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlGetNextLargeMcbEntry(
    Mcb: PLARGE_MCB,
    RunIndex: ULONG,
    Vbn: PLONGLONG,
    Lbn: PLONGLONG,
    SectorCount: PLONGLONG,
) -> BOOLEAN {
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| {
            FsRtlGetNextBaseMcbEntry(base, RunIndex, Vbn, Lbn, SectorCount)
        })
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlInitializeBaseMcb(OpaqueMcb: PBASE_MCB, PoolType: POOL_TYPE) {
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;

    if PoolType == PagedPool {
        (*mcb).Mapping = ExAllocateFromPagedLookasideList(
            core::ptr::addr_of_mut!(FsRtlFirstMappingLookasideList),
        ) as PLARGE_MCB_MAPPING;
    } else {
        (*mcb).Mapping = ExAllocatePoolWithTag(
            PoolType | POOL_RAISE_IF_ALLOCATION_FAILURE,
            core::mem::size_of::<RUN_LIST>(),
            0x46534243,
        ) as PLARGE_MCB_MAPPING;
    }

    *spare_of(mcb) = core::ptr::null_mut();
    (*mcb).PoolType = PoolType as USHORT;
    (*mcb).PairCount = 0;
    (*mcb).MaximumPairCount = MAXIMUM_PAIR_COUNT;
    RtlInitializeGenericTable(
        &mut (*(*mcb).Mapping).Table,
        Some(McbMappingCompare),
        Some(McbMappingAllocate),
        Some(McbMappingFree),
        mcb as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlInitializeLargeMcb(Mcb: PLARGE_MCB, PoolType: POOL_TYPE) {
    (*Mcb).GuardedMutex = ExAllocateFromNPagedLookasideList(
        core::ptr::addr_of_mut!(FsRtlFastMutexLookasideList),
    ) as ntkrnl_sys::ddk::PKGUARDED_MUTEX;

    KeInitializeGuardedMutex((*Mcb).GuardedMutex as PKGUARDED_MUTEX);

    // FsRtlInitializeBaseMcb allocates from a POOL_RAISE_IF_ALLOCATION_FAILURE lookaside, so
    // it raises when pool runs out; the C catches that, frees the mutex and leaves the MCB
    // without one, returning normally.
    if ntkrnl_sys::seh::try_except(
        &mut (),
        |_| FsRtlInitializeBaseMcb(&mut (*Mcb).BaseMcb, PoolType),
        |_, _| ntkrnl_sys::seh::EXCEPTION_EXECUTE_HANDLER,
    )
    .is_err()
    {
        ExFreeToNPagedLookasideList(
            core::ptr::addr_of_mut!(FsRtlFastMutexLookasideList),
            (*Mcb).GuardedMutex as PVOID,
        );
        (*Mcb).GuardedMutex = core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlInitializeLargeMcbs() {
    ExInitializePagedLookasideList(
        core::ptr::addr_of_mut!(FsRtlFirstMappingLookasideList),
        None,
        None,
        POOL_RAISE_IF_ALLOCATION_FAILURE,
        core::mem::size_of::<RUN_LIST>() as _,
        IFS_POOL_TAG,
        0,
    );

    ExInitializeNPagedLookasideList(
        core::ptr::addr_of_mut!(FsRtlFastMutexLookasideList),
        None,
        None,
        POOL_RAISE_IF_ALLOCATION_FAILURE,
        core::mem::size_of::<KGUARDED_MUTEX>() as _,
        IFS_POOL_TAG,
        0,
    );
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupBaseMcbEntry(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    Lbn: PLONGLONG,
    SectorCountFromLbn: PLONGLONG,
    StartingLbn: PLONGLONG,
    SectorCountFromStartingLbn: PLONGLONG,
    Index: *mut ULONG,
) -> BOOLEAN {
    let Index = opaque_ptr(Index);
    let table = &raw mut (*(*(OpaqueMcb as PBASE_MCB_INTERNAL)).Mapping).Table;
    // The place in the list: `start..end` with the hole or run around Vbn.
    let (mut start, mut end, mut lbn, mut index) = (0, 0, -1, 0);

    // The C asks FsRtlGetNextBaseMcbEntry for each index up to the right one, and that counts from
    // the first run every time: with n runs, n * n / 2 steps for one lookup. Every read of a
    // fragmented file does one.
    if Index.is_null() {
        let needle = LARGE_MCB_MAPPING_ENTRY {
            RunStartVbn: LARGE_INTEGER { QuadPart: Vbn },
            RunEndVbn: LARGE_INTEGER { QuadPart: Vbn + 1 },
            StartingLbn: LARGE_INTEGER { QuadPart: -1 },
        };
        (*table).CompareRoutine = Some(McbMappingIntersectCompare);
        let run = RtlLookupElementGenericTable(table, &needle as *const _ as PVOID)
            as PLARGE_MCB_MAPPING_ENTRY;
        (*table).CompareRoutine = Some(McbMappingCompare);
        if !run.is_null() {
            start = (*run).RunStartVbn.QuadPart;
            end = (*run).RunEndVbn.QuadPart;
            lbn = (*run).StartingLbn.QuadPart;
        }
    }

    // In a hole, or the index is wanted: once through the list.
    if end == 0 {
        let mut run = RtlEnumerateGenericTable(table, 1u8) as PLARGE_MCB_MAPPING_ENTRY;
        loop {
            if run.is_null() {
                return 0;
            }
            if (*run).RunStartVbn.QuadPart > end {
                if Vbn < (*run).RunStartVbn.QuadPart {
                    start = end;
                    end = (*run).RunStartVbn.QuadPart;
                    break;
                }
                index += 1;
            }
            end = (*run).RunEndVbn.QuadPart;
            if Vbn < end {
                start = (*run).RunStartVbn.QuadPart;
                lbn = (*run).StartingLbn.QuadPart;
                break;
            }
            index += 1;
            run = RtlEnumerateGenericTable(table, 0u8) as PLARGE_MCB_MAPPING_ENTRY;
        }
    }

    if !Lbn.is_null() {
        Lbn.write(if lbn == -1 { -1 } else { lbn + (Vbn - start) });
    }
    if !SectorCountFromLbn.is_null() {
        *SectorCountFromLbn = end - Vbn;
    }
    if !StartingLbn.is_null() {
        *StartingLbn = lbn;
    }
    if !SectorCountFromStartingLbn.is_null() {
        *SectorCountFromStartingLbn = end - start;
    }
    if !Index.is_null() {
        *Index = index;
    }
    1
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupLargeMcbEntry(
    Mcb: PLARGE_MCB,
    Vbn: LONGLONG,
    Lbn: PLONGLONG,
    SectorCountFromLbn: PLONGLONG,
    StartingLbn: PLONGLONG,
    SectorCountFromStartingLbn: PLONGLONG,
    Index: *mut ULONG,
) -> BOOLEAN {
    let Index = opaque_ptr(Index);
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| {
            FsRtlLookupBaseMcbEntry(
                base,
                Vbn,
                Lbn,
                SectorCountFromLbn,
                StartingLbn,
                SectorCountFromStartingLbn,
                Index,
            )
        })
    })
}

unsafe fn FsRtlLookupLastLargeMcbEntryAndIndex_internal(
    Mcb: PBASE_MCB_INTERNAL,
    Vbn: PLONGLONG,
    Lbn: PLONGLONG,
    Index: *mut ULONG,
) -> BOOLEAN {
    let mut run_index: ULONG = 0;
    let mut run_found: PLARGE_MCB_MAPPING_ENTRY = core::ptr::null_mut();
    let mut last_vbn: LONGLONG = 0;

    let mut run =
        RtlEnumerateGenericTable(&mut (*(*Mcb).Mapping).Table, 1u8) as PLARGE_MCB_MAPPING_ENTRY;
    while !run.is_null() {
        if (*run).RunStartVbn.QuadPart > last_vbn {
            run_index += 1;
        }
        last_vbn = (*run).RunEndVbn.QuadPart;
        run_index += 1;
        run_found = run;

        run = RtlEnumerateGenericTable(&mut (*(*Mcb).Mapping).Table, 0u8) as PLARGE_MCB_MAPPING_ENTRY;
    }

    if run_found.is_null() {
        return 0;
    }

    if !Vbn.is_null() {
        *Vbn = (*run_found).RunEndVbn.QuadPart - 1;
    }
    if !Lbn.is_null() {
        *Lbn = (*run_found).StartingLbn.QuadPart
            + ((*run_found).RunEndVbn.QuadPart - (*run_found).RunStartVbn.QuadPart)
            - 1;
    }
    if !Index.is_null() {
        *Index = run_index - 1;
    }

    1
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupLastBaseMcbEntryAndIndex(
    OpaqueMcb: PBASE_MCB,
    LargeVbn: PLONGLONG,
    LargeLbn: PLONGLONG,
    Index: *mut ULONG,
) -> BOOLEAN {
    let Index = opaque_ptr(Index);
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    FsRtlLookupLastLargeMcbEntryAndIndex_internal(mcb, LargeVbn, LargeLbn, Index)
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupLastLargeMcbEntryAndIndex(
    OpaqueMcb: PLARGE_MCB,
    LargeVbn: PLONGLONG,
    LargeLbn: PLONGLONG,
    Index: *mut ULONG,
) -> BOOLEAN {
    let Index = opaque_ptr(Index);
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, OpaqueMcb, |base| {
            FsRtlLookupLastBaseMcbEntryAndIndex(base, LargeVbn, LargeLbn, Index)
        })
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupLastBaseMcbEntry(
    OpaqueMcb: PBASE_MCB,
    Vbn: PLONGLONG,
    Lbn: PLONGLONG,
) -> BOOLEAN {
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    FsRtlLookupLastLargeMcbEntryAndIndex_internal(mcb, Vbn, Lbn, core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlLookupLastLargeMcbEntry(
    Mcb: PLARGE_MCB,
    Vbn: PLONGLONG,
    Lbn: PLONGLONG,
) -> BOOLEAN {
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| {
            FsRtlLookupLastBaseMcbEntry(base, Vbn, Lbn)
        })
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlNumberOfRunsInBaseMcb(OpaqueMcb: PBASE_MCB) -> ULONG {
    let table = &raw mut (*(*(OpaqueMcb as PBASE_MCB_INTERNAL)).Mapping).Table;
    let (mut runs, mut end) = (0, 0);
    let mut run = RtlEnumerateGenericTable(table, 1u8) as PLARGE_MCB_MAPPING_ENTRY;
    while !run.is_null() {
        // Holes count as well.
        runs += if (*run).RunStartVbn.QuadPart > end {
            2
        } else {
            1
        };
        end = (*run).RunEndVbn.QuadPart;
        run = RtlEnumerateGenericTable(table, 0u8) as PLARGE_MCB_MAPPING_ENTRY;
    }
    runs
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlNumberOfRunsInLargeMcb(Mcb: PLARGE_MCB) -> ULONG {
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| {
            FsRtlNumberOfRunsInBaseMcb(base)
        })
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlRemoveBaseMcbEntry(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    SectorCount: LONGLONG,
) -> BOOLEAN {
    or_raise(remove(OpaqueMcb, Vbn, SectorCount))
}

unsafe fn remove(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    SectorCount: LONGLONG,
) -> Result<BOOLEAN, NoMemory> {
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    let mut needle_run: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
    let mut result = 1u8;

    if Vbn < 0 || SectorCount <= 0 {
        result = 0;
        return Ok(result);
    }

    if Vbn + SectorCount <= Vbn {
        result = 0;
        return Ok(result);
    }

    needle_run.RunStartVbn.QuadPart = Vbn;
    needle_run.RunEndVbn.QuadPart = Vbn + SectorCount;
    needle_run.StartingLbn.QuadPart = -1;

    (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
    // Only a run that goes on at both ends of the removed piece becomes two, and then no other run
    // is touched. Everything else needs no memory.
    let first = RtlLookupElementGenericTable(
        &mut (*(*mcb).Mapping).Table,
        &needle_run as *const _ as PVOID,
    ) as PLARGE_MCB_MAPPING_ENTRY;
    if !first.is_null()
        && (*first).RunStartVbn.QuadPart < Vbn
        && (*first).RunEndVbn.QuadPart > Vbn + SectorCount
    {
        if let Err(no_memory) = reserve(mcb) {
            (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);
            return Err(no_memory);
        }
    }
    loop {
        let haystack_run = RtlLookupElementGenericTable(
            &mut (*(*mcb).Mapping).Table,
            &needle_run as *const _ as PVOID,
        ) as PLARGE_MCB_MAPPING_ENTRY;
        if haystack_run.is_null() {
            break;
        }

        if (*haystack_run).RunStartVbn.QuadPart < needle_run.RunStartVbn.QuadPart {
            let haystack_run_end = (*haystack_run).RunEndVbn.QuadPart;

            (*haystack_run).RunEndVbn.QuadPart = needle_run.RunStartVbn.QuadPart;

            if haystack_run_end > needle_run.RunEndVbn.QuadPart {
                let mut tail_run: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
                let mut new_element: BOOLEAN = 0;

                tail_run.RunStartVbn.QuadPart = needle_run.RunEndVbn.QuadPart;
                tail_run.RunEndVbn.QuadPart = haystack_run_end;
                tail_run.StartingLbn.QuadPart = (*haystack_run).StartingLbn.QuadPart
                    + (needle_run.RunEndVbn.QuadPart - (*haystack_run).RunStartVbn.QuadPart);

                (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);

                RtlInsertElementGenericTable(
                    &mut (*(*mcb).Mapping).Table,
                    &tail_run as *const _ as PVOID,
                    core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() as ULONG,
                    &mut new_element,
                );
                (*mcb).PairCount += 1;

                (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
            }
        } else if (*haystack_run).RunEndVbn.QuadPart > needle_run.RunEndVbn.QuadPart {
            let haystack_run_start = (*haystack_run).RunStartVbn.QuadPart;
            let haystack_starting_lbn = (*haystack_run).StartingLbn.QuadPart;

            (*haystack_run).RunStartVbn.QuadPart = needle_run.RunEndVbn.QuadPart;
            (*haystack_run).StartingLbn.QuadPart +=
                needle_run.RunEndVbn.QuadPart - haystack_run_start;

            if haystack_run_start < needle_run.RunStartVbn.QuadPart {
                let mut head_run: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
                let mut new_element: BOOLEAN = 0;

                head_run.RunStartVbn.QuadPart = haystack_run_start;
                head_run.RunEndVbn.QuadPart = needle_run.RunStartVbn.QuadPart;
                head_run.StartingLbn.QuadPart = haystack_starting_lbn;

                (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);

                RtlInsertElementGenericTable(
                    &mut (*(*mcb).Mapping).Table,
                    &head_run as *const _ as PVOID,
                    core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() as ULONG,
                    &mut new_element,
                );
                (*mcb).PairCount += 1;

                (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
            }
        } else {
            (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);
            RtlDeleteElementGenericTable(&mut (*(*mcb).Mapping).Table, haystack_run as PVOID);
            (*mcb).PairCount -= 1;
            (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingIntersectCompare);
        }
    }
    (*(*mcb).Mapping).Table.CompareRoutine = Some(McbMappingCompare);

    Ok(result)
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlRemoveLargeMcbEntry(
    Mcb: PLARGE_MCB,
    Vbn: LONGLONG,
    SectorCount: LONGLONG,
) {
    or_raise(with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| remove(base, Vbn, SectorCount))
    }));
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlResetBaseMcb(OpaqueMcb: PBASE_MCB) {
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;

    while RtlNumberGenericTableElements(&mut (*(*mcb).Mapping).Table) != 0 {
        let element = RtlGetElementGenericTable(&mut (*(*mcb).Mapping).Table, 0)
            as PLARGE_MCB_MAPPING_ENTRY;
        if element.is_null() {
            break;
        }
        RtlDeleteElementGenericTable(&mut (*(*mcb).Mapping).Table, element as PVOID);
    }

    (*mcb).PairCount = 0;
    (*mcb).MaximumPairCount = 0;
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlResetLargeMcb(Mcb: PLARGE_MCB, SelfSynchronized: BOOLEAN) {
    if SelfSynchronized != 0 {
        // The caller already serializes the base. Do not reacquire.
        FsRtlResetBaseMcb(&raw mut (*Mcb).BaseMcb);
        return;
    }
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| FsRtlResetBaseMcb(base))
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlSplitBaseMcb(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    Amount: LONGLONG,
) -> BOOLEAN {
    or_raise(split(OpaqueMcb, Vbn, Amount))
}

/// Makes a hole of `Amount` sectors at `Vbn`: what lies behind it moves up. A run across `Vbn`
/// becomes two. The C lets every later run begin at `Vbn` as well and drops the lower half.
unsafe fn split(
    OpaqueMcb: PBASE_MCB,
    Vbn: LONGLONG,
    Amount: LONGLONG,
) -> Result<BOOLEAN, NoMemory> {
    let mcb = OpaqueMcb as PBASE_MCB_INTERNAL;
    let table = &raw mut (*(*mcb).Mapping).Table;
    let mut lower_run: LARGE_MCB_MAPPING_ENTRY = core::mem::zeroed();
    let mut new_element: BOOLEAN = 0;

    reserve(mcb)?;

    // The order of the runs stays the same, so the table takes the new places as they are.
    let mut run = RtlEnumerateGenericTable(table, 1u8) as PLARGE_MCB_MAPPING_ENTRY;
    while !run.is_null() {
        if (*run).RunEndVbn.QuadPart > Vbn {
            let below = Vbn - (*run).RunStartVbn.QuadPart;
            if below > 0 {
                lower_run.RunStartVbn.QuadPart = (*run).RunStartVbn.QuadPart;
                lower_run.RunEndVbn.QuadPart = Vbn;
                lower_run.StartingLbn.QuadPart = (*run).StartingLbn.QuadPart;
                (*run).RunStartVbn.QuadPart = Vbn;
                (*run).StartingLbn.QuadPart += below;
            }
            (*run).RunStartVbn.QuadPart += Amount;
            (*run).RunEndVbn.QuadPart += Amount;
        }
        run = RtlEnumerateGenericTable(table, 0u8) as PLARGE_MCB_MAPPING_ENTRY;
    }

    if lower_run.RunEndVbn.QuadPart != 0 {
        RtlInsertElementGenericTable(
            table,
            &lower_run as *const _ as PVOID,
            core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() as ULONG,
            &mut new_element,
        );
        (*mcb).PairCount += 1;
    }

    Ok(1)
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlSplitLargeMcb(
    Mcb: PLARGE_MCB,
    Vbn: LONGLONG,
    Amount: LONGLONG,
) -> BOOLEAN {
    or_raise(with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| split(base, Vbn, Amount))
    }))
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlTruncateBaseMcb(OpaqueMcb: PBASE_MCB, Vbn: LONGLONG) {
    truncate(OpaqueMcb, Vbn);
}

/// To the very end, not to 2^31 as in the C: no run goes on behind it, so this needs no memory.
unsafe fn truncate(OpaqueMcb: PBASE_MCB, Vbn: LONGLONG) {
    let _ = remove(OpaqueMcb, Vbn, LONGLONG::MAX - Vbn);
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlTruncateLargeMcb(Mcb: PLARGE_MCB, Vbn: LONGLONG) {
    with_token::<BelowDispatch, _>(|mut token| {
        with_locked_base(&mut token, Mcb, |base| truncate(base, Vbn))
    })
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlUninitializeBaseMcb(Mcb: PBASE_MCB) {
    FsRtlResetBaseMcb(Mcb);
    let spare = *spare_of(Mcb as PBASE_MCB_INTERNAL);
    if !spare.is_null() {
        free_entry((*Mcb).Mapping.cast(), spare);
    }

    if (*Mcb).PoolType as u32 == PagedPool  {
        ExFreeToPagedLookasideList(
            core::ptr::addr_of_mut!(FsRtlFirstMappingLookasideList),
            (*Mcb).Mapping as PVOID,
        );
    } else {
        ExFreePoolWithTag((*Mcb).Mapping as PVOID, 0x46534243);
    }
}

#[no_mangle]
pub unsafe extern "system" fn FsRtlUninitializeLargeMcb(Mcb: PLARGE_MCB) {
    if !(*Mcb).GuardedMutex.is_null() {
        ExFreeToNPagedLookasideList(
            core::ptr::addr_of_mut!(FsRtlFastMutexLookasideList),
            (*Mcb).GuardedMutex as PVOID,
        );
        FsRtlUninitializeBaseMcb(&mut (*Mcb).BaseMcb);
    }
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:         ReactOS Kernel
//  * LICENSE:         GPL v2 - See COPYING in the top level directory
//  * FILE:            ntoskrnl/fsrtl/largemcb.c
//  * PURPOSE:         Large Mapped Control Block (MCB) support for File System Drivers
//  * PROGRAMMERS:     Aleksey Bragin <aleksey@reactos.org>
//  *                  Jan Kratochvil <project-captive@jankratochvil.net>
//  *                  Trevor Thompson
//  */
//
// /* INCLUDES ******************************************************************/
//
// #include <ntoskrnl.h>
// #define NDEBUG
// #include <debug.h>
//
// #define MIN(x,y) (((x)<(y))?(x):(y))
// #define MAX(x,y) (((x)>(y))?(x):(y))
//
// /* GLOBALS *******************************************************************/
//
// _PAGED_LOOKASIDE_LIST FsRtlFirstMappingLookasideList;
// NPAGED_LOOKASIDE_LIST FsRtlFastMutexLookasideList;
//
// /* We use only real 'mapping' runs; we do not store 'holes' to our GTree. */
// typedef struct _LARGE_MCB_MAPPING_ENTRY // run
// {
//     LARGE_INTEGER RunStartVbn;
//     LARGE_INTEGER RunEndVbn;   /* RunStartVbn+SectorCount; that means +1 after the last sector */
//     LARGE_INTEGER StartingLbn; /* Lbn of 'RunStartVbn' */
// } LARGE_MCB_MAPPING_ENTRY, *PLARGE_MCB_MAPPING_ENTRY;
//
// typedef struct _LARGE_MCB_MAPPING // mcb_priv
// {
//     RTL_GENERIC_TABLE Table;
// } LARGE_MCB_MAPPING, *PLARGE_MCB_MAPPING;
//
// typedef struct _BASE_MCB_INTERNAL {
//     ULONG MaximumPairCount;
//     ULONG PairCount;
//     USHORT PoolType;
//     USHORT Flags;
//     PLARGE_MCB_MAPPING Mapping;
// } BASE_MCB_INTERNAL, *PBASE_MCB_INTERNAL;
//
// /*
// static LARGE_MCB_MAPPING_ENTRY StaticRunBelow0 = {
//     {{-1}}, // ignored
//     {{0}},
//     {{-1}}, // ignored
// };
// */
//
// static PVOID NTAPI McbMappingAllocate(PRTL_GENERIC_TABLE Table, CLONG Bytes)
// {
//     PVOID Result;
//     PBASE_MCB Mcb = (PBASE_MCB)Table->TableContext;
//     Result = ExAllocatePoolWithTag(Mcb->PoolType, Bytes, 'BCML');
//     DPRINT("McbMappingAllocate(%lu) => %p\n", Bytes, Result);
//     return Result;
// }
//
// static VOID NTAPI McbMappingFree(PRTL_GENERIC_TABLE Table, PVOID Buffer)
// {
//     DPRINT("McbMappingFree(%p)\n", Buffer);
//     ExFreePoolWithTag(Buffer, 'BCML');
// }
//
// static
// RTL_GENERIC_COMPARE_RESULTS
// NTAPI
// McbMappingCompare(PRTL_GENERIC_TABLE Table,
//                   PVOID PtrA,
//                   PVOID PtrB)
// {
//     PLARGE_MCB_MAPPING_ENTRY A = PtrA, B = PtrB;
//     RTL_GENERIC_COMPARE_RESULTS Res;
//
//     ASSERT(A);
//     ASSERT(B);
//
//     if (A->RunStartVbn.QuadPart == B->RunStartVbn.QuadPart && A->RunEndVbn.QuadPart == B->RunEndVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericEqual;
//     else if (A->RunEndVbn.QuadPart <= B->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan;
//     else if (A->RunEndVbn.QuadPart >= B->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan;
//     else
//     {
//         ASSERT(FALSE);
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericEqual;
//     }
//
//     return Res;
// }
//
// static RTL_GENERIC_COMPARE_RESULTS NTAPI McbMappingIntersectCompare(PRTL_GENERIC_TABLE Table, PVOID PtrA, PVOID PtrB)
// {
//     PLARGE_MCB_MAPPING_ENTRY A = PtrA, B = PtrB;
//     RTL_GENERIC_COMPARE_RESULTS Res;
//
//     if (A->RunStartVbn.QuadPart <= B->RunStartVbn.QuadPart && A->RunEndVbn.QuadPart > B->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericEqual;
//     else if (A->RunStartVbn.QuadPart >= B->RunStartVbn.QuadPart && B->RunEndVbn.QuadPart > A->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericEqual;
//     else if (A->RunStartVbn.QuadPart < B->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan;
//     else if (A->RunStartVbn.QuadPart > B->RunStartVbn.QuadPart)
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan;
//     else
//         Res = _RTL_GENERIC_COMPARE_RESULTS_GenericEqual;
//
//     return Res;
// }
//
//
// /* PUBLIC FUNCTIONS **********************************************************/
//
// /*
//  * @implemented
//  * @Mcb: #PLARGE_MCB initialized by FsRtlInitializeLargeMcb().
//  * %NULL value is forbidden.
//  * @Vbn: Starting virtual block number of the wished range.
//  * @Lbn: Starting logical block number of the wished range.
//  * @SectorCount: Length of the wished range.
//  * Value less or equal to %0 is forbidden; FIXME: Is the reject of %0 W32 compliant?
//  *
//  * Adds the specified range @Vbn ... @Vbn+@SectorCount-1 to @Mcb.
//  * Any mappings previously in this range are deleted first.
//  *
//  * Returns: %TRUE if successful.
//  */
// BOOLEAN
// NTAPI
// FsRtlAddBaseMcbEntry(IN PBASE_MCB OpaqueMcb,
//                      IN LONGLONG Vbn,
//                      IN LONGLONG Lbn,
//                      IN LONGLONG SectorCount)
// {
//     BOOLEAN Result = TRUE;
//     BOOLEAN IntResult;
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//     LARGE_MCB_MAPPING_ENTRY Node, NeedleRun;
//     PLARGE_MCB_MAPPING_ENTRY LowerRun, HigherRun;
//     BOOLEAN NewElement;
//     LONGLONG IntLbn, IntSectorCount;
//
//     DPRINT("FsRtlAddBaseMcbEntry(%p, %I64d, %I64d, %I64d)\n", OpaqueMcb, Vbn, Lbn, SectorCount);
//
//     if (Vbn < 0)
//     {
//         Result = FALSE;
//         goto quit;
//     }
//
//     if (SectorCount <= 0)
//     {
//         Result = FALSE;
//         goto quit;
//     }
//
//     IntResult = FsRtlLookupBaseMcbEntry(OpaqueMcb, Vbn, &IntLbn, &IntSectorCount, NULL, NULL, NULL);
//     if (IntResult)
//     {
//         if (IntLbn != -1 && IntLbn != Lbn)
//         {
//             Result = FALSE;
//             goto quit;
//         }
//
//         if ((IntLbn != -1) && (IntSectorCount >= SectorCount))
//         {
//             /* This is a no-op */
//             goto quit;
//         }
//     }
//
//     /* clean any possible previous entries in our range */
//     FsRtlRemoveBaseMcbEntry(OpaqueMcb, Vbn, SectorCount);
//
//     // We need to map [Vbn, Vbn+SectorCount) to [Lbn, Lbn+SectorCount),
//     // taking in account the fact that we need to merge these runs if
//     // they are adjacent or overlap, but fail if new run fully fits into another run
//
//     /* initially we think we will be inserted as a separate run */
//     Node.RunStartVbn.QuadPart = Vbn;
//     Node.RunEndVbn.QuadPart = Vbn + SectorCount;
//     Node.StartingLbn.QuadPart = Lbn;
//
//     /* optionally merge with lower run */
//     NeedleRun.RunStartVbn.QuadPart = Node.RunStartVbn.QuadPart - 1;
//     NeedleRun.RunEndVbn.QuadPart = NeedleRun.RunStartVbn.QuadPart + 1;
//     NeedleRun.StartingLbn.QuadPart = ~0ULL;
//     Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//     if ((LowerRun = RtlLookupElementGenericTable(&Mcb->Mapping->Table, &NeedleRun)) &&
//         (LowerRun->StartingLbn.QuadPart + (LowerRun->RunEndVbn.QuadPart - LowerRun->RunStartVbn.QuadPart) == Node.StartingLbn.QuadPart))
//     {
//         ASSERT(LowerRun->RunEndVbn.QuadPart == Node.RunStartVbn.QuadPart);
//         Node.RunStartVbn.QuadPart = LowerRun->RunStartVbn.QuadPart;
//         Node.StartingLbn.QuadPart = LowerRun->StartingLbn.QuadPart;
//         Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//         RtlDeleteElementGenericTable(&Mcb->Mapping->Table, LowerRun);
//         --Mcb->PairCount;
//         DPRINT("Intersecting lower run found (%I64d,%I64d) Lbn: %I64d\n", LowerRun->RunStartVbn.QuadPart, LowerRun->RunEndVbn.QuadPart, LowerRun->StartingLbn.QuadPart);
//     }
//
//     /* optionally merge with higher run */
//     NeedleRun.RunStartVbn.QuadPart = Node.RunEndVbn.QuadPart;
//     NeedleRun.RunEndVbn.QuadPart = NeedleRun.RunStartVbn.QuadPart + 1;
//     Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//     if ((HigherRun = RtlLookupElementGenericTable(&Mcb->Mapping->Table, &NeedleRun)) &&
//         (Node.StartingLbn.QuadPart <= HigherRun->StartingLbn.QuadPart))
//     {
//         ASSERT(HigherRun->RunStartVbn.QuadPart == Node.RunEndVbn.QuadPart);
//         Node.RunEndVbn.QuadPart = HigherRun->RunEndVbn.QuadPart;
//         Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//         RtlDeleteElementGenericTable(&Mcb->Mapping->Table, HigherRun);
//         --Mcb->PairCount;
//         DPRINT("Intersecting higher run found (%I64d,%I64d) Lbn: %I64d\n", HigherRun->RunStartVbn.QuadPart, HigherRun->RunEndVbn.QuadPart, HigherRun->StartingLbn.QuadPart);
//     }
//     Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//
//     /* finally insert the resulting run */
//     RtlInsertElementGenericTable(&Mcb->Mapping->Table, &Node, sizeof(Node), &NewElement);
//     ++Mcb->PairCount;
//     ASSERT(NewElement);
//
//     // NB: Two consecutive runs can only be merged, if actual LBNs also match!
//
//     /* 1.
//             Existing->RunStartVbn
//             |
//             |///////|
//                 |/////////////|
//                 |
//                 Node->RunStartVbn
//
//         2.
//             Existing->RunStartVbn
//             |
//             |///////|
//         |//////|
//         |
//         Node->RunStartVbn
//
//         3.
//             Existing->RunStartVbn
//             |
//             |///////|
//                 |///|
//                 |
//                 Node->RunStartVbn
//
//         4.
//             Existing->RunStartVbn
//             |
//             |///////|
//         |///////////////|
//         |
//         Node->RunStartVbn
//
//
//     Situation with holes:
//     1. Holes at both ends
//     2. Hole at the right, new run merged with the previous run
//     3. Hole at the right, new run is not merged with the previous run
//     4. Hole at the left, new run merged with the next run
//     5. Hole at the left, new run is not merged with the next run
//     6. No holes, exact fit to merge with both previous and next runs
//     7. No holes, merges only with the next run
//     8. No holes, merges only with the previous run
//     9. No holes, does not merge with next or prev runs
//
//
//     Overwriting existing mapping is not possible and results in FALSE being returned
//     */
//
// quit:
//     DPRINT("FsRtlAddBaseMcbEntry(%p, %I64d, %I64d, %I64d) = %d\n", Mcb, Vbn, Lbn, SectorCount, Result);
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlAddLargeMcbEntry(IN PLARGE_MCB Mcb,
//                       IN LONGLONG Vbn,
//                       IN LONGLONG Lbn,
//                       IN LONGLONG SectorCount)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlAddLargeMcbEntry(%p, %I64d, %I64d, %I64d)\n", Mcb, Vbn, Lbn, SectorCount);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     Result = FsRtlAddBaseMcbEntry(&(Mcb->BaseMcb),
//                                   Vbn,
//                                   Lbn,
//                                   SectorCount);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlAddLargeMcbEntry(%p, %I64d, %I64d, %I64d) = %d\n", Mcb, Vbn, Lbn, SectorCount, Result);
//
//     return Result;
// }
//
// /*
//  * @implemented
//  * @Mcb: #PLARGE_MCB initialized by FsRtlInitializeLargeMcb().
//  * %NULL value is forbidden.
//  * @RunIndex: Requested range index to retrieve.
//  * @Vbn: Returns the starting virtual block number of the wished range.
//  * %NULL pointer is forbidden.
//  * @Lbn: Returns the starting logical block number of the wished range (or -1 if it is a hole).
//  * %NULL pointer is forbidden.
//  * @SectorCount: Returns the length of the wished range.
//  * %NULL pointer is forbidden.
//  * Value less or equal to %0 is forbidden; FIXME: Is the reject of %0 W32 compliant?
//  *
//  * Retrieves the parameters of the specified run with index @RunIndex.
//  *
//  * Mapping %0 always starts at virtual block %0, either as 'hole' or as 'real' mapping.
//  * libcaptive does not store 'hole' information to its #GTree.
//  * Last run is always a 'real' run. 'hole' runs appear as mapping to constant @Lbn value %-1.
//  *
//  * Returns: %TRUE if successful.
//  */
// BOOLEAN
// NTAPI
// FsRtlGetNextBaseMcbEntry(IN PBASE_MCB OpaqueMcb,
//     IN ULONG RunIndex,
//     OUT PLONGLONG Vbn,
//     OUT PLONGLONG Lbn,
//     OUT PLONGLONG SectorCount)
// {
//     BOOLEAN Result = FALSE;
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//     PLARGE_MCB_MAPPING_ENTRY Run = NULL;
//     ULONG CurrentIndex = 0;
//     ULONGLONG LastVbn = 0;
//     ULONGLONG LastSectorCount = 0;
//
//     // Traverse the tree
//     for (Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, TRUE);
//     Run;
//         Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, FALSE))
//     {
//         // is the current index a hole?
//         if (Run->RunStartVbn.QuadPart > (LastVbn + LastSectorCount))
//         {
//             // Is this the index we're looking for?
//             if (RunIndex == CurrentIndex)
//             {
//                 *Vbn = LastVbn + LastSectorCount;
//                 *Lbn = -1;
//                 *SectorCount = Run->RunStartVbn.QuadPart - *Vbn;
//
//                 Result = TRUE;
//                 goto quit;
//             }
//
//             CurrentIndex++;
//         }
//
//         if (RunIndex == CurrentIndex)
//         {
//             *Vbn = Run->RunStartVbn.QuadPart;
//             *Lbn = Run->StartingLbn.QuadPart;
//             *SectorCount = Run->RunEndVbn.QuadPart - Run->RunStartVbn.QuadPart;
//
//             Result = TRUE;
//             goto quit;
//         }
//
//         CurrentIndex++;
//         LastVbn = Run->RunStartVbn.QuadPart;
//         LastSectorCount = Run->RunEndVbn.QuadPart - Run->RunStartVbn.QuadPart;
//     }
//
// quit:
//     DPRINT("FsRtlGetNextBaseMcbEntry(%p, %d, %p, %p, %p) = %d (%I64d, %I64d, %I64d)\n", Mcb, RunIndex, Vbn, Lbn, SectorCount, Result, *Vbn, *Lbn, *SectorCount);
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlGetNextLargeMcbEntry(IN PLARGE_MCB Mcb,
//                           IN ULONG RunIndex,
//                           OUT PLONGLONG Vbn,
//                           OUT PLONGLONG Lbn,
//                           OUT PLONGLONG SectorCount)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlGetNextLargeMcbEntry(%p, %d, %p, %p, %p)\n", Mcb, RunIndex, Vbn, Lbn, SectorCount);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     Result = FsRtlGetNextBaseMcbEntry(&(Mcb->BaseMcb),
//                                       RunIndex,
//                                       Vbn,
//                                       Lbn,
//                                       SectorCount);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlGetNextLargeMcbEntry(%p, %d, %p, %p, %p) = %d (%I64d, %I64d, %I64d)\n", Mcb, RunIndex, Vbn, Lbn, SectorCount, Result, *Vbn, *Lbn, *SectorCount);
//
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlInitializeBaseMcb(IN PBASE_MCB OpaqueMcb,
//                        IN POOL_TYPE PoolType)
// {
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//
//     if (PoolType == PagedPool)
//     {
//         Mcb->Mapping = ExAllocateFromPagedLookasideList(&FsRtlFirstMappingLookasideList);
//     }
//     else
//     {
//         Mcb->Mapping = ExAllocatePoolWithTag(PoolType | POOL_RAISE_IF_ALLOCATION_FAILURE,
//                                              sizeof(LARGE_MCB_MAPPING),
//                                              'CBSF');
//     }
//
//     Mcb->PoolType = PoolType;
//     Mcb->PairCount = 0;
//     Mcb->MaximumPairCount = MAXIMUM_PAIR_COUNT;
//     RtlInitializeGenericTable(&Mcb->Mapping->Table,
//                               McbMappingCompare,
//                               McbMappingAllocate,
//                               McbMappingFree,
//                               Mcb);
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlInitializeLargeMcb(IN PLARGE_MCB Mcb,
//                         IN POOL_TYPE PoolType)
// {
//     DPRINT("FsRtlInitializeLargeMcb(%p, %d)\n", Mcb, PoolType);
//
//     Mcb->GuardedMutex = ExAllocateFromNPagedLookasideList(&FsRtlFastMutexLookasideList);
//
//     KeInitializeGuardedMutex(Mcb->GuardedMutex);
//
//     _SEH2_TRY
//     {
//         FsRtlInitializeBaseMcb(&(Mcb->BaseMcb), PoolType);
//     }
//     _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//     {
//         ExFreeToNPagedLookasideList(&FsRtlFastMutexLookasideList,
//                                     Mcb->GuardedMutex);
//         Mcb->GuardedMutex = NULL;
//     }
//     _SEH2_END;
// }
//
// /*
//  * @implemented
//  */
// CODE_SEG("INIT")
// VOID
// NTAPI
// FsRtlInitializeLargeMcbs(VOID)
// {
//     /* Initialize the list for the MCB */
//     ExInitializePagedLookasideList(&FsRtlFirstMappingLookasideList,
//                                    NULL,
//                                    NULL,
//                                    POOL_RAISE_IF_ALLOCATION_FAILURE,
//                                    sizeof(LARGE_MCB_MAPPING),
//                                    IFS_POOL_TAG,
//                                    0); /* FIXME: Should be 4 */
//
//     /* Initialize the list for the guarded mutex */
//     ExInitializeNPagedLookasideList(&FsRtlFastMutexLookasideList,
//                                     NULL,
//                                     NULL,
//                                     POOL_RAISE_IF_ALLOCATION_FAILURE,
//                                     sizeof(KGUARDED_MUTEX),
//                                     IFS_POOL_TAG,
//                                     0); /* FIXME: Should be 32 */
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupBaseMcbEntry(IN PBASE_MCB OpaqueMcb,
//     IN LONGLONG Vbn,
//     OUT PLONGLONG Lbn OPTIONAL,
//     OUT PLONGLONG SectorCountFromLbn OPTIONAL,
//     OUT PLONGLONG StartingLbn OPTIONAL,
//     OUT PLONGLONG SectorCountFromStartingLbn OPTIONAL,
//     OUT PULONG Index OPTIONAL)
// {
//     BOOLEAN Result = FALSE;
//     ULONG i;
//     LONGLONG LastVbn = 0, LastLbn = 0, Count = 0;   // the last values we've found during traversal
//
//     DPRINT("FsRtlLookupBaseMcbEntry(%p, %I64d, %p, %p, %p, %p, %p)\n", OpaqueMcb, Vbn, Lbn, SectorCountFromLbn, StartingLbn, SectorCountFromStartingLbn, Index);
//
//     for (i = 0; FsRtlGetNextBaseMcbEntry(OpaqueMcb, i, &LastVbn, &LastLbn, &Count); i++)
//     {
//         // have we reached the target mapping?
//         if (Vbn < LastVbn + Count)
//         {
//             if (Lbn)
//             {
//                 if (LastLbn == -1)
//                     *Lbn = -1;
//                 else
//                     *Lbn = LastLbn + (Vbn - LastVbn);
//             }
//
//             if (SectorCountFromLbn)
//                 *SectorCountFromLbn = LastVbn + Count - Vbn;
//             if (StartingLbn)
//                 *StartingLbn = LastLbn;
//             if (SectorCountFromStartingLbn)
//                 *SectorCountFromStartingLbn = LastVbn + Count - LastVbn;
//             if (Index)
//                 *Index = i;
//
//             Result = TRUE;
//             goto quit;
//         }
//     }
//
// quit:
//     DPRINT("FsRtlLookupBaseMcbEntry(%p, %I64d, %p, %p, %p, %p, %p) = %d (%I64d, %I64d, %I64d, %I64d, %d)\n",
//            OpaqueMcb, Vbn, Lbn, SectorCountFromLbn, StartingLbn, SectorCountFromStartingLbn, Index, Result,
//            (Lbn ? *Lbn : (ULONGLONG)-1), (SectorCountFromLbn ? *SectorCountFromLbn : (ULONGLONG)-1), (StartingLbn ? *StartingLbn : (ULONGLONG)-1),
//            (SectorCountFromStartingLbn ? *SectorCountFromStartingLbn : (ULONGLONG)-1), (Index ? *Index : (ULONG)-1));
//
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupLargeMcbEntry(IN PLARGE_MCB Mcb,
//                          IN LONGLONG Vbn,
//                          OUT PLONGLONG Lbn OPTIONAL,
//                          OUT PLONGLONG SectorCountFromLbn OPTIONAL,
//                          OUT PLONGLONG StartingLbn OPTIONAL,
//                          OUT PLONGLONG SectorCountFromStartingLbn OPTIONAL,
//                          OUT PULONG Index OPTIONAL)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlLookupLargeMcbEntry(%p, %I64d, %p, %p, %p, %p, %p)\n", Mcb, Vbn, Lbn, SectorCountFromLbn, StartingLbn, SectorCountFromStartingLbn, Index);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     Result = FsRtlLookupBaseMcbEntry(&(Mcb->BaseMcb),
//                                      Vbn,
//                                      Lbn,
//                                      SectorCountFromLbn,
//                                      StartingLbn,
//                                      SectorCountFromStartingLbn,
//                                      Index);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlLookupLargeMcbEntry(%p, %I64d, %p, %p, %p, %p, %p) = %d (%I64d, %I64d, %I64d, %I64d, %d)\n",
//            Mcb, Vbn, Lbn, SectorCountFromLbn, StartingLbn, SectorCountFromStartingLbn, Index, Result,
//            (Lbn ? *Lbn : (ULONGLONG)-1), (SectorCountFromLbn ? *SectorCountFromLbn : (ULONGLONG)-1), (StartingLbn ? *StartingLbn : (ULONGLONG)-1),
//            (SectorCountFromStartingLbn ? *SectorCountFromStartingLbn : (ULONGLONG)-1), (Index ? *Index : (ULONG)-1));
//
//     return Result;
// }
//
// static BOOLEAN
// NTAPI
// FsRtlLookupLastLargeMcbEntryAndIndex_internal(IN PBASE_MCB_INTERNAL Mcb,
//                                               OUT PLONGLONG Vbn,
//                                               OUT PLONGLONG Lbn,
//                                               OUT PULONG Index OPTIONAL)
// {
//     ULONG RunIndex = 0;
//     PLARGE_MCB_MAPPING_ENTRY Run, RunFound = NULL;
//     LONGLONG LastVbn = 0;
//
//     for (Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, TRUE);
//         Run;
//         Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, FALSE))
//     {
//         /* Take care when we must emulate missing 'hole' runs. */
//         if (Run->RunStartVbn.QuadPart > LastVbn)
//         {
//             RunIndex++;
//         }
//         LastVbn = Run->RunEndVbn.QuadPart;
//         RunIndex++;
//         RunFound = Run;
//     }
//
//     if (!RunFound)
//     {
//         return FALSE;
//     }
//
//     if (Vbn)
//     {
//         *Vbn = RunFound->RunEndVbn.QuadPart - 1;
//     }
//     if (Lbn)
//     {
//         if (1)
//         {
//             *Lbn = RunFound->StartingLbn.QuadPart + (RunFound->RunEndVbn.QuadPart - RunFound->RunStartVbn.QuadPart) - 1;
//         }
//         else
//         {
//             *Lbn = ~0ULL;
//         }
//     }
//     if (Index)
//     {
//         *Index = RunIndex - 1;
//     }
//
//     return TRUE;
// }
//
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupLastBaseMcbEntryAndIndex(IN PBASE_MCB OpaqueMcb,
//                                     IN OUT PLONGLONG LargeVbn,
//                                     IN OUT PLONGLONG LargeLbn,
//                                     IN OUT PULONG Index)
// {
//     BOOLEAN Result;
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//
//     DPRINT("FsRtlLookupLastBaseMcbEntryAndIndex(%p, %p, %p, %p)\n", OpaqueMcb, LargeVbn, LargeLbn, Index);
//
//     Result = FsRtlLookupLastLargeMcbEntryAndIndex_internal(Mcb, LargeVbn, LargeLbn, Index);
//
//     DPRINT("FsRtlLookupLastBaseMcbEntryAndIndex(%p, %p, %p, %p) = %d (%I64d, %I64d, %d)\n", OpaqueMcb, LargeVbn, LargeLbn, Index, Result, *LargeVbn, *LargeLbn, *Index);
//
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupLastLargeMcbEntryAndIndex(IN PLARGE_MCB OpaqueMcb,
//                                      OUT PLONGLONG LargeVbn,
//                                      OUT PLONGLONG LargeLbn,
//                                      OUT PULONG Index)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlLookupLastLargeMcbEntryAndIndex(%p, %p, %p, %p)\n", OpaqueMcb, LargeVbn, LargeLbn, Index);
//
//     KeAcquireGuardedMutex(OpaqueMcb->GuardedMutex);
//     Result = FsRtlLookupLastBaseMcbEntryAndIndex(&(OpaqueMcb->BaseMcb),
//                                                  LargeVbn,
//                                                  LargeLbn,
//                                                  Index);
//     KeReleaseGuardedMutex(OpaqueMcb->GuardedMutex);
//
//     DPRINT("FsRtlLookupLastLargeMcbEntryAndIndex(%p, %p, %p, %p) = %d (%I64d, %I64d, %d)\n", OpaqueMcb, LargeVbn, LargeLbn, Index, Result, *LargeVbn, *LargeLbn, *Index);
//
//     return Result;
// }
//
// /*
//  * @unimplemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupLastBaseMcbEntry(IN PBASE_MCB OpaqueMcb,
//                             OUT PLONGLONG Vbn,
//                             OUT PLONGLONG Lbn)
// {
//     BOOLEAN Result;
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//
//     DPRINT("FsRtlLookupLastBaseMcbEntry(%p, %p, %p)\n", OpaqueMcb, Vbn, Lbn);
//
//     Result = FsRtlLookupLastLargeMcbEntryAndIndex_internal(Mcb, Vbn, Lbn, NULL); /* Index */
//
//     DPRINT("FsRtlLookupLastBaseMcbEntry(%p, %p, %p) = %d (%I64d, %I64d)\n", Mcb, Vbn, Lbn, Result, *Vbn, *Lbn);
//
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlLookupLastLargeMcbEntry(IN PLARGE_MCB Mcb,
//                              OUT PLONGLONG Vbn,
//                              OUT PLONGLONG Lbn)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlLookupLastLargeMcbEntry(%p, %p, %p)\n", Mcb, Vbn, Lbn);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     Result = FsRtlLookupLastBaseMcbEntry(&(Mcb->BaseMcb),
//                                          Vbn,
//                                          Lbn);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlLookupLastLargeMcbEntry(%p, %p, %p) = %d (%I64d, %I64d)\n", Mcb, Vbn, Lbn, Result, *Vbn, *Lbn);
//
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// ULONG
// NTAPI
// FsRtlNumberOfRunsInBaseMcb(IN PBASE_MCB OpaqueMcb)
// {
//     ULONG NumberOfRuns = 0;
//     LONGLONG Vbn, Lbn, Count;
//     int i;
//
//     DPRINT("FsRtlNumberOfRunsInBaseMcb(%p)\n", OpaqueMcb);
//
//     // Count how many Mcb entries there are
//     for (i = 0; FsRtlGetNextBaseMcbEntry(OpaqueMcb, i, &Vbn, &Lbn, &Count); i++)
//     {
//         NumberOfRuns++;
//     }
//
//     DPRINT("FsRtlNumberOfRunsInBaseMcb(%p) = %d\n", OpaqueMcb, NumberOfRuns);
//     return NumberOfRuns;
// }
//
// /*
//  * @implemented
//  */
// ULONG
// NTAPI
// FsRtlNumberOfRunsInLargeMcb(IN PLARGE_MCB Mcb)
// {
//     ULONG NumberOfRuns;
//
//     DPRINT("FsRtlNumberOfRunsInLargeMcb(%p)\n", Mcb);
//
//     /* Read the number of runs while holding the MCB lock */
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     NumberOfRuns = FsRtlNumberOfRunsInBaseMcb(&(Mcb->BaseMcb));
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlNumberOfRunsInLargeMcb(%p) = %d\n", Mcb, NumberOfRuns);
//
//     /* Return the count */
//     return NumberOfRuns;
// }
//
// /*
//  * @implemented
//  * @Mcb: #PLARGE_MCB initialized by FsRtlInitializeLargeMcb().
//  * %NULL value is forbidden.
//  * @Vbn: Starting virtual block number to specify the range to delete.
//  * @SectorCount: Length of the range to delete.
//  * Value less or equal to %0 is forbidden; FIXME: Is the reject of %0 W32 compliant?
//  *
//  * Deletes any possible @Mcb mappings in the given range @Vbn ... @Vbn+@SectorCount-1.
//  * This call has no problems if no mappings exist there yet.
//  */
// BOOLEAN
// NTAPI
// FsRtlRemoveBaseMcbEntry(IN PBASE_MCB OpaqueMcb,
//                         IN LONGLONG Vbn,
//                         IN LONGLONG SectorCount)
// {
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//     LARGE_MCB_MAPPING_ENTRY NeedleRun;
//     PLARGE_MCB_MAPPING_ENTRY HaystackRun;
//     BOOLEAN Result = TRUE;
//
//     DPRINT("FsRtlRemoveBaseMcbEntry(%p, %I64d, %I64d)\n", OpaqueMcb, Vbn, SectorCount);
//
//     if (Vbn < 0 || SectorCount <= 0)
//     {
//         Result = FALSE;
//         goto quit;
//     }
//
//     if (Vbn + SectorCount <= Vbn)
//     {
//         Result = FALSE;
//         goto quit;
//     }
//
//     NeedleRun.RunStartVbn.QuadPart = Vbn;
//     NeedleRun.RunEndVbn.QuadPart = Vbn + SectorCount;
//     NeedleRun.StartingLbn.QuadPart = -1;
//
//     /* adjust/destroy all intersecting ranges */
//     Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//     while ((HaystackRun = RtlLookupElementGenericTable(&Mcb->Mapping->Table, &NeedleRun)))
//     {
//         if (HaystackRun->RunStartVbn.QuadPart < NeedleRun.RunStartVbn.QuadPart)
//         {
//             LONGLONG HaystackRunEnd = HaystackRun->RunEndVbn.QuadPart;
//             ASSERT(HaystackRun->RunEndVbn.QuadPart > NeedleRun.RunStartVbn.QuadPart);
//
//             HaystackRun->RunEndVbn.QuadPart = NeedleRun.RunStartVbn.QuadPart;
//
//             if (HaystackRunEnd > NeedleRun.RunEndVbn.QuadPart)
//             {
//                 /* The run we are deleting is included in the run we just truncated.
//                  * Add the tail back. */
//                 LARGE_MCB_MAPPING_ENTRY TailRun;
//                 BOOLEAN NewElement;
//
//                 TailRun.RunStartVbn.QuadPart = NeedleRun.RunEndVbn.QuadPart;
//                 TailRun.RunEndVbn.QuadPart = HaystackRunEnd;
//                 TailRun.StartingLbn.QuadPart = HaystackRun->StartingLbn.QuadPart + (NeedleRun.RunEndVbn.QuadPart - HaystackRun->RunStartVbn.QuadPart);
//
//                 Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//
//                 RtlInsertElementGenericTable(&Mcb->Mapping->Table, &TailRun, sizeof(TailRun), &NewElement);
//                 ++Mcb->PairCount;
//                 ASSERT(NewElement);
//
//                 Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//             }
//         }
//         else if (HaystackRun->RunEndVbn.QuadPart > NeedleRun.RunEndVbn.QuadPart)
//         {
//             LONGLONG HaystackRunStart = HaystackRun->RunStartVbn.QuadPart;
//             LONGLONG HaystackStartingLbn = HaystackRun->StartingLbn.QuadPart;
//
//             ASSERT(HaystackRun->RunStartVbn.QuadPart < NeedleRun.RunEndVbn.QuadPart);
//             HaystackRun->RunStartVbn.QuadPart = NeedleRun.RunEndVbn.QuadPart;
//             /* Adjust the starting LBN */
//             HaystackRun->StartingLbn.QuadPart += NeedleRun.RunEndVbn.QuadPart - HaystackRunStart;
//
//             if (HaystackRunStart < NeedleRun.RunStartVbn.QuadPart)
//             {
//                 /* The run we are deleting is included in the run we just truncated.
//                  * Add the head back. */
//                 LARGE_MCB_MAPPING_ENTRY HeadRun;
//                 BOOLEAN NewElement;
//
//                 HeadRun.RunStartVbn.QuadPart = HaystackRunStart;
//                 HeadRun.RunEndVbn.QuadPart = NeedleRun.RunStartVbn.QuadPart;
//                 HeadRun.StartingLbn.QuadPart = HaystackStartingLbn;
//
//                 Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//
//                 RtlInsertElementGenericTable(&Mcb->Mapping->Table, &HeadRun, sizeof(HeadRun), &NewElement);
//                 ++Mcb->PairCount;
//                 ASSERT(NewElement);
//
//                 Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//             }
//         }
//         else
//         {
//             //ASSERT(NeedleRun.RunStartVbn.QuadPart >= HaystackRun->RunStartVbn.QuadPart);
//             //ASSERT(NeedleRun.RunEndVbn.QuadPart <= HaystackRun->RunEndVbn.QuadPart);
//             Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//             RtlDeleteElementGenericTable(&Mcb->Mapping->Table, HaystackRun);
//             --Mcb->PairCount;
//             Mcb->Mapping->Table.CompareRoutine = McbMappingIntersectCompare;
//         }
//     }
//     Mcb->Mapping->Table.CompareRoutine = McbMappingCompare;
//
// quit:
//     DPRINT("FsRtlRemoveBaseMcbEntry(%p, %I64d, %I64d) = %d\n", OpaqueMcb, Vbn, SectorCount, Result);
//     return Result;
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlRemoveLargeMcbEntry(IN PLARGE_MCB Mcb,
//                          IN LONGLONG Vbn,
//                          IN LONGLONG SectorCount)
// {
//     DPRINT("FsRtlRemoveLargeMcbEntry(%p, %I64d, %I64d)\n", Mcb, Vbn, SectorCount);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     FsRtlRemoveBaseMcbEntry(&(Mcb->BaseMcb), Vbn, SectorCount);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlResetBaseMcb(IN PBASE_MCB OpaqueMcb)
// {
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//     PLARGE_MCB_MAPPING_ENTRY Element;
//
//     DPRINT("FsRtlResetBaseMcb(%p)\n", OpaqueMcb);
//
//     while (RtlNumberGenericTableElements(&Mcb->Mapping->Table) &&
//            (Element = (PLARGE_MCB_MAPPING_ENTRY)RtlGetElementGenericTable(&Mcb->Mapping->Table, 0)))
//     {
//         RtlDeleteElementGenericTable(&Mcb->Mapping->Table, Element);
//     }
//
//     Mcb->PairCount = 0;
//     Mcb->MaximumPairCount = 0;
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlResetLargeMcb(IN PLARGE_MCB Mcb,
//                    IN BOOLEAN SelfSynchronized)
// {
//     DPRINT("FsRtlResetLargeMcb(%p, %d)\n", Mcb, SelfSynchronized);
//
//     if (!SelfSynchronized)
//         KeAcquireGuardedMutex(Mcb->GuardedMutex);
//
//     FsRtlResetBaseMcb(&Mcb->BaseMcb);
//
//     if (!SelfSynchronized)
//         KeReleaseGuardedMutex(Mcb->GuardedMutex);
// }
//
// /*
//  * @unimplemented
//  */
// BOOLEAN
// NTAPI
// FsRtlSplitBaseMcb(IN PBASE_MCB OpaqueMcb,
//                   IN LONGLONG Vbn,
//                   IN LONGLONG Amount)
// {
//     PBASE_MCB_INTERNAL Mcb = (PBASE_MCB_INTERNAL)OpaqueMcb;
//     PLARGE_MCB_MAPPING_ENTRY Run, InsertLowerRun = NULL, ExistingRun = NULL;
//     BOOLEAN NewElement;
//
//     DPRINT("FsRtlSplitBaseMcb(%p, %I64d, %I64d)\n", OpaqueMcb, Vbn, Amount);
//
//     /* Traverse the tree */
//     for (Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, TRUE);
//         Run;
//         Run = (PLARGE_MCB_MAPPING_ENTRY)RtlEnumerateGenericTable(&Mcb->Mapping->Table, FALSE))
//     {
//         /* unaffected run? */
//         /* FIXME: performance: effective skip of all 'lower' runs without traversing them */
//         if (Vbn >= Run->RunEndVbn.QuadPart) { DPRINT("Skipping it\n"); continue; }
//
//         /* crossing run to be split?
//         * 'lower_run' is created on the original place; just shortened.
//         * current 'run' is shifted up later
//         */
//         if (Vbn < Run->RunEndVbn.QuadPart)
//         {
//             /* FIXME: shift 'run->Lbn_start' ? */
//             Run->RunStartVbn.QuadPart = Vbn;
//
//             InsertLowerRun = NULL;
//         }
//
//         /* Shift the current 'run'.
//         * Ordering is not changed in Generic Tree so I hope I do not need to reinsert it.
//         */
//         Run->RunStartVbn.QuadPart += Amount;
//         ASSERT(Run->RunEndVbn.QuadPart + Amount > Run->RunEndVbn.QuadPart); /* overflow? */
//         Run->RunEndVbn.QuadPart += Amount;
//         /* FIXME: shift 'run->Lbn_start' ? */
//
//         /* continue the traversal */
//     }
//
//     if (InsertLowerRun)
//     {
//         ExistingRun = RtlInsertElementGenericTable(&Mcb->Mapping->Table, InsertLowerRun, sizeof(*InsertLowerRun), &NewElement);
//         ++Mcb->PairCount;
//     }
//
//     ASSERT(ExistingRun == NULL);
//
//     DPRINT("FsRtlSplitBaseMcb(%p, %I64d, %I64d) = %d\n", OpaqueMcb, Vbn, Amount, TRUE);
//
//     return TRUE;
// }
//
// /*
//  * @implemented
//  */
// BOOLEAN
// NTAPI
// FsRtlSplitLargeMcb(IN PLARGE_MCB Mcb,
//                    IN LONGLONG Vbn,
//                    IN LONGLONG Amount)
// {
//     BOOLEAN Result;
//
//     DPRINT("FsRtlSplitLargeMcb(%p, %I64d, %I64d)\n", Mcb, Vbn, Amount);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     Result = FsRtlSplitBaseMcb(&(Mcb->BaseMcb),
//                                Vbn,
//                                Amount);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
//
//     DPRINT("FsRtlSplitLargeMcb(%p, %I64d, %I64d) = %d\n", Mcb, Vbn, Amount, Result);
//
//     return Result;
// }
//
// /*
//  * @unimplemented
//  */
// VOID
// NTAPI
// FsRtlTruncateBaseMcb(IN PBASE_MCB OpaqueMcb,
//                      IN LONGLONG Vbn)
// {
//     DPRINT("FsRtlTruncateBaseMcb(%p, %I64d)\n", OpaqueMcb, Vbn);
//
//     FsRtlRemoveBaseMcbEntry(OpaqueMcb, Vbn, MAXLONG - Vbn + 1);
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlTruncateLargeMcb(IN PLARGE_MCB Mcb,
//                       IN LONGLONG Vbn)
// {
//     DPRINT("FsRtlTruncateLargeMcb(%p, %I64d)\n", Mcb, Vbn);
//
//     KeAcquireGuardedMutex(Mcb->GuardedMutex);
//     FsRtlTruncateBaseMcb(&(Mcb->BaseMcb), Vbn);
//     KeReleaseGuardedMutex(Mcb->GuardedMutex);
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlUninitializeBaseMcb(IN PBASE_MCB Mcb)
// {
//     DPRINT("FsRtlUninitializeBaseMcb(%p)\n", Mcb);
//
//     FsRtlResetBaseMcb(Mcb);
//
//     if ((Mcb->PoolType == PagedPool)/* && (Mcb->MaximumPairCount == MAXIMUM_PAIR_COUNT)*/)
//     {
//         ExFreeToPagedLookasideList(&FsRtlFirstMappingLookasideList,
//                                    Mcb->Mapping);
//     }
//     else
//     {
//         ExFreePoolWithTag(Mcb->Mapping, 'CBSF');
//     }
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// FsRtlUninitializeLargeMcb(IN PLARGE_MCB Mcb)
// {
//     DPRINT("FsRtlUninitializeLargeMcb(%p)\n", Mcb);
//
//     if (Mcb->GuardedMutex)
//     {
//         ExFreeToNPagedLookasideList(&FsRtlFastMutexLookasideList,
//                                     Mcb->GuardedMutex);
//         FsRtlUninitializeBaseMcb(&(Mcb->BaseMcb));
//     }
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// BEGIN OFFSET CHECKS — auto-generated by verify_offsets.py, do not edit
#[cfg(target_pointer_width = "64")]
const _LAYOUT_CHECKS_64: () = {
    assert!(core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() == 24);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, RunStartVbn) == 0);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, RunEndVbn) == 8);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, StartingLbn) == 16);
    assert!(core::mem::size_of::<LARGE_MCB_MAPPING>() == 72);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING, Table) == 0);
    assert!(core::mem::size_of::<BASE_MCB_INTERNAL>() == 24);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, MaximumPairCount) == 0);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, PairCount) == 4);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, PoolType) == 8);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, Flags) == 10);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, Mapping) == 16);
};
#[cfg(target_pointer_width = "32")]
const _LAYOUT_CHECKS_32: () = {
    assert!(core::mem::size_of::<LARGE_MCB_MAPPING_ENTRY>() == 24);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, RunStartVbn) == 0);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, RunEndVbn) == 8);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING_ENTRY, StartingLbn) == 16);
    assert!(core::mem::size_of::<LARGE_MCB_MAPPING>() == 40);
    assert!(core::mem::offset_of!(LARGE_MCB_MAPPING, Table) == 0);
    assert!(core::mem::size_of::<BASE_MCB_INTERNAL>() == 16);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, MaximumPairCount) == 0);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, PairCount) == 4);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, PoolType) == 8);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, Flags) == 10);
    assert!(core::mem::offset_of!(BASE_MCB_INTERNAL, Mapping) == 12);
};
// END OFFSET CHECKS

// Run by the host crate fsrtl-mcb-test, which stands in for the pool and lets it run dry.
#[cfg(test)]
mod tests {
    use super::*;
    use ntkrnl_sys::{ddk::LARGE_MCB, pool};

    const SECTORS: usize = 48;
    type Model = [i64; SECTORS];

    struct List(LARGE_MCB);

    impl List {
        // Its table points back to it, so it must not move.
        unsafe fn new() -> Box<Self> {
            FsRtlInitializeLargeMcbs();
            let mut list = Box::new(List(core::mem::zeroed()));
            FsRtlInitializeBaseMcb(&mut list.0.BaseMcb, PagedPool);
            list
        }

        fn base(&mut self) -> PBASE_MCB {
            &mut self.0.BaseMcb
        }

        /// The list sector by sector, read through both ways in.
        unsafe fn sectors(&mut self) -> Model {
            let mut all = [-1; SECTORS];
            let (mut vbn, mut lbn, mut count, mut index, mut end) = (0, 0, 0, 0, 0);
            while FsRtlGetNextBaseMcbEntry(self.base(), index, &mut vbn, &mut lbn, &mut count) != 0
            {
                assert!(vbn == end && count > 0, "runs out of order");
                for i in 0..count {
                    all[(vbn + i) as usize] = if lbn == -1 { -1 } else { lbn + i };
                }
                end = vbn + count;
                index += 1;
            }
            assert_eq!(FsRtlNumberOfRunsInBaseMcb(self.base()), index);
            for (at, want) in all.iter().enumerate() {
                let at = at as i64;
                // What the entries say, then the lookup with the index and without.
                let mut entry = None;
                for i in 0..index {
                    FsRtlGetNextBaseMcbEntry(self.base(), i, &mut vbn, &mut lbn, &mut count);
                    if (vbn..vbn + count).contains(&at) {
                        entry = Some((*want, vbn + count - at, lbn, count, i));
                    }
                }
                let (mut left, mut start, mut whole, mut number) = (0, 0, 0, 0);
                for with_index in [true, false] {
                    let number_out = if with_index {
                        &raw mut number
                    } else {
                        core::ptr::null_mut()
                    };
                    let found = FsRtlLookupBaseMcbEntry(
                        self.base(),
                        at,
                        &mut lbn,
                        &mut left,
                        &mut start,
                        &mut whole,
                        number_out,
                    ) != 0;
                    let got = found.then_some((lbn, left, start, whole, number));
                    assert_eq!(got, entry, "lookup of {at}");
                }
            }
            let mcb = self.base() as PBASE_MCB_INTERNAL;
            let runs = RtlNumberGenericTableElements(&mut (*(*mcb).Mapping).Table);
            assert_eq!((*mcb).PairCount, runs);
            all
        }
    }

    impl Drop for List {
        fn drop(&mut self) {
            unsafe { FsRtlUninitializeBaseMcb(self.base()) };
        }
    }

    fn next(seed: &mut u64) -> usize {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*seed >> 33) as usize
    }

    /// Random changes; before each one the pool may run dry. A change that fails must leave the
    /// list as it was, and one that doesn't must be complete.
    #[test]
    fn a_change_is_whole_or_not_at_all() {
        let _alone = pool::alone();
        let (mut failed, mut split_failed, mut done) = (0, 0, 0);
        for round in 0..400u64 {
            let mut seed = round;
            unsafe {
                let mut list = List::new();
                let mut model: Model = [-1; SECTORS];
                for _ in 0..60 {
                    let at = next(&mut seed) % (SECTORS - 8);
                    let count = next(&mut seed) % 8 + 1;
                    let lbn = (next(&mut seed) % 6 * 10 + 100 + at) as i64;
                    let dry = next(&mut seed) % 3 == 0;
                    let kind = next(&mut seed) % 8;
                    let mut wanted = model;
                    let mut answer = 1;
                    pool::set_dry(dry);
                    let result = match kind {
                        0..=3 => {
                            let covered = (0..count).all(|i| model[at + i] == lbn + i as i64);
                            if model[at] != -1 && model[at] != lbn {
                                answer = 0;
                            } else if !covered {
                                (0..count).for_each(|i| wanted[at + i] = lbn + i as i64);
                            }
                            add(list.base(), at as i64, lbn, count as i64)
                        }
                        4..=5 => {
                            wanted[at..at + count].fill(-1);
                            remove(list.base(), at as i64, count as i64)
                        }
                        6 => {
                            wanted[at..].fill(-1);
                            truncate(list.base(), at as i64);
                            Ok(1)
                        }
                        _ => {
                            // Only as far as nothing is pushed out of the model.
                            let last = model.iter().rposition(|s| *s != -1).map_or(0, |l| l + 1);
                            if last + count > SECTORS {
                                continue;
                            }
                            wanted.copy_within(at..SECTORS - count, at + count);
                            wanted[at..at + count].fill(-1);
                            split(list.base(), at as i64, count as i64)
                        }
                    };
                    pool::set_dry(false);
                    match result {
                        Ok(got) => {
                            assert_eq!(got, answer);
                            model = wanted;
                            done += 1;
                        }
                        Err(NoMemory) => {
                            assert!(dry);
                            assert!(model.iter().any(|s| *s != -1), "an empty list has room");
                            failed += 1;
                            split_failed += u32::from(kind > 3);
                        }
                    }
                    assert_eq!(list.sectors(), model, "round {round}, kind {kind}");
                }
            }
            assert_eq!(pool::live(), 0, "memory left behind");
        }
        assert!(
            done > 10_000 && failed > 1_000 && split_failed > 100,
            "{done} {failed} {split_failed}"
        );
    }

    #[test]
    fn an_empty_list_takes_an_entry_without_memory() {
        let _alone = pool::alone();
        unsafe {
            let mut list = List::new();
            pool::set_dry(true);
            let mut one = [-1; SECTORS];
            (0..8).for_each(|i| one[4 + i] = 100 + i as i64);
            let empty: [unsafe fn(PBASE_MCB); 4] = [
                |_| (),
                |mcb| FsRtlResetBaseMcb(mcb),
                |mcb| assert!(matches!(remove(mcb, 0, 48), Ok(1))),
                |mcb| truncate(mcb, 0),
            ];
            for empty in empty {
                empty(list.base());
                assert!(matches!(add(list.base(), 4, 100, 8), Ok(1)));
                assert_eq!(list.sectors(), one);
                // The room is taken: these need memory, and change nothing without it.
                assert!(add(list.base(), 20, 300, 8).is_err());
                assert!(add(list.base(), 12, 108, 8).is_err());
                assert!(remove(list.base(), 6, 2).is_err());
                assert!(split(list.base(), 6, 2).is_err());
                assert_eq!(list.sectors(), one);
            }
            // The entry in the list's own room and others from the pool, then empty again.
            pool::set_dry(false);
            assert!(matches!(add(list.base(), 20, 300, 8), Ok(1)));
            FsRtlResetBaseMcb(list.base());
            pool::set_dry(true);
            // Taken for a change that adds nothing, and still there afterwards.
            assert!(matches!(split(list.base(), 6, 2), Ok(1)));
            drop(list);
            pool::set_dry(false);
            let mut list = List::new();
            pool::set_dry(true);
            assert!(matches!(split(list.base(), 6, 2), Ok(1)));
            assert!(matches!(add(list.base(), 4, 100, 8), Ok(1)));
            assert_eq!(list.sectors(), one);
            pool::set_dry(false);
        }
        assert_eq!(pool::live(), 0, "memory left behind");
    }

    #[test]
    fn a_run_joins_only_its_neighbours_on_the_disk() {
        let _alone = pool::alone();
        for (lbn, runs) in [(5000, 2), (100, 2), (1016, 1)] {
            unsafe {
                let mut list = List::new();
                assert!(matches!(add(list.base(), 8, 1024, 24), Ok(1)));
                assert!(matches!(add(list.base(), 0, lbn, 8), Ok(1)));
                assert_eq!(FsRtlNumberOfRunsInBaseMcb(list.base()), runs);
                let all = list.sectors();
                assert_eq!((all[7], all[8], all[31]), (lbn + 7, 1024, 1047));
            }
        }
    }
}
