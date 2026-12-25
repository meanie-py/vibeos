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

use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, AtomicU32, AtomicUsize, Ordering};

/// The number of shared holders on one processor. The C's count is plain; a waiting writer on another
/// processor reads it, so it is atomic here.
#[repr(C)]
pub struct RefCount {
    count: AtomicU32,
    cache_line: [u32; 3],
}

/// NDIS_RW_LOCK as the lock's own code sees it; control.rs asserts the layout. `me`, the current
/// processor, is the same from acquire to release: a holder stays at DISPATCH_LEVEL.
#[repr(C)]
pub struct RwLock {
    pub spin: AtomicUsize,
    /// The thread that holds the lock exclusively.
    pub owner: AtomicPtr<c_void>,
    pub counts: [RefCount; 64],
}

impl RwLock {
    /// Exclusive, with the spin lock already taken: waits for the shared holders of the other processors.
    pub fn wait_for_shared(&self, me: usize, processors: usize) {
        for (_, other) in self.counts[..processors].iter().enumerate().filter(|&(n, _)| n != me) {
            while other.count.load(Ordering::SeqCst) != 0 {
                core::hint::spin_loop();
            }
        }
    }

    /// Whether `thread` now holds the lock shared. If not, an exclusive holder is in the way: the caller
    /// takes the spin lock and calls `add_shared` under it.
    ///
    /// The count goes up before the look at the spin lock, and an exclusive holder looks the other way
    /// round, so one of the two always sees the other. A nested shared holder doesn't wait: the
    /// exclusive one is waiting for it.
    #[must_use]
    pub fn try_shared(&self, me: usize, thread: *mut c_void) -> bool {
        let count = &self.counts[me].count;
        let nested = count.fetch_add(1, Ordering::SeqCst) != 0;
        if self.spin.load(Ordering::SeqCst) == 0 || nested || self.owner.load(Ordering::SeqCst) == thread {
            return true;
        }
        count.fetch_sub(1, Ordering::SeqCst);
        false
    }

    pub fn add_shared(&self, me: usize) {
        self.counts[me].count.fetch_add(1, Ordering::SeqCst);
    }

    pub fn release_shared(&self, me: usize) {
        self.counts[me].count.fetch_sub(1, Ordering::SeqCst);
    }
}
