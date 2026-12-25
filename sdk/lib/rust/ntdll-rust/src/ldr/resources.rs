//! Thread-local loader resources. Native calls supply the lock and heap.
//! Drop covers normal Rust exits, including early returns. It cannot recover
//! a resource across a non-local SEH transfer, process termination or abort.

use core::{ffi::c_void, marker::PhantomData, ptr::NonNull};

/// One successful blocking loader-lock call. Each recursive entry owes
/// one release on the same thread with the original cookie or section.
#[must_use]
pub(crate) struct LoaderLock<F: FnMut(K), K: Copy = usize> {
    key: K,
    unlock: F,
    thread: PhantomData<*mut ()>,
}

impl<F: FnMut(usize)> LoaderLock<F> {
    /// Initialization already serializes loader access. Otherwise the
    /// blocking, non-TRY_ONLY call must succeed before release is armed.
    /// A zero cookie is passed back unchanged (the native no-op).
    #[inline]
    pub(crate) fn acquire(
        initializing: bool,
        lock: impl FnOnce() -> Result<usize, i32>,
        unlock: F,
    ) -> Result<Option<Self>, i32> {
        if initializing {
            return Ok(None);
        }
        Ok(Some(Self {
            key: lock()?,
            unlock,
            thread: PhantomData,
        }))
    }
}

impl<F: FnMut(K), K: Copy> LoaderLock<F, K> {
    /// Direct RTL entry owns one recursion level on normal return.
    /// Decide whether to enter once, before running any loader callbacks.
    #[inline]
    pub(crate) fn enter_section(
        initializing: bool,
        section: K,
        enter: impl FnOnce(K),
        leave: F,
    ) -> Option<Self> {
        if initializing {
            return None;
        }
        enter(section);
        Some(Self {
            key: section,
            unlock: leave,
            thread: PhantomData,
        })
    }
}

impl<F: FnMut(K), K: Copy> Drop for LoaderLock<F, K> {
    #[inline]
    fn drop(&mut self) {
        (self.unlock)(self.key);
    }
}

/// Count the terminator in bytes. The extension path historically rejects
/// equality with UNICODE_STRING_MAX_BYTES, while a complete name may use
/// the whole even USHORT range. Neither may wrap the allocation size.
#[inline]
pub(crate) fn name_capacity(bytes: u16, extension: Option<u16>) -> Option<u16> {
    const MAX_BYTES: u16 = u16::MAX - 1;
    let total = bytes.checked_add(extension.unwrap_or(0))?.checked_add(2)?;
    (total < MAX_BYTES || (total == MAX_BYTES && extension.is_none())).then_some(total)
}

/// Include the native hint prefix and one ANSI terminator in the loader's
/// 0xfffe-byte limit. Do the addition before deciding on inline storage.
#[inline]
pub(crate) fn import_capacity(name_bytes: u16, prefix: usize) -> Option<usize> {
    let bytes = prefix.checked_add(usize::from(name_bytes) + 1)?;
    (bytes <= 0xfffe).then_some(bytes)
}

/// Retain the original allocation base even when a native function edits
/// the string descriptor. The buffer is uninitialized and has no Rust view.
#[must_use]
pub(crate) struct HeapBlock<F: FnMut(*mut c_void, *mut c_void)> {
    heap: *mut c_void,
    base: NonNull<c_void>,
    free: F,
}

impl<F: FnMut(*mut c_void, *mut c_void)> HeapBlock<F> {
    /// Bind the allocating heap to its matching free. Null transfers nothing.
    /// Native users of the pointer must finish before this owner goes away.
    #[inline]
    pub(crate) fn allocate(
        heap: *mut c_void,
        bytes: usize,
        alloc: impl FnOnce(*mut c_void, usize) -> *mut c_void,
        free: F,
    ) -> Option<Self> {
        Some(Self {
            heap,
            base: NonNull::new(alloc(heap, bytes))?,
            free,
        })
    }

    #[inline]
    pub(crate) fn as_ptr(&self) -> *mut c_void {
        self.base.as_ptr()
    }
}

impl<F: FnMut(*mut c_void, *mut c_void)> Drop for HeapBlock<F> {
    #[inline]
    fn drop(&mut self) {
        (self.free)(self.heap, self.base.as_ptr());
    }
}

#[cfg(any(test, kani))]
fn lookup(initializing: bool, status: i32, cookie: usize, oom: bool) {
    use core::{cell::Cell, ptr};
    let locked = Cell::new(false);
    let freed = Cell::new(false);
    let released = Cell::new(false);
    let mut heap_id = 0u8;
    let mut storage = [0u16; 5];
    let heap = ptr::from_mut(&mut heap_id).cast();
    let base = storage.as_mut_ptr().cast();
    let result = (|| {
        let _lock = LoaderLock::acquire(
            initializing,
            || {
                assert!(!initializing);
                if status < 0 {
                    return Err(status);
                }
                locked.set(true);
                Ok(cookie)
            },
            |got| {
                assert_eq!(got, cookie);
                assert!(locked.replace(false));
                assert!(!released.replace(true));
                assert_eq!(freed.get(), !oom);
            },
        )?;
        let block = HeapBlock::allocate(
            heap,
            10,
            |h, bytes| {
                assert_eq!(locked.get(), !initializing);
                assert_eq!((h, bytes), (heap, 10));
                if oom {
                    ptr::null_mut()
                } else {
                    base
                }
            },
            |h, p| {
                assert_eq!((h, p), (heap, base));
                assert_eq!(locked.get(), !initializing);
                assert!(!freed.replace(true));
            },
        );
        Ok(block.as_ref().map(|b| b.as_ptr() == base))
    })();
    if !initializing && status < 0 {
        assert_eq!(result, Err(status));
    } else {
        assert_eq!(result, Ok((!oom).then_some(true)));
    }
    assert!(!locked.get());
    assert_eq!(released.get(), !initializing && status >= 0);
    assert_eq!(freed.get(), !oom && (initializing || status >= 0));
}

#[cfg(test)]
#[test]
fn loader_cleanup_order() {
    lookup(false, 0, 123, false);
    lookup(false, 1, 0, true);
    lookup(false, -1, 123, false);
    lookup(true, -1, 123, false);
}

#[cfg(kani)]
#[kani::proof]
fn loader_cleanup_on_every_result() {
    lookup(kani::any(), kani::any(), kani::any(), kani::any());
}

#[cfg(test)]
#[test]
fn registry_buffer_uses_native_size() {
    // The syscall returns a ULONG size. A registry value is not limited
    // to the USHORT byte count of a loader name.
    let heap = core::ptr::null_mut();
    assert!(HeapBlock::allocate(
        heap,
        0x1_000c,
        |_, bytes| {
            assert_eq!(bytes, 0x1_000c);
            core::ptr::null_mut()
        },
        |_, _| panic!("allocation failed"),
    )
    .is_none());
}

#[cfg(test)]
#[test]
fn loader_terminator_fits_allocation() {
    assert_eq!(name_capacity(65532, None), Some(65534));
    assert_eq!(name_capacity(65534, None), None);
    assert_eq!(name_capacity(65524, Some(8)), None);
    assert_eq!(name_capacity(65522, Some(8)), Some(65532));
}

#[cfg(kani)]
#[kani::proof]
fn loader_allocation_never_truncates() {
    let (bytes, extension): (u16, Option<u16>) = kani::any();
    let total = u32::from(bytes) + u32::from(extension.unwrap_or(0)) + 2;
    let limit = if extension.is_some() { 65533 } else { 65534 };
    assert_eq!(
        name_capacity(bytes, extension).map(u32::from),
        (total <= limit).then_some(total)
    );
}

#[cfg(any(test, kani))]
fn recursive_sections(skip_outer: bool, skip_inner: bool, early: bool) {
    use core::cell::Cell;

    let depth = Cell::new(0usize);
    let id = core::ptr::from_ref(&depth);
    let acquire = |skip| {
        LoaderLock::enter_section(
            skip,
            id,
            |p| {
                assert_eq!(p, id);
                depth.set(depth.get() + 1);
            },
            |p| {
                assert_eq!(p, id);
                depth.set(depth.get().checked_sub(1).unwrap());
            },
        )
    };
    {
        let _outer = acquire(skip_outer);
        let start = usize::from(!skip_outer);
        assert_eq!(depth.get(), start);
        let nested = || {
            let inner = acquire(skip_inner);
            assert_eq!(depth.get(), start + usize::from(!skip_inner));
            if early {
                return;
            }
            drop(inner);
        };
        nested();
        assert_eq!(depth.get(), start);
    }
    assert_eq!(depth.get(), 0);
}

#[cfg(test)]
#[test]
fn direct_loader_entry_releases_only_owned_levels() {
    for outer in [false, true] {
        for inner in [false, true] {
            recursive_sections(outer, inner, false);
            recursive_sections(outer, inner, true);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn direct_loader_entry_balances_nested_returns() {
    recursive_sections(kani::any(), kani::any(), kani::any());
}

#[cfg(test)]
#[test]
fn import_capacity_includes_hint_and_terminator() {
    assert_eq!(import_capacity(0, 2), Some(3));
    assert_eq!(import_capacity(61, 2), Some(64));
    assert_eq!(import_capacity(62, 2), Some(65));
    assert_eq!(import_capacity(65531, 2), Some(65534));
    assert_eq!(import_capacity(65532, 2), None);
    assert_eq!(import_capacity(0, usize::MAX), None);
}

#[cfg(kani)]
#[kani::proof]
fn import_capacity_matches_native_limit() {
    let name: u16 = kani::any();
    let prefix: usize = kani::any();
    let wide = prefix as u128 + u128::from(name) + 1;
    assert_eq!(
        import_capacity(name, prefix),
        (wide <= 0xfffe).then_some(wide as usize)
    );
}
