//! Kernel-only, indefinite, non-alertable waits. Wait=true signal-and-wait
//! pairs and alertable user waits have different contracts.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::{
    ddk,
    token::{wait_for, RunToken, Waitable},
};
use core::{
    cell::UnsafeCell,
    marker::PhantomPinned,
    mem::MaybeUninit,
    pin::pin,
    ptr::null_mut,
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acquisition {
    Normal,
    Abandoned,
}

enum Release {
    Mutant(ddk::PKMUTANT),
    Permit(ddk::PKSEMAPHORE),
}

impl Drop for Release {
    fn drop(&mut self) {
        // SAFETY: constructed only after acquisition, on the acquiring
        // thread. Nothing transfers the release obligation to the body.
        unsafe {
            match *self {
                Self::Mutant(p) => {
                    ddk::KeReleaseMutex(p, 0);
                }
                Self::Permit(p) => {
                    ddk::KeReleaseSemaphore(p, 0, 1, 0);
                }
            }
        }
    }
}

impl<L: Waitable> RunToken<'_, L> {
    /// # Safety
    /// The event is initialized, resident and stable through the wait.
    /// Blocking in thread context is legal. The producer can run.
    pub unsafe fn wait_event<R>(
        self,
        event: ddk::PKEVENT,
        resume: impl for<'a> FnOnce(RunToken<'a, L>) -> R,
    ) -> R {
        // SAFETY: no timeout, alerts or user-mode stack swapping.
        unsafe {
            wait_for(self, event.cast(), 0, 0, 0, null_mut(), |next, status| {
                assert!(status == 0);
                resume(next)
            })
        }
    }

    /// # Safety
    /// Supply a stable, resident initialized mutant (including KMUTEX).
    /// Obey wait, recursion and lock order rules. The body must leave
    /// ownership, IRQL and thread intact and handle abandoned state.
    pub unsafe fn with_mutant<R>(
        self,
        p: ddk::PKMUTANT,
        body: impl for<'a> FnOnce(RunToken<'a, L>, Acquisition) -> R,
    ) -> R {
        // SAFETY: either wait result below transfers one acquisition.
        unsafe {
            wait_for(self, p.cast(), 0, 0, 0, null_mut(), |next, status| {
                let how = match status {
                    0 => Acquisition::Normal,
                    0x80 => Acquisition::Abandoned, // STATUS_ABANDONED_WAIT_0
                    _ => panic!("unexpected kernel mutant wait result"),
                };
                let _release = Release::Mutant(p);
                body(next, how)
            })
        }
    }

    /// # Safety
    /// The live resident semaphore represents fungible permits. Blocking
    /// is legal and no other path returns this permit or overfills it.
    /// Restore the entry IRQL before leaving the body.
    pub unsafe fn with_permit<R>(
        self,
        p: ddk::PKSEMAPHORE,
        body: impl for<'a> FnOnce(RunToken<'a, L>) -> R,
    ) -> R {
        // SAFETY: exactly one permit acquired and returned in the scope.
        unsafe {
            wait_for(self, p.cast(), 0, 0, 0, null_mut(), |next, status| {
                assert!(status == 0);
                let _release = Release::Permit(p);
                body(next)
            })
        }
    }

    /// Keep a stack event and its shared request in place until all
    /// asynchronous owners have returned. Drop also joins on early exit.
    ///
    /// # Safety
    /// Thread context must allow a kernel wait. No user-mode wait or
    /// stack swap while reports exist. Each report must terminate and
    /// must be able to do so independently of the issuing thread.
    pub unsafe fn with_reports<T: Sync, R>(
        self,
        data: &T,
        issue: impl FnOnce(&Batch<'_, T>) -> R,
    ) -> R {
        let state = pin!(State {
            event: UnsafeCell::new(MaybeUninit::zeroed()),
            count: AtomicUsize::new(1),
            _pin: PhantomPinned,
        });
        // SAFETY: initialize the self-linked list at its final address.
        unsafe {
            ddk::KeInitializeEvent(
                state.event.get().cast(),
                ddk::_EVENT_TYPE_NotificationEvent,
                0,
            )
        };
        let batch = Batch {
            state: &state,
            data,
        };
        let mut join = Join {
            state: &state,
            token: Some(self),
        };
        let result = issue(&batch);
        join.finish();
        result
    }
}

struct State {
    event: UnsafeCell<MaybeUninit<ddk::_KEVENT>>,
    count: AtomicUsize,
    _pin: PhantomPinned,
}

struct Join<'a, 'b, L: Waitable> {
    state: &'a State,
    token: Option<RunToken<'b, L>>,
}

impl<L: Waitable> Drop for Join<'_, '_, L> {
    fn drop(&mut self) {
        self.finish();
    }
}

impl<L: Waitable> Join<'_, '_, L> {
    fn finish(&mut self) {
        // Completion and the unwind path share the same one-shot hold.
        let Some(token) = self.token.take() else {
            return;
        };
        // Issuer holds one count so inline completion cannot signal early.
        if self.state.count.fetch_sub(1, Ordering::AcqRel) != 1 {
            // SAFETY: the event outlives this guard. Only the final report
            // signals. KE finishes its event accesses before wait returns.
            unsafe { token.wait_event(self.state.event.get().cast(), |_| ()) }
        }
        assert!(self.state.count.load(Ordering::Acquire) == 0);
    }
}

pub struct Batch<'a, T: Sync> {
    state: &'a State,
    data: &'a T,
}

impl<T: Sync> Batch<'_, T> {
    pub fn data(&self) -> &T {
        self.data
    }

    /// Return None on count exhaustion. Never publish a callback without
    /// first acquiring a report for it.
    ///
    /// # Safety
    /// Drop exactly once by DISPATCH_LEVEL or below, including on queue
    /// refusal and rundown. Do not leave a report with the joining thread.
    pub unsafe fn try_report(&self) -> Option<Report<T>> {
        self.state
            .count
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .ok()?;
        Some(Report {
            state: self.state,
            data: self.data,
        })
    }
}

/// Access to the request ends with the report. No public constructor.
#[must_use]
pub struct Report<T: Sync> {
    state: *const State,
    data: *const T,
}

// SAFETY: the join protects both pointers. Only the atomic count and
// synchronized KE event are mutable. Shared data access requires Sync.
unsafe impl<T: Sync> Send for Report<T> {}

impl<T: Sync> Report<T> {
    pub fn data(&self) -> &T {
        // SAFETY: a live report holds the issuer in scope.
        unsafe { &*self.data }
    }
}

impl<T: Sync> Drop for Report<T> {
    fn drop(&mut self) {
        // SAFETY: this count holds the pinned storage. No access after
        // decrement except the final notification while the issuer waits.
        unsafe {
            let state = &*self.state;
            if state.count.fetch_sub(1, Ordering::AcqRel) == 1 {
                ddk::KeSetEvent(state.event.get().cast(), 0, 0);
            }
        }
    }
}

// A single in-flight delayed work item. Unlike a detached Callback, its
// closure may borrow caller storage because the issuer cannot return until
// the notification event joins delivery.
struct Work<F, R> {
    item: MaybeUninit<ddk::_WORK_QUEUE_ITEM>,
    event: MaybeUninit<ddk::_KEVENT>,
    task: core::mem::ManuallyDrop<F>,
    result: MaybeUninit<R>,
    _pin: PhantomPinned,
}

use crate::token::{with_token, Passive};

unsafe extern "system" fn deliver<F, R>(context: *mut core::ffi::c_void)
where
    F: for<'a> FnOnce(RunToken<'a, Passive>) -> R + Send,
    R: Send,
{
    let work = context.cast::<Work<F, R>>();
    // SAFETY: the queue hands this item to one worker at PASSIVE_LEVEL.
    // Move the task out once. No access to the caller after signaling.
    unsafe {
        let task = core::mem::ManuallyDrop::take(&mut (*work).task);
        let result = with_token::<Passive, _>(task);
        (*work).result.write(result);
        ddk::KeSetEvent((&raw mut (*work).event).cast::<ddk::_KEVENT>(), 0, 0);
    }
}

impl RunToken<'_, Passive> {
    /// Run on the delayed system queue and synchronously join one result.
    ///
    /// # Safety
    /// Require an initialized queue that accepts and runs this item once,
    /// snapshots the routine and argument before calling, and makes no
    /// later item accesses. A non-alertable kernel wait must be legal.
    /// Keep the caller's stack resident. The task, captures and result
    /// must be small enough for the kernel stacks and valid in the system
    /// process. The task must not unwind or depend on the blocked issuer.
    pub unsafe fn join_delayed<F, R>(self, task: F) -> R
    where
        F: for<'a> FnOnce(RunToken<'a, Passive>) -> R + Send,
        R: Send,
    {
        let storage = pin!(UnsafeCell::new(Work::<F, R> {
            item: MaybeUninit::zeroed(),
            event: MaybeUninit::zeroed(),
            task: core::mem::ManuallyDrop::new(task),
            result: MaybeUninit::uninit(),
            _pin: PhantomPinned,
        }));
        let work = storage.get();
        // SAFETY: initialize at the final address. Until the wait returns,
        // only the worker touches the task and result. A notification
        // that arrives before the wait remains signaled.
        unsafe {
            let item = (&raw mut (*work).item).cast::<ddk::_WORK_QUEUE_ITEM>();
            let event = (&raw mut (*work).event).cast::<ddk::_KEVENT>();
            ddk::KeInitializeEvent(event, ddk::_EVENT_TYPE_NotificationEvent, 0);
            (*item).WorkerRoutine = Some(deliver::<F, R>);
            (*item).Parameter = work.cast();
            ddk::ExQueueWorkItem(item, ddk::_WORK_QUEUE_TYPE_DelayedWorkQueue);
            self.wait_event(event, |_| (*work).result.assume_init_read())
        }
    }
}
