//! Scoped operations on existing NT locks. The caller identifies a live
//! native lock. The adapter fixes the acquire/release pair and keeps the
//! execution token unavailable to the body until cleanup completes.
//! These locks do not establish Rust aliasing rights over foreign data.
#![deny(unsafe_op_in_unsafe_fn)]

use super::intrusive::List;
use crate::{
    ddk::{self, LIST_ENTRY},
    guards::SpinLockGuard,
    ke,
    token::{CanSpin, RunToken, Waitable},
};
use core::{cell::UnsafeCell, marker::PhantomData, mem::MaybeUninit, pin::pin, ptr::null_mut};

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

    /// Wait for exclusive ownership and run the body exactly once.
    ///
    /// # Safety
    /// Same requirements as [Self::with_resource] with waiting enabled.
    /// Do not leave the critical region or release the resource in the body.
    #[inline]
    pub unsafe fn with_exclusive_resource<R>(
        &mut self,
        resource: ddk::PERESOURCE,
        body: impl FnOnce() -> R,
    ) -> R {
        // SAFETY: this pair includes APC suppression. The entry's return
        // value is a legacy thread pointer, not a success flag.
        unsafe {
            ddk::ExEnterCriticalRegionAndAcquireResourceExclusive(resource);
            scoped(|| ddk::ExReleaseResourceAndLeaveCriticalRegion(resource), body)
        }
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
        // SAFETY: the same resource contract applies. The continuation
        // simply forwards the result without performing any more work.
        unsafe { self.with_resource_then(resource, mode, wait, body, core::convert::identity) }
    }

    /// Run a second phase after unlocking and before restoring normal APCs.
    /// A failed acquire skips both phases. The second phase is a continuation
    /// on normal return, not a destructor or an exception handler.
    ///
    /// # Safety
    /// Follow [Self::with_resource]. Both phases and their destructors must
    /// be legal inside a critical region. No nonlocal exits across the scope.
    /// Anything handed to the continuation must remain valid without the lock.
    #[inline]
    pub unsafe fn with_resource_then<R, T>(
        &mut self,
        resource: ddk::PERESOURCE,
        mode: Mode,
        wait: bool,
        body: impl FnOnce() -> R,
        after_unlock: impl FnOnce(R) -> T,
    ) -> Option<T> {
        // SAFETY: one successful acquisition owns one matching release.
        self.critical(|| unsafe {
            let acquired = match mode {
                Mode::Shared => ddk::ExAcquireResourceSharedLite(resource, u8::from(wait)),
                Mode::Exclusive => ddk::ExAcquireResourceExclusiveLite(resource, u8::from(wait)),
            };
            if acquired == 0 {
                return None;
            }
            let result = scoped(|| ddk::ExReleaseResourceLite(resource), body);
            Some(after_unlock(result))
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

// The native object contains a self-referential wait list. Initialize
// only at its final address, before publishing the protected value.
struct MutexStorage<N, T> {
    native: UnsafeCell<MaybeUninit<N>>,
    data: UnsafeCell<T>,
    state: core::sync::atomic::AtomicU8,
}

impl<N, T> MutexStorage<N, T> {
    const fn new(value: T) -> Self {
        Self {
            native: UnsafeCell::new(MaybeUninit::zeroed()),
            data: UnsafeCell::new(value),
            state: core::sync::atomic::AtomicU8::new(0),
        }
    }

    fn initialize(&'static self, init: impl FnOnce(*mut N, &mut T)) {
        use core::sync::atomic::Ordering;
        assert!(self.state.compare_exchange(0, 1, Ordering::Relaxed, Ordering::Relaxed).is_ok());
        // SAFETY: only the winner can enter here. No acquisition until
        // publication. If the initializer unwinds the state stays at 1.
        init(self.native.get().cast(), unsafe { &mut *self.data.get() });
        self.state.store(2, Ordering::Release);
    }

    fn initialized(&self) -> *mut N {
        assert!(self.state.load(core::sync::atomic::Ordering::Acquire) == 2);
        self.native.get().cast()
    }
}

/// Private, address-stable fast mutex with data inaccessible outside its scope.
pub struct FastMutex<T>(MutexStorage<ddk::FAST_MUTEX, T>);

// SAFETY: initialization has a single winner and publishes the value.
// Subsequent exclusive access is serialized by the same native mutex.
unsafe impl<T: Send> Sync for FastMutex<T> {}

impl<T> FastMutex<T> {
    pub const fn new(value: T) -> Self {
        Self(MutexStorage::new(value))
    }

    /// Initialize once during subsystem startup.
    ///
    /// # Safety
    /// Supply resident storage and a context that permits mutex initialization.
    /// Do not retain pointers to the value or reenter from the initializer.
    pub unsafe fn initialize(&'static self, initialize: impl FnOnce(&mut T)) {
        self.0.initialize(|lock, data| {
            // SAFETY: exclusive initialization at a stable address.
            unsafe { ddk::ExInitializeFastMutex(lock) };
            initialize(data);
        });
    }

    /// # Safety
    /// Follow the ordering and APC_LEVEL restrictions of `with_fast_mutex`.
    /// No recursion or raw accesses that outlive the callback.
    #[inline]
    pub unsafe fn with<L: Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl FnOnce(&mut T) -> R,
    ) -> R {
        // SAFETY: access to the published value is exclusive until release.
        unsafe { token.with_fast_mutex(self.0.initialized(), || body(&mut *self.0.data.get())) }
    }
}

/// A private guarded mutex and its data. Ke suppresses special kernel APCs
/// while held. Callers cannot exchange the mutex or borrow the value unlocked.
pub struct GuardedMutex<T>(MutexStorage<ddk::KGUARDED_MUTEX, T>);

// SAFETY: one exclusive initialization, then a single native mutex
// serializes all temporary access to the transferable value.
unsafe impl<T: Send> Sync for GuardedMutex<T> {}

impl<T> GuardedMutex<T> {
    pub const fn new(value: T) -> Self {
        Self(MutexStorage::new(value))
    }

    /// # Safety
    /// Initialize once during startup in permanent resident storage, at
    /// a level permitting guarded mutex initialization.
    pub unsafe fn initialize(&'static self) {
        self.0.initialize(|lock, _| {
            // SAFETY: exclusive initialization at a stable address.
            unsafe { ddk::KeInitializeGuardedMutex(lock) };
        });
    }

    /// # Safety
    /// Follow the ordering, nonrecursion and guarded region requirements
    /// of `with_guarded_mutex`. Do not retain access to T after release.
    #[inline]
    pub unsafe fn with<L: Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl FnOnce(&mut T) -> R,
    ) -> R {
        // SAFETY: the Ke view names the same initialized native object.
        // The temporary data borrow ends before the adapter releases it.
        unsafe {
            token.with_guarded_mutex(self.0.initialized().cast(), || body(&mut *self.0.data.get()))
        }
    }
}

/// An NT push lock and its private data. Unlike the foreign lock adapter,
/// the acquisition mode fixes the kind of borrow available to the caller.
pub struct PushLock<T> {
    native: UnsafeCell<MaybeUninit<ddk::EX_PUSH_LOCK>>,
    data: UnsafeCell<T>,
}

// SAFETY: writers can replace the value across CPUs (Send). Concurrent
// readers can only share it (Sync). Both paths use the same private lock.
unsafe impl<T: Send + Sync> Sync for PushLock<T> {}

impl<T> PushLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            // ExInitializePushLock sets the entire native word to zero.
            native: UnsafeCell::new(MaybeUninit::zeroed()),
            data: UnsafeCell::new(value),
        }
    }

    /// # Safety
    /// Keep the lock resident and obey push-lock ordering. No recursive
    /// acquisition, upgrade, or callouts illegal in the critical region.
    #[inline]
    pub unsafe fn read<L: Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl FnOnce(&T) -> R,
    ) -> R {
        // SAFETY: the stable initialized word excludes writers until the
        // shared borrow ends. The result is independent of that borrow.
        unsafe {
            token.with_push_lock(self.native.get().cast(), Mode::Shared, || {
                body(&*self.data.get())
            })
        }
    }

    /// # Safety
    /// Same residency, ordering and critical-region rules as `read`.
    #[inline]
    pub unsafe fn write<L: Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl FnOnce(&mut T) -> R,
    ) -> R {
        // SAFETY: no readers or other writers until the borrow ends.
        unsafe {
            token.with_push_lock(self.native.get().cast(), Mode::Exclusive, || {
                body(&mut *self.data.get())
            })
        }
    }
}

/// Fast-mutex counterpart of SpinList for waitable contexts. Keep the
/// self-referential head separate from any replaceable Rust value.
pub struct FastList<Role> {
    lock: FastMutex<()>,
    head: UnsafeCell<LIST_ENTRY>,
    _role: PhantomData<fn(Role) -> Role>,
}

// SAFETY: initialization publishes the sentinel with the mutex. The only
// access thereafter is serialized, and membership may travel across CPUs.
unsafe impl<Role: Send> Sync for FastList<Role> {}

impl<Role> FastList<Role> {
    pub const fn new() -> Self {
        Self {
            lock: FastMutex::new(()),
            head: UnsafeCell::new(LIST_ENTRY {
                Flink: null_mut(),
                Blink: null_mut(),
            }),
            _role: PhantomData,
        }
    }

    /// # Safety
    /// Initialize once during startup in permanent resident storage.
    pub unsafe fn initialize(&'static self) {
        // SAFETY: the mutex initializer excludes both a second initializer
        // and any acquisition before the final head address is published.
        unsafe {
            self.lock.initialize(|_| {
                let head = self.head.get();
                head.write(LIST_ENTRY {
                    Flink: head,
                    Blink: head,
                });
            });
        }
    }

    /// # Safety
    /// Obey fast mutex ordering and APC_LEVEL restrictions, including
    /// nonrecursion. Maintain Detached::adopt's contract across calls.
    pub unsafe fn with<L: Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl for<'a> FnOnce(&mut List<'a, Role>) -> R,
    ) -> R {
        // SAFETY: only this method grants access to the initialized head,
        // and the exclusive list borrow ends before the mutex is released.
        unsafe {
            self.lock
                .with(token, |_| List::with_exclusive(self.head.get(), body))
        }
    }
}
