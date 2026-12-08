use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, IoConnectInterrupt, IoDisconnectInterrupt, KeSynchronizeExecution, PCM_PARTIAL_RESOURCE_DESCRIPTOR, PKINTERRUPT, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct SYNC_ENTRY {
    pub ListEntry: LIST_ENTRY,
    pub SyncRoutine: PINTERRUPTSYNCROUTINE,
    pub DynamicContext: PVOID,
}

pub type PSYNC_ENTRY = *mut SYNC_ENTRY;








#[no_mangle]
pub unsafe extern "system" fn CInterruptSynchronizedRoutine(ServiceContext: PVOID) -> BOOLEAN {
    let This: *mut CInterruptSync = ServiceContext as *mut CInterruptSync;
    (*This).m_Status = (((*This).m_SyncRoutine).unwrap_unchecked())(
        (core::ptr::addr_of_mut!((*This).__base0.__base0) as PVOID).cast(),
        (*This).m_DynamicContext,
    );

    DPRINT!(
        "CInterruptSynchronizedRoutine this %p SyncRoutine %p Context %p Status %x\n",
        This,
        (*This).m_SyncRoutine,
        (*This).m_DynamicContext,
        (*This).m_Status
    );
    return TRUE;
}
#[no_mangle]
pub unsafe extern "system" fn IInterruptServiceRoutine(Interrupt: PKINTERRUPT, ServiceContext: PVOID) -> BOOLEAN {
    let mut CurEntry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Entry: PSYNC_ENTRY = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;
    let mut Success: BOOL = 0;
    let mut Ret: BOOL = 0;

    let This: *mut CInterruptSync = ServiceContext as *mut CInterruptSync;

    DPRINT!("IInterruptServiceRoutine Mode %u\n", (*This).m_Mode);

    Ret = (FALSE) as BOOL;
    if (*This).m_Mode == InterruptSyncModeNormal {
        CurEntry = (*This).m_ServiceRoutines.Flink;
        while CurEntry != core::ptr::addr_of_mut!((*This).m_ServiceRoutines) {
            Entry = ((CurEntry as *mut u8).sub(core::mem::offset_of!(SYNC_ENTRY, ListEntry)))
                as *mut SYNC_ENTRY;
            Status = (((*Entry).SyncRoutine).unwrap_unchecked())(
                core::ptr::addr_of_mut!((*This).__base0.__base0) as _,
                (*Entry).DynamicContext,
            );
            if Status == STATUS_SUCCESS {
                /* Mark as handled and break on the first success */
                Ret = (TRUE) as BOOL;
                break;
            }
            CurEntry = (*CurEntry).Flink;
        }
        return Ret as BOOLEAN;
    } else if (*This).m_Mode == InterruptSyncModeAll {
        CurEntry = (*This).m_ServiceRoutines.Flink;
        while CurEntry != core::ptr::addr_of_mut!((*This).m_ServiceRoutines) {
            Entry = ((CurEntry as *mut u8).sub(core::mem::offset_of!(SYNC_ENTRY, ListEntry)))
                as *mut SYNC_ENTRY;
            Status = (((*Entry).SyncRoutine).unwrap_unchecked())(
                core::ptr::addr_of_mut!((*This).__base0.__base0) as _,
                (*Entry).DynamicContext,
            );
            if Status == STATUS_SUCCESS {
                /* Mark as handled but don't break */
                Ret = (TRUE) as BOOL;
            }
            CurEntry = (*CurEntry).Flink;
        }
        return Ret as BOOLEAN;
    } else if (*This).m_Mode == InterruptSyncModeRepeat {
        loop {
            Success = (FALSE) as BOOL;
            CurEntry = (*This).m_ServiceRoutines.Flink;
            while CurEntry != core::ptr::addr_of_mut!((*This).m_ServiceRoutines) {
                Entry = ((CurEntry as *mut u8).sub(core::mem::offset_of!(SYNC_ENTRY, ListEntry)))
                    as *mut SYNC_ENTRY;
                Status = (((*Entry).SyncRoutine).unwrap_unchecked())(
                    core::ptr::addr_of_mut!((*This).__base0.__base0) as _,
                    (*Entry).DynamicContext,
                );
                if Status == STATUS_SUCCESS {
                    /* Mark as handled if it works at least once */
                    Success = (TRUE) as BOOL;
                    Ret = (TRUE) as BOOL;
                }
                CurEntry = (*CurEntry).Flink;
            }
            if Success == 0 {
                break;
            }
        }
        return Ret as BOOLEAN;
    } else {
        DPRINT!("Unknown mode %u\n", (*This).m_Mode);
        return Ret as BOOLEAN;
    }
}

#[no_mangle]
pub unsafe extern "system" fn PcNewInterruptSync(
    OutInterruptSync: *mut PINTERRUPTSYNC,
    OuterUnknown: PUNKNOWN,
    ResourceList: PRESOURCELIST,
    ResourceIndex: ULONG,
    Mode: INTERRUPTSYNCMODE,
) -> NTSTATUS {
    let mut This: *mut CInterruptSync = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    DPRINT!(
        "PcNewInterruptSync entered OutInterruptSync %p OuterUnknown %p ResourceList %p ResourceIndex %u Mode %d\n",
        OutInterruptSync, OuterUnknown, ResourceList, ResourceIndex, Mode
    );

    if OutInterruptSync.is_null() || ResourceList.is_null() || Mode < InterruptSyncModeNormal || Mode > InterruptSyncModeRepeat {
        return STATUS_INVALID_PARAMETER;
    }

    if ResourceIndex > (*ResourceList).NumberOfEntriesOfType((CmResourceTypeInterrupt as i32)) {
        return STATUS_INVALID_PARAMETER;
    }

    This = CInterruptSync__new_in_0(
        (cxx_operator_new(
            core::mem::size_of::<CInterruptSync>(),
            NonPagedPool,
            TAG_PORTCLASS,
        )) as *mut CInterruptSync,
        OuterUnknown,
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IInterruptSync, OutInterruptSync as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CInterruptSync__delete(This);
        return Status;
    }

    (*ResourceList).AddRef();

    //
    // initialize object
    //
    (*This).m_Mode = Mode;
    (*This).m_ResourceIndex = ResourceIndex;
    (*This).m_ResourceList = ResourceList;
    InitializeListHead(core::ptr::addr_of_mut!((*This).m_ServiceRoutines));
    KeInitializeSpinLock(core::ptr::addr_of_mut!((*This).m_Lock));

    return Status;
}

impl CInterruptSync {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        DPRINT!("CInterruptSync::QueryInterface: this %p\n", this_);

        if IsEqualGUIDAligned(refiid as *const IID, &IID_IInterruptSync as *const IID) != false ||
            IsEqualGUIDAligned(refiid as *const IID, &IID_IUnknown as *const IID) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("CInterruptSync::QueryInterface: no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn CallSynchronizedRoutine(&mut self, Routine: PINTERRUPTSYNCROUTINE, DynamicContext: PVOID) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = 0;

        DPRINT!("CInterruptSync::CallSynchronizedRoutine this %p Routine %p DynamicContext %p Irql %x Interrupt %p\n", this_, Routine, DynamicContext, KeGetCurrentIrql(), (*this_).m_Interrupt);

        if (*this_).m_Interrupt.is_null() {
            DPRINT!("CInterruptSync_CallSynchronizedRoutine %p no interrupt connected\n", this_);
            if KeGetCurrentIrql() > (DISPATCH_LEVEL as u8) {
                return STATUS_UNSUCCESSFUL;
            }

            KeAcquireSpinLock(&mut (*this_).m_Lock, &mut OldIrql);
            (*this_).m_SyncRoutine = Routine;
            (*this_).m_DynamicContext = DynamicContext;
            CInterruptSynchronizedRoutine(this_ as PVOID);
            KeReleaseSpinLock(&mut (*this_).m_Lock, OldIrql);

            return (*this_).m_Status;
        }

        (*this_).m_SyncRoutine = Routine;
        (*this_).m_DynamicContext = DynamicContext;

        if KeSynchronizeExecution((*this_).m_Interrupt, Some(CInterruptSynchronizedRoutine), this_ as PVOID) != 0 {
            return (*this_).m_Status;
        } else {
            return STATUS_UNSUCCESSFUL;
        }
    }
    pub unsafe fn GetKInterrupt(&mut self) -> PKINTERRUPT {
        let this_: *mut Self = self;
        // DPRINT("CInterruptSynchronizedRoutine\n");
        (*this_).m_Interrupt
    }
    pub unsafe fn Connect(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR;

        DPRINT!("CInterruptSync::Connect\n");
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        Descriptor = (*(*this_).m_ResourceList).FindTranslatedEntry((CmResourceTypeInterrupt as i32), (*this_).m_ResourceIndex);
        if Descriptor.is_null() {
            return STATUS_UNSUCCESSFUL;
        }

        if IsListEmpty(core::ptr::addr_of_mut!((*this_).m_ServiceRoutines)) != 0 {
            return STATUS_UNSUCCESSFUL;
        }

        DPRINT1!("Vector %u Level %u Flags %x Affinity %x\n", (*Descriptor).u.Interrupt.Vector, (*Descriptor).u.Interrupt.Level, (*Descriptor).Flags as core::ffi::c_uint, (*Descriptor).u.Interrupt.Affinity);

        Status = IoConnectInterrupt(core::ptr::addr_of_mut!((*this_).m_Interrupt),
                                    Some(IInterruptServiceRoutine),
                                    this_ as PVOID,
                                    core::ptr::null_mut(), //&m_Lock,
                                    (*Descriptor).u.Interrupt.Vector,
                                    (*Descriptor).u.Interrupt.Level as KIRQL,
                                    (*Descriptor).u.Interrupt.Level as KIRQL,
                                    ((*Descriptor).Flags & (CM_RESOURCE_INTERRUPT_LATCHED as u16)) as KINTERRUPT_MODE,
                                    (((*Descriptor).ShareDisposition) as u32 != CmResourceShareDeviceExclusive) as BOOLEAN,
                                    (*Descriptor).u.Interrupt.Affinity,
                                    FALSE);

        DPRINT1!("CInterruptSync::Connect result %x\n", Status);
        return Status;
    }
    pub unsafe fn Disconnect(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("CInterruptSync::Disconnect\n");
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Interrupt.is_null() {
            DPRINT!("CInterruptSync_Disconnect %p no interrupt connected\n", this_);
            return;
        }

        IoDisconnectInterrupt((*this_).m_Interrupt);
        (*this_).m_Interrupt = core::ptr::null_mut();
    }
    pub unsafe fn RegisterServiceRoutine(&mut self, Routine: PINTERRUPTSYNCROUTINE, DynamicContext: PVOID, First: BOOLEAN) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut NewEntry: PSYNC_ENTRY;

        DPRINT!("CInterruptSync::RegisterServiceRoutine\n");
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        NewEntry = AllocateItem(NonPagedPool, (core::mem::size_of::<SYNC_ENTRY>()) as SIZE_T, TAG_PORTCLASS) as PSYNC_ENTRY;
        if NewEntry.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        (*NewEntry).SyncRoutine = Routine;
        (*NewEntry).DynamicContext = DynamicContext;

        if First != 0 {
            InsertHeadList(core::ptr::addr_of_mut!((*this_).m_ServiceRoutines), core::ptr::addr_of_mut!((*NewEntry).ListEntry));
        } else {
            InsertTailList(core::ptr::addr_of_mut!((*this_).m_ServiceRoutines), core::ptr::addr_of_mut!((*NewEntry).ListEntry));
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
