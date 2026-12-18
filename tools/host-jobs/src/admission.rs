//! Soft memory reservations alongside the CPU/link broker. Reservations are
//! estimates, not kernel limits: running commands are never killed or suspended.
use super::{memory, non_negative, number, positive, profiles};
use std::{ffi::OsString, fs, io, path::Path};

pub const MIB: usize = 1024;
pub const GIB: usize = 1024 * MIB;
#[derive(Clone, Copy)]
pub struct Policy {
    pub budget: usize,
    pub headroom: usize,
}
impl Policy {
    pub fn read() -> io::Result<Self> {
        let snapshot = memory::snapshot()?;
        let headroom = non_negative(
            "VIBEOS_HOST_MEMORY_HEADROOM_MIB",
            (snapshot.total_kib / 8).min(8 * GIB) / MIB,
        )?
        .checked_mul(MIB)
        .ok_or_else(|| io::Error::other("memory headroom overflow"))?;
        let default = snapshot.total_kib.saturating_sub(headroom) / MIB;
        let budget = positive("VIBEOS_HOST_MEMORY_MIB", default)?
            .checked_mul(MIB)
            .ok_or_else(|| io::Error::other("memory budget overflow"))?;
        if budget == 0 || headroom >= snapshot.total_kib {
            return Err(io::Error::other(
                "memory headroom leaves no usable capacity",
            ));
        }
        Ok(Self {
            budget: budget.min(snapshot.total_kib - headroom),
            headroom,
        })
    }
}
pub fn estimate(kind: &str, args: &[OsString], root: &Path, key: &str) -> io::Result<usize> {
    estimate_with(kind, args, root, key, true)
}

/// `estimate`, optionally ignoring the learned profile (the kind's default alone).
pub fn estimate_with(
    kind: &str,
    args: &[OsString],
    root: &Path,
    key: &str,
    use_profile: bool,
) -> io::Result<usize> {
    // VIBEOS_HOST_JOB_MEMORY_MIB is read here and only here, so the estimate itself is a
    // pure function the tests can call: a test that let it read the environment failed
    // whenever its caller exported the variable (the same leak as VIBEOS_JOB_CLASS in
    // diskspace's tests under the integrator's gate, 2026-12-12).
    let explicit = match std::env::var_os("VIBEOS_HOST_JOB_MEMORY_MIB") {
        Some(_) => Some(positive("VIBEOS_HOST_JOB_MEMORY_MIB", 1)?),
        None => None,
    };
    let wrapped = ["RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"]
        .iter()
        .any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()));
    estimate_from(kind, args, root, key, use_profile, explicit, wrapped)
}
/// `estimate_with` given the explicit override (MiB) instead of reading it.
fn estimate_from(
    kind: &str,
    args: &[OsString],
    root: &Path,
    key: &str,
    use_profile: bool,
    explicit_mib: Option<usize>,
    wrapped: bool,
) -> io::Result<usize> {
    let rust = args
        .iter()
        .any(|a| a == "--crate-name" || a == "tools.artifact_executor")
        || args
            .iter()
            .any(|a| Path::new(a).file_stem().is_some_and(|s| s == "rustc"));
    let cargo = args
        .first()
        .is_some_and(|a| Path::new(a).file_stem().is_some_and(|s| s == "cargo"));
    let floor = match kind {
        // A cargo under a lint ticket (check-tooling's `cargo test`s, check's linter
        // bootstrap) is a compile, not a whole-tree lint: the 6 GiB lint floor reserved 6 GiB
        // for each where the measured peaks were 0.02-3.87 GiB (2026-12-13), and with no
        // compiler wrapper rustc runs inside the sampled tree, so its learned peak is real.
        // Through a wrapper (sccache) the compiler may run outside the tree: keep 6 GiB.
        // A cargo cell edge (gcc.cmake): one slot, and everything under it (build.rs, the
        // body executor, rustc, the PE link) passes through on its grant, one step at a
        // time (CARGO_BUILD_JOBS=1, the executor's --jobs 1), so the edge reserves its
        // largest step.
        "edge" => CELL_EDGE_FLOOR,
        "lint" if cargo && !wrapped => CARGO_LINT_FLOOR,
        "lint" => 6 * GIB,
        _ if rust => rust_floor(args),
        "link" => 2 * GIB,
        _ => 512 * MIB,
    };
    // An explicit estimate is useful for known workloads and process fixtures.
    if let Some(mib) = explicit_mib {
        return mib
            .checked_mul(MIB)
            .ok_or_else(|| io::Error::other("memory estimate overflow"));
    }
    let learned = if use_profile {
        profiles::load_peak(&root.join("memory-profiles"), key)?
    } else {
        None
    }
    .map(|peak| peak.saturating_add(peak / 4).saturating_add(64 * MIB));
    // A matched profile is this command's own measured peak over its last runs, so it
    // replaces the kind's guess: the 6 GiB lint floor held tonight's queue to four
    // concurrent pytest/ruff jobs whose real RSS was a few MiB (2026-12-08). Except cargo and
    // rustc: their compiler can run in an sccache server outside the sampled process tree,
    // so a measured peak may miss it and the floor stays a minimum. It did, at scale: each
    // canon-run is its own user namespace, a server in another one denies its environ, and
    // 714 of 736 cache-miss rust compiles in the kept log (2026-12-10/11) recorded the 5-7 MiB
    // client instead of rustc (cache_memory.rs now matches those workers by argv). Lower this
    // floor only from records whose cache_observation is "worker". Live MemAvailable is
    // still checked at admission (`fits`), which catches a profile that undershoots.
    Ok(match learned {
        Some(l) if !(rust || cargo) || kind == "edge" => l.max(MIN_PROFILED),
        Some(l) => floor.max(l),
        None => floor,
    })
}

/// The unprofiled reservation for a rust unit, by what it builds. Measured 2026-12-12 by
/// sampling VmHWM of every live rustc fleet-wide (unmediated /proc/<pid>/status, so it sees
/// compilers running inside an sccache server) plus the kept log's worker-attributed peaks
/// over 950 crates: the largest library compile was 1.41 GiB (mshtml_rust staticlib; next
/// 1.20 ntkrnl_sys, 1.12 d3dwine_rust). A cell's bin unit is a tiny main.rs, but its PE
/// link runs as rustc's child, outside rustc's own VmHWM: relinking mshtml (a 19 MB image)
/// under `/usr/bin/time -v`, wrapper off so the whole tree was measured, peaked at 1.49 GiB.
/// A build.rs compile stays small. The single 4 GiB floor
/// was ~20x the p99 (0.21 GiB), and since `fits` counts a reservation's unused part against
/// MemAvailable, 47 sub-second rustc tickets at 4 GiB closed admission to 0.2 GiB with 16
/// GiB reserved and unused, the host half idle. A measured profile still raises these, and
/// `fits` still checks live memory.
fn rust_floor(args: &[OsString]) -> usize {
    let after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(|v| v.to_string_lossy().into_owned())
    };
    let crate_name = after("--crate-name");
    let crate_type = after("--crate-type");
    match (crate_name.as_deref(), crate_type.as_deref()) {
        // `rustc - --print ...` / `-vV`: cargo's probes, no compile at all.
        (None, _)
            if args.iter().any(|a| {
                a == "-vV" || a == "--print" || a.to_string_lossy().starts_with("--print=")
            }) =>
        {
            512 * MIB
        }
        (Some("build_script_build"), _) => BUILD_SCRIPT_FLOOR,
        // A cell's main.rs: tiny to compile, but rustc drives the PE link over the
        // cell's whole staticlib.
        (Some(_), Some("bin")) => 2 * GIB,
        (Some(_), _) => 2 * GIB,
        // tools.artifact_executor and anything unrecognised keep the old conservative floor.
        (None, _) => 4 * GIB,
    }
}
/// An unwrapped cargo under a lint ticket: the largest single library compile measured was
/// 1.41 GiB (see `rust_floor`); a learned peak raises it (`cargo test` of vibeos-lint: 3.87).
const CARGO_LINT_FLOOR: usize = 2 * GIB;
/// A cargo cell edge, unprofiled: the largest step measured under one was the PE link
/// (1.49 GiB relinking mshtml, see `rust_floor`); a body build peaked at 1.02 GiB
/// (job-metrics, 98 executor tickets, 2026-12-13). Once profiled, the profile replaces it:
/// an edge's profile learns only from runs that measured a compiling sccache worker, so it
/// is a real compile peak, not a cache hit's cargo + client (telemetry::edge_records).
/// Measured 2026-12-18 over 637 such runs: p50 0.27, p99 1.36, max 2.24 GiB, while 2 GiB was
/// reserved for each of ~45,000 edges a day, mostly hits at 0.26 GiB.
pub(crate) const CELL_EDGE_FLOOR: usize = 2 * GIB;
/// A build.rs compile: rustc peaks at 0.08 GiB (sampled p50) linking a small host binary.
const BUILD_SCRIPT_FLOOR: usize = GIB;
/// The least a profiled command reserves: a peak of a few MiB still gets room to vary.
const MIN_PROFILED: usize = 256 * MIB;
pub fn requested(body: &str) -> usize {
    number(body, "memory_kib").unwrap_or(4 * GIB) // conservative old-broker ticket
}
pub fn live(root: &Path, path: &Path) -> (usize, usize) {
    let Ok(text) = fs::read_to_string(root.join("memory-live").join(path.file_name().unwrap()))
    else {
        return (0, 0);
    };
    let peak = number(&text, "peak_kib").unwrap_or(0);
    if super::now().saturating_sub(number(&text, "sample_ms").unwrap_or(0) as u64) > 2000 {
        return (0, peak);
    }
    (number(&text, "rss_kib").unwrap_or(0), peak)
}
pub fn fits(
    request: usize,
    reserved: usize,
    unconsumed: usize,
    policy: Policy,
    available: usize,
) -> bool {
    request <= policy.budget.saturating_sub(reserved)
        && request
            <= available
                .saturating_sub(policy.headroom)
                .saturating_sub(unconsumed)
}
/// A request no IDLE host could satisfy: over the budget, or over what would be available
/// with every broker job's consumed memory handed back (`available` plus reserved-but-used).
pub fn oversize(
    request: usize,
    reserved: usize,
    unconsumed: usize,
    policy: Policy,
    available: usize,
) -> bool {
    !fits(
        request,
        0,
        0,
        policy,
        available.saturating_add(reserved.saturating_sub(unconsumed)),
    )
}
/// `fits`, except that a request is always admitted when no broker job holds a reservation:
/// a job too big for the box runs ALONE rather than never. Without this, a request no idle
/// host could satisfy (a learned 39.7 GiB lint peak against 22.7 GiB of headroom-adjusted
/// MemAvailable, 2026-12-08) is refused forever, and once it ages past the backfill guard
/// the dispatcher stops at it: every queued job in the fleet waited behind it with 0 slots
/// running. The aged guard now drains the queue to it, and then it starts.
pub fn admits(
    request: usize,
    reserved: usize,
    unconsumed: usize,
    policy: Policy,
    available: usize,
) -> bool {
    reserved == 0 || fits(request, reserved, unconsumed, policy, available)
}
/// Backfill behind an AGED head that is blocked on memory but would fit an idle host
/// (`oversize` false). The head cannot start until running jobs hand back what they reserved
/// and do not use, so a later job may start now as long as the head, plus everything already
/// backfilled behind it, plus this job, still fits what the host will have then: `available`
/// with the running jobs' consumed memory returned, less headroom, and within the budget.
/// Backfill therefore never delays the head. Before this, an aged head stopped the
/// dispatcher outright: on 2026-12-09 a 17.4 GiB lint waiting on another lint's 17.4 GiB
/// reservation (3.6 GiB actually resident) held 60 jobs, 256 MiB compiles included, with 1
/// of 18 slots in use and ~31 GiB free.
pub fn backfills(
    request: usize,
    head: usize,
    behind_head: usize,
    reserved: usize,
    unconsumed: usize,
    policy: Policy,
    available: usize,
) -> bool {
    let need = request.saturating_add(head).saturating_add(behind_head);
    let idle = available
        .saturating_add(reserved.saturating_sub(unconsumed))
        .saturating_sub(policy.headroom);
    fits(request, reserved, unconsumed, policy, available)
        && need <= idle
        && need
            <= policy
                .budget
                .saturating_sub(reserved.saturating_sub(behind_head))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The 2026-12-09 stall, in GiB: budget 43, headroom 6, one lint reserving 17 with 3.5
    /// resident, 32 available, an aged 17 lint at the head.
    #[test]
    fn backfill_behind_a_memory_blocked_head_never_delays_it() {
        let p = Policy {
            budget: 43,
            headroom: 6,
        };
        let (reserved, unconsumed, available, head) = (17, 13, 32, 17);
        assert!(
            !admits(head, reserved, unconsumed, p, available),
            "the head is blocked"
        );
        assert!(
            !oversize(head, reserved, unconsumed, p, available),
            "but fits an idle host"
        );
        // idle = 32 + (17 - 13) - 6 = 30, so 13 may go in front of the head.
        assert!(backfills(1, head, 0, reserved, unconsumed, p, available));
        assert!(backfills(4, head, 8, reserved, unconsumed, p, available));
        assert!(
            !backfills(4, head, 10, reserved, unconsumed, p, available),
            "head would no longer fit"
        );
        // It must also fit NOW.
        assert!(!backfills(14, 1, 0, reserved, unconsumed, p, available));
        // And the budget counts the head's claim too.
        let tight = Policy {
            budget: 30,
            headroom: 6,
        };
        assert!(!backfills(
            4, head, 0, reserved, unconsumed, tight, available
        ));
    }

    /// Across dispatches: each earlier backfill is now a RUNNING job, and the dispatcher
    /// seeds `behind_head` with every reservation admitted since the head arrived. A stream
    /// of 1 GiB jobs, each harmless alone, stops once the total would delay the head.
    #[test]
    fn a_stream_of_small_backfills_cannot_starve_the_head() {
        let p = Policy {
            budget: 43,
            headroom: 6,
        };
        let (mut reserved, unconsumed, mut available, head) = (17, 13, 32, 17);
        let mut since_head = 0;
        let mut admitted = 0;
        for _dispatch in 0..100 {
            if !backfills(1, head, since_head, reserved, unconsumed, p, available) {
                break;
            }
            // The backfill starts and becomes resident: 1 reserved, all of it consumed.
            reserved += 1;
            available -= 1;
            since_head += 1;
            admitted += 1;
        }
        // Memory would allow 13 (idle = 32 + (17 - 13) - 6 = 30, less the 17 head), but the
        // budget binds first: 43 - 17 (the running lint) = 26 for the head and its backfills.
        assert_eq!(admitted, 9);
        // When the blocking lint ends (17 reserved, 4 resident), the head fits at once.
        let (reserved, unconsumed, available) = (reserved - 17, unconsumed - 13, available + 4);
        assert!(fits(head, reserved, unconsumed, p, available));
    }

    #[test]
    fn a_request_too_big_for_the_box_runs_alone_rather_than_never() {
        let p = Policy {
            budget: 100,
            headroom: 10,
        };
        // 80 can never fit 50 available - 10 headroom; with nothing reserved it runs.
        assert!(!fits(80, 0, 0, p, 50));
        assert!(admits(80, 0, 0, p, 50));
        // With anything else holding a reservation it still waits its turn.
        assert!(!admits(80, 1, 0, p, 50));
        assert!(admits(30, 10, 5, p, 50));
        // Oversize is judged against an idle host: 30 consumed by running jobs comes back.
        assert!(oversize(80, 40, 10, p, 50));
        assert!(!oversize(60, 40, 10, p, 50));
        assert!(oversize(101, 0, 0, p, 1000), "over the budget");
    }
    #[test]
    fn charges_unconsumed_reservations_and_preserves_headroom() {
        let p = Policy {
            budget: 100,
            headroom: 10,
        };
        assert!(fits(30, 70, 20, p, 60));
        assert!(!fits(31, 70, 20, p, 100));
        assert!(!fits(30, 70, 21, p, 60));
        assert!(!fits(1, 0, 0, p, 9));
    }
    #[test]
    fn an_unprofiled_rust_unit_reserves_by_what_it_builds() {
        let root = std::env::temp_dir().join(format!("admission-rustfloor-{}", std::process::id()));
        let args = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        let est = |v: &[&str]| {
            let a = args(v);
            estimate_from(
                "compile",
                &a,
                &root,
                &profiles::identity("compile", &a),
                true,
                None,
                false,
            )
            .unwrap()
        };
        let rustc = "/usr/local/bin/sccache";
        assert_eq!(
            est(&[
                rustc,
                "rustc",
                "--crate-name",
                "msi_rust",
                "--crate-type",
                "staticlib"
            ]),
            2 * GIB
        );
        assert_eq!(
            est(&[
                rustc,
                "rustc",
                "--crate-name",
                "ntkrnl_sys",
                "--crate-type",
                "rlib"
            ]),
            2 * GIB
        );
        assert_eq!(
            est(&[
                rustc,
                "rustc",
                "--crate-name",
                "oleacc",
                "--crate-type",
                "bin"
            ]),
            2 * GIB
        );
        assert_eq!(
            est(&[
                rustc,
                "rustc",
                "--crate-name",
                "build_script_build",
                "build.rs"
            ]),
            GIB
        );
        assert_eq!(
            est(&[
                "/x/bin/rustc",
                "-",
                "--crate-type",
                "lib",
                "--print=file-names"
            ]),
            512 * MIB
        );
        assert_eq!(est(&["/x/bin/rustc", "-vV"]), 512 * MIB);
        // Not a recognisable unit: the old conservative floor.
        assert_eq!(est(&["python", "-m", "tools.artifact_executor"]), 4 * GIB);
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn a_matched_profile_replaces_the_floor_except_for_cargo_and_rustc() {
        let root = std::env::temp_dir().join(format!("admission-estimate-{}", std::process::id()));
        let profiles_dir = root.join("memory-profiles");
        let args = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        let pytest = args(&["python", "-m", "pytest", "tools/test_x.py"]);
        let cargo = args(&["/usr/bin/cargo", "build"]);
        let (kp, kc) = (
            profiles::identity("lint", &pytest),
            profiles::identity("lint", &cargo),
        );
        // Unprofiled: the kind's conservative floor.
        assert_eq!(
            estimate_from("lint", &pytest, &root, &kp, true, None, false).unwrap(),
            6 * GIB
        );
        profiles::record_peak(&profiles_dir, &kp, 8 * MIB, 0).unwrap();
        profiles::record_peak(&profiles_dir, &kc, 8 * MIB, 0).unwrap();
        // A few MiB measured: the minimum, not 6 GiB.
        assert_eq!(
            estimate_from("lint", &pytest, &root, &kp, true, None, false).unwrap(),
            MIN_PROFILED
        );
        // cargo keeps a floor; through a compiler wrapper the compiler may run outside
        // the sampled tree, so there it is the lint floor.
        assert_eq!(
            estimate_from("lint", &cargo, &root, &kc, true, None, false).unwrap(),
            CARGO_LINT_FLOOR
        );
        assert_eq!(
            estimate_from("lint", &cargo, &root, &kc, true, None, true).unwrap(),
            6 * GIB
        );
        // A cargo cell edge reserves its largest step until a larger peak is learned.
        let edge = args(&["cargo", "build", "--release", "-p", "x-cargo"]);
        let ke = profiles::identity("edge", &edge);
        assert_eq!(
            estimate_from("edge", &edge, &root, &ke, true, None, false).unwrap(),
            CELL_EDGE_FLOOR
        );
        // Its profile holds compile peaks only (telemetry::edge_records), so it replaces the
        // floor, both ways.
        profiles::record_peak(&profiles_dir, &ke, 400 * MIB, 0).unwrap();
        assert_eq!(
            estimate_from("edge", &edge, &root, &ke, true, None, false).unwrap(),
            400 * MIB + 400 * MIB / 4 + 64 * MIB
        );
        profiles::record_peak(&profiles_dir, &ke, 2240 * MIB, 0).unwrap();
        assert_eq!(
            estimate_from("edge", &edge, &root, &ke, true, None, false).unwrap(),
            2240 * MIB + 2240 * MIB / 4 + 64 * MIB
        );
        assert_ne!(ke, profiles::identity("compile", &edge), "edges keep a namespace of their own");
        // A cargo test whose measured peak exceeds the floor reserves its peak.
        profiles::record_peak(&profiles_dir, &kc, 3870 * MIB, 0).unwrap();
        assert_eq!(
            estimate_from("lint", &cargo, &root, &kc, true, None, false).unwrap(),
            3870 * MIB + 3870 * MIB / 4 + 64 * MIB
        );
        // A large measured peak still raises it, for both.
        profiles::record_peak(&profiles_dir, &kp, 10 * GIB, 0).unwrap();
        assert_eq!(
            estimate_from("lint", &pytest, &root, &kp, true, None, false).unwrap(),
            10 * GIB + 10 * GIB / 4 + 64 * MIB
        );
        let _ = fs::remove_dir_all(&root);
    }
}
