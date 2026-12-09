use crate::prelude::*;
use ntkrnl_sys::ddk::{PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn HandlePropertyInstances(IoStatus: PIO_STATUS_BLOCK, Request: PKSIDENTIFIER, Data: PVOID, Descriptor: PSUBDEVICE_DESCRIPTOR, Global: BOOL, SubDevice: *mut ISubdevice) -> NTSTATUS {
    let mut Instances: *mut KSPIN_CINSTANCES;
    let Pin: *mut KSP_PIN = Request as *mut KSP_PIN;
    let mut FilterNecessary: ULONG = 0;
    let mut FilterCurrent: ULONG = 0;
    let mut FilterPossible: ULONG = 0;
    let mut GlobalCurrent: ULONG = 0;
    let mut GlobalPossible: ULONG = 0;
    let mut Status: NTSTATUS;

    if (*Pin).PinId >= (*Descriptor).Factory.PinDescriptorCount {
        (*IoStatus).Information = 0;
        (*IoStatus).__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
        return STATUS_INVALID_PARAMETER;
    }

    Instances = Data as *mut KSPIN_CINSTANCES;

    // check if the miniport supports the IPinCount interface
    Status = (*SubDevice).PinCount((*Pin).PinId, core::ptr::addr_of_mut!(FilterNecessary), core::ptr::addr_of_mut!(FilterCurrent), core::ptr::addr_of_mut!(FilterPossible), core::ptr::addr_of_mut!(GlobalCurrent), core::ptr::addr_of_mut!(GlobalPossible));

    if NT_SUCCESS!(Status) {
        if Global != 0 {
            (*Instances).PossibleCount = GlobalPossible;
            (*Instances).CurrentCount = GlobalCurrent;
        } else {
            (*Instances).PossibleCount = FilterPossible;
            (*Instances).CurrentCount = FilterCurrent;
        }
    } else {
        if Global != 0 {
            (*Instances).PossibleCount = (*((*Descriptor).Factory.Instances).add((*Pin).PinId as usize)).MaxGlobalInstanceCount;
        } else {
            (*Instances).PossibleCount = (*((*Descriptor).Factory.Instances).add((*Pin).PinId as usize)).MaxFilterInstanceCount;
        }

        (*Instances).CurrentCount = (*((*Descriptor).Factory.Instances).add((*Pin).PinId as usize)).CurrentPinInstanceCount;
    }

    (*IoStatus).Information = (core::mem::size_of::<KSPIN_CINSTANCES>()) as _;
    (*IoStatus).__bindgen_anon_1.Status = STATUS_SUCCESS;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn HandleNecessaryPropertyInstances(IoStatus: PIO_STATUS_BLOCK, Request: PKSIDENTIFIER, Data: PVOID, Descriptor: PSUBDEVICE_DESCRIPTOR, SubDevice: *mut ISubdevice) -> NTSTATUS {
    let mut Result: PULONG;
    let mut Pin: *mut KSP_PIN = Request as *mut KSP_PIN;
    let mut FilterNecessary: ULONG = 0;
    let mut FilterCurrent: ULONG = 0;
    let mut FilterPossible: ULONG = 0;
    let mut GlobalCurrent: ULONG = 0;
    let mut GlobalPossible: ULONG = 0;
    let mut Status: NTSTATUS;

    if (*Pin).PinId >= (*Descriptor).Factory.PinDescriptorCount {
        (*IoStatus).Information = 0;
        (*IoStatus).__bindgen_anon_1.Status = STATUS_INVALID_PARAMETER;
        return STATUS_INVALID_PARAMETER;
    }

    Result = Data as PULONG;

    // check if the miniport supports the IPinCount interface
    Status = (*SubDevice).PinCount(
        (*Pin).PinId,
        core::ptr::addr_of_mut!(FilterNecessary),
        core::ptr::addr_of_mut!(FilterCurrent),
        core::ptr::addr_of_mut!(FilterPossible),
        core::ptr::addr_of_mut!(GlobalCurrent),
        core::ptr::addr_of_mut!(GlobalPossible),
    );

    if NT_SUCCESS!(Status) {
        *Result = FilterNecessary;
    } else {
        *Result = (*((*Descriptor).Factory.Instances).add((*Pin).PinId as usize)).MinFilterInstanceCount;
    }

    (*IoStatus).Information = core::mem::size_of::<ULONG>() as _;
    (*IoStatus).__bindgen_anon_1.Status = STATUS_SUCCESS;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn HandleDataIntersection(IoStatus: PIO_STATUS_BLOCK, Request: PKSIDENTIFIER, Data: PVOID, DataLength: ULONG, Descriptor: PSUBDEVICE_DESCRIPTOR, SubDevice: *mut ISubdevice) -> NTSTATUS {
    let mut Pin: *mut KSP_PIN = Request as *mut KSP_PIN;
    let mut MultipleItem: PKSMULTIPLE_ITEM;
    let mut DataRange: PKSDATARANGE;
    let mut Status: NTSTATUS = STATUS_NO_MATCH;
    let mut Index: ULONG;
    let mut Length: ULONG = 0;

    // Access parameters
    MultipleItem = Pin.add(1 as usize) as PKSMULTIPLE_ITEM;
    DataRange = MultipleItem.add(1 as usize) as PKSDATARANGE;

    Index = 0;
    while Index < (*MultipleItem).Count {
        // Call miniport's proprietary handler
        PC_ASSERT!((*((*Descriptor).Factory.KsPinDescriptor).add((*Pin).PinId as usize)).DataRangesCount);
        PC_ASSERT!((*((*((*Descriptor).Factory.KsPinDescriptor).add((*Pin).PinId as usize)).DataRanges).add(0 as usize)));
        Status = (*SubDevice).DataRangeIntersection((*Pin).PinId, DataRange, (*((*((*Descriptor).Factory.KsPinDescriptor).add((*Pin).PinId as usize)).DataRanges).add(0 as usize)) as PKSDATARANGE,
                                                  DataLength, Data, core::ptr::addr_of_mut!(Length));

        if Status == STATUS_SUCCESS {
            (*IoStatus).Information = Length as _;
            break;
        }
        DataRange = ((DataRange as PUCHAR).add((*DataRange).__bindgen_anon_1.FormatSize as usize)) as PKSDATARANGE;
        Index += 1;
    }

    (*IoStatus).__bindgen_anon_1.Status = Status;
    return Status;
}
#[no_mangle]
pub unsafe extern "C" fn HandlePhysicalConnection(
    IoStatus: PIO_STATUS_BLOCK,
    Request: PKSIDENTIFIER,
    RequestLength: ULONG,
    Data: PVOID,
    DataLength: ULONG,
    Descriptor: PSUBDEVICE_DESCRIPTOR,
) -> NTSTATUS {
    let mut Pin: PKSP_PIN;
    let mut Entry: PLIST_ENTRY;
    //PKSPIN_PHYSICALCONNECTION Connection;
    let mut ConEntry: PPHYSICAL_CONNECTION_ENTRY;

    // get pin
    Pin = Request as PKSP_PIN;

    if RequestLength < core::mem::size_of::<KSP_PIN>() as ULONG {
        // input buffer must be at least sizeof KSP_PIN
        DPRINT!("input length too small\n");
        return STATUS_INVALID_PARAMETER;
    }

    if IsListEmpty(core::ptr::addr_of_mut!((*Descriptor).PhysicalConnectionList)) != 0 {
        DPRINT!("no connection\n");
        return STATUS_NOT_FOUND;
    }

    // get first item
    Entry = (*Descriptor).PhysicalConnectionList.Flink;

    loop {
        ConEntry = CONTAINING_RECORD!(Entry, PHYSICAL_CONNECTION_ENTRY, Entry) as PPHYSICAL_CONNECTION_ENTRY;

        if (*ConEntry).FromPin == (*Pin).PinId {
            //Connection = (PKSPIN_PHYSICALCONNECTION)Data;
            DPRINT!("FoundEntry %S Size %u\n", (*ConEntry).Connection.SymbolicLinkName, (*ConEntry).Connection.Size);
            (*IoStatus).Information = (*ConEntry).Connection.Size as _;

            if DataLength == 0 {
                (*IoStatus).Information = (*ConEntry).Connection.Size as _;
                return STATUS_MORE_ENTRIES;
            }

            if DataLength < (*ConEntry).Connection.Size {
                return STATUS_BUFFER_TOO_SMALL;
            }

            RtlMoveMemory!(Data, core::ptr::addr_of_mut!((*ConEntry).Connection) as PVOID, (*ConEntry).Connection.Size as usize);
            return STATUS_SUCCESS;
        }

        // move to next item
        Entry = (*Entry).Flink;

        if Entry == core::ptr::addr_of_mut!((*Descriptor).PhysicalConnectionList) {
            break;
        }
    }

    (*IoStatus).Information = 0 as _;
    return STATUS_NOT_FOUND;
}
#[no_mangle]
pub unsafe extern "system" fn PinPropertyHandler(Irp: PIRP, Request: PKSIDENTIFIER, Data: PVOID) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();
    //PKSOBJECT_CREATE_ITEM CreateItem;
    let mut Descriptor: PSUBDEVICE_DESCRIPTOR = core::ptr::null_mut();
    let mut IrpTarget: *mut IIrpTarget = core::ptr::null_mut();
    let mut Port: *mut IPort = core::ptr::null_mut();
    let mut SubDevice: *mut ISubdevice = core::ptr::null_mut();
    let mut DispatchContext: PDISPATCH_CONTEXT = core::ptr::null_mut();

    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;

    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;
    PC_ASSERT!(!Descriptor.is_null());

    // get current irp stack
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get dispatch context
    DispatchContext = (*(*IoStack).FileObject).FsContext as PDISPATCH_CONTEXT;

    // Get the IrpTarget
    IrpTarget = (*DispatchContext).Target;
    PC_ASSERT!(!IrpTarget.is_null());

    // Get the parent
    Status = (*IrpTarget).QueryInterface(&IID_IPort, core::ptr::addr_of_mut!(Port) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        DPRINT!("Failed to obtain IPort interface from filter\n");
        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_UNSUCCESSFUL;
        return STATUS_UNSUCCESSFUL;
    }

    // Get private ISubdevice interface
    Status = (*Port).QueryInterface(&IID_ISubdevice, core::ptr::addr_of_mut!(SubDevice) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        DPRINT!("Failed to obtain ISubdevice interface from port driver\n");
        DbgBreakPoint();
        // Was `while(TRUE);`: fail the request instead of spinning the CPU forever.
        return Status;
    }

    // get current stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    match (*Request).Id {
        KSPROPERTY_PIN_CTYPES
        | KSPROPERTY_PIN_DATAFLOW
        | KSPROPERTY_PIN_DATARANGES
        | KSPROPERTY_PIN_INTERFACES
        | KSPROPERTY_PIN_MEDIUMS
        | KSPROPERTY_PIN_COMMUNICATION
        | KSPROPERTY_PIN_CATEGORY
        | KSPROPERTY_PIN_NAME
        | KSPROPERTY_PIN_PROPOSEDATAFORMAT => {
            Status = KsPinPropertyHandler(Irp, Request, Data, (*Descriptor).Factory.PinDescriptorCount, (*Descriptor).Factory.KsPinDescriptor);
        }
        KSPROPERTY_PIN_GLOBALCINSTANCES => {
            Status = HandlePropertyInstances(&mut (*Irp).IoStatus, Request, Data, Descriptor, (TRUE) as BOOL, SubDevice);
        }
        KSPROPERTY_PIN_CINSTANCES => {
            Status = HandlePropertyInstances(&mut (*Irp).IoStatus, Request, Data, Descriptor, (FALSE) as BOOL, SubDevice);
        }
        KSPROPERTY_PIN_NECESSARYINSTANCES => {
            Status = HandleNecessaryPropertyInstances(&mut (*Irp).IoStatus, Request, Data, Descriptor, SubDevice);
        }

        KSPROPERTY_PIN_DATAINTERSECTION => {
            Status = HandleDataIntersection(&mut (*Irp).IoStatus, Request, Data, (*IoStack).Parameters.DeviceIoControl.OutputBufferLength, Descriptor, SubDevice);
        }
        KSPROPERTY_PIN_PHYSICALCONNECTION => {
            Status = HandlePhysicalConnection(&mut (*Irp).IoStatus, Request, (*IoStack).Parameters.DeviceIoControl.InputBufferLength, Data, (*IoStack).Parameters.DeviceIoControl.OutputBufferLength, Descriptor);
        }
        KSPROPERTY_PIN_CONSTRAINEDDATARANGES => {
            UNIMPLEMENTED!();
            Status = STATUS_NOT_IMPLEMENTED;
        }
        _ => {
            UNIMPLEMENTED!();
            Status = STATUS_UNSUCCESSFUL;
        }
    }

    // Release reference
    (*Port).Release();

    // Release subdevice reference
    (*SubDevice).Release();

    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn TopologyPropertyHandler(
    Irp: PIRP,
    Request: PKSIDENTIFIER,
    Data: PVOID,
) -> NTSTATUS {
    let Descriptor: PSUBDEVICE_DESCRIPTOR;

    Descriptor = KSPROPERTY_ITEM_IRP_STORAGE!(Irp) as PSUBDEVICE_DESCRIPTOR;

    return KsTopologyPropertyHandler(Irp, Request, Data, (*Descriptor).Topology);
}
