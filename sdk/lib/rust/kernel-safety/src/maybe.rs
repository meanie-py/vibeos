//! A reference that may not be there: an optional handle that wasn't given, a lookup not needed.
use crate::ObRef;

/// Lets code that was written for a pointer that may be null work on `Option<ObRef<T>>`.
pub trait MaybeRef<T> {
    /// The address, or null without a reference. It conveys no count, as with [`ObRef::as_ptr`].
    fn as_ptr(&self) -> *mut T;
    fn is_null(&self) -> bool;
    /// Hand the count on, if there is one; the recipient must give it back. Null without one.
    #[must_use]
    fn into_raw(self) -> *mut T;
}

impl<T> MaybeRef<T> for Option<ObRef<T>> {
    #[inline]
    fn as_ptr(&self) -> *mut T {
        self.as_ref().map_or(core::ptr::null_mut(), ObRef::as_ptr)
    }

    #[inline]
    fn is_null(&self) -> bool {
        self.is_none()
    }

    #[inline]
    fn into_raw(self) -> *mut T {
        self.map_or(core::ptr::null_mut(), ObRef::into_raw)
    }
}

#[cfg(test)]
mod tests {
    use super::MaybeRef;
    use crate::ObjectReferences;
    use core::ffi::c_void;
    use core::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    fn count(object: *mut c_void) -> &'static AtomicUsize {
        // SAFETY: the tests only pass pointers to leaked counters.
        unsafe { &*object.cast() }
    }
    const REFS: ObjectReferences = ObjectReferences {
        reference: |p| _ = count(p).fetch_add(1, SeqCst),
        dereference: |p| _ = count(p).fetch_sub(1, SeqCst),
    };

    #[test]
    fn a_reference_is_given_back_once_or_handed_on() {
        static OBJECT: AtomicUsize = AtomicUsize::new(2);
        let object = (&raw const OBJECT).cast_mut();
        // SAFETY: the counter stands for two references, one for each guard.
        let (kept, handed) = unsafe { (REFS.adopt(object), REFS.adopt(object)) };
        assert!(!kept.is_null());
        assert_eq!(MaybeRef::as_ptr(&kept), object);
        assert_eq!(MaybeRef::into_raw(handed), object);
        assert_eq!(OBJECT.load(SeqCst), 2);
        drop(kept);
        assert_eq!(OBJECT.load(SeqCst), 1);
    }

    #[test]
    fn nothing_stays_nothing() {
        // SAFETY: null transfers nothing.
        let none = unsafe { REFS.adopt(core::ptr::null_mut::<u32>()) };
        assert!(MaybeRef::is_null(&none));
        assert!(MaybeRef::as_ptr(&none).is_null());
        assert!(MaybeRef::into_raw(none).is_null());
    }
}
