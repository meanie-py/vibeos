//! Export files are written whole or not at all (see the safe-save crate). The C writes straight
//! over the old file and doesn't look at errors.
use crate::prelude::*;

extern "C" {
    fn fflush(file: *mut FILE) -> i32;
    fn ferror(file: *mut FILE) -> i32;
}

/// What went wrong isn't shown, only that it did.
const FAILED: u32 = 29; // ERROR_WRITE_FAULT

/// Saves `head` and what `body` writes as the file `name`, or sends it to the standard output if
/// that is "-". `body` may run twice. False if there is no such file now; a "no" from the user
/// counts as done. Without an `owner` there is nobody to ask: that is `regedit /e`, which
/// overwrites without a question.
pub unsafe fn save_stream(
    name: LPCWSTR,
    owner: HWND,
    head: &[u8],
    mut body: impl FnMut(*mut FILE) -> bool,
) -> bool {
    let mut complete = |file: *mut FILE| {
        fwrite(head.as_ptr().cast(), 1, head.len() as size_t, file.cast());
        let done = body(file) && fflush(file) == 0 && ferror(file) == 0;
        fclose(file) == 0 && done
    };
    let target = core::slice::from_raw_parts(name, lstrlenW(name) as usize);
    if target == [u16::from(b'-')] {
        let file = (__iob_func() as *mut FILE).offset(1);
        _setmode(_fileno(file.cast()), _O_BINARY as i32);
        return complete(file);
    }
    let write = |path: &[u16]| {
        let mode = [u16::from(b'w'), u16::from(b'b'), 0];
        let file: *mut FILE = _wfopen(path.as_ptr(), mode.as_ptr()).cast();
        if !file.is_null() && complete(file) {
            Ok(())
        } else {
            Err(FAILED)
        }
    };
    let ask = || {
        owner.is_null()
            || safe_save::ask_to_write_over(
                owner.cast(),
                IDS_APP_TITLE,
                IDS_EXPORT_WRITEOVER,
                target,
            )
    };
    let failed = matches!(
        safe_save::save(target, write, ask),
        safe_save::Outcome::Failed(_)
    );
    // With an owner the caller shows the error. The C shows it twice then.
    if failed && owner.is_null() {
        output_message(STRING_CANNOT_OPEN_FILE, name);
    }
    !failed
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
