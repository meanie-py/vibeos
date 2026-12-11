//! Attribute local daemon workers by the request environment, never by daemon
//! RSS or by timing overlap. Remote workers and the shared server are excluded.
use crate::memory;
use std::{
    collections::HashSet,
    fs,
    time::{Duration, Instant},
};

/// Unique per request. sccache keeps it out of the rust cache key only while nothing
/// reads it at compile time: an `env!`/`option_env!` of it or a `rerun-if-env-changed` of it
/// makes it an env-dep, hashed, and every compile misses. `scan_cache_key_env` enforces that.
pub const MARKER: &str = "VIBEOS_HOST_MEMORY_REQUEST";

pub struct Workers {
    marker: Vec<u8>,
    servers: Vec<u32>,
    discovery: Instant,
    pub matched: HashSet<u32>,
    pub unreadable: usize,
    /// Candidates whose environ refused us because they were exiting (zombie or gone):
    /// a worker that finished between polls, not a permission problem.
    pub exited: usize,
    endpoint: Option<Vec<u8>>,
}

impl Workers {
    pub fn new(token: &str) -> Self {
        Self {
            marker: format!("{MARKER}={token}").into_bytes(),
            servers: vec![],
            discovery: Instant::now() - Duration::from_secs(1),
            matched: HashSet::new(),
            unreadable: 0,
            exited: 0,
            endpoint: ["SCCACHE_SERVER_UDS", "SCCACHE_SERVER_PORT"]
                .iter()
                .find_map(|key| {
                    std::env::var(key)
                        .ok()
                        .filter(|v| !v.is_empty())
                        .map(|value| format!("{key}={value}").into_bytes())
                }),
        }
    }

    /// The matched workers still alive: their summed VmHWM is the request's daemon-side
    /// memory at this sample (memory::process_hwm_kib).
    pub fn live(&self) -> HashSet<u32> {
        self.matched
            .iter()
            .copied()
            .filter(|pid| fs::metadata(format!("/proc/{pid}")).is_ok())
            .collect()
    }

    pub fn extend(&mut self, pids: &mut HashSet<u32>, client: u32) {
        if self.discovery.elapsed() >= Duration::from_secs(1) {
            self.servers.clear();
            if let Ok(entries) = fs::read_dir("/proc") {
                for entry in entries.flatten() {
                    let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse().ok()) else {
                        continue;
                    };
                    if fs::read(entry.path().join("comm")).is_ok_and(|s| s == b"sccache\n") {
                        // Canonical builds select a worktree server endpoint.
                        // Avoid inspecting workers on every other lane's daemon.
                        if let Some(endpoint) = &self.endpoint {
                            match fs::read(entry.path().join("environ")) {
                                Ok(env) if matches_marker(&env, endpoint) => (),
                                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                                    self.unreadable += 1;
                                    continue;
                                }
                                _ => continue,
                            }
                        }
                        self.servers.push(pid);
                    }
                }
            } else {
                self.unreadable += 1;
            }
            self.discovery = Instant::now();
        }
        let mut candidates = HashSet::new();
        // A newly started server may briefly still be in the client's tree.
        // Its persistent allocation belongs to the host, never this request.
        pids.retain(|pid| *pid == client || !self.servers.contains(pid));
        for &server in &self.servers {
            // Recheck the name in case a previously discovered PID was reused.
            if fs::read(format!("/proc/{server}/comm")).is_ok_and(|s| s == b"sccache\n") {
                candidates.extend(memory::process_tree_pids(server));
            }
        }
        for pid in candidates {
            if pids.contains(&pid) || self.servers.contains(&pid) || self.matched.contains(&pid) {
                continue;
            }
            match fs::read(format!("/proc/{pid}/environ")) {
                // Charged by VmHWM through `live()`, not put in the client's RSS set.
                Ok(env) if matches_marker(&env, &self.marker) => {
                    self.matched.insert(pid);
                }
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    if exiting(pid) {
                        self.exited += 1
                    } else {
                        self.unreadable += 1
                    }
                }
                _ => (), // exited, or another request
            }
        }
    }
}

/// Same uid, so EACCES on environ means the process is tearing down (its mm is gone):
/// state Z or X, or already reaped.
fn exiting(pid: u32) -> bool {
    match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .is_some_and(|state| state == "Z" || state == "X"),
        Err(_) => true,
    }
}

fn matches_marker(env: &[u8], marker: &[u8]) -> bool {
    env.split(|b| *b == 0).any(|field| field == marker)
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashSet,
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };

    #[test]
    fn a_zombie_is_exiting_and_a_live_process_is_not() {
        let child = Command::new("true").spawn().unwrap();
        let pid = child.id();
        // Unreaped: it stays a zombie (state Z) until `wait`.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !super::exiting(pid) && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(super::exiting(pid), "an exited, unreaped child");
        assert!(!super::exiting(std::process::id()), "this live test process");
        let mut child = child;
        child.wait().unwrap();
        assert!(super::exiting(pid), "reaped and gone counts as exited too");
    }

    #[test]
    fn marker_is_an_exact_environment_field() {
        assert!(super::matches_marker(b"X=y\0TOKEN=123\0", b"TOKEN=123"));
        assert!(!super::matches_marker(b"TOKEN=1234\0", b"TOKEN=123"));
        assert!(!super::matches_marker(b"OTHER_TOKEN=123\0", b"TOKEN=123"));
    }

    #[test]
    fn daemon_requests_are_isolated_and_server_is_not_charged() {
        // The server is outside the measured client's tree, just like sccache.
        // Different request environments must not be conflated even when both
        // workers coexist under the same server.
        let token = format!("test-{}", std::process::id());
        let mut server = Command::new("python3")
            .args([
                "-c",
                r#"
import ctypes, os, subprocess, sys
ctypes.CDLL(None).prctl(15, b'sccache', 0, 0, 0)
body = '''import os,sys,ctypes
data=bytearray(64*1024*1024)
if os.environ['VIBEOS_HOST_MEMORY_REQUEST'] == 'another-request':
    ctypes.CDLL(None).prctl(4, 0, 0, 0, 0)
print(os.getpid(),flush=True)
sys.stdin.read()
'''
children=[]
for token in (sys.argv[1], 'another-request', 'readable-other-request'):
    env=dict(os.environ, VIBEOS_HOST_MEMORY_REQUEST=token)
    c=subprocess.Popen([sys.executable,'-c',body],env=env,stdout=subprocess.PIPE,text=True)
    print(c.stdout.readline().strip(),flush=True)
    children.append(c)
for c in children: c.wait()
"#,
                &token,
            ])
            .stdout(Stdio::piped())
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(server.stdout.take().unwrap()).lines();
        let own: u32 = lines.next().unwrap().unwrap().parse().unwrap();
        let other: u32 = lines.next().unwrap().unwrap().parse().unwrap();
        let readable_other: u32 = lines.next().unwrap().unwrap().parse().unwrap();
        let mut workers = super::Workers::new(&token);
        let mut pids = HashSet::from([server.id()]);
        workers.extend(&mut pids, 0);
        // Matched workers are charged by their own VmHWM, outside the client's RSS set.
        let hwm = crate::memory::process_hwm_kib(&workers.live());
        drop(server.stdin.take());
        assert!(server.wait().unwrap().success());
        assert_eq!(workers.matched, HashSet::from([own]));
        assert!(!workers.matched.contains(&other) && !workers.matched.contains(&readable_other));
        assert!(!pids.contains(&server.id()));
        assert!(hwm >= 64 * 1024, "the 64 MiB worker's peak, got {hwm} KiB");
        // `other` is alive but non-dumpable: a real denial, not an exiting worker.
        assert!(workers.unreadable > 0);
        assert_eq!(workers.exited, 0);
    }
}
