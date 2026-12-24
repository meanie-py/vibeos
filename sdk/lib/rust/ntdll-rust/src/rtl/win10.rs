//! Small Rtl and Ldr exports newer than Windows Server 2003. What each returns was measured on
//! Windows 11 26300 (ntdll_apitest Win10Exports holds the cases).

use core::mem::{offset_of, size_of};
use core::ptr::null_mut;
use ntdll_sys::nt::*;

const fn status(code: u32) -> NTSTATUS {
    code as NTSTATUS
}
const SUCCESS: NTSTATUS = 0;
const INVALID_PARAMETER: NTSTATUS = status(0xC000_000D);
const BUFFER_TOO_SMALL: NTSTATUS = status(0xC000_0023);
const INVALID_IMAGE_FORMAT: NTSTATUS = status(0xC000_007B);
const SERVER_DISABLED: NTSTATUS = status(0xC000_0080);
const INVALID_PARAMETER_3: NTSTATUS = status(0xC000_00F1);
const INVALID_PARAMETER_4: NTSTATUS = status(0xC000_00F2);
const RESOURCE_LANG_NOT_FOUND: NTSTATUS = status(0xC000_0204);
const NOT_FOUND: NTSTATUS = status(0xC000_0225);

fn shared_user_data() -> *const _KUSER_SHARED_DATA {
    USER_SHARED_DATA as usize as *const _KUSER_SHARED_DATA
}

/// The Windows folder, as the kernel put it in the shared page.
#[no_mangle]
pub extern "system" fn RtlGetNtSystemRoot() -> PCWSTR {
    (shared_user_data() as usize + offset_of!(_KUSER_SHARED_DATA, NtSystemRoot)) as PCWSTR
}

/// Whether this edition allows several interactive sessions: SharedDataFlags bit
/// DbgMultiSessionSku, which our kernel leaves clear.
#[no_mangle]
pub extern "system" fn RtlIsMultiSessionSku() -> BOOLEAN {
    const MULTI_SESSION_SKU: u32 = 1 << 8;
    // Windows Server 2003's headers, which ours follow, call SharedDataFlags TraceLogging.
    const _: () = assert!(offset_of!(_KUSER_SHARED_DATA, TraceLogging) == 0x2F0);
    // SAFETY: the shared page is mapped, readable, in every process.
    let flags = unsafe { (&raw const (*shared_user_data()).TraceLogging).read_volatile() };
    (flags & MULTI_SESSION_SKU != 0) as BOOLEAN
}

/// Gives back the memory in the heaps' caches.
// EMPTY-BY-DESIGN: our heaps have no such caches (no low-fragmentation heap).
#[no_mangle]
pub extern "system" fn RtlFlushHeaps() {}

/// Ends the process: the other threads first, then the DLLs' detach calls.
#[no_mangle]
pub unsafe extern "system" fn RtlExitUserProcess(ExitStatus: NTSTATUS) -> ! {
    RtlAcquirePebLock();
    NtTerminateProcess(null_mut(), ExitStatus);
    LdrShutdownProcess();
    loop {
        NtTerminateProcess(-1isize as HANDLE, ExitStatus);
    }
}

/// Hands an exception to the error reporting service. There is none here, which Windows
/// answers with STATUS_SERVER_DISABLED when that service is turned off.
#[no_mangle]
pub extern "system" fn RtlReportException(
    _ExceptionRecord: PEXCEPTION_RECORD,
    _ContextRecord: PCONTEXT,
    Flags: ULONG,
) -> NTSTATUS {
    if Flags & !0x1F != 0 {
        INVALID_PARAMETER
    } else {
        SERVER_DISABLED
    }
}

/// `NTSTATUS RtlInitializeSidEx(PSID, PSID_IDENTIFIER_AUTHORITY, UCHAR Count, ...)`, cdecl with
/// Count subauthorities. Stable Rust cannot define a variadic function, so the entry makes a
/// pointer to the variable arguments and passes that on.
#[cfg(target_arch = "x86_64")]
#[no_mangle]
#[unsafe(naked)]
pub unsafe extern "C" fn RtlInitializeSidEx() {
    // The fourth argument goes to its home slot, right below the ones on the stack.
    core::arch::naked_asm!(
        "mov [rsp + 32], r9",
        "lea r9, [rsp + 32]",
        "jmp {f}",
        f = sym initialize_sid,
    )
}

#[cfg(target_arch = "x86")]
#[no_mangle]
#[unsafe(naked)]
pub unsafe extern "C" fn RtlInitializeSidEx() {
    core::arch::naked_asm!(
        "lea eax, [esp + 16]",
        "push eax",
        "push dword ptr [esp + 16]",
        "push dword ptr [esp + 16]",
        "push dword ptr [esp + 16]",
        "call {f}",
        "add esp, 16",
        "ret",
        f = sym initialize_sid,
    )
}

#[cfg(target_arch = "aarch64")]
#[no_mangle]
#[unsafe(naked)]
pub unsafe extern "C" fn RtlInitializeSidEx() {
    // x3-x7 are saved right below the arguments on the stack.
    core::arch::naked_asm!(
        "sub sp, sp, #64",
        "stp x29, x30, [sp]",
        "mov x29, sp",
        "str x3, [sp, #24]",
        "stp x4, x5, [sp, #32]",
        "stp x6, x7, [sp, #48]",
        "add x3, sp, #24",
        "bl {f}",
        "ldp x29, x30, [sp]",
        "add sp, sp, #64",
        "ret",
        f = sym initialize_sid,
    )
}

/// `args`: `count` pointer-sized slots with a ULONG in each.
unsafe extern "C" fn initialize_sid(
    sid: *mut u8,
    authority: *const [u8; 6],
    count: u8,
    args: *const usize,
) -> NTSTATUS {
    const SID_MAX_SUB_AUTHORITIES: u8 = 15;
    if count > SID_MAX_SUB_AUTHORITIES {
        return INVALID_PARAMETER;
    }
    sid.write(1); // SID_REVISION
    sid.add(1).write(count);
    (sid.add(2) as *mut [u8; 6]).write_unaligned(*authority);
    for i in 0..count as usize {
        (sid.add(8 + 4 * i) as *mut u32).write_unaligned(args.add(i).read() as u32);
    }
    SUCCESS
}

/// Names of the device family and form factor. The sizes are in bytes, and always come back as
/// the ones needed.
#[no_mangle]
pub unsafe extern "system" fn RtlConvertDeviceFamilyInfoToString(
    DeviceFamilySize: *mut ULONG,
    DeviceFormSize: *mut ULONG,
    DeviceFamily: PWSTR,
    DeviceForm: PWSTR,
) -> NTSTATUS {
    const FAMILY: &[u8] = b"Windows.Desktop\0";
    const FORM: &[u8] = b"Unknown\0";
    let (family_size, form_size) = (2 * FAMILY.len() as ULONG, 2 * FORM.len() as ULONG);
    let fits = *DeviceFamilySize >= family_size && *DeviceFormSize >= form_size;
    DeviceFamilySize.write(family_size);
    DeviceFormSize.write(form_size);
    if !fits {
        return BUFFER_TOO_SMALL;
    }
    for (text, out) in [(FAMILY, DeviceFamily), (FORM, DeviceForm)] {
        for (i, c) in text.iter().enumerate() {
            out.add(i).write(*c as u16);
        }
    }
    SUCCESS
}

/// The package a token belongs to. There are no packaged applications here, so a valid token
/// always answers STATUS_NOT_FOUND, with nothing written.
#[no_mangle]
pub unsafe extern "system" fn RtlQueryPackageIdentity(
    TokenObject: HANDLE,
    _PackageFullName: PWSTR,
    _PackageSize: *mut SIZE_T,
    _AppId: PWSTR,
    _AppIdSize: *mut SIZE_T,
    _Packaged: *mut BOOLEAN,
) -> NTSTATUS {
    // NtCurrentProcessToken, NtCurrentThreadToken, NtCurrentThreadEffectiveToken: the kernel
    // does not know these handles yet.
    if (-6..=-4).contains(&(TokenObject as isize)) {
        return NOT_FOUND;
    }
    let mut token_type = 0u32;
    let mut length = 0;
    let result = NtQueryInformationToken(
        TokenObject,
        _TOKEN_INFORMATION_CLASS_TokenType,
        &mut token_type as *mut u32 as PVOID,
        size_of::<u32>() as ULONG,
        &mut length,
    );
    if result < 0 {
        result
    } else {
        NOT_FOUND
    }
}

/// Finds a resource, and says in which language. `ResIds`: type, name, language; language 0
/// takes the best match, any other only itself.
#[no_mangle]
pub unsafe extern "system" fn LdrResSearchResource(
    File: PVOID,
    ResIds: *const ULONG_PTR,
    ResIdCount: ULONG,
    Flags: ULONG,
    Resource: *mut PVOID,
    Size: *mut ULONG_PTR,
    FoundLanguage: PWSTR,
    FoundLanguageLength: *mut ULONG,
) -> NTSTATUS {
    // These change nothing on Windows for a module it has loaded. The others (.mui files, a
    // mapping of the caller's) are refused.
    const ACCEPTED: ULONG = 0x5_71B0;
    if File.is_null() || ResIds.is_null() {
        return INVALID_PARAMETER;
    }
    match ResIdCount {
        3 => {}
        4 => return INVALID_PARAMETER_4,
        _ => return INVALID_PARAMETER_3,
    }
    if Flags & !ACCEPTED != 0 {
        return INVALID_PARAMETER_4;
    }
    if RtlImageNtHeader((File as usize & !3) as PVOID).is_null() {
        return INVALID_IMAGE_FORMAT;
    }

    let mut info: LDR_RESOURCE_INFO = core::mem::zeroed();
    info.Type = *ResIds;
    info.Name = *ResIds.add(1);
    info.Language = *ResIds.add(2);
    let mut directory: PIMAGE_RESOURCE_DIRECTORY = null_mut();
    let mut entry: PIMAGE_RESOURCE_DATA_ENTRY = null_mut();
    let mut result = LdrFindResourceDirectory_U(File, &mut info, 2, &mut directory);
    if result >= 0 {
        result = LdrFindResource_U(File, &mut info, 3, &mut entry);
    }
    if result < 0 {
        return result;
    }
    let Some(language) = language_of(File, directory, entry) else {
        return RESOURCE_LANG_NOT_FOUND;
    };
    if info.Language != 0 && language as ULONG_PTR != info.Language {
        return RESOURCE_LANG_NOT_FOUND;
    }

    let mut data: PVOID = null_mut();
    let mut size: ULONG = 0;
    result = LdrAccessResource(File, entry, &mut data, &mut size);
    if result < 0 {
        return result;
    }
    if !Resource.is_null() {
        Resource.write(data);
    }
    if !Size.is_null() {
        Size.write(size as ULONG_PTR);
    }
    if !FoundLanguageLength.is_null() {
        return write_language(language, FoundLanguage, FoundLanguageLength);
    }
    SUCCESS
}

/// The language id under which `directory` lists `entry`.
unsafe fn language_of(
    module: PVOID,
    directory: PIMAGE_RESOURCE_DIRECTORY,
    entry: PIMAGE_RESOURCE_DATA_ENTRY,
) -> Option<u16> {
    let mut length = 0;
    let root = RtlImageDirectoryEntryToData(module, 1, 2, &mut length) as usize;
    let count =
        (*directory).NumberOfNamedEntries as usize + (*directory).NumberOfIdEntries as usize;
    // An entry is two ULONGs: the id, and the offset of its data entry from the root.
    let entries = directory.add(1) as *const [u32; 2];
    (0..count)
        .map(|i| entries.add(i).read_unaligned())
        .find(|e| root + e[1] as usize == entry as usize)
        .map(|e| e[0] as u16)
}

/// Writes the name of `language` with its terminator; `length` counts characters.
unsafe fn write_language(language: u16, buffer: PWSTR, length: *mut ULONG) -> NTSTATUS {
    const RTL_LOCALE_ALLOW_NEUTRAL_NAMES: ULONG = 2;
    let mut text = [0u16; 85];
    let mut name = UNICODE_STRING {
        Length: 0,
        MaximumLength: size_of::<[u16; 85]>() as u16,
        Buffer: text.as_mut_ptr(),
    };
    if language != 0 {
        let result = RtlLcidToLocaleName(
            language as ULONG,
            &mut name,
            RTL_LOCALE_ALLOW_NEUTRAL_NAMES,
            0,
        );
        if result < 0 {
            return result;
        }
    }
    let needed = name.Length as usize / 2 + 1;
    let room = *length as usize;
    length.write(needed as ULONG);
    if buffer.is_null() || room < needed {
        return BUFFER_TOO_SMALL;
    }
    for (i, c) in text[..needed - 1].iter().enumerate() {
        buffer.add(i).write(*c);
    }
    buffer.add(needed - 1).write(0);
    SUCCESS
}

extern "system" {
    fn RtlLcidToLocaleName(
        lcid: ULONG,
        name: *mut UNICODE_STRING,
        flags: ULONG,
        allocate: BOOLEAN,
    ) -> NTSTATUS;
}
