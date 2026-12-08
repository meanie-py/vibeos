use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::ucx01000::ucxutil_cpp_h::UcxCreateObjectWithTwoContexts;
use crate::ucx01000::clientif_cpp_h::UcxDropLeakedUsbdHandles;
use crate::ucx01000::ucxutil_h_h::UcxIsListEntryLinked;
use crate::prelude::*;
use ntkrnl_sys::ddk::{LARGE_INTEGER, LIST_ENTRY, PDEVICE_OBJECT};
use core::ffi::c_void;





















#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSystemTimeNow() -> u64 {
    let mut Now: LARGE_INTEGER = core::mem::zeroed();

    // KeQuerySystemTime expanded inline (x64): volatile copy of KUSER_SHARED_DATA.SystemTime at 0x7FFE0014
    core::ptr::write(
        core::ptr::addr_of_mut!(Now),
        core::ptr::read_volatile(0x7FFE_0014usize as *const LARGE_INTEGER),
    );

    return (*core::ptr::addr_of!(Now)).QuadPart as u64;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSystemTimeNow() -> u64 {
    let mut Now: LARGE_INTEGER = core::mem::zeroed();

    // KeQuerySystemTime expanded inline (x64): volatile copy of KUSER_SHARED_DATA.SystemTime at 0x7FFE0014
    core::ptr::write(
        core::ptr::addr_of_mut!(Now),
        core::ptr::read_volatile(0x7FFE_0014usize as *const LARGE_INTEGER),
    );

    return (*core::ptr::addr_of!(Now)).QuadPart as u64;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxBuildPortPath(Hub: *mut UcxUsbDevice, PortNumber: ULONG, Info: PUCXUSBDEVICE_INFO) -> NTSTATUS {
    let Path: PUSB_DEVICE_PORT_PATH = core::ptr::addr_of_mut!((*Info).PortPath);
    let mut ParentDepth: ULONG;

    if (*Hub).IsRootHub() != 0 {
        (*Path).Size = core::mem::size_of::<USB_DEVICE_PORT_PATH>() as _;
        (*Path).PortPathDepth = 1;
        (*Path).PortPath[(0) as usize] = PortNumber;
        (*Path).TTHubDepth = 0;
        (*Info).TtHub = core::ptr::null_mut();
        return STATUS_SUCCESS;
    }

    ParentDepth = (*Hub).m_Info.PortPath.PortPathDepth;
    if ParentDepth + 1 > MAX_USB_DEVICE_DEPTH {
        DPRINT1!("Hub %p port %lu is too deep for a device, depth %lu\n", (*Hub).m_Handle, PortNumber, ParentDepth + 1);
        return STATUS_INVALID_PARAMETER;
    }

    *Path = (*Hub).m_Info.PortPath;
    (*Path).PortPathDepth = ParentDepth + 1;
    (*Path).PortPath[ParentDepth as usize] = PortNumber;

    if (*Info).DeviceSpeed == UsbLowSpeed || (*Info).DeviceSpeed == UsbFullSpeed {
        if (*Hub).Speed() == UsbHighSpeed {
            (*Path).TTHubDepth = ParentDepth;
            (*Info).TtHub = (*Hub).m_Handle;
        } else {
            (*Path).TTHubDepth = (*Hub).m_Info.PortPath.TTHubDepth;
            (*Info).TtHub = (*Hub).m_Info.TtHub;
        }
    }

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxBuildPortPath(Hub: *mut UcxUsbDevice, PortNumber: ULONG, Info: PUCXUSBDEVICE_INFO) -> NTSTATUS {
    let Path: PUSB_DEVICE_PORT_PATH = core::ptr::addr_of_mut!((*Info).PortPath);
    let mut ParentDepth: ULONG;

    if (*Hub).IsRootHub() != 0 {
        (*Path).Size = core::mem::size_of::<USB_DEVICE_PORT_PATH>() as _;
        (*Path).PortPathDepth = 1;
        (*Path).PortPath[(0) as usize] = PortNumber;
        (*Path).TTHubDepth = 0;
        (*Info).TtHub = core::ptr::null_mut();
        return STATUS_SUCCESS;
    }

    ParentDepth = (*Hub).m_Info.PortPath.PortPathDepth;
    if ParentDepth + 1 > MAX_USB_DEVICE_DEPTH {
        DPRINT1!("Hub %p port %lu is too deep for a device, depth %lu\n", (*Hub).m_Handle, PortNumber, ParentDepth + 1);
        return STATUS_INVALID_PARAMETER;
    }

    *Path = (*Hub).m_Info.PortPath;
    (*Path).PortPathDepth = ParentDepth + 1;
    (*Path).PortPath[ParentDepth as usize] = PortNumber;

    if (*Info).DeviceSpeed == UsbLowSpeed || (*Info).DeviceSpeed == UsbFullSpeed {
        if (*Hub).Speed() == UsbHighSpeed {
            (*Path).TTHubDepth = ParentDepth;
            (*Info).TtHub = (*Hub).m_Handle;
        } else {
            (*Path).TTHubDepth = (*Hub).m_Info.PortPath.TTHubDepth;
            (*Info).TtHub = (*Hub).m_Info.TtHub;
        }
    }

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxDisconnectVisitor(Device: *mut UcxUsbDevice, Context: PVOID) {
    let Endpoints: PLIST_ENTRY = Context as PLIST_ENTRY;
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;

    (*Device).m_Disconnected = TRUE;

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        WdfObjectReference(((*Endpoint).m_Handle).cast());
        InsertHeadList(Endpoints, core::ptr::addr_of_mut!((*Endpoint).m_DisconnectLink));

        Entry = (*Entry).Flink;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxDisconnectVisitor(Device: *mut UcxUsbDevice, Context: PVOID) {
    let Endpoints: PLIST_ENTRY = Context as PLIST_ENTRY;
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;

    (*Device).m_Disconnected = TRUE;

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        WdfObjectReference(((*Endpoint).m_Handle).cast());
        InsertHeadList(Endpoints, core::ptr::addr_of_mut!((*Endpoint).m_DisconnectLink));

        Entry = (*Entry).Flink;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxIsValidForwardProgressSize(Size: ULONG) -> BOOLEAN {
    return (Size != 0 && Size <= UCX_MAX_FORWARD_PROGRESS_SIZE) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxIsValidForwardProgressSize(Size: ULONG) -> BOOLEAN {
    return (Size != 0 && Size <= UCX_MAX_FORWARD_PROGRESS_SIZE) as BOOLEAN;
}

impl UcxUsbDevice {
    pub unsafe fn InitSetEventCallbacks(Init: PUCXUSBDEVICE_INIT, Callbacks: PUCX_USBDEVICE_EVENT_CALLBACKS) {
        RtlZeroMemory!(core::ptr::addr_of_mut!((*Init).Callbacks) as *mut core::ffi::c_void, core::mem::size_of_val(&(*Init).Callbacks));
        RtlCopyMemory!(core::ptr::addr_of_mut!((*Init).Callbacks) as *mut core::ffi::c_void, Callbacks as *const core::ffi::c_void, min((*Callbacks).Size, core::mem::size_of_val(&(*Init).Callbacks) as u32) as usize);
    }
    pub unsafe fn Create(Controller: UCXCONTROLLER, InitPointer: *mut PUCXUSBDEVICE_INIT, Attributes: PWDF_OBJECT_ATTRIBUTES, UsbDevice: *mut UCXUSBDEVICE) -> NTSTATUS {
        let Init: *mut UcxUsbDeviceInit = *InitPointer;
        let Parent: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Init).ParentHub);
        let ControllerContext: *mut UcxController = UcxController::FromHandle(Controller);
        let mut UcxAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Device: *mut UcxUsbDevice;
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS = STATUS_SUCCESS;

        PAGED_CODE!();

        *UsbDevice = core::ptr::null_mut();

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(UcxAttributes), UcxUsbDevice);
        UcxAttributes.EvtDestroyCallback = Some(UcxUsbDevice::EvtDestroy);

        /* Devices hang off their parent hub so deleting a hub deletes what is below it */
        if !Attributes.is_null() {
            (*Attributes).ParentObject = ((*Init).ParentHub).cast();
        } else {
            UcxAttributes.ParentObject = ((*Init).ParentHub).cast();
        }

        Status = UcxCreateObjectWithTwoContexts(
            if !Attributes.is_null() { Attributes } else { core::ptr::addr_of_mut!(UcxAttributes) },
            if !Attributes.is_null() { core::ptr::addr_of_mut!(UcxAttributes) } else { core::ptr::null_mut() },
            core::ptr::addr_of_mut!(Object),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("UsbDevice object create failed under hub %p 0x%lx\n", (*Init).ParentHub, Status);
            return Status;
        }

        Device = UcxUsbDevice__new_in_0(UcxGetUsbDeviceContext(Object) as *mut UcxUsbDevice);
        (*Device).m_Handle = Object as UCXUSBDEVICE;
        (*Device).m_Controller = ControllerContext;
        (*Device).m_ParentHub = Parent;
        (*Device).m_HubDeviceContext = (*Init).HubDeviceContext;
        (*Device).m_Info = (*Init).Info;
        (*Device).m_Callbacks = (*Init).Callbacks;
        (*Device).m_Timestamp = UcxSystemTimeNow();
        (*Device).InitializeLists();

        /* Keeps the tree intact past WdfObjectDelete for stale endpoints of deleted devices */
        WdfObjectReference(((*Parent).m_Handle).cast());

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*ControllerContext).m_TopologyLock));

            if (*Parent).m_Disconnected != 0 {
                Status = STATUS_NO_SUCH_DEVICE;
            } else {
                InsertTailList(core::ptr::addr_of_mut!((*Parent).m_ChildList), core::ptr::addr_of_mut!((*Device).m_ChildLink));
                (*ControllerContext).m_ChildDeviceCount += 1;

                /* A tree purge in progress above covers new devices too */
                (*Device).m_ChildrenMayLeavePurge = (*Parent).m_ChildrenMayLeavePurge;
                (*Device).m_EndpointsMayLeavePurge = (*Parent).m_ChildrenMayLeavePurge;
            }
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("UsbDevice %p not created, parent hub %p is disconnected\n", Object, (*Parent).m_Handle);
            WdfObjectDelete(Object);
            return Status;
        }

        DPRINT!("UsbDevice %p created under hub %p\n", (*Device).m_Handle, (*Parent).m_Handle);

        *UsbDevice = (*Device).m_Handle;
        (*Init).Created = (*Device).m_Handle;
        *InitPointer = core::ptr::null_mut();
        return STATUS_SUCCESS;
    }
    pub unsafe fn RemoteWakeNotification(&mut self, Interface: ULONG) {
        let this_: *mut Self = self;
        let mut Slot: *mut UcxRemoteWakeSlot = core::ptr::null_mut();
        let mut Request: WDFREQUEST;
        let mut OldIrql: KIRQL = 0;
        let mut Index: ULONG;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), core::ptr::addr_of_mut!(OldIrql));

        if (*this_).m_Functions.is_null() {
            if !(*this_).m_RemoteWake.Request.is_null() && (*(*this_).m_RemoteWake.Params).Interface == Interface {
                Slot = core::ptr::addr_of_mut!((*this_).m_RemoteWake);
            }
        } else {
            Index = 0;
            while Index < (*this_).m_FunctionCount {
                let Candidate: *mut UcxRemoteWakeSlot =
                    core::ptr::addr_of_mut!((*(*this_).m_Functions.add(Index as usize)).Wake);

                if !(*Candidate).Request.is_null() && (*(*Candidate).Params).Interface == Interface {
                    Slot = Candidate;
                    break;
                }
                Index += 1;
            }
        }

        if Slot.is_null() {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), OldIrql);
            DPRINT1!("UsbDevice %p remote wake on interface %lu with no armed request\n", (*this_).m_Handle, Interface);
            return;
        }

        /* A failed unmark means the cancel routine owns the request */
        if !NT_SUCCESS!(WdfRequestUnmarkCancelable((*Slot).Request)) {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), OldIrql);
            DPRINT!("UsbDevice %p remote wake request is being canceled\n", (*this_).m_Handle);
            return;
        }

        Request = (*Slot).Request;
        (*Slot).Request = core::ptr::null_mut();
        (*Slot).Params = core::ptr::null_mut();

        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), OldIrql);

        DPRINT!("UsbDevice %p remote wake on interface %lu\n", (*this_).m_Handle, Interface);
        WdfRequestComplete(Request, STATUS_SUCCESS);
    }
    pub unsafe fn CreateFromHub(Hub: UCXUSBDEVICE, Info: PUCXHUB_DEVICE_CREATE_INFO, UsbDevice: *mut UCXUSBDEVICE) -> NTSTATUS {
        let HubDevice: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Hub);
        let Controller: *mut UcxController = (*HubDevice).m_Controller;
        let mut Init: UcxUsbDeviceInit = core::mem::zeroed();
        let mut Status: NTSTATUS;

        PAGED_CODE!();
        NT_ASSERT!((*HubDevice).IsHub() != 0);

        RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as *mut core::ffi::c_void, core::mem::size_of::<UcxUsbDeviceInit>());
        Init.ParentHub = Hub;
        Init.HubDeviceContext = (*Info).HubDeviceContext;
        Init.Info.Size = core::mem::size_of::<UCXUSBDEVICE_INFO>() as ULONG;
        Init.Info.DeviceSpeed = (*Info).DeviceSpeed;

        Status = UcxBuildPortPath(HubDevice, (*Info).PortNumber, core::ptr::addr_of_mut!(Init.Info));
        if !NT_SUCCESS!(Status) {
            *UsbDevice = core::ptr::null_mut();
            return Status;
        }

        if (*Controller).BlockReset() == 0 {
            Status = STATUS_NO_SUCH_DEVICE;
            DPRINT1!("Hub %p port %lu device add during controller reset 0x%lx\n", Hub, (*Info).PortNumber, Status);
        } else {
            Status = (((*Controller).m_Config.EvtControllerUsbDeviceAdd).unwrap_unchecked())((*Controller).m_Handle, core::ptr::addr_of_mut!(Init.Info), core::ptr::addr_of_mut!(Init));
            (*Controller).UnblockReset();

            if !NT_SUCCESS!(Status) {
                DPRINT1!("Hub %p port %lu HCD device add failed 0x%lx\n", Hub, (*Info).PortNumber, Status);
            }
        }

        if NT_SUCCESS!(Status) {
            *UsbDevice = Init.Created;
            return Status;
        }

        *UsbDevice = core::ptr::null_mut();
        if !Init.Created.is_null() {
            (*UcxUsbDevice::FromHandle(Init.Created)).DeleteFromHub();
        }

        return Status;
    }
    pub unsafe fn DeleteFromHub(&mut self) {
        let this_: *mut Self = self;
        let mut Stale: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();

        PAGED_CODE!();

        DPRINT!("UsbDevice %p deleted by the hub\n", (*this_).m_Handle);

        UcxDropLeakedUsbdHandles(this_);

        /* Endpoints still alive skip the stale stage from here on */
        (*this_).m_PendingDelete = TRUE;

        InitializeListHead(core::ptr::addr_of_mut!(Stale));
        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(
                core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock),
            );

            if (IsListEmpty(core::ptr::addr_of_mut!((*this_).m_StaleEndpointList))) == 0 {
                /* Move the whole stale list over in one step */
                Stale.Flink = (*this_).m_StaleEndpointList.Flink;
                Stale.Blink = (*this_).m_StaleEndpointList.Blink;
                (*Stale.Flink).Blink = core::ptr::addr_of_mut!(Stale);
                (*Stale.Blink).Flink = core::ptr::addr_of_mut!(Stale);
                InitializeListHead(core::ptr::addr_of_mut!((*this_).m_StaleEndpointList));
            }
        }

        while (IsListEmpty(core::ptr::addr_of_mut!(Stale))) == 0 {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(Stale));
            UcxClearListEntry(Entry);

            Endpoint = (Entry as *mut u8)
                .sub(core::mem::offset_of!(UcxEndpoint, m_DeviceLink))
                as *mut UcxEndpoint;
            (*Endpoint).Post(EpEvent_StaleReplaced);
        }

        WdfObjectDelete(((*this_).m_Handle).cast());
    }
    pub unsafe fn DisconnectPort(&mut self, PortNumber: ULONG) {
        let this_: *mut Self = self;
        let mut Endpoints: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Child: *mut UcxUsbDevice = core::ptr::null_mut();
        let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();

        InitializeListHead(core::ptr::addr_of_mut!(Endpoints));

        DPRINT!(
            b"Hub %p disconnect on port %lu\n\0".as_ptr() as *const i8,
            (*this_).m_Handle,
            PortNumber,
        );

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(
                core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock),
            );

            if PortNumber == 0 {
                (*this_).WalkSubtree(
                    Some(UcxDisconnectVisitor),
                    core::ptr::addr_of_mut!(Endpoints) as PVOID,
                    FALSE,
                );
            } else {
                /* A new enumeration may already sit on the port beside the old device */
                Entry = (*this_).m_ChildList.Flink;
                while Entry != core::ptr::addr_of_mut!((*this_).m_ChildList) {
                    Child = CONTAINING_RECORD!(Entry, UcxUsbDevice, m_ChildLink);
                    let Path: *const USB_DEVICE_PORT_PATH =
                        core::ptr::addr_of!((*Child).m_Info.PortPath);

                    if (*Path).PortPath[((*Path).PortPathDepth - 1) as usize]
                        == PortNumber
                    {
                        (*Child).WalkSubtree(
                            Some(UcxDisconnectVisitor),
                            core::ptr::addr_of_mut!(Endpoints) as PVOID,
                            FALSE,
                        );
                    }

                    Entry = (*Entry).Flink;
                }
            }
            let _ = &mut Guard;
        }

        while ((IsListEmpty(core::ptr::addr_of_mut!(Endpoints))) == 0) {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(Endpoints));
            UcxClearListEntry(Entry);
            Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DisconnectLink);

            /* Root hub endpoints have no machine */
            if (*Endpoint).HasMachine() != 0 {
                (*Endpoint).Post(EpEvent_HubDisconnect);
            }

            WdfObjectDereference(((*Endpoint).m_Handle).cast());
        }
    }
    pub unsafe fn SetPdo(&mut self, Pdo: PDEVICE_OBJECT) {
        let this_: *mut Self = self;
        NT_ASSERT!((*this_).m_Pdo.is_null());
        (*this_).m_Pdo = Pdo;
    }
    pub unsafe fn FromHandle(Handle: UCXUSBDEVICE) -> *mut UcxUsbDevice {
        UcxGetUsbDeviceContext(Handle)
    }
    pub unsafe fn InitializeAsRootHub(&mut self, Handle: UCXROOTHUB, Controller: *mut UcxController) {
        let this_: *mut Self = self;
        (*this_).m_Handle = Handle as UCXUSBDEVICE;
        (*this_).m_Controller = Controller;
        (*this_).m_Type = UCX_DEVICE_TYPE_HUB | UCX_DEVICE_TYPE_ROOT_HUB;

        /* Reported as SuperSpeed for filters that ask the controller about its speed */
        (*this_).m_Info.Size = core::mem::size_of::<UCXUSBDEVICE_INFO>() as _;
        (*this_).m_Info.DeviceSpeed = UsbSuperSpeed;

        (*this_).InitializeLists();
        (*this_).m_ChildrenMayLeavePurge = TRUE;
        (*this_).m_EndpointsMayLeavePurge = TRUE;
    }
    pub unsafe fn WalkSubtree(&mut self, Visitor: PFN_UCX_DEVICE_VISITOR, Context: PVOID, IncludeDisconnected: BOOLEAN) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY;
        let mut Child: *mut UcxUsbDevice;

        if IncludeDisconnected == 0 && (*this_).m_Disconnected != 0 {
            return;
        }

        (Visitor.unwrap_unchecked())(this_, Context);

        Entry = (*this_).m_ChildList.Flink;
        while Entry != core::ptr::addr_of_mut!((*this_).m_ChildList) {
            Child = (Entry as *mut u8).sub(core::mem::offset_of!(UcxUsbDevice, m_ChildLink)) as *mut UcxUsbDevice;
            (*Child).WalkSubtree(Visitor, Context, IncludeDisconnected);
            Entry = (*Entry).Flink;
        }
    }
    pub unsafe fn RegisterComposite(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let mut Register: PREGISTER_COMPOSITE_DEVICE = UcxRequestArgs__make_0(Request).Arg1 as PREGISTER_COMPOSITE_DEVICE;
        let mut Handles: PUSBD_FUNCTION_HANDLE;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Records: *mut UcxFunctionRecord = core::mem::zeroed();
        let mut Memory: WDFMEMORY = core::mem::zeroed();
        let mut Index: ULONG;
        let mut Status: NTSTATUS = 0;

        Handles = (*WdfRequestWdmGetIrp(Request)).AssociatedIrp.SystemBuffer as PUSBD_FUNCTION_HANDLE;

        if Register.is_null() || Handles.is_null() ||
            (*Register).Size as usize != core::mem::size_of::<REGISTER_COMPOSITE_DEVICE>() ||
            (*Register).Version != (UCX_COMPOSITE_VERSION as u16) ||
            (*Register).FunctionCount == 0 ||
            (*Register).FunctionCount > UCX_MAX_COMPOSITE_FUNCTIONS
        {
            DPRINT1!("UsbDevice %p composite register rejected, request %p\n", (*this_).m_Handle, Request);
            WdfRequestComplete(Request, STATUS_INVALID_PARAMETER);
            return;
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*this_).m_Handle).cast();

        Status = WdfMemoryCreate(
            core::ptr::addr_of_mut!(Attributes),
            NonPagedPool,
            UCX_POOL_TAG,
            (*Register).FunctionCount as usize * core::mem::size_of::<UcxFunctionRecord>(),
            core::ptr::addr_of_mut!(Memory),
            core::ptr::addr_of_mut!(Records) as *mut PVOID,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("UsbDevice %p function records allocation failed 0x%lx\n", (*this_).m_Handle, Status);
            WdfRequestComplete(Request, Status);
            return;
        }

        RtlZeroMemory!(
            Records as PVOID,
            (*Register).FunctionCount as usize * core::mem::size_of::<UcxFunctionRecord>(),
        );

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock));

            if !(*this_).m_FunctionsMemory.is_null() {
                Status = STATUS_INVALID_DEVICE_STATE;
            } else {
                (*this_).m_FunctionCount = (*Register).FunctionCount;
                (*this_).m_Functions = Records;
                (*this_).m_FunctionsMemory = Memory;
            }
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("UsbDevice %p is already registered as composite\n", (*this_).m_Handle);
            WdfObjectDelete((Memory).cast());
            WdfRequestComplete(Request, Status);
            return;
        }

        /* The output length is not checked */
        Index = 0;
        while Index < (*Register).FunctionCount {
            (*Records.add(Index as usize)).Index = Index;
            (*Records.add(Index as usize)).Device = this_;
            *Handles.add(Index as usize) =
                core::ptr::addr_of_mut!(*Records.add(Index as usize)) as USBD_FUNCTION_HANDLE;
            Index += 1;
        }

        WdfRequestComplete(Request, STATUS_SUCCESS);
    }
    pub unsafe fn UnregisterComposite(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let mut Memory: WDFMEMORY = core::ptr::null_mut();

        {
            let Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock));

            if !(*this_).m_FunctionsMemory.is_null() {
                Memory = (*this_).m_FunctionsMemory;
                (*this_).m_FunctionsMemory = core::ptr::null_mut();
                (*this_).m_Functions = core::ptr::null_mut();
                (*this_).m_FunctionCount = 0;
            }
        }

        if Memory.is_null() {
            DPRINT1!("UsbDevice %p composite unregister without a registration\n", (*this_).m_Handle);
            WdfRequestComplete(Request, STATUS_INVALID_DEVICE_STATE);
            return;
        }

        WdfObjectDelete((Memory).cast());
        WdfRequestComplete(Request, STATUS_SUCCESS);
    }
    pub unsafe fn SetFunctionData(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let mut Data: PUCXHUB_FUNCTION_DATA;

        Data = (*WdfRequestWdmGetIrp(Request)).AssociatedIrp.SystemBuffer as PUCXHUB_FUNCTION_DATA;

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock));

            (*((*Data).FunctionHandle as *mut UcxFunctionRecord)).ClientPdo = (*Data).PhysicalDeviceObject;
        }

        WdfRequestComplete(Request, STATUS_SUCCESS);
    }
    pub unsafe fn RequestRemoteWakeNotification(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let mut Params: PREQUEST_REMOTE_WAKE_NOTIFICATION;
        let mut Slot: *mut UcxRemoteWakeSlot;
        let mut Status: NTSTATUS = 0;
        let mut OldIrql: KIRQL = 0;

        Params = UcxRequestArgs__make_0(Request).Arg1 as PREQUEST_REMOTE_WAKE_NOTIFICATION;
        if Params.is_null() {
            DPRINT1!("UsbDevice %p remote wake request %p has no parameters\n", (*this_).m_Handle, Request);
            WdfRequestComplete(Request, STATUS_INVALID_PARAMETER);
            return;
        }

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), core::ptr::addr_of_mut!(OldIrql));

        if ((*this_).m_Functions.is_null()) != ((*Params).UsbdFunctionHandle.is_null()) {
            Status = STATUS_INVALID_PARAMETER;
        } else {
            Slot = if (*this_).m_Functions.is_null() {
                core::ptr::addr_of_mut!((*this_).m_RemoteWake)
            } else {
                core::ptr::addr_of_mut!(
                    (*((*Params).UsbdFunctionHandle as *mut UcxFunctionRecord)).Wake
                )
            };

            if !(*Slot).Request.is_null() {
                Status = STATUS_INVALID_DEVICE_STATE;
            } else {
                Status = WdfRequestMarkCancelableEx(Request, Some(UcxUsbDevice::EvtRemoteWakeCancel));
                if NT_SUCCESS!(Status) {
                    (*Slot).Request = Request;
                    (*Slot).Params = Params;
                }
            }
        }

        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock), OldIrql);

        if !NT_SUCCESS!(Status) {
            DPRINT1!("UsbDevice %p remote wake request %p failed 0x%lx\n", (*this_).m_Handle, Request, Status);
            WdfRequestComplete(Request, Status);
        }
    }
    pub unsafe fn EnableForwardProgress(&mut self, Info: PUCXHUB_FORWARD_PROGRESS_INFO) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ControlSize: ULONG = (*Info).ControlPipeMaxTransferSize;
        let DefaultPipe: *mut UcxPipe = (*this_).m_DefaultPipe;
        let mut Enable: PFN_UCX_HCD_ENDPOINT_ENABLE_FORWARD_PROGRESS;
        let mut Pipe: *mut UcxPipe;
        let mut Index: ULONG;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        if ControlSize > UCX_MAX_FORWARD_PROGRESS_SIZE {
            DPRINT1!("UsbDevice %p control forward progress size %lu too large\n", (*this_).m_Handle, ControlSize);
            return STATUS_INVALID_PARAMETER;
        }

        if ControlSize != 0 && (*DefaultPipe).ReservedIoActive != 0 {
            DPRINT1!("UsbDevice %p control pipe forward progress already enabled\n", (*this_).m_Handle);
            return STATUS_INVALID_PARAMETER;
        }

        Index = 0;
        while Index < (*Info).NumberOfPipes {
            Pipe = UcxPipe::FromHandle((*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).PipeHandle);

            if UcxIsValidForwardProgressSize((*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).ReservedTransferLimit) == 0 ||
                (*Pipe).ReservedIoActive != 0
            {
                DPRINT1!("UsbDevice %p pipe %lu bad forward progress size %lu or already enabled\n",
                        (*this_).m_Handle, Index, (*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).ReservedTransferLimit);
                return STATUS_INVALID_PARAMETER;
            }
            Index += 1;
        }

        /* The control pipe keeps resources it already got if they are big enough */
        if ControlSize != 0 &&
            !((*DefaultPipe).ForwardProgressAllocatedByHcd != 0 &&
              (*DefaultPipe).ReservedIoMaxBytes >= ControlSize)
        {
            Enable = (*(*this_).m_DefaultEndpoint).m_Callbacks.EnableForwardProgress;
            if Enable.is_none() {
                DPRINT1!("UsbDevice %p HCD has no forward progress callback for the control pipe\n", (*this_).m_Handle);
                return STATUS_NOT_SUPPORTED;
            }

            Status = (Enable.unwrap_unchecked())((*(*this_).m_DefaultEndpoint).m_Handle, ControlSize);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("UsbDevice %p control pipe forward progress failed 0x%lx\n", (*this_).m_Handle, Status);
                return Status;
            }

            (*DefaultPipe).ForwardProgressAllocatedByHcd = TRUE;
            (*DefaultPipe).ReservedIoMaxBytes = ControlSize;
        }

        Index = 0;
        while Index < (*Info).NumberOfPipes {
            Pipe = UcxPipe::FromHandle((*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).PipeHandle);

            Enable = (*(*Pipe).Endpoint).m_Callbacks.EnableForwardProgress;
            if Enable.is_none() {
                DPRINT1!("Endpoint %p HCD has no forward progress callback\n", (*(*Pipe).Endpoint).m_Handle);
                return STATUS_NOT_SUPPORTED;
            }

            Status = (Enable.unwrap_unchecked())((*(*Pipe).Endpoint).m_Handle, (*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).ReservedTransferLimit);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Endpoint %p forward progress failed 0x%lx\n", (*(*Pipe).Endpoint).m_Handle, Status);
                return Status;
            }

            (*Pipe).ForwardProgressAllocatedByHcd = TRUE;
            (*Pipe).ReservedIoMaxBytes = (*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).ReservedTransferLimit;
            Index += 1;
        }

        /* Only marked once every pipe got its resources */
        if ControlSize != 0 {
            (*DefaultPipe).ReservedIoActive = TRUE;
        }

        Index = 0;
        while Index < (*Info).NumberOfPipes {
            (*UcxPipe::FromHandle((*core::ptr::addr_of!((*Info).Pipes[0]).add(Index as usize)).PipeHandle)).ReservedIoActive = TRUE;
            Index += 1;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn TrackStaleHandles(&mut self) {
        let this_: *mut Self = self;
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();

        let mut Topology = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock));

        KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*this_).m_TrackingLock));
        if (*this_).m_StalePipeIoAllowed == 0 {
            Entry = (*this_).m_EndpointList.Flink;
            while Entry != core::ptr::addr_of_mut!((*this_).m_EndpointList) {
                Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);
                InsertTailList(
                    core::ptr::addr_of_mut!((*this_).m_TrackingList),
                    core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink),
                );
                Entry = (*Entry).Flink;
            }
            (*this_).m_StalePipeIoAllowed = TRUE;
        }
        KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*this_).m_TrackingLock));
    }
    pub unsafe fn ReportNoPingResponseIfPending(&mut self) {
        let this_: *mut Self = self;
        let Parent: *mut UcxUsbDevice = (*this_).m_ParentHub;

        if InterlockedExchange(core::ptr::addr_of_mut!((*this_).m_PendingNoPingResponse), 0) != 1 {
            return;
        }

        if !Parent.is_null() {
            if let Some(cb) = (*Parent).m_HubNoPingResponse {
                cb((*Parent).m_HubContext, (*this_).m_HubDeviceContext);
            }
        }
    }
    pub unsafe fn InitializeLists(&mut self) {
        let this_: *mut Self = self;
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_ChildList));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_ChildLink));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_EndpointList));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_StaleEndpointList));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_TrackingLock));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_TrackingList));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_RemoteWakeLock));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_UsbdHandleLock));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_UsbdHandleList));
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let Device: *mut UcxUsbDevice = UcxGetUsbDeviceContext(Object);

        /* Creation failed before the context was set up */
        if (*Device).m_Handle.is_null() {
            return;
        }

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(
                (*(*Device).m_Controller).m_TopologyLock
            ));

            if UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Device).m_ChildLink)) != 0 {
                RemoveEntryList(core::ptr::addr_of_mut!((*Device).m_ChildLink));
                UcxClearListEntry(core::ptr::addr_of_mut!((*Device).m_ChildLink));
                (*(*Device).m_Controller).m_ChildDeviceCount -= 1;
            }
        }

        WdfObjectDereference(((*(*Device).m_ParentHub).m_Handle).cast());
    }
    pub unsafe extern "system" fn EvtRemoteWakeCancel(Request: WDFREQUEST) {
        let mut Args: UcxRequestArgs = UcxRequestArgs__make_0(Request);
        let mut Params: PREQUEST_REMOTE_WAKE_NOTIFICATION = Args.Arg1 as PREQUEST_REMOTE_WAKE_NOTIFICATION;
        let mut Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Args.Arg2 as UCXUSBDEVICE);
        let mut Slot: *mut UcxRemoteWakeSlot;

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_RemoteWakeLock));

            if (*Params).UsbdFunctionHandle == core::ptr::null_mut() {
                Slot = core::ptr::addr_of_mut!((*Device).m_RemoteWake);
            } else {
                /* The client may have unregistered the functions already */
                Slot = if (*Device).m_Functions != core::ptr::null_mut() {
                    core::ptr::addr_of_mut!(
                        (*((*Params).UsbdFunctionHandle as *mut UcxFunctionRecord)).Wake
                    )
                } else {
                    core::ptr::null_mut()
                };
            }

            if Slot != core::ptr::null_mut() {
                (*Slot).Request = core::ptr::null_mut();
                (*Slot).Params = core::ptr::null_mut();
            }
        }

        DPRINT!("UsbDevice %p remote wake request %p canceled\n", (*Device).m_Handle, Request);
        WdfRequestComplete(Request, STATUS_CANCELLED);
    }
}
