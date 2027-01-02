use crate::glue::*;
use crate::main::{
    IOCTL_AFD_RECV, IOCTL_AFD_RECV_DATAGRAM, IOCTL_AFD_SEND, IOCTL_AFD_SEND_DATAGRAM,
    IOCTL_AFD_SUPER_ACCEPT,
};
use crate::types::*;
use core::mem::ManuallyDrop;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{
    _KWAIT_REASON_Executive, _LOCK_OPERATION_IoModifyAccess as IoModifyAccess,
    _LOCK_OPERATION_IoReadAccess as IoReadAccess, IoAcquireCancelSpinLock, IoAllocateMdl,
    IoFreeMdl, IoIs32bitProcess, IoReleaseCancelSpinLock, KeReleaseMutex, MmUnlockPages,
    ObReferenceObjectByHandle, KPROCESSOR_MODE, KWAIT_REASON, PDEVICE_OBJECT, PDRIVER_CANCEL,
    PIO_STACK_LOCATION, PIRP, PLARGE_INTEGER,
};
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::ex::*;
use ntkrnl_sys::inline::tier1::{
    IoGetCurrentIrpStackLocation, IoMarkIrpPending, IoSetCancelRoutine,
};
use ntkrnl_sys::mm::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::rtl::*;

extern "system" {
    fn KeWaitForMutexObject( Mutex: PVOID, WaitReason: KWAIT_REASON, WaitMode: KPROCESSOR_MODE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER, ) -> NTSTATUS;
    fn AfdCancelHandler(DeviceObject: PDEVICE_OBJECT, Irp: PIRP);
}

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct AFD_LOCK_ENTRY {
    pub ListEntry: _LIST_ENTRY,
    pub Irp: PIRP,
    pub FileObject: *mut _FILE_OBJECT,
    pub Mdl: *mut _MDL,
    pub Buffer: PVOID,
    pub Length: ULONG,
    pub Offset: LARGE_INTEGER,
}

pub type PAFD_LOCK_ENTRY = *mut AFD_LOCK_ENTRY;
#[no_mangle]
pub unsafe extern "C" fn GetLockedData(Irp: PIRP, IrpSp: PIO_STACK_LOCATION) -> PVOID {
    let _ = IrpSp;
    (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0]
}

/// The most buffers taken from a 32-bit program in one request.
const MAX_BUFFERS32: ULONG = 1024;

/// An entry of a 32-bit program's list of buffers.
#[repr(C)]
#[derive(Clone, Copy)]
struct AFD_WSABUF32 {
    len: UINT,
    buf: u32,
}

/// A request in the form AFD works with. All but the last begin with the list of buffers.
#[repr(C)]
union AFD_WIDE_REQUEST {
    Transfer: ManuallyDrop<AFD_RECV_INFO>, // AFD_SEND_INFO has the same fields
    RecvFrom: ManuallyDrop<AFD_RECV_INFO_UDP>,
    SendTo: ManuallyDrop<AFD_SEND_INFO_UDP>,
    Accept: ManuallyDrop<AFD_SUPER_ACCEPT_INFO>,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(offset_of!(AFD_RECV_INFO, BufferArray) == 0);
    assert!(offset_of!(AFD_RECV_INFO_UDP, BufferArray) == 0);
    assert!(offset_of!(AFD_SEND_INFO_UDP, BufferArray) == 0);
    assert!(size_of::<AFD_WIDE_REQUEST>() % align_of::<AFD_WSABUF>() == 0);
};

/// Reads the request of a 32-bit program, all of whose fields are 32 bits wide or padded to that:
/// the request without its buffers, the address of their list and how many there are.
/// None for one that is too short, or that names more buffers than we take.
fn ReadRequest32(Request: &[u8], Code: ULONG) -> Option<(AFD_WIDE_REQUEST, u32, ULONG)> {
    let (Words, _) = Request.as_chunks::<4>();
    let Word = |i: usize| Words.get(i).map(|w| u32::from_le_bytes(*w));
    let Pointer = |i: usize| Word(i).map(|w| w as usize as PVOID);
    let List = (Word(0)?, Word(1)?);
    let (Request, (Array, Count)) = match Code {
        IOCTL_AFD_RECV | IOCTL_AFD_SEND => {
            let Transfer = AFD_RECV_INFO {
                BufferArray: core::ptr::null_mut(),
                BufferCount: List.1,
                AfdFlags: Word(2)?,
                TdiFlags: Word(3)?,
            };
            (AFD_WIDE_REQUEST { Transfer: ManuallyDrop::new(Transfer) }, List)
        }
        IOCTL_AFD_RECV_DATAGRAM => {
            let RecvFrom = AFD_RECV_INFO_UDP {
                BufferArray: core::ptr::null_mut(),
                BufferCount: List.1,
                AfdFlags: Word(2)?,
                TdiFlags: Word(3)?,
                Address: Pointer(4)?,
                AddressLength: Pointer(5)? as PINT,
            };
            (AFD_WIDE_REQUEST { RecvFrom: ManuallyDrop::new(RecvFrom) }, List)
        }
        IOCTL_AFD_SEND_DATAGRAM => {
            let SendTo = AFD_SEND_INFO_UDP {
                BufferArray: core::ptr::null_mut(),
                BufferCount: List.1,
                AfdFlags: Word(2)?,
                // Words 3 to 7. AFD builds the transport's request itself and doesn't read this one.
                TdiRequest: TDI_REQUEST_SEND_DATAGRAM {
                    Request: TDI_REQUEST {
                        Handle: _TDI_REQUEST__bindgen_ty_1 {
                            AddressHandle: __BindgenUnionField::new(),
                            ConnectionContext: __BindgenUnionField::new(),
                            ControlChannel: __BindgenUnionField::new(),
                            bindgen_union_field: __BindgenOpaqueArray8([0; 8]),
                        },
                        RequestNotifyObject: core::ptr::null_mut(),
                        RequestContext: core::ptr::null_mut(),
                        TdiStatus: 0,
                    },
                    SendDatagramInformation: core::ptr::null_mut(),
                },
                TdiConnection: TDI_CONNECTION_INFORMATION {
                    UserDataLength: Word(8)? as LONG,
                    UserData: Pointer(9)?,
                    OptionsLength: Word(10)? as LONG,
                    Options: Pointer(11)?,
                    RemoteAddressLength: Word(12)? as LONG,
                    RemoteAddress: Pointer(13).filter(|p| !p.is_null())?,
                },
            };
            (AFD_WIDE_REQUEST { SendTo: ManuallyDrop::new(SendTo) }, List)
        }
        _ => {
            let [SanActive, FixAddressAlignment, ..] = *Words.first()?;
            let Accept = AFD_SUPER_ACCEPT_INFO {
                SanActive,
                FixAddressAlignment,
                // A handle keeps its sign.
                AcceptHandle: Word(1)? as i32 as isize as HANDLE,
                ReceiveDataLength: Word(2)?,
                LocalAddressLength: Word(3)?,
                RemoteAddressLength: Word(4)?,
            };
            (AFD_WIDE_REQUEST { Accept: ManuallyDrop::new(Accept) }, (0, 0))
        }
    };
    (Count <= MAX_BUFFERS32).then_some((Request, Array, Count))
}

/// The requests AFD reads in a 32-bit program's own layout, besides IOCTL_AFD_SELECT (select.rs).
/// These can wait. wow64 converts the others, which are answered at once.
fn CanWait(Code: ULONG) -> bool {
    matches!(
        Code,
        IOCTL_AFD_RECV
            | IOCTL_AFD_SEND
            | IOCTL_AFD_RECV_DATAGRAM
            | IOCTL_AFD_SEND_DATAGRAM
            | IOCTL_AFD_SUPER_ACCEPT
    )
}

#[no_mangle]
pub unsafe extern "C" fn LockRequest(
    Irp: PIRP,
    IrpSp: PIO_STACK_LOCATION,
    Output: BOOLEAN,
    LockMode: *mut KPROCESSOR_MODE,
) -> PVOID {
    let LockFailed: BOOLEAN;

    (*Irp).MdlAddress = core::ptr::null_mut();
    // What the caller ends the IRP with if it gets no request back.
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NO_MEMORY;

    match (*IrpSp).MajorFunction as u8 {
        IRP_MJ_DEVICE_CONTROL | IRP_MJ_INTERNAL_DEVICE_CONTROL => {
            (*Irp).MdlAddress = IoAllocateMdl(
                (*IrpSp).Parameters.DeviceIoControl.Type3InputBuffer,
                (*IrpSp).Parameters.DeviceIoControl.InputBufferLength,
                0u8,
                0u8,
                core::ptr::null_mut(),
            );
            if !(*Irp).MdlAddress.is_null() {
                // C: _SEH2_TRY { MmProbeAndLockPages } _SEH2_EXCEPT { LockFailed = TRUE; }
                LockFailed = (ntkrnl_sys::probe::MmTryProbeAndLockPages(
                    (*Irp).MdlAddress,
                    (*Irp).RequestorMode,
                    IoModifyAccess as _,
                ) < 0) as BOOLEAN;

                if LockFailed != 0 {
                    IoFreeMdl((*Irp).MdlAddress);
                    (*Irp).MdlAddress = core::ptr::null_mut();
                    return core::ptr::null_mut();
                }

                (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1] =
                    MmGetSystemAddressForMdlSafe((*Irp).MdlAddress, NormalPagePriority);
                if (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1].is_null() {
                    MmUnlockPages((*Irp).MdlAddress);
                    IoFreeMdl((*Irp).MdlAddress);
                    (*Irp).MdlAddress = core::ptr::null_mut();
                    return core::ptr::null_mut();
                }

                (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0] = ExAllocatePoolWithTag(
                    NonPagedPool,
                    MmGetMdlByteCount(&*(*Irp).MdlAddress) as usize,
                    TAG_AFD_DATA_BUFFER,
                );

                if (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0].is_null() {
                    MmUnlockPages((*Irp).MdlAddress);
                    IoFreeMdl((*Irp).MdlAddress);
                    (*Irp).MdlAddress = core::ptr::null_mut();
                    return core::ptr::null_mut();
                }

                RtlCopyMemory(
                    (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0],
                    (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1],
                    MmGetMdlByteCount(&*(*Irp).MdlAddress) as usize,
                );

                if Output == 0 {
                    (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1] = core::ptr::null_mut();
                }

                let Code = (*IrpSp).Parameters.DeviceIoControl.IoControlCode;
                if CanWait(Code) && IoIs32bitProcess(Irp) != 0 {
                    // UnlockRequest copies an answer back with the size of the program's request, and
                    // this block has another one: only for requests without an answer.
                    ntkrnl_sys::ASSERT!(Output == 0);
                    // The request goes into a block of its own, with its list of buffers behind
                    // it: nothing of it is left in the program while it waits.
                    let Copied = (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0];
                    let Length = MmGetMdlByteCount(&*(*Irp).MdlAddress) as usize;
                    let Some((Request, Array, Count)) =
                        ReadRequest32(core::slice::from_raw_parts(Copied as *const u8, Length), Code)
                    else {
                        UnlockRequest(Irp, IrpSp);
                        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
                        return core::ptr::null_mut();
                    };
                    let Wide = ExAllocatePoolWithTag(
                        NonPagedPool,
                        (core::mem::size_of::<AFD_WIDE_REQUEST>()
                            + Count as usize * core::mem::size_of::<AFD_WSABUF>()) as _,
                        TAG_AFD_DATA_BUFFER,
                    ) as *mut AFD_WIDE_REQUEST;
                    if Wide.is_null() {
                        UnlockRequest(Irp, IrpSp);
                        return core::ptr::null_mut();
                    }
                    Wide.write(Request);
                    ExFreePoolWithTag(Copied, TAG_AFD_DATA_BUFFER);
                    (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0] = Wide as PVOID;
                    if Code != IOCTL_AFD_SUPER_ACCEPT {
                        let Buffers = Wide.add(1) as PAFD_WSABUF;
                        (Wide as *mut PAFD_WSABUF).write(Buffers);
                        for i in 0..Count as usize {
                            let From = (Array as usize as *const AFD_WSABUF32).wrapping_add(i);
                            let Ok(Buffer) = ntkrnl_sys::probe::probe_read_user(From, (*Irp).RequestorMode) else {
                                UnlockRequest(Irp, IrpSp);
                                (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_ACCESS_VIOLATION;
                                return core::ptr::null_mut();
                            };
                            Buffers.add(i).write(AFD_WSABUF { len: Buffer.len, buf: Buffer.buf as usize as PCHAR });
                        }
                    }
                }

                if !LockMode.is_null() {
                    *LockMode = 1i8;
                }
            } else {
                return core::ptr::null_mut();
            }
        }

        IRP_MJ_READ | IRP_MJ_WRITE => {
            (*Irp).MdlAddress = IoAllocateMdl(
                (*Irp).UserBuffer,
                if (*IrpSp).MajorFunction as u8 == IRP_MJ_READ {
                    (*IrpSp).Parameters.Read.Length
                } else {
                    (*IrpSp).Parameters.Write.Length
                },
                0u8,
                0u8,
                core::ptr::null_mut(),
            );
            if !(*Irp).MdlAddress.is_null() {
                // C: _SEH2_TRY { MmProbeAndLockPages } _SEH2_EXCEPT { LockFailed = TRUE; }
                LockFailed = (ntkrnl_sys::probe::MmTryProbeAndLockPages(
                    (*Irp).MdlAddress,
                    (*Irp).RequestorMode,
                    IoModifyAccess as _,
                ) < 0) as BOOLEAN;

                if LockFailed != 0 {
                    IoFreeMdl((*Irp).MdlAddress);
                    (*Irp).MdlAddress = core::ptr::null_mut();
                    return core::ptr::null_mut();
                }

                let AfdInfo = ExAllocatePoolWithTag(
                    NonPagedPool,
                    (core::mem::size_of::<AFD_RECV_INFO>() + core::mem::size_of::<AFD_WSABUF>())
                        as usize,
                    TAG_AFD_DATA_BUFFER,
                ) as PAFD_RECV_INFO;

                if AfdInfo.is_null() {
                    MmUnlockPages((*Irp).MdlAddress);
                    IoFreeMdl((*Irp).MdlAddress);
                    (*Irp).MdlAddress = core::ptr::null_mut();
                    return core::ptr::null_mut();
                }

                (*AfdInfo).BufferArray = (AfdInfo as usize + core::mem::size_of::<AFD_RECV_INFO>())
                    as PAFD_WSABUF;
                (*AfdInfo).BufferCount = 1;

                (*AfdInfo).AfdFlags = 0;
                (*AfdInfo).TdiFlags = 0;

                (*(*AfdInfo).BufferArray.offset(0)).buf =
                    MmGetSystemAddressForMdl((*Irp).MdlAddress) as PCHAR;
                (*(*AfdInfo).BufferArray.offset(0)).len = MmGetMdlByteCount(&*(*Irp).MdlAddress);

                (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0] = AfdInfo as PVOID;

                (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1] = core::ptr::null_mut();

                if !LockMode.is_null() {
                    *LockMode = 0i8;
                }
            } else {
                return core::ptr::null_mut();
            }
        }

        _ => {
            return core::ptr::null_mut();
        }
    }

    return GetLockedData(Irp, IrpSp);
}
#[no_mangle]
pub unsafe extern "C" fn UnlockRequest(Irp: PIRP, IrpSp: PIO_STACK_LOCATION) {
    let _ = IrpSp;

    if !(*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1].is_null() {
        RtlCopyMemory(
            (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[1],
            (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0],
            MmGetMdlByteCount(&*(*Irp).MdlAddress) as usize,
        );
    }

    ExFreePoolWithTag(
        (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[0],
        TAG_AFD_DATA_BUFFER,
    );
    MmUnlockPages((*Irp).MdlAddress);
    IoFreeMdl((*Irp).MdlAddress);
    (*Irp).MdlAddress = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn LockBuffers(
    Buf: PAFD_WSABUF,
    Count: UINT,
    AddressBuf: PVOID,
    AddressLen: PINT,
    Write: BOOLEAN,
    LockAddress: BOOLEAN,
    LockMode: KPROCESSOR_MODE,
) -> PAFD_WSABUF {
    let Lock = if LockAddress != 0 { 2 } else { 0 };
    let Size = (core::mem::size_of::<AFD_WSABUF>() + core::mem::size_of::<AFD_MAPBUF>()) * (Count as usize + Lock);
    let NewBuf = ExAllocatePoolWithTag(PagedPool, Size, TAG_AFD_WSA_BUFFER) as PAFD_WSABUF;
    let mut LockFailed: BOOLEAN;
    let MapBuf: PAFD_MAPBUF;

    AFD_DbgPrint!(MID_TRACE, b"Called(%p)\n\0".as_ptr() as PCHAR, NewBuf);

    if !NewBuf.is_null() {
        RtlZeroMemory(NewBuf as PVOID, Size);

        MapBuf = NewBuf.offset(Count as isize + Lock as isize ) as PAFD_MAPBUF;

        {
            RtlCopyMemory(
                NewBuf as PVOID,
                Buf as PVOID,
                core::mem::size_of::<AFD_WSABUF>() * Count as usize,
            );
            let mut Count = Count;
            if LockAddress != 0 {
                if !AddressBuf.is_null() && !AddressLen.is_null() {
                    (*NewBuf.offset(Count as isize)).buf = AddressBuf as PCHAR;
                    (*NewBuf.offset(Count as isize)).len = *AddressLen as u32;
                    (*NewBuf.offset((Count + 1) as isize)).buf = AddressLen as PCHAR;
                    (*NewBuf.offset((Count + 1) as isize)).len = core::mem::size_of::<INT>() as u32;
                }
                Count += 2;
            }

            for i in 0..Count {
                AFD_DbgPrint!(
                    MID_TRACE,
                    b"Locking buffer %u (%p:%u)\n\0".as_ptr() as PCHAR,
                    i,
                    (*NewBuf.offset(i as isize)).buf,
                    (*NewBuf.offset(i as isize)).len,
                );

                if !(*NewBuf.offset(i as isize)).buf.is_null() && (*NewBuf.offset(i as isize)).len != 0 {
                    (*MapBuf.offset(i as isize)).Mdl = IoAllocateMdl(
                        (*NewBuf.offset(i as isize)).buf as PVOID,
                        (*NewBuf.offset(i as isize)).len,
                        0,
                        0,
                        core::ptr::null_mut(),
                    );
                } else {
                    (*MapBuf.offset(i as isize)).Mdl = core::ptr::null_mut();
                    continue;
                }

                AFD_DbgPrint!(MID_TRACE, b"NewMdl @ %p\n\0".as_ptr() as PCHAR, (*MapBuf.offset(i as isize)).Mdl);

                if !(*MapBuf.offset(i as isize)).Mdl.is_null() {
                    AFD_DbgPrint!(MID_TRACE, b"Probe and lock pages\n\0".as_ptr() as PCHAR);
                    // C: _SEH2_TRY { MmProbeAndLockPages } _SEH2_EXCEPT { LockFailed = TRUE; }
                    LockFailed = (ntkrnl_sys::probe::MmTryProbeAndLockPages(
                        (*MapBuf.offset(i as isize)).Mdl,
                        LockMode,
                        if Write != 0 { IoModifyAccess } else { IoReadAccess } as _,
                    ) < 0) as BOOLEAN;
                    AFD_DbgPrint!(MID_TRACE, b"MmProbeAndLock finished\n\0".as_ptr() as PCHAR);

                    if LockFailed != 0 {
                        AFD_DbgPrint!(MIN_TRACE, b"Failed to lock pages\n\0".as_ptr() as PCHAR);
                        IoFreeMdl((*MapBuf.offset(i as isize)).Mdl);
                        (*MapBuf.offset(i as isize)).Mdl = core::ptr::null_mut();
                        ExFreePoolWithTag(NewBuf as PVOID, TAG_AFD_WSA_BUFFER);
                        return core::ptr::null_mut();
                    }
                } else {
                    ExFreePoolWithTag(NewBuf as PVOID, TAG_AFD_WSA_BUFFER);
                    return core::ptr::null_mut();
                }
            }
        }
    }

    AFD_DbgPrint!(MID_TRACE, b"Leaving %p\n\0".as_ptr() as PCHAR, NewBuf);
    NewBuf
}
#[no_mangle]
pub unsafe extern "C" fn UnlockBuffers(Buf: PAFD_WSABUF, Count: UINT, Address: BOOL) {
    let Lock = if Address != 0 { 2 } else { 0 };
    let Map = Buf.add((Count + Lock) as usize) as PAFD_MAPBUF;

    if Buf.is_null() {
        return;
    }

    for i in 0..(Count + Lock) {
        if !(*Map.add(i as usize)).Mdl.is_null() {
            MmUnlockPages((*Map.add(i as usize)).Mdl);
            IoFreeMdl((*Map.add(i as usize)).Mdl);
            (*Map.add(i as usize)).Mdl = core::ptr::null_mut();
        }
    }

    ExFreePoolWithTag(Buf as PVOID, TAG_AFD_WSA_BUFFER);
}
/// The poll request's handles, which `Get` reads, with a referenced file object in place of each.
/// A handle has to be one of AFD's own, open in the caller's process; 0 stays 0.
pub unsafe fn LockHandles(
    Get: impl Fn(usize) -> (HANDLE, ULONG),
    HandleCount: UINT,
    DeviceObject: PDEVICE_OBJECT,
    Mode: KPROCESSOR_MODE,
) -> Result<PAFD_HANDLE, NTSTATUS> {
    let Some(size) = (HandleCount as usize).checked_mul(core::mem::size_of::<AFD_HANDLE>()) else {
        return Err(STATUS_INVALID_PARAMETER);
    };
    let FileObjects = ExAllocatePoolWithTag(NonPagedPool, size as _, TAG_AFD_POLL_HANDLE) as PAFD_HANDLE;
    if FileObjects.is_null() {
        return Err(STATUS_NO_MEMORY);
    }

    for i in 0..HandleCount as usize {
        let (Handle, Events) = Get(i);
        let to = FileObjects.add(i);
        (*to).Status = 0;
        (*to).Events = Events;
        (*to).Handle = 0;
        if Handle.is_null() {
            continue;
        }

        let mut object: PVOID = core::ptr::null_mut();
        // The handle must be one of the caller's; polling a socket needs no particular right to it.
        let mut Status = ObReferenceObjectByHandle(
            Handle as PVOID,
            0,
            crate::glue::IoFileObjectType as ntkrnl_sys::ddk::POBJECT_TYPE,
            Mode,
            &mut object,
            core::ptr::null_mut(),
        );
        if NT_SUCCESS(Status) {
            (*to).Handle = object as _;
            let file = object as *mut ntkrnl_sys::ddk::FILE_OBJECT;
            if (*file).DeviceObject != DeviceObject || (*file).FsContext.is_null() {
                Status = STATUS_INVALID_HANDLE;
            }
        }
        if !NT_SUCCESS(Status) {
            AFD_DbgPrint!(MIN_TRACE, b"Failed to reference handles (0x%x)\n\0".as_ptr() as PCHAR, Status);
            UnlockHandles(FileObjects, i as UINT + 1);
            return Err(Status);
        }
    }

    Ok(FileObjects)
}

#[no_mangle]
pub unsafe extern "C" fn UnlockHandles(HandleArray: PAFD_HANDLE, HandleCount: UINT) {
    let mut i: UINT;

    i = 0;
    while i < HandleCount {
        if (*HandleArray.offset(i as isize)).Handle != 0 {
            ObDereferenceObject((*HandleArray.offset(i as isize)).Handle as PVOID);
        }
        i += 1;
    }

    ExFreePoolWithTag(HandleArray as PVOID, TAG_AFD_POLL_HANDLE);
}
#[no_mangle]
pub unsafe extern "C" fn SocketAcquireStateLock(FCB: PAFD_FCB) -> BOOLEAN {
    if FCB.is_null() {
        return 0u8;
    }

    let result = KeWaitForMutexObject(
        core::ptr::addr_of_mut!((*FCB).Mutex) as PVOID,
        _KWAIT_REASON_Executive,
        0i8,
        0u8,
        core::ptr::null_mut(),
    );

    if result == 0 { 1u8 } else { 0u8 }
}
#[no_mangle]
pub unsafe extern "C" fn SocketStateUnlock(FCB: PAFD_FCB) {
    KeReleaseMutex(core::ptr::addr_of_mut!((*FCB).Mutex), 0u8);
}

/// Copies to `to`, an address in the buffer the caller of `Irp` gave.
pub unsafe fn copy_to_caller(
    Irp: PIRP,
    to: PVOID,
    from: *const core::ffi::c_void,
    length: usize,
) -> NTSTATUS {
    ntkrnl_sys::probe::safe_copy_to_user(to, from, length, 1, (*Irp).RequestorMode)
        .err()
        .unwrap_or(STATUS_SUCCESS)
}

#[no_mangle]
pub unsafe extern "system" fn UnlockAndMaybeComplete(
    FCB: PAFD_FCB,
    Status: NTSTATUS,
    Irp: PIRP,
    Information: UINT,
) -> NTSTATUS {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = Information as _;
    if !(*Irp).MdlAddress.is_null() {
        UnlockRequest(Irp, IoGetCurrentIrpStackLocation(Irp));
    }
    IoSetCancelRoutine(Irp, None);
    SocketStateUnlock(FCB);
    IoCompleteRequest(Irp, IO_NETWORK_INCREMENT);
    Status
}
#[no_mangle]
pub unsafe extern "C" fn LostSocket(Irp: PIRP) -> NTSTATUS {
    let Status = STATUS_FILE_CLOSED;
    AFD_DbgPrint!(MIN_TRACE, b"Called.\n\0".as_ptr() as PCHAR);
    (*Irp).IoStatus.Information = 0;
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    if !(*Irp).MdlAddress.is_null() {
        UnlockRequest(Irp, IoGetCurrentIrpStackLocation(Irp));
    }
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
    Status
}
#[no_mangle]
pub unsafe extern "C" fn QueueUserModeIrp(FCB: PAFD_FCB, Irp: PIRP, Function: UINT) -> NTSTATUS {
    let Status: NTSTATUS;

    InsertTailList(
        &mut (*FCB).PendingIrpList[Function as usize],
        &mut (*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry
    );

    IoAcquireCancelSpinLock(&mut (*Irp).CancelIrql);
    if (*Irp).Cancel == 0 {
        IoSetCancelRoutine(
            Irp,
            core::mem::transmute::<unsafe extern "system" fn(PDEVICE_OBJECT, PIRP), PDRIVER_CANCEL>(
                AfdCancelHandler,
            ),
        );
        IoReleaseCancelSpinLock((*Irp).CancelIrql);
        IoMarkIrpPending(Irp);
        Status = STATUS_PENDING;
    } else {
        AfdCancelHandler(
            (*IoGetCurrentIrpStackLocation(Irp)).DeviceObject,
            Irp
        );
        Status = STATUS_CANCELLED;
    }

    Status
}
#[no_mangle]
pub unsafe extern "C" fn LeaveIrpUntilLater(FCB: PAFD_FCB, Irp: PIRP, Function: UINT) -> NTSTATUS {
    let Status: NTSTATUS;

    Status = QueueUserModeIrp(FCB, Irp, Function);

    SocketStateUnlock(FCB);

    Status
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:        See COPYING in the top level directory
//  * PROJECT:          ReactOS kernel
//  * FILE:             drivers/net/afd/afd/lock.c
//  * PURPOSE:          Ancillary functions driver
//  * PROGRAMMER:       Art Yerkes (ayerkes@speakeasy.net)
//  * UPDATE HISTORY:
//  * 20040708 Created
//  */
//
// #include "afd.h"
//
// PVOID GetLockedData(PIRP Irp, PIO_STACK_LOCATION IrpSp)
// {
//     ASSERT(Irp->MdlAddress);
//     ASSERT(Irp->Tail.Overlay.DriverContext[0]);
//
//     UNREFERENCED_PARAMETER(IrpSp);
//
//     return Irp->Tail.Overlay.DriverContext[0];
// }
//
// /* Lock a method_neither request so it'll be available from DISPATCH_LEVEL */
// PVOID LockRequest( PIRP Irp,
//                    PIO_STACK_LOCATION IrpSp,
//                    BOOLEAN Output,
//                    KPROCESSOR_MODE *LockMode) {
//     BOOLEAN LockFailed = FALSE;
//
//     ASSERT(!Irp->MdlAddress);
//
//     switch (IrpSp->MajorFunction)
//     {
//         case IRP_MJ_DEVICE_CONTROL:
//         case IRP_MJ_INTERNAL_DEVICE_CONTROL:
//             ASSERT(IrpSp->Parameters.DeviceIoControl.Type3InputBuffer);
//             ASSERT(IrpSp->Parameters.DeviceIoControl.InputBufferLength);
//
//
//             Irp->MdlAddress =
//             IoAllocateMdl( IrpSp->Parameters.DeviceIoControl.Type3InputBuffer,
//                           IrpSp->Parameters.DeviceIoControl.InputBufferLength,
//                           FALSE,
//                           FALSE,
//                           NULL );
//             if( Irp->MdlAddress ) {
//                 _SEH2_TRY {
//                     MmProbeAndLockPages( Irp->MdlAddress, Irp->RequestorMode, IoModifyAccess );
//                 } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) {
//                     LockFailed = TRUE;
//                 } _SEH2_END;
//
//                 if( LockFailed ) {
//                     AFD_DbgPrint!(MIN_TRACE,("Failed to lock pages\n"));
//                     IoFreeMdl( Irp->MdlAddress );
//                     Irp->MdlAddress = NULL;
//                     return NULL;
//                 }
//
//                 /* The mapped address goes in index 1 */
//                 Irp->Tail.Overlay.DriverContext[1] = MmGetSystemAddressForMdlSafe(Irp->MdlAddress, NormalPagePriority);
//                 if (!Irp->Tail.Overlay.DriverContext[1])
//                 {
//                     AFD_DbgPrint!(MIN_TRACE,("Failed to get mapped address\n"));
//                     MmUnlockPages(Irp->MdlAddress);
//                     IoFreeMdl( Irp->MdlAddress );
//                     Irp->MdlAddress = NULL;
//                     return NULL;
//                 }
//
//                 /* The allocated address goes in index 0 */
//                 Irp->Tail.Overlay.DriverContext[0] = ExAllocatePoolWithTag(NonPagedPool,
//                                                                            MmGetMdlByteCount(Irp->MdlAddress),
//                                                                            TAG_AFD_DATA_BUFFER);
//
//                 if (!Irp->Tail.Overlay.DriverContext[0])
//                 {
//                     AFD_DbgPrint!(MIN_TRACE,("Failed to allocate memory\n"));
//                     MmUnlockPages(Irp->MdlAddress);
//                     IoFreeMdl( Irp->MdlAddress );
//                     Irp->MdlAddress = NULL;
//                     return NULL;
//                 }
//
//                 RtlCopyMemory(Irp->Tail.Overlay.DriverContext[0],
//                               Irp->Tail.Overlay.DriverContext[1],
//                               MmGetMdlByteCount(Irp->MdlAddress));
//
//                 /* If we don't want a copy back, we zero the mapped address pointer */
//                 if (!Output)
//                 {
//                     Irp->Tail.Overlay.DriverContext[1] = NULL;
//                 }
//
//                 /* We're using a user-mode buffer directly */
//                 if (LockMode != NULL)
//                 {
//                     *LockMode = UserMode;
//                 }
//             }
//             else return NULL;
//             break;
//
//         case IRP_MJ_READ:
//         case IRP_MJ_WRITE:
//             ASSERT(Irp->UserBuffer);
//
//             Irp->MdlAddress =
//             IoAllocateMdl(Irp->UserBuffer,
//                           (IrpSp->MajorFunction == IRP_MJ_READ) ?
//                                 IrpSp->Parameters.Read.Length : IrpSp->Parameters.Write.Length,
//                           FALSE,
//                           FALSE,
//                           NULL );
//             if( Irp->MdlAddress ) {
//                 PAFD_RECV_INFO AfdInfo;
//
//                 _SEH2_TRY {
//                     MmProbeAndLockPages( Irp->MdlAddress, Irp->RequestorMode, IoModifyAccess );
//                 } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) {
//                     LockFailed = TRUE;
//                 } _SEH2_END;
//
//                 if( LockFailed ) {
//                     AFD_DbgPrint!(MIN_TRACE,("Failed to lock pages\n"));
//                     IoFreeMdl( Irp->MdlAddress );
//                     Irp->MdlAddress = NULL;
//                     return NULL;
//                 }
//
//                 /* We need to create the info struct that AFD expects for all send/recv requests */
//                 AfdInfo = ExAllocatePoolWithTag(NonPagedPool,
//                                                 sizeof(AFD_RECV_INFO) + sizeof(AFD_WSABUF),
//                                                 TAG_AFD_DATA_BUFFER);
//
//                 if (!AfdInfo)
//                 {
//                     AFD_DbgPrint!(MIN_TRACE,("Failed to allocate memory\n"));
//                     MmUnlockPages(Irp->MdlAddress);
//                     IoFreeMdl( Irp->MdlAddress );
//                     Irp->MdlAddress = NULL;
//                     return NULL;
//                 }
//
//                 /* We'll append the buffer array to this struct */
//                 AfdInfo->BufferArray = (PAFD_WSABUF)(AfdInfo + 1);
//                 AfdInfo->BufferCount = 1;
//
//                 /* Setup the default flags values */
//                 AfdInfo->AfdFlags = 0;
//                 AfdInfo->TdiFlags = 0;
//
//                 /* Now build the buffer array */
//                 AfdInfo->BufferArray[0].buf = MmGetSystemAddressForMdl(Irp->MdlAddress);
//                 AfdInfo->BufferArray[0].len = MmGetMdlByteCount(Irp->MdlAddress);
//
//                 /* Store the struct where AFD expects */
//                 Irp->Tail.Overlay.DriverContext[0] = AfdInfo;
//
//                 /* Don't copy anything out */
//                 Irp->Tail.Overlay.DriverContext[1] = NULL;
//
//                 /* We're using a placeholder buffer that we allocated */
//                 if (LockMode != NULL)
//                 {
//                     *LockMode = KernelMode;
//                 }
//             }
//             else return NULL;
//             break;
//
//         default:
//             ASSERT(FALSE);
//             return NULL;
//     }
//
//     return GetLockedData(Irp, IrpSp);
// }
//
// VOID UnlockRequest( PIRP Irp, PIO_STACK_LOCATION IrpSp )
// {
//     ASSERT(Irp->MdlAddress);
//     ASSERT(Irp->Tail.Overlay.DriverContext[0]);
//
//     UNREFERENCED_PARAMETER(IrpSp);
//
//     /* Check if we need to copy stuff back */
//     if (Irp->Tail.Overlay.DriverContext[1] != NULL)
//     {
//         RtlCopyMemory(Irp->Tail.Overlay.DriverContext[1],
//                       Irp->Tail.Overlay.DriverContext[0],
//                       MmGetMdlByteCount(Irp->MdlAddress));
//     }
//
//     ExFreePoolWithTag(Irp->Tail.Overlay.DriverContext[0], TAG_AFD_DATA_BUFFER);
//     MmUnlockPages( Irp->MdlAddress );
//     IoFreeMdl( Irp->MdlAddress );
//     Irp->MdlAddress = NULL;
// }
//
// /* Note: We add an extra buffer if LockAddress is true.  This allows us to
//  * treat the address buffer as an ordinary client buffer.  It's only used
//  * for datagrams. */
//
// PAFD_WSABUF LockBuffers( PAFD_WSABUF Buf, UINT Count,
//                          PVOID AddressBuf, PINT AddressLen,
//                          BOOLEAN Write, BOOLEAN LockAddress,
//                          KPROCESSOR_MODE LockMode) {
//     UINT i;
//     /* Copy the buffer array so we don't lose it */
//     UINT Lock = LockAddress ? 2 : 0;
//     UINT Size = (sizeof(AFD_WSABUF) + sizeof(AFD_MAPBUF)) * (Count + Lock);
//     PAFD_WSABUF NewBuf = ExAllocatePoolWithTag(PagedPool, Size, TAG_AFD_WSA_BUFFER);
//     BOOLEAN LockFailed = FALSE;
//     PAFD_MAPBUF MapBuf;
//
//     AFD_DbgPrint!(MID_TRACE,("Called(%p)\n", NewBuf));
//
//     if( NewBuf ) {
//         RtlZeroMemory(NewBuf, Size);
//
//         MapBuf = (PAFD_MAPBUF)(NewBuf + Count + Lock);
//
//         _SEH2_TRY {
//             RtlCopyMemory( NewBuf, Buf, sizeof(AFD_WSABUF) * Count );
//             if( LockAddress ) {
//                 if (AddressBuf && AddressLen) {
//                     NewBuf[Count].buf = AddressBuf;
//                     NewBuf[Count].len = *AddressLen;
//                     NewBuf[Count + 1].buf = (PVOID)AddressLen;
//                     NewBuf[Count + 1].len = sizeof(*AddressLen);
//                 }
//                 Count += 2;
//             }
//         } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) {
//             AFD_DbgPrint!(MIN_TRACE,("Access violation copying buffer info "
//                                     "from userland (%p %p)\n",
//                                     Buf, AddressLen));
//             ExFreePoolWithTag(NewBuf, TAG_AFD_WSA_BUFFER);
//             _SEH2_YIELD(return NULL);
//         } _SEH2_END;
//
//         for( i = 0; i < Count; i++ ) {
//             AFD_DbgPrint!(MID_TRACE,("Locking buffer %u (%p:%u)\n",
//                                     i, NewBuf[i].buf, NewBuf[i].len));
//
//             if( NewBuf[i].buf && NewBuf[i].len ) {
//                 MapBuf[i].Mdl = IoAllocateMdl( NewBuf[i].buf,
//                                                NewBuf[i].len,
//                                                FALSE,
//                                                FALSE,
//                                                NULL );
//             } else {
//                 MapBuf[i].Mdl = NULL;
//                 continue;
//             }
//
//             AFD_DbgPrint!(MID_TRACE,("NewMdl @ %p\n", MapBuf[i].Mdl));
//
//             if( MapBuf[i].Mdl ) {
//                 AFD_DbgPrint!(MID_TRACE,("Probe and lock pages\n"));
//                 _SEH2_TRY {
//                     MmProbeAndLockPages( MapBuf[i].Mdl, LockMode,
//                                          Write ? IoModifyAccess : IoReadAccess );
//                 } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) {
//                     LockFailed = TRUE;
//                 } _SEH2_END;
//                 AFD_DbgPrint!(MID_TRACE,("MmProbeAndLock finished\n"));
//
//                 if( LockFailed ) {
//             AFD_DbgPrint!(MIN_TRACE,("Failed to lock pages\n"));
//                     IoFreeMdl( MapBuf[i].Mdl );
//                     MapBuf[i].Mdl = NULL;
//                     ExFreePoolWithTag(NewBuf, TAG_AFD_WSA_BUFFER);
//                     return NULL;
//                 }
//             } else {
//                 ExFreePoolWithTag(NewBuf, TAG_AFD_WSA_BUFFER);
//                 return NULL;
//             }
//         }
//     }
//
//     AFD_DbgPrint!(MID_TRACE,("Leaving %p\n", NewBuf));
//
//     return NewBuf;
// }
//
// VOID UnlockBuffers( PAFD_WSABUF Buf, UINT Count, BOOL Address ) {
//     UINT Lock = Address ? 2 : 0;
//     PAFD_MAPBUF Map = (PAFD_MAPBUF)(Buf + Count + Lock);
//     UINT i;
//
//     if( !Buf ) return;
//
//     for( i = 0; i < Count + Lock; i++ ) {
//         if( Map[i].Mdl ) {
//             MmUnlockPages( Map[i].Mdl );
//             IoFreeMdl( Map[i].Mdl );
//             Map[i].Mdl = NULL;
//         }
//     }
//
//     ExFreePoolWithTag(Buf, TAG_AFD_WSA_BUFFER);
//     Buf = NULL;
// }
//
// /* Produce a kernel-land handle array with handles replaced by object
//  * pointers.  This will allow the system to do proper alerting */
// PAFD_HANDLE LockHandles( PAFD_HANDLE HandleArray, UINT HandleCount ) {
//     UINT i;
//     NTSTATUS Status = STATUS_SUCCESS;
//
//     PAFD_HANDLE FileObjects = ExAllocatePoolWithTag(NonPagedPool,
//                                                     HandleCount * sizeof(AFD_HANDLE),
//                                                     TAG_AFD_POLL_HANDLE);
//
//     for( i = 0; FileObjects && i < HandleCount; i++ ) {
//         FileObjects[i].Status = 0;
//         FileObjects[i].Events = HandleArray[i].Events;
//         FileObjects[i].Handle = 0;
//         if( !HandleArray[i].Handle ) continue;
//         if( NT_SUCCESS(Status) ) {
//                 Status = ObReferenceObjectByHandle
//                     ( (PVOID)HandleArray[i].Handle,
//                       FILE_ALL_ACCESS,
//                       NULL,
//                        KernelMode,
//                        (PVOID*)&FileObjects[i].Handle,
//                        NULL );
//         }
//
//         if( !NT_SUCCESS(Status) )
//         {
//             AFD_DbgPrint!(MIN_TRACE,("Failed to reference handles (0x%x)\n", Status));
//             FileObjects[i].Handle = 0;
//         }
//     }
//
//     if( !NT_SUCCESS(Status) ) {
//         UnlockHandles( FileObjects, HandleCount );
//         return NULL;
//     }
//
//     return FileObjects;
// }
//
// VOID UnlockHandles( PAFD_HANDLE HandleArray, UINT HandleCount ) {
//     UINT i;
//
//     for( i = 0; i < HandleCount; i++ ) {
//         if( HandleArray[i].Handle )
//             ObDereferenceObject( (PVOID)HandleArray[i].Handle );
//     }
//
//     ExFreePoolWithTag(HandleArray, TAG_AFD_POLL_HANDLE);
//     HandleArray = NULL;
// }
//
// BOOLEAN SocketAcquireStateLock( PAFD_FCB FCB ) {
//     if( !FCB ) return FALSE;
//
//     return !KeWaitForMutexObject(&FCB->Mutex,
//                                  Executive,
//                                  KernelMode,
//                                  FALSE,
//                                  NULL);
// }
//
// VOID SocketStateUnlock( PAFD_FCB FCB ) {
//     KeReleaseMutex(&FCB->Mutex, FALSE);
// }
//
// NTSTATUS NTAPI UnlockAndMaybeComplete
// ( PAFD_FCB FCB, NTSTATUS Status, PIRP Irp,
//   UINT Information ) {
//     Irp->IoStatus.Status = Status;
//     Irp->IoStatus.Information = Information;
//     if ( Irp->MdlAddress ) UnlockRequest( Irp, IoGetCurrentIrpStackLocation( Irp ) );
//     (void)IoSetCancelRoutine(Irp, NULL);
//     SocketStateUnlock( FCB );
//     IoCompleteRequest( Irp, IO_NETWORK_INCREMENT );
//     return Status;
// }
//
//
// NTSTATUS LostSocket( PIRP Irp ) {
//     NTSTATUS Status = STATUS_FILE_CLOSED;
//     AFD_DbgPrint!(MIN_TRACE,("Called.\n"));
//     Irp->IoStatus.Information = 0;
//     Irp->IoStatus.Status = Status;
//     if ( Irp->MdlAddress ) UnlockRequest( Irp, IoGetCurrentIrpStackLocation( Irp ) );
//     IoCompleteRequest( Irp, IO_NO_INCREMENT );
//     return Status;
// }
//
// NTSTATUS QueueUserModeIrp(PAFD_FCB FCB, PIRP Irp, UINT Function)
// {
//     NTSTATUS Status;
//
//     /* Add the IRP to the queue in all cases (so AfdCancelHandler will work properly) */
//     InsertTailList( &FCB->PendingIrpList[Function],
//                    &Irp->Tail.Overlay.ListEntry );
//
//     /* Acquire the cancel spin lock and check the cancel bit */
//     IoAcquireCancelSpinLock(&Irp->CancelIrql);
//     if (!Irp->Cancel)
//     {
//         /* We are not cancelled; we're good to go so
//          * set the cancel routine, release the cancel spin lock,
//          * mark the IRP as pending, and
//          * return STATUS_PENDING to the caller
//          */
//         (void)IoSetCancelRoutine(Irp, AfdCancelHandler);
//         IoReleaseCancelSpinLock(Irp->CancelIrql);
//         IoMarkIrpPending(Irp);
//         Status = STATUS_PENDING;
//     }
//     else
//     {
//         /* We were already cancelled before we were able to register our cancel routine
//          * so we are to call the cancel routine ourselves right here to cancel the IRP
//          * (which handles all the stuff we do above) and return STATUS_CANCELLED to the caller
//          */
//         AfdCancelHandler(IoGetCurrentIrpStackLocation(Irp)->DeviceObject,
//                          Irp);
//         Status = STATUS_CANCELLED;
//     }
//
//     return Status;
// }
//
// NTSTATUS LeaveIrpUntilLater( PAFD_FCB FCB, PIRP Irp, UINT Function ) {
//     NTSTATUS Status;
//
//     Status = QueueUserModeIrp(FCB, Irp, Function);
//
//     SocketStateUnlock( FCB );
//
//     return Status;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================