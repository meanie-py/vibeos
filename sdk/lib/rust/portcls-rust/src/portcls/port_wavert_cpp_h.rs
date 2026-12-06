use crate::prelude::*;
use crate::portcls::drm_port_cpp_h::NewIDrmPort;
use crate::portcls::connection_cpp_h::NewIUnregisterPhysicalConnection;
use crate::portcls::unregister_cpp_h::NewIUnregisterSubdevice;
use crate::portcls::version_cpp_h::NewPortClsVersion;
use crate::portcls::filter_wavert_cpp_h::NewPortFilterWaveRT;
use ntkrnl_sys::ddk::{ACCESS_MASK, DEVICE_REGISTRY_PROPERTY, GUID, HRESULT, IID, IoGetDeviceProperty, PDEVICE_OBJECT, PIRP, POBJECT_ATTRIBUTES, POWER_STATE, RtlFreeUnicodeString, RtlStringFromGUID};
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
pub unsafe extern "C" fn GetWaveRTMiniport(iface: *mut IPortWaveRT) -> PMINIPORTWAVERT {
    let This: *mut CPortWaveRT = iface as *mut CPortWaveRT;
    return (*This).m_pMiniport;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceObjectFromPortWaveRT(iface: PPORTWAVERT) -> PDEVICE_OBJECT {
    let This: *mut CPortWaveRT = iface as *mut CPortWaveRT;
    return (*This).m_pDeviceObject;
}
#[no_mangle]
pub unsafe extern "C" fn NewPortWaveRT(OutPort: *mut PPORT) -> NTSTATUS {
    let mut Port: *mut CPortWaveRT;
    let mut Status: NTSTATUS;

    Port = CPortWaveRT__new_in_0(cxx_operator_new(core::mem::size_of::<CPortWaveRT>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortWaveRT, core::ptr::null_mut());
    if Port.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*Port).QueryInterface(&IID_IPort, OutPort as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortWaveRT__delete(Port);
    }

    DPRINT!("NewPortWaveRT %p Status %u\n", Port, Status);
    return Status;
}

impl CPortWaveRT {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if (IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortWaveRT)) != false)
            || (IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false)
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTWAVERT) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortEvents)) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTEVENTS) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_ISubdevice)) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PSUBDEVICE) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortClsVersion)) != false
        {
            return NewPortClsVersion(Output as *mut PPORTCLSVERSION);
        }
        else if (IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort)) != false)
            || (IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort2)) != false)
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
            DPRINT!(
                b"IPortWaveRT_fnQueryInterface no interface!!! iface %S\n\0".as_ptr() as *const i8,
                GuidString.Buffer,
            );
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, UnknownMiniport: PUNKNOWN, UnknownAdapter: PUNKNOWN, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Miniport: *mut IMiniportWaveRT = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;
        let mut PinCount: PPINCOUNT = core::ptr::null_mut();
        let mut PowerNotify: PPOWERNOTIFY = core::ptr::null_mut();

        DPRINT!("IPortWaveRT_Init entered %p\n", this_);
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized != 0 {
            DPRINT!("IPortWaveRT_Init called again\n");
            return STATUS_SUCCESS;
        }

        Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportWaveRT, addr_of_mut!(Miniport) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IPortWaveRT_Init called with invalid IMiniport adapter\n");
            return STATUS_INVALID_PARAMETER;
        }

        // Initialize port object
        (*this_).m_pMiniport = Miniport;
        (*this_).m_pDeviceObject = DeviceObject;
        (*this_).m_bInitialized = (TRUE as i32);
        (*this_).m_pResourceList = ResourceList;

        // increment reference on miniport adapter
        (*Miniport).AddRef();

        Status = (*Miniport).Init(UnknownAdapter, ResourceList, addr_of_mut!((*this_).__base0.__base0) as PPORTWAVERT);
        if !NT_SUCCESS!(Status) {
            DPRINT!("IMiniportWaveRT_Init failed with %x\n", Status);
            (*Miniport).Release();
            (*this_).m_bInitialized = (FALSE as i32);
            return Status;
        }

        // get the miniport device descriptor
        Status = (*Miniport).GetDescription(addr_of_mut!((*this_).m_pDescriptor));
        if !NT_SUCCESS!(Status) {
            DPRINT!("failed to get description\n");
            (*Miniport).Release();
            (*this_).m_bInitialized = (FALSE as i32);
            return Status;
        }

        // create the subdevice descriptor
        Status = PcCreateSubdeviceDescriptor(addr_of_mut!((*this_).m_SubDeviceDescriptor),
                                             3,
                                             (InterfaceGuids).as_mut_ptr(),
                                             0,
                                             core::ptr::null_mut(),
                                             2,
                                             (WaveRTPropertySet).as_mut_ptr(),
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
            (*this_).m_bInitialized = (FALSE as i32);
            return Status;
        }

        // check if it supports IPinCount interface
        Status = (*UnknownMiniport).QueryInterface(&IID_IPinCount, addr_of_mut!(PinCount) as *mut PVOID);
        if NT_SUCCESS!(Status) {
            // store IPinCount interface
            (*this_).m_pPinCount = PinCount;
        }

        // does the Miniport adapter support IPowerNotify interface*/
        Status = (*UnknownMiniport).QueryInterface(&IID_IPowerNotify, addr_of_mut!(PowerNotify) as *mut PVOID);
        if NT_SUCCESS!(Status) {
            // store reference
            (*this_).m_pPowerNotify = PowerNotify;
        }

        // increment reference on resource list
        (*ResourceList).AddRef();

        DPRINT!("IPortWaveRT successfully initialized\n");
        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDeviceProperty(&mut self, DeviceRegistryProperty: DEVICE_REGISTRY_PROPERTY, BufferLength: ULONG, PropertyBuffer: PVOID, ReturnLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortWaveRT_fnNewRegistryKey called w/o initialized\n");
            return STATUS_UNSUCCESSFUL;
        }

        return IoGetDeviceProperty((*this_).m_pDeviceObject, DeviceRegistryProperty, BufferLength, PropertyBuffer, ReturnLength);
    }
    pub unsafe fn NewRegistryKey(&mut self, OutRegistryKey: *mut PREGISTRYKEY, OuterUnknown: PUNKNOWN, RegistryKeyType: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortWaveRT_fnNewRegistryKey called w/o initialized\n");
            return STATUS_UNSUCCESSFUL;
        }
        return PcNewRegistryKey(OutRegistryKey, OuterUnknown, RegistryKeyType, DesiredAccess, ((*this_).m_pDeviceObject).cast(), (core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut ISubdevice).cast(), ObjectAttributes, CreateOptions, Disposition);
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Filter: *mut IPortFilterWaveRT = core::ptr::null_mut();

        DPRINT!("ISubDevice_NewIrpTarget this %p\n", this_);

        if !(*this_).m_Filter.is_null() {
            *OutTarget = (*this_).m_Filter as *mut IIrpTarget;
            return STATUS_SUCCESS;
        }

        Status = NewPortFilterWaveRT(core::ptr::addr_of_mut!(Filter));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*Filter).Init(core::ptr::addr_of_mut!((*this_).__base0.__base0) as _);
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
        PC_ASSERT!((*this_).m_SubDeviceDescriptor != core::ptr::null_mut());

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
