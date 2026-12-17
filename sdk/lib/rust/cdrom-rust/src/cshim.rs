#[allow(unused_imports)] use crate::{NT_ASSERT};
use crate::types::*;
use crate::prelude::size_t;
use crate::ddk_shims::{CDROM_DEVICE_EXTENSION_TYPE_INFO, CDROM_REQUEST_CONTEXT_TYPE_INFO, FILE_OBJECT_CONTEXT_TYPE_INFO};
use ntkrnl_sys::ddk::{IoGetCurrentIrpStackLocation, IoGetNextIrpStackLocation};
use ntkrnl_sys::ddk::PCSTR;
use kmdf_sys::*;
use crate::scratch::CompressSrbHistoryData;
use crate::ddk_shims::Int64ShrlMod32;
use crate::ddk_shims::KeQueryTickCount;
use crate::ddk_shims::MmGetMdlVirtualAddress;
use crate::ddk_shims::MmPrepareMdlForReuse;
use crate::ddk_shims::NT_SUCCESS;
use crate::ddk_shims::RtlULongAdd;
use crate::ddk_shims::SET_FLAG;
use crate::ddk_shims::SRB_STATUS;
use crate::ddk_shims::ScratchBuffer_EndUse;
use crate::ddk_shims::TEST_FLAG;
use crate::ddk_shims::WDF_REQUEST_PARAMETERS_INIT;
use crate::ddk_shims::WDF_REQUEST_REUSE_PARAMS_INIT;
use crate::ddk_shims::min;
use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::interlocked::*;
use ntkrnl_sys::rtl::*;
use ntkrnl_sys::ddk::{DISK_GEOMETRY, DISK_GEOMETRY_EX, IoAllocateMdl, IoBuildPartialMdl, IoInvalidateDeviceRelations, KeDelayExecutionThread, KeQueryPerformanceCounter, LARGE_INTEGER, PDISK_GEOMETRY, PDISK_GEOMETRY_EX, PIO_STACK_LOCATION, PIRP, PLONGLONG, PSTORAGE_DEVICE_NUMBER, PSTORAGE_READ_CAPACITY, STORAGE_DEVICE_NUMBER, STORAGE_READ_CAPACITY};
use core::ffi::c_void;


// ---- constants: values from the headers the C compiles against (tools/harvest_consts.py),
// never recalled. Several of these names are ALSO private consts in sibling modules, some
// of which were recalled wrong (see 4c2959ab330); none is shared from there.
const STATUS_DEVICE_BUSY: NTSTATUS = 0x80000011u32 as NTSTATUS; // ntstatus.h:277
const STATUS_VERIFY_REQUIRED: NTSTATUS = 0x80000016u32 as NTSTATUS; // ntstatus.h:282
const STATUS_NO_MEDIA_IN_DEVICE: NTSTATUS = 0xC0000013u32 as NTSTATUS; // ntstatus.h:349
const STATUS_INTEGER_OVERFLOW: NTSTATUS = 0xC0000095u32 as NTSTATUS; // ntstatus.h
const FeatureRandomWritable: FEATURE_NUMBER = 0x0020; // ntddmmc.h
const FeatureIncrementalStreamingWritable: FEATURE_NUMBER = 0x0021; // ntddmmc.h
const FeatureDefectManagement: FEATURE_NUMBER = 0x0024; // ntddmmc.h
const FeatureRestrictedOverwrite: FEATURE_NUMBER = 0x0026; // ntddmmc.h
const FeatureRigidRestrictedOverwrite: FEATURE_NUMBER = 0x002C; // ntddmmc.h
const SL_OVERRIDE_VERIFY_VOLUME: UCHAR = 0x02; // iotypes.h:1823
const DO_VERIFY_VOLUME: ULONG = 0x00000002; // iotypes.h:246
const IRP_PAGING_IO: ULONG = 0x00000002; // iotypes.h:1857
const IRP_SYNCHRONOUS_PAGING_IO: ULONG = 0x00000040; // iotypes.h:1864
const IRP_MJ_SCSI: UCHAR = 0x0f; // iotypes.h:1902
const SENSE_BUFFER_SIZE: usize = core::mem::size_of::<SENSE_DATA>(); // scsi.h:595
const SCSI_REQUEST_BLOCK_SIZE: usize = core::mem::size_of::<SCSI_REQUEST_BLOCK>(); // srb.h
use ntkrnl_sys::ddk::_DEVICE_RELATION_TYPE_BusRelations as BusRelations;

// IOCTL codes, COMPUTED from their CTL_CODE() definitions by `tools/codegen ioctl-consts`
// (ntddcdrm.h, ntdddisk.h, ntddscsi.h, ntddstor.h, mountdev.h). Unresolved, each of
// these was a match PATTERN that binds every value.
const IOCTL_CDROM_GET_DRIVE_GEOMETRY: u32 = 0x0002404c; // CTL_CODE(IOCTL_CDROM_BASE, 0x0013, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_CDROM_GET_DRIVE_GEOMETRY_EX: u32 = 0x00024050; // CTL_CODE(IOCTL_CDROM_BASE, 0x0014, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_CDROM_GET_LAST_SESSION: u32 = 0x00024038; // CTL_CODE(IOCTL_CDROM_BASE, 0x000E, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_CDROM_READ_TOC: u32 = 0x00024000; // CTL_CODE(IOCTL_CDROM_BASE, 0x0000, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_CDROM_READ_TOC_EX: u32 = 0x00024054; // CTL_CODE(IOCTL_CDROM_BASE, 0x0015, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_DISK_GET_DRIVE_GEOMETRY: u32 = 0x00070000; // CTL_CODE(IOCTL_DISK_BASE, 0x0000, METHOD_BUFFERED, FILE_ANY_ACCESS)
const IOCTL_DISK_GET_DRIVE_GEOMETRY_EX: u32 = 0x000700a0; // CTL_CODE(IOCTL_DISK_BASE, 0x0028, METHOD_BUFFERED, FILE_ANY_ACCESS)
const IOCTL_MOUNTDEV_LINK_CREATED: u32 = 0x004dc010; // CTL_CODE(MOUNTDEVCONTROLTYPE, 4, METHOD_BUFFERED, EXPECTED_ACCESS)
const IOCTL_MOUNTDEV_LINK_DELETED: u32 = 0x004dc014; // CTL_CODE(MOUNTDEVCONTROLTYPE, 5, METHOD_BUFFERED, EXPECTED_ACCESS)
const IOCTL_MOUNTDEV_QUERY_STABLE_GUID: u32 = 0x004d0018; // CTL_CODE(MOUNTDEVCONTROLTYPE, 6, METHOD_BUFFERED, FILE_ANY_ACCESS)
const IOCTL_SCSI_GET_CAPABILITIES: u32 = 0x00041010; // CTL_CODE(IOCTL_SCSI_BASE,0x0404,METHOD_BUFFERED,FILE_ANY_ACCESS)
const IOCTL_STORAGE_CHECK_VERIFY: u32 = 0x002d4800; // CTL_CODE(IOCTL_STORAGE_BASE, 0x0200, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_STORAGE_CHECK_VERIFY2: u32 = 0x002d0800; // CTL_CODE(IOCTL_STORAGE_BASE, 0x0200, METHOD_BUFFERED, FILE_ANY_ACCESS)
const IOCTL_STORAGE_FIND_NEW_DEVICES: u32 = 0x002d4818; // CTL_CODE(IOCTL_STORAGE_BASE, 0x0206, METHOD_BUFFERED, FILE_READ_ACCESS)
const IOCTL_STORAGE_GET_DEVICE_NUMBER: u32 = 0x002d1080; // CTL_CODE(IOCTL_STORAGE_BASE, 0x0420, METHOD_BUFFERED, FILE_ANY_ACCESS)
const IOCTL_STORAGE_READ_CAPACITY: u32 = 0x002d5140; // CTL_CODE(IOCTL_STORAGE_BASE, 0x0450, METHOD_BUFFERED, FILE_READ_ACCESS)

/// FIELD_OFFSET!(T, f) / FIELD_OFFSET!(T, f[n]) -- ntdef.h's offsetof, array index included.
macro_rules! FIELD_OFFSET {
    ($t:ty, $f:ident[$n:expr]) => {{
        let u = core::mem::MaybeUninit::<$t>::uninit();
        let b = u.as_ptr();
        (core::ptr::addr_of!((*b).$f[$n]) as usize) - (b as usize)
    }};
    ($t:ty, $f:ident) => { core::mem::offset_of!($t, $f) };
}
/// RTL_FIELD_SIZE!(T, f) = sizeof(((T *)0)->f).
macro_rules! RTL_FIELD_SIZE {
    ($t:ty, $f:ident) => {{
        const fn pointee_size<P>(_: *const P) -> usize { core::mem::size_of::<P>() }
        let u = core::mem::MaybeUninit::<$t>::uninit();
        pointee_size(core::ptr::addr_of!((*u.as_ptr()).$f))
    }};
}
/// RTL_SIZEOF_THROUGH_FIELD!(T, f) = FIELD_OFFSET!(T, f) + RTL_FIELD_SIZE!(T, f).
macro_rules! RTL_SIZEOF_THROUGH_FIELD {
    ($t:ty, $f:ident) => { FIELD_OFFSET!($t, $f) + RTL_FIELD_SIZE!($t, $f) };
}

extern "C" {
    fn DbgPrintEx(ComponentId: ULONG, Level: ULONG, Format: PCSTR, ...) -> ULONG;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut g_cdromMcnSinceRead: LONG = 0 as LONG;

#[no_mangle]
pub static mut g_cdromTrace: LONG = 0 as LONG;

// File-scope prototypes, `extern` globals, and `__asm__`-renamed entry points are not emitted here; the functions and globals they declare are translated separately.
#[no_mangle]
pub unsafe extern "C" fn CdromRustScratchAllocatePartialMdl(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut TransferLength: ULONG = 0;

    Status = RtlULongAdd(
        (*DeviceExtension).DeviceAdditionalData.MaxPageAlignedTransferBytes,
        (PAGE_SIZE) as _,
        core::ptr::addr_of_mut!(TransferLength),
    );
    if !NT_SUCCESS(Status) {
        return STATUS_INTEGER_OVERFLOW;
    }

    (*DeviceExtension).ScratchContext.PartialMdlIsBuilt = FALSE;
    (*DeviceExtension).ScratchContext.PartialMdl = IoAllocateMdl(
        core::ptr::null_mut(),
        TransferLength,
        FALSE,
        FALSE,
        core::ptr::null_mut(),
    );
    if (*DeviceExtension).ScratchContext.PartialMdl.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    return STATUS_SUCCESS;
}
unsafe extern "C" fn CdromGetRequestContext(Request: WDFREQUEST) -> PCDROM_REQUEST_CONTEXT {
    return WdfObjectGetTypedContextWorker(
        Request as WDFOBJECT,
        CDROM_REQUEST_CONTEXT_TYPE_INFO.0.UniqueType,
    ) as PCDROM_REQUEST_CONTEXT;
}
unsafe extern "C" fn CdromGetDeviceExtension(Device: WDFDEVICE) -> PCDROM_DEVICE_EXTENSION {
    return WdfObjectGetTypedContextWorker(
        Device as WDFOBJECT,
        CDROM_DEVICE_EXTENSION_TYPE_INFO.0.UniqueType,
    ) as PCDROM_DEVICE_EXTENSION;
}
unsafe extern "C" fn CdromGetFileObjectContext(
    FileObject: WDFFILEOBJECT,
) -> PFILE_OBJECT_CONTEXT {
    return WdfObjectGetTypedContextWorker(
        FileObject as WDFOBJECT,
        FILE_OBJECT_CONTEXT_TYPE_INFO.0.UniqueType,
    ) as PFILE_OBJECT_CONTEXT;
}
unsafe extern "C" fn CdromGetBlockLength(DeviceExtension: PCDROM_DEVICE_EXTENSION) -> ULONG {
    if (*DeviceExtension).DiskGeometry.BytesPerSector != 0 {
        (*DeviceExtension).DiskGeometry.BytesPerSector
    } else {
        2048
    }
}
unsafe extern "C" fn CdromGetBlockCount(DeviceExtension: PCDROM_DEVICE_EXTENSION) -> ULONGLONG {
    let BlockLength: ULONG = CdromGetBlockLength(DeviceExtension);

    if BlockLength == 0 {
        return 0;
    }

    ((*DeviceExtension).PartitionLength.QuadPart / (BlockLength as LONGLONG)) as ULONGLONG
}
unsafe extern "C" fn CdromStoreTrackAddress(
    TrackData: PTRACK_DATA,
    Lba: ULONGLONG,
    Msf: BOOLEAN,
) {
    core::ptr::write_bytes(
        core::ptr::addr_of_mut!((*TrackData).Address) as *mut UCHAR,
        0,
        core::mem::size_of::<[u8; 4]>(),
    );

    if Msf != 0u8 {
        let Frames: ULONGLONG = Lba.wrapping_add(150 as ULONGLONG);
        (*TrackData).Address[1 as usize] = Frames
            .wrapping_div((60 as ULONGLONG) * (75 as ULONGLONG))
            as UCHAR;
        (*TrackData).Address[2 as usize] = Frames
            .wrapping_div(75 as ULONGLONG)
            .wrapping_rem(60 as ULONGLONG)
            as UCHAR;
        (*TrackData).Address[3 as usize] =
            Frames.wrapping_rem(75 as ULONGLONG) as UCHAR;
    } else {
        (*TrackData).Address[0 as usize] =
            (Lba >> 24) as UCHAR;
        (*TrackData).Address[1 as usize] =
            (Lba >> 16) as UCHAR;
        (*TrackData).Address[2 as usize] =
            (Lba >> 8) as UCHAR;
        (*TrackData).Address[3 as usize] = Lba as UCHAR;
    }
}
unsafe extern "C" fn CdromFillTrackData(
    TrackData: PTRACK_DATA,
    TrackNumber: UCHAR,
    Lba: ULONGLONG,
    Msf: BOOLEAN,
) {
    core::ptr::write_bytes(TrackData as *mut u8, 0, core::mem::size_of::<_TRACK_DATA>());
    (*TrackData).set_Adr(1 as UCHAR);
    (*TrackData).set_Control(4 as UCHAR);
    (*TrackData).TrackNumber = TrackNumber;
    CdromStoreTrackAddress(TrackData, Lba, Msf);
}
unsafe extern "C" fn CdromCompleteToc(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    OutputBufferLength: ULONG,
    Msf: BOOLEAN,
    Information: *mut ULONG_PTR,
) -> NTSTATUS {
    let mut Toc: PCDROM_TOC = core::ptr::null_mut();
    let mut Status: NTSTATUS;
    let mut Bytes: ULONG_PTR = FIELD_OFFSET!(CDROM_TOC, TrackData[2]) as ULONG_PTR;

    Status = WdfRequestRetrieveOutputBuffer(
        Request,
        Bytes as _,
        core::ptr::addr_of_mut!(Toc) as *mut PVOID,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    if (OutputBufferLength as ULONG_PTR) < Bytes {
        return STATUS_BUFFER_TOO_SMALL;
    }

    core::ptr::write_bytes(Toc as *mut u8, 0, Bytes as usize);
    (*Toc).Length[0] = 0;
    (*Toc).Length[1] =
        (Bytes - RTL_FIELD_SIZE!(CDROM_TOC, Length) as ULONG_PTR) as UCHAR;
    (*Toc).FirstTrack = 1;
    (*Toc).LastTrack = 1;
    CdromFillTrackData(
        core::ptr::addr_of_mut!((*Toc).TrackData[0]),
        1,
        0,
        Msf,
    );
    CdromFillTrackData(
        core::ptr::addr_of_mut!((*Toc).TrackData[1]),
        0xAA,
        CdromGetBlockCount(DeviceExtension),
        Msf,
    );

    *Information = Bytes;
    STATUS_SUCCESS
}
unsafe extern "C" fn CdromCompleteLastSession(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    Msf: BOOLEAN,
    Information: *mut ULONG_PTR,
) -> NTSTATUS {
    let mut SessionData: PCDROM_TOC_SESSION_DATA = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    Status = WdfRequestRetrieveOutputBuffer(
        Request,
        core::mem::size_of::<CDROM_TOC_SESSION_DATA>() as size_t,
        &mut SessionData as *mut PCDROM_TOC_SESSION_DATA as *mut PVOID,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    core::ptr::write_bytes(
        SessionData as *mut u8,
        0,
        core::mem::size_of::<CDROM_TOC_SESSION_DATA>(),
    );
    (*SessionData).Length[0 as usize] = 0 as UCHAR;
    (*SessionData).Length[1 as usize] = (core::mem::size_of::<CDROM_TOC_SESSION_DATA>()
        - RTL_FIELD_SIZE!(CDROM_TOC_SESSION_DATA, Length)) as UCHAR;
    (*SessionData).FirstCompleteSession = 1 as UCHAR;
    (*SessionData).LastCompleteSession = 1 as UCHAR;
    CdromFillTrackData(
        core::ptr::addr_of_mut!((*SessionData).TrackData[0 as usize]) as PTRACK_DATA,
        1 as UCHAR,
        0 as ULONGLONG,
        Msf,
    );

    UNREFERENCED_PARAMETER!(DeviceExtension);
    *Information = core::mem::size_of::<CDROM_TOC_SESSION_DATA>() as ULONG_PTR;
    return STATUS_SUCCESS;
}
unsafe extern "C" fn CdromCompleteMinimalTocEx(
    Request: WDFREQUEST,
    Information: *mut ULONG_PTR,
) -> NTSTATUS {
    let mut OutputBuffer: PUCHAR = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    Status = WdfRequestRetrieveOutputBuffer(
        Request,
        MINIMUM_CDROM_READ_TOC_EX_SIZE as usize,
        &mut OutputBuffer as *mut PUCHAR as *mut PVOID,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    *OutputBuffer.add(0 as usize) = 0;
    *OutputBuffer.add(1 as usize) = 0;
    *Information = (MINIMUM_CDROM_READ_TOC_EX_SIZE as _);
    return STATUS_SUCCESS;
}
unsafe extern "C" fn CdromEnsurePartialMdl(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
) -> NTSTATUS {
    let mut TransferLength: ULONG = 0;

    if !(*DeviceExtension).ScratchContext.PartialMdl.is_null() {
        return STATUS_SUCCESS;
    }

    if (*DeviceExtension).DeviceAdditionalData.MaxPageAlignedTransferBytes
        > (MAXULONG - PAGE_SIZE as ULONG)
    {
        return STATUS_INTEGER_OVERFLOW;
    }

    TransferLength =
        (*DeviceExtension).DeviceAdditionalData.MaxPageAlignedTransferBytes + (PAGE_SIZE) as u32;

    (*DeviceExtension).ScratchContext.PartialMdlIsBuilt = FALSE;
    (*DeviceExtension).ScratchContext.PartialMdl = IoAllocateMdl(
        core::ptr::null_mut(),
        TransferLength,
        FALSE,
        FALSE,
        core::ptr::null_mut(),
    );

    DbgPrint(
        b"[SCR-C] ensure partial len=%x mdl=%p\n\0".as_ptr() as PCSTR,
        TransferLength,
        (*DeviceExtension).ScratchContext.PartialMdl,
    );

    return if !(*DeviceExtension).ScratchContext.PartialMdl.is_null() {
        STATUS_SUCCESS
    } else {
        STATUS_INSUFFICIENT_RESOURCES
    };
}
unsafe extern "C" fn CdromScratchBufferBeginUse(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
) -> NTSTATUS {
    let mut Tmp: PVOID;
    let mut Irp: PIRP;
    let mut ReuseParams: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
    let mut Status: NTSTATUS;

    if (*DeviceExtension).ScratchContext.ScratchRequest.is_null() {
        let Allocated: BOOLEAN = crate::scratch::ScratchBuffer_Allocate(DeviceExtension);
        DbgPrint(
            b"[SCR-C] allocate=%x req=%p buf=%p srb=%p\n\0".as_ptr() as PCSTR,
            Allocated as ULONG,
            (*DeviceExtension).ScratchContext.ScratchRequest,
            (*DeviceExtension).ScratchContext.ScratchBuffer,
            (*DeviceExtension).ScratchContext.ScratchSrb,
        );
        if Allocated == 0u8 {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        Status = CdromEnsurePartialMdl(DeviceExtension);
        if !NT_SUCCESS(Status) {
            return Status;
        }
    }

    Tmp = InterlockedCompareExchangePointer(
        (core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchInUse) as PVOID).cast(),
        (-(1 as isize)) as usize as PVOID,
        core::ptr::null_mut(),
    );
    NT_ASSERT!(Tmp == core::ptr::null_mut());
    UNREFERENCED_PARAMETER!(Tmp);

    (*DeviceExtension).ScratchContext.ScratchInUseFileName = concat!(file!(), "\0").as_ptr() as PCSTR; // the C records its own __FILE__; diagnostics only
    (*DeviceExtension).ScratchContext.ScratchInUseLineNumber = line!() as ULONG;

    Irp = WdfRequestWdmGetIrp((*DeviceExtension).ScratchContext.ScratchRequest);

    if !(*DeviceExtension).ScratchContext.ScratchHistory.is_null() {
        let History: PSRB_HISTORY = (*DeviceExtension).ScratchContext.ScratchHistory;
        core::ptr::write_bytes(
            core::ptr::addr_of_mut!((*History).History) as *mut u8,
            0,
            core::mem::size_of::<SRB_HISTORY_ITEM>() * (*History).TotalHistoryCount as usize,
        );
        core::ptr::write_bytes(
            core::ptr::addr_of_mut!((*History).ClassDriverUse) as *mut u8,
            0,
            core::mem::size_of::<[ntkrnl_sys::ddk::ULONG_PTR; 4]>(),
        );
        (*History).UsedHistoryCount = 0;
    }

    if !Irp.is_null() {
        (*Irp).MdlAddress = core::ptr::null_mut();
    }

    WDF_REQUEST_REUSE_PARAMS_INIT(
        &mut ReuseParams,
        WDF_REQUEST_REUSE_NO_FLAGS,
        STATUS_NOT_SUPPORTED,
    );

    Status = WdfRequestReuse(
        (*DeviceExtension).ScratchContext.ScratchRequest,
        &mut ReuseParams,
    );

    if NT_SUCCESS(Status) {
        WdfRequestSetCompletionRoutine(
            (*DeviceExtension).ScratchContext.ScratchRequest,
            None,
            core::ptr::null_mut(),
        );

        Status = WdfIoTargetFormatRequestForInternalIoctlOthers(
            (*DeviceExtension).IoTarget,
            (*DeviceExtension).ScratchContext.ScratchRequest,
            IOCTL_SCSI_EXECUTE_IN,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    if !NT_SUCCESS(Status) {
        DbgPrint(
            b"[SCR-C] reset failed st=%x\n\0".as_ptr() as PCSTR,
            Status,
        );
        InterlockedExchangePointer(
            (core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchInUse) as PVOID).cast(),
            core::ptr::null_mut(),
        );
        return Status;
    }

    if (*DeviceExtension).ScratchContext.ScratchSense.is_null()
        || (*DeviceExtension).ScratchContext.ScratchSrb.is_null()
    {
        InterlockedExchangePointer(
            (core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchInUse) as PVOID).cast(),
            core::ptr::null_mut(),
        );
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = CdromEnsurePartialMdl(DeviceExtension);
    if !NT_SUCCESS(Status) {
        InterlockedExchangePointer(
            (core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchInUse) as PVOID).cast(),
            core::ptr::null_mut(),
        );
        return Status;
    }

    core::ptr::write_bytes(
        (*DeviceExtension).ScratchContext.ScratchSense as *mut u8,
        0,
        core::mem::size_of::<SENSE_DATA>() as usize,
    );
    core::ptr::write_bytes(
        (*DeviceExtension).ScratchContext.ScratchSrb as *mut u8,
        0,
        core::mem::size_of::<SCSI_REQUEST_BLOCK>() as usize,
    );

    {
        let RequestContext: PCDROM_REQUEST_CONTEXT =
            CdromGetRequestContext((*DeviceExtension).ScratchContext.ScratchRequest);
        if !RequestContext.is_null() {
            (*RequestContext).TimeSentDownFirstTime.QuadPart = 0;
            (*RequestContext).TimeSentDownLasttTime.QuadPart = 0;
        }
    }

    return STATUS_SUCCESS;
}
unsafe extern "C" fn CdromValidateReadWrite(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    RequestParameters: PWDF_REQUEST_PARAMETERS,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let CdData: PCDROM_DATA = core::ptr::addr_of_mut!((*DeviceExtension).DeviceAdditionalData);
    let mut IsValid: BOOLEAN = TRUE;
    let StartingOffset: LONGLONG;
    let TransferByteCount: size_t;
    let mut Schema: FEATURE_NUMBER;

    if (*RequestParameters).Type == WdfRequestTypeRead {
        StartingOffset = (*RequestParameters).Parameters.Read.as_ref().DeviceOffset;
        TransferByteCount = (*RequestParameters).Parameters.Read.as_ref().Length as size_t;
    } else {
        StartingOffset = (*RequestParameters).Parameters.Write.as_ref().DeviceOffset;
        TransferByteCount = (*RequestParameters).Parameters.Write.as_ref().Length as size_t;
    }

    if (*DeviceExtension).DiskGeometry.BytesPerSector == 0 {
        (*DeviceExtension).DiskGeometry.BytesPerSector = 2048;
    }

    if (*DeviceExtension).SectorShift == 0 {
        (*DeviceExtension).SectorShift = 11;
    }

    if (*DeviceExtension).PartitionLength.QuadPart == 0 {
        (*DeviceExtension).PartitionLength.QuadPart = (0x7fffffff) as LONGLONG;
    }

    if ((StartingOffset as ULONGLONG)
        & ((*DeviceExtension).DiskGeometry.BytesPerSector.wrapping_sub(1) as ULONGLONG))
        != 0
        || ((TransferByteCount as ULONGLONG)
            & ((*DeviceExtension).DiskGeometry.BytesPerSector.wrapping_sub(1) as ULONGLONG))
            != 0
    {
        Status = STATUS_INVALID_DEVICE_REQUEST;
    }

    if NT_SUCCESS(Status) {
        Schema = (*CdData).Mmc.ValidationSchema;

        if (*RequestParameters).Type == WdfRequestTypeRead {
            if (*CdData).Mmc.WriteAllowed == 0 {
                Schema = FeatureRandomWritable;
            } else if (Schema as ::core::ffi::c_uint) != (FeatureIncrementalStreamingWritable as ::core::ffi::c_uint) {
                Schema = FeatureRandomWritable;
            }
        }

        if (*RequestParameters).Type == WdfRequestTypeWrite && (*CdData).Mmc.WriteAllowed == 0 {
            IsValid = FALSE;
        }

        if IsValid != 0 {
            let sch = Schema as ::core::ffi::c_uint;

            // case COMMENT_TOKEN_ECHO____ / COMMENT_TOKEN_ECHO____
            if sch == (FeatureDefectManagement as ::core::ffi::c_uint)
                || sch == (FeatureRandomWritable as ::core::ffi::c_uint)
            {
                if (*CdData).Mmc.IsWriter == 0 {
                    if StartingOffset < 0
                        || StartingOffset >= (*DeviceExtension).PartitionLength.QuadPart
                        || (TransferByteCount as ULONGLONG)
                            > (((*DeviceExtension).PartitionLength.QuadPart - StartingOffset) as ULONGLONG)
                    {
                        IsValid = FALSE;
                    }
                }
            }

            // case COMMENT_TOKEN_ECHO____: break;

            // case COMMENT_TOKEN_ECHO____: (falls through to COMMENT_TOKEN_ECHO____)
            if sch == (FeatureRigidRestrictedOverwrite as ::core::ffi::c_uint) {
                if ((TransferByteCount >> (*DeviceExtension).SectorShift)
                    % ((*CdData).Mmc.Blocking as size_t))
                    != (0 as size_t)
                {
                    IsValid = FALSE;
                }
            }

            // case COMMENT_TOKEN_ECHO____:
            if sch == (FeatureRigidRestrictedOverwrite as ::core::ffi::c_uint)
                || sch == (FeatureRestrictedOverwrite as ::core::ffi::c_uint)
            {
                if (Int64ShrlMod32(StartingOffset, ((*DeviceExtension).SectorShift) as _)
                    % (*CdData).Mmc.Blocking as LONGLONG)
                    != (0 as _)
                {
                    IsValid = FALSE;
                }
            }

            // default:
            let handled = sch == (FeatureDefectManagement as ::core::ffi::c_uint)
                || sch == (FeatureRandomWritable as ::core::ffi::c_uint)
                || sch == (FeatureIncrementalStreamingWritable as ::core::ffi::c_uint)
                || sch == (FeatureRigidRestrictedOverwrite as ::core::ffi::c_uint)
                || sch == (FeatureRestrictedOverwrite as ::core::ffi::c_uint);
            if !handled {
                IsValid = FALSE;
            }
        }

        if IsValid == 0 {
            Status = STATUS_INVALID_DEVICE_REQUEST;
        }
    }

    UNREFERENCED_PARAMETER!(Request);

    Status
}
unsafe extern "C" fn CdromScratchBufferSetupReadWriteSrb(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    OriginalRequest: WDFREQUEST,
    StartingOffset: LARGE_INTEGER,
    RequiredLength: ULONG,
    DataBuffer: PUCHAR,
    IsReadRequest: BOOLEAN,
    UsePartialMdl: BOOLEAN,
) {
    let Srb: PSCSI_REQUEST_BLOCK = (*DeviceExtension).ScratchContext.ScratchSrb;
    let Cdb: PCDB = core::ptr::addr_of_mut!((*Srb).Cdb) as PCDB;
    let mut LogicalBlockAddr: LARGE_INTEGER = core::mem::zeroed();
    let mut NumTransferBlocks: ULONG;
    let OriginalIrp: PIRP = WdfRequestWdmGetIrp(OriginalRequest);
    let Irp: PIRP = WdfRequestWdmGetIrp((*DeviceExtension).ScratchContext.ScratchRequest);
    let mut IrpStack: PIO_STACK_LOCATION;
    let RequestContext: PCDROM_REQUEST_CONTEXT =
        CdromGetRequestContext((*DeviceExtension).ScratchContext.ScratchRequest);

    if !RequestContext.is_null() {
        (*RequestContext).OriginalRequest = OriginalRequest;
    }

    LogicalBlockAddr.QuadPart =
        ((StartingOffset.QuadPart as ULONGLONG) >> (*DeviceExtension).SectorShift) as LONGLONG;
    NumTransferBlocks = RequiredLength >> (*DeviceExtension).SectorShift;

    IrpStack = IoGetNextIrpStackLocation(Irp);
    (*IrpStack).MajorFunction = IRP_MJ_SCSI;
    (*IrpStack).Parameters.DeviceIoControl.IoControlCode = if IsReadRequest != 0 {
        IOCTL_SCSI_EXECUTE_IN
    } else {
        IOCTL_SCSI_EXECUTE_OUT
    };
    (*IrpStack).Parameters.Scsi.Srb = (Srb as *mut _SCSI_REQUEST_BLOCK).cast();

    (*Srb).Length = (SCSI_REQUEST_BLOCK_SIZE) as u16;
    (*Srb).Function = (SRB_FUNCTION_EXECUTE_SCSI as u8);
    (*Srb).QueueAction = (SRB_SIMPLE_TAG_REQUEST as u8);
    (*Srb).SrbStatus = 0;
    (*Srb).ScsiStatus = 0;
    (*Srb).NextSrb = core::ptr::null_mut();
    (*Srb).SenseInfoBufferLength = (SENSE_BUFFER_SIZE) as u8;
    (*Srb).SenseInfoBuffer = (*DeviceExtension).ScratchContext.ScratchSense as PVOID;
    (*Srb).DataBuffer = DataBuffer as PVOID;
    (*Srb).DataTransferLength = RequiredLength;
    *(*Srb).__bindgen_anon_1.QueueSortKey.as_mut() = LogicalBlockAddr.__bindgen_anon_1.LowPart;
    if LogicalBlockAddr.QuadPart > 0xFFFFFFFF {
        *(*Srb).__bindgen_anon_1.QueueSortKey.as_mut() = 0xFFFFFFFF;
    }
    (*Srb).OriginalRequest = Irp as PVOID;
    (*Srb).TimeOutValue = (*DeviceExtension).TimeOutValue;

    // Bindgen represents CDB10 with a zero-sized marker at the union base.
    // Clear the wire command and report the same length to the port driver.
    const CDB10_LEN: usize = core::mem::size_of::<_CDB__CDB10>();
    const _: () = assert!(CDB10_LEN == 10);
    RtlZeroMemory(Cdb.cast(), CDB10_LEN);
    (*Cdb).CDB10.as_mut().LogicalBlockByte0 =
        (*(core::ptr::addr_of_mut!(LogicalBlockAddr.__bindgen_anon_1.LowPart) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte3;
    (*Cdb).CDB10.as_mut().LogicalBlockByte1 =
        (*(core::ptr::addr_of_mut!(LogicalBlockAddr.__bindgen_anon_1.LowPart) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte2;
    (*Cdb).CDB10.as_mut().LogicalBlockByte2 =
        (*(core::ptr::addr_of_mut!(LogicalBlockAddr.__bindgen_anon_1.LowPart) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte1;
    (*Cdb).CDB10.as_mut().LogicalBlockByte3 =
        (*(core::ptr::addr_of_mut!(LogicalBlockAddr.__bindgen_anon_1.LowPart) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte0;
    (*Cdb).CDB10.as_mut().TransferBlocksMsb =
        (*(core::ptr::addr_of_mut!(NumTransferBlocks) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte1;
    (*Cdb).CDB10.as_mut().TransferBlocksLsb =
        (*(core::ptr::addr_of_mut!(NumTransferBlocks) as PFOUR_BYTE)).__bindgen_anon_1.as_ref().Byte0;
    (*Cdb).CDB10.as_mut().OperationCode = if IsReadRequest != 0 {
        (SCSIOP_READ as u8)
    } else {
        (SCSIOP_WRITE as u8)
    };
    (*Srb).CdbLength = CDB10_LEN as UCHAR;

    (*Srb).SrbFlags = (*DeviceExtension).SrbFlags;
    if ((TEST_FLAG((*OriginalIrp).Flags, IRP_PAGING_IO)) != 0)
        || ((TEST_FLAG((*OriginalIrp).Flags, IRP_SYNCHRONOUS_PAGING_IO)) != 0)
    {
        SET_FLAG(&mut (*Srb).SrbFlags, SRB_CLASS_FLAGS_PAGING);
    }
    SET_FLAG(
        &mut (*Srb).SrbFlags,
        if IsReadRequest != 0 {
            SRB_FLAGS_DATA_IN
        } else {
            SRB_FLAGS_DATA_OUT
        },
    );
    SET_FLAG(&mut (*Srb).SrbFlags, SRB_FLAGS_ADAPTER_CACHE_ENABLE);

    if UsePartialMdl == 0 {
        (*Irp).MdlAddress = (*OriginalIrp).MdlAddress;
    } else {
        if (*DeviceExtension).ScratchContext.PartialMdlIsBuilt != 0 {
            MmPrepareMdlForReuse((*DeviceExtension).ScratchContext.PartialMdl);
        }
        IoBuildPartialMdl(
            (*OriginalIrp).MdlAddress,
            (*DeviceExtension).ScratchContext.PartialMdl,
            (*Srb).DataBuffer,
            (*Srb).DataTransferLength,
        );
        (*DeviceExtension).ScratchContext.PartialMdlIsBuilt = TRUE;
        (*Irp).MdlAddress = (*DeviceExtension).ScratchContext.PartialMdl;
    }

    (*Srb).SrbExtension = OriginalIrp as PVOID;
}
unsafe extern "C" fn CdromScratchBufferSendSrbSynchronously(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    SrbHistoryItem: *mut PSRB_HISTORY_ITEM,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let Srb: PSCSI_REQUEST_BLOCK = (*DeviceExtension).ScratchContext.ScratchSrb;
    let History: PSRB_HISTORY = (*DeviceExtension).ScratchContext.ScratchHistory;
    let mut Item: PSRB_HISTORY_ITEM = core::ptr::null_mut();
    let mut SenseSize: ULONG;

    *(*Srb).__bindgen_anon_1.InternalStatus.as_mut() = 0;
    (*Srb).SrbStatus = 0;

    if !SrbHistoryItem.is_null() {
        if (*History).UsedHistoryCount == (*History).TotalHistoryCount {
            CompressSrbHistoryData(History);
        }

        if (*History).UsedHistoryCount < (*History).TotalHistoryCount {
            (*History).UsedHistoryCount += 1;
            Item = (&raw mut (*History).History as *mut _SRB_HISTORY_ITEM)
                .offset(((*History).UsedHistoryCount - 1) as isize)
                as PSRB_HISTORY_ITEM;
            *SrbHistoryItem = Item;
            RtlZeroMemory(
                Item as *mut core::ffi::c_void,
                core::mem::size_of::<_SRB_HISTORY_ITEM>(),
            );
            KeQueryTickCount(&raw mut (*Item).TickCountSent as *mut LARGE_INTEGER);
        }
    }

    {
        static mut s_totalSendTicks: ULONGLONG = 0;
        static mut s_sendCount: ULONG = 0;
        let mut _t0: LARGE_INTEGER = core::mem::zeroed();
        let mut _t1: LARGE_INTEGER = core::mem::zeroed();
        let mut _freq: LARGE_INTEGER = core::mem::zeroed();
        _t0 = KeQueryPerformanceCounter(&raw mut _freq);
        Status = RequestSend(
            DeviceExtension,
            (*DeviceExtension).ScratchContext.ScratchRequest,
            (*DeviceExtension).IoTarget,
            WDF_REQUEST_SEND_OPTION_SYNCHRONOUS,
            core::ptr::null_mut(),
        );
        _t1 = KeQueryPerformanceCounter(core::ptr::null_mut());
        s_totalSendTicks = s_totalSendTicks
            .wrapping_add((_t1.QuadPart - _t0.QuadPart) as ULONGLONG);
        s_sendCount = s_sendCount.wrapping_add(1);
        if (s_sendCount & 0x7F) == 0 {
            let _avgUs: ULONGLONG = s_totalSendTicks
                .wrapping_mul(1000000)
                .wrapping_div((_freq.QuadPart as ULONGLONG).wrapping_mul(s_sendCount as ULONGLONG));
            CdromDbgPrint3(
                b"[SENDPERF] count=%x avg_us=%x freq=%I64x\n\0".as_ptr() as *const core::ffi::c_char,
                s_sendCount as ULONG_PTR,
                _avgUs as ULONG_PTR,
                _freq.QuadPart as ULONG_PTR,
            );
        }
    }

    if !Item.is_null() {
        KeQueryTickCount(&raw mut (*Item).TickCountCompleted as *mut LARGE_INTEGER);
        (*Item).SrbStatus = (*Srb).SrbStatus;

        if (*Srb).SenseInfoBufferLength as usize
            >= RTL_SIZEOF_THROUGH_FIELD!(SENSE_DATA, AdditionalSenseLength) as usize
        {
            let Sense: PSENSE_DATA = (*Srb).SenseInfoBuffer as PSENSE_DATA;
            SenseSize = (RTL_SIZEOF_THROUGH_FIELD!(SENSE_DATA, AdditionalSenseLength)
                as usize
                + (*Sense).AdditionalSenseLength as usize) as ULONG;
            SenseSize = min(
                (SenseSize as usize) as _,
                (core::mem::size_of::<SENSE_DATA>()) as _,
            ) as ULONG;
        } else {
            SenseSize = (*Srb).SenseInfoBufferLength as ULONG;
        }

        RtlZeroMemory(
            &raw mut (*Item).NormalizedSenseData as *mut core::ffi::c_void,
            core::mem::size_of::<SENSE_DATA>(),
        );
        RtlCopyMemory(
            &raw mut (*Item).NormalizedSenseData as *mut core::ffi::c_void,
            (*Srb).SenseInfoBuffer as *const core::ffi::c_void,
            SenseSize as usize,
        );
    }

    Status
}
unsafe extern "C" fn CdromScratchBufferPerformReadWriteSynchronously(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    FirstTry: BOOLEAN,
) -> NTSTATUS {
    let ReadWriteContext: PCDROM_SCRATCH_READ_WRITE_CONTEXT =
        core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchReadWriteContext);
    let RequestContext: PCDROM_REQUEST_CONTEXT =
        CdromGetRequestContext((*DeviceExtension).ScratchContext.ScratchRequest);
    let mut OriginalRequest: WDFREQUEST;
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut TransferSize: ULONG;
    let mut UsePartialMdl: BOOLEAN;
    let mut ShouldRetry: BOOLEAN;
    let mut RetryIn100nsUnits: LONGLONG;
    let mut Delay: LARGE_INTEGER = core::mem::zeroed();
    let mut FirstTry = FirstTry;

    if RequestContext.is_null() || (*RequestContext).OriginalRequest.is_null() {
        return STATUS_INVALID_DEVICE_REQUEST;
    }

    OriginalRequest = (*RequestContext).OriginalRequest;
    TransferSize = min(
        (*ReadWriteContext).EntireXferLen.wrapping_sub((*ReadWriteContext).TransferedBytes),
        (*ReadWriteContext).MaxLength);

    if FirstTry != 0 {
        (*DeviceExtension).ScratchContext.NumRetries = 0;
    }

    while (*ReadWriteContext).PacketsCount > 0 {
        TransferSize = min(
            (*ReadWriteContext).EntireXferLen.wrapping_sub((*ReadWriteContext).TransferedBytes),
            (*ReadWriteContext).MaxLength);

        crate::scratch::ScratchBuffer_ResetItems(DeviceExtension, FALSE);

        UsePartialMdl = ((*ReadWriteContext).PacketsCount > 1
            || (*ReadWriteContext).TransferedBytes > 0) as BOOLEAN;

        CdromScratchBufferSetupReadWriteSrb(
            DeviceExtension,
            OriginalRequest,
            (*ReadWriteContext).StartingOffset,
            TransferSize,
            (*ReadWriteContext).DataBuffer,
            (*ReadWriteContext).IsRead,
            UsePartialMdl);

        WdfRequestSetCompletionRoutine(
            (*DeviceExtension).ScratchContext.ScratchRequest,
            None,
            core::ptr::null_mut());

        Status = CdromScratchBufferSendSrbSynchronously(
            DeviceExtension,
            if FirstTry != 0 {
                core::ptr::addr_of_mut!((*ReadWriteContext).SrbHistoryItem)
            } else {
                core::ptr::null_mut()
            });
        FirstTry = FALSE;

        if ((*(*DeviceExtension).ScratchContext.ScratchSrb).SrbStatus == (SRB_STATUS_ABORTED as u8))
            && (*(*(*DeviceExtension).ScratchContext.ScratchSrb).__bindgen_anon_1.InternalStatus.as_ref() == STATUS_CANCELLED as ULONG)
        {
            Status = STATUS_CANCELLED;
            break;
        }

        if NT_SUCCESS(Status)
            && SRB_STATUS((*(*DeviceExtension).ScratchContext.ScratchSrb).SrbStatus) == SRB_STATUS_SUCCESS
        {
            (*ReadWriteContext).DataBuffer = (*ReadWriteContext).DataBuffer.offset(
                (*(*DeviceExtension).ScratchContext.ScratchSrb).DataTransferLength as isize);
            (*ReadWriteContext).StartingOffset.QuadPart +=
                (*(*DeviceExtension).ScratchContext.ScratchSrb).DataTransferLength as LONGLONG;
            (*ReadWriteContext).TransferedBytes = (*ReadWriteContext).TransferedBytes
                .wrapping_add((*(*DeviceExtension).ScratchContext.ScratchSrb).DataTransferLength);
            (*ReadWriteContext).PacketsCount = (*ReadWriteContext).PacketsCount.wrapping_sub(1);
            (*DeviceExtension).ScratchContext.NumRetries = 0;
            continue;
        }

        RetryIn100nsUnits = 0;
        ShouldRetry = RequestSenseInfoInterpretForScratchBuffer(
            DeviceExtension,
            (*DeviceExtension).ScratchContext.NumRetries,
            core::ptr::addr_of_mut!(Status),
            core::ptr::addr_of_mut!(RetryIn100nsUnits));

        CdromDbgPrint5(
            b"[RHRW] nonsucc srbst=%x dtl=%x retry=%x st=%x nr=%x\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            (*(*DeviceExtension).ScratchContext.ScratchSrb).SrbStatus as ULONG_PTR,
            (*(*DeviceExtension).ScratchContext.ScratchSrb).DataTransferLength as ULONG_PTR,
            ShouldRetry as ULONG_PTR,
            Status as ULONG_PTR,
            (*DeviceExtension).ScratchContext.NumRetries as ULONG_PTR);

        if ShouldRetry == 0 {
            break;
        }

        (*DeviceExtension).ScratchContext.NumRetries =
            (*DeviceExtension).ScratchContext.NumRetries.wrapping_add(1);
        if RetryIn100nsUnits != 0 {
            Delay.QuadPart = -RetryIn100nsUnits;
            KeDelayExecutionThread(
                (0i32) as i8,
                FALSE,
                core::ptr::addr_of_mut!(Delay));
        }
    }

    ScratchBuffer_EndUse(DeviceExtension);
    RequestCompletion(
        DeviceExtension,
        OriginalRequest,
        Status,
        ((*ReadWriteContext).TransferedBytes as ULONG_PTR) as _);

    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn CdromRustScratchCompleteOrContinueReadWrite(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    OriginalRequest: WDFREQUEST,
    mut Status: NTSTATUS,
    MayContinue: BOOLEAN,
) {
    let ReadWriteContext: PCDROM_SCRATCH_READ_WRITE_CONTEXT =
        core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchReadWriteContext);

    if MayContinue != 0 && (*ReadWriteContext).PacketsCount > 0 {
        Status = crate::scratch::ScratchBuffer_PerformNextReadWrite(DeviceExtension, (TRUE as BOOLEAN) as _);
        if NT_SUCCESS(Status) {
            return;
        }
    }

    ScratchBuffer_EndUse(DeviceExtension);
    RequestCompletion(
        DeviceExtension,
        OriginalRequest,
        Status,
        ((*ReadWriteContext).TransferedBytes as ULONG_PTR) as _,
    );
}
unsafe extern "C" fn CdromHandleReadWrite(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    RequestParameters: PWDF_REQUEST_PARAMETERS,
) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let CdData: PCDROM_DATA = core::ptr::addr_of_mut!((*DeviceExtension).DeviceAdditionalData);
    let mut TransferByteCount: size_t = 0;
    let mut Irp: PIRP = core::ptr::null_mut();
    let mut CurrentStack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut DataBuffer: PUCHAR = core::ptr::null_mut();
    let mut EntireXferLen: ULONG = 0;
    let mut MaxLength: ULONG = 0;
    let mut PacketsCount: ULONG = 0;
    let mut ReadWriteContext: PCDROM_SCRATCH_READ_WRITE_CONTEXT = core::ptr::null_mut();
    let mut RequestContext: PCDROM_REQUEST_CONTEXT = core::ptr::null_mut();
    let mut OriginalRequestContext: PCDROM_REQUEST_CONTEXT = core::ptr::null_mut();

    Irp = WdfRequestWdmGetIrp(Request);
    CurrentStack = IoGetCurrentIrpStackLocation(Irp);
    DataBuffer = MmGetMdlVirtualAddress((*Irp).MdlAddress) as PUCHAR;

    if (*RequestParameters).Type as ::core::ffi::c_uint
        == WdfRequestTypeRead as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        TransferByteCount = (*RequestParameters).Parameters.Read.as_ref().Length;
    } else {
        TransferByteCount = (*RequestParameters).Parameters.Write.as_ref().Length;
    }

    if TransferByteCount == 0 {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_SUCCESS, 0);
        return STATUS_SUCCESS;
    }

    (*CurrentStack).Parameters.Read.ByteOffset.QuadPart +=
        (*DeviceExtension).StartingOffset.QuadPart;

    if (*RequestParameters).Type as ::core::ffi::c_uint
        == WdfRequestTypeRead as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*RequestParameters).Parameters.Read.as_mut().DeviceOffset =
            (*CurrentStack).Parameters.Read.ByteOffset.QuadPart;
    } else {
        (*RequestParameters).Parameters.Write.as_mut().DeviceOffset =
            (*CurrentStack).Parameters.Write.ByteOffset.QuadPart;
    }

    EntireXferLen = (*CurrentStack).Parameters.Read.Length;
    if ((DataBuffer as ULONG_PTR) & (PAGE_SIZE - 1)) == 0 {
        MaxLength = (*CdData).MaxPageAlignedTransferBytes;
    } else {
        MaxLength = (*CdData).MaxUnalignedTransferBytes;
    }

    if MaxLength == 0 {
        MaxLength = EntireXferLen;
    }

    PacketsCount = EntireXferLen / MaxLength;
    if (EntireXferLen % MaxLength) != 0 {
        PacketsCount += 1;
    }

    OriginalRequestContext = CdromGetRequestContext(Request);
    if OriginalRequestContext.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = CdromScratchBufferBeginUse(DeviceExtension);
    if !NT_SUCCESS(Status) {
        CdromRequestCompletion(DeviceExtension, Request, Status, 0);
        return Status;
    }

    ReadWriteContext = core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchReadWriteContext);
    RequestContext = CdromGetRequestContext((*DeviceExtension).ScratchContext.ScratchRequest);
    if RequestContext.is_null() {
        InterlockedExchangePointer(
            core::ptr::addr_of_mut!((*DeviceExtension).ScratchContext.ScratchInUse) as PVOID
                as *mut *mut core::ffi::c_void,
            core::ptr::null_mut(),
        );
        CdromRequestCompletion(DeviceExtension, Request, STATUS_INVALID_DEVICE_REQUEST, 0);
        return STATUS_INVALID_DEVICE_REQUEST;
    }

    (*ReadWriteContext).PacketsCount = PacketsCount;
    (*ReadWriteContext).EntireXferLen = EntireXferLen;
    (*ReadWriteContext).MaxLength = MaxLength;
    (*ReadWriteContext).StartingOffset = (*CurrentStack).Parameters.Read.ByteOffset;
    (*ReadWriteContext).DataBuffer = DataBuffer;
    (*ReadWriteContext).TransferedBytes = 0;
    (*ReadWriteContext).IsRead = ((*RequestParameters).Type as ::core::ffi::c_uint
        == WdfRequestTypeRead as ::core::ffi::c_int as ::core::ffi::c_uint) as BOOLEAN;

    (*RequestContext).OriginalRequest = Request;
    (*RequestContext).DeviceExtension = DeviceExtension;

    (*OriginalRequestContext).ReadWriteIsCompleted = FALSE;
    (*OriginalRequestContext).ReadWriteRetryInitialized = FALSE;
    (*OriginalRequestContext).DeviceExtension = DeviceExtension;

    return CdromScratchBufferPerformReadWriteSynchronously(DeviceExtension, TRUE);
}
#[no_mangle]
pub unsafe extern "C" fn CdromMcnPollMark() {
    core::ptr::write_volatile(
        core::ptr::addr_of_mut!(g_cdromMcnSinceRead),
        core::ptr::read_volatile(core::ptr::addr_of!(g_cdromMcnSinceRead)) + 1,
    );
}
#[no_mangle]
pub unsafe extern "C" fn CdromGapLog() {
    static mut s_last: LARGE_INTEGER = unsafe { core::mem::zeroed() };
    static mut s_seq: ULONG = 0 as ULONG;
    let mut now: LARGE_INTEGER = unsafe { core::mem::zeroed() };
    let mut freq: LARGE_INTEGER = unsafe { core::mem::zeroed() };
    let mcn: LONG = core::ptr::read_volatile(core::ptr::addr_of!(g_cdromMcnSinceRead));
    core::ptr::write_volatile(
        core::ptr::addr_of_mut!(g_cdromMcnSinceRead),
        0 as LONG,
    );
    now = KeQueryPerformanceCounter(core::ptr::addr_of_mut!(freq));
    s_seq = s_seq.wrapping_add(1);
    if s_last.QuadPart != (0 as LONGLONG) {
        let gap_us: ULONGLONG = ((now.QuadPart.wrapping_sub(s_last.QuadPart)) as ULONGLONG)
            .wrapping_mul(1000000 as ULONGLONG)
            .wrapping_div(freq.QuadPart as ULONGLONG);
        if gap_us > (1000000 as ULONGLONG) {
            DbgPrint(
                b"[GAP] read#%lu gap=%lu us mcnPolls=%ld\n\0" as *const u8 as PCSTR,
                s_seq,
                gap_us as ULONG,
                mcn,
            );
        }
    }
    s_last = now;
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrintForce2(Format: *const core::ffi::c_char, Arg1: ULONG_PTR, Arg2: ULONG_PTR) -> ULONG {
    return DbgPrint(Format, Arg1, Arg2);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint0(Format: *const ::core::ffi::c_char) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(b"%s\0" as *const u8 as PCSTR, Format);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint1(Format: *const core::ffi::c_char, Arg1: ULONG_PTR) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(Format as PCSTR, Arg1);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint2(Format: *const ::core::ffi::c_char, Arg1: ULONG_PTR, Arg2: ULONG_PTR) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(Format as PCSTR, Arg1, Arg2);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint3(Format: *const core::ffi::c_char, Arg1: ULONG_PTR, Arg2: ULONG_PTR, Arg3: ULONG_PTR) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(Format as PCSTR, Arg1, Arg2, Arg3);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint4(
    Format: *const ::core::ffi::c_char,
    Arg1: ULONG_PTR,
    Arg2: ULONG_PTR,
    Arg3: ULONG_PTR,
    Arg4: ULONG_PTR,
) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(Format as PCSTR, Arg1, Arg2, Arg3, Arg4);
}

#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrint5(
    Format: *const ::core::ffi::c_char,
    Arg1: ULONG_PTR,
    Arg2: ULONG_PTR,
    Arg3: ULONG_PTR,
    Arg4: ULONG_PTR,
    Arg5: ULONG_PTR,
) -> ULONG {
    if g_cdromTrace == 0 {
        return 0 as ULONG;
    }
    return DbgPrint(Format as PCSTR, Arg1, Arg2, Arg3, Arg4, Arg5);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrintReadWriteValidate(
    Format: *const core::ffi::c_char,
    Type: ULONG_PTR,
    StartingOffset: ULONGLONG,
    TransferByteCount: ULONG_PTR,
    BytesPerSector: ULONG_PTR,
    PartitionLength: ULONGLONG,
    ValidationSchema: ULONG_PTR,
    IsValid: ULONG_PTR,
    Status: ULONG_PTR,
) -> ULONG {
    if g_cdromTrace == 0 {
        return 0;
    }
    return DbgPrint(
        Format as PCSTR,
        Type,
        StartingOffset,
        TransferByteCount,
        BytesPerSector,
        PartitionLength,
        ValidationSchema,
        IsValid,
        Status,
    );
}
#[no_mangle]
pub unsafe extern "C" fn CdromDbgPrintExHistory(
    ComponentId: ULONG,
    Level: ULONG,
    Format: *const ::core::ffi::c_char,
    SrbStatus: ULONG_PTR,
    Sense: ULONG_PTR,
    Asc: ULONG_PTR,
    Ascq: ULONG_PTR,
    Index1Signed: ULONG_PTR,
    Index1Hex: ULONG_PTR,
    Index2Signed: ULONG_PTR,
    Index2Hex: ULONG_PTR,
) -> ULONG {
    return DbgPrintEx(
        ComponentId,
        Level,
        Format,
        SrbStatus,
        Sense,
        Asc,
        Ascq,
        Index1Signed,
        Index1Hex,
        Index2Signed,
        Index2Hex,
    );
}

#[no_mangle]
pub unsafe extern "C" fn CdromWdfDeviceSetAlignmentRequirement(
    Device: WDFDEVICE,
    AlignmentRequirement: ULONG,
) {
    WdfDeviceSetAlignmentRequirement(Device, AlignmentRequirement);
}
#[no_mangle]
pub unsafe extern "C" fn CdromTryHandleStorageControl(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    RequestParameters: PWDF_REQUEST_PARAMETERS,
) -> BOOLEAN {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut Information: ULONG_PTR = 0;
    let IoControlCode: ULONG = (*RequestParameters).Parameters.DeviceIoControl.as_ref().IoControlCode;
    let mut ZpoddInfo: PZERO_POWER_ODD_INFO;
    let mut InZeroPowerState: BOOLEAN;

    ZpoddInfo = (*DeviceExtension).ZeroPowerODDInfo;
    InZeroPowerState = (!ZpoddInfo.is_null()
        && (*ZpoddInfo).InZeroPowerState != FALSE) as BOOLEAN;

    match IoControlCode {
        IOCTL_STORAGE_CHECK_VERIFY | IOCTL_STORAGE_CHECK_VERIFY2 => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                > 0
                && ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                    < core::mem::size_of::<ULONG>()
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = core::mem::size_of::<ULONG>() as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_DISK_GET_DRIVE_GEOMETRY_EX | IOCTL_CDROM_GET_DRIVE_GEOMETRY_EX => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < FIELD_OFFSET!(DISK_GEOMETRY_EX, Data) as usize
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = FIELD_OFFSET!(DISK_GEOMETRY_EX, Data) as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_DISK_GET_DRIVE_GEOMETRY | IOCTL_CDROM_GET_DRIVE_GEOMETRY => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<DISK_GEOMETRY>()
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = core::mem::size_of::<DISK_GEOMETRY>() as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_STORAGE_READ_CAPACITY => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<STORAGE_READ_CAPACITY>()
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = core::mem::size_of::<STORAGE_READ_CAPACITY>() as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_CDROM_READ_TOC_EX => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().InputBufferLength as usize)
                < core::mem::size_of::<CDROM_READ_TOC_EX>()
            {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < (MINIMUM_CDROM_READ_TOC_EX_SIZE as _)
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = (MINIMUM_CDROM_READ_TOC_EX_SIZE) as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_CDROM_READ_TOC => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<CDROM_TOC>()
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = core::mem::size_of::<CDROM_TOC>() as ULONG_PTR;
            } else {
                Status = if InZeroPowerState != 0 {
                    STATUS_NO_MEDIA_IN_DEVICE
                } else {
                    STATUS_SUCCESS
                };
            }
        }

        IOCTL_CDROM_GET_LAST_SESSION => {
            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<CDROM_TOC_SESSION_DATA>()
            {
                Status = STATUS_BUFFER_TOO_SMALL;
                Information = core::mem::size_of::<CDROM_TOC_SESSION_DATA>() as ULONG_PTR;
            }
        }

        IOCTL_STORAGE_FIND_NEW_DEVICES => {
            IoInvalidateDeviceRelations((*DeviceExtension).LowerPdo, BusRelations);
            Status = STATUS_SUCCESS;
        }

        IOCTL_STORAGE_GET_DEVICE_NUMBER => {
            let mut DeviceNumber: PSTORAGE_DEVICE_NUMBER = core::ptr::null_mut();

            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<STORAGE_DEVICE_NUMBER>()
            {
                CdromRequestCompletion(
                    DeviceExtension,
                    Request,
                    STATUS_BUFFER_TOO_SMALL,
                    core::mem::size_of::<STORAGE_DEVICE_NUMBER>() as ULONG_PTR,
                );
                return TRUE;
            }

            Status = WdfRequestRetrieveOutputBuffer(
                Request,
                core::mem::size_of::<STORAGE_DEVICE_NUMBER>() as size_t,
                core::ptr::addr_of_mut!(DeviceNumber) as *mut PVOID,
                core::ptr::null_mut(),
            );
            if NT_SUCCESS(Status) {
                (*DeviceNumber).DeviceType = (*(*DeviceExtension).DeviceObject).DeviceType;
                (*DeviceNumber).DeviceNumber = (*DeviceExtension).DeviceNumber;
                (*DeviceNumber).PartitionNumber = (-(1 as i32)) as ULONG;
                Information = core::mem::size_of::<STORAGE_DEVICE_NUMBER>() as ULONG_PTR;
            }

            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_SCSI_GET_CAPABILITIES => {
            let mut Capabilities: PIO_SCSI_CAPABILITIES = core::ptr::null_mut();

            if ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as usize)
                < core::mem::size_of::<IO_SCSI_CAPABILITIES>()
            {
                CdromRequestCompletion(
                    DeviceExtension,
                    Request,
                    STATUS_BUFFER_TOO_SMALL,
                    core::mem::size_of::<IO_SCSI_CAPABILITIES>() as ULONG_PTR,
                );
                return TRUE;
            }

            Status = WdfRequestRetrieveOutputBuffer(
                Request,
                core::mem::size_of::<IO_SCSI_CAPABILITIES>() as size_t,
                core::ptr::addr_of_mut!(Capabilities) as *mut PVOID,
                core::ptr::null_mut(),
            );
            if NT_SUCCESS(Status) {
                RtlZeroMemory((Capabilities).cast(), core::mem::size_of::<IO_SCSI_CAPABILITIES>());
                (*Capabilities).Length = core::mem::size_of::<IO_SCSI_CAPABILITIES>() as ULONG;
                if !(*DeviceExtension).AdapterDescriptor.is_null() {
                    (*Capabilities).MaximumTransferLength =
                        (*(*DeviceExtension).AdapterDescriptor).MaximumTransferLength;
                    (*Capabilities).MaximumPhysicalPages =
                        (*(*DeviceExtension).AdapterDescriptor).MaximumPhysicalPages;
                    (*Capabilities).AlignmentMask =
                        (*(*DeviceExtension).AdapterDescriptor).AlignmentMask;
                    (*Capabilities).AdapterUsesPio =
                        (*(*DeviceExtension).AdapterDescriptor).AdapterUsesPio;
                }
                Information = core::mem::size_of::<IO_SCSI_CAPABILITIES>() as ULONG_PTR;
            }

            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_MOUNTDEV_QUERY_STABLE_GUID => {
            CdromRequestCompletion(DeviceExtension, Request, STATUS_NOT_SUPPORTED, 0);
            return TRUE;
        }

        IOCTL_MOUNTDEV_LINK_CREATED | IOCTL_MOUNTDEV_LINK_DELETED => {
            CdromRequestCompletion(DeviceExtension, Request, STATUS_SUCCESS, 0);
            return TRUE;
        }

        _ => return FALSE,
    }

    if NT_SUCCESS(Status) {
        Status = WdfDeviceEnqueueRequest((*DeviceExtension).Device, Request);
    }

    if !NT_SUCCESS(Status) {
        CdromRequestCompletion(DeviceExtension, Request, Status, Information);
    }

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn CdromTryHandleSerializedStorageControl(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    RequestParameters: PWDF_REQUEST_PARAMETERS,
) -> BOOLEAN {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut Information: ULONG_PTR = 0;
    let IoControlCode: ULONG = (*RequestParameters).Parameters.DeviceIoControl.as_ref().IoControlCode;
    let mut OutputBuffer: PULONG = core::ptr::null_mut();
    let mut GenericOutputBuffer: PVOID = core::ptr::null_mut();

    match IoControlCode {
        IOCTL_CDROM_READ_TOC => {
            Status = CdromCompleteToc(
                DeviceExtension,
                Request,
                (*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as ULONG,
                TRUE,
                &mut Information,
            );
            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_CDROM_GET_LAST_SESSION => {
            Status = CdromCompleteLastSession(
                DeviceExtension,
                Request,
                TRUE,
                &mut Information,
            );
            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_CDROM_READ_TOC_EX => {
            let mut InputBuffer: PCDROM_READ_TOC_EX = core::ptr::null_mut();

            Status = WdfRequestRetrieveInputBuffer(
                Request,
                core::mem::size_of::<CDROM_READ_TOC_EX>() as size_t,
                &mut InputBuffer as *mut PCDROM_READ_TOC_EX as *mut PVOID,
                core::ptr::null_mut::<size_t>(),
            );
            if NT_SUCCESS(Status) {
                if (*InputBuffer).Format() == (CDROM_READ_TOC_EX_FORMAT_TOC as u8) {
                    Status = CdromCompleteToc(
                        DeviceExtension,
                        Request,
                        (*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength as ULONG,
                        ((*InputBuffer).Msf() != 0) as BOOLEAN,
                        &mut Information,
                    );
                } else if (*InputBuffer).Format() == (CDROM_READ_TOC_EX_FORMAT_SESSION as u8) {
                    Status = CdromCompleteLastSession(
                        DeviceExtension,
                        Request,
                        ((*InputBuffer).Msf() != 0) as BOOLEAN,
                        &mut Information,
                    );
                } else {
                    Status = CdromCompleteMinimalTocEx(Request, &mut Information);
                }
            }

            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_DISK_GET_DRIVE_GEOMETRY | IOCTL_CDROM_GET_DRIVE_GEOMETRY => {
            Status = WdfRequestRetrieveOutputBuffer(
                Request,
                core::mem::size_of::<DISK_GEOMETRY>() as size_t,
                &mut GenericOutputBuffer,
                core::ptr::null_mut::<size_t>(),
            );
            if NT_SUCCESS(Status) {
                *(GenericOutputBuffer as PDISK_GEOMETRY) = (*DeviceExtension).DiskGeometry;
                Information = core::mem::size_of::<DISK_GEOMETRY>() as ULONG_PTR;
            }
            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_DISK_GET_DRIVE_GEOMETRY_EX | IOCTL_CDROM_GET_DRIVE_GEOMETRY_EX => {
            Status = WdfRequestRetrieveOutputBuffer(
                Request,
                FIELD_OFFSET!(DISK_GEOMETRY_EX, Data) as size_t,
                &mut GenericOutputBuffer,
                core::ptr::null_mut::<size_t>(),
            );
            if NT_SUCCESS(Status) {
                let GeometryEx: PDISK_GEOMETRY_EX = GenericOutputBuffer as PDISK_GEOMETRY_EX;
                (*GeometryEx).Geometry = (*DeviceExtension).DiskGeometry;
                (*GeometryEx).DiskSize = (*DeviceExtension).PartitionLength;
                Information = FIELD_OFFSET!(DISK_GEOMETRY_EX, Data) as ULONG_PTR;
            }
            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_STORAGE_READ_CAPACITY => {
            Status = WdfRequestRetrieveOutputBuffer(
                Request,
                core::mem::size_of::<STORAGE_READ_CAPACITY>() as size_t,
                &mut GenericOutputBuffer,
                core::ptr::null_mut::<size_t>(),
            );
            if NT_SUCCESS(Status) {
                let ReadCapacity: PSTORAGE_READ_CAPACITY =
                    GenericOutputBuffer as PSTORAGE_READ_CAPACITY;
                core::ptr::write_bytes(
                    ReadCapacity as *mut u8,
                    0,
                    core::mem::size_of::<STORAGE_READ_CAPACITY>(),
                );
                (*ReadCapacity).Version = core::mem::size_of::<STORAGE_READ_CAPACITY>() as ULONG;
                (*ReadCapacity).Size = core::mem::size_of::<STORAGE_READ_CAPACITY>() as ULONG;
                (*ReadCapacity).BlockLength = CdromGetBlockLength(DeviceExtension);
                (*ReadCapacity).NumberOfBlocks.QuadPart =
                    CdromGetBlockCount(DeviceExtension) as LONGLONG;
                (*ReadCapacity).DiskLength = (*DeviceExtension).PartitionLength;
                Information = core::mem::size_of::<STORAGE_READ_CAPACITY>() as ULONG_PTR;
            }
            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        IOCTL_STORAGE_CHECK_VERIFY | IOCTL_STORAGE_CHECK_VERIFY2 => {
            if (IoControlCode == IOCTL_STORAGE_CHECK_VERIFY)
                && ((*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength
                    != 0)
            {
                Status = WdfRequestRetrieveOutputBuffer(
                    Request,
                    (*RequestParameters).Parameters.DeviceIoControl.as_ref().OutputBufferLength,
                    &mut OutputBuffer as *mut PULONG as *mut PVOID,
                    core::ptr::null_mut::<size_t>(),
                );

                if NT_SUCCESS(Status) && !OutputBuffer.is_null() {
                    *OutputBuffer = (*DeviceExtension).MediaChangeCount;
                    Information = core::mem::size_of::<ULONG>() as ULONG_PTR;
                }
            }

            CdromRequestCompletion(DeviceExtension, Request, Status, Information);
            return TRUE;
        }

        _ => {
            return FALSE;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn CdromRequestCompletion(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    Status: NTSTATUS,
    Information: ULONG_PTR,
) {
    RequestCompletion(DeviceExtension, Request, Status, (Information) as _);
}
#[no_mangle]
pub unsafe extern "C" fn CdromPrepareRequestContext(Request: WDFREQUEST, DeviceExtension: PCDROM_DEVICE_EXTENSION) {
    let mut TickCount: LARGE_INTEGER = core::mem::zeroed();
    let RequestContext: PCDROM_REQUEST_CONTEXT = CdromGetRequestContext(Request);

    if RequestContext.is_null() {
        return;
    }

    (*RequestContext).DeviceExtension = DeviceExtension;
    KeQueryTickCount(core::ptr::addr_of_mut!(TickCount) as *mut LARGE_INTEGER);
    (*RequestContext).TimeReceived = TickCount;
}
#[no_mangle]
pub unsafe extern "C" fn CdromGetReadWriteVerifyState(
    DeviceExtension: PCDROM_DEVICE_EXTENSION,
    Request: WDFREQUEST,
    DeviceFlags: PULONG,
    MinorFunction: PUCHAR,
    IrpFlags: PUCHAR,
) {
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);
    let IrpStack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);

    *DeviceFlags = (*(*DeviceExtension).DeviceObject).Flags as ULONG;
    *MinorFunction = (*IrpStack).MinorFunction;
    *IrpFlags = (*IrpStack).Flags;
}
#[no_mangle]
pub unsafe extern "C" fn CdromMarkVolumeVerifyChecked(Request: WDFREQUEST) {
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);
    let IrpStack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);

    (*IrpStack).MinorFunction = CDROM_VOLUME_VERIFY_CHECKED as UCHAR;
}
#[no_mangle]
pub unsafe extern "C" fn CdromGetReadWriteFields(
    Request: WDFREQUEST,
    RequestType: PULONG,
    DeviceOffset: PLONGLONG,
    TransferLength: PULONG_PTR,
) {
    let mut RequestParameters: WDF_REQUEST_PARAMETERS = core::mem::zeroed();

    WDF_REQUEST_PARAMETERS_INIT(&raw mut RequestParameters);
    WdfRequestGetParameters(Request, &raw mut RequestParameters);

    *RequestType = RequestParameters.Type as ::core::ffi::c_ulong;
    if RequestParameters.Type as ::core::ffi::c_uint
        == WdfRequestTypeRead as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *DeviceOffset = RequestParameters.Parameters.Read.as_ref().DeviceOffset as ::core::ffi::c_longlong;
        *TransferLength = RequestParameters.Parameters.Read.as_ref().Length as ::core::ffi::c_ulonglong as ULONG_PTR;
    } else {
        *DeviceOffset = RequestParameters.Parameters.Write.as_ref().DeviceOffset as ::core::ffi::c_longlong;
        *TransferLength = RequestParameters.Parameters.Write.as_ref().Length as ::core::ffi::c_ulonglong as ULONG_PTR;
    }
}
#[no_mangle]
pub unsafe extern "C" fn CdromInvokeSyncCallback(
    RequestContext: PCDROM_REQUEST_CONTEXT,
    Device: WDFDEVICE,
    Request: WDFREQUEST,
) -> NTSTATUS {
    if (*RequestContext).SyncCallback.is_none() {
        return STATUS_INVALID_DEVICE_REQUEST;
    }

    // Checked non-null just above, as the C does; no panic path in a kernel driver.
    return (*RequestContext).SyncCallback.unwrap_unchecked()(Device, Request);
}
#[no_mangle]
pub unsafe extern "C" fn CdromDeviceEvtFileClose(FileObject: WDFFILEOBJECT) {
    let mut Status: NTSTATUS = 0;
    let mut Device: WDFDEVICE = core::ptr::null_mut();
    let mut DeviceExtension: PCDROM_DEVICE_EXTENSION = core::ptr::null_mut();
    let mut FileObjectContext: PFILE_OBJECT_CONTEXT = core::ptr::null_mut();
    let mut CdData: PCDROM_DATA = core::ptr::null_mut();

    if FileObject.is_null() {
        return;
    }

    Device = WdfFileObjectGetDevice(FileObject);
    DeviceExtension = CdromGetDeviceExtension(Device);
    FileObjectContext = CdromGetFileObjectContext(FileObject);
    if DeviceExtension.is_null() || FileObjectContext.is_null() {
        return;
    }
    CdData = core::ptr::addr_of_mut!((*DeviceExtension).DeviceAdditionalData) as PCDROM_DATA;

    Status = DeviceCleanupProtectedLocks(DeviceExtension, FileObjectContext);
    if !NT_SUCCESS(Status) {
        DbgPrint(
            b"Failed to cleanup protected locks for WDFDEVICE %p, 0x%08lx\n\0".as_ptr() as PCSTR,
            Device,
            Status,
        );
    }

    Status = DeviceCleanupDisableMcn(DeviceExtension, FileObjectContext);
    if !NT_SUCCESS(Status) {
        DbgPrint(
            b"Failed to disable MCN for WDFDEVICE %p, 0x%08lx\n\0".as_ptr() as PCSTR,
            Device,
            Status,
        );
    }

    if (*CdData).ExclusiveOwner == FileObject {
        Status = DeviceUnlockExclusive(DeviceExtension, FileObject, FALSE);
        if !NT_SUCCESS(Status) {
            DbgPrint(
                b"Failed to release exclusive lock for WDFDEVICE %p, 0x%08lx\n\0".as_ptr() as PCSTR,
                Device,
                Status,
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn CdromSequentialQueueEvtIoReadWrite(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    Length: size_t,
) {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let Device: WDFDEVICE = WdfIoQueueGetDevice(Queue);
    let DeviceExtension: PCDROM_DEVICE_EXTENSION = CdromGetDeviceExtension(Device);
    let mut RequestParameters: WDF_REQUEST_PARAMETERS = core::mem::zeroed();
    let mut Irp: PIRP;
    CdromGapLog();
    Irp = WdfRequestWdmGetIrp(Request);
    let CurrentIrpStack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let mut CdData: PCDROM_DATA;

    if DeviceExtension.is_null() {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_INVALID_DEVICE_REQUEST, 0);
        return;
    }

    CdData = &raw mut (*DeviceExtension).DeviceAdditionalData as PCDROM_DATA;

    WDF_REQUEST_PARAMETERS_INIT(&raw mut RequestParameters);
    WdfRequestGetParameters(Request, &raw mut RequestParameters);

    if ((*(*DeviceExtension).DeviceObject).Flags & DO_VERIFY_VOLUME) != 0
        && (RequestParameters.MinorFunction as ::core::ffi::c_int != (CDROM_VOLUME_VERIFY_CHECKED as i32))
        && ((*CurrentIrpStack).Flags & SL_OVERRIDE_VERIFY_VOLUME) == 0
    {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_VERIFY_REQUIRED, 0);
        return;
    }

    (*CurrentIrpStack).MinorFunction = CDROM_VOLUME_VERIFY_CHECKED as UCHAR;

    if (*DeviceExtension).DeviceAdditionalData.PlayActive != 0 {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_DEVICE_BUSY, 0);
        return;
    }

    if !(*CdData).ExclusiveOwner.is_null()
        && (*CdData).ExclusiveOwner != WdfRequestGetFileObject(Request)
    {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_ACCESS_DENIED, 0);
        return;
    }

    if Length == 0 {
        CdromRequestCompletion(DeviceExtension, Request, STATUS_SUCCESS, Length as ULONG_PTR);
        return;
    }

    if (*DeviceExtension).DeviceAdditionalData.Mmc.WriteAllowed == 0
        && RequestParameters.Type as ::core::ffi::c_uint
            == WdfRequestTypeWrite as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*DeviceExtension).DeviceAdditionalData.Mmc.UpdateState = CdromMmcUpdateRequired as LONG;
    }

    if DeviceIsMmcUpdateRequired((*DeviceExtension).Device) != 0 {
        (*DeviceExtension).ReadWriteWorkItemContext.OriginalRequest = Request;
        WdfWorkItemEnqueue((*DeviceExtension).ReadWriteWorkItem);
    } else {
        static mut s_totalRwTicks: ULONGLONG = 0;
        static mut s_rwCount: ULONG = 0;
        let mut _r0: LARGE_INTEGER = core::mem::zeroed();
        let mut _r1: LARGE_INTEGER = core::mem::zeroed();
        let mut _rfreq: LARGE_INTEGER = core::mem::zeroed();
        _r0 = KeQueryPerformanceCounter(&raw mut _rfreq);
        Status = CdromValidateReadWrite(DeviceExtension, Request, &raw mut RequestParameters);
        if NT_SUCCESS(Status) {
            Status = CdromHandleReadWrite(DeviceExtension, Request, &raw mut RequestParameters);
        }
        _r1 = KeQueryPerformanceCounter(core::ptr::null_mut());
        s_totalRwTicks = s_totalRwTicks.wrapping_add(
            _r1.QuadPart.wrapping_sub(_r0.QuadPart) as ULONGLONG,
        );
        s_rwCount = s_rwCount.wrapping_add(1);
        if (s_rwCount & 0x7F) == 0 {
            let _avgUs: ULONGLONG = s_totalRwTicks
                .wrapping_mul(1000000)
                .wrapping_div((_rfreq.QuadPart as ULONGLONG).wrapping_mul(s_rwCount as ULONGLONG));
            CdromDbgPrint2(
                b"[RWPERF] count=%x avg_us=%x\n\0".as_ptr() as *const ::core::ffi::c_char,
                s_rwCount as ULONG_PTR,
                _avgUs as ULONG_PTR,
            );
        }
    }

    if !NT_SUCCESS(Status) {
        CdromRequestCompletion(DeviceExtension, Request, Status, 0);
    }
}
