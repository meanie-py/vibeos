//! A partial descriptor borrows the source MDL's pages. The caller keeps
//! those pages locked until the partial MDL has been retired. No byte slice
//! is formed from a virtual address that might belong to another process.

/// IoBuildPartialMdl interprets zero as "through the end". Resolve the size
/// before allocating PFN slots and use the same extent for both operations.
/// The new descriptor only leaves this function after initialization.
#[inline]
pub(super) fn build_partial<T>(
    byte_count: u32,
    offset: u32,
    requested: u32,
    allocate: impl FnOnce(u32) -> Option<T>,
    initialize: impl FnOnce(&mut T, u32),
) -> Option<T> {
    let remaining = byte_count.checked_sub(offset)?;
    let length = if requested == 0 { remaining } else { requested };
    if length > remaining {
        return None;
    }
    let mut descriptor = allocate(length)?;
    initialize(&mut descriptor, length);
    Some(descriptor)
}

#[cfg(any(test, kani))]
fn check(count: u32, offset: u32, requested: u32, available: bool) {
    let mut allocated = None;
    let mut initialized = false;
    let result = build_partial(
        count,
        offset,
        requested,
        |n| {
            allocated = Some(n);
            available.then_some(n)
        },
        |capacity, length| {
            assert_eq!(*capacity, length);
            let end = u64::from(offset) + u64::from(length);
            assert!(end <= u64::from(count));
            if requested == 0 {
                assert_eq!(end, u64::from(count));
            } else {
                assert_eq!(length, requested);
            }
            initialized = true;
        },
    );
    let valid = u64::from(offset) + u64::from(requested) <= u64::from(count);
    assert_eq!(allocated.is_some(), valid);
    assert_eq!(initialized, valid && available);
    assert_eq!(result.is_some(), initialized);
}

#[cfg(test)]
#[test]
fn partial_mdl_extent_and_allocation_failure() {
    check(131072, 4095, 0, true);
    check(32, 32, 0, true);
    check(32, 33, 0, true);
    check(32, 2, 31, true);
    check(32, 2, 30, false);
    check(u32::MAX, u32::MAX - 1, 2, true);
    check(u32::MAX, u32::MAX - 1, 1, true);
}

#[cfg(kani)]
#[kani::proof]
fn partial_mdl_never_exceeds_source_or_destination() {
    check(kani::any(), kani::any(), kani::any(), kani::any());
}
