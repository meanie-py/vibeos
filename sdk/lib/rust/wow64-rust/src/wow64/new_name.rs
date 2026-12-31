//! FILE_RENAME_INFORMATION and FILE_LINK_INFORMATION, which are alike: a 32-bit program's
//! structure in the kernel's width.

use core::mem::offset_of;
use core::ptr::copy_nonoverlapping;

use super::wow64_manual::{Wow64pIoctlAlloc, Wow64pIoctlFree, WOW64_UNICODE_STRING64_M};
use crate::prelude::*;
use ntdll_sys::seh::page_fault_try;

#[repr(C)]
struct Info32 {
    replace: u32,
    root: u32,
    name_length: u32,
}

#[repr(C)]
struct Info64 {
    replace: u32,
    root: u64,
    name_length: u32,
}

/// The name follows its length at once, before the 64-bit structure's own end.
const NAME64: usize = offset_of!(Info64, name_length) + size_of::<u32>();

const STATUS_ACCESS_VIOLATION: NTSTATUS = 0xC000_0005_u32 as NTSTATUS;
pub(super) const STATUS_INFO_LENGTH_MISMATCH: NTSTATUS = 0xC000_0004_u32 as NTSTATUS;
const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000D_u32 as NTSTATUS;
const STATUS_NO_MEMORY: NTSTATUS = 0xC000_0017_u32 as NTSTATUS;

/// A widened structure, on the process heap.
pub(super) struct NewName {
    info: PVOID,
    length: ULONG,
}

impl NewName {
    /// Its address and length, for NtSetInformationFile.
    pub(super) fn buffer(&self) -> (PVOID, ULONG) {
        (self.info, self.length)
    }
}

impl Drop for NewName {
    fn drop(&mut self) {
        // SAFETY: from Wow64pIoctlAlloc, and freed only here.
        unsafe { Wow64pIoctlFree(self.info) }
    }
}

/// Widens the guest's structure. `redirect` may point the folder's handle and the name elsewhere;
/// what it returns is kept until the name is copied.
///
/// # Safety
/// Called for a system call of the guest's, with its buffer's address and length. The buffer need
/// not be readable.
pub(super) unsafe fn widen<Kept>(
    guest: ULONG,
    length: ULONG,
    redirect: impl FnOnce(&mut u64, &mut WOW64_UNICODE_STRING64_M) -> Kept,
) -> Result<NewName, NTSTATUS> {
    let room = (length as usize)
        .checked_sub(size_of::<Info32>())
        .ok_or(STATUS_INFO_LENGTH_MISMATCH)?;
    // Windows calls a null pointer a wrong length, and any other bad address by its name.
    if guest == 0 {
        return Err(STATUS_INFO_LENGTH_MISMATCH);
    }
    let old = page_fault_try(|| (guest as usize as *const Info32).read_unaligned())
        .ok_or(STATUS_ACCESS_VIOLATION)?;
    let bytes = u16::try_from(old.name_length).map_err(|_| STATUS_INVALID_PARAMETER)?;
    if usize::from(bytes) > room {
        return Err(STATUS_INVALID_PARAMETER);
    }
    let mut name = WOW64_UNICODE_STRING64_M {
        Length: bytes,
        MaximumLength: bytes,
        __pad: 0,
        Buffer: u64::from(guest) + size_of::<Info32>() as u64,
    };
    let mut root = old.root as i32 as i64 as u64; // a handle: sign-extended
    let _kept = redirect(&mut root, &mut name);

    let length = (NAME64 + usize::from(name.Length)).max(size_of::<Info64>());
    let info = Wow64pIoctlAlloc(length as SIZE_T);
    if info.is_null() {
        return Err(STATUS_NO_MEMORY);
    }
    let new_name = NewName {
        info,
        length: length as ULONG,
    };
    // The heap gives zeroes, aligned for any structure.
    let new = info as *mut Info64;
    (*new).replace = old.replace;
    (*new).root = root;
    (*new).name_length = u32::from(name.Length);
    page_fault_try(|| {
        copy_nonoverlapping(
            name.Buffer as usize as *const u8,
            info.byte_add(NAME64).cast(),
            usize::from(name.Length),
        )
    })
    .ok_or(STATUS_ACCESS_VIOLATION)?;
    Ok(new_name)
}
