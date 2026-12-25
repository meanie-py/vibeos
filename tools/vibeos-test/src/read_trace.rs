//! What a command reads, seen at the kernel: every path it or any child opens, looks up,
//! lists or runs. For receipts that skip a check only when nothing it read has changed.
//!
//! ptrace with a seccomp filter: only the calls below stop a process, so the rest run at full
//! speed, and neither a static binary nor a raw system call gets past it (a preloaded library
//! misses both, and libc's own scandir). No privilege and no host setting is needed.
//!
//! A path's state is taken BEFORE the call that first touches it, so what the command itself
//! creates is told apart from what it was given. Anything this cannot follow (another process
//! asked over a socket, a private mount, a 32-bit program) makes the trace incomplete, with
//! the reason; an incomplete trace must never justify a skip.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{CString, OsStr, OsString};
use std::io;
use std::mem::{offset_of, size_of, zeroed};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

/// A path as the command first found it.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Absent,
    /// Size, mtime (ns) and inode, to tell later whether it still is that file.
    File { len: u64, mtime_ns: i128, ino: u64 },
    Dir,
    /// A device, socket or pipe.
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub first: Found,
    /// Opened for reading, run, or mapped at start-up: its contents matter.
    pub read: bool,
    /// Its names were listed.
    pub listed: bool,
    pub written: bool,
    /// Created by a call that fails when the name exists: a temporary name of the command's own.
    pub made: bool,
}

#[derive(Debug, Default)]
pub struct Trace {
    pub paths: BTreeMap<PathBuf, Seen>,
    /// Why the paths are not everything the command depends on. Empty: they are.
    pub incomplete: BTreeSet<String>,
    pub processes: usize,
    pub stops: usize,
    pub exit: i32,
    /// Every process and thread followed.
    ours: BTreeSet<i32>,
}

const TRACED: &[i64] = &[
    libc::SYS_open, libc::SYS_openat, libc::SYS_openat2, libc::SYS_creat, libc::SYS_stat, libc::SYS_lstat,
    libc::SYS_newfstatat, libc::SYS_statx, libc::SYS_access, libc::SYS_faccessat, libc::SYS_faccessat2,
    libc::SYS_readlink, libc::SYS_readlinkat, libc::SYS_execve, libc::SYS_execveat, libc::SYS_getdents,
    libc::SYS_getdents64, libc::SYS_truncate, libc::SYS_rename, libc::SYS_renameat, libc::SYS_renameat2,
    libc::SYS_link, libc::SYS_linkat, libc::SYS_symlink, libc::SYS_symlinkat, libc::SYS_mkdir, libc::SYS_mkdirat,
    libc::SYS_unlink, libc::SYS_unlinkat, libc::SYS_rmdir, libc::SYS_statfs, libc::SYS_getxattr, libc::SYS_lgetxattr,
    libc::SYS_connect, libc::SYS_mount, libc::SYS_chroot, libc::SYS_pivot_root, libc::SYS_setns,
    libc::SYS_unshare, libc::SYS_open_by_handle_at, libc::SYS_open_tree, libc::SYS_ptrace, libc::SYS_inotify_add_watch,
    libc::SYS_sendto, libc::SYS_sendmsg, libc::SYS_sendmmsg,
];
/// Reads through a ring no filter sees. Refused as an old kernel would, so programs fall back.
const REFUSED: &[i64] = &[libc::SYS_io_uring_setup];

fn check(rc: i64) -> io::Result<i64> {
    if rc < 0 { Err(io::Error::last_os_error()) } else { Ok(rc) }
}

/// Allow all but TRACED and REFUSED. Another architecture's numbers mean other calls: each
/// one stops, and the tracer marks the trace incomplete.
fn filter() -> Vec<libc::sock_filter> {
    const LD: u16 = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16;
    const JEQ: u16 = (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16;
    const JGE: u16 = (libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K) as u16;
    const RET: u16 = (libc::BPF_RET | libc::BPF_K) as u16;
    const X86_64: u32 = 0xC000_003E;
    let op = |code, jt, jf, k| libc::sock_filter { code, jt, jf, k };
    let mut f = vec![
        op(LD, 0, 0, offset_of!(libc::seccomp_data, arch) as u32),
        op(JEQ, 1, 0, X86_64),
        op(RET, 0, 0, libc::SECCOMP_RET_TRACE | FOREIGN),
        op(LD, 0, 0, offset_of!(libc::seccomp_data, nr) as u32),
        op(JGE, 0, 1, 0x4000_0000), // x32
        op(RET, 0, 0, libc::SECCOMP_RET_TRACE | FOREIGN),
    ];
    for (calls, action) in [(REFUSED, libc::SECCOMP_RET_ERRNO | libc::ENOSYS as u32), (TRACED, libc::SECCOMP_RET_TRACE)] {
        for nr in calls {
            f.push(op(JEQ, 0, 1, *nr as u32));
            f.push(op(RET, 0, 0, action));
        }
    }
    f.push(op(RET, 0, 0, libc::SECCOMP_RET_ALLOW));
    f
}
const FOREIGN: u32 = 1;

fn text(pid: i32, addr: u64) -> Option<PathBuf> {
    if addr == 0 {
        return None;
    }
    let (mut out, mut at) = (vec![], addr);
    // To the page's end each time: the next page may not be mapped.
    while out.len() < libc::PATH_MAX as usize {
        let n = 4096 - (at % 4096) as usize;
        let mut b = vec![0u8; n];
        let to = libc::iovec { iov_base: b.as_mut_ptr().cast(), iov_len: n };
        let from = libc::iovec { iov_base: at as *mut _, iov_len: n };
        let got = unsafe { libc::process_vm_readv(pid, &to, 1, &from, 1, 0) };
        if got <= 0 {
            return None;
        }
        let b = &b[..got as usize];
        if let Some(z) = b.iter().position(|c| *c == 0) {
            out.extend_from_slice(&b[..z]);
            return Some(PathBuf::from(OsStr::from_bytes(&out)));
        }
        out.extend_from_slice(b);
        at += got as u64;
    }
    None
}

/// `/dev/fd` and the standard streams are links to the reader's own descriptors: followed from
/// here they would name this process's.
fn descriptor(p: PathBuf) -> PathBuf {
    let own = Path::new("/proc/self/fd");
    match p.to_str() {
        Some("/dev/stdin") => own.join("0"),
        Some("/dev/stdout") => own.join("1"),
        Some("/dev/stderr") => own.join("2"),
        _ => match p.strip_prefix("/dev/fd") {
            Ok(rest) if rest.as_os_str().is_empty() => own.into(),
            Ok(rest) => own.join(rest),
            Err(_) => p,
        },
    }
}

/// Absolute, without `.` and empty parts. `..` stays when what precedes it is a symlink,
/// because there it does not mean the parent of the name.
fn plain(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if !out.is_symlink() && !out.ends_with("..") => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

pub fn found(p: &Path) -> Found {
    match std::fs::metadata(p) {
        Ok(m) if m.is_file() => Found::File { len: m.len(), mtime_ns: m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128, ino: m.ino() },
        Ok(m) if m.is_dir() => Found::Dir,
        Ok(_) => Found::Other,
        Err(_) => Found::Absent,
    }
}

#[derive(Clone, Copy)]
enum Touch { Look, Read, List, Write, Make }

impl Trace {
    fn touch(&mut self, p: PathBuf, how: Touch) {
        let first = || found(&p);
        let e = self.paths.entry(p.clone()).or_insert_with(|| Seen { first: first(), read: false, listed: false, written: false, made: false });
        match how {
            Touch::Look => {}
            Touch::Read => e.read = true,
            Touch::List => e.listed = true,
            Touch::Write => e.written = true,
            Touch::Make => { e.written = true; e.made |= e.first == Found::Absent }
        }
    }
    fn lost(&mut self, why: impl Into<String>) {
        self.incomplete.insert(why.into());
    }

    fn at(&mut self, pid: i32, dirfd: i64, addr: u64, how: Touch) {
        let Some(p) = text(pid, addr) else {
            // NULL is a feature probe (Rust's statx) or fails; anything else is unreadable.
            if addr != 0 { self.lost("a path argument could not be read"); }
            return;
        };
        if p.as_os_str().is_empty() {
            return; // the descriptor itself, already seen when it was opened
        }
        let full = if p.is_absolute() { p } else {
            let link = if dirfd as i32 == libc::AT_FDCWD { format!("/proc/{pid}/cwd") } else { format!("/proc/{pid}/fd/{}", dirfd as i32) };
            match std::fs::read_link(&link) {
                Ok(d) => d.join(p),
                Err(_) => return, // a bad descriptor: the call fails whatever the disk holds
            }
        };
        match self.through_proc(pid, descriptor(plain(&full))) {
            Ok(p) => self.touch(p, how),
            Err(why) => self.lost(why),
        }
    }

    /// `/proc/<pid>/cwd/x`, `root/x` and `fd/N/x` are files on the disk under another name: the
    /// name they have there. The rest of a followed process's own directory stays as it is,
    /// for the reader to ignore; another process's is state no file here shows.
    fn through_proc(&self, pid: i32, p: PathBuf) -> Result<PathBuf, String> {
        let Some(mut rest) = p.to_str().and_then(|p| p.strip_prefix("/proc/")) else { return Ok(p) };
        let mut take = || {
            let (first, after) = rest.split_once('/').unwrap_or((rest, ""));
            rest = after;
            first
        };
        let who = match take() {
            "self" | "thread-self" => pid,
            n => match n.parse() { Ok(n) => n, Err(_) => return Ok(p) },
        };
        if !self.ours.contains(&who) {
            return Err(format!("another process's state: {}", p.display()));
        }
        let mut at = format!("/proc/{who}");
        let mut link = take();
        if link == "task" {
            let tid = take();
            if tid.is_empty() { return Ok(p) }
            if !tid.parse().is_ok_and(|t| self.ours.contains(&t)) {
                return Err(format!("another process's state: {}", p.display()));
            }
            at += &format!("/task/{tid}");
            link = take();
        }
        match link {
            "cwd" | "root" | "exe" => at += &format!("/{link}"),
            "fd" => match take() { "" => return Ok(p), n => at += &format!("/fd/{n}") },
            "map_files" => return Err(format!("a file opened through {}", p.display())),
            _ => return Ok(p),
        }
        match std::fs::read_link(&at) {
            Ok(real) if real.is_absolute() => Ok(plain(&real.join(rest))),
            _ => Ok(p), // a pipe or socket, or gone
        }
    }

    fn call(&mut self, pid: i32, r: &libc::user_regs_struct) {
        const CWD: i64 = libc::AT_FDCWD as i64;
        let (a, b, c, d) = (r.rdi, r.rsi, r.rdx, r.r10);
        let opened = |flags: u64| {
            let f = flags as i32;
            // O_TRUNC never shows the old contents; O_RDWR may.
            if f & libc::O_ACCMODE == libc::O_WRONLY { (false, true) } else { (true, f & libc::O_ACCMODE == libc::O_RDWR || f & libc::O_CREAT != 0) }
        };
        let open = |t: &mut Self, dir: i64, path: u64, flags: u64| {
            let (read, write) = opened(flags);
            if read { t.at(pid, dir, path, Touch::Read); }
            let excl = libc::O_CREAT | libc::O_EXCL;
            if write { t.at(pid, dir, path, if flags as i32 & excl == excl { Touch::Make } else { Touch::Write }); }
        };
        match r.orig_rax as i64 {
            libc::SYS_open => open(self, CWD, a, b),
            libc::SYS_creat | libc::SYS_truncate => self.at(pid, CWD, a, Touch::Write),
            libc::SYS_openat => open(self, a as i64, b, c),
            libc::SYS_openat2 => {
                let mut how = [0u64; 3];
                let to = libc::iovec { iov_base: how.as_mut_ptr().cast(), iov_len: 24 };
                let from = libc::iovec { iov_base: c as *mut _, iov_len: 24 };
                if unsafe { libc::process_vm_readv(pid, &to, 1, &from, 1, 0) } == 24 && how[2] == 0 { open(self, a as i64, b, how[0]) } else { self.lost("openat2 with resolve flags") }
            }
            libc::SYS_stat | libc::SYS_lstat | libc::SYS_access | libc::SYS_readlink | libc::SYS_statfs | libc::SYS_getxattr | libc::SYS_lgetxattr => self.at(pid, CWD, a, Touch::Look),
            libc::SYS_newfstatat | libc::SYS_statx | libc::SYS_faccessat | libc::SYS_faccessat2 | libc::SYS_readlinkat => self.at(pid, a as i64, b, Touch::Look),
            libc::SYS_inotify_add_watch => self.at(pid, CWD, b, Touch::Look),
            libc::SYS_execve => self.at(pid, CWD, a, Touch::Read),
            libc::SYS_execveat => self.at(pid, a as i64, b, Touch::Read),
            libc::SYS_getdents | libc::SYS_getdents64 => {
                if let Ok(p) = std::fs::read_link(format!("/proc/{pid}/fd/{}", a as i32)) { self.touch(p, Touch::List) }
            }
            libc::SYS_rename | libc::SYS_link => { self.at(pid, CWD, a, Touch::Read); self.at(pid, CWD, a, Touch::Write); self.at(pid, CWD, b, Touch::Write) }
            libc::SYS_renameat | libc::SYS_renameat2 | libc::SYS_linkat => { self.at(pid, a as i64, b, Touch::Read); self.at(pid, a as i64, b, Touch::Write); self.at(pid, c as i64, d, Touch::Write) }
            libc::SYS_symlink => self.at(pid, CWD, b, Touch::Write),
            libc::SYS_symlinkat => self.at(pid, b as i64, c, Touch::Write),
            libc::SYS_mkdir => self.at(pid, CWD, a, Touch::Make),
            libc::SYS_mkdirat => self.at(pid, a as i64, b, Touch::Make),
            libc::SYS_unlink | libc::SYS_rmdir => self.at(pid, CWD, a, Touch::Write),
            libc::SYS_unlinkat => self.at(pid, a as i64, b, Touch::Write),
            // An address given to a send needs no connect().
            libc::SYS_sendto => if r.r8 != 0 { self.lost("a message sent to an address") },
            libc::SYS_sendmsg | libc::SYS_sendmmsg => {
                // msghdr begins with the address pointer; sendmmsg's messages may differ.
                let n = if r.orig_rax as i64 == libc::SYS_sendmsg { 1 } else { c as usize };
                let each = if n == 1 { size_of::<libc::msghdr>() } else { size_of::<libc::mmsghdr>() };
                for i in 0..n.min(1024) {
                    let mut to_addr = 0u64;
                    let to = libc::iovec { iov_base: (&raw mut to_addr).cast(), iov_len: 8 };
                    let from = libc::iovec { iov_base: (b + (i * each) as u64) as *mut _, iov_len: 8 };
                    if unsafe { libc::process_vm_readv(pid, &to, 1, &from, 1, 0) } != 8 || to_addr != 0 {
                        return self.lost("a message sent to an address");
                    }
                }
            }
            libc::SYS_connect => self.connect(pid, b, c),
            libc::SYS_unshare => if a as i32 & libc::CLONE_NEWNS != 0 { self.lost("a private mount namespace") },
            libc::SYS_mount | libc::SYS_chroot | libc::SYS_pivot_root | libc::SYS_setns | libc::SYS_open_tree => self.lost("mounts or roots changed"),
            libc::SYS_open_by_handle_at => self.lost("a file opened by handle"),
            libc::SYS_ptrace => self.lost("a child traces processes itself"),
            nr => self.lost(format!("unexpected system call {nr}")),
        }
    }

    /// A socket that is not there is a path that was not found (nscd, on most hosts). One that
    /// is there answers from state no file here shows.
    fn connect(&mut self, pid: i32, addr: u64, len: u64) {
        let mut b = [0u8; 128];
        let n = (len as usize).min(b.len());
        let to = libc::iovec { iov_base: b.as_mut_ptr().cast(), iov_len: n };
        let from = libc::iovec { iov_base: addr as *mut _, iov_len: n };
        if n < 2 || unsafe { libc::process_vm_readv(pid, &to, 1, &from, 1, 0) } != n as isize {
            return self.lost("a socket address could not be read");
        }
        if i32::from(u16::from_ne_bytes([b[0], b[1]])) != libc::AF_UNIX {
            return self.lost("a network connection");
        }
        let name = b[2..n].split(|c| *c == 0).next().unwrap_or(&[]);
        let p = Path::new(OsStr::from_bytes(name));
        if name.is_empty() || !p.is_absolute() {
            return self.lost("a connection to an unnamed or relative socket");
        }
        self.touch(plain(p), Touch::Look);
        if self.paths[&plain(p)].first != Found::Absent {
            self.lost(format!("a connection to {}", p.display()));
        }
    }

    /// The program and loader the kernel mapped for a new image: no open() names the loader.
    fn started(&mut self, pid: i32) {
        match std::fs::read_to_string(format!("/proc/{pid}/maps")) {
            Ok(maps) => for p in maps.lines().filter_map(|l| l.find('/').map(|i| &l[i..])) { self.touch(p.into(), Touch::Read) },
            Err(_) => self.lost("a started program's files could not be read"),
        }
    }
}

/// Run `argv` and report what it read. An error means that it did not run.
pub fn run(argv: &[String]) -> io::Result<Trace> {
    run_in(argv, &std::env::vars_os().collect::<Vec<_>>())
}

/// `run` with only the variables in `env`.
fn run_in(argv: &[String], env: &[(OsString, OsString)]) -> io::Result<Trace> {
    let vars: Vec<CString> = env.iter().map(|(k, v)| CString::new([k.as_bytes(), b"=", v.as_bytes()].concat())).collect::<Result<_, _>>()?;
    let mut envp: Vec<*const libc::c_char> = vars.iter().map(|v| v.as_ptr()).collect();
    envp.push(std::ptr::null());
    let args: Vec<CString> = argv.iter().map(|a| CString::new(a.as_str())).collect::<Result<_, _>>()?;
    let mut ptrs: Vec<*const libc::c_char> = args.iter().map(|a| a.as_ptr()).collect();
    ptrs.push(std::ptr::null());
    let mut rules = filter();
    let prog = libc::sock_fprog { len: rules.len() as u16, filter: rules.as_mut_ptr() };
    if ptrs.len() < 2 {
        return Err(io::Error::other("read-trace: no command"));
    }
    #[cfg(test)]
    let refuse = tests::REFUSE.get();
    #[cfg(not(test))]
    let refuse = false;
    let child = check(unsafe { libc::fork() } as i64)? as i32;
    if child == 0 {
        // Only async-signal-safe calls from here to exec.
        unsafe {
            if libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0) != 0 || refuse || libc::raise(libc::SIGSTOP) != 0
                || libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                || libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &prog as *const _) != 0
            {
                libc::_exit(125);
            }
            libc::execvpe(ptrs[0], ptrs.as_ptr(), envp.as_ptr());
            libc::_exit(127);
        }
    }
    let mut t = Trace::default();
    let mut live: HashMap<i32, ()> = HashMap::new();
    let mut ran = false;
    let mut st = 0;
    check(unsafe { libc::waitpid(child, &mut st, libc::__WALL) } as i64)?;
    if libc::WIFEXITED(st) {
        return Err(io::Error::other("ptrace was refused"));
    }
    let opts = libc::PTRACE_O_TRACESECCOMP | libc::PTRACE_O_TRACEFORK | libc::PTRACE_O_TRACEVFORK
        | libc::PTRACE_O_TRACECLONE | libc::PTRACE_O_TRACEEXEC | libc::PTRACE_O_EXITKILL;
    check(unsafe { libc::ptrace(libc::PTRACE_SETOPTIONS, child, 0, opts) })?;
    check(unsafe { libc::ptrace(libc::PTRACE_CONT, child, 0, 0) })?;
    live.insert(child, ());
    t.ours.insert(child);
    t.processes = 1;
    loop {
        // This thread's children only: another thread's are not ours to reap.
        let pid = unsafe { libc::waitpid(-1, &mut st, libc::__WALL | libc::__WNOTHREAD) };
        if pid < 0 {
            match io::Error::last_os_error() {
                e if e.raw_os_error() == Some(libc::EINTR) => continue,
                e if e.raw_os_error() == Some(libc::ECHILD) => break,
                e => return Err(e),
            }
        }
        if libc::WIFEXITED(st) || libc::WIFSIGNALED(st) {
            live.remove(&pid);
            if pid == child {
                if !ran && libc::WIFEXITED(st) && libc::WEXITSTATUS(st) == 125 {
                    return Err(io::Error::other("ptrace or seccomp was refused"));
                }
                t.exit = if libc::WIFEXITED(st) { libc::WEXITSTATUS(st) } else { 128 + libc::WTERMSIG(st) };
            }
            continue;
        }
        let sig = libc::WSTOPSIG(st);
        let mut deliver = 0;
        match st >> 16 {
            libc::PTRACE_EVENT_SECCOMP => {
                t.stops += 1;
                let mut foreign: libc::c_ulong = 0;
                let mut r: libc::user_regs_struct = unsafe { zeroed() };
                unsafe { libc::ptrace(libc::PTRACE_GETEVENTMSG, pid, 0, &mut foreign) };
                if foreign as u32 == FOREIGN { t.lost("a 32-bit program"); }
                else if unsafe { libc::ptrace(libc::PTRACE_GETREGS, pid, 0, &mut r) } == 0 { t.call(pid, &r) }
                else { t.lost("a process died inside a call") }
            }
            libc::PTRACE_EVENT_EXEC => { ran = true; t.started(pid) }
            libc::PTRACE_EVENT_FORK | libc::PTRACE_EVENT_VFORK | libc::PTRACE_EVENT_CLONE => {
                let mut new: libc::c_ulong = 0;
                unsafe { libc::ptrace(libc::PTRACE_GETEVENTMSG, pid, 0, &mut new) };
                t.ours.insert(new as i32);
            }
            0 => {
                // A new process or thread announces itself with a SIGSTOP of its own.
                // Its parent's fork event may come after it.
                if live.insert(pid, ()).is_none() { t.ours.insert(pid); t.processes += 1; if sig != libc::SIGSTOP { deliver = sig; } }
                else if matches!(sig, libc::SIGSTOP | libc::SIGTSTP | libc::SIGTTIN | libc::SIGTTOU) {
                    // Job control needs PTRACE_SEIZE to model; nothing we record uses it.
                    t.lost("a process was stopped by a signal");
                } else { deliver = sig }
            }
            _ => {}
        }
        unsafe { libc::ptrace(libc::PTRACE_CONT, pid, 0, deliver) };
    }
    Ok(t)
}

/// Whether `names`, each a variable or a prefix ending in `*`, hold `var`.
pub fn kept<'a>(mut names: impl Iterator<Item = &'a str>, var: &str) -> bool {
    names.any(|n| n.strip_suffix('*').map_or(n == var, |prefix| var.starts_with(prefix)))
}

/// `test-infra read-trace --out F -- <command>`: run it, write what it read as JSON lines.
pub fn execute(argv: &[String]) -> vibeos_build::Result<i32> {
    let (out, keep, cmd) = match argv {
        [o, f, dash, cmd @ ..] if o == "--out" && dash == "--" => (f, None, cmd),
        [o, f, e, keep, dash, cmd @ ..] if o == "--out" && e == "--env" && dash == "--" => (f, Some(keep), cmd),
        _ => return Err("usage: test-infra read-trace --out <file> [--env <NAME,PREFIX*,...>] -- <command>".into()),
    };
    let env: Vec<_> = std::env::vars_os().filter(|(k, _)| keep.is_none_or(|names| k.to_str().is_some_and(|k| kept(names.split(','), k)))).collect();
    let t = match run_in(cmd, &env) {
        Ok(t) => t,
        // The check matters more than its receipt: run it plain, and say so in the trace.
        Err(e) => {
            std::fs::write(out, serde_json::json!({"incomplete":[format!("not traced: {e}")]}).to_string() + "\n")?;
            let (program, args) = cmd.split_first().ok_or("read-trace: no command")?;
            use std::os::unix::process::ExitStatusExt;
            let st = std::process::Command::new(program).args(args).env_clear().envs(env).status()?;
            return Ok(st.code().unwrap_or_else(|| 128 + st.signal().unwrap_or(0)));
        }
    };
    let mut text = serde_json::json!({"incomplete":t.incomplete,"processes":t.processes,"stops":t.stops,"exit":t.exit}).to_string() + "\n";
    for (p, s) in &t.paths {
        let Some(path) = p.to_str() else { return Err(format!("read-trace: a path is not UTF-8: {}", p.display()).into()) };
        let (kind, stamp) = match &s.first {
            Found::Absent => ("absent", String::new()),
            Found::File { len, mtime_ns, ino } => ("file", format!("{len}/{mtime_ns}/{ino}")),
            Found::Dir => ("dir", String::new()),
            Found::Other => ("other", String::new()),
        };
        text += &(serde_json::json!({"path":path,"first":kind,"stamp":stamp,"read":s.read,"listed":s.listed,"written":s.written,"made":s.made}).to_string() + "\n");
    }
    std::fs::write(out, text)?;
    Ok(t.exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    thread_local!(pub static REFUSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

    fn sh(dir: &Path, script: &str) -> Trace {
        run(&["/bin/sh".into(), "-c".into(), format!("cd {} && {script}", dir.display())]).unwrap()
    }
    fn seen<'a>(t: &'a Trace, p: &Path) -> &'a Seen {
        t.paths.get(p).unwrap_or_else(|| panic!("{} not seen", p.display()))
    }

    #[test]
    fn reads_lookups_listings_and_the_program_are_seen() {
        let d = tempfile::tempdir().unwrap();
        let d = d.path().canonicalize().unwrap();
        std::fs::create_dir(d.join("sub")).unwrap();
        std::fs::write(d.join("sub/a"), "x").unwrap();
        let t = sh(&d, "cat sub/a >/dev/null; ls sub >/dev/null; test -e sub/none; cat sub/../sub/b 2>/dev/null; exit 3");
        assert_eq!((t.exit, t.incomplete.len()), (3, 0), "{:?}", t.incomplete);
        assert!(matches!(seen(&t, &d.join("sub/a")), Seen { first: Found::File { len: 1, .. }, read: true, written: false, .. }));
        assert!(seen(&t, &d.join("sub")).listed);
        assert_eq!(seen(&t, &d.join("sub/none")).first, Found::Absent);
        assert_eq!(seen(&t, &d.join("sub/b")).first, Found::Absent);
        assert!(t.paths.iter().any(|(p, s)| s.read && p.to_string_lossy().contains("ld-linux")), "the loader");
        assert!(t.processes >= 3);
    }

    #[test]
    fn what_the_command_creates_was_absent_first() {
        let d = tempfile::tempdir().unwrap();
        let d = d.path().canonicalize().unwrap();
        std::fs::write(d.join("old"), "x").unwrap();
        let t = sh(&d, "echo hi > new; cat new >/dev/null; mv old moved; cat moved >/dev/null");
        let new = seen(&t, &d.join("new"));
        assert_eq!((&new.first, new.read, new.written), (&Found::Absent, true, true));
        // The renamed file's contents came from outside, under its old name.
        assert!(seen(&t, &d.join("old")).read);
        assert_eq!(seen(&t, &d.join("moved")).first, Found::Absent);
    }

    #[test]
    fn a_background_child_is_followed_to_its_end() {
        let d = tempfile::tempdir().unwrap();
        let d = d.path().canonicalize().unwrap();
        std::fs::write(d.join("late"), "x").unwrap();
        let t = sh(&d, "(sleep 0.3; cat late >/dev/null) & exit 0");
        assert!(seen(&t, &d.join("late")).read);
    }

    #[test]
    fn a_program_without_libc_and_a_live_socket_cannot_hide() {
        let d = tempfile::tempdir().unwrap();
        let d = d.path().canonicalize().unwrap();
        let s = std::os::unix::net::UnixListener::bind(d.join("sock")).unwrap();
        let py = format!("import socket,os,ctypes\nl=ctypes.CDLL(None)\nl.syscall({},-100,b'{}/raw',0,0)\ns=socket.socket(socket.AF_UNIX)\ns.connect('{}/sock')", libc::SYS_openat, d.display(), d.display());
        let t = run(&["python3".into(), "-I".into(), "-c".into(), py]).unwrap();
        drop(s);
        assert_eq!(t.exit, 0);
        assert_eq!(seen(&t, &d.join("raw")).first, Found::Absent);
        assert!(t.incomplete.iter().any(|w| w.contains("sock")), "{:?}", t.incomplete);
    }

    #[test]
    fn a_missing_socket_is_a_path_not_found_and_a_ring_is_refused() {
        let py = format!("import socket,ctypes\nl=ctypes.CDLL(None,use_errno=True)\nassert l.syscall({},1,0)==-1 and ctypes.get_errno()==38\ntry: socket.socket(socket.AF_UNIX).connect('/nonexistent/s')\nexcept FileNotFoundError: pass", libc::SYS_io_uring_setup);
        let t = run(&["python3".into(), "-I".into(), "-c".into(), py]).unwrap();
        assert_eq!((t.exit, t.incomplete.len()), (0, 0), "{:?}", t.incomplete);
        assert_eq!(seen(&t, Path::new("/nonexistent/s")).first, Found::Absent);
    }

    #[test]
    fn a_file_reached_through_proc_is_the_file_on_disk() {
        let d = tempfile::tempdir().unwrap();
        let d = d.path().canonicalize().unwrap();
        std::fs::create_dir(d.join("sub")).unwrap();
        for f in ["cwd", "root", "fd", "bare", "task", "dev", "in"] { std::fs::write(d.join("sub").join(f), "x").unwrap(); }
        let t = sh(&d, &format!("cat < /proc/self/cwd/sub/cwd; cat < /proc/$$/root{0}/sub/root; exec 5<{0}/sub 6<sub/bare < {0}/sub/in; cat < /proc/self/fd/5/fd; cat < /proc/self/fd/6; cat < /proc/self/task/$$/cwd/sub/task; cat < /dev/fd/5/dev; cat < /dev/stdin; cat < /proc/self/status > /dev/null", d.display()));
        assert_eq!((t.exit, t.incomplete.len()), (0, 0), "{:?}", t.incomplete);
        for f in ["cwd", "root", "fd", "bare", "task", "dev", "in"] { assert!(seen(&t, &d.join("sub").join(f)).read, "{f}"); }
        let t = sh(&d, &format!("test -e /proc/{}/status", std::process::id()));
        assert!(t.incomplete.iter().any(|w| w.contains("another process")), "{:?}", t.incomplete);
    }

    #[test]
    fn a_command_gets_only_the_variables_named_for_it() {
        let d = tempfile::tempdir().unwrap();
        let (out, got) = (d.path().join("t"), d.path().join("env"));
        for refuse in [false, true] {
            REFUSE.set(refuse);
            let argv = ["--out", out.to_str().unwrap(), "--env", "PATH,CARGO_MANIFEST_*", "--", "sh", "-c", &format!("env > {}", got.display())];
            let rc = execute(&argv.map(String::from)).unwrap();
            REFUSE.set(false);
            let env = std::fs::read_to_string(&got).unwrap();
            // The shell sets a few of its own.
            let names: Vec<&str> = env.lines().filter_map(|l| l.split_once('=')).map(|l| l.0).filter(|n| !matches!(*n, "PWD" | "OLDPWD" | "SHLVL" | "_")).collect();
            assert!(rc == 0 && names.contains(&"PATH") && names.contains(&"CARGO_MANIFEST_DIR"), "{names:?}");
            assert!(names.iter().all(|n| *n == "PATH" || n.starts_with("CARGO_MANIFEST_")), "{names:?}");
        }
    }

    #[test]
    fn a_message_to_an_address_is_seen_and_one_on_a_pair_is_not_marked() {
        let py = |body: &str| run(&["python3".into(), "-I".into(), "-c".into(), format!("import socket\n{body}")]).unwrap();
        let udp = "u=socket.socket(socket.AF_INET,socket.SOCK_DGRAM)\n";
        for send in ["u.sendto(b'x',('127.0.0.1',9))", "u.sendmsg([b'x'],[],0,('127.0.0.1',9))"] {
            let t = py(&format!("{udp}{send}"));
            assert!(t.exit == 0 && t.incomplete.iter().any(|w| w.contains("sent to an address")), "{send}: {:?}", t.incomplete);
        }
        let t = py("a,b=socket.socketpair()\na.send(b'x')\na.sendmsg([b'y'])\nassert b.recv(9)");
        assert_eq!((t.exit, t.incomplete.len()), (0, 0), "{:?}", t.incomplete);
    }

    #[test]
    fn a_command_runs_plain_where_tracing_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let out = d.path().join("t").to_string_lossy().into_owned();
        assert_eq!({ REFUSE.set(true); let rc = execute(&["--out".into(), out.clone(), "--".into(), "/bin/sh".into(), "-c".into(), "exit 6".into()]).unwrap(); REFUSE.set(false); rc }, 6);
        assert!(std::fs::read_to_string(&out).unwrap().contains("not traced"));
    }

    #[test]
    fn signals_and_exit_codes_pass_through() {
        assert_eq!(run(&["/bin/sh".into(), "-c".into(), "kill -TERM $$".into()]).unwrap().exit, 128 + libc::SIGTERM);
        assert_eq!(run(&["/bin/sh".into(), "-c".into(), "trap 'exit 7' USR1; kill -USR1 $$; exit 1".into()]).unwrap().exit, 7);
        assert_eq!(run(&["/nonexistent/program".into()]).unwrap().exit, 127);
    }
}
