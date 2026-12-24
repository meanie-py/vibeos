//! Replaces the path of a 32-bit program's file call by the one `fs_redirect` finds for it, and
//! widens the structures that name a file's new path.

use core::ptr::{addr_of_mut, null_mut};
use core::slice::from_raw_parts;
use core::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

use super::fs_redirect::{below, target, BACKSLASH};
use super::wow64::Wow64pTlsSlots;
use super::wow64_manual::{
    Wow64pIoctlAlloc, Wow64pIoctlFree, WOW64_IO_STATUS_BLOCK64_M, WOW64_OBJECT_ATTRIBUTES64_M,
    WOW64_UNICODE_STRING64_M,
};
use crate::prelude::*;

const DOS_PREFIX: [u16; 4] = [BACKSLASH, b'?' as u16, b'?' as u16, BACKSLASH];

/// Characters on the process heap.
struct Text {
    at: *mut u16,
    len: usize,
}

impl Text {
    fn new(len: usize) -> Option<Self> {
        // SAFETY: a plain allocation, zeroed.
        let at = unsafe { Wow64pIoctlAlloc((len * 2) as SIZE_T) } as *mut u16;
        (!at.is_null()).then_some(Self { at, len })
    }

    fn chars(&self) -> &[u16] {
        // SAFETY: `at` holds `len` initialized characters, ours alone.
        unsafe { from_raw_parts(self.at, self.len) }
    }

    fn collect(chars: impl Iterator<Item = u16> + Clone) -> Option<Self> {
        let len = chars.clone().count();
        let text = Self::new(len)?;
        for (i, c) in chars.take(len).enumerate() {
            // SAFETY: `i` is below `len`.
            unsafe { *text.at.add(i) = c };
        }
        Some(text)
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        // SAFETY: from Wow64pIoctlAlloc, and freed only here.
        unsafe { Wow64pIoctlFree(self.at as PVOID) }
    }
}

/// `C:\Windows`, from the page the kernel shares with every process.
fn windows_folder() -> &'static [u16] {
    const NT_SYSTEM_ROOT: usize = 0x7FFE_0030;
    // SAFETY: KUSER_SHARED_DATA.NtSystemRoot is 260 characters, constant after boot.
    let root = unsafe { from_raw_parts(NT_SYSTEM_ROOT as *const u16, 260) };
    &root[..root.iter().position(|&c| c == 0).unwrap_or(root.len())]
}

/// The kernel's name of an open file, `\Device\HarddiskVolume1\Windows`.
fn object_name(file: HANDLE) -> Option<Text> {
    const OBJECT_NAME_INFORMATION: ULONG = 1;
    let mut size: ULONG = 0x200;
    for _ in 0..3 {
        let buffer = Text::new(size.div_ceil(2) as usize)?;
        // SAFETY: the kernel writes at most `size` bytes, a UNICODE_STRING and its characters,
        // into the buffer, which is that large.
        unsafe {
            let info = buffer.at as PVOID;
            let status = NtQueryObject(file, OBJECT_NAME_INFORMATION as _, info, size, &mut size);
            if status >= 0 {
                let name = &*(info as *const WOW64_UNICODE_STRING64_M);
                let chars = from_raw_parts(name.Buffer as usize as *const u16, usize::from(name.Length / 2));
                return Text::collect(chars.iter().copied());
            }
        }
    }
    None
}

/// The kernel's name of the Windows folder; asked once.
fn windows_object_name() -> Option<&'static [u16]> {
    static NAME: AtomicPtr<u16> = AtomicPtr::new(null_mut());
    static LEN: AtomicUsize = AtomicUsize::new(0);
    let known = NAME.load(Ordering::Acquire);
    if !known.is_null() {
        // SAFETY: published below, after its length, and never freed.
        return Some(unsafe { from_raw_parts(known, LEN.load(Ordering::Relaxed)) });
    }
    let windows = windows_folder();
    let path = Text::collect(DOS_PREFIX.into_iter().chain(windows.iter().copied()))?;
    let mut name = unicode_string(&path)?;
    let mut attributes = WOW64_OBJECT_ATTRIBUTES64_M {
        Length: size_of::<WOW64_OBJECT_ATTRIBUTES64_M>() as ULONG,
        __pad0: 0,
        RootDirectory: 0,
        ObjectName: addr_of_mut!(name) as u64,
        Attributes: 0x40, // OBJ_CASE_INSENSITIVE
        __pad1: 0,
        SecurityDescriptor: 0,
        SecurityQualityOfService: 0,
    };
    let mut iosb = WOW64_IO_STATUS_BLOCK64_M { Status: 0, Information: 0 };
    let mut folder: HANDLE = null_mut();
    const FILE_READ_ATTRIBUTES: ACCESS_MASK = 0x80;
    const SHARE_ALL: ULONG = 7;
    // SAFETY: every pointer is to a local; the handle is closed.
    let text = unsafe {
        let opened = NtOpenFile(
            &mut folder,
            FILE_READ_ATTRIBUTES,
            (addr_of_mut!(attributes) as PVOID).cast(),
            (addr_of_mut!(iosb) as PVOID).cast(),
            SHARE_ALL,
            0,
        );
        if opened < 0 {
            return None;
        }
        let text = object_name(folder);
        NtClose(folder);
        text?
    };
    // Every thread finds the same length, so a second one storing it changes nothing.
    LEN.store(text.len, Ordering::Relaxed);
    match NAME.compare_exchange(null_mut(), text.at, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => {
            let text = core::mem::ManuallyDrop::new(text);
            // SAFETY: published, so never freed.
            Some(unsafe { from_raw_parts(text.at, text.len) })
        }
        // SAFETY: as above; `text` is dropped.
        Err(first) => Some(unsafe { from_raw_parts(first, text.len) }),
    }
}

fn unicode_string(text: &Text) -> Option<WOW64_UNICODE_STRING64_M> {
    let bytes = u16::try_from(text.len * 2).ok()?;
    Some(WOW64_UNICODE_STRING64_M {
        Length: bytes,
        MaximumLength: bytes,
        __pad: 0,
        Buffer: text.at as u64,
    })
}

/// Whether this thread has redirection on: RtlWow64EnableFsRedirection's slot in the TEB64.
fn enabled() -> bool {
    const WOW64_TLS_FILESYSREDIR: usize = 8;
    // SAFETY: the slots are in this thread's own TEB.
    unsafe { (*Wow64pTlsSlots().add(WOW64_TLS_FILESYSREDIR)).is_null() }
}

/// The name that replaced the guest's; it must outlive the system call.
pub(super) struct Redirection {
    _path: Text,
}

/// Points `attributes` at the file that the guest's path means. None: the path stays as it is.
///
/// # Safety
/// Both must come from `Wow64pMarshalOa`, so that `name`, if used, is a readable string.
pub(super) unsafe fn apply(
    attributes: &mut WOW64_OBJECT_ATTRIBUTES64_M,
    name: &mut WOW64_UNICODE_STRING64_M,
) -> Option<Redirection> {
    if attributes.ObjectName == 0 || name.Buffer == 0 || name.Length < 2 {
        return None;
    }
    let path = from_raw_parts(name.Buffer as usize as *const u16, usize::from(name.Length / 2));
    let windows = windows_folder();
    let whole;
    let inside = if attributes.RootDirectory == 0 {
        below(path.strip_prefix(&DOS_PREFIX)?, windows.iter().copied())?
    } else {
        let folder = object_name(attributes.RootDirectory as usize as HANDLE)?;
        let folder = below(folder.chars(), windows_object_name()?.iter().copied())?;
        let gap = (!folder.is_empty()).then_some(BACKSLASH);
        whole = Text::collect(folder.iter().copied().chain(gap).chain(path.iter().copied()))?;
        whole.chars()
    };
    let (place, rest) = target(inside, enabled())?;
    let gap = (!rest.is_empty()).then_some(BACKSLASH);
    let path = Text::collect(
        DOS_PREFIX
            .into_iter()
            .chain(windows.iter().copied())
            .chain([BACKSLASH])
            .chain(place.iter().map(|&c| c.into()))
            .chain(gap)
            .chain(rest.iter().copied()),
    )?;
    *name = unicode_string(&path)?;
    attributes.RootDirectory = 0;
    Some(Redirection { _path: path })
}

/// FILE_RENAME_INFORMATION and FILE_LINK_INFORMATION, which are alike, in the kernel's width.
pub(super) struct NewName {
    info: Text,
}

impl NewName {
    pub(super) fn bytes(&self) -> (PVOID, ULONG) {
        (self.info.at as PVOID, (self.info.len * 2) as ULONG)
    }
}

/// Widens a guest's FILE_RENAME_INFORMATION and redirects the path in it.
///
/// # Safety
/// The guest's buffer must be `length` readable bytes.
pub(super) unsafe fn widen_new_name(guest: ULONG, length: ULONG) -> Result<NewName, NTSTATUS> {
    #[repr(C)]
    struct Info32 {
        replace: u32,
        root: u32,
        name_length: u32,
    }
    #[repr(C)]
    struct Info64 {
        replace: u32,
        root: u64,
        name_length: u32,
    }
    /// The name follows its length at once, before the 64-bit structure's own end.
    const NAME64: usize = core::mem::offset_of!(Info64, name_length) + 4;
    const STATUS_INFO_LENGTH_MISMATCH: NTSTATUS = 0xC000_0004_u32 as NTSTATUS;
    const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000D_u32 as NTSTATUS;
    const STATUS_NO_MEMORY: NTSTATUS = 0xC000_0017_u32 as NTSTATUS;

    let room = (length as usize).checked_sub(size_of::<Info32>()).ok_or(STATUS_INFO_LENGTH_MISMATCH)?;
    let info = (guest as usize as *const Info32).read_unaligned();
    let bytes = u16::try_from(info.name_length).map_err(|_| STATUS_INVALID_PARAMETER)?;
    if usize::from(bytes) > room {
        return Err(STATUS_INVALID_PARAMETER);
    }
    let mut name = WOW64_UNICODE_STRING64_M {
        Length: bytes,
        MaximumLength: bytes,
        __pad: 0,
        Buffer: u64::from(guest) + size_of::<Info32>() as u64,
    };
    let mut attributes = WOW64_OBJECT_ATTRIBUTES64_M {
        Length: 0,
        __pad0: 0,
        RootDirectory: info.root as i32 as i64 as u64, // a handle: sign-extended
        ObjectName: addr_of_mut!(name) as u64,
        Attributes: 0,
        __pad1: 0,
        SecurityDescriptor: 0,
        SecurityQualityOfService: 0,
    };
    let _redirection = apply(&mut attributes, &mut name);
    let chars = usize::from(name.Length / 2);
    let wide = Text::new((NAME64 / 2 + chars).max(size_of::<Info64>() / 2)).ok_or(STATUS_NO_MEMORY)?;
    // The heap aligns for any structure, and Text::new gave zeroes.
    let to = wide.at as *mut Info64;
    (*to).replace = info.replace;
    (*to).root = attributes.RootDirectory;
    (*to).name_length = u32::from(name.Length);
    core::ptr::copy_nonoverlapping(
        name.Buffer as usize as *const u8,
        (wide.at as *mut u8).add(NAME64),
        usize::from(name.Length),
    );
    Ok(NewName { info: wide })
}
