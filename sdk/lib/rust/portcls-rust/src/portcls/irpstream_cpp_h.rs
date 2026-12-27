use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use ntkrnl_sys::ddk::{HRESULT, IID, IRP, MmGetPhysicalAddress, MmUnmapLockedPages, PIO_STACK_LOCATION, PIRP, PMDL, PPHYSICAL_ADDRESS};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct KSSTREAM_TAG {
    pub Tag: PVOID,
    pub Used: UCHAR,
}

pub type PKSSTREAM_TAG = *mut KSSTREAM_TAG;

#[repr(C)]
pub struct KSSTREAM_DATA {
    pub StreamHeaderCount: ULONG,
    pub nTags: ULONG,
    pub Data: *mut PVOID,
    pub Tags: PKSSTREAM_TAG,
}

pub type PKSSTREAM_DATA = *mut KSSTREAM_DATA;














/// Unmaps a stream request's buffers and frees what `AddMapping` allocated for it.
unsafe fn free_stream_data(Irp: PIRP) {
    let StreamData = (*Irp)
        .Tail
        .Overlay
        .__bindgen_anon_1
        .__bindgen_anon_1
        .DriverContext[STREAM_DATA_OFFSET as usize] as PKSSTREAM_DATA;
    let mut Mdl = (*Irp).MdlAddress;
    for Index in 0..(*StreamData).StreamHeaderCount as usize {
        MmUnmapLockedPages(*(*StreamData).Data.add(Index), Mdl);
        Mdl = (*Mdl).Next;
    }
    FreeItem((*StreamData).Data.cast(), TAG_PORTCLASS);
    if !(*StreamData).Tags.is_null() {
        FreeItem((*StreamData).Tags.cast(), TAG_PORTCLASS);
    }
    FreeItem(StreamData.cast(), TAG_PORTCLASS);
}

/// The cancel routine of a queued stream request. With the status set beforehand, `KsCancelRoutine`
/// only takes the request off its queue and releases the locks.
unsafe extern "system" fn CancelStreamIrp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;
    KsCancelRoutine(DeviceObject, Irp);
    free_stream_data(Irp);
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, IO_NO_INCREMENT as i8);
}

unsafe extern "C" fn RemoveHeadList_IRP(QueueHead: PLIST_ENTRY) -> PIRP {
    let mut Irp: PIRP;
    let mut CurEntry: PLIST_ENTRY;

    CurEntry = (*QueueHead).Flink;
    while CurEntry != QueueHead {
        /* Get the IRP offset */
        Irp = CONTAINING_RECORD!(CurEntry, IRP, Tail.Overlay.__bindgen_anon_2.ListEntry) as PIRP;

        /* Remove the cancel routine */
        if IoSetCancelRoutine(Irp, None).is_some() {
            /* Remove the IRP from the list and return it */
            RemoveEntryList(core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry));
            return Irp;
        }

        CurEntry = (*CurEntry).Flink;
    }

    /* no non canceled irp has been found */
    return core::ptr::null_mut();
}

unsafe extern "system" {
    // ks.sys: narrows a stream IRP's headers back to a WoW64 caller's 32-bit KSSTREAM_HEADER
    // before completion; a no-op for native callers and on 32-bit builds.
    fn KsWow64NarrowStreamIrp(Irp: PIRP);
}

#[no_mangle]
pub unsafe extern "system" fn NewIrpQueue(Queue: *mut *mut IIrpQueue) -> NTSTATUS {
    let This: *mut CIrpQueue = CIrpQueue__new_in_0(
        cxx_operator_new(core::mem::size_of::<CIrpQueue>(), (NonPagedPool) as POOL_TYPE, (TAG_PORTCLASS as _)) as *mut CIrpQueue,
        core::ptr::null_mut(),
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    *Queue = core::ptr::addr_of_mut!((*This).__base0.__base0) as *mut IIrpQueue;
    return STATUS_SUCCESS;
}

impl CIrpQueue {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn Init(&mut self, ConnectDetails: PKSPIN_CONNECT, Descriptor: PKSPIN_DESCRIPTOR, FrameSize: ULONG, Alignment: ULONG, TagSupportEnabled: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        (*this_).m_ConnectDetails = ConnectDetails;
        (*this_).m_Descriptor = Descriptor;
        (*this_).m_MaxFrameSize = FrameSize;
        (*this_).m_Alignment = Alignment;
        (*this_).m_TagSupportEnabled = TagSupportEnabled;

        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_IrpList));
        InitializeListHead(core::ptr::addr_of_mut!((*this_).m_FreeIrpList));
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock));

        return STATUS_SUCCESS;
    }
    pub unsafe fn AddMapping(&mut self, Irp: PIRP, Data: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Header: PKSSTREAM_HEADER;
        let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;
        let mut IoStack: PIO_STACK_LOCATION;
        let mut Index: ULONG;
        let mut Length: ULONG;
        let mut Mdl: PMDL;
        let mut StreamData: *mut KSSTREAM_DATA;
        let mut TotalStreamData: LONG;
        let mut StreamPageCount: LONG;
        let mut HeaderLength: LONG;

        PC_ASSERT!(KeGetCurrentIrql() == (PASSIVE_LEVEL as u8));

        // allocate stream data
        StreamData = AllocateItem(NonPagedPool, (core::mem::size_of::<KSSTREAM_DATA>()) as SIZE_T, TAG_PORTCLASS) as *mut KSSTREAM_DATA;
        if StreamData.is_null() {
            // not enough memory
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        // get current irp stack location
        IoStack = IoGetCurrentIrpStackLocation(Irp);

        // lets probe the irp
        if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_WRITE_STREAM {
            // probe IOCTL_KS_WRITE_STREAM
            Status = KsProbeStreamIrp(Irp, KSSTREAM_WRITE | KSPROBE_ALLOCATEMDL | KSPROBE_PROBEANDLOCK | KSPROBE_SYSTEMADDRESS, 0);
        } else if (*IoStack).Parameters.DeviceIoControl.IoControlCode == IOCTL_KS_READ_STREAM {
            // probe IOCTL_KS_READ_STREAM
            Status = KsProbeStreamIrp(Irp, KSSTREAM_READ | KSPROBE_ALLOCATEMDL | KSPROBE_PROBEANDLOCK | KSPROBE_SYSTEMADDRESS, 0);
        }

        // check for success
        if !NT_SUCCESS!(Status) {
            // irp probing failed
            FreeItem((StreamData).cast(), TAG_PORTCLASS);
            return Status;
        }

        // get first stream header
        Header = (*Irp).AssociatedIrp.SystemBuffer as PKSSTREAM_HEADER;

        // sanity check
        PC_ASSERT!(!Header.is_null());

        // first calculate the numbers of stream headers
        Length = (*IoStack).Parameters.DeviceIoControl.OutputBufferLength;
        Mdl = (*Irp).MdlAddress;

        TotalStreamData = 0;
        StreamPageCount = 0;

        loop {
            /* subtract size */
            Length -= (*Header).Size;

            /* increment header count */
            (*StreamData).StreamHeaderCount += 1;

            if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_IN {
                // irp sink
                HeaderLength = (*Header).DataUsed as LONG;
            } else {
                // irp source
                HeaderLength = (*Header).FrameExtent as LONG;
            }

            // increment available data
            TotalStreamData += HeaderLength;

            // append page count
            StreamPageCount += ADDRESS_AND_SIZE_TO_SPAN_PAGES(
                ((MmGetMdlByteOffset(Mdl)) as usize as *mut core::ffi::c_void), (HeaderLength as ULONG) as _) as LONG;

            // move to next header / mdl
            Mdl = (*Mdl).Next;
            Header = (Header as usize + (*Header).Size as usize) as PKSSTREAM_HEADER;

            if Length == 0 {
                break;
            }
        }

        // sanity check

        // allocate array for storing the pointers of the data */
        (*StreamData).Data = AllocateItem(NonPagedPool, (core::mem::size_of::<PVOID>() * ((*StreamData).StreamHeaderCount) as usize) as SIZE_T, TAG_PORTCLASS) as *mut PVOID;
        if (*StreamData).Data.is_null() {
            // out of memory
            FreeItem((StreamData).cast(), TAG_PORTCLASS);

            // done
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        if (*this_).m_TagSupportEnabled != 0 {
            // allocate array for storing the pointers of the data */
            (*StreamData).Tags = AllocateItem(NonPagedPool, (core::mem::size_of::<KSSTREAM_TAG>() * (StreamPageCount) as usize) as SIZE_T, TAG_PORTCLASS) as PKSSTREAM_TAG;
            if (*StreamData).Tags.is_null() {
                // out of memory
                FreeItem(((*StreamData).Data).cast(), TAG_PORTCLASS);
                FreeItem((StreamData).cast(), TAG_PORTCLASS);

                // done
                return STATUS_INSUFFICIENT_RESOURCES;
            }
        }

        // now get a system address for the user buffers
        Header = (*Irp).AssociatedIrp.SystemBuffer as PKSSTREAM_HEADER;
        Mdl = (*Irp).MdlAddress;

        Index = 0;
        while Index < (*StreamData).StreamHeaderCount {
            /* get system address */
            *(*StreamData).Data.add(Index as usize) = MmGetSystemAddressForMdlSafe!(Mdl, NormalPagePriority);

            /* check for success */
            if (*(*StreamData).Data.add(Index as usize)).is_null() {
                // out of resources
                FreeItem(((*StreamData).Data).cast(), TAG_PORTCLASS);

                if (*this_).m_TagSupportEnabled != 0 {
                    // free tag array
                    FreeItem(((*StreamData).Tags).cast(), TAG_PORTCLASS);
                }

                FreeItem((StreamData).cast(), TAG_PORTCLASS);
                // done
                return STATUS_INSUFFICIENT_RESOURCES;
            }

            // move to next header / mdl
            Mdl = (*Mdl).Next;
            Header = (Header as usize + (*Header).Size as usize) as PKSSTREAM_HEADER;

            Index += 1;
        }

        // store stream data
        (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[STREAM_DATA_OFFSET as usize] = StreamData as PVOID;

        *Data = TotalStreamData as ULONG;

        // mark irp as pending
        IoMarkIrpPending(Irp);

        // add irp to cancelable queue
        KsAddIrpToCancelableQueue(
            core::ptr::addr_of_mut!((*this_).m_IrpList),
            core::ptr::addr_of_mut!((*this_).m_IrpListLock),
            Irp,
            KsListEntryTail,
            Some(CancelStreamIrp),
        );

        // done
        return STATUS_SUCCESS;
    }
    pub unsafe fn GetMapping(&mut self, Buffer: *mut PUCHAR, BufferSize: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Irp: PIRP = core::ptr::null_mut();
        let mut Offset: ULONG = 0;
        let mut StreamData: PKSSTREAM_DATA;

        // check if there is an irp in the partially processed
        if !(*this_).m_Irp.is_null() {
            // use last irp
            if (*(*this_).m_Irp).Cancel == FALSE {
                Irp = (*this_).m_Irp;
                Offset = (*this_).m_CurrentOffset;
            } else {
                // irp has been cancelled
                free_stream_data((*this_).m_Irp);
                (*(*this_).m_Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;
                IoCompleteRequest((*this_).m_Irp, (IO_NO_INCREMENT as i8));
                Irp = core::ptr::null_mut();
                (*this_).m_Irp = Irp;
                (*this_).m_CurrentOffset = 0;
            }
        } else {
            // get a fresh new irp from the queue
            Irp = KsRemoveIrpFromCancelableQueue(
                core::ptr::addr_of_mut!((*this_).m_IrpList),
                core::ptr::addr_of_mut!((*this_).m_IrpListLock),
                KsListEntryHead,
                KsAcquireAndRemoveOnlySingleItem,
            );
            (*this_).m_Irp = Irp;
            Offset = 0;
            (*this_).m_CurrentOffset = Offset;

            if !(*this_).m_Irp.is_null() {
                // reset stream header index
                (*this_).m_StreamHeaderIndex = 0;

                // reset stream header
                (*this_).m_CurStreamHeader = (*(*this_).m_Irp).AssociatedIrp.SystemBuffer as PKSSTREAM_HEADER;
            }
        }

        if Irp.is_null() {
            // no irp buffer available
            return STATUS_UNSUCCESSFUL;
        }

        // get stream data
        StreamData = (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[STREAM_DATA_OFFSET as usize] as PKSSTREAM_DATA;

        // sanity check
        PC_ASSERT!(!StreamData.is_null());

        // get buffer size
        if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_IN {
            // sink pin
            *BufferSize = (*(*this_).m_CurStreamHeader).DataUsed - Offset;
        } else {
            // source pin
            *BufferSize = (*(*this_).m_CurStreamHeader).FrameExtent - Offset;
        }

        // sanity check
        PC_ASSERT!(*BufferSize != 0);

        // store buffer
        *Buffer = ((*(*StreamData).Data.add((*this_).m_StreamHeaderIndex as usize)) as PUCHAR).add(Offset as usize);

        return STATUS_SUCCESS;
    }
    pub unsafe fn UpdateMapping(&mut self, BytesWritten: ULONG) {
        let this_: *mut Self = self;
        let mut StreamData: *mut KSSTREAM_DATA;
        let mut Size: ULONG;
        let mut IoStack: PIO_STACK_LOCATION;

        // sanity check

        // get stream data
        StreamData = (*(*this_).m_Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[STREAM_DATA_OFFSET as usize] as *mut KSSTREAM_DATA;

        // sanity check

        // add to current offset
        (*this_).m_CurrentOffset += BytesWritten;

        if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_OUT {
            // store written bytes (source pin)
            (*(*this_).m_CurStreamHeader).DataUsed += BytesWritten;
        }

        // get audio buffer size
        if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_OUT {
            Size = (*(*this_).m_CurStreamHeader).FrameExtent;
        } else {
            Size = (*(*this_).m_CurStreamHeader).DataUsed;
        }

        // sanity check
        PC_ASSERT!(Size);

        if (*this_).m_CurrentOffset >= Size {
            // sanity check
            PC_ASSERT!(Size == (*this_).m_CurrentOffset);

            if (*this_).m_StreamHeaderIndex + 1 < (*StreamData).StreamHeaderCount {
                // move to next stream header
                (*this_).m_CurStreamHeader = ((*this_).m_CurStreamHeader as usize
                    + (*(*this_).m_CurStreamHeader).Size as usize) as PKSSTREAM_HEADER;

                // increment stream header index
                (*this_).m_StreamHeaderIndex += 1;

                // reset offset
                (*this_).m_CurrentOffset = 0;

                // done
                return;
            }

            //
            // all stream buffers have been played
            // check if this is a looped buffer
            //
            if (*(*this_).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING {
                // looped streaming repeat the buffers untill
                // the caller decides to stop the streams

                // re-insert irp
                KsAddIrpToCancelableQueue(
                    core::ptr::addr_of_mut!((*this_).m_IrpList),
                    core::ptr::addr_of_mut!((*this_).m_IrpListLock),
                    (*this_).m_Irp,
                    KsListEntryTail,
                    Some(CancelStreamIrp),
                );

                // clear current irp
                (*this_).m_Irp = core::ptr::null_mut();

                // reset offset
                (*this_).m_CurrentOffset = 0;

                // done
                return;
            }

            free_stream_data((*this_).m_Irp);

            // get io stack
            IoStack = IoGetCurrentIrpStackLocation((*this_).m_Irp);

            // store operation status
            (*(*this_).m_Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;

            // store operation length
            (*(*this_).m_Irp).IoStatus.Information = (*IoStack).Parameters.DeviceIoControl.OutputBufferLength as _;

            // a WoW64 caller's headers go back in its 48-byte layout (ks widened them at the probe)
            KsWow64NarrowStreamIrp((*this_).m_Irp);
            // complete the request
            IoCompleteRequest((*this_).m_Irp, (IO_SOUND_INCREMENT as i8));

            // remove irp as it is complete
            (*this_).m_Irp = core::ptr::null_mut();

            // reset offset
            (*this_).m_CurrentOffset = 0;
        }
    }
    pub unsafe fn NumData(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let mut OldLevel: KIRQL = 0;
        let mut NumDataAvailable: ULONG;
        let mut CurEntry: PLIST_ENTRY;
        let mut Irp: PIRP;
        let mut CurrentOffset: ULONG;
        let mut StreamHeaderIndex: ULONG;
        let mut CurStreamHeader: PKSSTREAM_HEADER;
        let mut StreamData: PKSSTREAM_DATA;
        let mut Size: ULONG;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), core::ptr::addr_of_mut!(OldLevel));

        NumDataAvailable = 0;
        CurEntry = core::ptr::addr_of_mut!((*this_).m_IrpList);

        // current IRP state
        Irp = (*this_).m_Irp;
        CurrentOffset = (*this_).m_CurrentOffset;
        StreamHeaderIndex = (*this_).m_StreamHeaderIndex;
        CurStreamHeader = (*this_).m_CurStreamHeader;

        loop {
            if !Irp.is_null() {
                // get stream data
                StreamData = (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[STREAM_DATA_OFFSET as usize] as PKSSTREAM_DATA;

                // loop over stream headers
                while StreamHeaderIndex < (*StreamData).StreamHeaderCount {
                    // get audio buffer size
                    if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_OUT {
                        Size = (*CurStreamHeader).FrameExtent;
                    } else {
                        Size = (*CurStreamHeader).DataUsed;
                    }

                    // increment available data
                    NumDataAvailable += Size - CurrentOffset;
                    CurrentOffset = 0;

                    // move to next stream header
                    CurStreamHeader = (((CurStreamHeader as ULONG_PTR) + ((*CurStreamHeader).Size as ULONG_PTR)) as PKSSTREAM_HEADER);
                    StreamHeaderIndex += 1;
                }
            }

            /* iterate to next entry */
            CurEntry = (*CurEntry).Flink;

            /* is the end of list reached */
            if CurEntry == core::ptr::addr_of_mut!((*this_).m_IrpList) {
                break;
            }

            /* get irp offset */
            Irp = ((CurEntry as *mut u8).sub(core::mem::offset_of!(IRP, Tail.Overlay.__bindgen_anon_2.ListEntry)) as PIRP);

            // next IRP state
            CurrentOffset = 0;
            StreamHeaderIndex = 0;
            CurStreamHeader = (*Irp).AssociatedIrp.SystemBuffer as PKSSTREAM_HEADER;
        }

        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);
        return NumDataAvailable;
    }
    pub unsafe fn CancelBuffers(&mut self) -> BOOL {
        let this_: *mut Self = self;
        //TODO: own cancel routine

        // is there an active irp
        if !(*this_).m_Irp.is_null() {
            // re-insert it to cancelable queue
            KsAddIrpToCancelableQueue(
                core::ptr::addr_of_mut!((*this_).m_IrpList),
                core::ptr::addr_of_mut!((*this_).m_IrpListLock),
                (*this_).m_Irp,
                KsListEntryTail,
                Some(CancelStreamIrp),
            );
            //set it to zero
            (*this_).m_Irp = core::ptr::null_mut();
        }

        // cancel all irps
        KsCancelIo(core::ptr::addr_of_mut!((*this_).m_IrpList), core::ptr::addr_of_mut!((*this_).m_IrpListLock));

        // done
        return (TRUE) as BOOL;
    }
    pub unsafe fn GetMappingWithTag(&mut self, Tag: PVOID, PhysicalAddress: PPHYSICAL_ADDRESS, VirtualAddress: *mut PVOID, ByteCount: PULONG, Flags: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut StreamData: PKSSTREAM_DATA = core::ptr::null_mut();
        let mut OldLevel: KIRQL = 0;
        let mut Size: ULONG = 0;
        let mut Data: LPBYTE = core::ptr::null_mut();

        /* sanity checks */
        PC_ASSERT!(!PhysicalAddress.is_null());
        PC_ASSERT!(!VirtualAddress.is_null());
        PC_ASSERT!(!ByteCount.is_null());
        PC_ASSERT!(!Flags.is_null());

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), core::ptr::addr_of_mut!(OldLevel));

        if (*this_).m_Irp.is_null() {
            // get an irp from the queue
            (*this_).m_Irp = RemoveHeadList_IRP(core::ptr::addr_of_mut!((*this_).m_IrpList));

            // check if there is an irp
            if (*this_).m_Irp.is_null() {
                // no irp available
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);

                DPRINT!("GetMappingWithTag no mapping available\n");
                return STATUS_NOT_FOUND;
            }

            // reset offset
            (*this_).m_CurrentOffset = 0;

            // reset tag index
            (*this_).m_TagIndex = 0;

            // reset stream header index
            (*this_).m_StreamHeaderIndex = 0;

            // reset stream header
            (*this_).m_CurStreamHeader = (*(*this_).m_Irp).AssociatedIrp.SystemBuffer as PKSSTREAM_HEADER;
        }

        // get stream data
        StreamData = (*(*this_).m_Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[(STREAM_DATA_OFFSET) as usize] as PKSSTREAM_DATA;

        // sanity check
        PC_ASSERT!((*this_).m_StreamHeaderIndex < (*StreamData).StreamHeaderCount);

        // store tag in irp
        (*(*StreamData).Tags.add((*this_).m_TagIndex as usize)).Tag = Tag;
        (*(*StreamData).Tags.add((*this_).m_TagIndex as usize)).Used = TRUE;
        (*this_).m_TagIndex += 1;

        // get audio buffer size
        if (*(*this_).m_Descriptor).DataFlow == KSPIN_DATAFLOW_OUT {
            Size = (*(*this_).m_CurStreamHeader).FrameExtent;
        } else {
            Size = (*(*this_).m_CurStreamHeader).DataUsed;
        }

        // sanity check
        PC_ASSERT!(Size != 0);

        // setup mapping
        Data = ((*(*StreamData).Data.add((*this_).m_StreamHeaderIndex as usize)) as LPBYTE).add((*this_).m_CurrentOffset as usize);
        *VirtualAddress = Data as PVOID;

        // get byte count
        *ByteCount = ((ROUND_TO_PAGES!(Data.add(1) as usize) as usize).wrapping_sub(Data as usize)) as ULONG;
        if *ByteCount > Size.wrapping_sub((*this_).m_CurrentOffset) {
            *ByteCount = Size.wrapping_sub((*this_).m_CurrentOffset);
        }
        (*this_).m_CurrentOffset = (*this_).m_CurrentOffset.wrapping_add(*ByteCount);

        if (*this_).m_CurrentOffset >= Size {
            // sanity check
            PC_ASSERT!(Size == (*this_).m_CurrentOffset);

            // increment header index
            (*this_).m_StreamHeaderIndex += 1;

            if (*this_).m_StreamHeaderIndex == (*StreamData).StreamHeaderCount {
                // last mapping
                *Flags = 1;

                //
                (*StreamData).nTags = (*this_).m_TagIndex;

                // insert mapping into free list
                InsertTailList(core::ptr::addr_of_mut!((*this_).m_FreeIrpList), core::ptr::addr_of_mut!((*(*this_).m_Irp).Tail.Overlay.__bindgen_anon_2.ListEntry));

                // clear irp
                (*this_).m_Irp = core::ptr::null_mut();
            } else {
                // one more mapping in the irp
                *Flags = 0;

                // move to next header
                (*this_).m_CurStreamHeader = ((*this_).m_CurStreamHeader as usize + (*(*this_).m_CurStreamHeader).Size as usize) as PKSSTREAM_HEADER;
            }
        }

        // get physical address
        *PhysicalAddress = MmGetPhysicalAddress(*VirtualAddress);

        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);

        DPRINT!("GetMappingWithTag Tag %p Buffer %p Flags %lu ByteCount %lx\n", Tag, VirtualAddress, *Flags, *ByteCount);
        // done
        return STATUS_SUCCESS;
    }
    pub unsafe fn ReleaseMappingWithTag(&mut self, Tag: PVOID) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Irp: PIRP = core::ptr::null_mut();
        let mut CurEntry: PLIST_ENTRY = core::ptr::null_mut();
        let mut StreamData: PKSSTREAM_DATA = core::ptr::null_mut();
        let mut IoStack: PIO_STACK_LOCATION = core::ptr::null_mut();
        let mut Index: ULONG = 0;
        let mut OldLevel: KIRQL = 0;

        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), core::ptr::addr_of_mut!(OldLevel));

        // check if used list empty
        if IsListEmpty(core::ptr::addr_of_mut!((*this_).m_FreeIrpList)) != 0 {
            // get current irp
            if (*this_).m_Irp.is_null() {
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);

                // this should not happen
                DPRINT!("ReleaseMappingWithTag Tag %p not found\n", Tag);
                return STATUS_NOT_FOUND;
            }

            Irp = (*this_).m_Irp;
        } else {
            // remove irp from used list
            CurEntry = RemoveHeadList(core::ptr::addr_of_mut!((*this_).m_FreeIrpList));

            // get irp from list entry
            Irp = CONTAINING_RECORD!(CurEntry, IRP, Tail.Overlay.__bindgen_anon_2.ListEntry) as PIRP;
        }

        // get stream data
        StreamData = (*Irp).Tail.Overlay.__bindgen_anon_1.__bindgen_anon_1.DriverContext[STREAM_DATA_OFFSET as usize] as PKSSTREAM_DATA;

        // release oldest in use mapping
        Index = 0;
        while Index < (*StreamData).nTags {
            if (*(*StreamData).Tags.add(Index as usize)).Used != FALSE {
                (*(*StreamData).Tags.add(Index as usize)).Used = FALSE;

                // Warn if wrong mapping released
                if (*(*StreamData).Tags.add(Index as usize)).Tag != Tag {
                    DPRINT1!("Mapping released out of order\n");
                }

                break;
            }
            Index += 1;
        }

        // If this is the current IRP, do not complete
        if Irp == (*this_).m_Irp {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);
            return STATUS_SUCCESS;
        }

        // check if this is the last one released mapping
        if Index + 1 == (*StreamData).nTags {
            // last mapping released
            // now check if this is a looped buffer
            if (*(*this_).m_ConnectDetails).Interface.Id == KSINTERFACE_STANDARD_LOOPED_STREAMING {
                // looped buffers are not completed when they have been played
                // they are completed when the stream is set to stop

                KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);

                // re-insert irp
                KsAddIrpToCancelableQueue(
                    core::ptr::addr_of_mut!((*this_).m_IrpList),
                    core::ptr::addr_of_mut!((*this_).m_IrpListLock),
                    Irp,
                    KsListEntryTail,
                    Some(CancelStreamIrp),
                );

                // done
                return STATUS_SUCCESS;
            }

            //
            // time to complete non looped buffer
            //

            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);

            // free stream data array
            FreeItem((*StreamData).Data as PVOID, TAG_PORTCLASS);

            // free stream tags array
            FreeItem((*StreamData).Tags as PVOID, TAG_PORTCLASS);

            // free stream data
            FreeItem(StreamData as PVOID, TAG_PORTCLASS);

            // get io stack
            IoStack = IoGetCurrentIrpStackLocation(Irp);

            // store operation status
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;

            // store operation length
            (*Irp).IoStatus.Information = (*IoStack).Parameters.DeviceIoControl.OutputBufferLength as _;

            // a WoW64 caller's headers go back in its 48-byte layout (ks widened them at the probe)
            KsWow64NarrowStreamIrp(Irp);
            // complete the request
            IoCompleteRequest(Irp, (IO_SOUND_INCREMENT as i8));
        } else {
            // there are still some headers not consumed
            InsertHeadList(
                core::ptr::addr_of_mut!((*this_).m_FreeIrpList),
                core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry),
            );

            KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn GetCurrentIrpOffset(&mut self) -> ULONG {
        let this_: *mut Self = self;
        (*this_).m_CurrentOffset
    }
    pub unsafe fn GetAcquiredTagRange(&mut self, FirstTag: *mut PVOID, LastTag: *mut PVOID) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut OldLevel: KIRQL = 0;
        let mut Ret: BOOLEAN = FALSE;
        //PIRP Irp;
        //PLIST_ENTRY CurEntry;
        //PKSSTREAM_DATA StreamData;

        // lock list
        KeAcquireSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), core::ptr::addr_of_mut!(OldLevel));

        // initialize to zero
        *FirstTag = core::ptr::null_mut();
        *LastTag = core::ptr::null_mut();

        UNIMPLEMENTED!();

        // release lock
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*this_).m_IrpListLock), OldLevel);
        // done
        return Ret;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
