//! Native serial verdicts and offline symbolication. Configuration crosses explicitly.
use crate::{Error, Result};
use regex::Regex;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static verdict regex")
}
pub fn py_lines(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n")
        .split_terminator(|c| {
            matches!(
                c,
                '\n' | '\r'
                    | '\u{b}'
                    | '\u{c}'
                    | '\u{1c}'
                    | '\u{1d}'
                    | '\u{1e}'
                    | '\u{85}'
                    | '\u{2028}'
                    | '\u{2029}'
            )
        })
        .map(str::to_owned)
        .collect()
}
fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
pub fn args(r: &Value) -> &Value {
    r.get("kwargs").unwrap_or(r)
}
pub fn string<'a>(a: &'a Value, name: &str) -> Result<&'a str> {
    a.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| Error::new(format!("missing string argument {name}")))
}
fn opt_string<'a>(a: &'a Value, name: &str) -> Option<&'a str> {
    a.get(name).and_then(Value::as_str)
}
fn bool_arg(a: &Value, name: &str) -> bool {
    a.get(name).and_then(Value::as_bool).unwrap_or(false)
}
fn hex(s: &str) -> Option<u64> {
    u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()
}
const BUGCHECK: &str =
    r"BugCheck\s+(0x[0-9A-Fa-f]+)|\*\*\*\s*(?:STOP|BUGCHECK):?\s*(0x[0-9A-Fa-f]+)";
const BUGCHECK_PARAMS: &str = r"\*\*\*\s*BUGCHECK:\s*(0x[0-9A-Fa-f]+)\s*\(\s*(0x[0-9A-Fa-f]+)\s*,\s*(0x[0-9A-Fa-f]+)\s*,\s*(0x[0-9A-Fa-f]+)\s*,\s*(0x[0-9A-Fa-f]+)\s*\)";
const MODULE_OFFSET: &str = r"(?m)^\*\*\*\s+P(\d)\s*=\s*(\S+?)\+0x([0-9a-fA-F]+)\s*$";
const KERNEL_BASE: &str = r"\[KRNLBASE\] ntoskrnl runtime base=(?:0x)?([0-9a-fA-F]+)";
/// Any crate of ours, not a list of names: a list missed ntkrnl-sys, whose inlines ntoskrnl is
/// built from. The kmtest corpus's own C asserts name a .c file and are not counted.
const KERNEL_ASSERT: &str = r"\*\*\* ASSERT FAILED: .* at \S+\.rs:\d";
/// panic-common's report of a failed NULL or alignment check. A handler may have taken it, so the
/// boot carries on, but the bad pointer is ours to fix. The capture is the crate.
const POINTER_CHECK: &str = r"\*\*\* RUST POINTER CHECK in (\S+)";
/// Test crates that fail such checks on purpose.
const POINTER_CHECK_ON_PURPOSE: [&str; 1] = ["ptrcheck-drv"];
const CENSUS: &str = r"\[CENSUS\] STUCK\b";
const LOCKDEP: &str = r"\[LOCKDEP\][^\n]*(?:SELF-DEADLOCK|ABBA)";
const CSWITCH: &str = r"\[CSWITCH\][^\n]*(?:HIGH_IRQL_AT_SWITCH|IRQL_UNBALANCED_SWITCH|SWAP_IRQL|SWITCH_FROM_DPC|CURTHREAD_INCOHERENT|STACK_OOB)";
const PE_BASE: u64 = 0x400000;
const MAX_OFFSET: u64 = 0x100000;

/// The documented, auto-retried flakes. Empty: the last entry, i386_mp_win32k_av_0x1e (an
/// i386 MP win32k AV at winlogon desktop bringup, 1/204), retired with the i386 boot
/// (x64-primary-plan.md, cut step 4). A new entry needs its measured rate.
pub fn known_flakes() -> Value {
    json!([])
}
pub fn match_known_flake(
    serial: &str,
    code: Option<&str>,
    when: &str,
    catalog: &Value,
) -> Option<Value> {
    for fl in catalog.as_array().into_iter().flatten() {
        if fl.get("when").map_or(Some("bugcheck"), Value::as_str) != Some(when) {
            continue;
        }
        if let Some(want) = fl
            .get("code")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
        {
            if !code.is_some_and(|c| c.eq_ignore_ascii_case(want)) {
                continue;
            }
        }
        if !fl
            .get("any")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .all(|v| v.as_str().is_some_and(|s| serial.contains(s)))
        {
            continue;
        }
        if fl
            .get("none")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|v| v.as_str().is_some_and(|s| serial.contains(s)))
        {
            continue;
        }
        return Some(fl.clone());
    }
    None
}
pub fn flake_note(flake: Option<&Value>) -> Vec<String> {
    flake
        .and_then(|f| f.get("note"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| vec![s.to_owned()])
        .unwrap_or_default()
}
pub fn wedge_evidence(serial: &str) -> Value {
    let census = re(CENSUS);
    let lockdep = re(LOCKDEP);
    let cswitch = re(CSWITCH);
    let lines: Vec<_> = py_lines(serial)
        .into_iter()
        .filter(|l| census.is_match(l) || lockdep.is_match(l) || cswitch.is_match(l))
        .map(|l| l.trim().to_owned())
        .collect();
    json!({"census_stuck":lines.iter().filter(|l|census.is_match(l)).count(),
        "lockdep":lines.iter().filter(|l|lockdep.is_match(l)).count(),
        "cswitch":lines.iter().filter(|l|cswitch.is_match(l)).count(),"lines":lines.iter().take(3).collect::<Vec<_>>()})
}
pub fn kernel_asserts(serial: &str) -> Vec<String> {
    let pattern = re(KERNEL_ASSERT);
    let pointer = re(POINTER_CHECK);
    py_lines(serial)
        .into_iter()
        .filter(|l| {
            pattern.is_match(l)
                || pointer
                    .captures(l)
                    .is_some_and(|c| !POINTER_CHECK_ON_PURPOSE.contains(&&c[1]))
        })
        .map(|l| l.trim().to_owned())
        .collect()
}
/// Whether the serial already shows the guest is dead (a bugcheck or a Rust panic), so a
/// watcher waiting for more verdicts will never get them.
pub fn fatal_stop(serial: &str) -> bool {
    fatal_detail(serial).is_some()
}
/// The classification and salient line for a fatal stop in `serial`, if there is one.
pub fn fatal_detail(serial: &str) -> Option<(&'static str, String)> {
    if let Some(code) = bug_code(serial) {
        return Some(("BUGCHECK", format!("BUGCHECK {code} in the serial")));
    }
    panic_loc(serial).map(|loc| ("RUST_PANIC", format!("RUST PANIC at {loc} in the serial")))
}
fn panic_loc(serial: &str) -> Option<String> {
    if let Some(c) = re(r"(?s)RUST PANIC HIT.*?PANIC LOC:\s*(\S+)").captures(serial) {
        return Some(c[1].to_owned());
    }
    re(r"panicked at\s+'([^']*)',\s*(\S+)")
        .captures(serial)
        .map(|c| c[2].to_owned())
}
fn kernel_panic(raw: &str) -> Option<String> {
    re(r"PANIC:([^\s:]+):(\d+)")
        .captures(raw)
        .map(|c| format!("{}:{}", &c[1], &c[2]))
}
/// The boot loaders' panic handlers (uefildr/freeldr/rosload-cargo main.rs) write
/// `!!FREELDR-RUST-PANIC@<file>:<line>` to debugcon and spin. The kernel was never entered,
/// and before this was read the boot reported HANG_TIMEOUT with kernel milestones decoded
/// from the letters of the panic's file path.
fn loader_panic(raw: &str) -> Option<(String, Option<String>)> {
    re(r"FREELDR-RUST-PANIC@([^\s:]+):(\d+)(?:\s*msg: ([^\r\n]*))?")
        .captures(raw)
        .map(|c| {
            (
                format!("{}:{}", &c[1], &c[2]),
                c.get(3).map(|m| m.as_str().trim().to_owned()),
            )
        })
}
fn bug_code(serial: &str) -> Option<String> {
    re(BUGCHECK)
        .captures(serial)
        .and_then(|c| c.get(1).or_else(|| c.get(2)).map(|m| m.as_str().to_owned()))
}
fn tri(classification: &str, salient: Vec<String>, flake: Option<&Value>) -> Value {
    json!({"classification":classification,"salient":salient,"known_flake":flake.and_then(|f|f.get("name"))})
}
fn add_field(mut value: Value, key: &str, field: Value) -> Value {
    value.as_object_mut().unwrap().insert(key.to_owned(), field);
    value
}
pub fn post_boot_check(serial: &str, raw: &str, catalog: &Value) -> Value {
    if let Some(loc) = panic_loc(serial) {
        return add_field(
            tri(
                "RUST_PANIC",
                vec![format!("RUST PANIC at {loc} (after boot marker)")],
                None,
            ),
            "panic_loc",
            json!(loc),
        );
    }
    if let Some(loc) = kernel_panic(raw) {
        return add_field(
            tri(
                "RUST_PANIC",
                vec![format!(
                    "KERNEL RUST PANIC at {loc} (debugcon, after boot marker)"
                )],
                None,
            ),
            "panic_loc",
            json!(loc),
        );
    }
    if let Some(code) = bug_code(serial) {
        let mut salient = vec![format!("BugCheck {code} (after boot marker)")];
        if let Some(line) = py_lines(serial).iter().find(|l| l.contains("BugCheck")) {
            let l = line.trim();
            if !l.is_empty() {
                salient.push(head(l, 140));
            }
        }
        let flake = match_known_flake(serial, Some(&code), "bugcheck", catalog);
        salient.extend(flake_note(flake.as_ref()));
        return add_field(
            tri(
                if flake.is_some() {
                    "KNOWN_FLAKE"
                } else {
                    "BUGCHECK"
                },
                salient,
                flake.as_ref(),
            ),
            "bugcheck",
            json!(code),
        );
    }
    // The parameter sidecar is emitted only by the bugcheck path. On physical
    // SMP UARTs another CPU can interleave the banner so its code is unreadable.
    // Preserve the crash classification without inventing a numeric stop code.
    if let Some((module, offset)) = faulting_module_offset(serial) {
        return tri(
            "BUGCHECK",
            vec![format!(
                "bugcheck parameter sidecar: {module}+{offset:#x}; stop banner unreadable"
            )],
            None,
        );
    }
    if let Some(m) = re(r"\[[A-Z][A-Z0-9_-]*\][^\n]*?\(FAIL\)").find(serial) {
        return tri(
            "SELFTEST_FAIL",
            vec![format!("boot self-test failed: {}", head(m.as_str(), 160))],
            None,
        );
    }
    Value::Null
}
pub fn classify(
    serial: &str,
    reached: bool,
    fail_marker: Option<&str>,
    debugcon: Option<&str>,
    raw: &str,
    catalog: &Value,
) -> Value {
    if let Some(loc) = panic_loc(serial) {
        return add_field(
            tri("RUST_PANIC", vec![format!("RUST PANIC at {loc}")], None),
            "panic_loc",
            json!(loc),
        );
    }
    if let Some((loc, msg)) = loader_panic(raw) {
        let msg = msg.map(|m| format!(": {m}")).unwrap_or_default();
        return add_field(
            tri(
                "RUST_PANIC",
                vec![format!(
                    "LOADER RUST PANIC at {loc}{msg} (debugcon; the kernel was never entered)"
                )],
                None,
            ),
            "panic_loc",
            json!(loc),
        );
    }
    if let Some(loc) = kernel_panic(raw) {
        return add_field(
            tri(
                "RUST_PANIC",
                vec![format!("KERNEL RUST PANIC at {loc} (debugcon)")],
                None,
            ),
            "panic_loc",
            json!(loc),
        );
    }
    if let Some(code) = bug_code(serial) {
        let mut salient = vec![format!("BugCheck {code}")];
        if let Some(line) = py_lines(serial).iter().find(|l| l.contains("BugCheck")) {
            let l = line.trim();
            if !l.is_empty() {
                salient.push(head(l, 140));
            }
        }
        let flake = match_known_flake(serial, Some(&code), "bugcheck", catalog);
        salient.extend(flake_note(flake.as_ref()));
        return add_field(
            tri(
                if flake.is_some() {
                    "KNOWN_FLAKE"
                } else {
                    "BUGCHECK"
                },
                salient,
                flake.as_ref(),
            ),
            "bugcheck",
            json!(code),
        );
    }
    // The parameter sidecar is emitted only by the bugcheck path. On physical
    // SMP UARTs another CPU can interleave the banner so its code is unreadable.
    // Preserve the crash classification without inventing a numeric stop code.
    if let Some((module, offset)) = faulting_module_offset(serial) {
        return tri(
            "BUGCHECK",
            vec![format!(
                "bugcheck parameter sidecar: {module}+{offset:#x}; stop banner unreadable"
            )],
            None,
        );
    }
    if let Some(fail) = fail_marker.filter(|s| !s.is_empty()) {
        return tri(
            "FAIL_MARKER",
            vec![format!("hit fail marker: {fail}")],
            None,
        );
    }
    if !reached {
        let mut salient = Vec::new();
        if let Some(d) = debugcon.filter(|s| !s.is_empty()) {
            let lines: Vec<_> = py_lines(d)
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .collect();
            salient.extend(
                lines
                    .iter()
                    .skip(lines.len().saturating_sub(3))
                    .map(|l| format!("debugcon: {l}")),
            );
        }
        let lines: Vec<_> = py_lines(serial)
            .into_iter()
            .filter(|l| !l.trim().is_empty())
            .collect();
        salient.extend(
            lines
                .iter()
                .skip(lines.len().saturating_sub(2))
                .map(|l| format!("serial tail: {}", head(l, 120))),
        );
        let ev = wedge_evidence(serial);
        let c = ev["census_stuck"].as_u64().unwrap();
        let l = ev["lockdep"].as_u64().unwrap();
        let s = ev["cswitch"].as_u64().unwrap();
        let mut fields = Map::new();
        if c + l + s > 0 {
            fields.insert("wedge_confirmed".into(), json!(true));
            fields.insert("census_stuck".into(), json!(c));
            fields.insert("lockdep_hits".into(), json!(l));
            fields.insert("cswitch_hits".into(), json!(s));
            salient.insert(0,format!("kernel self-report: {c} [CENSUS] STUCK, {l} [LOCKDEP], {s} [CSWITCH] — wedge CONFIRMED, not contention"));
            salient.extend(
                ev["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .take(2)
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
        }
        let flake = match_known_flake(serial, None, "hang", catalog);
        salient.extend(flake_note(flake.as_ref()));
        let mut out = tri(
            if flake.is_some() {
                "KNOWN_FLAKE"
            } else {
                "HANG_TIMEOUT"
            },
            salient,
            flake.as_ref(),
        );
        out.as_object_mut().unwrap().extend(fields);
        return out;
    }
    tri("UNKNOWN", Vec::new(), None)
}
fn pc_param(code: u64) -> Option<usize> {
    match code {
        0x1e => Some(2),
        0x50 | 0x8e | 0x7e => Some(3),
        0x0a => Some(4),
        _ => None,
    }
}
pub fn kernel_runtime_base(serial: &str) -> String {
    re(KERNEL_BASE)
        .captures_iter(serial)
        .last()
        .and_then(|c| hex(&c[1]))
        .map(|n| format!("{n:#x}"))
        .unwrap_or_default()
}
pub fn kernel_relocation(_arch: &str, serial: &str) -> Option<String> {
    if let Some(c) = re(KERNEL_BASE).captures_iter(serial).last() {
        let base = hex(&c[1])?;
        return Some(if base >= PE_BASE {
            format!("{:#x}", base - PE_BASE)
        } else {
            format!("-0x{:x}", PE_BASE - base)
        });
    }
    None
}
/// The serial up to the second bugcheck, if there is one. The first is the crash; a later one is
/// its consequence (run 20261223-015730-SiYQBE went on into a pool error), and must not be the
/// one whose module and PC we name. The same report again is the same bugcheck printed twice.
fn first_bugcheck(serial: &str) -> &str {
    let pattern = re(BUGCHECK_PARAMS);
    let mut reports = pattern.captures_iter(serial);
    let values = |c: &regex::Captures| (1..=5).map(|i| hex(&c[i])).collect::<Vec<_>>();
    let Some(first) = reports.next().map(|c| values(&c)) else {
        return serial;
    };
    match reports.find(|c| values(c) != first) {
        Some(second) => &serial[..second.get(0).unwrap().start()],
        None => serial,
    }
}
pub fn faulting_module_offset(serial: &str) -> Option<(String, u64)> {
    let serial = first_bugcheck(serial);
    let c = re(MODULE_OFFSET).captures_iter(serial).last()?;
    let index = c[1].parse::<usize>().ok()?;
    if let Some(bc) = re(BUGCHECK_PARAMS).captures_iter(serial).last() {
        let code = hex(&bc[1])?;
        if matches!(code, 0xf4 | 0xef) {
            return None;
        }
        if pc_param(code).is_some_and(|want| want != index) {
            return None;
        }
    }
    Some((c[2].to_owned(), hex(&c[3])?))
}
pub fn faulting_pc(serial: &str) -> Option<String> {
    let serial = first_bugcheck(serial);
    if let Some(c) = re(BUGCHECK_PARAMS).captures_iter(serial).last() {
        if let Some(index) = hex(&c[1]).and_then(pc_param) {
            if hex(&c[index + 1]).is_some_and(|n| n != 0) {
                return Some(c[index + 1].to_owned());
            }
        }
    }
    re(r"\bPC[:=]\s*(0x[0-9A-Fa-f]+)|\b(?:RIP|EIP)[:=]\s*(0x[0-9A-Fa-f]+)")
        .captures_iter(serial)
        .last()
        .and_then(|c| c.get(1).or_else(|| c.get(2)).map(|m| m.as_str().to_owned()))
}
fn cpu_blocks(state: &str) -> Vec<(u64, &str)> {
    let pattern = re(r"(?m)^CPU#(\d+)\b");
    let banners: Vec<_> = pattern.captures_iter(state).collect();
    banners
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            Some((
                c[1].parse().ok()?,
                &state[c.get(0)?.end()
                    ..banners
                        .get(i + 1)
                        .map(|b| b.get(0).unwrap().start())
                        .unwrap_or(state.len())],
            ))
        })
        .collect()
}
fn cpu_registers(state: &str, pattern: &str) -> Vec<(u64, String)> {
    let r = re(pattern);
    cpu_blocks(state)
        .into_iter()
        .filter_map(|(n, b)| r.captures(b).map(|c| (n, c[1].to_owned())))
        .collect()
}
pub fn cpu_pcs(s: &str) -> Vec<(u64, String)> {
    cpu_registers(s, r"\b(?:PC|RIP|EIP)=([0-9A-Fa-f]{8,16})\b")
}
pub fn cpu_sps(s: &str) -> Vec<(u64, String)> {
    cpu_registers(s, r"\b(?:SP|RSP|ESP)=([0-9A-Fa-f]{8,16})\b")
}
/// x86-64 `info registers` GS base per vCPU: the KPCR when the vCPU is in the kernel.
pub fn cpu_gs_bases(s: &str) -> Vec<(u64, String)> {
    cpu_registers(s, r"\bGS =[0-9A-Fa-f]{4} ([0-9A-Fa-f]{16})\b")
}
pub fn cpu_fps(s: &str) -> Vec<(u64, String)> {
    cpu_registers(s, r"\b(?:X29|RBP|EBP)=([0-9A-Fa-f]{8,16})\b")
}
pub fn cpu_frames(state: &str) -> Vec<(u64, u64, String)> {
    let banner = re(r"(?m)^=== CPU#(\d+) frames ");
    let frame = re(r"(?m)^  #(\d+) fp=([0-9a-f]+) ret=([0-9a-f]+)$");
    let banners: Vec<_> = banner.captures_iter(state).collect();
    let mut out = Vec::new();
    for (i, c) in banners.iter().enumerate() {
        let start = c.get(0).unwrap().end();
        let mut end = banners
            .get(i + 1)
            .map(|b| b.get(0).unwrap().start())
            .unwrap_or(state.len());
        if let Some(next) = state[start..].find("\n=== ") {
            end = end.min(start + next);
        }
        for f in frame.captures_iter(&state[start..end]) {
            out.push((
                c[1].parse().unwrap(),
                f[1].parse().unwrap(),
                f[3].to_owned(),
            ));
        }
    }
    out
}
pub fn cpu_kernel_at_user_pc(state: &str) -> Vec<(u64, String)> {
    let pc = re(r"\b(?:PC|RIP|EIP)=([0-9A-Fa-f]{8,16})\b");
    let ps = re(r"\bPSTATE=([0-9A-Fa-f]{8,16})\b");
    cpu_blocks(state)
        .into_iter()
        .filter_map(|(n, b)| {
            let p = pc.captures(b)?;
            let s = ps.captures(b)?;
            if hex(&s[1])? & 0xf != 0 && hex(&p[1])? < 0x0000800000000000 {
                Some((n, p[1].to_owned()))
            } else {
                None
            }
        })
        .collect()
}
pub fn guest_interrupt_time(state: &str) -> Option<u64> {
    re(r"(?m)^InterruptTime=0x([0-9a-f]+)\b")
        .captures(state)
        .and_then(|c| hex(&c[1]))
}

pub fn resolve_addr(
    repo: &Path,
    arch: &str,
    pc: &str,
    mp: bool,
    reloc: Option<&str>,
) -> Option<String> {
    resolve_addr_in(repo, arch, pc, mp, reloc, None)
}
/// `index`: a symbols tsv for a kernel image that is not this tree's build (an
/// evidence dir's saved `ntkrnlmp.exe`); it replaces the `--mp` choice.
fn resolve_addr_in(
    repo: &Path,
    arch: &str,
    pc: &str,
    mp: bool,
    reloc: Option<&str>,
    index: Option<&Path>,
) -> Option<String> {
    let tool = repo.join("qemu/addr2sym.sh");
    if !tool.is_file() {
        return None;
    }
    let mut cmd = Command::new("bash");
    cmd.arg(&tool).arg(arch);
    if let Some(r) = reloc.filter(|s| !s.is_empty()) {
        cmd.args(["--reloc", r]);
    }
    if let Some(i) = index {
        cmd.arg("--index").arg(i);
    } else if mp {
        cmd.arg("--mp");
    }
    cmd.arg(pc).current_dir(repo);
    let output = vibeos_build::process::capture(&mut cmd, 30).ok()?;
    let out = output.stdout.trim();
    if out.is_empty() {
        return None;
    }
    if let Some(offset) = re(r"\+(\d+)\b")
        .captures(out)
        .and_then(|c| c[1].parse::<u64>().ok())
        .filter(|n| *n > MAX_OFFSET)
    {
        return Some(format!(
            "{pc} -> (no symbol: nearest is {offset:#x} away — outside any function)"
        ));
    }
    Some(format!("{pc} -> {out}"))
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Module {
    pub base: u64,
    pub end: u64,
    pub name: String,
    pub path: String,
    pub unique: bool,
}
pub fn load_modules(repo: &Path, arch: &str) -> Vec<Module> {
    let Ok(text) = fs::read_to_string(repo.join(format!("qemu/modules-{arch}.tsv"))) else {
        return Vec::new();
    };
    py_lines(&text)
        .iter()
        .filter_map(|l| {
            let p: Vec<_> = l.split('\t').collect();
            if p.len() != 5 {
                return None;
            }
            Some(Module {
                base: hex(p[0])?,
                end: hex(p[1])?,
                name: p[2].into(),
                path: p[3].into(),
                unique: p[4] == "unique",
            })
        })
        .collect()
}
fn symbol_hit(text: &str, module: Option<&str>, addr: u64) -> Option<(String, u64, String)> {
    let mut best = None;
    for l in text.lines() {
        let p: Vec<_> = l.split('\t').collect();
        if p.len() != 4 {
            continue;
        }
        if module.is_some_and(|m| p[0] != m) {
            if best.is_some() {
                break;
            }
            continue;
        }
        let Some(a) = hex(p[1]) else {
            continue;
        };
        if a <= addr && best.as_ref().is_none_or(|(_, b, _)| a > *b) {
            best = Some((p[2].into(), a, p[3].into()));
        }
    }
    best
}
pub fn lookup_symbol(
    repo: &Path,
    arch: &str,
    module: &str,
    addr: u64,
) -> Option<(String, u64, String)> {
    let t = fs::read_to_string(repo.join(format!("qemu/symbols-{arch}-user.tsv"))).ok()?;
    symbol_hit(&t, Some(module), addr)
}
pub fn lookup_symbol_live(
    repo: &Path,
    arch: &str,
    module: &Module,
    addr: u64,
) -> Option<(String, u64, String)> {
    let mut c = Command::new("bash");
    c.arg(repo.join("qemu/build-user-index.sh"))
        .arg(arch)
        .arg("--one")
        .arg(repo.join(&module.path))
        .current_dir(repo);
    let out = vibeos_build::process::capture(&mut c, 30).ok()?;
    if out.code != 0 {
        return None;
    }
    symbol_hit(&out.stdout, None, addr)
}
fn all_identical(repo: &Path, modules: &[Module]) -> bool {
    let mut digests = BTreeSet::new();
    for m in modules {
        let Ok(b) = fs::read(repo.join(&m.path)) else {
            return false;
        };
        digests.insert(format!("{:x}", Sha256::digest(&b)));
    }
    digests.len() == 1
}
pub fn symbol_resolve(
    repo: &Path,
    arch: &str,
    mut addr: u64,
    want: Option<&str>,
    offset: bool,
) -> String {
    let modules = load_modules(repo, arch);
    if modules.is_empty() {
        return format!("{addr:#x} -> (no index; run qemu/build-user-index.sh {arch})");
    }
    let mut candidates: Vec<_> = modules
        .into_iter()
        .filter(|m| {
            want.map(|w| m.name.eq_ignore_ascii_case(w))
                .unwrap_or(m.base <= addr && addr < m.end)
        })
        .collect();
    if candidates.is_empty() {
        return if let Some(w) = want {
            format!("{addr:#x} -> (no module named {w} in the {arch} index)")
        } else {
            format!("{addr:#x} -> (no user-mode module covers this address)")
        };
    }
    let identical = candidates.len() > 1 && all_identical(repo, &candidates);
    if identical {
        candidates.truncate(1);
    }
    let unique: Vec<_> = candidates
        .iter()
        .filter(|m| want.is_some() || identical || m.unique)
        .collect();
    if unique.is_empty() {
        let names: BTreeSet<_> = candidates.iter().map(|m| m.name.clone()).collect();
        let names = names.into_iter().take(6).collect::<Vec<_>>().join(", ");
        return format!(
            "{addr:#x} -> (ambiguous: {} modules share this base — {names}{}; pass --module)",
            candidates.len(),
            if candidates.len() > 6 { ", ..." } else { "" }
        );
    }
    if unique.len() > 1 {
        let names: BTreeSet<_> = unique.iter().map(|m| m.name.clone()).collect();
        return format!(
            "{addr:#x} -> (overlapping modules: {}; pass --module)",
            names.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    let m = unique[0];
    if offset || want.is_some_and(|_| addr < m.base) {
        let Some(a) = addr.checked_add(m.base) else {
            return format!("{addr:#x} -> (address overflow)");
        };
        addr = a;
    }
    let hit = lookup_symbol(repo, arch, &m.name, addr).or_else(|| {
        if want.is_some() || identical {
            lookup_symbol_live(repo, arch, m, addr)
        } else {
            None
        }
    });
    let Some((name, sym_addr, src)) = hit else {
        return format!(
            "{addr:#x} -> {}+{:#x} (no symbol table entry)",
            m.name,
            addr.saturating_sub(m.base)
        );
    };
    let off = addr - sym_addr;
    if off > 0x20000 {
        return format!(
            "{addr:#x} -> {}+{:#x} (no symbol: nearest is {off:#x} away — outside any function)",
            m.name,
            addr.saturating_sub(m.base)
        );
    }
    format!(
        "{addr:#x} -> {}!{name}+{off:#x}{}",
        m.name,
        if src.is_empty() || src == "-" {
            String::new()
        } else {
            format!("  {src}")
        }
    )
}
/// Is `addr` in the kernel half of the address space? Such an address is never in
/// the user-mode index, and resolving it there measured the distance from a user
/// module's base (`ntkrnlmp.exe+0xfffff800000f8e5e`).
pub fn is_kernel_va(arch: &str, addr: u64) -> bool {
    // i386 has no kernel (x64-primary-plan.md D1): every i386 address is a WoW64 process's,
    // and a large-address-aware one's user space reaches 4 GB.
    !arch.starts_with("i386") && addr >= 0xffff_8000_0000_0000
}
pub fn is_kernel_module(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "ntoskrnl.exe" | "ntkrnlmp.exe"
    )
}
/// Where the indexes for saved kernel images live: keyed by content, so a second
/// lookup against the same evidence is free and a different binary never reuses one.
fn image_index(
    repo: &Path,
    arch: &str,
    image: &Path,
) -> std::result::Result<std::path::PathBuf, String> {
    let bytes =
        fs::read(image).map_err(|e| format!("cannot read --image {}: {e}", image.display()))?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let dir = std::env::temp_dir().join("vibeos-sym-index");
    let out = dir.join(format!("{arch}-{}.tsv", &digest[..16]));
    if out.is_file() {
        return Ok(out);
    }
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let mut c = Command::new("bash");
    c.arg(repo.join("qemu/build-index.sh"))
        .args([arch, "--one"])
        .arg(image)
        .arg(&out)
        .current_dir(repo);
    let run = vibeos_build::process::capture(&mut c, 120).map_err(|e| e.to_string())?;
    if run.code != 0 || !out.is_file() {
        let _ = fs::remove_file(&out);
        return Err(format!(
            "indexing {} failed: {}",
            image.display(),
            run.stderr.trim()
        ));
    }
    Ok(out)
}
/// The module a runtime kernel-mode address falls in, from the boot's `[MODBASE] <name>
/// base=<hex> size=<hex>` lines (sysldr.rs). The last line covering it wins, so a
/// module unloaded and another loaded at the same base resolves to the later one.
fn module_at(serial: &str, addr: u64) -> Option<(String, u64)> {
    re(r"(?m)^\[MODBASE\] (\S+) base=(?:0x)?([0-9a-fA-F]+) size=(?:0x)?([0-9a-fA-F]+)")
        .captures_iter(serial)
        .filter_map(|c| Some((c[1].to_string(), hex(&c[2])?, hex(&c[3])?)))
        .filter(|(_, base, size)| (*base..base.saturating_add(*size)).contains(&addr))
        .last()
        .map(|(name, base, _)| (name, base))
}
/// Whether a boot's kernel is ntkrnlmp, as the kernel itself says (`[KRNLBASE] this kernel is`).
/// The name of the file the loader read settles it only when that is ntkrnlmp.exe: an installed
/// system has the multiprocessor kernel under the name ntoskrnl.exe. None: the log doesn't say.
/// The last line wins, since a serial can hold more than one boot.
pub fn booted_kernel_is_mp(serial: &str) -> Option<bool> {
    let lines =
        re(r"(?i)(\[KRNLBASE\] this kernel is |\[FLDR\] load \S*[\\/])(ntkrnlmp|ntoskrnl)\.exe");
    match lines.captures_iter(serial).last() {
        Some(c) if c[2].eq_ignore_ascii_case("ntkrnlmp") => Some(true),
        Some(c) => c[1]
            .to_ascii_uppercase()
            .starts_with("[KRNLBASE]")
            .then_some(false),
        // Neither line (a cut log): the name alone, which only the MP kernel has.
        None => serial.contains("ntkrnlmp.exe").then_some(true),
    }
}
/// What a tool says instead of a function's name when it can't tell the two kernels apart.
pub const UNKNOWN_KERNEL: &str = "(the log doesn't say which kernel booted, and ntoskrnl.exe is the name of both on an installed system: pass --module ntkrnlmp.exe or --image)";
/// The kernel to look symbols up in: the one that booted, or the only one that is built. None when
/// both are built and nothing says which one it was.
pub fn kernel_choice(repo: &Path, arch: &str, mp: Option<bool>) -> Option<bool> {
    let arch = crate::smoke_run::base_arch(arch);
    let built = |file: &str| repo.join(format!("build-{arch}/ntoskrnl/{file}")).exists();
    mp.or_else(
        || match (built("ntoskrnl.exe"), built("ntkrnlmp/ntkrnlmp.exe")) {
            (true, true) => None,
            (_, mp) => Some(mp),
        },
    )
}
/// Whether the kernel that booted is ntkrnlmp, when the evidence says: `--image`'s name, an
/// explicit `ntkrnlmp.exe` module, or the boot's own log. `ntoskrnl.exe` as a module proves
/// nothing, since that is the bugcheck printer's label for both kernels.
fn kernel_is_mp(module: Option<&str>, image: Option<&Path>, serial: Option<&str>) -> Option<bool> {
    if let Some(i) = image {
        return Some(i.to_string_lossy().to_ascii_lowercase().contains("ntkrnlmp"));
    }
    if module.is_some_and(|m| m.eq_ignore_ascii_case("ntkrnlmp.exe")) {
        return Some(true);
    }
    booted_kernel_is_mp(serial?)
}
/// SizeOfImage from a PE's optional header (same offset in PE32 and PE32+).
fn pe_size_of_image(path: &Path) -> Option<u64> {
    let b = fs::read(path).ok()?;
    let lfanew = u32::from_le_bytes(b.get(0x3c..0x40)?.try_into().ok()?) as usize;
    if b.get(lfanew..lfanew + 4)? != b"PE\0\0" {
        return None;
    }
    let opt = lfanew + 24;
    Some(u32::from_le_bytes(b.get(opt + 56..opt + 60)?.try_into().ok()?) as u64)
}
/// Resolve a kernel address. The kernel is relocated at boot, so a runtime VA needs
/// the base that boot printed (`[KRNLBASE]` in its serial log, or `--kernel-base`);
/// without one this declines instead of guessing. `offset` means `addr` is an RVA
/// (`ntkrnlmp.exe+0x12d10`, as a bugcheck prints it), which needs no base.
#[allow(clippy::too_many_arguments)]
pub fn kernel_resolve(
    repo: &Path,
    arch: &str,
    addr: u64,
    module: Option<&str>,
    offset: bool,
    serial: Option<&Path>,
    kernel_base: Option<u64>,
    image: Option<&Path>,
) -> String {
    let serial_text = match serial {
        Some(p) => match fs::read(p) {
            Ok(b) => Some(String::from_utf8_lossy(&b).into_owned()),
            Err(e) => return format!("{addr:#x} -> (cannot read --serial {}: {e})", p.display()),
        },
        None => None,
    };
    let (pc, reloc) = if offset {
        (PE_BASE.saturating_add(addr), None)
    } else if let Some(b) = kernel_base {
        let r = if b >= PE_BASE {
            format!("{:#x}", b - PE_BASE)
        } else {
            format!("-0x{:x}", PE_BASE - b)
        };
        (addr, Some(r))
    } else if let Some(t) = &serial_text {
        if !re(KERNEL_BASE).is_match(t) {
            return format!(
                "{addr:#x} -> (kernel address, but the --serial log has no [KRNLBASE] line; pass --kernel-base)"
            );
        }
        (addr, kernel_relocation(arch, t))
    } else {
        return format!(
            "{addr:#x} -> (kernel address: the kernel is relocated at boot; pass --serial <that boot's serial log> or --kernel-base <its [KRNLBASE]>)"
        );
    };
    let index = match image.map(|i| image_index(repo, arch, i)).transpose() {
        Ok(i) => i,
        Err(e) => return format!("{addr:#x} -> ({e})"),
    };
    // UP or MP. The bugcheck printer labels BOTH kernels "ntoskrnl.exe" (the loader's name for
    // the kernel module), so `--module ntoskrnl.exe` says nothing about which one booted.
    // Taking it literally read the UP image for an -smp 2 boot, whose `.data` sits 0x6300
    // lower, and put a NonPagedPool free-list head "inside KdbBreakPoints" (amd64-bios 0x19,
    // 2026-12-04). Decide from evidence, in order: the image itself, an explicit
    // `ntkrnlmp.exe`, the boot's own log. With none of those, refuse when both kernels exist
    // instead of guessing UP.
    let Some(mp) = kernel_choice(
        repo,
        arch,
        kernel_is_mp(module, image, serial_text.as_deref()),
    ) else {
        return match serial {
            Some(_) => format!("{addr:#x} -> {UNKNOWN_KERNEL}"),
            None => format!(
                "{addr:#x} -> (which kernel booted? a bugcheck labels the MP kernel \"ntoskrnl.exe\" too: pass --serial <that boot's serial log>, --module ntkrnlmp.exe, or --image)"
            ),
        };
    };
    let shown = if offset {
        format!("{}+{addr:#x}", module.unwrap_or("kernel"))
    } else {
        format!("{addr:#x}")
    };
    // Bound the lookup by the image itself: a kernel-half address in the HAL or a
    // driver otherwise lands before or past ntoskrnl's file VAs, and the nearest symbol
    // below it is an absolute constant (`fffff8000024afd6` came back as
    // `ntkrnlmp.exe!EFLAGS_ID_MASK+0x4afd6`).
    let image_path = image.map(Path::to_path_buf).unwrap_or_else(|| {
        repo.join(if mp {
            format!("build-{arch}/ntoskrnl/ntkrnlmp/ntkrnlmp.exe")
        } else {
            format!("build-{arch}/ntoskrnl/ntoskrnl.exe")
        })
    });
    // A log from an earlier build read against this tree's newer kernel names some
    // unrelated function at every address, and reads exactly like a right answer.
    if let (None, Some(log)) = (image, serial) {
        let mtime = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        if let (Some(k), Some(l)) = (mtime(&image_path), mtime(log)) {
            if k > l {
                return format!(
                    "{shown} -> (this tree's {} was built after that serial log was written: pass --image <the kernel that booted>)",
                    image_path.display()
                );
            }
        }
    }
    let Some(size) = pe_size_of_image(&image_path) else {
        return format!(
            "{shown} -> (cannot read {} to bound the lookup; pass --image)",
            image_path.display()
        );
    };
    let file_va = match reloc.as_deref() {
        None => Some(pc),
        Some(r) => match r.strip_prefix('-') {
            Some(neg) => hex(neg.trim_start_matches("0x")).and_then(|d| pc.checked_add(d)),
            None => hex(r.trim_start_matches("0x")).and_then(|d| pc.checked_sub(d)),
        },
    };
    let Some(file_va) = file_va.filter(|v| (PE_BASE..PE_BASE + size).contains(v)) else {
        // Another kernel-mode module: the boot printed where each one landed.
        if let Some((name, base)) = serial_text.as_deref().and_then(|t| module_at(t, addr)) {
            return format!(
                "{shown} = {}",
                symbol_resolve(repo, arch, addr - base, Some(&name), true)
            );
        }
        return format!(
            "{shown} -> (outside {} [file va {PE_BASE:#x}+{size:#x}]: another kernel-mode module, e.g. the HAL or a driver)",
            if mp { "ntkrnlmp.exe" } else { "ntoskrnl.exe" }
        );
    };
    let _ = file_va;
    let pc_text = format!("{pc:#x}");
    match resolve_addr_in(repo, arch, &pc_text, mp, reloc.as_deref(), index.as_deref()) {
        Some(line) => {
            let image_name = if mp { "ntkrnlmp.exe" } else { "ntoskrnl.exe" };
            let tail = line.split_once(" -> ").map_or(line.as_str(), |(_, t)| t);
            // addr2sym prints `<file va>\t<symbol>+<decimal>\t<source>`.
            let cols: Vec<_> = tail.split('\t').collect();
            match cols.as_slice() {
                [va, sym, src @ ..] if !sym.contains("<no symbol>") => {
                    let (name, off) = sym.rsplit_once('+').unwrap_or((sym, "0"));
                    let off = off.parse::<u64>().unwrap_or(0);
                    let src = src.first().filter(|s| !s.is_empty() && **s != "-");
                    format!(
                        "{shown} -> {image_name}!{name}+{off:#x}  (file va 0x{}){}",
                        va.trim_start_matches('0'),
                        src.map(|s| format!("  {s}")).unwrap_or_default()
                    )
                }
                _ => format!("{shown} -> {image_name} {tail}"),
            }
        }
        None => format!("{shown} -> (kernel lookup failed: qemu/addr2sym.sh {arch} gave nothing)"),
    }
}
pub fn resolve_in_module(repo: &Path, arch: &str, pc: &str, module: &str, rva: u64) -> String {
    let found = load_modules(repo, arch)
        .into_iter()
        .find(|m| m.name.eq_ignore_ascii_case(module));
    let Some(m) = found else {
        return format!("{pc} -> {module}+{rva:#x} (module not in the {arch} user index; run qemu/build-user-index.sh {arch}, then ./vibeos-cli sym)");
    };
    format!(
        "{pc} = {}",
        symbol_resolve(repo, arch, m.base.saturating_add(rva), Some(module), false)
    )
}
pub fn symbolicate_pc(repo: &Path, arch: &str, serial: &str) -> Option<String> {
    let mod_off = faulting_module_offset(serial);
    let pc =
        faulting_pc(serial).or_else(|| mod_off.as_ref().map(|(m, r)| format!("{m}+{r:#x}")))?;
    if let Some((module, rva)) = &mod_off {
        if !matches!(
            module.to_ascii_lowercase().as_str(),
            "ntoskrnl.exe" | "ntkrnlmp.exe"
        ) {
            return Some(resolve_in_module(repo, arch, &pc, module, *rva));
        }
    }
    let reloc = if mod_off.is_some() {
        None
    } else {
        kernel_relocation(arch, serial)
    };
    let pc = mod_off
        .as_ref()
        .map(|(_, r)| format!("{:#x}", PE_BASE + r))
        .unwrap_or(pc);
    let module = mod_off.as_ref().map(|(m, _)| m.as_str());
    let Some(mp) = kernel_choice(repo, arch, kernel_is_mp(module, None, Some(serial))) else {
        return Some(format!("{pc} -> {UNKNOWN_KERNEL}"));
    };
    resolve_addr(repo, arch, &pc, mp, reloc.as_deref())
}
pub fn symbolicate_cpu_state(
    repo: &Path,
    arch: &str,
    state: &str,
    mp: bool,
    serial: &str,
) -> Vec<String> {
    let reloc = kernel_relocation(arch, serial);
    let mp = kernel_choice(
        repo,
        arch,
        if mp {
            Some(true)
        } else {
            booted_kernel_is_mp(serial)
        },
    );
    // A hung CPU is as often in a driver as in the kernel: a 2026-12-05 amd64-bios hang sat
    // in usbport.sys and HAL and printed "no symbol ... outside any function" for both,
    // with the boot's own [MODBASE] lines naming the module one regex away.
    let resolve = |p: &str| match hex(p.trim_start_matches("0x"))
        .and_then(|addr| module_at(serial, addr).map(|m| (addr, m)))
        .filter(|(_, (name, _))| !is_kernel_image(name))
    {
        Some((addr, (name, base))) => format!(
            "{p} = {}",
            symbol_resolve(repo, arch, addr - base, Some(&name), true)
        ),
        None => match mp {
            Some(mp) => resolve_addr(repo, arch, p, mp, reloc.as_deref())
                .unwrap_or(format!("{p} -> (unresolved)")),
            None => format!("{p} -> {UNKNOWN_KERNEL}"),
        },
    };
    let mut out = Vec::new();
    for (cpu, pc) in cpu_pcs(state) {
        out.push(format!("CPU#{cpu} {}", resolve(&format!("0x{pc}"))));
    }
    for (cpu, depth, ret) in cpu_frames(state) {
        out.push(format!("CPU#{cpu}   #{depth} {}", resolve(&format!("0x{ret}"))));
    }
    out
}
fn is_kernel_image(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().as_str(), "ntoskrnl.exe" | "ntkrnlmp.exe")
}
pub fn dispatch(root: &Path, request: &Value) -> Result<Value> {
    let a = args(request);
    let op = string(request, "op")?;
    let serial = || string(a, "serial");
    let state = || string(a, "state");
    let default = known_flakes();
    let catalog = a.get("known_flakes").unwrap_or(&default);
    Ok(match op {
        "verdict_known_flakes" => default,
        "verdict_flake_note" => json!(flake_note(a.get("flake").filter(|v| !v.is_null()))),
        "verdict_match_known_flake" => json!(match_known_flake(
            serial()?,
            opt_string(a, "code"),
            string(a, "when")?,
            catalog
        )),
        "verdict_wedge_evidence" => wedge_evidence(serial()?),
        "verdict_kernel_asserts" => json!(kernel_asserts(serial()?)),
        "verdict_classify" => classify(
            serial()?,
            bool_arg(a, "reached"),
            opt_string(a, "fail_marker"),
            opt_string(a, "debugcon"),
            opt_string(a, "debugcon_raw").unwrap_or(""),
            catalog,
        ),
        "verdict_post_boot_check" => post_boot_check(
            serial()?,
            opt_string(a, "debugcon_raw").unwrap_or(""),
            catalog,
        ),
        "verdict_kernel_runtime_base" => json!(kernel_runtime_base(serial()?)),
        "verdict_kernel_relocation" => json!(kernel_relocation(string(a, "arch")?, serial()?)),
        "verdict_faulting_module_offset" => json!(faulting_module_offset(serial()?)),
        "verdict_faulting_pc" => json!(faulting_pc(serial()?)),
        "verdict_cpu_pcs" => json!(cpu_pcs(state()?)),
        "verdict_cpu_sps" => json!(cpu_sps(state()?)),
        "verdict_cpu_fps" => json!(cpu_fps(state()?)),
        "verdict_cpu_frames" => json!(cpu_frames(state()?)),
        "verdict_cpu_kernel_at_user_pc" => json!(cpu_kernel_at_user_pc(state()?)),
        "verdict_guest_interrupt_time" => json!(guest_interrupt_time(state()?)),
        "verdict_resolve_addr" => json!(resolve_addr(
            root,
            string(a, "arch")?,
            string(a, "pc")?,
            bool_arg(a, "mp"),
            opt_string(a, "reloc")
        )),
        "verdict_resolve_in_module" => json!(resolve_in_module(
            root,
            string(a, "arch")?,
            string(a, "pc")?,
            string(a, "module")?,
            a["rva"].as_u64().ok_or("missing RVA")?
        )),
        "verdict_symbolicate_pc" => json!(symbolicate_pc(root, string(a, "arch")?, serial()?)),
        "verdict_symbolicate_cpu_state" => json!(symbolicate_cpu_state(
            root,
            string(a, "arch")?,
            state()?,
            bool_arg(a, "mp"),
            opt_string(a, "serial").unwrap_or("")
        )),
        "verdict_symbol_load_modules" => json!(load_modules(root, string(a, "arch")?)),
        "verdict_symbol_resolve" => json!(symbol_resolve(
            root,
            string(a, "arch")?,
            a["addr"].as_u64().ok_or("missing address")?,
            opt_string(a, "want_module"),
            bool_arg(a, "offset")
        )),
        "verdict_symbol_kernel_resolve" => json!(kernel_resolve(
            root,
            string(a, "arch")?,
            a["addr"].as_u64().ok_or("missing address")?,
            opt_string(a, "module"),
            bool_arg(a, "offset"),
            opt_string(a, "serial").map(Path::new),
            opt_string(a, "kernel_base")
                .map(|b| hex(b.trim_start_matches("0x")).ok_or("bad --kernel-base"))
                .transpose()?,
            opt_string(a, "image").map(Path::new)
        )),
        "verdict_symbol_is_kernel_va" => json!(is_kernel_va(
            string(a, "arch")?,
            a["addr"].as_u64().ok_or("missing address")?
        )),
        "verdict_symbol_lookup" => json!(lookup_symbol(
            root,
            string(a, "arch")?,
            string(a, "module")?,
            a["addr"].as_u64().ok_or("missing address")?
        )),
        "verdict_symbol_lookup_live" => json!(lookup_symbol_live(
            root,
            string(a, "arch")?,
            &serde_json::from_value(a["module"].clone())?,
            a["addr"].as_u64().ok_or("missing address")?
        )),
        "verdict_symbol_all_identical" => json!(all_identical(
            root,
            &serde_json::from_value::<Vec<Module>>(a["modules"].clone())?
        )),
        "verdict_symbol_index_stale" => {
            let index = root.join(format!("qemu/symbols-{}-user.tsv", string(a, "arch")?));
            let iso = root.join(format!("build-{}/livecd.iso", string(a, "arch")?));
            json!(if !index.is_file() {
                true
            } else if !iso.is_file() {
                false
            } else {
                fs::metadata(iso)?.modified()? > fs::metadata(index)?.modified()?
            })
        }
        _ => return Err(Error::new(format!("unknown verdict operation {op}"))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_kernel_label_alone_does_not_pick_the_up_image() {
        let mp_boot = "[FLDR] load multi(0)disk(0)rdisk(0)partition(1)\\reactos\\system32\\ntkrnlmp.exe\n";
        let says_mp = "[KRNLBASE] this kernel is ntkrnlmp.exe\n";
        let says_up = "[KRNLBASE] this kernel is ntoskrnl.exe\n";
        // What an installed system's loader prints, whichever kernel setup put there.
        let installed = "[FLDR] load /reactos/system32/ntoskrnl.exe\n";
        let up_boot = &format!("{installed}{says_up}");
        assert_eq!(
            kernel_is_mp(
                Some("ntoskrnl.exe"),
                None,
                Some(&format!("{installed}{says_mp}"))
            ),
            Some(true)
        );
        // The file name alone settles nothing, not even after an earlier boot that said which it was.
        assert_eq!(
            kernel_is_mp(Some("ntoskrnl.exe"), None, Some(installed)),
            None
        );
        assert_eq!(
            kernel_is_mp(None, None, Some(&format!("{mp_boot}{says_mp}{installed}"))),
            None
        );
        // The bugcheck's "ntoskrnl.exe" label must not override what the loader loaded.
        assert_eq!(kernel_is_mp(Some("ntoskrnl.exe"), None, Some(mp_boot)), Some(true));
        assert_eq!(kernel_is_mp(Some("ntoskrnl.exe"), None, Some(up_boot)), Some(false));
        // No evidence: undecided (the caller refuses when both kernels exist).
        assert_eq!(kernel_is_mp(Some("ntoskrnl.exe"), None, None), None);
        assert_eq!(kernel_is_mp(Some("ntkrnlmp.exe"), None, None), Some(true));
        assert_eq!(kernel_is_mp(None, Some(Path::new("/x/ntkrnlmp/ntkrnlmp.exe")), Some(up_boot)), Some(true));
        // The last boot in a serial wins.
        assert_eq!(kernel_is_mp(None, None, Some(&format!("{up_boot}{mp_boot}"))), Some(true));
    }

    #[test]
    fn fatal_precedence_and_post_marker_checks() {
        let c = known_flakes();
        let s = "BugCheck 0xF4\npanicked at 'oops', x.rs:7\n";
        assert_eq!(
            classify(s, false, Some("bad"), None, "", &c)["classification"],
            "RUST_PANIC"
        );
        assert_eq!(
            post_boot_check("marker\n", "PANIC:ke/wait.rs:99\n", &c)["panic_loc"],
            "ke/wait.rs:99"
        );
        assert!(post_boot_check("shell ready\n", "", &c).is_null());
    }
    #[test]
    fn loader_panic_on_debugcon_is_a_rust_panic_not_a_hang() {
        let c = known_flakes();
        let v = classify(
            "[FLDR] load bootvid.dll\n",
            false,
            None,
            None,
            "\n!!FREELDR-RUST-PANIC@freeldr-rust/src/wlmemory.rs:120\n  msg: misaligned pointer dereference\n",
            &c,
        );
        assert_eq!(v["classification"], "RUST_PANIC");
        assert_eq!(v["panic_loc"], "freeldr-rust/src/wlmemory.rs:120");
        assert!(v["salient"][0]
            .as_str()
            .unwrap()
            .contains("wlmemory.rs:120: misaligned pointer dereference"));
    }
    /// A catalog for the matcher's own tests, now that the real one is empty: the retired
    /// i386 win32k signature, pinned to one RVA.
    fn test_catalog() -> Value {
        json!([{
            "name":"win32k_av_0x1e", "when":"bugcheck", "code":"0x0000001E",
            "any":["win32k.sys+0x65EE1"], "note":"test signature"
        }])
    }
    #[test]
    fn the_i386_flake_rule_is_retired() {
        let serial = "*** BUGCHECK: 0x0000001E win32k.sys+0x65EE1";
        assert!(match_known_flake(serial, Some("0x0000001E"), "bugcheck", &known_flakes()).is_none());
    }
    #[test]
    fn no_broad_flake_matching() {
        let c = test_catalog();
        assert_eq!(
            classify(
                "*** BUGCHECK: 0x0000001E win32k.sys+0x65EE1",
                false,
                None,
                None,
                "",
                &c
            )["classification"],
            "KNOWN_FLAKE"
        );
        assert_eq!(
            classify(
                "*** BUGCHECK: 0x0000001E win32k.sys+0x65EE2",
                false,
                None,
                None,
                "",
                &c
            )["classification"],
            "BUGCHECK"
        );
    }
    #[test]
    fn fault_parameter_and_cpu_slicing() {
        let s="PC=0x1234\n*** BUGCHECK: 0x0000001E (0xc0000005, 0xffff800004001234, 0x0, 0x0)\n***   P2 = ntoskrnl.exe+0x1234\n";
        assert_eq!(faulting_pc(s).as_deref(), Some("0xffff800004001234"));
        assert_eq!(
            faulting_module_offset(s),
            Some(("ntoskrnl.exe".into(), 0x1234))
        );
        let state = "CPU#0\n PC=ffff800000001234\nCPU#1\n PC=0000000000001234 PSTATE=00000005\n";
        assert_eq!(cpu_pcs(state).len(), 2);
        assert_eq!(
            cpu_kernel_at_user_pc(state),
            vec![(1, "0000000000001234".into())]
        );
    }
    #[test]
    fn of_two_bugchecks_the_first_names_the_crash() {
        let first = "*** BUGCHECK: 0x0000001E (0xc0000005, 0xffff800004001234, 0x0, 0x0)\n";
        let sidecar = "***   P2 = first.sys+0x1234\n";
        let second = "*** BUGCHECK: 0x0000001E (0xc0000005, 0xffff800004005678, 0x0, 0x0)\n***   P2 = second.sys+0x5678\n";
        // The first report twice, as some paths print it, then another bugcheck.
        for log in [
            format!("{first}{sidecar}{second}"),
            format!("{first}{first}{sidecar}{second}"),
        ] {
            assert_eq!(faulting_pc(&log).as_deref(), Some("0xffff800004001234"));
            let module = faulting_module_offset(&log);
            assert_eq!(module, Some(("first.sys".into(), 0x1234)));
        }
    }
    #[test]
    fn faulting_driver_uses_driver_index_and_module_relative_address() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("qemu")).unwrap();
        fs::write(
            root.path().join("qemu/modules-amd64.tsv"),
            "10000\t90000\tndis.sys\tdrivers/ndis.sys\tunique\n",
        )
        .unwrap();
        fs::write(
            root.path().join("qemu/symbols-amd64-user.tsv"),
            "ndis.sys\t10020\tDriverFault\tndis.rs:7\n",
        )
        .unwrap();
        let serial="*** BUGCHECK: 0x1E (0xc0000005, 0xfffff88000010020, 0x0, 0x0)\n***   P2 = ndis.sys+0x20\n";
        let resolved = symbolicate_pc(root.path(), "amd64", serial).unwrap();
        assert!(resolved.contains("ndis.sys!DriverFault+0x0"), "{resolved}");
        assert!(!resolved.contains("ntoskrnl"));
    }
    #[test]
    fn sym_bounds_by_size_of_image_and_declines_a_stale_log() {
        let root = tempfile::tempdir().unwrap();
        let mut pe = vec![0u8; 0x200];
        pe[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        pe[0x80 + 24 + 56..0x80 + 24 + 60].copy_from_slice(&0xa72000u32.to_le_bytes());
        let log = root.path().join("serial.log");
        fs::write(&log, "[KRNLBASE] ntoskrnl runtime base=fffff80000400000\n").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let img = root
            .path()
            .join("build-amd64/ntoskrnl/ntkrnlmp/ntkrnlmp.exe");
        fs::create_dir_all(img.parent().unwrap()).unwrap();
        fs::write(&img, &pe).unwrap();
        assert_eq!(pe_size_of_image(&img), Some(0xa72000));
        let out = kernel_resolve(
            root.path(),
            "amd64",
            0xfffff8000046c5ea,
            Some("ntkrnlmp.exe"),
            false,
            Some(&log),
            None,
            None,
        );
        assert!(out.contains("built after that serial log"), "{out}");
    }
    #[test]
    fn module_at_reads_modbase_lines_last_wins() {
        let log = "[MODBASE] hal.dll base=FFFFF80000200000 size=df000\n\
                   [MODBASE] old.sys base=FFFFF88075600000 size=100000\n\
                   [MODBASE] win32k.sys base=FFFFF88075600000 size=200000\n";
        assert_eq!(
            module_at(log, 0xfffff8000024afd6),
            Some(("hal.dll".into(), 0xfffff80000200000))
        );
        assert_eq!(
            module_at(log, 0xfffff88075684b20),
            Some(("win32k.sys".into(), 0xfffff88075600000))
        );
        assert_eq!(module_at(log, 0xfffff88090000000), None);
    }
    #[test]
    fn a_hung_cpu_in_a_driver_is_resolved_against_that_driver() {
        // The 2026-12-05 amd64-bios hang: CPU#0 in usbport.sys, the kernel not involved.
        let serial = "[MODBASE] ntoskrnl.exe base=fffff80000400000 size=416000\n\
                      [MODBASE] usbport.sys base=fffff80000bc5000 size=60000\n";
        let state = "CPU#0\nRAX=0 RIP=fffff80000bfa677 RFL=00000202\n";
        let root = tempfile::tempdir().unwrap();
        let out = symbolicate_cpu_state(root.path(), "amd64", state, true, serial);
        // No index in an empty repo, but the lookup went to usbport at RVA 0x35677,
        // not to the kernel's "outside any function".
        assert_eq!(out.len(), 1);
        assert!(out[0].starts_with("CPU#0 0xfffff80000bfa677 = 0x35677 "), "{}", out[0]);
        assert!(!out[0].contains("outside any function"), "{}", out[0]);
    }
    #[test]
    fn sym_routes_kernel_addresses_and_declines_without_a_base() {
        assert!(is_kernel_va("amd64", 0xfffff800004f8e5e));
        assert!(!is_kernel_va("amd64", 0x7ffb70078fd));
        assert!(!is_kernel_va("i386", 0x80c31000), "a WoW64 address above 2 GB");
        assert!(!is_kernel_va("i386", 0x7c800000));
        let root = tempfile::tempdir().unwrap();
        let out = kernel_resolve(
            root.path(),
            "amd64",
            0xfffff800004f8e5e,
            None,
            false,
            None,
            None,
            None,
        );
        assert!(out.contains("pass --serial"), "{out}");
        let log = root.path().join("serial.log");
        fs::write(&log, "no base here\n").unwrap();
        let out = kernel_resolve(
            root.path(),
            "amd64",
            0xfffff800004f8e5e,
            None,
            false,
            Some(&log),
            None,
            None,
        );
        assert!(out.contains("no [KRNLBASE] line"), "{out}");
    }
    #[test]
    fn kernel_symbolication_passes_relocation_and_mp_to_existing_authority() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("qemu")).unwrap();
        fs::write(
            root.path().join("qemu/addr2sym.sh"),
            "printf '%s ' \"$@\"\n",
        )
        .unwrap();
        let serial="ntkrnlmp.exe\n[KRNLBASE] ntoskrnl runtime base=fffff80000400000\nPC: 0xfffff80000401234\n";
        let out = symbolicate_pc(root.path(), "amd64", serial).unwrap();
        assert!(
            out.contains("amd64 --reloc 0xfffff80000000000 --mp 0xfffff80000401234"),
            "{out}"
        );
    }
    #[test]
    fn a_log_that_does_not_name_its_kernel_gets_no_function_name() {
        let root = tempfile::tempdir().unwrap();
        for (file, text) in [
            ("qemu/addr2sym.sh", "printf '%s ' \"$@\"\n"),
            ("build-amd64/ntoskrnl/ntoskrnl.exe", ""),
            ("build-amd64/ntoskrnl/ntkrnlmp/ntkrnlmp.exe", ""),
        ] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let old = "[FLDR] load /reactos/system32/ntoskrnl.exe\n[KRNLBASE] ntoskrnl runtime base=fffff80000400000\n";
        let fault = "PC: 0xfffff80000401234\n";
        let state = "CPU#0\nRAX=0 RIP=fffff80000401234 RFL=00000202\n";
        let both = |serial: &str| {
            let pc = symbolicate_pc(root.path(), "amd64", serial).unwrap();
            (
                pc,
                symbolicate_cpu_state(root.path(), "amd64", state, false, serial).remove(0),
            )
        };
        assert_eq!(kernel_choice(root.path(), "amd64-uefi", None), None);
        let (pc, cpu) = both(&format!("{old}{fault}"));
        assert!(
            pc.ends_with(UNKNOWN_KERNEL) && cpu.ends_with(UNKNOWN_KERNEL),
            "{pc}\n{cpu}"
        );
        let (pc, cpu) = both(&format!(
            "{old}[KRNLBASE] this kernel is ntkrnlmp.exe\n{fault}"
        ));
        assert!(
            pc.contains(" --mp ") && cpu.contains(" --mp "),
            "{pc}\n{cpu}"
        );
        let (pc, cpu) = both(&format!(
            "{old}[KRNLBASE] this kernel is ntoskrnl.exe\n{fault}"
        ));
        assert!(pc.contains("--reloc") && !pc.contains("--mp"), "{pc}");
        assert!(cpu.contains("--reloc") && !cpu.contains("--mp"), "{cpu}");
    }
    #[test]
    fn explicit_null_flake_phase_does_not_broaden_the_catalog() {
        assert!(match_known_flake(
            "needle",
            None,
            "bugcheck",
            &json!([{"when":null,"any":["needle"]}])
        )
        .is_none());
    }
}

#[cfg(test)]
mod damaged_bugcheck_tests {
    use super::*;
    #[test]
    fn pi5_interleaved_bugcheck_banner_remains_a_crash_after_desktop() {
        let serial="[EXPLORER] _tWinMain entered\n[WIN32K] shell ready\n*** BU[CME M: 0xhC0000eA ocx0sAddressSpa000\n, 0x000000000000000c, 0x0000000000000000, 0xfffff8001a91e7cc)\n***   P4 = ntoskrnl.exe+0x6F7CC\n";
        for v in [
            classify(serial, true, None, None, "", &json!([])),
            post_boot_check(serial, "", &json!([])),
        ] {
            assert_eq!(v["classification"], "BUGCHECK");
            assert!(
                v.get("bugcheck").is_none(),
                "cannot recover a numeric stop code from interleaved bytes"
            );
        }
    }
}
