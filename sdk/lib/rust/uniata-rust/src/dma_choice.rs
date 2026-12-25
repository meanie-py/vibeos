//! Which IDE controllers use DMA. No hardware access, so tools/vibeos-test/tests/uniata_dma_choice.rs
//! tests it on the host.
//!
//! Most of the timing code in id_dma.rs has only been read, never run. A slow disk does no harm,
//! but a wrong DMA timing can damage data, and the older WDMA modes have no checksum that would
//! show it. So a controller stays in PIO until one has passed the disk tests.

use core::ffi::CStr;

/// IDE controllers whose setup code has run and passed the disk tests (tools/payloads/idesum),
/// device ID in the high half: QEMU's PIIX3 and PIIX4. Add one when a machine with it has passed.
pub const TESTED_IDE: [u32; 2] = [0x7010_8086, 0x7111_8086];
/// The same for AHCI, which has no choice between DMA and PIO: QEMU's ICH9.
const TESTED_AHCI: [u32; 1] = [0x2922_8086];

#[derive(Clone, Copy)]
pub struct Chip {
    /// PCI device ID in the high half, vendor ID in the low half.
    pub id: u32,
    pub ahci: bool,
}

/// The boot options.
#[derive(Clone, Copy, Default)]
pub struct Options {
    /// /IDENODMA: every IDE drive stays in PIO. Wins over /IDEDMA.
    pub no_dma: bool,
    /// /IDEDMA: untested controllers use DMA too, so that somebody can test one.
    pub dma: bool,
}

impl Chip {
    fn tested(self) -> bool {
        if self.ahci { TESTED_AHCI.contains(&self.id) } else { TESTED_IDE.contains(&self.id) }
    }

    /// The driver's own setup code for this controller applies. Without it the controller
    /// counts as unknown and keeps the timing that the firmware gave it.
    pub fn own_setup(self, options: Options) -> bool {
        self.ahci || self.tested() || (options.dma && !options.no_dma)
    }

    /// Drives on this controller may use DMA.
    pub fn dma(self, options: Options) -> bool {
        self.ahci || (!options.no_dma && self.own_setup(options))
    }

    /// For the boot line, so that a report from a real machine says which case it was.
    pub fn note(self, options: Options) -> &'static CStr {
        if self.tested() {
            c"tested chip"
        } else if self.ahci || options.no_dma {
            c"chip not tested"
        } else if options.dma {
            c"chip not tested, DMA by /IDEDMA"
        } else {
            c"chip not tested, PIO; /IDEDMA to try DMA"
        }
    }
}
