use crate::prelude::*;
use crate::portcls::miniport_dmus_cpp_h::NewMiniportDMusUART;
use crate::portcls::miniport_fmsynth_cpp_h::NewMiniportFmSynth;
use ntkrnl_sys::ddk::{ExFreePool, UINT_PTR};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_new(Size: usize, PoolType: POOL_TYPE, Tag: u32) -> PVOID {
    let P: PVOID = ExAllocatePoolWithTag(PoolType, (Size) as SIZE_T, Tag);
    if !P.is_null() {
        RtlZeroMemory!(P, Size);
    }
    return P;
}

#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete__0(ptr: PVOID) {
    ExFreePool(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete__1(ptr: PVOID, _: UINT_PTR) {
    ExFreePool(ptr);
}

#[no_mangle]
pub unsafe extern "system" fn PcNewMiniport(OutMiniport: *mut PMINIPORT, ClassId: REFCLSID) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_INVALID_PARAMETER;

    DPRINT!("PcNewMiniport entered\n");
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if OutMiniport.is_null() {
        DPRINT!("PcNewMiniport was supplied a NULL OutPort parameter\n");
        return STATUS_INVALID_PARAMETER;
    }

    if IsEqualGUIDAligned(core::ptr::addr_of!(ClassId), core::ptr::addr_of!(CLSID_MiniportDriverDMusUART)) != false
        || IsEqualGUIDAligned(core::ptr::addr_of!(ClassId), core::ptr::addr_of!(CLSID_MiniportDriverUart)) != false
        || IsEqualGUIDAligned(core::ptr::addr_of!(ClassId), core::ptr::addr_of!(CLSID_MiniportDriverDMusUARTCapture)) != false
    {
        Status = NewMiniportDMusUART(OutMiniport, ClassId);
    } else if IsEqualGUIDAligned(core::ptr::addr_of!(ClassId), core::ptr::addr_of!(CLSID_MiniportDriverFmSynth)) != false
        || IsEqualGUIDAligned(core::ptr::addr_of!(ClassId), core::ptr::addr_of!(CLSID_MiniportDriverFmSynthWithVol)) != false
    {
        Status = NewMiniportFmSynth(OutMiniport, ClassId);
    } else {
        Status = STATUS_INVALID_PARAMETER;
    }

    DPRINT!("PcNewMiniport Status %x\n", Status);
    return Status;
}
