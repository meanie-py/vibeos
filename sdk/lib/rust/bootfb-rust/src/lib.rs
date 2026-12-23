//! The framebuffer the loader left the machine in, as it describes it in the hardware tree:
//! HARDWARE\DESCRIPTION\System\MultifunctionAdapter\<N>\DisplayController\<M>.
//!
//! The kernel's loader block has the same data, but is gone once drivers other than the boot
//! ones start.
#![cfg_attr(not(test), no_std)]

/// `CmResourceTypeMemory` and `CmResourceTypeDeviceSpecific`.
const MEMORY: u8 = 3;
const DEVICE_SPECIFIC: u8 = 5;

/// CM_FULL_RESOURCE_DESCRIPTOR up to its partial descriptors: interface type, bus number, then
/// version, revision and count.
const COUNT_AT: usize = 12;
const DESCRIPTORS_AT: usize = 16;
/// Where the 8-byte aligned union of a CM_PARTIAL_RESOURCE_DESCRIPTOR starts (pshpack4).
const UNION_AT: usize = 4;

/// Where the visible picture is and what its pixels look like. `stride` is in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BootFramebuffer {
    pub physical: u64,
    /// Bytes from `physical` to the end of the video memory.
    pub size: u32,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub bits_per_pixel: u32,
    pub red: u32,
    pub green: u32,
    pub blue: u32,
}

/// Reads the "Configuration Data" of a display controller. `descriptor_size` is
/// `sizeof(CM_PARTIAL_RESOURCE_DESCRIPTOR)`, which depends on the architecture.
pub fn parse(data: &[u8], descriptor_size: usize) -> Option<BootFramebuffer> {
    let word = |at: usize| {
        let bytes = data.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    let mut found = BootFramebuffer::default();
    let mut offset = 0;
    for i in 0..word(COUNT_AT)? as usize {
        let at = DESCRIPTORS_AT.checked_add(i.checked_mul(descriptor_size)?)?;
        match *data.get(at)? {
            MEMORY => {
                let start = at + UNION_AT;
                found.physical = word(start)? as u64 | (word(start + 4)? as u64) << 32;
                found.size = word(start + 8)?;
            }
            DEVICE_SPECIFIC => {
                // CM_FRAMEBUF_DEVICE_DATA follows its descriptor, which is the last one:
                // version, revision, clock, offset, then the picture and the colour masks.
                let field = |n: usize| word(at + descriptor_size + 8 + n * 4);
                offset = field(0)?;
                found.width = field(1)?;
                found.height = field(2)?;
                found.stride = field(3)?;
                found.bits_per_pixel = field(4)?;
                found.red = field(5)?;
                found.green = field(6)?;
                found.blue = field(7)?;
                break;
            }
            _ => {}
        }
    }
    if found.physical == 0 || found.width == 0 {
        return None;
    }
    // The memory resource is the whole video memory; the picture starts `offset` into it.
    if found.size == 0 {
        let line = found.stride.checked_mul(found.bits_per_pixel / 8)?;
        found.size = line.checked_mul(found.height)?;
    } else {
        found.size = found.size.checked_sub(offset).filter(|&size| size != 0)?;
    }
    found.physical = found.physical.checked_add(offset as u64)?;
    Some(found)
}

#[cfg(windows)]
pub use registry::find;

#[cfg(windows)]
mod registry {
    use super::{parse, BootFramebuffer};
    use ntkrnl_sys::constants::{KEY_READ, OBJ_CASE_INSENSITIVE, OBJ_KERNEL_HANDLE};
    use ntkrnl_sys::ddk::*;
    use ntkrnl_sys::inline::common::InitializeObjectAttributes;

    const TAG: u32 = u32::from_le_bytes(*b"BtFb");
    const PATH: &[u8] =
        b"\\Registry\\Machine\\HARDWARE\\DESCRIPTION\\System\\MultifunctionAdapter\\";
    const CONTROLLER: &[u8] = b"\\DisplayController\\";
    const VALUE: &[u8] = b"Configuration Data\0";

    /// A key or value name, built from ASCII.
    struct Name {
        text: [u16; 128],
        length: usize,
    }

    impl Name {
        fn new() -> Self {
            Name {
                text: [0; 128],
                length: 0,
            }
        }
        fn push(&mut self, part: &[u8]) {
            let free = self.text.iter_mut().skip(self.length);
            for (slot, &c) in free.zip(part) {
                *slot = c as u16;
                self.length += 1;
            }
        }
        fn push_number(&mut self, value: u32) {
            if value >= 10 {
                self.push_number(value / 10);
            }
            self.push(&[b'0' + (value % 10) as u8]);
        }
    }

    /// The framebuffer the loader described, if there is one. Call at PASSIVE_LEVEL.
    pub fn find() -> Option<BootFramebuffer> {
        // The loader hangs the display off its ISA (BIOS) or UEFI adapter, and N counts every
        // adapter written before it: the PCI BIOS key, one per PCI bus, then ACPI. A board with
        // a few bridges puts it at 4 or later, so try every index the loader could use.
        for adapter in 0..64 {
            for controller in 0..2 {
                let mut path = Name::new();
                path.push(PATH);
                path.push_number(adapter);
                path.push(CONTROLLER);
                path.push_number(controller);
                path.push(b"\0");
                // SAFETY: the path is a terminated string that outlives the call.
                if let Some(found) = unsafe { read(&path) } {
                    return Some(found);
                }
            }
        }
        None
    }

    unsafe fn read(path: &Name) -> Option<BootFramebuffer> {
        let mut key: HANDLE = core::ptr::null_mut();
        let mut name: UNICODE_STRING = core::mem::zeroed();
        let mut attributes: OBJECT_ATTRIBUTES = core::mem::zeroed();
        RtlInitUnicodeString(&mut name, path.text.as_ptr());
        InitializeObjectAttributes(
            &mut attributes,
            &mut name,
            (OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE) as _,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if ZwOpenKey(&mut key, KEY_READ as _, &mut attributes) < 0 {
            return None;
        }
        let found = configuration(key);
        ZwClose(key);
        found
    }

    unsafe fn configuration(key: HANDLE) -> Option<BootFramebuffer> {
        let mut value = Name::new();
        value.push(VALUE);
        let mut name: UNICODE_STRING = core::mem::zeroed();
        RtlInitUnicodeString(&mut name, value.text.as_ptr());
        let class = _KEY_VALUE_INFORMATION_CLASS_KeyValuePartialInformation;
        let mut size = 0;
        ZwQueryValueKey(key, &mut name, class, core::ptr::null_mut(), 0, &mut size);
        if size == 0 {
            return None;
        }
        let buffer = ExAllocatePoolWithTag(_POOL_TYPE_PagedPool, size as _, TAG);
        if buffer.is_null() {
            return None;
        }
        let mut found = None;
        if ZwQueryValueKey(key, &mut name, class, buffer, size, &mut size) >= 0 {
            let info = buffer as *const KEY_VALUE_PARTIAL_INFORMATION;
            let data = core::ptr::addr_of!((*info).Data).cast::<u8>();
            let data = core::slice::from_raw_parts(data, (*info).DataLength as usize);
            found = parse(data, core::mem::size_of::<CM_PARTIAL_RESOURCE_DESCRIPTOR>());
        }
        ExFreePoolWithTag(buffer, TAG);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESCRIPTOR: usize = 20;

    /// What the loaders write: a memory range, then the picture.
    fn configuration(start: u64, length: u32, offset: u32, stride: u32) -> Vec<u8> {
        let mut data = vec![0; COUNT_AT];
        data.extend(2u32.to_le_bytes());
        let mut memory = [0; DESCRIPTOR];
        memory[0] = MEMORY;
        memory[4..12].copy_from_slice(&start.to_le_bytes());
        memory[12..16].copy_from_slice(&length.to_le_bytes());
        data.extend(memory);
        let mut specific = [0; DESCRIPTOR];
        specific[0] = DEVICE_SPECIFIC;
        data.extend(specific);
        for field in [
            0, 0, offset, 1024, 768, stride, 32, 0xFF_0000, 0xFF00, 0xFF, 0,
        ] {
            data.extend(u32::to_le_bytes(field));
        }
        data
    }

    #[test]
    fn a_framebuffer_above_4_gb_keeps_its_whole_address() {
        let found = parse(
            &configuration(0x40_1000_0000, 0x40_0000, 0, 1056),
            DESCRIPTOR,
        )
        .unwrap();
        assert_eq!(
            found,
            BootFramebuffer {
                physical: 0x40_1000_0000,
                size: 0x40_0000,
                width: 1024,
                height: 768,
                stride: 1056,
                bits_per_pixel: 32,
                red: 0xFF_0000,
                green: 0xFF00,
                blue: 0xFF,
            }
        );
    }

    #[test]
    fn the_picture_can_start_inside_the_video_memory() {
        let found = parse(
            &configuration(0xE000_0000, 0x40_0000, 0x1000, 1024),
            DESCRIPTOR,
        )
        .unwrap();
        assert_eq!((found.physical, found.size), (0xE000_1000, 0x3F_F000));
        assert_eq!(
            parse(
                &configuration(0xE000_0000, 0x1000, 0x1000, 1024),
                DESCRIPTOR
            ),
            None
        );
    }

    #[test]
    fn without_a_length_the_picture_gives_it() {
        let found = parse(&configuration(0xE000_0000, 0, 0, 1024), DESCRIPTOR).unwrap();
        assert_eq!(found.size, 1024 * 768 * 4);
        assert_eq!(
            parse(&configuration(0xE000_0000, 0, 0, u32::MAX), DESCRIPTOR),
            None
        );
    }

    #[test]
    fn incomplete_data_is_no_framebuffer() {
        let whole = configuration(0xE000_0000, 0x40_0000, 0, 1024);
        // The last word is the reserved mask, which nobody reads.
        for length in 0..whole.len() - 4 {
            assert_eq!(parse(&whole[..length], DESCRIPTOR), None, "{length}");
        }
        assert_eq!(
            parse(&configuration(0, 0x40_0000, 0, 1024), DESCRIPTOR),
            None
        );
    }
}
