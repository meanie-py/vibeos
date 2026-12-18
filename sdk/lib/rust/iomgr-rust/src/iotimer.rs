use ntkrnl_sys::{
    base::{NTSTATUS, PVOID, STATUS_INSUFFICIENT_RESOURCES, STATUS_SUCCESS},
    constants::STATUS_INVALID_PARAMETER,
    ddk::{
        self, PDEVICE_OBJECT, PEXTENDED_DEVOBJ_EXTENSION, PIO_TIMER, PIO_TIMER_ROUTINE, _IO_TIMER,
    },
    ex::{ExAllocatePoolWithTag, ExFreePoolWithTag},
    intrusive,
    mm::NonPagedPool,
    opaque_ptr,
    token::{self, with_token, AtMostDispatch},
};

mod queue;
static TIMERS: queue::TimerQueue = queue::TimerQueue::new();
// TAG_IO_TIMER from internal/tag.h. Use one tag for allocation and teardown.
const TAG_IO_TIMER: u32 = u32::from_le_bytes(*b"IOTM");

#[no_mangle]
pub static mut IopTimerDpc: ddk::KDPC = unsafe { core::mem::zeroed() };
#[no_mangle]
pub static mut IopTimer: ddk::KTIMER = unsafe { core::mem::zeroed() };

#[no_mangle]
pub unsafe extern "system" fn IopTimerDispatch(
    _Dpc: *mut ddk::_KDPC,
    _DeferredContext: PVOID,
    _SystemArgument1: PVOID,
    _SystemArgument2: PVOID,
) {
    // The timer DPC holds the queue lock through each native callout.
    with_token::<AtMostDispatch, _>(|mut token| TIMERS.dispatch(&mut token));
}

#[no_mangle]
pub unsafe extern "system" fn IopRemoveTimerFromTimerList(Timer: PIO_TIMER) {
    // Internal ABI for a caller owning this live, attached timer. That
    // caller retains disposal responsibility after synchronous removal.
    let timer = opaque_ptr(Timer);
    let device = (*timer).DeviceObject;
    let detached =
        with_token::<AtMostDispatch, _>(|mut token| TIMERS.detach(&mut token, device, Some(timer)));
    debug_assert_eq!(detached, Some(timer));
}

// IoDeleteDevice has exclusive disposal rights. Clear the slot and finish
// any in-flight dispatch before freeing, with the lock already released.
pub(crate) unsafe fn delete_device_timer(
    token: &mut token::RunToken<'_, AtMostDispatch>,
    device: PDEVICE_OBJECT,
) {
    let removed = TIMERS.detach(token, device, None);
    if let Some(timer) = removed {
        ExFreePoolWithTag(timer.cast(), TAG_IO_TIMER);
    }
}

#[no_mangle]
pub unsafe extern "system" fn IoInitializeTimer(
    DeviceObject: PDEVICE_OBJECT,
    TimerRoutine: PIO_TIMER_ROUTINE,
    Context: PVOID,
) -> NTSTATUS {
    let device = opaque_ptr(DeviceObject);
    let context = opaque_ptr(Context);
    let Some(routine) = TimerRoutine else {
        return STATUS_INVALID_PARAMETER;
    };
    let registered = with_token::<AtMostDispatch, _>(|mut token| {
        TIMERS.register(
            &mut token,
            device,
            routine,
            context,
            || {
                ExAllocatePoolWithTag(
                    NonPagedPool,
                    core::mem::size_of::<_IO_TIMER>(),
                    TAG_IO_TIMER,
                )
                .cast()
            },
            |unused| ExFreePoolWithTag(unused.cast(), TAG_IO_TIMER),
        )
    });
    if registered {
        STATUS_SUCCESS
    } else {
        STATUS_INSUFFICIENT_RESOURCES
    }
}

#[no_mangle]
pub unsafe extern "system" fn IoStartTimer(DeviceObject: PDEVICE_OBJECT) {
    let device = opaque_ptr(DeviceObject);
    let extension = (*device).DeviceObjectExtension as PEXTENDED_DEVOBJ_EXTENSION;
    // Keep the native delete/unload/remove checks before enabling.
    if (*extension).ExtensionFlags & 0x0f == 0 {
        with_token::<AtMostDispatch, _>(|mut token| TIMERS.set_enabled(&mut token, device, true));
    }
}

#[no_mangle]
pub unsafe extern "system" fn IoStopTimer(DeviceObject: PDEVICE_OBJECT) {
    let device = opaque_ptr(DeviceObject);
    with_token::<AtMostDispatch, _>(|mut token| TIMERS.set_enabled(&mut token, device, false));
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:         ReactOS Kernel
//  * LICENSE:         GPL - See COPYING in the top level directory
//  * FILE:            ntoskrnl/io/iomgr/iotimer.c
//  * PURPOSE:         I/O Wrappers for Executive Timers
//  * PROGRAMMERS:     Alex Ionescu (alex.ionescu@reactos.org)
//  */
//
// /* INCLUDES *****************************************************************/
//
// #include <ntoskrnl.h>
// #define NDEBUG
// #include <debug.h>
//
// /* GLOBALS *******************************************************************/
//
// /* Timer Database */
// KSPIN_LOCK IopTimerLock;
// LIST_ENTRY IopTimerQueueHead;
//
// /* Timer Firing */
// KDPC IopTimerDpc;
// KTIMER IopTimer;
//
// /* Keep count of how many timers we have */
// ULONG IopTimerCount = 0;
//
// /* PRIVATE FUNCTIONS *********************************************************/
//
// VOID
// NTAPI
// IopTimerDispatch(IN PKDPC Dpc,
//                  IN PVOID DeferredContext,
//                  IN PVOID SystemArgument1,
//                  IN PVOID SystemArgument2)
// {
//     KIRQL OldIrql;
//     PLIST_ENTRY TimerEntry;
//     PIO_TIMER Timer;
//     ULONG i;
//
//     /* Check if any Timers are actually enabled as of now */
//     if (IopTimerCount)
//     {
//         /* Lock the Timers */
//         KeAcquireSpinLock(&IopTimerLock, &OldIrql);
//
//         /* Call the Timer Routine of each enabled Timer */
//         for (TimerEntry = IopTimerQueueHead.Flink, i = IopTimerCount;
//             (TimerEntry != &IopTimerQueueHead) && i;
//             TimerEntry = TimerEntry->Flink)
//         {
//             /* Get the timer and check if it's enabled */
//             Timer = CONTAINING_RECORD(TimerEntry, IO_TIMER, IoTimerList);
//             if (Timer->TimerEnabled)
//             {
//                 /* Call the timer routine */
//                 Timer->TimerRoutine(Timer->DeviceObject, Timer->Context);
//                 i--;
//             }
//         }
//
//         /* Unlock the Timers */
//         KeReleaseSpinLock(&IopTimerLock, OldIrql);
//     }
// }
//
// VOID
// NTAPI
// IopRemoveTimerFromTimerList(IN PIO_TIMER Timer)
// {
//     KIRQL OldIrql;
//
//     /* Lock Timers */
//     KeAcquireSpinLock(&IopTimerLock, &OldIrql);
//
//     /* Remove Timer from the List and Drop the Timer Count if Enabled */
//     RemoveEntryList(&Timer->IoTimerList);
//     if (Timer->TimerEnabled) IopTimerCount--;
//
//     /* Unlock the Timers */
//     KeReleaseSpinLock(&IopTimerLock, OldIrql);
// }
//
// /* PUBLIC FUNCTIONS **********************************************************/
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// IoInitializeTimer(IN PDEVICE_OBJECT DeviceObject,
//                   IN PIO_TIMER_ROUTINE TimerRoutine,
//                   IN PVOID Context)
// {
//     PIO_TIMER IoTimer = DeviceObject->Timer;
//     PAGED_CODE();
//
//     /* Check if we don't have a timer yet */
//     if (!IoTimer)
//     {
//         /* Allocate Timer */
//         IoTimer = ExAllocatePoolWithTag(NonPagedPool,
//                                         sizeof(IO_TIMER),
//                                         TAG_IO_TIMER);
//         if (!IoTimer) return STATUS_INSUFFICIENT_RESOURCES;
//
//         /* Set up the Timer Structure */
//         RtlZeroMemory(IoTimer, sizeof(IO_TIMER));
//         IoTimer->Type = IO_TYPE_TIMER;
//         IoTimer->DeviceObject = DeviceObject;
//         DeviceObject->Timer = IoTimer;
//     }
//
//     /* Setup the timer routine and context */
//     IoTimer->TimerRoutine = TimerRoutine;
//     IoTimer->Context = Context;
//
//     /* Add it to the Timer List */
//     ExInterlockedInsertTailList(&IopTimerQueueHead,
//                                 &IoTimer->IoTimerList,
//                                 &IopTimerLock);
//
//     /* Return Success */
//     return STATUS_SUCCESS;
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// IoStartTimer(IN PDEVICE_OBJECT DeviceObject)
// {
//     KIRQL OldIrql;
//     PIO_TIMER IoTimer = DeviceObject->Timer;
//
//     /* Make sure the device isn't unloading */
//     if (!(((PEXTENDED_DEVOBJ_EXTENSION)(DeviceObject->DeviceObjectExtension))->
//             ExtensionFlags & (DOE_UNLOAD_PENDING |
//                               DOE_DELETE_PENDING |
//                               DOE_REMOVE_PENDING |
//                               DOE_REMOVE_PROCESSED)))
//     {
//         /* Lock Timers */
//         KeAcquireSpinLock(&IopTimerLock, &OldIrql);
//
//         /* Check if the timer isn't already enabled */
//         if (!IoTimer->TimerEnabled)
//         {
//             /* Enable it and increase the timer count */
//             IoTimer->TimerEnabled = TRUE;
//             IopTimerCount++;
//         }
//
//         /* Unlock Timers */
//         KeReleaseSpinLock(&IopTimerLock, OldIrql);
//     }
// }
//
// /*
//  * @implemented
//  */
// VOID
// NTAPI
// IoStopTimer(PDEVICE_OBJECT DeviceObject)
// {
//     KIRQL OldIrql;
//     PIO_TIMER IoTimer = DeviceObject->Timer;
//
//     /* Lock Timers */
//     KeAcquireSpinLock(&IopTimerLock, &OldIrql);
//
//     /* Check if the timer is enabled */
//     if (IoTimer->TimerEnabled)
//     {
//         /* Disable it and decrease the timer count */
//         IoTimer->TimerEnabled = FALSE;
//         IopTimerCount--;
//     }
//
//     /* Unlock Timers */
//     KeReleaseSpinLock(&IopTimerLock, OldIrql);
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
