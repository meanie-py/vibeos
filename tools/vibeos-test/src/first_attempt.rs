//! What a retried gate lane's FIRST attempt was, kept after the retry replaces it.
//!
//! The gate retries a retryable red lane and, when the retry passes, keeps the passing
//! result. It used to keep only the first classification, and the report said "first pass
//! was CONFORMANCE_RED". That hid two OS bugs and two host-harness failures for days
//! (analyst audit, 2026-12-21: an MmMdl kmtest wedge read exactly like the known tebswitch32
//! probe hang, since both are CONFORMANCE_RED). So `record` keeps the classification, the
//! run dir, a signature from the same functions flake-report clusters by, and whether the
//! failure was the guest's or the host's. `known` says whether anyone has seen that signature
//! before, so a lane hears about a new one on its first sighting.

use regex::Regex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Classifications that are the host's by definition: nothing about the guest is graded.
const HOST_CLASSES: &[&str] = &[
    "HOST_STARVED",
    "SERIAL_LOST",
    "LAUNCH_FAIL",
    "VM_CLEANUP_FAIL",
    "DISK_ADMISSION_FAIL",
    "NET_UNAVAILABLE",
];

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

fn first_line(s: &str, max: usize) -> String {
    let s = s.split("; ").next().unwrap_or("").trim();
    let s = s.split("  repro:").next().unwrap_or("").trim();
    s.chars().take(max).collect()
}

/// The directory that holds the attempt's evidence: a lane that ran a sub-command whose
/// own run dir has the serial and summary (conformance) names it as `detail_dir`.
pub fn evidence_dir(r: &Value) -> PathBuf {
    PathBuf::from(
        r["detail_dir"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or(text(r, "run_dir")),
    )
}

fn has_serial(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            e.file_name().to_string_lossy().ends_with("_serial.log")
                && e.metadata().is_ok_and(|m| m.len() > 0)
        })
}

/// `guest` or `host`. A failure with no guest serial (QEMU never launched, a fixture timed
/// out before boot) or in a host step after the boot (stortest's `qemu-img convert` of the
/// guest disk) is the host's; the OS is not implicated.
pub fn origin(r: &Value) -> &'static str {
    match text(r, "origin") {
        "host" => return "host",
        "guest" => return "guest",
        _ => {}
    }
    if HOST_CLASSES.contains(&text(r, "classification")) || text(r, "salient").contains("qemu-img")
    {
        return "host";
    }
    let dirs = [evidence_dir(r), PathBuf::from(text(r, "run_dir"))];
    if dirs.iter().any(|d| has_serial(d)) {
        "guest"
    } else {
        "host"
    }
}

/// The attempt's failure signature: the lane's own when it computed one (conformance's
/// ratchet signatures, net's failing tests), else `cli_report::run_signature` of the run's
/// summary.json (a smoke lane), else the classification and the first salient line.
pub fn signature(r: &Value) -> String {
    if let Some(s) = r["signature"].as_str().filter(|s| !s.is_empty()) {
        return s.to_owned();
    }
    if let Some(why) = std::fs::read_to_string(evidence_dir(r).join("payload/pytest.log"))
        .ok()
        .and_then(|log| payload_reason(&log))
    {
        return why;
    }
    let summary = std::fs::read(evidence_dir(r).join("summary.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    if let Some(sig) = summary.as_ref().and_then(crate::cli_report::run_signature) {
        return sig;
    }
    let cls = Some(text(r, "classification"))
        .filter(|c| !c.is_empty())
        .unwrap_or("FAIL");
    let sal = first_line(text(r, "salient"), 100);
    if sal.is_empty() {
        cls.to_owned()
    } else {
        format!("{cls} | {sal}")
    }
}

/// Why payloads' tests failed, from pytest's `E   AssertionError: --payload <name>: ...` and the
/// lines under each: one list of lines per failure.
pub fn payload_reasons(log: &str) -> Vec<Vec<&str>> {
    log.split("AssertionError: --payload ")
        .skip(1)
        .map(|rest| {
            let mut lines = rest.lines();
            let first = lines.next().into_iter();
            let more = lines.map_while(|l| l.strip_prefix("E  "));
            first.chain(more).map(str::trim).collect()
        })
        .collect()
}

/// The signature of a payload lane. The stage says only "payload suite (x) FAILED", which is the
/// same text for every failure x can have. Paths are left out: another tree has others.
fn payload_reason(log: &str) -> Option<String> {
    let all = payload_reasons(log).concat().join(" ");
    let words = all.split(' ').filter(|w| !w.starts_with('/'));
    let why = words.collect::<Vec<_>>().join(" ");
    (!why.is_empty()).then(|| format!("payload {why}").chars().take(600).collect())
}

/// `r["first_attempt"]` for a lane whose result `r` is about to be replaced by a retry's.
pub fn record(r: &Value) -> Value {
    json!({
        "classification": r["classification"],
        "run_dir": evidence_dir(r),
        "signature": signature(r),
        "origin": origin(r),
    })
}

static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"0x[0-9A-Fa-f]+|[A-Za-z_][A-Za-z0-9_]{3,}").unwrap());

/// The identifiers in a signature specific enough to name a registry entry: test, probe
/// and module names (`test_outbound_tcp_client`, `tebswitch32`, `MmMdl`) and bugcheck
/// codes. Plain words and ALL-CAPS classifications (`PROBE_HUNG`, `TIMEOUT`) are skipped:
/// every registry entry mentions those.
pub fn tokens(sig: &str) -> Vec<String> {
    TOKEN
        .find_iter(sig)
        .map(|m| m.as_str())
        .filter(|t| {
            if t.starts_with("0x") {
                return t.len() > 3;
            }
            let upper_rest = t.chars().skip(1).any(|c| c.is_ascii_uppercase());
            let lower = t.chars().any(|c| c.is_ascii_lowercase());
            lower && (t.contains('_') || t.chars().any(|c| c.is_ascii_digit()) || upper_rest)
        })
        .map(str::to_owned)
        .collect()
}

/// The open-bug registry: the roadmap's "Known bugs & flakes" section.
pub fn registry(repo: &Path) -> String {
    let road =
        std::fs::read_to_string(repo.join("docs/product/vibeos-roadmap.md")).unwrap_or_default();
    let Some(start) = road.find("## Known bugs & flakes") else {
        return String::new();
    };
    let rest = &road[start..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3);
    rest[..end].to_owned()
}

static ORIGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"first exception (0x[0-9A-F]{8}) at ([A-Za-z0-9_]+)!([A-Za-z0-9_]+)").unwrap()
});

/// The entries of the registry: each begins with `- **` at the start of a line.
fn entries(registry: &str) -> impl Iterator<Item = &str> {
    registry.split("\n- **")
}

fn names(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|w| w.eq_ignore_ascii_case(word))
}

/// Where a signature was seen before, or None when it is NEW. `seen` is the flake ledger's
/// earlier signatures (flake-report's samples from before this gate began); `registry` is
/// the roadmap's open-bug section.
///
/// A program that ended with an exception is known only by where its trouble began: one entry
/// has to name the code, the module and the function. The exit code can be a follow-up's, and a
/// code alone names no bug at all. Nor does a count of failed checks, or a payload's failure
/// without its reason: each can be another failure every time. Known are the checks that have a
/// `repeat` row in their suite's list, as long as the roadmap has the entry the row names.
pub fn known(sig: &str, seen: &[String], registry: &str) -> Option<String> {
    if let Some((count, named)) = sig.split_once(crate::payload::ONLY_KNOWN) {
        // Every count in it, not just one.
        let counts = sig.matches(" failed lines, ").count();
        let title = named.split_once(" (")?.1;
        let entry = entries(registry).skip(1).find_map(|e| {
            let name = e
                .split("**")
                .next()?
                .split(" (")
                .next()?
                .trim_end_matches('.');
            (!name.is_empty() && title.starts_with(name)).then_some(name)
        });
        return (counts == 1 && count.contains(" failed lines, "))
            .then(|| entry.map(|e| format!("roadmap has {e:?}")))?;
    }
    let ended = sig.contains(" ended with 0x");
    let origin = ORIGIN.captures(sig);
    let vague = sig.contains(" failed lines, ") || sig.contains("payload suite (");
    if vague || ended && origin.is_none() {
        return None;
    }
    let n = seen.iter().filter(|s| s.as_str() == sig).count();
    if n > 0 {
        return Some(format!("seen {n}x in the flake ledger"));
    }
    if let Some(c) = origin.filter(|_| ended) {
        return entries(registry)
            .any(|e| (1..=3).all(|i| names(e, &c[i])))
            .then(|| format!("roadmap names {} at {}!{}", &c[1], &c[2], &c[3]));
    }
    tokens(sig)
        .into_iter()
        .filter(|t| !t.starts_with("0x"))
        .find(|t| registry.contains(t.as_str()))
        .map(|t| format!("roadmap names {t}"))
}

/// `<suite> <subtest> <file>:<line>` in the signature of a run that only a known fault made red.
pub fn named_check(sig: &str) -> Option<String> {
    let (count, named) = sig.split_once(crate::payload::ONLY_KNOWN)?;
    let (item, _) = count.rsplit_once(": ")?;
    let mut words = item.rsplit(' ');
    let (subtest, suite) = (words.next()?, words.next()?);
    Some(format!("{suite} {subtest} {}", named.split(' ').next()?))
}

/// The lanes the gates repeated for a known fault, from the gates' own ledger lines, oldest first:
/// `{check, lane, run_dir, then, then_run_dir, ts}`.
fn repeats(ledger: &Path, before: f64) -> Vec<Value> {
    let text = std::fs::read(ledger).unwrap_or_default();
    String::from_utf8_lossy(&text)
        .lines()
        .filter(|l| l.contains("\"known_faults\""))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| r["ts"].as_f64().is_some_and(|t| t < before))
        .flat_map(|r| {
            let list = r["known_faults"].as_array().cloned().unwrap_or_default();
            list.into_iter().map(move |mut f| {
                f["ts"] = r["ts"].clone();
                f
            })
        })
        .collect()
}

/// What `gate_run::recovered_stage` grades a first attempt against: the flake ledger's
/// signatures from before this gate began (flake-report's 30-day sample set; this gate's
/// own attempts are newer, so they never vouch for themselves) and the roadmap's open-bug
/// registry. `a.before` is the gate's start, in epoch seconds.
pub fn known_context(
    repo: &Path,
    env: &vibeos_build::build_policy::Environment,
    a: &Value,
) -> vibeos_build::Result<Value> {
    let before = a["before"].as_f64().unwrap_or(f64::MAX);
    let farm =
        PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm");
    let ledger = vibeos_build::build_policy::fleet_root(repo, env)?.join("vibeos-ledger.jsonl");
    let seen: Vec<Value> = crate::flake_report::collect(
        &ledger,
        &farm.join("fails/auto"),
        &farm.join("conformance.jsonl"),
        before - 30.0 * 86400.0,
    )
    .into_iter()
    .filter(|s| s["ts"].as_f64().is_some_and(|t| t < before))
    .flat_map(|s| s["sigs"].as_array().cloned().unwrap_or_default())
    .collect();
    Ok(json!({"seen": seen, "registry": registry(repo), "repeats": repeats(&ledger, before)}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_are_counted_from_the_gates_ledger_lines() {
        let d = tempfile::tempdir().unwrap();
        let ledger = d.path().join("l.jsonl");
        let line = |ts: u32, faults: Value| {
            json!({"cmd": "gate", "ts": ts, "known_faults": faults}).to_string()
        };
        let fault = |lane: &str| json!({"check": "o.exe main main.c:1", "lane": lane});
        let text = [
            line(10, json!([fault("a"), fault("b")])),
            json!({"cmd": "gate", "ts": 11}).to_string(),
            "{torn \"known_faults\"".into(),
            line(30, json!([fault("c")])),
        ];
        std::fs::write(&ledger, text.join("\n")).unwrap();
        let found = repeats(&ledger, 30.0);
        assert_eq!(
            found
                .iter()
                .map(|f| (f["lane"].as_str().unwrap(), f["ts"].as_u64().unwrap()))
                .collect::<Vec<_>>(),
            [("a", 10), ("b", 10)]
        );
        assert!(repeats(&d.path().join("none"), 30.0).is_empty());
        // What a gate's summary says gets into its ledger line, and a gate without one adds nothing.
        let row = |faults: Value| {
            let summary = json!({"command": "gate", "verdict": "OK", "known_faults": faults});
            crate::cli_report::ledger_context(Some(d.path()), &summary)
        };
        assert!(row(json!([])).get("known_faults").is_none());
        let mut written = row(json!([fault("d")]));
        written["ts"] = json!(20);
        std::fs::write(&ledger, written.to_string()).unwrap();
        assert_eq!(repeats(&ledger, 30.0)[0]["lane"], "d");
    }

    #[test]
    fn a_payloads_signature_is_its_reason() {
        // 20270101-161445-ifip3c.
        let log = ">               raise AssertionError(str(error)) from error\n\
                   E               AssertionError: --payload wow64winetest: 1 subtest(s) got worse than /w/tools/ratchet-amd64.txt:\n\
                   E                 oleacc_winetest.exe main: 20 failed lines, 19 allowed\n\
                   \ntests/qemu/test_payload.py:120: AssertionError\n";
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("payload")).unwrap();
        std::fs::write(d.path().join("payload/pytest.log"), log).unwrap();
        assert_eq!(
            signature(&json!({"run_dir": d.path(), "classification": "PAYLOAD_TEST_FAIL"})),
            "payload wow64winetest: 1 subtest(s) got worse than oleacc_winetest.exe main: 20 failed lines, 19 allowed"
        );
        // A test that failed in another way keeps the run's own signature.
        assert_eq!(payload_reason("E   TimeoutError: no answer\n"), None);
    }

    #[test]
    fn an_ended_program_is_known_by_where_its_trouble_began() {
        let registry =
            "## Known\n- **Out of pages** 0xC0000006, in ntdll's `RtlpCommit`, 0xC0000005\n\
                        - **Other** StartupHasBeenRun RtlpFree 0xC0000005 ntdll\n";
        let sig = |origin: &str| {
            format!("probe viewprot: PROBE_NEVER_RAN: {origin}, explorer ended with 0xC0000005, and the next one left the startup programs out (\"StartupHasBeenRun already set\")")
        };
        assert_eq!(
            known(
                &sig("first exception 0xC0000006 at ntdll!RtlpCommit"),
                &[],
                registry
            )
            .unwrap(),
            "roadmap names 0xC0000006 at ntdll!RtlpCommit"
        );
        for origin in [
            // The same exit code from somewhere else, and the code and place of two entries mixed.
            "first exception 0xC0000005 at ntdll!RtlpOther",
            "first exception 0xC0000006 at ntdll!RtlpFree",
            "first exception 0xC0000006 at kernel32!RtlpCommit",
            // No function: an offset moves with every build. And nothing known at all.
            "first exception 0xC0000006 at ntdll+0x303E4",
            "first exception not in the log",
        ] {
            assert_eq!(known(&sig(origin), &[], registry), None, "{origin}");
        }
        // A count doesn't say which check failed, nor the stage's text what did.
        for sig in [
            "payload wow64winetest: 1 subtest(s) got worse than oleacc_winetest.exe main: 20 failed lines, 19 allowed",
            "PAYLOAD_TEST_FAIL payload: payload suite (wow64winetest) FAILED",
        ] {
            assert_eq!(known(sig, &[sig.to_owned()], "- **oleacc_winetest** wow64winetest"), None);
        }
        // Two failures of the same payload, of which the list and the roadmap name the first.
        let of = |what: &str| {
            format!("payload w: 1 subtest(s) got worse than o.exe main: 20 failed lines, 19 allowed{what}")
        };
        let registry =
            "## Known\n- **The focus comes later (OPEN, 2026-12-27).** o.exe main.c:1074\n";
        let first = of("; only known: main.c:1074 (The focus comes later)");
        assert!(known(&first, &[], registry).is_some());
        assert_eq!(known(&of(""), &[first.clone(), of("")], registry), None);
        assert_eq!(known(&first, &[], "## Known\n- **Another**\n"), None);
        assert_eq!(named_check(&first).unwrap(), "o.exe main main.c:1074");
        // Having been seen vouches only for a place.
        let place = sig("first exception 0xC0000005 at ntdll!RtlpOther");
        assert!(known(&place, &[place.clone()], registry).is_some());
        let none = sig("first exception not in the log");
        assert_eq!(known(&none, &[none.clone()], registry), None);
    }

    #[test]
    fn a_lane_signature_wins_and_origin_follows_the_serial() {
        let dir = tempfile::tempdir().unwrap();
        let r = json!({"classification":"CONFORMANCE_RED","run_dir":dir.path(),
                       "signature":"MmMdl: OK -> TIMEOUT","salient":"x"});
        // No serial anywhere: QEMU never ran, so it is the host's.
        assert_eq!(record(&r)["origin"], "host");
        std::fs::write(dir.path().join("amd64-uefi_serial.log"), "boot\n").unwrap();
        let fa = record(&r);
        assert_eq!(fa["signature"], "MmMdl: OK -> TIMEOUT");
        assert_eq!(fa["origin"], "guest");
        assert_eq!(fa["classification"], "CONFORMANCE_RED");
    }

    #[test]
    fn a_host_step_after_the_boot_is_the_hosts() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("i386-uefi_serial.log"), "boot\n").unwrap();
        let r = json!({"classification":"STORTEST_ERROR","run_dir":dir.path(),
                       "salient":"qemu-img convert -U exited 1  (log: x)"});
        assert_eq!(origin(&r), "host");
        assert_eq!(
            signature(&r),
            "STORTEST_ERROR | qemu-img convert -U exited 1  (log: x)"
        );
    }

    #[test]
    fn a_smoke_lane_signs_from_its_summary() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("summary.json"),
            json!({"verdict":"FAIL","classification":"BUGCHECK",
                   "stages":[{"name":"boot","status":"fail","detail":"0x1E win32k"}]})
            .to_string(),
        )
        .unwrap();
        let r = json!({"classification":"BUGCHECK","run_dir":dir.path()});
        // run_signature normalizes numbers, so recurrences of one fault cluster together.
        assert_eq!(signature(&r), "BUGCHECK boot: # win32k");
    }

    #[test]
    fn known_is_the_ledger_or_a_registry_name_and_otherwise_new() {
        let reg = "- **tebswitch32 probe hangs** ... test_outbound_tcp_client ...";
        let seen = vec!["BUGCHECK 0x50".to_owned(), "BUGCHECK 0x50".to_owned()];
        assert_eq!(
            known("BUGCHECK 0x50", &seen, reg).unwrap(),
            "seen 2x in the flake ledger"
        );
        assert_eq!(
            known("PROBE tebswitch32: PROBE_HUNG", &[], reg).unwrap(),
            "roadmap names tebswitch32"
        );
        // Classification words alone never make a signature known.
        assert!(known("MmMdl: OK -> TIMEOUT", &[], "PROBE_HUNG TIMEOUT OK").is_none());
        // Nor does a code, whatever it is the code of.
        assert!(known("BUGCHECK 0x50", &[], "- **stop 0x50 in rare cases** 0x50").is_none());
        assert_eq!(
            tokens("NET_FLAKE test_tdi_selftest_roundtrip"),
            ["test_tdi_selftest_roundtrip"]
        );
    }
}
