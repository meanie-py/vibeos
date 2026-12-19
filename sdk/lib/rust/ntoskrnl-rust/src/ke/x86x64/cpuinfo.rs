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

#[cfg(test)]
mod tests {
    use super::core_vendor;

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
