use crate::prelude::*;
use crate::portcls::port_dmus_cpp_h::NewPortDMus;
use crate::portcls::port_topology_cpp_h::NewPortTopology;
use crate::portcls::port_wavecyclic_cpp_h::NewPortWaveCyclic;
use crate::portcls::port_wavepci_cpp_h::NewPortWavePci;
use crate::portcls::port_wavert_cpp_h::NewPortWaveRT;
use ntkrnl_sys::ddk::{RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn PcNewPort(OutPort: *mut PPORT, ClassId: REFCLSID) -> NTSTATUS {
    let Status: NTSTATUS;
    let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

    DPRINT!("PcNewPort entered\n");

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if OutPort.is_null() {
        DPRINT!("PcNewPort was supplied a NULL OutPort parameter\n");
        return STATUS_INVALID_PARAMETER;
    }

    if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortMidi)) != false {
        Status = NewPortDMus(OutPort);
    } else if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortDMus)) != false {
        Status = NewPortDMus(OutPort);
    } else if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortTopology)) != false {
        Status = NewPortTopology(OutPort);
    } else if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortWaveCyclic)) != false {
        Status = NewPortWaveCyclic(OutPort);
    } else if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortWavePci)) != false {
        Status = NewPortWavePci(OutPort);
    } else if IsEqualGUIDAligned(ClassId, core::ptr::addr_of!(CLSID_PortWaveRT)) != false {
        Status = NewPortWaveRT(OutPort);
    } else {

        if RtlStringFromGUID(ClassId, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS {
            DPRINT!("unknown interface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        Status = STATUS_NOT_SUPPORTED;
        return Status;
    }
    DPRINT!("PcNewPort Status %lx\n", Status);

    return Status;
}
