//! A run that a signal ends says so in its summary.json: verdict STOPPED, which signal, when.
//! Its marker used to say RUNNING for ever, and only its pid told that nobody was working on it
//! (a gate of 2026-12-24 read as running for two days). `incomplete` stays true, so no reader
//! takes it for a verdict on the code. SIGKILL and a power cut still leave RUNNING.
//!
//! The handler may only make async-signal-safe calls, so all it writes is prepared beforehand.
use std::{
    ffi::CString,
    io::Write,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::atomic::{AtomicPtr, Ordering},
};

struct Prepared {
    owner: libc::pid_t,
    /// The marker up to the signal's number.
    head: Vec<u8>,
    temporary: CString,
    summary: CString,
    /// For the terminal, up to the signal's number.
    said: Vec<u8>,
}

/// The runs this process is working on. A command seldom has more than one.
static RUNS: [AtomicPtr<Prepared>; 4] = [const { AtomicPtr::new(std::ptr::null_mut()) }; 4];

/// While it lives, a signal that ends the process turns `dir`'s marker into STOPPED.
pub struct Armed(Option<usize>);

impl Drop for Armed {
    fn drop(&mut self) {
        if let Some(n) = self.0 {
            // Not freed: a handler on another thread may be reading it.
            RUNS[n].store(std::ptr::null_mut(), Ordering::SeqCst);
        }
    }
}

pub fn arm(dir: &Path) -> Armed {
    let Some(run) = prepare(dir) else {
        return Armed(None);
    };
    let run = Box::into_raw(Box::new(run));
    let place = RUNS.iter().position(|r| {
        r.compare_exchange(std::ptr::null_mut(), run, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    });
    if place.is_none() {
        // SAFETY: it was made above, and no slot took it.
        drop(unsafe { Box::from_raw(run) });
    }
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // SAFETY: plain sigaction calls with initialised structs. A signal that is ignored
        // (nohup) or handled by somebody else stays so.
        unsafe {
            let mut now: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(signal, std::ptr::null(), &mut now) == 0
                && now.sa_sigaction == libc::SIG_DFL
            {
                let mut ours: libc::sigaction = std::mem::zeroed();
                ours.sa_sigaction = ended as extern "C" fn(libc::c_int) as usize;
                // The default comes back by itself, so the signal sent again below ends us.
                ours.sa_flags = libc::SA_RESETHAND;
                libc::sigaction(signal, &ours, std::ptr::null_mut());
            }
        }
    }
    Armed(place)
}

fn prepare(dir: &Path) -> Option<Prepared> {
    let summary = dir.join("summary.json");
    let mut marker: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&summary).ok()?).ok()?;
    marker["verdict"] = "STOPPED".into();
    marker["note"] = "A signal ended this run before it had a verdict: read it as INCOMPLETE, \
                      not as red. `signal` is its number, `stopped_epoch` when it came."
        .into();
    let mut head = serde_json::to_vec_pretty(&marker).ok()?;
    head.truncate(head.iter().rposition(|b| *b == b'}')?);
    while head.last().is_some_and(u8::is_ascii_whitespace) {
        head.pop();
    }
    head.extend(b",\n  \"signal\": ");
    let c = |p: &Path| CString::new(p.as_os_str().as_bytes()).ok();
    let mut said = vec![];
    write!(said, "\nvibeos-cli: STOPPED {} by signal ", dir.display()).ok()?;
    Some(Prepared {
        // SAFETY: getpid has no preconditions.
        owner: unsafe { libc::getpid() },
        head,
        temporary: c(&dir.join("summary.json.stopped"))?,
        summary: c(&summary)?,
        said,
    })
}

extern "C" fn ended(signal: libc::c_int) {
    // SAFETY: only async-signal-safe calls (getpid, open, write, fsync, close, rename, time,
    // raise) on data that `arm` finished before it published the pointer and that is never freed.
    unsafe {
        for run in &RUNS {
            let Some(run) = run.load(Ordering::SeqCst).as_ref() else {
                continue;
            };
            // A child between fork and exec still has this handler; the run isn't its own.
            if run.owner != libc::getpid() {
                continue;
            }
            let (mut a, mut b) = ([0u8; 20], [0u8; 20]);
            let number = digits(signal as u64, &mut a);
            let now = digits(libc::time(std::ptr::null_mut()).max(0) as u64, &mut b);
            let fd = libc::open(
                run.temporary.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                0o600,
            );
            if fd >= 0 {
                let whole = [&run.head[..], number, b",\n  \"stopped_epoch\": ", now, b"\n}\n"]
                    .iter()
                    .all(|part| put(fd, part));
                libc::fsync(fd);
                libc::close(fd);
                if whole {
                    libc::rename(run.temporary.as_ptr(), run.summary.as_ptr());
                }
            }
            for part in [&run.said[..], number, b"\n"] {
                put(2, part);
            }
        }
        libc::raise(signal);
    }
}

unsafe fn put(fd: libc::c_int, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let n = libc::write(fd, bytes.as_ptr().cast(), bytes.len());
        if n <= 0 {
            return false;
        }
        bytes = &bytes[n as usize..];
    }
    true
}

fn digits(mut n: u64, room: &mut [u8; 20]) -> &[u8] {
    let mut at = room.len();
    loop {
        at -= 1;
        room[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            return &room[at..];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::os::unix::process::ExitStatusExt;

    const DIR: &str = "VIBEOS_TEST_STOPPED_DIR";

    /// Not a test by itself: the process that the test below stops.
    #[test]
    fn child() {
        let Some(dir) = std::env::var_os(DIR) else {
            return;
        };
        let dir = Path::new(&dir);
        let summary = dir.join("summary.json");
        let marker = json!({"command": "gate", "verdict": "RUNNING", "incomplete": true, "note": "}"});
        std::fs::write(&summary, marker.to_string()).unwrap();
        let armed = arm(dir);
        if dir.join("finished").exists() {
            std::fs::write(&summary, r#"{"verdict": "OK"}"#).unwrap();
            drop(armed);
        }
        std::fs::write(dir.join("ready"), "").unwrap();
        loop {
            std::thread::park();
        }
    }

    fn stop(signal: i32, finished: bool) -> Value {
        let t = tempfile::tempdir().unwrap();
        if finished {
            std::fs::write(t.path().join("finished"), "").unwrap();
        }
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "stopped::tests::child", "--nocapture"])
            .env(DIR, t.path())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        while !t.path().join("ready").exists() {
            assert!(child.try_wait().unwrap().is_none(), "it ended by itself");
            std::thread::yield_now();
        }
        // SAFETY: our own child, not reaped yet.
        assert_eq!(unsafe { libc::kill(child.id() as i32, signal) }, 0);
        assert_eq!(child.wait().unwrap().signal(), Some(signal), "it still dies of the signal");
        serde_json::from_slice(&std::fs::read(t.path().join("summary.json")).unwrap()).unwrap()
    }

    #[test]
    fn a_run_ended_by_a_signal_says_which_and_when() {
        let before = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
        for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            let j = stop(signal, false);
            assert_eq!((&j["verdict"], &j["signal"]), (&json!("STOPPED"), &json!(signal)));
            assert_eq!((&j["command"], &j["incomplete"]), (&json!("gate"), &json!(true)));
            assert!(j["stopped_epoch"].as_u64().unwrap() >= before);
        }
        assert_eq!(stop(libc::SIGKILL, false)["verdict"], "RUNNING", "nobody can write then");
        assert_eq!(stop(libc::SIGTERM, true), json!({"verdict": "OK"}), "a verdict stays");
    }

    #[test]
    fn numbers_are_written_whole() {
        for n in [0, 7, 15, 1_798_139_016, u64::MAX] {
            assert_eq!(digits(n, &mut [0; 20]), n.to_string().as_bytes());
        }
    }
}
