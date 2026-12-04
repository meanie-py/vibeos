//! The keyboard layout file, read as DATA: upstream 3d4a8069433's loader (kbdlayout.c,
//! KbdBuildImage .. KbdRebaseTables), which replaced EngLoadImage + calling the DLL's
//! KbdLayerDescriptor in kernel mode. The file is read into pool, only its `.data` section is
//! kept, and every pointer in the layout tables is rebased by hand and range-checked against that
//! copy before win32k uses any of it. The file comes from user mode (the handle is user32's), so
//! nothing in it is trusted.
//!
//! Translated by Haiku from 539b424a612 ($0.06 for the whole loader, banked under
//! ntuser__kbdlayout__factseal_v1__callseal_v1__wideseal_v1__diag_v1) and then reviewed line by
//! line against the C: every offset/size comparison is the C's, with the same operands, order and
//! short-circuit (the per-function table is in the commit that added this file). Divergences,
//! each deliberate:
//!
//! - No SEH. The C wraps KbdBuildImage, and the KbdRebaseTables call in UserLoadKbdDll, in
//!   `_SEH2_TRY`. Both operate only on our own pool copy, and every read below is preceded by the
//!   range check that keeps it inside that copy, so there is no access that can fault. A fault
//!   here would be a bug in a check, and a bugcheck names it, where the C's handler would turn
//!   it into a silent "invalid layout".
//! - Element pointers are formed with `wrapping_add`, and checked before they are dereferenced.
//!   The bought translation used `.add`/`.offset` on an index that the very next line rejects
//!   as out of range, which is undefined behaviour in Rust even when the pointer is never read.
//! - The bought KbdCheckVkToWchars tested `!KBD_REBASE(..) != 0`, a BITWISE not of a BOOL: always
//!   true, so every layout would have been rejected. KbdCheckNls printed integers through a
//!   `"(%s:%d) err:"` format, i.e. read a counter as a string pointer: a kernel fault on exactly
//!   the malformed layout it was reporting. Both are the C's logic now.

use ntkrnl_sys::ddk::{ExFreePoolWithTag, ZwQueryInformationFile, ZwReadFile};
use win32k_sys::win32k::*;

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};

pub const KBDIMG_TAG: ULONG = u32::from_le_bytes(*b"UKbi"); // 'ibKU'
pub const KBDIMG_MAXSIZE: ULONG = 1024 * 1024;

/// The `.data` section taken by KbdBuildImage. The buffer holds that section only, so byte 0 of
/// the buffer is the byte at RVA `offData` of the file.
#[repr(C)]
#[derive(Default)]
pub struct KBDIMAGE_INFO {
    /// The base address the pointers in the layout tables are based on.
    pub ImageBase: usize,
    /// RVA of the .data section in the file (not an offset in the buffer).
    pub offData: ULONG,
    /// Size of the .data section (= size of the buffer).
    pub cbData: ULONG,
}

// Limits on the number of elements walked in each table. Tables and strings of a crafted layout
// may overlap each other, so these bound the work it can cause; they are far beyond what any real
// layout needs.
const KBD_MAX_VKTOBIT: ULONG = 0x100;
const KBD_MAX_WCHTABLES: ULONG = 0x20;
const KBD_MAX_VKTOWCH: ULONG = 0x200;
const KBD_MAX_KEYNAMES: ULONG = 0x200;
const KBD_MAX_DEADNAMES: ULONG = 0x400;
const KBD_MAX_DEADKEYS: ULONG = 0x10000;
const KBD_MAX_VSCVK: ULONG = 0x100;
const KBD_MAX_LIGATURES: ULONG = 0x10000;
const KBD_MAX_NLS_ENTRIES: ULONG = 0x100;
/// Including the terminating NUL.
const KBD_MAX_NAME_CCH: usize = 128;
/// The widest VK_TO_WCHARS<n>.
const KBD_MAX_MOD_COLUMNS: ULONG = 10;
/// The widest LIGATURE<n>.
const KBD_MAX_LIGATURE_CCH: ULONG = 5;

#[cfg(target_arch = "x86_64")]
const KBD_IMAGE_KIND: (u32, u32) = (IMAGE_NT_OPTIONAL_HDR64_MAGIC as u32, IMAGE_FILE_MACHINE_AMD64 as u32);
#[cfg(target_arch = "aarch64")]
const KBD_IMAGE_KIND: (u32, u32) = (IMAGE_NT_OPTIONAL_HDR64_MAGIC as u32, IMAGE_FILE_MACHINE_ARM64 as u32);
#[cfg(target_arch = "x86")]
const KBD_IMAGE_KIND: (u32, u32) = (IMAGE_NT_OPTIONAL_HDR32_MAGIC as u32, IMAGE_FILE_MACHINE_I386 as u32);

/// Builds the image of a keyboard layout file without executing it. Only the `.data` section is
/// taken (the tables and everything they point to live there); headers, other sections and the
/// base relocations are neither considered nor retained: KbdRebaseTables adjusts the pointers.
/// Offset 0 of the returned buffer is RVA `pInfo.offData`.
pub unsafe fn KbdBuildImage(pvRaw: PVOID, cbRaw: usize, pcbImage: PULONG, pInfo: *mut KBDIMAGE_INFO) -> PVOID {
    const S_DATA_NAME: [u8; IMAGE_SIZEOF_SHORT_NAME as usize] = *b".data\0\0\0";
    let pbRaw = pvRaw as *const u8;
    let pDos = pvRaw as *const IMAGE_DOS_HEADER;

    *pcbImage = 0;
    *pInfo = KBDIMAGE_INFO::default();

    if cbRaw < size_of::<IMAGE_DOS_HEADER>()
        || (*pDos).e_magic as u32 != IMAGE_DOS_SIGNATURE as u32
        || (*pDos).e_lfanew <= 0
        || cbRaw < size_of::<IMAGE_NT_HEADERS>()
        || (*pDos).e_lfanew as usize > cbRaw - size_of::<IMAGE_NT_HEADERS>()
        || ((*pDos).e_lfanew & 3) != 0
    {
        return core::ptr::null_mut();
    }

    let pNt = pbRaw.add((*pDos).e_lfanew as usize) as *const IMAGE_NT_HEADERS;
    if (*pNt).Signature as u32 != IMAGE_NT_SIGNATURE as u32 {
        return core::ptr::null_mut();
    }

    // The native IMAGE_NT_HEADERS is the C's per-arch cast: 64-bit on amd64/arm64, 32 on i386.
    if (*pNt).OptionalHeader.Magic as u32 != KBD_IMAGE_KIND.0
        || (*pNt).FileHeader.Machine as u32 != KBD_IMAGE_KIND.1
    {
        return core::ptr::null_mut();
    }
    let imageBase = (*pNt).OptionalHeader.ImageBase as usize;

    let cbImage: ULONG = (*pNt).OptionalHeader.SizeOfImage;
    if cbImage == 0 || cbImage > KBDIMG_MAXSIZE {
        return core::ptr::null_mut();
    }

    // Keep pSec aligned: IMAGE_FIRST_SECTION depends on SizeOfOptionalHeader.
    if ((*pNt).FileHeader.SizeOfOptionalHeader & 3) != 0 {
        return core::ptr::null_mut();
    }

    // IMAGE_FIRST_SECTION, as an OFFSET: the section headers must lie within the file.
    let offSec: usize = (*pDos).e_lfanew as usize
        + offset_of!(IMAGE_NT_HEADERS, OptionalHeader)
        + (*pNt).FileHeader.SizeOfOptionalHeader as usize;
    let nSections = (*pNt).FileHeader.NumberOfSections as usize;
    if offSec > cbRaw || (cbRaw - offSec) / size_of::<IMAGE_SECTION_HEADER>() < nSections {
        return core::ptr::null_mut();
    }
    let pSec = pbRaw.add(offSec) as *const IMAGE_SECTION_HEADER;

    // Find the .data section. Any other section is ignored.
    let mut pData: *const IMAGE_SECTION_HEADER = core::ptr::null();
    for i in 0..nSections {
        let sec = pSec.add(i);
        if (*sec).Name == S_DATA_NAME {
            pData = sec;
            break;
        }
    }
    if pData.is_null() {
        ERR!("No .data section\n");
        return core::ptr::null_mut();
    }

    // The part beyond SizeOfRawData (if any) is zero-filled, as the loader does.
    let cbVirt: ULONG = if (*pData).Misc.VirtualSize != 0 {
        (*pData).Misc.VirtualSize
    } else {
        (*pData).SizeOfRawData
    };
    let cbCopy: ULONG = (*pData).SizeOfRawData.min(cbVirt);
    if cbVirt == 0
        || (*pData).VirtualAddress > cbImage
        || cbVirt > cbImage - (*pData).VirtualAddress
        || (*pData).PointerToRawData as usize > cbRaw
        || cbCopy as usize > cbRaw - (*pData).PointerToRawData as usize
    {
        ERR!("Invalid .data section\n");
        return core::ptr::null_mut();
    }

    // Retain the .data section only: an RVA becomes a buffer offset by subtracting offData.
    let pbImage =
        ntkrnl_sys::inline::mm::ExAllocatePoolZero(PagedPool as _, cbVirt as _, KBDIMG_TAG) as *mut u8;
    if pbImage.is_null() {
        return core::ptr::null_mut();
    }
    core::ptr::copy_nonoverlapping(pbRaw.add((*pData).PointerToRawData as usize), pbImage, cbCopy as usize);

    (*pInfo).ImageBase = imageBase;
    (*pInfo).offData = (*pData).VirtualAddress;
    (*pInfo).cbData = cbVirt;
    *pcbImage = cbVirt;
    pbImage as PVOID
}

/// Loads the image of a keyboard layout file (see KbdBuildImage); free it with KbdUnloadImage.
pub unsafe fn KbdLoadImage(hKernelFile: HANDLE, pcbImage: PULONG, pInfo: *mut KBDIMAGE_INFO) -> PVOID {
    let mut IoStatusBlock: ntkrnl_sys::ddk::IO_STATUS_BLOCK = core::mem::zeroed();
    let mut FileInfo: ntkrnl_sys::ddk::FILE_STANDARD_INFORMATION = core::mem::zeroed();
    let mut Offset: ntkrnl_sys::ddk::LARGE_INTEGER = core::mem::zeroed();

    *pcbImage = 0;
    *pInfo = KBDIMAGE_INFO::default();

    if hKernelFile.is_null() {
        return core::ptr::null_mut();
    }

    // Get the file size.
    let Status = ZwQueryInformationFile(
        hKernelFile as _,
        &mut IoStatusBlock,
        &mut FileInfo as *mut _ as *mut c_void,
        size_of::<ntkrnl_sys::ddk::FILE_STANDARD_INFORMATION>() as ULONG,
        ntkrnl_sys::ddk::_FILE_INFORMATION_CLASS_FileStandardInformation,
    );
    if Status < 0 {
        ERR!("ZwQueryInformationFile failed: 0x%08X\n", Status);
        return core::ptr::null_mut();
    }
    let EndOfFile = FileInfo.EndOfFile.QuadPart as u64;
    if (EndOfFile >> 32) != 0 || (EndOfFile as ULONG) > KBDIMG_MAXSIZE {
        ERR!("Invalid file size (%I64u bytes)\n", EndOfFile);
        return core::ptr::null_mut();
    }
    let cbRaw = EndOfFile as ULONG;
    if (cbRaw as usize) < size_of::<IMAGE_DOS_HEADER>() {
        // Too small to be a PE file.
        ERR!("Invalid file size (%lu bytes)\n", cbRaw);
        return core::ptr::null_mut();
    }

    let pvRaw = ntkrnl_sys::ddk::ExAllocatePoolWithTag(PagedPool as _, cbRaw as _, KBDIMG_TAG);
    if pvRaw.is_null() {
        return core::ptr::null_mut();
    }

    // Load the file content.
    Offset.QuadPart = 0;
    let Status = ZwReadFile(
        hKernelFile as _,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        &mut IoStatusBlock,
        pvRaw,
        cbRaw,
        &mut Offset,
        core::ptr::null_mut(),
    );
    if Status < 0 || IoStatusBlock.Information as usize != cbRaw as usize {
        ERR!(
            "ZwReadFile failed: 0x%08X (read %Iu of %lu)\n",
            Status,
            IoStatusBlock.Information,
            cbRaw,
        );
        ExFreePoolWithTag(pvRaw, KBDIMG_TAG);
        return core::ptr::null_mut();
    }

    // Take the .data section only (no relocation; see KbdRebaseTables).
    let pvImage = KbdBuildImage(pvRaw as PVOID, cbRaw as usize, pcbImage, pInfo);
    if pvImage.is_null() {
        ERR!("KbdBuildImage failed\n");
    }

    ExFreePoolWithTag(pvRaw, KBDIMG_TAG);
    pvImage
}

#[inline]
pub unsafe fn KbdUnloadImage(pvImageBase: PVOID) {
    if !pvImageBase.is_null() {
        ExFreePoolWithTag(pvImageBase as _, KBDIMG_TAG);
    }
}

/// Whether the RVA range `[off, off + cb)` lies within the .data section, without overflowing.
#[inline]
pub fn KbdIsRangeInData(pInfo: &KBDIMAGE_INFO, off: usize, cb: usize) -> bool {
    off >= pInfo.offData as usize
        && cb <= pInfo.cbData as usize
        && (off - pInfo.offData as usize) <= (pInfo.cbData as usize - cb)
}

/// The state of validation. Every check is done on the copy in our buffer.
struct KBDVALIDATE {
    /// The buffer (the .data section only).
    pbImage: *mut u8,
    /// Size of the buffer.
    cbData: ULONG,
    /// The base address the pointers in the layout tables are based on.
    ImageBase: usize,
    /// RVA of the .data section in the file.
    offData: ULONG,
    /// One bit per pointer-sized slot of the buffer that is already rebased.
    pbSlots: *mut u8,
}

/// Whether `[p, p + cb)` lies within the buffer (without overflowing) and `p` is aligned.
fn KbdIsBufInRange(pv: &KBDVALIDATE, p: *const c_void, cb: usize, cbAlign: usize) -> bool {
    if (p as usize) < (pv.pbImage as usize) {
        return false;
    }
    let off = p as usize - pv.pbImage as usize;
    !((off & (cbAlign - 1)) != 0 || cb > pv.cbData as usize || off > pv.cbData as usize - cb)
}

/// Converts a pointer slot of the layout tables from a virtual address (relative to ImageBase)
/// to a pointer into our buffer, and verifies the target has room for `cbMin` bytes aligned to
/// `cbAlign`. A slot converts only once: if tables overlap, it would hold an already-converted
/// kernel address, which must never be taken as a virtual address again. A NULL slot is
/// rejected when `bRequired`, otherwise left NULL.
unsafe fn KbdRebaseSlot(
    pv: &mut KBDVALIDATE,
    ppSlot: *mut PVOID,
    cbMin: usize,
    cbAlign: usize,
    bRequired: bool,
    pszName: &core::ffi::CStr,
) -> bool {
    if !KbdIsBufInRange(pv, ppSlot as *const c_void, size_of::<PVOID>(), size_of::<PVOID>()) {
        ERR!("Invalid slot of %s: 0x%p\n", pszName.as_ptr(), ppSlot);
        return false;
    }

    let idx = (ppSlot as usize - pv.pbImage as usize) / size_of::<PVOID>();
    let bits = pv.pbSlots.add(idx >> 3);
    if (*bits & (1u8 << (idx & 7))) != 0 {
        ERR!("%s overlaps another pointer\n", pszName.as_ptr());
        return false;
    }
    *bits |= 1u8 << (idx & 7);

    let va = *ppSlot as usize;
    if va == 0 {
        if bRequired {
            ERR!("%s is NULL\n", pszName.as_ptr());
            return false;
        }
        return true;
    }

    let rva = va.wrapping_sub(pv.ImageBase);
    if va < pv.ImageBase || rva < pv.offData as usize || (rva - pv.offData as usize) >= pv.cbData as usize {
        ERR!("Invalid %s: 0x%p\n", pszName.as_ptr(), va as PVOID);
        return false;
    }

    *ppSlot = pv.pbImage.add(rva - pv.offData as usize) as PVOID;
    if !KbdIsBufInRange(pv, *ppSlot, cbMin, cbAlign) {
        ERR!("%s: No room for %Iu bytes at 0x%p\n", pszName.as_ptr(), cbMin, va as PVOID);
        *ppSlot = core::ptr::null_mut();
        return false;
    }
    true
}

/// `KBD_REBASE(pv, field, cbMin, cbAlign, bRequired)`: the slot is the field's address, its name
/// the field's spelling, as the C's `#field`.
macro_rules! KBD_REBASE {
    ($pv:expr, $field:expr, $cbMin:expr, $cbAlign:expr, $bRequired:expr) => {
        KbdRebaseSlot(
            $pv,
            core::ptr::addr_of_mut!($field) as *mut PVOID,
            $cbMin,
            $cbAlign,
            $bRequired,
            match core::ffi::CStr::from_bytes_with_nul(concat!(stringify!($field), "\0").as_bytes()) {
                Ok(s) => s,
                Err(_) => c"?",
            },
        )
    };
}

/// Measures a table that ends with a terminating element, verifying every element (the
/// terminator included) in full, with the element's stride. The terminator is an element whose
/// first `cbKey` bytes are all zero.
unsafe fn KbdMeasureTable(
    pv: &KBDVALIDATE,
    pTable: *const c_void,
    cbElem: usize,
    cbKey: usize,
    cbAlign: usize,
    cMax: ULONG,
    pcElems: &mut ULONG,
    pszName: &core::ffi::CStr,
) -> bool {
    *pcElems = 0;

    for i in 0..cMax {
        let pb = (pTable as *const u8).wrapping_add(i as usize * cbElem);
        if !KbdIsBufInRange(pv, pb as *const c_void, cbElem, cbAlign) {
            ERR!("%s: Element %lu is out of range\n", pszName.as_ptr(), i);
            return false;
        }

        let mut k = 0;
        while k < cbKey {
            if *pb.add(k) != 0 {
                break;
            }
            k += 1;
        }
        if k == cbKey {
            // The terminator.
            *pcElems = i;
            return true;
        }
    }

    ERR!("%s: No terminator within %lu elements\n", pszName.as_ptr(), cMax);
    false
}

/// Whether a wide string is terminated within the layout data, and not unreasonably long.
unsafe fn KbdCheckWideString(pv: &KBDVALIDATE, pwsz: *const WCHAR) -> bool {
    if !KbdIsBufInRange(pv, pwsz as *const c_void, size_of::<WCHAR>(), align_of::<WCHAR>()) {
        return false;
    }

    let cchMax = ((pv.pbImage as usize + pv.cbData as usize - pwsz as usize) / size_of::<WCHAR>())
        .min(KBD_MAX_NAME_CCH);
    for i in 0..cchMax {
        if *pwsz.add(i) == 0 {
            return true;
        }
    }

    ERR!("Unterminated string at 0x%p\n", pwsz);
    false
}

/// Verifies and rebases the modifiers of the main tables.
unsafe fn KbdCheckModifiers(pv: &mut KBDVALIDATE, pTbl: PKBDTABLES) -> bool {
    if !KBD_REBASE!(pv, (*pTbl).pCharModifiers, size_of::<MODIFIERS>(), align_of::<MODIFIERS>(), true) {
        return false;
    }
    let pMod = (*pTbl).pCharModifiers;

    // ModNumber[] is indexed by the modifier bits, up to wMaxModBits (inclusive).
    let cbMod = offset_of!(MODIFIERS, ModNumber) + ((*pMod).wMaxModBits as usize + 1) * size_of::<BYTE>();
    if (*pMod).wMaxModBits > 0xFF || !KbdIsBufInRange(pv, pMod as *const c_void, cbMod, align_of::<MODIFIERS>()) {
        ERR!("Invalid wMaxModBits: 0x%X\n", (*pMod).wMaxModBits as ULONG);
        return false;
    }
    // ModNumber is a flexible array member: its elements are reached through the pointer.
    let pModNumber = (*pMod).ModNumber.as_ptr();
    for i in 0..=(*pMod).wMaxModBits as usize {
        // A column number must not exceed the widest VK_TO_WCHARS<n>.
        let n = *pModNumber.add(i) as ULONG;
        if n != SHFT_INVALID as ULONG && n >= KBD_MAX_MOD_COLUMNS {
            ERR!("Invalid ModNumber[%lu]: 0x%X\n", i as ULONG, n);
            return false;
        }
    }

    let mut cVkToBit: ULONG = 0;
    KBD_REBASE!(pv, (*pMod).pVkToBit, size_of::<VK_TO_BIT>(), align_of::<VK_TO_BIT>(), true)
        && KbdMeasureTable(
            pv,
            (*pMod).pVkToBit as *const c_void,
            size_of::<VK_TO_BIT>(),
            size_of::<BYTE>(),
            align_of::<VK_TO_BIT>(),
            KBD_MAX_VKTOBIT,
            &mut cVkToBit,
            c"pVkToBit",
        )
}

/// Verifies and rebases the VK_TO_WCHAR_TABLE; reports whether any entry uses a ligature or a
/// dead key, so the caller can require those tables.
unsafe fn KbdCheckVkToWchars(pv: &mut KBDVALIDATE, pTbl: PKBDTABLES, pbLigature: &mut bool, pbDead: &mut bool) -> bool {
    *pbLigature = false;
    *pbDead = false;

    // This table ends with an entry that has NULL pVkToWchars.
    let mut cTbls: ULONG = 0;
    if !KBD_REBASE!(
        pv,
        (*pTbl).pVkToWcharTable,
        size_of::<VK_TO_WCHAR_TABLE>(),
        align_of::<VK_TO_WCHAR_TABLE>(),
        true
    ) || !KbdMeasureTable(
        pv,
        (*pTbl).pVkToWcharTable as *const c_void,
        size_of::<VK_TO_WCHAR_TABLE>(),
        size_of::<PVOID>(),
        align_of::<VK_TO_WCHAR_TABLE>(),
        KBD_MAX_WCHTABLES,
        &mut cTbls,
        c"pVkToWcharTable",
    ) {
        return false;
    }
    if cTbls == 0 {
        ERR!("pVkToWcharTable is empty\n");
        return false;
    }

    for iTbl in 0..cTbls as usize {
        let pWchTbl = (*pTbl).pVkToWcharTable.add(iTbl);

        // The stride must match the number of columns, or the entries would be walked (and
        // later indexed) wrongly.
        let nMods = (*pWchTbl).nModifications as ULONG;
        let cbEntry = offset_of!(VK_TO_WCHARS1, wch) + nMods as usize * size_of::<WCHAR>();
        if nMods < 1 || nMods > KBD_MAX_MOD_COLUMNS || (*pWchTbl).cbSize as usize != cbEntry {
            ERR!(
                "Invalid table: nModifications %u, cbSize %u\n",
                nMods,
                (*pWchTbl).cbSize as ULONG,
            );
            return false;
        }

        // The entries end with an entry that has VirtualKey == 0.
        let mut cVks: ULONG = 0;
        if !KBD_REBASE!(pv, (*pWchTbl).pVkToWchars, cbEntry, align_of::<VK_TO_WCHARS1>(), true)
            || !KbdMeasureTable(
                pv,
                (*pWchTbl).pVkToWchars as *const c_void,
                cbEntry,
                size_of::<BYTE>(),
                align_of::<VK_TO_WCHARS1>(),
                KBD_MAX_VKTOWCH,
                &mut cVks,
                c"pVkToWchars",
            )
        {
            return false;
        }

        for iVk in 0..cVks as usize {
            let pwch = ((*pWchTbl).pVkToWchars as *const u8).add(iVk * cbEntry + offset_of!(VK_TO_WCHARS1, wch))
                as *const WCHAR;
            for iMod in 0..nMods as usize {
                let wch = *pwch.add(iMod) as u32;
                if wch == WCH_LGTR as u32 {
                    *pbLigature = true;
                } else if wch == WCH_DEAD as u32 {
                    *pbDead = true;
                }
            }
        }
    }
    true
}

/// Verifies and rebases a key name table, which ends with an entry whose `pwsz` is NULL.
unsafe fn KbdCheckKeyNames(pv: &mut KBDVALIDATE, ppNames: *mut *mut VSC_LPWSTR, pszName: &core::ffi::CStr) -> bool {
    if !KbdRebaseSlot(pv, ppNames as *mut PVOID, size_of::<VSC_LPWSTR>(), align_of::<VSC_LPWSTR>(), true, pszName) {
        return false;
    }

    let pNames = *ppNames;
    for i in 0..KBD_MAX_KEYNAMES {
        let pName = pNames.wrapping_add(i as usize);
        if !KbdIsBufInRange(pv, pName as *const c_void, size_of::<VSC_LPWSTR>(), align_of::<VSC_LPWSTR>()) {
            ERR!("%s: Element %lu is out of range\n", pszName.as_ptr(), i);
            return false;
        }

        // The terminator is an entry with VSC_LPWSTR::pwsz == NULL, as in NtUserGetKeyNameText.
        // VSC_LPWSTR::vsc is not checked: some layouts start with an entry whose vsc is 0.
        if (*pName).pwsz.is_null() {
            return true;
        }

        if !KbdRebaseSlot(
            pv,
            core::ptr::addr_of_mut!((*pName).pwsz) as *mut PVOID,
            size_of::<WCHAR>(),
            align_of::<WCHAR>(),
            true,
            pszName,
        ) || !KbdCheckWideString(pv, (*pName).pwsz)
        {
            ERR!("%s[%lu]: Invalid name\n", pszName.as_ptr(), i);
            return false;
        }
    }

    ERR!("%s: No terminator within %lu elements\n", pszName.as_ptr(), KBD_MAX_KEYNAMES);
    false
}

/// Verifies and rebases the dead key names (optional): an array of strings that ends with NULL.
unsafe fn KbdCheckDeadKeyNames(pv: &mut KBDVALIDATE, pTbl: PKBDTABLES) -> bool {
    if !KBD_REBASE!(pv, (*pTbl).pKeyNamesDead, size_of::<LPWSTR>(), align_of::<LPWSTR>(), false) {
        return false;
    }
    if (*pTbl).pKeyNamesDead.is_null() {
        return true;
    }

    let mut cNames: ULONG = 0;
    if !KbdMeasureTable(
        pv,
        (*pTbl).pKeyNamesDead as *const c_void,
        size_of::<LPWSTR>(),
        size_of::<LPWSTR>(),
        align_of::<LPWSTR>(),
        KBD_MAX_DEADNAMES,
        &mut cNames,
        c"pKeyNamesDead",
    ) {
        return false;
    }

    let ppwsz = (*pTbl).pKeyNamesDead as *mut LPWSTR;
    for i in 0..cNames as usize {
        if !KbdRebaseSlot(pv, ppwsz.add(i) as *mut PVOID, size_of::<WCHAR>(), align_of::<WCHAR>(), true, c"pKeyNamesDead[]")
            || !KbdCheckWideString(pv, *ppwsz.add(i))
        {
            ERR!("pKeyNamesDead[%lu]: Invalid name\n", i as ULONG);
            return false;
        }
    }
    true
}

/// Verifies and rebases a VSC -> VK table for the E0/E1 prefixes; it ends with Vsc == 0.
unsafe fn KbdCheckVscToVk(pv: &mut KBDVALIDATE, ppVscVk: *mut PVSC_VK, pszName: &core::ffi::CStr) -> bool {
    let mut cEntries: ULONG = 0;
    KbdRebaseSlot(pv, ppVscVk as *mut PVOID, size_of::<VSC_VK>(), align_of::<VSC_VK>(), true, pszName)
        && KbdMeasureTable(
            pv,
            *ppVscVk as *const c_void,
            size_of::<VSC_VK>(),
            size_of::<BYTE>(),
            align_of::<VSC_VK>(),
            KBD_MAX_VSCVK,
            &mut cEntries,
            pszName,
        )
}

/// Verifies and rebases the dead keys (optional); the table ends with dwBoth == 0.
unsafe fn KbdCheckDeadKeys(pv: &mut KBDVALIDATE, pTbl: PKBDTABLES) -> bool {
    if !KBD_REBASE!(pv, (*pTbl).pDeadKey, size_of::<DEADKEY>(), align_of::<DEADKEY>(), false) {
        return false;
    }
    if (*pTbl).pDeadKey.is_null() {
        return true;
    }

    let mut cEntries: ULONG = 0;
    KbdMeasureTable(
        pv,
        (*pTbl).pDeadKey as *const c_void,
        size_of::<DEADKEY>(),
        size_of::<DWORD>(),
        align_of::<DEADKEY>(),
        KBD_MAX_DEADKEYS,
        &mut cEntries,
        c"pDeadKey",
    )
}

/// Verifies and rebases the ligatures (optional); the table ends with VirtualKey == 0.
unsafe fn KbdCheckLigatures(pv: &mut KBDVALIDATE, pTbl: PKBDTABLES) -> bool {
    if (*pTbl).pLigature.is_null() {
        // Not yet rebased, but only tested for NULL here: this marks the slot.
        return KBD_REBASE!(pv, (*pTbl).pLigature, 0, 1, false);
    }

    let nLgMaxd = (*pTbl).nLgMaxd as ULONG;
    let cbEntry = offset_of!(LIGATURE1, wch) + nLgMaxd as usize * size_of::<WCHAR>();
    if nLgMaxd < 1 || nLgMaxd > KBD_MAX_LIGATURE_CCH || (*pTbl).cbLgEntry as usize != cbEntry {
        ERR!(
            "Invalid ligature stride: nLgMaxd %u, cbLgEntry %u\n",
            nLgMaxd,
            (*pTbl).cbLgEntry as ULONG,
        );
        return false;
    }

    let mut cEntries: ULONG = 0;
    KBD_REBASE!(pv, (*pTbl).pLigature, cbEntry, align_of::<LIGATURE1>(), true)
        && KbdMeasureTable(
            pv,
            (*pTbl).pLigature as *const c_void,
            cbEntry,
            size_of::<BYTE>(),
            align_of::<LIGATURE1>(),
            KBD_MAX_LIGATURES,
            &mut cEntries,
            c"pLigature",
        )
}

/// Verifies and rebases the NLS (Far-East) tables. These are counted, not terminated.
unsafe fn KbdCheckNls(pv: &mut KBDVALIDATE, pNls: PKBDNLSTABLES) -> bool {
    if (*pNls).NumOfVkToF > KBD_MAX_NLS_ENTRIES
        || (*pNls).NumOfMouseVKey < 0
        || (*pNls).NumOfMouseVKey > KBD_MAX_NLS_ENTRIES as INT
    {
        ERR!("Invalid NLS counts: %lu, %d\n", (*pNls).NumOfVkToF, (*pNls).NumOfMouseVKey);
        return false;
    }

    // A pointer is required only if its count is not zero.
    if !KBD_REBASE!(
        pv,
        (*pNls).pVkToF,
        (*pNls).NumOfVkToF as usize * size_of::<VK_F>(),
        align_of::<VK_F>(),
        (*pNls).NumOfVkToF != 0
    ) || !KBD_REBASE!(
        pv,
        (*pNls).pusMouseVKey,
        (*pNls).NumOfMouseVKey as usize * size_of::<USHORT>(),
        align_of::<USHORT>(),
        (*pNls).NumOfMouseVKey != 0
    ) {
        return false;
    }

    // The indexes in these entries select the functions and the arrays of 8 elements.
    let pVkToF = (*pNls).pVkToF;
    for i in 0..(*pNls).NumOfVkToF as usize {
        let e = &*pVkToF.add(i);
        if e.NLSFEProcType as u32 > KBDNLS_TYPE_TOGGLE as u32 || e.NLSFEProcCurrent as usize >= e.NLSFEProc.len() {
            ERR!("Invalid VK_F[%lu]\n", i as ULONG);
            return false;
        }
        for j in 0..e.NLSFEProc.len() {
            if e.NLSFEProc[j].NLSFEProcIndex as u32 > KBDNLS_CONV_OR_NONCONV as u32
                || e.NLSFEProcAlt[j].NLSFEProcIndex as u32 > KBDNLS_CONV_OR_NONCONV as u32
            {
                ERR!("Invalid VK_F[%lu] procedure\n", i as ULONG);
                return false;
            }
        }
    }
    true
}

/// Adjusts the pointers inside the layout tables, and validates the whole layout.
///
/// In the file the pointers are virtual addresses relative to ImageBase, so the target's RVA is
/// `VA - ImageBase` and the adjusted pointer is offset `RVA - offData` into our buffer (the .data
/// section only). The tables are modified in place, in our own copy. Nothing in them is trusted:
/// - a pointer the keyboard code uses unconditionally must not be NULL;
/// - every counted or terminated table lies in .data in full, each element with its stride (the
///   terminator included), and every string with its NUL;
/// - no pointer slot is taken as a virtual address twice (overlapping tables).
///
/// The layout must not be used, or installed, unless this returns TRUE.
pub unsafe fn KbdRebaseTables(pbImage: *mut u8, pInfo: &KBDIMAGE_INFO, pTbl: PKBDTABLES, pNls: PKBDNLSTABLES) -> bool {
    let mut v = KBDVALIDATE {
        pbImage,
        cbData: pInfo.cbData,
        ImageBase: pInfo.ImageBase,
        offData: pInfo.offData,
        pbSlots: core::ptr::null_mut(),
    };
    v.pbSlots = ntkrnl_sys::inline::mm::ExAllocatePoolZero(
        PagedPool as _,
        (v.cbData as usize / (size_of::<PVOID>() * 8) + 1) as _,
        KBDIMG_TAG,
    ) as *mut u8;
    if v.pbSlots.is_null() {
        return false;
    }

    let ret = 'quit: {
        // The root tables themselves.
        if !KbdIsBufInRange(&v, pTbl as *const c_void, size_of::<KBDTABLES>(), align_of::<KBDTABLES>())
            || (!pNls.is_null()
                && !KbdIsBufInRange(&v, pNls as *const c_void, size_of::<KBDNLSTABLES>(), align_of::<KBDNLSTABLES>()))
        {
            ERR!("Misplaced root tables\n");
            break 'quit false;
        }

        // pusVSCtoVK is counted by bMaxVSCtoVK.
        if (*pTbl).bMaxVSCtoVK == 0 {
            ERR!("bMaxVSCtoVK is zero\n");
            break 'quit false;
        }

        let mut bLigature = false;
        let mut bDead = false;
        if !KbdCheckModifiers(&mut v, pTbl)
            || !KbdCheckVkToWchars(&mut v, pTbl, &mut bLigature, &mut bDead)
            || !KbdCheckKeyNames(&mut v, core::ptr::addr_of_mut!((*pTbl).pKeyNames), c"pKeyNames")
            || !KbdCheckKeyNames(&mut v, core::ptr::addr_of_mut!((*pTbl).pKeyNamesExt), c"pKeyNamesExt")
            || !KbdCheckDeadKeyNames(&mut v, pTbl)
            || !KbdCheckDeadKeys(&mut v, pTbl)
            || !KBD_REBASE!(
                &mut v,
                (*pTbl).pusVSCtoVK,
                (*pTbl).bMaxVSCtoVK as usize * size_of::<USHORT>(),
                align_of::<USHORT>(),
                true
            )
            || !KbdCheckVscToVk(&mut v, core::ptr::addr_of_mut!((*pTbl).pVSCtoVK_E0), c"pVSCtoVK_E0")
            || !KbdCheckVscToVk(&mut v, core::ptr::addr_of_mut!((*pTbl).pVSCtoVK_E1), c"pVSCtoVK_E1")
            || !KbdCheckLigatures(&mut v, pTbl)
        {
            break 'quit false;
        }

        // WCH_LGTR and WCH_DEAD refer to these tables.
        if (bLigature && (*pTbl).pLigature.is_null()) || (bDead && (*pTbl).pDeadKey.is_null()) {
            ERR!("The layout uses WCH_LGTR/WCH_DEAD without the table\n");
            break 'quit false;
        }

        if !pNls.is_null() && !KbdCheckNls(&mut v, pNls) {
            break 'quit false;
        }

        true
    };

    ExFreePoolWithTag(v.pbSlots as _, KBDIMG_TAG);
    ret
}
