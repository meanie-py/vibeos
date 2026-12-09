use crate::usbhub3::hubid_h_h::HubClearPortProperty;
use crate::usbhub3::hubid_h_h::HubSetPortProperty;
use crate::usbhub3::hubtunnel_cpp_h::HubUsb4BindPort;
use crate::prelude::*;
use ntkrnl_sys::ddk::{ANSI_STRING, GUID, PCANSI_STRING, PCSTR};
use core::ffi::c_void;

// strncmp is cdecl (ntoskrnl's CRT export): "system" decorated it _strncmp@12 on i386.
// WdfMemoryGetBuffer comes from kmdf-sys's dispatch, through the prelude.
extern "C" {
    fn strncmp(s1: PCSTR, s2: PCSTR, n: usize) -> core::ffi::c_int;
}

// ---- file-scope preamble (translated) ----
pub static HubUsb4HostProperty: [i8; 20] = [
    b'u' as i8, b's' as i8, b'b' as i8, b'4' as i8, b'-' as i8,
    b'h' as i8, b'o' as i8, b's' as i8, b't' as i8, b'-' as i8,
    b'i' as i8, b'n' as i8, b't' as i8, b'e' as i8, b'r' as i8,
    b'f' as i8, b'a' as i8, b'c' as i8, b'e' as i8, 0i8,
];


static mut HUB_ACPI_CREATE_HOST_NAME_UNUSED: u8 = 0;
unsafe extern "system" fn HubAcpiAllocate(Hub: *mut HubFdo, Bytes: usize, Memory: *mut WDFMEMORY, Buffer: *mut PVOID) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    Status = WdfMemoryCreate(core::ptr::addr_of_mut!(Attributes), NonPagedPool, HUB_TAG_HUB, Bytes, Memory, Buffer);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p ACPI buffer of %lu bytes failed 0x%lx\n", Hub, (Bytes as ULONG), Status);
        *Memory = core::ptr::null_mut();
        *Buffer = core::ptr::null_mut();
        return Status;
    }

    RtlZeroMemory!(*Buffer, Bytes);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubAcpiFree(Memory: WDFMEMORY) {
    if !Memory.is_null() {
        WdfObjectDelete((Memory).cast());
    }
}
unsafe extern "system" fn HubAcpiSend(
    Hub: *mut HubFdo,
    IoControlCode: ULONG,
    Input: WDFMEMORY,
    Output: WDFMEMORY,
    Information: PULONG_PTR,
) -> NTSTATUS {
    let mut InputDescriptor: WDF_MEMORY_DESCRIPTOR = core::mem::zeroed();
    let mut OutputDescriptor: WDF_MEMORY_DESCRIPTOR = core::mem::zeroed();

    WDF_MEMORY_DESCRIPTOR_INIT_HANDLE(core::ptr::addr_of_mut!(InputDescriptor), Input, core::ptr::null_mut());
    WDF_MEMORY_DESCRIPTOR_INIT_HANDLE(core::ptr::addr_of_mut!(OutputDescriptor), Output, core::ptr::null_mut());

    *Information = 0;
    return WdfIoTargetSendInternalIoctlSynchronously(
        WdfDeviceGetIoTarget((*Hub).m_Device),
        core::ptr::null_mut(),
        IoControlCode,
        core::ptr::addr_of_mut!(InputDescriptor),
        core::ptr::addr_of_mut!(OutputDescriptor),
        core::ptr::null_mut(),
        Information,
    );
}
unsafe extern "system" fn HubAcpiEvaluate(
    Hub: *mut HubFdo,
    Input: WDFMEMORY,
    Output: WDFMEMORY,
    CheckResultOnNoDevice: BOOLEAN,
) -> NTSTATUS {
    let Result: PACPI_EVAL_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as PACPI_EVAL_OUTPUT_BUFFER;
    let Method: PACPI_EVAL_INPUT_BUFFER_COMPLEX_EX = WdfMemoryGetBuffer(Input, core::ptr::null_mut()) as PACPI_EVAL_INPUT_BUFFER_COMPLEX_EX;
    let mut Information: ULONG_PTR = 0;
    let mut Status: NTSTATUS;

    Status = HubAcpiSend(Hub, IOCTL_ACPI_EVAL_METHOD_EX, Input, Output, core::ptr::addr_of_mut!(Information));
    if NT_SUCCESS!(Status) == false && !(CheckResultOnNoDevice != 0 && Status == STATUS_NO_SUCH_DEVICE) {
        if Status != STATUS_OBJECT_NAME_NOT_FOUND {
            // MethodName is UCHAR[4] with no NUL: by pointer, and %.4s (the C's %s overreads it).
            DPRINT1!("Hub %p ACPI %.4s failed 0x%lx\n", Hub, (*Method).MethodName.as_ptr(), Status);
        }
        return Status;
    }

    if (*Result).Signature != ACPI_EVAL_OUTPUT_BUFFER_SIGNATURE || (*Result).Count == 0 {
        DPRINT1!("Hub %p ACPI %.4s returned no usable result\n", Hub, (*Method).MethodName.as_ptr());
        return STATUS_ACPI_INVALID_DATA;
    }

    return Status;
}

unsafe extern "system" fn HubAcpiPrepareInput(
    Input: *mut ACPI_EVAL_INPUT_BUFFER_COMPLEX_EX,
    Device: PCANSI_STRING,
    Method: PCSTR,
    ArgumentCount: ULONG,
) -> NTSTATUS {
    if ((*Device).Length as usize + (HUB_ACPI_METHOD_SUFFIX as usize))
        > core::mem::size_of_val(&(*Input).MethodName)
    {
        DPRINT1!("ACPI device path %Z is too long for a method name\n", Device);
        return STATUS_INVALID_PARAMETER;
    }

    (*Input).Signature = ACPI_EVAL_INPUT_BUFFER_COMPLEX_SIGNATURE_EX;
    (*Input).Size = core::mem::size_of::<ACPI_EVAL_INPUT_BUFFER_COMPLEX_EX>() as ULONG;
    (*Input).ArgumentCount = ArgumentCount;

    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Input).MethodName) as *mut core::ffi::c_void,
        (*Device).Buffer as *const core::ffi::c_void,
        (*Device).Length as usize,
    );
    (*Input).MethodName[(*Device).Length as usize] = b'.' as i8;
    RtlCopyMemory!(
        ((core::ptr::addr_of_mut!((*Input).MethodName) as *mut i8)
            .add((*Device).Length as usize + (1) as usize))
            as *mut core::ffi::c_void,
        Method as *const core::ffi::c_void,
        (4) as usize,
    );
    (*Input).MethodName[(*Device).Length as usize + (5) as usize] =
        (ANSI_NULL) as i8;
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubAcpiEvaluateMethod(Hub: *mut HubFdo, Device: PCANSI_STRING, Method: PCSTR, Output: WDFMEMORY) -> NTSTATUS {
    let mut Input: PACPI_EVAL_INPUT_BUFFER_COMPLEX_EX = core::ptr::null_mut();
    let mut InputMemory: WDFMEMORY = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    Status = HubAcpiAllocate(Hub, core::mem::size_of::<ACPI_EVAL_INPUT_BUFFER_COMPLEX_EX>(), core::ptr::addr_of_mut!(InputMemory), core::ptr::addr_of_mut!(Input) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = HubAcpiPrepareInput(Input, Device, Method, 0);
    if NT_SUCCESS!(Status) {
        RtlZeroMemory!(WdfMemoryGetBuffer(Output, core::ptr::null_mut()), HUB_ACPI_RESULT_BYTES);
        Status = HubAcpiEvaluate(Hub, InputMemory, Output, FALSE);
    }

    HubAcpiFree(InputMemory);
    return Status;
}
unsafe extern "system" fn HubAcpiEvaluateDsm(
    Hub: *mut HubFdo,
    Device: PCANSI_STRING,
    Function: ULONG,
    Output: WDFMEMORY,
) -> NTSTATUS {
    let mut Input: PACPI_EVAL_INPUT_BUFFER_COMPLEX_EX = core::ptr::null_mut();
    let mut Argument: PACPI_METHOD_ARGUMENT = core::ptr::null_mut();
    let mut InputMemory: WDFMEMORY = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    Status = HubAcpiAllocate(
        Hub,
        (HUB_DSM_INPUT_BYTES) as _,
        core::ptr::addr_of_mut!(InputMemory),
        core::ptr::addr_of_mut!(Input) as *mut PVOID,
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = HubAcpiPrepareInput(
        Input,
        Device,
        b"_DSM\0".as_ptr() as *const i8,
        4,
    );
    if !NT_SUCCESS!(Status) {
        HubAcpiFree(InputMemory);
        return Status;
    }

    Argument = ((*Input).Argument).as_mut_ptr();
    (*Argument).Type = (ACPI_METHOD_ARGUMENT_BUFFER as u16);
    (*Argument).DataLength = (core::mem::size_of::<GUID>() as ULONG) as u16;
    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(HubUsbDsmGuid) as *const u8,
        core::ptr::addr_of_mut!((*Argument).__bindgen_anon_1.Data) as *mut u8,
        core::mem::size_of::<GUID>(),
    );

    Argument = ACPI_METHOD_NEXT_ARGUMENT!(Argument);
    (*Argument).Type = (ACPI_METHOD_ARGUMENT_INTEGER as u16);
    (*Argument).DataLength = (core::mem::size_of::<ULONG>() as ULONG) as u16;
    (*Argument).__bindgen_anon_1.Argument = HUB_DSM_REVISION;

    Argument = ACPI_METHOD_NEXT_ARGUMENT!(Argument);
    (*Argument).Type = (ACPI_METHOD_ARGUMENT_INTEGER as u16);
    (*Argument).DataLength = (core::mem::size_of::<ULONG>() as ULONG) as u16;
    (*Argument).__bindgen_anon_1.Argument = Function;

    Argument = ACPI_METHOD_NEXT_ARGUMENT!(Argument);
    (*Argument).Type = (ACPI_METHOD_ARGUMENT_PACKAGE as u16);
    (*Argument).DataLength = 0;

    core::ptr::write_bytes(
        WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as *mut u8,
        0,
        HUB_ACPI_RESULT_BYTES as usize,
    );
    Status = HubAcpiEvaluate(Hub, InputMemory, Output, TRUE);

    HubAcpiFree(InputMemory);
    return Status;
}

unsafe extern "system" fn HubAcpiEnumChildren(Hub: *mut HubFdo, Output: WDFMEMORY, OutputBytes: usize) -> NTSTATUS {
    let Children: PACPI_ENUM_CHILDREN_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as PACPI_ENUM_CHILDREN_OUTPUT_BUFFER;
    let mut Input: PACPI_ENUM_CHILDREN_INPUT_BUFFER = core::ptr::null_mut();
    let mut InputMemory: WDFMEMORY = core::mem::zeroed();
    let mut Information: ULONG_PTR = 0;
    let mut Status: NTSTATUS;

    Status = HubAcpiAllocate(Hub, core::mem::size_of::<ACPI_ENUM_CHILDREN_INPUT_BUFFER>(), core::ptr::addr_of_mut!(InputMemory), core::ptr::addr_of_mut!(Input) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    (*Input).Signature = ACPI_ENUM_CHILDREN_INPUT_BUFFER_SIGNATURE;
    (*Input).Flags = ENUM_CHILDREN_IMMEDIATE_ONLY;
    (*Input).NameLength = 0;

    Status = HubAcpiSend(Hub, IOCTL_ACPI_ENUM_CHILDREN, InputMemory, Output, core::ptr::addr_of_mut!(Information));
    HubAcpiFree(InputMemory);

    if Status == STATUS_NOT_SUPPORTED {
        return Status;
    }

    if !NT_SUCCESS!(Status) && Status != STATUS_BUFFER_OVERFLOW {
        DPRINT1!("Hub %p ACPI child enumeration failed 0x%lx\n", Hub, Status);
        return Status;
    }

    if OutputBytes == core::mem::size_of::<ACPI_ENUM_CHILDREN_OUTPUT_BUFFER>() {
        if Status != STATUS_BUFFER_OVERFLOW
            || (*Children).Signature != ACPI_ENUM_CHILDREN_OUTPUT_BUFFER_SIGNATURE
            || (*Children).NumberOfChildren < core::mem::size_of::<ACPI_ENUM_CHILDREN_OUTPUT_BUFFER>() as _
        {
            DPRINT1!("Hub %p ACPI child enumeration size query is invalid 0x%lx\n", Hub, Status);
            return STATUS_ACPI_INVALID_DATA;
        }

        return STATUS_BUFFER_OVERFLOW;
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p ACPI child enumeration overflowed %lu bytes\n", Hub, OutputBytes as ULONG);
        return Status;
    }

    if (*Children).Signature != ACPI_ENUM_CHILDREN_OUTPUT_BUFFER_SIGNATURE
        || (*Children).NumberOfChildren == 0
        || Information != (OutputBytes) as _
    {
        DPRINT1!("Hub %p ACPI child enumeration returned no children\n", Hub);
        return STATUS_ACPI_INVALID_DATA;
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubAcpiResultInteger(Output: WDFMEMORY, Value: PULONG) -> BOOLEAN {
    let Result: PACPI_EVAL_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as PACPI_EVAL_OUTPUT_BUFFER;

    *Value = 0;
    if (*Result).Count == 0 || (*(*Result).Argument.as_ptr().add(0 as usize)).Type != (ACPI_METHOD_ARGUMENT_INTEGER as u16) {
        return FALSE;
    }

    *Value = (*(*Result).Argument.as_ptr().add(0 as usize)).__bindgen_anon_1.Argument;
    return TRUE;
}
unsafe extern "system" fn HubAcpiReadInterconnect(Hub: *mut HubFdo, Port: *mut HubPort, Device: PCANSI_STRING, Output: WDFMEMORY) {
    let mut Value: ULONG;
    Value = 0;

    if !NT_SUCCESS!(HubAcpiEvaluateDsm(Hub, Device, HUB_DSM_INTERCONNECT_TYPE, Output)) {
        return;
    }

    if (((HubAcpiResultInteger(Output, core::ptr::addr_of_mut!(Value)))) == 0) {
        DPRINT1!("Port %u: _DSM interconnect type is not an integer (platform compliance)\n", (*Port).Number() as core::ffi::c_uint);
        return;
    }

    (*Port).m_InterconnectType = Value as USHORT;
    if (*Port).m_InterconnectType > 2 {
        DPRINT1!("Port %u: unknown interconnect type %u\n", (*Port).Number() as core::ffi::c_uint, (*Port).m_InterconnectType as core::ffi::c_uint);
    } else if (*Port).m_InterconnectType != 0 {
        DPRINT!("Port %u is %s\n", (*Port).Number(), if (*Port).m_InterconnectType == 1 {
            b"HSIC\0".as_ptr() as *const i8
        } else {
            b"SSIC\0".as_ptr() as *const i8
        });
    }
}

unsafe extern "system" fn HubAcpiReadNoU2(Hub: *mut HubFdo, Port: *mut HubPort, Device: PCANSI_STRING, Output: WDFMEMORY) {
    let mut Value: ULONG = 0;

    if !NT_SUCCESS!(HubAcpiEvaluateDsm(Hub, Device, HUB_DSM_DISABLE_U2, Output)) {
        return;
    }

    if HubAcpiResultInteger(Output, core::ptr::addr_of_mut!(Value)) == 0 {
        DPRINT1!("Port %u: _DSM U2 setting is not an integer (platform compliance)\n", (*Port).Number() as core::ffi::c_uint);
        return;
    }

    if Value == 0 {
        return;
    }

    if Value != 1 {
        DPRINT1!("Port %u: unknown _DSM U2 setting %lu\n", (*Port).Number() as core::ffi::c_uint, Value);
        return;
    }

    DPRINT!("Port %u: platform keeps U2 off\n", (*Port).Number());
    (*Port).SetFlag(PortFlag_AcpiNoU2);
}

unsafe extern "system" fn HubAcpiArgumentFits(Argument: PACPI_METHOD_ARGUMENT, End: PUCHAR) -> BOOLEAN {
    let Data: PUCHAR = (Argument as PUCHAR).add(FIELD_OFFSET!(ACPI_METHOD_ARGUMENT, __bindgen_anon_1.Data) as usize);

    return (Data <= End && (((*Argument).DataLength) as u32) <= (End.offset_from(Data) as ULONG)) as BOOLEAN;
}

unsafe extern "system" fn HubAcpiFindUsb4Host(Output: WDFMEMORY, Value: *mut PACPI_METHOD_ARGUMENT) -> NTSTATUS {
    let Result: PACPI_EVAL_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as PACPI_EVAL_OUTPUT_BUFFER;
    let End: PUCHAR = (Result as PUCHAR).add(min((*Result).Length, HUB_ACPI_RESULT_BYTES as ULONG) as usize);
    let mut Argument: PACPI_METHOD_ARGUMENT = ((*Result).Argument).as_mut_ptr();
    let mut Package: PACPI_METHOD_ARGUMENT = core::ptr::null_mut();
    let mut Entry: PACPI_METHOD_ARGUMENT;
    let mut Name: PACPI_METHOD_ARGUMENT;
    let mut Next: PACPI_METHOD_ARGUMENT;
    let mut PackageEnd: PUCHAR;
    let mut EntryEnd: PUCHAR;
    let mut Index: ULONG;

    *Value = core::ptr::null_mut();

    Index = 0;
    'scan: loop {
        if !(Index < (*Result).Count && HubAcpiArgumentFits(Argument, End) != 0) {
            break 'scan;
        }
        'body: {
            if (Index & 1) != 0
                || (*Argument).Type != (ACPI_METHOD_ARGUMENT_BUFFER as u16)
                || (*Argument).DataLength as usize != core::mem::size_of::<GUID>()
                || IsEqualGUID!(
                    (addr_of_mut!((*Argument).__bindgen_anon_1.Data) as PUCHAR) as *const GUID,
                    core::ptr::addr_of!(HubDsdPropertiesGuid),
                ) == false
            {
                break 'body;
            }

            Next = ACPI_METHOD_NEXT_ARGUMENT!(Argument);
            if HubAcpiArgumentFits(Next, End) != 0 && (*Next).Type == (ACPI_METHOD_ARGUMENT_PACKAGE as u16) {
                Package = Next;
                break 'scan;
            }
        }
        Index += 1;
        Argument = ACPI_METHOD_NEXT_ARGUMENT!(Argument);
    }

    if Package.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    PackageEnd = (addr_of_mut!((*Package).__bindgen_anon_1.Data) as PUCHAR).add((*Package).DataLength as usize);

    Entry = addr_of_mut!((*Package).__bindgen_anon_1.Data) as PACPI_METHOD_ARGUMENT;
    'scan2: loop {
        if !(HubAcpiArgumentFits(Entry, PackageEnd) != 0) {
            break 'scan2;
        }
        'body2: {
            if (*Entry).Type != (ACPI_METHOD_ARGUMENT_PACKAGE as u16) || (*Entry).DataLength < (HUB_DSD_ENTRY_MIN_BYTES as u16) {
                break 'body2;
            }

            Name = addr_of_mut!((*Entry).__bindgen_anon_1.Data) as PACPI_METHOD_ARGUMENT;
            EntryEnd = (addr_of_mut!((*Entry).__bindgen_anon_1.Data) as PUCHAR).add((*Entry).DataLength as usize);

            if HubAcpiArgumentFits(Name, EntryEnd) == 0
                || (*Name).Type != (ACPI_METHOD_ARGUMENT_STRING as u16)
                || (*Name).DataLength as usize != core::mem::size_of::<[CHAR; 20]>()
                || strncmp(
                    addr_of_mut!((*Name).__bindgen_anon_1.Data) as PCSTR,
                    core::ptr::addr_of!(HubUsb4HostProperty) as PCSTR,
                    core::mem::size_of::<[CHAR; 20]>() - (1 as usize),
                ) != 0
            {
                break 'body2;
            }

            /* A device reference in the ASL arrives as the path string of that device */
            Next = ACPI_METHOD_NEXT_ARGUMENT!(Name);
            if HubAcpiArgumentFits(Next, EntryEnd) == 0 {
                return STATUS_ACPI_FATAL;
            }

            if (*Next).Type != (ACPI_METHOD_ARGUMENT_STRING as u16) {
                return STATUS_ACPI_INVALID_OBJTYPE;
            }

            *Value = Next;
            return STATUS_SUCCESS;
        }
        Entry = ACPI_METHOD_NEXT_ARGUMENT!(Entry);
    }

    STATUS_UNSUCCESSFUL
}

unsafe extern "system" fn HubAcpiCreateHostName(
    Hub: *mut HubFdo,
    Value: PACPI_METHOD_ARGUMENT,
    Name: *mut WDFSTRING,
) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut Wide: PWCHAR;
    let mut Chars: ULONG = 0;
    let mut Index: ULONG;
    let mut Status: NTSTATUS;

    while Chars < ((*Value).DataLength) as _ && ((*(*Value).__bindgen_anon_1.Data.as_ptr().add(Chars as usize))) as i32 != (ANSI_NULL) as i32 {
        Chars += 1;
    }

    if Chars == 0 || Chars > MAXUSHORT / (core::mem::size_of::<WCHAR>() as ULONG) {
        return STATUS_ACPI_INVALID_DATA;
    }

    Wide = ExAllocatePoolWithTag(
        PagedPool,
        (Chars * (core::mem::size_of::<WCHAR>() as ULONG)) as SIZE_T,
        HUB_TAG_PORT,
    ) as PWCHAR;
    if Wide.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Index = 0;
    while Index < Chars {
        *Wide.add(Index as usize) = (*(*Value).__bindgen_anon_1.Data.as_ptr().add(Index as usize)) as WCHAR;
        Index += 1;
    }

    Text.Buffer = Wide;
    Text.Length = (Chars * (core::mem::size_of::<WCHAR>() as ULONG)) as USHORT;
    Text.MaximumLength = Text.Length;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    Status = WdfStringCreate(
        core::ptr::addr_of_mut!(Text),
        core::ptr::addr_of_mut!(Attributes),
        Name,
    );

    ExFreePoolWithTag(Wide as PVOID, HUB_TAG_PORT);
    return Status;
}
unsafe extern "system" fn HubAcpiBindUsb4Host(
    Hub: *mut HubFdo,
    Port: *mut HubPort,
    Device: PCANSI_STRING,
    Output: WDFMEMORY,
) -> NTSTATUS {
    let mut Value: PACPI_METHOD_ARGUMENT = core::ptr::null_mut();
    let mut Name: WDFSTRING = (*Hub).m_Usb4HostName;
    let mut Status: NTSTATUS;

    if Name.is_null() {
        if !NT_SUCCESS!(HubAcpiEvaluateMethod(Hub, Device, b"_DSD\0".as_ptr() as *const i8, Output)) {
            return STATUS_SUCCESS;
        }

        Status = HubAcpiFindUsb4Host(Output, &mut Value);
        if NT_SUCCESS!(Status) {
            Status = HubAcpiCreateHostName(Hub, Value, &mut Name);
        }

        if !NT_SUCCESS!(Status) {
            if Status != STATUS_UNSUCCESSFUL {
                DPRINT1!("Port %u: _DSD USB4 host is unusable 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
            }
            return STATUS_SUCCESS;
        }
    }

    Status = HubUsb4BindPort(Hub, Port, Name);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u not bound to its USB4 host 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
    }

    return Status;
}

unsafe extern "system" fn HubAcpiStoreUpc(Port: *mut HubPort, Output: WDFMEMORY) -> NTSTATUS {
    let mut Result: *mut ACPI_EVAL_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as *mut ACPI_EVAL_OUTPUT_BUFFER;
    let mut End: *mut UCHAR = ((Result as *mut UCHAR).add(min((*Result).Length, HUB_ACPI_RESULT_BYTES as ULONG) as usize)) as *mut UCHAR;
    let mut Element: *mut ACPI_METHOD_ARGUMENT = core::ptr::addr_of_mut!((*Result).Argument) as *mut ACPI_METHOD_ARGUMENT;
    let mut Index: ULONG;

    if (*Result).Count == 0 {
        return STATUS_ACPI_INCORRECT_ARGUMENT_COUNT;
    }

    Index = 0;
    while Index < (*Result).Count
        && ((Element as *mut UCHAR).add(core::mem::offset_of!(ACPI_METHOD_ARGUMENT, __bindgen_anon_1.Data)) as *mut UCHAR) <= End
        && ((ACPI_METHOD_NEXT_ARGUMENT!(Element) as *mut UCHAR) <= End)
    {
        if Index >= HUB_UPC_ELEMENTS {
            return STATUS_ACPI_INCORRECT_ARGUMENT_COUNT;
        }

        if (*Element).Type != (ACPI_METHOD_ARGUMENT_INTEGER as u16) {
            return STATUS_ACPI_INVALID_ARGTYPE;
        }

        match Index {
            0 => {
                (*Port).m_AcpiUpc.Connectable = (*Element).__bindgen_anon_1.Argument as UCHAR;
            }

            1 => {
                (*Port).m_AcpiUpc.ConnectorType = (*Element).__bindgen_anon_1.Argument as UCHAR;
            }

            2 => {
                (*Port).m_AcpiUpc.Reserved0 = (*Element).__bindgen_anon_1.Argument;
            }

            _ => {
                (*Port).m_AcpiUpc.Reserved1 = (*Element).__bindgen_anon_1.Argument;
            }
        }

        Index += 1;
        Element = ACPI_METHOD_NEXT_ARGUMENT!(Element);
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubAcpiReadUpc(
    Hub: *mut HubFdo,
    Port: *mut HubPort,
    Device: PCANSI_STRING,
    Output: WDFMEMORY,
) -> BOOLEAN {
    let mut Status: NTSTATUS;

    Status = HubAcpiEvaluateMethod(Hub, Device, b"_UPC\0".as_ptr() as PCSTR, Output);
    if NT_SUCCESS!(Status) {
        Status = HubAcpiStoreUpc(Port, Output);
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u: _UPC unusable: 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
        return FALSE;
    }

    HubSetPortProperty(Port, PortProperty_AcpiUpcValid);

    if (*Port).m_AcpiUpc.Connectable == 0 {
        HubClearPortProperty(Port, PortProperty_Removable);
    } else {
        HubSetPortProperty(Port, PortProperty_Removable);
    }

    if (*Port).m_AcpiUpc.ConnectorType == (HUB_UPC_TYPE_C_NO_SWITCH as u8) {
        HubSetPortProperty(Port, PortProperty_TypeCWithoutSwitch);
    }

    return TRUE;
}

unsafe extern "system" fn HubAcpiReadPld(Hub: *mut HubFdo, Port: *mut HubPort, Device: PCANSI_STRING, Output: WDFMEMORY) {
    let Result: PACPI_EVAL_OUTPUT_BUFFER = WdfMemoryGetBuffer(Output, core::ptr::null_mut()) as PACPI_EVAL_OUTPUT_BUFFER;
    let mut Status: NTSTATUS;

    Status = HubAcpiEvaluateMethod(Hub, Device, b"_PLD\0".as_ptr() as PCSTR, Output);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u: _PLD failed: 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);
        return;
    }

    if (*Result).Count == 0
        || (*(*Result).Argument.as_ptr().add(0 as usize)).Type != (ACPI_METHOD_ARGUMENT_BUFFER as u16)
        || (*(*Result).Argument.as_ptr().add(0 as usize)).DataLength < (HUB_PLD_BYTES as u16)
    {
        DPRINT1!("Port %u: _PLD buffer unusable\n", (*Port).Number() as core::ffi::c_uint);
        return;
    }

    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Port).m_AcpiPld) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*(*Result).Argument.as_mut_ptr().add(0 as usize)).__bindgen_anon_1.Data) as *const core::ffi::c_void,
        HUB_PLD_BYTES as usize,
    );
    HubSetPortProperty(Port, PortProperty_AcpiPldValid);

    if (*Port).m_AcpiPld.UserVisible() == 0 {
        HubClearPortProperty(Port, PortProperty_Removable);
    }

    (*Hub).SetFlag(HubFlag_InAcpiNamespace);
}

unsafe extern "system" fn HubAcpiReadPort(
    Hub: *mut HubFdo,
    Device: PCANSI_STRING,
    Output: WDFMEMORY,
) -> NTSTATUS {
    let mut Port: *mut HubPort;
    let mut Address: ULONG = 0;
    let mut PortNumber: USHORT;
    let mut Status: NTSTATUS;

    if !NT_SUCCESS!(HubAcpiEvaluateMethod(Hub, Device, b"_ADR\0".as_ptr() as PCSTR, Output))
        || HubAcpiResultInteger(Output, core::ptr::addr_of_mut!(Address)) == 0
    {
        return STATUS_SUCCESS;
    }

    PortNumber = Address as USHORT;
    if PortNumber == 0 || PortNumber as ULONG > (*Hub).m_PortCount {
        DPRINT1!("Hub %p: ACPI port address %u out of range (platform compliance)\n", Hub, PortNumber as core::ffi::c_uint);
        return STATUS_SUCCESS;
    }

    Port = (*Hub).FindPort(PortNumber as ULONG);
    if Port.is_null() {
        return STATUS_SUCCESS;
    }

    HubAcpiReadInterconnect(Hub, Port, Device, Output);

    if (*Port).IsUsb30() != 0 {
        Status = HubAcpiBindUsb4Host(Hub, Port, Device, Output);
        if !NT_SUCCESS!(Status) {
            return Status;
        }
    }

    HubAcpiReadNoU2(Hub, Port, Device, Output);

    if HubAcpiReadUpc(Hub, Port, Device, Output) == 0 {
        return STATUS_SUCCESS;
    }

    HubAcpiReadPld(Hub, Port, Device, Output);
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubAcpiReadPortAttributes(Hub: *mut HubFdo) -> NTSTATUS {
    let mut Children: *mut ACPI_ENUM_CHILDREN_OUTPUT_BUFFER = core::ptr::null_mut();
    let mut Child: *mut ACPI_ENUM_CHILD = core::ptr::null_mut();
    let mut SizeMemory: WDFMEMORY = core::ptr::null_mut();
    let mut ChildMemory: WDFMEMORY = core::ptr::null_mut();
    let mut ResultMemory: WDFMEMORY = core::ptr::null_mut();
    let mut Buffer: PVOID = core::ptr::null_mut();
    let mut Device: ANSI_STRING = core::mem::zeroed();
    let mut ChildBytes: ULONG = 0;
    let mut Index: ULONG = 0;
    let mut Status: NTSTATUS = 0;
    let mut Result: NTSTATUS = STATUS_SUCCESS;

    PAGED_CODE!();

    'done: {
        Status = HubAcpiAllocate(
            Hub,
            core::mem::size_of::<ACPI_ENUM_CHILDREN_OUTPUT_BUFFER>(),
            core::ptr::addr_of_mut!(SizeMemory),
            core::ptr::addr_of_mut!(Children) as *mut PVOID,
        );
        if !NT_SUCCESS!(Status) {
            break 'done;
        }

        Status = HubAcpiEnumChildren(
            Hub,
            SizeMemory,
            core::mem::size_of::<ACPI_ENUM_CHILDREN_OUTPUT_BUFFER>(),
        );
        if Status != STATUS_BUFFER_OVERFLOW {
            if Status == STATUS_NOT_SUPPORTED {
                DPRINT!("Hub %p has no ACPI namespace node\n", Hub);
            }
            break 'done;
        }

        DPRINT!("Hub %p has an ACPI namespace node\n", Hub);

        ChildBytes = (*Children).NumberOfChildren;
        Status = HubAcpiAllocate(
            Hub,
            ChildBytes as usize,
            core::ptr::addr_of_mut!(ChildMemory),
            core::ptr::addr_of_mut!(Children) as *mut PVOID,
        );
        if !NT_SUCCESS!(Status) {
            break 'done;
        }

        Status = HubAcpiEnumChildren(Hub, ChildMemory, ChildBytes as usize);
        if !NT_SUCCESS!(Status) {
            break 'done;
        }

        Status = HubAcpiAllocate(
            Hub,
            (HUB_ACPI_RESULT_BYTES) as _,
            core::ptr::addr_of_mut!(ResultMemory),
            core::ptr::addr_of_mut!(Buffer),
        );
        if !NT_SUCCESS!(Status) {
            break 'done;
        }

        /* The first child is the hub itself */
        Child = core::ptr::addr_of_mut!((*Children).Children) as *mut ACPI_ENUM_CHILD;
        Index = 1;
        'lp: while Index < (*Children).NumberOfChildren {
            'body: {
                Child = ACPI_ENUM_CHILD_NEXT!(Child);

                if (Child as PUCHAR).add((FIELD_OFFSET!(ACPI_ENUM_CHILD, Name)) as usize)
                    > (Children as PUCHAR).add(ChildBytes as usize)
                    || (ACPI_ENUM_CHILD_NEXT!(Child) as PUCHAR)
                        > (Children as PUCHAR).add(ChildBytes as usize)
                {
                    break 'lp;
                }

                if ((*Child).Flags & ACPI_OBJECT_HAS_CHILDREN) == 0
                    || (*Child).NameLength == 0
                {
                    break 'body;
                }

                Device.Buffer = core::ptr::addr_of_mut!((*Child).Name) as PCHAR;
                Device.Length = ((*Child).NameLength - 1) as USHORT;
                Device.MaximumLength = (*Child).NameLength as USHORT;

                Result = HubAcpiReadPort(
                    Hub,
                    core::ptr::addr_of_mut!(Device),
                    ResultMemory,
                );
                if !NT_SUCCESS!(Result) {
                    break 'lp;
                }
            }
            Index += 1;
        }
    }

    HubAcpiFree(ResultMemory);
    HubAcpiFree(ChildMemory);
    HubAcpiFree(SizeMemory);
    Result
}
