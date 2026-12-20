//! prefxsup.rs — prefxsup.c: Pipes Prefixes Support (prefix-table lookup helpers).
#![allow(non_snake_case, non_camel_case_types, dead_code, unused_imports, unused_variables, unused_mut, unused_parens, unused_assignments)]

use core::ptr::{addr_of, addr_of_mut, null_mut};
use ntkrnl_sys::base::{NT_SUCCESS, InitializeListHead, InsertHeadList, InsertTailList, RemoveEntryList, RemoveHeadList, RemoveTailList, IsListEmpty};
use ntkrnl_sys::ddk::*;
use crate::glue::*;
use crate::globals::*;
use crate::types::*;
use crate::helpers::*;
use crate::CONTAINING_RECORD;

use ntkrnl_sys::ex::ExAllocatePoolWithTag;
use ntkrnl_sys::ke::KeBugCheckEx;
use ntkrnl_sys::constants::OBJ_NAME_PATH_SEPARATOR;
use ntkrnl_sys::driver_ddk::UNICODE_NULL;

// File ID number for NPFS bugchecking support: NPFS_BUGCHECK_FILE_ID == NPFS_BUGCHECK_PREFXSUP.

// sizeof(WCHAR) — UTF-16 code unit (xdk: WCHAR == wchar_t == 2 bytes on Windows).
const SIZEOF_WCHAR: USHORT = core::mem::size_of::<u16>() as USHORT;

pub(crate) fn pipe_parts(name: UNICODE_STRING) -> kernel_safety::UnicodeParts {
    kernel_safety::UnicodeParts {
        buffer: name.Buffer,
        length: name.Length,
        maximum_length: name.MaximumLength,
    }
}

/// PNP_FCB NpFindPrefix(IN PUNICODE_STRING Name, IN ULONG CaseInsensitiveIndex,
///                      IN PUNICODE_STRING Prefix)
#[no_mangle]
pub unsafe extern "system" fn NpFindPrefix(
    Name: PUNICODE_STRING,
    CaseInsensitiveIndex: ULONG,
    Prefix: PUNICODE_STRING,
) -> PNP_FCB {
    let mut Entry: PUNICODE_PREFIX_TABLE_ENTRY;
    let mut Fcb: PNP_FCB;
    // PAGED_CODE();

    Entry = RtlFindUnicodePrefix(
        addr_of_mut!((*NpVcb).PrefixTable),
        Name,
        CaseInsensitiveIndex,
    );
    if Entry.is_null() {
        // NpBugCheck(0, 0, 0); — prefxsup.c line 31
        KeBugCheckEx(
            NPFS_FILE_SYSTEM,
            ((NPFS_BUGCHECK_PREFXSUP << 16) | 31u32) as _,
            0,
            0,
            0,
        );
    }

    Fcb = CONTAINING_RECORD!(Entry, NP_FCB, PrefixTableEntry);

    // The create path holds the file name or its immutable alias under
    // the VCB. Relative lookup and wait pass a private rooted copy. Return
    // a byte offset only, even on exact matches at the one-past address.
    let name = *Name;
    let matched = (*Fcb).FullName.Length;
    let Ok(Some(skip)) = pipe_parts(name).with_units(|text| {
        if matched % SIZEOF_WCHAR != 0 {
            return None;
        }
        let suffix = text.get(usize::from(matched / SIZEOF_WCHAR)..)?;
        Some(suffix.first() == Some(&OBJ_NAME_PATH_SEPARATOR))
    }) else {
        return null_mut();
    };
    let consumed = matched + if skip { SIZEOF_WCHAR } else { 0 };
    (*Prefix).Length = name.Length - consumed;
    (*Prefix).MaximumLength = (*Prefix).Length;
    (*Prefix).Buffer = name.Buffer.wrapping_add(usize::from(consumed / SIZEOF_WCHAR));

    Fcb
}

/// NTSTATUS NpFindRelativePrefix(IN PNP_DCB Dcb, IN PUNICODE_STRING Name,
///     IN ULONG CaseInsensitiveIndex, IN PUNICODE_STRING Prefix, OUT PNP_FCB *FoundFcb)
#[no_mangle]
pub unsafe extern "system" fn NpFindRelativePrefix(
    Dcb: PNP_DCB,
    Name: PUNICODE_STRING,
    CaseInsensitiveIndex: ULONG,
    Prefix: PUNICODE_STRING,
    FoundFcb: *mut PNP_FCB,
) -> NTSTATUS {
    let mut Buffer: PWCHAR;
    let mut Fcb: PNP_FCB;
    let mut RootName: UNICODE_STRING = core::mem::zeroed();
    let Length: USHORT;
    let MaximumLength: USHORT;
    // PAGED_CODE();

    Length = (*Name).Length;
    // sizeof(OBJ_NAME_PATH_SEPARATOR) + sizeof(UNICODE_NULL) — both WCHAR-typed in C.
    let Some(capacity) = Length.checked_add(2 * SIZEOF_WCHAR) else {
        return STATUS_INVALID_PARAMETER;
    };
    MaximumLength = capacity;

    // ASSERT(Dcb->NodeType == NPFS_NTC_ROOT_DCB);
    ntkrnl_sys::ASSERT!((*Dcb).NodeType == NPFS_NTC_ROOT_DCB);

    Buffer = ExAllocatePoolWithTag(
        PagedPool,
        MaximumLength as _,
        NPFS_NAME_BLOCK_TAG,
    ) as PWCHAR;
    // The table returns a suffix into this private allocation. Remap it
    // before the owner drops. No pointer into it reaches the caller.
    let Some(owner) = kernel_safety::PoolBuffer::adopt(
        Buffer, NPFS_NAME_BLOCK_TAG, ntkrnl_sys::ex::ExFreePoolWithTag,
    ) else {
        return STATUS_INSUFFICIENT_RESOURCES;
    };
    let Buffer = owner.as_ptr();

    // File-object or alias storage is stable under the VCB. Only this
    // private allocation is written. End the borrow before the lookup.
    if pipe_parts(*Name).with_units(|text| {
        *Buffer = OBJ_NAME_PATH_SEPARATOR;
        core::ptr::copy_nonoverlapping(text.as_ptr(), Buffer.add(1), text.len());
        *Buffer.add(1 + text.len()) = UNICODE_NULL;
    }).is_err() {
        return STATUS_INVALID_PARAMETER;
    }

    RootName.Length = Length + SIZEOF_WCHAR; // + sizeof(OBJ_NAME_PATH_SEPARATOR)
    RootName.MaximumLength = MaximumLength;
    RootName.Buffer = Buffer;

    Fcb = NpFindPrefix(addr_of_mut!(RootName), CaseInsensitiveIndex, Prefix);

    if Fcb.is_null() || (*Prefix).Length > Length {
        return STATUS_INVALID_PARAMETER;
    }
    // Restore the suffix to the original name before freeing the rooted copy.
    let consumed = Length - (*Prefix).Length;
    (*Prefix).Buffer = (*Name).Buffer.wrapping_add(usize::from(consumed / SIZEOF_WCHAR));
    *FoundFcb = Fcb;

    STATUS_SUCCESS
}

/* EOF */
