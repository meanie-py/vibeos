//! Per-command observations: sampled simultaneous tree RSS plus kernel-reported
//! largest-process high-water RSS. Local cache workers are request-tagged.
use super::{code, lock, memory, now, open, profiles, quote, Ticket};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
#[repr(C)]
#[derive(Default)]
struct Timeval {
    seconds: std::ffi::c_long,
    micros: std::ffi::c_long,
}
#[repr(C)]
#[derive(Default)]
struct Usage {
    user: Timeval,
    system: Timeval,
    maxrss: std::ffi::c_long,
    other: [std::ffi::c_long; 13],
}
unsafe extern "C" {
    fn wait4(pid: i32, status: *mut i32, options: i32, usage: *mut Usage) -> i32;
}

pub fn execute(
    cmd: &mut Command,
    root: &Path,
    ticket: &mut Ticket,
    key: &str,
    cached: bool,
    grower: Option<crate::grow::Grower>,
    grown: &mut Vec<fs::File>,
) -> io::Result<i32> {
    use std::os::unix::process::ExitStatusExt;
    let before = memory::snapshot()?;
    let pressure_before = pressure()?;
    fs::create_dir_all(root.join("memory-live"))?;
    let live_path = root
        .join("memory-live")
        .join(ticket.path.file_name().unwrap());
    let started = Instant::now();
    let start_ms = now();
    let token = format!(
        "{}-{}-{}",
        std::process::id(),
        start_ms,
        ticket.path.file_name().unwrap().to_string_lossy()
    );
    if cached {
        cmd.env(crate::cache_memory::MARKER, &token);
    }
    use std::os::unix::ffi::OsStrExt;
    let argv: Vec<Vec<u8>> = std::iter::once(cmd.get_program())
        .chain(cmd.get_args())
        .map(|a| a.as_bytes().to_vec())
        .collect();
    let child = cmd.spawn()?;
    let mut usage = Usage::default();
    let mut status = 0;
    // Wait synchronously for exit; a sampler sleeps on a condition variable
    // so cache hits do not pay a polling interval on every invocation.
    let stop = std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let signal = stop.clone();
    let sample_path = live_path.clone();
    let pid = child.id();
    let edge = ticket.meta.contains("\"kind\":\"edge\"");
    let sampler = std::thread::Builder::new()
        .name("memory-sampler".into())
        .spawn(move || {
            let mut peak = 0;
            let mut workers = crate::cache_memory::Workers::new(&token, &argv);
            let mut samples = 0;
            let mut error = None;
            let mut steps = edge.then(crate::steps::Steps::default);
            let mut sampled = started;
            loop {
                let rss = if cached && samples > 0 {
                    let mut pids = memory::process_tree_pids(pid);
                    if let Some(steps) = &mut steps {
                        let seen = crate::steps::of(&crate::steps::comms(&pids));
                        let at = Instant::now();
                        steps.saw(seen, at - sampled);
                        sampled = at;
                    }
                    workers.extend(&mut pids, pid);
                    memory::process_rss_kib(&pids) + memory::process_hwm_kib(&workers.live())
                } else if cached {
                    // Delay daemon discovery until 100ms: short cache hits do
                    // not need a process-table scan. Avoid charging a server
                    // which has not yet detached from its startup client.
                    memory::process_rss_kib(&std::collections::HashSet::from([pid]))
                } else {
                    memory::process_tree_rss_kib(pid)
                };
                samples += 1;
                peak = peak.max(rss);
                if error.is_none() {
                    let contents = format!(
                        "{{\"rss_kib\":{rss},\"peak_kib\":{peak},\"sample_ms\":{}}}",
                        now()
                    );
                    if let Err(e) = atomic_live(&sample_path, &contents) {
                        error = Some(e);
                    }
                }
                let (mutex, wake) = &*signal;
                let done = mutex.lock().unwrap();
                let (done, _) = wake
                    .wait_timeout_while(done, Duration::from_millis(100), |done| !*done)
                    .unwrap();
                if *done {
                    break;
                }
            }
            let steps = steps.map(|mut steps| {
                steps.ended(sampled.elapsed());
                steps.json()
            });
            (steps, peak, error, workers.matched.len(), workers.unreadable, workers.exited)
        });
    let waited = loop {
        let result = unsafe { wait4(child.id() as i32, &mut status, 0, &mut usage) };
        if result > 0 {
            break Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            break Err(e);
        }
    };
    *stop.0.lock().unwrap() = true;
    stop.1.notify_one();
    // Even if the OS refused the sampler thread, reap the command above
    // before releasing its leases or returning the telemetry error.
    let (steps, peak, error, cache_worker_pids, cache_scan_denied, cache_worker_exited) = sampler?
        .join()
        .map_err(|_| io::Error::other("memory sampler panicked"))?;
    waited?;
    if let Some(grower) = grower {
        let end = grower.finish()?;
        *grown = end.locks;
        if !end.meta.is_empty() {
            ticket.meta = end.meta;
        }
    }
    let exit = code(std::process::ExitStatus::from_raw(status));
    let child_peak = usize::try_from(usage.maxrss).unwrap_or(0);
    let observed = peak.max(child_peak);
    let _ = fs::remove_file(live_path);
    if let Some(e) = error {
        return Err(e);
    } // never abandon a live child on telemetry I/O failure
    let mut profile = (None, None);
    let profiles_root = root.join("memory-profiles");
    let records = !ticket.meta.contains("\"kind\":\"edge\"")
        || edge_records(
            observed,
            cache_worker_pids,
            profiles::load_peak(&profiles_root, key)?,
        );
    if observed > 0 && records {
        // A learned peak may fall by at most the host's headroom per run (profiles.rs).
        let headroom = super::number(&ticket.meta, "memory_headroom_kib").unwrap_or(0);
        // `--cpus N`: the peak belongs to the width it ran at.
        if let Some(to) = super::number(&ticket.meta, "cpu_weight") {
            let from = super::number(&ticket.meta, "cpu_grown_from").unwrap_or(to);
            let to = super::number(&ticket.meta, "cpu_widest").unwrap_or(to).max(to);
            profiles::record_wide(&profiles_root, key, observed, (from, to), now())?;
        }
        let (before, after) =
            profiles::record_peak(&profiles_root, key, observed, headroom)?;
        profile = (before, Some(after));
        // Which build wrote this reading: an oversize head whose tool has changed since may
        // be re-estimated without it (main.rs reestimate).
        let argv: Vec<std::ffi::OsString> = std::iter::once(cmd.get_program())
            .chain(cmd.get_args())
            .map(ToOwned::to_owned)
            .collect();
        profiles::record_tool(&profiles_root, key, &argv)?;
        profiles::maybe_prune(&profiles_root, key);
    }
    let after = memory::snapshot()?;
    let pressure_after = pressure()?;
    let attribution = if cached {
        "request-tagged-local-cache-workers-and-client"
    } else {
        "process-tree-samples-and-wait4"
    };
    let elapsed = started.elapsed().as_millis();
    // Every run teaches its command's duration (profiles::is_short orders the queue by it).
    // A nested ticket runs inside its parent's grant and never queues, so it teaches nothing.
    if !ticket.meta.contains("\"nested_in\":") {
        let _ = profiles::record_duration(
            &profiles_root,
            key,
            u64::try_from(elapsed).unwrap_or(u64::MAX),
        );
    }
    let observation = if cached {
        quote(cache_observation(cache_worker_pids, cache_worker_exited, elapsed))
    } else {
        "null".into()
    };
    let queued = start_ms.saturating_sub(
        super::number(&ticket.meta, "created_ms").unwrap_or(start_ms as usize) as u64,
    );
    let cpu_user_us = usage.user.seconds as i128 * 1_000_000 + usage.user.micros as i128;
    let cpu_system_us = usage.system.seconds as i128 * 1_000_000 + usage.system.micros as i128;
    // Only an edge has steps: `"steps_ms":{"cargo":..,"build_script":..,"link":..}`.
    let steps = steps.map_or(String::new(), |s| format!(",\"steps_ms\":{s}"));
    let record = format!("{{{},\"attribution\":{},\"exit\":{exit},\"queue_ms\":{queued},\"elapsed_ms\":{elapsed}{steps},\"sampled_tree_peak_kib\":{peak},\"wait4_maxrss_kib\":{child_peak},\"cache_worker_pids\":{cache_worker_pids},\"cache_scan_denied\":{cache_scan_denied},\"cache_worker_exited\":{cache_worker_exited},\"cache_observation\":{observation},\"cpu_user_us\":{cpu_user_us},\"cpu_system_us\":{cpu_system_us},\"memory_pressure_before\":{},\"memory_pressure_after\":{},\"available_before_kib\":{},\"available_after_kib\":{},\"profile_key\":{},\"profile_before_kib\":{},\"profile_after_kib\":{}}}\n", ticket.meta, quote(attribution), quote(&pressure_before), quote(&pressure_after), before.available_kib, after.available_kib, quote(key), json_opt(profile.0), json_opt(profile.1));
    append(root, &record, kept(&ticket.meta, profile, &observation))?;
    Ok(exit)
}
/// What the sampler saw of a cached request's daemon side. A cache HIT runs no worker,
/// so "no worker" alone cannot tell a hit from a miss the scan never caught. The scan
/// runs every 100ms from the second sample, so a miss whose rustc outlives ~300ms is
/// always seen at least as a candidate. `none_long` is therefore the suspicious bucket:
/// near zero means unmatched requests are hits or short misses, and the learned peaks
/// can be trusted.
/// Whether an edge's peak may enter its profile. A cell's rustc runs in the sccache server, so
/// only a run that measured a compiling worker saw the compile; a cache hit saw cargo and the
/// client (0.26 GiB p50). Hits outnumber compiles ~17:1, so if they counted, a cell's window
/// would fill with hits and its next compile, often all cells at once after a master merge,
/// would run 1-2 GiB over what it reserved. A hit may still RAISE the profile (a PE link runs
/// in the edge's own tree and is measured either way), and with no profile yet, only past the
/// floor the edge already reserves.
pub(crate) fn edge_records(observed: usize, workers: usize, profile: Option<usize>) -> bool {
    workers > 0
        || observed > profile.unwrap_or(crate::admission::CELL_EDGE_FLOOR)
}

pub(crate) fn cache_observation(matched: usize, exited: usize, elapsed_ms: u128) -> &'static str {
    match (matched, exited) {
        (1.., _) => "worker",
        (0, 1..) => "exited",
        _ if elapsed_ms >= 300 => "none_long",
        _ => "none_short",
    }
}

fn atomic_live(path: &Path, contents: &str) -> io::Result<()> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, contents)?;
    fs::rename(temp, path)
}
fn json_opt(v: Option<usize>) -> String {
    v.map_or_else(|| "null".into(), |n| n.to_string())
}

/// Whether a record also goes to the long-lived `job-metrics-kept.jsonl`. The main log
/// turns over in minutes (64 MiB is ~6 min of a busy fleet's compiles), so a profile
/// reading could not be traced to its job an hour later. Kept: every job that is not a
/// per-unit compile or link (lint, rust, test, gate checks…: a few hundred a day), and a
/// per-unit job that moved its profile MATERIALLY.
///
/// "Moved at all" was the first rule, and it kept the whole fleet. A unit's key is
/// shared by every worktree that compiles that file, so it is NOT recorded once: each
/// lane's rebuild re-records it and the max-of-5 window shifts by a hair. On
/// 2026-12-10 that was 4,801 compile "moves" in five minutes, median 0.2%, and the
/// 48 MiB file held five minutes instead of a week. A move that changes the
/// reservation by less than `MATERIAL_KIB` or a quarter is not one admission can feel.
///
/// Also kept: a cached request whose daemon side was seen COMPILING (`cache_observation`
/// worker / exited / none_long). Those are the server-side rustc peaks the 4 GiB rust
/// floor must be judged against, and they are a few per busy half-hour, while keeping
/// every rustc record would be 75-315 MiB a day. Hits (`none_short`) say nothing about
/// a compiler's peak.
pub(crate) fn kept(
    meta: &str,
    profile: (Option<usize>, Option<usize>),
    observation: &str,
) -> bool {
    let per_unit = meta.contains("\"kind\":\"compile\"") || meta.contains("\"kind\":\"link\"");
    let material = matches!(profile, (Some(before), Some(after))
        if before.abs_diff(after) >= (before / 4).max(MATERIAL_KIB));
    let compiled = matches!(observation, "\"worker\"" | "\"exited\"" | "\"none_long\"");
    !per_unit || material || compiled
}

const MATERIAL_KIB: usize = 128 * 1024;

const MAIN_CAP: u64 = 64 * 1024 * 1024;
/// About a week: 2026-12-10's first hours wrote ~1.1 MB per 3 h (675 records), so 48 MiB
/// holds 5 days in the live file plus up to as much again in `.previous`.
const KEPT_CAP: u64 = 48 * 1024 * 1024;

fn append(root: &Path, record: &str, keep: bool) -> io::Result<()> {
    let guard = open(&root.join("job-metrics.lock"))?;
    lock(&guard, false)?;
    append_rotating(root, "job-metrics", MAIN_CAP, record)?;
    if keep {
        append_rotating(root, "job-metrics-kept", KEPT_CAP, record)?;
    }
    Ok(())
}

/// Append to `<stem>.jsonl`, first moving it to `<stem>.previous.jsonl` once it reaches
/// `cap`: at most 2x cap on disk, and never less than one full file of history.
fn append_rotating(root: &Path, stem: &str, cap: u64, record: &str) -> io::Result<()> {
    let path = root.join(format!("{stem}.jsonl"));
    if fs::metadata(&path).is_ok_and(|m| m.len() >= cap) {
        fs::rename(&path, root.join(format!("{stem}.previous.jsonl")))?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(record.as_bytes())
}

// PSI reports host contention independently of the broker's reservations.
// Absence means the kernel does not expose PSI; other read errors are fatal.
fn pressure() -> io::Result<String> {
    match fs::read_to_string("/proc/pressure/memory") {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok("unavailable".into()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_cached_request_names_what_its_daemon_side_showed() {
        let floor = crate::admission::CELL_EDGE_FLOOR;
        assert!(edge_records(300_000, 1, None), "a compile starts the profile");
        assert!(edge_records(300_000, 1, Some(2_000_000)), "and may lower it");
        assert!(!edge_records(300_000, 0, None), "a hit cannot start a profile below the floor");
        assert!(!edge_records(300_000, 0, Some(900_000)), "or lower one");
        assert!(edge_records(floor + 1, 0, None), "but a hit over the floor is real memory");
        assert!(edge_records(950_000, 0, Some(900_000)), "and so is one over the profile");
        assert_eq!(cache_observation(2, 0, 50), "worker");
        assert_eq!(cache_observation(1, 3, 9000), "worker");
        assert_eq!(cache_observation(0, 2, 9000), "exited");
        assert_eq!(cache_observation(0, 0, 300), "none_long", "long enough that a miss is seen");
        assert_eq!(cache_observation(0, 0, 299), "none_short");
    }

    use super::*;

    #[test]
    fn non_unit_jobs_and_profile_moves_are_kept_first_recordings_are_not() {
        let lint = "\"kind\":\"lint\"";
        let compile = "\"kind\":\"compile\"";
        let link = "\"kind\":\"link\"";
        assert!(kept(lint, (None, Some(5)), "null"));
        assert!(kept(lint, (None, None), "null"), "even with no peak recorded");
        assert!(!kept(compile, (None, Some(5)), "null"), "a one-shot unit's first recording");
        assert!(!kept(link, (Some(5), Some(5)), "null"), "an unchanged profile");
        let g = 1024 * 1024;
        assert!(kept(compile, (Some(g), Some(2 * g)), "null"), "a material move is kept whatever the kind");
        assert!(kept(link, (Some(2 * g), Some(g)), "null"));
        assert!(!kept(compile, (Some(g), Some(g + 2048)), "null"), "a fleet re-record's hair-shift");
        assert!(!kept(link, (Some(100 * 1024), Some(200 * 1024)), "null"), "doubled, but under 128 MiB");
        assert!(!kept(compile, (Some(8 * g), Some(9 * g)), "null"), "1 GiB on 8 is under a quarter");
        // A cache miss that ran a compiler is kept for the rust-floor evidence; a hit is not.
        for seen in ["\"worker\"", "\"exited\"", "\"none_long\""] {
            assert!(kept(compile, (Some(g), Some(g)), seen), "{seen}");
        }
        assert!(!kept(compile, (Some(g), Some(g)), "\"none_short\""), "a cache hit");
    }

    #[test]
    fn rotation_keeps_one_full_previous_file() {
        let dir = std::env::temp_dir().join(format!("telemetry-rot-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for i in 0..5 {
            append_rotating(&dir, "m", 10, &format!("record{i}\n")).unwrap();
        }
        // 8 bytes each, cap 10: rotated before records 2 and 4.
        assert_eq!(fs::read_to_string(dir.join("m.previous.jsonl")).unwrap(), "record2\nrecord3\n");
        assert_eq!(fs::read_to_string(dir.join("m.jsonl")).unwrap(), "record4\n");
        fs::remove_dir_all(&dir).unwrap();
    }
}
