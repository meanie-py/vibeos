//! Run the same resource models in ordinary host tests and under Kani.
//! No kernel imports, allocator implementation or scheduler are modeled.
extern crate std;
use self::std::boxed::Box;
use super::*;
use core::{
    cell::Cell,
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicPtr, AtomicUsize, Ordering},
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
    assert_eq!(MaybeRef::is_null(&root), owned.is_null());
    assert_eq!(MaybeRef::as_ptr(&root), owned);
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
    let before = first.get();
    let address = MaybeRef::into_raw(root);
    assert_eq!(address, owned);
    assert_eq!(first.get(), before);
    if !address.is_null() {
        // SAFETY: the modeled native recipient now owns exactly one count.
        unsafe { release(address.cast()) };
    }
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

// Use plain assertions in the allocation models so Kani avoids expanding
// Debug formatting for values such as arrays on callback failure paths.
extern "system" fn allocate(kind: u32, bytes: usize, tag: u32) -> *mut c_void {
    assert!(kind == 1);
    assert!(tag == MODEL_NAME_TAG);
    assert!(bytes > 0 && bytes <= 8 && bytes % 2 == 0);
    assert!(LIVE.swap(bytes, Ordering::Relaxed) == 0);
    Box::into_raw(Box::new([SENTINEL; 4])).cast()
}

unsafe extern "system" fn free(p: *mut c_void, tag: u32) {
    assert!(tag == MODEL_NAME_TAG);
    let bytes = LIVE.swap(0, Ordering::Relaxed);
    assert!(bytes > 0);
    // SAFETY: the model allocated one Box, consumed exactly once here.
    let data = unsafe { Box::from_raw(p.cast::<[u16; 4]>()) };
    for i in 0..4 {
        if i >= bytes / 2 {
            assert!(data[i] == SENTINEL);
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
        assert!(result.err() == Some(CaptureError::Invalid(UnicodeError::InvalidLength)));
    } else if fail && bytes != 0 {
        assert!(result.err() == Some(CaptureError::NoMemory));
    } else {
        let Ok(name) = result else {
            panic!("valid capture unexpectedly failed")
        };
        data.fill(42);
        let parts = name.parts();
        let text = name.units();
        assert!(parts.maximum_length == bytes);
        assert!(parts.length == length);
        assert!(text.len() == usize::from(length / 2));
        assert!(LIVE.load(Ordering::Relaxed) == usize::from(bytes));
        for i in 0..4 {
            if i < text.len() {
                assert!(text[i] == before[i]);
            } else if i < usize::from(bytes / 2) {
                // SAFETY: capture owns and zeroes whole spare units.
                assert!(unsafe { *parts.buffer.add(i) } == 0);
            }
        }
        if transfer {
            let parts = name.into_parts();
            assert!(LIVE.load(Ordering::Relaxed) == usize::from(bytes));
            if bytes != 0 {
                // SAFETY: transfer made us the sole owner of this allocation.
                unsafe { free(parts.buffer.cast_mut().cast(), MODEL_NAME_TAG) };
            }
        }
    }
    assert!(LIVE.load(Ordering::Relaxed) == 0);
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
    // Same test because both models check one live allocation at a time.
    for n in 0..=3 {
        for flags in 0..8 {
            name_case(n, flags & 1, flags & 2 != 0, flags & 4 != 0);
        }
    }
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

// Separate state from the name model so the host tests can run concurrently.
// Events are digits in order: 1 allocate, 2 drop the value, 3 free the block.
static EVENTS: AtomicUsize = AtomicUsize::new(0);
static OUTSTANDING: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
const MODEL_BOX_TAG: u32 = 0x4567;

fn record(event: usize) {
    let previous = EVENTS.load(Ordering::Relaxed);
    EVENTS.store(previous * 10 + event, Ordering::Relaxed);
}

#[repr(align(8))]
struct Value(u64);

impl Drop for Value {
    fn drop(&mut self) {
        record(2);
    }
}

#[repr(align(8))]
struct Block([u8; 16]);

extern "system" fn reserve(kind: u32, bytes: usize, tag: u32) -> *mut c_void {
    assert!(bytes == core::mem::size_of::<Value>());
    assert!(tag == MODEL_BOX_TAG);
    if kind == 0 {
        return ptr::null_mut();
    }
    record(1);
    let base = Box::into_raw(Box::new(Block([0x5a; 16]))).cast::<u8>();
    // The second pool returns a deliberately misaligned but freeable block.
    let raw = base.wrapping_add(usize::from(kind == 2)).cast();
    assert!(OUTSTANDING.swap(raw, Ordering::Relaxed).is_null());
    raw
}

unsafe extern "system" fn release_block(raw: *mut c_void, tag: u32) {
    assert!(tag == MODEL_BOX_TAG);
    assert!(OUTSTANDING.swap(ptr::null_mut(), Ordering::Relaxed) == raw);
    record(3);
    let offset = raw.addr() % 8;
    assert!(offset <= 1);
    // SAFETY: undo reserve's displacement and take its unique allocation.
    let block = unsafe { Box::from_raw(raw.cast::<u8>().sub(offset).cast::<Block>()) };
    // On rejection no byte of the unaligned destination was initialized.
    if offset != 0 {
        assert!(block.0 == [0x5a; 16]);
    }
}

fn box_case(kind: u32, payload: u64, early: bool) {
    assert!(kind <= 2);
    EVENTS.store(0, Ordering::Relaxed);
    let pool = TaggedPool {
        kind,
        tag: MODEL_BOX_TAG,
        allocate: reserve,
        free: release_block,
    };
    // SAFETY: both non-null mock results have space for Value and a matching
    // free. Zero-sized values must be rejected without calling reserve.
    assert!(unsafe { pool.try_boxed(()) }.is_none());
    let result = unsafe { pool.try_boxed(Value(payload)) };
    if let Some(mut owner) = result {
        assert!(kind == 1);
        assert!(EVENTS.load(Ordering::Relaxed) == 1);
        assert!(owner.0 == payload);
        let original = ptr::from_ref(&*owner);
        owner.0 = !payload;
        let moved = owner;
        assert!(ptr::from_ref(&*moved) == original);
        assert!(moved.0 == !payload);
        if !early {
            drop(moved);
            assert!(EVENTS.load(Ordering::Relaxed) == 123);
        }
    } else {
        assert!(kind != 1);
    }
    let expected = match kind {
        0 => 2,   // failure drops the input
        1 => 123, // the stored value drops before its allocation
        _ => 132, // unaligned storage is returned before dropping the input
    };
    assert!(EVENTS.load(Ordering::Relaxed) == expected);
    assert!(OUTSTANDING.load(Ordering::Relaxed).is_null());
}

#[test]
fn pool_box_lifetime() {
    for kind in 0..=2 {
        for early in [false, true] {
            box_case(kind, 42, early);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(18)]
fn pool_box_ownership() {
    let kind: u32 = kani::any();
    kani::assume(kind <= 2);
    box_case(kind, kani::any(), kani::any());
}

fn buffer_case(present: bool, early: bool, transfer: bool, tag: u32) {
    // A mock pool with one slot. Only the allocator knows the true layout.
    // The native pointer type describes more bytes than this request owns.
    struct Slot {
        tag: u32,
        freed: bool,
    }
    unsafe extern "system" fn free(base: *mut c_void, tag: u32) {
        // SAFETY: the slot is exclusively lent to the model until free.
        let slot = unsafe { &mut *base.cast::<Slot>() };
        assert!(slot.tag == tag && !slot.freed);
        slot.freed = true;
    }
    let mut slot = Slot { tag, freed: false };
    let raw = if present {
        ptr::from_mut(&mut slot).cast::<[u64; 8]>()
    } else {
        ptr::null_mut()
    };
    // SAFETY: only the returned owner can return the exact slot to free.
    if let Some(owner) = unsafe { PoolBuffer::adopt(raw, tag, free) } {
        assert!(present);
        let moved = owner;
        assert!(moved.as_ptr() == raw);
        if transfer {
            let base = moved.into_raw();
            assert!(base == raw && !slot.freed);
            // SAFETY: the native recipient now owns the only free.
            unsafe { free(base.cast(), tag) };
        } else if !early {
            drop(moved);
        }
    }
    assert!(slot.freed == present);
}

#[test]
fn native_buffer_lifetime() {
    for present in [false, true] {
        for early in [false, true] {
            for transfer in [false, true] {
                buffer_case(present, early, transfer, 0x5a5a);
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn native_buffer_ownership() {
    buffer_case(kani::any(), kani::any(), kani::any(), kani::any());
}

fn spin_case(apc: bool, early: bool, value: u32) {
    use crate::ke;
    use crate::native::token::{with_token, Apc, Passive, RunToken, Waitable};

    fn exercise<L: Waitable>(mut token: RunToken<'_, L>, level: u8, early: bool, value: u32) {
        let lock = SpinLock::new(value);
        // SAFETY: only this execution accesses the model lock. The native
        // token guard calls the KE model above and cannot leave the scope.
        let outcome = unsafe {
            lock.with(&mut token, RunToken::acquire, |data| {
                ke::check(2, true, 0);
                if early {
                    return None;
                }
                *data = !*data;
                Some(*data)
            })
        };
        ke::check(level, false, 1);
        assert!(outcome == if early { None } else { Some(!value) });
        // SAFETY: same backend and token. Reentry here requires the first
        // acquisition to have restored the word as well as the IRQL.
        let observed = unsafe {
            lock.with(&mut token, RunToken::acquire, |data| {
                ke::check(2, true, 1);
                *data
            })
        };
        assert!(observed == if early { value } else { !value });
        ke::check(level, false, 2);
    }

    let level = u8::from(apc);
    ke::enter(level);
    // SAFETY: enter sets exactly the modeled level for this region.
    unsafe {
        if apc {
            with_token::<Apc, _>(|t| exercise(t, level, early, value))
        } else {
            with_token::<Passive, _>(|t| exercise(t, level, early, value))
        }
    }
}

fn foreign_spin_case(level: u8, pending: bool, cancel_owns: bool) {
    use crate::{
        ke,
        token::{with_token, AtMostDispatch},
    };
    let mut word = 0;
    // Model the USB wake path. A return from the critical section only
    // exits that closure. The owner must reach the outer completion path.
    let mut slot = pending.then_some(level);
    ke::enter(level);
    // SAFETY: the model is the only owner of this word and enters at
    // PASSIVE, APC or DISPATCH. The native guard uses its KE callbacks.
    let observed = unsafe {
        with_token::<AtMostDispatch, _>(|mut token| {
            token.with_spin_lock(&raw mut word, || {
                ke::check(2, true, 0);
                if slot.is_none() || cancel_owns {
                    return None;
                }
                slot.take()
            })
        })
    };
    ke::check(level, false, 1);
    assert!(word == 0);
    assert!(observed == (pending && !cancel_owns).then_some(level));
    assert!(slot == (pending && cancel_owns).then_some(level));
}

#[test]
fn spin_scope_restores_entry_context() {
    // Share one test because these cases use the same modeled KE state.
    for mask in 0..16 {
        timer_case(mask);
    }
    #[cfg(not(kani))]
    timer_publication();
    for level in 0..=2 {
        for pending in [false, true] {
            for cancel_owns in [false, true] {
                foreign_spin_case(level, pending, cancel_owns);
            }
        }
    }
    for apc in [false, true] {
        for early in [false, true] {
            spin_case(apc, early, 17);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn spin_scope() {
    let level = kani::any();
    kani::assume(level <= 2);
    foreign_spin_case(level, kani::any(), kani::any());
    spin_case(kani::any(), kani::any(), kani::any());
}

fn lock_case(kind: u8, level: u8, wait: bool, grant: bool, result: u8) {
    use crate::native::locks::Mode;
    use crate::token::{with_token, AtMostDispatch, BelowDispatch};

    let mut storage = 0usize;
    let lock = &raw mut storage;
    ddk::start(kind, lock, level, wait, grant);
    let mut ran = false;
    let body = || {
        ddk::inside();
        assert!(!ran);
        ran = true;
        result
    };
    // SAFETY: the harness chooses a legal entry level for each operation.
    // The mock lock address and queue node stay live through release.
    let observed = unsafe {
        if kind == ddk::QUEUED {
            with_token::<AtMostDispatch, _>(|mut t| Some(t.with_queued_spin_lock(lock, body)))
        } else {
            with_token::<BelowDispatch, _>(|mut t| match kind {
                ddk::PUSH_SHARED => Some(t.with_push_lock(lock, Mode::Shared, body)),
                ddk::PUSH_EXCLUSIVE => Some(t.with_push_lock(lock, Mode::Exclusive, body)),
                ddk::RESOURCE_SHARED => t.with_resource(lock, Mode::Shared, wait, body),
                ddk::RESOURCE_EXCLUSIVE => t.with_resource(lock, Mode::Exclusive, wait, body),
                ddk::FAST => Some(t.with_fast_mutex(lock, body)),
                ddk::GUARDED => Some(t.with_guarded_mutex(lock, body)),
                _ => unreachable!(),
            })
        }
    };
    assert!(observed == grant.then_some(result));
    assert!(ran == grant);
    ddk::finish();

    if kind == ddk::RESOURCE_EXCLUSIVE {
        ddk::start(kind, lock, level, true, true);
        let mut entered = false;
        // SAFETY: the same mock resource is live and the caller may wait.
        let observed = unsafe {
            with_token::<BelowDispatch, _>(|mut t| {
                t.with_exclusive_resource(lock, || {
                    ddk::inside();
                    assert!(!entered);
                    entered = true;
                    result
                })
            })
        };
        assert!(entered && observed == result);
        ddk::finish();
    }

    if kind == ddk::RESOURCE_SHARED || kind == ddk::RESOURCE_EXCLUSIVE {
        let mode = if kind == ddk::RESOURCE_SHARED {
            Mode::Shared
        } else {
            Mode::Exclusive
        };
        ddk::start(kind, lock, level, wait, grant);
        let mut entered = false;
        let mut drained = false;
        // SAFETY: same live mock lock and legal level as above. Only the
        // result crosses the release boundary, never the protected data.
        let observed = unsafe {
            with_token::<BelowDispatch, _>(|mut t| {
                t.with_resource_then(
                    lock,
                    mode,
                    wait,
                    || {
                        ddk::inside();
                        entered = true;
                        result
                    },
                    |value| {
                        ddk::after_resource_unlock();
                        drained = true;
                        !value
                    },
                )
            })
        };
        assert!(observed == grant.then_some(!result));
        assert!(entered == grant && drained == grant);
        ddk::finish();
    }
}

// The mock DDK monitors one acquisition at a time, including when
// developers run the library with cargo's parallel test defaults.
#[cfg(test)]
static LOCK_MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn native_lock_scopes_restore_nested_state() {
    let _model = LOCK_MODEL.lock().unwrap();
    private_mutex_case(37);
    for kind in ddk::PUSH_SHARED..=ddk::QUEUED {
        for level in 0..=if kind == ddk::QUEUED { 2 } else { 1 } {
            if kind == ddk::RESOURCE_SHARED || kind == ddk::RESOURCE_EXCLUSIVE {
                for wait in [false, true] {
                    for grant in [false, true] {
                        lock_case(kind, level, wait, grant, 17);
                    }
                }
            } else {
                lock_case(kind, level, false, true, 17);
            }
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn native_lock_scopes() {
    private_mutex_case(kani::any());
    let kind = kani::any();
    let level = kani::any();
    kani::assume(kind >= ddk::PUSH_SHARED && kind <= ddk::QUEUED);
    kani::assume(level <= 1 || (kind == ddk::QUEUED && level == 2));
    let resource = kind == ddk::RESOURCE_SHARED || kind == ddk::RESOURCE_EXCLUSIVE;
    lock_case(
        kind,
        level,
        kani::any(),
        !resource || kani::any(),
        kani::any(),
    );
}

fn private_mutex_case(value: u32) {
    use crate::native::locks::FastMutex;
    use crate::token::{with_token, Passive};
    static LOCK: FastMutex<u32> = FastMutex::new(0);
    // SAFETY: one startup, followed by access at the modeled entry level.
    unsafe {
        LOCK.initialize(|data| *data = value);
        with_token::<Passive, _>(|mut token| {
            let previous = LOCK.with(&mut token, |data| {
                ddk::inside();
                core::mem::replace(data, 0)
            });
            assert!(previous == value);
        });
    }
    ddk::finish();
}

#[cfg(all(test, debug_assertions, not(kani)))]
#[test]
#[should_panic(expected = "incorrect RunToken IRQL")]
fn reject_incorrect_thread_level() {
    ke::set_level(2);
    // Intentionally pass a wrong claim to the debug assertion in the mock.
    unsafe { token::with_token::<token::BelowDispatch, _>(|_| ()) }
}

#[cfg(all(test, debug_assertions, not(kani)))]
#[test]
#[should_panic(expected = "incorrect RunToken IRQL")]
fn reject_changed_wait_level() {
    ke::set_level(0);
    // Simulate a callback that failed to restore its entry IRQL.
    unsafe {
        token::with_token::<token::Passive, _>(|t| {
            let mut steps = t.into_waits();
            steps.step(|_| ke::set_level(1));
            steps.step(|_| ());
        });
    }
}

static PACKETS: AtomicUsize = AtomicUsize::new(0);
extern "system" fn packet_alloc(kind: u32, bytes: usize, tag: u32) -> *mut c_void {
    assert!(kind == 0 && tag == MODEL_NAME_TAG && bytes <= 64);
    assert!(PACKETS.fetch_add(1, Ordering::Relaxed) == 0);
    Box::into_raw(Box::new(core::mem::MaybeUninit::<[u64; 8]>::uninit())).cast()
}
unsafe extern "system" fn packet_free(p: *mut c_void, tag: u32) {
    assert!(tag == MODEL_NAME_TAG);
    assert!(PACKETS.fetch_sub(1, Ordering::Relaxed) == 1);
    // SAFETY: packet_alloc supplies exactly this allocation. The native
    // header may have uninitialized padding, so keep the storage opaque.
    drop(unsafe { Box::from_raw(p.cast::<core::mem::MaybeUninit<[u64; 8]>>()) });
}

fn callback_case(fail: bool, reject: bool, inline: bool, payload: u32) {
    type Item = Callback<u64, u32>;
    let pool = TaggedPool {
        kind: 0,
        tag: MODEL_NAME_TAG,
        allocate: if fail { refuse } else { packet_alloc },
        free: packet_free,
    };
    // SAFETY: the model allocates one non-overlapping packet. Delivery
    // consumes it exactly once, possibly even before submission returns.
    unsafe {
        let item = Item::new(&pool, payload);
        assert!(item.is_none() == fail);
        if let Some(item) = item {
            let mut pending = ptr::null_mut();
            let result = item.submit(|header| {
                header.write(123);
                if !reject {
                    if inline {
                        let run = Item::reclaim(header);
                        assert!(*run.payload() == payload);
                    } else {
                        pending = header;
                    }
                }
                !reject
            });
            assert!(result.is_err() == reject);
            if let Err(owner) = result {
                assert!(*owner.payload() == payload);
                drop(owner);
            } else if !inline {
                // One-shot timer DPC transfers the same packet to a worker.
                assert!(*pending == 123);
                let dpc = Item::reclaim(pending);
                dpc.publish(|header| {
                    assert!(header == pending);
                    header.write(321);
                    let worker = Item::reclaim(header);
                    assert!(*worker.payload() == payload);
                });
            }
        }
    }
    assert!(PACKETS.load(Ordering::Relaxed) == 0);
}

#[test]
fn callback_handoff() {
    for bits in 0..8 {
        callback_case(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, 55);
    }
}

#[cfg(kani)]
#[kani::proof]
fn callback_ownership() {
    callback_case(kani::any(), kani::any(), kani::any(), kani::any());
}

fn dpc_case(cancel: bool, refuse: bool) {
    let state = DpcRundown::new();
    let mut delivered = false;
    let mut freed = false;
    // SAFETY: exactly one accepted operation, either dequeued to run
    // before shutdown or removed during shutdown. Rejection owes nothing.
    unsafe {
        assert!(state.queue(|| !refuse) == !refuse);
        if !refuse && !cancel {
            state.run(|| delivered = true);
        }
        DpcRundown::retire(
            &state,
            || !refuse && cancel,
            || panic!("unexpected outstanding delivery"),
            || freed = true,
        );
        assert!(!state.queue(|| panic!("closed")));
    }
    assert!(freed && delivered == (!cancel && !refuse));
}

#[test]
fn delivery_or_removal() {
    for bits in 0..4 {
        dpc_case(bits & 1 != 0, bits & 2 != 0);
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(3)]
fn dpc_accounting() {
    // One submit and one close with no interference. An unwind failure
    // would mean this sequential path retried or waited unexpectedly.
    dpc_case(kani::any(), kani::any());
}

struct LogAccount;
impl Account for LogAccount {
    const LIMIT: i32 = 409_600;
    fn total() -> &'static core::sync::atomic::AtomicI32 {
        static TOTAL: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
        &TOTAL
    }
}

fn charge_case(used: i32, bytes: usize) {
    let total = LogAccount::total();
    total.store(used, Ordering::Relaxed);
    let charge = Charge::<LogAccount>::reserve(bytes);
    let valid = bytes != 0
        && bytes <= usize::from(u16::MAX)
        && bytes <= (LogAccount::LIMIT - used) as usize;
    assert!(charge.is_some() == valid);
    if let Some(owner) = charge {
        assert!(usize::from(owner.bytes()) == bytes);
        assert!(total.load(Ordering::Relaxed) == used + bytes as i32);
        drop(owner);
    }
    assert!(total.load(Ordering::Relaxed) == used);
    total.store(0, Ordering::Relaxed);
}

#[test]
fn log_budget() {
    assert!(core::mem::size_of::<Charge<LogAccount>>() == 2);
    for used in [0, 409_599, LogAccount::LIMIT] {
        for bytes in [0, 1, 65_535, 65_536, usize::MAX] {
            charge_case(used, bytes);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(3)]
fn byte_admission() {
    let used = kani::any();
    kani::assume(used >= 0 && used <= LogAccount::LIMIT);
    charge_case(used, kani::any());
}

fn cpu_case(level: u8, enabled: bool, idle: u32, kernel: u32, user: u32, number: u8) {
    let overlay = ddk::Overlay {
        __bindgen_anon_3: ddk::Ticks { KernelTime: idle },
    };
    let mut thread = ddk::Idle {
        #[cfg(target_arch = "x86")]
        __bindgen_anon_9: overlay,
        #[cfg(not(target_arch = "x86"))]
        __bindgen_anon_7: overlay,
    };
    let mut cpu = ddk::_KPRCB {
        DpcTime: user,
        MmPageFaultCount: kernel as i32,
        InterruptCount: kernel,
        KeSystemCalls: user,
        KeExceptionDispatchCount: idle,
        InterruptTime: idle,
        MHz: kernel,
        DpcRoutineActive: number & 1,
        DpcStack: core::ptr::without_provenance_mut(kernel as usize),
        IdleThread: &raw mut thread,
        KernelTime: kernel,
        UserTime: user,
        Number: number,
    };
    ke::set_level(level);
    inline::ke::start(&raw mut cpu, enabled);
    // SAFETY: the local mock PRCB and idle thread are exclusively held
    // here. The model enforces mask, lookup and restoration in order.
    let sample = unsafe {
        token::with_token::<token::AnyIrql, _>(|t| native::cpu::current_times(t))
    };
    inline::ke::check(enabled);
    #[cfg(not(kani))]
    {
        inline::ke::start(&raw mut cpu, enabled);
        // SAFETY: same mocked CPU, kept at the supplied level throughout.
        unsafe {
            let check = |view: native::cpu::CurrentCpu<'_>| {
                let high = kernel as usize;
                let expected = if number & 1 == 1 && high >= 16 {
                    Some((high - 16, high))
                } else {
                    None
                };
                assert_eq!(view.dpc_stack_containing(high, 16), expected);
                assert!(view.dpc_stack_containing(high, 0).is_none());
                assert!(view
                    .dpc_stack_containing(high.wrapping_add(1), 16)
                    .is_none());
            };
            if level <= 2 {
                token::with_token::<token::AtMostDispatch, _>(|mut t| t.with_current_cpu(check));
            } else {
                token::with_token::<token::Interrupt, _>(|mut t| t.with_current_cpu(check));
            }
        }
        inline::ke::check(enabled);
    }
    use native::cpu::CpuCounter;
    let p = &raw mut cpu;
    // SAFETY: only this model owns the mock PRCB. Exercise the portable
    // update path with a fresh simulated interrupt transition each time.
    unsafe {
        macro_rules! local {
            ($op:expr) => {{
                inline::ke::start(p, enabled);
                let result = $op;
                inline::ke::check(enabled);
                result
            }};
        }
        assert_eq!(local!(native::cpu::current_number()), u32::from(number));
        assert_eq!(local!(native::cpu::current_mhz()), kernel);
        local!(CpuCounter::Interrupt.increment());
        assert_eq!(CpuCounter::Interrupt.sample(p), kernel.wrapping_add(1));
        assert_eq!(CpuCounter::ExceptionDispatch.sample(p), idle);
        assert_eq!(CpuCounter::SystemCall.sample(p), user);
        local!(CpuCounter::ExceptionDispatch.increment());
        local!(CpuCounter::SystemCall.increment());
        assert_eq!(CpuCounter::Interrupt.sample(p), kernel.wrapping_add(1));
        assert_eq!(CpuCounter::ExceptionDispatch.sample(p), idle.wrapping_add(1));
        assert_eq!(local!(native::cpu::current_activity()), (user.wrapping_add(1), idle));
        local!(CpuCounter::InterruptTime.increment());
        local!(CpuCounter::DpcTime.increment());
        local!(CpuCounter::UserTime.increment());
        local!(CpuCounter::KernelTime.increment());
        assert_eq!(local!(native::cpu::current_fault_activity()), (kernel, idle.wrapping_add(1)));
        assert_eq!(CpuCounter::DpcTime.sample(p), user.wrapping_add(1));
        assert_eq!(CpuCounter::KernelTime.sample(p), kernel.wrapping_add(1));
        assert_eq!(CpuCounter::UserTime.sample(p), user.wrapping_add(1));
    }
    assert!(sample.number == u32::from(number));
    assert!(sample.idle == idle && sample.total == kernel.wrapping_add(user));
}

#[test]
fn local_accounting() {
    for level in [0, 1, 2, 13] {
        for enabled in [false, true] {
            cpu_case(level, enabled, 17, u32::MAX, 2, 5);
        }
    }
    for (idle, total, expected) in [(0, 0, 0), (2, 8, 75), (21, 20, 0), (0, 9, 100)] {
        let counts = native::cpu::CpuTimes {
            number: 1,
            idle,
            total,
        };
        assert_eq!(counts.usage(), expected);
    }
}

#[cfg(kani)]
#[kani::proof]
fn local_sample() {
    let level = kani::any();
    kani::assume(level <= 15);
    cpu_case(
        level,
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
    );
}

#[cfg(test)]
#[path = "forward_tests.rs"]
mod forward_tests;

#[cfg(kani)]
#[kani::proof]
fn completion_unwind() {
    use native::forward::{unwind, Unwind};
    unsafe extern "system" fn stop(_: ddk::PDEVICE_OBJECT, _: ddk::PIRP, _: ddk::PVOID) -> i32 {
        0xc0000016u32 as i32
    }
    let status: i32 = kani::any();
    let cancel: bool = kani::any();
    let control: u8 = kani::any();
    let mut packet = ddk::Packet::zeroed();
    // SAFETY: two live frames. The only callback always keeps ownership.
    unsafe {
        let p = ddk::Packet::initialize(&raw mut packet);
        let top = (*p).stack;
        let lower = top.sub(1);
        (*p).CurrentLocation = 1;
        (*p).stack = lower;
        (*p).Cancel = u8::from(cancel);
        (*p).IoStatus.__bindgen_anon_1.Status = status;
        (*lower).Control = control;
        (*lower).CompletionRoutine = Some(stop);
        let called = (status >= 0 && control & 0x40 != 0)
            || (status < 0 && control & 0x80 != 0)
            || (cancel && control & 0x20 != 0);
        match unwind(p) {
            Unwind::Stopped => {
                assert!(called && (*p).stack == top && (*p).CurrentLocation == 2);
                assert!((*top).Control == 0);
            }
            Unwind::Finish(q) => {
                assert!(!called && q == p && (*p).CurrentLocation == 4);
                assert!((*p).stack == top.wrapping_add(2));
            }
            Unwind::Invalid | Unwind::AlreadyComplete => panic!("valid stack rejected"),
        }
        // If no routine ran, the upper frame received the pending bit.
        // Otherwise the stopping callback saw it in the header.
        assert!((*p).PendingReturned == control & 1);
    }
}


#[test]
fn dispatcher_scopes() {
    use native::dispatcher::Acquisition;
    use token::{with_token, Passive};
    ke::set_level(0);
    let mut lock = 0usize;
    let word = &raw mut lock;
    // SAFETY: these model objects are stable for the synchronous waits.
    unsafe {
        with_token::<Passive, _>(|token| {
            let mut steps = token.into_waits();
            steps.step(|token| {
                token.with_permit(word, |token| {
                    token.with_mutant(word, |_, how| {
                        assert!(how == Acquisition::Normal);
                        assert!(ddk::RETURNS.load(Ordering::Relaxed) == 0);
                    });
                    assert!(ddk::RETURNS.load(Ordering::Relaxed) == 1);
                });
            });
            assert!(ddk::RETURNS.load(Ordering::Relaxed) == 3);
            ddk::ABANDONED.store(true, Ordering::Relaxed);
            steps.step(|token| {
                token.with_mutant(word, |_, how| {
                    assert!(how == Acquisition::Abandoned);
                })
            });
        });
        assert!(ddk::RETURNS.load(Ordering::Relaxed) == 4);
        let data = AtomicUsize::new(0);
        with_token::<Passive, _>(|token| {
            token.with_reports(&data, |batch| {
                drop(batch.try_report().unwrap());
                assert!(!ddk::WAITING.load(Ordering::Relaxed));
            })
        });
        assert!(!ddk::WAITING.load(Ordering::Relaxed));
        let worker = with_token::<Passive, _>(|token| {
            token.with_reports(&data, |batch| {
                let report = batch.try_report().unwrap();
                drop(batch.try_report().unwrap());
                std::thread::spawn(move || {
                    while !ddk::WAITING.load(Ordering::Acquire) {
                        std::thread::yield_now();
                    }
                    report.data().store(1, Ordering::Relaxed);
                    drop(report);
                })
            })
        });
        // Check publication before thread join could supply another fence.
        assert!(data.load(Ordering::Relaxed) == 1);
        worker.join().unwrap();
        // Share this test because the KE model records one event identity.
        for flags in 0..16 {
            paging_case(flags);
        }
        #[cfg(not(kani))]
        for late in [false, true] {
            ddk::WAITING.store(false, Ordering::Relaxed);
            ddk::queue::LATE.store(late, Ordering::Relaxed);
            let mut status = 0;
            let borrowed = &mut status;
            let task = Box::new(123);
            let output = with_token::<Passive, _>(|token| {
                token.join_delayed(move |_| {
                    *borrowed = *task;
                    task
                })
            });
            assert_eq!((status, *output), (123, 123));
            if let Some(worker) = ddk::queue::WORKER.lock().unwrap().take() {
                worker.join().unwrap();
            }
        }
        for mode in 0..=4 {
            with_token::<Passive, _>(|token| forward_tests::synchronous_case(token, mode));
        }
        ddk::EVENT.store(ptr::null_mut(), Ordering::Relaxed);
    }
}

#[cfg(test)]
fn paging_case(flags: u8) {
    let (pending, driver_map, code, failed) = (
        flags & 1 != 0,
        flags & 2 != 0,
        flags & 4 != 0,
        flags & 8 != 0,
    );
    let status = if failed { -7 } else { 0 };
    let mut mdl = ddk::Mdl {
        ByteCount: 4096,
        MdlFlags: 2,
        MappedSystemVa: ptr::null_mut(),
    };
    ddk::MAPPING.store(0, Ordering::Relaxed);
    ddk::WAITING.store(false, Ordering::Relaxed);
    // SAFETY: this mock IRP never retains storage. An already signaled
    // pending completion must still take status from the pinned IOSB.
    let (result, information) = unsafe {
        token::with_token::<token::Passive, _>(|token| {
            token.page_io(&raw mut mdl, code, |p, event, iosb| {
                if driver_map {
                    (*p).MdlFlags |= 1;
                    (*p).MappedSystemVa = p.cast();
                }
                if pending {
                    (*iosb).__bindgen_anon_1.Status = status;
                    (*iosb).Information = 0x40;
                    ddk::KeSetEvent(event, 0, 0);
                    0x103
                } else {
                    status
                }
            })
        })
    };
    assert_eq!(result, status);
    // The byte count comes from the completed IOSB, not from before the wait.
    assert_eq!(information, if pending { 0x40 } else { 0 });
    assert_eq!(ddk::WAITING.load(Ordering::Relaxed), pending);
    let sync = code && !failed;
    let expected =
        u8::from(sync && !driver_map) + 2 * u8::from(sync) + 4 * u8::from(sync || driver_map);
    assert_eq!(ddk::MAPPING.load(Ordering::Relaxed), expected);
}

fn pte_case(old: usize, value: usize, expected: usize) {
    use native::pte::PteWord;
    let slot = AtomicUsize::new(old);
    let previous = PteWord(value).replace(&slot, Some(PteWord(expected)));
    assert!(previous.0 == old);
    let after = if old == expected { value } else { old };
    assert!(slot.load(Ordering::SeqCst) == after);
    assert!(PteWord(old).replace(&slot, None).0 == after);
    assert!(slot.load(Ordering::SeqCst) == old);
}
#[test]
fn pte_words() {
    use native::pte::PteWord;
    for old in [0, 1, 2, 64, 128, usize::MAX] {
        pte_case(old, !old, old);
        pte_case(old, !old, !old);
        let mut slot = old;
        // SAFETY: a private, initialized aligned native word.
        let seen =
            unsafe { native::pte::publish(&raw mut slot, PteWord(!old), Some(PteWord(old))) };
        assert!(seen.0 == old && slot == !old);
        #[cfg(not(target_arch = "aarch64"))]
        {
            assert_eq!(seen.dirty(), old & 64 != 0);
            assert_eq!(seen.writable(), old & 2 != 0);
        }
        #[cfg(target_arch = "aarch64")]
        {
            assert_eq!(seen.dirty(), old & 128 == 0);
            assert_eq!(seen.writable(), old & (1 << 55) != 0);
        }
    }
}
#[cfg(kani)]
#[kani::proof]
fn pte_publication() {
    pte_case(kani::any(), kani::any(), kani::any());
}

#[test]
fn user_bytes() {
    let mut seed = [1u8, 2, 3, 4, 5, 6];
    let mut out = [0x5a_u8; 8];
    ke::set_level(0);
    // SAFETY: mock copies operate on our local arrays. Null is used
    // only for empty transfers and the modeled preflight rejection.
    unsafe {
        token::with_token::<token::Passive, _>(|mut t| {
            assert_eq!(t.probe_capture_bytes::<0>(ptr::null(), 0, 1), Ok([]));
            assert_eq!(
                t.probe_capture_bytes::<6>(seed.as_ptr(), 3, 1),
                Err(0x80000002u32 as i32)
            );
            assert_eq!(
                t.probe_write_bytes::<1>(ptr::null_mut(), 1, 1, || panic!("consumed ID")),
                Err(-1)
            );
            for i in 0..6 {
                probe::COPY_LIMIT.store(i, Ordering::Relaxed);
                assert_eq!(t.probe_capture_bytes::<6>(seed.as_ptr(), 1, 1), Err(-1));
                out.fill(0x5a);
                assert_eq!(
                    t.probe_write_bytes(out.as_mut_ptr(), 1, 1, || seed),
                    Err(-1)
                );
                assert_eq!(&out[..i], &seed[..i]);
                assert!(out[i..].iter().all(|v| *v == 0x5a));
            }
            probe::COPY_LIMIT.store(usize::MAX, Ordering::Relaxed);
            let owned = t.probe_capture_bytes::<6>(seed.as_ptr(), 1, 1).unwrap();
            seed.fill(0);
            assert_eq!(owned, [1, 2, 3, 4, 5, 6]);
            assert_eq!(
                t.probe_write_bytes(out.as_mut_ptr(), 1, 0, || owned),
                Ok(())
            );
            assert_eq!(out, [1, 2, 3, 4, 5, 6, 0x5a, 0x5a]);
        });
    }
}

#[test]
fn uart_window() {
    use native::uart::{Bank, Read, Write};
    assert!(Bank::<true>::valid_base(65528));
    assert!(!Bank::<true>::valid_base(65529));
    assert!(!Bank::<false>::valid_base(usize::MAX - 6));
    assert!(!Bank::<false>::valid_base(0));
    let mut device = [0u8; 10];
    device[6] = 0x60;
    // SAFETY: the middle eight bytes stand in for volatile registers.
    // Never execute privileged port instructions on the host.
    unsafe {
        Bank::<false>::with(device.as_mut_ptr().add(1), |mut bank| {
            bank.write(Write::TransmitOrDivisorLow, 9);
            bank.write(Write::Scratch, 17);
            assert_eq!(bank.read(Read::Scratch), 17);
            assert_eq!(bank.read(Read::LineStatus), 0x60);
        })
        .unwrap();
    }
    assert_eq!(device, [0, 9, 0, 0, 0, 0, 0x60, 0, 17, 0]);
}

fn worker_case(flags: u32, processed: u32) {
    use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
    let info = AtomicU32::new(flags);
    let dynamic = AtomicI32::new(0);
    let work = AtomicU32::new(processed);
    let counters = WorkerCounts::new(&info, &dynamic, &work);
    assert!(counters.may_grow() == (flags & 2 != 0) && counters.user_wait() == (flags & 4 != 0));
    assert!(!counters.start_dynamic(|| false));
    assert!(dynamic.load(SeqCst) == 0);
    let started = counters.start_dynamic(|| {
        if !counters.enter() {
            return false;
        }
        assert!(info.load(SeqCst) == flags + 8);
        counters.record_item();
        assert!(counters.retire_dynamic());
        true
    });
    assert!(started == (flags & 1 == 0 && flags <= u32::MAX - 8));
    assert!(info.load(SeqCst) == flags && dynamic.load(SeqCst) == 0);
    assert!(counters.processed() == processed.wrapping_add(started as u32));
}
#[test]
fn interlocked_fields() {
    for flags in 0..8 {
        worker_case(flags, u32::MAX);
        worker_case(!flags, 17);
    }
}
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(3)]
fn worker_accounting() {
    worker_case(kani::any(), kani::any());
}

fn frame_case(size: u16, count: i8, index: i8) {
    use core::mem::size_of;
    let base = size_of::<ddk::_IRP>();
    let stride = size_of::<ddk::_IO_STACK_LOCATION>();
    let offset = native::irp::frame_offset(size, count, index);
    let room = usize::from(size).saturating_sub(base) / stride;
    assert!(offset.is_some() == (index > 0 && index <= count && count as usize <= room));
    if let Some(start) = offset {
        assert!(start >= base && start + stride <= usize::from(size));
        assert!(start + stride == base + index as usize * stride);
    }
}

#[cfg(kani)]
#[kani::proof]
fn irp_frame_bounds() {
    frame_case(kani::any(), kani::any(), kani::any());
}

fn list_case(mask: u8) {
    use core::mem::MaybeUninit;
    use intrusive::{Detached, List};
    struct Waiting;
    let mut head = MaybeUninit::<ddk::LIST_ENTRY>::uninit();
    let mut nodes = MaybeUninit::<[ddk::LIST_ENTRY; 3]>::uninit();
    let head = head.as_mut_ptr();
    let base = nodes.as_mut_ptr().cast::<ddk::LIST_ENTRY>();
    // SAFETY: disjoint stable nodes, one sentinel, private until both
    // walks are complete. No pointer survives the scope.
    unsafe {
        head.write(ddk::LIST_ENTRY {
            Flink: head,
            Blink: head,
        });
        List::<Waiting>::with_exclusive(head, |list| {
            list.extract_if(|_| panic!("empty"), |_| panic!("sentinel"));
            for i in 0..3 {
                list.push_back(Detached::adopt(base.add(i)));
            }
            let mut visits = 0;
            let mut taken = 0u8;
            list.extract_if(
                |view| {
                    let i = visits;
                    visits += 1;
                    assert!(view.as_ptr() == base.add(i));
                    mask & (1 << i) != 0
                },
                |ticket| {
                    let p = ticket.into_raw();
                    assert!((*p).Flink == p && (*p).Blink == p);
                    let i = p.offset_from(base) as usize;
                    assert!(i < 3 && taken & (1 << i) == 0);
                    taken |= 1 << i;
                },
            );
            assert!(visits == 3 && taken == mask & 7);
            let mut cursor = head;
            for i in 0..3 {
                if mask & (1 << i) == 0 {
                    let p = base.add(i);
                    assert!((*cursor).Flink == p && (*p).Blink == cursor);
                    cursor = p;
                }
            }
            assert!((*cursor).Flink == head && (*head).Blink == cursor);
            list.extract_if(
                |_| true,
                |ticket| {
                    let _ = ticket.into_raw();
                },
            );
            assert!((*head).Flink == head && (*head).Blink == head);

            // Native filter contexts insert at the front. Only the first
            // match is detached and its old link words stay untouched.
            for i in 0..3 {
                list.push_front(Detached::adopt(base.add(i)));
            }
            let mut remaining = 3;
            let picked = list.take_first_native(|view| {
                remaining -= 1;
                assert!(view.as_ptr() == base.add(remaining));
                mask & (1 << remaining) != 0
            });
            let mut prev = head;
            let mut matched = false;
            for i in (0..3).rev() {
                let p = base.add(i);
                if !matched && mask & (1 << i) != 0 {
                    assert!(remaining == i && picked.is_some());
                    assert!((*p).Blink == prev);
                    assert!((*p).Flink == if i == 0 { head } else { base.add(i - 1) });
                    matched = true;
                } else {
                    assert!((*prev).Flink == p && (*p).Blink == prev);
                    prev = p;
                }
            }
            assert!((*prev).Flink == head && (*head).Blink == prev);
            assert!(matched == picked.is_some());
            if let Some(ticket) = picked {
                assert!(ticket.into_raw() == base.add(remaining));
            }
            while let Some(node) = list.take_first_native(|_| true) {
                let _ = node.into_raw();
            }
            assert!((*head).Flink == head && (*head).Blink == head);
        });
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(5)]
fn intrusive_membership() {
    list_case(kani::any());
}

#[cfg(all(test, not(kani)))]
#[test]
fn list_membership_and_immediate_free() {
    use intrusive::{Detached, List};
    for mask in 0..8 {
        list_case(mask);
    }
    let mut head = core::mem::MaybeUninit::<ddk::LIST_ENTRY>::uninit();
    let head = head.as_mut_ptr();
    let mut count = 0;
    // SAFETY: release each allocation as soon as the list hands it back.
    // Miri checks the next iteration doesn't follow its retired links.
    unsafe {
        head.write(ddk::LIST_ENTRY {
            Flink: head,
            Blink: head,
        });
        List::<()>::with_exclusive(head, |list| {
            for _ in 0..8 {
                let p = Box::into_raw(Box::new(ddk::LIST_ENTRY {
                    Flink: head,
                    Blink: head,
                }));
                list.push_back(Detached::adopt(p));
            }
            list.extract_if(
                |_| true,
                |node| {
                    drop(Box::from_raw(node.into_raw()));
                    count += 1;
                },
            );
        });
    }
    assert_eq!(count, 8);
}

#[cfg(all(test, not(kani)))]
#[test]
fn retired_callbacks() {
    type Storage = core::mem::MaybeUninit<[u64; 8]>;
    struct Header {
        next: *mut Header,
    }
    struct Record(usize);
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    impl Drop for Record {
        fn drop(&mut self) {
            assert_eq!(DROPS.fetch_add(1, Ordering::Relaxed), self.0);
        }
    }
    extern "system" fn alloc(_: u32, bytes: usize, _: u32) -> *mut c_void {
        assert!(bytes <= core::mem::size_of::<Storage>());
        Box::into_raw(Box::new(Storage::uninit())).cast()
    }
    unsafe extern "system" fn free(p: *mut c_void, _: u32) {
        // SAFETY: matching allocation from alloc().
        drop(unsafe { Box::from_raw(p.cast::<Storage>()) });
    }
    unsafe fn next(p: *mut Header) -> *mut *mut Header {
        // SAFETY: no read before first push.
        unsafe { &raw mut (*p).next }
    }
    let pool = TaggedPool {
        kind: 0,
        tag: 0,
        allocate: alloc,
        free,
    };
    // SAFETY: headers contain a dedicated, private retirement link.
    unsafe {
        let mut retired = Retired::new(next);
        for n in (0..4).rev() {
            retired.push(Callback::new(&pool, Record(n)).unwrap());
        }
        assert_eq!(DROPS.load(Ordering::Relaxed), 0);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), 4);
}

#[cfg(all(test, not(kani)))]
#[test]
fn leaf_dispatch() {
    use constants::*;
    use core::mem::size_of;
    use native::irp::{dispatch, Done, Request};
    const SIZE: usize = size_of::<ddk::FILE_STANDARD_INFORMATION>();
    for n in [0, 1, 2, 3, 127] {
        for i in [-128, -1, 0, 1, 2, 127] {
            for bytes in [0, 1, 255, 512, u16::MAX] {
                frame_case(bytes, n, i);
            }
        }
    }
    for case in 0..12 {
        let mut packet = ddk::Packet::zeroed();
        let mut file = ddk::File {
            Flags: 2,
            PrivateCacheMap: ptr::null_mut(),
        };
        let mut output = [0xa5u8; SIZE + 2];
        // SAFETY: contiguous packet, private output and file. Invalid
        // descriptors must be refused before accessing a stack arm.
        unsafe {
            let irp = ddk::Packet::initialize(&raw mut packet);
            let sp = (*irp).stack;
            (*sp).FileObject = &raw mut file;
            (*sp).MajorFunction = [0, 2, 3, 4, 5, 5, 5, 5, 0x11, 0xff, 4, 4][case];
            (*sp).Parameters.Write.Length = 1234;
            (*sp).Parameters.QueryFile.Length = if case == 5 {
                SIZE as u32 - 1
            } else {
                SIZE as u32
            };
            (*sp).Parameters.QueryFile.FileInformationClass = if case == 6 { 0 } else { 5 };
            if case != 7 {
                (*irp).AssociatedIrp.SystemBuffer = output.as_mut_ptr().add(1).cast();
            }
            if case == 10 {
                (*irp).stack = sp.sub(1);
            }
            if case == 11 {
                (*irp).Size -= 1;
            }
            let status = dispatch(irp, 0, |r| {
                assert!(case < 10);
                match r {
                    Request::Create(f) | Request::Close(f) => {
                        f.mark_synchronous_non_cached();
                        Done::success()
                    }
                    Request::Write(w) => {
                        assert_eq!(w.length(), 1234);
                        w.accepted()
                    }
                    Request::Read => Done::eof(),
                    Request::Query(q) => q.empty_file(),
                    Request::Lock => Done::success(),
                    Request::Other => Done::unsupported(),
                }
            });
            let expected = match case {
                2 => STATUS_END_OF_FILE,
                5 => STATUS_INFO_LENGTH_MISMATCH,
                6 => STATUS_INVALID_INFO_CLASS,
                7 | 10 | 11 => STATUS_INVALID_PARAMETER,
                9 => STATUS_INVALID_DEVICE_REQUEST,
                _ => 0,
            };
            assert_eq!(status, expected);
            assert!((*irp).completed);
            assert_eq!((*irp).IoStatus.__bindgen_anon_1.Status, expected);
            assert_eq!(
                (*irp).IoStatus.Information,
                match case {
                    3 => 1234,
                    4 => SIZE,
                    _ => 0,
                }
            );
        }
        assert_eq!(file.PrivateCacheMap.addr(), usize::from(case < 2));
        let mut expected = [0xa5u8; SIZE + 2];
        if case == 4 {
            expected[1..=SIZE].fill(0);
            expected[17] = 1;
        }
        assert_eq!(output, expected);
    }
}

#[cfg(all(test, not(kani)))]
#[test]
fn cancel_queue_ownership() {
    use native::irp::{CancelContext, CancelQueue, Completion, LockedQueue};
    use token::{with_token, AtMostDispatch};
    struct Timer(ddk::PIRP);
    // SAFETY: the queue has exclusive access to the sole attachment slot.
    unsafe impl CancelContext for Timer {
        unsafe fn request_slot(p: *mut Self) -> *mut ddk::PIRP {
            unsafe { &raw mut (*p).0 }
        }
    }
    fn match_one(q: &mut LockedQueue<'_, '_, Timer>) -> Option<Completion> {
        let mut result = None;
        let mut removed = false;
        q.extract_if(
            |_, _| true,
            |context, right| {
                assert!(!removed);
                // SAFETY: the model retains this context through delivery.
                assert!(unsafe { (*context).0.is_null() });
                removed = true;
                result = right;
            },
        );
        assert!(removed);
        result
    }
    type Queue = CancelQueue<Timer>;
    for case in 0..6 {
        ke::enter(0);
        let mut storage = core::mem::MaybeUninit::<Queue>::uninit();
        let queue = storage.as_mut_ptr();
        let mut packet = ddk::Packet::zeroed();
        let mut timer = Timer(ptr::null_mut());
        let context = &raw mut timer;
        // SAFETY: one resident queue, a live packet, a distinct timer.
        // Model the interval between cancel slot exchange and callback
        // entry by running expiry or matching on behalf of another CPU.
        unsafe {
            Queue::initialize(queue);
            let irp = ddk::Packet::initialize(&raw mut packet);
            (*irp).Cancel = u8::from(case == 0);
            with_token::<AtMostDispatch, _>(|mut token| {
                let submitted =
                    Queue::with(queue, &mut token, |q| q.enqueue(irp, context, Some(|| {})));
                if case == 0 {
                    assert_eq!(submitted, Err(constants::STATUS_CANCELLED));
                    assert_eq!((*(*irp).stack).Control, 0);
                    assert!((*irp).CancelRoutine.is_none() && (*context).0.is_null());
                    return;
                }
                assert_eq!(submitted, Ok(()));
                assert_eq!((*(*irp).stack).Control, 1);
                assert_eq!((*context).0, irp);
                let cancel = matches!(case, 1 | 4 | 5);
                if cancel {
                    ddk::IoAcquireCancelSpinLock(&raw mut (*irp).CancelIrql);
                    (*irp).Cancel = 1;
                    assert!(ddk::IoSetCancelRoutine(irp, None).is_some());
                }
                let result = match case {
                    2 | 4 => Queue::with(queue, &mut token, |q| q.expire(context)),
                    3 | 5 => Queue::with(queue, &mut token, match_one),
                    _ => None,
                };
                let right = if cancel {
                    assert!(result.is_none());
                    let (right, cleanup) = Queue::cancelled(&mut token, irp, |p| p);
                    assert_eq!(cleanup, (case == 1).then_some(context));
                    right
                } else {
                    result.unwrap()
                };
                assert!((*context).0.is_null());
                assert_eq!(ke::KeGetCurrentIrql(), 0);
                if case == 3 {
                    let mut head = core::mem::MaybeUninit::<ddk::LIST_ENTRY>::uninit();
                    let head = head.as_mut_ptr();
                    head.write(ddk::LIST_ENTRY {
                        Flink: head,
                        Blink: head,
                    });
                    right.defer(head, 0);
                    assert!(!(*irp).completed);
                    native::irp::complete_deferred(head, 2);
                    assert!((*head).Flink == head && (*head).Blink == head);
                    native::irp::complete_deferred(head, 2);
                } else {
                    right.complete(0, 0);
                }
                assert!((*irp).completed);
                // A late DPC can still own the timer, never the request.
                Queue::with(queue, &mut token, |q| {
                    assert!(q.expire(context).is_none());
                    q.extract_if(|_, _| panic!("still queued"), |_, _| panic!("duplicate"));
                });
            });
        }
    }
}

unsafe extern "system" fn tick(device: ddk::PDEVICE_OBJECT, context: ddk::PVOID) {
    assert!(ke::KeGetCurrentIrql() == 2);
    // SAFETY: the model supplies a counter live through detach.
    unsafe {
        assert!(!(*device).Timer.is_null());
        *context.cast::<u8>() += 1;
    }
}

fn timer_case(mask: u8) {
    use native::timer_queue::TimerQueue;
    use token::{with_token, AtMostDispatch};
    static Q: TimerQueue = TimerQueue::new();
    let mut a = ddk::Device {
        Timer: ptr::null_mut(),
    };
    let mut b = ddk::Device {
        Timer: ptr::null_mut(),
    };
    let mut first = core::mem::MaybeUninit::<ddk::_IO_TIMER>::uninit();
    let mut second = core::mem::MaybeUninit::<ddk::_IO_TIMER>::uninit();
    let t1 = first.as_mut_ptr();
    let t2 = second.as_mut_ptr();
    let mut x = 0u8;
    let mut y = 0u8;
    let pa = &raw mut a;
    let pb = &raw mut b;
    let on_a = mask & 1 != 0;
    let on_b = mask & 2 != 0;
    let stop = mask & 4 != 0;
    let remove_first = mask & 8 != 0;
    ke::enter(2);
    // SAFETY: one synchronous model owns both devices, both nonmoving
    // allocations and both callback counters until the queue is empty.
    unsafe {
        with_token::<AtMostDispatch, _>(|mut token| {
            assert!(Q.register(
                &mut token,
                pa,
                tick,
                (&raw mut x).cast(),
                || t1,
                |_| panic!("unused")
            ));
            assert!(Q.register(
                &mut token,
                pb,
                tick,
                (&raw mut y).cast(),
                || t2,
                |_| panic!("unused")
            ));
            Q.set_enabled(&mut token, pa, on_a);
            Q.set_enabled(&mut token, pa, on_a);
            Q.set_enabled(&mut token, pb, on_b);
            if stop {
                Q.set_enabled(&mut token, pa, false);
                Q.set_enabled(&mut token, pa, false);
            }
            Q.dispatch(&mut token);
            assert!(x == u8::from(on_a && !stop));
            assert!(y == u8::from(on_b));
            let (gone, live, old, current) = if remove_first {
                (pa, pb, t1, t2)
            } else {
                (pb, pa, t2, t1)
            };
            assert!(Q.detach(&mut token, gone, Some(old)) == Some(old));
            assert!((*gone).Timer.is_null() && (*old).TimerEnabled == 0);
            assert!(Q.detach(&mut token, gone, None).is_none());
            Q.dispatch(&mut token);
            assert!(x == u8::from(on_a && !stop) * if remove_first { 1 } else { 2 });
            assert!(y == u8::from(on_b) * if remove_first { 2 } else { 1 });
            assert!(Q.detach(&mut token, live, None) == Some(current));
            Q.dispatch(&mut token);
        })
    }
    // Two registrations take two scopes each, three state updates,
    // three dispatches and three removals. Stop adds two more scopes.
    ke::check(2, false, if stop { 15 } else { 13 });
}

#[cfg(all(test, not(kani)))]
fn timer_publication() {
    use native::timer_queue::TimerQueue;
    use token::{with_token, AtMostDispatch};
    static Q: TimerQueue = TimerQueue::new();
    let mut device = ddk::Device {
        Timer: ptr::null_mut(),
    };
    let p = &raw mut device;
    let mut calls = 0u8;
    let mut stale = 0u8;
    let mut freed = false;
    let allocate = || Box::into_raw(Box::<ddk::_IO_TIMER>::new_uninit()).cast::<ddk::_IO_TIMER>();
    ke::enter(0);
    // SAFETY: model publication by a competing caller inside the unlocked
    // allocation window. Every successful allocation is reclaimed once.
    unsafe {
        with_token::<AtMostDispatch, _>(|mut token| {
            assert!(!Q.register(
                &mut token,
                p,
                tick,
                ptr::null_mut(),
                ptr::null_mut,
                |_| panic!("null free")
            ));
            assert!((*p).Timer.is_null());
            assert!(Q.register(
                &mut token,
                p,
                tick,
                (&raw mut stale).cast(),
                || {
                    ke::check(0, false, 2);
                    with_token::<AtMostDispatch, _>(|mut other| {
                        assert!(Q.register(
                            &mut other,
                            p,
                            tick,
                            (&raw mut stale).cast(),
                            allocate,
                            |_| panic!("unused")
                        ));
                        Q.set_enabled(&mut other, p, true);
                    });
                    allocate()
                },
                |unused| {
                    ke::check(0, false, 6);
                    assert!(unused != (*p).Timer);
                    drop(Box::from_raw(
                        unused.cast::<core::mem::MaybeUninit<ddk::_IO_TIMER>>(),
                    ));
                    freed = true;
                }
            ));
            assert!(freed);
            assert!(Q.register(
                &mut token,
                p,
                tick,
                (&raw mut calls).cast(),
                || panic!("duplicate"),
                |_| panic!("unused")
            ));
            Q.dispatch(&mut token);
            assert_eq!((calls, stale), (1, 0));
            assert!(Q.detach(&mut token, p, Some(ptr::null_mut())).is_none());
            let timer = Q.detach(&mut token, p, None).unwrap();
            drop(Box::from_raw(timer));
            Q.dispatch(&mut token);
            assert_eq!((calls, stale), (1, 0));
        })
    }
    ke::check(0, false, 11);
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(4)]
fn timer_membership() {
    timer_case(kani::any());
}

#[cfg(kani)]
#[kani::proof]
fn terminated_name_layout() {
    let n: usize = kani::any();
    match ownership::name_layout(n) {
        Ok((length, capacity, bytes)) => {
            assert!(n <= 32767);
            assert!(usize::from(length) == n * 2);
            assert!(bytes == n * 2 + 2);
            assert!(usize::from(capacity) == bytes.min(65534));
        }
        Err(e) => assert!(n > 32767 && e == NameError::TooLong),
    }
}

fn name_case(n: usize, value: u16, fault: bool, oom: bool) {
    assert!(n <= 3);
    let pool = TaggedPool {
        kind: 1,
        tag: MODEL_NAME_TAG,
        allocate: if oom { refuse } else { allocate },
        free,
    };
    // SAFETY: the model has room for three counted units and one terminator.
    let result = unsafe {
        pool.try_name_with(n, |text| {
            assert!(!oom && text.len() == n);
            if fault {
                if n > 0 {
                    text[0] = value;
                }
                return Err(-5);
            }
            text.fill(value);
            Ok(())
        })
    };
    if oom {
        assert!(result.err() == Some(NameError::NoMemory));
    } else if fault {
        assert!(result.err() == Some(NameError::Copy(-5)));
    } else if n != 0 && value == 0 {
        assert!(result.err() == Some(NameError::Invalid));
    } else {
        let Ok(name) = result else {
            panic!("name rejected")
        };
        assert!(name.units().len() == n);
        for &unit in name.units() {
            assert!(unit == value);
        }
        // SAFETY: the model owns the initialized extra unit as well.
        assert!(unsafe { *name.parts().buffer.add(n) } == 0);
    }
    assert!(LIVE.load(Ordering::Relaxed) == 0);
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(6)]
fn terminated_name_capture() {
    let n = kani::any();
    kani::assume(n <= 3);
    name_case(n, kani::any(), kani::any(), kani::any());
}

#[test]
fn joined_names() {
    use self::std::alloc::{alloc, dealloc, Layout};
    fn layout() -> Layout {
        Layout::from_size_align(65536, 2).unwrap()
    }
    unsafe extern "system" fn big(_: u32, bytes: usize, _: u32) -> *mut c_void {
        assert!(bytes <= 65536);
        unsafe { alloc(layout()).cast() }
    }
    unsafe extern "system" fn release(p: *mut c_void, _: u32) {
        unsafe { dealloc(p.cast(), layout()) }
    }
    let pool = TaggedPool {
        kind: 1,
        tag: 0,
        allocate: big,
        free: release,
    };
    // SAFETY: matching allocator pair and private storage.
    unsafe {
        for size in [0, isize::MAX as usize + 1, usize::MAX] {
            assert!(pool.with_scratch::<u16, _>(size, |_| ()).is_none());
        }
        let path = pool.join_name(&[&[1, 2], &[], &[3]]).unwrap();
        assert_eq!(path.units(), &[1, 2, 3]);
        let p = path.into_parts();
        assert_eq!(*p.buffer.add(3), 0);
        release(p.buffer.cast_mut().cast(), 0);
        let last = self::std::vec![7; 32767];
        let max = pool.join_name(&[&last]).unwrap();
        assert_eq!(max.parts().maximum_length, 65534);
        assert_eq!(*max.parts().buffer.add(32767), 0);
        assert_eq!(
            pool.join_name(&[&last, &[1]]).err(),
            Some(NameError::TooLong)
        );
        assert_eq!(
            pool.with_scratch::<u16, _>(12, |p| {
                p.add(5).write(42);
                p.add(5).read()
            }),
            Some(42)
        );
    }
}

fn protected_data_case(value: u32, level: u8, remove_first: bool) {
    use crate::native::locks::{FastList, GuardedMutex, PushLock};
    use intrusive::Detached;
    static STATE: PushLock<u32> = PushLock::new(0);
    static JOBS: FastList<()> = FastList::new();
    static SESSIONS: GuardedMutex<Option<u32>> = GuardedMutex::new(None);
    let mut nodes = core::mem::MaybeUninit::<[ddk::LIST_ENTRY; 2]>::uninit();
    let first = nodes.as_mut_ptr().cast::<ddk::LIST_ENTRY>();
    // SAFETY: a single initialization, stable nodes until removal, and
    // one modeled execution token at a legal waitable level.
    unsafe {
        ddk::start_private(ddk::PUSH_EXCLUSIVE, level, ptr::null_mut());
        token::with_token::<token::BelowDispatch, _>(|t| {
            let mut steps = t.into_waits();
            steps.step(|mut t| {
                STATE.write(&mut t, |data| {
                    ddk::inside();
                    *data = value;
                });
            });
            let word = ddk::address();
            ddk::finish();
            ddk::start_private(ddk::PUSH_SHARED, level, word);
            let observed = steps.step(|mut t| {
                STATE.read(&mut t, |data| {
                    ddk::inside();
                    *data
                })
            });
            assert!(observed == value);
            ddk::finish();
        });

        SESSIONS.initialize();
        let address = ddk::address();
        token::with_token::<token::Passive, _>(|mut t| {
            SESSIONS.with(&mut t, |slot| {
                ddk::inside();
                assert!(slot.replace(value).is_none());
            });
        });
        ddk::finish();
        ddk::start_private(ddk::GUARDED, level, address);
        let removed = token::with_token::<token::BelowDispatch, _>(|mut t| {
            SESSIONS.with(&mut t, |slot| {
                ddk::inside();
                slot.take()
            })
        });
        ddk::finish();
        assert!(removed == Some(value));

        JOBS.initialize();
        let lock = ddk::address();
        let second = first.add(1);
        token::with_token::<token::Passive, _>(|mut t| {
            JOBS.with(&mut t, |list| {
                ddk::inside();
                list.push_back(Detached::adopt(first));
                list.push_back(Detached::adopt(second));
            });
        });
        ddk::finish();
        ddk::start_private(ddk::FAST, level, lock);
        token::with_token::<token::BelowDispatch, _>(|mut t| {
            JOBS.with(&mut t, |list| {
                ddk::inside();
                let (a, b) = if remove_first {
                    (first, second)
                } else {
                    (second, first)
                };
                assert!(list.remove(a).unwrap().into_raw() == a);
                assert!(list.remove(a).is_none());
                assert!(list.remove(b).unwrap().into_raw() == b);
                list.visit_while(|_| panic!("retired member"));
            });
        });
        ddk::finish();
    }
}

#[test]
fn private_lock_modes_and_membership() {
    let _model = LOCK_MODEL.lock().unwrap();
    protected_data_case(42, 1, false);
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(4)]
fn protected_data() {
    protected_data_case(kani::any(), u8::from(kani::any::<bool>()), kani::any());
}

#[test]
fn property_ownership_and_replacement() {
    use native::{live_saved, saved::SavedProperties, FAIL_SAVED};
    let _model = LOCK_MODEL.lock().unwrap();
    static STORE: SavedProperties = SavedProperties::new();

    struct Probe<'a> {
        token: token::RunToken<'a, token::BelowDispatch>,
        word: *mut usize,
    }
    impl Probe<'_> {
        fn replace(&mut self, device: usize, value: Option<(u32, &[u8])>) -> Option<bool> {
            ddk::start_private(ddk::PUSH_EXCLUSIVE, 0, self.word);
            let input = value.map(|(kind, bytes)| {
                let data = if bytes.is_empty() {
                    ptr::null()
                } else {
                    bytes.as_ptr()
                };
                (kind, data, bytes.len() as u32)
            });
            // SAFETY: each source stays live and unchanged through capture.
            let result = unsafe { STORE.replace(&mut self.token, device, input) };
            if result.is_some() {
                self.word = ddk::address();
                ddk::finish();
            }
            result
        }

        fn read(&mut self, device: usize) -> Option<(u32, std::vec::Vec<u8>)> {
            ddk::start_private(ddk::PUSH_SHARED, 0, self.word);
            // SAFETY: no reentry. All bytes in this test came from u8 slices.
            let result = unsafe {
                STORE.read(&mut self.token, device, |kind, bytes| {
                    ddk::inside();
                    (kind, bytes.iter().map(|b| b.assume_init()).collect())
                })
            };
            self.word = ddk::address();
            ddk::finish();
            result
        }
    }

    ke::set_level(0);
    // SAFETY: serialized model at passive level throughout.
    unsafe { token::with_token::<token::BelowDispatch, _>(exercise) }

    fn exercise(token: token::RunToken<'_, token::BelowDispatch>) {
        let mut store = Probe {
            token,
            word: ptr::null_mut(),
        };
        let mut data = [7u8, 8, 9];
        assert_eq!(store.read(1), None);
        assert_eq!(store.replace(1, Some((3, &data))), Some(false));
        data[0] = 12;
        assert_eq!(store.replace(2, Some((4, &[]))), Some(false));
        assert_eq!(store.read(1), Some((3, std::vec![7, 8, 9])));
        assert_eq!(store.read(2), Some((4, std::vec![])));
        assert_eq!(store.replace(1, Some((5, &data[..1]))), Some(true));
        assert_eq!(store.read(1), Some((5, std::vec![12])));
        assert_eq!(store.read(2), Some((4, std::vec![])));
        assert_eq!(store.replace(2, None), Some(true));
        assert_eq!(store.replace(2, None), Some(false));
        assert_eq!(live_saved(), 1);

        FAIL_SAVED.store(true, Ordering::Relaxed);
        assert_eq!(store.replace(1, Some((6, &data))), None);
        assert_eq!(store.read(1), Some((5, std::vec![12])));
        assert_eq!(store.replace(1, None), Some(true));
        assert_eq!(live_saved(), 0);
    }
}

mod handles {
    use crate::KernelHandles;
    use core::{ffi::c_void, ptr};
    type Raw = *mut c_void;
    const STATUS_INVALID_HANDLE: i32 = 0xc0000008u32 as i32;
    use crate::{
        ke,
        token::{with_token, Passive, RunToken},
    };
    use core::cell::Cell;

    unsafe extern "system" fn close(raw: Raw) -> i32 {
        // SAFETY: every accepted test handle points to its own live counter.
        let closes = unsafe { &*raw.cast::<Cell<u8>>() };
        assert_eq!(closes.get(), 0);
        closes.set(1);
        -3 // Cleanup must never replace an operation's return status.
    }

    fn handles<'b>() -> KernelHandles<RunToken<'b, Passive>> {
        KernelHandles {
            is_kernel: |p| p.addr() != 1,
            current_irql: |_| ke::KeGetCurrentIrql(),
            close,
        }
    }

    fn lifecycle(status: i32, transfer: bool, early: bool) {
        let closes = Cell::new(0u8);
        let raw = ptr::from_ref(&closes).cast_mut().cast();
        ke::set_level(0);
        // SAFETY: a passive frame with a private slot, valid until the end
        // of this function. Failed opens deliberately leave the slot set.
        let result = unsafe {
            with_token::<Passive, _>(|passive| {
                let (result, owner) = handles().open(&passive, |out| {
                    out.write(raw);
                    status
                })?;
                assert_eq!(owner.as_raw(), raw);
                assert_eq!(closes.get(), 0);
                if early {
                    return Err(-2);
                }
                if transfer {
                    let handed_off = owner.into_raw();
                    assert_eq!(handed_off, raw);
                    assert_eq!(closes.get(), 0);
                    close(handed_off);
                }
                Ok(result)
            })
        };
        let expected = if status < 0 {
            Err(status)
        } else if early {
            Err(-2)
        } else {
            Ok(status)
        };
        assert_eq!(result, expected);
        assert_eq!(closes.get(), u8::from(status >= 0));
    }

    #[cfg(kani)]
    #[kani::proof]
    fn kernel_handle_ownership() {
        lifecycle(kani::any(), kani::any(), kani::any());
    }

    #[test]
    fn failed_open_early_return_and_native_transfer() {
        for status in [i32::MIN, -1, 0, 1, i32::MAX] {
            for transfer in [false, true] {
                for early in [false, true] {
                    lifecycle(status, transfer, early);
                }
            }
        }
    }

    #[test]
    fn no_close_for_a_null_or_rejected_slot() {
        ke::set_level(0);
        // SAFETY: the mock classifier rejects the sentinel before any
        // access. The mock close must never be called for these values.
        unsafe {
            with_token::<Passive, _>(|passive| {
                for raw in [ptr::null_mut(), ptr::without_provenance_mut(1)] {
                    let result = handles().open(&passive, |out| {
                        out.write(raw);
                        0
                    });
                    assert!(matches!(result, Err(STATUS_INVALID_HANDLE)));
                }
            });
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "ZwClose above PASSIVE_LEVEL")]
    fn native_raise_is_caught_before_close() {
        let closes = Cell::new(0u8);
        ke::set_level(0);
        // SAFETY: a live counter. Simulate an untyped IRQL change to
        // exercise the debug check without issuing an actual kernel call.
        unsafe {
            with_token::<Passive, _>(|passive| {
                let (_, h) = handles()
                    .open(&passive, |out| {
                        out.write(ptr::from_ref(&closes).cast_mut().cast());
                        0
                    })
                    .unwrap();
                ke::set_level(2);
                drop(h);
            });
        }
    }
}
