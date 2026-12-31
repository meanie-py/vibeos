//! A 32-bit program starting a 64-bit one. kernel32 builds a child's process parameters itself,
//! in its own width, and writes their address into the child's PEB. A 64-bit child has no 32-bit
//! PEB, so it gets a stand-in for that: a zeroed page below 2 GB. When the guest creates the first
//! thread, `Wow64pPublishPeb64Params` widens the parameters into the real PEB.

use core::ptr::null_mut;

use super::environment32;
use super::fs_paths::Text;
use super::wow64::WOW64_MAX_ENVIRONMENT_BYTES;
use super::wow64_manual::WOW64_ZEROBITS_BELOW_2G;
use crate::prelude::*;

extern "C" {
    /// Where a native child's first thread starts: ntdll is at the same address in every 64-bit
    /// process. This is ntdll's own address, from the import table; naming the function itself
    /// would give the address of a jump stub in this DLL, and the child doesn't have this DLL there.
    #[link_name = "\u{1}__imp_RtlUserThreadStart"]
    pub(super) static THREAD_START: PVOID;
}

/// Larger than the PEB32 of any version the guest's kernel32 writes to.
const STAND_IN_SIZE: usize = 0x1000;

const PEB64_IMAGE_BASE: u64 = 0x10;
const PEB64_PARAMETERS: u64 = 0x20;
/// RTL_USER_PROCESS_PARAMETERS64.Environment.
const PARAMETERS64_ENVIRONMENT: u64 = 0x80;
const PAGE: usize = 0x1000;
const DOS_E_LFANEW: u64 = 0x3C;
/// OptionalHeader.AddressOfEntryPoint, from the PE signature.
const NT_ENTRY_POINT: u64 = 0x28;

const STATUS_NO_MEMORY: NTSTATUS = 0xC000_0017_u32 as NTSTATUS;
const STATUS_PARTIAL_COPY: NTSTATUS = 0x8000_000D_u32 as NTSTATUS;

fn done(status: NTSTATUS, moved: SIZE_T, wanted: usize) -> Result<(), NTSTATUS> {
    match status {
        s if s < 0 => Err(s),
        _ if moved as usize != wanted => Err(STATUS_PARTIAL_COPY),
        _ => Ok(()),
    }
}

/// Zeroed memory in the child.
fn allocate(process: HANDLE, zero_bits: ULONG_PTR, bytes: usize) -> Result<PVOID, NTSTATUS> {
    let mut base: PVOID = null_mut();
    let mut size = bytes as SIZE_T;
    // SAFETY: both cells are ours; the memory belongs to the child.
    let status = unsafe {
        NtAllocateVirtualMemory(
            process,
            &mut base,
            zero_bits,
            &mut size,
            (MEM_COMMIT | MEM_RESERVE) as ULONG,
            PAGE_READWRITE as ULONG,
        )
    };
    if status < 0 {
        Err(status)
    } else {
        Ok(base)
    }
}

fn read(process: HANDLE, address: u64, to: &mut [u16]) -> Result<(), NTSTATUS> {
    let mut moved: SIZE_T = 0;
    let size = size_of_val(to);
    // SAFETY: the kernel checks the child's address; `to` has room for the bytes.
    let status = unsafe {
        NtReadVirtualMemory(
            process,
            address as usize as PVOID,
            to.as_mut_ptr() as PVOID,
            size as SIZE_T,
            &mut moved,
        )
    };
    done(status, moved, size)
}

fn write(process: HANDLE, address: u64, from: &[u16]) -> Result<(), NTSTATUS> {
    let mut moved: SIZE_T = 0;
    let size = size_of_val(from);
    // SAFETY: the kernel checks the child's address, and only reads `from`.
    let status = unsafe {
        NtWriteVirtualMemory(
            process,
            address as usize as PVOID,
            from.as_ptr() as PVOID,
            size as SIZE_T,
            &mut moved,
        )
    };
    done(status, moved, size)
}

fn read_u32(process: HANDLE, address: u64) -> Result<u32, NTSTATUS> {
    let mut w = [0u16; 2];
    read(process, address, &mut w)?;
    Ok(u32::from(w[0]) | u32::from(w[1]) << 16)
}

fn read_u64(process: HANDLE, address: u64) -> Result<u64, NTSTATUS> {
    let (low, high) = (read_u32(process, address)?, read_u32(process, address + 4)?);
    Ok(u64::from(low) | u64::from(high) << 32)
}

/// Null if the child has no room, and then the guest's write to it fails.
pub(super) fn stand_in_peb(process: HANDLE) -> PVOID {
    allocate(process, WOW64_ZEROBITS_BELOW_2G, STAND_IN_SIZE).unwrap_or(null_mut())
}

/// The entry point of a 64-bit process.
pub(super) fn entry_point(process: HANDLE, peb: u64) -> Result<PVOID, NTSTATUS> {
    let image = read_u64(process, peb + PEB64_IMAGE_BASE)?;
    let headers = read_u32(process, image + DOS_E_LFANEW)?;
    let entry = read_u32(process, image + u64::from(headers) + NT_ENTRY_POINT)?;
    Ok((image + u64::from(entry)) as usize as PVOID)
}

/// The child's environment, as its 32-bit parent wrote it, gets the values of a 64-bit process.
/// A block without an end in the first `WOW64_MAX_ENVIRONMENT_BYTES` stays as it is.
pub(super) fn restore_environment(process: HANDLE, peb: u64) -> Result<(), NTSTATUS> {
    const MOST: usize = WOW64_MAX_ENVIRONMENT_BYTES / 2;
    let parameters = read_u64(process, peb + PEB64_PARAMETERS)?;
    let at = read_u64(process, parameters + PARAMETERS64_ENVIRONMENT)?;
    if at == 0 {
        return Ok(());
    }
    let mut both = Text::new(MOST + environment32::room(MOST)).ok_or(STATUS_NO_MEMORY)?;
    let (old, new) = both.chars_mut().split_at_mut(MOST);
    // Page by page: what follows the block may not be there.
    let mut have = 0;
    let len = loop {
        let next = at + have as u64 * 2;
        let part = ((PAGE - next as usize % PAGE) / 2).clamp(1, MOST - have);
        read(process, next, &mut old[have..have + part])?;
        let from = have.saturating_sub(1);
        have += part;
        if let Some(end) = old[from..have].windows(2).position(|w| w == [0, 0]) {
            break from + end + 2;
        }
        if have == MOST {
            return Ok(());
        }
    };
    let used = environment32::convert_back(&old[..len], new);
    let base = allocate(process, 0, used * 2)? as usize as u64;
    write(process, base, &new[..used])?;
    let words = [0, 16, 32, 48].map(|shift| (base >> shift) as u16);
    write(process, parameters + PARAMETERS64_ENVIRONMENT, &words)
}
