//! One cancel routine, one private spin lock, one in-flight operation
//! per IRP. The queue owns membership. The cancel-slot exchange decides
//! completion. An independent timer may still own the context allocation.
use super::{current, ddk, finish};
use crate::{
    constants::{STATUS_CANCELLED, STATUS_INVALID_PARAMETER},
    inline::tier1::{IoMarkIrpPending, IoSetCancelRoutine},
    intrusive::{Detached, List},
    token::{AtMostDispatch, CanSpin, RunToken},
};
use core::{marker::PhantomData, mem::offset_of, ptr::null_mut};

/// Projection of the timer's attachment to the current request.
///
/// # Safety
/// Return the same aligned, writable PIRP slot within every live context
/// without reading it or unwinding. Reserve the slot for this queue.
/// The timer must consult it under the queue lock before touching an IRP.
pub unsafe trait CancelContext: Sized {
    /// # Safety
    /// Pass a live context of this type under its owning queue lock.
    unsafe fn request_slot(context: *mut Self) -> *mut ddk::PIRP;
}

#[repr(C)]
pub struct CancelQueue<C> {
    head: ddk::LIST_ENTRY,
    lock: ddk::KSPIN_LOCK,
    _context: PhantomData<*mut C>,
}

struct Waiting<C>(PhantomData<*mut C>);
struct Deferred;

pub struct LockedQueue<'borrow, 'scope, C> {
    queue: *mut CancelQueue<C>,
    list: &'borrow mut List<'scope, Waiting<C>>,
}

/// Sole terminal right, never a reference to the whole IRP.
#[must_use]
pub struct Completion(ddk::PIRP);

impl Completion {
    /// # Safety
    /// Complete outside all spin locks at a legal IRQL. Supply a terminal
    /// status with no output and the device's priority boost.
    pub unsafe fn complete(self, status: i32, boost: i8) {
        // SAFETY: no other path acquired the terminal right.
        unsafe {
            finish(self.0, status, 0, boost);
        }
    }

    /// # Safety
    /// The caller exclusively owns an initialized deferred IRP list.
    /// Supply a terminal status with no output. Drain exactly once after
    /// releasing all locks. Keep the head in place until then.
    pub unsafe fn defer(self, head: ddk::PLIST_ENTRY, status: i32) {
        // SAFETY: both the waiting membership and cancel slot are gone.
        unsafe {
            (*self.0).IoStatus.Information = 0;
            (*self.0).IoStatus.__bindgen_anon_1.Status = status;
            let node = Detached::<Deferred>::adopt(link(self.0));
            List::with_exclusive(head, |list| list.push_back(node));
        }
    }
}

unsafe fn link(irp: ddk::PIRP) -> ddk::PLIST_ENTRY {
    // SAFETY: this queue reserves the overlay's ListEntry through detach.
    unsafe { &raw mut (*irp).Tail.Overlay.__bindgen_anon_2.ListEntry }
}

unsafe fn record(link: ddk::PLIST_ENTRY) -> ddk::PIRP {
    // SAFETY: only non-sentinel links issued by link() enter this list.
    unsafe {
        link.cast::<u8>()
            .sub(offset_of!(
                ddk::_IRP,
                Tail.Overlay.__bindgen_anon_2.ListEntry
            ))
            .cast()
    }
}

unsafe fn slots(irp: ddk::PIRP) -> *mut ddk::PVOID {
    // SAFETY: slots 0 (queue) and 1 (attachment) are driver-owned.
    unsafe {
        (&raw mut (*irp)
            .Tail
            .Overlay
            .__bindgen_anon_1
            .__bindgen_anon_1
            .DriverContext)
            .cast()
    }
}

impl<C: CancelContext> CancelQueue<C> {
    /// # Safety
    /// Fresh, exclusive queue storage at its final resident address.
    /// All users must finish before destroying or moving it.
    pub unsafe fn initialize(queue: *mut Self) {
        // SAFETY: initialize the sentinel in place before publication.
        unsafe {
            let head = &raw mut (*queue).head;
            (*head).Flink = head;
            (*head).Blink = head;
            crate::inline::ke::KeInitializeSpinLock((&raw mut (*queue).lock).cast());
        }
    }

    /// # Safety
    /// Use only an initialized, resident queue. Respect the lock order
    /// (private lock then cancel lock). The body and all destructors it
    /// runs must be legal at DISPATCH_LEVEL. No reentry, waits or unwind.
    pub unsafe fn with<L: CanSpin, R>(
        queue: *mut Self,
        token: &mut RunToken<'_, L>,
        body: impl FnOnce(&mut LockedQueue<'_, '_, C>) -> R,
    ) -> R {
        // SAFETY: the raw head never escapes and all access uses this lock.
        unsafe {
            token.with_spin_lock((&raw mut (*queue).lock).cast(), || {
                List::with_exclusive(&raw mut (*queue).head, |list| {
                    body(&mut LockedQueue { queue, list })
                })
            })
        }
    }

    /// Enter only as the registered DRIVER_CANCEL. If a competing path
    /// detached the context already, it owns context cleanup but the
    /// cancel routine still owns completion.
    ///
    /// # Safety
    /// IoCancelIrp transferred the cancel lock and terminal right for a
    /// request submitted to this exact queue type. Meet with()'s callback
    /// rules. Stop every remaining context access to the IRP before return.
    /// The upper bound holds both at entry and after cancel-lock release.
    pub unsafe fn cancelled<R>(
        token: &mut RunToken<'_, AtMostDispatch>,
        irp: ddk::PIRP,
        cleanup: impl FnOnce(*mut C) -> R,
    ) -> (Completion, Option<R>) {
        // SAFETY: slot zero is immutable until completion. Never wait on
        // the private lock while holding the system cancel lock.
        unsafe {
            ddk::IoReleaseCancelSpinLock((*irp).CancelIrql);
            let queue = (*slots(irp)).cast::<Self>();
            let result = Self::with(queue, token, |locked| {
                let context = (*slots(irp).add(1)).cast::<C>();
                if context.is_null() {
                    return None;
                }
                locked.detach(irp, context);
                Some(cleanup(context))
            });
            (Completion(irp), result)
        }
    }
}

impl<C: CancelContext> LockedQueue<'_, '_, C> {
    /// # Safety
    /// Supply a uniquely owned current IRP with no cancel routine and a
    /// detached overlay link. Reserve DriverContext[0..2] for this queue.
    /// Provide an initialized AssociatedIrp.SystemBuffer slot. The fresh
    /// resident context must stay live until detached or expiry. On
    /// success finish publishing its timer before unlocking. The non-null
    /// driver routine must enter CancelQueue::cancelled. On error ownership
    /// stays with the caller, without marking pending or arming anything.
    pub unsafe fn enqueue(
        &mut self,
        irp: ddk::PIRP,
        context: *mut C,
        cancel: ddk::PDRIVER_CANCEL,
    ) -> Result<(), i32> {
        // SAFETY: validate before publishing, then serialize the read of
        // Cancel with IoCancelIrp's write under the system cancel lock.
        unsafe {
            if context.is_null() || cancel.is_none() || current(irp).is_none() {
                return Err(STATUS_INVALID_PARAMETER);
            }
            let mut old = 0;
            ddk::IoAcquireCancelSpinLock(&mut old);
            if (*irp).Cancel != 0 {
                ddk::IoReleaseCancelSpinLock(old);
                return Err(STATUS_CANCELLED);
            }
            *C::request_slot(context) = irp;
            *slots(irp) = self.queue.cast();
            *slots(irp).add(1) = context.cast();
            IoMarkIrpPending(irp);
            self.list.push_back(Detached::adopt(link(irp)));
            IoSetCancelRoutine(irp, cancel);
            ddk::IoReleaseCancelSpinLock(old);
            Ok(())
        }
    }

    unsafe fn detach(&mut self, irp: ddk::PIRP, context: *mut C) {
        // SAFETY: enqueue installs both slots with membership. The only
        // removers clear slot 1 under this same lock. No linear search
        // through other waiters is needed on cancellation or timeout.
        unsafe {
            assert!(*slots(irp) == self.queue.cast());
            assert!(!context.is_null() && *slots(irp).add(1) == context.cast());
            let _ticket = self.list.unlink_member(link(irp));
            *slots(irp).add(1) = null_mut();
            *C::request_slot(context) = null_mut();
        }
    }

    /// # Safety
    /// Supply this queue's live expired context. Dispose of it after
    /// leaving the lock. A detached timer never follows a stale IRP.
    pub unsafe fn expire(&mut self, context: *mut C) -> Option<Completion> {
        // SAFETY: a missing routine means IoCancelIrp has already claimed it.
        unsafe {
            let irp = *C::request_slot(context);
            if irp.is_null() {
                return None;
            }
            self.detach(irp, context);
            disarm(irp)
        }
    }

    /// The predicate sees only context and system-buffer addresses.
    /// Cleanup always runs on a match, even when cancellation owns the IRP.
    pub fn extract_if(
        &mut self,
        mut select: impl FnMut(*mut C, ddk::PVOID) -> bool,
        mut removed: impl FnMut(*mut C, Option<Completion>),
    ) {
        // SAFETY: only enqueue creates members. Slot 1 remains live until
        // unlink. If cancellation won, it cannot complete until we unlock.
        unsafe {
            self.list.extract_if(
                |view| {
                    let irp = record(view.as_ptr());
                    select(
                        (*slots(irp).add(1)).cast(),
                        (*irp).AssociatedIrp.SystemBuffer,
                    )
                },
                |ticket| {
                    let irp = record(ticket.into_raw());
                    let context = slots(irp).add(1).replace(null_mut()).cast::<C>();
                    *C::request_slot(context) = null_mut();
                    removed(context, disarm(irp));
                },
            )
        }
    }
}

unsafe fn disarm(irp: ddk::PIRP) -> Option<Completion> {
    // SAFETY: one atomic exchange competes with IoCancelIrp. Queue
    // membership alone never confers permission to complete.
    unsafe { IoSetCancelRoutine(irp, None).map(|_| Completion(irp)) }
}

/// Drain a private FIFO of terminal IRPs with prepared status blocks.
/// Each completion can immediately recycle the entire enclosing packet.
///
/// # Safety
/// Supply an initialized, exclusively owned list of completable IRPs
/// linked by Tail.Overlay.ListEntry, with cancel ownership resolved and
/// no other consumers. Keep the sentinel fixed. No spin lock or reentry
/// into this list, including by callbacks invoked during completion.
pub unsafe fn complete_deferred(head: ddk::PLIST_ENTRY, boost: i8) {
    // SAFETY: extract_if unlinks before calling the consumer and never
    // revisits the old link. Preserve each producer's status and count.
    unsafe {
        List::<Deferred>::with_exclusive(head, |list| {
            list.extract_if(
                |_| true,
                |ticket| {
                    crate::driver_ddk::IoCompleteRequest(record(ticket.into_raw()), boost);
                },
            );
        });
    }
}
