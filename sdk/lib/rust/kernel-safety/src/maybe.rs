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
