//! Fast I/O file queries hold a critical region and, conditionally, an FCB
//! resource. Keep both obligations in the caller's SEH state. Rust destructors
//! in a raising body do not run.

enum Phase<R> {
    Entered,
    Held(R),
    Exited,
}

/// Stays on the entering thread even if the resource type is an integer.
#[must_use = "pair entry with finish in the native finally callback"]
pub(crate) struct FastQuery<R> {
    phase: Phase<R>,
    _local: core::marker::PhantomData<*mut ()>,
}

impl<R: Copy> FastQuery<R> {
    #[inline]
    pub(super) fn enter(enter: impl FnOnce()) -> Self {
        enter();
        Self {
            phase: Phase::Entered,
            _local: core::marker::PhantomData,
        }
    }

    /// Record the exact resource before calling code that may raise. A
    /// failed try-acquire leaves only the critical region to clean up.
    #[inline]
    pub(super) fn with_shared(
        &mut self,
        resource: R,
        acquire: impl FnOnce(&R) -> bool,
        visit: impl FnOnce(),
    ) {
        if matches!(self.phase, Phase::Entered) && acquire(&resource) {
            self.phase = Phase::Held(resource);
            visit();
        }
    }

    /// Called by the native finally trampoline on normal and exceptional exit.
    #[inline]
    pub(super) fn finish(&mut self, release: impl FnOnce(R), exit: impl FnOnce()) {
        match core::mem::replace(&mut self.phase, Phase::Exited) {
            Phase::Exited => return,
            Phase::Held(resource) => release(resource),
            Phase::Entered => {}
        }
        exit();
    }
}

#[cfg(any(test, kani))]
fn check(valid: bool, acquired: bool) {
    use core::cell::Cell;
    let depth = Cell::new(0);
    let mut visits = 0;
    let mut q = FastQuery::enter(|| depth.set(1));
    if valid {
        q.with_shared(
            17,
            |&r| {
                assert_eq!(r, 17);
                assert_eq!(depth.get(), 1);
                if acquired {
                    depth.set(2);
                }
                acquired
            },
            || {
                assert_eq!(depth.get(), 2);
                visits += 1;
            },
        );
    }
    if valid && acquired {
        q.with_shared(18, |_| panic!(), || panic!());
    }
    // No post-visit bookkeeping may be needed before the finally callback.
    q.finish(
        |r| {
            assert_eq!(r, 17);
            assert_eq!(depth.get(), 2);
            depth.set(1);
        },
        || {
            assert_eq!(depth.get(), 1);
            depth.set(0);
        },
    );
    q.with_shared(18, |_| panic!(), || panic!());
    q.finish(|_| panic!(), || panic!());
    assert_eq!(visits, i32::from(valid && acquired));
    assert_eq!(depth.get(), 0);
}

#[cfg(test)]
#[test]
fn release_before_exit_only_if_acquired() {
    check(false, false);
    check(true, false);
    check(true, true);
}

#[cfg(kani)]
#[kani::proof]
fn fast_query_balances_each_acquisition() {
    check(kani::any(), kani::any());
}
