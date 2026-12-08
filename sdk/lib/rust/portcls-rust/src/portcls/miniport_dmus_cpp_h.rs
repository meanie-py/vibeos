use crate::prelude::*;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_E43591B85D16: [WCHAR; 8] = [0x005B, 0x0025, 0x0030, 0x0033, 0x0078, 0x005D, 0x0000, 0x0000];

use ntkrnl_sys::ddk::{DWORD_PTR, GUID, HRESULT, IID, KeCancelTimer, KeInitializeDpc, KeInitializeTimer, KeSetTimer, KeStallExecutionProcessor, LARGE_INTEGER, POWER_STATE, PULONGLONG};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct SYNCWRITECONTEXT {
    pub Miniport: *mut CMiniportDMusUART,
    pub PortBase: PUCHAR,
    pub BufferAddress: PVOID,
    pub Length: ULONG,
    pub BytesRead: PULONG,
}

pub type PSYNCWRITECONTEXT = *mut SYNCWRITECONTEXT;

pub const COMMAND: BOOLEAN = 1;
pub const DATA: BOOLEAN = 0;
pub const kMPUInputBufferSize: ULONG = 128;


























#[no_mangle]
pub unsafe extern "C" fn ResetHardware(portBase: PUCHAR) -> NTSTATUS {
    PAGED_CODE!();

    return WriteMPU(portBase, COMMAND, (MPU401_CMD_UART as u8));
}

#[no_mangle]
pub unsafe extern "system" fn InitMPU(InterruptSync: PINTERRUPTSYNC, DynamicContext: *mut core::ffi::c_void) -> NTSTATUS {
    DPRINT!("InitMPU");
    if DynamicContext.is_null() {
        return STATUS_INVALID_PARAMETER_2;
    }

    let mut portBase: PUCHAR = DynamicContext as PUCHAR;
    let mut status: UCHAR;
    let mut startTime: ULONGLONG;
    let mut success: BOOLEAN;
    let mut ntStatus: NTSTATUS = STATUS_SUCCESS;

    //
    // Reset the card (puts it into "smart mode")
    //
    ntStatus = WriteMPU(portBase, COMMAND, (MPU401_CMD_RESET as u8));

    // wait for the acknowledgement
    // NOTE: When the Ack arrives, it will trigger an interrupt.
    //       Normally the DPC routine would read in the ack byte and we
    //       would never see it, however since we have the hardware locked (HwEnter),
    //       we can read the port before the DPC can and thus we receive the Ack.
    startTime = PcGetTimeInterval(0);
    success = FALSE;
    while PcGetTimeInterval(startTime) < GTI_MILLISECONDS!(50) {
        status = READ_PORT_UCHAR(portBase.add(MPU401_REG_STATUS as usize));

        if UartFifoOkForRead!(status) != false {                      // Is data waiting?
            READ_PORT_UCHAR(portBase.add(MPU401_REG_DATA as usize));    // yep.. read ACK
            success = TRUE;                                 // don't need to do more
            break;
        }
        KeStallExecutionProcessor(25);  //  microseconds
    }
    if success == 0 {
        DPRINT!("First attempt to reset the MPU didn't get ACKed.\n");
    }

    // NOTE: We cannot check the ACK byte because if the card was already in
    // UART mode it will not send an ACK but it will reset.

    // reset the card again
    let _ = WriteMPU(portBase, COMMAND, (MPU401_CMD_RESET as u8));

    // wait for ack (again)
    startTime = PcGetTimeInterval(0); // This might take a while
    let mut dataByte: BYTE = 0;
    success = FALSE;
    while PcGetTimeInterval(startTime) < GTI_MILLISECONDS!(50) {
        status = READ_PORT_UCHAR(portBase.add(MPU401_REG_STATUS as usize));
        if UartFifoOkForRead!(status) != false {                              // Is data waiting?
            dataByte = READ_PORT_UCHAR(portBase.add(MPU401_REG_DATA as usize)); // yep.. read ACK
            success = TRUE;                                         // don't need to do more
            break;
        }
        KeStallExecutionProcessor(25);
    }

    if (0xFE != dataByte) || (success == 0) {   // Did we succeed? If no second ACK, something is hosed
        DPRINT!("Second attempt to reset the MPU didn't get ACKed.\n");
        DPRINT!("Init Reset failure error. Ack = %X", (dataByte as ULONG));

        ntStatus = STATUS_IO_DEVICE_ERROR;
    }

    return ntStatus;
}
#[no_mangle]
pub unsafe extern "system" fn SynchronizedDMusMPUWrite(InterruptSync: PINTERRUPTSYNC, syncWriteContext: PVOID) -> NTSTATUS {
    let context: PSYNCWRITECONTEXT = syncWriteContext as PSYNCWRITECONTEXT;

    let mut pChar: PUCHAR = ((*context).BufferAddress as PUCHAR);
    let mut ntStatus: NTSTATUS;
    ntStatus = STATUS_SUCCESS;
    //
    // while we're not there yet, and
    // while we don't have to wait on an aligned byte (including 0)
    // (we never wait on a byte.  Better to come back later)
    /*readStatus = */
    DMusMPUInterruptServiceRoutine(InterruptSync, ((*context).Miniport as PVOID));
    while ((*(*context).BytesRead < (*context).Length)
        && (TryMPU((*context).PortBase) != 0
            || (*(*context).BytesRead % 3) != 0))
    {
        ntStatus = WriteMPU((*context).PortBase, DATA, *pChar);
        if NT_SUCCESS!(ntStatus) {
            pChar = pChar.add(1);
            *(*context).BytesRead = *(*context).BytesRead + 1;
//            readStatus = DMusMPUInterruptServiceRoutine(InterruptSync,PVOID(context->Miniport));
        } else {
            DPRINT!("SynchronizedDMusMPUWrite failed (0x%08x)", ntStatus);
            break;
        }
    }
    /*readStatus = */
    DMusMPUInterruptServiceRoutine(InterruptSync, ((*context).Miniport as PVOID));
    return ntStatus;
}
#[no_mangle]
pub unsafe extern "C" fn TryMPU(PortBase: PUCHAR) -> BOOLEAN {
    let mut success: BOOLEAN;
    let mut numPolls: USHORT;
    let mut status: UCHAR;

    DPRINT!("TryMPU");
    numPolls = 0;

    while numPolls < (kMPUPollTimeout as USHORT) {
        status = READ_PORT_UCHAR(PortBase.add(MPU401_REG_STATUS as usize));

        if UartFifoOkForWrite!(status) != false { // Is this a good time to write data?
            break;
        }
        numPolls += 1;
    }
    if numPolls >= (kMPUPollTimeout as USHORT) {
        success = FALSE;
        DPRINT!("TryMPU failed");
    } else {
        success = TRUE;
    }

    return success;
}
#[no_mangle]
pub unsafe extern "C" fn WriteMPU(PortBase: *mut u8, IsCommand: u8, Value: u8) -> i32 {
    DPRINT!("WriteMPU");
    let mut ntStatus: i32 = STATUS_IO_DEVICE_ERROR;

    if PortBase.is_null() {
        DPRINT!("O: PortBase is zero\n");
        return ntStatus;
    }
    let mut deviceAddr: *mut u8 = PortBase.add(MPU401_REG_DATA as usize);

    if IsCommand != 0 {
        deviceAddr = PortBase.add(MPU401_REG_COMMAND as usize);
    }

    let startTime: u64 = PcGetTimeInterval(0);

    while PcGetTimeInterval(startTime) < GTI_MILLISECONDS!(50) {
        let status: u8 = READ_PORT_UCHAR(PortBase.add(MPU401_REG_STATUS as usize));

        if UartFifoOkForWrite!(status) != false { // Is this a good time to write data?
            // yep (Jon comment)
            WRITE_PORT_UCHAR(deviceAddr, Value);
            DPRINT!("WriteMPU emitted 0x%02x", Value);
            ntStatus = STATUS_SUCCESS;
            break;
        }
    }
    return ntStatus;
}
#[no_mangle]
pub unsafe extern "system" fn SnapTimeStamp(InterruptSync: PINTERRUPTSYNC, pStream: PVOID) -> NTSTATUS {
    let pMPStream: *mut CMiniportDMusUARTStream = pStream as *mut CMiniportDMusUARTStream;

    //  cache the timestamp
    (*pMPStream).m_SnapshotTimeStamp = (*(*pMPStream).m_pMiniport).m_InputTimeStamp;

    //  if the window is closed, zero the timestamp
    if (*(*pMPStream).m_pMiniport).m_MPUInputBufferHead
        == (*(*pMPStream).m_pMiniport).m_MPUInputBufferTail
    {
        (*(*pMPStream).m_pMiniport).m_InputTimeStamp = 0;
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn DMusMPUInterruptServiceRoutine(InterruptSync: PINTERRUPTSYNC, DynamicContext: PVOID) -> NTSTATUS {
    DPRINT!("DMusMPUInterruptServiceRoutine");
    let mut startTime: ULONGLONG;

    let mut ntStatus: NTSTATUS;
    let mut newBytesAvailable: BOOL;
    let mut that: *mut CMiniportDMusUART;
    let mut clockStatus: NTSTATUS;

    that = DynamicContext as *mut CMiniportDMusUART;
    newBytesAvailable = (FALSE) as BOOL;
    ntStatus = STATUS_UNSUCCESSFUL;

    let mut portStatus: UCHAR = 0xff;

    //
    // Read the MPU status byte.
    //
    if !(*that).m_pPortBase.is_null() {
        portStatus =
            READ_PORT_UCHAR((*that).m_pPortBase.add(MPU401_REG_STATUS as usize));

        //
        // If there is outstanding work to do and there is a port-driver for
        // the MPU miniport...
        //
        if UartFifoOkForRead!(portStatus) && !(*that).m_pPort.is_null() {
            startTime = PcGetTimeInterval(0);
            while (PcGetTimeInterval(startTime) < GTI_MILLISECONDS!(50))
                && (UartFifoOkForRead!(portStatus))
            {
                let uDest: UCHAR = READ_PORT_UCHAR((*that).m_pPortBase.add(MPU401_REG_DATA as usize));
                if ((*that).m_KSStateInput == KSSTATE_RUN)
                    && ((*that).m_NumCaptureStreams != 0)
                {
                    let buffHead: ULONG = (*that).m_MPUInputBufferHead;
                    if ((*that).m_MPUInputBufferTail + 1 == buffHead)
                        || ((*that).m_MPUInputBufferTail + 1 - kMPUInputBufferSize == buffHead)
                    {
                        DPRINT!("*****MPU Input Buffer Overflow*****");
                    } else {
                        if (*that).m_InputTimeStamp == 0 {
                            clockStatus = (*(*that).m_MasterClock).GetTime(core::ptr::addr_of_mut!((*that).m_InputTimeStamp));
                            if STATUS_SUCCESS != clockStatus {
                                DPRINT!("GetTime failed for clock 0x%08x", (*that).m_MasterClock);
                            }
                        }
                        newBytesAvailable = (TRUE) as BOOL;
                        //  ...place the data in our FIFO...
                        (*that).m_MPUInputBuffer[(*that).m_MPUInputBufferTail as usize] = uDest;

                        (*that).m_MPUInputBufferTail += 1;
                        if (*that).m_MPUInputBufferTail >= kMPUInputBufferSize {
                            (*that).m_MPUInputBufferTail = 0;
                        }
                    }
                }
                //
                // Look for more MIDI data.
                //
                portStatus =
                    READ_PORT_UCHAR((*that).m_pPortBase.add(MPU401_REG_STATUS as usize));
            }   //  either there's no data or we ran too long
            if newBytesAvailable != 0 {
                //
                // ...notify the MPU port driver that we have bytes.
                //
                (*(*that).m_pPort).Notify((*that).m_pServiceGroup);
            }
            ntStatus = STATUS_SUCCESS;
        }
    }

    return ntStatus;
}
#[no_mangle]
pub unsafe extern "C" fn NewMiniportDMusUART(OutMiniport: *mut PMINIPORT, ClassId: REFCLSID) -> NTSTATUS {
    let mut This: *mut CMiniportDMusUART;
    let mut Status: NTSTATUS;

    This = CMiniportDMusUART__new_in_0((cxx_operator_new(core::mem::size_of::<CMiniportDMusUART>(), NonPagedPool, TAG_PORTCLASS)) as *mut CMiniportDMusUART, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IMiniport, OutMiniport as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CMiniportDMusUART__delete(This);
    }

    DPRINT!("NewMiniportDMusUART %p Status %x\n", *OutMiniport, Status);
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn DMusUARTTimerDPC(
    Dpc: PKDPC,
    DeferredContext: PVOID,
    SystemArgument1: PVOID,
    SystemArgument2: PVOID,
) {
    let mut aStream: *mut CMiniportDMusUARTStream;
    aStream = DeferredContext as *mut CMiniportDMusUARTStream;
    if !aStream.is_null() {
        DPRINT!("DMusUARTTimerDPC");
        if 0 == (*aStream).m_fCapture {
            let _ = (*aStream).ConsumeEvents();
        }
        //  ignores return value!
    }
}
#[no_mangle]
pub unsafe extern "system" fn PropertyHandler_Synth(pRequest: PPCPROPERTY_REQUEST) -> NTSTATUS {
    let mut ntStatus: NTSTATUS;

    PAGED_CODE!();

    if ((*pRequest).Verb & KSPROPERTY_TYPE_BASICSUPPORT) != 0 {
        ntStatus = ValidatePropertyRequest(pRequest, core::mem::size_of::<ULONG>() as ULONG, TRUE);
        if NT_SUCCESS!(ntStatus) {
            // if return buffer can hold a ULONG, return the access flags
            let AccessFlags: PULONG = ((*pRequest).Value) as PULONG;

            *AccessFlags = KSPROPERTY_TYPE_BASICSUPPORT;
            if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_CAPS
                || (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_CHANNELGROUPS
            {
                *AccessFlags |= KSPROPERTY_TYPE_GET;
            }
            if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_CHANNELGROUPS {
                *AccessFlags |= KSPROPERTY_TYPE_SET;
            }
            ntStatus = STATUS_SUCCESS;
            (*pRequest).ValueSize = core::mem::size_of::<ULONG>() as _;

            if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_PORTPARAMETERS {
                if (*pRequest).MinorTarget != 0 as _ {
                    *AccessFlags |= KSPROPERTY_TYPE_GET;
                } else {
                    (*pRequest).ValueSize = 0 as _;
                    ntStatus = STATUS_INVALID_DEVICE_REQUEST;
                }
            }
        }
    } else {
        ntStatus = STATUS_SUCCESS;
        if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_CAPS {
            // case KSPROPERTY_SYNTH_CAPS
            DPRINT!(b"PropertyHandler_Synth:KSPROPERTY_SYNTH_CAPS\0".as_ptr() as *const i8);

            if ((*pRequest).Verb & KSPROPERTY_TYPE_SET) != 0 {
                ntStatus = STATUS_INVALID_DEVICE_REQUEST;
            }

            if NT_SUCCESS!(ntStatus) {
                ntStatus = ValidatePropertyRequest(pRequest, core::mem::size_of::<SYNTHCAPS>() as ULONG, TRUE);

                if NT_SUCCESS!(ntStatus) {
                    let caps: *mut SYNTHCAPS = (*pRequest).Value as *mut SYNTHCAPS;
                    let mut increment: i32;
                    RtlZeroMemory!(caps, core::mem::size_of::<SYNTHCAPS>());
                    // XXX Different guids for different instances!
                    //
                    if (*pRequest).Node == (eSynthNode as u32) {
                        increment = (core::mem::size_of_val(&wszDescOut) - (2) as usize) as i32;
                        RtlCopyMemory!((*caps).Description.as_mut_ptr(), wszDescOut.as_ptr(), increment);
                        (*caps).Guid = CLSID_MiniportDriverDMusUART;
                    } else {
                        increment = (core::mem::size_of_val(&wszDescIn) - (2) as usize) as i32;
                        RtlCopyMemory!((*caps).Description.as_mut_ptr(), wszDescIn.as_ptr(), increment);
                        (*caps).Guid = CLSID_MiniportDriverDMusUARTCapture;
                    }

                    (*caps).Flags = SYNTH_PC_EXTERNAL;
                    (*caps).MemorySize = 0;
                    (*caps).MaxChannelGroups = 1;
                    (*caps).MaxVoices = 0xFFFFFFFF;
                    (*caps).MaxAudioChannels = 0xFFFFFFFF;

                    (*caps).EffectFlags = 0;

                    let aMiniport: *mut CMiniportDMusUART;

                    aMiniport = (*pRequest).MajorTarget as PMINIPORTDMUS as *mut CMiniportDMusUART;
                    let mut wszDesc2: [WCHAR; 16 as usize] = [0; 16 as usize];
                    let mut cLen: i32;
                    cLen = _swprintf(wszDesc2.as_mut_ptr(), CPP_COM_WSTR_E43591B85D16.as_ptr(), PtrToUlong!((*aMiniport).m_pPortBase));

                    cLen *= core::mem::size_of::<WCHAR>() as i32;
                    RtlCopyMemory!(
                        (((*caps).Description.as_mut_ptr() as DWORD_PTR) + (increment as DWORD_PTR)) as *mut WCHAR,
                        wszDesc2.as_ptr(),
                        cLen,
                    );

                    (*pRequest).ValueSize = core::mem::size_of::<SYNTHCAPS>() as _;
                }
            }
        } else if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_PORTPARAMETERS {
            // case KSPROPERTY_SYNTH_PORTPARAMETERS
            DPRINT!(b"PropertyHandler_Synth:KSPROPERTY_SYNTH_PORTPARAMETERS\0".as_ptr() as *const i8);
            {
                let aStream: *mut CMiniportDMusUARTStream;

                aStream = (*pRequest).MinorTarget as *mut CMiniportDMusUARTStream;
                if !aStream.is_null() {
                    ntStatus = (*aStream).HandlePortParams(pRequest);
                } else {
                    ntStatus = STATUS_INVALID_DEVICE_REQUEST;
                }
            }
        } else if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_CHANNELGROUPS {
            // case KSPROPERTY_SYNTH_CHANNELGROUPS
            DPRINT!(b"PropertyHandler_Synth:KSPROPERTY_SYNTH_CHANNELGROUPS\0".as_ptr() as *const i8);

            ntStatus = ValidatePropertyRequest(pRequest, core::mem::size_of::<ULONG>() as ULONG, TRUE);
            if NT_SUCCESS!(ntStatus) {
                *((*pRequest).Value as PULONG) = 1;
                (*pRequest).ValueSize = core::mem::size_of::<ULONG>() as _;
            }
        } else if (*(*pRequest).PropertyItem).Id == KSPROPERTY_SYNTH_LATENCYCLOCK {
            // case KSPROPERTY_SYNTH_LATENCYCLOCK
            DPRINT!(b"PropertyHandler_Synth:KSPROPERTY_SYNTH_LATENCYCLOCK\0".as_ptr() as *const i8);

            if ((*pRequest).Verb & KSPROPERTY_TYPE_SET) != 0 {
                ntStatus = STATUS_INVALID_DEVICE_REQUEST;
            } else {
                ntStatus = ValidatePropertyRequest(pRequest, core::mem::size_of::<ULONGLONG>() as ULONG, TRUE);
                if NT_SUCCESS!(ntStatus) {
                    let mut rtLatency: REFERENCE_TIME = core::mem::zeroed();
                    let aStream: *mut CMiniportDMusUARTStream;

                    aStream = (*pRequest).MinorTarget as *mut CMiniportDMusUARTStream;
                    if aStream.is_null() {
                        ntStatus = STATUS_INVALID_DEVICE_REQUEST;
                    } else {
                        (*(*(*aStream).m_pMiniport).m_MasterClock).GetTime(core::ptr::addr_of_mut!(rtLatency));
                        *((*pRequest).Value as PULONGLONG) = (rtLatency) as u64;
                        (*pRequest).ValueSize = core::mem::size_of::<ULONGLONG>() as _;
                    }
                }
            }
        } else {
            DPRINT!(b"Unhandled property in PropertyHandler_Synth\0".as_ptr() as *const i8);
        }
    }
    return ntStatus;
}
#[no_mangle]
pub unsafe extern "C" fn ValidatePropertyRequest(
    pRequest: PPCPROPERTY_REQUEST,
    ulValueSize: ULONG,
    fValueRequired: BOOLEAN,
) -> NTSTATUS {
    let mut ntStatus: NTSTATUS;

    if (*pRequest).ValueSize >= ulValueSize {
        if fValueRequired != 0 && core::ptr::null_mut() == (*pRequest).Value {
            ntStatus = STATUS_INVALID_PARAMETER;
        } else {
            ntStatus = STATUS_SUCCESS;
        }
    } else if 0 == (*pRequest).ValueSize {
        ntStatus = STATUS_BUFFER_OVERFLOW;
    } else {
        ntStatus = STATUS_BUFFER_TOO_SMALL;
    }

    if STATUS_BUFFER_OVERFLOW == ntStatus {
        (*pRequest).ValueSize = ulValueSize;
    } else {
        (*pRequest).ValueSize = 0;
    }

    return ntStatus;
}

impl CMiniportDMusUART {
    pub unsafe fn ProcessResources(&mut self, ResourceList: PRESOURCELIST) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("ProcessResources");

        if ResourceList.is_null() {
            return STATUS_DEVICE_CONFIGURATION_ERROR;
        }
        // Get counts for the types of resources.
        let countIO: ULONG = (*ResourceList).NumberOfEntriesOfType((CmResourceTypePort as i32));
        let countIRQ: ULONG = (*ResourceList).NumberOfEntriesOfType((CmResourceTypeInterrupt as i32));
        let countDMA: ULONG = (*ResourceList).NumberOfEntriesOfType((CmResourceTypeDma as i32));
        let lengthIO: ULONG = (*(*ResourceList).FindTranslatedEntry((CmResourceTypePort as i32), (0))).u.Port.Length;

        DPRINT!("Starting MPU401 Port 0x%lx", (*(*ResourceList).FindTranslatedPort(0)).u.Port.Start.__bindgen_anon_1.LowPart);

        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;

        // Make sure we have the expected number of resources.
        if (countIO != 1)
            || (countIRQ > 1)
            || (countDMA != 0)
            || (lengthIO == 0)
        {
            DPRINT!("Unknown ResourceList configuration");
            ntStatus = STATUS_DEVICE_CONFIGURATION_ERROR;
        }

        if NT_SUCCESS!(ntStatus) {
            // Get the port address.
            (*this_).m_pPortBase = ((*(*ResourceList).FindTranslatedEntry((CmResourceTypePort as i32), (0))).u.Port.Start.QuadPart) as usize as PUCHAR;

            ntStatus = (*this_).InitializeHardware((*this_).m_pInterruptSync, (*this_).m_pPortBase);
        }

        return ntStatus;
    }
    pub unsafe fn InitializeHardware(&mut self, interruptSync: PINTERRUPTSYNC, portBase: PUCHAR) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        let mut ntStatus: NTSTATUS;
        if (*this_).m_UseIRQ != 0 {
            ntStatus = (*interruptSync).CallSynchronizedRoutine(Some(InitMPU), portBase as PVOID);
        } else {
            ntStatus = InitMPU(core::ptr::null_mut(), portBase as PVOID);
        }

        if NT_SUCCESS!(ntStatus) != false {
            //
            // Start the UART (this should trigger an interrupt).
            //
            ntStatus = ResetHardware(portBase);
        } else {
            DPRINT!("*** InitMPU returned with ntStatus 0x%08x ***", ntStatus);
        }

        (*this_).m_fMPUInitialized = NT_SUCCESS!(ntStatus) as BOOLEAN;

        return ntStatus;
    }
    pub unsafe fn QueryInterface(&mut self, Interface: &IID, Object: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("Miniport::NonDelegatingQueryInterface");

        if IsEqualGUIDAligned(Interface as *const IID as *const GUID, &IID_IUnknown as *const IID as *const GUID) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PMINIPORTDMUS as PUNKNOWN as PVOID);
        }
        else
        if IsEqualGUIDAligned(Interface as *const IID as *const GUID, &IID_IMiniport as *const IID as *const GUID) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PMINIPORT as PVOID);
        }
        else
        if IsEqualGUIDAligned(Interface as *const IID as *const GUID, &IID_IMiniportDMus as *const IID as *const GUID) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PMINIPORTDMUS as PVOID);
        }
        else
        if IsEqualGUIDAligned(Interface as *const IID as *const GUID, &IID_IMusicTechnology as *const IID as *const GUID) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PMUSICTECHNOLOGY as PVOID);
        }
        else
        if IsEqualGUIDAligned(Interface as *const IID as *const GUID, &IID_IPowerNotify as *const IID as *const GUID) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PPOWERNOTIFY as PVOID);
        }
        else
        {
            *Object = core::ptr::null_mut();
        }

        if !(*Object).is_null()
        {
            //
            // We reference the interface for the caller.
            //
            (*(*Object as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        return STATUS_INVALID_PARAMETER;
    }
    pub unsafe fn __ctor_0(&mut self, Unknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("~CMiniportDMusUART");

        //  reset the HW so we don't get anymore interrupts
        if (*this_).m_UseIRQ != 0 && !(*this_).m_pInterruptSync.is_null() {
            let _ = (*(*this_).m_pInterruptSync).CallSynchronizedRoutine(
                Some(InitMPU),
                ((*this_).m_pPortBase as PVOID),
            );
        } else {
            let _ = InitMPU(
                core::ptr::null_mut(),
                ((*this_).m_pPortBase as PVOID),
            );
        }

        if !(*this_).m_pInterruptSync.is_null() {
            (*(*this_).m_pInterruptSync).Release();
            (*this_).m_pInterruptSync = core::ptr::null_mut();
        }
        if !(*this_).m_pServiceGroup.is_null() {
            (*(*this_).m_pServiceGroup).Release();
            (*this_).m_pServiceGroup = core::ptr::null_mut();
        }
        if !(*this_).m_pPort.is_null() {
            (*(*this_).m_pPort).Release();
            (*this_).m_pPort = core::ptr::null_mut();
        }
    }
    pub unsafe fn GetDescription(&mut self, OutFilterDescriptor: *mut PPCFILTER_DESCRIPTOR) -> NTSTATUS {
        let this_: *mut Self = self;
        ASSERT!(KeGetCurrentIrql() <= 1); // PAGED_CODE(): APC_LEVEL

        DPRINT!("GetDescription");

        *OutFilterDescriptor = core::ptr::addr_of_mut!(MiniportFilterDescriptor);

        return STATUS_SUCCESS;
    }
    pub unsafe fn DataRangeIntersection(&mut self, PinId: ULONG,
        DataRange: PKSDATARANGE,
        MatchingDataRange: PKSDATARANGE,
        OutputBufferLength: ULONG,
        ResultantFormat: PVOID,
        ResultantFormatLength: PULONG,
    ) -> NTSTATUS {
        let this_: *mut Self = self;
        STATUS_NOT_IMPLEMENTED
    }
    pub unsafe fn Init(&mut self, mut UnknownInterruptSync: PUNKNOWN, ResourceList: PRESOURCELIST, Port_: PPORTDMUS, ServiceGroup: *mut PSERVICEGROUP) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        if ResourceList.is_null() {
            return STATUS_DEVICE_CONFIGURATION_ERROR;
        }

        DPRINT!("Init");

        *ServiceGroup = core::ptr::null_mut();
        (*this_).m_pPortBase = core::ptr::null_mut();
        (*this_).m_fMPUInitialized = FALSE;

        // This will remain unspecified if the miniport does not get any power
        // messages.
        //
        (*this_).m_PowerState.DeviceState = PowerDeviceUnspecified;

        //
        // AddRef() is required because we are keeping this pointer.
        //
        (*this_).m_pPort = Port_;
        (*(*this_).m_pPort).AddRef();

        // Set dataformat.
        //
        if IsEqualGUIDAligned(core::ptr::addr_of_mut!((*this_).m_MusicFormatTechnology), &(GUID_NULL)) != false
        {
            RtlCopyMemory!(
                core::ptr::addr_of_mut!((*this_).m_MusicFormatTechnology) as *mut _,
                core::ptr::addr_of!(KSMUSIC_TECHNOLOGY_PORT) as *const _,
                core::mem::size_of::<GUID>(),
            );
        }
        RtlCopyMemory!(
            core::ptr::addr_of_mut!(PinDataRangesStreamLegacy.Technology) as *mut _,
            core::ptr::addr_of!((*this_).m_MusicFormatTechnology) as *const _,
            core::mem::size_of::<GUID>(),
        );
        RtlCopyMemory!(
            core::ptr::addr_of_mut!(PinDataRangesStreamDMusic.Technology) as *mut _,
            core::ptr::addr_of!((*this_).m_MusicFormatTechnology) as *const _,
            core::mem::size_of::<GUID>(),
        );

        let mut bufferCount: ULONG = 0;
        while bufferCount < kMPUInputBufferSize {
            (*this_).m_MPUInputBuffer[bufferCount as usize] = 0;
            bufferCount += 1;
        }
        (*this_).m_MPUInputBufferHead = 0;
        (*this_).m_MPUInputBufferTail = 0;
        (*this_).m_InputTimeStamp = 0;
        (*this_).m_KSStateInput = KSSTATE_STOP;

        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;

        (*this_).m_NumRenderStreams = 0;
        (*this_).m_NumCaptureStreams = 0;

        (*this_).m_UseIRQ = TRUE;
        if (*ResourceList).NumberOfEntriesOfType((CmResourceTypeInterrupt as i32)) == 0 {
            (*this_).m_UseIRQ = FALSE;
        }

        ntStatus = PcNewServiceGroup(core::ptr::addr_of_mut!((*this_).m_pServiceGroup), core::ptr::null_mut());
        if NT_SUCCESS!(ntStatus) && (*this_).m_pServiceGroup.is_null() {
            //  keep any error
            ntStatus = STATUS_INSUFFICIENT_RESOURCES;
        }

        if NT_SUCCESS!(ntStatus) {
            *ServiceGroup = (*this_).m_pServiceGroup;
            (*(*this_).m_pServiceGroup).AddRef();

            //
            // Register the service group with the port early so the port is
            // prepared to handle interrupts.
            //
            (*(*this_).m_pPort).RegisterServiceGroup((*this_).m_pServiceGroup);
        }

        if NT_SUCCESS!(ntStatus) && (*this_).m_UseIRQ != 0 {
            //
            //  Due to a bug in the InterruptSync design, we shouldn't share
            //  the interrupt sync object.  Whoever goes away first
            //  will disconnect it, and the other points off into nowhere.
            //
            //  Instead we generate our own interrupt sync object.
            //
            UnknownInterruptSync = core::ptr::null_mut();

            if !UnknownInterruptSync.is_null() {
                ntStatus = (*UnknownInterruptSync).QueryInterface(
                    &IID_IInterruptSync,
                    core::ptr::addr_of_mut!((*this_).m_pInterruptSync) as *mut PVOID,
                );

                if (*this_).m_pInterruptSync.is_null() && NT_SUCCESS!(ntStatus) {
                    //  keep any error
                    ntStatus = STATUS_INSUFFICIENT_RESOURCES;
                }
                if NT_SUCCESS!(ntStatus) {
                    //  run this ISR first
                    ntStatus = (*(*this_).m_pInterruptSync).RegisterServiceRoutine(
                        Some(DMusMPUInterruptServiceRoutine),
                        (this_ as PVOID),
                        TRUE,
                    );
                }

            } else {
                // create our own interruptsync mechanism.
                ntStatus = PcNewInterruptSync(
                    core::ptr::addr_of_mut!((*this_).m_pInterruptSync),
                    core::ptr::null_mut(),
                    ResourceList,
                    0,   // Resource Index
                    InterruptSyncModeNormal,   // Run ISRs once until we get SUCCESS
                );

                if (*this_).m_pInterruptSync.is_null() && NT_SUCCESS!(ntStatus) {
                    //  keep any error
                    ntStatus = STATUS_INSUFFICIENT_RESOURCES;
                }

                if NT_SUCCESS!(ntStatus) {
                    ntStatus = (*(*this_).m_pInterruptSync).RegisterServiceRoutine(
                        Some(DMusMPUInterruptServiceRoutine),
                        (this_ as PVOID),
                        TRUE,   //  run this ISR first
                    );
                }
                if NT_SUCCESS!(ntStatus) {
                    ntStatus = (*(*this_).m_pInterruptSync).Connect();
                }
            }
        }

        if NT_SUCCESS!(ntStatus) {
            ntStatus = (*this_).ProcessResources(ResourceList);
        }

        if !NT_SUCCESS!(ntStatus) {
            //
            // clean up our mess
            //

            // clean up the interrupt sync
            if !(*this_).m_pInterruptSync.is_null() {
                (*(*this_).m_pInterruptSync).Release();
                (*this_).m_pInterruptSync = core::ptr::null_mut();
            }

            // clean up the service group
            if !(*this_).m_pServiceGroup.is_null() {
                (*(*this_).m_pServiceGroup).Release();
                (*this_).m_pServiceGroup = core::ptr::null_mut();
            }

            // clean up the out param service group.
            if !(*ServiceGroup).is_null() {
                (*(*ServiceGroup)).Release();
                (*ServiceGroup) = core::ptr::null_mut();
            }

            // release the port
            (*(*this_).m_pPort).Release();
            (*this_).m_pPort = core::ptr::null_mut();
        }

        return ntStatus;
    }
    pub unsafe fn NewStream(&mut self, MXF: *mut PMXF, OuterUnknown: PUNKNOWN, PoolType: POOL_TYPE, PinID: ULONG, StreamType: DMUS_STREAM_TYPE, DataFormat: PKSDATAFORMAT, ServiceGroup: *mut PSERVICEGROUP, AllocatorMXF: PAllocatorMXF, MasterClock: PMASTERCLOCK, SchedulePreFetch: PULONGLONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("NewStream");
        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;

        // In 100 ns, we want stuff as soon as it comes in
        //
        *SchedulePreFetch = 0;

        // if we don't have any streams already open, get the hardware ready.
        if ((((!(*this_).m_NumCaptureStreams)) != 0) && (((!(*this_).m_NumRenderStreams)) != 0)) {
            ntStatus = ResetHardware((*this_).m_pPortBase);
            if (!NT_SUCCESS!(ntStatus)) {
                DPRINT!("CMiniportDMusUART::NewStream ResetHardware failed");
                return ntStatus;
            }
        }

        if ((((*this_).m_NumCaptureStreams < (kMaxNumCaptureStreams as u16))
                && (StreamType == DMUS_STREAM_MIDI_CAPTURE))
            || (((((*this_).m_NumRenderStreams) as u32) < kMaxNumLegacyRenderStreams + kMaxNumDMusicRenderStreams)
                && (StreamType == DMUS_STREAM_MIDI_RENDER)))
        {
            let pStream: *mut CMiniportDMusUARTStream =
                CMiniportDMusUARTStream__new_in_0((cxx_operator_new(core::mem::size_of::<CMiniportDMusUARTStream>(), PoolType, 0x774E6350u32)) as *mut CMiniportDMusUARTStream);

            if !pStream.is_null() {
                (*pStream).__base0.AddRef();

                ntStatus =
                    (*pStream).Init(this_, (*this_).m_pPortBase, (StreamType == DMUS_STREAM_MIDI_CAPTURE) as BOOLEAN, AllocatorMXF, MasterClock);

                if NT_SUCCESS!(ntStatus) {
                    *MXF = (core::ptr::addr_of_mut!((*pStream).__base0.__base0)) as PMXF;
                    (*(*MXF)).AddRef();

                    if StreamType == DMUS_STREAM_MIDI_CAPTURE {
                        (*this_).m_NumCaptureStreams += 1;
                        *ServiceGroup = (*this_).m_pServiceGroup;
                        (*(*ServiceGroup)).AddRef();
                    } else {
                        (*this_).m_NumRenderStreams += 1;
                        *ServiceGroup = core::ptr::null_mut();
                    }
                }

                (*pStream).__base0.Release();
            } else {
                ntStatus = STATUS_INSUFFICIENT_RESOURCES;
            }
        } else {
            ntStatus = STATUS_INVALID_DEVICE_REQUEST;
            if StreamType == DMUS_STREAM_MIDI_CAPTURE {
                DPRINT!("NewStream failed, too many capture streams");
            } else if StreamType == DMUS_STREAM_MIDI_RENDER {
                DPRINT!("NewStream failed, too many render streams");
            } else {
                DPRINT!("NewStream invalid stream type");
            }
        }

        return ntStatus;
    }
    pub unsafe fn Service(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("Service");
        if (*this_).m_NumCaptureStreams == 0 {
            //  we should never get here....
            //  if we do, we must have read some trash,
            //  so just reset the input FIFO
            (*this_).m_MPUInputBufferHead = 0;
            (*this_).m_MPUInputBufferTail = (*this_).m_MPUInputBufferHead;
        }
    }
    pub unsafe fn SetTechnology(&mut self, Technology: *const GUID) -> NTSTATUS {
        let this_: *mut Self = self;
        // PAGED_CODE();

        let mut ntStatus: NTSTATUS = STATUS_UNSUCCESSFUL;

        // Fail if miniport has already been initialized.
        //
        if core::ptr::null_mut() == (*this_).m_pPort {
            core::ptr::copy_nonoverlapping(
                Technology as *const u8,
                core::ptr::addr_of_mut!((*this_).m_MusicFormatTechnology) as *mut u8,
                core::mem::size_of::<GUID>(),
            );
            ntStatus = STATUS_SUCCESS;
        }

        return ntStatus;
    }
    pub unsafe fn PowerChangeNotify(&mut self, PowerState: POWER_STATE) {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("CMiniportDMusUART::PoweChangeNotify D%d", PowerState.DeviceState);

        match PowerState.DeviceState {
            PowerDeviceD0 => {
                if (*this_).m_PowerState.DeviceState != PowerDeviceD0 {
                    if !NT_SUCCESS!((*this_).InitializeHardware((*this_).m_pInterruptSync, (*this_).m_pPortBase)) {
                        DPRINT!("InitializeHardware failed when resuming");
                    }
                }
            }

            PowerDeviceD1 | PowerDeviceD2 | PowerDeviceD3 => {}
            _ => {}
        }
        (*this_).m_PowerState.DeviceState = PowerState.DeviceState;
    }
}

impl CMiniportDMusUARTStream {
    pub unsafe fn SourceEvtsToPort(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ntStatus: NTSTATUS;

        DPRINT!("SourceEvtsToPort");

        if (*this_).m_fCapture != 0 {
            ntStatus = STATUS_SUCCESS;
            if (*(*this_).m_pMiniport).m_MPUInputBufferHead != (*(*this_).m_pMiniport).m_MPUInputBufferTail {
                let mut aDMKEvt: PDMUS_KERNEL_EVENT = core::ptr::null_mut();
                let mut eventTail: PDMUS_KERNEL_EVENT = core::ptr::null_mut();
                let mut eventHead: PDMUS_KERNEL_EVENT = core::ptr::null_mut();

                while (*(*this_).m_pMiniport).m_MPUInputBufferHead != (*(*this_).m_pMiniport).m_MPUInputBufferTail {
                    let _ = (*(*this_).m_AllocatorMXF).GetMessage(core::ptr::addr_of_mut!(aDMKEvt));
                    if aDMKEvt.is_null() {
                        DPRINT!("SourceEvtsToPort can't allocate DMKEvt");
                        return STATUS_INSUFFICIENT_RESOURCES;
                    }

                    //  put this event at the end of the list
                    if eventHead.is_null() {
                        eventHead = aDMKEvt;
                    } else {
                        eventTail = eventHead;
                        while !(*eventTail).pNextEvt.is_null() {
                            eventTail = (*eventTail).pNextEvt;
                        }
                        (*eventTail).pNextEvt = aDMKEvt;
                    }
                    //  read all the bytes out of the buffer, into event(s)
                    (*aDMKEvt).cbEvent = 0;
                    while (((*aDMKEvt).cbEvent) as u32) < core::mem::size_of::<PBYTE>() as ULONG {
                        if (*(*this_).m_pMiniport).m_MPUInputBufferHead == (*(*this_).m_pMiniport).m_MPUInputBufferTail {
    //                        _DbgPrintF(DEBUGLVL_TERSE, ("SourceEvtsToPort m_MPUInputBufferHead met m_MPUInputBufferTail, overrun"));
                            break;
                        }
                        (*core::ptr::addr_of_mut!((*aDMKEvt).uData.abData[0]).add((*aDMKEvt).cbEvent as usize)) =
                            (*(*this_).m_pMiniport).m_MPUInputBuffer[(*(*this_).m_pMiniport).m_MPUInputBufferHead as usize];
                        (*(*this_).m_pMiniport).m_MPUInputBufferHead += 1;
                        if (*(*this_).m_pMiniport).m_MPUInputBufferHead >= kMPUInputBufferSize {
                            (*(*this_).m_pMiniport).m_MPUInputBufferHead = 0;
                        }
                        (*aDMKEvt).cbEvent += 1;
                    }
                }

                if (*(*this_).m_pMiniport).m_UseIRQ != 0 {
                    ntStatus = (*(*(*this_).m_pMiniport).m_pInterruptSync).CallSynchronizedRoutine(Some(SnapTimeStamp), this_ as PVOID);
                } else {    //  !m_UseIRQ
                    ntStatus = SnapTimeStamp(core::ptr::null_mut(), this_ as PVOID);
                }       //  !m_UseIRQ
                aDMKEvt = eventHead;
                while !aDMKEvt.is_null() {
                    (*aDMKEvt).ullPresTime100ns = (*this_).m_SnapshotTimeStamp;
                    (*aDMKEvt).usChannelGroup = 1;
                    (*aDMKEvt).usFlags = (DMUS_KEF_EVENT_INCOMPLETE as u16);
                    aDMKEvt = (*aDMKEvt).pNextEvt;
                }
                let _ = (*(*this_).m_sinkMXF).PutMessage(eventHead);
            }
        } else {    //  render stream
            DPRINT!("SourceEvtsToPort called on render stream");
            ntStatus = STATUS_INVALID_DEVICE_REQUEST;
        }
        return ntStatus;
    }
    pub unsafe fn ConsumeEvents(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut aDMKEvt: PDMUS_KERNEL_EVENT = core::ptr::null_mut();

        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;
        let mut bytesRemaining: ULONG = 0;
        let mut bytesWritten: ULONG = 0;
        let mut aMillisecIn100ns: LARGE_INTEGER = core::mem::zeroed();

        KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*this_).m_DpcSpinLock));

        (*this_).m_TimerQueued = (FALSE as i32);
        while !(*this_).m_DMKEvtQueue.is_null() {
            aDMKEvt = (*this_).m_DMKEvtQueue;
            if (*aDMKEvt).cbEvent != 0 {
                bytesRemaining = ((*aDMKEvt).cbEvent - ((*this_).m_DMKEvtOffset) as u16) as ULONG;

                if bytesRemaining <= 0 {
                    bytesRemaining = ((*aDMKEvt).cbEvent) as ULONG;
                }

                if (((*aDMKEvt).cbEvent) as u32) <= core::mem::size_of::<PBYTE>() as ULONG {
                    DPRINT!("ConsumeEvents(%02x%02x%02x%02x)", (*aDMKEvt).uData.abData[0 as usize], (*core::ptr::addr_of!((*aDMKEvt).uData.abData[0]).add(1 as usize)), (*core::ptr::addr_of!((*aDMKEvt).uData.abData[0]).add(2 as usize)), (*core::ptr::addr_of!((*aDMKEvt).uData.abData[0]).add(3 as usize)));
                    ntStatus = (*this_).Write(
                        (*aDMKEvt).uData.abData.as_mut_ptr().add((*this_).m_DMKEvtOffset as usize) as PVOID,
                        bytesRemaining,
                        core::ptr::addr_of_mut!(bytesWritten),
                    );
                } else if PACKAGE_EVT!(aDMKEvt) != 0 {
                    (*this_).m_DMKEvtOffset = 0;
                    DPRINT!("ConsumeEvents(Package)");

                    ntStatus = (*this_).PutMessageLocked((*aDMKEvt).uData.pPackageEvt);

                    // null this because we are about to throw it in the allocator
                    (*aDMKEvt).uData.pPackageEvt = core::ptr::null_mut();
                    (*aDMKEvt).cbEvent = 0;
                    bytesWritten = bytesRemaining;
                } else {
                    DPRINT!("ConsumeEvents(%02x%02x%02x%02x)", (*((*aDMKEvt).uData.pbData).add(0 as usize)), (*((*aDMKEvt).uData.pbData).add(1 as usize)), (*((*aDMKEvt).uData.pbData).add(2 as usize)), (*((*aDMKEvt).uData.pbData).add(3 as usize)));

                    ntStatus = (*this_).Write(
                        (*aDMKEvt).uData.pbData.add((*this_).m_DMKEvtOffset as usize) as PVOID,
                        bytesRemaining,
                        core::ptr::addr_of_mut!(bytesWritten),
                    );
                }
            }
            if STATUS_SUCCESS != ntStatus {
                DPRINT!("ConsumeEvents: Write returned 0x%08x", ntStatus);
                bytesWritten = bytesRemaining;
            }

            if bytesWritten == bytesRemaining {
                (*this_).m_DMKEvtQueue = (*(*this_).m_DMKEvtQueue).pNextEvt;
                (*aDMKEvt).pNextEvt = core::ptr::null_mut();

                (*(*this_).m_AllocatorMXF).PutMessage(aDMKEvt);
                (*this_).m_DMKEvtOffset = 0;
                (*this_).m_NumberOfRetries = 0;
            } else {
                (*this_).m_DMKEvtOffset += bytesWritten;

                DPRINT!("ConsumeEvents tried %d, wrote %d, at offset %d", bytesRemaining, bytesWritten, (*this_).m_DMKEvtOffset);
                aMillisecIn100ns.QuadPart = (-(kOneMillisec as i32)) as _;
                (*this_).m_TimerQueued = (TRUE as i32);
                (*this_).m_NumberOfRetries += 1;
                ntStatus = KeSetTimer(
                    core::ptr::addr_of_mut!((*this_).m_TimerEvent),
                    aMillisecIn100ns,
                    core::ptr::addr_of_mut!((*this_).m_Dpc),
                ) as NTSTATUS;
                break;
            }
        }
        KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*this_).m_DpcSpinLock));
        return ntStatus;
    }
    pub unsafe fn PutMessageLocked(&mut self, pDMKEvt: PDMUS_KERNEL_EVENT) -> NTSTATUS {
        let this_: *mut Self = self;
        let ntStatus: NTSTATUS = STATUS_SUCCESS;
        let mut aDMKEvt: PDMUS_KERNEL_EVENT;

        if ((*this_).m_fCapture) == 0 {
            DPRINT!("PutMessage to render stream");
            if !pDMKEvt.is_null() {
                // m_DpcSpinLock already held

                if !(*this_).m_DMKEvtQueue.is_null() {
                    aDMKEvt = (*this_).m_DMKEvtQueue;            //  put pDMKEvt in event queue

                    while !(*aDMKEvt).pNextEvt.is_null() {
                        aDMKEvt = (*aDMKEvt).pNextEvt;
                    }
                    (*aDMKEvt).pNextEvt = pDMKEvt;        //  here is end of queue
                } else {                                    //  currently nothing in queue
                    (*this_).m_DMKEvtQueue = pDMKEvt;
                    if (*this_).m_DMKEvtOffset != 0 {
                        DPRINT!("PutMessage  Nothing in the queue, but m_DMKEvtOffset == %d", (*this_).m_DMKEvtOffset);
                        (*this_).m_DMKEvtOffset = 0;
                    }
                }

                // m_DpcSpinLock already held
            }
            if (*this_).m_TimerQueued == 0 {
                (*this_).ConsumeEvents();
            }
        } else {    //  capture
            DPRINT!("PutMessage to capture stream");

            (*this_).SourceEvtsToPort();
        }
        return ntStatus;
    }
    pub unsafe fn QueryInterface(&mut self, Interface: &IID, Object: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("Stream::NonDelegatingQueryInterface");

        if IsEqualGUIDAligned(Interface as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN) as PVOID;
        }
        else
        if IsEqualGUIDAligned(Interface as *const IID, core::ptr::addr_of!(IID_IMXF)) != false
        {
            *Object = (addr_of_mut!((*this_).__base0.__base0) as PMXF) as PVOID;
        }
        else
        {
            *Object = core::ptr::null_mut();
        }

        if !(*Object).is_null()
        {
            //
            // We reference the interface for the caller.
            //
            (*(*Object as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        return STATUS_INVALID_PARAMETER;
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("~CMiniportDMusUARTStream");

        KeCancelTimer(core::ptr::addr_of_mut!((*this_).m_TimerEvent));

        if !(*this_).m_DMKEvtQueue.is_null() {
            if !(*this_).m_AllocatorMXF.is_null() {
                (*(*this_).m_AllocatorMXF).PutMessage((*this_).m_DMKEvtQueue);
            } else {
                DPRINT!("~CMiniportDMusUARTStream, no allocator, can't flush DMKEvts");
            }
            (*this_).m_DMKEvtQueue = core::ptr::null_mut();
        }
        if !(*this_).m_AllocatorMXF.is_null() {
            (*(*this_).m_AllocatorMXF).Release();
            (*this_).m_AllocatorMXF = core::ptr::null_mut();
        }

        if !(*this_).m_pMiniport.is_null() {
            if (*this_).m_fCapture != 0 {
                (*(*this_).m_pMiniport).m_NumCaptureStreams -= 1;
            } else {
                (*(*this_).m_pMiniport).m_NumRenderStreams -= 1;
            }

            (*(*this_).m_pMiniport).__base0.Release();
        }
    }
    pub unsafe fn Init(&mut self, pMiniport: *mut CMiniportDMusUART, pPortBase: PUCHAR, fCapture: BOOLEAN, allocatorMXF: PAllocatorMXF, masterClock: PMASTERCLOCK) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("Init");

        (*this_).m_NumFailedMPUTries = 0;
        (*this_).m_TimerQueued = (FALSE as i32);
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_DpcSpinLock));
        (*this_).m_pMiniport = pMiniport;
        (*(*this_).m_pMiniport).__base0.AddRef();

        (*pMiniport).m_MasterClock = masterClock;

        (*this_).m_pPortBase = pPortBase;
        (*this_).m_fCapture = fCapture;

        (*this_).m_SnapshotTimeStamp = 0;
        (*this_).m_DMKEvtQueue = core::ptr::null_mut();
        (*this_).m_DMKEvtOffset = 0;

        (*this_).m_NumberOfRetries = 0;

        if !allocatorMXF.is_null() {
            (*allocatorMXF).AddRef();
            (*this_).m_AllocatorMXF = allocatorMXF;
            (*this_).m_sinkMXF = ((*this_).m_AllocatorMXF).cast();
        } else {
            return STATUS_INVALID_PARAMETER;
        }

        KeInitializeDpc(
            core::ptr::addr_of_mut!((*this_).m_Dpc),
            Some(DMusUARTTimerDPC),
            this_ as PVOID
        );
        KeInitializeTimer(core::ptr::addr_of_mut!((*this_).m_TimerEvent));

        return STATUS_SUCCESS;
    }
    pub unsafe fn HandlePortParams(&mut self, pRequest: PPCPROPERTY_REQUEST) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        let mut ntStatus: NTSTATUS;

        if ((*pRequest).Verb & KSPROPERTY_TYPE_SET) != 0 {
            return STATUS_INVALID_DEVICE_REQUEST;
        }

        ntStatus = ValidatePropertyRequest(pRequest, core::mem::size_of::<SYNTH_PORTPARAMS>() as ULONG, TRUE);
        if NT_SUCCESS!(ntStatus) {
            RtlCopyMemory!((*pRequest).Value as *mut core::ffi::c_void, (*pRequest).Instance as *const core::ffi::c_void, core::mem::size_of::<SYNTH_PORTPARAMS>());

            let Params: PSYNTH_PORTPARAMS = (*pRequest).Value as PSYNTH_PORTPARAMS;

            if ((*Params).ValidParams & !SYNTH_PORTPARAMS_CHANNELGROUPS) != 0 {
                (*Params).ValidParams &= SYNTH_PORTPARAMS_CHANNELGROUPS;
            }

            if ((*Params).ValidParams & SYNTH_PORTPARAMS_CHANNELGROUPS) == 0 {
                (*Params).ChannelGroups = 1;
            } else if (*Params).ChannelGroups != 1 {
                (*Params).ChannelGroups = 1;
            }

            (*pRequest).ValueSize = core::mem::size_of::<SYNTH_PORTPARAMS>() as ULONG;
        }

        return ntStatus;
    }
    pub unsafe fn SetState(&mut self, NewState: KSSTATE) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        DPRINT!("SetState %d", NewState);

        if NewState == KSSTATE_RUN {
            if (*(*this_).m_pMiniport).m_fMPUInitialized != 0 {
                let mut timeDue100ns: LARGE_INTEGER = core::mem::zeroed();
                timeDue100ns.QuadPart = 0;
                KeSetTimer(
                    core::ptr::addr_of_mut!((*this_).m_TimerEvent),
                    timeDue100ns,
                    core::ptr::addr_of_mut!((*this_).m_Dpc),
                );
            } else {
                DPRINT!("CMiniportDMusUARTStream::SetState KSSTATE_RUN failed due to uninitialized MPU");
                return STATUS_INVALID_DEVICE_STATE;
            }
        }

        if (*this_).m_fCapture != 0 {
            (*(*this_).m_pMiniport).m_KSStateInput = NewState;
            if NewState == KSSTATE_STOP {
                // STOPping
                (*(*this_).m_pMiniport).m_MPUInputBufferHead = 0; // Previously read bytes are discarded.
                (*(*this_).m_pMiniport).m_MPUInputBufferTail = 0; // The entire FIFO is available.
            }
        }
        return STATUS_SUCCESS;
    }
    pub unsafe fn PutMessage(&mut self, pDMKEvt: PDMUS_KERNEL_EVENT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;
        let mut aDMKEvt: PDMUS_KERNEL_EVENT = core::ptr::null_mut();

        if (*this_).m_fCapture == 0 {
            DPRINT!("PutMessage to render stream");
            if !pDMKEvt.is_null() {
                KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*this_).m_DpcSpinLock));

                if !(*this_).m_DMKEvtQueue.is_null() {
                    aDMKEvt = (*this_).m_DMKEvtQueue;            //  put pDMKEvt in event queue

                    while !(*aDMKEvt).pNextEvt.is_null() {
                        aDMKEvt = (*aDMKEvt).pNextEvt;
                    }
                    (*aDMKEvt).pNextEvt = pDMKEvt;        //  here is end of queue
                }
                else                                    //  currently nothing in queue
                {
                    (*this_).m_DMKEvtQueue = pDMKEvt;
                    if (*this_).m_DMKEvtOffset != 0 {
                        DPRINT!("PutMessage  Nothing in the queue, but m_DMKEvtOffset == %d", (*this_).m_DMKEvtOffset);
                        (*this_).m_DMKEvtOffset = 0;
                    }
                }

                KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*this_).m_DpcSpinLock));
            }
            if (*this_).m_TimerQueued == 0 {
                let _ = (*this_).ConsumeEvents();
            }
        }
        else    //  capture
        {
            DPRINT!("PutMessage to capture stream");

            (*this_).SourceEvtsToPort();
        }
        return ntStatus;
    }
    pub unsafe fn ConnectOutput(&mut self, sinkMXF: PMXF) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        if (*this_).m_fCapture != 0 {
            if (!sinkMXF.is_null()) && ((*this_).m_sinkMXF == ((*this_).m_AllocatorMXF).cast()) {
                DPRINT!("ConnectOutput");
                (*this_).m_sinkMXF = sinkMXF;
                return STATUS_SUCCESS;
            } else {
                DPRINT!("ConnectOutput failed");
            }
        } else {
            DPRINT!("ConnectOutput called on renderer; failed");
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn DisconnectOutput(&mut self, sinkMXF: PMXF) -> NTSTATUS {
        let this_: *mut Self = self;
        PAGED_CODE!();

        if (*this_).m_fCapture != 0 {
            if ((*this_).m_sinkMXF == sinkMXF) || (sinkMXF.is_null()) {
                DPRINT!("DisconnectOutput");
                (*this_).m_sinkMXF = ((*this_).m_AllocatorMXF).cast();
                return STATUS_SUCCESS;
            } else {
                DPRINT!("DisconnectOutput failed");
            }
        } else {
            DPRINT!("DisconnectOutput called on renderer; failed");
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Write(&mut self, BufferAddress: PVOID, Length: ULONG, BytesWritten: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        DPRINT!("Write\n");

        let mut BufferAddress = BufferAddress;
        let mut Length = Length;

        if BufferAddress.is_null() {
            Length = 0;
        }

        let mut ntStatus: NTSTATUS = STATUS_SUCCESS;

        if (*this_).m_fCapture == 0 {
            let mut pMidiData: PUCHAR;
            let mut count: ULONG;

            count = 0;
            pMidiData = (BufferAddress as PUCHAR);

            if Length != 0 {
                let mut context: SYNCWRITECONTEXT = core::mem::zeroed();
                context.Miniport = (*this_).m_pMiniport;
                context.PortBase = (*this_).m_pPortBase;
                context.BufferAddress = pMidiData as PVOID;
                context.Length = Length;
                context.BytesRead = core::ptr::addr_of_mut!(count);

                if (*(*this_).m_pMiniport).m_UseIRQ != 0 {
                    ntStatus = (*(*(*this_).m_pMiniport).m_pInterruptSync).CallSynchronizedRoutine(Some(SynchronizedDMusMPUWrite), (core::ptr::addr_of_mut!(context) as PVOID));
                } else {
                    // !m_UseIRQ
                    ntStatus = SynchronizedDMusMPUWrite(core::ptr::null_mut(), (core::ptr::addr_of_mut!(context) as PVOID));
                } // !m_UseIRQ

                if count == 0 {
                    (*this_).m_NumFailedMPUTries += 1;
                    if (*this_).m_NumFailedMPUTries >= 100 {
                        ntStatus = STATUS_IO_DEVICE_ERROR;
                        (*this_).m_NumFailedMPUTries = 0;
                    }
                } else {
                    (*this_).m_NumFailedMPUTries = 0;
                }
            } // if we have data at all
            *BytesWritten = count;
        } else {
            // called write on the read stream
            ntStatus = STATUS_INVALID_DEVICE_REQUEST;
        }
        return ntStatus;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
    }
}
