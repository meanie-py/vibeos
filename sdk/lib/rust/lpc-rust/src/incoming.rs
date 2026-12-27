//! Native capture for flat datagrams and replies. No view of user storage
//! crosses the port lookup or the acquisition of LpcpLock.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::capture::{Bounded, Header, Reject, Snapshot};
use core::mem::{offset_of, size_of};
use ntkrnl_sys::{
    base::NTSTATUS,
    constants::{STATUS_INVALID_PARAMETER, STATUS_PORT_MESSAGE_TOO_LONG},
    ddk::{KPROCESSOR_MODE, PCLIENT_ID, PLPCP_MESSAGE, PORT_MESSAGE, PPORT_MESSAGE, _LPCP_MESSAGE},
    probe::{probe_read_generic, safe_copy_from_user},
};

impl Header for PORT_MESSAGE {
    fn lengths(&self) -> (i16, i16) {
        // SAFETY: the two signed SHORTs overlay the first ULONG.
        let pair = unsafe { self.u1.s1 };
        (pair.DataLength, pair.TotalLength)
    }
}

/// Windows delivers header plus data as the total, whatever room the sender counted after the
/// data (measured on Windows 11, x64). The sender's own total is checked before this. The C
/// passes the sender's total on.
pub(crate) fn deliver_exact_total(header: &mut PORT_MESSAGE) {
    // SAFETY: the two signed SHORTs overlay the first ULONG. Every caller has checked
    // that header plus data fits in the sender's SHORT total.
    unsafe {
        header.u1.s1.TotalLength = size_of::<PORT_MESSAGE>() as i16 + header.u1.s1.DataLength;
    }
}

pub(crate) struct Incoming<M> {
    message: M,
    mode: KPROCESSOR_MODE,
}

impl Incoming<Snapshot<PORT_MESSAGE>> {
    /// # Safety
    /// Use the actual previous mode. Kernel callers must supply live,
    /// initialized storage. PORT_MESSAGE contains only plain ABI fields.
    pub(crate) unsafe fn read(
        source: PPORT_MESSAGE,
        mode: KPROCESSOR_MODE,
    ) -> Result<Self, NTSTATUS> {
        // SAFETY: LPC requests ULONG alignment even on 64-bit kernels.
        // The caller supplies the trust level for both protected copies.
        let message = Snapshot::read(source.cast(), |p| unsafe {
            probe_read_generic::<PORT_MESSAGE>(p.cast(), 4, mode)
        })
        .map_err(|e| match e {
            Reject::Shape => STATUS_INVALID_PARAMETER,
            Reject::Fault(st) => st,
        })?;
        Ok(Self { message, mode })
    }

    /// A reply with an optional timeout must probe both arguments before
    /// rejecting the header. Do not fetch the header a second time here.
    ///
    /// # Safety
    /// Same requirements as read. The header must be the value captured
    /// at this address in this mode, with a protected read and the user-mode
    /// ULONG alignment check when applicable.
    pub(crate) unsafe fn from_header(
        source: PPORT_MESSAGE,
        mode: KPROCESSOR_MODE,
        header: PORT_MESSAGE,
    ) -> Result<Self, NTSTATUS> {
        let message = Snapshot::from_header(source.cast(), header).ok_or(STATUS_INVALID_PARAMETER)?;
        Ok(Self { message, mode })
    }

    pub(crate) fn header(&self) -> &PORT_MESSAGE {
        self.message.header()
    }

    /// # Safety
    /// The initialized port and message lookaside must outlive the capture.
    pub(crate) unsafe fn bind(
        self,
        limit: u32,
    ) -> Result<Incoming<Bounded<PORT_MESSAGE>>, NTSTATUS> {
        // SAFETY: the executive sets the fixed zone allocation size at boot.
        let zone = unsafe { crate::port::LpcpMaxMessageSize } as usize;
        let capacity = zone
            .checked_sub(offset_of!(_LPCP_MESSAGE, Request))
            .ok_or(STATUS_PORT_MESSAGE_TOO_LONG)?;
        let message = self
            .message
            .bind(limit as usize, capacity)
            .ok_or(STATUS_PORT_MESSAGE_TOO_LONG)?;
        Ok(Incoming {
            message,
            mode: self.mode,
        })
    }
}

impl Incoming<Bounded<PORT_MESSAGE>> {
    /// # Safety
    /// Supply a private, fresh zone message. Discard the allocation on
    /// failure. A non-null client ID must point to the live sending thread.
    /// The source must still belong to the calling address space.
    pub(crate) unsafe fn write(
        self,
        zone: PLPCP_MESSAGE,
        kind: u32,
        client: PCLIENT_ID,
    ) -> Result<(), NTSTATUS> {
        // SAFETY: bind checked the complete aligned destination extent.
        // Do not publish the header or copy caller padding on a fault.
        unsafe {
            let dst = core::ptr::addr_of_mut!((*zone).Request);
            let payload = dst.cast::<u8>().add(size_of::<PORT_MESSAGE>());
            let (mut header, bytes, pad) = self
                .message
                .copy(|p, n| safe_copy_from_user(payload.cast(), p.cast(), n, 1, self.mode))?;
            payload.add(bytes).write_bytes(0, pad);
            deliver_exact_total(&mut header);
            (*dst).u2.ZeroInit = 0;
            crate::reply::LpcpMoveMessageHeader(dst, &raw mut header, kind, client);
            Ok(())
        }
    }
}
