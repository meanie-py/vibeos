use ntkrnl_sys::token::{with_token, AtMostDispatch};
use ntkrnl_sys::globals::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::rtl::*;
use ntkrnl_sys::ddk::{FILE_OBJECT_EXTENSION, KeInitializeSpinLock, ExAllocatePoolWithTag};
use core::ffi::c_void;
// resolve_imports.py: explicit kernel/private-type imports
use crate::types::{DICTIONARY, PDICTIONARY};
use ntkrnl_sys::ddk::{POOL_TYPE};
use ntkrnl_sys::mm::{NonPagedPool, NonPagedPoolCacheAligned};
use crate::shims::*;
// resolve_imports.py: explicit kernel/private-type imports
use ntkrnl_sys::ddk::{ExFreePool};


// ---- file-scope preamble (translated) ----
pub const MdlMappingNoExecute: u32 = 0;
// classp.h: `#define NonPagedPoolNx NonPagedPool` under
// `#ifdef __REACTOS__` -- NX pool is NT6.2 and this kernel has none, so the
// Windows value (0x200/0x204) is not what any TU here compiles.
pub const NonPagedPoolNx: POOL_TYPE = 0;
// classp.h: `#define NonPagedPoolNxCacheAligned NonPagedPoolCacheAligned` under
// `#ifdef __REACTOS__` -- NX pool is NT6.2 and this kernel has none, so the
// Windows value (0x200/0x204) is not what any TU here compiles.
pub const NonPagedPoolNxCacheAligned: POOL_TYPE = 4;
// classp.h / dictlib.c `#define POOL_NX_ALLOCATION 0` under `#ifdef __REACTOS__`, like the
// pool types above: 0x200 is the Windows value, which no TU here compiles.
pub const POOL_NX_ALLOCATION: u32 = 0;
// C: dictlib.c `#define DICTIONARY_SIGNATURE 'tciD'` = 0x74636944 (big-endian).
// 0x44696374 is those bytes REVERSED, and only InitializeDictionary used it --
// TestDictionarySignature compared against a function-local shadow holding the
// correct value, so every signature test on a dictionary we initialised failed.
pub const DICTIONARY_SIGNATURE: u32 = u32::from_be_bytes(*b"tciD");

#[repr(C)]
pub struct DICTIONARY_HEADER {
    pub Next: *mut DICTIONARY_HEADER,
    pub Key: u64,
    pub Data: [u8; 0],
}
pub type PDICTIONARY_HEADER = *mut DICTIONARY_HEADER;

#[no_mangle]
pub unsafe extern "C" fn InitializeDictionary(Dictionary: PDICTIONARY) {
    core::ptr::write_bytes(Dictionary as *mut u8, 0, core::mem::size_of::<DICTIONARY>());
    (*Dictionary).Signature = (DICTIONARY_SIGNATURE) as u64;
    KeInitializeSpinLock(core::ptr::addr_of_mut!((*Dictionary).SpinLock));
}
#[no_mangle]
pub unsafe extern "C" fn TestDictionarySignature(Dictionary: PDICTIONARY) -> BOOLEAN {
    ((*Dictionary).Signature == DICTIONARY_SIGNATURE as u64) as BOOLEAN
}
#[no_mangle]
pub unsafe extern "C" fn GetDictionaryEntry(
    Dictionary: PDICTIONARY,
    Key: ULONGLONG,
) -> PVOID {
    with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*Dictionary).SpinLock).cast(), || {
            let mut entry: PDICTIONARY_HEADER = (*Dictionary).List.cast();
            while !entry.is_null() {
                if (*entry).Key == Key {
                    return (&raw mut (*entry).Data).cast();
                }
                entry = (*entry).Next;
            }
            core::ptr::null_mut()
        })
    })
}

// Check for a duplicate and link under the same lock. Free rejected allocations after release.
#[no_mangle]
pub unsafe extern "C" fn AllocateDictionaryEntry(
    Dictionary: PDICTIONARY,
    Key: ULONGLONG,
    Size: ULONG,
    Tag: ULONG,
    Entry: *mut PVOID,
) -> NTSTATUS {
    *Entry = core::ptr::null_mut();

    // The inline payload and header must fit in one allocation even on i386.
    let Some(bytes) = core::mem::size_of::<DICTIONARY_HEADER>().checked_add(Size as usize) else {
        return STATUS_INSUFFICIENT_RESOURCES;
    };
    let mut header = ExAllocatePoolWithTag(NonPagedPoolNx, bytes as _, Tag) as PDICTIONARY_HEADER;
    if header.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    core::ptr::write_bytes(header.cast::<u8>(), 0, bytes);
    (*header).Key = Key;

    let status = with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*Dictionary).SpinLock).cast(), || {
            let mut entry = (&raw mut (*Dictionary).List).cast::<PDICTIONARY_HEADER>();
            while !(*entry).is_null() {
                if (**entry).Key == Key {
                    return STATUS_OBJECT_NAME_COLLISION;
                }
                if (**entry).Key < Key {
                    break;
                }
                entry = &raw mut (**entry).Next;
            }
            (*header).Next = *entry;
            *entry = header;
            STATUS_SUCCESS
        })
    });
    if status < 0 {
        FREE_POOL!(header);
    } else {
        *Entry = core::ptr::addr_of_mut!((*header).Data) as PVOID;
    }
    status
}

#[no_mangle]
pub unsafe extern "C" fn FreeDictionaryEntry(Dictionary: *mut DICTIONARY, Entry: *mut core::ffi::c_void) {
    let header = Entry.wrapping_byte_sub(core::mem::offset_of!(DICTIONARY_HEADER, Data))
        .cast::<DICTIONARY_HEADER>();
    let found = with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*Dictionary).SpinLock).cast(), || {
            let mut entry = (&raw mut (*Dictionary).List).cast::<PDICTIONARY_HEADER>();
            while !(*entry).is_null() {
                if *entry == header {
                    *entry = (*header).Next;
                    return true;
                }
                entry = &raw mut (**entry).Next;
            }
            false
        })
    });

    // NT_ASSERT(found)
    if !found {
        {
            DbgPrint(
                (b"Assertion failed at %s(%d): %s\n\0".as_ptr() as *const u8).cast(),
                b"dictlib.c\0".as_ptr() as *const core::ffi::c_char,
                0 /* placeholder line number */, // The original C line number is unknown here, but we can just use 0 or some constant
                b"found\0".as_ptr() as *const core::ffi::c_char,
            );
        }
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] core::arch::asm!("int 0x2c");
        #[cfg(target_arch = "aarch64")] core::arch::asm!("brk #0");
    }

    if found {
        if !header.is_null() {
            ExFreePool(header as *mut core::ffi::c_void);
        }
    }
}
