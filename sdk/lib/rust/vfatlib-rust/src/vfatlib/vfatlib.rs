use crate::prelude::*;
use crate::vfatlib::chkdsk::ChkdskCallback;
use crate::vfatlib::fat12::Fat12Format;
use crate::vfatlib::fat16::Fat16Format;
use crate::vfatlib::fat32::Fat32Format;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
/// Is this a hard disk (partitioned, and booted by the BIOS as drive 0x80), as opposed to a
/// floppy (a superfloppy at offset 0, drive 0x00)?
///
/// Not the C: vfatlib tests `MediaType == FixedMedia`, so a USB stick (`RemovableMedia`, the
/// media type of removable *hard disks*; floppies have their own `F3_*`/`F5_*` types) was
/// formatted as a superfloppy even through `\Device\HarddiskN\PartitionM`: offset 0, no
/// hidden sectors, the whole disk's length, and BIOS drive 0x00. Its FAT32 boot sector then
/// read floppy 0 ("Disk error") on the OptiPlex 9020, and LBA 14 of the disk instead of the
/// partition's. QEMU's install disk is `removable=off` (FixedMedia), which hid it.
pub(crate) fn is_hard_disk_media(media: MEDIA_TYPE) -> bool {
    media == FixedMedia || media == RemovableMedia
}

/// The BPB's BIOS drive number: 0x80 for a hard disk, 0x00 for a floppy.
pub(crate) fn bios_drive_number(media: MEDIA_TYPE) -> u8 {
    if is_hard_disk_media(media) { 0x80 } else { 0x00 }
}

#[no_mangle]
pub unsafe extern "system" fn VfatFormat(
    DriveRoot: PUNICODE_STRING,
    Callback: PFMIFSCALLBACK,
    QuickFormat: BOOLEAN,
    BackwardCompatible: BOOLEAN,
    MediaType: MEDIA_TYPE,
    Label: PUNICODE_STRING,
    ClusterSize: ULONG,
) -> BOOLEAN {
    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut DiskGeometry: DISK_GEOMETRY = core::mem::zeroed();
    let mut Iosb: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut FileHandle: HANDLE = core::ptr::null_mut();
    let mut PartitionInfo: PARTITION_INFORMATION_EX = core::mem::zeroed();
    let mut Context: FORMAT_CONTEXT = core::mem::zeroed();
    let mut FatType: FAT_TYPE = FAT_UNKNOWN;
    let mut Status: NTSTATUS;
    let mut LockStatus: NTSTATUS;

    DPRINT!("VfatFormat(DriveRoot '%wZ')\n", DriveRoot);

    // FIXME:
    UNREFERENCED_PARAMETER!(BackwardCompatible);
    UNREFERENCED_PARAMETER!(MediaType);

    Context.TotalSectorCount = 0;
    Context.CurrentSectorCount = 0;
    Context.Callback = Callback;
    Context.Success = (FALSE as u8);
    Context.Percent = 0;

    // InitializeObjectAttributes(&ObjectAttributes, DriveRoot, FACT_0005, NULL, NULL)
    ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
    ObjectAttributes.RootDirectory = core::ptr::null_mut();
    ObjectAttributes.ObjectName = DriveRoot;
    ObjectAttributes.Attributes = 0;
    ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
    ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

    Status = NtOpenFile(
        core::ptr::addr_of_mut!(FileHandle),
        FILE_GENERIC_READ | FILE_GENERIC_WRITE | SYNCHRONIZE,
        core::ptr::addr_of_mut!(ObjectAttributes),
        core::ptr::addr_of_mut!(Iosb),
        FILE_SHARE_READ,
        FILE_SYNCHRONOUS_IO_ALERT,
    );
    if !(Status >= 0 as NTSTATUS) {
        DPRINT1!("NtOpenFile() failed with status 0x%08x\n", Status);
        return (FALSE) as BOOLEAN;
    }

    Status = NtDeviceIoControlFile(
        FileHandle,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Iosb),
        IOCTL_DISK_GET_DRIVE_GEOMETRY,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(DiskGeometry) as PVOID,
        core::mem::size_of::<DISK_GEOMETRY>() as ULONG,
    );
    if !(Status >= 0 as NTSTATUS) {
        DPRINT!("IOCTL_DISK_GET_DRIVE_GEOMETRY failed with status 0x%08x\n", Status);
        NtClose(FileHandle);
        return (FALSE) as BOOLEAN;
    }

    if is_hard_disk_media(DiskGeometry.MediaType) {
        DPRINT!("Cylinders %I64d\n", DiskGeometry.Cylinders.QuadPart);
        DPRINT!("TracksPerCylinder %ld\n", DiskGeometry.TracksPerCylinder);
        DPRINT!("SectorsPerTrack %ld\n", DiskGeometry.SectorsPerTrack);
        DPRINT!("BytesPerSector %ld\n", DiskGeometry.BytesPerSector);
        DPRINT!(
            "DiskSize %I64d\n",
            (DiskGeometry.Cylinders.QuadPart as ULONGLONG)
                .wrapping_mul(DiskGeometry.TracksPerCylinder as ULONGLONG)
                .wrapping_mul(DiskGeometry.SectorsPerTrack as ULONGLONG)
                .wrapping_mul(DiskGeometry.BytesPerSector as ULONGLONG)
        );

        Status = NtDeviceIoControlFile(
            FileHandle,
            core::ptr::null_mut(),
            None,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Iosb),
            IOCTL_DISK_GET_PARTITION_INFO_EX,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(PartitionInfo) as PVOID,
            core::mem::size_of::<PARTITION_INFORMATION_EX>() as ULONG,
        );
        if !(Status >= 0 as NTSTATUS) {
            DPRINT!("IOCTL_DISK_GET_PARTITION_INFO_EX failed with status 0x%08x\n", Status);
            NtClose(FileHandle);
            return (FALSE) as BOOLEAN;
        }
    } else {
        PartitionInfo.PartitionStyle = PARTITION_STYLE_MBR;
        PartitionInfo.__bindgen_anon_1.Mbr.PartitionType = 0;
        PartitionInfo.StartingOffset.QuadPart = 0;
        PartitionInfo.PartitionLength.QuadPart = (DiskGeometry.Cylinders.QuadPart as ULONGLONG)
            .wrapping_mul(DiskGeometry.TracksPerCylinder as ULONGLONG)
            .wrapping_mul(DiskGeometry.SectorsPerTrack as ULONGLONG)
            .wrapping_mul(DiskGeometry.BytesPerSector as ULONGLONG)
            as LONGLONG;
        PartitionInfo.__bindgen_anon_1.Mbr.HiddenSectors = 0;
        PartitionInfo.PartitionNumber = 0;
        PartitionInfo.__bindgen_anon_1.Mbr.BootIndicator = (FALSE as u8);
        PartitionInfo.RewritePartition = (FALSE as u8);
        PartitionInfo.__bindgen_anon_1.Mbr.RecognizedPartition = (FALSE as u8);
    }

    /* If it already has a FAT FS, we'll use that type.
     * If it doesn't, we will determine the FAT type based on size and offset */

    if PartitionInfo.PartitionStyle == PARTITION_STYLE_MBR {
        // Not the C: a volume starting at byte 0 is a superfloppy (no MBR), whose partition type
        // the disk driver makes up (PARTITION_FAT_16 whatever its size), so it says nothing about
        // the file system. The C trusted it and formatted a blank 4 GiB removable disk as FAT16
        // with 524030 clusters (over 8x FAT16's limit), which nothing else could read.
        if PartitionInfo.StartingOffset.QuadPart == 0 {
            // Fall through to the size rule below.
        } else if PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_FAT_12 as u8) {
            FatType = FAT_12;
        } else if PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_FAT_16 as u8)
            || PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_HUGE as u8)
            || PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_XINT13 as u8)
        {
            FatType = FAT_16;
        } else if PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_FAT32 as u8)
            || PartitionInfo.__bindgen_anon_1.Mbr.PartitionType == (PARTITION_FAT32_XINT13 as u8)
        {
            FatType = FAT_32;
        }

        if FatType == FAT_UNKNOWN {
            /* Determine the correct type based upon size and offset (copied from usetup) */
            if PartitionInfo.PartitionLength.QuadPart < (4200 * 1024) {
                /* FAT12 CHS partition (disk is smaller than 4.1MB) */
                FatType = FAT_12;
            } else if PartitionInfo.StartingOffset.QuadPart
                < (1024 * 255 * 63 * 512)
            {
                /* Partition starts below the 8.4GB boundary ==> CHS partition */

                if PartitionInfo.PartitionLength.QuadPart < (32 * 1024 * 1024) {
                    /* FAT16 CHS partition (partition size < 32MB) */
                    FatType = FAT_16;
                } else if PartitionInfo.PartitionLength.QuadPart
                    < (512 * 1024 * 1024)
                {
                    /* FAT16 CHS partition (partition size < 512MB) */
                    FatType = FAT_16;
                } else {
                    /* FAT32 CHS partition (partition size >= 512MB) */
                    FatType = FAT_32;
                }
            } else {
                /* Partition starts above the 8.4GB boundary ==> LBA partition */

                if PartitionInfo.PartitionLength.QuadPart < (512 * 1024 * 1024) {
                    /* FAT16 LBA partition (partition size < 512MB) */
                    FatType = FAT_16;
                } else {
                    /* FAT32 LBA partition (partition size >= 512MB) */
                    FatType = FAT_32;
                }
            }
        }

        DPRINT!("PartitionType 0x%x\n", PartitionInfo.__bindgen_anon_1.Mbr.PartitionType);
        DPRINT!("StartingOffset %I64d\n", PartitionInfo.StartingOffset.QuadPart);
        DPRINT!("PartitionLength %I64d\n", PartitionInfo.PartitionLength.QuadPart);
        DPRINT!("HiddenSectors %lu\n", PartitionInfo.__bindgen_anon_1.Mbr.HiddenSectors);
        DPRINT!("PartitionNumber %d\n", PartitionInfo.PartitionNumber);
        DPRINT!("BootIndicator 0x%x\n", PartitionInfo.__bindgen_anon_1.Mbr.BootIndicator);
        DPRINT!("RewritePartition %d\n", PartitionInfo.RewritePartition);
        DPRINT!("RecognizedPartition %d\n", PartitionInfo.__bindgen_anon_1.Mbr.RecognizedPartition);
    } else if PartitionInfo.PartitionStyle == PARTITION_STYLE_GPT {
        if PartitionInfo.PartitionLength.QuadPart < (4200 * 1024) {
            /* FAT12 CHS partition (disk is smaller than 4.1MB) */
            FatType = FAT_12;
        } else if PartitionInfo.PartitionLength.QuadPart
            < (512 * 1024 * 1024)
        {
            /* FAT16 partition (partition size < 512MB) */
            FatType = FAT_16;
        } else if PartitionInfo.PartitionLength.QuadPart
            <= (32 * 1024 * 1024 * 1024)
        {
            /* FAT32 partition (partition size < 32GB) */
            FatType = FAT_32;
        } else {
            DPRINT1!("The partition ist too large (> 32 GB) for the FAT file system!\n");
            NtClose(FileHandle);
            return (FALSE) as BOOLEAN;
        }

        DPRINT!("StartingOffset %I64d\n", PartitionInfo.StartingOffset.QuadPart);
        DPRINT!("PartitionLength %I64d\n", PartitionInfo.PartitionLength.QuadPart);
        DPRINT!("PartitionNumber %d\n", PartitionInfo.PartitionNumber);
        DPRINT!("RewritePartition %d\n", PartitionInfo.RewritePartition);
    }

    if Callback.is_some() {
        Context.Percent = 0;
        (Callback.unwrap_unchecked())(
            PROGRESS,
            0,
            core::ptr::addr_of_mut!(Context.Percent) as PVOID,
        );
    }

    LockStatus = NtFsControlFile(
        FileHandle,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Iosb),
        FSCTL_LOCK_VOLUME,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
    );
    if !(LockStatus >= 0 as NTSTATUS) {
        DPRINT1!(
            "WARNING: Failed to lock volume for formatting! Format may fail! (Status: 0x%x)\n",
            LockStatus
        );
    }

    if FatType == FAT_12 {
        /* FAT12 */
        Status = Fat12Format(
            FileHandle,
            core::ptr::addr_of_mut!(PartitionInfo),
            core::ptr::addr_of_mut!(DiskGeometry),
            Label,
            QuickFormat,
            ClusterSize,
            core::ptr::addr_of_mut!(Context),
        );
    } else if FatType == FAT_16 {
        /* FAT16 */
        Status = Fat16Format(
            FileHandle,
            core::ptr::addr_of_mut!(PartitionInfo),
            core::ptr::addr_of_mut!(DiskGeometry),
            Label,
            QuickFormat,
            ClusterSize,
            core::ptr::addr_of_mut!(Context),
        );
    } else if FatType == FAT_32 {
        /* FAT32 */
        Status = Fat32Format(
            FileHandle,
            core::ptr::addr_of_mut!(PartitionInfo),
            core::ptr::addr_of_mut!(DiskGeometry),
            Label,
            QuickFormat,
            ClusterSize,
            core::ptr::addr_of_mut!(Context),
        );
    } else {
        Status = STATUS_INVALID_PARAMETER;
    }

    /* Attempt to dismount formatted volume */
    LockStatus = NtFsControlFile(
        FileHandle,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Iosb),
        FSCTL_DISMOUNT_VOLUME,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
    );
    if !(LockStatus >= 0 as NTSTATUS) {
        DPRINT1!("Failed to umount volume (Status: 0x%x)\n", LockStatus);
    }

    LockStatus = NtFsControlFile(
        FileHandle,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Iosb),
        FSCTL_UNLOCK_VOLUME,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
    );
    if !(LockStatus >= 0 as NTSTATUS) {
        DPRINT1!("Failed to unlock volume (Status: 0x%x)\n", LockStatus);
    }

    NtClose(FileHandle);

    DPRINT!("VfatFormat() done. Status 0x%08x\n", Status);
    return (Status >= 0 as NTSTATUS) as BOOLEAN;
}

#[no_mangle]
pub unsafe extern "C" fn UpdateProgress(Context: PFORMAT_CONTEXT, Increment: ULONG) {
    let mut NewPercent: ULONG = 0;
    (*Context).CurrentSectorCount = (((*Context).CurrentSectorCount as ULONGLONG)
        .wrapping_add(Increment as ULONGLONG) as ULONGLONG as ULONGLONG) as u32;
    NewPercent = (((*Context).CurrentSectorCount as ULONGLONG)
        .wrapping_mul(100 as ULONGLONG)
        .wrapping_div((*Context).TotalSectorCount as ULONGLONG)) as ULONG;
    if NewPercent > (*Context).Percent {
        (*Context).Percent = NewPercent;
        if (*Context).Callback.is_some() {
            (*Context).Callback.unwrap_unchecked()(
                PROGRESS,
                0 as ULONG,
                &raw mut (*Context).Percent as PVOID,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn VfatPrintV(mut Format: PCHAR, mut args: *mut ::core::ffi::c_void) {
    let mut TextOut: TEXTOUTPUT = TEXTOUTPUT {
        Lines: 0,
        Output: core::ptr::null_mut::<CHAR>(),
    };
    let mut TextBuf: [CHAR; 512] = [0; 512];

    _vsnprintf(
        &raw mut TextBuf as *mut ::core::ffi::c_char,
        core::mem::size_of::<[CHAR; 512]>() as size_t,
        Format as *const ::core::ffi::c_char,
        args.cast(), // a va_list is a char* on Windows: the caller's pointer passes through
    );

    /* Prepare parameters */
    TextOut.Lines = 1;
    TextOut.Output = &raw mut TextBuf as *mut CHAR as PCHAR;

    DPRINT1!("VfatPrint -- %s", &raw mut TextBuf as *mut CHAR);

    /* Do the callback */
    if ChkdskCallback.is_some() {
        (ChkdskCallback.unwrap_unchecked())(
            OUTPUT,
            0,
            &raw mut TextOut as PVOID,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn VfatPrint_v(Format: PCHAR, ap_list: *mut ::core::ffi::c_void) {
    let mut args: va_list = *(ap_list as *mut va_list);
    let mut args_0: va_list = *(ap_list as *mut va_list);


    VfatPrintV(Format, (args_0).cast());
}

/// How the vendored checker gives up: on an unreadable sector, a volume it cannot make sense
/// of, or no room left for the files it would create. It used to end the process.
#[no_mangle]
pub unsafe extern "C" fn vfat_give_up() -> ! {
    RtlRaiseStatus(STATUS_UNSUCCESSFUL)
}

/// Runs `body`; the status is an error if it gave up or crashed. What the checker had allocated
/// by then stays allocated: fine for a program that checks and ends, a leak in one that stays.
pub unsafe fn run_guarded(
    body: unsafe extern "C" fn(*mut c_void),
    context: *mut c_void,
) -> NTSTATUS {
    match ntdll_sys::seh::try_except_all(|| body(context)) {
        Ok(()) => STATUS_SUCCESS,
        Err(Status) => Status,
    }
}
