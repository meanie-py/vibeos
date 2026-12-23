//! The one boot of `smoke --payload-only`, graded as the smoke's own boot is.
//!
//! A payload smoke boots twice: once to the desktop, with every check smoke makes of a boot,
//! and once more to run the payload, where only the payload was graded. The gate's payload
//! lanes paid 45 to 126 s for the first boot, which proved only what the second had to repeat.
//! `--payload-only` keeps the second and makes the first one's checks on it: the desktop marker
//! and `shell ready`, the bugcheck, panic, assertion and device checks (over the whole run, not
//! just the boot), the stuck-thread counts, and the launch and hang classes a retry depends on.
//! `VmSession::wait_for_boot` leaves what they need beside the payload's serial log.
use crate::{callback::Host, verdict::re, Result};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Smoke options that act on the boot this mode leaves out.
pub const EXCLUDED: &[&str] = &["ladder", "until", "fail_on", "attach_on_fail"];

fn beside(dir: &Path, suffix: &str) -> Vec<u8> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(suffix)))
        .collect();
    found.sort();
    found.pop().and_then(|p| fs::read(p).ok()).unwrap_or_default()
}
fn red(outcome: &str, class: &str, salient: String) -> Value {
    json!({"ok":false,"outcome":outcome,"classification":class,"salient":[salient]})
}
fn failed(outcome: &str, triage: Value) -> Value {
    let mut out = json!({"ok":false,"outcome":outcome});
    if let (Some(out), Some(t)) = (out.as_object_mut(), triage.as_object()) {
        out.extend(t.clone());
    }
    out
}
/// Grade the boot whose evidence is in `dir`, in `smoke_one_boot`'s result shape.
pub fn grade(host: &mut dyn Host, arch: &str, env: &Value, dir: &Path) -> Result<Value> {
    let serial = String::from_utf8_lossy(&beside(dir, "_serial.log")).into_owned();
    let boot: Value = serde_json::from_slice(&beside(dir, "_boot.json")).unwrap_or(Value::Null);
    let mut out = judge(host, arch, env, dir, &serial, &boot)?;
    if let Some(log) = crate::smoke_run::logfiles(dir).ok().and_then(|mut l| l.pop()) {
        out["serial_log"] = json!(log);
    }
    out["timings"] = json!({"total_seconds":boot["seconds"].as_f64().unwrap_or(0.)});
    Ok(out)
}
fn judge(
    host: &mut dyn Host,
    arch: &str,
    env: &Value,
    dir: &Path,
    serial: &str,
    boot: &Value,
) -> Result<Value> {
    if !boot.is_object() {
        let log = fs::read_to_string(dir.join("pytest.log")).unwrap_or_default();
        let gave_up = re(r"start failed \(attempt (\d+)/(\d+)\): ([^\r\n]*)")
            .captures_iter(&log)
            .find(|c| c[1] == c[2])
            .map(|c| format!("{} launch attempts, all failed: {}", &c[2], &c[3]));
        return Ok(match gave_up {
            Some(why) => red("launch_fail", "LAUNCH_FAIL", why),
            None => red(
                "no_evidence",
                "BOOT_NOT_RECORDED",
                "the payload suite left no record of its boot, so nothing shows it reached the desktop".into(),
            ),
        });
    }
    let raw = beside(dir, "_debugcon.bin");
    let debugcon = crate::smoke::debug_text(&json!(raw));
    if boot["reached"] != true {
        let report = host
            .call("verdict_debugcon_report", json!({"raw":raw,"arch":arch}))
            .unwrap_or(Value::Null);
        let mut tri = host.call(
            "verdict_classify",
            json!({"serial":serial,"reached":false,"fail_marker":null,"debugcon":report,"debugcon_raw":debugcon}),
        )?;
        let error = boot["error"].as_str().unwrap_or("");
        let timeout = error.to_ascii_lowercase().contains("timed out");
        if timeout {
            // As smoke::one_boot: only a guest still printing may be retried as a slow host.
            let silent = boot["silent_seconds"].as_f64().unwrap_or(f64::MAX);
            tri["hang_kind"] = json!(if silent < 5. { "slow" } else { "wedged" });
        }
        if let Some(lines) = tri["salient"].as_array_mut() {
            lines.insert(0, json!(format!("desktop never reached: {error}")));
        }
        return Ok(failed(if timeout { "timeout" } else { "closed" }, tri));
    }
    let stderr = String::from_utf8_lossy(&beside(dir, "_qemu.stderr.log")).into_owned();
    let bad = crate::smoke::checks(host, serial, arch, env, &stderr)?;
    if !bad.is_null() {
        return Ok(failed("smp-check", bad));
    }
    let bad = host.call(
        "verdict_post_boot_check",
        json!({"serial":serial,"debugcon_raw":debugcon}),
    )?;
    if !bad.is_null() {
        return Ok(failed("post-boot", bad));
    }
    // Judged on what the guest had printed when the boot ended: a shell that only comes up
    // while the payload runs is late, not ready.
    let missing: Vec<&str> = boot["missing_milestones"]
        .as_array()
        .map(|m| m.iter().filter_map(Value::as_str).collect())
        .unwrap_or_else(|| vec!["(milestones not recorded)"]);
    if !missing.is_empty() {
        return Ok(red(
            "post-boot",
            if missing.contains(&"shell ready") { "SHELL_NOT_READY" } else { "MILESTONE_MISSING" },
            format!("boot marker reached without {}", missing.join(", ")),
        ));
    }
    let seen = host.call("verdict_wedge_evidence", json!({"serial":serial}))?;
    let mut out = json!({"ok":true,"outcome":"reached","classification":""});
    if ["census_stuck", "lockdep", "cswitch"].iter().any(|k| seen[k].as_u64().unwrap_or(0) > 0) {
        out["census_stuck"] = seen["census_stuck"].clone();
        out["lockdep_hits"] = seen["lockdep"].clone();
        out["cswitch_hits"] = seen["cswitch"].clone();
        out["census_lines"] = seen["lines"].clone();
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const GOOD: &str = "[FLDR] load multi(0)disk(0)cdrom(0)\\reactos\\system32\\ntkrnlmp.exe\n\
        [FLDR] load multi(0)disk(0)cdrom(0)\\reactos\\system32\\halmp.dll\n\
        [SMP] CPU1 scheduling live\n[SMSS] _main entered\n[CSRSS] _main entered\n\
        [WINLOGON] WinMain entered\n[WIN32K] shell ready\n[EXPLORER] _tWinMain entered\n\
        [APITEST-SWEEP] done\n";

    /// `smoke --payload-only` over a payload suite whose VM left `serial`, `boot` and `debugcon`:
    /// everything that grades is the real thing, only the suite and the run's record are played.
    struct Lane {
        dir: PathBuf,
        state: Value,
        exit: i64,
        console: &'static str,
        serial: String,
        boot: Value,
        debugcon: &'static str,
    }
    impl Host for Lane {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            Ok(match op {
                "get_run" => self.state.clone(),
                "set_run" => {
                    for (k, v) in a.as_object().unwrap() {
                        match (k.as_str(), v.as_object()) {
                            ("extra", Some(new)) => {
                                self.state["extra"].as_object_mut().unwrap().extend(new.clone())
                            }
                            _ => self.state[k] = v.clone(),
                        }
                    }
                    self.state.clone()
                }
                "stage" => {
                    self.state["stages"].as_array_mut().unwrap().push(a);
                    Value::Null
                }
                "provenance_check_staleness" => json!({"fresh":true,"warm":false}),
                "payload_stamp" => json!(["sweep"]),
                "env" | "log" => Value::Null,
                "finalize" => self.state.clone(),
                "command" => {
                    let dir = self.dir.join("payload");
                    fs::write(dir.join("amd64-uefi_serial.log"), &self.serial)?;
                    fs::write(dir.join("amd64-uefi_debugcon.bin"), self.debugcon)?;
                    if !self.boot.is_null() {
                        fs::write(dir.join("amd64-uefi_boot.json"), self.boot.to_string())?;
                    }
                    json!({"returncode":self.exit,"stdout":self.console,"stderr":""})
                }
                op if op.starts_with("smoke_check_") => {
                    crate::smoke_checks::dispatch(&self.dir, &json!({"op":op,"kwargs":a}))?
                }
                op if op.starts_with("verdict_debugcon_") => {
                    crate::debugcon::dispatch(&self.dir, &json!({"op":op,"kwargs":a}))?
                }
                op if op.starts_with("verdict_") => {
                    crate::verdict::dispatch(&self.dir, &json!({"op":op,"kwargs":a}))?
                }
                _ => return Err(crate::Error::new(format!("unexpected callback {op}"))),
            })
        }
    }
    fn reached() -> Value {
        json!({"reached":true,"seconds":61.5,"silent_seconds":null,"missing_milestones":[],"error":null})
    }
    fn stopped(error: &str, silent: f64) -> Value {
        json!({"reached":false,"seconds":720.,"silent_seconds":silent,"missing_milestones":["shell ready"],"error":error})
    }
    fn lane(extra: Value, set: impl FnOnce(&mut Lane)) -> Value {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();
        fs::create_dir_all(dir.join("tools/payloads/sweep")).unwrap();
        fs::write(dir.join("tools/payloads/sweep/payload.yaml"), "test:\n  launch_drain_secs: 60\n").unwrap();
        let mut host = Lane {
            dir: dir.clone(),
            state: json!({"classification":"","stages":[],"extra":{}}),
            exit: 0,
            console: "1 passed, 3 skipped in 417.07s\n",
            serial: GOOD.into(),
            boot: reached(),
            debugcon: "",
        };
        set(&mut host);
        let mut args = json!({"arch":"amd64","payload":"sweep","payload_only":true,"smp":2,"no_net":true});
        args.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        crate::smoke_run::dispatch(
            &dir,
            &json!({"op":"smoke_run","kwargs":{"run_dir":dir,"args":args,"env":{}}}),
            &mut host,
        )
        .unwrap()
    }
    fn stage<'a>(state: &'a Value, name: &str) -> &'a Value {
        state["stages"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap_or(&Value::Null)
    }

    #[test]
    fn a_good_lane_is_green_from_its_one_boot() {
        // `smoke_one_boot` is not a call the lane answers, so a second boot would fail this.
        let s = lane(json!({}), |_| {});
        assert_eq!(s["classification"], "", "{s}");
        assert_eq!((&stage(&s, "boot")["status"], &stage(&s, "payload")["status"]), (&json!("ok"), &json!("ok")));
        assert_eq!(stage(&s, "boot")["seconds"], 61.5);
        assert_eq!(s["extra"]["passes"], 1);
        assert!(s["extra"]["live_log"].as_str().unwrap().ends_with("payload/amd64-uefi_serial.log"));
    }
    #[test]
    fn whatever_the_smoke_boot_caught_reddens_a_lane_whose_tests_passed() {
        type Set = fn(&mut Lane);
        let cases: &[(&str, Set)] = &[
            // The integrator's case: every test passes and the shell never came up.
            ("SHELL_NOT_READY", |l| {
                l.serial = GOOD.replace("[WIN32K] shell ready\n", "");
                l.boot["missing_milestones"] = json!(["shell ready"]);
            }),
            // Up only once the payload ran: late, not ready.
            ("SHELL_NOT_READY", |l| {
                l.serial = format!("{}[WIN32K] shell ready\n", GOOD.replace("[WIN32K] shell ready\n", ""));
                l.boot["missing_milestones"] = json!(["shell ready"]);
            }),
            ("MILESTONE_MISSING", |l| l.boot["missing_milestones"] = json!(["[CSRSS] _main entered"])),
            ("BUGCHECK", |l| l.serial += "*** STOP: 0x0000001E (0x1,0x2,0x3,0x4)\nBugCheck 0x1E\n"),
            ("RUST_PANIC", |l| l.serial += "RUST PANIC HIT\nPANIC LOC: src/mm.rs:12\n"),
            ("RUST_PANIC", |l| l.debugcon = "PANIC:src/ke.rs:44"),
            ("KERNEL_ASSERT", |l| l.serial += "*** ASSERT FAILED: x == 1 at ntoskrnl-rust/src/ex.rs:9\n"),
            ("ATA_TIMEOUT", |l| l.serial += "(atapi-rust/src/io.rs:3) CH 0: Internal request timed out\n"),
            ("SMP_AP_NOT_SCHEDULING", |l| l.serial = GOOD.replace("CPU1 scheduling live", "")),
            ("UP_KERNEL_ON_SMP_RUN", |l| l.serial = GOOD.replace("ntkrnlmp.exe", "ntoskrnl.exe")),
            ("BOOT_NOT_RECORDED", |l| l.boot = Value::Null),
        ];
        for (class, set) in cases {
            let s = lane(json!({}), set);
            assert_eq!(s["classification"], *class, "{s}");
            assert!(s["stages"].as_array().unwrap().iter().any(|x| x["status"] == "fail"), "{class}: {s}");
        }
    }
    #[test]
    fn a_stuck_thread_is_counted_from_the_payload_boot() {
        // A warning with its counts, as on the smoke boot: neither fails a run.
        let s = lane(json!({}), |l| {
            l.serial += "[CENSUS] STUCK thr=fffffa8001493b40 60s\n[LOCKDEP] cpu0 ABBA a b\n"
        });
        let health = stage(&s, "health");
        assert_eq!(health["status"], "warn", "{s}");
        assert!(health["detail"].as_str().unwrap().starts_with("1 [CENSUS] STUCK, 1 [LOCKDEP]"));
        assert_eq!((&s["extra"]["census_stuck"], &s["extra"]["lockdep_hits"]), (&json!(1), &json!(1)));
    }
    #[test]
    fn a_boot_the_host_spoiled_keeps_the_class_a_retry_needs() {
        let retry = |s: &Value| {
            let class = s["classification"].as_str().unwrap();
            crate::gate_run::retryable(class, &s["extra"])
        };
        let fail = |l: &mut Lane, boot| {
            (l.exit, l.console, l.boot) = (1, "1 error in 9s\n", boot);
            l.serial = "[SMSS] _main entered\n".into();
        };
        let s = lane(json!({}), |l| {
            fail(l, Value::Null);
            l.console = "[pytest] launch: start failed (attempt 1/3): port taken\n[pytest] launch: start failed (attempt 3/3): port taken\n1 error in 9s\n";
        });
        assert_eq!((s["classification"].as_str(), retry(&s)), (Some("LAUNCH_FAIL"), true), "{s}");
        let late = "Timed out waiting for marker \"x\" after 720s (9 bytes captured)";
        let s = lane(json!({}), |l| fail(l, stopped(late, 1.)));
        assert_eq!((s["classification"].as_str(), retry(&s)), (Some("HANG_TIMEOUT"), true), "{s}");
        let s = lane(json!({}), |l| fail(l, stopped(late, 300.)));
        assert_eq!((s["classification"].as_str(), retry(&s)), (Some("HANG_TIMEOUT"), false), "{s}");
        // A payload that fails on a good boot is its own failure, never a retry.
        let s = lane(json!({}), |l| (l.exit, l.console) = (1, "1 failed in 9s\n"));
        assert_eq!((&stage(&s, "payload")["status"], &stage(&s, "boot")["status"]), (&json!("fail"), &json!("ok")));
        assert!(!retry(&s), "{s}");
    }
    #[test]
    fn options_that_need_the_left_out_boot_are_refused() {
        for extra in [
            json!({"payload":""}),
            json!({"ladder":true}),
            json!({"until":"x"}),
            json!({"attach_on_fail":true}),
            json!({"repeat":3}),
        ] {
            let s = lane(extra.clone(), |_| {});
            assert_eq!(s["classification"], "BAD_ARGS", "{extra}: {s}");
        }
    }
}
