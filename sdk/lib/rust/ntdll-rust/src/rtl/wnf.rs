//! Publishing, querying and subscribing to WNF states; the kernel's half is ex-rust's wnf.rs.
//! The behaviour is Windows 11's, checked by ntdll_apitest Wnf.
//!
//! The kernel has one subscription per process and name, and signals one event. A pool thread
//! then collects each change and calls this process's subscribers of that name, in the order
//! they subscribed, one at a time. A subscriber is called only for a stamp newer than its last.

use core::mem::size_of;
use core::ptr::null_mut;
use ntdll_sys::nt::*;

type Callback = unsafe extern "system" fn(u64, ULONG, *const GUID, PVOID, PVOID, ULONG) -> NTSTATUS;

const MAX_DATA: usize = 4096;
const EVENT_DATA: u32 = 1;
const EVENT_NAME_DELETED: u32 = 0x10;

const SUCCESS: NTSTATUS = 0;
const INVALID_PARAMETER: NTSTATUS = 0xC000_000Du32 as NTSTATUS;
const NO_MEMORY: NTSTATUS = 0xC000_0017u32 as NTSTATUS;
const BUFFER_TOO_SMALL: NTSTATUS = 0xC000_0023u32 as NTSTATUS;

extern "system" {
    fn NtUpdateWnfStateData(
        Name: *const u64,
        Data: PVOID,
        Length: ULONG,
        Type: *const GUID,
        Scope: PVOID,
        Stamp: ULONG,
        Check: ULONG,
    ) -> NTSTATUS;
    fn NtQueryWnfStateData(
        Name: *const u64,
        Type: *const GUID,
        Scope: PVOID,
        Stamp: *mut ULONG,
        Data: PVOID,
        Size: *mut ULONG,
    ) -> NTSTATUS;
    fn NtSubscribeWnfStateChange(
        Name: *const u64,
        Stamp: ULONG,
        Mask: ULONG,
        Id: *mut u64,
    ) -> NTSTATUS;
    fn NtUnsubscribeWnfStateChange(Name: *const u64) -> NTSTATUS;
    fn NtSetWnfProcessNotificationEvent(Event: HANDLE) -> NTSTATUS;
    fn NtGetCompleteWnfStateSubscription(
        Name: *const u64,
        Id: *const u64,
        Mask: ULONG,
        Status: ULONG,
        Next: *mut Delivery,
        Size: ULONG,
    ) -> NTSTATUS;
    fn RtlRegisterWait(
        Wait: *mut HANDLE,
        Object: HANDLE,
        Callback: unsafe extern "system" fn(PVOID, BOOLEAN),
        Context: PVOID,
        Milliseconds: ULONG,
        Flags: ULONG,
    ) -> NTSTATUS;
    fn RtlAcquireSRWLockExclusive(Lock: *mut usize);
    fn RtlReleaseSRWLockExclusive(Lock: *mut usize);
    fn RtlWaitOnAddress(
        Address: *const u32,
        Compare: *const u32,
        Size: usize,
        Timeout: PVOID,
    ) -> NTSTATUS;
    fn RtlWakeAddressAll(Address: *const u32);
}

/// One change, as the kernel hands it over (`Delivery` in ex-rust's wnf.rs).
#[repr(C)]
struct Delivery {
    id: u64,
    name: u64,
    stamp: u32,
    size: u32,
    mask: u32,
    type_id: GUID,
    offset: u32,
    data: [u8; MAX_DATA],
}

pub struct Subscription {
    next: *mut Subscription,
    name: u64,
    /// The newest stamp this subscriber has seen.
    stamp: u32,
    callback: Callback,
    context: PVOID,
    /// The last round (one delivery) that looked at it, so that each is called at most once.
    round: u64,
    /// The thread its callback runs on, 0 for none.
    running: usize,
    /// Unsubscribed during its own callback: whoever runs that frees it.
    dead: bool,
}

struct State {
    first: *mut Subscription,
    round: u64,
    listening: bool,
    /// A thread is collecting, and another wake-up came meanwhile.
    collecting: bool,
    again: bool,
}

static mut LOCK: usize = 0;
static mut STATE: State = State {
    first: null_mut(),
    round: 0,
    listening: false,
    collecting: false,
    again: false,
};
/// Counts finished callbacks, for a thread waiting on one.
static mut FINISHED: u32 = 0;

/// Run `f` on the state under its lock. `f` may make system calls, but not call back.
unsafe fn locked<R>(f: impl FnOnce(&mut State) -> R) -> R {
    RtlAcquireSRWLockExclusive(&raw mut LOCK);
    let result = f(&mut *(&raw mut STATE));
    RtlReleaseSRWLockExclusive(&raw mut LOCK);
    result
}

fn thread_id() -> usize {
    // SAFETY: a running thread has a TEB.
    unsafe { (*NtCurrentTeb()).ClientId.UniqueThread as usize }
}

/// A heap block for one `T`.
unsafe fn allocate<T>() -> *mut T {
    RtlAllocateHeap((*NtCurrentPeb()).ProcessHeap, 0, size_of::<T>() as _).cast()
}

unsafe fn free<T>(block: *mut T) {
    RtlFreeHeap((*NtCurrentPeb()).ProcessHeap, 0, block.cast());
}

impl State {
    unsafe fn each(&self) -> impl Iterator<Item = *mut Subscription> {
        let mut next = self.first;
        core::iter::from_fn(move || {
            let this = next;
            if this.is_null() {
                return None;
            }
            next = (*this).next;
            Some(this)
        })
    }

    /// Last in the list, so that callbacks come in the order of subscription.
    unsafe fn append(&mut self, new: *mut Subscription) {
        match self.each().last() {
            Some(last) => (*last).next = new,
            None => self.first = new,
        }
    }

    /// Take `gone` off the list; the kernel's subscription goes with the name's last subscriber.
    unsafe fn unlink(&mut self, gone: *mut Subscription) {
        let mut link = &raw mut self.first;
        while !(*link).is_null() && *link != gone {
            link = &raw mut (**link).next;
        }
        if !(*link).is_null() {
            *link = (*gone).next;
        }
        let name = (*gone).name;
        if !self.each().any(|s| (*s).name == name) {
            NtUnsubscribeWnfStateChange(&name);
        }
    }

    /// Have the kernel wake `collect` when something changes.
    unsafe fn listen(&mut self) -> NTSTATUS {
        const EVENT_ALL_ACCESS: ULONG = 0x1F_0003;
        const SYNCHRONIZATION_EVENT: u32 = 1;
        const INFINITE: ULONG = u32::MAX as ULONG;
        const WT_EXECUTELONGFUNCTION: ULONG = 0x10;
        if self.listening {
            return SUCCESS;
        }
        let mut event: HANDLE = null_mut();
        let mut status = NtCreateEvent(
            &mut event,
            EVENT_ALL_ACCESS,
            null_mut(),
            SYNCHRONIZATION_EVENT as _,
            0,
        );
        if status < 0 {
            return status;
        }
        status = NtSetWnfProcessNotificationEvent(event);
        if status >= 0 {
            // Set once per process, so not tried again if the wait below cannot be made: the
            // subscription fails now, and later ones would too.
            let mut wait: HANDLE = null_mut();
            status = RtlRegisterWait(
                &mut wait,
                event,
                collect,
                null_mut(),
                INFINITE,
                WT_EXECUTELONGFUNCTION,
            );
        }
        if status < 0 {
            NtClose(event);
        }
        self.listening = status >= 0;
        status
    }
}

/// The event was signalled: take every change there is and call its subscribers.
unsafe extern "system" fn collect(_: PVOID, _: BOOLEAN) {
    // A slow callback does not keep the next signal from another pool thread. Leave the work to
    // the thread that is at it, or callbacks would overlap and come out of order.
    let mine = locked(|s| {
        s.again = true;
        !core::mem::replace(&mut s.collecting, true)
    });
    if !mine {
        return;
    }
    let delivery = allocate::<Delivery>();
    while locked(|s| {
        s.collecting = s.again;
        core::mem::replace(&mut s.again, false)
    }) {
        if delivery.is_null() {
            continue;
        }
        let mut status = NtGetCompleteWnfStateSubscription(
            null_mut(),
            null_mut(),
            0,
            0,
            delivery,
            size_of::<Delivery>() as _,
        );
        while status == SUCCESS {
            deliver(&*delivery);
            let (name, id, mask) = ((*delivery).name, (*delivery).id, (*delivery).mask);
            status = NtGetCompleteWnfStateSubscription(
                &name,
                &id,
                mask,
                0,
                delivery,
                size_of::<Delivery>() as _,
            );
        }
    }
    if !delivery.is_null() {
        free(delivery);
    }
}

unsafe fn deliver(d: &Delivery) {
    let round = locked(|s| {
        s.round += 1;
        s.round
    });
    let me = thread_id();
    let type_id = &raw const d.type_id;
    let typed = core::slice::from_raw_parts(type_id.cast::<u8>(), size_of::<GUID>())
        .iter()
        .any(|b| *b != 0);
    let type_id = if typed { type_id } else { core::ptr::null() };
    let data = if d.size == 0 {
        null_mut()
    } else {
        (&raw const d.data).cast_mut().cast()
    };
    // The list may change during a callback, so each search starts over; `round` marks the seen.
    while let Some(s) = locked(|state| {
        let s = state.each().find(|s| {
            let s = &**s;
            let due =
                d.mask & EVENT_NAME_DELETED != 0 || d.mask & EVENT_DATA != 0 && d.stamp > s.stamp;
            s.name == d.name && s.round != round && !s.dead && due
        })?;
        (*s).round = round;
        (*s).running = me;
        if d.mask & EVENT_DATA != 0 {
            (*s).stamp = d.stamp;
        }
        Some(s)
    }) {
        ((*s).callback)(
            d.name,
            d.stamp,
            type_id,
            (*s).context,
            data,
            d.size as ULONG,
        );
        locked(|state| {
            (*s).running = 0;
            if (*s).dead {
                state.unlink(s);
                free(s);
            }
            FINISHED = FINISHED.wrapping_add(1);
        });
        RtlWakeAddressAll(&raw const FINISHED);
    }
}

/// `Unknown` is an argument Windows has there; it was 0 in every call I tried.
#[no_mangle]
pub unsafe extern "system" fn RtlSubscribeWnfStateChangeNotification(
    SubscriptionOut: *mut *mut Subscription,
    StateName: u64,
    ChangeStamp: ULONG,
    Callback: Option<Callback>,
    CallbackContext: PVOID,
    TypeId: *const GUID,
    _SerializationGroup: ULONG,
    _Unknown: ULONG,
) -> NTSTATUS {
    let Some(callback) = Callback else {
        return INVALID_PARAMETER;
    };
    if !TypeId.is_null() {
        // The kernel's subscription has no type to check, but a query does.
        let (mut stamp, mut size) = (0, 0);
        let status = NtQueryWnfStateData(
            &StateName,
            TypeId,
            null_mut(),
            &mut stamp,
            null_mut(),
            &mut size,
        );
        if status < 0 && status != BUFFER_TOO_SMALL {
            return status;
        }
    }
    let new = allocate::<Subscription>();
    if new.is_null() {
        return NO_MEMORY;
    }
    new.write(Subscription {
        next: null_mut(),
        name: StateName,
        stamp: ChangeStamp as u32,
        callback,
        context: CallbackContext,
        round: 0,
        running: 0,
        dead: false,
    });
    // Before the first callback can come, which may be before this returns.
    *SubscriptionOut = new;
    let status = locked(|s| {
        let mut status = s.listen();
        if status >= 0 {
            status = NtSubscribeWnfStateChange(
                &StateName,
                ChangeStamp,
                (EVENT_DATA | EVENT_NAME_DELETED) as _,
                null_mut(),
            );
        }
        if status >= 0 {
            s.append(new);
        }
        status
    });
    if status < 0 {
        *SubscriptionOut = null_mut();
        free(new);
    }
    status
}

unsafe fn unsubscribe(subscription: *mut Subscription, wait: bool) -> NTSTATUS {
    let busy = locked(|state| {
        if !state.each().any(|s| s == subscription) || (*subscription).dead {
            return Err(INVALID_PARAMETER);
        }
        let running = (*subscription).running;
        if running == 0 {
            state.unlink(subscription);
            free(subscription);
        } else {
            (*subscription).dead = true;
        }
        Ok((running != 0 && running != thread_id()).then_some(FINISHED))
    });
    let mut seen = match busy {
        Err(status) => return status,
        Ok(Some(finished)) if wait => finished,
        // Its own callback cannot wait for itself.
        Ok(_) => return SUCCESS,
    };
    // Whoever runs the callback frees it, so "gone from the list" is "finished". A new one at
    // the same address would be alive.
    while locked(|state| {
        seen = FINISHED;
        state.each().any(|s| s == subscription && (*s).dead)
    }) {
        RtlWaitOnAddress(&raw const FINISHED, &seen, size_of::<u32>(), null_mut());
    }
    SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn RtlUnsubscribeWnfStateChangeNotification(
    Subscription: *mut Subscription,
) -> NTSTATUS {
    unsubscribe(Subscription, false)
}

/// As above, and its callback is not running any more when this returns.
#[no_mangle]
pub unsafe extern "system" fn RtlUnsubscribeWnfNotificationWaitForCompletion(
    Subscription: *mut Subscription,
) -> NTSTATUS {
    unsubscribe(Subscription, true)
}

#[no_mangle]
pub unsafe extern "system" fn RtlPublishWnfStateData(
    StateName: u64,
    TypeId: *const GUID,
    Buffer: PVOID,
    Length: ULONG,
    ExplicitScope: PVOID,
) -> NTSTATUS {
    NtUpdateWnfStateData(&StateName, Buffer, Length, TypeId, ExplicitScope, 0, 0)
}

/// Publish only if `MatchingChangeStamp` is still the current one.
#[no_mangle]
pub unsafe extern "system" fn RtlTestAndPublishWnfStateData(
    StateName: u64,
    TypeId: *const GUID,
    Buffer: PVOID,
    Length: ULONG,
    ExplicitScope: PVOID,
    MatchingChangeStamp: ULONG,
) -> NTSTATUS {
    NtUpdateWnfStateData(
        &StateName,
        Buffer,
        Length,
        TypeId,
        ExplicitScope,
        MatchingChangeStamp,
        1,
    )
}

/// Pass the current data to `Callback`, on this thread, and return what that returns.
#[no_mangle]
pub unsafe extern "system" fn RtlQueryWnfStateDataWithExplicitScope(
    ChangeStamp: *mut ULONG,
    StateName: u64,
    Callback: Option<Callback>,
    CallbackContext: PVOID,
    TypeId: *const GUID,
    ExplicitScope: PVOID,
) -> NTSTATUS {
    let Some(callback) = Callback else {
        return INVALID_PARAMETER;
    };
    let data = allocate::<[u8; MAX_DATA]>();
    if data.is_null() {
        return NO_MEMORY;
    }
    let mut size = MAX_DATA as ULONG;
    let mut stamp = 0;
    let mut status = NtQueryWnfStateData(
        &StateName,
        TypeId,
        ExplicitScope,
        &mut stamp,
        data.cast(),
        &mut size,
    );
    if status >= 0 {
        *ChangeStamp = stamp;
        let bytes = if size == 0 { null_mut() } else { data.cast() };
        status = callback(StateName, stamp, TypeId, CallbackContext, bytes, size);
    }
    free(data);
    status
}

#[no_mangle]
pub unsafe extern "system" fn RtlQueryWnfStateData(
    ChangeStamp: *mut ULONG,
    StateName: u64,
    Callback: Option<Callback>,
    CallbackContext: PVOID,
    TypeId: *const GUID,
) -> NTSTATUS {
    RtlQueryWnfStateDataWithExplicitScope(
        ChangeStamp,
        StateName,
        Callback,
        CallbackContext,
        TypeId,
        null_mut(),
    )
}
