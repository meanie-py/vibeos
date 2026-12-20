//! NtCancelIoFileEx / NtCancelSynchronousIoFile (Vista): cancel I/O that OTHER threads
//! issued. kernel32's CancelIoEx and CancelSynchronousIo sit on these.
//!
//! A thread's `IrpList` belongs to that thread: IopQueueIrpToThread links an IRP under a
//! guarded region of the issuing thread, and completion unlinks it in that thread's own
//! APC, so no lock covers the list and no other thread may walk it. NtCancelIoFile (the
//! XP call) gets away with this because it only cancels the CALLER's IRPs. These calls
//! instead run the walk AS each owner: a special kernel APC queued to every target thread
//! cancels its matching IRPs at APC_LEVEL in its own context, and the caller waits until
//! every APC has reported. Like Windows, neither waits for the cancelled IRPs to complete.

use ntkrnl_sys::dispatcher::{Batch, Report};
use kernel_safety::{Callback, TaggedPool};
use ntkrnl_sys::token::{with_token, Apc, Passive};
use core::sync::atomic::{AtomicU32, Ordering};

use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::macros::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::mm::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::ex::*;
use ntkrnl_sys::probe::*;
use ntkrnl_sys::ps::PsGetCurrentProcess;
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

use ntkrnl_sys::ddk::{
    ObReferenceObjectByHandle, ACCESS_MASK, _ETHREAD, _IO_STATUS_BLOCK, _IRP, _KAPC,
    PEPROCESS, PETHREAD, PFILE_OBJECT, PIRP, PIO_STATUS_BLOCK, PKAPC, PKNORMAL_ROUTINE, PKTHREAD,
    PLIST_ENTRY,
};

extern "C" {
    // POBJECT_TYPE; declared here because ntkrnl-sys has it only in the x86 HAL island.
    static mut PsThreadType: PVOID;
}

extern "system" {
    fn PsGetNextProcessThread(Process: PEPROCESS, Thread: PETHREAD) -> PETHREAD;
    fn PsGetCurrentThread() -> PETHREAD;
    fn KeInitializeApc(
        Apc: PKAPC,
        Thread: PKTHREAD,
        Environment: u32,
        KernelRoutine: Option<
            unsafe extern "system" fn(PKAPC, *mut PKNORMAL_ROUTINE, *mut PVOID, *mut PVOID, *mut PVOID),
        >,
        RundownRoutine: Option<unsafe extern "system" fn(PKAPC)>,
        NormalRoutine: PKNORMAL_ROUTINE,
        Mode: i8,
        Context: PVOID,
    );
    fn KeInsertQueueApc(Apc: PKAPC, Arg1: PVOID, Arg2: PVOID, Boost: i32) -> u8;
    fn ExAllocatePoolWithTag(PoolType: ULONG, NumberOfBytes: usize, Tag: ULONG) -> PVOID;
    fn ExFreePoolWithTag(P: PVOID, Tag: ULONG);
    fn IoCancelIrp(Irp: PIRP) -> u8;
}

const TAG_CANCEL: ULONG = u32::from_le_bytes(*b"IoCx");
const NON_PAGED_POOL: ULONG = 0;
const ORIGINAL_APC_ENVIRONMENT: u32 = 0;
const THREAD_TERMINATE: ACCESS_MASK = 0x0001;
/// `IRP_SYNCHRONOUS_API` (iotypes.h): the I/O manager waits on its own event for this IRP.
const IRP_SYNCHRONOUS_API: ULONG = 0x0004;
/// `FO_SYNCHRONOUS_IO` (iotypes.h): the file object was opened for synchronous I/O.
const FO_SYNCHRONOUS_IO: ULONG = 0x0002;

/// A request the issuing thread is blocked in: either the I/O manager waits on its own
/// event (`IRP_SYNCHRONOUS_API`), or the handle was opened for synchronous I/O, where
/// NtReadFile and friends leave the IRP flag clear and wait on the file object instead.
/// The guest test's blocked ReadFile on an anonymous pipe is the second kind.
unsafe fn is_synchronous(irp: PIRP) -> bool {
    let file = (*irp).Tail.Overlay.OriginalFileObject;
    (*irp).Flags & IRP_SYNCHRONOUS_API != 0
        || (!file.is_null() && (*file).Flags & FO_SYNCHRONOUS_IO != 0)
}

/// What to cancel, shared by the caller (on its stack, alive until every APC reports)
/// and the APCs.
struct CancelRequest {
    /// Only IRPs on this file object; null for any file (CancelSynchronousIo).
    file: PFILE_OBJECT,
    /// Only the IRP whose `UserIosb` is this; null for all of them.
    iosb: PVOID,
    sync_only: bool,
    found: AtomicU32,
}

// SAFETY: the two addresses are immutable comparison keys, never
// dereferenced through this request. Only the atomic result is updated.
unsafe impl Sync for CancelRequest {}

type CancelApc = Callback<_KAPC, Report<CancelRequest>>;

/// Cancel the current thread's IRPs that `req` matches; the caller is at APC_LEVEL or
/// in the thread's own APC, so the list cannot change underneath.
unsafe fn cancel_own_irps(req: &CancelRequest) -> u32 {
    let thread = PsGetCurrentThread();
    let head: PLIST_ENTRY = core::ptr::addr_of_mut!((*(thread as *mut _ETHREAD)).IrpList);
    let mut entry = (*head).Flink;
    let mut n = 0;
    while entry != head {
        let irp = (entry as usize - core::mem::offset_of!(_IRP, ThreadListEntry)) as PIRP;
        // IoCancelIrp can complete the IRP and unlink it: step first.
        entry = (*entry).Flink;
        let matches = (req.file.is_null() || (*irp).Tail.Overlay.OriginalFileObject == req.file)
            && (req.iosb.is_null() || (*irp).UserIosb as PVOID == req.iosb)
            && (!req.sync_only || is_synchronous(irp));
        if matches {
            IoCancelIrp(irp);
            n += 1;
        }
    }
    n
}

unsafe extern "system" fn cancel_apc_kernel(
    apc: PKAPC,
    _normal: *mut PKNORMAL_ROUTINE,
    _ctx: *mut PVOID,
    _a1: *mut PVOID,
    _a2: *mut PVOID,
) {
    // The special APC is the sole consumer on delivery. Dropping its
    // packet reports only after the list walk and result publication.
    with_token::<Apc, _>(|_token| {
        let packet = CancelApc::reclaim(apc);
        let req = packet.payload().data();
        req.found.fetch_add(cancel_own_irps(req), Ordering::AcqRel);
    });
}

/// An undelivered APC has no work to report.
unsafe extern "system" fn cancel_apc_rundown(apc: PKAPC) {
    drop(CancelApc::reclaim(apc));
}

/// Run `req` in `thread`: inline for the current thread, else by special kernel APC.
unsafe fn cancel_in_thread(batch: &Batch<'_, CancelRequest>, thread: PETHREAD) {
    let req = batch.data();
    if thread == PsGetCurrentThread() {
        let guard = ntkrnl_sys::guards::IrqlGuard::raise(APC_LEVEL as u8);
        req.found.fetch_add(cancel_own_irps(req), Ordering::AcqRel);
        drop(guard);
        return;
    }
    let pool = TaggedPool {
        kind: NON_PAGED_POOL,
        tag: TAG_CANCEL,
        allocate: ExAllocatePoolWithTag,
        free: ExFreePoolWithTag,
    };
    // Take the hold before allocation. Exhaustion and queue refusal
    // both drop it locally. Only accepted packets transfer to the APC.
    let Some(report) = batch.try_report() else {
        return;
    };
    let Some(packet) = CancelApc::new(&pool, report) else {
        return;
    };
    if let Err(refused) = packet.submit(|apc| {
        KeInitializeApc(
            apc,
            &raw mut (*(thread as *mut _ETHREAD)).Tcb as PKTHREAD,
            ORIGINAL_APC_ENVIRONMENT,
            Some(cancel_apc_kernel),
            Some(cancel_apc_rundown),
            None,
            0,
            core::ptr::null_mut(),
        );
        KeInsertQueueApc(apc, core::ptr::null_mut(), core::ptr::null_mut(), 0) != 0
    }) {
        drop(refused);
    }
}

unsafe fn finish(req: &CancelRequest, IoStatusBlock: PIO_STATUS_BLOCK, mode: i8) -> NTSTATUS {
    let status = if req.found.load(Ordering::Acquire) != 0 { STATUS_SUCCESS } else { STATUS_NOT_FOUND };
    let iosb = _IO_STATUS_BLOCK {
        __bindgen_anon_1: ntkrnl_sys::ddk::_IO_STATUS_BLOCK__bindgen_ty_1 { Status: status },
        Information: 0,
    };
    match write_user(IoStatusBlock, iosb, mode) {
        Ok(()) => status,
        Err(e) => e,
    }
}

/// Cancel every pending request on `FileHandle` issued by any thread of this process,
/// or only the one whose IO_STATUS_BLOCK is `IoRequestToCancel`. STATUS_NOT_FOUND when
/// nothing matched.
#[no_mangle]
pub unsafe extern "system" fn NtCancelIoFileEx(
    FileHandle: HANDLE,
    IoRequestToCancel: PIO_STATUS_BLOCK,
    IoStatusBlock: PIO_STATUS_BLOCK,
) -> NTSTATUS {
    let FileHandle = opaque_ptr(FileHandle);
    let IoStatusBlock = opaque_ptr(IoStatusBlock);
    let mode = KeGetPreviousMode();
    let mut FileObject: PFILE_OBJECT = core::ptr::null_mut();

    if mode != 0 {
        if let Err(e) = probe_user_buffer_write(
            IoStatusBlock as *const core::ffi::c_void,
            core::mem::size_of::<_IO_STATUS_BLOCK>(),
            core::mem::align_of::<_IO_STATUS_BLOCK>(),
            mode,
        ) {
            return e;
        }
    }

    let status = ObReferenceObjectByHandle(
        FileHandle,
        0,
        IoFileObjectType as _,
        mode,
        &mut FileObject as *mut _ as *mut PVOID,
        core::ptr::null_mut(),
    );
    if status < 0 {
        return status;
    }

    // SAFETY: with_reports joins all APCs before dropping the file lookup count.
    let Some(FileObject) = crate::HANDLE_REFS.adopt(FileObject) else {
        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
    };
    // Compared, never dereferenced: a user pointer needs no probe.
    let req = CancelRequest {
        file: FileObject.as_ptr(),
        iosb: opaque_ptr_const(IoRequestToCancel) as PVOID,
        sync_only: false,
        found: AtomicU32::new(0),
    };
    // Every accepted APC reports on delivery or rundown. Join even
    // when a later allocation or insertion fails.
    with_token::<Passive, _>(|token| {
        token.with_reports(&req, |batch| {
            let process = PsGetCurrentProcess() as PEPROCESS;
            let mut thread = PsGetNextProcessThread(process, core::ptr::null_mut());
            while !thread.is_null() {
                cancel_in_thread(batch, thread);
                thread = PsGetNextProcessThread(process, thread);
            }
        });
    });
    let status = finish(&req, IoStatusBlock, mode);

    drop(FileObject);
    status
}

/// Cancel the synchronous request `ThreadHandle`'s thread is blocked in (any file), or
/// only the one whose IO_STATUS_BLOCK is `IoRequestToCancel`. Needs THREAD_TERMINATE,
/// as on Windows. STATUS_NOT_FOUND when the thread had none.
#[no_mangle]
pub unsafe extern "system" fn NtCancelSynchronousIoFile(
    ThreadHandle: HANDLE,
    IoRequestToCancel: PIO_STATUS_BLOCK,
    IoStatusBlock: PIO_STATUS_BLOCK,
) -> NTSTATUS {
    let ThreadHandle = opaque_ptr(ThreadHandle);
    let IoStatusBlock = opaque_ptr(IoStatusBlock);
    let mode = KeGetPreviousMode();
    let mut Thread: PETHREAD = core::ptr::null_mut();

    if mode != 0 {
        if let Err(e) = probe_user_buffer_write(
            IoStatusBlock as *const core::ffi::c_void,
            core::mem::size_of::<_IO_STATUS_BLOCK>(),
            core::mem::align_of::<_IO_STATUS_BLOCK>(),
            mode,
        ) {
            return e;
        }
    }

    let status = ObReferenceObjectByHandle(
        ThreadHandle,
        THREAD_TERMINATE,
        PsThreadType as _,
        mode,
        &mut Thread as *mut _ as *mut PVOID,
        core::ptr::null_mut(),
    );
    if status < 0 {
        return status;
    }

    // SAFETY: with_reports joins all APCs before dropping the thread lookup count.
    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
    };
    let req = CancelRequest {
        file: core::ptr::null_mut(),
        iosb: opaque_ptr_const(IoRequestToCancel) as PVOID,
        sync_only: true,
        found: AtomicU32::new(0),
    };
    // Every accepted APC reports on delivery or rundown. Join even
    // when a later allocation or insertion fails.
    with_token::<Passive, _>(|token| {
        token.with_reports(&req, |batch| {
            cancel_in_thread(batch, Thread.as_ptr());
        });
    });
    let status = finish(&req, IoStatusBlock, mode);

    drop(Thread);
    status
}
