use crate::prelude::*;
use crate::portcls::drm_port_cpp_h::NewIDrmPort;
use crate::portcls::connection_cpp_h::NewIUnregisterPhysicalConnection;
use crate::portcls::unregister_cpp_h::NewIUnregisterSubdevice;
use crate::portcls::version_cpp_h::NewPortClsVersion;
use crate::portcls::filter_dmus_cpp_h::NewPortFilterDMus;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{ACCESS_MASK, DEVICE_REGISTRY_PROPERTY, GUID, HRESULT, IID, IoGetDeviceProperty, PDEVICE_OBJECT, PIRP, POBJECT_ATTRIBUTES, POWER_STATE, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut InterfaceGuids: [GUID; 3] = [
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
];














#[no_mangle]
pub unsafe extern "C" fn NewPortDMus(OutPort: *mut PPORT) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut Port: *mut CPortDMus = CPortDMus__new_in_0(cxx_operator_new(core::mem::size_of::<CPortDMus>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortDMus, core::ptr::null_mut());
    if Port.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*Port).QueryInterface(&IID_IPort, OutPort as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortDMus__delete(Port);
    }

    DPRINT!("NewPortDMus %p Status %u\n", Port, Status);
    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn GetDMusMiniport(iface: *mut IPortDMus, Miniport: *mut PMINIPORTDMUS, MidiMiniport: *mut PMINIPORTMIDI) {
    let This: *mut CPortDMus = iface as *mut CPortDMus;

    *Miniport = (*This).m_pMiniport;
    *MidiMiniport = (*This).m_pMiniportMidi;
}

impl CPortDMus {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortDMus)) != false
            || IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortMidi)) != false
            || IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPort)) != false
            || IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut IPortDMus as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        } else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_ISubdevice)) != false {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PSUBDEVICE as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        } else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort)) != false
            || IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort2)) != false
        {
            return NewIDrmPort(Output as *mut PDRMPORT2);
        } else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortClsVersion)) != false {
            return NewPortClsVersion(Output as *mut PPORTCLSVERSION);
        } else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterSubdevice)) != false {
            return NewIUnregisterSubdevice(Output as *mut PUNREGISTERSUBDEVICE);
        } else if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnregisterPhysicalConnection)) != false {
            return NewIUnregisterPhysicalConnection(Output as *mut PUNREGISTERPHYSICALCONNECTION);
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS {
            DPRINT!("IPortMidi_fnQueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, UnknownMiniport: PUNKNOWN, UnknownAdapter: PUNKNOWN, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Miniport: *mut IMiniportDMus = core::ptr::null_mut();
        let mut MidiMiniport: *mut IMiniportMidi = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;
        let mut ServiceGroup: PSERVICEGROUP = core::ptr::null_mut();
        let mut PinCount: PPINCOUNT = core::ptr::null_mut();
        let mut PowerNotify: PPOWERNOTIFY = core::ptr::null_mut();

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized != 0 {
            DPRINT!("IPortDMus_Init called again\n");
            return STATUS_SUCCESS;
        }

        Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportDMus, core::ptr::addr_of_mut!(Miniport) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            // check for legacy interface
            Status = (*UnknownMiniport).QueryInterface(&IID_IMiniportMidi, core::ptr::addr_of_mut!(MidiMiniport) as *mut PVOID);
            if !NT_SUCCESS!(Status) {
                DPRINT!("IPortDMus_Init called with invalid IMiniport adapter\n");
                return STATUS_INVALID_PARAMETER;
            }
        }

        // Initialize port object
        (*this_).m_pMiniport = Miniport;
        (*this_).m_pMiniportMidi = MidiMiniport;
        (*this_).m_pDeviceObject = DeviceObject;
        (*this_).m_bInitialized = (TRUE as i32);

        if !Miniport.is_null() {
            // initialize IMiniportDMus
            Status = (*Miniport).Init(UnknownAdapter, ResourceList, core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTDMUS, core::ptr::addr_of_mut!(ServiceGroup));
            if !NT_SUCCESS!(Status) {
                DPRINT!("IMiniportDMus_Init failed with %x\n", Status);
                (*this_).m_bInitialized = (FALSE as i32);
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

            // increment reference on miniport adapter
            (*Miniport).AddRef();

        } else {
            // initialize IMiniportMidi
            Status = (*MidiMiniport).Init(UnknownAdapter, ResourceList, this_ as *mut IPortMidi, core::ptr::addr_of_mut!(ServiceGroup));
            if !NT_SUCCESS!(Status) {
                DPRINT!("IMiniportMidi_Init failed with %x\n", Status);
                (*this_).m_bInitialized = (FALSE as i32);
                return Status;
            }

            // get the miniport device descriptor
            Status = (*MidiMiniport).GetDescription(core::ptr::addr_of_mut!((*this_).m_pDescriptor));
            if !NT_SUCCESS!(Status) {
                DPRINT!("failed to get description\n");
                (*MidiMiniport).Release();
                (*this_).m_bInitialized = (FALSE as i32);
                return Status;
            }

            // increment reference on miniport adapter
            (*MidiMiniport).AddRef();
        }

        // create the subdevice descriptor
        Status = PcCreateSubdeviceDescriptor(core::ptr::addr_of_mut!((*this_).m_SubDeviceDescriptor),
                                             3,
                                             (InterfaceGuids).as_mut_ptr(),
                                             0,
                                             core::ptr::null_mut(),
                                             2,
                                             (PortDMusPropertySet).as_mut_ptr(),
                                             0,
                                             0,
                                             0,
                                             core::ptr::null_mut(),
                                             0,
                                             core::ptr::null_mut(),
                                             (*this_).m_pDescriptor);

        if !NT_SUCCESS!(Status) {
            DPRINT!("Failed to create descriptor\n");

            if !Miniport.is_null() {
                (*Miniport).Release();
            } else {
                (*MidiMiniport).Release();
            }

            (*this_).m_bInitialized = (FALSE as i32);
            return Status;
        }

        if (*this_).m_ServiceGroup.is_null() && !ServiceGroup.is_null() {
            // register service group
            (*this_).m_ServiceGroup = ServiceGroup;
        }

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

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetDeviceProperty(&mut self, DeviceRegistryProperty: DEVICE_REGISTRY_PROPERTY, BufferLength: ULONG, PropertyBuffer: PVOID, ReturnLength: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortDMus_fnNewRegistryKey called w/o initialized\n");
            return STATUS_UNSUCCESSFUL;
        }

        return IoGetDeviceProperty((*this_).m_pDeviceObject, DeviceRegistryProperty, BufferLength, PropertyBuffer, ReturnLength);
    }
    pub unsafe fn NewRegistryKey(&mut self, OutRegistryKey: *mut PREGISTRYKEY, OuterUnknown: PUNKNOWN, RegistryKeyType: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_bInitialized == 0 {
            DPRINT!("IPortDMus_fnNewRegistryKey called w/o initialized\n");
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
    pub unsafe fn Notify(&mut self, ServiceGroup: PSERVICEGROUP) {
        let this_: *mut Self = self;
        if !ServiceGroup.is_null() {
            (*ServiceGroup).RequestService();
            return;
        }

        PC_ASSERT!(!(*this_).m_ServiceGroup.is_null());

        // notify miniport service group
        (*(*this_).m_ServiceGroup).RequestService();

        // notify stream miniport service group
        if !(*this_).m_Filter.is_null() {
            (*(*this_).m_Filter).NotifyPins();
        }
    }
    pub unsafe fn RegisterServiceGroup(&mut self, ServiceGroup: PSERVICEGROUP) {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        (*this_).m_ServiceGroup = ServiceGroup;

        (*ServiceGroup).AddMember(this_ as PSERVICESINK);
    }
    pub unsafe fn NewIrpTarget(&mut self, OutTarget: *mut *mut IIrpTarget, Name: PCWSTR, Unknown: PUNKNOWN, PoolType: POOL_TYPE, DeviceObject: PDEVICE_OBJECT, Irp: PIRP, CreateObject: *mut KSOBJECT_CREATE) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut Filter: PPORTFILTERDMUS = core::ptr::null_mut();

        DPRINT!("ISubDevice_NewIrpTarget this %p\n", this_);

        if !(*this_).m_Filter.is_null() {
            *OutTarget = (*this_).m_Filter as *mut IIrpTarget;
            return STATUS_SUCCESS;
        }

        Status = NewPortFilterDMus(core::ptr::addr_of_mut!(Filter));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*Filter).Init(core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTDMUS);
        if !NT_SUCCESS!(Status) {
            (*Filter).Release();
            return Status;
        }

        *OutTarget = Filter as *mut IIrpTarget;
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

        if !(*this_).m_pMiniport.is_null()
        {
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
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
