use crate::ucx01000::clientxrb_cpp_h::UcxCompleteHeldUrbIrp;
use crate::ucx01000::clientxrb_cpp_h::UcxCompleteUrb;
use crate::ucx01000::clientxrb_cpp_h::UcxForwardStreamsUrb;
use crate::ucx01000::urbroute_cpp_h::UcxNtStatusToUsbdStatus;
use crate::ucx01000::ucxutil_h_h::UcxVerifierBreak;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IoCsqInsertIrp, PIRP};
use core::ffi::c_void;










#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFailStreamsUrb(Irp: PIRP, Urb: PURB, Status: NTSTATUS) -> NTSTATUS {
    return UcxCompleteUrb(Irp, Urb, Status, UcxNtStatusToUsbdStatus(Status));
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFailStreamsUrb(Irp: PIRP, Urb: PURB, Status: NTSTATUS) -> NTSTATUS {
    return UcxCompleteUrb(Irp, Urb, Status, UcxNtStatusToUsbdStatus(Status));
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCreateStaticStreams(Endpoint: *mut UcxEndpoint, Count: ULONG, StreamsOut: *mut *mut UcxStaticStreams) -> NTSTATUS {
    let Verifying: BOOLEAN = (*(*Endpoint).m_Controller).m_DriverVerifierEnabled;
    let mut Init: UcxStaticStreamsInit = core::mem::zeroed();
    let mut Streams: *mut UcxStaticStreams = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Status: NTSTATUS;

    *StreamsOut = core::ptr::null_mut();

    RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as PVOID, core::mem::size_of::<UcxStaticStreamsInit>());
    Init.Endpoint = (*Endpoint).m_Handle;
    Init.StreamCount = Count;

    Status = (((*Endpoint).m_Callbacks.StaticStreamsAdd).unwrap_unchecked())((*Endpoint).m_Handle, Count, core::ptr::addr_of_mut!(Init));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Endpoint %p HCD streams add failed 0x%lx\n", (*Endpoint).m_Handle, Status);
        if !Init.Created.is_null() {
            WdfObjectDelete((Init.Created).cast());
        }
        return Status;
    }

    /* A success without a streams object is a controller driver bug */
    if Init.Created.is_null() {
        DPRINT1!("Endpoint %p HCD streams add created no streams object\n", (*Endpoint).m_Handle);
        UcxVerifierBreak(Verifying);
        return STATUS_INTERNAL_ERROR;
    }

    Streams = UcxStaticStreams::FromHandle(Init.Created);
    (*Streams).m_Init = core::ptr::null_mut();

    Status = if Init.Failed != 0 { STATUS_INTERNAL_ERROR } else { STATUS_SUCCESS };
    Index = 0;
    while NT_SUCCESS!(Status) && Index < Count {
        if (*(*Streams).Stream(Index)).Filled == 0 {
            Status = STATUS_INTERNAL_ERROR;
        }
        Index += 1;
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Endpoint %p HCD did not set every stream, %lu set calls for %lu streams\n",
                (*Endpoint).m_Handle, Init.SetInfoCalls, Count);
        UcxVerifierBreak(Verifying);
        WdfObjectDelete((Init.Created).cast());
        return Status;
    }

    *StreamsOut = Streams;
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCreateStaticStreams(Endpoint: *mut UcxEndpoint, Count: ULONG, StreamsOut: *mut *mut UcxStaticStreams) -> NTSTATUS {
    let Verifying: BOOLEAN = (*(*Endpoint).m_Controller).m_DriverVerifierEnabled;
    let mut Init: UcxStaticStreamsInit = core::mem::zeroed();
    let mut Streams: *mut UcxStaticStreams = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Status: NTSTATUS;

    *StreamsOut = core::ptr::null_mut();

    RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as PVOID, core::mem::size_of::<UcxStaticStreamsInit>());
    Init.Endpoint = (*Endpoint).m_Handle;
    Init.StreamCount = Count;

    Status = (((*Endpoint).m_Callbacks.StaticStreamsAdd).unwrap_unchecked())((*Endpoint).m_Handle, Count, core::ptr::addr_of_mut!(Init));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Endpoint %p HCD streams add failed 0x%lx\n", (*Endpoint).m_Handle, Status);
        if !Init.Created.is_null() {
            WdfObjectDelete((Init.Created).cast());
        }
        return Status;
    }

    /* A success without a streams object is a controller driver bug */
    if Init.Created.is_null() {
        DPRINT1!("Endpoint %p HCD streams add created no streams object\n", (*Endpoint).m_Handle);
        UcxVerifierBreak(Verifying);
        return STATUS_INTERNAL_ERROR;
    }

    Streams = UcxStaticStreams::FromHandle(Init.Created);
    (*Streams).m_Init = core::ptr::null_mut();

    Status = if Init.Failed != 0 { STATUS_INTERNAL_ERROR } else { STATUS_SUCCESS };
    Index = 0;
    while NT_SUCCESS!(Status) && Index < Count {
        if (*(*Streams).Stream(Index)).Filled == 0 {
            Status = STATUS_INTERNAL_ERROR;
        }
        Index += 1;
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Endpoint %p HCD did not set every stream, %lu set calls for %lu streams\n",
                (*Endpoint).m_Handle, Init.SetInfoCalls, Count);
        UcxVerifierBreak(Verifying);
        WdfObjectDelete((Init.Created).cast());
        return Status;
    }

    *StreamsOut = Streams;
    return STATUS_SUCCESS;
}

impl UcxEndpoint {
    pub unsafe fn HandleHubReset(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        (*this_).SetPending((Request).cast());
        let _ = (*this_).Post(EpEvent_HubEndpointReset);
    }
    pub unsafe fn OnHcdResetDone(&mut self, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        (*this_).SetPending((Irp).cast());
        let _ = (*this_).Post(EpEvent_EndpointResetDone);

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn OpenStaticStreams(&mut self, Irp: PIRP, Urb: PURB) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Client: *mut UcxUsbdHandle = (*UcxXrbFromUrb(Urb)).Handle;
        let mut Count: ULONG = (*Urb).__bindgen_anon_1.UrbOpenStaticStreams.NumberOfStreams;
        let mut Streams: *mut UcxStaticStreams = core::ptr::null_mut();
        let mut Irql: KIRQL = KeGetCurrentIrql();
        let mut Status: NTSTATUS;

        if Irql != (PASSIVE_LEVEL as KIRQL) {
            DPRINT1!("Endpoint %p streams open at IRQL %u\n", (*this_).m_Handle, Irql as core::ffi::c_uint);
            if (*Client).m_VerifierEnabled != 0 {
                KeBugCheckEx(
                    UCX_BUGCHECK_USB3,
                    (UCX_USB3_STREAMS_IRQL) as ULONG_PTR,
                    (Irql) as ULONG_PTR,
                    Irp as ULONG_PTR,
                    (*Client).m_ClientDeviceObject as ULONG_PTR,
                );
            }
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_PARAMETER);
        }

        if (*Client).m_StreamsGranted == 0 {
            DPRINT1!("Endpoint %p streams open without a streams grant\n", (*this_).m_Handle);
            if (*Client).m_VerifierEnabled != 0 {
                KeBugCheckEx(
                    UCX_BUGCHECK_USB3,
                    (UCX_USB3_STREAMS_NOT_GRANTED) as ULONG_PTR,
                    Irp as ULONG_PTR,
                    Urb as ULONG_PTR,
                    (*Client).m_ClientDeviceObject as ULONG_PTR,
                );
            }
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_PARAMETER);
        }

        if Count == 0 || Count > (*Client).m_GrantedStreams {
            DPRINT1!(
                "Endpoint %p streams open for %lu streams, %lu granted\n",
                (*this_).m_Handle,
                Count,
                (*Client).m_GrantedStreams
            );
            if (*Client).m_VerifierEnabled != 0 {
                KeBugCheckEx(
                    UCX_BUGCHECK_USB3,
                    (UCX_USB3_STREAMS_BAD_COUNT) as ULONG_PTR,
                    ((*Client).m_GrantedStreams) as ULONG_PTR,
                    (Count) as ULONG_PTR,
                    Urb as ULONG_PTR,
                );
            }
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_PARAMETER);
        }

        if UcxVerifierWantsFailure((*Client).m_VerifierFailEnableStaticStreams) != 0 {
            Status = UcxRandomErrorStatus();
            DPRINT1!("Endpoint %p streams open failed by verifier 0x%lx\n", (*this_).m_Handle, Status);
            return UcxFailStreamsUrb(Irp, Urb, Status);
        }

        /* One open at a time per endpoint */
        if InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_StreamsOpenCount)) != 1 {
            InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_StreamsOpenCount));
            DPRINT1!("Endpoint %p static streams are already open\n", (*this_).m_Handle);

            if (*Client).m_VerifierEnabled != 0 {
                KeBugCheckEx(
                    UCX_BUGCHECK_USB3,
                    (UCX_USB3_STREAMS_OPEN) as ULONG_PTR,
                    Irp as ULONG_PTR,
                    Urb as ULONG_PTR,
                    (*Client).m_ClientDeviceObject as ULONG_PTR,
                );
            }
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_DEVICE_STATE);
        }

        Status = UcxCreateStaticStreams(this_, Count, core::ptr::addr_of_mut!(Streams));
        if !NT_SUCCESS!(Status) {
            InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_StreamsOpenCount));
            return UcxFailStreamsUrb(Irp, Urb, Status);
        }

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(
                (*(*this_).m_Controller).m_TopologyLock
            ));

            NT_ASSERT!((*this_).m_Streams.is_null());
            (*this_).m_Streams = Streams;
        }

        return UcxForwardStreamsUrb(
            (*(*(*this_).m_Controller).m_RootHub).Pdo(),
            Irp,
            Urb,
            (*this_).m_Controller,
        );
    }
    pub unsafe fn CloseStaticStreams(&mut self, Irp: PIRP, Urb: PURB) -> NTSTATUS {
        let this_: *mut Self = self;
        if (((*(*this_).m_Controller).m_RootHubInD0) == 0) {
            return UcxCompleteUrb(Irp, Urb, STATUS_SUCCESS, USBD_STATUS_SUCCESS);
        }

        if KeGetCurrentIrql() != (PASSIVE_LEVEL as u8) {
            DPRINT1!("Endpoint %p streams close at IRQL %u\n", (*this_).m_Handle, KeGetCurrentIrql() as core::ffi::c_uint);
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_PARAMETER);
        }

        if (*this_).m_Streams.is_null() {
            DPRINT1!("Endpoint %p streams close with no streams open\n", (*this_).m_Handle);
            return UcxFailStreamsUrb(Irp, Urb, STATUS_INVALID_DEVICE_STATE);
        }

        return UcxForwardStreamsUrb(
            (*(*(*this_).m_Controller).m_RootHub).Pdo(),
            Irp,
            Urb,
            (*this_).m_Controller,
        );
    }
    pub unsafe fn HandleClientStreamsEnable(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        (*this_).SetPending(Request as PVOID);
        let _ = (*this_).Post(EpEvent_ClientStreamsEnable);
    }
    pub unsafe fn HandleClientStreamsDisable(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        (*this_).SetPending((Request).cast());
        let _ = (*this_).Post(EpEvent_ClientStreamsDisable);
    }
    pub unsafe fn OpenStaticStreamsComplete(&mut self, Irp: PIRP, Urb: PURB) -> NTSTATUS {
        let this_: *mut Self = self;
        let Info: PUSBD_STREAM_INFORMATION = (*Urb).__bindgen_anon_1.UrbOpenStaticStreams.Streams;
        let mut Streams: *mut UcxStaticStreams;
        let mut Entry: *mut UcxStream;
        let mut Index: ULONG;

        if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
            DPRINT1!("Endpoint %p HCD streams enable failed 0x%lx\n", (*this_).m_Handle, (*Irp).IoStatus.__bindgen_anon_1.Status);

            {
                let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock));

                Streams = (*this_).m_Streams;
                (*this_).m_Streams = core::ptr::null_mut();
            }

            if !Streams.is_null() {
                WdfObjectDelete(((*Streams).m_Handle).cast());
            }
        } else {
            Streams = (*this_).m_Streams;

            Index = 0;
            while Index < (*Streams).m_StreamCount {
                Entry = (*Streams).Stream(Index);

                (*Info.add(Index as usize)).PipeHandle = (*Entry).Pipe.Handle();
                (*Info.add(Index as usize)).StreamID = (*Entry).StreamId;
                (*Info.add(Index as usize)).MaximumTransferSize = (*Entry).Pipe.MaximumTransferSize;
                (*Info.add(Index as usize)).PipeFlags = 0;
                Index += 1;
            }
        }

        /* The machine never saw this open; finish it here */
        if (*this_).m_OpenFailedOnReset != 0 {
            (*this_).m_OpenFailedOnReset = FALSE;
            InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_StreamsOpenCount));
            UcxCompleteHeldUrbIrp(Irp);

            return STATUS_MORE_PROCESSING_REQUIRED;
        }

        (*this_).SetPending((Irp).cast());
        (*this_).Post(EpEvent_StreamsOpened);

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn CloseStaticStreamsComplete(&mut self, Irp: PIRP) -> NTSTATUS {
        let this_: *mut Self = self;
        (*this_).SetPending(Irp as PVOID);
        (*this_).Post(EpEvent_StreamsClosed);

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn AbortPipe(&mut self, Irp: PIRP, Urb: PURB) -> NTSTATUS {
        let this_: *mut Self = self;
        if (*this_).m_HasMachine == 0 || (*this_).Post(EpEvent_ClientAbortUrb) == 0
        {
            DPRINT1!("Endpoint %p abort pipe failed, endpoint is not running\n", (*this_).m_Handle);
            return UcxCompleteUrb(Irp,
                                  Urb,
                                  STATUS_NO_SUCH_DEVICE,
                                  UcxNtStatusToUsbdStatus(STATUS_NO_SUCH_DEVICE));
        }

        IoCsqInsertIrp(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_AbortPipeCsq), Irp, core::ptr::addr_of_mut!((*this_).m_AbortCsqContext));
        (*this_).Post(EpEvent_AbortUrbParked);

        return STATUS_PENDING;
    }
    pub unsafe fn GetIsochPathDelays(&mut self, Irp: PIRP, Urb: PURB) -> NTSTATUS {
        let this_: *mut Self = self;
        let Request: *mut _URB_GET_ISOCH_PIPE_TRANSFER_PATH_DELAYS = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbGetIsochPipeTransferPathDelays);
        let mut Delays: UCX_ENDPOINT_ISOCH_TRANSFER_PATH_DELAYS = core::mem::zeroed();
        let mut Status: NTSTATUS;

        if (*this_).m_Pipe.TransferType != UcxTransferType_Isochronous {
            DPRINT1!("Endpoint %p path delay query on a non isoch pipe\n", (*this_).m_Handle);
            return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
        }

        if (*this_).m_Callbacks.GetIsochTransferPathDelays.is_none() {
            DPRINT!("Endpoint %p has no path delay callback\n", (*this_).m_Handle);
            return UcxCompleteUrb(Irp, Urb, STATUS_NOT_SUPPORTED, USBD_STATUS_NOT_SUPPORTED);
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Delays) as PVOID,
            core::mem::size_of::<UCX_ENDPOINT_ISOCH_TRANSFER_PATH_DELAYS>(),
        );
        Status = ((*this_).m_Callbacks.GetIsochTransferPathDelays.unwrap_unchecked())(
            (*this_).m_Handle,
            core::ptr::addr_of_mut!(Delays),
        );
        if NT_SUCCESS!(Status) {
            (*Request).MaximumSendPathDelayInMilliSeconds = Delays.MaximumSendPathDelayInMilliSeconds;
            (*Request).MaximumCompletionPathDelayInMilliSeconds = Delays.MaximumCompletionPathDelayInMilliSeconds;
        } else {
            DPRINT1!("Endpoint %p path delay callback failed 0x%lx\n", (*this_).m_Handle, Status);
        }

        return UcxCompleteUrb(Irp, Urb, Status, UcxNtStatusToUsbdStatus(Status));
    }
}
