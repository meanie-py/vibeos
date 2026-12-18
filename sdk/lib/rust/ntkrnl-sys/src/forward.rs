//! Transfer one native dispatch and unwind completion frames. Never borrow
//! a whole IRP across a call into another driver.
#![deny(unsafe_op_in_unsafe_fn)]
use super::irp::current;
use crate::{
    constants::STATUS_PENDING,
    ddk,
    driver_ddk::IoCallDriver,
    inline::tier1::{
        irp_current_stack_location_slot, IoGetCurrentIrpStackLocation,
        IoSkipCurrentIrpStackLocation,
    },
    token::{RunToken, Waitable},
};
use core::{
    marker::PhantomData,
    mem::{offset_of, size_of, MaybeUninit},
    ptr,
};

const SL_PENDING_RETURNED: u8 = 0x01;
const SL_ERROR_RETURNED: u8 = 0x02;
const SL_INVOKE_ON_CANCEL: u8 = 0x20;
const SL_INVOKE_ON_SUCCESS: u8 = 0x40;
const SL_INVOKE_ON_ERROR: u8 = 0x80;
const STATUS_MORE_PROCESSING_REQUIRED: i32 = 0xc0000016_u32 as i32;

type Brand<'a> = PhantomData<fn(&'a ()) -> &'a ()>;

/// One dispatch, bound to one lower device. Cannot escape or be duplicated.
#[must_use]
pub struct Forward<'a> {
    device: ddk::PDEVICE_OBJECT,
    irp: ddk::PIRP,
    _brand: Brand<'a>,
}

/// Only a consuming transition can produce a result for this dispatch.
#[must_use]
pub struct Forwarded<'a, R>(R, Brand<'a>);

/// # Safety
/// Supply a live lower target and sole dispatch rights to an initialized
/// native IRP with its actual Size. No cancel routine, pending mark, or
/// competing completion by this layer. The lower stack must obey the NT
/// completion contract. For pass-through, supply a valid current frame
/// with room to increment CurrentLocation. Do not touch the packet after
/// pass-through. For synchronous use, blocking in kernel mode must be legal
/// and lower drivers must complete once, before returning unless pending.
/// No lock needed for progress may be held. The body must not unwind.
pub unsafe fn with_lower<R>(
    device: ddk::PDEVICE_OBJECT,
    irp: ddk::PIRP,
    body: impl for<'a> FnOnce(Forward<'a>) -> Forwarded<'a, R>,
) -> R {
    body(Forward {
        device,
        irp,
        _brand: PhantomData,
    })
    .0
}

impl<'a> Forward<'a> {
    /// Reuse the caller's frame and completion registration. Even a
    /// synchronous return may already have destroyed the packet.
    pub fn pass(self) -> Forwarded<'a, i32> {
        // SAFETY: with_lower grants the single skip and call.
        unsafe {
            IoSkipCurrentIrpStackLocation(self.irp);
            Forwarded(IoCallDriver(self.device, self.irp), PhantomData)
        }
    }

    /// Keep this frame. False means no lower call was made. True returns
    /// ownership, including on an I/O error. Inspect IoStatus separately.
    pub fn synchronous<L: Waitable>(self, token: RunToken<'_, L>) -> Forwarded<'a, bool> {
        let irp = self.irp;
        // SAFETY: validate the frame against the actual packet before
        // addressing its predecessor. Both frames are resident and distinct.
        unsafe {
            let Some(src) = current(irp) else {
                return Forwarded(false, PhantomData);
            };
            if (*irp).CurrentLocation <= 1 || (*irp).StackCount > i8::MAX - 2 {
                return Forwarded(false, PhantomData);
            }
            let dst = src.sub(1);
            let mut storage = MaybeUninit::<ddk::_KEVENT>::uninit();
            let event = storage.as_mut_ptr();
            ddk::KeInitializeEvent(event, ddk::_EVENT_TYPE_NotificationEvent, 0);
            // Copy only the DDK prefix. Never inherit a higher driver's
            // routine, context, or pending bit.
            ptr::copy_nonoverlapping(
                src.cast::<u8>(),
                dst.cast::<u8>(),
                offset_of!(ddk::_IO_STACK_LOCATION, CompletionRoutine),
            );
            (*dst).CompletionRoutine = Some(reclaim);
            (*dst).Context = event.cast();
            (*dst).Control = SL_INVOKE_ON_SUCCESS | SL_INVOKE_ON_ERROR | SL_INVOKE_ON_CANCEL;
            if IoCallDriver(self.device, irp) == STATUS_PENDING {
                // A notification event also covers completion before wait.
                token.wait_event(event, |_| ());
            }
            Forwarded(true, PhantomData)
        }
    }
}

unsafe extern "system" fn reclaim(
    _: ddk::PDEVICE_OBJECT,
    _: ddk::PIRP,
    context: ddk::PVOID,
) -> i32 {
    // SAFETY: synchronous keeps this event resident until the call and
    // any pending wait finish. Signal even if PendingReturned was lost.
    // The waiter can resume immediately. Touch neither packet nor event again.
    unsafe {
        ddk::KeSetEvent(context.cast(), 0, 0);
    }
    STATUS_MORE_PROCESSING_REQUIRED
}

#[must_use]
pub enum Unwind {
    /// A callback retained, reissued or freed the packet.
    Stopped,
    /// All frames retired. Only now may the I/O manager finalize the IRP.
    Finish(ddk::PIRP),
    /// The cursor is past the last possible completion frame.
    AlreadyComplete,
    /// A malformed cursor or missing required callback. Do not finalize.
    Invalid,
}

fn invoke(control: u8, status: i32, cancel: u8) -> bool {
    control
        & (if status >= 0 {
            SL_INVOKE_ON_SUCCESS
        } else {
            SL_INVOKE_ON_ERROR
        })
        != 0
        || (cancel != 0 && control & SL_INVOKE_ON_CANCEL != 0)
}

/// # Safety
/// Own completion of a live initialized IRP with Size bytes of contiguous
/// storage and initialized active frames. Each requested routine must be
/// callable at the current IRQL. Unless it returns MORE_PROCESSING_REQUIRED,
/// it must leave the packet live with its stack cursor unchanged. A stopping
/// routine takes ownership. Use only the packet returned by Finish afterward.
pub unsafe fn unwind(irp: ddk::PIRP) -> Unwind {
    // SAFETY: validate the whole extent first. Derive addresses from the
    // allocation, using the stored stack pointer only as a consistency check.
    unsafe {
        let count = (*irp).StackCount;
        let mut location = (*irp).CurrentLocation;
        if !(0..=i8::MAX - 2).contains(&count)
            || location < 1
            || size_of::<ddk::_IRP>() + count as usize * size_of::<ddk::_IO_STACK_LOCATION>()
                > (*irp).Size as usize
        {
            return Unwind::Invalid;
        }
        if location > count + 1 {
            return Unwind::AlreadyComplete;
        }
        let base = irp.add(1).cast::<ddk::_IO_STACK_LOCATION>();
        let slot = irp_current_stack_location_slot(irp);
        let mut frame = base.add((location - 1) as usize);
        if IoGetCurrentIrpStackLocation(irp) != frame {
            return Unwind::Invalid;
        }
        let mut last_error = if location <= count && (*base).Control & SL_ERROR_RETURNED != 0 {
            (*base).Parameters.Others.Argument4 as usize as i32
        } else {
            0
        };

        while location <= count {
            let control = (*frame).Control;
            let status = (*irp).IoStatus.__bindgen_anon_1.Status;
            (*irp).PendingReturned = control & SL_PENDING_RETURNED;
            if status < 0 && status != last_error {
                last_error = status;
                (*frame).Control |= SL_ERROR_RETURNED;
                (*base).Parameters.Others.Argument4 =
                    ptr::without_provenance_mut(status as u32 as usize);
                (*base).Control |= SL_ERROR_RETURNED;
            }
            let call = invoke(control, status, (*irp).Cancel);
            location += 1;
            let caller = frame.add(1);
            (*irp).CurrentLocation = location;
            *slot = caller;

            // Mirror IopClearStackLocation. Argument4 carries the error
            // history across a stopped and later resumed completion.
            (*frame).MinorFunction = 0;
            (*frame).Flags = 0;
            (*frame).Control &= SL_ERROR_RETURNED;
            (*frame).Parameters.Others.Argument1 = ptr::null_mut();
            (*frame).Parameters.Others.Argument2 = ptr::null_mut();
            (*frame).Parameters.Others.Argument3 = ptr::null_mut();
            (*frame).FileObject = ptr::null_mut();
            if call {
                let Some(routine) = (*frame).CompletionRoutine else {
                    return Unwind::Invalid;
                };
                let device = if location <= count {
                    (*caller).DeviceObject
                } else {
                    ptr::null_mut()
                };
                if routine(device, irp, (*frame).Context) == STATUS_MORE_PROCESSING_REQUIRED {
                    return Unwind::Stopped;
                }
                if (*irp).CurrentLocation != location
                    || *slot != caller
                    || (*irp).StackCount != count
                {
                    return Unwind::Invalid;
                }
            } else if location <= count && control & SL_PENDING_RETURNED != 0 {
                (*caller).Control |= SL_PENDING_RETURNED;
            }
            frame = caller;
        }
        // NT's completed sentinel is one slot beyond the one-past pointer.
        // Preserve its address without requiring an in-bounds offset.
        (*irp).CurrentLocation = count + 2;
        *slot = frame.wrapping_add(1);
        Unwind::Finish(irp)
    }
}
