//! NtGetNlsSectionPtr and NtInitializeNlsFiles: read-only views of the NLS data files, for
//! ntdll and kernel32. Ported from upstream 324297e43fe (ntoskrnl/ex/locale.c), with these
//! differences, each checked by Wine's kernel32:locale test unless it says otherwise:
//!
//! * No named sections. Upstream keeps each file as a permanent `\NLS\NlsSection...` object
//!   whose security comes from the token of whichever caller was first, and those are the names
//!   kernel32 and basesrv already use for their own sections. Mm shares a file's pages between
//!   all its mappings, so the names buy nothing (a design choice, not a test result).
//! * An unknown normalization form is STATUS_OBJECT_NAME_NOT_FOUND, like a missing code page.
//! * NtInitializeNlsFiles takes three arguments, as in winternl.h and Wine's ntdll.spec. A
//!   fourth would unbalance the stack of every 32-bit caller.
//! * Its size output is the header's fifth DWORD, the locale table's offset, not the view's size.
//! * A WoW64 process gets its view below 2 GB: neither call has an argument to ask for that.
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{
    ZwClose, ZwCreateSection, ZwMapViewOfSection, ZwOpenFile, ZwUnmapViewOfSection, HANDLE,
    KPROCESSOR_MODE, LCID, PVOID, _IO_STATUS_BLOCK, _LARGE_INTEGER, _OBJECT_ATTRIBUTES,
    _UNICODE_STRING,
};
use ntkrnl_sys::inline::common::InitializeObjectAttributes;
use ntkrnl_sys::macros::NtCurrentProcess;
use ntkrnl_sys::mm::PAGE_READONLY;
use ntkrnl_sys::opaque_ptr;
use ntkrnl_sys::probe::{probe_read_user, probe_user_buffer_write, write_user};

const FILE_NON_DIRECTORY_FILE: ULONG = 0x40;
const VIEW_UNMAP: i32 = 2;

extern "system" {
    fn KeGetPreviousMode() -> KPROCESSOR_MODE;
}

/// A path under `\SystemRoot\System32\`, built in place.
struct Path {
    buffer: [u16; 64],
    len: usize,
}

impl Path {
    fn new(name: &str) -> Self {
        let mut path = Path { buffer: [0; 64], len: 0 };
        path.push("\\SystemRoot\\System32\\");
        path.push(name);
        path
    }

    /// Append ASCII. Every caller's text fits: the longest is `c_4294967295.nls`.
    fn push(&mut self, text: &str) {
        for (slot, byte) in self.buffer[self.len..].iter_mut().zip(text.bytes()) {
            *slot = byte.into();
            self.len += 1;
        }
    }

    /// `c_%03u.nls`
    fn code_page(id: ULONG) -> Self {
        let mut digits = [b'0'; 10];
        let mut first = digits.len();
        let mut rest = id;
        while rest != 0 {
            first -= 1;
            digits[first] = b'0' + (rest % 10) as u8;
            rest /= 10;
        }
        let first = first.min(digits.len() - 3);
        let mut path = Path::new("c_");
        path.push(core::str::from_utf8(&digits[first..]).unwrap_or(""));
        path.push(".nls");
        path
    }
}

/// The file behind a (type, id) pair, or the status Windows gives for a pair with none.
fn nls_file(section_type: ULONG, id: ULONG) -> Result<Path, NTSTATUS> {
    Ok(match (section_type, id) {
        (9, 0) => Path::new("sortdefault.nls"),
        (10, 0) => Path::new("l_intl.nls"),
        (10, _) => return Err(STATUS_UNSUCCESSFUL),
        (11, id) => Path::code_page(id),
        // NormalizationC, D, KC, KD, and the IDN mapping
        (12, 1) => Path::new("normnfc.nls"),
        (12, 2) => Path::new("normnfd.nls"),
        (12, 5) => Path::new("normnfkc.nls"),
        (12, 6) => Path::new("normnfkd.nls"),
        (12, 13) => Path::new("normidna.nls"),
        (12, _) => return Err(STATUS_OBJECT_NAME_NOT_FOUND),
        _ => return Err(STATUS_INVALID_PARAMETER_1),
    })
}

/// Map a file read-only into the calling process; its base and size.
unsafe fn map_file(mut path: Path) -> Result<(PVOID, SIZE_T), NTSTATUS> {
    let mut name = _UNICODE_STRING {
        Length: (path.len * 2) as u16,
        MaximumLength: (path.len * 2) as u16,
        Buffer: path.buffer.as_mut_ptr(),
    };
    let mut attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    InitializeObjectAttributes(
        &mut attributes,
        &mut name,
        OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    let mut io_status: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut file: HANDLE = core::ptr::null_mut();
    let status = ZwOpenFile(
        &mut file,
        FILE_READ_DATA,
        &mut attributes,
        &mut io_status,
        FILE_SHARE_READ,
        FILE_NON_DIRECTORY_FILE,
    );
    if status < 0 {
        return Err(status);
    }

    InitializeObjectAttributes(
        &mut attributes,
        core::ptr::null_mut(),
        OBJ_KERNEL_HANDLE,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    let mut section: HANDLE = core::ptr::null_mut();
    let status = ZwCreateSection(
        &mut section,
        SECTION_MAP_READ,
        &mut attributes,
        core::ptr::null_mut(),
        PAGE_READONLY,
        SEC_COMMIT,
        file,
    );
    ZwClose(file);
    if status < 0 {
        return Err(status);
    }

    // Above 32, ZeroBits is an address mask (NtMapViewOfSection).
    #[cfg(target_pointer_width = "64")]
    let zero_bits: usize = {
        let process = ntkrnl_sys::ps::PsGetCurrentProcess() as *mut ntkrnl_sys::ddk::_EPROCESS;
        if (*process).Wow64Process.is_null() { 0 } else { 0x7FFF_FFFF }
    };
    #[cfg(target_pointer_width = "32")]
    let zero_bits: usize = 0;
    let mut base: PVOID = core::ptr::null_mut();
    let mut size: SIZE_T = 0;
    let status = ZwMapViewOfSection(
        section,
        NtCurrentProcess(),
        &mut base,
        zero_bits as _,
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size).cast(),
        VIEW_UNMAP as _,
        0,
        PAGE_READONLY,
    );
    ZwClose(section);
    if status < 0 {
        return Err(status);
    }
    Ok((base, size))
}

#[no_mangle]
pub unsafe extern "system" fn NtGetNlsSectionPtr(
    SectionType: ULONG,
    SectionId: ULONG,
    _ContextData: PVOID,
    SectionPointer: *mut PVOID,
    SectionSize: *mut SIZE_T,
) -> NTSTATUS {
    let SectionPointer = opaque_ptr(SectionPointer);
    let SectionSize = opaque_ptr(SectionSize);
    let mode = KeGetPreviousMode();
    // The view goes into the caller's process, so there is nothing to give the kernel.
    if mode == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    let mapped = nls_file(SectionType, SectionId).and_then(|path| {
        // Both outputs must be writable before anything is mapped. No alignment is required,
        // here or in the byte-array stores below.
        probe_user_buffer_write(SectionPointer.cast(), core::mem::size_of::<PVOID>(), 1, mode)?;
        probe_user_buffer_write(SectionSize.cast(), core::mem::size_of::<SIZE_T>(), 1, mode)?;
        map_file(path)
    });
    let (base, size) = match mapped {
        Ok(view) => view,
        Err(status) => return status,
    };
    let stored = write_user(SectionPointer.cast(), (base as usize).to_ne_bytes(), mode)
        .and_then(|()| write_user(SectionSize.cast(), (size as usize).to_ne_bytes(), mode));
    if let Err(status) = stored {
        ZwUnmapViewOfSection(NtCurrentProcess(), base);
        return status;
    }
    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn NtInitializeNlsFiles(
    BaseAddress: *mut PVOID,
    DefaultLocaleId: *mut LCID,
    DefaultCasingTableSize: *mut _LARGE_INTEGER,
) -> NTSTATUS {
    let BaseAddress = opaque_ptr(BaseAddress);
    let DefaultLocaleId = opaque_ptr(DefaultLocaleId);
    let DefaultCasingTableSize = opaque_ptr(DefaultCasingTableSize);
    let mode = KeGetPreviousMode();
    if mode == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    let mapped = probe_user_buffer_write(BaseAddress.cast(), core::mem::size_of::<PVOID>(), 1, mode)
        .and_then(|()| probe_user_buffer_write(DefaultLocaleId.cast(), core::mem::size_of::<LCID>(), 1, mode))
        .and_then(|()| {
            probe_user_buffer_write(DefaultCasingTableSize.cast(), core::mem::size_of::<_LARGE_INTEGER>(), 1, mode)
        })
        .and_then(|()| map_file(Path::new("locale.nls")));
    let (base, _) = match mapped {
        Ok(view) => view,
        Err(status) => return status,
    };
    // The view is in the caller's address space, where another thread can unmap it.
    let stored = probe_read_user((base as *const ULONG).add(4), mode).and_then(|offset| {
        write_user(BaseAddress.cast(), (base as usize).to_ne_bytes(), mode)?;
        write_user(DefaultLocaleId.cast(), crate::locale::PsDefaultSystemLocaleId.to_ne_bytes(), mode)?;
        write_user(DefaultCasingTableSize.cast(), i64::from(offset).to_ne_bytes(), mode)
    });
    if let Err(status) = stored {
        ZwUnmapViewOfSection(NtCurrentProcess(), base);
        return status;
    }
    STATUS_SUCCESS
}
