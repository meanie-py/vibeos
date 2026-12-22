//! Security descriptors from a 32-bit guest.
//!
//! A self-relative descriptor holds offsets and reads the same on both sides. An absolute one
//! holds pointers: four 32-bit words the kernel would read as four 64-bit ones, from the wrong
//! places. Every code page kernel32 loads goes through one (`CreateNlsSecurityDescriptor`), so
//! 32-bit WideCharToMultiByte(28591) returned 0. The SIDs and ACLs they point at have no
//! pointers of their own and are passed where they lie.

use core::ffi::c_void;

const SE_SELF_RELATIVE: u16 = 0x8000;
/// SECURITY_DESCRIPTOR for 32 bits, and the size of SECURITY_DESCRIPTOR_RELATIVE.
const GUEST_SIZE: usize = 20;

/// The 64-bit SECURITY_DESCRIPTOR.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SecurityDescriptor64 {
    revision: u8,
    sbz1: u8,
    control: u16,
    owner: u64,
    group: u64,
    sacl: u64,
    dacl: u64,
}
const _: () = assert!(core::mem::size_of::<SecurityDescriptor64>() == 40);

/// The 64-bit form of an absolute descriptor; None for a self-relative one, which needs none.
fn widen(guest: &[u8; GUEST_SIZE]) -> Option<SecurityDescriptor64> {
    let word = |at: usize| {
        u64::from(u32::from_le_bytes([guest[at], guest[at + 1], guest[at + 2], guest[at + 3]]))
    };
    let control = u16::from_le_bytes([guest[2], guest[3]]);
    (control & SE_SELF_RELATIVE == 0).then(|| SecurityDescriptor64 {
        revision: guest[0],
        sbz1: guest[1],
        control,
        owner: word(4),
        group: word(8),
        sacl: word(12),
        dacl: word(16),
    })
}

/// The address to give the kernel for the guest's descriptor at `guest`: `out`, once it holds
/// the 64-bit form, or `guest` itself when it is NULL, self-relative or unreadable. The kernel
/// then reports a bad address in its own words.
///
/// # Safety
/// `out` must be writable, and stay where it is while the kernel uses the result.
pub unsafe fn marshal(out: *mut SecurityDescriptor64, guest: u32) -> u64 {
    unsafe extern "system" {
        fn NtReadVirtualMemory(
            process: *mut c_void,
            base: *const c_void,
            buffer: *mut c_void,
            size: usize,
            read: *mut usize,
        ) -> i32;
    }
    if guest == 0 {
        return 0;
    }
    let mut bytes = [0u8; GUEST_SIZE];
    let mut read = 0usize;
    let current_process = -1isize as *mut c_void;
    // SAFETY: the call copies into `bytes` at most its size, and fails on a bad source.
    let status = unsafe {
        NtReadVirtualMemory(
            current_process,
            guest as usize as *const c_void,
            bytes.as_mut_ptr().cast(),
            GUEST_SIZE,
            &mut read,
        )
    };
    match (status >= 0 && read == GUEST_SIZE).then(|| widen(&bytes)).flatten() {
        Some(wide) => {
            // SAFETY: the caller's contract for `out`.
            unsafe { out.write(wide) };
            out as usize as u64
        }
        None => u64::from(guest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absolute_descriptor_gets_64_bit_pointers() {
        let mut guest = [0u8; GUEST_SIZE];
        guest[0] = 1;
        guest[2..4].copy_from_slice(&0x0004u16.to_le_bytes()); // SE_DACL_PRESENT
        guest[4..8].copy_from_slice(&0x7ffe_0010u32.to_le_bytes());
        guest[16..20].copy_from_slice(&0x8000_0014u32.to_le_bytes());
        let wide = widen(&guest).unwrap();
        assert_eq!((wide.revision, wide.control), (1, 4));
        assert_eq!((wide.owner, wide.group, wide.sacl), (0x7ffe_0010, 0, 0));
        // An address above 2 GB is zero-extended, not sign-extended.
        assert_eq!(wide.dacl, 0x8000_0014);
    }

    #[test]
    fn a_self_relative_descriptor_is_left_alone() {
        let mut guest = [0u8; GUEST_SIZE];
        guest[0] = 1;
        guest[2..4].copy_from_slice(&0x8004u16.to_le_bytes());
        assert_eq!(widen(&guest), None);
    }
}
