//! A REQUEST SENSE allocation owns the secondary SRB. The original SRB is
//! borrowed until the secondary IRP finishes. Keep that back pointer in the
//! same allocation with a typed layout instead of doing SRB+1 arithmetic.

#[repr(C)]
pub(super) struct SensePacket<T> {
    pub(super) srb: T,
    pub(super) original: *mut T,
}

/// On failure, release any secondary allocation before completing the
/// original. Once submitted, even a synchronous completion owns both
/// resources. There must be no access to either after dispatch returns.
#[inline]
pub(super) fn dispatch<S, I>(
    packet: Option<S>,
    build_irp: impl FnOnce() -> Option<I>,
    release: impl FnOnce(S),
    submit: impl FnOnce(S, I),
    fail: impl FnOnce(),
) {
    if let Some(packet) = packet {
        if let Some(irp) = build_irp() {
            return submit(packet, irp);
        }
        release(packet);
    }
    fail();
}

#[cfg(any(test, kani))]
fn check(pool_ok: bool, irp_ok: bool) {
    use core::cell::Cell;
    let mut original = 7u32;
    let packet = SensePacket {
        srb: 1u32,
        original: &mut original,
    };
    let mut attempts = 0;
    let released = Cell::new(false);
    let mut submissions = 0;
    let mut failures = 0;
    dispatch(
        pool_ok.then_some(packet),
        || {
            attempts += 1;
            irp_ok.then_some(2)
        },
        |pkt| {
            assert_eq!(pkt.srb, 1);
            released.set(true);
        },
        |pkt, irp| {
            assert_eq!((pkt.srb, irp), (1, 2));
            // SAFETY: the original is still exclusively owned by this test.
            unsafe { *pkt.original += 1 };
            submissions += 1;
        },
        || {
            assert_eq!(released.get(), pool_ok);
            failures += 1;
        },
    );
    assert_eq!(attempts, i32::from(pool_ok));
    assert_eq!(submissions + failures, 1);
    assert_eq!(submissions, i32::from(pool_ok && irp_ok));
    assert_eq!(released.get(), pool_ok && !irp_ok);
    assert_eq!(original, 7 + u32::from(pool_ok && irp_ok));
}

#[cfg(test)]
#[test]
fn secondary_request_ownership_and_back_pointer() {
    check(false, false);
    check(true, false);
    check(true, true);
}

#[cfg(kani)]
#[kani::proof]
fn no_failed_allocation_reaches_submission() {
    check(kani::any(), kani::any());
}
