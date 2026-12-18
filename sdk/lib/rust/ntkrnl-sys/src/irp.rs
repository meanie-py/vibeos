//! Driver ownership covers a phase of an IRP. It never grants an exclusive
//! borrow of the whole IRP, which also contains I/O manager and cancel state.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::{
    constants::*, ddk, driver_ddk::IoCompleteRequest, inline::tier1::IoGetCurrentIrpStackLocation,
};
use core::{marker::PhantomData, mem::size_of, ptr};

#[path = "irp/queue.rs"]
mod queue;
pub use queue::{complete_deferred, CancelContext, CancelQueue, Completion, LockedQueue};

// A native IRP stores its frames immediately after the header, numbered
// from 1. Check the integer bounds before calculating an address. Compare
// the current slot too, never follow a stale or one-past pointer.
pub(crate) fn frame_offset(size: u16, count: i8, current: i8) -> Option<usize> {
    if current < 1 || current > count {
        return None;
    }
    let base = size_of::<ddk::_IRP>();
    let stride = size_of::<ddk::_IO_STACK_LOCATION>();
    if base + count as usize * stride > usize::from(size) {
        return None;
    }
    Some(base + (current as usize - 1) * stride)
}

/// # Safety
/// A live initialized IRP with its actual packet size, exclusive dispatch
/// ownership of the current frame, no concurrent stack movement.
pub(crate) unsafe fn current(irp: ddk::PIRP) -> Option<ddk::PIO_STACK_LOCATION> {
    // SAFETY: the native allocation extends through Size bytes. Use the
    // allocation's provenance, even if the stored frame pointer is stale.
    unsafe {
        let offset = frame_offset((*irp).Size, (*irp).StackCount, (*irp).CurrentLocation)?;
        let expected = irp.cast::<u8>().add(offset).cast();
        (IoGetCurrentIrpStackLocation(irp) == expected).then_some(expected)
    }
}

type Brand<'a> = PhantomData<fn(&'a ()) -> &'a ()>;

/// One synchronous leaf dispatch. No pending, forwarding or completion
/// callback registration. A returned result belongs to just this call.
pub enum Request<'a> {
    Create(File<'a>),
    Close(File<'a>),
    Read,
    Write(Write<'a>),
    Query(Query<'a>),
    Lock,
    Other,
}

pub struct File<'a>(ddk::PFILE_OBJECT, Brand<'a>);
pub struct Write<'a>(u32, Brand<'a>);
pub struct Query<'a> {
    buffer: ddk::PVOID,
    length: u32,
    class: ddk::FILE_INFORMATION_CLASS,
    _brand: Brand<'a>,
}

#[must_use]
pub struct Done<'a>(i32, usize, Brand<'a>);

impl Done<'_> {
    pub fn success() -> Self {
        Self(0, 0, PhantomData)
    }
    pub fn eof() -> Self {
        Self(STATUS_END_OF_FILE, 0, PhantomData)
    }
    pub fn unsupported() -> Self {
        Self(STATUS_INVALID_DEVICE_REQUEST, 0, PhantomData)
    }
}

impl File<'_> {
    /// # Safety
    /// Only for a file system that owns PrivateCacheMap and uses the
    /// distinguished non-cacheable marker. Exclude competing updates.
    pub unsafe fn mark_synchronous_non_cached(self) {
        // SAFETY: dispatch supplies a live file for create and close.
        unsafe {
            if (*self.0).Flags & 2 != 0 {
                // FO_SYNCHRONOUS_IO
                (*self.0).PrivateCacheMap = ptr::without_provenance_mut(1);
            }
        }
    }
}

impl<'a> Write<'a> {
    pub fn length(&self) -> u32 {
        self.0
    }
    pub fn accepted(self) -> Done<'a> {
        Done(0, self.0 as usize, PhantomData)
    }
}

impl<'a> Query<'a> {
    /// Report standard information for an empty, non-directory file.
    /// Zero padding too, since Information includes the whole native struct.
    pub fn empty_file(self) -> Done<'a> {
        if self.class != ddk::_FILE_INFORMATION_CLASS_FileStandardInformation {
            return Done(STATUS_INVALID_INFO_CLASS, 0, PhantomData);
        }
        let bytes = size_of::<ddk::FILE_STANDARD_INFORMATION>();
        if (self.length as usize) < bytes {
            return Done(STATUS_INFO_LENGTH_MISMATCH, 0, PhantomData);
        }
        if self.buffer.is_null() {
            return Done(STATUS_INVALID_PARAMETER, 0, PhantomData);
        }
        // SAFETY: dispatch requires a kernel system buffer of the advertised
        // size. The caller's alignment need not match a Rust reference.
        unsafe {
            self.buffer.cast::<u8>().write_bytes(0, bytes);
            let info = self.buffer.cast::<ddk::FILE_STANDARD_INFORMATION>();
            (&raw mut (*info).NumberOfLinks).write_unaligned(1);
        }
        Done(0, bytes, PhantomData)
    }
}

/// # Safety
/// Receive one exclusive, completable leaf dispatch, with no cancel
/// routine or other terminal owner. Supply a valid initialized native IRP
/// and its actual allocation size. For create/close supply a live file.
/// For QueryFile, any non-null SystemBuffer is exclusive kernel output of
/// at least QueryFile.Length bytes. Run at a legal IRQL without spin locks.
/// The body must not unwind, forward, retain, cancel or complete the IRP.
/// No access after this call, even if completion ran synchronously.
pub unsafe fn dispatch(
    irp: ddk::PIRP,
    boost: i8,
    body: impl for<'a> FnOnce(Request<'a>) -> Done<'a>,
) -> i32 {
    // SAFETY: select the live union arm only. Never expose a stack pointer
    // or an uninitialized output slice to the driver body.
    unsafe {
        let result = match current(irp) {
            None => Done(STATUS_INVALID_PARAMETER, 0, PhantomData),
            Some(sp) => match (*sp).MajorFunction {
                0 | 2 => {
                    let file = (*sp).FileObject;
                    if file.is_null() {
                        Done(STATUS_INVALID_PARAMETER, 0, PhantomData)
                    } else if (*sp).MajorFunction == 0 {
                        body(Request::Create(File(file, PhantomData)))
                    } else {
                        body(Request::Close(File(file, PhantomData)))
                    }
                }
                3 => body(Request::Read),
                4 => body(Request::Write(Write(
                    (*sp).Parameters.Write.Length,
                    PhantomData,
                ))),
                5 => body(Request::Query(Query {
                    buffer: (*irp).AssociatedIrp.SystemBuffer,
                    length: (*sp).Parameters.QueryFile.Length,
                    class: (*sp).Parameters.QueryFile.FileInformationClass,
                    _brand: PhantomData,
                })),
                0x11 => body(Request::Lock),
                _ => body(Request::Other),
            },
        };
        finish(irp, result.0, result.1, boost)
    }
}

unsafe fn finish(irp: ddk::PIRP, status: i32, bytes: usize, boost: i8) -> i32 {
    // SAFETY: sole terminal owner. Completion may immediately free the IRP.
    unsafe {
        (*irp).IoStatus.Information = bytes as _;
        (*irp).IoStatus.__bindgen_anon_1.Status = status;
        IoCompleteRequest(irp, boost);
    }
    status
}
