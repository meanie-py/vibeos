//! Requests for a medium that isn't in the drive any more.
//!
//! ClassReadWrite looks at DO_VERIFY_VOLUME once per request. Parts of the request are sent later: the other
//! pieces of a large transfer, a piece that is tried again, a request that had to wait for a free packet. By then
//! the medium may have been changed and even the flag been cleared again by a verify. So the request remembers
//! the count of changes, and every piece is held against it before it is sent and before it is tried again.
//!
//! Not in the C, which sends the pieces to whatever is in the drive.

use crate::glue::{DO_VERIFY_VOLUME, SL_OVERRIDE_VERIFY_VOLUME};
use crate::types::*;
use core::sync::atomic::{AtomicU32, Ordering};
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{PDEVICE_OBJECT, PIRP};
use ntkrnl_sys::driver_ddk::FILE_REMOVABLE_MEDIA;
use ntkrnl_sys::inline::tier1::IoGetCurrentIrpStackLocation;

unsafe fn changes<'a>(fdo: PDEVICE_OBJECT) -> &'a AtomicU32 {
    let extension = (*fdo).DeviceExtension as PFUNCTIONAL_DEVICE_EXTENSION;
    AtomicU32::from_ptr((&raw mut (*extension).MediaChangeCount).cast())
}

/// Called before the look at the disk's flag: a change sets the flag first and counts afterwards, so who has
/// the new count also sees the flag.
pub unsafe fn remember(fdo: PDEVICE_OBJECT, irp: PIRP) {
    let count = changes(fdo).load(Ordering::SeqCst) as usize;
    (*irp)
        .Tail
        .Overlay
        .__bindgen_anon_1
        .__bindgen_anon_1
        .DriverContext[2] = count as PVOID;
}

/// Whether the disk's medium can be changed, also as a setting for a disk that doesn't say so itself. A fixed
/// disk's count goes up too, when it was reset, but its requests are just tried again.
///
/// The setting is FDO_HACK_CANNOT_LOCK_MEDIA, which is off unless it was made for this model of drive. On such a
/// disk a plain reset or another capacity also fails the running requests and asks for a verify, page reads
/// included; on other fixed disks they are tried again.
pub unsafe fn can_change(fdo: PDEVICE_OBJECT) -> bool {
    let extension = (*fdo).DeviceExtension as PFUNCTIONAL_DEVICE_EXTENSION;
    (*fdo).Characteristics & FILE_REMOVABLE_MEDIA != 0
        || (!(*extension).PrivateFdoData.is_null()
            && (*(*extension).PrivateFdoData).HotplugInfo.MediaHotplug != 0)
}

/// The medium is to be verified: the flag, then the count.
pub unsafe fn changed(fdo: PDEVICE_OBJECT) -> u32 {
    if can_change(fdo) {
        AtomicU32::from_ptr(&raw mut (*fdo).Flags).fetch_or(DO_VERIFY_VOLUME, Ordering::SeqCst);
    }
    changes(fdo).fetch_add(1, Ordering::SeqCst) + 1
}

/// Whether a piece of a read or write belongs to a request from before a change. Parts of a verify don't.
pub unsafe fn is_outdated(pkt: PTRANSFER_PACKET) -> bool {
    let (fdo, irp) = ((*pkt).Fdo, (*pkt).OriginalIrp);
    // Only the pieces of a client's read or write have this; other packets may have no stack location.
    if (*pkt).CompleteOriginalIrpWhenLastPacketCompletes == 0 || !can_change(fdo) {
        return false;
    }
    let stack = IoGetCurrentIrpStackLocation(irp);
    if (*stack).Flags & SL_OVERRIDE_VERIFY_VOLUME as u8 != 0
        || (*stack).MinorFunction != CLASSP_VOLUME_VERIFY_CHECKED as u8
    {
        return false;
    }
    let count = (*irp)
        .Tail
        .Overlay
        .__bindgen_anon_1
        .__bindgen_anon_1
        .DriverContext[2] as usize;
    changes(fdo).load(Ordering::SeqCst) != count as u32
}
