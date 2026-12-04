use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define NDEBUG (empty object-like macro; no Rust constant emitted)

const _: () = assert!(core::mem::offset_of!(EXTENDED_REQUEST, Address) >= core::mem::size_of::<STORAGE_REQUEST_BLOCK>());
const _: () = assert!(core::mem::offset_of!(EXTENDED_REQUEST, Cdb) >= core::mem::offset_of!(EXTENDED_REQUEST, Address) + core::mem::size_of::<STOR_ADDR_BTL8>());

#[no_mangle]
pub unsafe extern "system" fn StorpBuildUnitAddress(
    PdoExtension: PPDO_DEVICE_EXTENSION,
    Address: PSTOR_ADDR_BTL8,
) {
    RtlZeroMemory!(
        Address as *mut core::ffi::c_void,
        core::mem::size_of::<STOR_ADDR_BTL8>(),
    );

    (*Address).Type = STOR_ADDRESS_TYPE_BTL8 as USHORT;
    (*Address).AddressLength = STOR_ADDR_BTL8_ADDRESS_LENGTH as ULONG;
    (*Address).Path = (*PdoExtension).Bus as UCHAR;
    (*Address).Target = (*PdoExtension).Target as UCHAR;
    (*Address).Lun = (*PdoExtension).Lun as UCHAR;
}
#[no_mangle]
pub unsafe extern "system" fn StorpIsExtendedSrb(mut Srb: PVOID) -> BOOLEAN {
    let mut Header: PSTORAGE_REQUEST_BLOCK_HEADER = Srb as PSTORAGE_REQUEST_BLOCK_HEADER;

    return ((*Header).Function as ::core::ffi::c_int == (SRB_FUNCTION_STORAGE_REQUEST_BLOCK as i32))
        as ::core::ffi::c_int as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn StorpRequestReference(
    Srb: PSCSI_REQUEST_BLOCK,
) -> PQUEUED_REQUEST_REFERENCE {
    if StorpIsExtendedSrb(Srb as PVOID) != 0 {
        let Extended: PSTORAGE_REQUEST_BLOCK = Srb as PSTORAGE_REQUEST_BLOCK;

        return (*Extended).OriginalRequest as PQUEUED_REQUEST_REFERENCE;
    }

    return (*Srb).OriginalRequest as PQUEUED_REQUEST_REFERENCE;
}
#[no_mangle]
pub unsafe extern "system" fn StorpSrbDataBuffer(Srb: PSCSI_REQUEST_BLOCK) -> PVOID {
    if StorpIsExtendedSrb(Srb as PVOID) != 0 {
        let mut Extended: PSTORAGE_REQUEST_BLOCK = Srb as PSTORAGE_REQUEST_BLOCK;

        return (*Extended).DataBuffer;
    }

    return (*Srb).DataBuffer;
}
#[no_mangle]
pub unsafe extern "system" fn StorpBuildExtendedSrb(
    mut Srb: PSCSI_REQUEST_BLOCK,
    mut Request: PEXTENDED_REQUEST,
) {
    let mut Extended: PSTORAGE_REQUEST_BLOCK = core::ptr::addr_of_mut!((*Request).Srb);

    (*Extended).Length = core::mem::size_of::<_STORAGE_REQUEST_BLOCK>() as USHORT;
    (*Extended).Function = SRB_FUNCTION_STORAGE_REQUEST_BLOCK as UCHAR;
    (*Extended).SrbStatus = SRB_STATUS_PENDING as UCHAR;
    (*Extended).Signature = SRB_SIGNATURE as ULONG;
    (*Extended).Version = STORAGE_REQUEST_BLOCK_VERSION_1 as ULONG;
    (*Extended).SrbLength = core::mem::size_of::<_EXTENDED_REQUEST>() as ULONG;
    (*Extended).SrbFunction = (*Srb).Function as ULONG;
    (*Extended).SrbFlags = (*Srb).SrbFlags;
    (*Extended).RequestTag = (*Srb).QueueTag as ULONG;
    (*Extended).RequestAttribute = (*Srb).QueueAction as USHORT;
    (*Extended).TimeOutValue = (*Srb).TimeOutValue;
    (*Extended).DataTransferLength = (*Srb).DataTransferLength;
    (*Extended).DataBuffer = (*Srb).DataBuffer;

    /* The miniport hands this straight back to us on completion */
    (*Extended).OriginalRequest = (*Srb).OriginalRequest;
    (*Extended).MiniportContext = (*Srb).SrbExtension;

    (*Extended).AddressOffset =
        core::mem::offset_of!(EXTENDED_REQUEST, Address) as LONG as ULONG;

    (*Request).Address.Type = STOR_ADDRESS_TYPE_BTL8 as USHORT;
    (*Request).Address.AddressLength = STOR_ADDR_BTL8_ADDRESS_LENGTH as ULONG;
    (*Request).Address.Path = (*Srb).PathId;
    (*Request).Address.Target = (*Srb).TargetId;
    (*Request).Address.Lun = (*Srb).Lun;

    /* Only SRB_FUNCTION_EXECUTE_SCSI carries a CDB */
    if (*Srb).Function as ::core::ffi::c_int != (SRB_FUNCTION_EXECUTE_SCSI as i32) {
        return;
    }

    (*Extended).NumSrbExData = 1 as ULONG;
    (*(*Extended).SrbExDataOffset.as_mut_ptr().add(0 as usize)) =
        core::mem::offset_of!(EXTENDED_REQUEST, Cdb) as LONG as ULONG;

    (*Request).Cdb.Type = SrbExDataTypeScsiCdb16;
    (*Request).Cdb.Length = SRBEX_DATA_SCSI_CDB16_LENGTH as ULONG;
    (*Request).Cdb.ScsiStatus = (*Srb).ScsiStatus;
    (*Request).Cdb.SenseInfoBufferLength = (*Srb).SenseInfoBufferLength;
    (*Request).Cdb.CdbLength = (*Srb).CdbLength;
    (*Request).Cdb.SenseInfoBuffer = (*Srb).SenseInfoBuffer;

    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Request).Cdb.Cdb) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*Srb).Cdb) as *const core::ffi::c_void,
        core::mem::size_of::<[UCHAR; 16]>(),
    );
}
#[no_mangle]
pub unsafe extern "system" fn StorpCompleteExtendedSrb(
    mut Srb: PSCSI_REQUEST_BLOCK,
    mut Request: PEXTENDED_REQUEST,
) {
    let mut Extended: PSTORAGE_REQUEST_BLOCK = &raw mut (*Request).Srb;
    (*Srb).SrbStatus = (*Extended).SrbStatus;
    (*Srb).DataTransferLength = (*Extended).DataTransferLength;
    if (*Extended).NumSrbExData == 0 {
        return;
    }
    (*Srb).ScsiStatus = (*Request).Cdb.ScsiStatus;
    (*Srb).SenseInfoBufferLength = (*Request).Cdb.SenseInfoBufferLength;
}
