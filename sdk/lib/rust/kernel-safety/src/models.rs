//! Run the same resource models in ordinary host tests and under Kani.
//! No kernel imports, allocator implementation or scheduler are modeled.
extern crate std;
use self::std::boxed::Box;
use super::*;
use core::{
    cell::Cell,
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

unsafe fn retain(p: *mut c_void) {
    // SAFETY: the model passes a live, single-threaded counter.
    let count = unsafe { &mut *p.cast::<u8>() };
    assert!(*count > 0);
    *count += 1;
}

unsafe fn release(p: *mut c_void) {
    // SAFETY: as in retain. Underflow indicates an extra release.
    let count = unsafe { &mut *p.cast::<u8>() };
    assert!(*count > 0);
    *count -= 1;
}

fn walk(first: &Cell<u8>, second: &Cell<u8>, has_root: bool, has_next: bool, stop: u8) {
    let owned = if has_root {
        first.as_ptr()
    } else {
        ptr::null_mut()
    };
    let next = if has_next {
        second.as_ptr()
    } else {
        ptr::null_mut()
    };
    let objects = ObjectReferences {
        reference: retain,
        dereference: release,
    };
    // SAFETY: the model transfers the initial count and keeps next alive
    // independently. Both counters outlive the walk and its destructors.
    let root = unsafe { objects.adopt(owned) };
    assert_eq!(root.is_some(), !owned.is_null());
    assert_eq!(first.get(), 1 + u8::from(has_root));
    if stop == 0 {
        return;
    }
    let before = second.get();
    let mut parent = unsafe { objects.acquire(next) };
    assert_eq!(parent.is_some(), !next.is_null());
    assert_eq!(second.get(), before + u8::from(has_next));
    if stop == 1 {
        return;
    }
    if let Some(held) = &parent {
        assert_eq!(held.as_ptr(), next);
        // SAFETY: held protects the object during the second acquisition.
        let child = unsafe { objects.acquire(held.as_ptr()) };
        assert_eq!(second.get(), before + 2);
        parent = child;
        assert_eq!(second.get(), before + 1);
    }
    drop(root);
    drop(parent);
}

fn counts(has_root: bool, has_next: bool, same: bool, stop: u8) {
    let first = Cell::new(1u8 + u8::from(has_root));
    let second = Cell::new(1u8);
    walk(
        &first,
        if same { &first } else { &second },
        has_root,
        has_next,
        stop,
    );
    assert_eq!(first.get(), 1);
    assert_eq!(second.get(), 1);
}

#[cfg(kani)]
#[kani::proof]
fn reference_balance() {
    counts(kani::any(), kani::any(), kani::any(), kani::any());
}

#[test]
fn moves_and_early_returns() {
    for mask in 0..8 {
        for stop in 0..3 {
            counts(mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, stop);
        }
    }
}

// A single allocation can be live per run. Guard the unused tail with a
// sentinel so even a write within the Box beyond the request is observable.
static LIVE: AtomicUsize = AtomicUsize::new(0);
const SENTINEL: u16 = 0xabcd;

const MODEL_NAME_TAG: u32 = 0x1234;

extern "system" fn refuse(_: u32, _: usize, _: u32) -> *mut c_void {
    ptr::null_mut()
}

extern "system" fn allocate(kind: u32, bytes: usize, tag: u32) -> *mut c_void {
    assert_eq!(kind, 1);
    assert_eq!(tag, MODEL_NAME_TAG);
    assert!(bytes > 0 && bytes <= 8 && bytes % 2 == 0);
    assert_eq!(LIVE.swap(bytes, Ordering::Relaxed), 0);
    Box::into_raw(Box::new([SENTINEL; 4])).cast()
}

unsafe extern "system" fn free(p: *mut c_void, tag: u32) {
    assert_eq!(tag, MODEL_NAME_TAG);
    let bytes = LIVE.swap(0, Ordering::Relaxed);
    assert!(bytes > 0);
    // SAFETY: the model allocated one Box, consumed exactly once here.
    let data = unsafe { Box::from_raw(p.cast::<[u16; 4]>()) };
    for i in 0..4 {
        if i >= bytes / 2 {
            assert_eq!(data[i], SENTINEL);
        }
    }
}

fn copy_case(mut data: [u16; 4], length: u16, capacity: u16, fail: bool, transfer: bool) {
    assert!(capacity <= 9);
    let pool = TaggedPool {
        kind: 1,
        tag: MODEL_NAME_TAG,
        allocate: if fail { refuse } else { allocate },
        free,
    };
    let before = data;
    let source = UnicodeParts {
        buffer: data.as_ptr(),
        length,
        maximum_length: capacity,
    };
    // SAFETY: valid shapes fit four initialized units. Malformed input
    // must be rejected before reading it. The pool owns separate storage.
    let result = unsafe { pool.capture(source) };
    let bytes = capacity & !1;
    if length > capacity || length % 2 != 0 {
        assert_eq!(
            result.err(),
            Some(CaptureError::Invalid(UnicodeError::InvalidLength))
        );
    } else if fail && bytes != 0 {
        assert_eq!(result.err(), Some(CaptureError::NoMemory));
    } else {
        let Ok(name) = result else {
            panic!("valid capture unexpectedly failed")
        };
        data.fill(42);
        assert_eq!(name.parts().maximum_length, bytes);
        assert_eq!(name.parts().length, length);
        assert_eq!(name.units().len(), usize::from(length / 2));
        assert_eq!(LIVE.load(Ordering::Relaxed), usize::from(bytes));
        for i in 0..4 {
            if i < name.units().len() {
                assert_eq!(name.units()[i], before[i]);
            } else if i < usize::from(bytes / 2) {
                // SAFETY: capture owns and zeroes whole spare units.
                assert_eq!(unsafe { *name.parts().buffer.add(i) }, 0);
            }
        }
        if transfer {
            let parts = name.into_parts();
            assert_eq!(LIVE.load(Ordering::Relaxed), usize::from(bytes));
            if bytes != 0 {
                // SAFETY: transfer made us the sole owner of this allocation.
                unsafe { free(parts.buffer.cast_mut().cast(), MODEL_NAME_TAG) };
            }
        }
    }
    assert_eq!(LIVE.load(Ordering::Relaxed), 0);
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(6)]
fn capture_balance_and_contents() {
    let capacity: u16 = kani::any();
    kani::assume(capacity <= 9);
    copy_case(kani::any(), kani::any(), capacity, kani::any(), kani::any());
}

#[test]
fn capture_boundaries() {
    for length in 0..=10 {
        for capacity in 0..=9 {
            for mask in 0..4 {
                copy_case(
                    [0xd800, 0, 0xdc00, 7],
                    length,
                    capacity,
                    mask & 1 != 0,
                    mask & 2 != 0,
                );
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn descriptor_shape() {
    // Check the address arithmetic without ever dereferencing the address.
    let address: usize = kani::any();
    let parts = UnicodeParts {
        buffer: ptr::without_provenance(address),
        length: kani::any(),
        maximum_length: kani::any(),
    };
    let bytes = usize::from(parts.length);
    let fits = bytes <= usize::from(parts.maximum_length) && bytes % 2 == 0;
    let storage = address != 0 && address % 2 == 0 && address <= usize::MAX - bytes;
    assert_eq!(
        parts.checked_units().ok(),
        (fits && (bytes == 0 || storage)).then_some(bytes / 2)
    );
}
