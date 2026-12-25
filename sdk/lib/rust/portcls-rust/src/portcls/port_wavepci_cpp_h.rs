use crate::prelude::*;
use crate::portcls::drm_port_cpp_h::NewIDrmPort;
use crate::portcls::connection_cpp_h::NewIUnregisterPhysicalConnection;
use crate::portcls::unregister_cpp_h::NewIUnregisterSubdevice;
use crate::portcls::version_cpp_h::NewPortClsVersion;
use crate::portcls::filter_wavepci_cpp_h::NewPortFilterWavePci;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{ACCESS_MASK, DEVICE_DESCRIPTION, DEVICE_REGISTRY_PROPERTY, GUID, HRESULT, IID, IoGetDeviceProperty, PDEVICE_OBJECT, PIRP, POBJECT_ATTRIBUTES, POWER_STATE, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut InterfaceGuids: [GUID; 3] = [
    // KS_CATEGORY_AUDIO
    GUID {
        Data1: 0x6994AD04,
        Data2: 0x93EF,
        Data3: 0x11D0,
        Data4: [0xA3, 0xCC, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    // KSCATEGORY_RENDER
    GUID {
        Data1: 0x65E8773E,
        Data2: 0x8F56,
        Data3: 0x11D0,
        Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    // KSCATEGORY_CAPTURE
    GUID {
        Data1: 0x65E8773D,
        Data2: 0x8F56,
        Data3: 0x11D0,
        Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
];


















#[no_mangle]
pub unsafe extern "C" fn NewPortWavePci(OutPort: *mut PPORT) -> NTSTATUS {
    let mut Port: *mut CPortWavePci;
    let mut Status: NTSTATUS;

    Port = CPortWavePci__new_in_0((cxx_operator_new(core::mem::size_of::<CPortWavePci>(), NonPagedPool, TAG_PORTCLASS)) as *mut CPortWavePci, core::ptr::null_mut());
    if Port.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*Port).QueryInterface(&IID_IPort, OutPort as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortWavePci__delete(Port);
    }

    DPRINT!("NewPortWavePci %p Status %u\n", Port, Status);
    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceObjectFromPortWavePci(iface: *mut IPortWavePci) -> PDEVICE_OBJECT {
    let This: *mut CPortWavePci = iface as *mut CPortWavePci;
    return (*This).m_pDeviceObject;
}

#[no_mangle]
pub unsafe extern "C" fn GetWavePciMiniport(this_: *mut CPortWavePci) -> PMINIPORTWAVEPCI {
    let This: *mut CPortWavePci = this_;
    return (*This).m_Miniport;
}

impl CPortWavePci {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        DPRINT!("IPortWavePci_fnQueryInterface entered\n");

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortWavePci)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPort)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVEPCI as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IServiceSink)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base3) as PSERVICESINK as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortEvents)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base1) as PPORTEVENTS as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_ISubdevice)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base2) as PSUBDEVICE as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort)) != false ||
                 IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort2)) != false
        {
            return NewIDrmPort(Output as *mut PDRMPORT2);
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortClsVersion)) != false
        {
            return NewPortClsVersion(Output as *mut PPORTCLSVERSION);
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterSubdevice)) != false
        {
            return NewIUnregisterSubdevice(Output as *mut PUNREGISTERSUBDEVICE);
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterPhysicalConnection)) != false
        {
            return NewIUnregisterPhysicalConnection(Output as *mut PUNREGISTERPHYSICALCONNECTION);
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT!("IPortWavePci_fnQueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, UnknownMiniport: PUNKNOWN, UnknownAdapter: PUNKNOWN, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Miniport: *mut IMiniportWavePci = core::ptr::null_mut();
        let mut ServiceGroup: PSERVICEGROUP = core::ptr::null_mut();
        let mut Status: NTSTATUS;
        let mut PinCount: PPINCOUNT = core::ptr::null_mut();
        let mut PowerNotify: PPOWERNOTIFY = core::ptr::null_mut();

        DPRINT!("IPortWavePci_fnInit entered with This %p, DeviceObject %p Irp %p UnknownMiniport %p, UnknownAdapter %p ResourceList %p\n",
                this_, DeviceObject, Irp, UnknownMiniport, UnknownAdapter, ResourceList);
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportWavePci, core::ptr::addr_of_mut!(Miniport) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortWavePci_fnInit called with invalid IMiniport adapter\n");
            return STATUS_INVALID_PARAMETER;
        }

        // Initialize port object
        (*this_).m_Miniport = Miniport;
        (*this_).m_pDeviceObject = DeviceObject;

        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_EventList));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_EventListLock));

        // increment reference on miniport adapter
        (*Miniport).AddRef();

        Status = (*Miniport).Init(UnknownAdapter, ResourceList, core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVEPCI, core::ptr::addr_of_mut!(ServiceGroup));
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortWavePci_fnInit failed with %x\n", Status);

            // release reference on miniport adapter
            (*Miniport).Release();
            return Status;
        }

        // check if the miniport adapter provides a valid device descriptor
        Status = (*Miniport).GetDescription(core::ptr::addr_of_mut!((*this_).m_pDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("failed to get description\n");
            (*Miniport).Release();
            return Status;
        }

        // create the subdevice descriptor
        Status = PcCreateSubdeviceDescriptor(core::ptr::addr_of_mut!((*this_).m_SubDeviceDescriptor),
                                             3,
                                             (InterfaceGuids).as_mut_ptr(),
                                             0,
                                             core::ptr::null_mut(),
                                             2,
                                             (WavePciPropertySet).as_mut_ptr(),
                                             0,
                                             0,
                                             0,
                                             core::ptr::null_mut(),
                                             0,
                                             core::ptr::null_mut(),
                                             (*this_).m_pDescriptor);

        if !NT_SUCCESS!(Status) {
            DPRINT!("PcCreateSubdeviceDescriptor failed with %x\n", Status);
            (*Miniport).Release();
            return Status;
        }

        // did we get a service group
        if !ServiceGroup.is_null() {
            // store service group in context
            (*this_).m_ServiceGroup = ServiceGroup;

            // add ourselves to service group which is called when miniport receives an isr
            (*(*this_).m_ServiceGroup).AddMember(core::ptr::addr_of_mut!((*this_).__base0.__base3) as PSERVICESINK);

            // increment reference on service group
            (*(*this_).m_ServiceGroup).AddRef();
        }

        // store for node property requests
        (*(*this_).m_SubDeviceDescriptor).UnknownMiniport = UnknownMiniport;

        // check if it supports IPinCount interface
        Status = (*UnknownMiniport).QueryInterface(&IID_IPinCount, core::ptr::addr_of_mut!(PinCount) as *mut PVOID);
        if NT_SUCCESS!(Status) {
            // store IPinCount interface
            (*this_).m_pPinCount = PinCount;
        }

        // does the Miniport adapter support IPowerNotify interface*/
        Status = (*UnknownMiniport).QueryInterface(&IID_IPowerNotify, core::ptr::addr_of_mut!(PowerNotify) as *mut PVOID);
        if NT_SUCCESS!(Status) {
            // store reference
            (*this_).m_pPowerNotify = PowerNotify;
        }

        DPRINT!("IPortWavePci_Init successfully initialized\n");
        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDeviceProperty(&mut self, DeviceRegistryProperty: DEVICE_REGISTRY_PROPERTY, BufferLength: ULONG, PropertyBuffer: PVOID, ReturnLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("IPortWavePci_fnGetDeviceProperty entered\n");
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        return IoGetDeviceProperty((*this_).m_pDeviceObject, DeviceRegistryProperty, BufferLength, PropertyBuffer, ReturnLength);
    }
    pub unsafe fn NewRegistryKey(&mut self, OutRegistryKey: *mut PREGISTRYKEY, OuterUnknown: PUNKNOWN, RegistryKeyType: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("IPortWavePci_fnNewRegistryKey entered\n");
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        return PcNewRegistryKey(OutRegistryKey,
                                OuterUnknown,
                                RegistryKeyType,
                                DesiredAccess,
                                ((*this_).m_pDeviceObject).cast(),
                                (core::ptr::addr_of_mut!((*this_).__base0.__base2) as *mut ISubdevice).cast(),
                                ObjectAttributes,
                                CreateOptions,
                                Disposition);
    }
    pub unsafe fn Notify(&mut self, ServiceGroup: PSERVICEGROUP) {
        let this_: *mut Self = self;
        //DPRINT("IPortWavePci_fnNotify entered %p, ServiceGroup %p\n", This, ServiceGroup);

        if !ServiceGroup.is_null() {
            (*ServiceGroup).RequestService();
        }
    }
    pub unsafe fn NewMasterDmaChannel(&mut self, DmaChannel: *mut PDMACHANNEL, OuterUnknown: PUNKNOWN, PoolType: POOL_TYPE, ResourceList: PRESOURCELIST, ScatterGather: BOOLEAN, Dma32BitAddresses: BOOLEAN, Dma64BitAddresses: BOOLEAN, IgnoreCount: BOOLEAN, DmaWidth: DMA_WIDTH, DmaSpeed: DMA_SPEED, MaximumLength: ULONG, DmaPort: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut DeviceDescription: DEVICE_DESCRIPTION = core::mem::zeroed();

        DPRINT!("IPortWavePci_fnNewMasterDmaChannel This %p entered\n", this_);
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        Status = PcDmaMasterDescription(ResourceList, ScatterGather, Dma32BitAddresses, IgnoreCount, Dma64BitAddresses, DmaWidth, DmaSpeed, MaximumLength, DmaPort, core::ptr::addr_of_mut!(DeviceDescription));
        if NT_SUCCESS!(Status)
        {
            return PcNewDmaChannel(DmaChannel, OuterUnknown, PoolType, core::ptr::addr_of_mut!(DeviceDescription), (*this_).m_pDeviceObject);
        }

        return Status;
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS = 0;
        let mut Filter: *mut IPortFilterWavePci = core::ptr::null_mut();

        DPRINT!("ISubDevice_NewIrpTarget this %p\n", this_);

        if !(*this_).m_Filter.is_null() {
            *OutTarget = (*this_).m_Filter as *mut IIrpTarget;
            return STATUS_SUCCESS;
        }

        Status = NewPortFilterWavePci(core::ptr::addr_of_mut!(Filter));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*Filter).Init(core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IPortWavePci);
        if !NT_SUCCESS!(Status) {
            (*Filter).Release();
            return Status;
        }

        *OutTarget = Filter as *mut IIrpTarget;
        (*this_).m_Filter = Filter;
        return Status;
    }
    pub unsafe fn ReleaseChildren(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        STATUS_UNSUCCESSFUL
    }
    pub unsafe fn GetDescriptor(&mut self, Descriptor: *mut *mut SUBDEVICE_DESCRIPTOR) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("ISubDevice_GetDescriptor this %p\n", this_);
        *Descriptor = (*this_).m_SubDeviceDescriptor;
        return STATUS_SUCCESS;
    }
    pub unsafe fn DataRangeIntersection(&mut self, PinId: ULONG, DataRange: PKSDATARANGE, MatchingDataRange: PKSDATARANGE, OutputBufferLength: ULONG, ResultantFormat: PVOID, ResultantFormatLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("ISubDevice_DataRangeIntersection this %p\n", this_);

        if !(*this_).m_Miniport.is_null() {
            return (*(*this_).m_Miniport).DataRangeIntersection(PinId, DataRange, MatchingDataRange, OutputBufferLength, ResultantFormat, ResultantFormatLength);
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
        if !(*this_).m_pPinCount.is_null() {
            (*(*this_).m_pPinCount).PinCount(PinId, FilterNecessary, FilterCurrent, FilterPossible, GlobalCurrent, GlobalPossible);
            return STATUS_SUCCESS;
        }

        // FIXME
        // scan filter descriptor

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn AddEventToEventList(&mut self, EventEntry: PKSEVENT_ENTRY) {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = core::mem::zeroed();

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_EventListLock), core::ptr::addr_of_mut!(OldIrql));
        InsertTailList(core::ptr::addr_of_mut!((*this_).m_EventList), core::ptr::addr_of_mut!((*EventEntry).ListEntry));
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_EventListLock), OldIrql);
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
    pub unsafe fn RequestService(&mut self) {
        let this_: *mut Self = self;
        //DPRINT("IServiceSink_fnRequestService entered\n");
        if !(*this_).m_Miniport.is_null() {
            (*(*this_).m_Miniport).Service();
        }
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
