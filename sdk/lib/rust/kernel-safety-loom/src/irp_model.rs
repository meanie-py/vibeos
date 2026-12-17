//! One successfully submitted timer. The host model tests refusal before
//! publication. Here only the cancel-slot exchange can race outside the
//! wait lock. Model KE expiry separately from entry to the timer DPC.
#![allow(non_snake_case)]
use crate::{
    fixture::*,
    irp::{CancelContext, CancelQueue},
};
use core::{mem::MaybeUninit, ptr::null_mut};
use loom::{
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
        Mutex,
    },
    thread,
};

loom::lazy_static! {
    static ref LOCK: Mutex<()> = Mutex::new(());
    static ref ROUTINE: AtomicBool = AtomicBool::new(false);
    static ref ARMED: AtomicBool = AtomicBool::new(true);
    static ref RETIRED: AtomicUsize = AtomicUsize::new(0);
    static ref COMPLETED: AtomicUsize = AtomicUsize::new(0);
}

pub mod token {
    use core::marker::PhantomData;
    pub trait CanSpin {}
    pub struct AtMostDispatch;
    impl CanSpin for AtMostDispatch {}
    pub struct RunToken<'a, L>(PhantomData<&'a L>);
    pub fn with_token<L: CanSpin, R>(f: impl for<'a> FnOnce(RunToken<'a, L>) -> R) -> R {
        f(RunToken(PhantomData))
    }
    impl<L: CanSpin> RunToken<'_, L> {
        pub fn with_spin_lock<R>(&mut self, _: *mut usize, body: impl FnOnce() -> R) -> R {
            let _guard = super::LOCK.lock().unwrap();
            body()
        }
    }
}

pub mod ddk {
    pub use crate::fixture::*;
    // Submission precedes both competing threads. There is no concurrent
    // access to the Cancel flag or acquisition of the system lock.
    pub fn IoAcquireCancelSpinLock(_: *mut u8) {}
    pub fn IoReleaseCancelSpinLock(_: u8) {}
}
pub mod inline {
    pub mod ke {
        pub use crate::fixture::KeInitializeSpinLock;
    }
    pub mod tier1 {
        use super::super::{SeqCst, ROUTINE};
        pub use crate::fixture::{IoGetCurrentIrpStackLocation, IoMarkIrpPending};
        use crate::fixture::{PDRIVER_CANCEL, PIRP};
        pub unsafe fn IoSetCancelRoutine(_: PIRP, routine: PDRIVER_CANCEL) -> PDRIVER_CANCEL {
            ROUTINE.swap(routine.is_some(), SeqCst).then_some(|| {})
        }
    }
}
pub mod driver_ddk {
    use super::*;
    pub fn IoCompleteRequest(_: PIRP, _: i8) {
        assert_eq!(COMPLETED.fetch_add(1, SeqCst), 0);
    }
}

struct Timer(PIRP);
// SAFETY: the attachment is accessed only by the production queue.
unsafe impl CancelContext for Timer {
    unsafe fn request_slot(p: *mut Timer) -> *mut PIRP {
        &raw mut (*p).0
    }
}
type Queue = CancelQueue<Timer>;

fn cancel_timer() {
    if ARMED.swap(false, SeqCst) {
        assert_eq!(RETIRED.fetch_add(1, SeqCst), 0);
    }
}

// Only the queue lock protects the native links and attachment. Keep
// storage in the parent through all joins. No references to the objects
// are sent across threads.
struct Delivery(*mut Queue, *mut Timer, PIRP);
unsafe impl Send for Delivery {}

impl Delivery {
    unsafe fn timeout(self) {
        if ARMED.swap(false, SeqCst) {
            let result = token::with_token::<token::AtMostDispatch, _>(|mut t| {
                Queue::with(self.0, &mut t, |locked| {
                    assert_eq!(RETIRED.load(SeqCst), 0);
                    locked.expire(self.1)
                })
            });
            if let Some(right) = result {
                right.complete(0, 0);
            }
            assert_eq!(RETIRED.fetch_add(1, SeqCst), 0);
        }
    }

    unsafe fn cancel(self) {
        if inline::tier1::IoSetCancelRoutine(self.2, None).is_some() {
            let (right, _) = token::with_token::<token::AtMostDispatch, _>(|mut t| {
                Queue::cancelled(&mut t, self.2, |_| cancel_timer())
            });
            right.complete(0, 0);
        }
    }
}

#[test]
fn cancellation_expiry_and_match() {
    loom::model(|| {
        let mut queue = MaybeUninit::<Queue>::uninit();
        let q = queue.as_mut_ptr();
        let mut timer = Timer(null_mut());
        let p = &raw mut timer;
        let mut packet = Packet::zeroed();
        // SAFETY: all addresses stay fixed through both joins. The
        // production code serializes every mutation of the list and
        // timer. No terminal action frees the model's backing storage.
        unsafe {
            let irp = Packet::initialize(&raw mut packet);
            Queue::initialize(q);
            token::with_token::<token::AtMostDispatch, _>(|mut t| {
                Queue::with(q, &mut t, |l| l.enqueue(irp, p, Some(|| {}))).unwrap();
                let dpc = Delivery(q, p, irp);
                let cancel = Delivery(q, p, irp);
                let a = thread::spawn(move || dpc.timeout());
                let b = thread::spawn(move || cancel.cancel());
                let mut result = None;
                Queue::with(q, &mut t, |l| {
                    l.extract_if(
                        |_, _| true,
                        |_, right| {
                            cancel_timer();
                            result = right;
                        },
                    );
                });
                if let Some(right) = result {
                    right.complete(0, 0);
                }
                a.join().unwrap();
                b.join().unwrap();
                Queue::with(q, &mut t, |l| {
                    l.extract_if(|_, _| panic!("linked after join"), |_, _| unreachable!());
                });
            });
            assert!((*p).0.is_null());
            assert_eq!(RETIRED.load(SeqCst), 1);
            assert_eq!(COMPLETED.load(SeqCst), 1);
        }
    });
}
