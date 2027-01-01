//! Replaces a file only once the new one is complete, for the programs that save documents.
//!
//! ```text
//! let save = SafeSave::begin(target)?;   // nothing has been touched if this fails
//! write everything to save.path(), and close it
//! save.commit()?;                        // the target is the new file now
//! ```
//!
//! The data goes to a temporary file in the target's folder, which `commit` moves over the target.
//! Until then the target keeps its old content. Dropping a `SafeSave` without `commit`, or a
//! `commit` that fails, removes the temporary file.
//!
//! * `begin` first opens the target for writing, so a file that a plain save could not write
//!   (read-only, no permission, in use) is refused here too: a move alone would only need rights
//!   on the folder.
//! * If the target can be written but not replaced, the error is `Error::CannotReplace`, and the
//!   caller must ask before it writes over the target directly. `begin` finds a folder that
//!   takes no new file, and a target held open without allowing its removal. Windows doesn't
//!   replace a target that is open at all, which only shows at `commit`.
//! * A full disk is a refusal, not a case for writing directly: that would lose the old content.
//! * A link stays a link: the file it leads to is replaced.
//! * The new file belongs to whoever saves it. It gets the old one's access list, creation time, and hidden, system and not-indexed
//!   attributes, and is marked for archiving like any file that was written. **Not kept:** other hard links to the old file (they keep the old
//!   content), named streams, extended attributes, compression and encryption.
//! * A device such as NUL has nothing to protect; it is written directly.
//!
//! `replace` is the only step that touches the target. It uses MoveFileExW and relies on the file
//! system carrying out a replacing rename itself, as every one in the tree does. ReplaceFileW
//! would be better, because Windows' also replaces a target that others have open and share for
//! deletion. Ours empties the old file before it has the new one in place; switch over once
//! that is repaired and tools/payloads/safesave passes with it.
#![no_std]

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{null, null_mut};

mod name;

/// Longest path handled, in UTF-16 units with the terminating zero.
pub const MAX_CHARS: usize = 1024;

type Handle = *mut c_void;
type Path = [u16; MAX_CHARS];

const INVALID_HANDLE: Handle = usize::MAX as Handle;
const GENERIC_WRITE: u32 = 0x4000_0000;
const DELETE: u32 = 0x1_0000;
const READ_CONTROL: u32 = 0x2_0000;
const WRITE_DAC: u32 = 0x4_0000;
const FILE_SHARE_READ: u32 = 1;
const OPEN_ALWAYS: u32 = 4;
const SHARE_ALL: u32 = 7;
const CREATE_NEW: u32 = 1;
const OPEN_EXISTING: u32 = 3;
const FILE_TYPE_DISK: u32 = 1;
const ATTRIBUTE_NORMAL: u32 = 0x80;
const ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const NO_ATTRIBUTES: u32 = u32::MAX;
/// Hidden, system, not indexed.
const KEPT_ATTRIBUTES: u32 = 0x2 | 0x4 | 0x2000;
const ATTRIBUTE_ARCHIVE: u32 = 0x20;
const MOVEFILE_REPLACE_EXISTING: u32 = 1;
const DACL_SECURITY_INFORMATION: u32 = 4;
const SE_DACL_AUTO_INHERIT_REQ: u16 = 0x100;
const SE_DACL_AUTO_INHERITED: u16 = 0x400;

const ERROR_INVALID_FUNCTION: u32 = 1;
const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_SHARING_VIOLATION: u32 = 32;
const ERROR_NOT_SUPPORTED: u32 = 50;
const ERROR_FILE_EXISTS: u32 = 80;
const ERROR_DISK_FULL: u32 = 112;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const ERROR_INVALID_NAME: u32 = 123;
const ERROR_ALREADY_EXISTS: u32 = 183;
const ERROR_FILENAME_EXCED_RANGE: u32 = 206;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    low: u32,
    high: u32,
}

/// BY_HANDLE_FILE_INFORMATION.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileInfo {
    attributes: u32,
    created: FileTime,
    accessed: FileTime,
    written: FileTime,
    volume: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}

extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *const c_void,
        disposition: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn DeleteFileW(name: *const u16) -> i32;
    fn FlushFileBuffers(file: Handle) -> i32;
    fn GetFileAttributesW(name: *const u16) -> u32;
    fn GetFileInformationByHandle(file: Handle, info: *mut FileInfo) -> i32;
    fn GetFileType(file: Handle) -> u32;
    fn GetFinalPathNameByHandleW(file: Handle, path: *mut u16, chars: u32, flags: u32) -> u32;
    fn GetFullPathNameW(name: *const u16, chars: u32, path: *mut u16, file: *mut *mut u16) -> u32;
    fn GetLastError() -> u32;
    fn GetProcessHeap() -> Handle;
    fn HeapAlloc(heap: Handle, flags: u32, bytes: usize) -> *mut c_void;
    fn HeapFree(heap: Handle, flags: u32, memory: *mut c_void) -> i32;
    fn SetEndOfFile(file: Handle) -> i32;
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    fn SetFileAttributesW(name: *const u16, attributes: u32) -> i32;
    fn SetFileTime(
        file: Handle,
        created: *const FileTime,
        accessed: *const FileTime,
        written: *const FileTime,
    ) -> i32;
    fn Sleep(ms: u32);
    // advapi32
    fn GetKernelObjectSecurity(
        h: Handle,
        what: u32,
        sd: *mut c_void,
        len: u32,
        need: *mut u32,
    ) -> i32;
    fn SetKernelObjectSecurity(h: Handle, what: u32, sd: *mut c_void) -> i32;
    fn GetSecurityDescriptorControl(sd: *mut c_void, control: *mut u16, revision: *mut u32) -> i32;
    fn SetSecurityDescriptorControl(sd: *mut c_void, mask: u16, bits: u16) -> i32;
    /// RtlGenRandom.
    fn SystemFunction036(buffer: *mut c_void, bytes: u32) -> u8;
}

/// Why there is no new file. Each carries a Win32 error code, and the target is as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file can't be saved here.
    Refused(u32),
    /// The target can be written, but no new file can take its place.
    CannotReplace(u32),
}

/// What became of a `save`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Saved,
    /// Only writing over the old file would have worked, and the user didn't want that.
    Declined,
    /// A Win32 error code. The old file is as it was, unless the user agreed to write over it.
    Failed(u32),
}

/// A whole save. `write` puts everything into the file it is given (the path ends in a zero, and
/// the file may exist) and closes it. It runs again, on `target` itself, if no new file can take the
/// target's place and `may_write_over` says yes: ask the user there.
pub fn save(
    target: &[u16],
    mut write: impl FnMut(&[u16]) -> Result<(), u32>,
    may_write_over: impl FnOnce() -> bool,
) -> Outcome {
    let result = SafeSave::begin(target).and_then(|save| {
        write(save.path()).map_err(Error::Refused)?;
        save.commit()
    });
    let result = match result {
        Ok(()) => Ok(()),
        Err(Error::Refused(error)) => Err(error),
        Err(Error::CannotReplace(_)) if !may_write_over() => return Outcome::Declined,
        Err(Error::CannotReplace(_)) => match name::terminated(target) {
            Some(path) => write(&path),
            None => Err(ERROR_FILENAME_EXCED_RANGE),
        },
    };
    match result {
        Ok(()) => Outcome::Saved,
        Err(error) => Outcome::Failed(error),
    }
}

/// Opens the file `path` for `write`, and cuts it off where `write` stopped. For use in the
/// `write` of `save`. Files that are hidden or system files can be written too.
pub fn write_file(path: &[u16], write: impl FnOnce(Handle) -> Result<(), u32>) -> Result<(), u32> {
    let path = name::terminated(path).ok_or(ERROR_FILENAME_EXCED_RANGE)?;
    let file = File::open_shared(&path, GENERIC_WRITE, OPEN_ALWAYS, FILE_SHARE_READ)?;
    write(file.0)?;
    let cut = check(unsafe { SetEndOfFile(file.0) });
    // A device has no end to set.
    if cut.is_err() && file.is_on_disk() {
        return cut;
    }
    file.close()
}

/// Asks the user whether the new contents may go straight over the old file, after
/// `Error::CannotReplace`. `title` and `text` are numbers of strings in the program itself; "%s" in
/// the text stands for the file. Title 0 is the owner's own title. No is the default.
pub fn ask_to_write_over(owner: Handle, title: u32, text: u32, file: &[u16]) -> bool {
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Handle;
        fn LoadStringW(module: Handle, id: u32, to: *mut u16, chars: i32) -> i32;
        fn GetWindowTextW(window: Handle, to: *mut u16, chars: i32) -> i32;
        fn MessageBoxW(owner: Handle, text: *const u16, title: *const u16, flags: u32) -> i32;
    }
    const YESNO_WARNING_DEFAULT_NO: u32 = 0x4 | 0x30 | 0x100;
    const IDYES: i32 = 6;
    let mut strings = [[0u16; 512]; 2];
    let mut message = [0u16; 2048];
    unsafe {
        let program = GetModuleHandleW(null());
        for (id, to) in [title, text].into_iter().zip(&mut strings) {
            LoadStringW(program, id, to.as_mut_ptr(), to.len() as i32);
        }
        if title == 0 {
            GetWindowTextW(owner, strings[0].as_mut_ptr(), strings[0].len() as i32);
        }
        name::insert(&strings[1], file, &mut message);
        MessageBoxW(
            owner,
            message.as_ptr(),
            strings[0].as_ptr(),
            YESNO_WARNING_DEFAULT_NO,
        ) == IDYES
    }
}

fn last_error() -> u32 {
    unsafe { GetLastError() }
}

fn attributes_of(path: &Path) -> u32 {
    unsafe { GetFileAttributesW(path.as_ptr()) }
}

fn check(ok: i32) -> Result<(), u32> {
    if ok != 0 {
        Ok(())
    } else {
        Err(last_error())
    }
}

/// An open file, closed when dropped.
struct File(Handle);

impl File {
    /// `path` ends in a zero, as every `Path` does.
    fn open(path: &Path, access: u32, disposition: u32) -> Result<File, u32> {
        File::open_shared(path, access, disposition, SHARE_ALL)
    }

    fn open_shared(path: &Path, access: u32, disposition: u32, share: u32) -> Result<File, u32> {
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
                access,
                share,
                null(),
                disposition,
                ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE {
            Err(last_error())
        } else {
            Ok(File(handle))
        }
    }

    /// Not a device or a pipe.
    fn is_on_disk(&self) -> bool {
        unsafe { GetFileType(self.0) == FILE_TYPE_DISK }
    }

    /// Close it and say whether that worked: a network file system may only report a failed
    /// write here.
    fn close(self) -> Result<(), u32> {
        let handle = self.0;
        core::mem::forget(self);
        check(unsafe { CloseHandle(handle) })
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// A file's access list as a self-relative security descriptor on the process heap.
struct AccessList(*mut c_void);

impl AccessList {
    /// None if the file system has none.
    fn of(file: &File) -> Result<Option<AccessList>, u32> {
        let mut need = 0u32;
        let first = unsafe {
            GetKernelObjectSecurity(file.0, DACL_SECURITY_INFORMATION, null_mut(), 0, &mut need)
        };
        if first != 0 {
            return Ok(None);
        }
        match last_error() {
            ERROR_INSUFFICIENT_BUFFER => {}
            ERROR_INVALID_FUNCTION | ERROR_NOT_SUPPORTED => return Ok(None),
            error => return Err(error),
        }
        let list = AccessList(unsafe { HeapAlloc(GetProcessHeap(), 0, need as usize) });
        if list.0.is_null() {
            return Err(8); // ERROR_NOT_ENOUGH_MEMORY
        }
        check(unsafe {
            GetKernelObjectSecurity(file.0, DACL_SECURITY_INFORMATION, list.0, need, &mut need)
        })?;
        // Setting a descriptor drops "auto-inherited" unless it is asked for.
        let (mut control, mut revision) = (0u16, 0u32);
        unsafe {
            if GetSecurityDescriptorControl(list.0, &mut control, &mut revision) != 0
                && control & SE_DACL_AUTO_INHERITED != 0
            {
                SetSecurityDescriptorControl(
                    list.0,
                    SE_DACL_AUTO_INHERIT_REQ,
                    SE_DACL_AUTO_INHERIT_REQ,
                );
            }
        }
        Ok(Some(list))
    }

    fn set(&self, file: &File) -> Result<(), u32> {
        check(unsafe { SetKernelObjectSecurity(file.0, DACL_SECURITY_INFORMATION, self.0) })
    }
}

impl Drop for AccessList {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { HeapFree(GetProcessHeap(), 0, self.0) };
        }
    }
}

/// What the new file takes over from the old one.
struct Old {
    attributes: u32,
    created: FileTime,
}

enum Kind {
    /// A device: `temp` is the device itself, and there is nothing to commit.
    Direct,
    /// No file had this name.
    New,
    Replace(Old),
}

/// A save in progress.
pub struct SafeSave {
    target: Path,
    temp: Path,
    kind: Kind,
    /// The temporary file is there and must go unless `commit` succeeds.
    pending: bool,
}

impl SafeSave {
    /// Start saving to `target` (UTF-16, up to the first zero or the end).
    pub fn begin(target: &[u16]) -> Result<SafeSave, Error> {
        let given = name::terminated(target).ok_or(Error::Refused(ERROR_FILENAME_EXCED_RANGE))?;
        let mut path = full_path(&given).map_err(Error::Refused)?;

        let old = match File::open(&path, GENERIC_WRITE | READ_CONTROL | DELETE, OPEN_EXISTING) {
            Ok(file) => file,
            Err(ERROR_FILE_NOT_FOUND) => {
                // A link to a file that isn't there has attributes of its own.
                if attributes_of(&path) != NO_ATTRIBUTES {
                    return Err(Error::Refused(ERROR_FILE_NOT_FOUND));
                }
                let (temp, _) = create_temp(&path).map_err(Error::Refused)?;
                return Ok(SafeSave {
                    target: path,
                    temp,
                    kind: Kind::New,
                    pending: true,
                });
            }
            Err(error) => {
                return Err(match File::open(&path, GENERIC_WRITE, OPEN_EXISTING) {
                    Ok(_) => Error::CannotReplace(error),
                    Err(error) => Error::Refused(error),
                });
            }
        };

        if !old.is_on_disk() {
            return Ok(SafeSave {
                target: path,
                temp: path,
                kind: Kind::Direct,
                pending: false,
            });
        }

        // From here on the target can be written, so nothing below is a refusal of the target.
        let mut info = FileInfo::default();
        check(unsafe { GetFileInformationByHandle(old.0, &mut info) })
            .map_err(Error::CannotReplace)?;
        let attributes = attributes_of(&path);
        if attributes != NO_ATTRIBUTES && attributes & ATTRIBUTE_REPARSE_POINT != 0 {
            path = final_path(&old).map_err(Error::CannotReplace)?;
        }
        let access = AccessList::of(&old).map_err(Error::CannotReplace)?;

        let (temp, file) = create_temp(&path).map_err(|error| match error {
            ERROR_DISK_FULL => Error::Refused(error),
            _ => Error::CannotReplace(error),
        })?;
        let save = SafeSave {
            target: path,
            temp,
            kind: Kind::Replace(Old {
                attributes: info.attributes,
                created: info.created,
            }),
            pending: true,
        };
        // Before the first byte is in it, so nobody can read it who couldn't read the old one.
        if let Some(access) = access {
            access.set(&file).map_err(Error::CannotReplace)?;
        }
        Ok(save)
    }

    /// The file to write to, ending in a zero. It exists and is empty; a writer may create it
    /// again. It must be closed before `commit`.
    pub fn path(&self) -> &[u16] {
        &self.temp[..name::len(&self.temp) + 1]
    }

    /// Put the new file in the target's place. On an error the target is as it was and the
    /// temporary file is gone.
    pub fn commit(mut self) -> Result<(), Error> {
        let existed = matches!(self.kind, Kind::Replace(_));
        self.finish().map_err(Error::Refused)?;
        if self.pending {
            replace(&self.temp, &self.target, existed).map_err(|error| match error {
                ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION if existed => {
                    Error::CannotReplace(error)
                }
                _ => Error::Refused(error),
            })?;
            self.pending = false;
        }
        Ok(())
    }

    /// Get the temporary file ready: everything on the disk, and the old file's properties on it.
    fn finish(&self) -> Result<(), u32> {
        let old = match &self.kind {
            Kind::Direct => return Ok(()),
            Kind::New => None,
            Kind::Replace(old) => Some(old),
        };
        let file = File::open(&self.temp, GENERIC_WRITE, OPEN_EXISTING)?;
        if let Some(old) = old {
            check(unsafe { SetFileTime(file.0, &old.created, null(), null()) })?;
        }
        check(unsafe { FlushFileBuffers(file.0) })?;
        file.close()?;
        if let Some(old) = old {
            let attributes = old.attributes & KEPT_ATTRIBUTES | ATTRIBUTE_ARCHIVE;
            check(unsafe { SetFileAttributesW(self.temp.as_ptr(), attributes) })?;
        }
        Ok(())
    }
}

impl Drop for SafeSave {
    fn drop(&mut self) {
        if self.pending {
            unsafe { DeleteFileW(self.temp.as_ptr()) };
        }
    }
}

/// The step that changes the target. A name that was free at `begin` must still be free. Waits up
/// to half a second for a program that looks at the old file briefly, as scanners do.
fn replace(temp: &Path, target: &Path, existed: bool) -> Result<(), u32> {
    let flags = if existed {
        MOVEFILE_REPLACE_EXISTING
    } else {
        0
    };
    let mut tries = 0;
    loop {
        match check(unsafe { MoveFileExW(temp.as_ptr(), target.as_ptr(), flags) }) {
            Err(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION) if existed && tries < 10 => {
                tries += 1;
                unsafe { Sleep(50) };
            }
            result => return result,
        }
    }
}

fn full_path(given: &Path) -> Result<Path, u32> {
    let mut path: Path = [0; MAX_CHARS];
    match unsafe {
        GetFullPathNameW(
            given.as_ptr(),
            MAX_CHARS as u32,
            path.as_mut_ptr(),
            null_mut(),
        )
    } {
        0 => Err(last_error()),
        n if n as usize >= MAX_CHARS => Err(ERROR_FILENAME_EXCED_RANGE),
        _ => Ok(path),
    }
}

/// Where a link leads.
fn final_path(file: &File) -> Result<Path, u32> {
    let mut path: Path = [0; MAX_CHARS];
    match unsafe { GetFinalPathNameByHandleW(file.0, path.as_mut_ptr(), MAX_CHARS as u32, 0) } {
        0 => Err(last_error()),
        n if n as usize >= MAX_CHARS => Err(ERROR_FILENAME_EXCED_RANGE),
        _ => Ok(path),
    }
}

/// A new empty file in the folder of `target`.
fn create_temp(target: &Path) -> Result<(Path, File), u32> {
    let mut error = ERROR_ALREADY_EXISTS;
    for _ in 0..16 {
        let mut random = [0u8; size_of::<u32>()];
        if unsafe { SystemFunction036(random.as_mut_ptr().cast(), random.len() as u32) } == 0 {
            return Err(last_error());
        }
        let temp = name::sibling(target, u32::from_ne_bytes(random)).ok_or(ERROR_INVALID_NAME)?;
        match File::open(&temp, GENERIC_WRITE | WRITE_DAC, CREATE_NEW) {
            Ok(file) => return Ok((temp, file)),
            Err(e @ (ERROR_FILE_EXISTS | ERROR_ALREADY_EXISTS)) => error = e,
            Err(e) => return Err(e),
        }
    }
    Err(error)
}
