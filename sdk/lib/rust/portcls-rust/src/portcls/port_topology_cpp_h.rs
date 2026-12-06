use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::dispatcher_cpp_h::NewDispatchObject;
use crate::portcls::drm_port_cpp_h::NewIDrmPort;
use crate::portcls::connection_cpp_h::NewIUnregisterPhysicalConnection;
use crate::portcls::unregister_cpp_h::NewIUnregisterSubdevice;
use crate::portcls::version_cpp_h::NewPortClsVersion;
use crate::portcls::filter_topology_cpp_h::NewPortFilterTopology;
use ntkrnl_sys::ddk::{ACCESS_MASK, DEVICE_REGISTRY_PROPERTY, GUID, HRESULT, IID, IoGetDeviceProperty, PDEVICE_OBJECT, PIRP, POBJECT_ATTRIBUTES, POWER_STATE, RtlFreeUnicodeString, RtlInitUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut InterfaceGuids: [GUID; 2] = [
    GUID {
        Data1: 0x6994AD04,
        Data2: 0x93EF,
        Data3: 0x11D0,
        Data4: [0xA3, 0xCC, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    GUID {
        Data1: 0xDDA54A40,
        Data2: 0x1E4C,
        Data3: 0x11D1,
        Data4: [0xA0, 0x50, 0x40, 0x57, 0x05, 0xC1, 0x00, 0x00],
    },
];















#[no_mangle]
pub unsafe extern "system" fn PcCreatePinDispatch(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut Filter: *mut IIrpTarget;
    let mut Pin: *mut IIrpTarget = core::ptr::null_mut();
    let mut CreateItem: PKSOBJECT_CREATE_ITEM;

    // access the create item
    CreateItem = KSCREATE_ITEM_IRP_STORAGE!(Irp);
    // sanity check
    PC_ASSERT!(CreateItem);

    DPRINT!(
        "PcCreatePinDispatch called DeviceObject %p %S Name\n",
        DeviceObject,
        (*CreateItem).ObjectClass.Buffer,
    );

    Filter = (*CreateItem).Context as *mut IIrpTarget;

    // sanity checks
    PC_ASSERT!(Filter != core::ptr::null_mut());
    PC_ASSERT_IRQL!((PASSIVE_LEVEL as u8));

    Status = (*Filter).NewIrpTarget(
        core::ptr::addr_of_mut!(Pin),
        (KSSTRING_Pin).as_ptr(),
        core::ptr::null_mut(),
        NonPagedPool,
        DeviceObject,
        Irp,
        core::ptr::null_mut(),
    );

    DPRINT!("PcCreatePinDispatch Status %x\n", Status);

    if NT_SUCCESS!(Status) {
        // create the dispatch object
        // FIXME need create item for clock
        Status = NewDispatchObject(Irp, Pin, 0, core::ptr::null_mut());
        DPRINT!("Pin %p\n", Pin);
    }

    DPRINT!("CreatePinWorkerRoutine completing irp %p\n", Irp);
    // save status in irp
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    // complete the request
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn PcCreateItemDispatch(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut SubDevice: *mut ISubdevice = core::ptr::null_mut();
    let mut Filter: *mut IIrpTarget = core::ptr::null_mut();
    let mut CreateItem: PKSOBJECT_CREATE_ITEM = core::ptr::null_mut();
    let mut PinCreateItem: PKSOBJECT_CREATE_ITEM = core::ptr::null_mut();

    // access the create item
    CreateItem = KSCREATE_ITEM_IRP_STORAGE!(Irp);

    DPRINT!("PcCreateItemDispatch called DeviceObject %p %S Name\n", DeviceObject, (*CreateItem).ObjectClass.Buffer);

    // get the subdevice
    SubDevice = (*CreateItem).Context as *mut ISubdevice;

    // sanity checks
    PC_ASSERT!(!SubDevice.is_null());

    // get filter object
    Status = (*SubDevice).NewIrpTarget(
        core::ptr::addr_of_mut!(Filter),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        NonPagedPool,
        DeviceObject,
        Irp,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT!("Failed to get filter object\n");
        (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return Status;
    }

    // allocate pin create item
    PinCreateItem = AllocateItem(
        NonPagedPool,
        (core::mem::size_of::<KSOBJECT_CREATE_ITEM>()) as SIZE_T,
        TAG_PORTCLASS,
    ) as PKSOBJECT_CREATE_ITEM;
    if PinCreateItem.is_null() {
        // not enough memory
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INSUFFICIENT_RESOURCES;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // initialize pin create item
    (*PinCreateItem).Context = Filter as *mut core::ffi::c_void;
    (*PinCreateItem).Create = Some(PcCreatePinDispatch);
    RtlInitUnicodeString(core::ptr::addr_of_mut!((*PinCreateItem).ObjectClass), (KSSTRING_Pin).as_ptr());
    // FIXME copy security descriptor

    // now allocate a dispatch object
    Status = NewDispatchObject(Irp, Filter, 1, PinCreateItem);

    // complete request
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn NewPortTopology(OutPort: *mut PPORT) -> NTSTATUS {
    let mut This: *mut CPortTopology;
    let mut Status: NTSTATUS;

    This = CPortTopology__new_in_0((crate::portcls::miniport_cpp_h::cxx_operator_new(core::mem::size_of::<CPortTopology>(), (NonPagedPool) as _, (TAG_PORTCLASS) as _)) as *mut CPortTopology, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IPort, OutPort as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortTopology__delete(This);
    }

    DPRINT!("NewPortTopology %p Status %x\n", *OutPort, Status);
    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn GetTopologyMiniport(Port: PPORTTOPOLOGY) -> PMINIPORTTOPOLOGY {
    let this_: *mut CPortTopology = Port as *mut CPortTopology;
    return (*this_).m_pMiniport;
}

impl CPortTopology {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        DPRINT!("IPortTopology_fnQueryInterface\n");

        if IsEqualGUIDAligned(refiid, &IID_IPortTopology)
            || IsEqualGUIDAligned(refiid, &IID_IPort)
            || IsEqualGUIDAligned(refiid, &IID_IUnknown)
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        } else if IsEqualGUIDAligned(refiid, &IID_IPortEvents) {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        } else if IsEqualGUIDAligned(refiid, &IID_ISubdevice) {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        } else if IsEqualGUIDAligned(refiid, &IID_IPortClsVersion) {
            return NewPortClsVersion(Output as *mut PPORTCLSVERSION);
        } else if IsEqualGUIDAligned(refiid, &IID_IDrmPort)
            || IsEqualGUIDAligned(refiid, &IID_IDrmPort2)
        {
            return NewIDrmPort(Output as *mut PDRMPORT2);
        } else if IsEqualGUIDAligned(refiid, &IID_IUnregisterSubdevice) {
            return NewIUnregisterSubdevice(Output as *mut PUNREGISTERSUBDEVICE);
        } else if IsEqualGUIDAligned(refiid, &IID_IUnregisterPhysicalConnection) {
            return NewIUnregisterPhysicalConnection(Output as *mut PUNREGISTERPHYSICALCONNECTION);
        }

        if RtlStringFromGUID(refiid, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS {
            DPRINT1!("IPortTopology_fnQueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, UnknownMiniport: PUNKNOWN, UnknownAdapter: PUNKNOWN, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Miniport: *mut IMiniportTopology = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        DPRINT!("IPortTopology_fnInit entered This %p DeviceObject %p Irp %p UnknownMiniport %p UnknownAdapter %p ResourceList %p\n",
                this_, DeviceObject, Irp, UnknownMiniport, UnknownAdapter, ResourceList);

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized != 0 {
            DPRINT!("IPortTopology_Init called again\n");
            return STATUS_SUCCESS;
        }

        Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportTopology, &mut Miniport as *mut _ as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortTopology_Init called with invalid IMiniport adapter\n");
            return STATUS_INVALID_PARAMETER;
        }

        // Initialize port object
        (*this_).m_pMiniport = Miniport;
        (*this_).m_pDeviceObject = DeviceObject;
        (*this_).m_bInitialized = (TRUE as i32);

        // now initialize the miniport driver
        Status = (*Miniport).Init(UnknownAdapter, ResourceList, core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTTOPOLOGY);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortTopology_Init failed with %x\n", Status);
            (*this_).m_bInitialized = (FALSE as i32);
            (*Miniport).Release();
            return Status;
        }

        // get the miniport device descriptor
        Status = (*Miniport).GetDescription(core::ptr::addr_of_mut!((*this_).m_pDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("failed to get description\n");
            (*Miniport).Release();
            (*this_).m_bInitialized = (FALSE as i32);
            return Status;
        }

        // create the subdevice descriptor
        Status = PcCreateSubdeviceDescriptor(core::ptr::addr_of_mut!((*this_).m_SubDeviceDescriptor),
                                             2,
                                             (InterfaceGuids).as_mut_ptr(),
                                             0,
                                             core::ptr::null_mut(),
                                             2,
                                             (TopologyPropertySet).as_mut_ptr(),
                                             0,
                                             0,
                                             0,
                                             core::ptr::null_mut(),
                                             0,
                                             core::ptr::null_mut(),
                                             (*this_).m_pDescriptor);

        DPRINT!("IPortTopology_fnInit success\n");
        if NT_SUCCESS!(Status) {
            // store for node property requests
            (*(*this_).m_SubDeviceDescriptor).UnknownMiniport = UnknownMiniport;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDeviceProperty(&mut self, DeviceRegistryProperty: DEVICE_REGISTRY_PROPERTY, BufferLength: ULONG, PropertyBuffer: PVOID, ReturnLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortTopology_fnNewRegistryKey called w/o initialized\n");
            return STATUS_UNSUCCESSFUL;
        }

        return IoGetDeviceProperty((*this_).m_pDeviceObject, DeviceRegistryProperty, BufferLength, PropertyBuffer, ReturnLength);
    }
    pub unsafe fn NewRegistryKey(&mut self, OutRegistryKey: *mut PREGISTRYKEY, OuterUnknown: PUNKNOWN, RegistryKeyType: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortTopology_fnNewRegistryKey called w/o initialized\n");
            return STATUS_UNSUCCESSFUL;
        }
        return PcNewRegistryKey(OutRegistryKey,
                                OuterUnknown,
                                RegistryKeyType,
                                DesiredAccess,
                                ((*this_).m_pDeviceObject).cast(),
                                (core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut ISubdevice).cast(),
                                ObjectAttributes,
                                CreateOptions,
                                Disposition);
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Filter: *mut IPortFilterTopology = core::ptr::null_mut();

        // is there already an instance of the filter
        if !(*this_).m_Filter.is_null() {
            // it is, let's return the result
            *OutTarget = (*this_).m_Filter as *mut IIrpTarget;

            // increment reference
            (*(*this_).m_Filter).AddRef();
            return STATUS_SUCCESS;
        }

        // create new instance of filter
        Status = NewPortFilterTopology(core::ptr::addr_of_mut!(Filter));
        if !NT_SUCCESS!(Status) {
            // not enough memory
            return Status;
        }

        // initialize the filter
        Status = (*Filter).Init(core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IPortTopology);
        if !NT_SUCCESS!(Status) {
            // destroy filter
            (*Filter).Release();
            // return status
            return Status;
        }

        // store result
        *OutTarget = Filter as *mut IIrpTarget;
        // store for later re-use
        (*this_).m_Filter = Filter;
        // return status
        return Status;
    }
    pub unsafe fn ReleaseChildren(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("ISubDevice_fnReleaseChildren\n");

        // release the filter
        (*(*this_).m_Filter).Release();

        // release the miniport
        DPRINT!("Refs %u\n", (*(*this_).m_pMiniport).Release());

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDescriptor(&mut self, Descriptor: *mut *mut SUBDEVICE_DESCRIPTOR) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("ISubDevice_GetDescriptor this %p Descp %p\n", this_, (*this_).m_SubDeviceDescriptor);
        *Descriptor = (*this_).m_SubDeviceDescriptor;
        return STATUS_SUCCESS;
    }
    pub unsafe fn DataRangeIntersection(&mut self, PinId: ULONG, DataRange: PKSDATARANGE, MatchingDataRange: PKSDATARANGE, OutputBufferLength: ULONG, ResultantFormat: PVOID, ResultantFormatLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("ISubDevice_DataRangeIntersection this %p\n", this_);

        if !(*this_).m_pMiniport.is_null() {
            return (*(*this_).m_pMiniport).DataRangeIntersection(PinId, DataRange, MatchingDataRange, OutputBufferLength, ResultantFormat, ResultantFormatLength);
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn PowerChangeNotify(&mut self, PowerState: POWER_STATE) -> NTSTATUS {
        let this_: *mut Self = self;
        if !(*this_).m_pPowerNotify.is_null() {
            (*(*this_).m_pPowerNotify).PowerChangeNotify(PowerState);
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn PinCount(&mut self, PinId: ULONG, FilterNecessary: PULONG, FilterCurrent: PULONG, FilterPossible: PULONG, GlobalCurrent: PULONG, GlobalPossible: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        if !(*this_).m_pPinCount.is_null()
        {
           (*(*this_).m_pPinCount).PinCount(PinId, FilterNecessary, FilterCurrent, FilterPossible, GlobalCurrent, GlobalPossible);
           return STATUS_SUCCESS;
        }

        // FIXME
         // scan filter descriptor

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn AddEventToEventList(&mut self, EventEntry: PKSEVENT_ENTRY,
    ) {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
    }
    pub unsafe fn GenerateEventList(&mut self, Set: *mut GUID,
        EventId: ULONG,
        PinEvent: BOOL,
        PinId: ULONG,
        NodeEvent: BOOL,
        NodeId: ULONG,
    ) {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
