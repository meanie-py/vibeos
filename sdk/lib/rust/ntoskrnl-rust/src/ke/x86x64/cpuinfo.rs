//! CPU identification shared by i386 and amd64 (ntoskrnl/ke/x86x64/cpuinfo.c).

/// The vendor whose core this CPU is, as that vendor's own CPUID string (upstream
/// bc0a1de8b26). Any other string comes back unchanged.
pub fn core_vendor(vendor: [u8; 13]) -> [u8; 13] {
    match &vendor {
        // Intel Xeon E3-1231 v3
        b"GenuineIotel\0" => *b"GenuineIntel\0",
        // Hygon builds AMD's Zen
        b"HygonGenuine\0" => *b"AuthenticAMD\0",
        // Zhaoxin builds VIA's (Centaur's) cores
        b"  Shanghai  \0" => *b"CentaurHauls\0",
        _ => vendor,
    }
}

/// KPRCB's `CpuType` (family) and `CpuStep` (model << 8 | stepping) from CPUID leaf 1's EAX
/// (upstream d3109a8ec95, KiGetCpuSignature). The extended model counts for family 6 of every
/// vendor, not just Intel: AMD documents it as zero there, VIA and Zhaoxin use it.
pub fn type_and_step(signature: u32) -> (u8, u16) {
    let field = |shift: u32, mask: u32| (signature >> shift) & mask;
    let (stepping, mut model, mut family) = (field(0, 0xF), field(4, 0xF), field(8, 0xF));
    if family == 6 || family == 15 {
        model |= field(16, 0xF) << 4;
    }
    if family == 15 {
        // CpuType is a byte: upstream's cast wraps, this stops at 255.
        family += field(20, 0xFF).min(0xF0);
    }
    (family as u8, (model << 8 | stepping) as u16)
}

#[cfg(test)]
mod tests {
    use super::{core_vendor, type_and_step};

    #[test]
    fn signatures_decode_to_family_model_and_stepping() {
        // Pentium (no extended fields), Skylake 6/94/3, Zen 2 23/113/0, VIA Nano 6/15/8.
        assert_eq!(type_and_step(0x0000_0525), (5, 0x0205));
        assert_eq!(type_and_step(0x0005_06E3), (6, 0x5E03));
        assert_eq!(type_and_step(0x0087_0F10), (23, 0x7100));
        assert_eq!(type_and_step(0x0000_06F8), (6, 0x0F08));
        // An extended model outside families 6 and 15 is not one.
        assert_eq!(type_and_step(0x0005_0525), (5, 0x0205));
        assert_eq!(type_and_step(0x0FF0_0F00).0, 255);
    }

    #[test]
    fn rebranded_cores_take_their_designers_string() {
        assert_eq!(&core_vendor(*b"GenuineIotel\0"), b"GenuineIntel\0");
        assert_eq!(&core_vendor(*b"HygonGenuine\0"), b"AuthenticAMD\0");
        assert_eq!(&core_vendor(*b"  Shanghai  \0"), b"CentaurHauls\0");
    }

    #[test]
    fn other_strings_are_unchanged() {
        for v in [b"GenuineIntel\0", b"AuthenticAMD\0", b"CyrixInstead\0", b"TCGTCGTCGTCG\0"] {
            assert_eq!(&core_vendor(*v), v);
        }
    }
}
