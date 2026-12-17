//! Scoped access to data protected by a native kernel spin lock.
use core::cell::UnsafeCell;

/// A zero-initialized NT spin lock and the value protected by that lock.
/// The native guard is private to `with`. A callback can neither forget the
/// guard nor keep a borrow of the value after IRQL is restored.
pub struct SpinLock<T> {
    word: UnsafeCell<usize>,
    data: UnsafeCell<T>,
}

// SAFETY: access requires exclusive ownership or the native lock. Serial
// access can move a value between threads, so the payload must be Send.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            word: UnsafeCell::new(0),
            data: UnsafeCell::new(value),
        }
    }

    /// Borrow the execution token for the entire raised-IRQL scope.
    /// The callback gets only the protected data. Its result must outlive
    /// the borrow independently. The guard restores the incoming IRQL before
    /// the caller can use the token or the result again.
    ///
    /// # Safety
    /// Use the same native lock protocol on every access. `acquire` must
    /// serialize access to this word with acquire/release ordering, raise to
    /// DISPATCH_LEVEL and return a guard that unlocks and restores IRQL on
    /// drop. Neither the word nor the token may escape the operation.
    /// The caller must be in a legal context for acquisition, respect lock
    /// order and ensure the lock and everything accessed by the callback
    /// (including destructors) are resident and legal at DISPATCH_LEVEL.
    /// No blocking, reentry, change of execution context or recursive lock.
    #[inline]
    pub unsafe fn with<'ctx, C, G, R>(
        &self,
        token: &'ctx mut C,
        acquire: unsafe fn(&'ctx mut C, *mut usize) -> G,
        body: impl FnOnce(&mut T) -> R,
    ) -> R {
        // SAFETY: the adapter holds the native lock exclusively until drop.
        let _guard = unsafe { acquire(token, self.word.get()) };
        // SAFETY: no other access can overlap. R is independent of the
        // temporary borrow and the callback cannot release the guard.
        body(unsafe { &mut *self.data.get() })
    }
}
