use crate::prelude::*;

use core::ffi::c_void;










unsafe extern "system" fn HubMailboxComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    (*Hub).m_Control.Reuse();

    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Hub %p mailbox register %u access failed 0x%lx, URB status 0x%lx\n",
            Hub,
            (*Hub).m_Control.Urb.SetupPacket[4 as usize] as core::ffi::c_uint,
            Status,
            (*Hub).m_Control.Urb.Hdr.Status
        );

        (*Hub).Post(HubEvent_TransferFailed);
        return;
    }

    (*Hub).Post(HubEvent_TransferDone);
}
unsafe extern "system" fn HubMailboxTransfer(this_: *mut HubFdo, Write: BOOLEAN, Register: USHORT) {
    let mut Status: NTSTATUS;

    (*this_).m_Control.SetSetup(
        if Write != 0 { (HUB_MAILBOX_WRITE_TYPE as u8) } else { (HUB_MAILBOX_READ_TYPE as u8) },
        if Write != 0 { (HUB_MAILBOX_WRITE_REQUEST as u8) } else { (HUB_MAILBOX_READ_REQUEST as u8) },
        (HUB_MAILBOX_SPACE) as USHORT,
        Register,
        (core::mem::size_of::<ULONG>() as ULONG) as USHORT,
    );

    Status = (*this_).m_Control.Send(
        (*this_).m_RootHubTarget,
        (*this_).UsbDevice(),
        Some(HubMailboxComplete),
        (this_).cast(),
        (core::ptr::addr_of_mut!((*this_).m_DromMailbox)).cast(),
        core::mem::size_of::<ULONG>() as ULONG,
        FALSE,
        (*this_).NeedsForwardProgress(),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Hub %p mailbox register %u %s not sent 0x%lx\n",
            this_,
            Register as core::ffi::c_uint,
            if Write != 0 { "write" } else { "read" },
            Status
        );
        (*this_).Post(HubEvent_TransferFailed);
    }
}

unsafe extern "system" fn HubDromReadUshort(Bytes: *const u8) -> u16 {
    return ((*Bytes.add(0) as u32) | ((*Bytes.add(1) as u32) << 8)) as u16;
}
#[no_mangle]
pub unsafe extern "system" fn HubDromReportFirmwareUpdateDevice(Hub: *mut HubFdo) {
    let Identity: *const HubRouterIdentity = core::ptr::addr_of!((*Hub).m_RouterIdentity);

    if (*Identity).Known == 0 || (*Hub).IsRootHub() != 0 || (*Hub).m_FwUpdateProtocol == 0 {
        return;
    }

    DPRINT1!("Hub %p firmware update device USB\\VID_%04X&PID_%04X&BCD_%04X&REV_%04X&GFU is not supported\n",
            Hub, (*Identity).VendorId as core::ffi::c_uint, (*Identity).ProductId as core::ffi::c_uint, (*Identity).BcdDevice as core::ffi::c_uint, (*Identity).Revision as core::ffi::c_uint);
}

impl HubMachine {
    pub unsafe fn ReadDromRegister(&mut self, Register: USHORT) {
        let this_: *mut Self = self;
        HubMailboxTransfer((*this_).m_Hub, FALSE, Register);
    }
    pub unsafe fn WriteDromRegister(&mut self, Register: USHORT, Value: ULONG) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_DromMailbox = Value;
        HubMailboxTransfer((*this_).m_Hub, TRUE, Register);
    }
    pub unsafe fn UseDromHeaderBuffer(&mut self) {
        let this_: *mut Self = self;
        RtlZeroMemory!(
            (*(*this_).m_Hub).m_DromHeader.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of_val(&(*(*this_).m_Hub).m_DromHeader),
        );
        (*(*this_).m_Hub).m_DromBuffer = (*(*this_).m_Hub).m_DromHeader.as_mut_ptr();
    }
    pub unsafe fn ReleaseDromBuffer(&mut self) {
        let this_: *mut Self = self;
        if !(*(*this_).m_Hub).m_DromPool.is_null() {
            ExFreePoolWithTag(((*(*this_).m_Hub).m_DromPool).cast(), HUB_TAG_HUB);
        }

        (*(*this_).m_Hub).m_DromPool = core::ptr::null_mut();
        (*(*this_).m_Hub).m_DromBuffer = core::ptr::null_mut();
        (*(*this_).m_Hub).m_DromLength = 0;
    }
    pub unsafe fn StoreDromWord(&mut self, Index: ULONG) {
        let this_: *mut Self = self;
        NT_ASSERT!((*(*this_).m_Hub).m_DromBuffer != core::ptr::null_mut());
        *(*(*this_).m_Hub).m_DromBuffer.add(Index as usize) = (*(*this_).m_Hub).m_DromMailbox;
    }
    pub unsafe fn ParseDromIdentity(&mut self) {
        let this_: *mut Self = self;
        let Identity: *mut HubRouterIdentity = core::ptr::addr_of_mut!((*(*this_).m_Hub).m_RouterIdentity);
        let Drom: *const UCHAR = (*(*this_).m_Hub).m_DromPool as *const UCHAR;
        let mut Entry: *const UCHAR = core::ptr::null();
        let Length: ULONG = (*(*this_).m_Hub).m_DromLength;
        let mut Offset: ULONG;

        if Drom.is_null() || *Drom.add(DROM_VERSION_OFFSET as usize) != 1 {
            return;
        }

        Offset = DROM_FIRST_ENTRY;
        while Offset + DROM_ENTRY_HEADER <= Length {
            'body: {
                Entry = Drom.add(Offset as usize);

                if (*Entry.add(0 as usize) as ULONG) == 0 {
                    DPRINT1!("Hub %p router DROM has a zero length entry at %lu\n", (*this_).m_Hub, Offset);
                    return;
                }

                if (*Entry.add(0 as usize) as ULONG) > Length - Offset {
                    DPRINT1!("Hub %p router DROM entry at %lu overruns the DROM\n", (*this_).m_Hub, Offset);
                    return;
                }

                if ((*Entry.add(1 as usize) as ULONG) & DROM_ENTRY_ADAPTER) != 0
                    || ((*Entry.add(1 as usize) as ULONG) & DROM_ENTRY_TYPE_MASK) != DROM_ENTRY_TYPE_IDENTITY
                {
                    break 'body;
                }

                if (*Entry.add(0 as usize) as ULONG) < DROM_IDENTITY_LENGTH {
                    DPRINT1!("Hub %p router DROM identity entry is only %u bytes\n", (*this_).m_Hub, *Entry.add(0 as usize) as ULONG);
                    return;
                }

                /* QUIRK: a later read that fails keeps this identity */
                (*Identity).VendorId = HubDromReadUshort(Entry.add(DROM_IDENTITY_VENDOR as usize));
                (*Identity).ProductId = HubDromReadUshort(Entry.add(DROM_IDENTITY_PRODUCT as usize));
                (*Identity).BcdDevice = HubDromReadUshort(Entry.add(DROM_IDENTITY_BCD as usize));
                (*Identity).Revision = *Entry.add(DROM_IDENTITY_REVISION as usize) as USHORT;
                (*Identity).Known = TRUE;

                DPRINT!("Hub %p router VID %04X PID %04X BCD %04X REV %04X\n",
                    (*this_).m_Hub, (*Identity).VendorId, (*Identity).ProductId, (*Identity).BcdDevice, (*Identity).Revision);
                return;
            }
            Offset += *Entry.add(0 as usize) as ULONG;
        }

        DPRINT1!("Hub %p router DROM has no identity entry\n", (*this_).m_Hub);
    }
    pub unsafe fn IsDromReadWanted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*(*this_).m_Hub).m_Parent.HubDepth != 0 && (*(*this_).m_Hub).m_FwUpdateProtocol == 1) as BOOLEAN;
    }
    pub unsafe fn MailboxValue(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).m_DromMailbox;
    }
    pub unsafe fn DromDataLength(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Header: *const UCHAR = ((*(*this_).m_Hub).m_DromHeader).as_ptr() as *const UCHAR;

        return (HubDromReadUshort(Header.add(DROM_LENGTH_OFFSET as usize) as *const UCHAR) as ULONG) & DROM_LENGTH_MASK;
    }
    pub unsafe fn AllocateDromBuffer(&mut self, Length: ULONG) -> BOOLEAN {
        let this_: *mut Self = self;
        let Bytes: ULONG = (ALIGN_UP_BY((Length) as _, (core::mem::size_of::<ULONG>() as ULONG) as _)) as ULONG;
        let Buffer: *mut ULONG;

        Buffer = ExAllocatePoolZero(NonPagedPool, (Bytes) as _, HUB_TAG_HUB) as *mut ULONG;
        if Buffer.is_null() {
            DPRINT1!("Hub %p no memory for a %lu byte router DROM\n", (*this_).m_Hub, Length);
            return FALSE;
        }

        (*(*this_).m_Hub).m_DromPool = Buffer;
        (*(*this_).m_Hub).m_DromBuffer = Buffer;
        (*(*this_).m_Hub).m_DromLength = Length;
        return TRUE;
    }
}
