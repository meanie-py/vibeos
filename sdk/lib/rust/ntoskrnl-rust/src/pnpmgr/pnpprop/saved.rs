//! Private interrupt properties, keyed only by PDO identity. The owner is
//! either a link in the locked chain or a detached allocation on this stack.
#![deny(unsafe_op_in_unsafe_fn)]
use super::{
    allocate_saved, free_saved,
    locks::PushLock,
    token::{BelowDispatch, RunToken},
};
use core::{alloc::Layout, mem::MaybeUninit, ptr::NonNull};

struct Header {
    next: Option<Value>,
    device: usize,
    kind: u32,
    len: u32,
}

struct Value(NonNull<Header>);

// SAFETY: each value owns its pool allocation and the remainder of the
// chain. No CPU-local state or dereferenceable device reference is stored.
// Shared access only reads, and replacement takes an exclusive borrow.
unsafe impl Send for Value {}
unsafe impl Sync for Value {}

impl Value {
    fn header(&self) -> &Header {
        // SAFETY: a live owner always holds an initialized header.
        unsafe { self.0.as_ref() }
    }

    fn header_mut(&mut self) -> &mut Header {
        // SAFETY: the unique owner excludes access to this header.
        unsafe { self.0.as_mut() }
    }

    fn bytes(&self) -> &[MaybeUninit<u8>] {
        // Preserve arbitrary driver bytes, including possible padding.
        // SAFETY: construction allocated exactly this tail in the same block.
        unsafe {
            core::slice::from_raw_parts(self.0.as_ptr().add(1).cast(), self.header().len as usize)
        }
    }

    /// # Safety
    /// Source is readable and stable for len bytes when nonempty. The
    /// context permits allocation and eventual release of paged pool.
    unsafe fn capture(device: usize, kind: u32, source: *const u8, len: u32) -> Option<Self> {
        let layout = value_layout(len)?;
        // SAFETY: the pool supplies a fresh, pointer-aligned block or null.
        let p = NonNull::new(unsafe { allocate_saved(layout) }.cast::<Header>())?;
        // SAFETY: initialize before publication. The checked layout covers
        // the full header and tail. Zero length needs no source pointer.
        unsafe {
            p.as_ptr().write(Header {
                next: None,
                device,
                kind,
                len,
            });
            if len != 0 {
                core::ptr::copy_nonoverlapping(source, p.as_ptr().add(1).cast(), len as usize);
            }
        }
        Some(Self(p))
    }
}

pub(super) fn value_layout(len: u32) -> Option<Layout> {
    let header = Layout::new::<Header>();
    Layout::from_size_align(header.size().checked_add(len as usize)?, header.align()).ok()
}

impl Drop for Value {
    fn drop(&mut self) {
        // Normally a single detached value. Even a whole chain takes
        // constant stack space, with no recursive driver-sized drops.
        loop {
            let next = self.header_mut().next.take();
            let layout = value_layout(self.header().len).unwrap();
            // SAFETY: no outstanding readers or linked owners. The only
            // nontrivial field has been moved out before freeing.
            unsafe { free_saved(self.0.as_ptr().cast(), layout) };
            let Some(next) = next else { break };
            self.0 = core::mem::ManuallyDrop::new(next).0;
        }
    }
}

pub(crate) struct SavedProperties(PushLock<Option<Value>>);

impl SavedProperties {
    pub(crate) const fn new() -> Self {
        Self(PushLock::new(None))
    }

    /// # Safety
    /// Observe push-lock ordering, paged-pool IRQL and Value::capture's
    /// source contract. Remove a PDO's entry before its address is reused.
    pub(crate) unsafe fn replace(
        &'static self,
        token: &mut RunToken<'_, BelowDispatch>,
        device: usize,
        input: Option<(u32, *const u8, u32)>,
    ) -> Option<bool> {
        let mut fresh = match input {
            // SAFETY: the caller supplies a live source. Failure leaves
            // the published entry alone and never takes the lock.
            Some((kind, data, len)) => Some(unsafe { Value::capture(device, kind, data, len) }?),
            None => None,
        };
        // SAFETY: the private lock covers every lookup and splice. Readers
        // have finished copying before the old owner can leave this scope.
        let stale = unsafe {
            self.0.write(token, |first| {
                let mut slot = first;
                while slot.as_ref().is_some_and(|v| v.header().device != device) {
                    slot = &mut slot.as_mut().unwrap().header_mut().next;
                }
                let mut old = slot.take();
                let tail = old.as_mut().and_then(|v| v.header_mut().next.take());
                *slot = match fresh.as_mut() {
                    Some(v) => {
                        v.header_mut().next = tail;
                        fresh
                    }
                    None => tail,
                };
                old
            })
        };
        Some(stale.is_some()) // Drop the detached value outside the lock.
    }

    /// # Safety
    /// Observe push-lock ordering and paged-pool IRQL. Do not reenter
    /// this table from the copy operation.
    pub(crate) unsafe fn read<R>(
        &'static self,
        token: &mut RunToken<'_, BelowDispatch>,
        device: usize,
        copy: impl FnOnce(u32, &[MaybeUninit<u8>]) -> R,
    ) -> Option<R> {
        // SAFETY: only shared borrows are lent during this acquisition.
        unsafe {
            self.0.read(token, |first| {
                let mut slot = first;
                while let Some(value) = slot {
                    let header = value.header();
                    if header.device == device {
                        return Some(copy(header.kind, value.bytes()));
                    }
                    slot = &header.next;
                }
                None
            })
        }
    }
}
