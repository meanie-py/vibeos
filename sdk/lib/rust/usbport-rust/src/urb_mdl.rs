//! An exclusive borrow of the URB's MDL slot and its port-ownership bit.
//! Only before queueing or after transport completion, never during DMA.

use core::ptr::{self, NonNull};

pub(crate) struct MdlSlot<'a, T, const OWNED: u32> {
    flags: &'a mut u32,
    slot: &'a mut *mut T,
}

impl<'a, T, const OWNED: u32> MdlSlot<'a, T, OWNED> {
    #[inline]
    pub(crate) fn new(flags: &'a mut u32, slot: &'a mut *mut T) -> Self {
        Self { flags, slot }
    }

    /// Publish only a fully built descriptor. Never adopt a caller's MDL.
    #[inline]
    pub(super) fn install(&mut self, build: impl FnOnce() -> Option<NonNull<T>>) -> bool {
        if !self.slot.is_null() || *self.flags & OWNED != 0 {
            return false;
        }
        let Some(mdl) = build() else { return false };
        *self.slot = mdl.as_ptr();
        *self.flags |= OWNED;
        true
    }

    /// Clear both fields before handing the descriptor to IoFreeMdl.
    /// A second cleanup or cleanup of a caller-supplied descriptor is inert.
    #[inline]
    pub(super) fn release(&mut self, free: impl FnOnce(NonNull<T>)) {
        if *self.flags & OWNED == 0 {
            return;
        }
        *self.flags &= !OWNED;
        if let Some(mdl) = NonNull::new(core::mem::replace(self.slot, ptr::null_mut())) {
            free(mdl);
        }
    }
}

#[cfg(any(test, kani))]
fn check(other_flags: u32, caller_supplied: bool, available: bool) {
    const TEST_PORT_MDL_FLAG: u32 = 2;
    let mut caller_mdl = 1;
    let mut port_mdl = 2;
    let caller = &raw mut caller_mdl;
    let port = NonNull::from(&mut port_mdl);
    let initial = if caller_supplied {
        caller
    } else {
        ptr::null_mut()
    };
    let mut slot = initial;
    let mut flags = other_flags & !TEST_PORT_MDL_FLAG;
    let mut binding = MdlSlot::<_, TEST_PORT_MDL_FLAG>::new(&mut flags, &mut slot);
    let installed = binding.install(|| {
        assert!(!caller_supplied);
        available.then_some(port)
    });
    assert_eq!(installed, !caller_supplied && available);
    if installed {
        assert_eq!(*binding.flags, other_flags | TEST_PORT_MDL_FLAG);
        assert_eq!(*binding.slot, port.as_ptr());
        assert!(!binding.install(|| panic!()));
    }
    let mut frees = 0;
    binding.release(|m| {
        assert_eq!(m, port);
        frees += 1;
    });
    binding.release(|_| panic!());
    assert_eq!(frees, i32::from(installed));
    assert_eq!(slot, initial);
    assert_eq!(flags, other_flags & !TEST_PORT_MDL_FLAG);
}

#[cfg(test)]
#[test]
fn return_only_port_allocations_once() {
    check(0xffff_ffff, true, true);
    check(0x20, false, true);
    check(0x20, false, false);
}

#[cfg(kani)]
#[kani::proof]
fn ownership_survives_unrelated_flags_and_repeated_cleanup() {
    check(kani::any(), kani::any(), kani::any());
}
