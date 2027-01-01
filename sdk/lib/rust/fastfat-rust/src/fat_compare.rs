//! Whether the medium in the drive still has the FAT that we know: for a verify that has found the
//! label, serial number and layout of its volume.
//!
//! No file of the C, which takes those three as proof. A copied medium has the same ones, and a
//! medium that another computer has written to keeps its own; what is cached here is wrong for both.
//!
//! What can't be told apart: a copy that is the same sector by sector, a change that is only in
//! sectors waiting here to be written, and anything in a part of the FAT that isn't in memory.

use crate::externs::{DbgPrint, FatBytesPerFat, FatReservedBytes};
use crate::types::{
    IRP_CONTEXT, VCB, VCB_STATE_FLAG_BOOT_OR_PAGING_FILE, VCB_STATE_FLAG_REMOVABLE_MEDIA,
};
use core::ffi::c_void;
use ntkrnl_sys::ddk::{CcMapData, CcUnpinData, ExFreePool};
use ntkrnl_sys::inline::ke::KeQueryInterruptTime;

extern "system" {
    /// Raises if there is none.
    fn FsRtlAllocatePoolWithTag(pool: u32, length: u32, tag: u32) -> *mut core::ffi::c_void;
}

/// In `VcbState`, beside fatstruc.h's: the medium of this volume has been replaced by one that looks
/// like it. A mount must not go on with this volume, whose files have the clusters of the old one.
pub(crate) const VCB_STATE_FLAG_NO_REMOUNT: u32 = 0x8000_0000;

pub(crate) enum Medium {
    Same,
    Other,
    Unreadable,
}

const PAGE: u32 = 0x1000;
/// Read at once. At most 128 sectors, a bit each.
const PIECE: u32 = 0x10000;

/// With the volume held exclusively: an allocation in progress has changed a page that isn't on the
/// list of dirty sectors for a moment. `quiet`: a failed read is reported, otherwise raised.
pub(crate) unsafe fn compare(
    irp_context: *mut IRP_CONTEXT,
    vcb: *mut VCB,
    quiet: bool,
) -> Medium {
    // A fixed disk doesn't change, and a mistake here would take the system's volume away.
    if (*vcb).VcbState & VCB_STATE_FLAG_REMOVABLE_MEDIA == 0
        || (*vcb).VcbState & VCB_STATE_FLAG_BOOT_OR_PAGING_FILE != 0
    {
        return Medium::Same;
    }
    let mut buffer = core::ptr::null_mut();
    let mut bcb = core::ptr::null_mut();
    let (p_buffer, p_bcb) = (&raw mut buffer, &raw mut bcb);
    let mut result = Medium::Same;
    let p_result = &raw mut result;
    crate::seh::try_finally(
        &mut (),
        |_| {
            // 4: NonPagedPoolCacheAligned.
            *p_buffer = FsRtlAllocatePoolWithTag(4, PIECE, 0x6346_6146);
            *p_result = pieces(irp_context, vcb, quiet, (*p_buffer).cast(), p_bcb);
        },
        |_, _| {
            unmap(p_bcb);
            if !(*p_buffer).is_null() {
                ExFreePool(*p_buffer);
            }
        },
    );
    result
}

/// The cached bytes of the volume file, only if they are in memory: the cache doesn't wait for a read.
unsafe fn map(vcb: *mut VCB, from: u32, length: u32, bcb: *mut *mut c_void) -> Option<*const u8> {
    let mut offset = core::mem::zeroed::<ntkrnl_sys::ddk::LARGE_INTEGER>();
    offset.QuadPart = from.into();
    let mut cached = core::ptr::null_mut();
    let file = (*vcb).VirtualVolumeFile;
    (CcMapData(file, &raw mut offset, length, 0, bcb, &raw mut cached) != 0)
        .then_some(cached.cast_const().cast())
}

unsafe fn unmap(bcb: *mut *mut c_void) {
    if !(*bcb).is_null() {
        CcUnpinData(*bcb);
        *bcb = core::ptr::null_mut();
    }
}

unsafe fn pieces(
    irp_context: *mut IRP_CONTEXT,
    vcb: *mut VCB,
    quiet: bool,
    buffer: *mut u8,
    bcb: *mut *mut c_void,
) -> Medium {
    let bpb = (&raw const (*vcb).Bpb).cast();
    let fat = FatReservedBytes(bpb);
    let fat_end = fat + FatBytesPerFat(bpb);
    let sector = 1u32 << (*vcb).AllocationSupport.LogOfBytesPerSector;
    // The first two entries belong to no cluster, and the second one holds the dirty mark.
    let marks = u32::from((*vcb).AllocationSupport.FatIndexBitSize) * 2 / 8;

    let (mut compared, mut waiting, mut read) = (0u32, 0u32, 0u32);
    let begun = KeQueryInterruptTime();

    let mut piece = fat & !(PIECE - 1);
    while piece < fat_end {
        let (start, end) = (piece.max(fat), (piece + PIECE).min(fat_end));
        // Any other page would be read from this medium now, and compared with itself.
        let part = |i: u32| {
            let page = piece + i * PAGE;
            let (from, to) = (page.max(start), (page + PAGE).min(end));
            (from < to).then_some((from, to))
        };
        let pages = (0..PIECE / PAGE).filter(|&i| {
            let found = part(i).is_some_and(|(from, to)| map(vcb, from, to - from, bcb).is_some());
            unmap(bcb);
            found
        });
        let pages = pages.fold(0u32, |bits, i| bits | 1 << i);
        if pages != 0 {
            // Before the medium is read: a sector may be written and off the list afterwards, but one
            // that is clean now stays so.
            let dirty = crate::fat_writes::unwritten(vcb, piece, PIECE / sector);
            if crate::fsctrl::FatPerformVerifyDiskRead(
                irp_context,
                vcb,
                buffer.cast(),
                start.into(),
                end - start,
                quiet.into(),
            ) == 0
            {
                return Medium::Unreadable;
            }
            read += end - start;
            for (from, to) in (0..PIECE / PAGE)
                .filter(|i| pages & 1 << i != 0)
                .filter_map(part)
            {
                let Some(cached) = map(vcb, from, to - from, bcb) else {
                    continue; // It has left memory since.
                };
                for at in (from..to).step_by(sector as usize) {
                    let skip = if at == fat { marks } else { 0 };
                    let length = (sector - skip) as usize;
                    let ours = cached.add((at - from + skip) as usize);
                    let theirs = buffer.add((at - start + skip) as usize);
                    if dirty & 1 << ((at - piece) / sector) != 0 {
                        waiting += 1;
                        continue;
                    }
                    compared += 1;
                    if core::slice::from_raw_parts(ours, length)
                        != core::slice::from_raw_parts(theirs, length)
                    {
                        DbgPrint(
                            c"[FASTFAT] verify: sector %lu of the FAT isn't the one that we know, so this is another medium\n"
                                .as_ptr(),
                            (at - fat) / sector,
                        );
                        return Medium::Other;
                    }
                }
                unmap(bcb);
            }
        }
        piece += PIECE;
    }
    DbgPrint(
        c"[FASTFAT] verify: the same medium, %lu sectors of the FAT compared, %lu waiting to be written (%lu of %lu KB read, %lu ms)\n"
            .as_ptr(),
        compared,
        waiting,
        read / 1024,
        (fat_end - fat) / 1024,
        ((KeQueryInterruptTime() - begun) / 10_000) as u32,
    );
    Medium::Same
}
