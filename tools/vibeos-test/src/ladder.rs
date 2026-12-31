//! Media-scoped WoW64 ladder and Wine-subtest verdicts. UNKNOWN media stays unknown.
use crate::verdict::{args, py_lines, re, string};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};
pub const PROGRAM_DONE: &str = "[WINLOGON] graded program complete";
pub const TIMEOUT_SECONDS: f64 = 420.0;
pub const OPTIONAL_EXTRA_SECONDS: f64 = 360.0;
pub const WINETEST_EXTRA_SECONDS: f64 = 200.0;
const BUILDER: &str = "tools/fex/build-hello-compute.sh";
const PREREQ: &str = "build-i386/dll/win32/kernel32/CMakeFiles/libkernel32.dir/libkernel32.a";
const PREREQ64: &str = "build-amd64/dll/win32/kernel32/CMakeFiles/libkernel32.dir/libkernel32.a";
const TOOLCHAIN: &str = ".build-tools/llvm-mingw/bin/i686-w64-mingw32-clang";
const REQUIRED: &[&str] = &[
    "hello32",
    "gui32",
    "win32",
    "file32",
    "async32",
    "marshal32",
    "thread32",
    "fault32",
    "selfmod32",
    "reg32",
    "spawn32",
    "apc32",
    "hello64",
];
const STAGED: &[&str] = &[
    "gui64",
    "win64",
    "file64",
    "async64",
    "marshal64",
    "fault64",
    "thread64",
    "selfmod64",
    "reg64",
    "spawn64",
    "apc64",
];
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub ladder: Vec<(String, u64)>,
    pub optional: Vec<(String, u64)>,
    pub diagnostic: Vec<(String, u64)>,
    pub staged_ladder: Vec<(String, u64)>,
    #[serde(default)]
    pub also_accepted: BTreeMap<String, BTreeSet<u64>>,
    pub guest_source: BTreeMap<String, String>,
    #[serde(default)]
    pub guest_helpers: BTreeMap<String, Vec<String>>,
    pub optional_source: Vec<(String, (String, Vec<String>))>,
    pub guest_builder: String,
    pub guest_prereq: String,
    pub guest_prereq_x64: String,
    pub guest_toolchain: String,
}
impl Default for Config {
    fn default() -> Self {
        let sources = [
            ("hello32", "Hello32.c"),
            ("gui32", "Gui32.c"),
            ("win32", "Win32App.c"),
            ("file32", "File32.c"),
            ("async32", "Async32.c"),
            ("marshal32", "Marshal32.c"),
            ("thread32", "Thread32.c"),
            ("fault32", "Fault32.c"),
            ("selfmod32", "Selfmod32.c"),
            ("reg32", "Reg32.c"),
            ("spawn32", "Spawn32.c"),
            ("apc32", "Apc64.c"),
            ("hello64", "Hello64.c"),
            ("gui64", "Gui32.c"),
            ("win64", "Win32App.c"),
            ("file64", "File32.c"),
            ("async64", "Async32.c"),
            ("marshal64", "Marshal32.c"),
            ("thread64", "Thread32.c"),
            ("fault64", "Fault32.c"),
            ("selfmod64", "Selfmod32.c"),
            ("reg64", "Reg32.c"),
            ("spawn64", "Spawn32.c"),
            ("apc64", "Apc64.c"),
        ];
        Self {
            ladder: REQUIRED.iter().map(|n| (n.to_string(), 0x600d)).collect(),
            optional: vec![("sqlite32".into(), 0x600d), ("lua32".into(), 0x600d)],
            diagnostic: Vec::new(),
            staged_ladder: STAGED.iter().map(|n| (n.to_string(), 0x600d)).collect(),
            also_accepted: BTreeMap::new(),
            guest_source: sources
                .iter()
                .map(|(g, p)| (g.to_string(), format!("tools/fex/hello-compute/{p}")))
                .collect(),
            guest_helpers: [(
                "spawn64".into(),
                vec!["tools/fex/hello-compute/XInject.c".into()],
            )]
            .into_iter()
            .collect(),
            optional_source: vec![
                (
                    "lua32".into(),
                    (
                        "tools/stress/lua/lua32.exe".into(),
                        vec![
                            "tools/stress/lua/Lua32.c".into(),
                            "tools/stress/lua/build.sh".into(),
                        ],
                    ),
                ),
                (
                    "sqlite32".into(),
                    (
                        "tools/stress/sqlite/sqlite32.exe".into(),
                        vec![
                            "tools/stress/sqlite/Sqlite32.c".into(),
                            "tools/stress/sqlite/build.sh".into(),
                        ],
                    ),
                ),
            ],
            guest_builder: BUILDER.into(),
            guest_prereq: PREREQ.into(),
            guest_prereq_x64: PREREQ64.into(),
            guest_toolchain: TOOLCHAIN.into(),
        }
    }
}
pub fn constants() -> Value {
    let c = Config::default();
    json!({"timeout_seconds":TIMEOUT_SECONDS,"optional_extra_seconds":OPTIONAL_EXTRA_SECONDS,"winetest_extra_seconds":WINETEST_EXTRA_SECONDS,"program_done":PROGRAM_DONE,"drain_floor_env":"VIBEOS_LADDER_DRAIN_FLOOR","staged_dir":"syswow64","x64_staged_dir":"system32","cpu_layers":["wow64cpu.dll","libwow64fex.dll"],"config":c})
}
pub fn verdict_ok(c: &Config, guest: &str, got: u64, want: u64) -> bool {
    got == want || c.also_accepted.get(guest).is_some_and(|s| s.contains(&got))
}
pub fn staged_guests(c: &Config) -> Vec<String> {
    c.ladder.iter().map(|(g, _)| g.clone()).collect()
}
pub fn markers(c: &Config) -> Vec<String> {
    c.ladder
        .iter()
        .map(|(g, _)| format!("{g}.exe exit = "))
        .collect()
}
/// Serial lines interleave under `-smp`: another CPU's output lands in the middle of
/// winlogon's DbgPrint, so `[WINLOGON] hello64.exe exit = 0x600d` arrived as
/// `[WINLOGON] he[IRQL-CHK] PspCreateProcess-after-InitSecurity ...` and, three lines later,
/// `llo64.exe exit = 0x600d (0x600D = PASS)` -- a passing guest the ladder called "never
/// reported a verdict" (gate S7rfxB, arm64-fex, 2026-12-08). A `[WINLOGON] ` fragment cut off
/// by another `[TAG]` is rejoined with the next line that does not open with `[`, which is its
/// continuation; the interrupting text stays as a line of its own. Every verdict search reads
/// this text, never the raw serial.
pub fn rejoin(text: &str) -> String {
    let cut = re(r"^(.*?)(\[WINLOGON\] [^\[]*?)(\[[A-Z][A-Z0-9_-]*\].*)$");
    let mut out: Vec<String> = Vec::new();
    let mut pending: Option<usize> = None;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(at) = pending {
            if !line.is_empty() && !line.starts_with('[') {
                out[at].push_str(line);
                pending = None;
                continue;
            }
        }
        if let Some(c) = cut.captures(line) {
            out.push(c[2].to_owned());
            pending = Some(out.len() - 1);
            out.push(format!("{}{}", &c[1], &c[3]));
        } else {
            out.push(line.to_owned());
        }
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}
/// `[WINLOGON] <guest>.exe exit = 0x..` per guest, over the rejoined text. A guest whose
/// verdict line is lost anyway falls back to the kernel's own record of the exit:
/// `[PROC-TERM] PID=<n> ExitStatus=0x..` for the PID its `created (PID n)` line names, the
/// first such record after that line (arm64 only; the same status GetExitCodeProcess reads).
pub fn verdicts(text: &str) -> Result<BTreeMap<String, u64>> {
    let text = rejoin(text);
    let mut seen = BTreeMap::new();
    for cap in re(r"\[WINLOGON\] ([A-Za-z0-9_]+)\.exe exit = 0x([0-9a-fA-F]+)").captures_iter(&text)
    {
        let code = u64::from_str_radix(&cap[2], 16)
            .map_err(|_| Error::new("ladder exit code exceeds u64 range"))?;
        seen.insert(cap[1].into(), code);
    }
    let created = re(r"\[WINLOGON\] (?:ARM64: )?([A-Za-z0-9_]+)\.exe [^\n]*?created \(PID (\d+)");
    for c in created.captures_iter(&text) {
        if seen.contains_key(&c[1]) {
            continue;
        }
        // Only this process's lifetime: from its created line up to the next created line
        // naming the same PID. PIDs are reused here (spawn32 and fexprobe saw 704 twice),
        // so a record before the line, or after a later reuse, belongs to another process.
        let after = &text[c.get(0).map_or(0, |m| m.end())..];
        let reuse = re(&format!(r"created \(PID {}\b", &c[2]));
        let after = &after[..reuse.find(after).map_or(after.len(), |m| m.start())];
        let term = re(&format!(
            r"\[PROC-TERM\] PID={} ExitStatus=0x([0-9a-fA-F]+)",
            &c[2]
        ));
        if let Some(t) = term.captures(after) {
            let code = u64::from_str_radix(&t[1], 16)
                .map_err(|_| Error::new("ladder exit code exceeds u64 range"))?;
            seen.insert(c[1].into(), code);
        }
    }
    Ok(seen)
}
pub fn winetests(text: &str) -> Result<BTreeMap<String, u64>> {
    let mut out = BTreeMap::new();
    for c in re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): exit = (\d+) failure").captures_iter(text)
    {
        out.insert(
            c[1].into(),
            c[2].parse()
                .map_err(|_| Error::new("winetest failure count exceeds u64 range"))?,
        );
    }
    Ok(out)
}
pub fn winetests_crashed(text: &str) -> BTreeMap<String, String> {
    re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): CRASHED, exit = (0x[0-9a-fA-F]+)")
        .captures_iter(text)
        .map(|c| (c[1].into(), c[2].into()))
        .collect()
}
/// Subtests that exited 0 and wrote nothing. Every Wine test prints a summary line, so this is a
/// guest that never ran its test, not one with no failures: on one-processor arm64 each guest
/// ended with status 0 before its first instruction.
pub fn winetests_silent(text: &str) -> BTreeSet<String> {
    re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): exit = 0 failure\(s\), 0 bytes")
        .captures_iter(text)
        .map(|c| c[1].into())
        .collect()
}
pub fn winetests_timed_out(text: &str) -> Vec<String> {
    re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): TIMED OUT,")
        .captures_iter(text)
        .map(|c| c[1].into())
        .collect()
}
/// Subtests winlogon declined to run because the boot is a kmtest conformance boot (its
/// sweep grades timing-sensitive kernel tests; winlogon.rs TryStartWow64Winetest). Printed
/// per subtest, and only when the media carries the sweep's list, so it is evidence, not a
/// guess: a subtest without this line that never reports is still a miss.
pub fn winetests_skipped(text: &str) -> BTreeSet<String> {
    re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): skipped - kmtest conformance boot")
        .captures_iter(text)
        .map(|c| c[1].into())
        .collect()
}
pub fn winetests_lost(text: &str) -> Result<Vec<String>> {
    let mut done: BTreeSet<_> = winetests(text)?.into_keys().collect();
    done.extend(winetests_crashed(text).into_keys());
    done.extend(winetests_timed_out(text));
    Ok(re(r"\[WT\] ([A-Za-z0-9_/]+:[A-Za-z0-9_]+): started ")
        .captures_iter(text)
        .map(|c| c[1].to_owned())
        .filter(|n| !done.contains(n))
        .collect())
}
/// The committed WoW64 winetest baseline: `<suite>:<subtest> <failures>` rows, `#` comments.
pub const WINETEST_BASELINE: &str = "wow64-winetest.txt";
/// The Wine oracle under WoW64, graded as a ratchet (the conformance pattern): every subtest in
/// the baseline must report, and with no more failures than it records. A crash, a timeout, a
/// subtest that never reports, or a count above the baseline is a regression; a count below it
/// is a win to record. Subtests the baseline does not list (a sweep boot) are only reported.
pub fn grade_winetests(baseline: &str, text: &str) -> Result<(String, Vec<String>)> {
    let got = winetests(text)?;
    let crashed = winetests_crashed(text);
    let timed_out = winetests_timed_out(text);
    let skipped = winetests_skipped(text);
    let silent = winetests_silent(text);
    let (mut report, mut bad, mut wins, mut idle) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (n, line) in baseline.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (name, want) = line
            .split_once(char::is_whitespace)
            .and_then(|(k, v)| Some((k, v.trim().parse::<u64>().ok()?)))
            .ok_or_else(|| {
                Error::new(format!(
                    "{WINETEST_BASELINE}:{}: want `<suite>:<subtest> <failures>`, got {line:?}",
                    n + 1
                ))
            })?;
        match got.get(name) {
            Some(_) if silent.contains(name) => {
                bad.push(format!("{name}: exited 0 and printed nothing, so its test never ran"))
            }
            Some(&have) if have > want => {
                bad.push(format!("{name}: {have} failure(s), baseline {want}"))
            }
            Some(&have) if have < want => wins.push(format!(
                "{name}: {have} failure(s), baseline {want}: lower the baseline"
            )),
            Some(_) => report.push(format!("{name}={want}")),
            None if crashed.contains_key(name) => {
                bad.push(format!("{name}: CRASHED, exit = {}", crashed[name]))
            }
            None if timed_out.iter().any(|t| t == name) => bad.push(format!("{name}: TIMED OUT")),
            None if skipped.contains(name) => idle.push(name.to_string()),
            None => bad.push(format!(
                "{name}: never reported (not run, or the guest died first)"
            )),
        }
    }
    let listed: BTreeSet<&str> = baseline
        .lines()
        .filter_map(|l| l.split('#').next()?.split_whitespace().next())
        .collect();
    let extra: Vec<String> = got
        .iter()
        .filter(|(k, _)| !listed.contains(k.as_str()))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let mut out = format!("winetest baseline: {} held", report.len());
    if !idle.is_empty() {
        out.push_str(&format!(
            "; not applicable (kmtest conformance boot, winlogon skips the winetest): {}",
            idle.join(", ")
        ));
    }
    if !wins.is_empty() {
        out.push_str(&format!("; WINS: {}", wins.join("; ")));
    }
    if !extra.is_empty() {
        out.push_str(&format!("; not in the baseline: {}", extra.join(", ")));
    }
    Ok((out, bad))
}
/// `grade_winetests` for a boot: null when there is nothing to grade (no baseline for this
/// machine, or media without `user32_winetest.exe` in syswow64, as every lane whose i386 tree
/// was built without `--winetests user32` has), else `{"summary"}` or a LADDER_FAIL whose
/// salient names the regressed subtests. `required` (the gate) makes the missing exe a
/// failure: it builds only where GNU windres is installed, and skips itself quietly elsewhere.
pub fn winetest_check(
    repo: &Path,
    arch: &str,
    media: Option<&str>,
    text: &str,
    required: bool,
) -> Result<Value> {
    // The harness's arch carries the firmware (amd64-uefi); the baseline is per machine.
    let machine = arch.split('-').next().unwrap_or(arch);
    let path = repo.join(format!(
        "tools/conformance-baseline/{machine}/{WINETEST_BASELINE}"
    ));
    let Ok(baseline) = fs::read_to_string(&path) else {
        return Ok(Value::Null);
    };
    let exe: BTreeSet<String> = ["user32_winetest.exe".to_string()].into_iter().collect();
    if !read_media(repo, arch, "syswow64", &exe, media).is_some_and(|s| !s.is_empty()) {
        if required {
            return Ok(json!({"classification":"LADDER_FAIL","salient":[
                "user32_winetest.exe is not in the media's syswow64, so the WoW64 winetests did not run",
                format!("build it into the i386 test tree with `./vibeos-cli build --arch i386 --test-tree --winetests {}` (needs GNU windres: binutils-mingw-w64), then rebuild amd64", crate::gate_child::wow64_suites(repo).unwrap_or_else(|_| "user32".into())),
                format!("baseline: {}", path.display()),
            ]}));
        }
        return Ok(Value::Null);
    }
    let (summary, bad) = grade_winetests(&baseline, text)?;
    if bad.is_empty() {
        return Ok(json!({"summary": summary}));
    }
    let mut salient = bad;
    salient.push(format!("baseline: {}", path.display()));
    Ok(json!({"classification":"LADDER_FAIL","salient":salient,"summary":summary}))
}
pub fn sweeps_unfinished(text: &str) -> Vec<String> {
    let done: BTreeSet<_> =
        re(r"\[WT\] ([A-Za-z0-9_/]+): (?:sweep complete|--list produced no subtest)")
            .captures_iter(text)
            .map(|c| c[1].to_owned())
            .collect();
    re(r"\[WT\] ([A-Za-z0-9_/]+):--list: started ")
        .captures_iter(text)
        .map(|c| c[1].to_owned())
        .filter(|s| !done.contains(s))
        .collect()
}
pub fn optional_in_flight(c: &Config, text: &str) -> Vec<String> {
    let seen = verdicts(text).unwrap_or_default();
    c.optional
        .iter()
        .filter(|(g, _)| text.contains(&format!("{g}.exe (")) && !seen.contains_key(g.as_str()))
        .map(|(g, _)| g.clone())
        .collect()
}
pub fn watch_complete(
    c: &Config,
    text: &str,
    optional_staged: &[String],
    program_done_expected: bool,
) -> Result<bool> {
    if program_done_expected {
        return Ok(text.contains(PROGRAM_DONE));
    }
    let seen = verdicts(text)?;
    if !c.ladder.iter().all(|(g, _)| seen.contains_key(g)) {
        return Ok(false);
    }
    let mut pending = optional_in_flight(c, text);
    for g in optional_staged {
        if !seen.contains_key(g) && !pending.contains(g) {
            pending.push(g.clone());
        }
    }
    Ok(
        pending.is_empty()
            && winetests_lost(text)?.is_empty()
            && sweeps_unfinished(text).is_empty(),
    )
}
/// arm64's own programs, which drive the CPU layer directly, with the exit code that means PASS. They
/// aren't guests both arches have, so their absence is no finding. One that ran has to pass.
const CPU_LAYER_PROBES: [(&str, u64); 2] = [("fexprobe", 0), ("wow64probe", 0x600d)];
/// What is wrong with the probes that ran.
fn failed_probes(text: &str, seen: &BTreeMap<String, u64>) -> Vec<String> {
    CPU_LAYER_PROBES
        .iter()
        .filter_map(|&(probe, want)| match seen.get(probe) {
            Some(&got) if got == want => None,
            Some(got) => Some(format!(
                "{probe}.exe exit = 0x{got:04x} (want 0x{want:04x}), a program that drives the CPU layer directly"
            )),
            None => text
                .contains(&format!("[WINLOGON] {probe}.exe created ("))
                .then(|| format!("{probe}.exe started and never reported a verdict (crashed or hung)")),
        })
        .collect()
}
pub fn check(c: &Config, text: &str, optional_staged: &[String]) -> Result<Value> {
    let seen = verdicts(text)?;
    let mut missing: Vec<_> = c
        .ladder
        .iter()
        .filter(|(g, _)| !seen.contains_key(g))
        .map(|(g, _)| g.clone())
        .collect();
    let mut wrong: Vec<_> = c
        .ladder
        .iter()
        .filter_map(|(g, want)| {
            seen.get(g)
                .filter(|got| !verdict_ok(c, g, **got, *want))
                .map(|got| (g.clone(), *got, *want))
        })
        .collect();
    for (g, want) in c.optional.iter().chain(c.staged_ladder.iter()) {
        if let Some(got) = seen.get(g).filter(|got| **got != *want) {
            wrong.push((g.clone(), *got, *want));
        }
    }
    for g in optional_staged {
        if !seen.contains_key(g) && !missing.contains(g) {
            missing.push(g.clone());
        }
    }
    for g in optional_in_flight(c, text) {
        if !missing.contains(&g) {
            missing.push(g);
        }
    }
    let mut lost = winetests_lost(text)?;
    lost.extend(
        sweeps_unfinished(text)
            .into_iter()
            .map(|s| format!("{s}:--list")),
    );
    // Any program winlogon tried and failed to start, graded or not.
    let not_started: Vec<(String, String)> =
        re(r"\[WINLOGON\] (?:ARM64: )?CreateProcessW\(([^)\n]+)\) FAILED \(error (\d+)\)")
            .captures_iter(text)
            .map(|c| (c[1].to_owned(), c[2].to_owned()))
            .collect();
    let probes = failed_probes(text, &seen);
    if missing.is_empty()
        && wrong.is_empty()
        && lost.is_empty()
        && not_started.is_empty()
        && probes.is_empty()
    {
        return Ok(Value::Null);
    }
    let mut salient: Vec<_> = not_started
        .iter()
        .map(|(g, e)| format!("{g} could not be started (error {e})"))
        .collect();
    salient.extend(
        lost.iter().map(|l| {
            format!("winetest {l} started and never reported — the guest crashed or hung")
        }),
    );
    salient.extend(probes.iter().cloned());
    // With other guests on the media, silence from all of them is a launch failure: name them.
    if missing.len() == c.ladder.len()
        && not_started.is_empty()
        && optional_staged.is_empty()
        && probes.is_empty()
    {
        return Ok(
            json!({"classification":"LADDER_NOT_STAGED","salient":["no ladder guest reported a verdict — the media has no WoW64 guests staged","arm64 stages them only under VIBEOS_FEX=1: `VIBEOS_FEX=1 ./vibeos-cli build --arch arm64`","amd64 stages from dll/win32/wow64cpu/CMakeLists.txt; guests build via tools/fex/build-hello-compute.sh"]}),
        );
    }
    salient.extend(wrong.into_iter().map(|(g, got, want)| {
        format!("{g}.exe exit = 0x{got:04x} (want 0x{want:04x}) — see [{g}] serial lines")
    }));
    salient.extend(missing.into_iter().map(|g| {
        if text.contains(&format!("[WINLOGON] {g}.exe (")) {
            format!("{g}.exe started and never reported a verdict (crashed or hung)")
        } else {
            format!("{g}.exe was never started")
        }
    }));
    Ok(json!({"classification":"LADDER_FAIL","salient":salient}))
}
pub fn diagnostic_tail(c: &Config, seen: &BTreeMap<String, u64>) -> String {
    let mut diagnostic = c.diagnostic.clone();
    diagnostic.sort();
    let bits: Vec<_> = diagnostic
        .into_iter()
        .filter_map(|(g, want)| {
            seen.get(&g).map(|got| {
                if *got == want {
                    format!("{g} PASSES (0x{got:04x}) — gap closed, promote it to LADDER")
                } else {
                    format!("{g}=0x{got:04x}")
                }
            })
        })
        .collect();
    if bits.is_empty() {
        String::new()
    } else {
        format!("; diagnostic: {}", bits.join(", "))
    }
}
pub fn summary(c: &Config, text: &str) -> Result<String> {
    let seen = verdicts(text)?;
    let ok = c
        .ladder
        .iter()
        .filter(|(g, w)| seen.get(g).is_some_and(|got| verdict_ok(c, g, *got, *w)))
        .count();
    let extra: Vec<_> = seen
        .keys()
        .filter(|g| {
            !c.ladder
                .iter()
                .chain(c.diagnostic.iter())
                .chain(c.staged_ladder.iter())
                .any(|(n, _)| n == *g)
        })
        .cloned()
        .collect();
    let x64: Vec<_> = c
        .staged_ladder
        .iter()
        .filter(|(g, _)| seen.contains_key(g))
        .collect();
    let x64_ok = x64
        .iter()
        .filter(|(g, w)| seen.get(g).is_some_and(|v| *v == *w))
        .count();
    let mut wt: BTreeSet<_> = winetests(text)?
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    wt.extend(
        winetests_crashed(text)
            .into_iter()
            .map(|(k, v)| format!("{k}=CRASH({v})")),
    );
    wt.extend(
        winetests_timed_out(text)
            .into_iter()
            .map(|k| format!("{k}=TIMEOUT")),
    );
    Ok(format!(
        "{ok}/{} guests PASS{}{}{}{}",
        c.ladder.len(),
        if x64.is_empty() {
            String::new()
        } else {
            format!("; x86-64 ladder {x64_ok}/{} PASS", x64.len())
        },
        if extra.is_empty() {
            String::new()
        } else {
            format!(" (+{} non-parity: {})", extra.len(), extra.join(", "))
        },
        diagnostic_tail(c, &seen),
        if wt.is_empty() {
            String::new()
        } else {
            format!(
                "; winetests {}",
                wt.into_iter().collect::<Vec<_>>().join(", ")
            )
        }
    ))
}
/// `VIBEOS_LADDER_ONLY=hello32,thread32`: grade these guests alone and stop the drain once they
/// have reported. For a boot that asks one question of the guests (the gate's one-CPU boot),
/// not for a full ladder: winlogon still starts the others, and nothing grades them.
pub fn only(mut config: Config, raw: Option<&str>) -> Result<Config> {
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(config);
    };
    let known: Vec<_> = config.ladder.drain(..).chain(config.staged_ladder.drain(..)).collect();
    config.optional.clear();
    config.diagnostic.clear();
    for name in raw.split(',') {
        let guest = known.iter().find(|(g, _)| g == name).ok_or_else(|| {
            Error::new(format!("VIBEOS_LADDER_ONLY={raw:?}: {name:?} is not a ladder guest"))
        })?;
        config.ladder.push(guest.clone());
    }
    Ok(config)
}
pub fn drain_floor(raw: Option<&str>) -> Result<f64> {
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(0.0);
    };
    let value = raw.parse::<f64>().map_err(|_| {
        Error::new(format!(
            "VIBEOS_LADDER_DRAIN_FLOOR={raw:?} is not a number of seconds"
        ))
    })?;
    if !value.is_finite() {
        return Err(Error::new(format!(
            "VIBEOS_LADDER_DRAIN_FLOOR={raw:?} is not a finite number of seconds"
        )));
    }
    if value < 0.0 {
        return Err(Error::new(format!(
            "VIBEOS_LADDER_DRAIN_FLOOR={raw:?} must not be negative"
        )));
    }
    Ok(value)
}
fn base_arch(a: &str) -> String {
    a.replace("-net", "")
        .replace("-uefi", "")
        .replace("-bios", "")
        .replace("-test", "")
}
fn media_rel(arch: &str, override_rel: Option<&str>) -> Option<String> {
    if let Some(p) = override_rel {
        return if p.is_empty() { None } else { Some(p.into()) };
    }
    let base = base_arch(arch);
    match base.as_str() {
        "i386" | "amd64" => Some(format!("build-{base}/livecd.iso")),
        // An invalid VIBEOS_ARM64_MEDIA_DIR answers None (media unknown), never the
        // plain qemu/ media: the boot itself refuses that value (config.rs media_for).
        "arm64" => vibeos_build::arm64_media::dir()
            .ok()
            .map(|d| vibeos_build::arm64_media::boot_rel(&d)),
        _ => None,
    }
}
pub fn uses_ramdisk(arch: &str, media: Option<&str>) -> bool {
    media_rel(arch, media)
        .is_some_and(|m| !m.split('/').next().is_some_and(|p| p.starts_with("build-")))
}
pub fn staged_per_manifest(
    repo: &Path,
    arch: &str,
    subdir: &str,
    names: &BTreeSet<String>,
    media: Option<&str>,
) -> Option<BTreeSet<String>> {
    let rel = media_rel(arch, media)?;
    let stem = Path::new(&rel).file_stem()?.to_str()?;
    let dir = repo.join(format!("build-{}/boot", base_arch(arch)));
    let mut paths: Vec<_> = fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{stem}.")) && n.ends_with(".lst"))
        })
        .collect();
    paths.sort();
    let mut text = Vec::new();
    for p in paths {
        text.push(String::from_utf8_lossy(&fs::read(p).ok()?).into_owned());
    }
    let text = text.join("\n");
    if text.is_empty() {
        return None;
    }
    let mut found = BTreeSet::new();
    for line in py_lines(&text) {
        let path = line
            .split('=')
            .next()?
            .trim()
            .replace('\\', "/")
            .to_lowercase();
        let parts: Vec<_> = path.split('/').collect();
        if parts.len() >= 2
            && parts[parts.len() - 2] == subdir
            && names.contains(parts[parts.len() - 1])
        {
            found.insert(parts[parts.len() - 1].to_owned());
        }
    }
    Some(found)
}
pub fn staged_per_ramdisk(
    repo: &Path,
    arch: &str,
    subdir: &str,
    names: &BTreeSet<String>,
    media: Option<&str>,
) -> Option<BTreeSet<String>> {
    if !uses_ramdisk(arch, media) {
        return None;
    }
    // The ramdisk beside the boot image this run boots: a fixed qemu/ramdisk.img read
    // the plain media while VIBEOS_ARM64_MEDIA_DIR booted another (a false green).
    let image = repo
        .join(media_rel(arch, media)?)
        .with_file_name("ramdisk.img");
    if !image.is_file() {
        return None;
    }
    let mut cmd = Command::new("mdir");
    cmd.args(["-b", "-i"])
        .arg(image)
        .arg(format!("::/reactos/{subdir}"));
    let output = vibeos_build::process::capture(&mut cmd, 60).ok()?;
    Some(
        py_lines(&output.stdout)
            .iter()
            .map(|l| l.trim().rsplit('/').next().unwrap_or("").to_lowercase())
            .filter(|base| names.contains(base))
            .collect(),
    )
}
pub fn read_media(
    repo: &Path,
    arch: &str,
    subdir: &str,
    names: &BTreeSet<String>,
    media: Option<&str>,
) -> Option<BTreeSet<String>> {
    staged_per_manifest(repo, arch, subdir, names, media)
        .or_else(|| staged_per_ramdisk(repo, arch, subdir, names, media))
}
fn names(entries: &[(String, u64)]) -> BTreeSet<String> {
    entries
        .iter()
        .map(|(g, _)| format!("{g}.exe").to_lowercase())
        .collect()
}
fn guest_names(c: &Config) -> BTreeSet<String> {
    let mut n = names(&c.ladder);
    n.extend(names(&c.diagnostic));
    n
}
pub fn supports_wow64(repo: &Path, arch: &str, media: Option<&str>) -> Option<bool> {
    read_media(
        repo,
        arch,
        "system32",
        &["wow64cpu.dll".into(), "libwow64fex.dll".into()]
            .into_iter()
            .collect(),
        media,
    )
    .map(|s| !s.is_empty())
}
pub fn media_has_guests(c: &Config, repo: &Path, arch: &str, media: Option<&str>) -> bool {
    read_media(repo, arch, "syswow64", &guest_names(c), media).is_some_and(|s| !s.is_empty())
}
pub fn media_optional_staged(
    c: &Config,
    repo: &Path,
    arch: &str,
    media: Option<&str>,
) -> Vec<String> {
    let found = read_media(repo, arch, "syswow64", &names(&c.optional), media).unwrap_or_default();
    let mut staged: Vec<_> = c
        .optional
        .iter()
        .filter(|(g, _)| found.contains(&format!("{g}.exe").to_lowercase()))
        .map(|(g, _)| g.clone())
        .collect();
    staged.sort();
    let found =
        read_media(repo, arch, "system32", &names(&c.staged_ladder), media).unwrap_or_default();
    let mut x64: Vec<_> = c
        .staged_ladder
        .iter()
        .filter(|(g, _)| found.contains(&format!("{g}.exe").to_lowercase()))
        .map(|(g, _)| g.clone())
        .collect();
    x64.sort();
    staged.extend(x64);
    staged
}
pub fn media_missing_runtime(
    c: &Config,
    repo: &Path,
    arch: &str,
    media: Option<&str>,
) -> Vec<String> {
    let mut missing = Vec::new();
    let ntdll = ["ntdll.dll".into()].into_iter().collect();
    if read_media(repo, arch, "syswow64", &guest_names(c), media).is_some_and(|s| !s.is_empty())
        && !read_media(repo, arch, "syswow64", &ntdll, media).is_some_and(|s| !s.is_empty())
    {
        missing.push("syswow64\\ntdll.dll (build-i386)".into());
    }
    if uses_ramdisk(arch, media)
        && read_media(repo, arch, "system32", &names(&c.staged_ladder), media)
            .is_some_and(|s| !s.is_empty())
        && !read_media(repo, arch, "sysamd64", &ntdll, media).is_some_and(|s| !s.is_empty())
    {
        missing.push("sysamd64\\ntdll.dll (build-amd64)".into());
    }
    missing
}
/// The hashes `guest_builder` wrote beside a program it built, by path of the source.
fn recorded_sources(exe: &Path) -> Option<BTreeMap<String, String>> {
    let mut name = exe.as_os_str().to_owned();
    name.push(".sources");
    let text = fs::read_to_string(name).ok()?;
    Some(
        text.lines()
            .filter_map(|l| l.split_once("  "))
            .map(|(hash, path)| (path.to_owned(), hash.to_owned()))
            .collect(),
    )
}
pub fn newer_than(repo: &Path, guest: &str, exe: &Path, sources: &[String]) -> Result<Vec<String>> {
    changed_since(repo, guest, exe, sources, false)
}
/// `recorded`: the program's builder writes a record of its sources, so a missing one counts.
fn changed_since(
    repo: &Path,
    guest: &str,
    exe: &Path,
    sources: &[String],
    recorded: bool,
) -> Result<Vec<String>> {
    let built = fs::metadata(exe)?.modified()?;
    let record = recorded_sources(exe).unwrap_or_default();
    let mut out = Vec::new();
    for rel in sources {
        let source = repo.join(rel);
        if !source.is_file() {
            out.push(format!("{guest} (source {rel} missing)"));
        } else if let Some(hash) = record.get(rel) {
            if *hash != crate::record_replay::sha256(&source)? {
                out.push(format!("{guest} ({rel} has changed)"));
            }
        } else {
            let dated = fs::metadata(source)?.modified()?;
            if dated > built {
                out.push(format!("{guest} ({rel} is newer)"));
            } else if recorded && dated == std::time::UNIX_EPOCH + crate::cli_seed::OLD {
                // The date `build --seed` gives every source says nothing about its age.
                out.push(format!(
                    "{guest} (no record of the {rel} it was built from)"
                ));
            }
        }
    }
    Ok(out)
}
pub fn stale_guests(c: &Config, repo: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (g, _) in c
        .ladder
        .iter()
        .chain(c.diagnostic.iter())
        .chain(c.staged_ladder.iter())
    {
        let exe = repo.join(format!("build-fex-hello/{g}.exe"));
        if !exe.is_file() {
            continue;
        }
        let Some(source) = c.guest_source.get(g) else {
            out.push(format!("{g} (no source mapping)"));
            continue;
        };
        let mut sources = vec![source.clone(), c.guest_builder.clone()];
        sources.extend(c.guest_helpers.get(g).cloned().unwrap_or_default());
        out.extend(changed_since(repo, g, &exe, &sources, true)?);
    }
    for (g, (exe, sources)) in &c.optional_source {
        let exe = repo.join(exe);
        if exe.is_file() {
            out.extend(newer_than(repo, g, &exe, sources)?);
        }
    }
    Ok(out)
}
pub fn x64_refresh_deferred(c: &Config, repo: &Path, todo: &[String]) -> Vec<String> {
    if repo.join(&c.guest_prereq_x64).is_file() {
        return Vec::new();
    }
    todo.iter()
        .filter(|t| {
            c.staged_ladder
                .iter()
                .any(|(g, _)| t.split(' ').next() == Some(g.as_str()))
        })
        .cloned()
        .collect()
}
pub fn guests_to_refresh(c: &Config, repo: &Path) -> Result<Vec<String>> {
    let stale = stale_guests(c, repo)?;
    let mut out = Vec::new();
    for (g, _) in c
        .ladder
        .iter()
        .chain(c.diagnostic.iter())
        .chain(c.staged_ladder.iter())
    {
        // An absent staged (x86-64) guest is owed as much as an absent ladder guest. Only the
        // ladder's used to count, so a cold amd64 build, which has no build-amd64 importlibs
        // when the guests are first built, never listed the x86-64 ones, never deferred them,
        // and shipped without all eleven; the next unchanged build then added them.
        if c.ladder
            .iter()
            .chain(c.staged_ladder.iter())
            .any(|(n, _)| n == g)
            && !repo.join(format!("build-fex-hello/{g}.exe")).is_file()
        {
            out.push(format!("{g} (absent)"));
        } else {
            out.extend(
                stale
                    .iter()
                    .filter(|s| s.starts_with(&format!("{g} (")))
                    .cloned(),
            );
        }
    }
    Ok(out)
}
/// Every build-i386 importlib the guest builder links: each `$I386_BUILD/<path>.a` in the
/// script, plus `guest_prereq`. Read from the script, so the check cannot drift from it.
pub fn guest_prereqs(c: &Config, script: &str) -> Vec<String> {
    let re = regex::Regex::new(r#"\$I386_BUILD/([^"\s]+\.a)"#).unwrap();
    let mut out: Vec<String> = re
        .captures_iter(script)
        .map(|m| format!("build-i386/{}", &m[1]))
        .chain(std::iter::once(c.guest_prereq.clone()))
        .collect();
    out.sort();
    out.dedup();
    out
}
pub fn refresh_blocker(c: &Config, repo: &Path) -> Option<String> {
    if !repo.join(&c.guest_toolchain).is_file() {
        return Some(format!("no i386 toolchain at {}", c.guest_toolchain));
    }
    // Every importlib, not one: a half-built build-i386 (a build killed or timed out) had
    // kernel32's, passed here, and the builder then failed GUEST_BUILD_FAIL on the rest.
    let script = std::fs::read_to_string(repo.join(&c.guest_builder)).unwrap_or_default();
    let need = guest_prereqs(c, &script);
    let missing: Vec<&String> = need.iter().filter(|p| !repo.join(p).is_file()).collect();
    if let Some(first) = missing.first() {
        return Some(format!(
            "{} of the {} build-i386 importlibs the guests link are missing ({first}{}) — build \
             i386 first: ./vibeos-cli build --arch i386",
            missing.len(),
            need.len(),
            if missing.len() > 1 { ", ..." } else { "" }
        ));
    }
    None
}
pub fn gate_decision(
    c: &Config,
    repo: &Path,
    arch: &str,
    media: Option<&str>,
) -> Result<(Vec<String>, bool, String)> {
    if media_has_guests(c, repo, arch, media) {
        let stale = stale_guests(c, repo)?;
        if !stale.is_empty() {
            return Ok((Vec::new(),false,format!("staged guest binaries are older than their sources ({}) — the guests are NOT in git and a normal build does not rebuild them, so the ladder would grade stale code; rebuild with: {}",stale.join(", "),c.guest_builder)));
        }
        return Ok((vec!["--ladder".into()],true,format!("{} parity + {} diagnostic WoW64 guests staged — boot watched past the desktop marker",c.ladder.len(),c.diagnostic.len())));
    }
    match supports_wow64(repo,arch,media){None=>return Ok((Vec::new(),false,format!("no media to read for {arch} — neither a build-{arch}/ manifest nor a ramdisk this arch uses, so whether it can host 32-bit guests is UNKNOWN, not no; build the arch first: ./vibeos-cli build --arch {arch}"))),Some(false)=>return Ok((Vec::new(),false,"no WoW64 CPU layer on this arch's media — 32-bit guests cannot run here, so the ladder does not apply".into())),Some(true)=>{}}
    let mut built: Vec<_> = staged_guests(c)
        .into_iter()
        .filter(|g| repo.join(format!("build-fex-hello/{g}.exe")).is_file())
        .collect();
    built.sort();
    if !built.is_empty() && built.len() < c.ladder.len() {
        let absent = c
            .ladder
            .iter()
            .filter(|(g, _)| !built.contains(g))
            .map(|(g, _)| format!("{g}.exe"))
            .collect::<Vec<_>>()
            .join(", ");
        let fix = if uses_ramdisk(arch, media) {
            c.guest_builder.clone()
        } else {
            format!(
                "./vibeos-cli build --arch {arch} (it runs {})",
                c.guest_builder
            )
        };
        return Ok((Vec::new(),false,format!("{}/{} ladder guests built — {absent} missing, and staging is all-or-nothing, so NOTHING is staged; build the guests with: {fix}",built.len(),c.ladder.len())));
    }
    if !built.is_empty() {
        let fix = if uses_ramdisk(arch, media) {
            "VIBEOS_FEX=1 ./vibeos-cli build --arch arm64".into()
        } else {
            format!("./vibeos-cli build --arch {arch}")
        };
        return Ok((Vec::new(),false,format!("{}/{} guests are BUILT but none is staged on this arch's media — staging is snapshotted when the media is assembled; restage with: {fix}",built.len(),c.ladder.len())));
    }
    Ok((Vec::new(),false,format!("no staged syswow64/ guest in this arch's media manifest — WoW64 guests NOT checked by this gate{}",if uses_ramdisk(arch,media){""}else{" (the amd64 build's wow64-guests stage says why)"})))
}
pub fn dispatch(root: &Path, request: &Value) -> Result<Value> {
    let a = args(request);
    let op = string(request, "op")?;
    let config: Config = a
        .get("config")
        .cloned()
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_default();
    let serial = || {
        a.get("serial")
            .or_else(|| a.get("text"))
            .or_else(|| a.get("seen"))
            .and_then(Value::as_str)
            .ok_or_else(|| Error::new("missing ladder serial"))
    };
    let media = a.get("media_rel").and_then(Value::as_str);
    let staged: Vec<String> = a
        .get("optional_staged")
        .filter(|v| !v.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_default();
    Ok(match op {
        "ladder_constants" => constants(),
        "ladder_staged_guests" => json!(staged_guests(&config)),
        "ladder_markers" => json!(markers(&config)),
        "ladder_verdict_ok" => json!(verdict_ok(
            &config,
            string(a, "guest")?,
            a["got"].as_u64().ok_or("missing guest exit code")?,
            a["want"].as_u64().ok_or("missing expected exit code")?
        )),
        "ladder_verdicts" => json!(verdicts(serial()?)?),
        "ladder_winetests" => json!(winetests(serial()?)?),
        "ladder_winetests_crashed" => json!(winetests_crashed(serial()?)),
        "ladder_winetests_timed_out" => json!(winetests_timed_out(serial()?)),
        "ladder_winetests_lost" => json!(winetests_lost(serial()?)?),
        "ladder_sweeps_unfinished" => json!(sweeps_unfinished(serial()?)),
        "ladder_optional_in_flight" => json!(optional_in_flight(&config, serial()?)),
        "ladder_check" => check(&config, serial()?, &staged)?,
        "ladder_winetest_check" => winetest_check(
            root,
            string(a, "arch")?,
            media,
            serial()?,
            a["required"] == true,
        )?,
        "ladder_summary" => json!(summary(&config, serial()?)?),
        "ladder_diagnostic_tail" => json!(diagnostic_tail(
            &config,
            &serde_json::from_value(a["seen"].clone())?
        )),
        "ladder_watch_complete" => json!(watch_complete(
            &config,
            serial()?,
            &staged,
            a["program_done_expected"].as_bool().unwrap_or(false)
        )?),
        "ladder_watch_state" => {
            let text = serial()?;
            let mut pending = optional_in_flight(&config, text);
            let seen = verdicts(text)?;
            for g in &staged {
                if !seen.contains_key(g) && !pending.contains(g) {
                    pending.push(g.clone());
                }
            }
            json!({"complete":watch_complete(&config,text,&staged,a["program_done_expected"].as_bool().unwrap_or(false))?,"optional_in_flight":pending,"winetests_lost":winetests_lost(text)?,"sweeps_unfinished":sweeps_unfinished(text),"fatal":crate::verdict::post_boot_check(text,a["debugcon_raw"].as_str().unwrap_or(""),a.get("known_flakes").unwrap_or(&crate::verdict::known_flakes()))})
        }
        "ladder_drain_floor" => json!(drain_floor(a.get("raw").and_then(Value::as_str))?),
        "ladder_uses_ramdisk" => json!(uses_ramdisk(string(a, "arch")?, media)),
        "ladder_staged_per_manifest" => json!(staged_per_manifest(
            root,
            string(a, "arch")?,
            string(a, "subdir")?,
            &serde_json::from_value(a["names"].clone())?,
            media
        )),
        "ladder_staged_per_ramdisk" => json!(staged_per_ramdisk(
            root,
            string(a, "arch")?,
            string(a, "subdir")?,
            &serde_json::from_value(a["names"].clone())?,
            media
        )),
        "ladder_read_media" => json!(read_media(
            root,
            string(a, "arch")?,
            string(a, "subdir")?,
            &serde_json::from_value(a["names"].clone())?,
            media
        )),
        "ladder_supports_wow64" => json!(supports_wow64(root, string(a, "arch")?, media)),
        "ladder_media_has_guests" => {
            json!(media_has_guests(&config, root, string(a, "arch")?, media))
        }
        "ladder_media_missing_runtime" => json!(media_missing_runtime(
            &config,
            root,
            string(a, "arch")?,
            media
        )),
        "ladder_media_optional_staged" => json!(media_optional_staged(
            &config,
            root,
            string(a, "arch")?,
            media
        )),
        "ladder_stale_guests" => json!(stale_guests(&config, root)?),
        "ladder_guests_to_refresh" => json!(guests_to_refresh(&config, root)?),
        "ladder_x64_refresh_deferred" => json!(x64_refresh_deferred(
            &config,
            root,
            &serde_json::from_value::<Vec<String>>(a["todo"].clone())?
        )),
        "ladder_refresh_blocker" => json!(refresh_blocker(&config, root)),
        "ladder_newer_than" => json!(newer_than(
            root,
            string(a, "guest")?,
            Path::new(string(a, "exe")?),
            &serde_json::from_value::<Vec<String>>(a["sources"].clone())?
        )?),
        "ladder_guest_names" => json!(guest_names(&config)),
        "ladder_gate_decision" => json!(gate_decision(&config, root, string(a, "arch")?, media)?),
        _ => return Err(Error::new(format!("unknown ladder operation {op}"))),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_grades_the_named_guests_and_finishes_with_them() {
        let c = only(Config::default(), Some("hello32,thread64")).unwrap();
        let one = "[WINLOGON] hello32.exe exit = 0x600d\n[WINLOGON] gui32.exe exit = 0x0\n";
        assert!(!watch_complete(&c, one, &[], false).unwrap());
        assert!(!check(&c, one, &[]).unwrap().is_null());
        let both = format!("{one}[WINLOGON] thread64.exe exit = 0x600d\n");
        assert!(watch_complete(&c, &both, &[], false).unwrap());
        assert!(check(&c, &both, &[]).unwrap().is_null());
        let silent = both.replace("thread64.exe exit = 0x600d", "thread64.exe exit = 0x0");
        assert!(!check(&c, &silent, &[]).unwrap().is_null());
        assert!(only(Config::default(), Some("hello32,nosuch")).is_err());
        assert_eq!(only(Config::default(), None).unwrap().ladder, Config::default().ladder);
    }
    #[test]
    fn staged_unreported_is_owed_and_no_early_finish() {
        let c = Config::default();
        let text = c
            .ladder
            .iter()
            .map(|(g, _)| format!("[WINLOGON] {g}.exe exit = 0x600d\n"))
            .collect::<String>();
        assert!(check(&c, &text, &[]).unwrap().is_null());
        assert!(!check(&c, &text, &["lua32".into()]).unwrap().is_null());
        assert!(!watch_complete(&c, &text, &["lua32".into()], false).unwrap());
        assert!(!watch_complete(&c, &text, &[], true).unwrap());
        assert!(watch_complete(&c, &format!("{text}{PROGRAM_DONE}"), &[], true).unwrap());
    }
    #[test]
    fn verdict_split_by_another_cpu_is_rejoined() {
        // gate S7rfxB (arm64-fex, -smp 2): the verdict cut by [IRQL-CHK] lines.
        let s = "[WINLOGON] hello64.exe (x86-64 guest) created (PID 752) - waiting\r\n\
                 [WINLOGON] he[IRQL-CHK] PspCreateProcess-after-InitSecurity irql=0\r\n\
                 [IRQL-CHK] before-ObInitProcess irql=0\r\n\
                 llo64.exe exit = 0x600d (0x600D = PASS)\r\n";
        assert_eq!(verdicts(s).unwrap().get("hello64"), Some(&0x600d));
        assert!(rejoin(s).contains("[IRQL-CHK] PspCreateProcess-after-InitSecurity irql=0\n"));
        // An unsplit line, and a [WINLOGON] line holding a bracket, are left alone.
        let t = "[WINLOGON] a.exe exit = 0x1\n[WINLOGON] b [X] c\n[Y] d\n";
        assert_eq!(verdicts(t).unwrap().get("a"), Some(&1));
    }
    #[test]
    fn lost_verdict_falls_back_to_proc_term_for_the_created_pid() {
        let s = "[PROC-TERM] PID=752 ExitStatus=0x00000001\n\
                 [WINLOGON] hello64.exe (x86-64 guest) created (PID 752) - waiting\n\
                 [PROC-TERM] PID=75 ExitStatus=0x00000002\n\
                 [PROC-TERM] PID=752 ExitStatus=0x0000600D\n";
        assert_eq!(verdicts(s).unwrap().get("hello64"), Some(&0x600d));
        assert!(!verdicts("[WINLOGON] x.exe created (PID 9)\n")
            .unwrap()
            .contains_key("x"));
        // The guest's own record never printed, and a later process reused the PID: not its.
        let r = "[WINLOGON] x.exe created (PID 9) - waiting\n\
                 [WINLOGON] y.exe created (PID 9) - waiting\n\
                 [PROC-TERM] PID=9 ExitStatus=0x0000600D\n";
        assert!(!verdicts(r).unwrap().contains_key("x"));
        assert_eq!(verdicts(r).unwrap().get("y"), Some(&0x600d));
    }
    #[test]
    fn a_changed_source_is_seen_by_its_content_where_a_seed_set_the_date() {
        let d = tempfile::tempdir().unwrap();
        let (exe, src) = (d.path().join("g.exe"), d.path().join("g.c"));
        fs::write(&exe, b"").unwrap();
        let write = |text: &str| {
            fs::write(&src, text).unwrap();
            fs::File::options()
                .write(true)
                .open(&src)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH + crate::cli_seed::OLD)
                .unwrap();
        };
        let stale = || changed_since(d.path(), "g", &exe, &["g.c".into()], true).unwrap();
        write("one");
        assert_eq!(stale(), ["g (no record of the g.c it was built from)"]);
        let hash = crate::record_replay::sha256(&src).unwrap();
        fs::write(d.path().join("g.exe.sources"), format!("{hash}  g.c\n")).unwrap();
        assert!(stale().is_empty());
        write("two");
        assert_eq!(stale(), ["g (g.c has changed)"]);
    }
    #[test]
    fn an_absent_x64_guest_is_owed_and_deferred_until_build_amd64_has_importlibs() {
        let c = Config::default();
        let repo = std::env::temp_dir().join(format!("ladder-absent-x64-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(repo.join("build-fex-hello")).unwrap();
        for (g, _) in &c.ladder {
            fs::write(repo.join(format!("build-fex-hello/{g}.exe")), b"").unwrap();
        }
        // The fixture has no guest sources, so the present guests also read as stale; only
        // the absent entries are this test's.
        let absent = |todo: Vec<String>| {
            todo.into_iter()
                .filter(|t| t.ends_with("(absent)"))
                .collect::<Vec<_>>()
        };
        let todo = absent(guests_to_refresh(&c, &repo).unwrap());
        let staged: Vec<String> = c.staged_ladder.iter().map(|(g, _)| g.clone()).collect();
        let owed: Vec<String> = todo
            .iter()
            .map(|t| t.split(' ').next().unwrap().to_owned())
            .collect();
        assert_eq!(owed, staged, "every absent x86-64 guest is owed");
        // A cold amd64 tree: no build-amd64 importlibs yet, so all of them wait for the first ninja.
        assert_eq!(x64_refresh_deferred(&c, &repo, &todo), todo);
        let lib = repo.join(&c.guest_prereq_x64);
        fs::create_dir_all(lib.parent().unwrap()).unwrap();
        fs::write(&lib, b"").unwrap();
        assert!(
            x64_refresh_deferred(&c, &repo, &todo).is_empty(),
            "after the first ninja, none waits"
        );
        for g in &staged {
            fs::write(repo.join(format!("build-fex-hello/{g}.exe")), b"").unwrap();
        }
        assert!(absent(guests_to_refresh(&c, &repo).unwrap()).is_empty());
        fs::remove_dir_all(&repo).unwrap();
    }
    #[test]
    fn a_program_that_never_starts_fails_by_name() {
        let c = Config::default();
        let salient = |text: &str, staged: &[&str]| {
            let staged: Vec<String> = staged.iter().map(|g| g.to_string()).collect();
            check(&c, text, &staged).unwrap()["salient"].to_string()
        };
        let all: String = c
            .ladder
            .iter()
            .map(|(g, want)| format!("[WINLOGON] {g}.exe exit = 0x{want:x}\n"))
            .collect();
        assert_eq!(check(&c, &all, &[]).unwrap(), Value::Null);
        assert!(salient(&all, &["reg64"]).contains("reg64.exe was never started"));
        let hung = format!("{all}[WINLOGON] reg64.exe (x86-64 guest) created (PID 9) - waiting\n");
        assert!(salient(&hung, &["reg64"]).contains("reg64.exe started and never reported"));
        // Nothing started although the media has guests: every name, not "not staged".
        assert!(salient("", &["reg64"]).contains("hello32.exe was never started"));
        // A program nobody grades still counts when its start fails.
        let calc = format!("{all}[WINLOGON] CreateProcessW(calc.exe) FAILED (error 5)\n");
        assert!(salient(&calc, &[]).contains("calc.exe could not be started (error 5)"));
    }
    #[test]
    fn native_x86_never_borrows_arm64_media() {
        assert!(!uses_ramdisk("amd64", None));
        assert!(uses_ramdisk("arm64", None));
        assert!(!uses_ramdisk("unknown", None));
    }
    #[test]
    fn the_winetest_baseline_is_a_ratchet() {
        let base = "# comment\nuser32:wsprintf 0\nuser32:class 7\n";
        let ok = "[WT] user32:wsprintf: exit = 0 failure(s), 9 bytes\n[WT] user32:class: exit = 7 failure(s), 9 bytes\n";
        let (s, bad) = grade_winetests(base, ok).unwrap();
        assert!(bad.is_empty() && s.contains("2 held"), "{s}");
        let better = ok.replace("exit = 7", "exit = 5");
        let (s, bad) = grade_winetests(base, &better).unwrap();
        assert!(bad.is_empty() && s.contains("WINS: user32:class: 5"), "{s}");
        let worse = ok.replace("exit = 7", "exit = 8");
        assert_eq!(
            grade_winetests(base, &worse).unwrap().1,
            ["user32:class: 8 failure(s), baseline 7"]
        );
        // A guest that wrote nothing did not run its test; it is not "0 failures, a win".
        let silent = ok.replace("exit = 7 failure(s), 9 bytes", "exit = 0 failure(s), 0 bytes");
        let (s, bad) = grade_winetests(base, &silent).unwrap();
        assert!(!s.contains("WINS") && bad.len() == 1, "{s}");
        assert!(bad[0].contains("user32:class: exited 0 and printed nothing"), "{bad:?}");
        let crashed = "[WT] user32:wsprintf: exit = 0 failure(s), 9 bytes\n[WT] user32:class: CRASHED, exit = 0xc0000005\n";
        assert!(grade_winetests(base, crashed).unwrap().1[0].contains("CRASHED"));
        let gone = "[WT] user32:wsprintf: exit = 0 failure(s), 9 bytes\n";
        assert!(grade_winetests(base, gone).unwrap().1[0].contains("never reported"));
        let sweep = format!("{ok}[WT] user32:msg: exit = 40 failure(s), 9 bytes\n");
        let (s, bad) = grade_winetests(base, &sweep).unwrap();
        assert!(
            bad.is_empty() && s.contains("not in the baseline: user32:msg=40"),
            "{s}"
        );
        assert!(grade_winetests("user32:class seven\n", ok).is_err());
        // A kmtest conformance boot: winlogon skips each subtest and says so. Not applicable,
        // but only for the subtests it named: one with no line at all is still a miss
        // (gate 20261220-205045-AE6rhG read both as "never reported").
        let conf = "[WT] user32:wsprintf: skipped - kmtest conformance boot\n[WT] user32:class: skipped - kmtest conformance boot\n";
        let (s, bad) = grade_winetests(base, conf).unwrap();
        assert!(bad.is_empty() && s.contains("not applicable") && s.contains("user32:class"), "{s}");
        let half = "[WT] user32:wsprintf: skipped - kmtest conformance boot\n";
        assert_eq!(
            grade_winetests(base, half).unwrap().1,
            ["user32:class: never reported (not run, or the guest died first)"]
        );
    }
    #[test]
    fn crashed_timed_out_and_unreported_winetests_are_distinct() {
        let s="[WT] native/user32:class: started \n[WT] native/user32:class: TIMED OUT,\n[WT] user32:other: started \n";
        assert_eq!(winetests_lost(s).unwrap(), vec!["user32:other"]);
        assert_eq!(winetests_timed_out(s), vec!["native/user32:class"]);
        assert!(winetests(s).unwrap().is_empty());
    }
}
