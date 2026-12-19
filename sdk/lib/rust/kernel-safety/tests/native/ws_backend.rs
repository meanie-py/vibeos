//! Host stand-in for native MM operations. Distinguish every acquisition,
//! its APC nesting and the thread observed at each matching release.
use super::working_set::{self as ws, VadKind};
use core::cell::Cell;

pub(crate) type PEPROCESS = *mut State;
pub(crate) type PETHREAD = usize;
pub(crate) type PMMADDRESS_NODE = *mut u8;

#[derive(Default)]
pub(crate) struct State {
    mode: Cell<u8>,
    depth: Cell<u8>,
    releases: Cell<u8>,
    updated: Cell<bool>,
}

pub(super) unsafe fn PsGetCurrentThread() -> PETHREAD {
    42
}

unsafe fn enter(p: PEPROCESS, t: PETHREAD, mode: u8) {
    // SAFETY: the model lives for the entire test.
    let s = unsafe { &*p };
    assert_eq!(t, 42);
    assert_eq!(s.mode.replace(mode), 0);
    if mode == 3 {
        assert_eq!(s.depth.get(), 1);
    } else {
        assert_eq!(s.depth.replace(1), 0);
    }
}

unsafe fn leave(p: PEPROCESS, t: PETHREAD, mode: u8) {
    // SAFETY: the model lives for the entire test.
    let s = unsafe { &*p };
    assert_eq!(t, 42);
    assert_eq!(s.mode.replace(0), mode);
    assert_eq!(s.depth.replace(u8::from(mode == 3)), 1);
    s.releases.set(s.releases.get() + 1);
}

macro_rules! pair {
    ($lock:ident, $unlock:ident, $mode:expr) => {
        pub(super) unsafe fn $lock(p: PEPROCESS, t: PETHREAD) {
            unsafe { enter(p, t, $mode) }
        }
        pub(super) unsafe fn $unlock(p: PEPROCESS, t: PETHREAD) {
            unsafe { leave(p, t, $mode) }
        }
    };
}

pair!(
    MiLockProcessWorkingSetShared,
    MiUnlockProcessWorkingSetShared,
    1
);
pair!(MiLockProcessWorkingSet, MiUnlockProcessWorkingSet, 2);
pair!(
    MiLockProcessWorkingSetUnsafe,
    MiUnlockProcessWorkingSetUnsafe,
    3
);

pub(super) unsafe fn MiUnlockProcessWorkingSetForFault(
    p: PEPROCESS,
    t: PETHREAD,
    safe: *mut u8,
    shared: *mut u8,
) {
    // SAFETY: for_fault passes two live, distinct outputs.
    unsafe {
        let mode = (*p).mode.get();
        assert_ne!(mode, 0);
        *safe = u8::from(mode != 3);
        *shared = u8::from(mode == 1);
        leave(p, t, mode)
    }
}

pub(super) unsafe fn MiLockProcessWorkingSetForFault(
    p: PEPROCESS,
    t: PETHREAD,
    safe: u8,
    shared: u8,
) {
    assert!(safe != 0 || shared == 0);
    let mode = if safe == 0 {
        3
    } else if shared == 1 {
        1
    } else {
        2
    };
    unsafe { enter(p, t, mode) }
}

pub(super) unsafe fn classify(p: PEPROCESS, key: usize) -> VadKind {
    assert_eq!(unsafe { (*p).mode.get() }, 1);
    match key {
        0 => VadKind::Absent,
        1 => VadKind::Legacy,
        _ => VadKind::Arm3,
    }
}

pub(super) unsafe fn insert(p: PEPROCESS, _: PMMADDRESS_NODE, _: PMMADDRESS_NODE, side: i32) {
    assert_eq!(side, 2);
    assert_eq!(unsafe { (*p).mode.get() }, 3);
    unsafe { (*p).updated.set(true) };
}

pub(super) unsafe fn remove(p: PEPROCESS, _: PMMADDRESS_NODE) {
    assert_eq!(unsafe { (*p).mode.get() }, 2);
    unsafe { (*p).updated.set(true) };
}

#[cfg(any(test, kani))]
fn exercise(mode: u8, early: bool) {
    let mut state = State::default();
    let p = &raw mut state;
    let outer = u8::from(mode == 3);
    state.depth.set(outer);
    let node = core::ptr::null_mut();
    // SAFETY: no native pointers are followed. This is the only thread
    // and holds the modeled outer region exactly for mode 3.
    unsafe {
        match mode {
            1 => ws::shared(p, |view| {
                assert_eq!(view.classify(0), VadKind::Absent);
                assert_eq!(view.classify(1), VadKind::Legacy);
                assert_eq!(view.classify(2), VadKind::Arm3);
            }),
            2 => ws::exclusive(p, |view| {
                if !early {
                    view.remove(node)
                }
            }),
            3 => ws::already_guarded(p, |view| {
                if !early {
                    view.insert(node, node, 2)
                }
            }),
            _ => panic!(),
        }
        assert_eq!(state.updated.get(), mode != 1 && !early);
        assert_eq!(state.depth.get(), outer);
        assert_eq!(state.mode.get(), 0);
        assert_eq!(state.releases.get(), 1);

        enter(p, 42, mode);
        ws::for_fault(p, || {
            assert_eq!(state.mode.get(), 0);
            assert_eq!(state.depth.get(), outer);
        });
        assert_eq!(state.mode.get(), mode);
        leave(p, 42, mode);
        assert_eq!(state.releases.get(), 3);
        assert_eq!(state.depth.get(), outer);
    }
}

#[test]
fn working_set_ownership_and_relock() {
    for mode in 1..=3 {
        exercise(mode, false);
        exercise(mode, true);
    }
}

#[cfg(kani)]
#[kani::proof]
fn working_set_preserves_mode_and_apcs() {
    let mode = kani::any();
    kani::assume((1..=3).contains(&mode));
    exercise(mode, kani::any());
}
