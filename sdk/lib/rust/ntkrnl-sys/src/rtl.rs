//! RTL (Run-Time Library) extern declarations.

use crate::base::*;
use crate::mm::PRTL_BITMAP;

extern "system" {
    pub fn RtlRaiseStatus(Status: NTSTATUS) -> !;

    pub fn RtlZeroMemory(Destination: PVOID, Length: SIZE_T);

    pub fn RtlInitializeBitMap(
        BitMapHeader: PRTL_BITMAP,
        BitMapBuffer: *mut ULONG,
        SizeOfBitMap: ULONG,
    );

    pub fn RtlFindClearBitsAndSet(
        BitMapHeader: PRTL_BITMAP,
        NumberToFind: ULONG,
        HintIndex: ULONG,
    ) -> ULONG;

    pub fn RtlSetBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG);

    pub fn RtlClearBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG);

    pub fn RtlClearBits(
        BitMapHeader: PRTL_BITMAP,
        StartingIndex: ULONG,
        NumberToClear: ULONG,
    );

    pub fn RtlTestBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG) -> BOOLEAN;

    pub fn RtlFindSetBitsAndClear(
        BitMapHeader: PRTL_BITMAP,
        NumberToFind: ULONG,
        HintIndex: ULONG,
    ) -> ULONG;

    pub fn RtlSetAllBits(BitMapHeader: PRTL_BITMAP);

    pub fn RtlClearAllBits(BitMapHeader: PRTL_BITMAP);
}

// Re-export LIST_ENTRY inline functions from base so files importing rtl::* get them.
pub use crate::base::{
    InitializeListHead, IsListEmpty, InsertHeadList, InsertTailList,
    RemoveEntryList, RemoveHeadList, RemoveTailList,
};

extern "C" {
    fn memmove(destination: PVOID, source: PCVOID, length: SIZE_T) -> PVOID;
}

/// RtlCopyMemory — macro in C (`#define RtlCopyMemory memcpy`).
///
/// This is the copy to use on caller memory inside a `seh::try_except` body: it calls the
/// kernel's `memmove`, so the copy faults inside the handler, as the C's does. The std copies
/// check their pointers first in a crate built with debug assertions (lint:
/// `scan_checked_copy_in_try`).
#[inline]
pub unsafe fn RtlCopyMemory(destination: PVOID, source: PCVOID, length: SIZE_T) {
    memmove(destination, source, length);
}

/// InitializeSListHead — zero out SLIST_HEADER.
#[inline]
pub unsafe fn InitializeSListHead(header: *mut crate::base::SLIST_HEADER) {
    core::ptr::write_bytes(header as *mut u8, 0, core::mem::size_of::<crate::base::SLIST_HEADER>());
}

