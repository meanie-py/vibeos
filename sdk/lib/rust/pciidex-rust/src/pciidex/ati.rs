// PROJECT:     ReactOS ATA Bus Driver
// LICENSE:     BSD-2-Clause (https://spdx.org/licenses/BSD-2-Clause)
// PURPOSE:     ATI ATA controller minidriver
// COPYRIGHT:   Copyright 2026 Dmitry Borisov <di.sean@protonmail.com>
//
// Adapted from the FreeBSD ata-ati driver
// Copyright (c) 1998-2008 Søren Schmidt <sos@FreeBSD.org>
//
// Translated to Rust from drivers/storage/ide/pciidex/chipset/ati.c

use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut AtiEnableBits: [ATA_PCI_ENABLE_BITS; 2] = [
    _ATA_PCI_ENABLE_BITS {
        Register: 0x48 as UCHAR,
        Mask: 0x1 as UCHAR,
        ValueEnabled: 0 as UCHAR,
    },
    _ATA_PCI_ENABLE_BITS {
        Register: 0x48 as UCHAR,
        Mask: 0x8 as UCHAR,
        ValueEnabled: 0 as UCHAR,
    },
];

pub const PCI_DEV_IXP200_IDE: u32 = 0x4349;
pub const PCI_DEV_IXP300_IDE: u32 = 0x4369;
pub const PCI_DEV_IXP400_IDE: u32 = 0x4376;
pub const PCI_DEV_IXP600_IDE: u32 = 0x438C;
pub const PCI_DEV_IXP700_IDE: u32 = 0x439C;
#[no_mangle]
pub unsafe extern "C" fn AtiGetControllerProperties(
    Controller: *mut ATA_CONTROLLER,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut i: ULONG;

    PAGED_CODE!();
    ASSERT!((*Controller).Pci.VendorID as u32 == PCI_VEN_ATI);

    if (*Controller).Pci.DeviceID != (PCI_DEV_IXP200_IDE as u16)
        && (*Controller).Pci.DeviceID != (PCI_DEV_IXP300_IDE as u16)
        && (*Controller).Pci.DeviceID != (PCI_DEV_IXP400_IDE as u16)
        && (*Controller).Pci.DeviceID != (PCI_DEV_IXP600_IDE as u16)
        && (*Controller).Pci.DeviceID != (PCI_DEV_IXP700_IDE as u16)
    {
        return STATUS_NO_MATCH;
    }

    (*Controller).__bindgen_anon_1.ChannelEnableBits = AtiEnableBits.as_ptr();

    if (*Controller).Pci.DeviceID == (PCI_DEV_IXP600_IDE as u16) {
        (*Controller).MaxChannels = 1;
    }

    Status = PciIdeCreateChannelData(Controller, 0);
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    i = 0;
    while i < (*Controller).MaxChannels {
        let ChanData: *mut CHANNEL_DATA_PATA = ((*Controller).Channels[i as usize]).cast();

        (*ChanData).__bindgen_anon_1.SetTransferMode = Some(SvwSetTransferMode);
        (*ChanData).__bindgen_anon_1.TransferModeSupported = PIO_ALL
            | MWDMA_ALL
            | UDMA_MODES!(0, 5);

        if (*Controller).Pci.DeviceID == (PCI_DEV_IXP200_IDE as u16) {
            (*ChanData).__bindgen_anon_1.TransferModeSupported &= !UDMA_MODE5;
        }

        if SvwHasUdmaCable(Controller, i) == 0 {
            INFO!(
                b"CH %lu: BIOS hasn't selected mode faster than UDMA 2, assume 40-conductor cable\n\0"
                    .as_ptr() as *const i8,
                (*ChanData).__bindgen_anon_1.Channel,
            );
            (*ChanData).__bindgen_anon_1.TransferModeSupported &= !UDMA_80C_ALL;
        }

        i = i.wrapping_add(1);
    }

    return STATUS_SUCCESS;
}
