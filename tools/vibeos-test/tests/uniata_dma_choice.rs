//! Which IDE controllers uniata lets use DMA (dma_choice.rs).
#[path = "../../../sdk/lib/rust/uniata-rust/src/dma_choice.rs"]
mod dma_choice;
use dma_choice::*;

const NONE: Options = Options { no_dma: false, dma: false };
const IDEDMA: Options = Options { no_dma: false, dma: true };
const IDENODMA: Options = Options { no_dma: true, dma: false };
const BOTH: Options = Options { no_dma: true, dma: true };

const PIIX3: Chip = Chip { id: 0x7010_8086, ahci: false };
const VIA: Chip = Chip { id: 0x0571_1106, ahci: false };

fn note(chip: Chip, options: Options) -> &'static str {
    chip.note(options).to_str().unwrap()
}

#[test]
fn a_tested_chip_uses_dma() {
    assert!(PIIX3.own_setup(NONE) && PIIX3.dma(NONE));
    assert!(PIIX3.dma(IDEDMA));
    assert_eq!(note(PIIX3, NONE), "tested chip");
}

#[test]
fn an_untested_chip_stays_in_pio_without_its_own_setup() {
    assert!(!VIA.own_setup(NONE) && !VIA.dma(NONE));
    assert_eq!(note(VIA, NONE), "chip not tested, PIO; /IDEDMA to try DMA");
}

#[test]
fn idedma_switches_an_untested_chip_on() {
    assert!(VIA.own_setup(IDEDMA) && VIA.dma(IDEDMA));
    assert_eq!(note(VIA, IDEDMA), "chip not tested, DMA by /IDEDMA");
}

#[test]
fn idenodma_wins() {
    for options in [IDENODMA, BOTH] {
        assert!(!PIIX3.dma(options));
        assert!(!VIA.dma(options) && !VIA.own_setup(options));
        assert_eq!(note(VIA, options), "chip not tested");
    }
}

#[test]
fn ahci_is_not_affected() {
    let other = Chip { id: 0x4391_1002, ahci: true };
    for options in [NONE, IDEDMA, IDENODMA, BOTH] {
        assert!(other.own_setup(options) && other.dma(options));
    }
    assert_eq!(note(other, NONE), "chip not tested");
}

/// The ICH9 has only run as AHCI. With the same ID in IDE mode it is not a tested chip.
#[test]
fn ahci_and_ide_are_tested_apart() {
    assert!(!Chip { id: 0x2922_8086, ahci: false }.dma(NONE));
    assert_eq!(note(Chip { id: 0x2922_8086, ahci: true }, NONE), "tested chip");
}
