//! Thread-local native lifetimes. An owned reference neither freezes
//! the referent nor gives exclusive access to it.
#![deny(unsafe_op_in_unsafe_fn)]
use core::{marker::PhantomData, ptr::NonNull};

#[must_use]
pub(crate) struct LocalOwner<T> {
    object: NonNull<T>,
    release: unsafe fn(*mut T),
}

impl<T> LocalOwner<T> {
    /// # Safety
    /// Non-null transfers one native acquisition. The matching release
    /// must be legal on this thread until drop. Do not release separately
    /// or change the execution context required by the native destructor.
    pub(crate) unsafe fn claim(object: *mut T, release: unsafe fn(*mut T)) -> Option<Self> {
        Some(Self {
            object: NonNull::new(object)?,
            release,
        })
    }
    pub(crate) fn raw(&self) -> *mut T {
        self.object.as_ptr()
    }
}

impl<T> Drop for LocalOwner<T> {
    fn drop(&mut self) {
        // SAFETY: claim transferred this one acquisition. No clone or detach.
        unsafe { (self.release)(self.raw()) }
    }
}

/// The original window is kept allocated. Its handle may no longer resolve
/// to it. A fresh lookup under USER is the only way back to the object.
pub(crate) struct WindowTicket<'a, T, H> {
    original: NonNull<T>,
    handle: H,
    _entry: PhantomData<&'a mut ()>,
}

impl<T, H: Copy> WindowTicket<'_, T, H> {
    /// # Safety
    /// Hold USER exclusively. Supply the native typed lookup, including
    /// destruction checks. The raw result expires at the next callout.
    pub(crate) unsafe fn revalidate(&self, lookup: unsafe fn(H) -> *mut T) -> Option<NonNull<T>> {
        // SAFETY: the caller has regained USER. Compare identity without
        // loading anything from the old pointer.
        let now = unsafe { lookup(self.handle) };
        (now == self.original.as_ptr()).then_some(self.original)
    }
}

/// # Safety
/// Hold USER on this GUI thread. The non-null window must belong to this
/// handle. Push links the supplied stack entry and takes a reference. Pop
/// removes the same entry and releases it. Nested calls must balance their
/// references, and return holding USER. Thread teardown owns abandoned
/// entries only when the call never returns.
pub(crate) unsafe fn with_window<T, H, E, R>(
    handle: H,
    object: NonNull<T>,
    mut entry: E,
    push: unsafe fn(*mut T, *mut E),
    pop: unsafe fn(*mut T),
    body: impl for<'a> FnOnce(WindowTicket<'a, T, H>) -> R,
) -> R {
    // SAFETY: keep entry in this frame without moving it or forming a
    // Rust reference to it while the thread's native list points into it.
    unsafe { push(object.as_ptr(), &raw mut entry) };
    let _hold = LocalOwner {
        object,
        release: pop,
    };
    body(WindowTicket {
        original: object,
        handle,
        _entry: PhantomData,
    })
}

/// Pair leaving USER with re-entry and restoration on all returning paths.
/// The caller supplies the native operations and the body runs unlocked.
pub(crate) fn outside_user<R>(
    leave: impl FnOnce(),
    resume: impl FnOnce(),
    call: impl FnOnce() -> R,
) -> R {
    struct Resume<F: FnOnce()>(Option<F>);
    impl<F: FnOnce()> Drop for Resume<F> {
        fn drop(&mut self) {
            if let Some(f) = self.0.take() {
                f()
            }
        }
    }
    leave();
    let _resume = Resume(Some(resume));
    call()
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CallbackSize {
    pub(crate) bytes: kernel_safety::ByteLen,
    pub(crate) payload: Option<usize>,
}

impl CallbackSize {
    pub(crate) fn new(header: usize, overhead: usize, payload: i32) -> Option<Self> {
        let payload = match payload {
            -1 => None,
            n => Some(usize::try_from(n).ok()?),
        };
        let bytes =
            kernel_safety::ByteLen::new(header)?.checked_add(payload.unwrap_or_default())?;
        // The allocation includes a private prefix outside the callback ABI.
        let _allocation = bytes.checked_add(overhead)?;
        bytes.as_u32()?;
        Some(Self { bytes, payload })
    }
}

/// Read the leading BOOL from a private IME reply. Keep the native record
/// opaque, including any alignment padding ahead of it.
pub(crate) fn ime_result(bytes: &[u8], offset: usize, len: usize) -> Option<(i32, &[u8])> {
    let ret = i32::from_ne_bytes(*bytes.first_chunk()?);
    if ret == 0 {
        return None;
    }
    Some((ret, bytes.get(offset..)?.get(..len)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    #[test]
    fn partial_surface_pair_releases_before_bitmap() {
        struct Item<'a>(&'a Cell<u32>, u32);
        unsafe fn release(p: *mut Item<'_>) {
            // SAFETY: test owners borrow the stack entries until scope exit.
            unsafe { (*p).0.set((*p).0.get() * 10 + (*p).1) };
        }
        for missing in 0..=3 {
            let order = Cell::new(0);
            let mut bitmap = Item(&order, 1);
            let mut dest = Item(&order, 2);
            let mut source = Item(&order, 3);
            // SAFETY: each successful claim represents one local acquisition.
            unsafe {
                let _bitmap_owner = LocalOwner::claim(&raw mut bitmap, release);
                let _dst = LocalOwner::claim(
                    if missing & 1 != 0 {
                        core::ptr::null_mut()
                    } else {
                        &raw mut dest
                    },
                    release,
                );
                let _src = LocalOwner::claim(
                    if missing & 2 != 0 {
                        core::ptr::null_mut()
                    } else {
                        &raw mut source
                    },
                    release,
                );
            }
            assert_eq!(order.get(), [321, 31, 21, 1][missing]);
        }
    }

    #[test]
    fn nested_calls_restore_and_reject_replacement() {
        struct Obj {
            top: *mut u8,
            refs: i32,
        }
        unsafe fn push(p: *mut Obj, slot: *mut u8) {
            // SAFETY: with_window lends a stable slot until pop.
            unsafe {
                (*p).top = slot;
                (*p).refs += 1;
            }
        }
        unsafe fn pop(p: *mut Obj) {
            // SAFETY: the linked slot must still exist at release.
            unsafe {
                assert_eq!(*(*p).top, 19);
                (*p).refs -= 1;
            }
        }
        unsafe fn lookup(slot: *mut *mut Obj) -> *mut Obj {
            // SAFETY: current is live throughout the enclosing scope.
            unsafe { *slot }
        }
        let mut a = Obj {
            top: core::ptr::null_mut(),
            refs: 0,
        };
        let mut b = Obj {
            top: core::ptr::null_mut(),
            refs: 0,
        };
        let p = &raw mut a;
        let mut current = p;
        let slot = &raw mut current;
        let depth = Cell::new(0);
        // SAFETY: a lives across both simulated transitions.
        unsafe {
            with_window(slot, NonNull::new_unchecked(p), 19, push, pop, |ticket| {
                assert!(ticket.revalidate(lookup).is_some());
                let failed = outside_user(
                    || depth.set(1),
                    || depth.set(0),
                    || {
                        outside_user(
                            || depth.set(2),
                            || depth.set(1),
                            || {
                                assert_eq!((*p).refs, 1);
                                *slot = &raw mut b;
                                false
                            },
                        )
                    },
                );
                assert!(!failed && depth.get() == 0);
                assert!(ticket.revalidate(lookup).is_none());
                *slot = core::ptr::null_mut();
                assert!(ticket.revalidate(lookup).is_none());
            });
        }
        assert_eq!(a.refs, 0);
    }

    #[test]
    fn ime_publishes_only_a_complete_successful_record() {
        let mut bytes = [0u8; 12];
        bytes[8..].copy_from_slice(&[1, 2, 3, 4]);
        assert_eq!(ime_result(&bytes, 8, 4), None);
        bytes[..4].copy_from_slice(&(-1i32).to_ne_bytes());
        assert_eq!(ime_result(&bytes, 8, 4), Some((-1, &bytes[8..])));
        assert_eq!(ime_result(&bytes[..11], 8, 4), None);
        assert_eq!(ime_result(&bytes[..3], 8, 4), None);
    }

    #[test]
    fn callback_extent_and_short_return() {
        assert!(CallbackSize::new(64, 16, -2).is_none());
        assert!(CallbackSize::new(usize::MAX, 16, 1).is_none());
        for n in [-1, 0, 7] {
            let Some(s) = CallbackSize::new(64, 16, n) else {
                panic!()
            };
            assert_eq!(s.payload.is_none(), n == -1);
            let len = s.bytes.as_u32().unwrap();
            let prefix = kernel_safety::ReplySize::Prefix(s.bytes);
            assert!(prefix.checked_len(len - 1).is_err());
            assert_eq!(prefix.checked_len(len), Ok(len));
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn callback_extent() {
    let header: u16 = kani::any();
    let n: i32 = kani::any();
    let available: u32 = kani::any();
    let expected = u64::from(header) + n.max(0) as u64;
    let shape = CallbackSize::new(header as usize, 16, n);
    assert_eq!(
        shape.is_some(),
        n >= -1 && expected + 16 <= isize::MAX as u64
    );
    if let Some(s) = shape {
        assert_eq!(s.payload.is_none(), n == -1);
        assert_eq!(s.bytes.get() as u64, expected);
        assert_eq!(
            kernel_safety::ReplySize::Prefix(s.bytes)
                .checked_len(available)
                .is_ok(),
            u64::from(available) >= expected
        );
    }
}
