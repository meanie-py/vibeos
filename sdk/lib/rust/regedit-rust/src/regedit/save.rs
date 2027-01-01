//! Export files are written whole or not at all (see the safe-save crate). The C writes straight
//! over the old file and doesn't look at errors.
use crate::prelude::*;

extern "C" {
    fn fflush(file: *mut FILE) -> i32;
    fn ferror(file: *mut FILE) -> i32;
}

/// What went wrong isn't shown, only that it did.
const FAILED: u32 = 29; // ERROR_WRITE_FAULT

/// The file can be written but not replaced: may the export go straight over the old one? Without
/// an `owner` there is nobody to ask. That is `regedit /e`, which overwrites without a question.
unsafe fn may_write_over(owner: HWND, name: LPCWSTR) -> bool {
    if owner.is_null() {
        return true;
    }
    let mut title: [WCHAR; 128] = [0; 128];
    let mut format: [WCHAR; 512] = [0; 512];
    let mut message: [WCHAR; 1025] = [0; 1025]; // the most that wsprintfW writes
    LoadStringW(hInst, IDS_APP_TITLE, title.as_mut_ptr(), title.len() as i32);
    LoadStringW(
        hInst,
        IDS_EXPORT_WRITEOVER,
        format.as_mut_ptr(),
        format.len() as i32,
    );
    wsprintfW(message.as_mut_ptr(), format.as_ptr(), name);
    MessageBoxW(
        owner,
        message.as_ptr(),
        title.as_ptr(),
        MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
    ) as u32
        == IDYES
}

/// Saves what `body` writes as the file `name`. `body` may run twice. False if there is no such
/// file now; a "no" from the user counts as done.
pub unsafe fn save_stream(
    name: LPCWSTR,
    owner: HWND,
    mut body: impl FnMut(*mut FILE) -> bool,
) -> bool {
    let write = |path: &[u16]| {
        let mode = [u16::from(b'w'), u16::from(b'b'), 0];
        let file: *mut FILE = _wfopen(path.as_ptr(), mode.as_ptr()).cast();
        if file.is_null() {
            return Err(FAILED);
        }
        let complete = body(file) && fflush(file) == 0 && ferror(file) == 0;
        if fclose(file) == 0 && complete {
            Ok(())
        } else {
            Err(FAILED)
        }
    };
    let target = core::slice::from_raw_parts(name, lstrlenW(name) as usize);
    !matches!(
        safe_save::save(target, write, || may_write_over(owner, name)),
        safe_save::Outcome::Failed(_)
    )
}

/// Saves `key` as the hive file `name`. RegSaveKeyW only takes a name that is free, so the
/// temporary file is removed first, and an old file that can't be replaced stays.
pub unsafe fn save_hive(key: HKEY, name: LPCWSTR) -> u32 {
    let write = |path: &[u16]| {
        if DeleteFileW(path.as_ptr()) == 0 {
            return Err(GetLastError());
        }
        match RegSaveKeyW(key, path.as_ptr(), core::ptr::null_mut()) as u32 {
            ERROR_SUCCESS => Ok(()),
            error => Err(error),
        }
    };
    let target = core::slice::from_raw_parts(name, lstrlenW(name) as usize);
    match safe_save::save(target, write, || false) {
        safe_save::Outcome::Saved => ERROR_SUCCESS,
        safe_save::Outcome::Declined => ERROR_ACCESS_DENIED,
        safe_save::Outcome::Failed(error) => error,
    }
}
