//! Scoped operations on existing NT locks. The caller identifies a live
//! native lock. The adapter fixes the acquire/release pair and keeps the
//! execution token unavailable to the body until cleanup completes.
//! These locks do not establish Rust aliasing rights over foreign data.
#![deny(unsafe_op_in_unsafe_fn)]

use crate::{
    ddk,
    guards::SpinLockGuard,
    ke,
    token::{CanSpin, RunToken, Waitable},
};
use core::{marker::PhantomData, mem::MaybeUninit, pin::pin};

#[derive(Clone, Copy)]
pub enum Mode {
    Shared,
    Exclusive,
}

// Only the adapter owns the cleanup. The body cannot drop, forget or
// transfer it. Keep the callback type concrete to preserve native ABIs.
struct OnExit<F: FnOnce()>(Option<F>, PhantomData<*mut ()>);

impl<F: FnOnce()> Drop for OnExit<F> {
    #[inline]
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}

#[inline]
fn scoped<R>(release: impl FnOnce(), body: impl FnOnce() -> R) -> R {
    let _guard = OnExit(Some(release), PhantomData);
    body()
}

impl<L: Waitable> RunToken<'_, L> {
    // Only the push and resource adapters use this. The inner scope
    // releases its lock before the outer leave can deliver a normal APC.
    #[inline]
    fn critical<R>(&mut self, body: impl FnOnce() -> R) -> R {
        // SAFETY: the token supplies thread context at IRQL <= APC_LEVEL.
        // Each entry is paired with exactly one leave, even when nested.
        unsafe {
            ddk::KeEnterCriticalRegion();
            scoped(|| ddk::KeLeaveCriticalRegion(), body)
        }
    }

    /// Hold a push lock with normal kernel APCs disabled.
    ///
    /// # Safety
    /// Supply an initialized, resident push lock live for the scope. Respect
    /// lock order. No recursive entry, manual release or mode conversion.
    /// The body and its destructors must be legal in this critical region.
    #[inline]
    pub unsafe fn with_push_lock<R>(
        &mut self,
        lock: ddk::PEX_PUSH_LOCK,
        mode: Mode,
        body: impl FnOnce() -> R,
    ) -> R {
        // SAFETY: the caller supplies the lock. Matching the mode once
        // fixes the release operation before entering the body.
        self.critical(|| unsafe {
            match mode {
                Mode::Shared => {
                    ddk::ExAcquirePushLockShared(lock);
                    scoped(|| ddk::ExReleasePushLockShared(lock), body)
                }
                Mode::Exclusive => {
                    ddk::ExAcquirePushLockExclusive(lock);
                    scoped(|| ddk::ExReleasePushLockExclusive(lock), body)
                }
            }
        })
    }

    /// Hold one executive resource acquisition. A failed acquire skips
    /// both the body and release, but still leaves the critical region.
    ///
    /// # Safety
    /// Supply a live initialized resource, legal acquisition order and a
    /// thread allowed to wait if requested. Keep ownership on this thread.
    /// No manual release, conversion or owner transfer in the body.
    #[inline]
    pub unsafe fn with_resource<R>(
        &mut self,
        resource: ddk::PERESOURCE,
        mode: Mode,
        wait: bool,
        body: impl FnOnce() -> R,
    ) -> Option<R> {
        // SAFETY: one successful acquisition owns one matching release.
        self.critical(|| unsafe {
            let acquired = match mode {
                Mode::Shared => ddk::ExAcquireResourceSharedLite(resource, u8::from(wait)),
                Mode::Exclusive => ddk::ExAcquireResourceExclusiveLite(resource, u8::from(wait)),
            };
            if acquired == 0 {
                return None;
            }
            Some(scoped(|| ddk::ExReleaseResourceLite(resource), body))
        })
    }

    /// Hold a fast mutex at APC_LEVEL, restoring the entry IRQL on exit.
    ///
    /// # Safety
    /// The mutex must be live, initialized, resident and available for
    /// nonrecursive acquisition in this order. Keep the body legal at
    /// APC_LEVEL and leave release to this scope.
    #[inline]
    pub unsafe fn with_fast_mutex<R>(
        &mut self,
        mutex: ddk::PFAST_MUTEX,
        body: impl FnOnce() -> R,
    ) -> R {
        // SAFETY: the regular acquire/release pair owns the IRQL transition.
        unsafe {
            ddk::ExAcquireFastMutex(mutex);
            scoped(|| ddk::ExReleaseFastMutex(mutex), body)
        }
    }

    /// Hold a guarded mutex with special APCs disabled by the native pair.
    ///
    /// # Safety
    /// The mutex must be live, initialized, resident and available for
    /// nonrecursive acquisition in this order. Keep the body legal in a
    /// guarded region and leave release to this scope.
    #[inline]
    pub unsafe fn with_guarded_mutex<R>(
        &mut self,
        mutex: ke::PKGUARDED_MUTEX,
        body: impl FnOnce() -> R,
    ) -> R {
        // SAFETY: Ke owns the paired guarded-region entry and exit.
        unsafe {
            ke::KeAcquireGuardedMutex(mutex);
            scoped(|| ke::KeReleaseGuardedMutex(mutex), body)
        }
    }
}

impl<L: CanSpin> RunToken<'_, L> {
    /// Scope a foreign ordinary spin lock and restore the previous IRQL.
    ///
    /// # Safety
    /// Use only a live resident plain spin lock, in the correct order.
    /// No recursion, waits, manual release or pageable code/data in the body.
    #[inline]
    pub unsafe fn with_spin_lock<R>(
        &mut self,
        lock: ke::PKSPIN_LOCK,
        body: impl FnOnce() -> R,
    ) -> R {
        // SAFETY: the caller establishes the native guard's preconditions.
        let _guard = unsafe { SpinLockGuard::acquire(lock) };
        body()
    }

    /// Scope an in-stack queued spin lock with its own stable queue handle.
    ///
    /// # Safety
    /// Use only a live resident lock acquired exclusively through the queued
    /// protocol, in the correct order. No recursion, manual release, waits
    /// or pageable code/data in the body. This is the raise-to-DISPATCH API.
    #[inline]
    pub unsafe fn with_queued_spin_lock<R>(
        &mut self,
        lock: ddk::PKSPIN_LOCK,
        body: impl FnOnce() -> R,
    ) -> R {
        let mut storage = pin!(MaybeUninit::<ddk::KLOCK_QUEUE_HANDLE>::zeroed());
        let handle = storage.as_mut().get_mut().as_mut_ptr();
        // SAFETY: the native acquire initializes this stack node and can
        // publish its address. No new borrow or move of the node occurs
        // before release, which uses the exact pointer passed to acquire.
        unsafe {
            ddk::KeAcquireInStackQueuedSpinLock(lock, handle);
            scoped(|| ddk::KeReleaseInStackQueuedSpinLock(handle), body)
        }
    }
}
