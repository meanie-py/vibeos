//! Bounded capture with both pipes drained while the child runs.
use crate::{Error, Result};
use std::{
    io::Read,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[derive(Debug, serde::Serialize)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}
/// This process's own executable, for spawning a copy of itself or handing to a child that
/// runs it while we wait. `std::env::current_exe()` alone is wrong once the file has been
/// REPLACED under us: Linux reports "<path> (deleted)", which does not exist, so the next
/// self-spawn fails with exit 127. That happens whenever a lane rebuilds
/// .cache/vibeos-test or tools/build-infra (any `vibeos-cli` run after its sources change)
/// while one of its builds is still running; it killed a build's ninja-reaffirm on
/// 2026-12-08 ("cannot launch …/vibeos-test (deleted)", run 20261208-141619-6wcsms).
///
/// Normally the real path, so argv stays stable (host-jobs keys memory profiles on it).
/// Once replaced, `/proc/<pid>/exe`: while we live it names OUR inode, the same version
/// we are, which is what a self-spawn must run (the new file may speak another protocol).
pub fn self_exe() -> std::io::Result<std::path::PathBuf> {
    let exe = std::env::current_exe()?;
    Ok(if exe.exists() {
        exe
    } else {
        std::path::PathBuf::from(format!("/proc/{}/exe", std::process::id()))
    })
}
pub fn capture(cmd: &mut Command, timeout_secs: u64) -> Result<Output> {
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let mut stdout = child.stdout.take().ok_or("missing subprocess stdout")?;
    let mut stderr = child.stderr.take().ok_or("missing subprocess stderr")?;
    let out = std::thread::spawn(move || {
        let mut b = Vec::new();
        stdout.read_to_end(&mut b).map(|_| b)
    });
    let err = std::thread::spawn(move || {
        let mut b = Vec::new();
        stderr.read_to_end(&mut b).map(|_| b)
    });
    let start = Instant::now();
    let (status, timed_out) = loop {
        if let Some(s) = child.try_wait()? {
            break (s, false);
        }
        if start.elapsed() >= Duration::from_secs(timeout_secs) {
            let _ = child.kill();
            break (child.wait()?, true);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = out
        .join()
        .map_err(|_| Error::new("stdout reader failed"))??;
    let stderr = err
        .join()
        .map_err(|_| Error::new("stderr reader failed"))??;
    if timed_out {
        return Err(Error::new(format!(
            "subprocess timed out after {timeout_secs}s: {cmd:?}"
        )));
    }
    Ok(Output {
        code: status.code().unwrap_or(1),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}
#[cfg(test)]
mod self_exe_tests {
    #[test]
    fn self_exe_is_the_real_path_while_the_file_exists() {
        let exe = super::self_exe().unwrap();
        assert_eq!(exe, std::env::current_exe().unwrap());
        assert!(exe.exists());
    }
}
