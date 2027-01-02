//! A file is unpacked under a temporary name in its own folder and gets its real name once it's complete. Until
//! then a file that already has that name stays as it is, and it does when the unpacking fails.

use core::ffi::c_void;
use core::ptr::null_mut;

const MAX_PATH: usize = 260;
const ERROR_FILENAME_EXCED_RANGE: u32 = 206;
const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_PATH_NOT_FOUND: u32 = 3;
const MOVEFILE_REPLACE_EXISTING: u32 = 1;
const GENERIC_WRITE: u32 = 0x4000_0000;
const DELETE: u32 = 0x0001_0000;
const SHARE_ALL: u32 = 7;
const OPEN_EXISTING: u32 = 3;
const INVALID_HANDLE_VALUE: isize = -1;

unsafe extern "system" {
    fn GetTempFileNameW(folder: *const u16, prefix: *const u16, unique: u32, name: *mut u16)
        -> u32;
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    fn DeleteFileW(name: *const u16) -> i32;
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *mut c_void,
        disposition: u32,
        flags: u32,
        template: *mut c_void,
    ) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetLastError() -> u32;
}

/// The temporary file. [`finish`](Pending::finish) or [`discard`](Pending::discard) it once it's closed.
pub struct Pending {
    path: [u16; MAX_PATH],
}

impl Pending {
    /// An empty file in the folder of `target`, or the error code. It fails at once if a file that is already
    /// there can't be replaced, because it's read-only or in use.
    ///
    /// # Safety
    /// `target` is a path that ends with a NUL.
    pub unsafe fn new(target: *const u16) -> Result<Pending, u32> {
        let mut folder = [0u16; MAX_PATH];
        let mut length = 0; // of the folder with its separator
        let mut i = 0;
        // SAFETY: every character up to the NUL can be read
        unsafe {
            while *target.add(i) != 0 {
                let c = *target.add(i);
                *folder.get_mut(i).ok_or(ERROR_FILENAME_EXCED_RANGE)? = c;
                i += 1;
                if c == u16::from(b'\\') || c == u16::from(b'/') {
                    length = i;
                }
            }
        }
        if length == 0 {
            folder[0] = u16::from(b'.');
            length = 1;
        }
        *folder.get_mut(length).ok_or(ERROR_FILENAME_EXCED_RANGE)? = 0;
        // SAFETY: the path ends with a NUL, and the handle is closed once
        unsafe {
            let old = CreateFileW(
                target,
                GENERIC_WRITE | DELETE,
                SHARE_ALL,
                null_mut(),
                OPEN_EXISTING,
                0,
                null_mut(),
            );
            if old as isize != INVALID_HANDLE_VALUE {
                CloseHandle(old);
            } else {
                match GetLastError() {
                    ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => {}
                    error => return Err(error),
                }
            }
        }
        let prefix = [b'u', b'n', b'p', 0].map(u16::from);
        let mut pending = Pending {
            path: [0; MAX_PATH],
        };
        // SAFETY: both strings end with a NUL, and the path has room for MAX_PATH characters
        unsafe {
            if GetTempFileNameW(
                folder.as_ptr(),
                prefix.as_ptr(),
                0,
                pending.path.as_mut_ptr(),
            ) == 0
            {
                return Err(GetLastError());
            }
        }
        Ok(pending)
    }

    /// The temporary name, with a NUL.
    pub fn path(&self) -> &[u16; MAX_PATH] {
        &self.path
    }

    /// Gives the file its real name, in place of a file that had it. If that isn't possible the temporary file
    /// goes, and the result is the error code.
    ///
    /// # Safety
    /// `target` is a path that ends with a NUL.
    pub unsafe fn finish(self, target: *const u16) -> Result<(), u32> {
        // SAFETY: both paths end with a NUL
        let error = unsafe {
            if MoveFileExW(self.path.as_ptr(), target, MOVEFILE_REPLACE_EXISTING) != 0 {
                return Ok(());
            }
            GetLastError()
        };
        self.discard();
        Err(error)
    }

    pub fn discard(self) {
        // SAFETY: the path ends with a NUL
        unsafe { DeleteFileW(self.path.as_ptr()) };
    }
}
