//! Where kd64's packets go. The C picks it when it is built: with KDBG, ntoskrnl.h renames
//! `KdSendPacket` and `KdReceivePacket` to the built-in debugger's. Here the debugger is in every
//! amd64 kernel and a boot asks for it, so the pick is made at run time.

use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::{KD_CONTEXT, PSTRING};

type KDSTATUS = ULONG;

extern "C" {
    /// kd-rust's kdio.rs.
    static mut KdbgActive: BOOLEAN;
}

mod kd {
    use super::*;
    extern "system" {
        pub fn KdSendPacket(packet_type: ULONG, header: PSTRING, data: PSTRING, context: *mut KD_CONTEXT);
        pub fn KdReceivePacket(packet_type: ULONG, header: PSTRING, data: PSTRING, length: *mut ULONG, context: *mut KD_CONTEXT) -> KDSTATUS;
    }
}

#[cfg(target_arch = "x86_64")]
extern "system" {
    fn KdbgSendPacket(packet_type: ULONG, header: PSTRING, data: PSTRING, context: *mut KD_CONTEXT);
    fn KdbgReceivePacket(packet_type: ULONG, header: PSTRING, data: PSTRING, length: *mut ULONG, context: *mut KD_CONTEXT) -> KDSTATUS;
}

pub unsafe fn KdSendPacket(packet_type: ULONG, header: PSTRING, data: PSTRING, context: *mut KD_CONTEXT) {
    #[cfg(target_arch = "x86_64")]
    if KdbgActive != 0 {
        return KdbgSendPacket(packet_type, header, data, context);
    }
    kd::KdSendPacket(packet_type, header, data, context)
}

pub unsafe fn KdReceivePacket(packet_type: ULONG, header: PSTRING, data: PSTRING, length: *mut ULONG, context: *mut KD_CONTEXT) -> KDSTATUS {
    #[cfg(target_arch = "x86_64")]
    if KdbgActive != 0 {
        return KdbgReceivePacket(packet_type, header, data, length, context);
    }
    kd::KdReceivePacket(packet_type, header, data, length, context)
}
