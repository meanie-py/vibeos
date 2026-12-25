// COPYRIGHT:   See COPYING in the top level directory
// PROJECT:     ReactOS NDIS library
// FILE:        ndis/control.c
// PURPOSE:     Program control routines
// PROGRAMMERS: Casper S. Hornstrup (chorns@users.sourceforge.net)
//              Vizzini (vizzini@plasmic.com)
//
// REVISIONS:
//   CSH 01/08-2000 Created
//   3 Oct 2003 Vizzini - Formatting and minor bugfixes
//
// Translated to Rust from drivers/network/ndis/ndis/control.c

//! NDIS_RW_LOCK's algorithm, without the kernel: `tools/vibeos-test/tests/ndis_rwlock.rs` runs this
//! file on host threads.

use core::sync::atomic::{AtomicU32, Ordering};

/// What the lock needs from its surroundings. `processor` is stable from acquire to release: a holder
/// stays at DISPATCH_LEVEL.
pub trait Platform {
    fn processor(&self) -> usize;
    fn processors(&self) -> usize;
    /// The number of shared holders on one processor.
    fn shared(&self, processor: usize) -> &AtomicU32;
    fn spin_lock(&self);
    fn spin_unlock(&self);
    fn spin_held(&self) -> bool;
    /// Whether the current thread holds the lock exclusively.
    fn is_owner(&self) -> bool;
}

/// Exclusive, with the spin lock already taken: waits for the shared holders of the other processors.
pub fn wait_for_shared(p: &impl Platform) {
    let me = p.processor();
    for processor in (0..p.processors()).filter(|&n| n != me) {
        while p.shared(processor).load(Ordering::SeqCst) != 0 {
            core::hint::spin_loop();
        }
    }
}

/// The count goes up before the look at the spin lock, and an exclusive holder looks the other way
/// round, so one of the two always sees the other. A nested shared holder doesn't wait: the exclusive
/// one is waiting for it.
pub fn acquire_shared(p: &impl Platform) {
    let count = p.shared(p.processor());
    let nested = count.fetch_add(1, Ordering::SeqCst) != 0;
    if p.spin_held() && !nested && !p.is_owner() {
        count.fetch_sub(1, Ordering::SeqCst);
        p.spin_lock();
        count.fetch_add(1, Ordering::SeqCst);
        p.spin_unlock();
    }
}

pub fn release_shared(p: &impl Platform) {
    p.shared(p.processor()).fetch_sub(1, Ordering::SeqCst);
}
