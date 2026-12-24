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
//! | FALSE   | why                         | not opened, not locked, or a write failed        |
//!
//! When the volume could not be locked for a repair, the C asked the callback whether to go
//! on, and every caller says yes: it then wrote under a mounted file system. And it dismounted
//! and unlocked the volume before it wrote its queued changes. Now it writes only to a locked
//! volume, and before letting go of it.
use crate::prelude::*;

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
    let Write = FixErrors != 0;

    ChkdskCallback = Callback;
    FsCheckMemQueue = core::ptr::null_mut();
    FsCheckTotalFiles = 0;
    // The checker queues its repairs in memory, and only fs_flush below writes them. Without
    // this flag it leaves some damage out of the queue, so a check that only looks would
    // call a damaged volume clean.
    FsCheckFlags = FSCHECK_READ_WRITE as u32;
    if Verbose != 0 {
        FsCheckFlags |= (FSCHECK_VERBOSE | FSCHECK_LIST_FILES) as u32;
    }

    let mut Status = fs_open(DriveRoot, Write as i32);
    if Status < 0 {
        *ExitStatus = Status as ULONG;
        return 0;
    }

    if Write {
        Status = fs_lock(1);
        if Status < 0 {
            if let Some(Report) = Callback {
                Report(VOLUMEINUSE, 0, core::ptr::null_mut());
            }
            fs_close(0);
            *ExitStatus = Status as ULONG;
            return 0;
        }
    }

    if CheckOnlyIfDirty != 0 {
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

    let mut Volume: DOS_FS = core::mem::zeroed();
    let fs = &raw mut Volume;
    if !Write {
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
    if ScanDrive != 0 {
        fix_bad(fs);
    }
    reclaim_file(fs);
    let free_clusters = update_free(fs);
    file_unused();
    qfree(&raw mut FsCheckMemQueue);

    FsCheckTotalFiles = 0;
    VfatPrint(c"Starting verification pass.\n".as_ptr() as PCHAR);
    read_fat(fs);
    scan_root(fs);
    reclaim_free(fs);
    qfree(&raw mut FsCheckMemQueue);

    let Changed = fs_changed() != 0;
    let Damaged = fs_changed_from((*fs).fat_start as i64) != 0;
    if Changed && Write {
        VfatPrint(c"Performing changes.\n".as_ptr() as PCHAR);
    } else if Changed {
        VfatPrint(c"Leaving filesystem unchanged.\n".as_ptr() as PCHAR);
    }

    print_summary(DriveRoot, &Volume, free_clusters);

    if Write {
        Status = fs_flush();
        // What the file system has cached is older than what was just written.
        fs_dismount();
        fs_lock(0);
    }
    fs_close(0);

    if Status < 0 {
        *ExitStatus = Status as ULONG;
        return 0;
    }
    *ExitStatus = if Changed && !Write {
        // Before the first FAT there are only the dirty bit and the count of free clusters,
        // which any power cut leaves wrong.
        if Damaged {
            STATUS_DISK_CORRUPT_ERROR
        } else {
            STATUS_VOLUME_DIRTY
        }
    } else {
        STATUS_SUCCESS
    } as ULONG;
    1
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
