use crate::usbhub3::hubutil_h_h::HubDereferenceDeferred;
use crate::usbhub3::hubregistry_cpp_h::HubReleaseRegistryState;
use crate::prelude::*;
use ntkrnl_sys::ddk::{KeFlushQueuedDpcs, KeInitializeEvent, _EVENT_TYPE_NotificationEvent, PDEVICE_OBJECT};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubTagDeviceCreate: [u8; 17] = *b"hub child create\0";
pub static HubTagDevice: [u8; 10] = *b"hub child\0";

























unsafe extern "system" fn HubDropDeviceObject(Object: *mut WDFOBJECT) {
    if (*Object).is_null() {
        return;
    }

    WdfObjectDelete(*Object);
    WdfObjectDereferenceWithTag(*Object, HubTagDevice.as_ptr() as PVOID);
    *Object = core::ptr::null_mut();
}

unsafe extern "system" fn HubFreeIfPresent(Buffer: *mut core::ffi::c_void) {
    if !Buffer.is_null() {
        ExFreePoolWithTag(Buffer, HUB_TAG_DEVICE);
    }
}

unsafe extern "system" fn HubCreateDeviceRequest(Port: *mut HubPort, Request: *mut WDFREQUEST) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = (*Port).m_Object;

    Status = WdfRequestCreate(
        core::ptr::addr_of_mut!(Attributes),
        WdfDeviceGetIoTarget((*(*Port).m_Hub).m_Device),
        Request,
    );
    if NT_SUCCESS!(Status) {
        WdfObjectReferenceWithTag((*Request).cast(), HubTagDevice.as_ptr() as PVOID);
    }

    return Status;
}

impl DeviceMachine {
    pub unsafe fn ReferenceDevice(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReference((*(*this_).m_Device).m_Object);
    }
    pub unsafe fn DereferenceDevice(&mut self) {
        let this_: *mut Self = self;
        HubDereferenceDeferred((*(*this_).m_Device).m_Object);
    }
    pub unsafe fn QueuePassiveWork(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Hub).EnqueueWorkItem(
            (*(*this_).m_Device).m_WorkItem,
            Some(HubChild::MachineWorkItem),
            ((*this_).m_Device).cast(),
            (*(*this_).m_Device).m_NeedsForwardProgress,
        );
    }
    pub unsafe fn CancelStateTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).m_Timer.Cancel();
    }
    pub unsafe fn DeviceKind(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).m_Kind;
    }
    pub unsafe fn MarkAttachFailed(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).ClearState(ChildState_AttachSucceeded);
    }
    pub unsafe fn MarkAttachSucceeded(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_AttachSucceeded)
    }
    pub unsafe fn ReferencePort(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReferenceWithTag(
            (*(*(*this_).m_Device).m_Port).m_Object,
            HubTagDevice.as_ptr() as PVOID,
        );
    }
    pub unsafe fn DereferencePort(&mut self) {
        let this_: *mut Self = self;
        WdfObjectDereferenceWithTag((*(*(*this_).m_Device).m_Port).m_Object, core::ptr::addr_of!(HubTagDevice) as PVOID);
    }
    pub unsafe fn StartRetryTimer(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Device %p retrying enumeration in %lu ms\n", (*this_).m_Device, (DEVICE_ENUM_RETRY_TIME) as ULONG);
        (*(*this_).m_Device).m_Timer.Start(DEVICE_ENUM_RETRY_TIME);
    }
    pub unsafe fn StopTimer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Device).m_Timer.Cancel();
    }
    pub unsafe fn StartPostResetTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(DEVICE_POST_RESET_TIME_20);
    }
    pub unsafe fn StartLongPostResetTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(DEVICE_POST_RESET_TIME_LONG);
    }
    pub unsafe fn StartSuperSpeedPostResetTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(DEVICE_POST_RESET_TIME_30);
    }
    pub unsafe fn ArmPostAddressTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(DEVICE_POST_ADDRESS_TIME);
    }
    pub unsafe fn ArmDuplicateDeviceTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(DEVICE_DUPLICATE_POLL_TIME);
    }
}

impl HubChild {
    pub unsafe fn Create(Port: *mut HubPort) -> *mut HubChild {
        let mut Hub: *mut HubFdo = (*Port).m_Hub;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut TimerConfig: WDF_TIMER_CONFIG = core::mem::zeroed();
        let mut Child: *mut HubChild = core::ptr::null_mut();
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Payload: PVOID = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubChild);
        Attributes.ParentObject = (*Port).m_Object;
        Attributes.ExecutionLevel = WdfExecutionLevelPassive as _; // C name; was 1
        Attributes.EvtDestroyCallback = Some(HubChild::EvtDestroy);

        Status = WdfObjectCreate(core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!(Object));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Port %u device object creation failed 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
            return core::ptr::null_mut();
        }

        WdfObjectReferenceWithTag((*Port).m_Object, HubTagDeviceCreate.as_ptr() as PVOID);

        Child = HubChild__new_in_0((HubGetChildContext(Object)) as *mut HubChild);
        (*Child).m_Object = Object;
        (*Child).m_Port = Port;
        (*Child).m_Hub = Hub;

        if (((*Port).HasProperty(PortProperty_Removable)) == 0) {
            (*Child).SetProperty(ChildProperty_NotRemovable);
        } else {
            (*Child).ClearProperty(ChildProperty_NotRemovable);
        }

        DPRINT!("Hub %p port %u enumeration starting\n", Hub, (*Port).Number());

        Status = (*Child).m_Control.Create((*Port).m_Object, WdfDeviceGetIoTarget((*Hub).m_Device));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p control request creation failed 0x%lx\n", Child, Status);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }
        WdfObjectReferenceWithTag(((*Child).m_Control.Request).cast(), HubTagDevice.as_ptr() as PVOID);

        Status = HubCreateDeviceRequest(Port, core::ptr::addr_of_mut!((*Child).m_UcxRequest));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p UCX request creation failed 0x%lx\n", Child, Status);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }

        (*Child).m_LanguageId = (DEVICE_DEFAULT_LANGUAGE as u16);
        (*Child).m_Kind = 0;
        (*Child).m_ValidationBitmap.SizeOfBitMap = (RTL_BITS_OF!((*Child).m_ValidationBits)) as u32;
        (*Child).m_ValidationBitmap.Buffer = (*Child).m_ValidationBits.as_mut_ptr();

        (*Child).m_Timer.Initialize(Some(HubChild::TimerFired), (Child).cast());

        WDF_TIMER_CONFIG_INIT(core::ptr::addr_of_mut!(TimerConfig), Some(HubEvtBandwidthRetryTimer));
        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = (*Port).m_Object;
        Attributes.ExecutionLevel = WdfExecutionLevelPassive as _; // C name; was 1

        Status = WdfTimerCreate(
            core::ptr::addr_of_mut!(TimerConfig),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!((*Child).m_BandwidthRetryTimer),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p out of bandwidth timer creation failed 0x%lx\n", Child, Status);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }
        WdfObjectReferenceWithTag(((*Child).m_BandwidthRetryTimer).cast(), HubTagDevice.as_ptr() as PVOID);

        KeInitializeEvent(core::ptr::addr_of_mut!((*Child).m_PnpEvent), _EVENT_TYPE_NotificationEvent, FALSE);
        KeInitializeEvent(core::ptr::addr_of_mut!((*Child).m_PreStartEvent), _EVENT_TYPE_NotificationEvent, FALSE);
        KeInitializeEvent(core::ptr::addr_of_mut!((*Child).m_QueryTextEvent), _EVENT_TYPE_NotificationEvent, FALSE);

        (*Child).m_WorkItem = (*Hub).AllocateWorkItem();
        if (*Child).m_WorkItem.is_null() {
            DPRINT1!("Device %p work item allocation failed\n", Child);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = (*Port).m_Object;

        Status = WdfMemoryCreate(
            core::ptr::addr_of_mut!(Attributes),
            NonPagedPool,
            HUB_TAG_DEVICE,
            core::mem::size_of::<HubUcxPayload>(),
            core::ptr::addr_of_mut!((*Child).m_UcxPayloadMemory),
            core::ptr::addr_of_mut!(Payload),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Device %p UCX payload allocation failed 0x%lx\n", Child, Status);
            // goto Failed
            WdfObjectDelete(Object);
            return core::ptr::null_mut();
        }
        WdfObjectReferenceWithTag(((*Child).m_UcxPayloadMemory).cast(), HubTagDevice.as_ptr() as PVOID);
        (*Child).m_UcxPayload = Payload as *mut HubUcxPayload;

        KeInitializeSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock));
        (*Child).m_Machine.Initialize(Child);

        (*Port).m_Child = Child;
        DPRINT!("Port %u created device %p\n", (*Port).Number(), Child);
        return Child;
    }
    pub unsafe fn FromObject(Object: WDFOBJECT) -> *mut HubChild {
        HubGetChildContext(Object)
    }
    pub unsafe fn Speed(&mut self) -> USB_DEVICE_SPEED {
        let this_: *mut Self = self;
        if ((*this_).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
            return UsbSuperSpeed;
        }
        if ((*this_).m_Kind & DSM_KIND_HIGH_SPEED) != 0 {
            return UsbHighSpeed;
        }
        if ((*this_).m_Kind & DSM_KIND_LOW_SPEED) != 0 {
            return UsbLowSpeed;
        }
        return UsbFullSpeed;
    }
    pub unsafe extern "system" fn TimerFired(Context: PVOID) {
        let this_: *mut HubChild = Context as *mut HubChild;
        (*this_).Post(DsmEvent_TimerFired);
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let Child: *mut HubChild = HubGetChildContext(Object);

        if (*Child).m_Port.is_null() {
            return;
        }

        (*(*Child).m_Hub).FlushAndDeleteWorkItem(core::ptr::addr_of_mut!((*Child).m_WorkItem));

        HubReleaseRegistryState(Child);
        HubIdFreeDeviceIds(Child);
        HubReleaseTransferState(Child);
        HubFreeIfPresent((*Child).m_SerialNumber as PVOID);
        HubFreeIfPresent((*Child).m_AlternateSettingFilter);
        HubFreeIfPresent((*Child).m_ConfigDescriptor as PVOID);
        HubFreeIfPresent((*Child).m_LanguageIds as PVOID);
        HubFreeIfPresent((*Child).m_ProductString as PVOID);
        HubFreeIfPresent((*Child).m_Bos as PVOID);
        HubFreeIfPresent((*Child).m_EndpointsToEnable as PVOID);
        HubFreeIfPresent((*Child).m_EndpointsToDisable as PVOID);
        HubFreeIfPresent((*Child).m_EndpointsUnchanged as PVOID);

        HubDropDeviceObject(core::ptr::addr_of_mut!((*Child).m_Control.Request) as *mut WDFOBJECT);
        HubDropDeviceObject(core::ptr::addr_of_mut!((*Child).m_UcxRequest) as *mut WDFOBJECT);

        (*Child).m_Timer.Cancel();
        KeFlushQueuedDpcs();

        HubDropDeviceObject(core::ptr::addr_of_mut!((*Child).m_BandwidthRetryTimer) as *mut WDFOBJECT);
        HubDropDeviceObject(core::ptr::addr_of_mut!((*Child).m_UcxPayloadMemory) as *mut WDFOBJECT);

        WdfObjectDereferenceWithTag((*(*Child).m_Port).m_Object, HubTagDeviceCreate.as_ptr() as PVOID);
    }
    pub unsafe extern "system" fn MachineWorkItem(DeviceObject: PDEVICE_OBJECT, Context: PVOID, WorkItem: PUCXHUB_WORKITEM) {
        UNREFERENCED_PARAMETER!(DeviceObject);
        UNREFERENCED_PARAMETER!(WorkItem);

        (*(Context as *mut HubChild)).m_Machine.__base0.SmContinueOnPassive();
    }
}
