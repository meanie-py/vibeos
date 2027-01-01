//! What the build driver reports and checks around a build: broker status, how much work ninja
//! did or would still do, cache statistics. None of it decides what a compiler is given.
//!
//! Split from build_policy.rs, which is part of the artifact store's identity: every edit here
//! used to rebuild all the cells of all three arches (9 of the identity's 27 edits in the two
//! weeks to 2026-12-19). Anything that sets an option or the environment of a compile belongs
//! in build_policy.rs, not here.
use crate::{
    build_policy::{policy_dir, policy_environment, read, Environment},
    Error, Result,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path, process::Command};

pub fn host_jobs_status(repo: &Path) -> Result<Value> {
    host_jobs_status_at(repo, &std::env::vars().collect(), &policy_dir(repo)?)
}
pub fn host_jobs_status_at(repo: &Path, ambient: &Environment, root: &Path) -> Result<Value> {
    let runner = repo.join(".cache/host-jobs/host-jobs");
    if !runner.exists() {
        return Ok(json!({"available":false}));
    }
    let mut env = ambient.clone();
    policy_environment(&mut env, read(root)?.as_ref())?;
    let result = crate::artifact_executor::supervised_output(
        Command::new(runner).arg("--status").env_clear().envs(env),
        Some(std::time::Duration::from_secs(30)),
    )?;
    if result.code != 0 {
        return Err(Error::new(format!(
            "host-jobs status failed: {}",
            result.stderr
        )));
    }
    Ok(serde_json::from_str(&result.stdout)?)
}
/// The sccache servers of THIS worktree that hold a CPU slot with no ticket, as (pid, port).
/// `env_of` reads a process's environment; `connected` says a client is talking to the port.
///
/// Empty while any job of the worktree is queued or running: builds of two arches share one
/// server, and the second to start must not stop it under the first.
fn leaked_servers(
    status: &Value,
    repo: &str,
    env_of: impl Fn(u32) -> Environment,
    connected: impl Fn(u16) -> bool,
) -> Vec<(u32, u16)> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    if list(&status["jobs"]).iter().any(|j| j["repo"] == repo) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for slot in list(&status["foreign_slots"]) {
        for holder in list(&slot["holders"]) {
            let Some(pid) = holder["pid"].as_u64().and_then(|p| u32::try_from(p).ok()) else {
                continue;
            };
            if holder["comm"] != "sccache" {
                continue;
            }
            let env = env_of(pid);
            let port = env
                .get("SCCACHE_SERVER_PORT")
                .and_then(|p| p.parse::<u16>().ok());
            if let Some(port) = port {
                if env.get("VIBEOS_JOB_REPO").is_some_and(|r| r == repo) && !connected(port) {
                    found.push((pid, port));
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}
fn process_environment(pid: u32) -> Environment {
    let bytes = fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    String::from_utf8_lossy(&bytes)
        .split('\0')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}
/// Whether /proc/net/tcp text shows an ESTABLISHED (01) connection on local `port`.
fn established(tcp: &str, port: u16) -> bool {
    let local = format!(":{port:04X}");
    tcp.lines().skip(1).any(|line| {
        let mut fields = line.split_whitespace().skip(1);
        fields.next().is_some_and(|a| a.ends_with(&local)) && fields.nth(1) == Some("01")
    })
}
/// Stop this worktree's own idle sccache server if it holds a CPU slot; one line per server.
///
/// Until 2026-12-19 a server first started inside a job inherited the job's slot lock and kept
/// it for life. Merging the fix does not free a slot such a server already holds: only its exit
/// does, and it never idles out while the lane keeps building. So a build that is about to
/// start stops it; the next compile starts a clean one. The cache itself is on disk.
pub fn release_leaked_sccache(repo: &Path) -> Result<Vec<String>> {
    let status = host_jobs_status(repo)?;
    let connected = |port| {
        ["/proc/net/tcp", "/proc/net/tcp6"]
            .iter()
            .any(|f| established(&fs::read_to_string(f).unwrap_or_default(), port))
    };
    let repo = repo.display().to_string();
    leaked_servers(&status, &repo, process_environment, connected)
        .into_iter()
        .map(|(pid, port)| {
            let result = crate::artifact_executor::supervised_output(
                Command::new("sccache")
                    .arg("--stop-server")
                    .env_remove("SCCACHE_SERVER_UDS")
                    .env("SCCACHE_SERVER_PORT", port.to_string()),
                Some(std::time::Duration::from_secs(30)),
            )?;
            Ok(if result.code == 0 {
                format!("stopped this worktree's idle sccache server (pid {pid}, port {port}): it held a CPU slot")
            } else {
                format!(
                    "WARNING: this worktree's sccache server (pid {pid}, port {port}) holds a CPU slot and did not stop: {}",
                    result.stderr.trim()
                )
            })
        })
        .collect()
}
/// How many edges a ninja run executed, from its progress lines. `[0/n]` is the
/// CONFIGURE_DEPENDS glob re-check pseudo-edge, not work, and "no work to do" is
/// authoritative over anything printed above it: an always->=1 count would hide the
/// double-rebuilt cohab cell this number exists to expose.
pub fn ninja_work(text: &str) -> Result<usize> {
    Ok(if text.contains("ninja: no work to do.") {
        0
    } else {
        regex::Regex::new(r"(?m)^\[([1-9]\d*)/\d+\]")?
            .find_iter(text)
            .count()
    })
}
/// What a `ninja -n -d explain` over a just-built tree says it would still do: the planned
/// edges' descriptions and ninja's reasons. Both empty means the build converged. The glob
/// re-check (`[0/n] Re-checking globbed directories`, and its `VerifyGlobs.cmake_force` /
/// `cmake.verify_globs` explain lines) runs on every invocation by design and is not work.
/// The dry run reads a manifest with no regenerate edge (`without_regen_edge`), so a planned
/// "Re-running CMake" cannot appear; if it ever does, it is counted as work like any edge.
pub fn dry_run_work(stdout: &str, stderr: &str) -> (Vec<String>, Vec<String>) {
    let edge = regex::Regex::new(r"^\[([1-9]\d*)/\d+\] (.*)$").unwrap();
    let text = format!("{stdout}\n{stderr}");
    if text.contains("ninja: no work to do.") {
        return (vec![], vec![]);
    }
    let mut edges = Vec::new();
    let mut reasons = Vec::new();
    for line in text.lines() {
        if let Some(c) = edge.captures(line) {
            edges.push(c[2].trim().to_owned());
        } else if let Some(why) = line.strip_prefix("ninja explain: ") {
            if !(why.contains("VerifyGlobs.cmake_force") || why.contains("cmake.verify_globs")) {
                reasons.push(why.trim().to_owned());
            }
        }
    }
    if edges.is_empty() {
        reasons.clear();
    }
    (edges, reasons)
}
/// The output nobody makes, and what is made anew because of it.
const CABINET: [&str; 5] = [
    "__some_non_existent_file",
    "reactos.inf",
    "reactos.cab",
    "CMakeFiles/reactos_cab",
    "reactos_cab",
];
/// Whether a non-empty dry-run plan is only CMake utility targets (add_custom_target: x86's
/// livecd packaging), which run on every invocation BY DESIGN: their output is a symbolic
/// `<dir>/CMakeFiles/<target>` stamp that never exists. The same edges `ninja_log_edges`
/// already excludes from the reaffirm's relink count. True when every root reason is such
/// a stamp missing and the rest are "is dirty" cascades. Any other root (an input newer
/// than its output, a changed command line, a real output missing) is a target that is
/// never up to date, and stays a failure.
///
/// Every DIRTY node must be one of those stamps or the stamp's own phony alias
/// (`boot/livecd` for `boot/CMakeFiles/livecd`). A real output that is dirty only because
/// it hangs off an always-run stamp (a `services.exe` relinked every build) is drift, even
/// though its only root is a stamp, so it fails.
///
/// The install CD's cabinet is the one other thing that is made anew each time by design:
/// cabman writes its file list into reactos.inf, so `create_iso_lists` (CMakeMacros.cmake)
/// has that file copied afresh first, by naming an output nobody makes.
pub fn utility_only(reasons: &[String]) -> bool {
    let missing =
        regex::Regex::new(r"^output ((?:\S*/)?)CMakeFiles/([^/\s]+) doesn't exist$").unwrap();
    let mut stamps = std::collections::BTreeSet::new();
    let mut aliases = std::collections::BTreeSet::new();
    for r in reasons.iter().filter(|r| !r.ends_with(" is dirty")) {
        if r == &format!("output {} doesn't exist", CABINET[0]) {
            aliases.extend(CABINET.map(str::to_owned));
            continue;
        }
        let Some(c) = missing.captures(r) else {
            return false;
        };
        stamps.insert(format!("{}CMakeFiles/{}", &c[1], &c[2]));
        aliases.insert(format!("{}{}", &c[1], &c[2]));
    }
    !(stamps.is_empty() && aliases.is_empty())
        && reasons
            .iter()
            .filter_map(|r| r.strip_suffix(" is dirty"))
            .all(|node| stamps.contains(node) || aliases.contains(node))
}
/// `build.ninja` minus its `build build.ninja: RERUN_CMAKE ...` edge (the line and its
/// indented bindings), so `ninja -f <copy> -n` plans the targets instead of stopping at a
/// manifest rebuild it can never rule out. None when there is no such edge.
pub fn without_regen_edge(manifest: &str) -> Option<String> {
    let mut out = String::with_capacity(manifest.len());
    let (mut found, mut skipping) = (false, false);
    for line in manifest.split_inclusive('\n') {
        // The output exactly: `build build.ninja.d: phony` is another edge.
        if line.starts_with("build build.ninja:") || line.starts_with("build build.ninja |") {
            found = true;
            skipping = true;
            continue;
        }
        if skipping && line.starts_with(' ') {
            continue;
        }
        skipping = false;
        out.push_str(line);
    }
    found.then_some(out)
}
/// After a REAL `ninja -d explain build.ninja` on a just-built tree: ninja's reasons if it
/// re-ran CMake (a configure input that is never up to date), else None.
pub fn regen_reasons(stdout: &str, stderr: &str) -> Option<Vec<String>> {
    let text = format!("{stdout}\n{stderr}");
    if !text.contains("Re-running CMake") {
        return None;
    }
    Some(
        text.lines()
            .filter_map(|l| l.strip_prefix("ninja explain: "))
            .filter(|why| !why.contains("VerifyGlobs.cmake_force"))
            .map(|why| why.trim().to_owned())
            .collect(),
    )
}
/// How many edges a ninja run actually rewrote: `.ninja_log` entries whose output exists
/// under `build`, is not cmake's glob-check stamp, and was written at or after `since_ns`
/// (the log's third field is the output's mtime in ns since the epoch), one per edge
/// `(start, end, command hash)`.
///
/// Not ninja's [n/m] progress lines (`ninja_work`): those also count output-less utility
/// edges that run on EVERY invocation by design (x86 livecd packaging, arm64's rshell), so
/// a warm re-affirm on an idle tree read "relinked 1"/"relinked 2" forever. And not "the
/// lines appended since": a cmake re-run makes ninja recompact the log, rewriting it, so a
/// byte offset from before lands mid-file (it counted 4874 for a 36-edge re-affirm). An
/// output's mtime survives recompaction, and a restat'd output the edge left unchanged is
/// correctly not a relink.
pub fn ninja_log_edges(log: &str, build: &Path, since_ns: u128) -> usize {
    let marker = format!(
        "/{}/",
        build.file_name().unwrap_or_default().to_string_lossy()
    );
    let mut edges = std::collections::BTreeSet::new();
    for line in log.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if line.starts_with('#') || f.len() != 5 {
            continue;
        }
        if f[2].parse::<u128>().map_or(true, |mtime| mtime < since_ns) {
            continue;
        }
        let out = f[3];
        // `/tmp/vibeos/build-amd64/x` (canonical mount) -> `x`; relative paths as they are.
        let rel = match out.find(&marker) {
            Some(i) if out.starts_with('/') => &out[i + marker.len()..],
            _ => out,
        };
        if rel != "CMakeFiles/cmake.verify_globs" && build.join(rel).is_file() {
            edges.insert((f[0], f[1], f[4]));
        }
    }
    edges.len()
}
pub(crate) fn sccache(text: &str) -> Value {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return json!({});
    };
    let stats = v.get("stats").unwrap_or(&v);
    if !stats.is_object() {
        return json!({});
    }
    fn total(v: &Value) -> i128 {
        let v = v.get("counts").unwrap_or(v);
        if let Some(m) = v.as_object() {
            return m
                .values()
                .filter_map(|v| {
                    v.as_number()
                        .and_then(|n| n.to_string().parse::<i128>().ok())
                })
                .sum();
        }
        v.as_number()
            .and_then(|n| n.to_string().parse().ok())
            .unwrap_or(0)
    }
    let hits = total(&stats["cache_hits"]);
    let misses = total(&stats["cache_misses"]);
    let denom = hits + misses;
    json!({"requests":total(&stats["compile_requests"]),"hits":hits,"misses":misses,"hit_rate":if denom==0 {0.0} else {hits as f64/denom as f64},
        "non_cacheable":total(&stats["requests_not_cacheable"]),"non_cacheable_reasons":stats.get("not_cached").cloned().unwrap_or_else(||json!({})),"cache_errors":total(&stats["cache_errors"]),"compilations":total(&stats["compilations"])})
}
pub(crate) fn ccache(text: &str) -> Value {
    let mut counts = BTreeMap::new();
    for line in text.lines() {
        let p: Vec<_> = line.split('\t').collect();
        if p.len() == 2 {
            if let Ok(n) = p[1].trim().parse::<u64>() {
                counts.insert(p[0].trim(), n as u128);
            }
        }
    }
    let hits = counts.get("direct_cache_hit").copied().unwrap_or(0)
        + counts.get("preprocessed_cache_hit").copied().unwrap_or(0);
    let misses = counts.get("cache_miss").copied().unwrap_or(0);
    json!({"hits":hits,"misses":misses,"hit_rate":if hits+misses==0 {0.0} else {hits as f64/(hits+misses) as f64}})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_this_worktrees_idle_slot_holding_sccache_is_stopped() {
        let holder = |slot: u32, pid: u32, comm: &str| json!({"slot": slot, "holders": [{"pid": pid, "comm": comm}]});
        let foreign = json!([
            holder(0, 10, "sccache"),
            holder(1, 10, "sccache"),
            holder(2, 11, "sccache"),
            holder(3, 12, "rustc"),
            holder(4, 13, "sccache"),
        ]);
        let env_of = |pid: u32| -> Environment {
            let (repo, port) = match pid {
                10 => ("/w/mine", "7076"),
                11 => ("/w/mine-too", "4693"),
                12 => ("/w/mine", "7077"),
                _ => ("/w/mine", "7078"),
            };
            [("VIBEOS_JOB_REPO", repo), ("SCCACHE_SERVER_PORT", port)]
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .into()
        };
        let busy = |port: u16| port == 7078;
        let other = json!({"repo": "/w/mine-too", "state": "active"});
        let status = json!({"jobs": [other], "foreign_slots": foreign});
        assert_eq!(
            leaked_servers(&status, "/w/mine", env_of, busy),
            [(10, 7076)]
        );
        // Another build of this worktree is running: its compiles use that server.
        let mine = json!({"repo": "/w/mine", "state": "waiting"});
        let status = json!({"jobs": [mine], "foreign_slots": foreign});
        assert!(leaked_servers(&status, "/w/mine", env_of, busy).is_empty());
        // A broker from before `foreign_slots`.
        assert!(leaked_servers(&json!({"jobs": []}), "/w/mine", env_of, busy).is_empty());
    }
    #[test]
    fn an_established_connection_is_told_from_a_listener() {
        let tcp = "  sl  local_address rem_address   st tx_queue\n   \
            0: 0100007F:1BA4 00000000:0000 0A 0\n   \
            1: 0100007F:1BA5 0100007F:C350 01 0\n   \
            2: 0100007F:C351 0100007F:1BA4 01 0\n";
        assert!(!established(tcp, 7076));
        assert!(established(tcp, 7077));
    }
    #[test]
    fn a_dry_run_counts_planned_edges_and_keeps_ninjas_reasons() {
        let glob = "[0/2] Re-checking globbed directories...\nninja: no work to do.\n";
        let why = "ninja explain: output /tmp/vibeos/build-amd64/CMakeFiles/VerifyGlobs.cmake_force of phony edge with no inputs doesn't exist\n";
        assert_eq!(dry_run_work(glob, why), (vec![], vec![]));
        // The 2026-12-05 widl depfile: every RPC stub planned again on an unchanged tree.
        let out = "[0/2] Re-checking globbed directories...\n[1/2] Generating browser_s.c, browser_s.h\n[2/2] Linking C shared library base/services/browser/browser.dll\n";
        let err = format!("{why}ninja explain: expected depfile 'base/services/browser/browser_s.c.d' to mention 'base/services/browser/browser_s.c', got '/tmp/vibeos/build-amd64/base/services/browser/browser_s.c'\n");
        let (edges, reasons) = dry_run_work(out, &err);
        assert_eq!(
            edges,
            [
                "Generating browser_s.c, browser_s.h",
                "Linking C shared library base/services/browser/browser.dll"
            ]
        );
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].starts_with("expected depfile"));
        // The dry run reads a manifest without the regenerate edge, so one planned there is
        // real work, never the `-n` artefact it used to be filtered as.
        let (edges, _) = dry_run_work(
            "[0/2] Re-checking globbed directories...\n[1/2] Re-running CMake...\n",
            why,
        );
        assert_eq!(edges, ["Re-running CMake..."]);
    }
    #[test]
    fn the_dry_run_manifest_drops_only_the_regenerate_edge() {
        let m = "include CMakeFiles/rules.ninja\n\nbuild a.obj: CXX a.cpp\n  FLAGS = -O2\n\n\
                 build build.ninja: RERUN_CMAKE /tmp/vibeos/build-amd64/CMakeFiles/cmake.verify_globs | x\n  \
                 pool = console\n\n\n# A missing CMake input file is not an error.\n\n\
                 build x: phony\nbuild build.ninja.d: phony\n";
        let out = without_regen_edge(m).unwrap();
        assert!(
            !out.contains("RERUN_CMAKE") && !out.contains("pool = console"),
            "{out}"
        );
        assert!(out.contains("build a.obj: CXX a.cpp\n  FLAGS = -O2\n"));
        assert!(out.contains("# A missing CMake input file is not an error.\n"));
        assert!(
            out.contains("build x: phony\nbuild build.ninja.d: phony\n"),
            "{out}"
        );
        assert_eq!(without_regen_edge("build a.obj: CXX a.cpp\n"), None);
    }
    #[test]
    fn only_symbolic_utility_stamps_count_as_by_design() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // i386, 2026-12-10: the whole plan after a converged build.
        assert!(utility_only(&r(&[
            "output boot/CMakeFiles/livecd doesn't exist",
            "boot/CMakeFiles/livecd is dirty",
            "boot/livecd is dirty",
        ])));
        // A real never-up-to-date cause beside it still fails.
        assert!(!utility_only(&r(&[
            "output boot/CMakeFiles/livecd doesn't exist",
            "output dll/x.dll older than most recent input dll/x.def (1 vs 2)",
        ])));
        assert!(
            !utility_only(&r(&["output dll/x.dll doesn't exist"])),
            "a real output"
        );
        assert!(
            !utility_only(&r(&["output dll/CMakeFiles/x.dir/a.obj doesn't exist"])),
            "an object, not a stamp"
        );
        assert!(
            !utility_only(&r(&["boot/livecd is dirty"])),
            "no root at all is not evidence"
        );
        // ctail i386, 2026-12-10: a real binary dirty off a stamp is drift, not design.
        assert!(
            !utility_only(&r(&[
                "output base/system/services/CMakeFiles/services doesn't exist",
                "base/system/services/CMakeFiles/services is dirty",
                "base/system/services/services is dirty",
                "base/system/services/services.exe is dirty",
            ])),
            "a relinked .exe"
        );
        assert!(!utility_only(&[]));
        // amd64 with --extra-target bootcd, 2026-12-31.
        let cabinet = [
            "output boot/CMakeFiles/livecd doesn't exist",
            "boot/CMakeFiles/livecd is dirty",
            "boot/livecd is dirty",
            "output __some_non_existent_file doesn't exist",
            "reactos.inf is dirty",
            "reactos.cab is dirty",
            "CMakeFiles/reactos_cab is dirty",
            "__some_non_existent_file is dirty",
            "output boot/CMakeFiles/bootcd doesn't exist",
            "boot/CMakeFiles/bootcd is dirty",
            "reactos_cab is dirty",
            "boot/bootcd is dirty",
        ];
        assert!(utility_only(&r(&cabinet)));
        let with = |more: &'static str| r(&[&cabinet[..], &[more]].concat());
        assert!(!utility_only(&with("dll/x.dll is dirty")));
        assert!(!utility_only(&with(
            "output reactos.cab older than most recent input dll/x.dll (1 vs 2)"
        )));
        assert!(
            !utility_only(&r(&[
                "output boot/CMakeFiles/livecd doesn't exist",
                "reactos.cab is dirty"
            ])),
            "the cabinet without its own reason"
        );
    }
    #[test]
    fn a_real_regen_pass_reports_why_cmake_reran() {
        let quiet = "[0/2] Re-checking globbed directories...\n";
        let force = "ninja explain: output /tmp/vibeos/build-amd64/CMakeFiles/VerifyGlobs.cmake_force of phony edge with no inputs doesn't exist\n";
        assert_eq!(regen_reasons(quiet, force), None);
        // 2026-12-06: wow64cpu's configure deps on build-i386 directories.
        let why = format!("{force}ninja explain: output build.ninja older than most recent input /tmp/vibeos/build-i386/base/applications/regedit (1 vs 2)\n");
        let reasons = regen_reasons("[1/2] Re-running CMake...\n", &why).unwrap();
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].contains("build-i386/base/applications/regedit"));
    }
    #[test]
    fn ninja_log_edges_counts_only_files_rewritten_since_the_stage() {
        let t = tempfile::tempdir().unwrap();
        let build = t.path().join("build-amd64");
        fs::create_dir_all(build.join("CMakeFiles")).unwrap();
        fs::create_dir_all(build.join("dll")).unwrap();
        fs::write(build.join("CMakeFiles/cmake.verify_globs"), "").unwrap();
        fs::write(build.join("dll/x.dll"), "").unwrap();
        fs::write(build.join("dll/old.dll"), "").unwrap();
        let since = 1_000;
        // The idle re-affirm of 2026-12-08: the glob check, then livecd's utility edge
        // (logged relative and canonical, mtime 0, output never exists).
        let idle = "1\t2\t5000\t/tmp/vibeos/build-amd64/CMakeFiles/cmake.verify_globs\th1\n\
                    3\t9\t0\tboot/CMakeFiles/livecd\th2\n\
                    3\t9\t0\t/tmp/vibeos/build-amd64/boot/CMakeFiles/livecd\th2\n";
        assert_eq!(ninja_log_edges(idle, &build, since), 0);
        // A relink (two outputs, one edge), an output last written before the stage, and
        // the same lines again as a recompacted log re-emits them: still one edge.
        let relink = format!(
            "# ninja log v5\n7\t8\t900\tdll/old.dll\th4\n{idle}\
             4\t8\t2000\t/tmp/vibeos/build-amd64/dll/x.dll\th3\n4\t8\t2000\tdll/x.pdb\th3\n"
        );
        assert_eq!(ninja_log_edges(&relink, &build, since), 1);
        assert_eq!(
            ninja_log_edges(&format!("{relink}{relink}"), &build, since),
            1
        );
    }
    #[test]
    fn ninja_work_counts_executed_edges_only() {
        // "relinked N" is the signal: a re-affirm that relinks every build is a wiring bug.
        assert_eq!(ninja_work("ninja: no work to do.\n").unwrap(), 0);
        let three = "[1/3] Building kernel-rust\n[2/3] Linking ntoskrnl.exe\n[3/3] done\n";
        assert_eq!(ninja_work(three).unwrap(), 3);
        // only at line start: a diagnostic quoting a progress line must not count
        assert_eq!(ninja_work("note: see [1/3] in the log\n").unwrap(), 0);
        // VERBATIM no-op re-affirm: [0/n] is the glob re-check pseudo-edge
        let glob = "[0/2] Re-checking globbed directories...\nninja: no work to do.\n";
        assert_eq!(ninja_work(glob).unwrap(), 0);
        // "no work to do" is authoritative over earlier progress lines
        assert_eq!(
            ninja_work("[1/2] Building x\nninja: no work to do.\n").unwrap(),
            0
        );
        let real = "[0/2] Re-checking globbed directories...\n[1/1] Linking ntoskrnl.exe\n";
        assert_eq!(ninja_work(real).unwrap(), 1);
    }
}
