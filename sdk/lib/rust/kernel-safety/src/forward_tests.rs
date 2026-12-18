//! Exercise the shipping stack walker. A lower dispatch can return after
//! synchronous destruction, before completion, or after a racing signal.
use super::*;
use native::forward::{unwind, with_lower, Unwind};
use token::{with_token, Passive};

const STOP: i32 = 0xc0000016u32 as i32;

unsafe extern "system" fn stop_at_top(
    device: ddk::PDEVICE_OBJECT,
    p: ddk::PIRP,
    ctx: ddk::PVOID,
) -> i32 {
    // SAFETY: the test installs this at the last frame with a live counter.
    unsafe {
        assert!(device.is_null() && (*p).CurrentLocation == 3);
        assert!((*p).PendingReturned == 1);
        *ctx.cast::<usize>() += 1;
    }
    STOP
}

#[test]
fn unwind_pending_stop_resume_and_reject_stale_frames() {
    let mut packet = ddk::Packet::zeroed();
    let mut calls = 0usize;
    // SAFETY: one live model allocation and callback counter throughout.
    unsafe {
        let p = ddk::Packet::initialize(&raw mut packet);
        let top = (*p).stack;
        (*top).Control = 0x20;
        (*top).CompletionRoutine = Some(stop_at_top);
        (*top).Context = (&raw mut calls).cast();
        (*p).CurrentLocation = 1;
        assert!(matches!(unwind(p), Unwind::Invalid));
        (*p).stack = top.sub(1);
        (*p).Size -= 1;
        assert!(matches!(unwind(p), Unwind::Invalid));
        (*p).Size += 1;
        (*p).Cancel = 1;
        (*p).IoStatus.__bindgen_anon_1.Status = -5;
        (*(*p).stack).Control = 1;
        assert!(matches!(unwind(p), Unwind::Stopped));
        assert!(calls == 1 && (*p).stack == top.add(1));
        assert!((*top.sub(1)).Parameters.Others.Argument4 as usize == (-5i32) as u32 as usize);
        assert!(matches!(unwind(p), Unwind::Finish(q) if q == p));
        assert!((*p).CurrentLocation == 4 && calls == 1);
        assert!(matches!(unwind(p), Unwind::AlreadyComplete));
    }
}

unsafe extern "system" fn destroy(_: ddk::PDEVICE_OBJECT, p: ddk::PIRP, _: ddk::PVOID) -> i32 {
    // SAFETY: the callback owns the Box whose first field is this header.
    unsafe { drop(Box::from_raw(p.cast::<ddk::Packet>())) };
    STOP
}

#[test]
fn forward_may_free_before_call_returns() {
    unsafe fn dispatch(p: ddk::PIRP) -> i32 {
        // SAFETY: sole ownership from the caller, transferred to destroy.
        unsafe {
            assert!((*p).CurrentLocation == 2);
            assert!(matches!(unwind(p), Unwind::Stopped));
        }
        31
    }
    let packet = Box::into_raw(Box::new(ddk::Packet::zeroed()));
    let mut lower = ddk::Lower(dispatch);
    // SAFETY: dispatch has one current frame. The callback takes the Box.
    unsafe {
        let p = ddk::Packet::initialize(packet);
        (*(*p).stack).Control = 0x40;
        (*(*p).stack).CompletionRoutine = Some(destroy);
        let status = with_lower((&raw mut lower).cast(), p, |x| x.pass());
        assert_eq!(status, 31);
    }
}

// Shares the single modeled dispatcher event with dispatcher_scopes.
pub(super) fn synchronous_cases() {
    use std::thread::{self, JoinHandle};
    unsafe fn dispatch(p: ddk::PIRP) -> i32 {
        // SAFETY: synchronous_cases supplies the live worker slot.
        unsafe {
            assert!((*p).CurrentLocation == 1);
            let frame = (*p).stack;
            assert!((*frame).Control == 0xe0 && (*frame).Flags == 42);
            let mode = (*frame).MinorFunction;
            (*p).IoStatus.__bindgen_anon_1.Status = if mode == 1 { -1 } else { 0 };
            if mode == 2 {
                let worker = (*frame)
                    .Parameters
                    .Others
                    .Argument1
                    .cast::<Option<JoinHandle<()>>>();
                (*frame).Control |= 1;
                let send = AtomicPtr::new(p);
                *worker = Some(thread::spawn(move || {
                    while !ddk::WAITING.load(Ordering::Acquire) {
                        thread::yield_now();
                    }
                    // No caller access until the event signals.
                    assert!(matches!(unwind(send.into_inner()), Unwind::Stopped));
                }));
                return 0x103;
            }
            assert!(matches!(unwind(p), Unwind::Stopped));
            // Also exercise completion before a pending return without a
            // propagated pending bit. The callback must still signal.
            match mode {
                1 => -1,
                3 => 0x103,
                _ => 0,
            }
        }
    }
    let mut lower = ddk::Lower(dispatch);
    for mode in 0..=4 {
        let mut packet = ddk::Packet::zeroed();
        let mut worker: Option<JoinHandle<()>> = None;
        ddk::WAITING.store(false, Ordering::Relaxed);
        // SAFETY: live thread-mode packet. No competing owner other than
        // the lower stack, whose last access precedes the event signal.
        unsafe {
            let p = ddk::Packet::initialize(&raw mut packet);
            let top = (*p).stack;
            (*top).Parameters.Others.Argument1 = (&raw mut worker).cast();
            (*top).MinorFunction = mode;
            (*top).Flags = 42;
            (*top).Control = 0x80;
            (*top).CompletionRoutine = Some(stop_at_top);
            if mode == 4 {
                (*p).stack = top.sub(1);
                (*p).CurrentLocation = 1;
            }
            let result = with_token::<Passive, _>(|token| {
                with_lower((&raw mut lower).cast(), p, |x| x.synchronous(token))
            });
            assert_eq!(result, mode != 4);
            assert_eq!(ddk::WAITING.load(Ordering::Relaxed), mode == 2 || mode == 3);
            assert!((*top).Control == 0x80 && (*top).Flags == 42);
            if mode != 4 {
                assert!((*p).CurrentLocation == 2 && (*p).stack == top);
                assert_eq!(
                    (*p).IoStatus.__bindgen_anon_1.Status,
                    if mode == 1 { -1 } else { 0 }
                );
            }
        }
        if let Some(worker) = worker {
            worker.join().unwrap();
        }
    }
}

#[test]
fn continuing_callback_owns_pending_and_can_change_status() {
    unsafe extern "system" fn recover(
        device: ddk::PDEVICE_OBJECT,
        p: ddk::PIRP,
        ctx: ddk::PVOID,
    ) -> i32 {
        // SAFETY: the caller's frame is live, and the lower frame has
        // already been retired. Deliberately take over pending propagation.
        unsafe {
            assert_eq!(device.cast::<u8>(), ctx.cast::<u8>());
            assert!((*p).CurrentLocation == 2 && (*p).PendingReturned == 1);
            let upper = (*p).stack;
            assert!((*upper).Control == 0x40);
            assert!((*upper.sub(1)).Control == 2);
            (*p).IoStatus.__bindgen_anon_1.Status = 0;
            (*upper).Control |= 1;
        }
        0
    }
    let mut packet = ddk::Packet::zeroed();
    let mut calls = 0usize;
    let mut device = 0u8;
    // SAFETY: two live frames, each with an initialized callback context.
    unsafe {
        let p = ddk::Packet::initialize(&raw mut packet);
        let top = (*p).stack;
        let lower = top.sub(1);
        (*top).DeviceObject = (&raw mut device).cast();
        (*top).Control = 0x40;
        (*top).CompletionRoutine = Some(stop_at_top);
        (*top).Context = (&raw mut calls).cast();
        (*lower).Control = 0x81;
        (*lower).CompletionRoutine = Some(recover);
        (*lower).Context = (*top).DeviceObject.cast();
        (*p).CurrentLocation = 1;
        (*p).stack = lower;
        (*p).IoStatus.__bindgen_anon_1.Status = -1;
        assert!(matches!(unwind(p), Unwind::Stopped));
        assert!(calls == 1 && (*p).IoStatus.__bindgen_anon_1.Status == 0);
    }
}
