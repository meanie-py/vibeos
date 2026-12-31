//! A 32-bit program starting a 64-bit one. kernel32 builds a child's process parameters itself,
//! in its own width, and writes their address into the child's PEB. A 64-bit child has no 32-bit
//! PEB, so it gets a stand-in for that: a zeroed page below 2 GB. When the guest creates the first
//! thread, `Wow64pPublishPeb64Params` widens the parameters into the real PEB.

use core::mem::{size_of, zeroed};
use core::ptr::{addr_of_mut, null_mut};

use super::environment32;
use super::wow64::WOW64_MAX_ENVIRONMENT_BYTES;
use super::wow64_manual::{
    HeapBlock, Wow64pIoctlAlloc, WOW64_PROCESS_BASIC_INFORMATION64, WOW64_ZEROBITS_BELOW_2G,
};
use crate::prelude::*;

extern "C" {
    /// ntdll's own address of it, from the import table. Naming the function itself would give the
    /// address of a jump stub in this DLL, and the child doesn't have this DLL there.
    #[link_name = "\u{1}__imp_RtlUserThreadStart"]
    static IMPORT_RTL_USER_THREAD_START: PVOID;
}

/// Where a native child's first thread starts: ntdll is at the same address in every 64-bit process.
pub(super) fn thread_start() -> PVOID {
    // SAFETY: the loader filled the import table in before any code of this DLL ran.
    unsafe { core::ptr::addr_of!(IMPORT_RTL_USER_THREAD_START).read_volatile() }
}

/// Larger than the PEB32 of any version the guest's kernel32 writes to.
const STAND_IN_SIZE: usize = 0x1000;

const PEB64_IMAGE_BASE: u64 = 0x10;
const PEB64_LDR: u64 = 0x18;
const PEB64_PARAMETERS: u64 = 0x20;
/// RTL_USER_PROCESS_PARAMETERS64.Environment.
const PARAMETERS64_ENVIRONMENT: u64 = 0x80;
const PAGE: usize = 0x1000;
const DOS_E_LFANEW: u64 = 0x3C;
/// OptionalHeader.AddressOfEntryPoint, from the PE signature.
const NT_ENTRY_POINT: u64 = 0x28;

const STATUS_NOT_IMPLEMENTED: NTSTATUS = 0xC000_0002_u32 as NTSTATUS;
const STATUS_NO_MEMORY: NTSTATUS = 0xC000_0017_u32 as NTSTATUS;
const STATUS_PARTIAL_COPY: NTSTATUS = 0x8000_000D_u32 as NTSTATUS;

/// Null if the child has no room, and then the guest's write to it fails.
pub(super) fn stand_in_peb(process: HANDLE) -> PVOID {
    let mut base: PVOID = null_mut();
    let mut size: SIZE_T = STAND_IN_SIZE as SIZE_T;
    // SAFETY: both cells are ours; the memory belongs to the child.
    let status = unsafe {
        NtAllocateVirtualMemory(
            process,
            &mut base,
            WOW64_ZEROBITS_BELOW_2G,
            &mut size,
            (MEM_COMMIT | MEM_RESERVE) as ULONG,
            PAGE_READWRITE as ULONG,
        )
    };
    if status < 0 {
        null_mut()
    } else {
        base
    }
}

/// Reads a plain number from the child.
fn read<T: Copy + Default>(process: HANDLE, address: u64) -> Result<T, NTSTATUS> {
    let mut value = T::default();
    let mut done: SIZE_T = 0;
    // SAFETY: the kernel checks the child's address; `value` has room for the bytes.
    let status = unsafe {
        NtReadVirtualMemory(
            process,
            address as usize as PVOID,
            addr_of_mut!(value) as PVOID,
            size_of::<T>() as SIZE_T,
            &mut done,
        )
    };
    match status {
        s if s < 0 => Err(s),
        _ if done as usize != size_of::<T>() => Err(STATUS_PARTIAL_COPY),
        _ => Ok(value),
    }
}

/// The entry point of a 64-bit process that has not run yet. One that runs is refused:
/// CreateRemoteThread from 32 to 64 bits would start 32-bit code there.
pub(super) fn not_started(process: HANDLE) -> Result<PVOID, NTSTATUS> {
    // SAFETY: plain numbers, for which zero is a value.
    let mut info: WOW64_PROCESS_BASIC_INFORMATION64 = unsafe { zeroed() };
    // SAFETY: the class fills exactly this structure.
    let status = unsafe {
        NtQueryInformationProcess(
            process,
            ProcessBasicInformation as ULONG,
            addr_of_mut!(info) as PVOID,
            size_of::<WOW64_PROCESS_BASIC_INFORMATION64>() as ULONG,
            null_mut(),
        )
    };
    if status < 0 {
        return Err(status);
    }
    let peb = info.PebBaseAddress as u64;
    if read::<u64>(process, peb + PEB64_LDR)? != 0 {
        return Err(STATUS_NOT_IMPLEMENTED);
    }
    let image: u64 = read(process, peb + PEB64_IMAGE_BASE)?;
    let headers: u32 = read(process, image + DOS_E_LFANEW)?;
    let entry: u32 = read(process, image + u64::from(headers) + NT_ENTRY_POINT)?;
    Ok((image + u64::from(entry)) as usize as PVOID)
}

fn read_block(process: HANDLE, address: u64, to: &mut [u16]) -> Result<(), NTSTATUS> {
    let mut done: SIZE_T = 0;
    // SAFETY: the kernel checks the child's address; `to` has room for the bytes.
    let status = unsafe {
        NtReadVirtualMemory(
            process,
            address as usize as PVOID,
            to.as_mut_ptr() as PVOID,
            size_of_val(to) as SIZE_T,
            &mut done,
        )
    };
    match status {
        s if s < 0 => Err(s),
        _ if done as usize != size_of_val(to) => Err(STATUS_PARTIAL_COPY),
        _ => Ok(()),
    }
}

/// The child's environment, as its 32-bit parent wrote it, gets the values of a 64-bit process.
/// A block without an end in the first `WOW64_MAX_ENVIRONMENT_BYTES` stays as it is.
pub(super) fn restore_environment(process: HANDLE, peb: u64) -> Result<(), NTSTATUS> {
    const MOST: usize = WOW64_MAX_ENVIRONMENT_BYTES / 2;
    let parameters: u64 = read(process, peb + PEB64_PARAMETERS)?;
    let at: u64 = read(process, parameters + PARAMETERS64_ENVIRONMENT)?;
    if at == 0 {
        return Ok(());
    }
    let whole = MOST + environment32::room(MOST);
    // SAFETY: a fresh, zeroed block of that many WCHARs, or null.
    let heap = HeapBlock(unsafe { Wow64pIoctlAlloc((whole * 2) as SIZE_T) });
    if heap.0.is_null() {
        return Err(STATUS_NO_MEMORY);
    }
    // SAFETY: the block is ours until `heap` is dropped, and aligned for WCHARs.
    let both = unsafe { core::slice::from_raw_parts_mut(heap.0 as *mut u16, whole) };
    let (old, new) = both.split_at_mut(MOST);
    // Page by page: what follows the block may not be there.
    let mut have = 0;
    let len = loop {
        let next = at + have as u64 * 2;
        let part = ((PAGE - next as usize % PAGE) / 2).clamp(1, MOST - have);
        read_block(process, next, &mut old[have..have + part])?;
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
    let mut base: PVOID = null_mut();
    let mut size = (used * 2) as SIZE_T;
    let mut done: SIZE_T = 0;
    let mut address: u64;
    // SAFETY: the cells and `new` are ours; the kernel checks the child's addresses.
    let status = unsafe {
        let status = NtAllocateVirtualMemory(
            process,
            &mut base,
            0,
            &mut size,
            (MEM_COMMIT | MEM_RESERVE) as ULONG,
            PAGE_READWRITE as ULONG,
        );
        if status < 0 {
            return Err(status);
        }
        let status = NtWriteVirtualMemory(
            process,
            base,
            new.as_mut_ptr() as PVOID,
            (used * 2) as SIZE_T,
            &mut done,
        );
        if status < 0 {
            return Err(status);
        }
        address = base as usize as u64;
        NtWriteVirtualMemory(
            process,
            (parameters + PARAMETERS64_ENVIRONMENT) as usize as PVOID,
            addr_of_mut!(address) as PVOID,
            size_of::<u64>() as SIZE_T,
            &mut done,
        )
    };
    if status < 0 {
        return Err(status);
    }
    Ok(())
}
