//! Wall-clock budgets for tests that wait on the host.
//!
//! A fixed deadline, or one scaled by a baseline measured BEFORE the wait, measures the host
//! as much as the code: both failed on the night of 2026-12-05 at load ~55 and passed 5/5
//! alone (artifact_executor's inherited-lease test; host-jobs'
//! `more_than_128_waiters_work_with_low_file_descriptor_limit`, whose baseline was taken
//! before the contention that slowed it). A [`Budget`] re-measures the host ONCE, when it
//! would otherwise fail, and fails only past the budget computed from the LARGER of the two
//! measurements. A real hang never finishes, so it still fails, just later; a slow host
//! passes; and the failure message names both measurements so a reader can tell which.
//!
//! `vibeos-cli check`'s `wall_clock_test_asserts` rule flags a test assertion that compares
//! `Instant::now()` or `.elapsed()` without going through this crate.
use std::time::{Duration, Instant};

/// How long `n` spawn-and-reap cycles of `true` take right now: the cost of the process
/// creation most of our waiting tests are waiting on, so it slows with the same load.
pub fn spawn_probe(n: u32) -> Duration {
    let t0 = Instant::now();
    for _ in 0..n {
        let _ = std::process::Command::new("true").status();
    }
    t0.elapsed()
}

/// The default probe: 16 spawns of `true`.
pub fn default_probe() -> Duration {
    spawn_probe(16)
}

pub struct Budget<P: FnMut() -> Duration, F: Fn(Duration) -> Duration> {
    probe: P,
    budget_of: F,
    start: Instant,
    first: Duration,
    budget: Duration,
    second: Option<Duration>,
}

impl<P: FnMut() -> Duration, F: Fn(Duration) -> Duration> Budget<P, F> {
    /// A budget computed from a host measurement: `budget_of(probe())` now, and on expiry
    /// `budget_of(max(first, probe()))`, measured again at that moment.
    pub fn scaled(mut probe: P, budget_of: F) -> Self {
        let first = probe();
        let budget = budget_of(first);
        Budget {
            probe,
            budget_of,
            start: Instant::now(),
            first,
            budget,
            second: None,
        }
    }

    /// Time since the budget started.
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    /// The budget in force (after any re-measurement).
    pub fn budget(&self) -> Duration {
        self.budget
    }

    /// Whether the wait may continue. Past the budget it re-measures once and extends to the
    /// budget of the larger measurement; false only once that is spent too.
    pub fn within(&mut self) -> bool {
        if self.start.elapsed() < self.budget {
            return true;
        }
        if self.second.is_none() {
            let now = (self.probe)();
            self.second = Some(now);
            self.budget = (self.budget_of)(self.first.max(now)).max(self.budget);
            return self.start.elapsed() < self.budget;
        }
        false
    }

    /// Panics with `what` and both host measurements once [`within`](Self::within) is false.
    #[track_caller]
    pub fn check(&mut self, what: impl FnOnce() -> String) {
        if !self.within() {
            panic!(
                "{} (after {:?}; budget {:?}; host probe {:?} at start, {:?} at expiry)",
                what(),
                self.start.elapsed(),
                self.budget,
                self.first,
                self.second.unwrap_or_default()
            );
        }
    }
}

/// A fixed budget `d` for an uncontended host, stretched by the slowdown the default probe
/// sees at expiry: `d × max(1, probe_at_expiry / probe_at_start)`.
pub fn fixed(d: Duration) -> Budget<fn() -> Duration, impl Fn(Duration) -> Duration> {
    let base = default_probe().max(Duration::from_micros(1));
    Budget::scaled(default_probe as fn() -> Duration, move |b| {
        d.mul_f64((b.as_secs_f64() / base.as_secs_f64()).max(1.0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn a_slower_host_at_expiry_extends_the_budget_once() {
        // Probe: 1 ms at start, 50 ms at expiry: budget 10×probe goes 10 ms -> 500 ms.
        let calls = Cell::new(0);
        let mut b = Budget::scaled(
            || {
                calls.set(calls.get() + 1);
                Duration::from_millis(if calls.get() == 1 { 1 } else { 50 })
            },
            |p| p * 10,
        );
        std::thread::sleep(Duration::from_millis(20));
        assert!(
            b.within(),
            "re-measured host is 50x slower, so 20 ms is inside 500 ms"
        );
        assert_eq!(b.budget(), Duration::from_millis(500));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn a_host_no_slower_at_expiry_still_fails() {
        let mut b = Budget::scaled(|| Duration::from_millis(1), |p| p * 5);
        std::thread::sleep(Duration::from_millis(10));
        assert!(!b.within());
        assert!(!b.within(), "only one re-measurement");
    }

    #[test]
    #[should_panic(expected = "host probe")]
    fn the_failure_names_both_measurements() {
        let mut b = Budget::scaled(|| Duration::from_millis(1), |p| p);
        std::thread::sleep(Duration::from_millis(5));
        b.check(|| "never arrived".into());
    }
}
