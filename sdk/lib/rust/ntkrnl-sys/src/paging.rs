//! Synchronous paging I/O on a private MDL with caller-owned locked pages.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::{
    ddk,
    token::{RunToken, Waitable},
};
use core::{cell::UnsafeCell, marker::PhantomPinned, mem::MaybeUninit, pin::pin};

const MAPPED: i16 = 1; // MDL_MAPPED_TO_SYSTEM_VA
const STATUS_PENDING: i32 = 0x103;

struct Completion {
    event: UnsafeCell<MaybeUninit<ddk::_KEVENT>>,
    status: UnsafeCell<MaybeUninit<ddk::_IO_STATUS_BLOCK>>,
    _pin: PhantomPinned,
}

// Exactly the transient system mapping belongs to this scope. Neither
// the descriptor, its PFNs, nor their lock counts transfer to it.
struct Mapping {
    mdl: ddk::PMDL,
    address: *mut core::ffi::c_void,
}

impl Drop for Mapping {
    fn drop(&mut self) {
        if !self.address.is_null() {
            // SAFETY: page_io only adopts mappings of private paging MDLs
            // after the IRP has finished. No other unmap path remains.
            unsafe { ddk::MmUnmapLockedPages(self.address, self.mdl) };
        }
    }
}

impl<L: Waitable> RunToken<'_, L> {
    /// Submit one read or synchronous write. Complete and clean up before
    /// giving the descriptor back, even on an I/O error.
    ///
    /// # Safety
    /// Supply a fresh private MDL of locked, cacheable pages, with valid
    /// length and PFNs. No borrowed mappings, partial MDLs or nonpaged
    /// pool MDLs. Keep pages locked through return. The operation must
    /// obey IoPageRead/IoSynchronousPageWrite completion rules. Only
    /// STATUS_PENDING may retain pointers, ending with status publication
    /// followed by one event signal. No unwind or user-mode wait. On ARM64
    /// request instruction synchronization for executable reads only.
    #[inline]
    pub unsafe fn page_io(
        self,
        mdl: ddk::PMDL,
        executable: bool,
        submit: impl FnOnce(ddk::PMDL, ddk::PKEVENT, ddk::PIO_STATUS_BLOCK) -> i32,
    ) -> i32 {
        // SAFETY: the caller upholds page_io_counted's contract, which is this one's.
        unsafe { self.page_io_counted(mdl, executable, submit) }.0
    }

    /// `page_io`, also returning the byte count the driver reported in the IOSB's
    /// `Information`. A paging read that succeeds but transfers fewer bytes than asked
    /// leaves the rest of its pages as they were before the read; only the caller knows
    /// how many bytes the file really had there.
    ///
    /// # Safety
    /// As for `page_io`.
    #[inline]
    pub unsafe fn page_io_counted(
        self,
        mdl: ddk::PMDL,
        executable: bool,
        submit: impl FnOnce(ddk::PMDL, ddk::PKEVENT, ddk::PIO_STATUS_BLOCK) -> i32,
    ) -> (i32, usize) {
        let completion = pin!(Completion {
            event: UnsafeCell::new(MaybeUninit::zeroed()),
            status: UnsafeCell::new(MaybeUninit::zeroed()),
            _pin: PhantomPinned,
        });
        let event = completion.event.get().cast();
        let iosb: ddk::PIO_STATUS_BLOCK = completion.status.get().cast();
        // SAFETY: initialize the self-linked event at its final address.
        unsafe { ddk::KeInitializeEvent(event, ddk::_EVENT_TYPE_NotificationEvent, 0) };
        let mut status = submit(mdl, event, iosb);
        if status == STATUS_PENDING {
            // SAFETY: the non-alertable kernel wait joins the IRP before
            // reading the completed status or inspecting the MDL flags.
            status = unsafe { self.wait_event(event, |_| (*iosb).__bindgen_anon_1.Status) };
        }

        // SAFETY: the driver is finished, and the owner transfers all
        // MDL_MAPPED_TO_SYSTEM_VA mappings created by this I/O.
        let address = unsafe {
            if (*mdl).MdlFlags & MAPPED != 0 {
                (*mdl).MappedSystemVa
            } else {
                core::ptr::null_mut()
            }
        };
        let mut mapping = Mapping { mdl, address };
        if executable && status >= 0 {
            // SAFETY: cache maintenance must see the same cached pages
            // as the read. Preserve the mandatory mapping policy.
            unsafe { mapping.sync_code() };
        }
        // SAFETY: the I/O is complete (synchronously, or joined above), so the IOSB
        // is no longer written; it was zeroed before submission.
        let information = unsafe { (*iosb).Information } as usize;
        (status, information)
    }
}

impl Mapping {
    unsafe fn sync_code(&mut self) {
        // SAFETY: the private MDL is still locked. Reuse the completed
        // I/O mapping if one exists. A mandatory map must succeed.
        unsafe {
            if self.address.is_null() {
                self.address = ddk::MmMapLockedPagesSpecifyCache(
                    self.mdl,
                    0,
                    ddk::_MEMORY_CACHING_TYPE_MmCached,
                    core::ptr::null_mut(),
                    1,
                    ddk::_MM_PAGE_PRIORITY_HighPagePriority as u32,
                );
                assert!(!self.address.is_null());
            }
            crate::inline::ke::KeSweepICache(self.address, (*self.mdl).ByteCount as usize);
        }
    }
}
