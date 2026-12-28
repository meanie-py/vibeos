use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_4602C003D10E: [WCHAR; 14] = [0x004E, 0x006F, 0x0064, 0x0065, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0020, 0x0025, 0x006C, 0x0075, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_B1CCD63C7248: [WCHAR; 13] = [0x0050, 0x0069, 0x006E, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0020, 0x0025, 0x006C, 0x0075, 0x0000];
pub static CPP_COM_WSTR_DB4464ADBC5C: [WCHAR; 7] = [0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_F27C0439A02B: [WCHAR; 5] = [0x0020, 0x0020, 0x0020, 0x0020, 0x0000];

use ntkrnl_sys::ddk::{GUID, LPCWSTR, LPGUID, PFILE_OBJECT, PIO_STACK_LOCATION, PIRP, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn KsoDispatchCreateWithGenericFactory(
    Unknown: LONG,
    Irp: PIRP,
) -> NTSTATUS {
    // UNIMPLEMENTED;
    STATUS_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn KsoGetIrpTargetFromFileObject(FileObject: PFILE_OBJECT) -> *mut IIrpTarget {
    ASSERT!(FileObject);

    // IrpTarget is stored in FsContext
    return (*FileObject).FsContext as *mut IIrpTarget;
}
#[no_mangle]
pub unsafe extern "system" fn KsoGetIrpTargetFromIrp(Irp: PIRP) -> *mut IIrpTarget {
    let mut IoStack: PIO_STACK_LOCATION;

    // get current irp stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // IIrpTarget is stored in Context member
    return (*(*IoStack).FileObject).FsContext as *mut IIrpTarget;
}
#[no_mangle]
pub unsafe extern "system" fn PcHandleEnableEventWithTable(Irp: PIRP, Descriptor: PSUBDEVICE_DESCRIPTOR) -> NTSTATUS {
    // store descriptor
    KSEVENT_ITEM_IRP_STORAGE!(Irp) = Descriptor as PKSEVENT_ITEM;

    // FIXME seh probing
    return KsEnableEvent(Irp, (*Descriptor).EventSetCount, (*Descriptor).EventSet, core::ptr::null_mut(), KSEVENTS_NONE, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "system" fn PcHandleDisableEventWithTable(Irp: PIRP, Descriptor: PSUBDEVICE_DESCRIPTOR) -> NTSTATUS {
    // store descriptor
    KSEVENT_ITEM_IRP_STORAGE!(Irp) = Descriptor as PKSEVENT_ITEM;

    // FIXME seh probing

    return KsDisableEvent(Irp, (*Descriptor).EventList, KSEVENTS_SPINLOCK, (*Descriptor).EventListLock as PVOID);
}

#[no_mangle]
pub unsafe extern "system" fn PcHandlePropertyWithTable(
    Irp: PIRP,
    PropertySetCount: ULONG,
    PropertySet: PKSPROPERTY_SET,
    SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR,
) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;

    // get current irp stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    if (*IoStack).Parameters.DeviceIoControl.InputBufferLength < core::mem::size_of::<KSPROPERTY>() as u32 {
        // certainly an invalid request
        return STATUS_INVALID_PARAMETER as NTSTATUS;
    }

    // store device descriptor
    KSPROPERTY_ITEM_IRP_STORAGE!(Irp) = SubDeviceDescriptor as PKSPROPERTY_ITEM;

    // then try KsPropertyHandler
    return KsPropertyHandler(Irp, PropertySetCount, PropertySet);
}

#[no_mangle]
pub unsafe extern "system" fn PcAcquireFormatResources(
    Unknown: LONG,
    Unknown2: LONG,
    Unknown3: LONG,
    Unknown4: LONG,
) {
    // UNIMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "C" fn PcAddToEventTable(
    Ptr: PVOID,
    Unknown2: LONG,
    Length: ULONG,
    Unknown3: LONG,
    Unknown4: LONG,
    Unknown5: LONG,
    Unknown6: LONG,
    Unknown7: LONG,
) -> NTSTATUS {
    // UNIMPLEMENTED;
    STATUS_NOT_IMPLEMENTED
}
#[no_mangle]
pub unsafe extern "system" fn PropertyItemDispatch(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: *mut core::ffi::c_void,
) -> NTSTATUS {
    let mut PropertyRequest: PPCPROPERTY_REQUEST;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR;
    let mut Property: PKSPROPERTY;
    let mut NodeDescriptor: PPCNODE_DESCRIPTOR;
    let mut NodeProperty: PKSNODEPROPERTY;
    let mut PropertySet: PKSPROPERTY_SET;
    let mut PropertyItem: PPCPROPERTY_ITEM;
    let mut NodeAutomation: PPCAUTOMATION_TABLE;
    let mut IoStack: PIO_STACK_LOCATION;
    let mut InstanceSize: ULONG;
    let mut ValueSize: ULONG;
    let mut Index: ULONG;
    let mut Instance: *mut core::ffi::c_void;
    let mut Status: NTSTATUS;

    // allocate a property request
    PropertyRequest = AllocateItem(
        NonPagedPool,
        (core::mem::size_of::<PCPROPERTY_REQUEST>()) as SIZE_T,
        TAG_PORTCLASS,
    ) as PPCPROPERTY_REQUEST;
    if PropertyRequest.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // grab device descriptor
    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get input property request
    Property = Request as PKSPROPERTY;

    // get property set
    PropertySet = KSPROPERTY_SET_IRP_STORAGE!(Irp) as PKSPROPERTY_SET;

    // sanity check
    PC_ASSERT!(Descriptor);
    PC_ASSERT!((*Descriptor).UnknownMiniport);

    // get instance / value size
    InstanceSize = (*IoStack).Parameters.DeviceIoControl.InputBufferLength;
    Instance = Request as *mut core::ffi::c_void;
    ValueSize = (*IoStack).Parameters.DeviceIoControl.OutputBufferLength;

    // initialize property request
    (*PropertyRequest).MajorTarget = (*Descriptor).UnknownMiniport;
    (*PropertyRequest).MinorTarget = (*Descriptor).UnknownStream;
    (*PropertyRequest).Irp = Irp;
    (*PropertyRequest).Verb = (*Property).Flags;

    // check if this is filter / pin property request
    if ((*Property).Flags & KSPROPERTY_TYPE_TOPOLOGY) == 0 {
        // adjust input buffer size
        InstanceSize -= core::mem::size_of::<KSPROPERTY>() as ULONG;
        Instance = ((Instance as usize) + core::mem::size_of::<KSPROPERTY>())
            as *mut core::ffi::c_void;

        // filter / pin property request dont use node field
        (*PropertyRequest).Node = MAXULONG;
    } else if InstanceSize >= core::mem::size_of::<KSNODEPROPERTY>() as ULONG {
        // request is for a node
        InstanceSize -= core::mem::size_of::<KSNODEPROPERTY>() as ULONG;
        Instance = ((Instance as usize) + core::mem::size_of::<KSNODEPROPERTY>())
            as *mut core::ffi::c_void;

        // cast node property request
        NodeProperty = Request as PKSNODEPROPERTY;

        // store node id
        (*PropertyRequest).Node = (*NodeProperty).NodeId;
    } else {
        // invalid buffer size
        FreeItem((PropertyRequest).cast(), TAG_PORTCLASS);
        return STATUS_INVALID_BUFFER_SIZE;
    }

    // store instance size
    (*PropertyRequest).InstanceSize = InstanceSize;
    (*PropertyRequest).Instance = if InstanceSize != 0 {
        Instance
    } else {
        core::ptr::null_mut()
    };

    // store value size
    (*PropertyRequest).ValueSize = ValueSize;
    (*PropertyRequest).Value = Data;

    // now scan the property set for the attached property set item stored in Relations member
    if !PropertySet.is_null() {
        // sanity check
        PC_ASSERT!(IsEqualGUIDAligned(
            core::ptr::addr_of_mut!((*Property).Set),
            ((*PropertySet).Set).cast_mut(),
        ));

        Index = 0;
        while Index < (*PropertySet).PropertiesCount {
            // check if they got the same property id
            if (*(*PropertySet).PropertyItem.add(Index as usize)).PropertyId == (*Property).Id {
                // found item
                (*PropertyRequest).PropertyItem = (*(*PropertySet).PropertyItem.add(Index as usize))
                    .Relations as *const PCPROPERTY_ITEM;

                // done
                break;
            }
            Index += 1;
        }
    }

    // check if there has been a property set item attached
    if (*PropertyRequest).PropertyItem.is_null() {
        // is topology node id valid
        if (*PropertyRequest).Node < (*(*Descriptor).DeviceDescriptor).NodeCount {
            // get node descriptor
            NodeDescriptor = (((*(*Descriptor).DeviceDescriptor).Nodes as usize)
                + ((*PropertyRequest).Node as usize)
                    * ((*(*Descriptor).DeviceDescriptor).NodeSize as usize))
                as PPCNODE_DESCRIPTOR;

            // get node automation table
            NodeAutomation = (*NodeDescriptor).AutomationTable as PPCAUTOMATION_TABLE;

            // has it got a automation table
            if !NodeAutomation.is_null() {
                // now scan the properties and check if it supports this request
                PropertyItem = (*NodeAutomation).Properties as PPCPROPERTY_ITEM;
                Index = 0;
                while Index < (*NodeAutomation).PropertyCount {
                    // are they same property
                    if IsEqualGUIDAligned(
                        ((*PropertyItem).Set).cast_mut(),
                        core::ptr::addr_of_mut!((*Property).Set),
                    ) != false
                    {
                        if (*PropertyItem).Id == (*Property).Id {
                            // found match
                            (*PropertyRequest).PropertyItem = PropertyItem;
                            DPRINT!(
                                b"Using property item %p\n\0".as_ptr() as *const i8,
                                PropertyItem,
                            );
                            // done
                            break;
                        }
                    }

                    // move to next property item
                    PropertyItem = ((PropertyItem as usize)
                        + (*NodeAutomation).PropertyItemSize as usize)
                        as PPCPROPERTY_ITEM;
                    Index += 1;
                }
            }
        }
    }

    if !(*PropertyRequest).PropertyItem.is_null()
        && ((*(*PropertyRequest).PropertyItem).Handler).map_or(0, |f| f as usize) as usize != 0
    {
        // now call the handler
        let mut GuidBuffer: _UNICODE_STRING = core::mem::zeroed();
        RtlStringFromGUID(
            core::ptr::addr_of_mut!((*Property).Set),
            core::ptr::addr_of_mut!(GuidBuffer),
        );
        DPRINT!(
            b"Calling Node %lu MajorTarget %p MinorTarget %p PropertySet %S PropertyId %lu PropertyFlags %lx InstanceSize %lu ValueSize %lu Handler %p PropertyRequest %p PropertyItemFlags %lx PropertyItemId %lu\n\0"
                .as_ptr() as *const i8,
            (*PropertyRequest).Node,
            (*PropertyRequest).MajorTarget,
            (*PropertyRequest).MinorTarget,
            GuidBuffer.Buffer,
            (*Property).Id,
            (*Property).Flags,
            (*PropertyRequest).InstanceSize,
            (*PropertyRequest).ValueSize,
            (*(*PropertyRequest).PropertyItem).Handler,
            PropertyRequest,
            (*(*PropertyRequest).PropertyItem).Flags,
            (*(*PropertyRequest).PropertyItem).Id,
        );
        RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidBuffer));
        Status = (((*(*PropertyRequest).PropertyItem).Handler).unwrap_unchecked())(PropertyRequest);
        DPRINT!(
            b"Status %lx ValueSize %lu Information %lu\n\0".as_ptr() as *const i8,
            Status,
            (*PropertyRequest).ValueSize,
            (*Irp).IoStatus.Information,
        );
        (*Irp).IoStatus.Information = (*PropertyRequest).ValueSize as ULONG_PTR;

        if Status != STATUS_PENDING {
            // free property request
            FreeItem((PropertyRequest).cast(), TAG_PORTCLASS);
        }
    } else {
        FreeItem((PropertyRequest).cast(), TAG_PORTCLASS);
        Status = STATUS_NOT_FOUND;
    }

    /* done */
    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn PcAddToPropertyTable(SubDeviceDescriptor: PSUBDEVICE_DESCRIPTOR, PropertyItem: PPCPROPERTY_ITEM, bNode: ULONG) -> NTSTATUS {
    let mut bFound: ULONG = (FALSE) as ULONG;
    let mut Index: ULONG;
    let mut PropertySetIndex: ULONG = 0;
    let mut PropertySetItemIndex: ULONG = 0;
    let mut NewPropertySet: PKSPROPERTY_SET;
    let mut FilterPropertyItem: PKSPROPERTY_ITEM;
    let mut NewFilterPropertyItem: PKSPROPERTY_ITEM;
    let mut Guid: LPGUID;

    // first step check if the property set is present already
    Index = 0;
    while Index < (*SubDeviceDescriptor).FilterPropertySetCount {
        if IsEqualGUIDAligned(
            (*(*SubDeviceDescriptor).FilterPropertySet.add(Index as usize)).Set,
            (*PropertyItem).Set,
        ) != false
        {
            // property set is already present
            bFound = (TRUE) as ULONG;
            PropertySetIndex = Index;

            // break out
            break;
        }
        Index += 1;
    }

    // is the property set present
    if bFound == 0 {
        // need to allocate a property set
        NewPropertySet = AllocateItem(
            NonPagedPool,
            ((((*SubDeviceDescriptor).FilterPropertySetCount + 1) as usize)
                * core::mem::size_of::<KSPROPERTY_SET>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as PKSPROPERTY_SET;
        if NewPropertySet.is_null() {
            // out of memory
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // need to allocate property set guid
        Guid = AllocateItem(
            NonPagedPool,
            (core::mem::size_of::<GUID>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as LPGUID;
        if Guid.is_null() {
            // out of memory
            FreeItem((NewPropertySet).cast(), TAG_PORTCLASS);
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // are any existing property sets
        if (*SubDeviceDescriptor).FilterPropertySetCount != 0 {
            // copy property sets
            core::ptr::copy(
                (*SubDeviceDescriptor).FilterPropertySet as *const u8,
                NewPropertySet as *mut u8,
                ((*SubDeviceDescriptor).FilterPropertySetCount as usize)
                    * core::mem::size_of::<KSPROPERTY_SET>(),
            );

            // release memory
            FreeItem(((*SubDeviceDescriptor).FilterPropertySet).cast(), TAG_PORTCLASS);
        }

        // store new property set descriptors
        (*SubDeviceDescriptor).FilterPropertySet = NewPropertySet;

        // store index
        PropertySetIndex = (*SubDeviceDescriptor).FilterPropertySetCount;

        // increment property set count
        (*SubDeviceDescriptor).FilterPropertySetCount += 1;

        // copy property guid
        core::ptr::copy(
            (*PropertyItem).Set as *const u8,
            Guid as *mut u8,
            core::mem::size_of::<GUID>(),
        );

        // initialize property set
        (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).Set = Guid;
        (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount =
            0;
    }

    // as the property set has been identified, now search for duplicate property set item entries
    FilterPropertyItem = (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize))
        .PropertyItem as PKSPROPERTY_ITEM;
    bFound = (FALSE) as ULONG;

    Index = 0;
    while Index < (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount {
        // now search for an equal property set item
        if (*FilterPropertyItem).PropertyId == (*PropertyItem).Id {
            // found existing property set item
            bFound = (TRUE) as ULONG;
            PropertySetItemIndex = Index;
            break;
        }

        // move to next entry
        FilterPropertyItem = FilterPropertyItem.add(1);
        Index += 1;
    }

    if bFound == 0 {
        // need to allocate memory for new property set item
        NewFilterPropertyItem = AllocateItem(
            NonPagedPool,
            ((((*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount
                + 1) as usize)
                * core::mem::size_of::<KSPROPERTY_ITEM>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as PKSPROPERTY_ITEM;
        if NewFilterPropertyItem.is_null() {
            // out of memory
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // are any existing property set items
        if (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount != 0 {
            // copy property item sets
            core::ptr::copy(
                (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertyItem as *const u8,
                NewFilterPropertyItem as *mut u8,
                ((*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount as usize)
                    * core::mem::size_of::<KSPROPERTY_ITEM>(),
            );

            // release old descriptors
            FreeItem(
                (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertyItem as PVOID,
                TAG_PORTCLASS,
            );
        }

        // store new descriptor
        (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertyItem =
            NewFilterPropertyItem;

        // store index
        PropertySetItemIndex =
            (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount;

        // increment property item set count
        (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize)).PropertiesCount += 1;

        // now initialize property item
        FilterPropertyItem = (*(*SubDeviceDescriptor).FilterPropertySet.add(PropertySetIndex as usize))
            .PropertyItem
            .add(PropertySetItemIndex as usize) as PKSPROPERTY_ITEM;
        (*FilterPropertyItem).PropertyId = (*PropertyItem).Id;
        (*FilterPropertyItem).MinProperty = core::mem::size_of::<KSPROPERTY>() as _;
        (*FilterPropertyItem).MinData = 0;

        // are any set operations supported
        if ((*PropertyItem).Flags & PCPROPERTY_ITEM_FLAG_SET) != 0 {
            // setup handler
            (*FilterPropertyItem).__bindgen_anon_2.SetPropertyHandler = Some(PropertyItemDispatch);
        }

        // are set operation supported
        if ((*PropertyItem).Flags & PCPROPERTY_ITEM_FLAG_GET) != 0 {
            // setup handler
            (*FilterPropertyItem).__bindgen_anon_1.GetPropertyHandler = Some(PropertyItemDispatch);
        }

        // are get operations supported
        if ((*PropertyItem).Flags & PCPROPERTY_ITEM_FLAG_GET) != 0 {
            // setup handler
            (*FilterPropertyItem).__bindgen_anon_1.GetPropertyHandler = Some(PropertyItemDispatch);
        }

        // are basic support operations supported
        if ((*PropertyItem).Flags & PCPROPERTY_ITEM_FLAG_BASICSUPPORT) != 0 {
            // setup handler
            (*FilterPropertyItem).SupportHandler = Some(PropertyItemDispatch);
        }

        if bNode == 0 {
            // store property item in relations
            // only store property item of filter properties / pin properties
            // because filter & pin properties do not require a specific context
            // on the other hand node properties are specifically bound to a node

            (*FilterPropertyItem).Relations = PropertyItem as *const KSPROPERTY;
        }
    } else {
        // property set item handler already present

        if bNode != 0 {
            // filter & pin properties should not be exposed on a node
        } else {
            // node properties should not be exposed on a filter & pin
        }
    }

    // done
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "C" fn PcCaptureFormat(
    Unknown: LONG,
    Unknown2: LONG,
    Unknown3: LONG,
    Unknown4: LONG,
) -> NTSTATUS {
    // UNIMPLEMENTED;
    STATUS_NOT_IMPLEMENTED
}
#[no_mangle]
pub unsafe extern "C" fn DumpAutomationTable(
    AutomationTable: PPCAUTOMATION_TABLE,
    DebugPrefix: LPCWSTR,
    DebugIndentation: LPCWSTR,
) {
    let mut PropertyItem: PPCPROPERTY_ITEM = core::ptr::null_mut();
    let mut EventItem: PPCEVENT_ITEM = core::ptr::null_mut();
    let mut MethodItem: PPCMETHOD_ITEM = core::ptr::null_mut();
    let mut Index: u32;
    let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

    if AutomationTable.is_null() {
        // no table
        return;
    }

    DPRINT!("=====================================================================\n");
    DPRINT!("%S%S AutomationTable %p\n", DebugIndentation, DebugPrefix, AutomationTable);
    DPRINT!("%S%S PropertyCount %lu\n", DebugIndentation, DebugPrefix, (*AutomationTable).PropertyCount);
    DPRINT!("%S%S EventCount %lu\n", DebugIndentation, DebugPrefix, (*AutomationTable).EventCount);
    DPRINT!("%S%S MethodCount %lu\n", DebugIndentation, DebugPrefix, (*AutomationTable).MethodCount);

    // print properties
    if (*AutomationTable).PropertyCount != 0 {
        if (*AutomationTable).PropertyItemSize >= (core::mem::size_of::<PCPROPERTY_ITEM>()) as u32 {
            // get property item
            PropertyItem = (*AutomationTable).Properties as PPCPROPERTY_ITEM;

            // sanity check

            // display all properties associated
            Index = 0;
            while Index < (*AutomationTable).PropertyCount {
                // convert to printable string
                RtlStringFromGUID((*PropertyItem).Set, core::ptr::addr_of_mut!(GuidString));
                DPRINT!("%SPropertyItemIndex %lu %p GUID %S Id %u Flags %x\n", DebugIndentation, Index, PropertyItem, GuidString.Buffer, (*PropertyItem).Id, (*PropertyItem).Flags);
                RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
                // move to next item
                PropertyItem = ((PropertyItem as usize) + ((*AutomationTable).PropertyItemSize as usize)) as PPCPROPERTY_ITEM;
                Index += 1;
            }
        } else {
            DPRINT1!("DRIVER BUG: property item must be at least %lu but got %lu\n", (core::mem::size_of::<PCPROPERTY_ITEM>()) as u32, (*AutomationTable).PropertyItemSize);
        }
    }

    // print events
    if (*AutomationTable).EventCount != 0 {
        if (*AutomationTable).EventItemSize >= (core::mem::size_of::<PCEVENT_ITEM>()) as u32 {
            // get first event item
            EventItem = (*AutomationTable).Events as PPCEVENT_ITEM;

            // sanity check

            Index = 0;
            while Index < (*AutomationTable).EventCount {
                // convert to printable string
                RtlStringFromGUID((*EventItem).Set, core::ptr::addr_of_mut!(GuidString));
                DPRINT!("%SEventItemIndex %lu %p GUID %S Id %u Flags %x\n", DebugIndentation, Index, EventItem, GuidString.Buffer, (*EventItem).Id, (*EventItem).Flags);
                RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));

                // move to next item
                EventItem = ((EventItem as usize) + ((*AutomationTable).EventItemSize as usize)) as PPCEVENT_ITEM;
                Index += 1;
            }
        } else {
            DPRINT1!("DRIVER BUG: event item must be at least %lu but got %lu\n", (core::mem::size_of::<PCEVENT_ITEM>()) as u32, (*AutomationTable).EventItemSize);
        }
    }

    // print methods
    if (*AutomationTable).MethodCount != 0 {
        if (*AutomationTable).MethodItemSize >= (core::mem::size_of::<PCMETHOD_ITEM>()) as u32 {
            // get first event item
            MethodItem = (*AutomationTable).Methods as PPCMETHOD_ITEM;

            // sanity check

            Index = 0;
            while Index < (*AutomationTable).MethodCount {
                // convert to printable string
                RtlStringFromGUID((*MethodItem).Set, core::ptr::addr_of_mut!(GuidString));
                DPRINT!("%SMethodItemIndex %lu %p GUID %S Id %u Flags %x\n", DebugIndentation, Index, MethodItem, GuidString.Buffer, (*MethodItem).Id, (*MethodItem).Flags);
                RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));

                // move to next item
                MethodItem = ((MethodItem as usize) + ((*AutomationTable).MethodItemSize as usize)) as PPCMETHOD_ITEM;
                Index += 1;
            }
        } else {
            DPRINT1!("DRIVER BUG: method item must be at least %lu but got %lu\n", (core::mem::size_of::<PCEVENT_ITEM>()) as u32, (*AutomationTable).MethodItemSize);
        }
    }
    DPRINT!("=====================================================================\n");
}
#[no_mangle]
pub unsafe extern "C" fn DumpFilterDescriptor(FilterDescription: PPCFILTER_DESCRIPTOR) {
    let mut Index: ULONG;
    let mut Buffer: [u16; 30] = core::mem::zeroed();
    let mut GuidString: _UNICODE_STRING = core::mem::zeroed();
    let mut PinDescriptor: PPCPIN_DESCRIPTOR = core::ptr::null_mut();
    let mut NodeDescriptor: PPCNODE_DESCRIPTOR = core::ptr::null_mut();

    DPRINT!("======================\n");
    DPRINT!("Descriptor Automation Table %p\n", (*FilterDescription).AutomationTable);
    DPRINT!("PinCount %lu PinSize %lu StandardSize %lu\n", (*FilterDescription).PinCount, (*FilterDescription).PinSize, core::mem::size_of::<PCPIN_DESCRIPTOR>());
    DPRINT!("NodeCount %lu NodeSize %lu StandardSize %lu\n", (*FilterDescription).NodeCount, (*FilterDescription).NodeSize, core::mem::size_of::<PCNODE_DESCRIPTOR>());

    // dump filter description table
    DumpAutomationTable((*FilterDescription).AutomationTable as PPCAUTOMATION_TABLE, CPP_COM_WSTR_DB4464ADBC5C.as_ptr(), CPP_COM_WSTR_96A296D224F2.as_ptr());

    if (*FilterDescription).PinCount != 0
    {
        if (*FilterDescription).PinSize >= core::mem::size_of::<PCPIN_DESCRIPTOR>() as u32
        {
            // get first pin
            PinDescriptor = (*FilterDescription).Pins as PPCPIN_DESCRIPTOR;

            // sanity check

            Index = 0;
            while Index < (*FilterDescription).PinCount
            {
               // print prefix
               _swprintf(Buffer.as_mut_ptr(), CPP_COM_WSTR_B1CCD63C7248.as_ptr(), Index);

               DPRINT!("PinIndex %lu\n", Index);
               DPRINT!("DataFlow %lu, Communication %lu\n",
                   (*PinDescriptor).KsPinDescriptor.DataFlow, (*PinDescriptor).KsPinDescriptor.Communication);
               if !(*PinDescriptor).KsPinDescriptor.Category.is_null()
               {
                   RtlStringFromGUID((*PinDescriptor).KsPinDescriptor.Category, core::ptr::addr_of_mut!(GuidString));
                   DPRINT!("Category %S\n", GuidString.Buffer);
                   RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
               }
               if !(*PinDescriptor).KsPinDescriptor.Name.is_null()
               {
                   RtlStringFromGUID((*PinDescriptor).KsPinDescriptor.Name, core::ptr::addr_of_mut!(GuidString));
                   DPRINT!("Name %S\n", GuidString.Buffer);
                   RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
               }

               // dump automation table
               DumpAutomationTable((*PinDescriptor).AutomationTable as PPCAUTOMATION_TABLE, Buffer.as_mut_ptr(), CPP_COM_WSTR_F27C0439A02B.as_ptr());

               // move to next pin descriptor
               PinDescriptor = ((PinDescriptor as usize) + ((*FilterDescription).PinSize as usize)) as PPCPIN_DESCRIPTOR;
               Index += 1;
            }
        }
        else
        {
            DPRINT1!("DRIVER BUG: pin size smaller than minimum size\n");
        }
    }

    DPRINT!("=====================================================================\n");

    if !(*FilterDescription).Nodes.is_null()
    {
        if (*FilterDescription).NodeSize >= core::mem::size_of::<PCNODE_DESCRIPTOR>() as u32
        {
            // get first descriptor
            NodeDescriptor = (*FilterDescription).Nodes as PPCNODE_DESCRIPTOR;

            // sanity check

            Index = 0;
            while Index < (*FilterDescription).NodeCount
            {
                // print prefix
                _swprintf(Buffer.as_mut_ptr(), CPP_COM_WSTR_4602C003D10E.as_ptr(), Index);

                DPRINT!("NodeIndex %lu\n", Index);
                if !(*NodeDescriptor).Type.is_null()
                {
                    RtlStringFromGUID((*NodeDescriptor).Type, core::ptr::addr_of_mut!(GuidString));
                    DPRINT!("Type %S\n", GuidString.Buffer);
                    RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
                }
                if !(*NodeDescriptor).Name.is_null()
                {
                    RtlStringFromGUID((*NodeDescriptor).Name, core::ptr::addr_of_mut!(GuidString));
                    DPRINT!("Name %S\n", GuidString.Buffer);
                    RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
                }

                // dump automation table
                DumpAutomationTable((*NodeDescriptor).AutomationTable as PPCAUTOMATION_TABLE, Buffer.as_mut_ptr(), CPP_COM_WSTR_F27C0439A02B.as_ptr());

                // move to next node descriptor
                NodeDescriptor = ((NodeDescriptor as usize) + ((*FilterDescription).NodeSize as usize)) as PPCNODE_DESCRIPTOR;
                Index += 1;
            }
        }
        else
        {
            DPRINT1!("DRIVER BUG: node size smaller than standard descriptor size\n");
        }
    }

    DPRINT!("ConnectionCount: %lu\n", (*FilterDescription).ConnectionCount);

    if (*FilterDescription).ConnectionCount != 0
    {
        DPRINT!("------ Start of Nodes Connections ----------------\n");
        Index = 0;
        while Index < (*FilterDescription).ConnectionCount
        {
            DPRINT!("Index %lu FromNode %ld FromPin %ld -> ToNode %ld ToPin %ld\n", Index,
                    (*(*FilterDescription).Connections.add(Index as usize)).FromNode,
                    (*(*FilterDescription).Connections.add(Index as usize)).FromNodePin,
                    (*(*FilterDescription).Connections.add(Index as usize)).ToNode,
                    (*(*FilterDescription).Connections.add(Index as usize)).ToNodePin);
            Index += 1;
        }
        DPRINT!("------ End of Nodes Connections ----------------\n");
    }
    DPRINT!("======================\n");
}

#[no_mangle]
pub unsafe extern "system" fn PcCreateSubdeviceDescriptor(
    OutSubdeviceDescriptor: *mut *mut SUBDEVICE_DESCRIPTOR,
    InterfaceCount: ULONG,
    InterfaceGuids: *mut GUID,
    IdentifierCount: ULONG,
    Identifier: *mut KSIDENTIFIER,
    FilterPropertiesCount: ULONG,
    FilterProperties: *mut KSPROPERTY_SET,
    Unknown1: ULONG,
    Unknown2: ULONG,
    PinPropertiesCount: ULONG,
    PinProperties: *mut KSPROPERTY_SET,
    EventSetCount: ULONG,
    EventSet: *mut KSEVENT_SET,
    FilterDescription: PPCFILTER_DESCRIPTOR,
) -> NTSTATUS {
    let mut Descriptor: *mut SUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut Index: ULONG = 0;
    let mut SubIndex: ULONG = 0;
    let mut Status: NTSTATUS = STATUS_INSUFFICIENT_RESOURCES;
    let mut SrcDescriptor: PPCPIN_DESCRIPTOR = core::ptr::null_mut();
    let mut NodeDescriptor: PPCNODE_DESCRIPTOR = core::ptr::null_mut();
    let mut PropertyItem: PPCPROPERTY_ITEM = core::ptr::null_mut();

    'cleanup: {
        // allocate subdevice descriptor
        Descriptor = AllocateItem(
            NonPagedPool,
            (core::mem::size_of::<SUBDEVICE_DESCRIPTOR>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as PSUBDEVICE_DESCRIPTOR;
        if Descriptor.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // initialize physical / symbolic link connection list
        InitializeListHead(core::ptr::addr_of_mut!((*Descriptor).SymbolicLinkList));
        InitializeListHead(core::ptr::addr_of_mut!((*Descriptor).PhysicalConnectionList));

        //FIXME add driver category guids
        (*Descriptor).Interfaces = AllocateItem(
            NonPagedPool,
            (core::mem::size_of::<GUID>() * (InterfaceCount as usize)) as SIZE_T,
            TAG_PORTCLASS,
        ) as *mut GUID;
        if (*Descriptor).Interfaces.is_null() {
            break 'cleanup;
        }

        // copy interface guids
        RtlCopyMemory!(
            (*Descriptor).Interfaces as *mut core::ffi::c_void,
            InterfaceGuids as *const core::ffi::c_void,
            core::mem::size_of::<GUID>() * (InterfaceCount as usize),
        );
        (*Descriptor).InterfaceCount = InterfaceCount;

        DumpFilterDescriptor(FilterDescription);

        // are any property sets supported by the portcls
        if FilterPropertiesCount != 0 {
            // first allocate filter properties set
            (*Descriptor).FilterPropertySet = AllocateItem(
                NonPagedPool,
                (core::mem::size_of::<KSPROPERTY_SET>() * (FilterPropertiesCount as usize)) as SIZE_T,
                TAG_PORTCLASS,
            ) as PKSPROPERTY_SET;
            if (*Descriptor).FilterPropertySet.is_null() {
                break 'cleanup;
            }

            // now copy all filter property sets
            (*Descriptor).FilterPropertySetCount = FilterPropertiesCount;
            Index = 0;
            while Index < FilterPropertiesCount {
                // copy property set
                core::ptr::copy(
                    FilterProperties.add(Index as usize) as *const u8,
                    (*Descriptor).FilterPropertySet.add(Index as usize) as *mut u8,
                    core::mem::size_of::<KSPROPERTY_SET>(),
                );

                if (*(*Descriptor).FilterPropertySet.add(Index as usize)).PropertiesCount != 0 {
                    // copy property items to make sure they are dynamically allocated
                    (*(*Descriptor).FilterPropertySet.add(Index as usize)).PropertyItem = AllocateItem(
                        NonPagedPool,
                        (((*FilterProperties.add(Index as usize)).PropertiesCount as usize)
                            * core::mem::size_of::<KSPROPERTY_ITEM>()) as SIZE_T,
                        TAG_PORTCLASS,
                    ) as PKSPROPERTY_ITEM;
                    if (*(*Descriptor).FilterPropertySet.add(Index as usize)).PropertyItem.is_null() {
                        // no memory
                        break 'cleanup;
                    }

                    // copy filter property items
                    core::ptr::copy(
                        (*FilterProperties.add(Index as usize)).PropertyItem as *const u8,
                        (*(*Descriptor).FilterPropertySet.add(Index as usize)).PropertyItem as *mut u8,
                        ((*FilterProperties.add(Index as usize)).PropertiesCount as usize)
                            * core::mem::size_of::<KSPROPERTY_ITEM>(),
                    );
                }
                Index += 1;
            }
        }

        // now check if the filter descriptor supports filter properties
        if !(*FilterDescription).AutomationTable.is_null() {
            // get first entry
            PropertyItem = (*(*FilterDescription).AutomationTable).Properties as PPCPROPERTY_ITEM;

            // copy driver filter property sets
            Index = 0;
            while Index < (*(*FilterDescription).AutomationTable).PropertyCount {
                // add the property item
                Status = PcAddToPropertyTable(Descriptor, PropertyItem, (FALSE) as ULONG);

                // check for success
                if Status != STATUS_SUCCESS {
                    // goto cleanup
                    break 'cleanup;
                }

                // move to next entry
                PropertyItem = ((PropertyItem as usize)
                    + ((*(*FilterDescription).AutomationTable).PropertyItemSize as usize))
                    as PPCPROPERTY_ITEM;
                Index += 1;
            }
        }

        // check if the filter has pins
        if (*FilterDescription).PinCount != 0 {
            // allocate pin factory descriptors
            (*Descriptor).Factory.KsPinDescriptor = AllocateItem(
                NonPagedPool,
                (core::mem::size_of::<KSPIN_DESCRIPTOR>() * ((*FilterDescription).PinCount as usize)) as SIZE_T,
                TAG_PORTCLASS,
            ) as PKSPIN_DESCRIPTOR;
            if (*Descriptor).Factory.KsPinDescriptor.is_null() {
                break 'cleanup;
            }

            // allocate pin instance info
            (*Descriptor).Factory.Instances = AllocateItem(
                NonPagedPool,
                (((*FilterDescription).PinCount as usize)
                    * core::mem::size_of::<PIN_INSTANCE_INFO>()) as SIZE_T,
                TAG_PORTCLASS,
            ) as PPIN_INSTANCE_INFO;
            if (*Descriptor).Factory.Instances.is_null() {
                break 'cleanup;
            }

            // initialize pin factory descriptor
            (*Descriptor).Factory.PinDescriptorCount = (*FilterDescription).PinCount;
            (*Descriptor).Factory.PinDescriptorSize = core::mem::size_of::<KSPIN_DESCRIPTOR>() as _;

            // grab first entry
            SrcDescriptor = (*FilterDescription).Pins as PPCPIN_DESCRIPTOR;

            // copy pin factories
            Index = 0;
            while Index < (*FilterDescription).PinCount {
                // copy pin descriptor
                core::ptr::copy(
                    core::ptr::addr_of_mut!((*SrcDescriptor).KsPinDescriptor) as *const u8,
                    (*Descriptor).Factory.KsPinDescriptor.add(Index as usize) as *mut u8,
                    core::mem::size_of::<KSPIN_DESCRIPTOR>(),
                );

                // initialize pin factory instance data
                (*(*Descriptor).Factory.Instances.add(Index as usize)).CurrentPinInstanceCount = 0;
                (*(*Descriptor).Factory.Instances.add(Index as usize)).MaxFilterInstanceCount = (*SrcDescriptor).MaxFilterInstanceCount;
                (*(*Descriptor).Factory.Instances.add(Index as usize)).MaxGlobalInstanceCount = (*SrcDescriptor).MaxGlobalInstanceCount;
                (*(*Descriptor).Factory.Instances.add(Index as usize)).MinFilterInstanceCount = (*SrcDescriptor).MinFilterInstanceCount;

                // check if the descriptor has an automation table
                if !(*SrcDescriptor).AutomationTable.is_null() {
                    // it has, grab first entry
                    PropertyItem = (*(*SrcDescriptor).AutomationTable).Properties as PPCPROPERTY_ITEM;

                    // now add all supported property items
                    SubIndex = 0;
                    while SubIndex < (*(*SrcDescriptor).AutomationTable).PropertyCount {
                        // add the property item to the table
                        Status = PcAddToPropertyTable(Descriptor, PropertyItem, (FALSE) as ULONG);

                        // check for success
                        if Status != STATUS_SUCCESS {
                            // goto cleanup
                            break 'cleanup;
                        }

                        // move to next entry
                        PropertyItem = ((PropertyItem as usize)
                            + ((*(*SrcDescriptor).AutomationTable).PropertyItemSize as usize))
                            as PPCPROPERTY_ITEM;
                        SubIndex += 1;
                    }
                }

                // move to next entry
                SrcDescriptor = ((SrcDescriptor as usize)
                    + ((*FilterDescription).PinSize as usize))
                    as PPCPIN_DESCRIPTOR;
                Index += 1;
            }
        }

        // allocate topology descriptor
        (*Descriptor).Topology = AllocateItem(
            NonPagedPool,
            (core::mem::size_of::<KSTOPOLOGY>()) as SIZE_T,
            TAG_PORTCLASS,
        ) as PKSTOPOLOGY;
        if (*Descriptor).Topology.is_null() {
            break 'cleanup;
        }

        // are there any connections
        if (*FilterDescription).ConnectionCount != 0 {
            // allocate connection descriptor
            (*(*Descriptor).Topology).TopologyConnections = AllocateItem(
                NonPagedPool,
                (core::mem::size_of::<KSTOPOLOGY_CONNECTION>()
                    * ((*FilterDescription).ConnectionCount as usize)) as SIZE_T,
                TAG_PORTCLASS,
            ) as PKSTOPOLOGY_CONNECTION;
            if (*(*Descriptor).Topology).TopologyConnections.is_null() {
                break 'cleanup;
            }

            // copy connection descriptor
            core::ptr::copy(
                (*FilterDescription).Connections as *const u8,
                (*(*Descriptor).Topology).TopologyConnections as *mut u8,
                ((*FilterDescription).ConnectionCount as usize)
                    * core::mem::size_of::<PCCONNECTION_DESCRIPTOR>(),
            );

            // store connection count
            (*(*Descriptor).Topology).TopologyConnectionsCount = (*FilterDescription).ConnectionCount;
        }

        // does the filter have nodes
        if (*FilterDescription).NodeCount != 0 {
            // allocate topology node types array
            (*(*Descriptor).Topology).TopologyNodes = AllocateItem(
                NonPagedPool,
                (core::mem::size_of::<GUID>() * ((*FilterDescription).NodeCount as usize)) as SIZE_T,
                TAG_PORTCLASS,
            ) as *const GUID;
            if (*(*Descriptor).Topology).TopologyNodes.is_null() {
                break 'cleanup;
            }

            // allocate topology node names array
            (*(*Descriptor).Topology).TopologyNodesNames = AllocateItem(
                NonPagedPool,
                (core::mem::size_of::<GUID>() * ((*FilterDescription).NodeCount as usize)) as SIZE_T,
                TAG_PORTCLASS,
            ) as *const GUID;
            if (*(*Descriptor).Topology).TopologyNodesNames.is_null() {
                break 'cleanup;
            }

            // grab first entry
            NodeDescriptor = (*FilterDescription).Nodes as PPCNODE_DESCRIPTOR;

            // iterate all nodes and copy node types / names and node properties
            Index = 0;
            while Index < (*FilterDescription).NodeCount {
                // does it have a type
                if !(*NodeDescriptor).Type.is_null() {
                    // copy node type
                    core::ptr::copy(
                        (*NodeDescriptor).Type as *const u8,
                        (*(*Descriptor).Topology).TopologyNodes.add(Index as usize) as *mut u8,
                        core::mem::size_of::<GUID>(),
                    );
                }

                // does it have a node name
                if !(*NodeDescriptor).Name.is_null() {
                    // copy node name
                    core::ptr::copy(
                        (*NodeDescriptor).Name as *const u8,
                        (*(*Descriptor).Topology).TopologyNodesNames.add(Index as usize) as *mut u8,
                        core::mem::size_of::<GUID>(),
                    );
                }

                // check if has an automation table
                if !(*NodeDescriptor).AutomationTable.is_null() {
                    // grab first entry
                    PropertyItem = (*(*NodeDescriptor).AutomationTable).Properties as PPCPROPERTY_ITEM;

                    // copy all node properties into the global property set
                    SubIndex = 0;
                    while SubIndex < (*(*NodeDescriptor).AutomationTable).PropertyCount {
                        // add to property set
                        Status = PcAddToPropertyTable(Descriptor, PropertyItem, (TRUE) as ULONG);

                        // check for success
                        if Status != STATUS_SUCCESS {
                            // failed
                            break 'cleanup;
                        }

                        // move to next property item
                        PropertyItem = ((PropertyItem as usize)
                            + ((*(*NodeDescriptor).AutomationTable).PropertyItemSize as usize))
                            as PPCPROPERTY_ITEM;
                        SubIndex += 1;
                    }
                }

                // move to next descriptor
                NodeDescriptor = ((NodeDescriptor as usize)
                    + ((*FilterDescription).NodeSize as usize))
                    as PPCNODE_DESCRIPTOR;
                Index += 1;
            }

            // now store the topology node count
            (*(*Descriptor).Topology).TopologyNodesCount = (*FilterDescription).NodeCount;
        }

        // store descriptor
        (*Descriptor).DeviceDescriptor = FilterDescription;

        // store result
        *OutSubdeviceDescriptor = Descriptor;
        // done
        return STATUS_SUCCESS;
    }

    // cleanup:
    // Status holds the result of the last property added: a success here means that an
    // allocation after it failed.
    if NT_SUCCESS!(Status) {
        Status = STATUS_INSUFFICIENT_RESOURCES;
    }
    if !Descriptor.is_null() {
        if !(*Descriptor).Interfaces.is_null() {
            FreeItem(((*Descriptor).Interfaces).cast(), TAG_PORTCLASS);
        }

        if !(*Descriptor).Factory.KsPinDescriptor.is_null() {
            FreeItem(((*Descriptor).Factory.KsPinDescriptor).cast(), TAG_PORTCLASS);
        }

        FreeItem((Descriptor).cast(), TAG_PORTCLASS);
    }
    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn PcValidateConnectRequest(Irp: PIRP, Factory: *mut KSPIN_FACTORY, Connect: *mut PKSPIN_CONNECT) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut Descriptor: PKSPIN_DESCRIPTOR;

    Status = KsValidateConnectRequest(Irp, (*Factory).PinDescriptorCount, (*Factory).KsPinDescriptor, Connect);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    // Every port's pin Init instantiates only a SINK pin flowing in or out. The C passed a
    // create for any other pin (a bridge pin, KSPIN_COMMUNICATION_NONE) through to Init, which
    // spun `while(TRUE)` in the caller's thread: one user-mode KsCreatePin on an AC97 wave
    // filter's pin 1 wedged that thread in the kernel for good. Refuse it here instead.
    Descriptor = (*Factory).KsPinDescriptor.add((*(*Connect)).PinId as usize);
    if (*Descriptor).Communication != KSPIN_COMMUNICATION_SINK ||
        ((*Descriptor).DataFlow != KSPIN_DATAFLOW_IN && (*Descriptor).DataFlow != KSPIN_DATAFLOW_OUT)
    {
        DPRINT1!("PcValidateConnectRequest: pin %u is not instantiable (Communication %u DataFlow %u)\n",
                (*(*Connect)).PinId, (*Descriptor).Communication, (*Descriptor).DataFlow);
        return STATUS_INVALID_DEVICE_REQUEST;
    }
    return STATUS_SUCCESS;
}
