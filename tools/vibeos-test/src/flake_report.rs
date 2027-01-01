//! `vibeos-cli flake-report`: the fleet's failures clustered by signature and graded FLAKE /
//! DETERMINISTIC / UNGRADED. The one copy: `tests/qemu/cli/flakes.py`'s `collect`, `grade`
//! and `flake_report` call these through `cli_report_flake_*`.
//!
//! A SAMPLE is one run. It carries the signatures it showed (`sigs`) and how much it
//! could have seen (`sees`):
//!   "all"    it completed: any signature it lacks, it OBSERVED to be absent
//!   "shape"  it died early: only whole-run signatures (lost boot, bugcheck) are
//!            observed absent -- it never reached the assertion a test-level one is about
//!   "own"    a failure whose signature we have, or a historical failure whose we do not:
//!            evidence FOR its own signature, never evidence AGAINST any other
//! Without this a lost boot at a commit "proves" every assertion there intermittent,
//! which is how a deterministic failure gets graded FLAKE.
use crate::cli_report::{conformance_signatures, run_signature};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// Refusals, not boots: the harness declined to run, so nothing about the OS was sampled.
const NOT_A_BOOT: [&str; 3] = ["STALE_MEDIA", "LADDER_NOT_STAGED", "RUN_INTERRUPTED"];
const COMPLETED: [&str; 2] = ["clean", "clean-but-ratchet-regression"];

fn is_in(v: &Value, set: &[&str]) -> bool {
    v.as_str().is_some_and(|s| set.contains(&s))
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn read_jsonl(path: &Path) -> Vec<Value> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// `time.mktime(time.strptime(<first two dash fields>, "%Y%m%d-%H%M%S"))`, 0 when it does
/// not parse. Local time, DST resolved by the C library as Python's mktime does.
pub fn run_id_epoch(run_id: &str) -> f64 {
    let stamp: Vec<&str> = run_id.split('-').take(2).collect();
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    if stamp.len() != 2 || !digits(stamp[0], 8) || !digits(stamp[1], 6) {
        return 0.0;
    }
    let n = |s: &str, a: usize, b: usize| s[a..b].parse::<i32>().unwrap_or(0);
    let (d, t) = (stamp[0], stamp[1]);
    let (mon, day, h, m, s) = (n(d, 4, 6), n(d, 6, 8), n(t, 0, 2), n(t, 2, 4), n(t, 4, 6));
    if !(1..=12).contains(&mon) || !(1..=31).contains(&day) || h > 23 || m > 59 || s > 61 {
        return 0.0;
    }
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    tm.tm_year = n(d, 0, 4) - 1900;
    tm.tm_mon = mon - 1;
    tm.tm_mday = day;
    tm.tm_hour = h;
    tm.tm_min = m;
    tm.tm_sec = s;
    tm.tm_isdst = -1;
    // SAFETY: mktime reads and normalizes a tm we own.
    let t = unsafe { libc::mktime(&mut tm) };
    if t == -1 {
        0.0
    } else {
        t as f64
    }
}

fn local_stamp(ts: f64) -> String {
    let t = ts as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: localtime_r/strftime on a tm and buffer we own.
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return String::new();
    }
    let mut buf = [0u8; 32];
    let n = unsafe {
        libc::strftime(
            buf.as_mut_ptr().cast(),
            buf.len(),
            c"%m-%d %H:%M".as_ptr(),
            &tm,
        )
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
    v.get(k).unwrap_or(&Value::Null)
}

/// Every smoke and conformance run since `since`, as samples.
pub fn collect(ledger: &Path, preserved: &Path, conf_rounds: &Path, since: f64) -> Vec<Value> {
    let mut samples = Vec::new();
    let ledger: Vec<Value> = read_jsonl(ledger)
        .into_iter()
        .filter(|r| num(get(r, "ts")) >= since)
        .collect();

    // smoke. Rows written before `sig` existed name no signature, so their failures come
    // from the preserved evidence dirs instead.
    let mut have_sig = std::collections::BTreeSet::new();
    for r in &ledger {
        if r["cmd"] != "smoke" || r["verdict"] == "NOT_RUN" || is_in(&r["classification"], &NOT_A_BOOT) {
            continue;
        }
        let green = is_in(&r["verdict"], &["OK", "WARN"]);
        let sig = get(r, "sig");
        if truthy(sig) && truthy(&r["run_id"]) {
            have_sig.insert(key(&[&r["run_id"]]));
        }
        samples.push(json!({
            "source": "smoke", "arch": get(r, "arch"), "head": get(r, "head"),
            "dirty": get(r, "dirty"), "ts": r.get("ts").cloned().unwrap_or(json!(0)),
            "sigs": if green || !truthy(sig) { json!([]) } else { json!([sig]) },
            "sees": if green { "all" } else { "own" },
            "where": get(r, "preserved"), "count": true,
        }));
    }
    let mut dirs: Vec<_> = std::fs::read_dir(preserved)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for d in dirs {
        let read = |n: &str| -> Option<Value> {
            serde_json::from_slice(&std::fs::read(d.join(n)).ok()?).ok()
        };
        let (Some(man), Some(summ)) = (read("manifest.json"), read("summary.json")) else {
            continue;
        };
        let rid = crate::cli_front::py_str(man.get("run_id").unwrap_or(&json!("")));
        let ts = run_id_epoch(&rid);
        if have_sig.contains(&key(&[&json!(rid)])) || ts < since || summ["command"] != "smoke" {
            continue;
        }
        if is_in(&summ["classification"], &NOT_A_BOOT) {
            continue;
        }
        if let Some(sig) = run_signature(&summ).filter(|s| !s.is_empty()) {
            // Its ledger row is already counted (as "own", sig unknown); this one only
            // contributes the signature, so it must not count as a second run.
            samples.push(json!({
                "source": "smoke", "arch": get(&man, "arch"), "head": get(&man, "head"),
                "dirty": get(&man, "dirty"), "ts": ts, "sigs": [sig], "sees": "own",
                "where": d, "count": false,
            }));
        }
    }

    // conformance. Ledger rows carry `sigs` from the commit that added them; before that
    // the flake farm's round corpus is the only record.
    let conf_rows: Vec<&Value> = ledger
        .iter()
        .filter(|r| r["cmd"] == "conformance" && r.get("sigs").is_some())
        .collect();
    let cutoff = conf_rows
        .iter()
        .map(|r| num(&r["ts"]))
        .fold(f64::INFINITY, f64::min);
    for r in read_jsonl(conf_rounds) {
        let ts = run_id_epoch(&crate::cli_front::py_str(r.get("ts").unwrap_or(&json!(""))));
        if !(since <= ts && ts < cutoff) {
            continue;
        }
        samples.push(json!({
            "source": "conformance", "arch": get(&r, "arch"), "head": get(&r, "sha"),
            "dirty": null, "ts": ts, "sigs": conformance_signatures(&r),
            "sees": if is_in(&r["shape"], &COMPLETED) { "all" } else { "shape" },
            "where": get(&r, "run_dir"), "count": true,
        }));
    }
    for r in conf_rows {
        let sigs = if truthy(&r["sigs"]) {
            r["sigs"].clone()
        } else {
            json!([])
        };
        samples.push(json!({
            "source": "conformance", "arch": get(r, "arch"), "head": get(r, "head"),
            "dirty": get(r, "dirty"), "ts": r["ts"], "sigs": sigs,
            "sees": if is_in(&r["classification"], &COMPLETED) { "all" } else { "shape" },
            "where": get(r, "preserved"), "count": true,
        }));
    }
    samples
}

fn run_level(sig: &str) -> bool {
    ["B:", "L:", "BUGCHECK", "stalled", "mass:"]
        .iter()
        .any(|p| sig.starts_with(p))
}

fn sigs(s: &Value) -> &[Value] {
    s["sigs"].as_array().map_or(&[], Vec::as_slice)
}

fn observed_absent(s: &Value, sig: &Value) -> bool {
    if sigs(s).contains(sig) {
        return false;
    }
    s["sees"] == "all" || (s["sees"] == "shape" && sig.as_str().is_some_and(run_level))
}

fn key(parts: &[&Value]) -> String {
    serde_json::to_string(parts).unwrap_or_default()
}

/// Per (source, arch, signature), graded at the commits it was seen on:
///   FLAKE          present in one run and OBSERVED absent in another, at one commit
///   DETERMINISTIC  present in every observing run (n>=2) at every commit it was seen on
///   UNGRADED       never more than one observing run at a commit where it occurred
/// Dirty-tree runs are set aside entirely: their commit does not name their code.
/// Rows of equal grade and count are ordered by (source, arch, signature); Python's
/// order there was its set iteration order, which varies with PYTHONHASHSEED.
pub fn grade(samples: &[Value]) -> Vec<Value> {
    let is_dirty = |s: &Value| s["dirty"] == true;
    let mut at: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let mut runs: BTreeMap<String, u64> = BTreeMap::new();
    for s in samples.iter().filter(|s| !is_dirty(s)) {
        at.entry(key(&[&s["source"], &s["arch"], &s["head"]]))
            .or_default()
            .push(s);
        if truthy(&s["count"]) {
            *runs.entry(key(&[&s["source"], &s["arch"]])).or_default() += 1;
        }
    }
    // (source, arch, sig) -> (the parts, clean hits, dirty count)
    type Cluster<'a> = (Vec<&'a Value>, Vec<&'a Value>, u64);
    let mut clusters: BTreeMap<String, Cluster> = BTreeMap::new();
    for s in samples {
        for sig in sigs(s) {
            let parts = vec![&s["source"], &s["arch"], sig];
            let c = clusters
                .entry(key(&parts))
                .or_insert_with(|| (parts, Vec::new(), 0));
            if is_dirty(s) {
                c.2 += 1;
            } else {
                c.1.push(s);
            }
        }
    }
    let order = |g: &str| match g {
        "FLAKE" => 0,
        "DETERMINISTIC" => 1,
        _ => 2,
    };
    let mut out = Vec::new();
    for (parts, hs, dirty) in clusters.into_values() {
        let (src, arch, sig) = (parts[0], parts[1], parts[2]);
        let mut heads: Vec<(String, &Value, u64)> = Vec::new();
        for s in &hs {
            let h = key(&[&s["head"]]);
            match heads.iter_mut().find(|e| e.0 == h) {
                Some(e) => e.2 += 1,
                None => heads.push((h, &s["head"], 1)),
            }
        }
        let (mut flaky, mut det, mut single) = (0u64, 0u64, 0u64);
        for (_, head, k) in &heads {
            let absent = at
                .get(&key(&[src, arch, head]))
                .into_iter()
                .flatten()
                .filter(|s| observed_absent(s, sig))
                .count();
            if absent > 0 && *k > 0 {
                flaky += 1;
            } else if *k >= 2 {
                det += 1;
            } else {
                single += 1;
            }
        }
        let grade = if flaky > 0 {
            "FLAKE"
        } else if det > 0 {
            "DETERMINISTIC"
        } else {
            "UNGRADED"
        };
        // max() keeps the FIRST of equal maxima
        let none = json!({"ts": 0, "where": null});
        let latest = hs
            .iter()
            .copied()
            .fold(None::<&Value>, |best, s| match best {
                Some(b) if num(&s["ts"]) <= num(&b["ts"]) => Some(b),
                _ => Some(s),
            });
        let latest = latest.unwrap_or(&none);
        let total = runs.get(&key(&[src, arch])).copied().unwrap_or(0).max(1);
        out.push(json!({
            "source": src, "arch": arch, "sig": sig, "grade": grade, "count": hs.len(),
            "dirty": dirty, "rate": hs.len() as f64 / total as f64, "flaky_heads": flaky,
            "deterministic_heads": det, "single_heads": single,
            "last_seen": local_stamp(num(&latest["ts"])), "where": get(latest, "where"),
        }));
    }
    out.sort_by_key(|r| {
        (
            order(r["grade"].as_str().unwrap_or("")),
            std::cmp::Reverse(r["count"].as_u64().unwrap_or(0)),
        )
    });
    out
}

/// The row keys in the order Python's dict literal (and so `json.dumps`) wrote them.
const ROW_KEYS: [&str; 12] = [
    "source",
    "arch",
    "sig",
    "grade",
    "count",
    "dirty",
    "rate",
    "flaky_heads",
    "deterministic_heads",
    "single_heads",
    "last_seen",
    "where",
];

/// Python's `repr(float)`: shortest round-trip digits, `.0` on integral values, and
/// scientific notation outside [1e-4, 1e16).
pub fn py_float(x: f64) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0" } else { "0.0" }.into();
    }
    let sci = format!("{x:e}"); // e.g. 3.3333333333333335e-1
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if !(-4..16).contains(&exp) {
        return format!(
            "{mantissa}e{}{:02}",
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        );
    }
    let plain = format!("{x}");
    if plain.contains('.') {
        plain
    } else {
        format!("{plain}.0")
    }
}

/// `json.dumps(v)` for a scalar, with Python's default `ensure_ascii`.
fn py_json_scalar(v: &Value) -> String {
    match v {
        Value::String(s) => {
            let mut out = String::from("\"");
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    '\u{8}' => out.push_str("\\b"),
                    '\u{c}' => out.push_str("\\f"),
                    c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                        let mut units = [0u16; 2];
                        for u in c.encode_utf16(&mut units) {
                            out.push_str(&format!("\\u{u:04x}"));
                        }
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }
        Value::Number(n) if n.is_f64() => py_float(n.as_f64().unwrap_or(0.0)),
        other => other.to_string(),
    }
}

/// `json.dumps(rows, indent=2)`.
fn rows_json(rows: &[Value]) -> String {
    if rows.is_empty() {
        return "[]".into();
    }
    let body: Vec<String> = rows
        .iter()
        .map(|r| {
            let fields: Vec<String> = ROW_KEYS
                .iter()
                .map(|k| {
                    let v = &r[*k];
                    let text = match (*k, v) {
                        ("rate", v) => py_float(num(v)),
                        _ => py_json_scalar(v),
                    };
                    format!("    \"{k}\": {text}")
                })
                .collect();
            format!("  {{\n{}\n  }}", fields.join(",\n"))
        })
        .collect();
    format!("[\n{}\n]", body.join(",\n"))
}

/// Python's `format(x, "g")`: 6 significant digits, scientific outside [1e-4, 1e6),
/// trailing zeros stripped.
pub fn py_g(x: f64) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "nan"
        } else if x > 0.0 {
            "inf"
        } else {
            "-inf"
        }
        .into();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0" } else { "0" }.into();
    }
    let sci = format!("{x:.5e}"); // rounded to 6 significant digits first, as %g does
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let strip = |t: String| -> String {
        if t.contains('.') {
            t.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            t
        }
    };
    if (-4..6).contains(&exp) {
        strip(format!("{x:.*}", (5 - exp) as usize))
    } else {
        let m = strip(mantissa.to_owned());
        format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    }
}

fn pad(s: &str, w: usize) -> String {
    format!("{s:<w$}")
}

fn where_line(v: &Value) -> String {
    match v.as_str().filter(|s| !s.is_empty()) {
        None => "(no evidence recorded)".into(),
        Some(p) if !Path::new(p).exists() => {
            let parent = Path::new(p).parent().unwrap_or(Path::new(p));
            let parent = if parent.as_os_str().is_empty() {
                ".".into()
            } else {
                parent.display().to_string()
            };
            format!("(evidence GONE — it was in {parent})")
        }
        Some(p) => p.into(),
    }
}

/// The report: filter the graded rows by `arch` / `source`, then the `--json` dump or the
/// text table (rows below `min_count`, and those seen only on dirty trees, summarized).
pub fn render(
    samples: &[Value],
    rows: &[Value],
    days: f64,
    arch: Option<&str>,
    source: &str,
    min_count: i64,
    as_json: bool,
) -> String {
    let rows: Vec<&Value> = rows
        .iter()
        .filter(|r| {
            arch.filter(|a| !a.is_empty())
                .is_none_or(|a| r["arch"] == a)
        })
        .filter(|r| source == "all" || r["source"] == source)
        .collect();
    if as_json {
        let owned: Vec<Value> = rows.iter().map(|r| (*r).clone()).collect();
        return rows_json(&owned) + "\n";
    }
    let py = crate::cli_front::py_str;
    let mut runs: BTreeMap<(String, String), u64> = BTreeMap::new();
    for s in samples {
        if truthy(&s["count"]) && s["dirty"] != true {
            *runs.entry((py(&s["source"]), py(&s["arch"]))).or_default() += 1;
        }
    }
    let mut out = format!(
        "flake-report: last {} days. Runs graded (clean or unknown tree):\n",
        py_g(days)
    );
    let tally: Vec<String> = runs
        .iter()
        .map(|((src, a), n)| format!("{src}:{a}={n}"))
        .collect();
    out += &format!("  {}\n", tally.join("   "));
    out += "  FLAKE = present in one run and observed ABSENT in another at the same commit.\n";
    let count = |r: &Value| r["count"].as_i64().unwrap_or(0);
    let shown: Vec<&&Value> = rows.iter().filter(|r| count(r) >= min_count).collect();
    let mut cur = String::new();
    for r in &shown {
        let g = py(&r["grade"]);
        if g != cur {
            out += &format!("\n{g}\n");
            cur = g;
        }
        let dirty = r["dirty"].as_u64().unwrap_or(0);
        let extra = if dirty > 0 {
            format!("  +{dirty} on dirty trees")
        } else {
            String::new()
        };
        let sig: String = py(&r["sig"]).chars().take(72).collect();
        out += &format!(
            "  {:4} {:5.1}%  {} {} {}\n",
            count(r),
            100.0 * num(&r["rate"]),
            pad(&py(&r["source"]), 11),
            pad(&py(&r["arch"]), 6),
            sig
        );
        out += &format!(
            "        commits: {} flaky, {} deterministic, {} single-sample{extra}; last {}\n",
            r["flaky_heads"],
            r["deterministic_heads"],
            r["single_heads"],
            py(&r["last_seen"])
        );
        out += &format!("        {}\n", where_line(&r["where"]));
    }
    // Seen ONLY on uncommitted trees: real failures, but the commit does not name the
    // code that ran, so nothing can be graded. Hiding them would make a lane that
    // iterates dirty look like it never fails.
    let mut dirty_only: Vec<&&Value> = rows
        .iter()
        .filter(|r| count(r) == 0 && r["dirty"].as_i64().unwrap_or(0) >= min_count)
        .collect();
    dirty_only.sort_by_key(|r| std::cmp::Reverse(r["dirty"].as_i64().unwrap_or(0)));
    if !dirty_only.is_empty() {
        out += "\nSEEN ONLY ON DIRTY TREES (ungradeable: the commit does not name the code)\n";
        for r in &dirty_only {
            let sig: String = py(&r["sig"]).chars().take(72).collect();
            out += &format!(
                "  {:4}         {} {} {}\n",
                r["dirty"].as_i64().unwrap_or(0),
                pad(&py(&r["source"]), 11),
                pad(&py(&r["arch"]), 6),
                sig
            );
        }
    }
    // Can go negative with --min <= 0 (a row both shown and dirty-only); Python prints it.
    let rest = rows.len() as i64 - shown.len() as i64 - dirty_only.len() as i64;
    if rest != 0 {
        out += &format!(
            "\n({rest} more signatures below --min {min_count}; --min 1 or --json for all)\n"
        );
    }
    out
}

/// `--days`: Python's `float(days or 14)`.
pub fn days_arg(v: &Value) -> f64 {
    v.as_f64().filter(|d| *d != 0.0).unwrap_or(14.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_print_as_python_repr() {
        for (x, want) in [
            (1.0, "1.0"),
            (0.5, "0.5"),
            (1.0 / 3.0, "0.3333333333333333"),
            (2.0 / 3.0, "0.6666666666666666"),
            (0.124, "0.124"),
            (5e-5, "5e-05"),
            (1e16, "1e+16"),
            (1.5e-7, "1.5e-07"),
            (12.0, "12.0"),
        ] {
            assert_eq!(py_float(x), want, "{x}");
        }
    }

    #[test]
    fn days_print_as_python_g() {
        for (x, want) in [
            (14.0, "14"),
            (0.01, "0.01"),
            (0.5, "0.5"),
            (1234567.0, "1.23457e+06"),
            (123456.0, "123456"),
            (1e-5, "1e-05"),
            (2.5, "2.5"),
            (100.0, "100"),
        ] {
            assert_eq!(py_g(x), want, "{x}");
        }
    }

    #[test]
    fn json_strings_are_ascii_escaped_as_python_does() {
        assert_eq!(py_json_scalar(&json!("a—b")), "\"a\\u2014b\"");
        assert_eq!(py_json_scalar(&json!("x\u{1b}y")), "\"x\\u001by\"");
        assert_eq!(py_json_scalar(&json!("😀")), "\"\\ud83d\\ude00\"");
        assert_eq!(py_json_scalar(&json!(null)), "null");
        assert_eq!(rows_json(&[]), "[]");
    }

    #[test]
    fn run_ids_parse_as_local_time_and_junk_is_zero() {
        assert_eq!(run_id_epoch("garbage"), 0.0);
        assert_eq!(run_id_epoch("20261399-000000-x"), 0.0);
        let a = run_id_epoch("20261204-031533-BYOvdX-check");
        let b = run_id_epoch("20261204-031534-zzz");
        assert!(a > 1.7e9 && b - a == 1.0, "{a} {b}");
    }

    #[test]
    fn a_lost_boot_does_not_make_an_assertion_flaky() {
        let s = |sigs: Value, sees: &str| {
            json!({"source":"conformance","arch":"amd64","head":"a","dirty":null,"ts":1,
                   "sigs":sigs,"sees":sees,"where":null,"count":true})
        };
        let rows = grade(&[s(json!(["assert X.c:1"]), "all"), s(json!([]), "shape")]);
        assert_eq!(rows[0]["grade"], "UNGRADED");
        let rows = grade(&[s(json!(["assert X.c:1"]), "all"), s(json!([]), "all")]);
        assert_eq!(rows[0]["grade"], "FLAKE");
        let rows = grade(&[s(json!(["BUGCHECK 0x1E"]), "own"), s(json!([]), "shape")]);
        assert_eq!(
            rows[0]["grade"], "FLAKE",
            "a run-level sig IS observed absent"
        );
    }
}
