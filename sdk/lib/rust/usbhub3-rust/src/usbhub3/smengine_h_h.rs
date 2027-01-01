use crate::prelude::*;
use core::ffi::c_void;






































































































































impl _SM_EVENT_INFO {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _SM_RESULT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _SM_TRACE {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmState_HubMachine_HubEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmState_PortMachine_PortEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmState_DeviceMachine_DsmEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmMachine_HubMachine_HubEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_HubMachine_HubEvent) {
        let this_: *mut Self = self;
        NT_ASSERT!((*Initial).Entry.is_none());

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock));
        (*this_).m_Frames[0] = Initial;
        (*this_).m_Depth = 0;
        (*this_).m_Count = 0;
        (*this_).m_Running = FALSE;
        (*this_).m_Paused = FALSE;
        (*this_).m_WaitingForPassive = FALSE;
        (*this_).m_WaitingForTimer = FALSE;
        (*this_).m_TraceIndex = 0;
        (*this_).m_UnexpectedCount = 0;
        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Trace) as *mut core::ffi::c_void,
            core::mem::size_of::<[SM_TRACE; 32 as usize]>(),
        );
        (*this_).Trace(SmTraceEntered, (SM_NO_EVENT) as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = core::ptr::addr_of!(HubMachine__EventInfo[Ev as ULONG as usize]);
        let mut current: *const SmState_HubMachine_HubEvent;
        let mut result: SM_RESULT = core::mem::zeroed();
        let mut irql: KIRQL = core::mem::zeroed();

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*(*this_).Self_()).__base0.SmAccepts(Ev) == 0 || ((*info).Coalesce != 0 && (*this_).IsQueued(Ev) != 0)
        {
            (*this_).Trace(SmTraceRejected, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return FALSE;
        }

        (*this_).Trace(SmTracePosted, Ev as USHORT);

        if (*info).Replace != 0 && (*this_).RemoveQueued(Ev) != 0
        {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            (*(*this_).Self_()).__base0.SmOnDequeue(Ev);
            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
        }

        if (*info).Class == SmEventResume
        {
            if (*this_).m_Paused == 0 || (*this_).m_Running == 0
            {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, Ev as USHORT);
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                SM_BREAK!(b"Resume event posted to a machine that is not paused\0".as_ptr() as *const i8);
                return TRUE;
            }

            /* The paused drainer already left, this thread takes over */
            (*this_).m_Paused = FALSE;
            (*this_).Trace(SmTraceResumed, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).SmReference();
            result = (*this_).Dispatch(Ev);
            if (*this_).Run(irql, Ev as USHORT, result, core::ptr::null()) == 0
            {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        if (*this_).m_WaitingForTimer != 0
        {
            /* The drainer stopped after entering a state, the entry runs once the timer is done */
            if Ev as USHORT != SmMachine_HubMachine_HubEvent__SmTimerEventId
            {
                NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, (*this_).m_Count < (SM_QUEUE_DEPTH as u8));
                (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
                (*this_).m_Count += 1;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return TRUE;
            }

            (*this_).m_WaitingForTimer = FALSE;
            current = (*this_).SmCurrent();
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            result = if let Some(entry) = (*current).Entry {
                entry(&mut *(*this_).Self_())
            } else {
                SmMachine_HubMachine_HubEvent::SmHandled()
            };
            if (*this_).Run(irql, Ev as USHORT, result, current) == 0
            {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, (*this_).m_Count < (SM_QUEUE_DEPTH as u8));
        (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
        (*this_).m_Count += 1;

        if (*this_).m_Running != 0
        {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return TRUE;
        }

        (*this_).m_Running = TRUE;
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        (*(*this_).Self_()).SmReference();
        if (*this_).Run(irql, Ev as USHORT, SmMachine_HubMachine_HubEvent::SmHandled(), core::ptr::null()) == 0
        {
            (*(*this_).Self_()).SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmContinueOnPassive(&mut self) {
        let this_: *mut Self = self;
        let mut current: *const SmState_HubMachine_HubEvent;
        let mut result: SM_RESULT;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*this_).m_WaitingForPassive == 0 || (*this_).m_Running == 0 {
            (*this_).m_UnexpectedCount += 1;
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            SM_BREAK!(b"Passive continuation without a state waiting for it\0".as_ptr() as *const i8);
            return;
        }

        (*this_).m_WaitingForPassive = FALSE;
        current = (*this_).SmCurrent();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        /* The reference taken by the drainer that queued the work item carries over */
        result = if let Some(entry) = (*current).Entry {
            entry(&mut *(*this_).Self_())
        } else {
            SmMachine_HubMachine_HubEvent::SmHandled()
        };
        if (*this_).Run((PASSIVE_LEVEL as u8), (SM_NO_EVENT as u16), result, current) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_HubMachine_HubEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[(*this_).m_Depth as usize];
    }
    pub unsafe fn SmDepth(&mut self) -> ULONG {
        let this_: *mut Self = self;
        ((*this_).m_Depth) as _
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result = SM_RESULT { Kind: Kind as UCHAR, Frame: (SM_FRAME_INNERMOST as u8), Event: Ev, Target: Target };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_HubMachine_HubEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_HubMachine_HubEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_HubMachine_HubEvent) -> SM_RESULT {
        return SmMachine_HubMachine_HubEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmCall(Start: *const SmState_HubMachine_HubEvent) -> SM_RESULT {
        return SmMachine_HubMachine_HubEvent::SmMakeResult(SmResultCall, (SM_NO_EVENT) as USHORT, (Start).cast());
    }
    pub unsafe fn SmReturn(Ev: HubEvent) -> SM_RESULT {
        return SmMachine_HubMachine_HubEvent::SmMakeResult(SmResultReturn, Ev as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmAccepts(&mut self, Ev: HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let _ = this_;
        UNREFERENCED_PARAMETER!(Ev);
        return TRUE;
    }
    pub unsafe fn SmOnDequeue(&mut self, Ev: HubEvent) {
        let this_: *mut Self = self;
        let _ = this_;
        let _ = Ev;
        UNREFERENCED_PARAMETER!(Ev);
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn Self_(&mut self) -> *mut HubMachine {
        let this_: *mut Self = self;
        return this_ as *mut HubMachine;
    }
    pub unsafe fn HasFlag(Target: *const SmState_HubMachine_HubEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_HubMachine_HubEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_HubMachine_HubEvent, Ev: HubEvent) -> BOOLEAN {
        let mut list: *const HubEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != HubEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_HubMachine_HubEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;
        while (frame > 0) && SmMachine_HubMachine_HubEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0 {
            frame -= 1;
        }
        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut index: ULONG;

        index = 0;
        while index < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[index as usize] == Ev {
                return TRUE;
            }
            index += 1;
        }

        return FALSE;
    }
    pub unsafe fn RemoveQueued(&mut self, Ev: HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut read: ULONG;
        let mut write: ULONG = 0;

        read = 0;
        while read < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[read as usize] != Ev {
                (*this_).m_Queue[write as usize] = (*this_).m_Queue[read as usize];
                write += 1;
            }
            read += 1;
        }

        if write == (*this_).m_Count as ULONG {
            return FALSE;
        }

        (*this_).m_Count = write as UCHAR;
        return TRUE;
    }
    pub unsafe fn Dequeue(&mut self, Ev: *mut HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_HubMachine_HubEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_HubMachine_HubEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS);
        let criticalOnly: BOOLEAN = SmMachine_HubMachine_HubEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY);
        let mut pass: ULONG;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        pass = 0;
        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < ((*this_).m_Count as ULONG) {
                let eventClass: SM_EVENT_CLASS =
                    HubMachine__EventInfo[((*this_).m_Queue[index as usize] as ULONG) as usize].Class;
                let eligible: BOOLEAN;

                if eventClass == SmEventCritical {
                    eligible = TRUE;
                } else if eventClass == SmEventRequest {
                    eligible = ((takesRequests != 0)
                        && ((HubMachine__SmCompletionsFirst == 0) || (pass == 1))) as BOOLEAN;
                } else {
                    eligible = (criticalOnly == 0) as BOOLEAN;
                }

                if eligible != 0 {
                    found = index;
                    break;
                }
                index += 1;
            }

            if HubMachine__SmCompletionsFirst == 0 {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < ((*this_).m_Count as ULONG) {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count -= 1;
        return TRUE;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_HubMachine_HubEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_HubMachine_HubEvent;
        let mut list: *const HubEvent;

        walk = Entered;
        while !walk.is_null() {
            'next: {
                if (*walk).Discards.is_null() {
                    break 'next;
                }

                list = (*walk).Discards;
                while *list != HubEvent_Count {
                    'body: {
                        if (*this_).RemoveQueued(*list) == 0 {
                            break 'body;
                        }

                        (*this_).Trace(SmTraceDiscarded, *list as USHORT);
                        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), *Irql);
                        (*(*this_).Self_()).__base0.SmOnDequeue(*list);
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), Irql);
                    }
                    list = list.add(1);
                }
            }
            walk = (*walk).Parent;
        }
    }
    pub unsafe fn Trace(&mut self, Kind: SM_TRACE_KIND, Ev: USHORT) {
        let this_: *mut Self = self;
        let idx: usize = (*this_).m_TraceIndex as usize;
        let entry: PSM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[idx]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = ((((*this_).m_TraceIndex as i32) + 1) & (SM_TRACE_MASK as i32)) as UCHAR;

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled
        {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_,
                     (*entry).State,
                     if Ev < (HubEvent_Count as USHORT) {
                         HubMachine__EventInfo[Ev as usize].Name as *const i8
                     } else {
                         b"?\0".as_ptr() as *const i8
                     });
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: HubEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_HubMachine_HubEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            while !walk.is_null() {
                if SmMachine_HubMachine_HubEvent::Discards(walk, Ev) != 0 {
                    return SmMachine_HubMachine_HubEvent::SmHandled();
                }

                match (*walk).Handler {
                    None => {}
                    Some(h) => {
                        result = h(&mut *(*this_).Self_(), Ev);
                        if (result.Kind) as u32 != SmResultUnhandled { // SmResultUnhandled: enum constant, defined by caller
                            result.Frame = frame as UCHAR;
                            return result;
                        }
                    }
                }

                walk = (*walk).Parent;
            }

            if frame == 0 {
                break;
            }

            frame -= 1;
        }

        return SmMachine_HubMachine_HubEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_HubMachine_HubEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_HubMachine_HubEvent = core::ptr::null();
        let mut previous: *const SmState_HubMachine_HubEvent = core::ptr::null();
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG = 0;
        let mut canceled: BOOLEAN = 0;
        let mut ev: HubEvent = core::mem::zeroed();
        let mut irql: KIRQL = 0;

        loop {
            /* Whoever posts the resume event owns the machine now, touch nothing */
            if (Result.Kind) as u32 == SmResultPaused {
                return FALSE;
            }

            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

            if (!Entered.is_null()) && ((Result.Kind) as u32 != SmResultCall) {
                (*this_).Purge(Entered, core::ptr::addr_of_mut!(irql));
            }
            Entered = core::ptr::null();

            if (Result.Kind) as u32 == SmResultReturn {
                NT_ASSERTMSG!("Return from the outermost frame", (*this_).m_Depth > 0);
                (*this_).m_Depth = (*this_).m_Depth.wrapping_sub(1);
                (*this_).Trace(SmTraceReturned, Result.Event);
                (*this_).Purge((*this_).SmCurrent(), core::ptr::addr_of_mut!(irql));
                traced = Result.Event;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Result = (*this_).Dispatch(Result.Event as HubEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_HubMachine_HubEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", (*this_).m_Depth + 1 < (SM_MAX_DEPTH as u8));
                    (*this_).m_Depth = (*this_).m_Depth.wrapping_add(1);
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) { (*this_).m_Depth as ULONG } else { (Result.Frame) as _ };
                    while ((*this_).m_Depth as ULONG) > frame {
                        if SmMachine_HubMachine_HubEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER) == 0 {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth = (*this_).m_Depth.wrapping_sub(1);
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmStateChanged();

                    if (SmMachine_HubMachine_HubEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT) != 0) &&
                        (traced != SmMachine_HubMachine_HubEvent__SmTimerEventId) {
                        canceled = (*(*this_).Self_()).__base0.SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if (canceled == 0) && ((*this_).RemoveQueued(SmMachine_HubMachine_HubEvent__SmTimerEventId as HubEvent) == 0) {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if (SmMachine_HubMachine_HubEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
                    (*this_).m_WaitingForPassive = TRUE;
                    (*this_).Trace(SmTraceWaitPassive, traced);
                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).SmQueuePassive();
                    return TRUE;
                }

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Entered = target;
                Result = if let Some(entry) = (*target).Entry {
                    entry(&mut *(*this_).Self_())
                } else {
                    SmMachine_HubMachine_HubEvent::SmHandled()
                };
                continue;
            }

            if (Result.Kind) as u32 == SmResultUnhandled {
                (*this_).m_UnexpectedCount = (*this_).m_UnexpectedCount.wrapping_add(1);
                (*this_).Trace(SmTraceUnhandled, traced);
                SM_BREAK!("State machine got an event no state handles");
            }

            if (*this_).Dequeue(core::ptr::addr_of_mut!(ev)) == 0 {
                (*this_).m_Running = FALSE;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return FALSE;
            }

            traced = ev as USHORT;
            (*this_).Trace(SmTraceDispatched, traced);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).__base0.SmOnDequeue(ev);
            Result = (*this_).Dispatch(ev);
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmMachine_PortMachine_PortEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_PortMachine_PortEvent) {
        let this_: *mut Self = self;
        NT_ASSERT!((*Initial).Entry.is_none());

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock));
        (*this_).m_Frames[0] = Initial;
        (*this_).m_Depth = 0;
        (*this_).m_Count = 0;
        (*this_).m_Running = FALSE;
        (*this_).m_Paused = FALSE;
        (*this_).m_WaitingForPassive = FALSE;
        (*this_).m_WaitingForTimer = FALSE;
        (*this_).m_TraceIndex = 0;
        (*this_).m_UnexpectedCount = 0;
        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Trace) as *mut core::ffi::c_void,
            core::mem::size_of_val(&(*this_).m_Trace),
        );
        (*this_).Trace(SmTraceEntered, (SM_NO_EVENT) as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = core::ptr::addr_of!(PortMachine__EventInfo[Ev as ULONG as usize]);
        let mut current: *const SmState_PortMachine_PortEvent = core::ptr::null();
        let mut result: SM_RESULT = core::mem::zeroed();
        let mut irql: KIRQL = core::mem::zeroed();

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*(*this_).Self_()).__base0.SmAccepts(Ev) == 0 || ((*info).Coalesce != 0 && (*this_).IsQueued(Ev) != 0) {
            (*this_).Trace(SmTraceRejected, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return FALSE;
        }

        (*this_).Trace(SmTracePosted, Ev as USHORT);

        if (*info).Replace != 0 && (*this_).RemoveQueued(Ev) != 0 {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            (*(*this_).Self_()).SmOnDequeue(Ev);
            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
        }

        if (*info).Class == SmEventResume {
            if (*this_).m_Paused == 0 || (*this_).m_Running == 0 {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, Ev as USHORT);
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                SM_BREAK!(b"Resume event posted to a machine that is not paused\0".as_ptr() as *const i8);
                return TRUE;
            }

            /* The paused drainer already left, this thread takes over */
            (*this_).m_Paused = FALSE;
            (*this_).Trace(SmTraceResumed, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).SmReference();
            result = (*this_).Dispatch(Ev);
            if (*this_).Run(irql, Ev as USHORT, result, core::ptr::null()) == 0 {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        if (*this_).m_WaitingForTimer != 0 {
            /* The drainer stopped after entering a state, the entry runs once the timer is done */
            if Ev as USHORT != SmMachine_PortMachine_PortEvent__SmTimerEventId {
                NT_ASSERTMSG!(
                    b"State machine queue overflow\0".as_ptr() as *const i8,
                    (*this_).m_Count < (SM_QUEUE_DEPTH as u8),
                );
                (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
                (*this_).m_Count += 1;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return TRUE;
            }

            (*this_).m_WaitingForTimer = FALSE;
            current = (*this_).SmCurrent();
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            result = match (*current).Entry {
                Some(f) => f(&mut *(*this_).Self_()),
                None => SmMachine_PortMachine_PortEvent::SmHandled(),
            };
            if (*this_).Run(irql, Ev as USHORT, result, current) == 0 {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        NT_ASSERTMSG!(
            b"State machine queue overflow\0".as_ptr() as *const i8,
            (*this_).m_Count < (SM_QUEUE_DEPTH as u8),
        );
        (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
        (*this_).m_Count += 1;

        if (*this_).m_Running != 0 {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return TRUE;
        }

        (*this_).m_Running = TRUE;
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        (*(*this_).Self_()).SmReference();
        if (*this_).Run(irql, Ev as USHORT, SmMachine_PortMachine_PortEvent::SmHandled(), core::ptr::null()) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmContinueOnPassive(&mut self) {
        let this_: *mut Self = self;
        let current: *const SmState_PortMachine_PortEvent;
        let result: SM_RESULT;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*this_).m_WaitingForPassive == 0 || (*this_).m_Running == 0 {
            (*this_).m_UnexpectedCount += 1;
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            SM_BREAK!(b"Passive continuation without a state waiting for it\0".as_ptr() as *const i8);
            return;
        }

        (*this_).m_WaitingForPassive = FALSE;
        current = (*this_).SmCurrent();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        /* The reference taken by the drainer that queued the work item carries over */
        result = if let Some(f) = (*current).Entry {
            f(&mut *(*this_).Self_())
        } else {
            SmMachine_PortMachine_PortEvent::SmHandled()
        };
        if (*this_).Run((PASSIVE_LEVEL as u8), (SM_NO_EVENT as u16), result, current) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_PortMachine_PortEvent {
        let this_: *mut Self = self;
            return (*this_).m_Frames[(*this_).m_Depth as usize];
        }
    pub unsafe fn SmDepth(&mut self) -> ULONG {
        let this_: *mut Self = self;
        ((*this_).m_Depth) as _
    }
    pub unsafe fn SmFrame(&mut self, Index: ULONG) -> *const SmState_PortMachine_PortEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[Index as usize];
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result: SM_RESULT = SM_RESULT {
            Kind: Kind as UCHAR,
            Frame: (SM_FRAME_INNERMOST as u8),
            Event: Ev,
            Target: Target,
        };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_PortMachine_PortEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_PortMachine_PortEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        return SmMachine_PortMachine_PortEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmCall(Start: *const SmState_PortMachine_PortEvent) -> SM_RESULT {
        return SmMachine_PortMachine_PortEvent::SmMakeResult(SmResultCall, (SM_NO_EVENT) as USHORT, (Start).cast());
    }
    pub unsafe fn SmReturn(Ev: PortEvent) -> SM_RESULT {
        return SmMachine_PortMachine_PortEvent::SmMakeResult(SmResultReturn, Ev as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmDiscardQueued(&mut self, Ev: PortEvent) {
        let this_: *mut Self = self;
        let mut removed: BOOLEAN = 0;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
        removed = (*this_).RemoveQueued(Ev);
        if removed != 0 {
            (*this_).Trace(SmTraceDiscarded, Ev as USHORT);
        }
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        if removed != 0 {
            (*(*this_).Self_()).SmOnDequeue(Ev);
        }
    }
    pub unsafe fn SmAccepts(&mut self, Ev: PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Ev);
        return TRUE;
    }
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn Self_(&mut self) -> *mut PortMachine {
        let this_: *mut Self = self;
        return this_ as *mut PortMachine;
    }
    pub unsafe fn HasFlag(Target: *const SmState_PortMachine_PortEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_PortMachine_PortEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_PortMachine_PortEvent, Ev: PortEvent) -> BOOLEAN {
        let mut list: *const PortEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != PortEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_PortMachine_PortEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;
        while (frame > 0) && SmMachine_PortMachine_PortEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0 {
            frame -= 1;
        }
        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut index: ULONG;

        index = 0;
        while index < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[index as usize] == Ev {
                return TRUE;
            }
            index += 1;
        }

        return FALSE;
    }
    pub unsafe fn RemoveQueued(&mut self, Ev: PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut read: ULONG;
        let mut write: ULONG = 0;

        read = 0;
        while read < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[read as usize] != Ev {
                (*this_).m_Queue[write as usize] = (*this_).m_Queue[read as usize];
                write += 1;
            }
            read += 1;
        }

        if write == (*this_).m_Count as ULONG {
            return FALSE;
        }

        (*this_).m_Count = write as UCHAR;
        return TRUE;
    }
    pub unsafe fn Dequeue(&mut self, Ev: *mut PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_PortMachine_PortEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_PortMachine_PortEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS);
        let criticalOnly: BOOLEAN = SmMachine_PortMachine_PortEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY);
        let mut pass: ULONG;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        pass = 0;
        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < ((*this_).m_Count as ULONG) {
                let eventClass: SM_EVENT_CLASS =
                    PortMachine__EventInfo[((*this_).m_Queue[index as usize]) as ULONG as usize].Class;
                let mut eligible: bool;

                if eventClass == SmEventCritical {
                    eligible = TRUE != 0;
                } else if eventClass == SmEventRequest {
                    eligible = (takesRequests != 0) && (((PortMachine__SmCompletionsFirst) == 0) || (pass == 1));
                } else {
                    eligible = criticalOnly == 0;
                }

                if eligible {
                    found = index;
                    break;
                }
                index += 1;
            }

            if ((PortMachine__SmCompletionsFirst) == 0) {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < ((*this_).m_Count as ULONG) {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count = (*this_).m_Count.wrapping_sub(1);
        return TRUE;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_PortMachine_PortEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_PortMachine_PortEvent;
        let mut list: *const PortEvent;

        walk = Entered;
        while !walk.is_null() {
            'outer: {
                if (*walk).Discards.is_null() {
                    break 'outer;
                }

                list = (*walk).Discards;
                while *list != PortEvent_Count {
                    'body: {
                        if (*this_).RemoveQueued(*list) == 0 {
                            break 'body;
                        }

                        (*this_).Trace(SmTraceDiscarded, *list as USHORT);
                        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), *Irql);
                        (*(*this_).Self_()).SmOnDequeue(*list);
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), Irql);
                    }
                    list = list.add(1);
                }
            }
            walk = (*walk).Parent;
        }
    }
    pub unsafe fn Trace(&mut self, Kind: SM_TRACE_KIND, Ev: USHORT) {
        let this_: *mut Self = self;
        let entry: *mut SM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[(*this_).m_TraceIndex as usize]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = ((((*this_).m_TraceIndex as u32) + 1) & SM_TRACE_MASK) as UCHAR;

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled
        {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_ as *mut core::ffi::c_void,
                     (*entry).State,
                     if (Ev as u32) < (PortEvent_Count as u32) { PortMachine__EventInfo[Ev as usize].Name } else { b"?\0".as_ptr() as *const i8 });
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: PortEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_PortMachine_PortEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            while !walk.is_null() {
                'body: {
                    if ((SmMachine_PortMachine_PortEvent::Discards(walk, Ev)) != 0) {
                        return SmMachine_PortMachine_PortEvent::SmHandled();
                    }

                    let handler = match (*walk).Handler {
                        Some(h) => h,
                        None => break 'body,
                    };
                    result = handler(&mut *(*this_).Self_(), Ev);
                    if (result.Kind) as u32 != SmResultUnhandled {
                        result.Frame = frame as UCHAR;
                        return result;
                    }
                }
                walk = (*walk).Parent;
            }

            if frame == 0 {
                break;
            }

            frame -= 1;
        }

        return SmMachine_PortMachine_PortEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_PortMachine_PortEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_PortMachine_PortEvent = core::ptr::null();
        let mut previous: *const SmState_PortMachine_PortEvent = core::ptr::null();
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG = 0;
        let mut canceled: BOOLEAN = 0;
        let mut ev: PortEvent = core::mem::zeroed();
        let mut irql: KIRQL = core::mem::zeroed();

        loop {
            /* Whoever posts the resume event owns the machine now, touch nothing */
            if (Result.Kind) as u32 == SmResultPaused {
                return FALSE;
            }

            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

            if (!Entered.is_null()) && ((Result.Kind) as u32 != SmResultCall) {
                (*this_).Purge(Entered, core::ptr::addr_of_mut!(irql));
            }
            Entered = core::ptr::null();

            if (Result.Kind) as u32 == SmResultReturn {
                NT_ASSERTMSG!("Return from the outermost frame", (*this_).m_Depth > 0);
                (*this_).m_Depth -= 1;
                (*this_).Trace(SmTraceReturned, Result.Event);
                (*this_).Purge((*this_).SmCurrent(), core::ptr::addr_of_mut!(irql));
                traced = Result.Event;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Result = (*this_).Dispatch(Result.Event as PortEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_PortMachine_PortEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", (((*this_).m_Depth as u32 + 1) < SM_MAX_DEPTH));
                    (*this_).m_Depth += 1;
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) {
                        (*this_).m_Depth as ULONG
                    } else {
                        (Result.Frame) as _
                    };
                    while ((*this_).m_Depth as ULONG) > frame {
                        if SmMachine_PortMachine_PortEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER) == 0 {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth -= 1;
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).SmStateChanged();

                    if (SmMachine_PortMachine_PortEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT) != 0) &&
                        (traced != SmMachine_PortMachine_PortEvent__SmTimerEventId)
                    {
                        canceled = (*(*this_).Self_()).__base0.SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if (canceled == 0) && ((*this_).RemoveQueued(SmMachine_PortMachine_PortEvent__SmTimerEventId as PortEvent) == 0) {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if (SmMachine_PortMachine_PortEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
                    (*this_).m_WaitingForPassive = TRUE;
                    (*this_).Trace(SmTraceWaitPassive, traced);
                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).SmQueuePassive();
                    return TRUE;
                }

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Entered = target;
                Result = match (*target).Entry {
                    Some(f) => f(&mut *(*this_).Self_()),
                    None => SmMachine_PortMachine_PortEvent::SmHandled(),
                };
                continue;
            }

            if (Result.Kind) as u32 == SmResultUnhandled {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, traced);
                SM_BREAK!("State machine got an event no state handles");
            }

            if (*this_).Dequeue(core::ptr::addr_of_mut!(ev)) == 0 {
                (*this_).m_Running = FALSE;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return FALSE;
            }

            traced = ev as USHORT;
            (*this_).Trace(SmTraceDispatched, traced);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).SmOnDequeue(ev);
            Result = (*this_).Dispatch(ev);
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmMachine_DeviceMachine_DsmEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_DeviceMachine_DsmEvent) {
        let this_: *mut Self = self;
        NT_ASSERT!((*Initial).Entry.is_none());

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock));
        (*this_).m_Frames[0] = Initial;
        (*this_).m_Depth = 0;
        (*this_).m_Count = 0;
        (*this_).m_Running = FALSE;
        (*this_).m_Paused = FALSE;
        (*this_).m_WaitingForPassive = FALSE;
        (*this_).m_WaitingForTimer = FALSE;
        (*this_).m_TraceIndex = 0;
        (*this_).m_UnexpectedCount = 0;
        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Trace) as *mut _,
            core::mem::size_of::<[SM_TRACE; 32]>(),
        );
        (*this_).Trace(SmTraceEntered, (SM_NO_EVENT) as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = core::ptr::addr_of!(DeviceMachine__EventInfo[(Ev as ULONG) as usize]);
        let mut current: *const SmState_DeviceMachine_DsmEvent = core::ptr::null();
        let mut result: SM_RESULT = core::mem::zeroed();
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (((*(*this_).Self_()).__base0.SmAccepts(Ev)) == 0) || ((*info).Coalesce != 0 && (*this_).IsQueued(Ev) != 0) {
            (*this_).Trace(SmTraceRejected, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return FALSE;
        }

        (*this_).Trace(SmTracePosted, Ev as USHORT);

        if (*info).Replace != 0 && (*this_).RemoveQueued(Ev) != 0 {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            (*(*this_).Self_()).__base0.SmOnDequeue(Ev);
            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
        }

        if (*info).Class == SmEventResume {
            if (*this_).m_Paused == 0 || (*this_).m_Running == 0 {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, Ev as USHORT);
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                SM_BREAK!(b"Resume event posted to a machine that is not paused\0".as_ptr() as *const i8);
                return TRUE;
            }

            /* The paused drainer already left, this thread takes over */
            (*this_).m_Paused = FALSE;
            (*this_).Trace(SmTraceResumed, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).SmReference();
            result = (*this_).Dispatch(Ev);
            if (*this_).Run(irql, Ev as USHORT, result, core::ptr::null_mut()) == 0 {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        if (*this_).m_WaitingForTimer != 0 {
            /* The drainer stopped after entering a state, the entry runs once the timer is done */
            if (Ev as USHORT) != DeviceMachine__SmTimerEventId {
                NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, (*this_).m_Count < (SM_QUEUE_DEPTH as u8));
                (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
                (*this_).m_Count += 1;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return TRUE;
            }

            (*this_).m_WaitingForTimer = FALSE;
            current = (*this_).SmCurrent();
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            result = if let Some(f) = (*current).Entry {
                f(&mut *(*this_).Self_())
            } else {
                SmMachine_DeviceMachine_DsmEvent::SmHandled()
            };
            if (*this_).Run(irql, Ev as USHORT, result, current) == 0 {
                (*(*this_).Self_()).SmDereference();
            }
            return TRUE;
        }

        NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, (*this_).m_Count < (SM_QUEUE_DEPTH as u8));
        (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
        (*this_).m_Count += 1;

        if (*this_).m_Running != 0 {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return TRUE;
        }

        (*this_).m_Running = TRUE;
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        (*(*this_).Self_()).SmReference();
        if (*this_).Run(irql, Ev as USHORT, SmMachine_DeviceMachine_DsmEvent::SmHandled(), core::ptr::null_mut()) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmContinueOnPassive(&mut self) {
        let this_: *mut Self = self;
        let mut current: *const SmState_DeviceMachine_DsmEvent;
        let mut result: SM_RESULT;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*this_).m_WaitingForPassive == 0 || (*this_).m_Running == 0 {
            (*this_).m_UnexpectedCount += 1;
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            SM_BREAK!(b"Passive continuation without a state waiting for it\0".as_ptr() as *const i8);
            return;
        }

        (*this_).m_WaitingForPassive = FALSE;
        current = (*this_).SmCurrent();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        /* The reference taken by the drainer that queued the work item carries over */
        result = if let Some(entry) = (*current).Entry {
            entry(&mut *(*this_).Self_())
        } else {
            SmMachine_DeviceMachine_DsmEvent::SmHandled()
        };
        if (*this_).Run((PASSIVE_LEVEL as u8), (SM_NO_EVENT as u16), result, current) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_DeviceMachine_DsmEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[(*this_).m_Depth as usize];
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result = SM_RESULT {
            Kind: Kind as UCHAR,
            Frame: (SM_FRAME_INNERMOST as u8),
            Event: Ev,
            Target: Target,
        };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_DeviceMachine_DsmEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_DeviceMachine_DsmEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_DeviceMachine_DsmEvent) -> SM_RESULT {
        return SmMachine_DeviceMachine_DsmEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmCall(Start: *const SmState_DeviceMachine_DsmEvent) -> SM_RESULT {
        return SmMachine_DeviceMachine_DsmEvent::SmMakeResult(SmResultCall, (SM_NO_EVENT) as USHORT, (Start).cast());
    }
    pub unsafe fn SmReturn(Ev: DsmEvent) -> SM_RESULT {
        return SmMachine_DeviceMachine_DsmEvent::SmMakeResult(SmResultReturn, Ev as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmDiscardQueued(&mut self, Ev: DsmEvent) {
        let this_: *mut Self = self;
        let mut removed: BOOLEAN;
        let mut irql: KIRQL = core::mem::zeroed();

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), &mut irql);
        removed = (*this_).RemoveQueued(Ev);
        if removed != 0 {
            (*this_).Trace(SmTraceDiscarded, Ev as USHORT);
        }
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        if removed != 0 {
            (*(*this_).Self_()).__base0.SmOnDequeue(Ev);
        }
    }
    pub unsafe fn SmAccepts(&mut self, Ev: DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Ev);
        return TRUE;
    }
    pub unsafe fn SmOnDequeue(&mut self, Ev: DsmEvent) {
        let this_: *mut Self = self;
        let _ = this_;
        UNREFERENCED_PARAMETER!(Ev);
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn Self_(&mut self) -> *mut DeviceMachine {
        let this_: *mut Self = self;
        (this_ as *mut u8).sub(core::mem::offset_of!(DeviceMachine, __base0)) as *mut DeviceMachine
    }
    pub unsafe fn HasFlag(Target: *const SmState_DeviceMachine_DsmEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_DeviceMachine_DsmEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_DeviceMachine_DsmEvent, Ev: DsmEvent) -> BOOLEAN {
        let mut list: *const DsmEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != DsmEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_DeviceMachine_DsmEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        while (frame > 0) && SmMachine_DeviceMachine_DsmEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0 {
            frame -= 1;
        }

        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut index: ULONG;

        index = 0;
        while index < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[index as usize] == Ev {
                return TRUE;
            }
            index += 1;
        }

        return FALSE;
    }
    pub unsafe fn RemoveQueued(&mut self, Ev: DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut read: ULONG;
        let mut write: ULONG = 0;

        read = 0;
        while read < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[read as usize] != Ev {
                (*this_).m_Queue[write as usize] = (*this_).m_Queue[read as usize];
                write += 1;
            }
            read += 1;
        }

        if write == (*this_).m_Count as ULONG {
            return FALSE;
        }

        (*this_).m_Count = write as UCHAR;
        return TRUE;
    }
    pub unsafe fn Dequeue(&mut self, Ev: *mut DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_DeviceMachine_DsmEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_DeviceMachine_DsmEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS);
        let criticalOnly: BOOLEAN = SmMachine_DeviceMachine_DsmEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY);
        let mut pass: ULONG;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        pass = 0;
        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < ((*this_).m_Count as ULONG) {
                let eventClass: SM_EVENT_CLASS =
                    DeviceMachine__EventInfo[((*this_).m_Queue[index as usize]) as ULONG as usize].Class;
                let mut eligible: BOOLEAN;

                if eventClass == SmEventCritical {
                    eligible = TRUE;
                } else if eventClass == SmEventRequest {
                    eligible = (((takesRequests) != 0) && (((DeviceMachine__SmCompletionsFirst) == 0) || (pass == 1))) as u8;
                } else {
                    eligible = (criticalOnly == 0) as BOOLEAN;
                }

                if ((eligible) != 0) {
                    found = index;
                    break;
                }
                index += 1;
            }

            if ((DeviceMachine__SmCompletionsFirst) == 0) {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < ((*this_).m_Count as ULONG) {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count -= 1;
        return TRUE;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_DeviceMachine_DsmEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_DeviceMachine_DsmEvent;
        let mut list: *const DsmEvent;

        walk = Entered;
        while !walk.is_null() {
            'walk_body: {
                if (*walk).Discards.is_null() {
                    break 'walk_body;
                }

                list = (*walk).Discards;
                while *list != DsmEvent_Count {
                    'list_body: {
                        if (*this_).RemoveQueued(*list) == 0 {
                            break 'list_body;
                        }

                        (*this_).Trace(SmTraceDiscarded, (*list) as USHORT);
                        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), *Irql);
                        (*(*this_).Self_()).__base0.SmOnDequeue(*list);
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), Irql);
                    }
                    list = list.add(1);
                }
            }
            walk = (*walk).Parent;
        }
    }
    pub unsafe fn Trace(&mut self, Kind: SM_TRACE_KIND, Ev: USHORT) {
        let this_: *mut Self = self;
        let idx: usize = (*this_).m_TraceIndex as usize;
        let entry: PSM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[idx]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = ((*this_).m_TraceIndex.wrapping_add(1 as UCHAR)) & (SM_TRACE_MASK as UCHAR);

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled
        {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_,
                     (*entry).State,
                     if Ev < (DsmEvent_Count as USHORT) { DeviceMachine__EventInfo[Ev as usize].Name } else { b"?\0".as_ptr() as *const i8 });
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: DsmEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_DeviceMachine_DsmEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            while !walk.is_null() {
                if ((SmMachine_DeviceMachine_DsmEvent::Discards(walk, Ev)) != 0) {
                    return SmMachine_DeviceMachine_DsmEvent::SmHandled();
                }

                if (*walk).Handler.is_none() {
                    walk = (*walk).Parent;
                    continue;
                }

                let handler = (*walk).Handler.unwrap_unchecked();
                result = handler(&mut *(*this_).Self_(), Ev);
                if (result.Kind) as u32 != SmResultUnhandled {
                    result.Frame = frame as UCHAR;
                    return result;
                }

                walk = (*walk).Parent;
            }

            if frame == 0 {
                break;
            }

            frame -= 1;
        }

        return SmMachine_DeviceMachine_DsmEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_DeviceMachine_DsmEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_DeviceMachine_DsmEvent = core::ptr::null();
        let mut previous: *const SmState_DeviceMachine_DsmEvent = core::ptr::null();
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG;
        let mut canceled: BOOLEAN;
        let mut ev: DsmEvent = core::mem::zeroed();
        let mut irql: KIRQL = core::mem::zeroed();

        loop {
            /* Whoever posts the resume event owns the machine now, touch nothing */
            if (Result.Kind) as u32 == SmResultPaused {
                return FALSE;
            }

            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

            if (!Entered.is_null()) && ((Result.Kind) as u32 != SmResultCall) {
                (*this_).Purge(Entered, core::ptr::addr_of_mut!(irql));
            }
            Entered = core::ptr::null();

            if (Result.Kind) as u32 == SmResultReturn {
                NT_ASSERTMSG!("Return from the outermost frame", (*this_).m_Depth > 0);
                (*this_).m_Depth -= 1;
                (*this_).Trace(SmTraceReturned, Result.Event);
                (*this_).Purge((*this_).SmCurrent(), core::ptr::addr_of_mut!(irql));
                traced = Result.Event;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Result = (*this_).Dispatch(Result.Event as DsmEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_DeviceMachine_DsmEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", (*this_).m_Depth + 1 < (SM_MAX_DEPTH as u8));
                    (*this_).m_Depth += 1;
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) { (*this_).m_Depth as ULONG } else { (Result.Frame) as _ };
                    while (*this_).m_Depth as ULONG > frame {
                        if SmMachine_DeviceMachine_DsmEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER) == 0 {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth -= 1;
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmStateChanged();

                    if (SmMachine_DeviceMachine_DsmEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT) != 0) &&
                        (traced != DeviceMachine__SmTimerEventId)
                    {
                        canceled = (*(*this_).Self_()).SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if canceled == 0 && (*this_).RemoveQueued(DeviceMachine__SmTimerEventId as DsmEvent) == 0 {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if (SmMachine_DeviceMachine_DsmEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
                    (*this_).m_WaitingForPassive = TRUE;
                    (*this_).Trace(SmTraceWaitPassive, traced);
                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).SmQueuePassive();
                    return TRUE;
                }

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Entered = target;
                Result = match (*target).Entry {
                    Some(f) => f(&mut *(*this_).Self_()),
                    None => SmMachine_DeviceMachine_DsmEvent::SmHandled(),
                };
                continue;
            }

            if (Result.Kind) as u32 == SmResultUnhandled {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, traced);
                SM_BREAK!("State machine got an event no state handles");
            }

            if (*this_).Dequeue(core::ptr::addr_of_mut!(ev)) == 0 {
                (*this_).m_Running = FALSE;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return FALSE;
            }

            traced = ev as USHORT;
            (*this_).Trace(SmTraceDispatched, traced);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).__base0.SmOnDequeue(ev);
            Result = (*this_).Dispatch(ev);
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmMachine_IdleMachine_IdleEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_IdleMachine_IdleEvent) {
        let this_: *mut Self = self;
        NT_ASSERT!((*Initial).Entry.is_none());

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock));
        (*this_).m_Frames[0 as usize] = Initial;
        (*this_).m_Depth = 0 as UCHAR;
        (*this_).m_Count = 0 as UCHAR;
        (*this_).m_Running = FALSE as BOOLEAN;
        (*this_).m_Paused = FALSE as BOOLEAN;
        (*this_).m_WaitingForPassive = FALSE as BOOLEAN;
        (*this_).m_WaitingForTimer = FALSE as BOOLEAN;
        (*this_).m_TraceIndex = 0 as UCHAR;
        (*this_).m_UnexpectedCount = 0 as ULONG;
        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*this_).m_Trace) as *mut core::ffi::c_void,
            core::mem::size_of::<[SM_TRACE; 32 as usize]>(),
        );
        (*this_).Trace(SmTraceEntered, SM_NO_EVENT as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = core::ptr::addr_of!(IdleMachine__EventInfo[Ev as ULONG as usize]);
        let mut current: *const SmState_IdleMachine_IdleEvent = core::ptr::null();
        let mut result: SM_RESULT = core::mem::zeroed();
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*(*this_).Self_()).__base0.SmAccepts(Ev) == 0 || ((*info).Coalesce != 0 && (*this_).IsQueued(Ev) != 0)
        {
            (*this_).Trace(SmTraceRejected, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return FALSE;
        }

        (*this_).Trace(SmTracePosted, Ev as USHORT);

        if (*info).Replace != 0 && (*this_).RemoveQueued(Ev) != 0
        {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            (*(*this_).Self_()).__base0.SmOnDequeue(Ev);
            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
        }

        if (*info).Class == SmEventResume
        {
            if (*this_).m_Paused == 0 || (*this_).m_Running == 0
            {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, Ev as USHORT);
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                SM_BREAK!(b"Resume event posted to a machine that is not paused\0".as_ptr() as *const i8);
                return TRUE;
            }

            /* The paused drainer already left, this thread takes over */
            (*this_).m_Paused = FALSE;
            (*this_).Trace(SmTraceResumed, Ev as USHORT);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).__base0.SmReference();
            result = (*this_).Dispatch(Ev);
            if (*this_).Run(irql, Ev as USHORT, result, core::ptr::null()) == 0
            {
                (*(*this_).Self_()).__base0.SmDereference();
            }
            return TRUE;
        }

        if (*this_).m_WaitingForTimer != 0
        {
            /* The drainer stopped after entering a state, the entry runs once the timer is done */
            if Ev as USHORT != SmMachine_IdleMachine_IdleEvent__SmTimerEventId
            {
                NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, ((*this_).m_Count as usize) < SM_QUEUE_DEPTH as usize);
                (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
                (*this_).m_Count += 1;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return TRUE;
            }

            (*this_).m_WaitingForTimer = FALSE;
            current = (*this_).SmCurrent();
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            let entry = (*current).Entry;
            result = if let Some(f) = entry {
                f(&mut *(*this_).Self_())
            } else {
                SmMachine_IdleMachine_IdleEvent::SmHandled()
            };
            if (*this_).Run(irql, Ev as USHORT, result, current) == 0
            {
                (*(*this_).Self_()).__base0.SmDereference();
            }
            return TRUE;
        }

        NT_ASSERTMSG!(b"State machine queue overflow\0".as_ptr() as *const i8, ((*this_).m_Count as usize) < SM_QUEUE_DEPTH as usize);
        (*this_).m_Queue[(*this_).m_Count as usize] = Ev;
        (*this_).m_Count += 1;

        if (*this_).m_Running != 0
        {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            return TRUE;
        }

        (*this_).m_Running = TRUE;
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        (*(*this_).Self_()).__base0.SmReference();
        if (*this_).Run(irql, Ev as USHORT, SmMachine_IdleMachine_IdleEvent::SmHandled(), core::ptr::null()) == 0
        {
            (*(*this_).Self_()).__base0.SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_IdleMachine_IdleEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[(*this_).m_Depth as usize];
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result = SM_RESULT { Kind: Kind as UCHAR, Frame: (SM_FRAME_INNERMOST as u8), Event: Ev, Target: Target };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_IdleMachine_IdleEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_IdleMachine_IdleEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_IdleMachine_IdleEvent) -> SM_RESULT {
        return SmMachine_IdleMachine_IdleEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmAccepts(&mut self, Ev: IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Ev);
        return TRUE;
    }
    pub unsafe fn SmReference(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmDereference(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        let _ = this_;
        SM_BREAK!(b"State needs passive level but the machine has no work item\0".as_ptr() as *const i8);
    }
    pub unsafe fn SmOnDequeue(&mut self, Ev: IdleEvent) {
        let this_: *mut Self = self;
        let _ = this_;
        let _ = Ev;
        UNREFERENCED_PARAMETER!(Ev);
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn Self_(&mut self) -> *mut IdleMachine {
        let this_: *mut Self = self;
        return this_ as *mut IdleMachine;
    }
    pub unsafe fn HasFlag(Target: *const SmState_IdleMachine_IdleEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_IdleMachine_IdleEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_IdleMachine_IdleEvent, Ev: IdleEvent) -> BOOLEAN {
        let mut list: *const IdleEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != IdleEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_IdleMachine_IdleEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        while (frame > 0) && (SmMachine_IdleMachine_IdleEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0) {
            frame -= 1;
        }

        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut index: ULONG;

        index = 0;
        while index < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[index as usize] == Ev {
                return TRUE;
            }
            index += 1;
        }

        return FALSE;
    }
    pub unsafe fn RemoveQueued(&mut self, Ev: IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut read: ULONG;
        let mut write: ULONG = 0;

        read = 0;
        while read < (*this_).m_Count as ULONG {
            if (*this_).m_Queue[read as usize] != Ev {
                (*this_).m_Queue[write as usize] = (*this_).m_Queue[read as usize];
                write += 1;
            }
            read += 1;
        }

        if write == (*this_).m_Count as ULONG {
            return FALSE;
        }

        (*this_).m_Count = write as UCHAR;
        return TRUE;
    }
    pub unsafe fn Dequeue(&mut self, Ev: *mut IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_IdleMachine_IdleEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_IdleMachine_IdleEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS) as BOOLEAN;
        let criticalOnly: BOOLEAN = SmMachine_IdleMachine_IdleEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY) as BOOLEAN;
        let mut pass: ULONG;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        pass = 0;
        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < ((*this_).m_Count as ULONG) {
                let eventClass: SM_EVENT_CLASS =
                    IdleMachine__EventInfo[((*this_).m_Queue[index as usize] as ULONG) as usize].Class;
                let mut eligible: BOOLEAN;

                if eventClass == SmEventCritical {
                    eligible = TRUE as BOOLEAN;
                } else if eventClass == SmEventRequest {
                    eligible = ((takesRequests != 0)
                        && ((SmMachine_IdleMachine_IdleEvent__SmCompletionsFirst == 0)
                            || (pass == 1))) as BOOLEAN;
                } else {
                    eligible = (criticalOnly == 0) as BOOLEAN;
                }

                if eligible != 0 {
                    found = index;
                    break;
                }
                index += 1;
            }

            if SmMachine_IdleMachine_IdleEvent__SmCompletionsFirst == 0 {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE as BOOLEAN;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < ((*this_).m_Count as ULONG) {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count = (*this_).m_Count.wrapping_sub(1);
        return TRUE as BOOLEAN;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_IdleMachine_IdleEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_IdleMachine_IdleEvent;
        let mut list: *const IdleEvent;

        walk = Entered;
        while !walk.is_null() {
            'outer: {
                if (*walk).Discards.is_null() {
                    break 'outer;
                }

                list = (*walk).Discards;
                while *list != IdleEvent_Count {
                    'inner: {
                        if (*this_).RemoveQueued(*list) == 0 {
                            break 'inner;
                        }

                        (*this_).Trace(SmTraceDiscarded, *list as USHORT);
                        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), *Irql);
                        (*(*this_).Self_()).__base0.SmOnDequeue(*list);
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), Irql);
                    }
                    list = list.add(1);
                }
            }
            walk = (*walk).Parent;
        }
    }
    pub unsafe fn Trace(&mut self, Kind: SM_TRACE_KIND, Ev: USHORT) {
        let this_: *mut Self = self;
        let entry: *mut SM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[(*this_).m_TraceIndex as usize]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = ((((*this_).m_TraceIndex as u32) + (1 as u32)) & (SM_TRACE_MASK as u32)) as UCHAR;

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled
        {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_,
                     (*entry).State,
                     if Ev < (IdleEvent_Count as USHORT) { IdleMachine__EventInfo[Ev as usize].Name } else { b"?\0".as_ptr() as *const i8 });
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: IdleEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_IdleMachine_IdleEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            while !walk.is_null() {
                'body: {
                    if SmMachine_IdleMachine_IdleEvent::Discards(walk, Ev) != 0 {
                        return SmMachine_IdleMachine_IdleEvent::SmHandled();
                    }

                    let Some(h) = (*walk).Handler else {
                        break 'body;
                    };

                    result = h(&mut *(*this_).Self_(), Ev);
                    if (result.Kind) as u32 != SmResultUnhandled {
                        result.Frame = frame as UCHAR;
                        return result;
                    }
                }
                walk = (*walk).Parent;
            }

            if frame == 0 {
                break;
            }

            frame -= 1;
        }

        return SmMachine_IdleMachine_IdleEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_IdleMachine_IdleEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_IdleMachine_IdleEvent;
        let mut previous: *const SmState_IdleMachine_IdleEvent;
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG;
        let mut canceled: BOOLEAN;
        let mut ev: IdleEvent = core::mem::zeroed();
        let mut irql: KIRQL = 0;

        loop {
            /* Whoever posts the resume event owns the machine now, touch nothing */
            if (Result.Kind) as u32 == SmResultPaused {
                return FALSE;
            }

            KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

            if (!Entered.is_null()) && ((Result.Kind) as u32 != SmResultCall) {
                (*this_).Purge(Entered, core::ptr::addr_of_mut!(irql));
            }
            Entered = core::ptr::null();

            if (Result.Kind) as u32 == SmResultReturn {
                NT_ASSERTMSG!("Return from the outermost frame", ((*this_).m_Depth as ULONG) > 0);
                (*this_).m_Depth -= 1;
                (*this_).Trace(SmTraceReturned, Result.Event);
                (*this_).Purge((*this_).SmCurrent(), core::ptr::addr_of_mut!(irql));
                traced = Result.Event;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Result = (*this_).Dispatch(Result.Event as IdleEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_IdleMachine_IdleEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", (((*this_).m_Depth as ULONG) + 1) < SM_MAX_DEPTH);
                    (*this_).m_Depth += 1;
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) {
                        (*this_).m_Depth as ULONG
                    } else {
                        (Result.Frame) as _
                    };
                    while ((*this_).m_Depth as ULONG) > frame {
                        if ((SmMachine_IdleMachine_IdleEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER)) == 0) {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth -= 1;
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmStateChanged();

                    if ((SmMachine_IdleMachine_IdleEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT)) != 0)
                        && (traced != SmMachine_IdleMachine_IdleEvent__SmTimerEventId)
                    {
                        canceled = (*(*this_).Self_()).__base0.SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if ((canceled) == 0) && (((*this_).RemoveQueued(SmMachine_IdleMachine_IdleEvent__SmTimerEventId as IdleEvent)) == 0) {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if ((SmMachine_IdleMachine_IdleEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE)) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
                    (*this_).m_WaitingForPassive = TRUE;
                    (*this_).Trace(SmTraceWaitPassive, traced);
                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmQueuePassive();
                    return TRUE;
                }

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Entered = target;
                Result = match (*target).Entry {
                    Some(f) => f(&mut *(*this_).Self_()),
                    None => SmMachine_IdleMachine_IdleEvent::SmHandled(),
                };
                continue;
            }

            if (Result.Kind) as u32 == SmResultUnhandled {
                (*this_).m_UnexpectedCount += 1;
                (*this_).Trace(SmTraceUnhandled, traced);
                SM_BREAK!("State machine got an event no state handles");
            }

            if (((*this_).Dequeue(core::ptr::addr_of_mut!(ev))) == 0) {
                (*this_).m_Running = FALSE;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                return FALSE;
            }

            traced = ev as USHORT;
            (*this_).Trace(SmTraceDispatched, traced);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

            (*(*this_).Self_()).__base0.SmOnDequeue(ev);
            Result = (*this_).Dispatch(ev);
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmState_IdleMachine_IdleEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
