//! Process-scoped compiler admission. Locks, not PID existence, are authoritative.
mod admission;
#[allow(dead_code)]
mod build_policy;
mod cache_memory;
mod grow;
mod lanes;
mod memory;
mod profiles;
mod steps;
mod telemetry;
mod waits;
use std::{
    collections::HashMap,
    env,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::{fd::AsRawFd, unix::process::ExitStatusExt},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    rc::Rc,
    sync::atomic::{AtomicU32, AtomicU64, Ordering},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
unsafe extern "C" {
    fn flock(fd: i32, op: i32) -> i32;
    fn fork() -> i32;
    fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    fn _exit(code: i32) -> !;
    fn mmap(
        address: *mut std::ffi::c_void,
        length: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: std::ffi::c_long,
    ) -> *mut std::ffi::c_void;
    fn munmap(address: *mut std::ffi::c_void, length: usize) -> i32;
    fn syscall(number: std::ffi::c_long, ...) -> std::ffi::c_long;
}
#[cfg(target_arch = "x86_64")]
const SYS_FUTEX: std::ffi::c_long = 202;
#[cfg(target_arch = "aarch64")]
const SYS_FUTEX: std::ffi::c_long = 98;
#[cfg(target_arch = "x86")]
const SYS_FUTEX: std::ffi::c_long = 240;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "x86")))]
compile_error!("host-jobs needs the Linux futex syscall number for this host architecture");
#[repr(C)]
struct Timespec {
    seconds: std::ffi::c_long,
    nanos: std::ffi::c_long,
}
/// All waiters share one futex word: no per-user inotify-instance consumption.
/// Generation capture precedes admission; FUTEX_WAIT checks it atomically so a
/// transition between the scan and sleeping cannot be lost.
#[repr(C)]
struct EventState {
    generation: AtomicU32,
    dirty: AtomicU32,
    dispatched: AtomicU32,
    reap_after: AtomicU64,
}
struct Wakeup(*mut EventState);
impl Wakeup {
    fn new(root: &Path) -> io::Result<Self> {
        let file = open(&root.join("jobs.wake-v2"))?;
        lock(&file, false)?;
        match file.metadata()?.len() {
            0 => file.set_len(24)?,
            24 => {}
            _ => return Err(io::Error::other("invalid jobs.wake size")),
        }
        let address = unsafe { mmap(std::ptr::null_mut(), 24, 3, 1, file.as_raw_fd(), 0) }; // READ|WRITE, SHARED
        if address as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        // mmap retains the open file description: closing the fd alone does
        // not release this initialization flock while the mapping survives.
        if unsafe { flock(file.as_raw_fd(), 8) } < 0 {
            unsafe {
                munmap(address, 24);
            }
            return Err(io::Error::last_os_error());
        }
        Ok(Self(address.cast()))
    }
    fn state(&self) -> &EventState {
        unsafe { &*self.0 }
    }
    fn needs_dispatch(&self) -> bool {
        self.state().dispatched.load(Ordering::Acquire)
            != self.state().dirty.load(Ordering::Acquire)
            || now() >= self.state().reap_after.load(Ordering::Acquire)
    }
    fn request(&self) {
        self.state().dirty.fetch_add(1, Ordering::Release);
    }
    fn dispatched(&self, observed: u32) {
        self.state().dispatched.store(observed, Ordering::Release);
    }
    fn generation(&self) -> u32 {
        self.state().generation.load(Ordering::Acquire)
    }
    fn notify(&self) -> io::Result<()> {
        self.state().generation.fetch_add(1, Ordering::Release);
        if unsafe { syscall(SYS_FUTEX, self.0, 1i32, i32::MAX) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    fn wait(&self, observed: u32) -> io::Result<()> {
        let timeout = Timespec {
            seconds: 1,
            nanos: 0,
        };
        if unsafe {
            syscall(
                SYS_FUTEX,
                self.0,
                0i32,
                observed,
                &timeout as *const Timespec,
            )
        } < 0
        {
            let error = io::Error::last_os_error();
            // EAGAIN means a notification preceded WAIT; EINTR and ETIMEDOUT
            // recheck legacy locks, crashed owners, and starvation aging.
            if !matches!(error.raw_os_error(), Some(11 | 4 | 110)) {
                return Err(error);
            }
        }
        Ok(())
    }
}
impl Drop for Wakeup {
    fn drop(&mut self) {
        unsafe {
            munmap(self.0.cast(), 24);
        }
    }
}
const EX: i32 = 2;
const NB: i32 = 4;
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
fn open(p: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(p)
}
fn lock(f: &File, nonblock: bool) -> io::Result<bool> {
    if unsafe { flock(f.as_raw_fd(), EX | if nonblock { NB } else { 0 }) } == 0 {
        return Ok(true);
    }
    let e = io::Error::last_os_error();
    if nonblock && e.kind() == io::ErrorKind::WouldBlock {
        Ok(false)
    } else {
        Err(e)
    }
}
fn positive(key: &str, default: usize) -> io::Result<usize> {
    match env::var(key) {
        Ok(s) => build_policy::positive(key, &s).map_err(io::Error::other),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(e) => Err(io::Error::other(e)),
    }
}
/// Like `positive`, but 0 is a value: `VIBEOS_HOST_JOB_LAND_RESERVE=0` disables
/// the landing reserve, the same as `VIBEOS_LAND_BOOT_RESERVE=0` for boots.
fn non_negative(key: &str, default: usize) -> io::Result<usize> {
    match env::var(key) {
        Ok(s) => s
            .parse::<usize>()
            .map_err(|_| io::Error::other(format!("{key} must be a non-negative integer"))),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(e) => Err(io::Error::other(e)),
    }
}
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
struct Broker {
    root: PathBuf,
    slots: usize,
    /// `VIBEOS_HOST_CPU_LEASES`' default: the policy's, else 4.
    leases: usize,
    links: usize,
    memory: admission::Policy,
    wakeup: Rc<Wakeup>,
}
/// Wake after releasing the mutex. Waking while locked lets a recipient lose
/// try_lock and sleep on the already-updated event until the aging timeout.
struct JobGuard {
    file: File,
    wakeup: Rc<Wakeup>,
}
impl JobGuard {
    fn take(path: &Path, wakeup: &Rc<Wakeup>, nonblock: bool) -> io::Result<Option<Self>> {
        let file = open(path)?;
        if lock(&file, nonblock)? {
            Ok(Some(Self {
                file,
                wakeup: Rc::clone(wakeup),
            }))
        } else {
            Ok(None)
        }
    }
}
impl Drop for JobGuard {
    fn drop(&mut self) {
        unsafe {
            flock(self.file.as_raw_fd(), 8);
        }
        if let Err(e) = self.wakeup.notify() {
            eprintln!("host-jobs: queue wake failed: {e}");
        }
    }
}
struct Ticket {
    path: PathBuf,
    file: File,
    kind: String,
    meta: String,
    /// What the estimate was made from, so a waiting ticket can be re-estimated: a profile
    /// corrected while it waits (`--forget-profile`) must reach tickets already in line.
    /// None for a nested ticket, whose 0 is a policy, not a measurement.
    estimate_from: Option<(Vec<std::ffi::OsString>, String)>,
    last_estimate: std::time::Instant,
    wakeup: Rc<Wakeup>,
    mutex_path: PathBuf,
}
impl Drop for Ticket {
    fn drop(&mut self) {
        let result = (|| -> io::Result<()> {
            let _guard = JobGuard::take(&self.mutex_path, &self.wakeup, false)?.unwrap();
            match fs::remove_file(&self.path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
            self.wakeup.request();
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!("host-jobs: completion notification failed: {e}");
        }
    }
}
impl Broker {
    fn new() -> io::Result<Self> {
        let root = PathBuf::from(
            env::var_os("VIBEOS_HOSTLOCK_DIR")
                .unwrap_or_else(|| "/tmp/vibeos-qemu-locks/host".into()),
        );
        // The host policy governs every brokered job, not just the builds `vibeos-cli build`
        // hands it to as `VIBEOS_HOST_JOB_SLOTS` (build_policy::active). The variable still
        // wins: the build exports the same numbers, and tests set their own.
        let policy = match env::var_os("VIBEOS_HOST_JOB_SLOTS") {
            Some(_) => None,
            None => build_policy::active(&[env::current_exe()?, env::current_dir()?])
                .map_err(io::Error::other)?,
        };
        let slots = positive(
            "VIBEOS_HOST_JOB_SLOTS",
            policy.map_or(thread::available_parallelism()?.get(), |p| p.slots()),
        )?;
        let leases = policy.map_or(4, |p| p.leases);
        let mem = fs::read_to_string("/proc/meminfo")?
            .lines()
            .find_map(|l| {
                l.strip_prefix("MemAvailable:")
                    .and_then(|s| s.split_whitespace().next())
                    .and_then(|s| s.parse::<usize>().ok())
            })
            .ok_or_else(|| io::Error::other("MemAvailable missing"))?;
        let links = positive(
            "VIBEOS_HOST_LINK_SLOTS",
            (slots / 4).max(1).min((mem / (2 * 1024 * 1024)).max(1)),
        )?;
        fs::create_dir_all(root.join("jobs"))?;
        let wakeup = Rc::new(Wakeup::new(&root)?);
        Ok(Self {
            root,
            slots,
            leases,
            links,
            memory: admission::Policy::read()?,
            wakeup,
        })
    }
    fn mutex(&self) -> io::Result<JobGuard> {
        Ok(JobGuard::take(&self.root.join("jobs.lock"), &self.wakeup, false)?.unwrap())
    }
    /// The CPU slots a `--cpus N` job may ask for: at most what lanes may hold while a gate
    /// runs (`slots - reserve`), so a weighted lane job can always start eventually.
    fn clamp_weight(&self, want: usize) -> io::Result<usize> {
        let reserve = non_negative("VIBEOS_HOST_JOB_LAND_RESERVE", self.slots / 2)?
            .min(self.slots.saturating_sub(1));
        Ok(want.clamp(1, (self.slots - reserve).max(1)))
    }
    fn ticket(
        &self,
        kind: &str,
        args: &[std::ffi::OsString],
        cpus: usize,
        cpu_min: Option<usize>,
    ) -> io::Result<Ticket> {
        let key = profiles::identity(kind, args);
        // Nested under a running job (a pytest that launches its own brokered compiles):
        // the parent's reservation, and the peak it learns, already cover this process
        // tree, and the parent cannot finish until this does. Charging it again, or
        // queueing it FIFO behind strangers, closes a cycle: parents hold memory, an aged
        // head that does not fit stops backfill, and the parents' children wait behind it
        // (the fleet stall of 2026-12-08 02:00).
        let nested = ancestor_grant(&self.root.join("jobs"));
        let estimate = match nested {
            Some(_) => 0,
            None => admission::estimate(kind, args, &self.root, &key)?,
        };
        if estimate > self.memory.budget {
            return Err(io::Error::other(format!("job requests {} MiB but memory budget is {} MiB; adjust VIBEOS_HOST_JOB_MEMORY_MIB or VIBEOS_HOST_MEMORY_MIB", estimate / 1024, self.memory.budget / 1024)));
        }
        let _guard = self.mutex()?;
        let class = env::var("VIBEOS_JOB_CLASS")
            .ok()
            .or_else(|| nested.as_ref().map(|(_, class)| class.clone()))
            .unwrap_or_else(|| "interactive".into());
        let rank = rank_of(&class).ok_or_else(|| {
            io::Error::other("VIBEOS_JOB_CLASS must be interactive, integration, or background")
        })?;
        let born = now();
        let pid = std::process::id();
        let path = self
            .root
            .join("jobs")
            .join(format!("{born:020}-{rank}-{kind}-{pid}.json"));
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)?;
        lock(&file, false)?;
        let meta=format!("\"pid\":{pid},\"created_ms\":{born},\"job_class\":{},\"kind\":{},\"cwd\":{},\"repo\":{},\"lane\":{},\"owner_pid\":{},\"launcher_pid\":{},\"run_dir\":{},\"cpu_limit\":{},\"link_limit\":{},\"argv\":[{}]",quote(&class),quote(kind),quote(&env::current_dir()?.to_string_lossy()),quote(&env::var("VIBEOS_JOB_REPO").unwrap_or_default()),quote(&lanes::own()),quote(&env::var("VIBEOS_JOB_OWNER_PID").unwrap_or_default()),quote(&env::var("VIBEOS_JOB_LAUNCHER_PID").unwrap_or_default()),quote(&env::var("VIBEOS_JOB_RUN").unwrap_or_default()),self.slots,self.links,args.iter().map(|s|quote(&s.to_string_lossy())).collect::<Vec<_>>().join(","));
        let meta = format!(
            "{meta},\"memory_kib\":{estimate},\"memory_budget_kib\":{},\"memory_headroom_kib\":{},\"profile\":{}",
            self.memory.budget,
            self.memory.headroom,
            quote(&key)
        );
        let meta = if cpus > 1 {
            format!("{meta},\"cpu_weight\":{cpus}")
        } else {
            meta
        };
        let meta = match cpu_min {
            Some(m) => format!("{meta},\"cpu_min\":{m}"),
            None => meta,
        };
        // Learned short (profiles::is_short): it dispatches ahead of long tickets of its own
        // rank (`dispatch_order`). Unknown commands are long.
        let meta = if nested.is_none()
            && env::var("VIBEOS_HOST_JOB_SJF").as_deref() != Ok("0")
            && profiles::is_short(&self.root.join("memory-profiles"), &key)
        {
            format!("{meta},\"short\":true")
        } else {
            meta
        };
        let meta = match &nested {
            Some((parent, _)) => format!("{meta},\"nested_in\":{parent}"),
            None => meta,
        };
        write!(file, "{{{meta},\"state\":\"waiting\"}}")?;
        self.wakeup.request();
        Ok(Ticket {
            path,
            file,
            kind: kind.into(),
            meta,
            estimate_from: nested.is_none().then(|| (args.to_vec(), key.clone())),
            last_estimate: std::time::Instant::now(),
            wakeup: Rc::clone(&self.wakeup),
            mutex_path: self.root.join("jobs.lock"),
        })
    }
    fn rows(&self) -> io::Result<Vec<Row>> {
        let mut rows = Vec::new();
        for entry in fs::read_dir(self.root.join("jobs"))? {
            let p = entry?.path();
            if p.extension().is_none_or(|x| x != "json") {
                continue;
            }
            // Lock identity, not PID liveness, determines stale tickets.
            let f = match File::open(&p) {
                Ok(f) => f,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            if lock(&f, true)? {
                match fs::remove_file(&p) {
                    Ok(()) => self.wakeup.request(),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e),
                }
                let _ = fs::remove_file(grow::uses_path(&p));
                let live = self.root.join("memory-live").join(p.file_name().unwrap());
                match fs::remove_file(live) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e),
                }
                continue;
            }
            let stem = p.file_stem().unwrap().to_string_lossy();
            let parts: Vec<_> = stem.split('-').collect();
            if parts.len() != 4 {
                return Err(io::Error::other(format!("invalid ticket {}", p.display())));
            }
            let born = parts[0].parse().map_err(io::Error::other)?;
            let rank = parts[1].parse().map_err(io::Error::other)?;
            let kind = parts[2].to_string();
            let body = match fs::read_to_string(&p) {
                Ok(body) => body,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            rows.push((p, born, rank, kind, body));
        }
        Ok(rows)
    }
    fn legacy_budget(&self) -> io::Result<usize> {
        let count = positive("VIBEOS_HOST_CPU_LEASES", self.leases)?;
        let mut held = 0;
        for i in 0..count {
            let p = self.root.join(format!("cpuheavy-{i:02}"));
            if p.exists() && !lock(&open(&p)?, true)? {
                held += 1;
            }
        }
        Ok(self.slots * (count - held) / count)
    }
    /// Lock every CPU slot a grant names: its `cpu_slots`, or `first` plus, for a weighted
    /// ticket an older dispatcher granted a single slot, the lowest other free indices.
    /// None (holding nothing) when any is taken. Called under the jobs mutex.
    fn cpu_locks(&self, body: &str, first: usize) -> io::Result<Option<(Vec<File>, Vec<usize>)>> {
        let want = weight(body);
        let mut slots = numbers(body, "cpu_slots").unwrap_or_else(|| vec![first]);
        let mut locks = Vec::new();
        for &i in &slots {
            match self.slot_at("cpu", i)? {
                Some(f) => locks.push(f),
                None => return Ok(None),
            }
        }
        let limit = number(body, "cpu_limit").unwrap_or(self.slots);
        let mut i = 0;
        while slots.len() < want && i < limit {
            if !slots.contains(&i) {
                if let Some(f) = self.slot_at("cpu", i)? {
                    locks.push(f);
                    slots.push(i);
                }
            }
            i += 1;
        }
        Ok((slots.len() >= want).then_some((locks, slots)))
    }
    fn slot_at(&self, kind: &str, index: usize) -> io::Result<Option<File>> {
        let f = open(&self.root.join(format!("job-{kind}-{index:03}")))?;
        if lock(&f, true)? {
            Ok(Some(f))
        } else {
            Ok(None)
        }
    }
    fn memory_usage(
        &self,
        rows: &[(PathBuf, u64, u8, String, String)],
        exclude: Option<&Path>,
    ) -> (admission::Policy, usize, usize) {
        let mut policy = self.memory;
        let mut reserved = 0usize;
        let mut unconsumed = 0usize;
        for (path, _, _, _, body) in rows {
            policy.budget = policy
                .budget
                .min(number(body, "memory_budget_kib").unwrap_or(policy.budget));
            policy.headroom = policy
                .headroom
                .max(number(body, "memory_headroom_kib").unwrap_or(0));
            if exclude == Some(path.as_path())
                || !(body.contains("\"state\":\"active\"")
                    || body.contains("\"state\":\"granted\""))
            {
                continue;
            }
            let (rss, peak) = admission::live(&self.root, path);
            let weight = admission::requested(body).max(peak);
            reserved = reserved.saturating_add(weight);
            unconsumed = unconsumed.saturating_add(weight.saturating_sub(rss));
        }
        (policy, reserved, unconsumed)
    }
    fn dispatch(&self) -> io::Result<()> {
        self.dispatch_for(None).map(drop)
    }
    /// One pass over the queue. `growing` names a RUNNING ticket that asks for more slots: the
    /// result is those it may lock now. They are what every waiting ticket left, less what a wide
    /// one holds, within what a new job of its class could be given (`cpu_room`).
    fn dispatch_for(&self, growing: Option<&Path>) -> io::Result<Vec<usize>> {
        let requested = self.wakeup.state().dirty.load(Ordering::Acquire);
        let mut rows = self.rows()?;
        let (policy, mut reserved, mut unconsumed) = self.memory_usage(&rows, None);
        let available = memory::snapshot()?.available_kib;
        let occupied = |body: &str| {
            body.contains("\"state\":\"active\"") || body.contains("\"state\":\"granted\"")
        };
        // A weighted ticket (`--cpus N`: a pytest -n N, a cargo test --jobs N) holds N.
        // A lent grant runs on its parent's slot (see `lend` below), so it holds none.
        let mut active_cpu: usize = rows
            .iter()
            .filter(|r| occupied(&r.4) && !is_lent(&r.4))
            .map(|r| weight(&r.4))
            .sum();
        // Running ticket pid -> the CPU slot it holds, and how many children it lends it to.
        let mut slot_of: HashMap<usize, usize> = HashMap::new();
        let mut lending: HashMap<usize, usize> = HashMap::new();
        for r in rows.iter().filter(|r| occupied(&r.4)) {
            if is_lent(&r.4) {
                if let Some(p) = number(&r.4, "cpu_lent_by") {
                    *lending.entry(p).or_default() += 1;
                }
            } else if let (Some(pid), Some(slot)) =
                (number(&r.4, "pid"), number(&r.4, "cpu_slot"))
            {
                slot_of.insert(pid, slot);
            }
        }
        let mut active_links = rows
            .iter()
            .filter(|r| occupied(&r.4) && r.3 == "link")
            .count();
        let max_cpu = rows
            .iter()
            .map(|r| number(&r.4, "cpu_limit").unwrap_or(self.slots))
            .max()
            .unwrap_or(self.slots);
        let max_link = rows
            .iter()
            .map(|r| number(&r.4, "link_limit").unwrap_or(self.links))
            .max()
            .unwrap_or(self.links);
        let free = |kind: &str, count: usize| -> io::Result<Vec<usize>> {
            let key = format!("{kind}_slot");
            let mut free = Vec::new();
            for index in 0..count {
                let taken = |r: &Row| {
                    if kind == "cpu" {
                        held_slots(&r.4).contains(&index)
                    } else {
                        number(&r.4, &key) == Some(index)
                    }
                };
                if !rows.iter().any(|r| occupied(&r.4) && taken(r))
                    && self.slot_at(kind, index)?.is_some()
                {
                    free.push(index);
                }
            }
            Ok(free)
        };
        let growing = growing.and_then(|p| rows.iter().find(|r| r.0 == p)).map(|r| r.4.clone());
        let mut share = grow::Share::load(&self.root, &rows, now());
        let mut lanes = lanes::Lanes::of(&rows);
        let mut cpus = free("cpu", max_cpu)?;
        let mut links = free("link", max_link)?;
        let leases = positive("VIBEOS_HOST_CPU_LEASES", self.leases)?;
        let mut held = 0;
        for i in 0..leases {
            let p = self.root.join(format!("cpuheavy-{i:02}"));
            if p.exists() && !lock(&open(&p)?, true)? {
                held += 1;
            }
        }
        // A landing gate (job_class=integration) is the fleet's critical path: every
        // queued lane waits on it, while a lane's own build only serves that lane's
        // NEXT submission. While any integration job is present, non-landing jobs may
        // hold at most `cpu_limit - reserve` slots between them, the same way the boot
        // pool keeps half its permits for landing. With no gate running, lanes use every
        // slot. A COUNT, not an index range: the first version fenced lanes into the low
        // slot NUMBERS, so landing jobs sitting in those numbers left lanes no slot while
        // the high ones idled (and deadlocked test_runner_process_contracts in the gate).
        //
        // The reserve engages only for a landing job that can USE it: one running, or one
        // waiting that memory would admit now. A landing ticket memory holds back cannot take
        // a slot however many sit free, so fencing lanes for it idles the box: on 2026-12-12
        // the integrator's 9.3 GiB lint waited on memory while 9 slots sat reserved for it,
        // the lanes held their 9, and 51 tickets (sub-second rustc jobs mostly) waited with
        // 9 of 18 slots in use and the host ~50% idle. When memory frees it is admissible
        // again, the reserve re-engages at the next dispatch, and lanes over their share
        // simply finish. Memory admission itself is unchanged.
        let land_present = rows.iter().any(|r| {
            reserve_engaged(&r.4, occupied(&r.4), |w| {
                admission::admits(w, reserved, unconsumed, policy, available)
            })
        });
        // The mirror image: a lane ticket that could start now keeps `LANE_FLOOR` open. One that
        // memory holds back cannot use a slot, so it must not idle one either. This only asks
        // whether to offer the floor; `queue` below takes back what no lane ticket starts on.
        let lane_waiting = rows.iter().any(|r| {
            !is_landing(&r.4)
                && !is_nested(&r.4)
                && r.4.contains("\"state\":\"waiting\"")
                && admission::admits(
                    admission::requested(&r.4),
                    reserved,
                    unconsumed,
                    policy,
                    available,
                )
        });
        let mut active_lanes: usize = rows
            .iter()
            .filter(|r| occupied(&r.4) && !is_landing(&r.4) && !is_lent(&r.4))
            .map(|r| weight(&r.4))
            .sum();
        let reserve = non_negative("VIBEOS_HOST_JOB_LAND_RESERVE", self.slots / 2)?;
        let drain_after_ms =
            non_negative("VIBEOS_HOST_JOB_DRAIN_AFTER_S", DRAIN_AFTER_S)? as u64 * 1000;
        // Nested tickets first: their parents already hold grants and wait on them.
        //
        // ONE clock reading, and each key computed ONCE. The key used to call `now()` per
        // comparison, so a ticket crossing the 120 s aging line mid-sort (its rank drops
        // to 0) had two different keys inside one sort. That is not a total order, and the
        // std sort panics on it ("does not correctly implement a total order"): an
        // upstream-sync arm64 build lost amstream's spec2def that way on 2026-12-10
        // (/tmp/vibeos-cli/20261210-131625-pm6otG-build-arm64). Cached keys also make the
        // order immune to any other live state a future key might read.
        let sorted_at = now();
        let first = lanes::first_of_idle(&rows);
        rows.sort_by_cached_key(|r| {
            let rank = if first.contains(&r.0) { 0 } else { r.2 };
            let key = dispatch_order(&r.4, rank, r.1, sorted_at);
            // Before `short`, or a lane whose steps are not learned yet waits behind them all.
            ((key.0, key.1, key.2, key.3, !first.contains(&r.0)), key, r.0.clone())
        });
        // The first aged ticket memory alone holds back, and what was admitted behind it.
        let mut blocked_head: Option<usize> = None;
        // Whether a wide ticket already holds the free slots it saw (`holds_slots`).
        let mut slot_head = false;
        let mut behind_head = 0usize;
        // Why each waiting ticket did not start this pass (`dispatch-last.json`): idle slots
        // with work waiting can come from memory, the landing reserve, a wide ticket's hold,
        // an aged memory head, slot locks held outside the queue, or an oversize drain, and
        // only the dispatcher knows which. Sampling --status could not tell them apart.
        let mut why: std::collections::BTreeMap<&'static str, usize> = Default::default();
        let mut held_for_wide = 0usize;
        // The held slots no ticket behind the hold has wanted yet, and who holds them.
        let mut hold_unclaimed = 0usize;
        let mut holder = None;
        let mut waits = waits::Waits::load(&self.root, sorted_at);
        // `set` again below for each ticket the loop reaches. It stops at an oversize head.
        for r in &rows {
            if r.4.contains("\"state\":\"waiting\"") {
                waits.set(&ticket_name(&r.0), r.1, "behind_oversize_head");
            } else if r.4.contains("\"state\":\"granted\"") {
                // Promised, not started: its owner has not woken to claim it.
                waits.set(&ticket_name(&r.0), r.1, "unclaimed_grant");
            }
        }
        let waiting_total = rows
            .iter()
            .filter(|r| r.4.contains("\"state\":\"waiting\""))
            .count();
        let mut seen = 0usize;
        // Every running or granted job created AFTER a given ticket was admitted while that
        // ticket waited: a backfill. They count against the head across dispatches, not just
        // within this one -- otherwise each dispatch starts from zero and a stream of small
        // backfills, each harmless alone, keeps the head waiting indefinitely.
        let admitted_since: Vec<(u64, usize)> = rows
            .iter()
            .filter(|r| occupied(&r.4) && !is_nested(&r.4))
            .map(|r| (r.1, admission::requested(&r.4)))
            .collect();
        // A landing ticket the lane floor turns away, or narrows, goes to the back of the queue
        // and is decided again without the floor once every lane ticket has had its chance.
        // Whatever kept the lanes off those slots (width, memory, the link cap, a draining
        // head), nothing they could not use stays empty. With it go the slots it could already
        // have, kept from the lanes meanwhile, and the memory head it stood behind. One that
        // could start narrowed keeps its memory from them too, else each pass could lose it to a
        // lane. One that memory refuses is not put off: it must be the memory head BEFORE the
        // lanes are decided (`holds_memory_head`), and the slots are no use to it.
        let mut queue: std::collections::VecDeque<_> =
            rows.into_iter().map(|r| (r, None::<PutOff>)).collect();
        let (mut lane_hold, mut draining) = (Vec::new(), false);
        // Tickets of a lane that already has its share while another lane waits. They are decided
        // after everybody else's, on what is left, so the limit never idles a slot.
        let mut over_share = std::collections::VecDeque::new();
        // Those of them that the slots free at that moment would have started.
        let mut passed_over = std::collections::HashSet::new();
        let mut last = false;
        loop {
            let Some(((path, born, rank, kind, body), put_off)) = queue.pop_front() else {
                if last || over_share.is_empty() {
                    break;
                }
                last = true;
                queue.append(&mut over_share);
                continue;
            };
            if !body.contains("\"state\":\"waiting\"") {
                continue;
            }
            let floor_waived = put_off.is_some();
            if let Some(PutOff { aside, head, memory }) = put_off {
                // It sorted ahead of what was decided since, so no later head stands before it.
                cpus.extend(aside);
                if !lane_hold.is_empty() {
                    cpus.append(&mut lane_hold);
                    (slot_head, held_for_wide, hold_unclaimed, holder) = (false, 0, 0, None);
                }
                cpus.sort_unstable();
                blocked_head = head;
                reserved -= memory;
                unconsumed -= memory;
                if head.is_some() {
                    behind_head -= memory;
                }
            } else if draining {
                continue;
            } else if !last {
                seen += 1;
            }
            let name = ticket_name(&path);
            let cpu_limit =
                number(&body, "cpu_limit").unwrap_or(self.slots) * (leases - held) / leases;
            let link_limit = number(&body, "link_limit").unwrap_or(self.links);
            let requested_w = weight(&body);
            let landing = is_landing(&body);
            let min_w = number(&body, "cpu_min").unwrap_or(requested_w).clamp(1, requested_w);
            // What its lane may still take while other lanes wait: `None` is no limit.
            let allowed = if last || landing || is_nested(&body) {
                None
            } else {
                lanes.room(lanes::of(&body), cpu_limit, if land_present { reserve } else { 0 }, min_w)
            };
            if allowed == Some(0) {
                waits.set(&name, born, "lane_share");
                let aged = now().saturating_sub(born) >= aged_ms();
                if granted_width(requested_w, min_w, cpus.len(), aged).is_some() {
                    passed_over.insert(name);
                }
                over_share.push_back(((path, born, rank, kind, body), None));
                continue;
            }
            // Free slots this ticket leaves to a running job that is still growing.
            let kept = if share.binds(landing, is_nested(&body), min_w) {
                share.kept(cpus.len(), |lane, landing| {
                    let room =
                        cpu_room(active_cpu, active_lanes, cpu_limit, reserve, landing, land_present);
                    let hold_back = if land_present { reserve } else { 0 };
                    let own = lanes.room(lane, cpu_limit, hold_back, 1).filter(|_| !landing);
                    own.map_or(room, |own| own.min(room))
                })
            } else {
                0
            };
            let mut usable: Vec<usize> =
                cpus.iter().copied().filter(|i| *i < cpu_limit).collect();
            usable.truncate(usable.len().saturating_sub(kept).min(requested_w));
            if kind == "link" && active_links >= link_limit {
                *why.entry("link_cap").or_default() += 1;
                waits.set(&name, born, "link_cap");
                continue;
            }
            // make's jobserver token: a nested ticket's parent holds a slot and waits on
            // it, so its first running child runs on that slot instead of a free one.
            // Without this, parents holding every slot wait on children that wait for a
            // slot: a deadlock (processes.rs
            // a_nested_child_borrows_its_parents_slot_when_parents_hold_every_slot).
            let lend = is_nested(&body)
                .then(|| number(&body, "nested_in"))
                .flatten()
                .filter(|p| lending.get(p).copied().unwrap_or(0) == 0)
                .and_then(|p| slot_of.get(&p).map(|s| (p, *s)));
            let w = if let Some((_, slot)) = lend {
                usable = vec![slot];
                1
            } else {
                let lane_room = cpu_room(
                    active_cpu,
                    active_lanes,
                    cpu_limit,
                    reserve,
                    landing,
                    land_present,
                )
                .saturating_sub(kept)
                .min(allowed.unwrap_or(usize::MAX));
                let unfloored = lane_room.min(usable.len());
                let lane_room = if landing && lane_waiting && !floor_waived {
                    // Of the slots really free: a leaked or foreign lock takes them from the
                    // gate's side, not from the floor.
                    lane_room
                        .min(cpus.len())
                        .saturating_sub(lane_floor(cpu_limit).saturating_sub(active_lanes))
                } else {
                    lane_room
                };
                let room = lane_room.min(usable.len());
                let aged = now().saturating_sub(born) >= aged_ms() && !is_nested(&body);
                let width = granted_width(requested_w, min_w, room, aged);
                let request = admission::requested(&body);
                let floored =
                    landing && !floor_waived && width != granted_width(requested_w, min_w, unfloored, aged);
                let memory_now = match blocked_head {
                    Some(head) => admission::backfills(
                        request, head, behind_head, reserved, unconsumed, policy, available,
                    ),
                    None => admission::admits(request, reserved, unconsumed, policy, available),
                };
                if floored && memory_now {
                    usable.truncate(room);
                    cpus.retain(|i| !usable.contains(i));
                    let memory = if width.is_some() { request } else { 0 };
                    reserved += memory;
                    unconsumed += memory;
                    if blocked_head.is_some() {
                        behind_head += memory;
                    }
                    let put_off = PutOff { aside: usable, head: blocked_head, memory };
                    queue.push_back(((path, born, rank, kind, body), Some(put_off)));
                    continue;
                }
                let Some(w) = width else {
                    let fits_memory =
                        admission::admits(request, reserved, unconsumed, policy, available);
                    let free_now = cpu_limit.saturating_sub(active_cpu);
                    // Only a ticket the held slots would have started waits for the hold.
                    // Counting everyone behind it blamed holds of no slots at all: for 179 of
                    // 559 s on 2026-12-22, up to 64 tickets the landing reserve or a full host
                    // kept back read as `behind_wide_hold` with nothing held.
                    let claimed = held_for_wide - hold_unclaimed;
                    let with_hold = granted_width(
                        requested_w,
                        min_w,
                        lane_room.saturating_sub(claimed).min(usable.len() + hold_unclaimed),
                        aged,
                    )
                    .filter(|_| hold_unclaimed > 0 && fits_memory);
                    // One that no slot was free for when it was put off waits for the same things
                    // as everybody else. `lane_share` was the reason given for all of these, 58
                    // hours of waiting in one night, whatever stood in the way.
                    let reason = if last && passed_over.contains(&name) {
                        "lane_share"
                    } else if let Some(w) = with_hold {
                        hold_unclaimed -= w.min(hold_unclaimed);
                        "behind_wide_hold"
                    } else if kept > 0
                        && granted_width(requested_w, min_w, room + kept, aged).is_some()
                    {
                        // The next free slot is a growing job's turn.
                        "grow_share"
                    } else if floor_waived {
                        // Lane tickets started on the slots it was turned away from.
                        "lane_floor"
                    } else if floored {
                        // Not put off, so memory refuses it whatever the floor leaves.
                        "memory"
                    } else if !landing
                        && granted_width(requested_w, min_w, free_now.min(usable.len()), aged)
                            .is_some()
                    {
                        // It fits the free slots, so only the reserve keeps them from it. That
                        // cannot be said of a landing ticket: the reserve is kept for it.
                        "land_reserve"
                    } else if usable.len() + held_for_wide < free_now.min(requested_w) {
                        "slot_locks_outside_queue"
                    } else {
                        "cpus_full"
                    };
                    *why.entry(reason).or_default() += 1;
                    waits.set(&name, born, reason);
                    if !last && !slot_head && holds_slots(min_w, is_nested(&body), fits_memory) {
                        slot_head = true;
                        usable.truncate(room);
                        held_for_wide = usable.len();
                        hold_unclaimed = held_for_wide;
                        holder = Some(name);
                        cpus.retain(|i| !usable.contains(i));
                        if !landing {
                            lane_hold = usable;
                        }
                    }
                    continue;
                };
                usable.truncate(w);
                w
            };
            let link_pos = if kind == "link" {
                match links.iter().position(|i| *i < link_limit) {
                    Some(p) => Some(p),
                    None => {
                        *why.entry("link_slot").or_default() += 1;
                        waits.set(&name, born, "link_slot");
                        continue;
                    }
                }
            } else {
                None
            };
            let weight = admission::requested(&body);
            let mut oversize = false;
            if let Some(head) = blocked_head {
                // Behind an aged head that only memory holds back: admit what cannot delay
                // it (admission::backfills), and nothing else.
                if !admission::backfills(
                    weight,
                    head,
                    behind_head,
                    reserved,
                    unconsumed,
                    policy,
                    available,
                ) {
                    *why.entry("behind_memory_head").or_default() += 1;
                    waits.set(&name, born, "behind_memory_head");
                    continue;
                }
                behind_head = behind_head.saturating_add(weight);
            } else {
                oversize = admission::oversize(weight, reserved, unconsumed, policy, available);
                if !admission::admits(weight, reserved, unconsumed, policy, available) {
                    // An aged large job must eventually drain smaller backfill jobs. One too
                    // big for an idle host drains them at once: nothing starts behind it, and
                    // it runs alone when the last reservation is gone (`admits`). One that an
                    // idle host COULD run only waits for running jobs' unused reservations, so
                    // jobs that leave it room may still start (`backfills`).
                    if !is_nested(&body) {
                        if oversize {
                            // Tell the ticket it is the head the fleet is draining for, so its
                            // own reestimate can check whether its profile is still its tool's.
                            if !body.contains(OVERSIZE_HEAD) {
                                if let Some(open) = body.strip_suffix('}') {
                                    fs::write(path, format!("{open},{OVERSIZE_HEAD}}}"))?;
                                }
                            }
                            *why.entry("oversize_head").or_default() += 1;
                            waits.set(&name, born, "oversize_head");
                            *why.entry("behind_oversize_head").or_default() +=
                                waiting_total - seen;
                            // Nothing behind it starts. A landing ticket put off above is not
                            // behind it.
                            draining = true;
                            continue;
                        }
                        // After a put-off ticket come only others like it, which have their own.
                        if !floor_waived
                            && !last
                            && holds_memory_head(landing, now().saturating_sub(born), drain_after_ms)
                        {
                            blocked_head = Some(weight);
                            behind_head = admitted_since
                                .iter()
                                .filter(|(b, _)| *b > born)
                                .map(|(_, w)| *w)
                                .sum();
                        }
                    }
                    *why.entry("memory").or_default() += 1;
                    waits.set(&name, born, "memory");
                    continue;
                }
            }
            *why.entry("granted").or_default() += 1;
            waits.set(&name, born, "unclaimed_grant");
            reserved = reserved.saturating_add(weight);
            unconsumed = unconsumed.saturating_add(weight);
            if lend.is_none() {
                cpus.retain(|i| !usable.contains(i));
            }
            let mut grant = body.replace("\"state\":\"waiting\"", "\"state\":\"granted\"");
            if grant.pop() != Some('}') {
                return Err(io::Error::other("invalid ticket JSON"));
            }
            if w != requested_w {
                // Narrowed (granted_width): the job is told this width, and every count of
                // held slots reads it. The request stays on record beside it.
                grant = grant.replacen(
                    &format!("\"cpu_weight\":{requested_w}"),
                    &format!("\"cpu_weight\":{w},\"cpu_weight_requested\":{requested_w}"),
                    1,
                );
            }
            // Before `cpu_slot`: `admit` trims every closing brace off the ticket's end.
            grant.push_str(&waits.fields(&name));
            grant.push_str(&format!(",\"cpu_slot\":{}", usable[0]));
            if let Some((parent, _)) = lend {
                grant.push_str(&format!(",\"cpu_lent_by\":{parent}"));
                *lending.entry(parent).or_default() += 1;
            }
            if oversize {
                // Granted alone, bigger than the box: job-metrics.jsonl carries the ticket's
                // fields, so a profile that keeps learning past the host stays visible.
                grant.push_str(&format!(
                    ",\"oversize\":true,\"oversize_ceiling_kib\":{}",
                    available.saturating_sub(policy.headroom)
                ));
            }
            if w > 1 {
                let list: Vec<String> = usable.iter().map(usize::to_string).collect();
                grant.push_str(&format!(",\"cpu_slots\":[{}]", list.join(",")));
            }
            if let Some(p) = link_pos {
                let link = links.remove(p);
                grant.push_str(&format!(",\"link_slot\":{link}"));
                active_links += 1;
            }
            grant.push('}');
            fs::write(path, grant)?;
            if lend.is_none() {
                if share.binds(landing, is_nested(&body), 1) {
                    share.passed_over(w);
                }
                active_cpu += w;
                if !landing {
                    lanes.started(lanes::of(&body), w);
                    active_lanes += w;
                }
            }
        }
        if let Some(name) = holder {
            waits.hold(
                &name,
                waits::Hold {
                    slots: held_for_wide as u64,
                    wanted: (held_for_wide - hold_unclaimed) as u64,
                },
            );
        }
        waits.save(&self.root);
        let reasons: Vec<String> = why.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
        let last = format!(
            "{{\"ms\":{},\"free_cpus\":{},\"held_for_wide\":{held_for_wide},\"reasons\":{{{}}}}}",
            now(),
            cpus.len(),
            reasons.join(",")
        );
        let tmp = self.root.join(format!("dispatch-last.json.{}", std::process::id()));
        if fs::write(&tmp, last).is_ok() {
            let _ = fs::rename(&tmp, self.root.join("dispatch-last.json"));
        }
        self.wakeup
            .state()
            .reap_after
            .store(now() + 1000, Ordering::Release);
        self.wakeup.dispatched(requested);
        let room_of = |limit: usize, landing: bool| {
            cpu_room(active_cpu, active_lanes, limit, reserve, landing, land_present)
        };
        let kept = share.kept(cpus.len(), |lane, landing| {
            let limit = self.slots * (leases - held) / leases;
            let hold_back = if land_present { reserve } else { 0 };
            let own = lanes.room(lane, limit, hold_back, 1).filter(|_| !landing);
            own.unwrap_or(usize::MAX).min(room_of(limit, landing))
        });
        let Some(body) = growing else {
            share.save(&self.root, kept, 0);
            return Ok(Vec::new());
        };
        let cpu_limit =
            number(&body, "cpu_limit").unwrap_or(self.slots) * (leases - held) / leases;
        // What is kept for the oldest growing job is not another one's to take.
        let others = if share.is_for(&body) { 0 } else { kept };
        let room = room_of(cpu_limit, is_landing(&body)).saturating_sub(others);
        // What it wants now: its command may have said it can use fewer than it asked for.
        let more = number(&body, "cpu_grows_to").unwrap_or(0).saturating_sub(weight(&body));
        cpus.truncate(cpus.len() - others);
        let slots: Vec<usize> =
            cpus.into_iter().filter(|i| *i < cpu_limit).take(room.min(more)).collect();
        if share.is_for(&body) {
            share.save(&self.root, kept.saturating_sub(slots.len()), slots.len());
        } else {
            share.save(&self.root, kept, 0);
        }
        Ok(slots)
    }
    /// Re-estimate a WAITING ticket from its profile now, at most every
    /// REESTIMATE_INTERVAL, and rewrite its request if that changed. The estimate made at
    /// submission is otherwise frozen for the ticket's whole wait: after the vfork double
    /// count was fixed and the bad profile forgotten, the integrator's queued lint still
    /// asked for 23.5 GiB as the aged head (2026-12-09). An estimate over the budget keeps
    /// the old one: failing a job that has already queued for an hour helps nobody.
    fn reestimate(&self, t: &mut Ticket) -> io::Result<()> {
        let Some((args, key)) = &t.estimate_from else {
            return Ok(());
        };
        let interval = match env::var("VIBEOS_HOST_JOB_REESTIMATE_MS") {
            Ok(ms) => std::time::Duration::from_millis(ms.parse().map_err(|_| {
                io::Error::other("VIBEOS_HOST_JOB_REESTIMATE_MS must be a whole number")
            })?),
            Err(_) => REESTIMATE_INTERVAL,
        };
        if t.last_estimate.elapsed() < interval {
            return Ok(());
        }
        t.last_estimate = std::time::Instant::now();
        // An oversize head drains the whole fleet before it runs (dispatch's `break`). That is
        // the right price for a TRUE profile, and the wrong one when the tool that wrote the
        // profile has changed since: on 2026-12-10 batch 330 carried a lint fix (10.8G ->
        // 6.9G) and still waited ~40 min to drain for the pre-fix 14.9G window, because the
        // profile key is the argv alone. Then, and only then, fall back to the kind's
        // default; the run relearns the key. A changed tool that fits normally keeps its
        // conservative profile, and an unchanged tool keeps draining.
        // Sticky once decided: rewriting the ticket below drops the dispatcher's mark, and
        // the next pass must not flip back to the stale number.
        let head = fs::read_to_string(&t.path)?.contains(OVERSIZE_HEAD);
        let stale = number(&t.meta, "stale_profile_kib").is_some()
            || head && profiles::tool_changed(&self.root.join("memory-profiles"), key, args);
        let new = admission::estimate_with(&t.kind, args, &self.root, key, !stale)?;
        if stale && number(&t.meta, "stale_profile_kib").is_none() {
            // Appended, not with_number: that only rewrites a field already present.
            let old = number(&t.meta, "memory_kib").unwrap_or(0);
            t.meta = format!("{},\"stale_profile_kib\":{old}", t.meta);
        }
        if new > self.memory.budget || number(&t.meta, "memory_kib") == Some(new) {
            return Ok(());
        }
        let _guard = self.mutex()?;
        // Only a ticket nobody has granted yet: a grant was admitted against the old number.
        if !fs::read_to_string(&t.path)?.contains("\"state\":\"waiting\"") {
            return Ok(());
        }
        t.meta = with_number(&t.meta, "memory_kib", new);
        fs::write(&t.path, format!("{{{},\"state\":\"waiting\"}}", t.meta))?;
        self.wakeup.request();
        Ok(())
    }
    fn admit(&self, t: &mut Ticket) -> io::Result<Vec<File>> {
        loop {
            self.reestimate(t)?;
            let observed = self.wakeup.generation();
            // Only a generation change needs a dispatcher. Grantees inspect
            // their own ticket; everyone else sleeps without queue scans/locks.
            let granted = fs::read_to_string(&t.path)?.contains("\"state\":\"granted\"");
            if granted || self.wakeup.needs_dispatch() {
                if let Some(_guard) =
                    JobGuard::take(&self.root.join("jobs.lock"), &self.wakeup, true)?
                {
                    if self.wakeup.needs_dispatch() {
                        self.dispatch()?;
                    }
                    let body = fs::read_to_string(&t.path)?;
                    if body.contains("\"state\":\"granted\"") {
                        // Older dispatchers share this queue and may grant without
                        // memory checks. Revalidate under the same lock before exec.
                        // Grants are promises, not running allocations. An old
                        // dispatcher can over-grant the entire queue. Counting
                        // those promises here makes every grantee reject every
                        // other one. Starts are serialized by this mutex: count
                        // active jobs plus this candidate, then mark it active
                        // before another candidate can claim memory.
                        let rows: Vec<_> = self
                            .rows()?
                            .into_iter()
                            .filter(|r| r.0 == t.path || r.4.contains("\"state\":\"active\""))
                            .collect();
                        let (policy, reserved, unconsumed) =
                            self.memory_usage(&rows, Some(&t.path));
                        if !admission::admits(
                            admission::requested(&body),
                            reserved,
                            unconsumed,
                            policy,
                            memory::snapshot()?.available_kib,
                        ) {
                            fs::write(&t.path, format!("{{{},\"state\":\"waiting\"}}", t.meta))?;
                            self.wakeup.request();
                        } else {
                            let cpu = number(&body, "cpu_slot")
                                .ok_or_else(|| io::Error::other("grant missing CPU slot"))?;
                            // A lent grant runs on its parent's slot, which the parent's
                            // lock already holds.
                            let held = if is_lent(&body) {
                                Some((Vec::new(), Vec::new()))
                            } else {
                                self.cpu_locks(&body, cpu)?
                            };
                            if let Some((mut locks, slots)) = held {
                                if t.kind == "link" {
                                    let link = number(&body, "link_slot").ok_or_else(|| {
                                        io::Error::other("grant missing link slot")
                                    })?;
                                    locks.push(self.slot_at("link", link)?.ok_or_else(|| {
                                        io::Error::other("reserved link slot occupied")
                                    })?);
                                }
                                let mut active =
                                    body.replace("\"state\":\"granted\"", "\"state\":\"active\"");
                                if slots.len() > 1
                                    && numbers(&active, "cpu_slots").as_ref() != Some(&slots)
                                {
                                    // An older dispatcher granted one slot; record all we hold.
                                    active.pop();
                                    let list: Vec<String> =
                                        slots.iter().map(usize::to_string).collect();
                                    active.push_str(&format!(
                                        ",\"cpu_slots\":[{}]}}",
                                        list.join(",")
                                    ));
                                }
                                fs::write(&t.path, &active)?;
                                // The cached-command guardian preserves slot metadata.
                                t.meta = active
                                    .trim_start_matches('{')
                                    .trim_end_matches('}')
                                    .replace(",\"state\":\"active\"", "");
                                return Ok(locks);
                            }
                            // Could not hold every slot the grant promised (an older
                            // dispatcher granted one to a weighted ticket, or a slot was
                            // taken meanwhile): wait again rather than run over budget.
                            fs::write(&t.path, format!("{{{},\"state\":\"waiting\"}}", t.meta))?;
                            self.wakeup.request();
                        }
                    }
                }
            }
            self.wakeup.wait(observed)?;
        }
    }
    /// CPU slots locked with no ticket behind them. Call under the queue mutex: the dispatcher
    /// probes slot locks while it holds it.
    fn foreign_slots(&self, rows: &[(PathBuf, u64, u8, String, String)]) -> io::Result<Vec<usize>> {
        let ticketed: Vec<usize> = rows.iter().flat_map(|r| held_slots(&r.4)).collect();
        let locked = |index: &usize| -> io::Result<bool> {
            Ok(!ticketed.contains(index) && self.slot_at("cpu", *index)?.is_none())
        };
        let mut slots = Vec::new();
        for index in 0..self.slots {
            if locked(&index)? {
                slots.push(index);
            }
        }
        if !slots.is_empty() {
            // A job that is just exiting drops its ticket and its locks a moment apart.
            std::thread::sleep(std::time::Duration::from_millis(50));
            let mut still = Vec::new();
            for index in slots {
                if locked(&index)? {
                    still.push(index);
                }
            }
            slots = still;
        }
        Ok(slots)
    }
    /// Who has each slot's lock file open: `[{"slot":N,"holders":[{"pid":P,"comm":"sccache"}]}]`.
    /// An empty `holders` means the process could not be read. /proc/locks is no use here: it
    /// omits a lock whose taker has exited, which is exactly the leaked kind.
    ///
    /// Call WITHOUT the queue mutex: this reads every process's descriptors. It names them by
    /// link and stats only those called like a slot lock. Until 2026-12-19 it did neither, and
    /// with 80,000 descriptors open on the host, some on /mnt/c, each `--status` stopped all
    /// dispatch for about 40 s.
    fn slot_holders(&self, slots: &[usize]) -> io::Result<String> {
        if slots.is_empty() {
            return Ok("[]".into());
        }
        use std::os::unix::fs::MetadataExt;
        let mut files = HashMap::new();
        for &index in slots {
            let m = fs::metadata(self.root.join(format!("job-cpu-{index:03}")))?;
            files.insert((m.dev(), m.ino()), index);
        }
        let mut holders: HashMap<usize, Vec<String>> = HashMap::new();
        for process in fs::read_dir("/proc")?.flatten() {
            let Some(pid) = process
                .file_name()
                .to_str()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|pid| *pid != std::process::id())
            else {
                continue;
            };
            let Ok(fds) = fs::read_dir(process.path().join("fd")) else {
                continue;
            };
            let mut open: Vec<usize> = fds
                .flatten()
                .map(|fd| fd.path())
                .filter(|fd| {
                    fs::read_link(fd).is_ok_and(|to| {
                        to.file_name()
                            .is_some_and(|n| n.to_string_lossy().starts_with("job-cpu-"))
                    })
                })
                .filter_map(|fd| fs::metadata(fd).ok())
                .filter_map(|m| files.get(&(m.dev(), m.ino())).copied())
                .collect();
            open.sort_unstable();
            open.dedup();
            let comm = fs::read_to_string(process.path().join("comm")).unwrap_or_default();
            for index in open {
                holders.entry(index).or_default().push(format!(
                    "{{\"pid\":{pid},\"comm\":{}}}",
                    quote(comm.trim_end())
                ));
            }
        }
        let list: Vec<String> = slots
            .iter()
            .map(|i| {
                let who = holders.get(i).map(|h| h.join(",")).unwrap_or_default();
                format!("{{\"slot\":{i},\"holders\":[{who}]}}")
            })
            .collect();
        Ok(format!("[{}]", list.join(",")))
    }
    fn status(&self) -> io::Result<()> {
        let guard = self.mutex()?;
        let rows = self.rows()?;
        let foreign = self.foreign_slots(&rows)?;
        let legacy = self.legacy_budget()?;
        let (policy, reserved, unconsumed) = self.memory_usage(&rows, None);
        let available = memory::snapshot()?.available_kib;
        // Written by the last dispatch pass of a broker that has it (older ones do not).
        let last_dispatch = fs::read_to_string(self.root.join("dispatch-last.json"))
            .ok()
            .filter(|t| t.starts_with('{') && t.ends_with('}'))
            .unwrap_or_else(|| "null".into());
        drop(guard);
        let foreign = self.slot_holders(&foreign)?;
        println!(
            "{{\"cpu_slots\":{},\"link_slots\":{},\"legacy_adjusted_cpu_slots\":{},\"memory_budget_kib\":{},\"memory_reserved_kib\":{},\"memory_unconsumed_kib\":{},\"memory_available_kib\":{},\"memory_headroom_kib\":{},\"metrics_path\":{},\"last_dispatch\":{last_dispatch},\"foreign_slots\":{foreign},\"jobs\":[{}]}}",
            self.slots,
            self.links,
            legacy,
            policy.budget, reserved, unconsumed, available, policy.headroom, quote(&self.root.join("job-metrics.jsonl").to_string_lossy()),
            rows.iter()
                .map(|r| r.4.clone())
                .collect::<Vec<_>>()
                .join(",")
        );
        Ok(())
    }
}
/// How often a waiting ticket re-reads its profile. Profiles change once per finished run,
/// so this only bounds how long a correction takes to reach the queue.
/// Marks the waiting ticket the dispatcher stopped at as too big for the host right now.
const OVERSIZE_HEAD: &str = "\"oversize_head\":true";
const REESTIMATE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(30);

/// `body` with the value of `"key":<digits>` replaced by `value` (unchanged if absent).
fn with_number(body: &str, key: &str, value: usize) -> String {
    let tag = format!("\"{key}\":");
    let Some(at) = body.find(&tag) else {
        return body.to_owned();
    };
    let start = at + tag.len();
    let end = start + body[start..].bytes().take_while(u8::is_ascii_digit).count();
    format!("{}{value}{}", &body[..start], &body[end..])
}
fn number(body: &str, key: &str) -> Option<usize> {
    let value = body.split_once(&format!("\"{key}\":"))?.1;
    value
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}
/// Dispatch order by job class. A landing gate (integration) ranks FIRST: it is
/// the merge queue's serialized critical path, and every queued lane waits on it,
/// while an interactive build only serves its own lane's next submission. The
/// reverse order (interactive first, 2026-07..10) stretched gates from ~530s to
/// 1500-2100s whenever a few lanes were building, which the queue then paid per
/// landing. Aging (`effective_rank`) still promotes every class after 120s, so
/// a lane is delayed by a gate, never starved by one.
fn rank_of(class: &str) -> Option<u8> {
    match class {
        "integration" => Some(0),
        "interactive" => Some(1),
        "background" => Some(2),
        _ => None,
    }
}
/// CPU slots a ticket asks for: `cpu_weight`, 1 when absent (every pre-weight ticket).
fn weight(body: &str) -> usize {
    number(body, "cpu_weight").unwrap_or(1).max(1)
}
/// The `"key":[a,b,...]` array of slot indices, or None when absent.
fn numbers(body: &str, key: &str) -> Option<Vec<usize>> {
    let value = body.split_once(&format!("\"{key}\":["))?.1;
    let inner = value.split_once(']')?.0;
    inner
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.trim().parse().ok())
        .collect()
}
/// Every CPU slot index an occupied ticket holds: its `cpu_slots`, else its `cpu_slot`.
/// Granted on its parent's CPU slot (the jobserver token), holding none of its own.
fn is_lent(body: &str) -> bool {
    body.contains("\"cpu_lent_by\":")
}
fn is_nested(body: &str) -> bool {
    body.contains("\"nested_in\":")
}
/// The nearest ancestor process that holds an active or granted ticket: (its pid, its
/// job class). Read without the queue lock: a ticket that changes state underneath only
/// makes a nested job queue normally, which is the old behaviour.
fn ancestor_grant(jobs: &Path) -> Option<(u32, String)> {
    let mut holders = HashMap::new();
    for entry in fs::read_dir(jobs).ok()?.flatten() {
        let Ok(body) = fs::read_to_string(entry.path()) else {
            continue;
        };
        if !(body.contains("\"state\":\"active\"") || body.contains("\"state\":\"granted\"")) {
            continue;
        }
        if let Some(pid) = number(&body, "pid") {
            let class = body
                .split("\"job_class\":\"")
                .nth(1)
                .and_then(|t| t.split('"').next())
                .unwrap_or("interactive");
            holders.insert(pid as u32, class.to_string());
        }
    }
    let mut pid = parent_pid(std::process::id())?;
    for _ in 0..64 {
        if pid <= 1 {
            return None;
        }
        if let Some(class) = holders.get(&pid) {
            return Some((pid, class.clone()));
        }
        pid = parent_pid(pid)?;
    }
    None
}
fn parent_pid(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // `pid (comm) state ppid ...`; comm may hold spaces and parentheses.
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
/// A ticket in the queue: its file, creation time, rank, kind and body.
type Row = (PathBuf, u64, u8, String, String);
fn held_slots(body: &str) -> Vec<usize> {
    numbers(body, "cpu_slots").unwrap_or_else(|| number(body, "cpu_slot").into_iter().collect())
}
/// `<created_ms>-<rank>-<pid>-<n>`: a ticket's name in the queue and in `wait-reasons`.
fn ticket_name(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
fn is_landing(body: &str) -> bool {
    body.contains("\"job_class\":\"integration\"")
}
/// Does this ticket hold the landing reserve open: a landing ticket that is running, or
/// waiting with memory `admitted` for it now (see the reserve in `dispatch`).
fn reserve_engaged(body: &str, occupied: bool, admitted: impl Fn(usize) -> bool) -> bool {
    is_landing(body)
        && (occupied
            || (body.contains("\"state\":\"waiting\"") && admitted(admission::requested(body))))
}
/// CPU slots a waiting ticket could take now: free under its `cpu_limit`, and for a lane
/// job while a landing job is present, free in the lane share: non-landing jobs share at
/// most `cpu_limit - reserve` slots, and lanes already over that simply finish. The reserve
/// never takes a lane's last slot, as the boot pool's land_boot_reserve does. A landing job
/// is held by the slot count and, while a lane ticket waits, by `lane_floor`: that floor,
/// not this cap, is what lets a gate delay a lane without ever stopping it.
fn cpu_room(
    active_cpu: usize,
    active_lanes: usize,
    cpu_limit: usize,
    reserve: usize,
    landing: bool,
    land_present: bool,
) -> usize {
    let free = cpu_limit.saturating_sub(active_cpu);
    if landing || !land_present {
        return free;
    }
    let lanes = cpu_limit - reserve.min(cpu_limit.saturating_sub(1));
    free.min(lanes.saturating_sub(active_lanes))
}
/// Slots landing jobs leave to lanes while a lane ticket waits that could start.
///
/// The cap above only limits lanes. With no floor a gate took every free slot, and its tickets
/// sort ahead of aged lane ones, so lanes stopped: over 6 h on 2026-12-18, while a gate held 9
/// or more of 18 slots, lanes averaged 0.4 and the oldest lane ticket had waited a median
/// 692 s (max 2,772 s).
const LANE_FLOOR: usize = 2;

/// `LANE_FLOOR`, at most an eighth of the slots: a 2-slot host must still run a gate.
fn lane_floor(cpu_limit: usize) -> usize {
    LANE_FLOOR.min(cpu_limit / 8)
}

/// The width to grant a ticket wanting `want` slots when `room` are free: all of them when
/// they fit; an elastic ticket (`--cpus M-N`, `min` = M) whatever is free once that reaches
/// `min`; after it has waited 2 min, whatever is free (at least one), narrowed rather than
/// blocking. `None`: it waits, and the tickets behind it are dispatched as usual.
///
/// This replaced an aged weighted head that `break`-ed the dispatch loop: one `cargo test
/// --jobs 8` that could not fit stopped EVERY ticket behind it, the landing gate's included
/// (2026-12-08 05:23: 1 of 18 slots running, 144 waiting, the 287 gate's four weight-1
/// tickets among them, though they draw on their own reserve). Narrowing cannot starve the
/// head either: it sorts first, so the next slot freed is its.
fn granted_width(want: usize, min: usize, room: usize, aged: bool) -> Option<usize> {
    if room >= want {
        Some(want)
    } else if room >= min.max(1) || aged && room >= 1 {
        Some(room)
    } else {
        None
    }
}
/// May a waiting ticket that `granted_width` turned away keep the free slots it saw, so the
/// tickets behind it cannot take them (only the first such ticket in dispatch order does)?
/// A wide one may, when memory would admit it; a nested or one-slot ticket never needs to.
///
/// Without it a wide ticket never gathers its width under build load: every slot that
/// frees goes to the sub-second compile or few-second edge behind it, so it waits out the
/// 120 s aging line and is then narrowed to whatever is free at that instant, for its whole
/// run. 2026-12-17 (five lanes building): 30 of 52 whole-tree lints (`--cpus 8`) took that
/// path, queueing 8,284 s and then running at a median width of 3.5 (one at 0.3) for
/// 13,136 s; the 22 that fitted ran at 6.1. Holding costs at most `want - 1` idle slots,
/// and only until the slots it waits on free (edges p50 3.4 s, compiles 0.01 s that day)
/// or it ages and narrows as before. Landing tickets sort ahead of any lane ticket, so a
/// lane head never holds slots from the gate (the 2026-12-08 stall `granted_width` notes).
/// `--cpus N` or `--cpus M-N` (1 <= M <= N): (min, max) slots.
fn parse_cpus(s: &str) -> Option<(usize, usize)> {
    let (min, max) = match s.split_once('-') {
        Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
        None => {
            let n = s.parse().ok()?;
            (n, n)
        }
    };
    (1 <= min && min <= max).then_some((min, max))
}
fn holds_slots(want: usize, nested: bool, fits_memory: bool) -> bool {
    want > 1 && !nested && fits_memory
}
/// Dispatch order: nested tickets (their parents hold grants and wait on them), then by
/// effective rank, then a landing ticket ahead of lane tickets of the same rank, then the
/// gate's builds ahead of its lints, then a learned-short ticket ahead of others of the same
/// rank, then oldest first. Landing already
/// ranks 0, but so does every AGED lane ticket, and by age alone an older aged lane ticket
/// that memory held back became the memory head in front of the gate.
///
/// Short first (shortest-job-first within a rank, 2026-12-21): under fleet saturation a
/// build's 13-35 s post-build lint queued 116-366 s FIFO behind other lanes' long pytest and
/// lint tickets. It never crosses a rank, so the gate keeps its place, and a long ticket that
/// has waited 120 s ages to rank 0, ahead of every short lane ticket: it waits no longer
/// than it did before this tie-break existed, plus what is already running.
///
/// Builds before lints (2026-12-23): a gate files its tooling tests in its first seconds, its
/// builds' first jobs up to minutes later. Oldest first, those waited a median 93 s (34-194 over
/// 14 gates) behind tests that held 12 of the 18 slots. Every boot waits for the builds, and
/// nothing for the tests: they were never the last stage of a gate. Replayed over the same 14
/// gates, the builds end 140 s sooner and lanes wait as long as before.
fn dispatch_order(body: &str, rank: u8, born: u64, at: u64) -> (bool, u8, bool, bool, bool, u64) {
    let rank = effective_rank(rank, born, at);
    (
        !is_nested(body),
        rank,
        !is_landing(body),
        is_landing(body) && body.contains("\"kind\":\"lint\""),
        // An aged ticket is already ahead by rank; among aged ones, oldest first.
        !(rank != 0 && is_short(body)),
        born,
    )
}
fn is_short(body: &str) -> bool {
    body.contains("\"short\":true")
}
/// How long a LANE ticket that memory holds back waits before it becomes the memory head
/// that only backfill may pass. While it is the head, nothing may start that would delay it,
/// so the fleet drains for it.
///
/// Draining for a lane head after the 2 min aging line idled the box. 2026-12-12 05:03:
/// - starve-i386's 11.2 GiB lint became the head at 491 s.
/// - The memory it needed was reserved by four pytest jobs (2.3-3.2 GiB each, 5-8 min
///   long), all admitted after it was filed but before it aged.
/// - "Never delay the head" then let nothing start until those finished. 87 tickets, most
///   of them sub-second 0.2 GiB compiles, waited with 9 of 18 slots free and the host 62%
///   idle (replayed from the snapshot with dispatch's own rules).
/// A lane head now keeps its rank-0 priority from 2 min, but drains the fleet only after 10
/// min, which still bounds its starvation. A landing (gate) ticket drains at once. Memory
/// admission is unchanged for every job, so nothing oversubscribes.
const DRAIN_AFTER_S: usize = 600;
/// May a ticket memory holds back become the memory head: at once for a landing (gate)
/// ticket, after `drain_after_ms` for a lane. A gate that had to wait first lost every memory
/// race to the lane jobs starting meanwhile, because the CPU reserve no longer fences them
/// once the gate is memory-blocked (`reserve_engaged`).
fn holds_memory_head(landing: bool, waited_ms: u64, drain_after_ms: u64) -> bool {
    landing || waited_ms >= drain_after_ms
}
/// What a landing ticket the lane floor put off keeps from the lane tickets decided meanwhile.
struct PutOff {
    /// The slots it could have with the floor in place.
    aside: Vec<usize>,
    /// The memory head it stood behind.
    head: Option<usize>,
    /// Its memory request, if it could start on those slots; else 0.
    memory: usize,
}
/// How long a ticket waits before it ranks first and takes whatever width is free. The
/// variable is for the tests, which cannot wait two minutes.
fn aged_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| {
        env::var("VIBEOS_HOST_JOB_AGED_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(120_000)
    })
}
fn effective_rank(rank: u8, born: u64, current: u64) -> u8 {
    if current.saturating_sub(born) >= aged_ms() {
        0
    } else {
        rank
    }
}
fn run() -> io::Result<i32> {
    let mut args: Vec<_> = env::args_os().skip(1).collect();
    if args.first().is_some_and(|s| s == "--status") {
        Broker::new()?.status()?;
        return Ok(0);
    }
    if let Some(op) = args
        .first()
        .and_then(|s| s.to_str())
        .filter(|s| ["--show-profile", "--forget-profile"].contains(s))
        .map(str::to_owned)
    {
        if args.len() < 2 {
            return Err(io::Error::other(format!(
                "usage: host-jobs {op} KEY [KEY...]"
            )));
        }
        let root = PathBuf::from(
            env::var_os("VIBEOS_HOSTLOCK_DIR")
                .unwrap_or_else(|| "/tmp/vibeos-qemu-locks/host".into()),
        )
        .join("memory-profiles");
        let gib = |k: usize| format!("{:.1}", k as f64 / (1024.0 * 1024.0));
        for key in &args[1..] {
            let key = key.to_string_lossy();
            let (peak, window) = if op == "--forget-profile" {
                profiles::forget(&root, &key)?
            } else {
                profiles::show(&root, &key)?
            };
            let window: Vec<String> = window.into_iter().map(gib).collect();
            println!(
                "{key}\t{}{}\tprofile={} GiB\twindow=[{}] GiB",
                if op == "--forget-profile" {
                    "forgot"
                } else {
                    "current"
                },
                if peak.is_none() && window.is_empty() {
                    " (none)"
                } else {
                    ""
                },
                peak.map_or("-".into(), gib),
                window.join(", ")
            );
        }
        return Ok(0);
    }
    let mut cached = false;
    let mut cpus = 1usize;
    let mut cpu_min = None;
    let mut grow = false;
    let kind = if args.first().is_some_and(|s| s == "--kind") {
        let usage = || {
            io::Error::other(
                "usage: host-jobs --kind compile|link|lint|edge [--cpus N|M-N [--grow]] -- command [args]",
            )
        };
        // `--cpus N`: the job runs N workers (pytest -n N, cargo --jobs N), so it holds N
        // slots and the broker admits against true load (control-plane, 2026-12-06: load
        // 86 with the broker showing 3/18 slots, the rest unbrokered check/check-tooling).
        // `--cpus M-N`: elastic. It starts on any M..=N free slots instead of waiting to
        // gather N (see `granted_width`).
        // `--grow`: a job started narrower than N takes free slots while it runs (grow.rs). For a
        // command that reads its width again from the ticket.
        let skip = if args.get(2).is_some_and(|s| s == "--cpus") {
            let (min, max) = args
                .get(3)
                .and_then(|n| parse_cpus(n.to_str()?))
                .ok_or_else(usage)?;
            cpus = max;
            cpu_min = (min < max).then_some(min);
            grow = args.get(4).is_some_and(|s| s == "--grow");
            5 + usize::from(grow)
        } else {
            3
        };
        if args.len() < skip + 1 || args[skip - 1] != "--" {
            return Err(usage());
        }
        let k = args[1].to_string_lossy().into_owned();
        args.drain(..skip);
        k
    } else {
        if let Some(wrapper) = env::var_os("VIBEOS_INNER_RUSTC_WRAPPER").filter(|s| !s.is_empty()) {
            cached = true;
            args.insert(0, wrapper);
        }
        rust_kind(&args).into()
    };
    if !matches!(kind.as_str(), "compile" | "link" | "lint" | "edge") || args.is_empty() {
        return Err(io::Error::other(
            "expected compile/link/lint/edge kind and command",
        ));
    }
    let kind = settle_kind(kind, &args);
    // The off switch for cargo cell edge tickets: the edge runs unbrokered, as before them,
    // and its children take tickets of their own. No reconfigure needed.
    if kind == "edge" && env::var("VIBEOS_EDGE_TICKETS").as_deref() == Ok("0") {
        return Ok(code(Command::new(&args[0]).args(&args[1..]).status()?));
    }
    cached |= Path::new(&args[0])
        .file_name()
        .is_some_and(|n| n == "sccache" || n == "ccache");
    // The command learns its granted width: `@HOST_JOB_CPUS@` in argv (pytest `-n`), and
    // VIBEOS_HOST_JOB_CPUS in its environment.
    let width = |args: Vec<std::ffi::OsString>, cpus: usize| -> Vec<std::ffi::OsString> {
        args.into_iter()
            .map(|a| {
                if a == "@HOST_JOB_CPUS@" {
                    cpus.to_string().into()
                } else {
                    a
                }
            })
            .collect()
    };
    if env::var_os("VIBEOS_HOST_JOB_HELD").is_some() {
        // Nested inside a held job: it runs within the parent's slots, at the parent's width.
        let parent = env::var("VIBEOS_HOST_JOB_CPUS")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(1);
        let args = width(args, parent);
        return Ok(code(Command::new(&args[0]).args(&args[1..]).status()?));
    }
    let b = Broker::new()?;
    let cpus = b.clamp_weight(cpus)?;
    // The identity and the ticket see the command as written: a grant can narrow the width
    // (`granted_width`), so `@HOST_JOB_CPUS@` is filled in only once the grant names it.
    let key = profiles::identity(&kind, &args);
    let mut ticket = b.ticket(&kind, &args, cpus, cpu_min)?;
    let locks = b.admit(&mut ticket)?;
    // After admit, `meta` is the active ticket: its `cpu_weight` is what was granted.
    let granted = if cpus > 1 {
        number(&ticket.meta, "cpu_weight").unwrap_or(cpus).max(1)
    } else {
        1
    };
    let args = width(args, granted);
    let mut cmd = Command::new(&args[0]);
    cmd.args(&args[1..])
        .env("VIBEOS_HOST_JOB_CPUS", granted.to_string())
        // What it asked for: a narrowed run scales its fixed timeouts by requested/granted
        // (tools/pytest_plugins/host_budget.py), and nested jobs inherit both.
        .env("VIBEOS_HOST_JOB_CPUS_REQUESTED", cpus.to_string());
    cmd.env("VIBEOS_HOST_JOB_HELD", "1");
    let grow = grow && granted < cpus;
    if grow {
        cmd.env("VIBEOS_HOST_JOB_TICKET", &ticket.path);
        cmd.env("VIBEOS_HOST_JOB_USES", grow::uses_path(&ticket.path));
        ticket.meta.push_str(&format!(",\"cpu_grows_to\":{cpus}"));
    }
    // Daemons retain inherited descriptors, and any command may start one: a cargo cell edge
    // or a `cargo build` reaches sccache through RUSTC_WRAPPER, and the server it spawns
    // outlives it (2026-12-18: nine of 18 slots locked by idle sccache servers, with 115
    // tickets waiting). So no lease descriptor reaches any command. A separate guardian keeps
    // the CLOEXEC leases while the command runs, even if our parent is killed.
    let guardian = unsafe { fork() };
    if guardian < 0 {
        return Err(io::Error::last_os_error());
    }
    if guardian == 0 {
        let mut grown = Vec::new();
        let result = (|| -> io::Result<i32> {
            let _guard = b.mutex()?;
            use std::io::Seek;
            ticket.file.set_len(0)?;
            ticket.file.rewind()?;
            write!(
                ticket.file,
                "{{{},\"state\":\"active\",\"guardian_pid\":{}}}",
                ticket.meta,
                std::process::id()
            )?;
            drop(_guard);
            // A cargo cell edge compiles through RUSTC_WRAPPER=sccache, so its rustc runs in
            // the cache server, outside the edge's process tree: a tree-only peak measures
            // cargo and the sccache client (p50 0.26 GiB over 45,350 edges on 2026-12-17, none
            // of them worker-attributed). Tag and sample its workers the way a cached
            // compile's are, so the edge's learned peak is real and its 2 GiB floor can be
            // lowered from it.
            let grower =
                grow.then(|| grow::Grower::start(&ticket, granted, cpus)).transpose()?;
            let cached = cached || kind == "edge";
            telemetry::execute(&mut cmd, &b.root, &mut ticket, &key, cached, grower, &mut grown)
        })();
        let exit = match result {
            Ok(c) => c,
            Err(e) => {
                eprintln!("host-jobs guardian: {e}");
                125
            }
        };
        // _exit bypasses destructors: release leases before notifying
        // waiters, including when the original supervisor was killed.
        drop(grown);
        drop(locks);
        drop(ticket);
        unsafe { _exit(exit) }
    }
    // The guardian alone owns the leases: our copies would keep a slot locked after it has
    // released it and woken the next waiter.
    drop(locks);
    let mut status = 0;
    loop {
        if unsafe { waitpid(guardian, &mut status, 0) } >= 0 {
            break;
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
    Ok(code(std::process::ExitStatus::from_raw(status)))
}
/// A `link` ticket whose program is an ARCHIVER runs as `compile`. Callers file by tool
/// family (reactos-link's cell builds send `*-ar rcs`, cmake's launcher sends every static
/// library through `--kind link`), and the link class is capped fleet-wide at 4 because lld
/// is the RAM-heavy step. An archiver is not: across 5,059 `ar rcs` jobs in
/// job-metrics.jsonl (2026-12-08) peak RSS was 56 MiB (p99 29 MiB) and p99 run time 37 ms,
/// yet they queued behind real links for up to 924 s apiece, several in sequence per cargo
/// cell (~90 min wall on one arm64 cell build). Decided here rather than at each caller, so
/// the fix needs no rebuild of anything that calls the broker.
fn settle_kind(kind: String, args: &[std::ffi::OsString]) -> String {
    if kind != "link" {
        return kind;
    }
    let program = args.iter().map(Path::new).find(|p| {
        !p.file_name()
            .is_some_and(|n| n == "ccache" || n == "sccache")
    });
    let archiver = program.and_then(|p| p.file_name()).is_some_and(|n| {
        let n = n.to_string_lossy();
        n == "ar" || n.ends_with("-ar") || n.ends_with("ranlib")
    });
    if archiver {
        "compile".into()
    } else {
        kind
    }
}

fn rust_kind(args: &[std::ffi::OsString]) -> &'static str {
    let mut crate_type = None;
    let mut emits_link = false;
    for (i, arg) in args.iter().enumerate() {
        let arg = arg.to_string_lossy();
        if arg == "--crate-type" {
            crate_type = args.get(i + 1).map(|s| s.to_string_lossy().into_owned());
        }
        if let Some(v) = arg.strip_prefix("--crate-type=") {
            crate_type = Some(v.into());
        }
        let emit = arg.strip_prefix("--emit=").map(str::to_owned).or_else(|| {
            if arg == "--emit" {
                args.get(i + 1).map(|s| s.to_string_lossy().into_owned())
            } else {
                None
            }
        });
        emits_link |=
            emit.is_some_and(|v| v.split(',').any(|s| s.split('=').next() == Some("link")));
    }
    if emits_link
        && crate_type
            .as_deref()
            .unwrap_or("bin")
            .split(',')
            .any(|s| matches!(s, "bin" | "proc-macro" | "cdylib" | "dylib"))
    {
        "link"
    } else {
        "compile"
    }
}
fn code(s: std::process::ExitStatus) -> i32 {
    s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(1))
}
fn main() -> ExitCode {
    match run() {
        Ok(c) => ExitCode::from(c.clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("host-jobs: {e}");
            ExitCode::from(125)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archivers_never_take_a_link_slot() {
        let k = |kind: &str, argv: &[&str]| {
            settle_kind(
                kind.into(),
                &argv
                    .iter()
                    .map(std::ffi::OsString::from)
                    .collect::<Vec<_>>(),
            )
        };
        for ar in [
            "/x/bin/aarch64-w64-mingw32-ar",
            "/usr/bin/ar",
            "/usr/bin/ranlib",
            "llvm-ranlib",
        ] {
            assert_eq!(k("link", &[ar, "rcs", "lib.a"]), "compile", "{ar}");
        }
        assert_eq!(
            k(
                "link",
                &["ccache", "/x/bin/x86_64-w64-mingw32-ar", "crT", "l.a"]
            ),
            "compile"
        );
        assert_eq!(
            k("link", &["/x/bin/x86_64-w64-mingw32-clang", "-o", "x.dll"]),
            "link"
        );
        assert_eq!(k("link", &["/x/bin/ld.lld", "-o", "x.dll"]), "link");
        assert_eq!(
            k("link", &["/x/bin/llvm-ar-wrapper-but-actually-lld"]),
            "link"
        );
        assert_eq!(
            k("lint", &["/usr/bin/ar"]),
            "lint",
            "only link tickets are re-filed"
        );
    }
    #[test]
    fn aging() {
        assert_eq!(effective_rank(2, 0, 119999), 2);
        assert_eq!(effective_rank(2, 0, 120000), 0);
    }
    #[test]
    fn only_a_wide_unnested_ticket_memory_admits_holds_slots() {
        assert!(holds_slots(8, false, true));
        assert!(!holds_slots(1, false, true), "a one-slot ticket fits any freed slot");
        assert!(!holds_slots(8, true, true), "a nested ticket runs on its parent's slot");
        assert!(!holds_slots(8, false, false), "memory holds it back: slots would idle");
    }
    #[test]
    fn landing_ranks_first_and_unknown_classes_are_refused() {
        assert_eq!(rank_of("integration"), Some(0));
        assert_eq!(rank_of("interactive"), Some(1));
        assert_eq!(rank_of("background"), Some(2));
        assert_eq!(rank_of("urgent"), None);
    }
    /// The lane-share rule as these tests state it: may a `weight`-wide job start.
    fn may_start(
        active_lanes: usize,
        weight: usize,
        cpu_limit: usize,
        reserve: usize,
        landing: bool,
        land_present: bool,
    ) -> bool {
        weight <= cpu_room(0, active_lanes, cpu_limit, reserve, landing, land_present)
    }
    #[test]
    fn an_aged_weighted_job_narrows_rather_than_blocking_the_queue() {
        assert_eq!(granted_width(8, 8, 8, false), Some(8));
        assert_eq!(granted_width(8, 8, 12, false), Some(8));
        // Fresh: waits for its full width, and the queue behind it moves on.
        assert_eq!(granted_width(8, 8, 1, false), None);
        // Aged: takes what is free instead of stopping every ticket behind it.
        assert_eq!(granted_width(8, 8, 1, true), Some(1));
        assert_eq!(granted_width(8, 8, 0, true), None);
        // Elastic (`--cpus 1-3`): starts on what is free, fresh, never above its width.
        assert_eq!(granted_width(3, 1, 1, false), Some(1));
        assert_eq!(granted_width(3, 2, 1, false), None);
        assert_eq!(granted_width(3, 1, 7, false), Some(3));
        assert_eq!(granted_width(3, 1, 0, false), None);
        assert_eq!(parse_cpus("3"), Some((3, 3)));
        assert_eq!(parse_cpus("1-3"), Some((1, 3)));
        assert_eq!(parse_cpus("0"), None);
        assert_eq!(parse_cpus("3-1"), None);
        assert_eq!(parse_cpus("0-3"), None);
        // The 05:23 stall: 18 slots, a gate present (reserve 9), one 8-wide lane job active.
        // The lane head has 1 slot of room; the gate's own tickets have the whole reserve.
        assert_eq!(cpu_room(8, 8, 18, 9, false, true), 1);
        assert_eq!(cpu_room(8, 8, 18, 9, true, true), 10);
    }
    #[test]
    fn the_lane_floor_is_two_of_18_and_never_a_small_hosts_only_slots() {
        assert_eq!(lane_floor(18), 2);
        assert_eq!(lane_floor(8), 1);
        assert_eq!(lane_floor(2), 0);
    }
    #[test]
    fn a_memory_blocked_gate_heads_the_memory_queue_at_once_and_first() {
        let gate = "{\"job_class\":\"integration\",\"state\":\"waiting\"}";
        let lane = "{\"job_class\":\"interactive\",\"state\":\"waiting\"}";
        let at = 1_000_000;
        // A lane aged 5 min and a gate queued 1 s ago: the gate goes first.
        // Shortest-job-first stays inside a rank.
        let short = "{\"job_class\":\"interactive\",\"short\":true}";
        let long = "{\"job_class\":\"interactive\"}";
        assert!(dispatch_order(short, 1, at - 1_000, at) < dispatch_order(long, 1, at - 60_000, at));
        assert!(
            dispatch_order(gate, 0, at - 1_000, at) < dispatch_order(short, 1, at - 1_000, at),
            "the gate keeps its place"
        );
        assert!(
            dispatch_order(long, 1, at - 121_000, at) < dispatch_order(short, 1, at - 1_000, at),
            "an aged long ticket is ahead of every fresh short one"
        );
        assert!(
            dispatch_order(short, 1, at - 1_000, at) < dispatch_order(long, 2, at - 60_000, at),
            "nor does it cross into a lower rank's order"
        );
        let old_lane = dispatch_order(lane, 1, at - 300_000, at);
        let new_gate = dispatch_order(gate, 0, at - 1_000, at);
        assert!(new_gate < old_lane);
        // A fresh lane ticket still sorts after an aged one.
        assert!(old_lane < dispatch_order(lane, 1, at - 1_000, at));
        // Within the gate a build job passes a lint that has waited longer, aged or not. Between
        // lanes the kind says nothing.
        let ticket = |class: &str, kind: &str| {
            format!("\"job_class\":\"{class}\",\"kind\":\"{kind}\",\"state\":\"waiting\"")
        };
        let gate_lint = ticket("integration", "lint");
        for kind in ["edge", "compile", "link"] {
            let build = dispatch_order(&ticket("integration", kind), 0, at - 1_000, at);
            assert!(build < dispatch_order(&gate_lint, 0, at - 60_000, at));
            assert!(build < dispatch_order(&gate_lint, 0, at - 300_000, at));
        }
        assert!(dispatch_order(&gate_lint, 0, at - 1_000, at) < old_lane);
        assert!(
            dispatch_order(&ticket("interactive", "lint"), 1, at - 60_000, at)
                < dispatch_order(&ticket("interactive", "edge"), 1, at - 1_000, at)
        );
        let drain = DRAIN_AFTER_S as u64 * 1000;
        assert!(holds_memory_head(true, 0, drain));
        // A lane ticket aged past 2 min ranks first but does not yet drain the fleet.
        assert!(!holds_memory_head(false, 120_000, drain));
        assert!(!holds_memory_head(false, drain - 1, drain));
        assert!(holds_memory_head(false, drain, drain));
    }
    #[test]
    fn a_landing_ticket_memory_holds_back_does_not_fence_lane_slots() {
        let gate = |state: &str| {
            format!(
                "{{\"job_class\":\"integration\",\"memory_kib\":9700000,\"state\":\"{state}\"}}"
            )
        };
        let lane = "{\"job_class\":\"interactive\",\"state\":\"active\"}";
        // Running or granted: the reserve holds whatever memory says.
        assert!(reserve_engaged(&gate("active"), true, |_| false));
        // Waiting and admissible now: the reserve holds, so the gate gets its slots.
        assert!(reserve_engaged(&gate("waiting"), false, |_| true));
        // Waiting on memory: no slot helps it, so lanes keep the CPU (the 2026-12-12 stall:
        // 9 slots fenced for it, lanes at their 9, 51 tickets waiting, the host half idle).
        assert!(!reserve_engaged(&gate("waiting"), false, |_| false));
        // A lane job never engages it.
        assert!(!reserve_engaged(lane, true, |_| true));
    }
    #[test]
    fn lanes_share_a_count_of_slots_while_a_gate_is_present() {
        // 18 slots, 9 reserved: lanes may hold 9 between them while a gate is present.
        assert!(may_start(8, 1, 18, 9, false, true));
        assert!(!may_start(9, 1, 18, 9, false, true));
        // A gate job is never held back by the lane count.
        assert!(may_start(17, 1, 18, 9, true, true));
        // No gate present: lanes use every slot.
        assert!(may_start(17, 1, 18, 9, false, false));
        // No reserve takes a lane's LAST slot.
        assert!(may_start(0, 1, 18, 40, false, true));
        assert!(!may_start(1, 1, 18, 40, false, true));
        // Two slots, one reserved, gate jobs holding BOTH and one finishing: the lane
        // gets the freed slot whichever number it is (the index-range version did not).
        assert!(may_start(0, 1, 2, 1, false, true));
        // A one-slot broker and a reserve of 0 both mean "no reserve".
        assert!(may_start(0, 1, 1, 0, false, true));
        assert!(may_start(17, 1, 18, 0, false, true));
    }
    #[test]
    fn a_weighted_lane_job_counts_its_whole_width_against_the_lane_share() {
        // 18 slots, 9 for lanes while a gate runs: lanes holding 5 may start a 4-wide job,
        // not a 5-wide one; a landing job is held only by the slot count.
        assert!(may_start(5, 4, 18, 9, false, true));
        assert!(!may_start(5, 5, 18, 9, false, true));
        assert!(may_start(5, 13, 18, 9, true, true));
    }
    #[test]
    fn slot_arrays_parse_and_an_unweighted_ticket_holds_its_one_slot() {
        let w = "{\"cpu_weight\":3,\"state\":\"active\",\"cpu_slot\":4,\"cpu_slots\":[4,7,9]}";
        assert_eq!(weight(w), 3);
        assert_eq!(held_slots(w), [4, 7, 9]);
        let one = "{\"state\":\"active\",\"cpu_slot\":2}";
        assert_eq!(weight(one), 1);
        assert_eq!(held_slots(one), [2]);
        assert_eq!(numbers("{\"cpu_slots\":[]}", "cpu_slots"), Some(vec![]));
    }
    #[test]
    fn json() {
        assert_eq!(quote("a\n\"\\"), "\"a\\n\\\"\\\\\"");
    }
}
