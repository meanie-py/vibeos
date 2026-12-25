use crate::prelude::*;
use crate::portcls::drm_port_cpp_h::NewIDrmPort;
use crate::portcls::connection_cpp_h::NewIUnregisterPhysicalConnection;
use crate::portcls::unregister_cpp_h::NewIUnregisterSubdevice;
use crate::portcls::version_cpp_h::NewPortClsVersion;
use crate::portcls::filter_wavecyclic_cpp_h::NewPortFilterWaveCyclic;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{ACCESS_MASK, DEVICE_DESCRIPTION, DEVICE_REGISTRY_PROPERTY, GUID, HRESULT, IID, IoGetDeviceProperty, PDEVICE_OBJECT, PIRP, POBJECT_ATTRIBUTES, POWER_STATE, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// portcls.h:818. port_wavecyclic.cpp defines its own `GUID IID_IDmaChannelSlave;` (all
// zero), shadowing the SDK's. Our CDmaChannelInit::QueryInterface rejects both values (its
// slave test is commented out as a HACK), so nothing changes for portcls's own channel; a
// miniport's DMA object that does implement IDmaChannelSlave can now answer the query, which
// the zero value never matched.
pub static mut IID_IDmaChannelSlave: GUID = GUID {
    Data1: 0x22C6AC62,
    Data2: 0x851B,
    Data3: 0x11D0,
    Data4: [0x9A, 0x7F, 0x00, 0xAA, 0x00, 0x38, 0xAC, 0xFE],
};

pub static mut InterfaceGuids: [GUID; 4] = [
    GUID {
        Data1: 0x6994AD04,
        Data2: 0x93EF,
        Data3: 0x11D0,
        Data4: [0xA3, 0xCC, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    GUID {
        Data1: 0x65E8773E,
        Data2: 0x8F56,
        Data3: 0x11D0,
        Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    GUID {
        Data1: 0x65E8773D,
        Data2: 0x8F56,
        Data3: 0x11D0,
        Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    },
    GUID {
        Data1: 0xFBF6F530,
        Data2: 0x07B9,
        Data3: 0x11D2,
        Data4: [0xA7, 0x1E, 0x00, 0x00, 0xF8, 0x00, 0x47, 0x88],
    },
];


















#[no_mangle]
pub unsafe extern "C" fn GetWaveCyclicMiniport(iface: *mut IPortWaveCyclic) -> PMINIPORTWAVECYCLIC {
    let This: *mut CPortWaveCyclic = iface as *mut CPortWaveCyclic;
    return (*This).m_pMiniport;
}

#[no_mangle]
pub unsafe extern "C" fn GetDeviceObject(this_: *mut CPortWaveCyclic) -> PDEVICE_OBJECT {
    let This: *mut CPortWaveCyclic = this_;
    return (*This).m_pDeviceObject;
}
#[no_mangle]
pub unsafe extern "C" fn NewPortWaveCyclic(OutPort: *mut PPORT) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut Port: *mut CPortWaveCyclic;

    Port = CPortWaveCyclic__new_in_0(cxx_operator_new(core::mem::size_of::<CPortWaveCyclic>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortWaveCyclic, core::ptr::null_mut());
    if Port.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*Port).QueryInterface(&IID_IPort, OutPort as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortWaveCyclic__delete(Port);
    }

    DPRINT!("NewPortWaveCyclic %p Status %u\n", Port, Status);
    return Status;
}

impl CPortWaveCyclic {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortWaveCyclic)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPort)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortEvents)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base1) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_ISubdevice)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base2) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortClsVersion)) != false
        {
            return NewPortClsVersion(Output as *mut PPORTCLSVERSION);
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort)) != false ||
                 IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort2)) != false
        {
            return NewIDrmPort(Output as *mut PDRMPORT2);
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
            DPRINT1!("IPortWaveCyclic_fnQueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, UnknownMiniport: PUNKNOWN, UnknownAdapter: PUNKNOWN, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Miniport: *mut IMiniportWaveCyclic = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;
        let mut PinCount: PPINCOUNT = core::ptr::null_mut();
        let mut PowerNotify: PPOWERNOTIFY = core::ptr::null_mut();

        DPRINT!("IPortWaveCyclic_Init entered %p\n", this_);
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportWaveCyclic, core::ptr::addr_of_mut!(Miniport) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortWaveCyclic_Init called with invalid IMiniport adapter\n");
            return STATUS_INVALID_PARAMETER;
        }

        // Initialize port object
        (*this_).m_pMiniport = Miniport;
        (*this_).m_pDeviceObject = DeviceObject;

        // initialize miniport
        Status = (*Miniport).Init(UnknownAdapter, ResourceList, core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVECYCLIC);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IMiniportWaveCyclic_Init failed with %x\n", Status);
            (*Miniport).Release();
            return Status;
        }

        // get the miniport device descriptor
        Status = (*Miniport).GetDescription(core::ptr::addr_of_mut!((*this_).m_pDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("failed to get description\n");
            (*Miniport).Release();
            return Status;
        }

        // create the subdevice descriptor
        Status = PcCreateSubdeviceDescriptor(core::ptr::addr_of_mut!((*this_).m_SubDeviceDescriptor),
                                             4,
                                             (InterfaceGuids).as_mut_ptr(),
                                             0,
                                             core::ptr::null_mut(),
                                             2,
                                             (WaveCyclicPropertySet).as_mut_ptr(),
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

        DPRINT!("IPortWaveCyclic successfully initialized\n");
        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDeviceProperty(&mut self, DeviceRegistryProperty: DEVICE_REGISTRY_PROPERTY, BufferLength: ULONG, PropertyBuffer: PVOID, ReturnLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        return IoGetDeviceProperty((*this_).m_pDeviceObject, DeviceRegistryProperty, BufferLength, PropertyBuffer, ReturnLength);
    }
    pub unsafe fn NewRegistryKey(&mut self, OutRegistryKey: *mut PREGISTRYKEY, OuterUnknown: PUNKNOWN, RegistryKeyType: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        return PcNewRegistryKey(OutRegistryKey, OuterUnknown, RegistryKeyType, DesiredAccess, ((*this_).m_pDeviceObject).cast(), (core::ptr::addr_of_mut!((*this_).__base0.__base2) as *mut ISubdevice).cast(), ObjectAttributes, CreateOptions, Disposition);
    }
    pub unsafe fn Notify(&mut self, ServiceGroup: PSERVICEGROUP) {
        let this_: *mut Self = self;
        (*ServiceGroup).RequestService();
    }
    pub unsafe fn NewSlaveDmaChannel(&mut self, OutDmaChannel: *mut PDMACHANNELSLAVE, OuterUnknown: PUNKNOWN, ResourceList: PRESOURCELIST, DmaIndex: ULONG, MaximumLength: ULONG, DemandMode: BOOLEAN, DmaSpeed: DMA_SPEED) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut DeviceDescription: DEVICE_DESCRIPTION = core::mem::zeroed();
        let mut DmaChannel: PDMACHANNEL = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        // FIXME
        // Check for F-Type DMA Support
        //

        Status = PcDmaSlaveDescription(ResourceList, DmaIndex, DemandMode, TRUE, DmaSpeed, MaximumLength, 0, core::ptr::addr_of_mut!(DeviceDescription));
        if NT_SUCCESS!(Status)
        {
            Status = PcNewDmaChannel(core::ptr::addr_of_mut!(DmaChannel), OuterUnknown, NonPagedPool, core::ptr::addr_of_mut!(DeviceDescription), (*this_).m_pDeviceObject);
            if NT_SUCCESS!(Status)
            {
                Status = (*DmaChannel).QueryInterface(&IID_IDmaChannelSlave, OutDmaChannel as *mut PVOID);
                (*DmaChannel).Release();
            }
        }

        return Status;
    }
    pub unsafe fn NewMasterDmaChannel(&mut self, DmaChannel: *mut PDMACHANNEL, OuterUnknown: PUNKNOWN, ResourceList: PRESOURCELIST, MaximumLength: ULONG, Dma32BitAddresses: BOOLEAN, Dma64BitAddresses: BOOLEAN, DmaWidth: DMA_WIDTH, DmaSpeed: DMA_SPEED) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut DeviceDescription: DEVICE_DESCRIPTION = core::mem::zeroed();

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        Status = PcDmaMasterDescription(ResourceList, (Dma32BitAddresses | Dma64BitAddresses), Dma32BitAddresses, 0, Dma64BitAddresses, DmaWidth, DmaSpeed, MaximumLength, 0, core::ptr::addr_of_mut!(DeviceDescription));
        if NT_SUCCESS!(Status) {
            return PcNewDmaChannel(DmaChannel, OuterUnknown, NonPagedPool, core::ptr::addr_of_mut!(DeviceDescription), (*this_).m_pDeviceObject);
        }

        return Status;
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Filter: *mut IPortFilterWaveCyclic = core::ptr::null_mut();

        DPRINT!("ISubDevice_NewIrpTarget this %p\n", this_);

        // is there already an instance of the filter
        if !(*this_).m_Filter.is_null() {
            // it is, let's return the result
            *OutTarget = (*this_).m_Filter as *mut IIrpTarget;

            // increment reference
            (*(*this_).m_Filter).AddRef();
            return STATUS_SUCCESS;
        }

        // create new instance of filter
        Status = NewPortFilterWaveCyclic(core::ptr::addr_of_mut!(Filter));
        if !NT_SUCCESS!(Status) {
            // not enough memory
            return Status;
        }

        // initialize the filter
        Status = (*Filter).Init(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVECYCLIC);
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

        if !(*this_).m_pPinCount.is_null() {
            // release pincount interface
            (*(*this_).m_pPinCount).Release();
        }

        if !(*this_).m_pPowerNotify.is_null() {
            // release power notify interface
            (*(*this_).m_pPowerNotify).Release();
        }

        // now release the miniport
        (*(*this_).m_pMiniport).Release();

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDescriptor(&mut self, Descriptor: *mut *mut SUBDEVICE_DESCRIPTOR) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT!(!(*this_).m_SubDeviceDescriptor.is_null());

        *Descriptor = (*this_).m_SubDeviceDescriptor;

        DPRINT!("ISubDevice_GetDescriptor this %p desc %p\n", this_, (*this_).m_SubDeviceDescriptor);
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
        if !(*this_).m_pPinCount.is_null() {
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
