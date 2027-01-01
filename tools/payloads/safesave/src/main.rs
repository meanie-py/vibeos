//! safe-save on a live file system. See payload.yaml.
use safe_save::{Error, SafeSave};
use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{symlink_file, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::time::{Duration, SystemTime};

type W = *const u16;
#[link(name = "kernel32")]
extern "system" {
    fn OutputDebugStringA(text: *const u8);
    fn SetFileAttributesW(name: W, attributes: u32) -> i32;
    fn GetDiskFreeSpaceExW(folder: W, free: *mut u64, total: *mut u64, all: *mut u64) -> i32;
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
}
#[link(name = "advapi32")]
extern "system" {
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
        text: W,
        revision: u32,
        sd: *mut *mut c_void,
        size: *mut u32,
    ) -> i32;
    fn ConvertSecurityDescriptorToStringSecurityDescriptorW(
        sd: *const c_void,
        revision: u32,
        what: u32,
        text: *mut *mut u16,
        chars: *mut u32,
    ) -> i32;
    fn SetFileSecurityW(name: W, what: u32, sd: *mut c_void) -> i32;
    fn GetFileSecurityW(name: W, what: u32, sd: *mut c_void, len: u32, need: *mut u32) -> i32;
}

const READ_ONLY: u32 = 1;
const HIDDEN_SYSTEM: u32 = 6;
const DACL: u32 = 4;
const SHARE_READ: u32 = 1;
const SHARE_WRITE: u32 = 2;
const SHARE_DELETE: u32 = 4;
const OLD: &[u8] = b"the old content, longer than the new";
const NEW: &[u8] = b"the new content";

fn say(line: &str) {
    println!("[SAFESAVE] {line}");
    unsafe { OutputDebugStringA(format!("[SAFESAVE] {line}\n\0").as_ptr()) };
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn target_of(save: &SafeSave) -> PathBuf {
    let path = save.path();
    PathBuf::from(String::from_utf16_lossy(&path[..path.len() - 1]))
}

fn save(target: &Path, content: &[u8]) -> Result<(), String> {
    let save = SafeSave::begin(&wide(target)).map_err(|e| format!("begin {e:?}"))?;
    fs::write(target_of(&save), content).map_err(|e| format!("write {e}"))?;
    save.commit().map_err(|e| format!("commit {e:?}"))
}

fn begin_error(target: &Path) -> Option<Error> {
    SafeSave::begin(&wide(target)).err()
}

fn set_attributes(path: &Path, attributes: u32) {
    unsafe { SetFileAttributesW(wide(path).as_ptr(), attributes) };
}

fn set_access(path: &Path, sddl: &str) -> bool {
    let text: Vec<u16> = sddl.encode_utf16().chain([0]).collect();
    let mut sd = null_mut();
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(), 1, &mut sd, null_mut())
            != 0
            && {
                let ok = SetFileSecurityW(wide(path).as_ptr(), DACL, sd) != 0;
                LocalFree(sd);
                ok
            }
    }
}

fn access(path: &Path) -> String {
    let mut sd = vec![0u64; 512];
    let (mut need, mut text, mut chars) = (0u32, null_mut::<u16>(), 0u32);
    unsafe {
        if GetFileSecurityW(
            wide(path).as_ptr(),
            DACL,
            sd.as_mut_ptr().cast(),
            4096,
            &mut need,
        ) == 0
            || ConvertSecurityDescriptorToStringSecurityDescriptorW(
                sd.as_ptr().cast(),
                1,
                DACL,
                &mut text,
                &mut chars,
            ) == 0
        {
            return format!("error {}", std::io::Error::last_os_error());
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(text, chars as usize));
        LocalFree(text.cast());
        s.trim_end_matches('\0').to_string()
    }
}

/// Fill the volume, leaving nothing. None if it is too big to fill in a test.
fn fill(dir: &Path) -> Option<Vec<PathBuf>> {
    let mut free = 0u64;
    unsafe { GetDiskFreeSpaceExW(wide(dir).as_ptr(), &mut free, null_mut(), null_mut()) };
    if free == 0 || free > 4 << 30 {
        say(&format!("      {} MiB free", free >> 20));
        return None;
    }
    let mut files = vec![];
    let mut size = 1u64 << 30;
    while size >= 512 && files.len() < 200 {
        let path = dir.join(format!("fill{}", files.len()));
        let ok = File::create(&path).and_then(|f| f.set_len(size)).is_ok();
        if ok {
            files.push(path);
        } else {
            let _ = fs::remove_file(&path);
            size /= 2;
        }
    }
    Some(files)
}

struct Run {
    dir: PathBuf,
    failed: u32,
    skipped: u32,
}

impl Run {
    /// One case in a folder of its own: afterwards no temporary file may be left there.
    fn case(&mut self, name: &str, body: impl FnOnce(&Path) -> Result<bool, String>) {
        let dir = self.dir.join(name.replace(' ', "-"));
        let _ = fs::remove_dir_all(&dir);
        let mut result = fs::create_dir_all(&dir)
            .map_err(|e| format!("folder {e}"))
            .and_then(|()| body(&dir));
        if result.is_ok() {
            if let Some(left) = fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .find(|n| n.starts_with('~'))
            {
                result = Err(format!("{left} is left over"));
            }
        }
        match result {
            Ok(true) => say(&format!("ok    {name}")),
            Ok(false) => {
                self.skipped += 1;
                say(&format!(
                    "SKIP  {name}: this file system or user can't do it"
                ));
            }
            Err(why) => {
                self.failed += 1;
                say(&format!("FAIL  {name}: {why}"));
            }
        }
    }
}

fn want<T: PartialEq + std::fmt::Debug>(what: &str, got: T, expected: T) -> Result<(), String> {
    if got == expected {
        Ok(())
    } else {
        Err(format!("{what} is {got:?}, not {expected:?}"))
    }
}

fn holds(path: &Path, content: &[u8]) -> Result<(), String> {
    let got = fs::read(path).map_err(|e| format!("read back {e}"))?;
    want(
        "content",
        String::from_utf8_lossy(&got),
        String::from_utf8_lossy(content),
    )
}

fn old_file(dir: &Path) -> Result<PathBuf, String> {
    let path = dir.join("a picture.bmp");
    fs::write(&path, OLD).map_err(|e| format!("setup {e}"))?;
    Ok(path)
}

/// %TEMP% is read-only on amd64's live CD; its scratch disk has an empty \TEMP.
fn writable() -> PathBuf {
    [r"C:\TEMP", r"D:\TEMP", r"E:\TEMP"]
        .into_iter()
        .map(PathBuf::from)
        .find(|dir| dir.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

fn main() {
    let base = std::env::args_os()
        .nth(1)
        .map_or_else(writable, PathBuf::from);
    let mut run = Run {
        dir: base.join("safesave"),
        failed: 0,
        skipped: 0,
    };
    say(&format!("in {}", run.dir.display()));

    run.case("new file", |d| {
        let t = d.join("new.bmp");
        save(&t, NEW)?;
        holds(&t, NEW).map(|()| true)
    });
    run.case("replace", |d| {
        let t = old_file(d)?;
        save(&t, NEW)?;
        holds(&t, NEW).map(|()| true)
    });
    run.case("relative name", |d| {
        old_file(d)?;
        let before = std::env::current_dir().map_err(|e| e.to_string())?;
        std::env::set_current_dir(d).map_err(|e| e.to_string())?;
        let result = save(Path::new("a picture.bmp"), NEW);
        let _ = std::env::set_current_dir(before);
        result?;
        holds(&d.join("a picture.bmp"), NEW).map(|()| true)
    });
    run.case("attributes and creation time", |d| {
        let t = old_file(d)?;
        set_attributes(&t, HIDDEN_SYSTEM);
        let before = fs::metadata(&t).map_err(|e| e.to_string())?;
        // FAT keeps the creation time to 10 ms.
        std::thread::sleep(Duration::from_millis(50));
        save(&t, NEW)?;
        let after = fs::metadata(&t).map_err(|e| e.to_string())?;
        want(
            "attributes",
            after.file_attributes(),
            before.file_attributes() | 0x20,
        )?;
        want(
            "creation time",
            after.creation_time(),
            before.creation_time(),
        )?;
        set_attributes(&t, 0x80);
        holds(&t, NEW).map(|()| true)
    });
    // FAT keeps hundredths of a second apart from the time, so look at several parts of a second.
    run.case("creation time of a new file", |d| {
        for i in 0..6 {
            let before = SystemTime::now() - Duration::from_millis(20);
            let t = d.join(format!("new{i}"));
            fs::write(&t, NEW).map_err(|e| e.to_string())?;
            let after = SystemTime::now() + Duration::from_millis(20);
            let made = fs::metadata(&t)
                .and_then(|m| m.created())
                .map_err(|e| e.to_string())?;
            if made < before || made > after {
                return Err(format!(
                    "file {i}: {made:?} is not between {before:?} and {after:?}"
                ));
            }
            std::thread::sleep(Duration::from_millis(170));
        }
        Ok(true)
    });
    run.case("given up", |d| {
        let t = old_file(d)?;
        let save = SafeSave::begin(&wide(&t)).map_err(|e| format!("{e:?}"))?;
        fs::write(target_of(&save), NEW).map_err(|e| e.to_string())?;
        drop(save);
        holds(&t, OLD).map(|()| true)
    });
    run.case("read-only", |d| {
        let t = old_file(d)?;
        set_attributes(&t, READ_ONLY);
        let got = begin_error(&t);
        let same = holds(&t, OLD);
        set_attributes(&t, 0x80);
        want("begin", got, Some(Error::Refused(5)))?;
        same.map(|()| true)
    });
    run.case("open elsewhere, removal allowed", |d| {
        let t = old_file(d)?;
        let reader = OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ | SHARE_WRITE | SHARE_DELETE)
            .open(&t)
            .map_err(|e| e.to_string())?;
        let result = save(&t, NEW);
        say(&format!("      save says {result:?}"));
        drop(reader);
        // Whether a held file can be replaced is the file system's affair; losing it is not.
        holds(&t, if result.is_ok() { NEW } else { OLD }).map(|()| true)
    });
    run.case("open elsewhere, removal not allowed", |d| {
        let t = old_file(d)?;
        let _reader = OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ | SHARE_WRITE)
            .open(&t)
            .map_err(|e| e.to_string())?;
        want("begin", begin_error(&t), Some(Error::CannotReplace(32)))?;
        holds(&t, OLD).map(|()| true)
    });
    run.case("open elsewhere, writing not allowed", |d| {
        let t = old_file(d)?;
        let _reader = OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ)
            .open(&t)
            .map_err(|e| e.to_string())?;
        want("begin", begin_error(&t), Some(Error::Refused(32)))?;
        holds(&t, OLD).map(|()| true)
    });
    run.case("open elsewhere for a moment", |d| {
        let t = old_file(d)?;
        let reader = OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ | SHARE_WRITE | SHARE_DELETE)
            .open(&t)
            .map_err(|e| e.to_string())?;
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            drop(reader);
        });
        let result = save(&t, NEW);
        let _ = closer.join();
        result?;
        holds(&t, NEW).map(|()| true)
    });
    run.case("opened elsewhere while saving", |d| {
        let t = old_file(d)?;
        let save = SafeSave::begin(&wide(&t)).map_err(|e| format!("{e:?}"))?;
        fs::write(target_of(&save), NEW).map_err(|e| e.to_string())?;
        let _reader = OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ | SHARE_WRITE)
            .open(&t)
            .map_err(|e| e.to_string())?;
        let got = save.commit();
        say(&format!("      commit says {got:?}"));
        want(
            "commit can't replace",
            matches!(got, Err(Error::CannotReplace(_))),
            true,
        )?;
        holds(&t, OLD).map(|()| true)
    });
    run.case("name taken while saving", |d| {
        let t = d.join("new.bmp");
        let save = SafeSave::begin(&wide(&t)).map_err(|e| format!("{e:?}"))?;
        fs::write(&t, OLD).map_err(|e| e.to_string())?;
        want("commit", save.commit(), Err(Error::Refused(183)))?;
        holds(&t, OLD).map(|()| true)
    });
    run.case("no such folder", |d| {
        want(
            "begin",
            begin_error(&d.join("none").join("a.bmp")),
            Some(Error::Refused(3)),
        )
        .map(|()| true)
    });
    run.case("a folder", |d| {
        want("begin", begin_error(d), Some(Error::Refused(5)))?;
        want(
            "begin with a backslash",
            begin_error(&d.join("")),
            Some(Error::Refused(3)),
        )
        .map(|()| true)
    });
    run.case("a device", |_| {
        let save = SafeSave::begin(&"NUL\0".encode_utf16().collect::<Vec<_>>())
            .map_err(|e| format!("{e:?}"))?;
        want("commit", save.commit(), Ok(())).map(|()| true)
    });
    run.case("a full disk", |d| {
        let t = old_file(d)?;
        let Some(files) = fill(d) else {
            return Ok(false);
        };
        let result = SafeSave::begin(&wide(&t))
            .map_err(|e| format!("begin {e:?}"))
            .and_then(|save| {
                let mut file = File::create(target_of(&save)).map_err(|e| format!("create {e}"))?;
                let written = (0..64).try_for_each(|_| file.write_all(&[7; 65536]));
                drop(file);
                // A program that misses the error still must not lose the old file.
                let error = written.map_err(|e| format!("write {:?}", e.raw_os_error()));
                error.and_then(|()| save.commit().map_err(|e| format!("commit {e:?}")))
            });
        say(&format!("      save says {result:?}"));
        let same = holds(&t, OLD);
        for f in files {
            let _ = fs::remove_file(f);
        }
        want("save fails", result.is_err(), true)?;
        want(
            "offers to write over it",
            result.unwrap_err().contains("CannotReplace"),
            false,
        )?;
        same.map(|()| true)
    });
    run.case("a link", |d| {
        let t = old_file(d)?;
        let folder = d.join("links");
        fs::create_dir(&folder).map_err(|e| e.to_string())?;
        let link = folder.join("link.bmp");
        if symlink_file(&t, &link).is_err() {
            return Ok(false);
        }
        save(&link, NEW)?;
        want("still a link", fs::read_link(&link).is_ok(), true)?;
        holds(&t, NEW)?;
        let lost = folder.join("lost.bmp");
        symlink_file(d.join("nothing"), &lost).map_err(|e| e.to_string())?;
        want(
            "begin on a link to nothing",
            begin_error(&lost),
            Some(Error::Refused(2)),
        )?;
        want("still a link", fs::read_link(&lost).is_ok(), true).map(|()| true)
    });
    run.case("access list", |d| {
        let t = old_file(d)?;
        for sddl in ["D:P(A;;FA;;;WD)", "D:AI(A;;FA;;;WD)(A;ID;FA;;;BA)"] {
            let plain = access(&t);
            if !set_access(&t, sddl) || access(&t) == plain {
                return Ok(false);
            }
            let before = access(&t);
            save(&t, NEW)?;
            want("access list", access(&t), before)?;
        }
        Ok(true)
    });
    run.case("folder takes no new file", |d| {
        let t = old_file(d)?;
        let plain = access(d);
        if !set_access(d, "D:P(D;;0x2;;;WD)(A;OICI;FA;;;WD)") || access(d) == plain {
            return Ok(false);
        }
        let got = begin_error(&t);
        let same = holds(&t, OLD);
        set_access(d, "D:P(A;OICI;FA;;;WD)");
        want("begin", got, Some(Error::CannotReplace(5)))?;
        same.map(|()| true)
    });

    let _ = fs::remove_dir_all(&run.dir);
    say(&format!(
        "done VERDICT={} ({} failed, {} skipped)",
        if run.failed == 0 { "PASS" } else { "FAIL" },
        run.failed,
        run.skipped
    ));
    std::process::exit(run.failed.min(1) as i32);
}
