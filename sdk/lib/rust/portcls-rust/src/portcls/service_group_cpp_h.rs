use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, KeCancelTimer, KeInitializeDpc, KeInitializeTimer, KeInsertQueueDpc, KeSetImportanceDpc, KeSetTimer, LARGE_INTEGER, RtlFreeUnicodeString, RtlStringFromGUID, _KDPC};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct GROUP_ENTRY {
    pub Entry: LIST_ENTRY,
    pub pServiceSink: PSERVICESINK,
}

pub type PGROUP_ENTRY = *mut GROUP_ENTRY;









#[no_mangle]
pub unsafe extern "system" fn IServiceGroupDpc(
    Dpc: *mut _KDPC,
    DeferredContext: PVOID,
    SystemArgument1: PVOID,
    SystemArgument2: PVOID,
) {
    let mut CurEntry: PLIST_ENTRY;
    let mut Entry: *mut GROUP_ENTRY;
    let This: *mut CServiceGroup = DeferredContext as *mut CServiceGroup;

    // acquire service group list lock
    KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*This).m_Lock));

    // grab first entry
    CurEntry = (*This).m_ServiceSinkHead.Flink;

    // loop the list and call the attached service sink/group
    while CurEntry != core::ptr::addr_of_mut!((*This).m_ServiceSinkHead) {
        // grab current entry
        Entry = ((CurEntry as *mut u8)
            .sub(core::mem::offset_of!(GROUP_ENTRY, Entry))
            as *mut GROUP_ENTRY) as *mut GROUP_ENTRY;

        // call service sink/group
        (*(*Entry).pServiceSink).RequestService();

        // move to next entry
        CurEntry = (*CurEntry).Flink;
    }

    // release service group list lock
    KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*This).m_Lock));
}

#[no_mangle]
pub unsafe extern "system" fn PcNewServiceGroup(OutServiceGroup: *mut PSERVICEGROUP, OuterUnknown: PUNKNOWN) -> NTSTATUS {
    let mut This: *mut CServiceGroup;
    let mut Status: NTSTATUS;

    DPRINT!("PcNewServiceGroup entered\n");

    //FIXME support aggregation
    PC_ASSERT!(OuterUnknown == core::ptr::null_mut());

    // allocate a service group object
    This = CServiceGroup__new_in_0(cxx_operator_new(core::mem::size_of::<CServiceGroup>(), NonPagedPool, TAG_PORTCLASS) as *mut CServiceGroup, OuterUnknown);

    if This.is_null() {
        // out of memory
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // request IServiceSink interface
    Status = (*This).QueryInterface(&IID_IServiceSink, OutServiceGroup as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        // failed to acquire service sink interface
        CServiceGroup__delete(This);
        return Status;
    }

    // done
    return Status;
}

impl CServiceGroup {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IServiceGroup)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IServiceSink)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = ((core::ptr::addr_of_mut!((*this_).__base0.__base0) as PSERVICEGROUP) as PVOID);
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("CServiceGroup::QueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn RequestService(&mut self) {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = 0;

        DPRINT!("CServiceGroup::RequestService() Dpc at Level %u\n", KeGetCurrentIrql());

        if (*this_).m_TimerInitialized != 0 {
            let mut DueTime: LARGE_INTEGER = core::mem::zeroed();

            // no due time
            DueTime.QuadPart = 0;

            // delayed service requested
            KeSetTimer(core::ptr::addr_of_mut!((*this_).m_Timer), DueTime, core::ptr::addr_of_mut!((*this_).m_Dpc));
        } else {
            // check current irql
            if KeGetCurrentIrql() > (DISPATCH_LEVEL as u8) {
                //insert dpc to queue
                KeInsertQueueDpc(core::ptr::addr_of_mut!((*this_).m_Dpc), core::ptr::null_mut(), core::ptr::null_mut());
            } else {
                // raise irql to dispatch level to make dpc fire immediately
                KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
                // insert dpc to queue
                KeInsertQueueDpc(core::ptr::addr_of_mut!((*this_).m_Dpc), core::ptr::null_mut(), core::ptr::null_mut());
                // lower irql to old level
                KeLowerIrql(OldIrql);
            }
        }
    }
    pub unsafe fn AddMember(&mut self, pServiceSink: PSERVICESINK) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Entry: PGROUP_ENTRY;
        let mut OldLevel: KIRQL = 0;

        // sanity check
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        // allocate service sink entry
        Entry = AllocateItem(NonPagedPool, (core::mem::size_of::<GROUP_ENTRY>()) as SIZE_T, TAG_PORTCLASS) as PGROUP_ENTRY;
        if Entry.is_null() {
            // out of memory
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // initialize service sink entry
        (*Entry).pServiceSink = pServiceSink;
        // increment reference count
        (*pServiceSink).AddRef();

        // acquire service group list lock
        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), &mut OldLevel);

        // insert into service sink list
        InsertTailList(core::ptr::addr_of_mut!((*this_).m_ServiceSinkHead), core::ptr::addr_of_mut!((*Entry).Entry));

        // release service group list lock
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), OldLevel);

        return STATUS_SUCCESS;
    }
    pub unsafe fn RemoveMember(&mut self, pServiceSink: PSERVICESINK) {
        let this_: *mut Self = self;
        let mut CurEntry: PLIST_ENTRY;
        let mut Entry: PGROUP_ENTRY;
        let mut OldLevel: KIRQL = 0;

        // sanity check
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        // acquire service group list lock
        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), core::ptr::addr_of_mut!(OldLevel));

        // grab first entry
        CurEntry = (*this_).m_ServiceSinkHead.Flink;

        // loop list until the passed entry is found
        while CurEntry != core::ptr::addr_of_mut!((*this_).m_ServiceSinkHead) {
            // grab entry
            Entry = CONTAINING_RECORD!(CurEntry, GROUP_ENTRY, Entry);

            // check if it matches the passed entry
            if (*Entry).pServiceSink == pServiceSink {
                // remove entry from list
                RemoveEntryList(core::ptr::addr_of_mut!((*Entry).Entry));

                // release service sink reference
                (*pServiceSink).Release();

                // free service sink entry
                FreeItem((Entry).cast(), TAG_PORTCLASS);

                // leave loop
                break;
            }
            // move to next entry
            CurEntry = (*CurEntry).Flink;
        }

        // release service group list lock
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock), OldLevel);
    }
    pub unsafe fn SupportDelayedService(&mut self) {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        // initialize the timer
        KeInitializeTimer(core::ptr::addr_of_mut!((*this_).m_Timer));

        // use the timer to perform service requests
        (*this_).m_TimerInitialized = (TRUE as i32);
    }
    pub unsafe fn RequestDelayedService(&mut self, ullDelay: ULONGLONG) {
        let this_: *mut Self = self;
        let mut DueTime: LARGE_INTEGER = core::mem::zeroed();

        // sanity check
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));
        PC_ASSERT!((*this_).m_TimerInitialized);

        DueTime.QuadPart = ullDelay as i64;

        // set the timer
        KeSetTimer(
            core::ptr::addr_of_mut!((*this_).m_Timer),
            DueTime,
            core::ptr::addr_of_mut!((*this_).m_Dpc),
        );
    }
    pub unsafe fn CancelDelayedService(&mut self) {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));
        PC_ASSERT!((*this_).m_TimerInitialized);

        // cancel the timer
        KeCancelTimer(core::ptr::addr_of_mut!((*this_).m_Timer));
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {
            // initialize dpc
            KeInitializeDpc(core::ptr::addr_of_mut!((*this_).m_Dpc), Some(IServiceGroupDpc), this_ as PVOID);

            // set highest importance
            KeSetImportanceDpc(core::ptr::addr_of_mut!((*this_).m_Dpc), HighImportance);

            // initialize service group list lock
            KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_Lock));

            // initialize service group list
            InitializeListHead(core::ptr::addr_of_mut!((*this_).m_ServiceSinkHead));
        }
    }
}
