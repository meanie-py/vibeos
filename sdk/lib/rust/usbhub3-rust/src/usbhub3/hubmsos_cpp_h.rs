use crate::usbhub3::hubregistry_cpp_h::HubRefreshExtPropertiesInstalled;
use crate::usbhub3::hubregistry_cpp_h::HubWriteDeviceValue;
use crate::usbhub3::hubregistry_cpp_h::HubWriteUsbflagsValue;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_118FCFDD4F27: [WCHAR; 21] = [0x0045, 0x0078, 0x0074, 0x0050, 0x0072, 0x006F, 0x0070, 0x0044, 0x0065, 0x0073, 0x0063, 0x0053, 0x0065, 0x006D, 0x0061, 0x0070, 0x0068, 0x006F, 0x0072, 0x0065, 0x0000];
pub static CPP_COM_WSTR_605C6073F84E: [WCHAR; 21] = [0x0053, 0x006B, 0x0069, 0x0070, 0x0043, 0x006F, 0x006E, 0x0074, 0x0061, 0x0069, 0x006E, 0x0065, 0x0072, 0x0049, 0x0064, 0x0051, 0x0075, 0x0065, 0x0072, 0x0079, 0x0000];
pub static CPP_COM_WSTR_DDBB1D897503: [WCHAR; 5] = [0x006F, 0x0073, 0x0076, 0x0063, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{IoSetDevicePropertyData, RtlInitUnicodeString};
use core::ffi::c_void;

unsafe extern "system" fn HubMsOsVersionAllowed(Child: *mut HubChild) -> BOOLEAN {
    let BcdUsb: USHORT = (*Child).m_DeviceDescriptor.bcdUSB;

    return (BcdUsb >= 0x0200 || BcdUsb < 0x0100) as BOOLEAN;
}

unsafe extern "system" fn HubHasMsOs20SetInfo(Child: *mut HubChild) -> BOOLEAN {
    return (((*Child).m_MsOs20.Flags & HUB_MSOS20_SET_INFO) != 0) as BOOLEAN;
}
unsafe extern "system" fn HubExtPropHeader(this_: *mut HubChild) -> *const HubMsOsExtPropHeader {
    return (*this_).m_ScratchBuffer.as_ptr() as *const HubMsOsExtPropHeader;
}

unsafe extern "system" fn HubInstallMsOs20Property(Child: *mut HubChild, Property: *const HubMsOs20Registry) -> NTSTATUS {
    let Name: *const UCHAR = Property.add(1) as *const UCHAR;
    let Tail: *const UCHAR = Name.add(usize::from((*Property).wPropertyNameLength)) as *const UCHAR;
    let mut ValueName: _UNICODE_STRING = core::mem::zeroed();
    let mut DataLength: USHORT = 0;

    RtlCopyMemory!(
        core::ptr::addr_of_mut!(DataLength) as *mut core::ffi::c_void,
        Tail as *const core::ffi::c_void,
        core::mem::size_of::<USHORT>(),
    );

    /* The descriptor counts the NUL; the value name must not */
    ValueName.Buffer = Name as PWCHAR;
    ValueName.Length = 0;
    while ValueName.Length < (*Property).wPropertyNameLength
        && *ValueName.Buffer.add(ValueName.Length as usize / core::mem::size_of::<u16>()) != UNICODE_NULL
    {
        ValueName.Length += core::mem::size_of::<u16>() as USHORT;
    }
    ValueName.MaximumLength = ValueName.Length;

    return HubWriteDeviceValue(
        Child,
        core::ptr::addr_of_mut!(ValueName),
        ((*Property).wPropertyDataType) as ULONG,
        (DataLength) as ULONG,
        Tail.add(core::mem::size_of::<USHORT>()) as PVOID,
    );
}

unsafe extern "system" fn HubCustomPropertyValid(Buffer: *const UCHAR, Total: ULONG, Offset: ULONG, Size: PULONG) -> BOOLEAN {
    let Property: *const HubMsOsCustomProperty = Buffer.add(Offset as usize) as *const HubMsOsCustomProperty;
    let Remaining: ULONG = Total.wrapping_sub(Offset);
    let mut NameLength: ULONG;
    let mut DataLength: ULONG = 0;
    let Name: *const WCHAR;

    if Remaining < MSOS_CUSTOM_PROPERTY_FIXED {
        return FALSE;
    }

    *Size = (*Property).dwSize;
    if *Size > Remaining || *Size < MSOS_CUSTOM_PROPERTY_FIXED {
        return FALSE;
    }

    if (*Property).dwPropertyDataType < REG_SZ || (*Property).dwPropertyDataType > REG_MULTI_SZ {
        return FALSE;
    }

    NameLength = (*Property).wPropertyNameLength as ULONG;
    if NameLength == 0 || (NameLength & 1) != 0 || NameLength > (*Size).wrapping_sub(MSOS_CUSTOM_PROPERTY_FIXED) {
        return FALSE;
    }

    Name = Property.add(1 as usize) as *const WCHAR;
    if *Name.add(0 as usize) == UNICODE_NULL
        || *Name.add((NameLength / (core::mem::size_of::<WCHAR>() as ULONG)).wrapping_sub(1) as usize) != UNICODE_NULL
    {
        return FALSE;
    }

    RtlCopyMemory!(
        core::ptr::addr_of_mut!(DataLength) as *mut _,
        (Name as *const UCHAR).add(NameLength as usize) as *const _,
        core::mem::size_of::<ULONG>(),
    );

    return (DataLength <= (*Size).wrapping_sub(MSOS_CUSTOM_PROPERTY_FIXED).wrapping_sub(NameLength)) as BOOLEAN;
}

impl DeviceMachine {
    pub unsafe fn AltEnumNeededInEnum(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Keep: LONG = (ChildState_AltEnumCompleted as LONG) | (ChildState_AltEnumCommandSent as LONG);

        if (*(*this_).m_Device).m_AltEnumCached == 0 || (*(*this_).m_Device).HasState(ChildState_AltEnumCommandSent) != 0 {
            return FALSE;
        }

        (*(*this_).m_Device).SetState(ChildState_AltEnumCompleted);
        (*(*this_).m_Device).m_OriginalDeviceDescriptor = (*(*this_).m_Device).m_DeviceDescriptor;

        (*(*this_).m_Device).m_Hacks = 0;
        InterlockedExchange(core::ptr::addr_of_mut!((*(*this_).m_Device).m_Properties), 0);
        InterlockedAnd(core::ptr::addr_of_mut!((*(*this_).m_Device).m_StateFlags), Keep);

        return TRUE;
    }
    pub unsafe fn AltEnumNeededAfterBos(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Device).m_MsOs20.Flags & HUB_MSOS20_ALT_ENUM) != 0
            && (*(*this_).m_Device).HasState(ChildState_AltEnumCommandSent) == 0) as BOOLEAN;
    }
    pub unsafe fn MsOs20Supported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (HubHasMsOs20SetInfo((*this_).m_Device) != 0 && (*(*this_).m_Device).m_MsOs20SetInfo.wLength != 0) as BOOLEAN;
    }
    pub unsafe fn MsOsQueryWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if HubHasMsOs20SetInfo(Child) != 0 {
            return FALSE;
        }

        match HubDriver.MsOsMode {
            HubMsOsMode_ForceQuery => {
                (*Child).ClearProperty(ChildProperty_MsOsNotSupported);
                return TRUE;
            }
            HubMsOsMode_NeverQuery => {
                (*Child).SetProperty(ChildProperty_MsOsNotSupported);
                return FALSE;
            }
            _ => {}
        }

        if HubMsOsVersionAllowed(Child) != 0
            && (*Child).HasProperty(ChildProperty_MsOsNotSupported) == 0
            && (*Child).m_MsOsVendorCode == 0
        {
            return TRUE;
        }

        return (*Child).HasHack(ChildHack_AlwaysQueryMsOs);
    }
    pub unsafe fn MarkMsOsUnsupported(&mut self) {
        let this_: *mut Self = self;
        let mut Record: [UCHAR; 2] = [0, 0];

        PAGED_CODE!();

        HubWriteUsbflagsValue((*this_).m_Device, CPP_COM_WSTR_DDBB1D897503.as_ptr(), (Record.as_mut_ptr()).cast(), (core::mem::size_of::<[UCHAR; 2]>()) as ULONG);
        (*(*this_).m_Device).SetProperty(ChildProperty_MsOsNotSupported);
    }
    pub unsafe fn StoreMsOsVendorCode(&mut self) {
        let this_: *mut Self = self;
        let mut Record: [UCHAR; 2] = [0; 2];

        PAGED_CODE!();

        Record[0] = 1;
        Record[1] = (*(*this_).m_Device).m_MsOsVendorCode;
        HubWriteUsbflagsValue((*this_).m_Device, CPP_COM_WSTR_DDBB1D897503.as_ptr(), (Record.as_mut_ptr()).cast(), (core::mem::size_of_val(&Record)) as ULONG);
    }
    pub unsafe fn MsOsContainerIdSupported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Device).m_MsOsString.bPad & (MSOS_FLAG_CONTAINER_ID as u8)) != 0) as BOOLEAN;
    }
    pub unsafe fn MarkContainerIdUnsupported(&mut self) {
        let this_: *mut Self = self;
        let mut Record: USHORT = 1;

        HubWriteUsbflagsValue((*this_).m_Device, CPP_COM_WSTR_605C6073F84E.as_ptr(), (core::ptr::addr_of_mut!(Record)).cast(), (core::mem::size_of::<USHORT>()) as ULONG);
        (*(*this_).m_Device).m_Hacks |= (ChildHack_SkipContainerIdQuery) as ULONG;
    }
    pub unsafe fn MsOsExtendedConfigSupported(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;

        if HubHasMsOs20SetInfo(Child) != 0 {
            return FALSE;
        }

        if HubMsOsVersionAllowed(Child) != 0
            && (*Child).HasProperty(ChildProperty_MsOsNotSupported) == 0
            && (*Child).HasProperty(ChildProperty_IsComposite) == 0
        {
            return TRUE;
        }

        return (*Child).HasHack(ChildHack_AlwaysQueryMsOs);
    }
    pub unsafe fn ContainerIdWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if HubHasMsOs20SetInfo(Child) != 0 {
            return FALSE;
        }

        if HubMsOsVersionAllowed(Child) != 0
            && (*Child).HasProperty(ChildProperty_MsOsNotSupported) == 0
            && (*Child).HasHack(ChildHack_SkipContainerIdQuery) == 0
        {
            return TRUE;
        }

        return (*Child).HasHack(ChildHack_AlwaysQueryMsOs);
    }
    pub unsafe fn ExtPropertiesWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut BcdUsb: USHORT = (*Child).m_DeviceDescriptor.bcdUSB;
        let mut Installed: BOOLEAN;

        PAGED_CODE!();

        HubRefreshExtPropertiesInstalled(Child);
        Installed = (*Child).HasProperty(ChildProperty_ExtPropertiesInstalled);

        if (*Child).HasProperty(ChildProperty_IsComposite) != 0 || HubHasMsOs20SetInfo(Child) != 0 {
            return FALSE;
        }

        if (*Child).HasHack(ChildHack_AlwaysQueryMsOs) != 0 && Installed == 0 {
            return TRUE;
        }

        if (BcdUsb >= 0x0100 && BcdUsb <= 0x01FF)
            || Installed != 0
            || (*Child).HasProperty(ChildProperty_MsOsNotSupported) != 0
        {
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn MarkMsOsInstallHandled(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_MsOsInstallHandled);
    }
    pub unsafe fn SetExtPropertiesSemaphore(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Name = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_118FCFDD4F27.as_ptr());
        let mut Value: ULONG = 1;

        PAGED_CODE!();

        return NT_SUCCESS!(HubWriteDeviceValue(
            (*this_).m_Device,
            core::ptr::addr_of_mut!(Name),
            REG_DWORD,
            core::mem::size_of::<ULONG>() as ULONG,
            (core::ptr::addr_of_mut!(Value)).cast(),
        )) as BOOLEAN;
    }
    pub unsafe fn MsOs20ValuesWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if ((*(*this_).m_Device).m_MsOs20.Flags & (HUB_MSOS20_REGISTRY | HUB_MSOS20_MODEL_ID)) == 0 {
            return FALSE;
        }

        return ((*(*this_).m_Device).HasProperty(ChildProperty_ExtPropertiesInstalled) == 0) as BOOLEAN;
    }
    pub unsafe fn InstallMsOs20Values(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Header: *const HubMsOs20SetHeader = (*Child).m_MsOs20Set as *const HubMsOs20SetHeader;
        let mut Current: *mut HubMsOs20Common;
        let mut Result: BOOLEAN = TRUE;
        let mut End: *mut u8;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        if Header.is_null() {
            DPRINT1!("Device %p has no MS OS 2.0 descriptor set to install\n", Child);
            return FALSE;
        }

        End = (Header as *mut u8).add((*Header).wTotalLength as usize);
        Current = Header as *mut HubMsOs20Common;

        while !Current.is_null() {
            if (*Current).wDescriptorType == (MSOS20_TYPE_REGISTRY_PROPERTY as u16) {
                /* The registry write reports its own failure */
                Status = HubInstallMsOs20Property(Child, Current as *const HubMsOs20Registry);
                if !NT_SUCCESS!(Status) {
                    break;
                }
            }

            if HubDescNextMsOs20(End, core::ptr::addr_of_mut!(Current)) == 0 {
                DPRINT1!("Device %p MS OS 2.0 descriptor set walk failed\n", Child);
                Result = FALSE;
                break;
            }
        }

        /* The model id goes out whatever the property walk did */
        if ((*Child).m_MsOs20.Flags & HUB_MSOS20_MODEL_ID) != 0
            && !(*Child).m_MsOs20.ModelId.is_null()
            && !(*Child).m_Pdo.is_null()
        {
            Status = IoSetDevicePropertyData(
                WdfDeviceWdmGetDeviceObject((*(*Child).m_Pdo).m_Device),
                core::ptr::addr_of!(DEVPKEY_Device_ModelId),
                LOCALE_NEUTRAL,
                0,
                DEVPROP_TYPE_GUID,
                (core::mem::size_of_val(&*core::ptr::addr_of!((*(*Child).m_MsOs20.ModelId).ModelId))) as ULONG,
                (core::ptr::addr_of!((*(*Child).m_MsOs20.ModelId).ModelId) as *mut u8).cast(),
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Setting the model id failed 0x%lx\n", Status);
            }
        }

        Result
    }
    pub unsafe fn ExtPropertiesHeaderValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Header: *const HubMsOsExtPropHeader = HubExtPropHeader((*this_).m_Device);

        if (*(*this_).m_Device).m_Control.Urb.TransferBufferLength as usize != core::mem::size_of::<HubMsOsExtPropHeader>() {
            DPRINT1!("Device %p extended properties header is %lu bytes\n",
                    (*this_).m_Device, (*(*this_).m_Device).m_Control.Urb.TransferBufferLength);
            return FALSE;
        }

        if (*Header).dwLength as usize >= core::mem::size_of::<HubMsOsExtPropHeader>() &&
            (*Header).bcdVersion == (MSOS_EXT_PROPERTIES_VERSION as u16) &&
            (*Header).wIndex == (MSOS_EXT_PROPERTIES_INDEX as u16) &&
            (*Header).wCount != 0 {
            return TRUE;
        }

        DPRINT1!("Device %p extended properties header is invalid\n", (*this_).m_Device);
        return FALSE;
    }
    pub unsafe fn AllocateExtPropertiesBuffer(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        if !(*Child).m_ExtProperties.is_null() {
            ExFreePoolWithTag((*Child).m_ExtProperties, HUB_TAG_DEVICE);
        }

        (*Child).m_ExtProperties = ExAllocatePoolWithTag(NonPagedPool, (*HubExtPropHeader(Child)).dwLength as SIZE_T, HUB_TAG_DEVICE);
        if (*Child).m_ExtProperties.is_null() {
            DPRINT1!("Device %p extended properties of %lu bytes could not be allocated\n",
                    Child, (*HubExtPropHeader(Child)).dwLength);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn ExtPropertiesValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Header: *const HubMsOsExtPropHeader = HubExtPropHeader(Child);
        let Buffer: *const UCHAR = (*Child).m_ExtProperties as *const UCHAR;
        let Total: ULONG = (*Header).dwLength;
        let mut Offset: ULONG;
        let mut Size: ULONG = 0;
        let mut Found: ULONG = 0;

        if Buffer.is_null() || (*Child).m_Control.Urb.TransferBufferLength != Total {
            DPRINT1!("Device %p extended properties: %lu of %lu bytes read\n",
                    Child, (*Child).m_Control.Urb.TransferBufferLength, Total);
            return FALSE;
        }

        if RtlEqualMemory(Buffer as *const core::ffi::c_void, Header as *const core::ffi::c_void, core::mem::size_of::<HubMsOsExtPropHeader>()) == false {
            DPRINT1!("Device %p extended properties header changed between reads\n", Child);
            return FALSE;
        }

        if Total > MSOS_EXT_PROPERTIES_MAX {
            DPRINT1!("Device %p extended properties too large (%lu bytes)\n", Child, Total);
            return FALSE;
        }

        Offset = core::mem::size_of::<HubMsOsExtPropHeader>() as ULONG;
        while Offset < Total {
            if HubCustomPropertyValid(Buffer, Total, Offset, core::ptr::addr_of_mut!(Size)) == 0 {
                DPRINT1!("Device %p custom property at offset %lu is invalid\n", Child, Offset);
                return FALSE;
            }

            Found += 1;
            if Found == (*Header).wCount as ULONG {
                break;
            }
            Offset += Size;
        }

        if Found != (*Header).wCount as ULONG {
            DPRINT1!("Device %p has %lu custom properties, header says %u\n", Child, Found, (*Header).wCount as core::ffi::c_uint);
            return FALSE;
        }

        return TRUE;
    }
    pub unsafe fn WriteCustomProperties(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Cursor: *const UCHAR = ((*Child).m_ExtProperties as *const UCHAR)
            .add(core::mem::size_of::<HubMsOsExtPropHeader>()) as *const UCHAR;
        let Count: USHORT = (*((*Child).m_ExtProperties as *const HubMsOsExtPropHeader)).wCount;
        let mut Property: *const HubMsOsCustomProperty = core::ptr::null();
        let mut Name: _UNICODE_STRING = core::mem::zeroed();
        let mut Tail: *const UCHAR;
        let mut DataLength: ULONG = core::mem::zeroed();
        let mut Index: USHORT;

        PAGED_CODE!();

        Index = 0 as USHORT;
        while Index < Count {
            Property = Cursor as *const HubMsOsCustomProperty;

            RtlInitUnicodeString(
                core::ptr::addr_of_mut!(Name),
                (Property.add(1 as usize)) as PCWSTR,
            );
            Tail = (Property.add(1 as usize) as *const UCHAR)
                .add((*Property).wPropertyNameLength as usize);
            RtlCopyMemory!(
                core::ptr::addr_of_mut!(DataLength) as *mut core::ffi::c_void,
                Tail as *const core::ffi::c_void,
                core::mem::size_of::<ULONG>(),
            );

            if !NT_SUCCESS!(HubWriteDeviceValue(
                Child,
                core::ptr::addr_of_mut!(Name),
                (*Property).dwPropertyDataType,
                DataLength,
                (Tail.add(core::mem::size_of::<ULONG>())) as PVOID,
            )) {
                return FALSE;
            }

            Cursor = Cursor.add((*Property).dwSize as usize);
            Index += 1;
        }

        return TRUE;
    }
    pub unsafe fn FreeExtPropertiesBuffer(&mut self) {
        let this_: *mut Self = self;
        NT_ASSERT!((*(*this_).m_Device).m_ExtProperties != core::ptr::null_mut());

        if (*(*this_).m_Device).m_ExtProperties != core::ptr::null_mut() {
            ExFreePoolWithTag((*(*this_).m_Device).m_ExtProperties, HUB_TAG_DEVICE);
        }
        (*(*this_).m_Device).m_ExtProperties = core::ptr::null_mut();
    }
    pub unsafe fn AltEnumNeededOnReenum(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        if (((*this_).AltEnumNeededAfterBos()) == 0) {
            return FALSE;
        }

        (*(*this_).m_Device).SetState(ChildState_AltEnumCompleted);
        return TRUE;
    }
}

impl HubMsOsExtPropHeader {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubMsOsCustomProperty {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
