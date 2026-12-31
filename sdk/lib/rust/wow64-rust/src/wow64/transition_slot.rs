//! What to store in a 32-bit DLL's `Wow64Transition` slot when the DLL is mapped.
//!
//! The slot is an ordinary pointer with a base relocation. The host writes it as soon as the view
//! exists; the guest's ntdll relocates a DLL that is not at its preferred base after that, and adds
//! the distance to whatever the slot holds. So the value stored for such a DLL is short by that
//! distance. The conditions are the ones of the guest's loader (ntdll-rust `ldr/ldrutils.rs`,
//! `LdrRelocateImageWithBias`).

const FILE_DLL: u16 = 0x2000;
const FILE_RELOCS_STRIPPED: u16 = 0x0001;
const DIRECTORY_BASERELOC: usize = 5;
const REL_BASED_HIGHLOW: u16 = 3;

fn u16_at(image: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(image.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(image: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(image.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// How far the guest's loader will move the pointer at `slot_rva` of the mapped PE32 `image`:
/// `None` if it does not relocate it.
fn distance_to_come(image: &[u8], slot_rva: u32, base: u32) -> Option<u32> {
    let nt = u32_at(image, 0x3c)? as usize;
    let characteristics = u16_at(image, nt.checked_add(22)?)?;
    if characteristics & FILE_DLL == 0 || characteristics & FILE_RELOCS_STRIPPED != 0 {
        return None;
    }
    let preferred = u32_at(image, nt.checked_add(24 + 28)?)?;
    let directory = nt.checked_add(24 + 96 + 8 * DIRECTORY_BASERELOC)?;
    let mut block = u32_at(image, directory)? as usize;
    let end = block.checked_add(u32_at(image, directory + 4)? as usize)?;
    if block == 0 {
        return None;
    }
    while block < end {
        let page = u32_at(image, block)?;
        let size = u32_at(image, block + 4)? as usize;
        if size < 8 {
            return None;
        }
        if slot_rva & !0xfff == page {
            for at in (block + 8..block + size).step_by(2) {
                let entry = u16_at(image, at)?;
                if entry >> 12 == REL_BASED_HIGHLOW && page + u32::from(entry & 0xfff) == slot_rva {
                    return Some(base.wrapping_sub(preferred));
                }
            }
        }
        block = block.checked_add(size)?;
    }
    None
}

/// The value to store at `slot_rva`, so that the slot holds `target` once the guest's loader is done
/// with the image. `not_at_base` is what the mapping returned: the loader goes by it.
pub fn value_before_relocation(image: &[u8], slot_rva: u32, base: u32, not_at_base: bool, target: u32) -> u32 {
    let distance = if not_at_base { distance_to_come(image, slot_rva, base) } else { None };
    target.wrapping_sub(distance.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREFERRED: u32 = 0x7c06_0000;
    const SLOT_RVA: u32 = 0x204c;
    const TARGET: u32 = 0x0038_0000;

    /// A mapped DLL whose second relocation block has an entry for `SLOT_RVA`.
    fn dll() -> Vec<u8> {
        let mut image = vec![0u8; 0x4000];
        let mut put = |at: usize, bytes: &[u8]| image[at..at + bytes.len()].copy_from_slice(bytes);
        put(0x3c, &0x80u32.to_le_bytes());
        put(0x80 + 22, &FILE_DLL.to_le_bytes());
        put(0x80 + 52, &PREFERRED.to_le_bytes());
        put(0x80 + 160, &0x3000u32.to_le_bytes());
        put(0x80 + 164, &24u32.to_le_bytes());
        put(0x3000, &0x1000u32.to_le_bytes());
        put(0x3004, &12u32.to_le_bytes());
        put(0x3008, &0x304cu16.to_le_bytes()); // the same offset in another page
        put(0x300c, &0x2000u32.to_le_bytes());
        put(0x3010, &12u32.to_le_bytes());
        put(0x3014, &0x3010u16.to_le_bytes());
        put(0x3016, &0x304cu16.to_le_bytes());
        image
    }

    /// What `LdrRelocateImageWithBias` leaves in the slot.
    fn relocated(value: u32, base: u32) -> u32 {
        value.wrapping_add(base.wrapping_sub(PREFERRED))
    }

    #[test]
    fn a_moved_dll_ends_with_the_target_in_its_slot() {
        for base in [0x0099_0000u32, 0x7c1e_0000] {
            let value = value_before_relocation(&dll(), SLOT_RVA, base, true, TARGET);
            assert_eq!(relocated(value, base), TARGET, "{base:#x}");
        }
    }

    #[test]
    fn a_dll_at_its_base_gets_the_target_itself() {
        assert_eq!(value_before_relocation(&dll(), SLOT_RVA, PREFERRED, false, TARGET), TARGET);
    }

    #[test]
    fn a_pointer_the_loader_leaves_alone_gets_the_target_itself() {
        let base = 0x0099_0000;
        let mut stripped = dll();
        stripped[0x80 + 22] |= FILE_RELOCS_STRIPPED as u8;
        let mut program = dll();
        program[0x80 + 23] = 0;
        let mut no_directory = dll();
        no_directory[0x80 + 160..0x80 + 168].fill(0);
        for (image, slot) in [(stripped, SLOT_RVA), (program, SLOT_RVA), (no_directory, SLOT_RVA), (dll(), SLOT_RVA + 4)] {
            assert_eq!(value_before_relocation(&image, slot, base, true, TARGET), TARGET);
        }
    }

    #[test]
    fn a_damaged_relocation_table_ends_the_search() {
        let mut empty_block = dll();
        empty_block[0x3004] = 0;
        let mut beyond = dll();
        beyond[0x80 + 160..0x80 + 164].copy_from_slice(&0xffff_fff0u32.to_le_bytes());
        for image in [empty_block, beyond, vec![0; 16], Vec::new()] {
            assert_eq!(value_before_relocation(&image, SLOT_RVA, 0x0099_0000, true, TARGET), TARGET);
        }
    }
}
