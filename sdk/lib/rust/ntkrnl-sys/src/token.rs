//! RunToken — the right-to-run capability (execution-context ownership, Layer 1).
//!
//! `docs/engineering/archive/execution-context-ownership-model.md`. A kernel context
//! switch is an `.await` point: everything valid only "while this frame is
//! executing on this CPU" — a raised-IRQL token, a held spinlock, a per-CPU
//! pointer — is the kernel's `!Send` and must not survive a voluntary wait.
//! `RunToken` models the right to run as a borrowable, brand-scoped, typestated
//! capability:
//!
//! - **`!Send + !Sync`** — certifies "*this* CPU, *this* thread, while this
//!   frame executes"; meaningless anywhere else.
//! - **Invariant brand lifetime** (the GhostCell trick): values minted from a
//!   token (`Pcpu`-style accessors, phase 3) carry `'brand` and become lifetime
//!   errors after the wait that consumed the token.
//! - **Typestate level**. Exact levels and conservative upper bounds
//!   share sealed traits. `Waitable` requires thread context at or below
//!   APC_LEVEL. `CanSpin` also admits DISPATCH_LEVEL, including DPCs.
//! - **Guards borrow it `&mut`** — a live guard means the token cannot be
//!   moved into the (by-value, CPS) wait: "sleep with a spinlock held" is a
//!   borrow-check error.
//!
//! `with_token` starts one region at a reviewed ABI entry. `wait_for`
//! consumes a token and supplies a new brand to its continuation.
//! `WaitSequence` supports repeated operations at the same level.
//! Linearity is local to a region. Nested ABI entries can have their own
//! token and cswitchdep remains the runtime witness across the seams.

use core::marker::PhantomData;

use crate::base::KIRQL;
use crate::guards::{IrqlGuard, SpinLockGuard};
use crate::ke::PKSPIN_LOCK;

/// Invariant lifetime brand: `'brand` in both argument and return position of
/// a `fn` pointer makes it invariant — `RunToken<'a>` never coerces to
/// `RunToken<'b>` (not even `'static`). Zero-sized, zero code.
pub struct InvariantLifetime<'brand>(PhantomData<fn(&'brand ()) -> &'brand ()>);

impl<'brand> InvariantLifetime<'brand> {
    #[inline(always)]
    pub(crate) fn new() -> Self {
        InvariantLifetime(PhantomData)
    }
}

/// Typestate levels. Sealed: the set of execution-context classes is closed.
pub trait Level: sealed::Sealed {
    fn allows(irql: KIRQL) -> bool;
}
/// An entry callable at any IRQL. Grants neither spin nor wait rights.
pub struct AnyIrql;
/// A legacy thread entry guarantees IRQL <= APC_LEVEL, but the exact
/// level is unknown. It cannot stand in for a Passive token.
pub struct BelowDispatch;
/// A legacy entry at IRQL <= DISPATCH_LEVEL, possibly a DPC. Grants no
/// right to wait, even when this particular invocation started lower.
pub struct AtMostDispatch;
/// Thread context at PASSIVE_LEVEL.
pub struct Passive;
/// Thread context at APC_LEVEL (independent of guarded-region nesting) —
/// waits are still legal here (`KTHREAD.WaitIrql` encodes exactly this).
pub struct Apc;
/// Execution at DISPATCH_LEVEL, including a DPC — no blocking waits (zero-timeout polls
/// only; not modeled yet).
pub struct Dispatch;
/// ISR/DPC context — no wait API exists for this state, by construction.
pub struct Interrupt;

impl Level for AnyIrql {
    fn allows(_: KIRQL) -> bool { true }
}
impl Level for BelowDispatch {
    fn allows(irql: KIRQL) -> bool { irql <= crate::base::APC_LEVEL }
}
impl Level for AtMostDispatch {
    fn allows(irql: KIRQL) -> bool { irql <= crate::base::DISPATCH_LEVEL }
}
impl Level for Passive {
    fn allows(irql: KIRQL) -> bool { irql == 0 }
}
impl Level for Apc {
    fn allows(irql: KIRQL) -> bool { irql == crate::base::APC_LEVEL }
}
impl Level for Dispatch {
    fn allows(irql: KIRQL) -> bool { irql == crate::base::DISPATCH_LEVEL }
}
impl Level for Interrupt {
    fn allows(irql: KIRQL) -> bool { irql >= crate::base::DISPATCH_LEVEL }
}

/// Levels from which the ordinary raise-to-DISPATCH spin APIs are legal.
pub trait CanSpin: Level {}
impl CanSpin for Passive {}
impl CanSpin for Apc {}
impl CanSpin for BelowDispatch {}
impl CanSpin for Dispatch {}
impl CanSpin for AtMostDispatch {}

/// Levels a blocking wait is legal from (NT: IRQL <= APC_LEVEL).
pub trait Waitable: CanSpin {}
impl Waitable for BelowDispatch {}
impl Waitable for Passive {}
impl Waitable for Apc {}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::AnyIrql {}
    impl Sealed for super::BelowDispatch {}
    impl Sealed for super::AtMostDispatch {}
    impl Sealed for super::Passive {}
    impl Sealed for super::Apc {}
    impl Sealed for super::Dispatch {}
    impl Sealed for super::Interrupt {}
}

/// The right to run on the current processor while this frame is executing.
/// See the module doc. Linear within a Rust region: a voluntary wait consumes
/// it (by value) and hands the continuation a freshly-branded one.
pub struct RunToken<'brand, L: Level = Passive> {
    _brand: InvariantLifetime<'brand>,
    _not_send: PhantomData<*const ()>, // !Send + !Sync
    _level: PhantomData<L>,
}

impl<'b, L: Level> RunToken<'b, L> {
    /// Private constructor for ABI entry and renewal on the same thread.
    /// Every caller must supply the brand through a higher-ranked callback.
    #[inline(always)]
    unsafe fn conjure() -> Self {
        // Both entry paths run in kernel context. A numeric check alone
        // cannot distinguish a DPC from a thread running at DISPATCH.
        debug_assert!(L::allows(crate::ke::KeGetCurrentIrql()), "incorrect RunToken IRQL");
        RunToken { _brand: InvariantLifetime::new(), _not_send: PhantomData, _level: PhantomData }
    }

    /// Raise IRQL, borrowing the token exclusively for the guard's lifetime:
    /// while the guard lives, the token cannot be moved into a wait.
    ///
    /// # Safety
    /// Same contract as [`IrqlGuard::raise`]: `new_irql` must be >= the
    /// current level, and the caller is genuine thread context.
    #[inline]
    pub unsafe fn raise<'g>(&'g mut self, new_irql: KIRQL) -> TokenIrqlGuard<'g> {
        TokenIrqlGuard { inner: IrqlGuard::raise(new_irql), _borrow: PhantomData }
    }
}

impl<L: CanSpin> RunToken<'_, L> {
    /// Acquire a spinlock (raises to DISPATCH), borrowing the token
    /// exclusively — "sleep with this lock held" becomes a borrow error.
    ///
    /// # Safety
    /// Same contract as [`SpinLockGuard::acquire`].
    #[inline]
    pub unsafe fn acquire<'g>(&'g mut self, lock: PKSPIN_LOCK) -> TokenSpinLockGuard<'g> {
        TokenSpinLockGuard { inner: SpinLockGuard::acquire(lock), _borrow: PhantomData }
    }
}

/// [`IrqlGuard`] tied to an exclusive borrow of a `RunToken`.
#[must_use = "dropping the guard immediately lowers IRQL"]
pub struct TokenIrqlGuard<'g> {
    inner: IrqlGuard,
    _borrow: PhantomData<&'g mut ()>,
}

impl TokenIrqlGuard<'_> {
    #[inline]
    pub fn previous(&self) -> KIRQL {
        self.inner.previous()
    }
}

// A manual Drop impl is LOAD-BEARING, not style: dropck only requires a
// value's lifetime params to strictly outlive its scope when the type itself
// implements Drop. Without this, the `'g` in `PhantomData<&'g mut ()>` is not
// required live at the implicit drop, NLL ends the token loan immediately,
// and `wait_for(tok, ...)` with a live guard COMPILES — verified by a
// compile-fail probe on 2026-07-07. The body is empty; the inner guard's own
// Drop still lowers the IRQL / releases the lock.
impl Drop for TokenIrqlGuard<'_> {
    #[inline]
    fn drop(&mut self) {}
}

/// [`SpinLockGuard`] tied to an exclusive borrow of a `RunToken`.
#[must_use = "dropping the guard immediately releases the lock"]
pub struct TokenSpinLockGuard<'g> {
    inner: SpinLockGuard,
    _borrow: PhantomData<&'g mut ()>,
}

impl TokenSpinLockGuard<'_> {
    #[inline]
    pub fn previous_irql(&self) -> KIRQL {
        self.inner.previous_irql()
    }
}

// Load-bearing empty Drop — see TokenIrqlGuard above.
impl Drop for TokenSpinLockGuard<'_> {
    #[inline]
    fn drop(&mut self) {}
}

/// A worker or paging loop can wait more than once. Consume its original
/// token and lend one fresh, nonescaping brand per operation. The sequence
/// itself has no lock, CPU-local or wait methods and cannot cross threads.
pub struct WaitSequence<'b, L: Waitable>(RunToken<'b, L>);

impl<'b, L: Waitable> RunToken<'b, L> {
    pub fn into_waits(self) -> WaitSequence<'b, L> {
        WaitSequence(self)
    }
}

impl<L: Waitable> WaitSequence<'_, L> {
    /// # Safety
    /// Still running on the original thread in the entry IRQL class.
    /// Each operation must restore that class before the next step.
    pub unsafe fn step<R>(&mut self, body: impl for<'a> FnOnce(RunToken<'a, L>) -> R) -> R {
        // SAFETY: the only constructor consumes a waitable token. Exclusive
        // access prevents overlapping steps, even during a continuation.
        body(unsafe { RunToken::conjure() })
    }
}

/// CPS wait — the RunToken-consuming form of `KeWaitForSingleObject`
/// (Layer 1, `execution-context-ownership-model.md`). Lives HERE (not in
/// ntoskrnl-rust) so every extracted kernel crate (po-rust, ex-rust, …) can
/// use it; the primitive-width signature matches the export's ABI exactly
/// (`KWAIT_REASON` = u32 enum, `KPROCESSOR_MODE` = i8, `BOOLEAN` = u8,
/// `PLARGE_INTEGER` = *mut i64, `NTSTATUS` = i32).
///
/// Takes the region's token **by value** (a live guard borrowing it makes
/// this call a borrow error — no sleeping with a lock held) and hands the
/// continuation a **freshly-branded** token: the higher-ranked `for<'new>`
/// bound means the caller cannot unify `'new` with the old brand, so
/// anything minted from the old token is a lifetime error after the wait.
/// `L: Waitable` restricts callers to Passive/Apc context.
///
/// # Safety
/// Same contract as `KeWaitForSingleObject` (valid dispatcher object, valid
/// or null timeout), plus the token must honestly describe the calling
/// context (see [`with_token`]).
#[inline]
pub unsafe fn wait_for<L: Waitable, R>(
    tok: RunToken<'_, L>,
    object: crate::base::PVOID,
    wait_reason: u32,
    wait_mode: i8,
    alertable: u8,
    timeout: *mut i64,
    k: impl for<'new> FnOnce(RunToken<'new, L>, i32) -> R,
) -> R {
    // Consume the caller's token: the CPU is being given back to the
    // scheduler; everything branded by `tok` dies here.
    drop(tok);
    let status = crate::ddk::KeWaitForSingleObject(object, wait_reason as _, wait_mode, alertable, timeout.cast());
    // SAFETY: back in the same thread context at the same typestate level
    // (KeWaitForSingleObject restores the entry IRQL); the fresh brand is
    // callee-bound via the for<'new> closure bound.
    k(RunToken::conjure(), status)
}

/// Run `f` with a freshly-minted, callee-bound-brand token. The higher-ranked
/// closure bound means the caller cannot name `'new`, so the brand cannot be
/// unified with any other token's brand — this is the sound generativity shape
/// (a plain `fn() -> RunToken<'new>` would let the caller pick `'new`).
///
/// Use once at a reviewed ABI entry or native callback. Helpers take
/// the existing token by value or by exclusive borrow.
///
/// # Safety
/// The context must satisfy the IRQL class `L` claims. Waitable levels
/// require genuine thread context. A DPC may use `AtMostDispatch`, and
/// higher interrupts require `Interrupt` or `AnyIrql`. The source rule
/// `scan_token_entries` restricts the constructor to reviewed ABI entries
/// and checks the level at each site. Pass the token down to helpers.
#[inline]
pub unsafe fn with_token<L: Level, R>(f: impl for<'new> FnOnce(RunToken<'new, L>) -> R) -> R {
    f(RunToken::conjure())
}
