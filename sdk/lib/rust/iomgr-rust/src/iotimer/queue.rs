//! Timer membership, publication, and enabled state have one lock.
//! The device owns the allocation. Only a detached timer can be freed.
#![deny(unsafe_op_in_unsafe_fn)]
use super::{
    ddk::{PDEVICE_OBJECT, PIO_TIMER, PVOID, _IO_TIMER},
    intrusive::{Detached, SpinList},
    token::{AtMostDispatch, RunToken},
};
use core::{mem::offset_of, ptr::null_mut};

struct TimerLink;
pub(crate) struct TimerQueue(SpinList<TimerLink, usize>);

impl TimerQueue {
    pub(crate) const fn new() -> Self {
        Self(SpinList::new(0))
    }

    /// # Safety
    /// Hold a live device through registration. Its timer slot must be
    /// null or owned by this queue. The routine, device and context must
    /// remain usable by the DPC until replacement, stop or removal.
    /// Supply a fresh nonpaged allocation or null and the matching free.
    pub(crate) unsafe fn register(
        &'static self,
        token: &mut RunToken<'_, AtMostDispatch>,
        device: PDEVICE_OBJECT,
        routine: unsafe extern "system" fn(PDEVICE_OBJECT, PVOID),
        context: PVOID,
        allocate: impl FnOnce() -> PIO_TIMER,
        free: impl FnOnce(PIO_TIMER),
    ) -> bool {
        // SAFETY: the lock excludes dispatch and slot changes. Replacing
        // an existing registration keeps its queue position and enabled bit.
        let replace = || unsafe {
            let timer = (*device).Timer;
            if timer.is_null() {
                return false;
            }
            (*timer).TimerRoutine = Some(routine);
            (*timer).Context = context;
            true
        };
        if unsafe { self.0.with(token, |_, _| replace()) } {
            return true;
        }

        // Do not allocate or free under the spin lock. Another initializer
        // can publish a timer while allocation is in progress.
        let fresh = allocate();
        if fresh.is_null() {
            return false;
        }
        // SAFETY: fresh is private until both the link and slot are set.
        let used = unsafe {
            self.0.with(token, |list, _| {
                if replace() {
                    return false;
                }
                fresh.write_bytes(0, 1);
                (*fresh).Type = 9;
                (*fresh).DeviceObject = device;
                (*fresh).TimerRoutine = Some(routine);
                (*fresh).Context = context;
                list.push_back(Detached::adopt(&raw mut (*fresh).IoTimerList));
                (*device).Timer = fresh;
                true
            })
        };
        if !used {
            free(fresh);
        }
        true
    }

    /// # Safety
    /// The device is live and any timer in its slot belongs to this queue.
    /// Before enabling, the registered context must be ready for dispatch.
    pub(crate) unsafe fn set_enabled(
        &'static self,
        token: &mut RunToken<'_, AtMostDispatch>,
        device: PDEVICE_OBJECT,
        enable: bool,
    ) {
        // SAFETY: each member contributes exactly one or zero. Count only
        // transitions, including when start or stop is requested twice.
        unsafe {
            self.0.with(token, |_, count| {
                let timer = (*device).Timer;
                if timer.is_null() || ((*timer).TimerEnabled != 0) == enable {
                    return;
                }
                (*timer).TimerEnabled = u16::from(enable);
                if enable {
                    *count += 1;
                } else {
                    *count -= 1;
                }
            });
        }
    }

    /// # Safety
    /// The device is live, with its timer slot managed by this queue.
    /// The caller owns disposal of the returned allocation.
    pub(crate) unsafe fn detach(
        &'static self,
        token: &mut RunToken<'_, AtMostDispatch>,
        device: PDEVICE_OBJECT,
        expected: Option<PIO_TIMER>,
    ) -> Option<PIO_TIMER> {
        // SAFETY: removal serializes with all callback use. Determine
        // membership before returning the right to free a record.
        unsafe {
            self.0.with(token, |list, count| {
                let timer = (*device).Timer;
                if timer.is_null() || expected.is_some_and(|p| p != timer) {
                    return None;
                }
                let ticket = list.remove(&raw mut (*timer).IoTimerList)?;
                (*device).Timer = null_mut();
                if (*timer).TimerEnabled != 0 {
                    (*timer).TimerEnabled = 0;
                    *count -= 1;
                }
                Some(
                    ticket
                        .into_raw()
                        .byte_sub(offset_of!(_IO_TIMER, IoTimerList))
                        .cast(),
                )
            })
        }
    }

    /// # Safety
    /// Invoke at DISPATCH_LEVEL. Driver callbacks must be resident,
    /// nonblocking and must not reenter the timer queue.
    pub(crate) unsafe fn dispatch(&'static self, token: &mut RunToken<'_, AtMostDispatch>) {
        // SAFETY: TimerLink is private. Only register inserts a node,
        // always at this offset. No callback can outlive the membership.
        unsafe {
            self.0.with(token, |list, count| {
                let mut remaining = *count;
                if remaining == 0 {
                    return;
                }
                list.visit_while(|entry| {
                    let timer: PIO_TIMER = entry
                        .as_ptr()
                        .byte_sub(offset_of!(_IO_TIMER, IoTimerList))
                        .cast();
                    if (*timer).TimerEnabled != 0 {
                        if let Some(callback) = (*timer).TimerRoutine {
                            callback((*timer).DeviceObject, (*timer).Context);
                        }
                        remaining -= 1;
                    }
                    remaining != 0
                });
                // Keep the Kani check free of debug formatting paths.
                debug_assert!(remaining == 0);
            });
        }
    }
}
