//! Lets a disk checker repair the volume Windows runs from.
//!
//! That volume can't be locked: its files are open from the first driver on. So the checker asks
//! fastfat to stop writing instead. Everything cached is written first; from then on only the
//! handle that asked may write, to the sectors, while reads go on for everyone. Since fastfat's
//! idea of the volume is out of date after the first repair, writes are not allowed again after
//! it: the checker has to restart the machine. Without a repair it can take the stop back.
//!
//! There is one system volume, so there is one stop.
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering::SeqCst};

use ntkrnl_sys::constants::IRP_MJ_WRITE;
use ntkrnl_sys::ddk::{
    CcIsThereDirtyData, IoGetCurrentIrpStackLocation, SeSinglePrivilegeCheck, ZwClose, ZwOpenKey,
    LUID, NTSTATUS, OBJECT_ATTRIBUTES, PFILE_OBJECT, PIRP, UNICODE_STRING,
};

use crate::flush::FatFlushVolume;
use crate::types::{
    _TYPE_OF_OPEN_UserVolumeOpen as UserVolumeOpen, CCB, FCB, IRP_CONTEXT_FLAG_WAIT, PIRP_CONTEXT,
    VCB, VCB_STATE_FLAG_BOOT_OR_PAGING_FILE, VCB_STATE_FLAG_LOCKED, VCB_STATE_FLAG_WRITE_PROTECTED,
};

/// CTL_CODE(FILE_DEVICE_FILE_SYSTEM, 0x8F0, METHOD_BUFFERED, FILE_WRITE_ACCESS), ours. The input
/// is one byte: 1 stops the writes of everyone else, 0 allows them again. Also in
/// vendor/dosfstools/io.h.
pub const FSCTL_STOP_WRITES: u32 = 0x0009_A3C0;

const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000000Du32 as i32;
const STATUS_ACCESS_DENIED: NTSTATUS = 0xC0000022u32 as i32;
const STATUS_INVALID_DEVICE_STATE: NTSTATUS = 0xC0000184u32 as i32;
pub const STATUS_MEDIA_WRITE_PROTECTED: NTSTATUS = 0xC00000A2u32 as i32;

const SE_MANAGE_VOLUME_PRIVILEGE: LUID = LUID {
    LowPart: 28,
    HighPart: 0,
};

const FLUSH: i32 = 1;

/// The volume whose writes are stopped, and the handle that may still write.
static STOPPED: AtomicPtr<VCB> = AtomicPtr::new(null_mut());
static OWNER: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
/// The owner has written: fastfat must not write to this volume again.
static REPAIRED: AtomicBool = AtomicBool::new(false);
/// Its reads and writes don't pass through the cache, so a stop could not hold it. Not every
/// system has a paging file: see [`registry_writes`].
static PAGING_FILE_OPENED: AtomicBool = AtomicBool::new(false);

pub fn paging_file_opened() {
    PAGING_FILE_OPENED.store(true, SeqCst);
}

pub fn is_stopped(vcb: *const VCB) -> bool {
    !vcb.is_null() && STOPPED.load(SeqCst).cast_const() == vcb
}

pub fn is_owner(vcb: *const VCB, file: PFILE_OBJECT) -> bool {
    is_stopped(vcb) && OWNER.load(SeqCst) == file.cast()
}

/// Whether a write to `vcb` that `irp` asks for must fail with STATUS_MEDIA_WRITE_PROTECTED.
pub unsafe fn refuses(vcb: *const VCB, irp: PIRP) -> bool {
    is_stopped(vcb)
        && (irp.is_null() || !is_owner(vcb, (*IoGetCurrentIrpStackLocation(irp)).FileObject))
}

/// The same for a request that may also be a read.
pub unsafe fn refuses_request(irp_context: PIRP_CONTEXT, vcb: *const VCB, irp: PIRP) -> bool {
    u32::from((*irp_context).MajorFunction) == IRP_MJ_WRITE as u32 && refuses(vcb, irp)
}

/// The owner has written at `position`. The boot sector alone, where it first marks the volume,
/// doesn't count: if that fails or doesn't stay on the disk, it can still take the stop back.
pub fn owner_wrote(position: u64) {
    if position >= 512 {
        REPAIRED.store(true, SeqCst);
    }
}

/// Requests that change the volume without passing [`refuses`], or that end the mount.
pub unsafe fn refuses_control(code: u32, irp: PIRP) -> bool {
    const FSCTL_LOCK_VOLUME: u32 = 0x0009_0018;
    const FSCTL_DISMOUNT_VOLUME: u32 = 0x0009_0020;
    const FSCTL_MOVE_FILE: u32 = 0x0009_0074;
    if STOPPED.load(SeqCst).is_null()
        || !matches!(
            code,
            FSCTL_LOCK_VOLUME | FSCTL_DISMOUNT_VOLUME | FSCTL_MOVE_FILE
        )
    {
        return false;
    }
    let (mut vcb, mut fcb, mut ccb): (*mut VCB, *mut FCB, *mut CCB) =
        (null_mut(), null_mut(), null_mut());
    let file = (*IoGetCurrentIrpStackLocation(irp)).FileObject;
    crate::filobsup::FatDecodeFileObject(file, &mut vcb, &mut fcb, &mut ccb);
    is_stopped(vcb)
}

/// The owner's handle goes away. True if the volume has been repaired: the stop then holds.
pub unsafe fn owner_closes(vcb: *mut VCB, file: PFILE_OBJECT) -> bool {
    if !is_owner(vcb, file) {
        return false;
    }
    let repaired = resume(vcb) < 0;
    // Nobody is the owner now, also not a later file object at the same address.
    OWNER.store(null_mut(), SeqCst);
    repaired
}

unsafe fn resume(vcb: *mut VCB) -> NTSTATUS {
    if REPAIRED.load(SeqCst) {
        return STATUS_INVALID_DEVICE_STATE;
    }
    (*vcb).VcbState &= !VCB_STATE_FLAG_WRITE_PROTECTED;
    STOPPED.store(null_mut(), SeqCst);
    OWNER.store(null_mut(), SeqCst);
    STATUS_SUCCESS
}

/// FSCTL_STOP_WRITES. The caller completes the request with the answer.
pub unsafe fn control(irp_context: PIRP_CONTEXT, irp: PIRP) -> NTSTATUS {
    let stack = IoGetCurrentIrpStackLocation(irp);
    let file = (*stack).FileObject;
    let (mut vcb, mut fcb, mut ccb): (*mut VCB, *mut FCB, *mut CCB) =
        (null_mut(), null_mut(), null_mut());
    let kind = crate::filobsup::FatDecodeFileObject(file, &mut vcb, &mut fcb, &mut ccb);
    let input = (*irp).AssociatedIrp.SystemBuffer.cast::<u8>();
    if kind != UserVolumeOpen
        || ccb.is_null()
        || input.is_null()
        || (*stack).Parameters.FileSystemControl.InputBufferLength != 1
    {
        return STATUS_INVALID_PARAMETER;
    }
    // CCB_FLAG_MANAGE_VOLUME_ACCESS is not enough: whoever may open the disk itself has it too.
    if SeSinglePrivilegeCheck(SE_MANAGE_VOLUME_PRIVILEGE, (*irp).RequestorMode) == 0 {
        return STATUS_ACCESS_DENIED;
    }
    let stop = *input != 0;

    (*irp_context).Flags |= IRP_CONTEXT_FLAG_WAIT;
    crate::externs::FatAcquireExclusiveVcb(irp_context, vcb);
    let mut status = STATUS_SUCCESS;
    let p_status = addr_of_mut!(status);
    crate::seh::try_finally(
        &mut (),
        |_| {
            crate::verfysup::FatVerifyVcb(irp_context, vcb);
            *p_status = match (stop, is_stopped(vcb)) {
                (true, false) => begin(irp_context, vcb, file),
                (false, true) if is_owner(vcb, file) => resume(vcb),
                _ => STATUS_INVALID_DEVICE_STATE,
            };
        },
        |_, _| crate::externs::FatReleaseVcb(irp_context, vcb),
    );
    status
}

/// Whether the registry has its files open, which it does after the checks at boot. From then on
/// it writes to them at any time, and can't go on without that.
unsafe fn registry_writes() -> bool {
    const KEY_READ: u32 = 0x0002_0019;
    const OBJ_KERNEL_CASE_INSENSITIVE: u32 = 0x240;
    let source = b"\\Registry\\Machine\\Software\\Microsoft";
    let mut text = [0u16; 40];
    for (to, from) in text.iter_mut().zip(source) {
        *to = u16::from(*from);
    }
    let mut name: UNICODE_STRING = core::mem::zeroed();
    name.Length = (source.len() * 2) as u16;
    name.MaximumLength = name.Length;
    name.Buffer = text.as_mut_ptr();
    let mut attributes: OBJECT_ATTRIBUTES = core::mem::zeroed();
    attributes.Length = core::mem::size_of::<OBJECT_ATTRIBUTES>() as _;
    attributes.ObjectName = &raw mut name;
    attributes.Attributes = OBJ_KERNEL_CASE_INSENSITIVE as _;
    let mut key = null_mut();
    if ZwOpenKey(&raw mut key, KEY_READ, &raw mut attributes) < 0 {
        return false;
    }
    ZwClose(key);
    true
}

unsafe fn begin(irp_context: PIRP_CONTEXT, vcb: *mut VCB, file: PFILE_OBJECT) -> NTSTATUS {
    // A handle that shares no write access counts as a lock, and the checker's is one.
    let locked_by_another = (*vcb).VcbState & VCB_STATE_FLAG_LOCKED != 0
        && (*vcb).FileObjectWithVcbLocked != file.cast();
    // Any other volume can be locked. A second volume can't get here while one is stopped.
    if (*vcb).VcbState & VCB_STATE_FLAG_BOOT_OR_PAGING_FILE == 0
        || (*vcb).VcbState & VCB_STATE_FLAG_WRITE_PROTECTED != 0
        || locked_by_another
        || PAGING_FILE_OPENED.load(SeqCst)
        || registry_writes()
        || !STOPPED.load(SeqCst).is_null()
    {
        return STATUS_INVALID_DEVICE_STATE;
    }
    // Twice: what was being written during the first round is cached by the second.
    for _ in 0..2 {
        let status = FatFlushVolume(irp_context, vcb, FLUSH as _);
        if status < 0 {
            return status;
        }
    }
    OWNER.store(file.cast(), SeqCst);
    STOPPED.store(vcb, SeqCst);
    (*vcb).VcbState |= VCB_STATE_FLAG_WRITE_PROTECTED;
    if CcIsThereDirtyData((*vcb).Vpb) != 0 {
        resume(vcb);
        return STATUS_INVALID_DEVICE_STATE;
    }
    STATUS_SUCCESS
}
