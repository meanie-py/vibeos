//! Returning APIC interrupt bodies. Trap entry and the non-returning i386
//! exit belong outside this scope. A rejected begin has already done its EOI.

/// Keep the restoration obligation private, on this CPU and out of the
/// service callback. The callback only gets a copy of the interrupted IRQL.
/// Do not use with handlers that jump directly to trap exit.
#[inline(always)]
pub(crate) fn service_interrupt(
    begin: impl FnOnce(&mut u8) -> bool,
    service: impl FnOnce(u8),
    end: impl FnMut(u8),
) {
    struct Accepted<F: FnMut(u8)> {
        old: u8,
        end: F,
    }

    impl<F: FnMut(u8)> Drop for Accepted<F> {
        #[inline(always)]
        fn drop(&mut self) {
            (self.end)(self.old);
        }
    }

    let mut old = 0;
    if begin(&mut old) {
        let _accepted = Accepted { old, end };
        service(old);
    }
}

#[cfg(any(test, kani))]
fn check_sequence(accepted: bool, interrupted: u8) {
    use core::cell::Cell;
    let phase = Cell::new(0);
    service_interrupt(
        |saved| {
            assert_eq!(phase.replace(1), 0);
            if accepted {
                *saved = interrupted;
            }
            accepted
        },
        |old| {
            assert_eq!(old, interrupted);
            assert_eq!(phase.replace(2), 1);
        },
        |old| {
            assert_eq!(old, interrupted);
            assert_eq!(phase.replace(3), 2);
        },
    );
    assert_eq!(phase.get(), if accepted { 3 } else { 1 });
}

#[cfg(test)]
#[test]
fn accepted_and_spurious_interrupts() {
    check_sequence(false, 17);
    check_sequence(true, 0);
    check_sequence(true, 17);
}

#[cfg(kani)]
#[kani::proof]
fn only_accepted_interrupt_restores_once() {
    check_sequence(kani::any(), kani::any());
}
