//! `VfatChkdsk`, from sdk/lib/fslib/vfatlib/vfatlib.c. In its own file so that vfatlib-difftest
//! can compile it on the host, with the vendored checker, and run it on image files.
//!
//! DIVERGES from the C in what it answers and in when it writes. The C answered FALSE with
//! STATUS_DISK_CORRUPT_ERROR alike for a dirty volume, a repaired one and one it could not
//! open, so autochk never offered a repair. Here:
//!
//! | returns | `*ExitStatus`               | meaning                                          |
//! |---------|-----------------------------|--------------------------------------------------|
//! | TRUE    | `STATUS_SUCCESS`            | clean, or repaired                               |
//! | TRUE    | `STATUS_DISK_CORRUPT_ERROR` | dirty or damaged, and nothing was written        |
//! | TRUE    | `STATUS_VOLUME_DIRTY`       | looked at whole: marked dirty, files undamaged   |
//! | FALSE   | why                         | not opened, not locked, or unreadable; or a      |
//! |         |                             | write failed, and the volume is marked as tried  |
//!
//! When the volume could not be locked for a repair, the C asked the callback whether to go
//! on, and every caller says yes: it then wrote under a mounted file system. And it dismounted
//! and unlocked the volume before it wrote its queued changes. Now it writes only to a locked
//! volume, and before letting go of it.
use crate::prelude::*;

/// In the boot sector beside the dirty bit: a repair has begun (vendor/dosfstools/io.h).
const FS_STATE_TRIED: u8 = 0x80;
const STATUS_VOLUME_DIRTY: NTSTATUS = 0xC0000806u32 as NTSTATUS;

#[no_mangle]
pub static mut ChkdskCallback: PFMIFSCALLBACK = None;

#[no_mangle]
pub static mut FsCheckFlags: ULONG = 0;

#[no_mangle]
pub static mut FsCheckMemQueue: PVOID = core::ptr::null_mut();

#[no_mangle]
pub static mut FsCheckTotalFiles: ULONG = 0;

#[no_mangle]
pub unsafe extern "system" fn VfatChkdsk(
    DriveRoot: PUNICODE_STRING,
    Callback: PFMIFSCALLBACK,
    FixErrors: BOOLEAN,
    Verbose: BOOLEAN,
    CheckOnlyIfDirty: BOOLEAN,
    ScanDrive: BOOLEAN,
    _pUnknown1: PVOID,
    _pUnknown2: PVOID,
    _pUnknown3: PVOID,
    _pUnknown4: PVOID,
    ExitStatus: PULONG,
) -> BOOLEAN {
    let Repair = if FixErrors != 0 {
        Repair::All
    } else {
        Repair::None
    };
    chkdsk(
        DriveRoot,
        Callback,
        Repair,
        Verbose != 0,
        CheckOnlyIfDirty != 0,
        ScanDrive != 0,
        core::ptr::null_mut(),
        ExitStatus,
    )
}

/// The repair for when nobody is there to ask. It answers as [`VfatChkdsk`] does, and writes
/// only if every repair the volume needs loses nothing: clusters of no file become files, a
/// broken FAT copy is replaced, the free count, the dirty bit. It also leaves alone a volume on
/// which an earlier repair did not finish. Both are `STATUS_DISK_CORRUPT_ERROR`.
///
/// The system volume can't be locked. There fastfat stops writing instead, but only once a first
/// look has shown that the volume needs a repair and may have it. If `Restart` is TRUE afterwards,
/// the volume has been written to, whatever the answer: fastfat no longer knows what is on it, the
/// handle stays open so that nobody verifies it, and the caller must restart the machine at once.
/// The volume is then either repaired or marked as tried, so this can't happen at every boot.
#[no_mangle]
pub unsafe extern "system" fn VfatRepairUnattended(
    DriveRoot: PUNICODE_STRING,
    Callback: PFMIFSCALLBACK,
    Restart: PBOOLEAN,
    ExitStatus: PULONG,
) -> BOOLEAN {
    *Restart = 0;
    chkdsk(
        DriveRoot,
        Callback,
        Repair::Safe,
        false,
        false,
        false,
        Restart,
        ExitStatus,
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Repair {
    None,
    Safe,
    All,
}

unsafe fn chkdsk(
    DriveRoot: PUNICODE_STRING,
    Callback: PFMIFSCALLBACK,
    Repair: Repair,
    Verbose: bool,
    CheckOnlyIfDirty: bool,
    ScanDrive: bool,
    Restart: PBOOLEAN,
    ExitStatus: PULONG,
) -> BOOLEAN {
    let Write = Repair != Repair::None;

    ChkdskCallback = Callback;
    FsCheckMemQueue = core::ptr::null_mut();
    FsCheckTotalFiles = 0;
    // The checker queues its repairs in memory, and only fs_flush below writes them. Without
    // this flag it leaves some damage out of the queue, so a check that only looks would
    // call a damaged volume clean.
    FsCheckFlags = FSCHECK_READ_WRITE as u32;
    if Verbose {
        FsCheckFlags |= (FSCHECK_VERBOSE | FSCHECK_LIST_FILES) as u32;
    }

    let mut Status = fs_open(DriveRoot, Write as i32);
    if Status < 0 {
        *ExitStatus = Status as ULONG;
        return 0;
    }

    let mut System = false;
    if Write {
        Status = fs_lock(1);
        System = Status == STATUS_ACCESS_DENIED && !Restart.is_null();
        if Status < 0 && !System {
            return in_use(Callback, Status, ExitStatus);
        }
    }

    if CheckOnlyIfDirty {
        let Dirty = fs_isdirty() != 0;
        if !Dirty || !Write {
            if Write {
                fs_lock(0);
            }
            fs_close(0);
            *ExitStatus = if Dirty {
                STATUS_DISK_CORRUPT_ERROR
            } else {
                STATUS_SUCCESS
            } as ULONG;
            return 1;
        }
    }

    let mut Pass = Pass {
        DriveRoot,
        Repair,
        ScanDrive,
        Act: !System,
        ..Pass::NONE
    };
    Status = Pass.run();
    if System && Status >= 0 && Pass.Changed && !Pass.Refused {
        // What fastfat still had to write may change the picture, so everything is read again.
        Status = fs_stop_writes(1);
        if Status < 0 {
            return in_use(Callback, Status, ExitStatus);
        }
        Pass.Act = true;
        Status = Pass.run();
    }
    if Status >= 0 && fs_marked() != 0 {
        // Only what is on the disk counts: the volume is clean once another look finds nothing
        // but the two bits in its boot sector.
        let mut Look = Pass {
            DriveRoot,
            ..Pass::NONE
        };
        Status = Look.run();
        if Status >= 0 && fs_changed_from(512) != 0 {
            Status = STATUS_DISK_CORRUPT_ERROR as NTSTATUS;
        }
        if Status >= 0 {
            Status = fs_finish();
        }
    }

    if System && fs_marked() != 0 {
        *Restart = 1;
    } else {
        if System {
            fs_stop_writes(0);
        } else if Write {
            // What the file system has cached is older than what was just written.
            fs_dismount();
            fs_lock(0);
        }
        fs_close(0);
    }

    if Status < 0 {
        *ExitStatus = Status as ULONG;
        return 0;
    }
    *ExitStatus = if Pass.Refused {
        STATUS_DISK_CORRUPT_ERROR
    } else if Pass.Changed && !Write {
        // Before the first FAT there are only the dirty bit and the count of free clusters,
        // which any power cut leaves wrong.
        if Pass.Damaged {
            STATUS_DISK_CORRUPT_ERROR
        } else {
            STATUS_VOLUME_DIRTY
        }
    } else {
        STATUS_SUCCESS
    } as ULONG;
    1
}

unsafe fn in_use(Callback: PFMIFSCALLBACK, Status: NTSTATUS, ExitStatus: PULONG) -> BOOLEAN {
    if let Some(Report) = Callback {
        Report(VOLUMEINUSE, 0, core::ptr::null_mut());
    }
    fs_close(0);
    *ExitStatus = Status as ULONG;
    0
}

/// One look at the whole volume, and what it found.
struct Pass {
    DriveRoot: PUNICODE_STRING,
    Repair: Repair,
    ScanDrive: bool,
    /// Whether the repairs are made too.
    Act: bool,
    Changed: bool,
    Damaged: bool,
    Refused: bool,
    Written: NTSTATUS,
}

impl Pass {
    const NONE: Pass = Pass {
        DriveRoot: core::ptr::null_mut(),
        Repair: Repair::None,
        ScanDrive: false,
        Act: false,
        Changed: false,
        Damaged: false,
        Refused: false,
        Written: STATUS_SUCCESS,
    };

    unsafe fn run(&mut self) -> NTSTATUS {
        fs_forget();
        (self.Changed, self.Damaged, self.Refused) = (false, false, false);
        let Status = run_guarded(check, core::ptr::from_mut(self).cast());
        if Status < 0 {
            Status
        } else {
            self.Written
        }
    }
}

/// The check itself, and the writing. The checker may give up anywhere in here.
unsafe extern "C" fn check(Context: *mut core::ffi::c_void) {
    let Pass = &mut *Context.cast::<Pass>();
    let mut Volume: DOS_FS = core::mem::zeroed();
    let fs = &raw mut Volume;
    if !Pass.Act {
        VfatPrint(c"Only checking: the changes named below are not made.\n".as_ptr() as PCHAR);
    }
    read_boot(fs);

    VfatPrint(c"Starting check/repair pass.\n".as_ptr() as PCHAR);
    loop {
        read_fat(fs);
        if scan_root(fs) == 0 {
            break;
        }
        qfree(&raw mut FsCheckMemQueue);
    }
    if Pass.ScanDrive {
        fix_bad(fs);
    }
    // Clusters that belong to no file become files, and the count of free ones is corrected.
    fs_safe(1);
    reclaim_file(fs);
    let free_clusters = update_free(fs);
    fs_safe(0);
    file_unused();
    qfree(&raw mut FsCheckMemQueue);

    FsCheckTotalFiles = 0;
    VfatPrint(c"Starting verification pass.\n".as_ptr() as PCHAR);
    read_fat(fs);
    scan_root(fs);
    reclaim_free(fs);
    qfree(&raw mut FsCheckMemQueue);

    Pass.Changed = fs_changed() != 0;
    Pass.Damaged = fs_changed_from((*fs).fat_start as i64) != 0;
    let StateByte = if (*fs).fat_bits == 32 { 0x41 } else { 0x25 };
    if Pass.Changed && Pass.Repair == Repair::Safe {
        let mut State = 0u8;
        fs_read(StateByte as i64, 1, (&raw mut State).cast());
        if State & FS_STATE_TRIED != 0 {
            VfatPrint(c"An earlier repair did not finish.\n".as_ptr() as PCHAR);
            Pass.Refused = true;
        } else if fs_risky() != 0 {
            VfatPrint(c"Some of these changes could lose data.\n".as_ptr() as PCHAR);
            Pass.Refused = true;
        }
    }
    if Pass.Changed && Pass.Repair != Repair::None && Pass.Act && !Pass.Refused {
        VfatPrint(c"Performing changes.\n".as_ptr() as PCHAR);
        mark_fat_clean(fs);
        Pass.Written = fs_flush(StateByte);
    } else if Pass.Changed {
        VfatPrint(c"Leaving filesystem unchanged.\n".as_ptr() as PCHAR);
    }
    if Pass.Written >= 0 {
        print_summary(Pass.DriveRoot, &Volume, free_clusters);
    }
}

/// FAT entry 1 says too whether the volume is dirty: fastfat clears its top bit. FAT12 has none.
unsafe fn mark_fat_clean(fs: *mut DOS_FS) {
    let mut Clean = [0xFFu8; 4];
    let Size = match (*fs).fat_bits {
        32 => 4,
        16 => 2,
        _ => return,
    };
    fs_safe(1);
    for Copy in 0..(*fs).nfats as i64 {
        let Entry = (*fs).fat_start as i64 + Copy * (*fs).fat_size as i64 + Size as i64;
        fs_write(Entry, Size, Clean.as_mut_ptr().cast());
    }
    fs_safe(0);
}

unsafe fn print_summary(DriveRoot: PUNICODE_STRING, fs: &DOS_FS, free_clusters: u32) {
    let Name = core::slice::from_raw_parts((*DriveRoot).Buffer, (*DriveRoot).Length as usize / 2);
    if Name.len() >= 5 && Name[..4] == [b'\\', b'?', b'?', b'\\'].map(u16::from) {
        // 0x5F: upper case
        let DriveLetter: [WCHAR; 2] = [Name[4] & 0x5F, 0];
        VfatPrint(
            c"Chkdsk complete for Volume %S.\n".as_ptr() as PCHAR,
            DriveLetter.as_ptr(),
        );
        VfatPrint(
            c"%10u files on disk.\n\n".as_ptr() as PCHAR,
            FsCheckTotalFiles,
        );
        VfatPrint(
            c"%10u bytes per cluster.\n".as_ptr() as PCHAR,
            fs.cluster_size,
        );
        VfatPrint(
            c"%10u total clusters on the disk.\n".as_ptr() as PCHAR,
            fs.data_clusters,
        );
        VfatPrint(
            c"%10u clusters available on the disk.\n".as_ptr() as PCHAR,
            free_clusters,
        );
    } else {
        VfatPrint(
            c"%wZ: %u files, %u/%u clusters\n".as_ptr() as PCHAR,
            DriveRoot,
            FsCheckTotalFiles,
            fs.data_clusters.wrapping_sub(free_clusters),
            fs.data_clusters,
        );
    }
}
