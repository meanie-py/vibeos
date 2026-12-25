//! Leaving, and re-entering, the small view of the workspace that a cell's cargo runs in.
//!
//! `vibeos-build small-workspace` starts cargo with the workspace's Cargo.toml and Cargo.lock
//! covered by copies cut to the one crate it builds. The build script runs under that cargo,
//! but it, the store client and any cargo it starts must read the real files: they pick what
//! to watch, make store keys and name crates the outer one does not need. So the first thing
//! the engine does is take a mount namespace of its own and uncover them there; cargo keeps
//! its view. A cargo it starts gets a small view of its own, for its own crate.
use std::ffi::{c_char, c_int, CString, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

/// Names shared with tools/vibeos-build/src/small_workspace.rs.
const VIEW: &str = "VIBEOS_SMALL_WORKSPACE_VIEW";
const TOOL: &str = "VIBEOS_SMALL_WORKSPACE_TOOL";
const CLONE_NEWNS: c_int = 0x0002_0000;
const MNT_DETACH: c_int = 2;

extern "C" {
    fn unshare(flags: c_int) -> c_int;
    fn umount2(target: *const c_char, flags: c_int) -> c_int;
}

/// See the real files from here on, in this process and all it starts. Does nothing outside a
/// view, or the second time; cannot be skipped inside one, so a failure stops the build.
pub fn leave() {
    let Some(workspace) = std::env::var_os(VIEW) else {
        return;
    };
    let check = |rc: c_int, what: &str| {
        if rc != 0 {
            panic!(
                "small workspace: cannot {what}: {}",
                std::io::Error::last_os_error()
            );
        }
    };
    check(unsafe { unshare(CLONE_NEWNS) }, "take a mount namespace");
    for name in ["Cargo.toml", "Cargo.lock"] {
        let path = Path::new(&workspace).join(name);
        let c = CString::new(path.as_os_str().as_bytes()).expect("NUL in the workspace path");
        check(
            unsafe { umount2(c.as_ptr(), MNT_DETACH) },
            &format!("uncover {}", path.display()),
        );
    }
    std::env::remove_var(VIEW);
}

/// `program` (a cargo), to be started in a small view of its own when this build uses them.
pub fn cargo(repo: &Path, program: impl Into<OsString>) -> Command {
    match std::env::var_os(TOOL) {
        Some(tool) => {
            let mut c = Command::new(tool);
            c.arg("--root")
                .arg(repo)
                .args(["small-workspace", "--"])
                .arg(program.into());
            c
        }
        None => Command::new(program.into()),
    }
}
