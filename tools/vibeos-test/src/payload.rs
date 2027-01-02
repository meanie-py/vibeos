//! Declarative payload test execution. Python only supplies VM handles and pytest presentation.
use crate::{callback::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    path::Path,
    time::{Duration, Instant},
};

fn s<'a>(a: &'a Value, key: &str) -> &'a str {
    a[key].as_str().unwrap_or("")
}
fn number(a: &Value, key: &str, default: f64) -> Result<f64> {
    let n = match a.get(key) {
        Some(v) if !v.is_null() => v
            .as_f64()
            .ok_or_else(|| Error::new(format!("payload {key} must be numeric")))?,
        _ => default,
    };
    if !n.is_finite() || n < 0. {
        return Err(format!("payload {key} must be finite and nonnegative").into());
    }
    Ok(n)
}
fn assertion(message: impl Into<String>) -> Error {
    Error::classified("AssertionError", message)
}
fn say(h: &mut dyn Host, message: impl Into<String>) -> Result<()> {
    h.call("payload_print", json!({"message":message.into()}))?;
    Ok(())
}
fn sleep(h: &mut dyn Host, seconds: f64) -> Result<()> {
    h.call("payload_sleep", json!({"seconds":seconds}))?;
    Ok(())
}
fn qmp(h: &mut dyn Host, command: &str, arguments: Value) -> Result<Value> {
    let result = h.call(
        "payload_qmp",
        json!({"command":command,"arguments":arguments}),
    )?;
    if let Some(error) = result.get("error") {
        return Err(assertion(format!("QMP {command} failed: {error}")));
    }
    Ok(result)
}
fn shot(h: &mut dyn Host, path: &Path) -> Result<()> {
    let result = h.call("payload_screendump", json!({"path":path}))?;
    if let Some(e) = result.get("error") {
        return Err(Error::new(format!("payload screenshot: {e}")));
    }
    Ok(())
}
fn send(h: &mut dyn Host, events: Value) -> Result<()> {
    qmp(h, "input-send-event", json!({"events":events}))?;
    Ok(())
}
pub fn click_center(h: &mut dyn Host) -> Result<()> {
    for _ in 0..25 {
        send(
            h,
            json!([{"type":"rel","data":{"axis":"x","value":-50}},{"type":"rel","data":{"axis":"y","value":-40}}]),
        )?;
    }
    for _ in 0..10 {
        send(
            h,
            json!([{"type":"rel","data":{"axis":"x","value":40}},{"type":"rel","data":{"axis":"y","value":28}}]),
        )?;
    }
    for down in [true, false] {
        send(
            h,
            json!([{"type":"btn","data":{"button":"left","down":down}}]),
        )?;
    }
    sleep(h, 1.5)
}
/// Presses and releases a key, or several joined by `+` (`ctrl+esc`): down in order, up in reverse.
fn key(h: &mut dyn Host, combination: &str) -> Result<()> {
    let keys: Vec<&str> = combination.split('+').collect();
    if keys.contains(&"") {
        return Err(assertion(format!("not a key combination: {combination:?}")));
    }
    let down = keys.iter().map(|k| (k, true));
    let up = keys.iter().rev().map(|k| (k, false));
    for (qcode, down) in down.chain(up) {
        send(
            h,
            json!([{"type":"key","data":{"down":down,"key":{"type":"qcode","data":qcode}}}]),
        )?;
    }
    Ok(())
}
pub fn drive(h: &mut dyn Host, steps: &Value) -> Result<()> {
    for step in steps.as_array().ok_or("payload drive must be a list")? {
        if let Some(keys) = step.get("keys") {
            let gap = number(step, "gap", 0.5)?;
            for k in keys.as_array().ok_or("payload keys must be a list")? {
                key(h, k.as_str().ok_or("payload key must be a qcode string")?)?;
                sleep(h, gap)?;
            }
        } else if step.get("wait").is_some() {
            sleep(h, number(step, "wait", 0.)?)?;
        } else if let Some(focus) = step.get("focus") {
            if focus != "click-center" {
                return Err(assertion(format!("unknown focus mode {focus}")));
            }
            click_center(h)?;
        } else if let Some(by) = step.get("move") {
            // One relative movement of the machine's own mouse, as a device reports it.
            let axis = |i: usize| by[i].as_i64().ok_or("payload move must be [x, y]");
            let (x, y) = (axis(0)?, axis(1)?);
            send(
                h,
                json!([{"type":"rel","data":{"axis":"x","value":x}},{"type":"rel","data":{"axis":"y","value":y}}]),
            )?;
            sleep(h, number(step, "gap", 0.05)?)?;
        } else if let Some(button) = step.get("click") {
            for down in [true, false] {
                send(h, json!([{"type":"btn","data":{"button":button,"down":down}}]))?;
                sleep(h, 0.1)?;
            }
        } else {
            return Err(assertion(format!(
                "unknown drive step {step} — add the verb to the native payload interpreter"
            )));
        }
    }
    Ok(())
}
/// Match Pillow's ImageChops.difference(...).convert("L") rounding and >8 threshold.
pub fn pixel_delta(a: &Path, b: &Path) -> Result<f64> {
    let (aw, ah, a) = crate::screenshot::load_rgb(a)?;
    let (bw, bh, b) = crate::screenshot::load_rgb(b)?;
    if (aw, ah) != (bw, bh) {
        return Err("payload screenshots changed dimensions".into());
    }
    let changed = a
        .chunks_exact(3)
        .zip(b.chunks_exact(3))
        .filter(|(a, b)| {
            let r = a[0].abs_diff(b[0]) as u32;
            let g = a[1].abs_diff(b[1]) as u32;
            let b = a[2].abs_diff(b[2]) as u32;
            ((19595 * r + 38470 * g + 7471 * b + 32768) >> 16) > 8
        })
        .count();
    Ok(changed as f64 / (aw as f64 * ah as f64))
}
fn frame_delta(h: &mut dyn Host, work: &Path, gap: f64) -> Result<f64> {
    let a = work.join("payload_a.ppm");
    let b = work.join("payload_b.ppm");
    shot(h, &a)?;
    sleep(h, gap)?;
    shot(h, &b)?;
    pixel_delta(&a, &b)
}
struct Clock {
    start: Instant,
    callback: bool,
}
impl Clock {
    fn now(&self, h: &mut dyn Host) -> Result<f64> {
        if self.callback {
            let t = h
                .call("payload_clock", json!({}))?
                .as_f64()
                .ok_or("payload clock must return seconds")?;
            if !t.is_finite() {
                return Err("payload clock must be finite".into());
            }
            Ok(t)
        } else {
            Ok(self.start.elapsed().as_secs_f64())
        }
    }
}
struct Observer<'a> {
    args: &'a Value,
    taken: usize,
    samples: usize,
    driven: bool,
    late: bool,
}
impl Observer<'_> {
    fn output(&mut self, h: &mut dyn Host, text: &str) -> Result<()> {
        self.taken = take_shots(h, self.args, text, self.taken, self.late)?;
        // `drive_on`: a payload that needs real device input prints `marker` when it is ready
        // for it, and gets `steps` once.
        let on = &self.args["drive_on"];
        let marker = s(on, "marker");
        if !self.driven && !marker.is_empty() && text.contains(marker) {
            self.driven = true;
            drive(h, &on["steps"])?;
        }
        Ok(())
    }
    fn silence(&mut self, h: &mut dyn Host, seconds: f64) -> Result<()> {
        self.samples = sample_silence(h, self.args, seconds, self.samples, 12)?;
        Ok(())
    }
}
/// Why no further startup program will run, if the log shows it: explorer ended with an error, and the one started
/// after it says that it leaves them out. explorer starts those programs one after the other, so the ones it hadn't
/// reached are lost, and waiting for them is wasted (conformance 20270101-024200-AiUIJF waited 25 minutes).
/// The end alone proves nothing, since the next explorer may run them.
pub fn startup_programs_lost(serial: &str) -> Option<String> {
    Some(startup_programs_lost_from(serial)?.0)
}
/// The same with where it began, which is what the gate compares with the known bugs. `arch` may
/// carry the firmware (`amd64-uefi`).
pub fn startup_programs_lost_why(repo: &Path, arch: &str, serial: &str) -> Option<String> {
    let (lost, origin) = startup_programs_lost_from(serial)?;
    let arch = arch.split('-').next().unwrap_or(arch);
    let origin = origin.map_or_else(
        || "first exception not in the log".to_owned(),
        |e| crate::exception_origin::describe(repo, arch, &e),
    );
    Some(format!("{origin}, {lost}"))
}
/// The same, with the exception that began explorer's end, where the log names it.
pub fn startup_programs_lost_from(
    serial: &str,
) -> Option<(String, Option<crate::exception_origin::Exception>)> {
    let end = regex::Regex::new(concat!(
        r"(?m)^(?:\[\+ *([0-9.]+)\] )?[^\n]*(?:",
        r"ExitStatus=0x(?:F{8})?(C[0-9A-F]{7})[^\n]*Image=explorer|",
        r"\[KI-EXC\] explorer\.exe [^\n]*code=(?:0x)?(?:[Ff]{8})?([Cc][0-9A-Fa-f]{7}))"
    ))
    .unwrap();
    let skip =
        regex::Regex::new(r"\[EXPLORER\] startup: [^\r\n]*(?:-- SKIP|items SKIPPED)[^\r\n\[]*")
            .unwrap();
    let (end, skip) = end.captures_iter(serial).find_map(|c| {
        let at = c.get(0)?.end();
        Some((c, skip.find(&serial[at..])?.as_str().trim()))
    })?;
    let status = end.get(2).or(end.get(3))?.as_str().to_uppercase();
    let line_end = serial[end.get(0)?.end()..].find('\n').map_or(serial.len(), |n| end.get(0).unwrap().end() + n);
    let origin = crate::exception_origin::of(
        serial,
        "explorer.exe",
        u32::from_str_radix(&status, 16).ok()?,
        line_end,
    );
    let when = end
        .get(1)
        .map(|t| format!(" at {} s", t.as_str()))
        .unwrap_or_default();
    Some((
        format!(
            "explorer ended with 0x{status}{when}, and the next one left the startup programs out ({skip:?})"
        ),
        origin,
    ))
}
/// Wall-clock bounded, with idle and incomplete marker-line fences. A caller-supplied
/// clock is only an I/O callback; all scheduling decisions remain here.
fn drain(h: &mut dyn Host, a: &Value, mut observer: Option<&mut Observer<'_>>) -> Result<Value> {
    let clock = Clock {
        start: Instant::now(),
        callback: a["callback_clock"] == true,
    };
    let deadline = clock.now(h)? + number(a, "budget_secs", 30.)?;
    let mut last = clock.now(h)?;
    let silence = number(a, "silence_secs", 0.)?;
    let mut next_silence = silence;
    let idle = number(a, "idle_secs", 0.)?;
    // Progress watchdog: a hung payload need not be a silent guest. The appstorm32 launcher
    // wedged in SEH dispatch while the kernel kept printing ~26k lines for two hours
    // (flake-farm 20261218-022528), so `idle_secs` never fired. `stall_secs` ends the drain
    // when no NEW `progress` line arrives for that long, whatever else is printed.
    let progress = s(a, "progress");
    let stall = number(a, "stall_secs", 0.)?;
    let mut last_progress = last;
    let mut scanned = 0usize;
    let mut line_deadline = None;
    let marker = s(a, "marker");
    if marker.is_empty() {
        return Err("payload drain needs a marker".into());
    }
    let fail = s(a, "fail_marker");
    let mut out = s(a, "output").to_owned();
    // The payload's program in the Startup folder. Once explorer has started it, or it has
    // printed a line, what becomes of explorer doesn't matter to it.
    let program = s(a, "startup_program");
    let mut searched = 0usize;
    let reason = loop {
        if let Some(at) = out.find(marker) {
            if out[at..].contains('\n') {
                break "marker";
            }
            if let Some(end) = line_deadline {
                if clock.now(h)? >= end {
                    break "marker";
                }
            } else {
                line_deadline = Some(clock.now(h)? + 10.);
            }
        }
        if !fail.is_empty() && out.contains(fail) {
            break "fail";
        }
        if !program.is_empty() && searched < out.len() {
            let from = searched.saturating_sub(200);
            let from = (from..=out.len())
                .find(|&i| out.is_char_boundary(i))
                .unwrap_or(0);
            if out[from..].contains("SKIP")
                && !out.contains(program)
                && !out.contains(progress)
                && startup_programs_lost(&out).is_some()
            {
                break "startup-lost";
            }
            searched = out.len();
        }
        if clock.now(h)? >= deadline {
            break "budget";
        }
        if idle > 0. && clock.now(h)? - last >= idle {
            break "idle";
        }
        if stall > 0. && !progress.is_empty() {
            let from = scanned.saturating_sub(progress.len() - 1);
            let from = (from..=out.len())
                .find(|&i| out.is_char_boundary(i))
                .unwrap_or(out.len());
            if out[from..].contains(progress) {
                last_progress = clock.now(h)?;
            }
            scanned = out.len();
            if clock.now(h)? - last_progress >= stall {
                break "stall";
            }
        }
        if silence > 0. && clock.now(h)? - last >= next_silence {
            let seconds = clock.now(h)? - last;
            if let Some(ref mut observer) = observer {
                observer.silence(h, seconds)?;
            } else if a["on_silence"] == true {
                h.call("payload_on_silence", json!({"seconds":seconds}))?;
            }
            next_silence += silence;
        }
        let chunk = h
            .call("payload_read", json!({"timeout":1.0}))?
            .as_str()
            .ok_or("payload read must return text")?
            .to_owned();
        if !chunk.is_empty() {
            out.push_str(&chunk);
            last = clock.now(h)?;
            next_silence = silence;
            if let Some(ref mut observer) = observer {
                observer.output(h, &out)?;
            } else if a["on_output"] == true {
                h.call("payload_on_output", json!({"output":out}))?;
            }
        }
    };
    Ok(json!({"output":out,"reason":reason}))
}
/// The file stem of each picture `text` asks for, in order: `shot-01-<name>`.
pub(crate) fn shot_names(prefix: &str, text: &str) -> Result<Vec<String>> {
    if prefix.is_empty() {
        return Ok(Vec::new());
    }
    let re = regex::Regex::new(&format!(
        r"{}([A-Za-z0-9_.\-]+)\r?\n",
        regex::escape(prefix)
    ))?;
    let names = re.captures_iter(text).enumerate();
    Ok(names
        .map(|(i, cap)| format!("shot-{:02}-{}", i + 1, &cap[1]))
        .collect())
}
/// `late`: the lines came while the harness still waited for the boot. The VM takes those pictures
/// during its settle (vm.rs `settle_with_shots`), so they lie here already. One that doesn't is
/// taken now, up to 30 s late, and its name says so: a dialog that had closed by then was filed as
/// a window-order bug (fontsel on arm64, 2026-12-05).
fn take_shots(
    h: &mut dyn Host,
    a: &Value,
    text: &str,
    mut taken: usize,
    late: bool,
) -> Result<usize> {
    for name in shot_names(s(a, "prefix"), text)?.into_iter().skip(taken) {
        taken += 1;
        let mut ppm = Path::new(s(a, "artifact_dir")).join(format!("{name}.ppm"));
        let on_time = !late || ppm.is_file();
        if !on_time {
            ppm = ppm.with_file_name(format!("{name}-late.ppm"));
        }
        let png = ppm.with_extension("png");
        let capture = (|| -> Result<()> {
            if !ppm.is_file() {
                shot(h, &ppm)?;
            }
            crate::screenshot::convert(&ppm, &png)?;
            fs::remove_file(&ppm)?;
            Ok(())
        })();
        match capture {
            Ok(()) if on_time => say(h, format!("[payload] screenshot {}", png.display()))?,
            Ok(()) => say(
                h,
                format!(
                    "[payload] screenshot {} is LATE: the guest asked during the boot wait, so it may show something else",
                    png.display()
                ),
            )?,
            Err(e) => say(h, format!("[payload] screenshot {name} FAILED: {e}"))?,
        }
    }
    Ok(taken)
}
fn sample_silence(
    h: &mut dyn Host,
    a: &Value,
    seconds: f64,
    taken: usize,
    limit: usize,
) -> Result<usize> {
    if taken >= limit {
        return Ok(taken);
    }
    let taken = taken + 1;
    let state = match h.call("payload_cpu_state", json!({})) {
        Ok(v) => {
            if let Some(error) = v.get("error") {
                format!("<capture failed: {error}>\n")
            } else {
                v["state"]
                    .as_str()
                    .unwrap_or("<invalid CPU capture>\n")
                    .to_owned()
            }
        }
        Err(e) => format!("<capture failed: {e}>\n"),
    };
    let pcs = crate::verdict::cpu_pcs(&state)
        .iter()
        .map(|(cpu, pc)| format!("CPU#{cpu}=0x{pc}"))
        .collect::<Vec<_>>()
        .join(" ");
    let head = format!(
        "=== silence sample #{taken}: serial silent {seconds:.0}s  pcs: {} ===\n",
        if pcs.is_empty() { "?" } else { &pcs }
    );
    say(h, format!("[payload] {}", head.trim()))?;
    // Diagnostic snapshots are deliberately best effort; their loss is reported,
    // and must not manufacture a guest failure or end the serial drain.
    let dest = Path::new(s(a, "artifact_dir")).join("silence-samples.txt");
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&dest)?;
        writeln!(f, "{head}{state}")
    })();
    if let Err(e) = result {
        say(
            h,
            format!("[payload] silence capture {} FAILED: {e}", dest.display()),
        )?;
    }
    Ok(taken)
}
fn require_net(t: &Value, arch: &str, name: &str) -> Result<()> {
    if t["net"] == true && !arch.ends_with("-net") {
        return Err(assertion(format!("payload {name:?} declares net: true — boot the -net variant (e.g. --arch {arch}-net) so the NIC + payload hostfwd exist")));
    }
    Ok(())
}
/// `VIBEOS_CRASH_RAM=1`: a bugcheck leaves the guest's RAM behind, like a stall does. Off by
/// default, because an image is ~550 MB and most crashes name their cause on the serial line; a
/// null pointer in a freed structure does not (usbport's DoneTransfer, 2026-12-25).
fn save_crash(h: &mut dyn Host, name: &str, wanted: bool) -> Result<()> {
    if wanted {
        h.call("payload_save_hang", json!({"phase":format!("payload {name}: the guest crashed")}))?;
    }
    Ok(())
}
/// The file name of the payload's program in the Startup folder, or "" if it has none.
fn startup_program(spec: &Value) -> String {
    spec["binaries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b["dest"].as_str()?.split_once("/Startup/"))
        .map(|(_, file)| file.to_owned())
        .next()
        .unwrap_or_default()
}
fn launch(root: &Path, h: &mut dyn Host, a: &Value) -> Result<Value> {
    let t = &a["spec"]["test"];
    let arch = s(a, "arch");
    let name = s(a, "name");
    require_net(t, arch, name)?;
    let marker = s(t, "launch_marker");
    if marker.is_empty() {
        return Ok(
            json!({"status":"skip","reason":format!("payload {name:?} declares no launch_marker")}),
        );
    }
    let fail = t["fail_marker"].as_str().unwrap_or("*** BUGCHECK");
    // `launch_drain_secs` is how long THIS payload takes once it starts. Several payloads on
    // one boot run one after another in the guest, in an order the tests do not share, so a
    // payload may start only after the others have run: its budget also covers theirs
    // (`cobooted_drain_secs`). Counted from boot alone, vdmprobe failed for finishing after
    // appstorm32's 31-minute sweep (20261213-071932-3Y1zKu) though its marker was there.
    let mut out = s(a, "boot_output").to_owned();
    let observation = json!({"prefix":t["shot_prefix"],"artifact_dir":a["artifact_dir"],"drive_on":t["drive_on"]});
    let mut observer = Observer {
        args: &observation,
        taken: 0,
        samples: 0,
        driven: false,
        late: true,
    };
    observer.output(h, &out)?;
    observer.late = false;
    // `progress_stall_secs` arms the progress watchdog in `drain`; the progress line defaults
    // to the launch marker's tag ("[APPSTORM] " for "[APPSTORM] done").
    let stall = number(t, "progress_stall_secs", 0.)?;
    let tag = marker.find("] ").map_or(marker, |i| &marker[..i + 2]);
    let progress = t["progress_marker"].as_str().unwrap_or(tag);
    if !out.contains(marker) {
        let result = drain(
            h,
            &json!({"output":out,"marker":marker,"fail_marker":fail,"budget_secs":number(t,"launch_drain_secs",30.)? + number(a,"cobooted_drain_secs",0.)?,"idle_secs":number(t,"launch_idle_secs",0.)?,"silence_secs":number(t,"silence_sample_secs",0.)?,"progress":progress,"stall_secs":stall,"startup_program":startup_program(&a["spec"]),"callback_clock":a["callback_clock"]}),
            Some(&mut observer),
        )?;
        out = s(&result, "output").into();
        say(h, format!("[payload] drain-end: {}", s(&result, "reason")))?;
        if s(&result, "reason") == "startup-lost" {
            let why = startup_programs_lost_why(root, s(a, "arch"), &out).unwrap_or_default();
            return Err(assertion(format!("--payload {name}: never started: {why}")));
        }
        if s(&result, "reason") == "stall" && !out.contains(marker) {
            let state = h.call(
                "payload_save_hang",
                json!({"phase":format!("payload {name}: no {progress:?} line for {stall:.0}s")}),
            )?;
            // A silent line and a silent guest look alike from here: name the line's state.
            let line = state.as_str().unwrap_or("").lines().find(|l| l.starts_with("serial: "));
            let line = line.map(|l| format!("; {l}")).unwrap_or_default();
            let last_line = out
                .rfind(progress)
                .map_or("<none>", |at| out[at..].lines().next().unwrap_or(""));
            return Err(assertion(format!(
                "--payload {name}: PAYLOAD_STALL, no new {progress:?} line for {stall:.0}s (progress_stall_secs) while the guest kept running; last progress line: {last_line:?}{line}"
            )));
        }
    }
    let crash_ram = std::env::var("VIBEOS_CRASH_RAM").is_ok_and(|v| v == "1");
    if !out.contains(marker) {
        if fail.is_empty() || !out.contains(fail) {
            h.call(
                "payload_save_hang",
                json!({"phase":format!("payload {name}: launch_marker never appeared")}),
            )?;
        } else {
            save_crash(h, name, crash_ram)?;
        }
    }
    if !out.contains(marker) {
        let tail: String = out
            .chars()
            .rev()
            .take(800)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        return Err(assertion(format!("--payload {name} was passed but {marker:?} never appeared. Either the media was not built with VIBEOS_PAYLOAD={name} (fix: VIBEOS_PAYLOAD={name} ./vibeos-cli build --arch <arch>) or the launcher regressed (grep serial for CreateProcessW errors).\nserial tail: {tail:?}")));
    }
    // The launch marker says the payload's RUNNER finished, not that the guest survived it:
    // a payload process that bugchecks as it exits prints its PASS first
    // (cancelstorm: `[CANCELSTORM] done VERDICT=PASS`, then `*** BUGCHECK: 0x44`, an afd
    // double completion in 20261204-094748-GCiAzk) and graded green. Keep reading until
    // the guest goes quiet, then judge the whole output, like smoke's post-marker check.
    if !fail.is_empty() && !out.contains(fail) {
        let result = drain(
            h,
            &json!({"output":out,"marker":fail,"budget_secs":number(t,"post_marker_secs",20.)?,"idle_secs":number(t,"post_marker_idle_secs",5.)?,"callback_clock":a["callback_clock"]}),
            Some(&mut observer),
        )?;
        out = s(&result, "output").into();
    }
    if let Some(at) = (!fail.is_empty()).then(|| out.find(fail)).flatten() {
        let line = out[at..].lines().next().unwrap_or(fail);
        let after = out.find(marker).is_some_and(|m| m < at);
        save_crash(h, name, crash_ram)?;
        return Err(assertion(format!(
            "--payload {name}: the guest hit {line:?} {} — a crash is a fail whatever the payload printed",
            if after { format!("AFTER {marker:?}") } else { "during the run".into() }
        )));
    }
    if let Some(problem) = sweep_problem(&out, t) {
        return Err(assertion(format!("--payload {name}: {problem}")));
    }
    if t["kmtests_must_pass"].as_bool() == Some(true) {
        if let Some(problem) = kmtest_problem(&out) {
            return Err(assertion(format!("--payload {name}: {problem}")));
        }
    }
    if t["conformance_table"].as_bool() == Some(true) {
        // One table per machine, whatever the firmware ("amd64-uefi"). An arch without one is not graded.
        let table = root
            .join("tools/conformance-baseline")
            .join(arch.split('-').next().unwrap_or(arch))
            .join(format!("{name}.txt"));
        if table.is_file() {
            let text = std::fs::read_to_string(&table)
                .map_err(|e| Error::new(format!("{}: {e}", table.display())))?;
            let (report, worse) = grade_table(&text, &out)?;
            say(
                h,
                format!("\n[payload] {name} table ({}):\n{report}", table.display()),
            )?;
            if !worse.is_empty() {
                return Err(assertion(format!(
                    "--payload {name}: {} result(s) worse than {}:\n  {}",
                    worse.len(),
                    table.display(),
                    worse.join("\n  ")
                )));
            }
        }
    }
    let ratchet = root
        .join("tools/payloads")
        .join(name)
        // The harness's arch carries the firmware (amd64-uefi); a ratchet is per machine.
        .join(format!(
            "ratchet-{}.txt",
            arch.split('-').next().unwrap_or(arch)
        ));
    if ratchet.is_file() {
        let list = std::fs::read_to_string(&ratchet)
            .map_err(|e| Error::new(format!("{}: {e}", ratchet.display())))?;
        let tag = marker.find("] ").map_or("", |i| &marker[..i + 2]);
        let (report, regressions) = grade_ratchet(&list, &out, tag);
        say(
            h,
            format!(
                "\n[payload] {name} ratchet ({}):\n{report}",
                ratchet.display()
            ),
        )?;
        if !regressions.is_empty() {
            return Err(assertion(format!(
                "--payload {name}: {} item(s) on {} no longer pass:\n{}",
                regressions.len(),
                ratchet.display(),
                regressions.join("\n")
            )));
        }
        let (crashed, finished) = grade_crashes(&list, &out);
        if !finished.is_empty() {
            say(
                h,
                format!(
                    "[payload] {name}: listed as crashing but finished (drop the row): {}",
                    finished.join(", ")
                ),
            )?;
        }
        if !crashed.is_empty() {
            return Err(assertion(format!(
                "--payload {name}: {} subtest(s) died before their summary line, and {} has no \
                 `crash` row for them:\n{}",
                crashed.len(),
                ratchet.display(),
                crashed.join("\n")
            )));
        }
        let (list, stale) = without_stale_repeats(&list, &crate::first_attempt::registry(root));
        if !stale.is_empty() {
            say(h, format!("[payload] {name}: no open roadmap entry has this title, so the row doesn't count: {}", stale.join("; ")))?;
        }
        let (notes, worse) = grade_lines(&list, &out);
        if !notes.is_empty() {
            say(h, format!("[payload] {name} failed-line counts:\n{}", notes.join("\n")))?;
        }
        if !worse.is_empty() {
            return Err(assertion(format!(
                "--payload {name}: {} subtest(s) got worse than {}:\n{}",
                worse.len(),
                ratchet.display(),
                worse.join("\n")
            )));
        }
    } else if let Some(pass) = t["pass_marker"].as_str().filter(|v| !v.is_empty()) {
        if !out.contains(pass) {
            return Err(assertion(format!(
                "--payload {name} finished but its output lacks {pass:?}: {:?}",
                out.lines().find(|ln| ln.contains(marker)).unwrap_or("")
            )));
        }
    }
    if let Some(grader) = t["grader"].as_str().filter(|v| !v.is_empty()) {
        let grade = vibeos_build::payload_providers::grade(root, grader, &out, arch)?;
        let lines = |key: &str| {
            grade[key]
                .as_array()
                .map(|v| {
                    v.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default()
        };
        say(
            h,
            format!("\n[payload] {name} grader:\n{}", lines("report")),
        )?;
        if grade["failures"].as_array().is_some_and(|v| !v.is_empty()) {
            return Err(assertion(format!(
                "--payload {name}: {} failed:\n{}",
                grade["failures"].as_array().unwrap().len(),
                lines("failures")
            )));
        }
    }
    Ok(json!({"status":"pass"}))
}
/// What the rows of a ratchet start with that aren't an item which has to pass.
const OTHER_ROWS: [&str; 7] = ["crash ", "empty ", "lines ", "may ", "ran ", "repeat ", "steady "];
/// A payload whose sweep is not yet all green on an arch is graded against a committed list,
/// `tools/payloads/<name>/ratchet-<arch>.txt`, in place of its `pass_marker`: every item
/// listed must report PASS and never FAIL (an item that never reports is a regression too),
/// while the items not listed are the known failures. A result line is `<tag><item> PASS|FAIL…`
/// with the launch marker's `[TAG] `, e.g. `[APPSTORM] app notepad PASS windows=1`. New passes
/// are reported as wins, to be added to the list. Returns (report, regressions).
fn grade_ratchet(list: &str, out: &str, tag: &str) -> (String, Vec<String>) {
    let mut seen: std::collections::BTreeMap<String, (bool, bool)> = Default::default();
    for line in out.lines() {
        let Some(rest) = line.strip_prefix(tag).filter(|_| !tag.is_empty()) else {
            continue;
        };
        let words: Vec<&str> = rest.split_whitespace().collect();
        let Some(at) = words.iter().position(|w| {
            let w = w.trim_end_matches(':');
            w == "PASS" || w == "FAIL" || w == "ABSENT"
        }) else {
            continue;
        };
        if at == 0 || words[0] == "done" {
            continue;
        }
        let entry = seen.entry(words[..at].join(" ")).or_default();
        if words[at] == "PASS" {
            entry.0 = true;
        } else {
            entry.1 = true;
        }
    }
    let listed: Vec<&str> = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter(|l| !OTHER_ROWS.iter().any(|row| l.starts_with(row)))
        .collect();
    // An empty subtest exits 0: its PASS is not a win.
    let empty = |item: &str| {
        list.lines().any(|l| {
            l.trim().strip_prefix("empty ").is_some_and(|e| item.strip_prefix("result ") == Some(e))
        })
    };
    let mut regressions = Vec::new();
    for item in &listed {
        match seen.get(*item) {
            Some((true, false)) => {}
            Some((_, true)) => regressions.push(format!("  {item}: FAIL")),
            _ => regressions.push(format!("  {item}: never reported")),
        }
    }
    let wins: Vec<&str> = seen
        .iter()
        .filter(|(k, (p, f))| *p && !*f && !listed.contains(&k.as_str()) && !empty(k))
        .map(|(k, _)| k.as_str())
        .collect();
    let report = format!(
        "  {} of {} listed pass; {} known failure(s); wins (add them to the list): {}",
        listed.len() - regressions.len(),
        listed.len(),
        seen.values().filter(|(_, f)| *f).count(),
        if wins.is_empty() {
            "none".to_string()
        } else {
            wins.join(", ")
        }
    );
    (report, regressions)
}
/// A payload with `conformance_table: true` is graded check by check against
/// `tools/conformance-baseline/<arch>/<name>.txt`: a failed check the table doesn't have, fewer
/// passed checks, or a subtest that no longer finishes is worse. A list cut down with
/// `gen_suites.py --only` runs few suites, so a missing row counts only if its suite was run whole;
/// the report says how many rows had no run. A row named by a `# setup: <suite> <subtest>: <reason>`
/// line fails because of how the sweep is set up, not because of the system; it is reported, never
/// worse. Returns (report, what is worse).
fn grade_table(table: &str, out: &str) -> Result<(String, Vec<String>)> {
    let (results, _) = crate::conformance::parse_apitest(out)?;
    let base = crate::conformance::load_baseline_text(table)?;
    let whole: std::collections::BTreeSet<&str> = out
        .lines()
        .filter_map(|l| {
            l.split_once("[APITEST-SWEEP] suite ")?
                .1
                .split_whitespace()
                .next()
        })
        .collect();
    let setup: Vec<&str> = table
        .lines()
        .filter_map(|l| Some(l.strip_prefix("# setup: ")?.split_once(": ")?.0))
        .collect();
    let (mut worse, mut not_run) = (Vec::new(), 0);
    for line in crate::conformance::compare(&results, &base, None)? {
        let suite = line.split(' ').next().unwrap_or("");
        if line.ends_with(") but never launched") && !whole.contains(suite) {
            not_run += 1;
        } else if !setup
            .iter()
            .any(|row| line.strip_prefix(row).is_some_and(|l| l.starts_with(':')))
        {
            worse.push(line);
        }
    }
    let rows = base.as_object().map_or(0, |m| m.len());
    let new = results
        .iter()
        .filter(|r| base.get(&r.name).is_none())
        .count();
    let better: Vec<&str> = results
        .iter()
        .filter(|r| {
            let b = &base[r.name.as_str()];
            let bad = |s: Option<&str>| crate::conformance::is_bad(s);
            !b.is_null()
                && !bad(r.status.as_deref())
                && (bad(b["status"].as_str())
                    || b["fail"].as_i64().is_some_and(|f| (r.fail as i64) < f))
        })
        .map(|r| r.name.as_str())
        .collect();
    let report = format!(
        "  {} of {rows} row(s) ran, {} worse, {not_run} not in this run, {new} not in the table, {} not judged (setup); better (if a fix did it, write it down): {}",
        results.len() - new,
        worse.len(),
        setup.len(),
        if better.is_empty() { "none".to_string() } else { better.join(", ") }
    );
    Ok((report, worse))
}
/// The sweep's subtests that died: `[APITEST-SWEEP] exit <suite> <subtest> code=N` with no
/// `<subtest>: N tests executed (...)` line from that subtest. The exit code can't say it: a
/// failing test exits with its failure count, and user32:dialog's stack overflow exited 128.
/// A known crash has a `crash <suite> <subtest>` row in the ratchet; a subtest killed for time
/// is `sweep_problem`'s. Returns (crashes with no row, rows whose subtest finished).
fn grade_crashes(list: &str, out: &str) -> (Vec<String>, Vec<String>) {
    let mut died: std::collections::BTreeMap<String, String> = Default::default();
    let mut finished: std::collections::BTreeSet<String> = Default::default();
    let mut summaries: std::collections::BTreeSet<String> = Default::default();
    for line in out.lines() {
        if let Some((_, rest)) = line.split_once("[APITEST:") {
            if let Some((item, text)) = rest.split_once("] ") {
                if text.contains(" tests executed (") {
                    summaries.insert(item.into());
                }
            }
        } else if let Some((_, rest)) = line.split_once("[APITEST-SWEEP] exit ") {
            // "(single test)" suites have no subtest name to match a summary by.
            let Some((item, code)) = rest.split_once(" code=") else {
                continue;
            };
            if item.ends_with("(single test)") {
                continue;
            }
            // A repeat of the subtest must print its own summary.
            if summaries.remove(item) {
                finished.insert(item.into());
            } else {
                died.insert(item.into(), code.trim().into());
            }
        }
    }
    let rows: Vec<&str> = list
        .lines()
        .filter_map(|l| l.trim().strip_prefix("crash "))
        .map(str::trim)
        .collect();
    (
        died.iter()
            .filter(|(item, _)| !rows.contains(&item.as_str()))
            .map(|(item, code)| format!("  {item}: exit code {code}"))
            .collect(),
        rows.iter()
            .filter(|r| finished.contains(**r) && !died.contains_key(**r))
            .map(|r| r.to_string())
            .collect(),
    )
}
/// What wine/test.h puts after `Test failed` when the check is inside a `todo_wine`.
const WINE_TODO: &str = ": (todo in Wine) ";
/// The known failures of a sweep, counted in `Test failed` lines: Wine's summary counts a child
/// process's failures twice, and its exit code stops at 255. A ratchet with at least one
/// `lines <suite> <subtest> N` row is graded; without one this does nothing. Worse is more lines
/// than the row allows, failures in a subtest with no row, a subtest with a row that never ran,
/// and one that ran 0 tests without an `empty <suite> <subtest>` row: a suite that stops at its
/// first step must not read as fixed. `N-M` is for a count that varies: over N is noted, over M
/// is worse. `ran <suite> <subtest> N` is the least number of tests it must execute: passing
/// tests leave no line, so a subtest that skips half of itself shows nowhere else.
/// `may <suite> <subtest> <file>:<line> N`: that check fails in some runs only. Up to N failures
/// of it are left out of the count, so one unsteady check need not widen the whole row.
/// `repeat <suite> <subtest> <file>:<line> <title>`: a fault the roadmap has, under that title. One
/// failure of that check is still worse, but the line says so (`; only known: `), and where a run
/// has nothing else the gate repeats the lane once (`only_known_faults`). That needs the subtest's
/// other failing checks by name, since a count can't tell a new one from an old one that is gone:
/// `steady <suite> <subtest> <file>:<line>[*N] ...`. In a subtest with such a row any other failed
/// check is worse, whatever the count.
/// A failure Wine expects of itself (`todo_wine`, labelled by wine/test.h) counts like any other;
/// how many there were is noted. That number is a guide: leaving such a block early labels the
/// rest of the thread's failures, and tests that ask for Wine by hand have no mark.
/// A death before the summary is grade_crashes', a timeout sweep_problem's. Returns
/// (notes: better, unsteady or stale rows; what got worse).
fn grade_lines(list: &str, out: &str) -> (Vec<String>, Vec<String>) {
    let (mut notes, mut worse) = (Vec::new(), Vec::new());
    let mut rows: std::collections::BTreeMap<&str, (u64, u64)> = Default::default();
    for row in list.lines().filter_map(|l| l.trim().strip_prefix("lines ")) {
        let parsed = row.trim().rsplit_once(' ').and_then(|(item, n)| {
            let (lo, hi) = n.split_once('-').unwrap_or((n, n));
            Some((item, (lo.parse().ok()?, hi.parse().ok()?)))
        });
        match parsed {
            Some((item, (lo, hi))) if lo <= hi => {
                if rows.insert(item, (lo, hi)).is_some() {
                    worse.push(format!("  {item}: two `lines` rows"));
                }
            }
            _ => worse.push(format!("  cannot read the row `lines {row}`")),
        }
    }
    let mut least: std::collections::BTreeMap<&str, u64> = Default::default();
    for row in list.lines().filter_map(|l| l.trim().strip_prefix("ran ")) {
        match row.trim().rsplit_once(' ').and_then(|(item, n)| Some((item, n.parse().ok()?))) {
            Some((item, n)) => {
                if least.insert(item, n).is_some() {
                    worse.push(format!("  {item}: two `ran` rows"));
                }
            }
            None => worse.push(format!("  cannot read the row `ran {row}`")),
        }
    }
    let mut may: std::collections::BTreeMap<(&str, &str), u64> = Default::default();
    for row in list.lines().filter_map(|l| l.trim().strip_prefix("may ")) {
        let parsed = row.trim().rsplit_once(' ').and_then(|(rest, n)| {
            let (item, check) = rest.rsplit_once(' ')?;
            Some((item, check, n.parse().ok()?))
        });
        match parsed {
            Some((item, check, n)) if rows.contains_key(item) && check.contains(':') => {
                if may.insert((item, check), n).is_some() {
                    worse.push(format!("  {item}: two `may` rows for {check}"));
                }
            }
            Some((item, ..)) if !rows.contains_key(item) => {
                worse.push(format!("  {item}: a `may` row and no `lines` row"))
            }
            _ => worse.push(format!("  cannot read the row `may {row}`")),
        }
    }
    let mut repeat: std::collections::BTreeMap<(&str, &str), &str> = Default::default();
    for row in list.lines().filter_map(|l| l.trim().strip_prefix("repeat ")) {
        match repeat_row(row) {
            Some((item, check, title)) => {
                if repeat.insert((item, check), title).is_some() {
                    worse.push(format!("  {item}: two `repeat` rows for {check}"));
                }
            }
            None => worse.push(format!("  cannot read the row `repeat {row}`")),
        }
    }
    let mut steady: std::collections::BTreeMap<(&str, &str), u64> = Default::default();
    for row in list.lines().filter_map(|l| l.trim().strip_prefix("steady ")) {
        match steady_row(row) {
            Some((item, checks)) => steady.extend(checks.into_iter().map(|(c, n)| ((item, c), n))),
            None => worse.push(format!("  cannot read the row `steady {row}`")),
        }
    }
    if rows.is_empty() && least.is_empty() && worse.is_empty() {
        return (notes, worse);
    }
    let rows_of = |kind: &str| -> std::collections::BTreeSet<&str> {
        list.lines().filter_map(|l| l.trim().strip_prefix(kind)).map(str::trim).collect()
    };
    let (empty, crash) = (rows_of("empty "), rows_of("crash "));
    // Per run of a subtest: failed lines, tests executed once its summary came, and how many of
    // the failed lines are todo in Wine, and how many failures it took over from its children.
    type Run = (u64, Option<u64>, u64, u64);
    let mut open: std::collections::BTreeMap<&str, Run> = Default::default();
    let mut runs: std::collections::BTreeMap<&str, Vec<Run>> = Default::default();
    // What is left of each `may` row in the subtest's current run.
    let mut left = may.clone();
    // What is left of the `steady` rows in the current run, and the failed checks that are in none,
    // per run of a subtest that has one.
    let mut still = steady.clone();
    let mut others: std::collections::BTreeMap<(&str, usize), Vec<&str>> = Default::default();
    // The ones of the row that did not fail.
    let mut gone: std::collections::BTreeMap<(&str, usize), Vec<&str>> = Default::default();
    for line in out.lines() {
        if let Some((item, text)) =
            line.split_once("[APITEST:").and_then(|(_, rest)| rest.split_once("] "))
        {
            let run = open.entry(item).or_default();
            if let Some((before, after)) = text.split_once(": Test failed") {
                // Another thread's `file:line` may stand before the check's own, or between it
                // and the message.
                let mut checks = before.rsplit(' ').map(|word| word.trim_end_matches(':'));
                match checks.find(|check| left.get(&(item, *check)).is_some_and(|n| *n > 0)) {
                    Some(check) => *left.get_mut(&(item, check)).unwrap() -= 1,
                    None => {
                        let mut words = before.rsplit(' ').map(|w| w.trim_end_matches(':'));
                        let old = words
                            .clone()
                            .find(|w| still.get(&(item, *w)).is_some_and(|n| *n > 0));
                        if let Some(check) = old {
                            *still.get_mut(&(item, check)).unwrap() -= 1;
                        } else if steady.keys().any(|(i, _)| *i == item) {
                            let nth = runs.get(item).map_or(0, Vec::len);
                            let check = words.find(|w| names_line(w)).unwrap_or(before);
                            others.entry((item, nth)).or_default().push(check);
                        }
                        run.0 += 1;
                        run.2 += u64::from(after.starts_with(WINE_TODO));
                    }
                }
            } else if let Some((head, _)) = text.split_once(" tests executed (") {
                // A child process prints a summary too; the subtest ran if any of them did.
                let n = head.rsplit(' ').next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
                run.1 = Some(run.1.unwrap_or(0).max(n));
            } else {
                run.3 += child_failures(text);
            }
        } else if let Some((item, _)) = line
            .split_once("[APITEST-SWEEP] exit ")
            .and_then(|(_, rest)| rest.split_once(" code="))
        {
            let passed: Vec<&str> =
                still.iter().filter(|((i, _), n)| *i == item && **n > 0).map(|((_, c), _)| *c).collect();
            if !passed.is_empty() {
                gone.insert((item, runs.get(item).map_or(0, Vec::len)), passed);
            }
            runs.entry(item).or_default().push(open.remove(item).unwrap_or_default());
            left.extend(may.iter().filter(|((i, _), _)| *i == item).map(|(k, n)| (*k, *n)));
            still.extend(steady.iter().filter(|((i, _), _)| *i == item).map(|(k, n)| (*k, *n)));
        }
    }
    for (item, runs) in &runs {
        for (nth, (failed, executed, todo, inherited)) in runs.iter().enumerate() {
            if *todo > 0 {
                notes.push(format!("  {item}: {failed} failed lines, {todo} of them todo in Wine"));
            }
            let Some(executed) = executed else { continue };
            if *executed == 0 && *failed == 0 {
                if !empty.contains(item) {
                    worse.push(format!("  {item}: ran 0 tests, and has no `empty` row"));
                }
                continue;
            }
            if empty.contains(item) {
                notes.push(format!("  {item}: runs {executed} tests now (drop its `empty` row)"));
            }
            // Without the children's failures: a fix in a child is no missing check.
            let executed = &executed.saturating_sub(*inherited);
            if let Some(least) = least.get(item) {
                if executed < least {
                    worse.push(format!("  {item}: ran {executed} tests, at least {least} expected"));
                } else if *executed > least + least / 20 {
                    notes.push(format!("  {item}: ran {executed} tests, well over {least} (raise its `ran` row)"));
                }
            }
            let (lo, hi) = rows.get(item).copied().unwrap_or((0, 0));
            let passed = gone.get(&(*item, nth)).map(|g| g.join(", "));
            if *failed > hi || others.contains_key(&(*item, nth)) {
                let new = match others.get(&(*item, nth)).map(Vec::as_slice) {
                    Some([one]) if repeat.contains_key(&(*item, *one)) => {
                        format!("{ONLY_KNOWN}{one} ({})", repeat[&(*item, *one)])
                    }
                    Some(new) => format!(
                        "; new: {}{}; if the change is right, update its `steady` row",
                        new.join(", "),
                        passed.map_or(String::new(), |g| format!("; no longer failing: {g}"))
                    ),
                    None => String::new(),
                };
                worse.push(format!("  {item}: {failed} failed lines, {hi} allowed{new}"));
                continue;
            }
            if let Some(passed) = passed {
                notes.push(format!("  {item}: no longer failing, so take it out of the `steady` row: {passed}"));
            }
            if *failed > lo {
                notes.push(format!("  {item}: {failed} failed lines, within its {lo}-{hi}"));
            } else if *failed < lo {
                notes.push(format!("  {item}: {failed} failed lines, better than {lo} (lower its row)"));
            }
        }
    }
    for item in rows.keys().filter(|i| !runs.contains_key(*i)) {
        worse.push(format!("  {item}: has a `lines` row but never ran"));
    }
    for item in least.keys().filter(|i| !runs.contains_key(*i) && !rows.contains_key(*i)) {
        worse.push(format!("  {item}: has a `ran` row but never ran"));
    }
    for item in rows.keys().filter(|i| crash.contains(*i) || empty.contains(*i)) {
        worse.push(format!("  {item}: a `lines` row and a `crash` or `empty` row"));
    }
    (notes, worse)
}
/// What `grade_lines` puts behind a count that only checks with a `repeat` row pushed over.
pub const ONLY_KNOWN: &str = "; only known: ";
/// Whether this is `<file>:<line>`.
fn names_line(word: &str) -> bool {
    word.rsplit_once(':').is_some_and(|(file, n)| !file.is_empty() && n.parse::<u32>().is_ok())
}
/// `<suite> <subtest> <file>:<line>[*N] ...`.
fn steady_row(row: &str) -> Option<(&str, Vec<(&str, u64)>)> {
    let row = row.trim();
    let at = row.find(row.split(' ').find(|w| w.contains(':'))?)?;
    let checks = row[at..].split(' ').filter(|w| !w.is_empty()).map(|w| {
        let (check, n) = w.split_once('*').unwrap_or((w, "1"));
        names_line(check).then_some((check, n.parse().ok()?))
    });
    Some((Some(row[..at].trim()).filter(|i| !i.is_empty())?, checks.collect::<Option<_>>()?))
}
/// `<suite> <subtest> <file>:<line> <title>`.
fn repeat_row(row: &str) -> Option<(&str, &str, &str)> {
    let row = row.trim();
    let check = row.split(' ').find(|w| names_line(w))?;
    let at = check.as_ptr() as usize - row.as_ptr() as usize;
    let (item, title) = (row[..at].trim(), row[at + check.len()..].trim());
    (!item.is_empty() && !title.is_empty()).then_some((item, check, title))
}
/// The list without the `repeat` rows whose title is no open entry of the roadmap, and those
/// rows: the fault is fixed or was renamed, and the gate must not go on repeating lanes for it.
fn without_stale_repeats(list: &str, registry: &str) -> (String, Vec<String>) {
    let (stale, rest): (Vec<&str>, Vec<&str>) = list.lines().partition(|l| {
        l.trim()
            .strip_prefix("repeat ")
            .and_then(repeat_row)
            .is_some_and(|(_, _, title)| !registry.contains(&format!("- **{title}")))
    });
    (rest.join("\n"), stale.iter().map(|l| l.trim().to_owned()).collect())
}
/// Whether all that failed in this pytest output is one payload with one extra line, a known fault.
/// Two failing payloads or subtests, a subtest that died or any other line make it false.
pub fn only_known_faults(stdout: &str) -> bool {
    let reasons = crate::first_attempt::payload_reasons(stdout);
    // pytest's last line: `1 failed, 3 skipped in 424.34s (0:07:04)`.
    let end = regex::Regex::new(r"(?m)^=* ?(\d+) failed(.*) in [0-9.]+s\b").unwrap();
    let Some(end) = end.captures_iter(stdout).last() else {
        return false;
    };
    let [reason] = reasons.as_slice() else {
        return false;
    };
    &end[1] == "1"
        && !end[2].contains("error")
        && matches!(reason[..], [head, worse] if head.contains(" got worse than ") && worse.contains(ONLY_KNOWN))
}
/// How many tests Wine's `winetest_wait_child_process` added to a test's summary with this line:
/// it counts each failure of a child process as one more failed test of the parent.
fn child_failures(text: &str) -> u64 {
    let Some(head) = text.trim_end().strip_suffix(" in child process") else { return 0 };
    if head.contains(": exception 0x") {
        return 1;
    }
    head.strip_suffix(" failures")
        .and_then(|h| h.rsplit(' ').next()?.parse().ok())
        .unwrap_or(0)
}
/// The apitest sweep's own verdict on whether it ran anything. Its completion line
/// (`[APITEST-SWEEP] done total= launched= subtests= failstart= timeouts=`) is the launch
/// marker of every sweep payload, so reaching it only says the RUNNER finished. A suite that
/// could not start (`failstart`, e.g. `launch FAILED ... err=3` when the child cwd does not
/// exist on that arch) or an empty list (`total=0`) produced no result, and passing the
/// payload anyway is how an arm64 k32winetest run read green with nothing executed
/// (20261106-171748-5vyvbhhu).
/// What makes a finished sweep NOT a pass: a completion line we cannot read, an empty list,
/// a suite that never started, or (unless the payload declares `allow_timeouts: true`) a suite
/// the sweep had to kill for running out of time. A killed suite has no result, and the Chrome
/// payload read as a pass through three hung Chrome runs until 2026-12-05.
/// Two more settings of the payload's `test:` section: `crashes_fail: true` fails the run when a
/// step ends with an exception code (a sweep of upstream suites has known ones, so it is not the
/// default), and `silent_steps` lists the starts of command lines that print nothing when they work.
fn sweep_problem(out: &str, test: &Value) -> Option<String> {
    let allow_timeouts = test["allow_timeouts"].as_bool().unwrap_or(false);
    let silent_steps: Vec<&str> = test["silent_steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let line = out
        .lines()
        .rev()
        .find(|l| l.contains("[APITEST-SWEEP] done "))?;
    let field = |k: &str| -> Option<i64> {
        line.split_whitespace()
            .find_map(|w| w.strip_prefix(k)?.strip_prefix('=')?.parse().ok())
    };
    let (Some(total), Some(failstart)) = (field("total"), field("failstart")) else {
        return Some(format!("unparseable sweep completion line {:?}", line.trim()));
    };
    if total == 0 {
        return Some(format!("the sweep list was empty, so nothing ran: {:?}", line.trim()));
    }
    if failstart > 0 {
        let failed: Vec<&str> = out
            .lines()
            .filter(|l| l.contains("[APITEST-SWEEP] launch FAILED"))
            .map(str::trim)
            .collect();
        return Some(format!(
            "{failstart} of {total} suite(s) never started, so they have no result:\n{}\n{}",
            failed.join("\n"),
            line.trim()
        ));
    }
    // `result ... PASS` is the exit code alone, so a child that wrote nothing has to be caught
    // here: every test the sweep runs reports something.
    let silent: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("[APITEST-SWEEP] result ")?.trim().strip_suffix(" PASS"))
        .filter(|item| !out.contains(&format!("[APITEST:{item}]")))
        .filter(|item| !silent_steps.iter().any(|start| item.starts_with(start)))
        .collect();
    if !silent.is_empty() {
        return Some(format!(
            "{} test(s) exited 0 and printed nothing, so they never ran:\n{}\n{}",
            silent.len(),
            silent.join("\n"),
            line.trim()
        ));
    }
    if test["crashes_fail"].as_bool().unwrap_or(false) {
        let crashed: Vec<&str> = out
            .lines()
            .filter_map(|l| l.strip_prefix("[APITEST-SWEEP] exit "))
            .filter(|l| {
                l.rsplit_once(" code=")
                    .and_then(|(_, rest)| rest.split_whitespace().next()?.parse::<i32>().ok())
                    // 0xC0000005, and 0x80000003 for a failed CHECK; not a plain -1.
                    .is_some_and(|code| matches!((code as u32) >> 28, 0x8 | 0xC))
            })
            .map(str::trim)
            .collect();
        if !crashed.is_empty() {
            return Some(format!(
                "{} step(s) ended with an exception code (`crashes_fail`):\n{}\n{}",
                crashed.len(),
                crashed.join("\n"),
                line.trim()
            ));
        }
    }
    let timeouts = field("timeouts").unwrap_or(0);
    if timeouts > 0 && !allow_timeouts {
        let killed: Vec<&str> = out
            .lines()
            .filter(|l| l.contains("[APITEST-SWEEP] TIMEOUT"))
            .map(str::trim)
            .collect();
        return Some(format!(
            "{timeouts} of {total} suite(s) timed out and were killed, so they have no result \
             (a payload whose suites may legitimately time out declares `allow_timeouts: true`):\n{}\n{}",
            killed.join("\n"),
            line.trim()
        ));
    }
    None
}
/// For a payload that declares `kmtests_must_pass: true`: a kernel test that failed a check, or
/// that began and never ended. The sweep's launch marker only says that the runner finished.
fn kmtest_problem(out: &str) -> Option<String> {
    let begun = out.matches("[KMTEST:BEGIN ").count();
    let ends: Vec<&str> = out.lines().filter(|l| l.contains("[KMTEST:END ")).collect();
    if begun == 0 || ends.len() != begun {
        return Some(format!(
            "{begun} kernel test(s) began and {} ended",
            ends.len()
        ));
    }
    let bad: Vec<&str> = out
        .lines()
        .filter(|l| {
            l.contains(": Test failed: ") || (l.contains("[KMTEST:END ") && !l.contains(" fail=0 "))
        })
        .map(str::trim)
        .collect();
    (!bad.is_empty()).then(|| format!("kernel tests failed:\n{}", bad.join("\n")))
}
fn renders(h: &mut dyn Host, a: &Value) -> Result<Value> {
    let r = &a["spec"]["test"]["renders"];
    let name = s(a, "name");
    if r.is_null() || r == &json!({}) {
        return Ok(
            json!({"status":"skip","reason":format!("payload {name:?} declares no renders gate")}),
        );
    }
    sleep(h, number(r, "settle", 3.)?)?;
    let threshold = number(r, "frame_delta_min", 0.02)?;
    let delta = frame_delta(h, Path::new(s(a, "work_dir")), number(r, "gap", 2.)?)?;
    if delta < threshold {
        return Err(assertion(format!("screen delta {delta:.4} < {threshold} — {name} launched but nothing is animating (GDI blit path / app loop wedged?). Check qemu/{}_smoke.png and the serial log.",s(a,"arch"))));
    }
    say(
        h,
        format!(
            "\n[{name}] rendering confirmed — frame delta {:.1}%",
            delta * 100.
        ),
    )?;
    Ok(json!({"status":"pass","delta":delta}))
}
fn input(h: &mut dyn Host, a: &Value) -> Result<Value> {
    let t = &a["spec"]["test"];
    let i = &t["input"];
    let name = s(a, "name");
    let arch = s(a, "arch");
    if i.is_null() || i == &json!({}) {
        return Ok(
            json!({"status":"skip","reason":format!("payload {name:?} declares no input gate")}),
        );
    }
    if a["force"] != true {
        if let Some(x) = t["xfail"].as_object() {
            for (prefix, reason) in x {
                if arch.starts_with(prefix) {
                    return Ok(json!({"status":"xfail","reason":reason}));
                }
            }
        }
    }
    let oracle = &i["oracle"];
    let static_max = number(oracle, "frame_delta_static_max", 0.012)?;
    let gap = number(oracle, "gap", 1.5)?;
    let render_min = number(&t["renders"], "frame_delta_min", 0.02)?;
    sleep(h, number(i, "settle", 3.)?)?;
    if i["focus"].as_str().unwrap_or("click-center") == "click-center" {
        click_center(h)?;
    }
    let work = Path::new(s(a, "work_dir"));
    let pre = frame_delta(h, work, gap)?;
    if pre < render_min {
        return Err(assertion(format!("pre-input frame delta {pre:.4} too low — app not animating, input test would be meaningless")));
    }
    let retries = i["retries"].as_u64().unwrap_or(1);
    if retries == 0 {
        return Err("payload retries must be positive".into());
    }
    let mut post = 1.;
    for attempt in 0..retries {
        drive(
            h,
            i.get("drive")
                .filter(|v| !v.is_null())
                .unwrap_or(&json!([])),
        )?;
        post = frame_delta(h, work, gap)?;
        if post <= static_max {
            break;
        }
        say(
            h,
            format!(
                "[{name}] input attempt {}: delta {post:.4} — retry",
                attempt + 1
            ),
        )?;
        drive(
            h,
            i.get("on_retry")
                .filter(|v| !v.is_null())
                .unwrap_or(&json!([])),
        )?;
    }
    if post > static_max {
        let path = Path::new(s(a, "repo"))
            .join("qemu")
            .join(format!("{arch}_{name}_input_fail.ppm"));
        shot(h, &path)?;
        return Err(assertion(format!("post-drive frame delta {post:.4} > {static_max} — the screen kept animating, so the drive keys never reached {name} ({retries} attempts). Input chain is broken between the class driver and the foreground window (win32k routing/focus). Screenshot: {}",path.display())));
    }
    if oracle["survives"] != false {
        survives(h)?;
    }
    say(
        h,
        format!(
            "\n[{name}] PLAYABLE — drive script confirmed (delta {:.1}% -> {:.1}%)",
            pre * 100.,
            post * 100.
        ),
    )?;
    Ok(json!({"status":"pass","pre":pre,"post":post}))
}
fn survives(h: &mut dyn Host) -> Result<()> {
    if qmp(h, "query-status", json!({}))?["return"]["running"] != true {
        return Err(assertion("payload VM is no longer running"));
    }
    Ok(())
}
fn http_get(host: &str, port: u16, path: &str) -> Result<(u16, Vec<u8>)> {
    let addresses = (host, port).to_socket_addrs()?;
    let mut stream = None;
    let mut last = None;
    for addr in addresses {
        match TcpStream::connect_timeout(&addr, Duration::from_secs(20)) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last = Some(e),
        }
    }
    let mut stream =
        stream.ok_or_else(|| Error::new(format!("payload HTTP connection: {last:?}")))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    stream.set_write_timeout(Some(Duration::from_secs(20)))?;
    stream.write_all(format!("GET {path} HTTP/1.0\r\nHost: guest\r\n\r\n").as_bytes())?;
    let mut data = Vec::new();
    (&mut stream)
        .take(512 * 1024 * 1024 + 1)
        .read_to_end(&mut data)?;
    if data.len() > 512 * 1024 * 1024 {
        return Err("payload HTTP response exceeds 512 MiB".into());
    }
    let at = data
        .windows(4)
        .position(|b| b == b"\r\n\r\n")
        .ok_or("no header terminator in payload HTTP response")?;
    let status = std::str::from_utf8(&data[..at])
        .map_err(|_| Error::new("invalid HTTP header"))?
        .split_whitespace()
        .nth(1)
        .ok_or("missing HTTP status")?
        .parse::<u16>()
        .map_err(|_| Error::new("invalid HTTP status"))?;
    Ok((status, data[at + 4..].to_vec()))
}
fn tcp_hammer(h: &mut dyn Host, a: &Value) -> Result<Value> {
    let t = &a["spec"]["test"];
    let hammer = &t["tcp_hammer"];
    let name = s(a, "name");
    if hammer.is_null() || hammer == &json!({}) {
        return Ok(
            json!({"status":"skip","reason":format!("payload {name:?} declares no tcp_hammer gate")}),
        );
    }
    require_net(t, s(a, "arch"), name)?;
    let port = a["host_port"]
        .as_u64()
        .and_then(|v| u16::try_from(v).ok())
        .filter(|p| *p > 0)
        .ok_or_else(|| assertion("vm config has no payload_hostfwd_port (net config too old?)"))?;
    let echo = a["echo_port"].as_u64().unwrap_or(0);
    let host = s(a, "net_host");
    say(
        h,
        format!("[tcp_hammer] payload host_port={port} echo control port={echo}"),
    )?;
    if echo > 0 {
        let probe = (|| -> Result<Vec<u8>> {
            let address = (host, echo as u16)
                .to_socket_addrs()?
                .next()
                .ok_or("no echo address")?;
            let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(10))?;
            stream.set_read_timeout(Some(Duration::from_secs(10)))?;
            stream.set_write_timeout(Some(Duration::from_secs(10)))?;
            stream.write_all(b"hammer-control\n")?;
            let mut b = [0; 64];
            let n = stream.read(&mut b)?;
            Ok(b[..n].to_vec())
        })();
        say(
            h,
            match probe {
                Ok(got) => format!("[tcp_hammer] echo control OK ({got:?})"),
                Err(e) => {
                    format!("[tcp_hammer] echo control FAILED: {e} — hostfwd plumbing suspect")
                }
            },
        )?;
    }
    let threads = hammer["threads"].as_u64().unwrap_or(16);
    let requests = hammer["requests"].as_u64().unwrap_or(20);
    if threads == 0 || threads > 1024 || requests == 0 || requests.checked_mul(threads).is_none() {
        return Err("invalid payload hammer concurrency/request count".into());
    }
    let sizes = hammer
        .get("data_sizes")
        .cloned()
        .unwrap_or(json!([1, 512, 4096]));
    let sizes = sizes
        .as_array()
        .ok_or("payload data_sizes must be a list")?
        .iter()
        .map(|v| {
            v.as_u64()
                .filter(|n| *n <= 512 * 1024 * 1024)
                .ok_or_else(|| Error::new("invalid payload data size"))
        })
        .collect::<Result<Vec<_>>>()?;
    if sizes.is_empty() {
        return Err("payload data_sizes is empty".into());
    }
    let mut handles = Vec::new();
    for tid in 0..threads {
        // QEMU's port forward listens with a backlog of one (libslirp, hostfwd_listen_backlog),
        // so clients that connect in the same instant are reset on the host and never reach the
        // guest. Requests take far longer than this, so the clients still run together.
        if tid > 0 {
            std::thread::sleep(Duration::from_millis(20));
        }
        let host = host.to_owned();
        let sizes = sizes.clone();
        handles.push(std::thread::spawn(move || {
            let mut ok = 0u64;
            let mut errors = Vec::new();
            for i in 0..requests {
                let size = sizes[((tid + i) % sizes.len() as u64) as usize];
                let path = if i % 4 == 0 {
                    "/".into()
                } else {
                    format!("/data?n={size}")
                };
                let result = (|| -> Result<()> {
                    let (status, body) = http_get(&host, port, &path)?;
                    if status != 200 {
                        return Err(format!("{path} -> {status}").into());
                    }
                    if path.starts_with("/data")
                        && (body.len() != size as usize
                            || body
                                .iter()
                                .enumerate()
                                .any(|(j, v)| *v != ((j.wrapping_mul(7) + 13) & 255) as u8))
                    {
                        return Err(
                            format!("{path} body mismatch: got {} bytes", body.len()).into()
                        );
                    }
                    Ok(())
                })();
                match result {
                    Ok(()) => ok += 1,
                    Err(e) => errors.push(format!("t{tid} req{i} {path}: {e}")),
                }
            }
            (ok, errors)
        }));
    }
    let mut ok = 0;
    let mut errors = Vec::new();
    for handle in handles {
        let (n, e) = handle
            .join()
            .map_err(|_| Error::new("payload hammer worker panicked"))?;
        ok += n;
        errors.extend(e);
    }
    let total = threads * requests;
    if !errors.is_empty() {
        return Err(assertion(format!(
            "tcp_hammer: {}/{total} requests failed ({ok} ok). First failures:\n{}",
            errors.len(),
            errors.into_iter().take(10).collect::<Vec<_>>().join("\n")
        )));
    }
    if hammer["status_check"] != false {
        let (status, body) = http_get(host, port, "/status")?;
        if status != 200 {
            return Err(assertion(format!("/status -> {status}")));
        }
        let text = String::from_utf8_lossy(&body);
        let count = text
            .split("requests=")
            .nth(1)
            .and_then(|s| s.split(' ').next())
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or("invalid payload request counter")?;
        if count < ok {
            return Err(assertion(format!("guest counted {count} requests but host got {ok} 200s — phantom successes (responses without server-side accounting)")));
        }
    }
    survives(h)?;
    say(
        h,
        format!("\n[{name}] tcp_hammer PASS — {ok}/{total} requests verified, OS alive"),
    )?;
    Ok(json!({"status":"pass","requests":ok}))
}
pub fn dispatch(root: &Path, r: &Value, h: &mut dyn Host) -> Result<Value> {
    let a = &r["kwargs"];
    match s(r, "op") {
        "payload_firmware_fetch" => {
            let files = vibeos_build::payload_firmware::files_from_json(&a["files"])?;
            let dest = Path::new(s(a, "dest"));
            Ok(json!(vibeos_build::payload_firmware::fetch_with(
                dest,
                &files,
                |url| {
                    let bytes = h.call("payload_download", json!({"url":url}))?;
                    bytes
                        .as_array()
                        .ok_or("payload download must return bytes")?
                        .iter()
                        .map(|b| {
                            b.as_u64()
                                .and_then(|n| u8::try_from(n).ok())
                                .ok_or_else(|| Error::new("invalid download byte"))
                        })
                        .collect()
                }
            )?))
        }
        "payload_select" => {
            let mut names: Vec<_> = s(a, "payload")
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            if a["doom"] == true && !names.iter().any(|n| n == "doom") {
                names.push("doom".into());
            }
            Ok(json!(names))
        }
        "payload_load_spec" => vibeos_build::payload_spec::load(root, s(a, "name")),
        "payload_drain" => drain(h, a, None),
        "payload_launch" => launch(root, h, a),
        "payload_renders" => renders(h, a),
        "payload_input" => input(h, a),
        "payload_tcp_hammer" => tcp_hammer(h, a),
        "payload_frame_delta" => Ok(json!(frame_delta(
            h,
            Path::new(s(a, "work_dir")),
            number(a, "gap", 2.)?
        )?)),
        "payload_pixel_delta" => Ok(json!(pixel_delta(
            Path::new(s(a, "a")),
            Path::new(s(a, "b"))
        )?)),
        "payload_drive" => {
            drive(h, &a["steps"])?;
            Ok(Value::Null)
        }
        "payload_key" => {
            key(h, s(a, "key"))?;
            Ok(Value::Null)
        }
        "payload_click" => {
            click_center(h)?;
            Ok(Value::Null)
        }
        "payload_send" => {
            send(h, a["events"].clone())?;
            Ok(Value::Null)
        }
        "payload_shots" => Ok(json!(take_shots(
            h,
            a,
            s(a, "output"),
            a["taken"].as_u64().unwrap_or(0) as usize,
            a["late"] == true
        )?)),
        "payload_sample" => Ok(json!(sample_silence(
            h,
            a,
            number(a, "seconds", 0.)?,
            a["taken"].as_u64().unwrap_or(0) as usize,
            a["limit"].as_u64().unwrap_or(12) as usize
        )?)),
        "payload_require_net" => {
            require_net(&a["spec"]["test"], s(a, "arch"), s(a, "name"))?;
            Ok(Value::Null)
        }
        _ => Err(format!("unknown payload operation {}", s(r, "op")).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Script {
        now: f64,
        step: f64,
        reads: usize,
        chunks: Vec<String>,
        calls: Vec<(String, Value)>,
    }
    impl Script {
        fn new(step: f64, chunks: &[&str]) -> Self {
            Self {
                now: 0.,
                step,
                reads: 0,
                chunks: chunks.iter().map(|s| s.to_string()).collect(),
                calls: Vec::new(),
            }
        }
    }
    impl Host for Script {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.calls.push((op.into(), a.clone()));
            Ok(match op {
                "payload_clock" => json!(self.now),
                "payload_read" => {
                    self.now += self.step;
                    self.reads += 1;
                    json!(self.chunks.get(self.reads - 1).cloned().unwrap_or_default())
                }
                "payload_qmp" => json!({"return":{"running":true}}),
                _ => Value::Null,
            })
        }
    }
    #[test]
    fn sweep_that_started_nothing_is_not_a_pass() {
        let ok = "[APITEST:k] fiber: 180 tests executed\n[APITEST-SWEEP] done total=1 launched=0 subtests=1 failstart=0 timeouts=0\n";
        assert_eq!(sweep_problem(ok, &json!({})), None);
        let failed = "[APITEST-SWEEP] launch FAILED kernel32_winetest.exe (staging to C:\\TEMP\\k.exe err=3)\n[APITEST-SWEEP] done total=1 launched=0 subtests=1 failstart=1 timeouts=0\n";
        let p = sweep_problem(failed, &json!({})).unwrap();
        assert!(p.contains("1 of 1 suite(s) never started") && p.contains("err=3"), "{p}");
        let empty = "[APITEST-SWEEP] done total=0 launched=0 subtests=0 failstart=0 timeouts=0\n";
        assert!(sweep_problem(empty, &json!({})).unwrap().contains("empty"));
        assert_eq!(
            sweep_problem("no sweep here\n", &json!({})),
            None,
            "non-sweep payloads are untouched"
        );
        assert!(sweep_problem("[APITEST-SWEEP] done garbled\n", &json!({}))
            .unwrap()
            .contains("unparseable"));
    }
    #[test]
    fn a_crash_saves_guest_ram_only_when_asked() {
        let mut h = Script::new(1., &[]);
        save_crash(&mut h, "x", false).unwrap();
        assert!(h.calls.is_empty());
        save_crash(&mut h, "x", true).unwrap();
        assert_eq!(h.calls.len(), 1);
        assert_eq!(h.calls[0].0, "payload_save_hang");
        // vm.rs saves RAM for phases that begin with "payload "
        assert!(s(&h.calls[0].1, "phase").starts_with("payload x"));
    }
    #[test]
    fn a_kernel_test_must_end_without_a_failure() {
        let ok = "[KMTEST:BEGIN MmMdl]\n[KMTEST:END MmMdl pass=9 fail=0 skip=0]\n";
        assert_eq!(kmtest_problem(ok), None);
        let bad = "[KMTEST:BEGIN MmMdl]\nMmMdl.c:8: Test failed: 3 pages\n[KMTEST:END MmMdl pass=9 fail=1 skip=0]\n";
        let p = kmtest_problem(&format!("{ok}{bad}")).unwrap();
        assert!(p.contains("3 pages") && p.contains("fail=1"), "{p}");
        assert!(kmtest_problem(&format!("{ok}[KMTEST:BEGIN MmMdl]\n"))
            .unwrap()
            .contains("2 kernel test(s) began and 1 ended"));
        assert!(kmtest_problem("").is_some());
    }
    #[test]
    fn a_test_that_exited_0_in_silence_is_not_a_pass() {
        let done = "[APITEST-SWEEP] done total=1 launched=0 subtests=2 failstart=0 timeouts=0\n";
        let ran = "[APITEST:a.exe x] x: 3 tests executed\n[APITEST-SWEEP] result a.exe x PASS\n";
        assert_eq!(sweep_problem(&format!("{ran}{done}"), &json!({})), None);
        let silent = format!("{ran}[APITEST-SWEEP] result a.exe y PASS\n{done}");
        let p = sweep_problem(&silent, &json!({"allow_timeouts":true})).unwrap();
        assert!(p.contains("1 test(s) exited 0 and printed nothing") && p.contains("a.exe y"), "{p}");
        // A failure is already graded as one.
        let failed = format!("{ran}[APITEST-SWEEP] result a.exe y FAIL\n{done}");
        assert_eq!(sweep_problem(&failed, &json!({})), None);
    }
    #[test]
    fn a_payload_may_name_steps_that_work_in_silence() {
        let out = "[APITEST-SWEEP] result cmake.exe -E tar cf a b PASS\n\
                   [APITEST-SWEEP] done total=1 launched=0 subtests=1 failstart=0 timeouts=0\n";
        assert!(sweep_problem(out, &json!({})).is_some());
        assert_eq!(
            sweep_problem(out, &json!({"silent_steps":["cmake.exe -E tar cf "]})),
            None
        );
        assert!(sweep_problem(
            out,
            &json!({"silent_steps":["cmake.exe -E make_directory "]})
        )
        .is_some());
    }
    #[test]
    fn a_crashed_step_fails_the_payload_that_asks_for_it() {
        let run = |code: &str| {
            format!(
                "[APITEST-SWEEP] exit chrome.exe --dump code={code} ms=3422\n\
                 [APITEST-SWEEP] done total=1 launched=0 subtests=1 failstart=0 timeouts=0\n"
            )
        };
        let strict = json!({"crashes_fail":true});
        for code in ["-1073741819", "-2147483645"] {
            let p = sweep_problem(&run(code), &strict).unwrap();
            assert!(
                p.contains("1 step(s) ended with an exception code") && p.contains(code),
                "{p}"
            );
            assert_eq!(
                sweep_problem(&run(code), &json!({})),
                None,
                "known crashes of other sweeps"
            );
        }
        for code in ["0", "1", "3", "-1"] {
            assert_eq!(
                sweep_problem(&run(code), &strict),
                None,
                "{code} is not an exception"
            );
        }
    }
    #[test]
    fn a_sweep_that_killed_a_suite_for_time_is_not_a_pass() {
        let hung = "[APITEST-SWEEP] TIMEOUT chrome\\chrome.exe --headless (420s) - terminated, silent for 300s\n\
                    [APITEST-SWEEP] done total=30 launched=30 subtests=30 failstart=0 timeouts=1\n";
        let p = sweep_problem(hung, &json!({})).unwrap();
        assert!(
            p.contains("1 of 30 suite(s) timed out") && p.contains("chrome.exe"),
            "{p}"
        );
        assert!(
            p.contains("silent for 300s"),
            "hung or slow must reach the verdict: {p}"
        );
        assert_eq!(
            sweep_problem(hung, &json!({"allow_timeouts":true})),
            None,
            "allow_timeouts keeps the old grading"
        );
    }
    #[test]
    fn chatty_wall_clock_budget_and_idle_are_distinct() {
        let mut host = Script::new(0.02, &[]);
        host.chunks = vec!["chatter\n".into(); 31000];
        let result = drain(
            &mut host,
            &json!({"callback_clock":true,"marker":"DONE","budget_secs":600.}),
            None,
        )
        .unwrap();
        assert_eq!(result["reason"], "budget");
        assert!(host.now >= 600.);
        assert!(host.reads > 25000);
        let mut host = Script::new(1., &[]);
        let result = drain(
            &mut host,
            &json!({"callback_clock":true,"marker":"DONE","budget_secs":7200.,"idle_secs":600.}),
            None,
        )
        .unwrap();
        assert_eq!(result["reason"], "idle");
        assert_eq!(host.reads, 600);
    }
    #[test]
    fn verdict_line_is_finished_and_deadlines_bound_missing_newline() {
        let mut host = Script::new(0.02, &["noise\nDONE VER", "DICT=PASS\n", "never read"]);
        let out = drain(
            &mut host,
            &json!({"callback_clock":true,"marker":"DONE","budget_secs":600.}),
            None,
        )
        .unwrap();
        assert_eq!(out["reason"], "marker");
        assert!(s(&out, "output").contains("VERDICT=PASS"));
        assert_eq!(host.reads, 2);
        let mut host = Script::new(1., &[]);
        let out = drain(
            &mut host,
            &json!({"callback_clock":true,"marker":"DONE","output":"DONE VER","budget_secs":600.}),
            None,
        )
        .unwrap();
        assert_eq!(out["reason"], "marker");
        assert_eq!(host.reads, 10);
    }
    #[test]
    fn silence_samples_rearm_after_progress_and_crash_ends_drain() {
        let mut host = Script::new(1., &[]);
        host.chunks = vec![String::new(); 50];
        host.chunks[44] = "back\n".into();
        host.chunks[49] = "DONE\n".into();
        let out=drain(&mut host,&json!({"callback_clock":true,"marker":"DONE","budget_secs":600.,"silence_secs":20.,"on_silence":true}),None).unwrap();
        assert_eq!(out["reason"], "marker");
        let samples: Vec<_> = host
            .calls
            .iter()
            .filter(|(op, _)| op == "payload_on_silence")
            .map(|(_, a)| a["seconds"].clone())
            .collect();
        assert_eq!(samples, vec![json!(20.), json!(40.)]);
        let mut host = Script::new(0.02, &["*** BUGCHECK: 0x1e\n"]);
        let out=drain(&mut host,&json!({"callback_clock":true,"marker":"DONE","fail_marker":"*** BUGCHECK","budget_secs":7200.}),None).unwrap();
        assert_eq!(out["reason"], "fail");
        assert_eq!(host.reads, 1);
    }
    /// The lines of conformance 20270101-024200-AiUIJF, shortened.
    const EXPLORER_LOST: &str = "[+  124.110] [PS] PspExitThread: Process=0xFFFFFA0003EBEB80[PS] PspExitThread: ExitStatus=0xFFFFFFFFC0000006[PS] PspExitThread: Image=explorer.exe\n[+  126.937] [EXPLORER] _tWinMain entered\n[+  132.253] [EXPLORER] startup: shell window NEVER appeared in 3000ms -- startup items SKIPPED[+  132.255] \n";
    #[test]
    fn startup_programs_are_lost_only_when_the_next_explorer_says_so() {
        let why = startup_programs_lost(EXPLORER_LOST).unwrap();
        assert!(
            why.starts_with("explorer ended with 0xC0000006 at 124.110 s"),
            "{why}"
        );
        assert!(why.contains("startup items SKIPPED"), "{why}");
        let amd64 = "[KI-EXC] explorer.exe teb=7f0 code=c0000005 rip=1\n[EXPLORER] startup: StartupHasBeenRun already set -- SKIP (another explorer ran them)\n";
        assert!(startup_programs_lost(amd64)
            .unwrap()
            .starts_with("explorer ended with 0xC0000005, "));
        // No message yet, a normal end, or a second explorer beside the first.
        let ended = EXPLORER_LOST.lines().next().unwrap();
        assert_eq!(startup_programs_lost(ended), None);
        assert_eq!(
            startup_programs_lost(&EXPLORER_LOST.replace("FFFFFFFFC0000006", "0000000000000000")),
            None
        );
        assert_eq!(
            startup_programs_lost(EXPLORER_LOST.split_once('\n').unwrap().1),
            None
        );
    }
    #[test]
    fn a_drain_ends_when_its_program_can_no_longer_start() {
        let run = |before: &str| {
            let mut host = Script::new(0.02, &[before, EXPLORER_LOST]);
            let out = drain(&mut host,&json!({"callback_clock":true,"marker":"[VIEWPROT] done","progress":"[VIEWPROT] ","startup_program":"viewprot.exe","budget_secs":600.}),None).unwrap();
            out["reason"].as_str().unwrap().to_owned()
        };
        assert_eq!(run("[KMTEST-SWEEP] start\n"), "startup-lost");
        assert_eq!(
            run("startup: runCmd OK (PID 700): X:\\Startup\\viewprot.exe\n"),
            "budget"
        );
        assert_eq!(run("[VIEWPROT] start\n"), "budget");
    }
    #[test]
    fn the_ratchet_is_found_by_machine_whatever_the_firmware() {
        // The harness passes "amd64-uefi"; the ratchet is ratchet-amd64.txt. Keyed on the
        // whole string, the 20261213-123810-NvoClS sweep fell back to pass_marker and failed.
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("tools/payloads/demo")).unwrap();
        std::fs::write(
            tmp.path().join("tools/payloads/demo/ratchet-amd64.txt"),
            "app a\n",
        )
        .unwrap();
        let spec = json!({"test":{"launch_marker":"[DEMO] done","pass_marker":"VERDICT=PASS","post_marker_secs":0}});
        let boot = "[DEMO] app a PASS\n[DEMO] app b FAIL\n[DEMO] done VERDICT=FAIL\n";
        let mut host = Script::new(1., &[]);
        let a = json!({"spec":spec,"arch":"amd64-uefi","name":"demo","boot_output":boot,
                       "artifact_dir":"/nonexistent","callback_clock":true});
        assert_eq!(launch(tmp.path(), &mut host, &a).unwrap()["status"], "pass");
        let a = json!({"spec":spec,"arch":"arm64","name":"demo","boot_output":boot,
                       "artifact_dir":"/nonexistent","callback_clock":true});
        assert!(
            launch(tmp.path(), &mut host, &a).is_err(),
            "no arm64 ratchet: pass_marker"
        );
    }
    #[test]
    fn a_ratchet_fails_only_on_a_listed_item_that_stops_passing() {
        let out = "[APPSTORM] app notepad PASS windows=1\n[APPSTORM] app cmd FAIL windows=0\n\
                   [APPSTORM] shell tray PASS\n[APPSTORM] app calc PASS\n\
                   [APPSTORM] done VERDICT=FAIL pass=3 fail=1\n";
        let list = "# known good\napp notepad\nshell tray\n";
        let (report, bad) = grade_ratchet(list, out, "[APPSTORM] ");
        assert!(bad.is_empty(), "{bad:?}");
        assert!(
            report.contains("2 of 2") && report.contains("app calc"),
            "{report}"
        );
        let (_, bad) = grade_ratchet("app cmd\napp gone\n", out, "[APPSTORM] ");
        assert_eq!(bad, vec!["  app cmd: FAIL", "  app gone: never reported"]);
        // A listed item that passes once and fails once (a repeat sweep) is a regression.
        let twice = "[APPSTORM] shell tray FAIL: hidden, 0 px thick\n[APPSTORM] shell tray PASS\n";
        assert_eq!(grade_ratchet("shell tray", twice, "[APPSTORM] ").1.len(), 1);
    }
    #[test]
    fn a_table_fails_on_a_new_failed_check_and_on_a_lost_subtest() {
        let table = "# notes\nu.exe a FAIL-EXIT pass=8 fail=2 skip=0 exit=2\n    assert a.c:1\n    assert a.c:2\n\
                     u.exe b OK pass=3 fail=0 skip=0 exit=0\nv.exe c OK pass=1 fail=0 skip=0 exit=0\n";
        let run = |lines: &str, b: &str| {
            format!(
                "[APITEST-SWEEP] suite u.exe subtests=2\n[APITEST-SWEEP] launch u.exe a\n{lines}\
                 [APITEST-SWEEP] exit u.exe a code=1\n{b}[APITEST-SWEEP] done total=1 launched=1\n"
            )
        };
        let b = "[APITEST-SWEEP] launch u.exe b\n[APITEST:u.exe b] b: 3 tests executed (0 marked as todo, 0 failures), 0 skipped.\n\
                 [APITEST-SWEEP] exit u.exe b code=0\n";
        let summary = |fail: u32| {
            format!("[APITEST:u.exe a] a: 10 tests executed (0 marked as todo, {fail} failures), 0 skipped.\n")
        };
        let known = "[APITEST:u.exe a] a.c:1: Test failed: x\n";

        // One failed check less. v.exe was not run at all: said, not failed.
        let (report, worse) =
            grade_table(table, &run(&format!("{known}{}", summary(1)), b)).unwrap();
        assert!(worse.is_empty(), "{worse:?}");
        assert!(
            report.contains("1 not in this run") && report.contains("write it down): u.exe a"),
            "{report}"
        );

        // As many failed checks as before, but another one.
        let other = format!(
            "{known}[APITEST:u.exe a] a.c:9: Test failed: y\n{}",
            summary(2)
        );
        let (_, worse) = grade_table(table, &run(&other, b)).unwrap();
        assert_eq!(worse, vec!["u.exe a: NEW failing assertion a.c:9"]);

        // The same new failed check in a row that the setup breaks.
        let marked = format!("# setup: u.exe a: writes to the CD\n{table}");
        let (report, worse) = grade_table(&marked, &run(&other, b)).unwrap();
        assert!(
            worse.is_empty() && report.contains("1 not judged (setup)"),
            "{worse:?} {report}"
        );

        // The suite ran whole, and one of its subtests is gone.
        let (_, worse) = grade_table(table, &run(&format!("{known}{}", summary(1)), "")).unwrap();
        assert_eq!(worse, vec!["u.exe b: in baseline (OK) but never launched"]);
    }
    #[test]
    fn a_subtest_that_dies_without_a_summary_needs_a_crash_row() {
        // 20261221-173631-CZJJP5: dialog overflowed its stack, exited 128, and the run passed.
        let out = "[APITEST:u.exe class] class: 930 tests executed (0 marked as todo, 26 failures), 2 skipped.\n\
                   [APITEST-SWEEP] exit u.exe class code=26\n[APITEST-SWEEP] result u.exe class FAIL\n\
                   [APITEST:u.exe dialog] dialog.c:1521: Test failed: A: SNDMSGW\n\
                   [APITEST-SWEEP] exit u.exe dialog code=128\n[APITEST-SWEEP] result u.exe dialog FAIL\n\
                   [APITEST-SWEEP] TIMEOUT u.exe menu (120s) - terminated\n";
        let (bad, _) = grade_crashes("result u.exe edit\n", out);
        assert_eq!(bad, vec!["  u.exe dialog: exit code 128"]);
        let (bad, stale) = grade_crashes("crash u.exe dialog\ncrash u.exe class\n", out);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(stale, vec!["u.exe class"]);
        // Finishing once does not excuse dying in a repeat.
        let twice = format!("{out}[APITEST-SWEEP] exit u.exe class code=128\n");
        assert_eq!(grade_crashes("crash u.exe dialog\n", &twice).0.len(), 1);
        // A crash row is not an item that must pass.
        assert!(grade_ratchet("crash u.exe dialog\n", out, "[APITEST-SWEEP] ").1.is_empty());
    }
    #[test]
    fn a_known_failure_may_not_grow_or_go_empty() {
        let sweep = |item: &str, failed: usize, executed: u32| {
            let fails = format!("[APITEST:{item}] a.c:1: Test failed: x\n").repeat(failed);
            format!(
                "[APITEST-SWEEP] launch {item}\n{fails}[APITEST:{item}] t: {executed} tests \
                 executed (0 marked as todo, 999 failures), 0 skipped.\n\
                 [APITEST-SWEEP] exit {item} code=255\n"
            )
        };
        let list = "result u.exe edit\nlines u.exe input 3\nlines u.exe dce 1-4\nempty u.exe gen\n";
        let ok = |input, dce| {
            sweep("u.exe input", input, 50) + &sweep("u.exe dce", dce, 9)
                + &sweep("u.exe gen", 0, 0) + &sweep("u.exe edit", 0, 7)
        };
        // The same count, whatever the summary's own figure says.
        assert_eq!(grade_lines(list, &ok(3, 1)), (vec![], vec![]));
        let (_, bad) = grade_lines(list, &ok(4, 1));
        assert_eq!(bad, vec!["  u.exe input: 4 failed lines, 3 allowed"]);
        // Fewer, and more within a range, are reported and pass.
        let (notes, bad) = grade_lines(list, &ok(2, 4));
        assert!(bad.is_empty() && notes.len() == 2, "{notes:?} {bad:?}");
        assert!(notes[0].contains("within its 1-4") && notes[1].contains("better than 3"));
        assert_eq!(grade_lines(list, &ok(3, 5)).1.len(), 1);
        // From failing to empty, a subtest with no row that fails, and one that never ran.
        let gone = ok(3, 1).replace(&sweep("u.exe input", 3, 50), &sweep("u.exe input", 0, 0));
        assert_eq!(grade_lines(list, &gone).1, vec!["  u.exe input: ran 0 tests, and has no `empty` row"]);
        assert_eq!(grade_lines(list, &(ok(3, 1) + &sweep("u.exe new", 1, 5))).1.len(), 1);
        let never = ok(3, 1).replace(&sweep("u.exe dce", 1, 9), "");
        assert_eq!(grade_lines(list, &never).1, vec!["  u.exe dce: has a `lines` row but never ran"]);
        // A repeat of the sweep is graded run by run, not summed.
        assert!(grade_lines(list, &(ok(3, 1) + &ok(3, 1))).1.is_empty());
        // Lists without `lines` rows, as appstorm32's, are not graded here; a bad row is an error.
        assert_eq!(grade_lines("app notepad\n", &ok(9, 9)), (vec![], vec![]));
        assert_eq!(grade_lines("lines u.exe input many\n", "").1.len(), 1);
        // These rows are not items that must pass, and an empty subtest's PASS is not a win.
        let pass = "[APITEST-SWEEP] result u.exe gen PASS\n";
        let (report, bad) = grade_ratchet("lines u.exe input 3\nempty u.exe gen\n", pass, "[APITEST-SWEEP] ");
        assert!(bad.is_empty() && report.ends_with("none"), "{report}");
    }
    #[test]
    fn only_a_fault_the_roadmap_names_gets_the_lane_repeated() {
        let sweep = |checks: &[&str]| {
            let fails: String =
                checks.iter().map(|c| format!("[APITEST:o.exe main] {c}: Test failed: x\n")).collect();
            fails + "[APITEST:o.exe main] main: 90 tests executed (0 marked as todo, 1 failures), 0 \
                     skipped.\n[APITEST-SWEEP] exit o.exe main code=1\n"
        };
        let bare = "lines o.exe main 1\nrepeat o.exe main main.c:1074 The focus comes later\n";
        let list = &format!("{bare}steady o.exe main main.c:1\n");
        let worse = |checks: &[&str]| grade_lines(list, &sweep(checks)).1;
        // pytest's output for a payload that got worse in these ways.
        let pytest = |worse: &[String], failed: usize| {
            format!(
                "E               AssertionError: --payload p: {} subtest(s) got worse than /w/r.txt:\n{}\n\
                 \nx.py:120: AssertionError\n{failed} failed, 3 skipped in 424.34s (0:07:04)\n",
                worse.len(),
                worse.iter().map(|w| format!("E               {w}")).collect::<Vec<_>>().join("\n")
            )
        };
        assert!(worse(&["main.c:1"]).is_empty());
        let known = worse(&["main.c:1", "main.c:1074"]);
        assert_eq!(
            known,
            ["  o.exe main: 2 failed lines, 1 allowed; only known: main.c:1074 (The focus comes later)"]
        );
        assert!(only_known_faults(&pytest(&known, 1)));
        // Another line beside it, another line alone, and the same check twice.
        for other in [
            &["main.c:1", "main.c:1074", "main.c:9"][..],
            &["main.c:1", "main.c:9"],
            &["main.c:1", "main.c:1074", "main.c:1074"],
            // As many lines as with the known one alone, but an old one is gone and a new one came.
            &["main.c:1074", "main.c:9"],
        ] {
            let other = worse(other);
            assert!(other.len() == 1 && other[0].contains("; new: ") && !other[0].contains(ONLY_KNOWN), "{other:?}");
            assert!(!only_known_faults(&pytest(&other, 1)));
            assert!(!only_known_faults(&pytest(&[known.clone(), other].concat(), 1)));
        }
        // Without the other checks' names nobody can say that nothing else is new.
        let unsure = grade_lines(bare, &sweep(&["main.c:1", "main.c:1074"])).1;
        assert!(unsure.len() == 1 && !unsure[0].contains(ONLY_KNOWN));
        // A swap is worse though the count is as it was; an old one that is gone is only noted.
        assert_eq!(
            worse(&["main.c:9"]),
            ["  o.exe main: 1 failed lines, 1 allowed; new: main.c:9; no longer failing: main.c:1; if the change is right, update its `steady` row"]
        );
        let (notes, bad) = grade_lines(list, &sweep(&[]));
        assert!(bad.is_empty() && notes.iter().any(|n| n.ends_with("`steady` row: main.c:1")), "{notes:?}");
        // The known one in the place of an old one is still only the known one.
        assert!(only_known_faults(&pytest(&worse(&["main.c:1074"]), 1)));
        // Something else in the run failed as well, or pytest's own output is cut off.
        assert!(!only_known_faults(&pytest(&known, 2)));
        assert!(!only_known_faults(&(pytest(&known, 1).replace(" in 424", ", 1 error in 424"))));
        assert!(!only_known_faults(pytest(&known, 1).split_once("1 failed").unwrap().0));
        // A row has to name an open entry.
        let open = without_stale_repeats(list, "## Known\n- **The focus comes later (OPEN)**\n");
        assert!(open.1.is_empty() && open.0 == list.trim_end());
        let (rest, stale) = without_stale_repeats(list, "## Known\n- **Another**\n");
        assert!(stale.len() == 1 && !rest.contains("repeat"));
        for bad in ["repeat o.exe main main.c:7\n", "repeat o.exe main The title\n", "repeat main.c:7 T\n", "steady o.exe main x\n", "steady o.exe main a.c:1*x\n", "steady a.c:1\n"] {
            assert_eq!(grade_lines(&format!("{list}{bad}"), &sweep(&["main.c:1"])).1.len(), 1, "{bad}");
        }
    }
    /// oleacc `main` in two real gates: green in 20270101-125753-Er5zdk, and with the known check in
    /// 20270101-161445-ifip3c, in the order of their logs.
    #[test]
    fn the_known_check_of_a_real_run_is_told_from_a_new_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = std::fs::read_to_string(root.join("tools/payloads/wow64winetest/ratchet-amd64.txt")).unwrap();
        let own: Vec<&str> = list.lines().filter(|l| l.contains(" oleacc_winetest.exe main ") && !l.starts_with("ran ")).collect();
        let own = own.join("\n");
        let run = |lines: &[u32]| {
            let fails: String = lines.iter().map(|n| format!("[APITEST:oleacc_winetest.exe main] main.c:{n}: Test failed: x\n")).collect();
            grade_lines(&own, &(fails + "[APITEST:oleacc_winetest.exe main] main: 1289 tests executed (17 marked as todo, 3 failures), 0 skipped.\n[APITEST-SWEEP] exit oleacc_winetest.exe main code=3\n"))
        };
        let green = [624, 657, 787, 844, 867, 875, 883, 891, 898, 1210, 1211, 1212, 1227, 1228, 1229, 1245, 1246, 1247, 1322];
        assert!(run(&green).1.is_empty());
        let red = [&green[..9], &[1074], &green[9..]].concat();
        let worse = run(&red).1;
        assert!(worse.len() == 1 && worse[0].contains("20 failed lines, 19 allowed; only known: main.c:1074 ("), "{worse:?}");
        // The same with one old line gone and a new one in its place.
        let swapped: Vec<u32> = red.iter().map(|n| if *n == 1322 { 1300 } else { *n }).collect();
        let worse = run(&swapped).1;
        assert!(worse.len() == 1 && !worse[0].contains(ONLY_KNOWN), "{worse:?}");
        assert!(worse[0].contains("new: main.c:1074, main.c:1300; no longer failing: main.c:1322"), "{worse:?}");
        // And without the known one: 19 lines as before, one of them new.
        let quiet: Vec<u32> = swapped.iter().copied().filter(|n| *n != 1074).collect();
        let worse = run(&quiet).1;
        assert!(worse.len() == 1 && worse[0].contains("19 failed lines, 19 allowed; new: main.c:1300; no longer"), "{worse:?}");
    }
    /// The rows about known failures were once looked for as items, and "never reported".
    #[test]
    fn rows_about_known_failures_are_no_items_to_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = std::fs::read_to_string(root.join("tools/payloads/wow64winetest/ratchet-amd64.txt")).unwrap();
        assert!(["repeat ", "steady "].iter().all(|w| list.lines().any(|l| l.starts_with(w))));
        let missing = grade_ratchet(&list, "", "[APITEST-SWEEP] ").1;
        assert!(!missing.is_empty());
        for m in &missing {
            assert!(m.starts_with("  result "), "{m}");
        }
    }
    #[test]
    fn every_repeat_row_names_an_open_roadmap_entry() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let registry = crate::first_attempt::registry(&root);
        let mut rows = 0;
        for dir in std::fs::read_dir(root.join("tools/payloads")).unwrap().flatten() {
            for file in std::fs::read_dir(dir.path()).into_iter().flatten().flatten() {
                if !file.file_name().to_string_lossy().starts_with("ratchet-") {
                    continue;
                }
                let list = std::fs::read_to_string(file.path()).unwrap();
                let (_, stale) = without_stale_repeats(&list, &registry);
                assert!(stale.is_empty(), "{}: closed or renamed, take the row out: {stale:?}", file.path().display());
                for (item, ..) in list.lines().filter_map(|l| repeat_row(l.strip_prefix("repeat ")?)) {
                    rows += 1;
                    let steady: u64 = list
                        .lines()
                        .filter_map(|l| steady_row(l.strip_prefix("steady ")?))
                        .filter(|(i, _)| *i == item)
                        .flat_map(|(_, checks)| checks)
                        .map(|(_, n)| n)
                        .sum();
                    assert!(list.contains(&format!("\nlines {item} {steady}\n")), "{item}: its `steady` rows have {steady} lines");
                }
            }
        }
        // Without rows the loop proves nothing; drop this line with the last of them.
        assert!(rows > 0);
    }
    #[test]
    fn a_check_that_may_fail_is_not_counted_up_to_its_own_limit() {
        let sweep = |checks: &[&str]| {
            let fails: String =
                checks.iter().map(|c| format!("[APITEST:u.exe msg] {c}: Test failed: x\n")).collect();
            fails + "[APITEST:u.exe msg] msg: 90 tests executed (0 marked as todo, 1 failures), 0 \
                     skipped.\n[APITEST-SWEEP] exit u.exe msg code=1\n"
        };
        let list = "lines u.exe msg 1\nmay u.exe msg msg.c:20 2\n";
        let steady = sweep(&["msg.c:10"]);
        let shaky = sweep(&["msg.c:10", "msg.c:20", "msg.c:7: msg.c:20"]);
        assert_eq!(grade_lines(list, &steady), (vec![], vec![]));
        // The second one has another thread's line in front. Each run has the whole allowance.
        assert_eq!(grade_lines(list, &(shaky.clone() + &shaky)), (vec![], vec![]));
        // And here between the check's own and the message.
        assert_eq!(grade_lines(list, &sweep(&["msg.c:10", "msg.c:20: msg.c:7"])), (vec![], vec![]));
        // One more than allowed of that check, and any other check, count.
        for extra in ["msg.c:20", "msg.c:21", "msg.c:120"] {
            let out = sweep(&["msg.c:10", "msg.c:20", "msg.c:20", extra]);
            assert_eq!(grade_lines(list, &out).1, vec!["  u.exe msg: 2 failed lines, 1 allowed"]);
        }
        for bad in ["may u.exe msg msg.c:20 x\n", "may u.exe msg 20 1\n", "may u.exe win win.c:1 1\n"] {
            assert_eq!(grade_lines(&format!("lines u.exe msg 1\n{bad}"), &steady).1.len(), 1, "{bad}");
        }
        let pass = "[APITEST-SWEEP] result u.exe msg FAIL\n";
        assert!(grade_ratchet(list, pass, "[APITEST-SWEEP] ").1.is_empty(), "not items that must pass");
    }
    #[test]
    fn a_failure_wine_expects_counts_and_is_noted() {
        let out = "[APITEST:u.exe msg] msg.c:10: Test failed: x\n\
                   [APITEST:u.exe msg] msg.c:11: Test failed: (todo in Wine) ctx: x\n\
                   [APITEST:u.exe msg] msg.c:20: Test failed: (todo in Wine) x\n\
                   [APITEST:u.exe msg] msg: 90 tests executed (0 marked as todo, 3 failures), 0 skipped.\n\
                   [APITEST-SWEEP] exit u.exe msg code=3\n";
        let note = "  u.exe msg: 2 failed lines, 1 of them todo in Wine".to_string();
        let list = "lines u.exe msg 2\nmay u.exe msg msg.c:20 1\n";
        assert_eq!(grade_lines(list, out), (vec![note], vec![]));
        let (_, bad) = grade_lines("lines u.exe msg 2\n", out);
        assert_eq!(bad, vec!["  u.exe msg: 3 failed lines, 2 allowed"]);
    }
    #[test]
    fn a_subtest_may_not_quietly_run_fewer_tests() {
        let sweep = |item: &str, executed: u32| {
            format!(
                "[APITEST:{item}] t: {executed} tests executed (0 marked as todo, 0 failures), 0 \
                 skipped.\n[APITEST-SWEEP] exit {item} code=0\n"
            )
        };
        let list = "result u.exe dialog\nran u.exe dialog 1063\n";
        assert_eq!(grade_lines(list, &sweep("u.exe dialog", 1063)), (vec![], vec![]));
        let (notes, bad) = grade_lines(list, &sweep("u.exe dialog", 1062));
        assert!(notes.is_empty());
        assert_eq!(bad, vec!["  u.exe dialog: ran 1062 tests, at least 1063 expected"]);
        // More is fine, and worth a note once it is a lot more.
        assert_eq!(grade_lines(list, &sweep("u.exe dialog", 1070)), (vec![], vec![]));
        let (notes, bad) = grade_lines(list, &sweep("u.exe dialog", 2072));
        assert!(bad.is_empty() && notes.len() == 1 && notes[0].contains("raise its `ran` row"), "{notes:?}");
        assert_eq!(grade_lines(list, "").1, vec!["  u.exe dialog: has a `ran` row but never ran"]);
        // A child's own, smaller summary does not count against the subtest.
        let child = "[APITEST:u.exe dialog] t: 4 tests executed (0 marked as todo, 0 failures), 0 skipped.\n";
        assert!(grade_lines(list, &(child.to_owned() + &sweep("u.exe dialog", 1063))).1.is_empty());
        // Wine counts a child's failure as one more test. Fixing one is no missing check, and
        // more of them do not hide one.
        let scroll = "ran u.exe scroll 235\n";
        let with = |children: &str, executed| {
            let lines: String =
                children.lines().map(|l| format!("[APITEST:u.exe scroll] t: {l}\n")).collect();
            grade_lines(scroll, &(lines + &sweep("u.exe scroll", executed))).1
        };
        assert!(with("2 failures in child process", 237).is_empty());
        assert!(with("1 failures in child process", 236).is_empty());
        assert!(with("", 235).is_empty());
        assert!(with("exception 0xc0000005 in child process", 236).is_empty());
        let short = vec!["  u.exe scroll: ran 234 tests, at least 235 expected"];
        assert_eq!(with("", 234), short);
        assert_eq!(with("2 failures in child process\n1 failures in child process", 237), short);
        assert_eq!(grade_lines("ran u.exe dialog lots\n", "").1.len(), 1);
        assert_eq!(grade_lines("ran u.exe a 1\nran u.exe a 2\n", &sweep("u.exe a", 2)).1.len(), 1);
        let pass = "[APITEST-SWEEP] result u.exe dialog PASS\n";
        let (report, bad) = grade_ratchet(list, pass, "[APITEST-SWEEP] ");
        assert!(bad.is_empty() && report.ends_with("none"), "{report}");
    }
    #[test]
    fn a_payload_booted_with_others_waits_for_their_runs_too() {
        let spec = json!({"test":{"launch_marker":"[LATE] done","launch_drain_secs":5.}});
        // The marker comes after 8 s of another payload's output: past its own 5 s.
        let mut chunks = vec!["[OTHER] working\n"; 8];
        chunks.push("[LATE] done\n");
        let run = |cobooted: f64| {
            let mut host = Script::new(1., &chunks);
            let a = json!({"spec":spec,"arch":"amd64","name":"late","boot_output":"",
                           "artifact_dir":"/nonexistent","callback_clock":true,
                           "cobooted_drain_secs":cobooted});
            launch(Path::new("."), &mut host, &a)
        };
        assert!(run(0.).is_err(), "alone, its own budget runs out first");
        assert_eq!(run(30.).unwrap()["status"], "pass");
    }
    #[test]
    fn a_payload_gets_its_device_input_once_when_it_says_it_is_ready() {
        let spec = json!({"test":{"launch_marker":"[RAW] done","launch_drain_secs":30.,"drive_on":{
            "marker":"[RAW] ready","steps":[{"move":[7,-3]},{"click":"left"}]}}});
        let sent = |chunks: &[&str]| {
            let mut host = Script::new(1., chunks);
            let a = json!({"spec":spec,"arch":"amd64","name":"raw","boot_output":"",
                           "artifact_dir":"/nonexistent","callback_clock":true});
            launch(Path::new("."), &mut host, &a).unwrap();
            let events = host.calls.iter().filter(|(op, _)| op == "payload_qmp");
            events.map(|(_, a)| a["arguments"]["events"].clone()).collect::<Vec<_>>()
        };
        let events = sent(&["[RAW] ready\n", "[RAW] working\n", "[RAW] done\n"]);
        assert_eq!(events.len(), 3, "one movement, button down, button up: {events:?}");
        assert_eq!(events[0][0]["data"], json!({"axis":"x","value":7}));
        assert_eq!(events[0][1]["data"], json!({"axis":"y","value":-3}));
        assert_eq!(events[2][0]["data"], json!({"button":"left","down":false}));
        assert!(sent(&["[RAW] done\n"]).is_empty(), "never ready, never driven");
    }
    #[test]
    fn a_picture_asked_for_during_the_boot_wait_is_named_late() {
        let spec = json!({"test":{"launch_marker":"[X] done","launch_drain_secs":30.,"shot_prefix":"[X] shot "}});
        let mut host = Script::new(1., &["[X] shot b\n", "[X] done\n"]);
        let a = json!({"spec":spec,"arch":"arm64","name":"x","boot_output":"[X] shot a\n",
                       "artifact_dir":"/nonexistent","callback_clock":true});
        launch(Path::new("."), &mut host, &a).unwrap();
        let shots = host
            .calls
            .iter()
            .filter(|(op, _)| op == "payload_screendump");
        let names: Vec<_> = shots
            .map(|(_, a)| s(a, "path").rsplit('/').next().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["shot-01-a-late.ppm", "shot-02-b.ppm"]);

        // Taken by the VM during its settle: it isn't taken again, and it isn't late.
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("shot-01-a.ppm"), b"P6\n1 1\n255\nabc").unwrap();
        let mut host = Script::new(1., &["[X] done\n"]);
        let mut a = a;
        a["artifact_dir"] = json!(dir.path());
        launch(Path::new("."), &mut host, &a).unwrap();
        assert!(host.calls.iter().all(|(op, _)| op != "payload_screendump"));
        assert!(dir.path().join("shot-01-a.png").is_file());
    }
    #[test]
    fn a_payload_that_stops_progressing_fails_fast_though_the_guest_keeps_talking() {
        // The 20261218-022528 shape: app lines, then the launcher wedges while kernel noise
        // continues, so a silence check never fires and only the 2 h budget ended it.
        let spec = json!({"test":{"launch_marker":"[APPSTORM] done","launch_drain_secs":7200.,
                                  "progress_stall_secs":5.}});
        let run = |chunks: &[&str]| {
            let mut host = Script::new(1., chunks);
            let a = json!({"spec":spec,"arch":"amd64","name":"appstorm32","boot_output":"",
                           "artifact_dir":"/nonexistent","callback_clock":true});
            (launch(Path::new("."), &mut host, &a), host.reads)
        };
        let mut wedged = vec![
            "[APPSTORM] app notepad PASS\n",
            "[APPSTORM] app msconfig FAIL\n",
        ];
        wedged.extend(["LDR: GetProcAddress miss msvcrt.dll!x\n"; 40]);
        let (r, reads) = run(&wedged);
        let e = r.unwrap_err().message;
        assert!(e.contains("PAYLOAD_STALL") && e.contains("msconfig"), "{e}");
        assert!(
            reads <= 2 + 5 + 1,
            "stalled out after {reads} reads, not ~5 s"
        );
        // Progress lines spaced under the window keep it alive through the noise.
        let mut alive = vec![];
        for _ in 0..6 {
            alive.extend(["[APPSTORM] app x PASS\n", "noise\n", "noise\n", "noise\n"]);
        }
        alive.push("[APPSTORM] done VERDICT=PASS\n");
        assert_eq!(run(&alive).0.unwrap()["status"], "pass");
    }
    #[test]
    fn a_bugcheck_after_the_pass_marker_fails_the_payload() {
        let spec = json!({"test":{"launch_marker":"[CANCELSTORM] done","pass_marker":"VERDICT=PASS"}});
        let run = |chunks: &[&str], boot: &str| {
            let mut host = Script::new(1., chunks);
            let a = json!({"spec":spec,"arch":"amd64","name":"cancelstorm","boot_output":boot,
                           "artifact_dir":"/nonexistent","callback_clock":true});
            (launch(Path::new("."), &mut host, &a), host.reads)
        };
        // The 20261204-094748-GCiAzk shape: PASS, a few lines, then the exit-time bugcheck.
        let (r, _) = run(
            &["[CANCELSTORM] done VERDICT=PASS (0 failure(s))\n", "afd: close\n", "",
              "*** BUGCHECK: 0x00000044 (0xfffffa800c9b8520)\n"],
            "",
        );
        let e = r.unwrap_err().message;
        assert!(e.contains("0x00000044") && e.contains("AFTER"), "{e}");
        // Already in the boot output: no read is needed to see it.
        let (r, _) = run(&[], "[CANCELSTORM] done VERDICT=PASS\n*** BUGCHECK: 0x44\n");
        assert!(r.is_err());
        // A clean exit still passes, after lingering only until the guest goes quiet.
        let (r, reads) = run(&["[CANCELSTORM] done VERDICT=PASS\n", "bye\n"], "");
        assert_eq!(r.unwrap()["status"], "pass");
        assert!(reads <= 2 + 5 + 1, "lingered {reads} reads past a quiet guest");
    }
    #[test]
    fn input_order_and_fail_loud_unknown_verbs() {
        let mut host = Script::new(1., &[]);
        drive(
            &mut host,
            &json!([{"keys":["esc","ret"],"gap":0.7},{"wait":2.}]),
        )
        .unwrap();
        let events: Vec<_> = host
            .calls
            .iter()
            .filter(|(op, _)| op == "payload_qmp")
            .map(|(_, a)| a["arguments"]["events"][0]["data"].clone())
            .collect();
        assert_eq!(events.len(), 4);
        assert_eq!(events[0]["key"]["data"], "esc");
        assert_eq!(events[0]["down"], true);
        assert_eq!(events[1]["down"], false);
        let before = host.calls.len();
        drive(&mut host, &json!([{"keys":["ctrl+esc"],"gap":0.1}])).unwrap();
        let events: Vec<_> = host.calls[before..]
            .iter()
            .filter(|(op, _)| op == "payload_qmp")
            .map(|(_, a)| a["arguments"]["events"][0]["data"].clone())
            .map(|d| (d["key"]["data"].as_str().unwrap().to_owned(), d["down"] == true))
            .collect();
        let want = [("ctrl", true), ("esc", true), ("esc", false), ("ctrl", false)];
        assert_eq!(events, want.map(|(k, down)| (k.to_owned(), down)));
        assert!(drive(&mut host, &json!([{"keys":["ctrl+"]}])).is_err());
        assert!(drive(&mut host, &json!([{"mystery":1}])).is_err());
        assert!(drive(&mut host, &json!([{"wait":-1}])).is_err());
    }
    #[test]
    fn delta_uses_luma_noise_threshold_and_exact_dimensions() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a.ppm");
        let b = tmp.path().join("b.ppm");
        fs::write(&a, b"P6\n3 1\n255\n\0\0\0\0\0\0\0\0\0").unwrap();
        fs::write(&b, b"P6\n3 1\n255\n\x08\x08\x08\x09\x09\x09\0\0\x10").unwrap();
        assert_eq!(pixel_delta(&a, &b).unwrap(), 1. / 3.);
        fs::write(&b, b"P6\n1 1\n255\n\0\0\0").unwrap();
        assert!(pixel_delta(&a, &b).is_err());
    }
    #[test]
    fn survival_and_missing_network_contract_are_required() {
        let mut host = Script::new(1., &[]);
        assert!(require_net(&json!({"net":true}), "arm64", "httpd").is_err());
        assert!(require_net(&json!({"net":true}), "arm64-net", "httpd").is_ok());
        survives(&mut host).unwrap();
    }
}
