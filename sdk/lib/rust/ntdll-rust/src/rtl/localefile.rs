//! RtlGetLocaleFileMappingAddress: the process's one view of locale.nls (Wine's
//! dlls/ntdll/locale.c, upstream 71b2fa00c82). Wine fills the locale and the size only on the
//! call that maps the file; here every call does.
use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, Ordering};

type NTSTATUS = i32;

extern "system" {
    fn NtInitializeNlsFiles(base: *mut *mut c_void, locale: *mut u32, casing_table: *mut i64) -> NTSTATUS;
    fn NtUnmapViewOfSection(process: *mut c_void, base: *mut c_void) -> NTSTATUS;
    fn NtQueryDefaultLocale(user_profile: u8, locale: *mut u32) -> NTSTATUS;
}

/// NtCurrentProcess()
const CURRENT_PROCESS: *mut c_void = !0usize as *mut c_void;

static LOCALE_FILE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

#[no_mangle]
pub unsafe extern "system" fn RtlGetLocaleFileMappingAddress(
    base: *mut *mut c_void,
    locale: *mut u32,
    casing_table: *mut i64,
) -> NTSTATUS {
    let mut view = LOCALE_FILE.load(Ordering::Acquire);
    if view.is_null() {
        let (mut lcid, mut offset) = (0u32, 0i64);
        let status = NtInitializeNlsFiles(&mut view, &mut lcid, &mut offset);
        if status < 0 {
            return status;
        }
        if let Err(winner) =
            LOCALE_FILE.compare_exchange(core::ptr::null_mut(), view, Ordering::AcqRel, Ordering::Acquire)
        {
            NtUnmapViewOfSection(CURRENT_PROCESS, view);
            view = winner;
        }
    }
    let status = NtQueryDefaultLocale(0, locale);
    if status < 0 {
        return status;
    }
    // The header's fifth DWORD, as NtInitializeNlsFiles reports it.
    casing_table.write_unaligned(i64::from(*(view as *const u32).add(4)));
    *base = view;
    0
}
