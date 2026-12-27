//! A file's cluster map (its MCB) has to be right before anything is read or written through it.
//!
//! A run list can lose a run when it gets no memory for it. Our kernel raises instead; others report
//! a gap afterwards, which `FatLookupMcbEntry` hands on as "found, at position 0": the boot sector.
//! No file data lies outside the data area, so a run there, or none, is a wrong entry. The FAT
//! has the right answer: the map is dropped from the wrong entry on and read from the FAT again.
//!
//! It is dropped to its end, not patched: `FsRtlAddLargeMcbEntry` joins a new run to the one
//! behind it without checking that they are neighbours on the disk.

use crate::allocsup::FatLookupFileAllocation;
use crate::ddk_shims::{FsRtlLookupLargeMcbEntry, FsRtlTruncateLargeMcb};
use crate::externs::DbgPrint;
use crate::fsctrl::{FatGetNextMcbEntry, FatLookupMcbEntry};
use crate::glue::STATUS_FILE_CORRUPT_ERROR;
use crate::seh::FatRaiseStatus;
use crate::types::{FCB, IO_RUN, IRP_CONTEXT, VCB};
use ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;

const FAT_NTC_ROOT_DCB: u16 = 0x0504;

extern "system" {
    fn FatPopUpFileCorrupt(IrpContext: *mut IRP_CONTEXT, FcbOrDcb: *mut FCB);
}

/// Whether `bytes` bytes at `lbo` lie in the clusters of the volume.
pub unsafe fn in_data_area(vcb: *const VCB, lbo: u64, bytes: u32) -> bool {
    let support = &(*vcb).AllocationSupport;
    let start = support.FileAreaLbo as u64;
    let end = start + (u64::from(support.NumberOfClusters) << support.LogOfBytesPerCluster);
    lbo >= start && lbo < end && u64::from(bytes) <= end - lbo
}

/// Whether file data may lie there. The root directory of FAT12 and FAT16 is no cluster chain: it
/// has a fixed place before the data area.
pub unsafe fn is_right(fcb: *const FCB, lbo: u64, bytes: u32) -> bool {
    let vcb = (*fcb).Vcb;
    in_data_area(vcb, lbo, bytes)
        || ((*fcb).Header.NodeTypeCode as u16 == FAT_NTC_ROOT_DCB
            && (*vcb).AllocationSupport.FatIndexBitSize != 32)
}

/// Drops the map from the entry that holds `vbo` on. The next lookup reads the rest from the FAT.
/// Only whole runs go, so this needs no memory.
pub unsafe fn forget_from(fcb: *mut FCB, vbo: u32) {
    let sector = i64::from(vbo >> (*(*fcb).Vcb).AllocationSupport.LogOfBytesPerSector);
    let (mut lbn, mut left, mut run_lbn, mut run) = (0i64, 0i64, 0i64, 0i64);
    let mcb = &raw mut (*fcb).Mcb;
    if FsRtlLookupLargeMcbEntry(
        mcb.cast(),
        sector,
        &mut lbn,
        &mut left,
        &mut run_lbn,
        &mut run,
        core::ptr::null_mut(),
    ) != 0
    {
        DbgPrint(
            c"[FASTFAT] a file's cluster map was wrong at %lx; it is read from the FAT again\n"
                .as_ptr(),
            vbo,
        );
        FsRtlTruncateLargeMcb(mcb.cast(), sector - (run - left));
    }
}

/// Whether the map's last entry, whose last byte is at `lbo`, can be continued from. If not, the
/// whole map is dropped, and the file is read from its first cluster on.
pub unsafe fn last_is_right(fcb: *mut FCB, lbo: u64) -> bool {
    let right = is_right(fcb, lbo, 1);
    if !right {
        FsRtlTruncateLargeMcb((&raw mut (*fcb).Mcb).cast(), 0);
    }
    right
}

/// The last barrier: raises when a file's data would lie outside the data area.
pub unsafe fn demand(irp_context: *mut IRP_CONTEXT, fcb: *mut FCB, vbo: u32, lbo: u64, bytes: u32) {
    if !is_right(fcb, lbo, bytes) {
        DbgPrint(
            c"[FASTFAT] refused: file offset %lx would lie outside the volume's data area\n"
                .as_ptr(),
            vbo,
        );
        FatPopUpFileCorrupt(irp_context, fcb);
        FatRaiseStatus(irp_context, STATUS_FILE_CORRUPT_ERROR);
    }
}

/// Finds the runs on the disk that hold `bytes` bytes of the file from `vbo` on, and stores the
/// first `room` of them in `out`. Returns how many there are.
///
/// Every run is looked up by its place in the file. Its index is no use: it changes when the map
/// is dropped and read again.
pub unsafe fn runs(
    irp_context: *mut IRP_CONTEXT,
    fcb: *mut FCB,
    mut vbo: u32,
    mut bytes: u32,
    out: *mut IO_RUN,
    room: u32,
) -> u32 {
    let (mut count, mut offset) = (0u32, 0u32);
    while bytes != 0 {
        let (mut lbo, mut length, mut allocated, mut end_on_max) = (0i64, 0u32, 0u8, 0u8);
        FatLookupFileAllocation(
            irp_context,
            fcb,
            vbo,
            (&raw mut lbo).cast(),
            &mut length,
            &mut allocated,
            &mut end_on_max,
            core::ptr::null_mut(),
        );
        if allocated == 0 || length == 0 {
            FatPopUpFileCorrupt(irp_context, fcb);
            FatRaiseStatus(irp_context, STATUS_FILE_CORRUPT_ERROR);
        }
        // A file of the maximal size reports its last run one byte short.
        if length > bytes || (end_on_max != 0 && length == bytes - 1) {
            length = bytes;
        }
        if count < room {
            let run = out.add(count as usize);
            (*run).Vbo = vbo;
            (*run).Lbo = lbo as _;
            (*run).Offset = offset;
            (*run).ByteCount = length;
        }
        count += 1;
        vbo = vbo.wrapping_add(length);
        offset += length;
        bytes -= length;
    }
    count
}

/// Checks the paging file's runs `first..=last` before anything is sent to the disk. The paging
/// path can't read the FAT, so a wrong map there can only fail the request.
pub unsafe fn paging_runs_are_right(fcb: *mut FCB, first: u32, last: u32) -> bool {
    (first..=last).all(|index| {
        let (mut vbo, mut lbo, mut bytes) = (0u32, 0u64, 0u32);
        FatGetNextMcbEntry(
            (*fcb).Vcb.cast(),
            (&raw mut (*fcb).Mcb).cast(),
            index,
            &mut vbo,
            &mut lbo,
            &mut bytes,
        ) != 0
            && in_data_area((*fcb).Vcb, lbo, bytes)
    })
}

/// Makes sure the map holds the whole file, and raises if it can't. Whoever goes through the map
/// run by run calls this before changing anything.
pub unsafe fn make_whole(irp_context: *mut IRP_CONTEXT, fcb: *mut FCB) {
    make_right(irp_context, fcb, |_| 0..u32::MAX)
}

/// The same for the end of the file only: whoever adds clusters continues the chain from the map's
/// last entry. A map may end early, since `forget_from` leaves the rest to the next lookup.
pub unsafe fn make_end_right(irp_context: *mut IRP_CONTEXT, fcb: *mut FCB) {
    make_right(irp_context, fcb, |_| 0..0)
}

/// The same for the run at `vbo` and its neighbours, without going through the whole map. A move
/// needs no more than these for one piece, and does this once per piece.
pub unsafe fn make_whole_around(irp_context: *mut IRP_CONTEXT, fcb: *mut FCB, vbo: u32) {
    make_right(irp_context, fcb, |fcb| {
        let (mut lbo, mut index) = (0u64, 0u32);
        // The entry before the piece; the piece lies in one run, and one more follows.
        FatLookupMcbEntry(
            (*fcb).Vcb.cast(),
            (&raw mut (*fcb).Mcb).cast(),
            vbo.saturating_sub(1),
            &mut lbo,
            core::ptr::null_mut(),
            &mut index,
        );
        index..index.saturating_add(3)
    })
}

unsafe fn make_right(
    irp_context: *mut IRP_CONTEXT,
    fcb: *mut FCB,
    entries: impl Fn(*mut FCB) -> core::ops::Range<u32>,
) {
    for _ in 0..3 {
        // The last run can be the one that is missing. The map then has no wrong entry; it is short.
        if !read_to_end(irp_context, fcb) {
            continue;
        }
        let Some(wrong) = first_wrong(fcb, entries(fcb)) else {
            return;
        };
        forget_from(fcb, wrong);
    }
    FatRaiseStatus(irp_context, STATUS_INSUFFICIENT_RESOURCES as i32);
}

/// Ends the map at `vbo`, after the file's chain was changed from there on. The next lookup, or
/// `read_to_end`, takes the rest from the FAT. It only cuts, so this needs no memory.
///
/// Page reads don't wait for a file that is being moved. Taking the moved piece out of the map and
/// putting it back would leave a gap for them to find; a map that ends early sends them to the FAT.
///
/// Nor can they be kept out with `PagingIoResource` while the piece moves: a page write waits for
/// the move with its page locked, and a page read of that page would wait for the write, the move
/// for the read, and the write for the move.
pub unsafe fn end_at(fcb: *mut FCB, vbo: u32) {
    let sector = i64::from(vbo >> (*(*fcb).Vcb).AllocationSupport.LogOfBytesPerSector);
    FsRtlTruncateLargeMcb((&raw mut (*fcb).Mcb).cast(), sector);
}

/// Looks up the file's last byte, and returns whether the map holds it then. If the size isn't
/// known yet, that is the lookup that finds it.
pub unsafe fn read_to_end(irp_context: *mut IRP_CONTEXT, fcb: *mut FCB) -> bool {
    let size = (*fcb).Header.AllocationSize.__bindgen_anon_1.LowPart;
    if size == 0 {
        return true;
    }
    let (mut lbo, mut length, mut allocated, mut end_on_max) = (0i64, 0u32, 0u8, 0u8);
    FatLookupFileAllocation(
        irp_context,
        fcb,
        size - 1,
        (&raw mut lbo).cast(),
        &mut length,
        &mut allocated,
        &mut end_on_max,
        core::ptr::null_mut(),
    );

    let size = (*fcb).Header.AllocationSize.__bindgen_anon_1.LowPart;
    let mut last = 0u64;
    size == 0
        || (FatLookupMcbEntry(
            (*fcb).Vcb.cast(),
            (&raw mut (*fcb).Mcb).cast(),
            size - 1,
            &mut last,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) != 0
            && is_right(fcb, last, 1))
}

unsafe fn first_wrong(fcb: *mut FCB, entries: core::ops::Range<u32>) -> Option<u32> {
    for index in entries {
        let (mut vbo, mut lbo, mut bytes) = (0u32, 0u64, 0u32);
        if FatGetNextMcbEntry(
            (*fcb).Vcb.cast(),
            (&raw mut (*fcb).Mcb).cast(),
            index,
            &mut vbo,
            &mut lbo,
            &mut bytes,
        ) == 0
        {
            return None;
        }
        if !is_right(fcb, lbo, bytes) {
            return Some(vbo);
        }
    }
    None
}
