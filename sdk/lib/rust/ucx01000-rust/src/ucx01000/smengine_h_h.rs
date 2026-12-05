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

impl SmState_ControllerResetMachine_CrEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmState_EndpointMachine_EpEvent {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl SmMachine_ControllerResetMachine_CrEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_ControllerResetMachine_CrEvent) {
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
            core::mem::size_of::<[SM_TRACE; 32]>(),
        );
        (*this_).Trace(SmTraceEntered, (SM_NO_EVENT) as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: CrEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = core::ptr::addr_of!(ControllerResetMachine__EventInfo[(Ev as ULONG) as usize]);
        let mut current: *const SmState_ControllerResetMachine_CrEvent = core::ptr::null();
        let mut result: SM_RESULT;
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
            if (Ev as USHORT) != SmMachine_ControllerResetMachine_CrEvent__SmTimerEventId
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
                SmMachine_ControllerResetMachine_CrEvent::SmHandled()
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
        if (*this_).Run(irql, Ev as USHORT, SmMachine_ControllerResetMachine_CrEvent::SmHandled(), core::ptr::null()) == 0
        {
            (*(*this_).Self_()).SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmContinueOnPassive(&mut self) {
        let this_: *mut Self = self;
        let mut current: *const SmState_ControllerResetMachine_CrEvent;
        let mut result: SM_RESULT = core::mem::zeroed();
        let mut irql: KIRQL = core::mem::zeroed();

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*this_).m_WaitingForPassive == 0 || (*this_).m_Running == 0 {
            (*this_).m_UnexpectedCount += 1;
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
            SM_BREAK!("Passive continuation without a state waiting for it");
            return;
        }

        (*this_).m_WaitingForPassive = FALSE;
        current = (*this_).SmCurrent();
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);

        /* The reference taken by the drainer that queued the work item carries over */
        result = if let Some(entry) = (*current).Entry {
            entry(&mut *(*this_).Self_())
        } else {
            SmMachine_ControllerResetMachine_CrEvent::SmHandled()
        };
        if (*this_).Run((PASSIVE_LEVEL as u8), (SM_NO_EVENT as u16), result, current) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_ControllerResetMachine_CrEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[(*this_).m_Depth as usize];
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result: SM_RESULT = SM_RESULT { Kind: Kind as UCHAR, Frame: SM_FRAME_INNERMOST as UCHAR, Event: Ev, Target: Target };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_ControllerResetMachine_CrEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_ControllerResetMachine_CrEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_ControllerResetMachine_CrEvent) -> SM_RESULT {
        return SmMachine_ControllerResetMachine_CrEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmAccepts(&mut self, Ev: CrEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Ev);
        return TRUE;
    }
    pub unsafe fn SmOnDequeue(&mut self, Ev: CrEvent) {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(Ev);
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn Self_(&mut self) -> *mut ControllerResetMachine {
        let this_: *mut Self = self;
        return (this_ as *mut u8).sub(core::mem::offset_of!(ControllerResetMachine, __base0)) as *mut ControllerResetMachine;
    }
    pub unsafe fn HasFlag(Target: *const SmState_ControllerResetMachine_CrEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_ControllerResetMachine_CrEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_ControllerResetMachine_CrEvent, Ev: CrEvent) -> BOOLEAN {
        let mut list: *const CrEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != CrEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_ControllerResetMachine_CrEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        while (frame > 0) && (SmMachine_ControllerResetMachine_CrEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0) {
            frame -= 1;
        }

        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: CrEvent) -> BOOLEAN {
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
    pub unsafe fn RemoveQueued(&mut self, Ev: CrEvent) -> BOOLEAN {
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
    pub unsafe fn Dequeue(&mut self, Ev: *mut CrEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_ControllerResetMachine_CrEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_ControllerResetMachine_CrEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS);
        let criticalOnly: BOOLEAN = SmMachine_ControllerResetMachine_CrEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY);
        let mut pass: ULONG = 0;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < (*this_).m_Count as ULONG {
                let eventClass: SM_EVENT_CLASS =
                    ControllerResetMachine__EventInfo[(*this_).m_Queue[index as usize] as ULONG as usize].Class;
                let mut eligible: BOOLEAN;

                if eventClass == SmEventCritical {
                    eligible = TRUE;
                } else if eventClass == SmEventRequest {
                    eligible = ((takesRequests != 0) && (((SmMachine_ControllerResetMachine_CrEvent__SmCompletionsFirst) == 0) || (pass == 1))) as BOOLEAN;
                } else {
                    eligible = (criticalOnly == 0) as BOOLEAN;
                }

                if eligible != 0 {
                    found = index;
                    break;
                }
                index += 1;
            }

            if ((SmMachine_ControllerResetMachine_CrEvent__SmCompletionsFirst) == 0) {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < (*this_).m_Count as ULONG {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count -= 1;
        return TRUE;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_ControllerResetMachine_CrEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_ControllerResetMachine_CrEvent;
        let mut list: *const CrEvent;

        walk = Entered;
        while !walk.is_null() {
            'walk_body: {
                if (*walk).Discards.is_null() {
                    break 'walk_body;
                }

                list = (*walk).Discards;
                while *list != CrEvent_Count {
                    'list_body: {
                        if (((*this_).RemoveQueued(*list)) == 0) {
                            break 'list_body;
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
        let entry: PSM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[(*this_).m_TraceIndex as usize]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = ((((*this_).m_TraceIndex as i32) + 1) & (SM_TRACE_MASK as i32)) as UCHAR;

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_,
                     (*entry).State,
                     (if Ev < (CrEvent_Count as USHORT) { ControllerResetMachine__EventInfo[Ev as usize].Name as *const i8 } else { b"?\0".as_ptr() as *const i8 }));
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: CrEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_ControllerResetMachine_CrEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            while !walk.is_null() {
                'body: {
                    if SmMachine_ControllerResetMachine_CrEvent::Discards(walk, Ev) != 0 {
                        return SmMachine_ControllerResetMachine_CrEvent::SmHandled();
                    }

                    if (*walk).Handler.is_none() {
                        break 'body;
                    }

                    let h = (*walk).Handler.unwrap();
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

        return SmMachine_ControllerResetMachine_CrEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_ControllerResetMachine_CrEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_ControllerResetMachine_CrEvent = core::ptr::null();
        let mut previous: *const SmState_ControllerResetMachine_CrEvent = core::ptr::null();
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG = 0;
        let mut canceled: BOOLEAN = 0;
        let mut ev: CrEvent = core::mem::zeroed();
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
                Result = (*this_).Dispatch(Result.Event as CrEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_ControllerResetMachine_CrEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", ((*this_).m_Depth as ULONG) + 1 < SM_MAX_DEPTH);
                    (*this_).m_Depth = (*this_).m_Depth.wrapping_add(1);
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) {
                        (*this_).m_Depth as ULONG
                    } else {
                        (Result.Frame) as _
                    };
                    while ((*this_).m_Depth as ULONG) > frame {
                        if SmMachine_ControllerResetMachine_CrEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER) == 0 {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth = (*this_).m_Depth.wrapping_sub(1);
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmStateChanged();

                    if (SmMachine_ControllerResetMachine_CrEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT) != 0) &&
                        (traced != SmMachine_ControllerResetMachine_CrEvent__SmTimerEventId)
                    {
                        canceled = (*(*this_).Self_()).__base0.SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if canceled == 0 && (*this_).RemoveQueued(SmMachine_ControllerResetMachine_CrEvent__SmTimerEventId as CrEvent) == 0 {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if (SmMachine_ControllerResetMachine_CrEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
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
                    None => SmMachine_ControllerResetMachine_CrEvent::SmHandled(),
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

impl SmMachine_EndpointMachine_EpEvent {
    pub unsafe fn SmInitialize(&mut self, Initial: *const SmState_EndpointMachine_EpEvent) {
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
        RtlZeroMemory!(core::ptr::addr_of_mut!((*this_).m_Trace) as *mut core::ffi::c_void, core::mem::size_of::<[SM_TRACE; 32 as usize]>());
        (*this_).Trace(SmTraceEntered, (SM_NO_EVENT) as USHORT);
    }
    pub unsafe fn SmPost(&mut self, Ev: EpEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let info: *const SM_EVENT_INFO = &EndpointMachine__EventInfo[Ev as ULONG as usize] as *const _;
        let current: *const SmState_EndpointMachine_EpEvent;
        let result: SM_RESULT;
        let mut irql: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

        if (*(*this_).Self_()).SmAccepts(Ev) == 0 || ((*info).Coalesce != 0 && (*this_).IsQueued(Ev) != 0) {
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
            if (Ev as USHORT) != SmMachine_EndpointMachine_EpEvent__SmTimerEventId {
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
                SmMachine_EndpointMachine_EpEvent::SmHandled()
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
        if (*this_).Run(irql, Ev as USHORT, SmMachine_EndpointMachine_EpEvent::SmHandled(), core::ptr::null_mut()) == 0 {
            (*(*this_).Self_()).SmDereference();
        }
        return TRUE;
    }
    pub unsafe fn SmCurrent(&mut self) -> *const SmState_EndpointMachine_EpEvent {
        let this_: *mut Self = self;
        return (*this_).m_Frames[(*this_).m_Depth as usize];
    }
    pub unsafe fn SmMakeResult(Kind: SM_RESULT_KIND, Ev: USHORT, Target: *const core::ffi::c_void) -> SM_RESULT {
        let result: SM_RESULT = SM_RESULT { Kind: Kind as UCHAR, Frame: SM_FRAME_INNERMOST as UCHAR, Event: Ev, Target: Target };
        return result;
    }
    pub unsafe fn SmHandled() -> SM_RESULT {
        return SmMachine_EndpointMachine_EpEvent::SmMakeResult(SmResultHandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmUnhandled() -> SM_RESULT {
        return SmMachine_EndpointMachine_EpEvent::SmMakeResult(SmResultUnhandled, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmTransition(Target: *const SmState_EndpointMachine_EpEvent) -> SM_RESULT {
        return SmMachine_EndpointMachine_EpEvent::SmMakeResult(SmResultTransition, (SM_NO_EVENT) as USHORT, (Target).cast());
    }
    pub unsafe fn SmPaused() -> SM_RESULT {
        return SmMachine_EndpointMachine_EpEvent::SmMakeResult(SmResultPaused, (SM_NO_EVENT) as USHORT, core::ptr::null_mut());
    }
    pub unsafe fn SmBeginPause(&mut self) {
        let this_: *mut Self = self;
        let mut irql: KIRQL = core::mem::zeroed();

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), &mut irql);
        (*this_).m_Paused = TRUE;
        (*this_).Trace(SmTracePaused, (SM_NO_EVENT) as USHORT);
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
    }
    pub unsafe fn SmQueuePassive(&mut self) {
        let this_: *mut Self = self;
        SM_BREAK!(b"State needs passive level but the machine has no work item\0".as_ptr() as *const i8);
    }
    pub unsafe fn SmOnDequeue(&mut self, Ev: EpEvent) {
        let this_: *mut Self = self;
        let _ = this_;
        UNREFERENCED_PARAMETER!(Ev);
    }
    pub unsafe fn SmStateChanged(&mut self) {
        let this_: *mut Self = self;}
    pub unsafe fn SmCancelTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn Self_(&mut self) -> *mut EndpointMachine {
        let this_: *mut Self = self;
        return this_ as *mut EndpointMachine;
    }
    pub unsafe fn HasFlag(Target: *const SmState_EndpointMachine_EpEvent, Flag: ULONG) -> BOOLEAN {
        let mut walk: *const SmState_EndpointMachine_EpEvent;

        walk = Target;
        while !walk.is_null() {
            if ((*walk).Flags & Flag) != 0 {
                return TRUE;
            }
            walk = (*walk).Parent;
        }

        return FALSE;
    }
    pub unsafe fn Discards(Target: *const SmState_EndpointMachine_EpEvent, Ev: EpEvent) -> BOOLEAN {
        let mut list: *const EpEvent;

        if (*Target).Discards.is_null() {
            return FALSE;
        }

        list = (*Target).Discards;
        while *list != EpEvent_Count {
            if *list == Ev {
                return TRUE;
            }
            list = list.add(1);
        }

        return FALSE;
    }
    pub unsafe fn EffectiveState(&mut self) -> *const SmState_EndpointMachine_EpEvent {
        let this_: *mut Self = self;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        while (frame > 0) && (SmMachine_EndpointMachine_EpEvent::HasFlag((*this_).m_Frames[frame as usize], SM_STATE_YIELDS_TO_CALLER) != 0) {
            frame -= 1;
        }

        return (*this_).m_Frames[frame as usize];
    }
    pub unsafe fn IsQueued(&mut self, Ev: EpEvent) -> BOOLEAN {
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
    pub unsafe fn RemoveQueued(&mut self, Ev: EpEvent) -> BOOLEAN {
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
    pub unsafe fn Dequeue(&mut self, Ev: *mut EpEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let effective: *const SmState_EndpointMachine_EpEvent = (*this_).EffectiveState();
        let takesRequests: BOOLEAN = SmMachine_EndpointMachine_EpEvent::HasFlag(effective, SM_STATE_TAKES_REQUESTS);
        let criticalOnly: BOOLEAN = SmMachine_EndpointMachine_EpEvent::HasFlag(effective, SM_STATE_CRITICAL_ONLY);
        let mut pass: ULONG;
        let mut index: ULONG;
        let mut found: ULONG = SM_QUEUE_DEPTH;

        pass = 0;
        while (pass < 2) && (found == SM_QUEUE_DEPTH) {
            index = 0;
            while index < (*this_).m_Count as ULONG {
                let eventClass: SM_EVENT_CLASS =
                    EndpointMachine__EventInfo[((*this_).m_Queue[index as usize]) as ULONG as usize].Class;
                let mut eligible: BOOLEAN;

                if eventClass == SmEventCritical {
                    eligible = TRUE;
                } else if eventClass == SmEventRequest {
                    eligible = ((takesRequests != 0)
                        && (((SmMachine_EndpointMachine_EpEvent__SmCompletionsFirst) == 0) || (pass == 1))) as BOOLEAN;
                } else {
                    eligible = (criticalOnly == 0) as BOOLEAN;
                }

                if eligible != 0 {
                    found = index;
                    break;
                }
                index += 1;
            }

            if ((SmMachine_EndpointMachine_EpEvent__SmCompletionsFirst) == 0) {
                break;
            }
            pass += 1;
        }

        if found == SM_QUEUE_DEPTH {
            return FALSE;
        }

        *Ev = (*this_).m_Queue[found as usize];
        index = found + 1;
        while index < (*this_).m_Count as ULONG {
            (*this_).m_Queue[(index - 1) as usize] = (*this_).m_Queue[index as usize];
            index += 1;
        }
        (*this_).m_Count -= 1;
        return TRUE;
    }
    pub unsafe fn Purge(&mut self, Entered: *const SmState_EndpointMachine_EpEvent, Irql: *mut KIRQL) {
        let this_: *mut Self = self;
        let mut walk: *const SmState_EndpointMachine_EpEvent;
        let mut list: *const EpEvent;

        walk = Entered;
        while !walk.is_null() {
            'outer: {
                if (*walk).Discards.is_null() {
                    break 'outer;
                }

                list = (*walk).Discards;
                while *list != EpEvent_Count {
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
        let TraceIdx: usize = (*this_).m_TraceIndex as usize;
        let entry: PSM_TRACE = core::ptr::addr_of_mut!((*this_).m_Trace[TraceIdx]);

        (*entry).State = (*(*this_).SmCurrent()).Name;
        (*entry).Event = Ev;
        (*entry).Kind = Kind as UCHAR;
        (*entry).Depth = (*this_).m_Depth;
        (*this_).m_TraceIndex = (((*this_).m_TraceIndex as i32 + 1) & (SM_TRACE_MASK as i32)) as UCHAR;

        /* Define SM_DEBUG_TRANSITIONS to log every state a machine enters */

        if Kind == SmTraceUnhandled
        {
            DbgPrint(b"SM %p state %s did not handle %s\n\0".as_ptr() as *const i8,
                     this_,
                     (*entry).State,
                     if (Ev as i32) < (EpEvent_Count as i32) { EndpointMachine__EventInfo[Ev as usize].Name } else { b"?\0".as_ptr() as *const i8 });
        }
    }
    pub unsafe fn Dispatch(&mut self, Ev: EpEvent) -> SM_RESULT {
        let this_: *mut Self = self;
        let mut walk: *const SmState_EndpointMachine_EpEvent;
        let mut result: SM_RESULT;
        let mut frame: ULONG = (*this_).m_Depth as ULONG;

        /* Only the draining thread changes the frames, so no lock is needed here */
        loop {
            walk = (*this_).m_Frames[frame as usize];
            loop {
                if walk.is_null() {
                    break;
                }
                'body: {
                    if ((SmMachine_EndpointMachine_EpEvent::Discards(walk, Ev)) != 0) {
                        return SmMachine_EndpointMachine_EpEvent::SmHandled();
                    }

                    let Handler = (*walk).Handler;
                    if Handler.is_none() {
                        break 'body;
                    }

                    // SmResultUnhandled: enum constant of SM_RESULT.Kind, supplied by the caller
                    result = (Handler.unwrap_unchecked())(&mut *(*this_).Self_(), Ev);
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

        return SmMachine_EndpointMachine_EpEvent::SmUnhandled();
    }
    pub unsafe fn Run(&mut self, CallerIrql: KIRQL, LastEvent: USHORT, mut Result: SM_RESULT, mut Entered: *const SmState_EndpointMachine_EpEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut target: *const SmState_EndpointMachine_EpEvent = core::ptr::null();
        let mut previous: *const SmState_EndpointMachine_EpEvent = core::ptr::null();
        let mut traced: USHORT = LastEvent;
        let mut frame: ULONG = 0;
        let mut canceled: BOOLEAN = 0;
        let mut ev: EpEvent = core::mem::zeroed();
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
                (*this_).m_Depth -= 1;
                (*this_).Trace(SmTraceReturned, Result.Event);
                (*this_).Purge((*this_).SmCurrent(), core::ptr::addr_of_mut!(irql));
                traced = Result.Event;
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Result = (*this_).Dispatch(Result.Event as EpEvent);
                continue;
            }

            if ((Result.Kind) as u32 == SmResultTransition) || ((Result.Kind) as u32 == SmResultCall) {
                target = Result.Target as *const SmState_EndpointMachine_EpEvent;

                if (Result.Kind) as u32 == SmResultCall {
                    NT_ASSERTMSG!("State machine frames exhausted", (((*this_).m_Depth as ULONG) + 1) < SM_MAX_DEPTH);
                    (*this_).m_Depth += 1;
                    (*this_).m_Frames[(*this_).m_Depth as usize] = target;
                    (*this_).Trace(SmTraceCalled, traced);
                } else {
                    frame = if Result.Frame == (SM_FRAME_INNERMOST as u8) { (*this_).m_Depth as ULONG } else { (Result.Frame) as _ };
                    while ((*this_).m_Depth as ULONG) > frame {
                        if SmMachine_EndpointMachine_EpEvent::HasFlag((*this_).m_Frames[(*this_).m_Depth as usize], SM_STATE_YIELDS_TO_CALLER) == 0 {
                            SM_BREAK!("Caller left a frame that does not yield to it");
                        }
                        (*this_).m_Depth -= 1;
                    }

                    previous = (*this_).m_Frames[frame as usize];
                    (*this_).m_Frames[frame as usize] = target;
                    (*this_).Trace(SmTraceEntered, traced);

                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmStateChanged();

                    if (SmMachine_EndpointMachine_EpEvent::HasFlag(previous, SM_STATE_STOP_TIMER_ON_EXIT) != 0) &&
                        (traced != SmMachine_EndpointMachine_EpEvent__SmTimerEventId)
                    {
                        canceled = (*(*this_).Self_()).__base0.SmCancelTimer();
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));

                        if (canceled == 0) && ((*this_).RemoveQueued(SmMachine_EndpointMachine_EpEvent__SmTimerEventId as EpEvent) == 0) {
                            (*this_).m_WaitingForTimer = TRUE;
                            (*this_).Trace(SmTraceWaitTimer, traced);
                            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                            return TRUE;
                        }
                    } else {
                        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(irql));
                    }
                }

                if (SmMachine_EndpointMachine_EpEvent::HasFlag(target, SM_STATE_NEEDS_PASSIVE) != 0) && (CallerIrql > (PASSIVE_LEVEL as KIRQL)) {
                    (*this_).m_WaitingForPassive = TRUE;
                    (*this_).Trace(SmTraceWaitPassive, traced);
                    KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                    (*(*this_).Self_()).__base0.SmQueuePassive();
                    return TRUE;
                }

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), irql);
                Entered = target;
                Result = match (*target).Entry {
                    Some(entry) => entry(&mut *(*this_).Self_()),
                    None => SmMachine_EndpointMachine_EpEvent::SmHandled(),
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
