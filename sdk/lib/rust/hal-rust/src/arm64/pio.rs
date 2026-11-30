//! PCI I/O space on arm64: the host bridge's memory-mapped PIO window.
//!
//! arm64 has no I/O instructions. A PCIe root complex instead decodes a window of
//! physical memory as its I/O space: on QEMU virt that is 64 KiB at 0x3EFF_0000, and
//! I/O port p is the byte at 0x3EFF_0000 + p. The firmware says so in the host
//! bridge's _CRS (PNP0A08/PNP0A03) as a Word/DWord/QWord Address Space descriptor of
//! ResourceType 1 (I/O) whose _TRA is the window's CPU base.
//!
//! The HAL reads that window here, and then:
//! - `HalTranslateBusAddress` turns a PCI port (a bus address inside the window's
//!   range) into the window's CPU physical address for it, still in I/O space. The
//!   translated port resource a driver gets is that address.
//! - `READ_PORT_*`/`WRITE_PORT_*` take an address inside a window to the window's
//!   mapping. Every other address keeps the plain dereference: a driver that mapped
//!   its own registers passes a VA.
//!
//! Before this, a port BAR reached its driver untranslated (`0xc000`), and
//! READ_PORT_USHORT dereferenced that raw number: the AC97 never saw its codec.
//! Windows on ARM translates port resources in the same place. A board with no I/O
//! window (the Pi's PCIe has none) translates nothing, as before.
//!
//! The parser is pure, so tools/test_arm64_firmware_tables.py runs its tests on the
//! host. It carries its own few AML helpers for that reason (acpi.rs is target-only).

#[cfg(target_arch = "aarch64")]
use core::sync::atomic::{AtomicU8, Ordering};
#[cfg(target_arch = "aarch64")]
use ntkrnl_sys::ddk;

/// One I/O window: bus ports `bus..bus + len` are CPU physical `cpu..cpu + len`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IoWindow {
    pub bus: u64,
    pub cpu: u64,
    pub len: u64,
}

pub const MAX_IO_WINDOWS: usize = 4;

/// The I/O ranges a resource template (a Buffer's bytes) produces with a
/// translation: Address Space descriptors of ResourceType 1 with _TRA != 0 and a
/// length. A plain I/O or Fixed I/O descriptor has no translation and is skipped:
/// that is x86's port space, not a window.
pub fn io_windows(t: &[u8], out: &mut [Option<IoWindow>; MAX_IO_WINDOWS]) -> usize {
    let mut n = out.iter().filter(|w| w.is_some()).count();
    let mut p = 0;
    while p < t.len() && n < MAX_IO_WINDOWS {
        let tag = t[p];
        if tag & 0x80 == 0 {
            if tag == 0x79 {
                break; // EndTag
            }
            p += 1 + (tag & 7) as usize;
            continue;
        }
        let Some(len) = t.get(p + 1..p + 3).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize) else { break };
        let Some(body) = t.get(p + 3..p + 3 + len) else { break };
        // Body: ResourceType, GeneralFlags, TypeSpecificFlags, then Granularity, Min,
        // Max, Translation, Length, each one field wide (ACPI 6.4 6.4.3.5.1-3).
        let width = match tag {
            0x88 => 2, // Word
            0x87 => 4, // DWord
            0x8A => 8, // QWord
            _ => 0,
        };
        if width != 0 && body.len() >= 3 + 5 * width && body[0] == 1 {
            let field = |i: usize| -> u64 {
                body[3 + i * width..3 + (i + 1) * width].iter().rev().fold(0u64, |a, &x| (a << 8) | x as u64)
            };
            let (min, tra, length) = (field(1), field(3), field(4));
            if tra != 0 && length != 0 {
                let w = IoWindow { bus: min, cpu: min.wrapping_add(tra), len: length };
                if !out.iter().flatten().any(|o| *o == w) {
                    out[n] = Some(w);
                    n += 1;
                }
            }
        }
        p += 3 + len;
    }
    n
}

/// A PCI Express root complex (PNP0A08) or PCI root bridge (PNP0A03), as a string
/// _HID (QEMU's gpex writes `Name (_HID, "PNP0A08")`) or an EISAID.
const PCI_HOST_HIDS: [&[u8]; 4] = [
    b"_HID\x0DPNP0A08\x00",
    b"_HID\x0DPNP0A03\x00",
    b"_HID\x0C\x41\xD0\x0A\x08",
    b"_HID\x0C\x41\xD0\x0A\x03",
];

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}

/// An AML PkgLength at `p`: (value, bytes it occupied).
fn pkg_length(b: &[u8], p: usize) -> Option<(usize, usize)> {
    let lead = *b.get(p)? as usize;
    let extra = lead >> 6;
    if extra == 0 {
        return Some((lead & 0x3F, 1));
    }
    let mut v = lead & 0x0F;
    for i in 0..extra {
        v |= (*b.get(p + 1 + i)? as usize) << (4 + 8 * i);
    }
    Some((v, 1 + extra))
}

/// An AML integer term at `p`: (value, bytes it occupied).
fn integer(b: &[u8], p: usize) -> Option<(u64, usize)> {
    let le = |n: usize| -> Option<u64> {
        let s = b.get(p + 1..p + 1 + n)?;
        Some(s.iter().rev().fold(0u64, |a, &x| (a << 8) | x as u64))
    };
    match *b.get(p)? {
        0x00 => Some((0, 1)),
        0x01 => Some((1, 1)),
        0x0A => Some((le(1)?, 2)),
        0x0B => Some((le(2)?, 3)),
        0x0C => Some((le(4)?, 5)),
        0x0E => Some((le(8)?, 9)),
        _ => None,
    }
}

/// The end of the Device() enclosing the _HID at `hid`: the nearest DeviceOp
/// (5B 82) before it whose PkgLength covers it.
fn device_end(aml: &[u8], hid: usize) -> Option<usize> {
    (hid.saturating_sub(64)..hid).rev().find_map(|i| {
        if aml[i] != 0x5B || aml.get(i + 1) != Some(&0x82) {
            return None;
        }
        let (len, _) = pkg_length(aml, i + 2)?;
        (i + 2 + len > hid).then_some((i + 2 + len).min(aml.len()))
    })
}

/// Every I/O window the PCI host bridges in one definition block (DSDT/SSDT body)
/// declare: a _CRS, whether a Name or a Method building a Buffer, is the first
/// Buffer after the name. Constant templates only: nothing is evaluated.
pub fn host_bridge_windows(aml: &[u8], out: &mut [Option<IoWindow>; MAX_IO_WINDOWS]) -> usize {
    let mut n = out.iter().filter(|w| w.is_some()).count();
    for hid in PCI_HOST_HIDS {
        let mut at = 0;
        while let Some(o) = find(&aml[at..], hid) {
            let h = at + o;
            at = h + 1;
            let Some(end) = device_end(aml, h) else { continue };
            let body = &aml[h..end];
            // Every _CRS in the bridge's body: a child device (QEMU's RES0, the ECAM
            // reservation) may declare its own first, and has no translated I/O.
            let mut c = 0;
            while let Some(o) = find(&body[c..], b"_CRS") {
                let crs = c + o;
                c = crs + 4;
                let Some(b) = body[crs..].iter().position(|&x| x == 0x11).map(|o| crs + o) else { break };
                let Some((plen, pn)) = pkg_length(body, b + 1) else { continue };
                let Some((size, sn)) = integer(body, b + 1 + pn) else { continue };
                let start = b + 1 + pn + sn;
                let stop = (b + 1 + plen).min(start + size as usize).min(body.len());
                if start < stop {
                    n = io_windows(&body[start..stop], out);
                }
            }
        }
    }
    n
}

#[cfg(target_arch = "aarch64")]
mod live {
    use super::*;
    // Inside `live`: the standalone firmware-table test (tools/test_arm64_firmware_tables.py)
    // compiles this file without ntkrnl-sys and never sees this module.
    use ntkrnl_sys::driver_ddk::DbgPrint;


    const UNPROBED: u8 = 0;
    const PROBING: u8 = 1;
    const READY: u8 = 2;
    static STATE: AtomicU8 = AtomicU8::new(UNPROBED);
    static mut WINDOWS: [Option<IoWindow>; MAX_IO_WINDOWS] = [None; MAX_IO_WINDOWS];
    /// Each window's mapping, written before STATE goes READY.
    static mut VAS: [usize; MAX_IO_WINDOWS] = [0; MAX_IO_WINDOWS];

    unsafe fn discover() {
        let windows = &mut *(&raw mut WINDOWS);
        crate::arm64::acpi::for_each_definition_block(|aml| {
            host_bridge_windows(aml, windows);
            false
        });
        for (i, w) in windows.iter_mut().enumerate() {
            let Some(win) = *w else { continue };
            let mut phys: ddk::PHYSICAL_ADDRESS = core::mem::zeroed();
            phys.QuadPart = win.cpu as i64;
            let va = ddk::MmMapIoSpace(phys, win.len as ddk::SIZE_T, ddk::_MEMORY_CACHING_TYPE_MmNonCached) as usize;
            if va == 0 {
                DbgPrint((b"[HAL] PCI: I/O window at %p could not be mapped\n\0".as_ptr()).cast(), win.cpu as ddk::PVOID);
                *w = None;
                continue;
            }
            (*(&raw mut VAS))[i] = va;
            DbgPrint(
                (b"[HAL] PCI: I/O ports %x-%x are physical %p\n\0".as_ptr()).cast(),
                win.bus as u32,
                (win.bus + win.len - 1) as u32,
                win.cpu as ddk::PVOID,
            );
        }
    }

    /// The windows, found and mapped on first use. The first caller is PnP's
    /// resource translation, at PASSIVE_LEVEL, before any driver touches a port.
    unsafe fn windows() -> &'static [Option<IoWindow>; MAX_IO_WINDOWS] {
        if STATE.compare_exchange(UNPROBED, PROBING, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            discover();
            STATE.store(READY, Ordering::Release);
        }
        while STATE.load(Ordering::Acquire) != READY {
            core::hint::spin_loop();
        }
        &*(&raw const WINDOWS)
    }

    /// The CPU physical address of PCI I/O port `port`, when a host bridge's window
    /// decodes it.
    pub(crate) unsafe fn translate(port: u64) -> Option<u64> {
        windows().iter().flatten().find(|w| port >= w.bus && port - w.bus < w.len).map(|w| w.cpu + (port - w.bus))
    }

    /// Where a READ_PORT_*/WRITE_PORT_* address really is: inside a window, that
    /// window's mapping; anything else is already a VA. Never discovers: before
    /// discovery no port has been translated into a window.
    #[inline]
    pub(crate) fn resolve(addr: usize) -> usize {
        if STATE.load(Ordering::Acquire) != READY {
            return addr;
        }
        let a = addr as u64;
        // SAFETY: WINDOWS and VAS are written only before STATE goes READY.
        unsafe {
            let windows = &*(&raw const WINDOWS);
            let vas = &*(&raw const VAS);
            for i in 0..MAX_IO_WINDOWS {
                if let Some(w) = windows[i] {
                    if a >= w.cpu && a - w.cpu < w.len {
                        return vas[i] + (a - w.cpu) as usize;
                    }
                }
            }
        }
        addr
    }
}
#[cfg(target_arch = "aarch64")]
pub(crate) use live::{resolve, translate};

#[cfg(test)]
mod tests {
    use super::*;

    /// QEMU virt's PCI0 I/O range, as hw/pci-host/gpex-acpi.c builds it:
    /// DWordIO(ResourceProducer, MinFixed, MaxFixed, PosDecode, EntireRange,
    ///         0x0000, 0x0000, 0xFFFF, 0x3EFF0000, 0x10000).
    fn qemu_dword_io() -> Vec<u8> {
        let mut d = vec![0x87, 0x17, 0x00, 0x01, 0x0C, 0x03];
        for v in [0u32, 0, 0xFFFF, 0x3EFF_0000, 0x1_0000] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d
    }

    fn template(parts: &[Vec<u8>]) -> Vec<u8> {
        let mut t: Vec<u8> = parts.concat();
        t.extend_from_slice(&[0x79, 0x00]);
        t
    }

    #[test]
    fn reads_qemus_dword_io_window() {
        let mut out = [None; MAX_IO_WINDOWS];
        // A WordBusNumber and a DWordMemory before it, as QEMU orders them.
        let mut bus = vec![0x88, 0x0D, 0x00, 0x02, 0x0C, 0x00];
        for v in [0u16, 0, 0xFF, 0, 0x100] {
            bus.extend_from_slice(&v.to_le_bytes());
        }
        let mut mem = vec![0x87, 0x17, 0x00, 0x00, 0x0C, 0x03];
        for v in [0u32, 0x1000_0000, 0x3EFE_FFFF, 0, 0x2EFF_0000] {
            mem.extend_from_slice(&v.to_le_bytes());
        }
        assert_eq!(io_windows(&template(&[bus, mem, qemu_dword_io()]), &mut out), 1);
        assert_eq!(out[0], Some(IoWindow { bus: 0, cpu: 0x3EFF_0000, len: 0x1_0000 }));
    }

    #[test]
    fn reads_qword_io_and_skips_untranslated_io() {
        let mut out = [None; MAX_IO_WINDOWS];
        // x86-style IO(Decode16, 0xCF8, 0xCF8, 1, 8): no translation, not a window.
        let io = vec![0x47, 0x01, 0xF8, 0x0C, 0xF8, 0x0C, 0x01, 0x08];
        // A WordIO with _TRA 0 is the same: ports are ports.
        let mut word = vec![0x88, 0x0D, 0x00, 0x01, 0x0C, 0x03];
        for v in [0u16, 0, 0x0CF7, 0, 0x0CF8] {
            word.extend_from_slice(&v.to_le_bytes());
        }
        let mut q = vec![0x8A, 0x2B, 0x00, 0x01, 0x0C, 0x03];
        for v in [0u64, 0x1000, 0xFFFF, 0x7_FFFF_0000, 0xF000] {
            q.extend_from_slice(&v.to_le_bytes());
        }
        assert_eq!(io_windows(&template(&[io, word, q]), &mut out), 1);
        assert_eq!(out[0], Some(IoWindow { bus: 0x1000, cpu: 0x7_FFFF_1000, len: 0xF000 }));
    }

    #[test]
    fn finds_the_window_under_a_pci_host_bridge_only() {
        let t = template(&[qemu_dword_io()]);
        // Device (PCI0) { Name (_HID, EISAID ("PNP0A08")) Name (_CRS, Buffer (n) {t}) }
        let mut body = b"PCI0\x08_HID\x0DPNP0A08\x00\x08_CRS\x11".to_vec();
        body.push((2 + t.len()) as u8); // PkgLength (one byte: < 64)
        body.extend_from_slice(&[0x0A, t.len() as u8]);
        body.extend_from_slice(&t);
        let mut aml = vec![0x5B, 0x82, (body.len() + 1) as u8];
        aml.extend_from_slice(&body);

        let mut out = [None; MAX_IO_WINDOWS];
        assert_eq!(host_bridge_windows(&aml, &mut out), 1);
        assert_eq!(out[0], Some(IoWindow { bus: 0, cpu: 0x3EFF_0000, len: 0x1_0000 }));

        // The same _CRS under a device that is not a host bridge is not a window.
        let mut other = aml.clone();
        let hid = find(&other, b"PNP0A08").unwrap();
        other[hid + 6] = b'1'; // "PNP0A01"
        let mut out = [None; MAX_IO_WINDOWS];
        assert_eq!(host_bridge_windows(&other, &mut out), 0);
    }
}
