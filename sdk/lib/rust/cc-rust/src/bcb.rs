//! One acquired pin or map reference, pending a residency check.
//!
//! The probe must catch SEH and return its status. Raising through Rust would
//! bypass Drop. Only the caller re-raises, after rollback has consumed the BCB.

/// Move the same reference into exactly one of the two terminal operations.
/// A successful BOOLEAN may be any nonzero byte and must round-trip unchanged.
#[inline]
pub(super) fn with_resident_bcb<B>(
    bcb: B,
    probe: impl FnOnce(&B) -> Result<u8, i32>,
    publish: impl FnOnce(B),
    rollback: impl FnOnce(B),
) -> Result<u8, i32> {
    let outcome = probe(&bcb);
    match outcome {
        Ok(0) | Err(_) => rollback(bcb),
        Ok(_) => publish(bcb),
    }
    outcome
}

#[cfg(any(test, kani))]
fn check(outcome: Result<u8, i32>) {
    // Deliberately non-Copy, just like a single claim on a shared block.
    struct Claim(u32);
    let mut published = None;
    let mut released = None;
    let status = with_resident_bcb(
        Claim(17),
        |b| {
            assert_eq!(b.0, 17);
            outcome
        },
        |b| published = Some(b.0),
        |b| released = Some(b.0),
    );
    assert_eq!(status, outcome);
    if outcome.unwrap_or(0) != 0 {
        assert_eq!((published, released), (Some(17), None));
    } else {
        assert_eq!((published, released), (None, Some(17)));
    }
}

#[cfg(test)]
#[test]
fn publish_or_rollback_including_raised_status() {
    check(Ok(0));
    check(Ok(255));
    check(Err(0xc0000006_u32 as i32));
}

#[cfg(kani)]
#[kani::proof]
fn exactly_one_terminal_operation() {
    check(if kani::any() {
        Ok(kani::any())
    } else {
        Err(kani::any())
    });
}
