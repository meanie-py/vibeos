//! Lint stage verdicts: findings vs `tools/lint-baseline/<tool>.txt`.
//!
//! The gate is zero NEW findings against a checked-in baseline, never absolute zero.
//! This module owns what a finding IS (summary tallies are not), when two findings are
//! the SAME one (location-insensitive, multiset), when a scan did not complete, and the
//! stage status each case earns. The Python CLI only runs scanners and records stages.
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

pub const BASELINE_DIR: &str = "tools/lint-baseline";

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static verdict regex")
}

// Count-bearing SUMMARY lines are not findings: they drift whenever a count changes (a
// crate add/remove moves 'TOTAL: ... across N files'; a bindgen regen moves 'Bindgen
// catalog: N functions'), which made every cross-lane merge spuriously LINT_FAIL with
// "1 new". Findings are the per-site lines; tallies are presentation. The
// verify_signatures tallies move by ONE whenever a lane adds a #[no_mangle] fn (bounced
// a batch as "3 new", 2026-07-31). They are enumerated rather than matched by a generic
// '<label>: <number>' rule because this applies to EVERY tool, and a rule broad enough
// to catch any tally is broad enough to silently swallow another scanner's finding.
static SUMMARY_LINE: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(^\s*TOTAL:",
        r"|^\s*SUMMARY:",
        r"|^\s*[A-Z_]+: \d+$",
        r"|catalog: \d+",
        r"|^\s*-> .*: *\d+$",
        r"|^\s*matched to a C array\s*: *\d+$",
        r"|^\s*no C counterpart\s*: *\d+$",
        r"|^\s*Rust integer tables found\s*: *\d+$",
        r"|^\s*Found \d+ unprotected",
        r"|^\s*Total: \d+ violations",
        r"|^\s*C prototypes: \d+",
        r"|^\s*exported Rust fns: \d+",
        r"|^\s*exported fns checked\s*: *\d+$",
        r"|^\s*matched to a C proto\s*: *\d+$",
        r"|^\s*no C proto \(internal\)\s*: *\d+$",
        r"|^\s*signature OK\s*: *\d+$",
        r"|^\s*mismatches\s*: *\d+",
        // scan_const_vs_clang's report lines: what it could NOT compare (pointer/struct/GUID
        // constants clang cannot make integers of) and its tallies. Listed, never failed.
        // ... and `cannot judge:` -- a C twin whose header the build generates and this build
        // (headers-only, partial) has not made; the gate judges it after its own builds.
        r"|^\s*const-vs-clang (?:unevaluable|summary|cannot judge): ",
        // scan_struct_vs_clang's: types it could not compare and names with no C record.
        r"|^\s*struct-vs-clang (?:unevaluable|no-c-match|summary|cannot judge): ",
        // scan_comment_named_literals': twins it could not probe, and its tallies.
        r"|^\s*comment-literal (?:unevaluable|summary): )",
    ))
});
// Finding identity WITHOUT line/column, so LINE DRIFT is not a new finding: a comment
// inserted above a baselined finding moved it :90 -> :93 and the gate went RED
// (2026-07-25), teaching people to re-bless baselines wholesale, which launders whatever
// else drifted. Keys are compared as a MULTISET, so a genuinely additional occurrence
// still counts.
static LOCATION: LazyLock<Regex> = LazyLock::new(|| re(r"^(?P<file>[^\s:]+):\d+(?::\d+)?:"));
// lint_kernel prints a file header, then `    L 309 Fn(): ...` (or `L1062`, the number
// right-aligned with no space), with the line inside the message.
static EMBEDDED_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?P<indent>\s*)L\s*\d+\s"));
// `[C_MACRO] path:38: msg`: the tag is semantic and stays in the key; only line:col goes.
static TAGGED_LOCATION: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?P<tags>\s*(?:\[[^\]]+\]\s*)+)(?P<file>[^\s:]+):\d+(?::\d+)?:"));
// verify_signatures: `[MEDIUM] NtSetLdtEntries  (sdk/lib/rust/.../stubs.rs:210)`.
static TRAILING_LOCATION: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?P<head>.*)\((?P<file>[^\s:()]+):\d+(?::\d+)?\)\s*$"));
// Locations INSIDE the message (scan_dropped_asserts lists Rust twins as
// `(…/section.rs:252, …)`): a 6-line fix there read as "2 new" (2026-09-26).
static INNER_LOCATION: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?P<f>[\w./+-]+\.(?:rs|c|h|cpp|hpp|py|md|txt|cmake|spec|toml|sh|S|s|asm|inc)):\d+(?::\d+)?\b",
    )
});
// scan_struct_vs_clang's provenance: `(C `struct X` in <tu>, defined in <hdr>; flags ...)`.
// The TU is whichever candidate answered the layout probe first, and that depends on tree
// state (d3d.c on master, safe_user_io.c on a branch that adds a TU), so keyed on it a
// grandfathered row flipped to "new" (research's A/B, 2026-12-18). The identity is the Rust
// site, the C type and the size/offset diffs per arch; where clang found it is information.
static STRUCT_VS_CLANG_PROVENANCE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?P<head>.*\bstruct-vs-clang .*\(C `[^`]*`) in [^)]*\)$")
});
static CRASH: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(?:Traceback \(most recent call last\):|FATAL:)"));

/// Python's `str.isspace`, which also counts the ASCII separators U+001C..U+001F.
fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}
fn py_strip(s: &str) -> &str {
    s.trim_matches(py_space)
}
fn py_rstrip(s: &str) -> &str {
    s.trim_end_matches(py_space)
}
/// Python's `str.splitlines()`: every Unicode line boundary, `\r\n` as one.
pub fn splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(
            c,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && chars.peek().is_some_and(|(_, n)| *n == '\n') {
                chars.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Reserved source-rule output for missing build inputs. Keep it out of
/// baselines, but require another check once the producer has completed.
pub const NOT_READY: &str = "NOT_READY: build-";

pub fn finding_lines(out: &str) -> BTreeSet<String> {
    splitlines(out)
        .into_iter()
        .filter(|l| !l.starts_with(NOT_READY) && !py_strip(l).is_empty() && !SUMMARY_LINE.is_match(l))
        .map(|l| py_rstrip(l).to_owned())
        .collect()
}

/// Crashes outrank partial or baselined output: the scan never completed.
pub fn scanner_error(returncode: i64, stdout: &str, stderr: &str, findings_from: &str) -> bool {
    if returncode < 0 || CRASH.is_match(stderr) {
        return true;
    }
    let text = if findings_from == "stdout" {
        stdout.to_owned()
    } else {
        format!("{stdout}\n{stderr}")
    };
    returncode != 0 && finding_lines(&text).is_empty()
}

fn finding_key_outer(line: &str) -> String {
    if let Some(m) = LOCATION.captures(line) {
        let end = m.get(0).unwrap().end();
        return format!("{}: {}", &m["file"], py_strip(&line[end..]));
    }
    if let Some(m) = TAGGED_LOCATION.captures(line) {
        let end = m.get(0).unwrap().end();
        return format!(
            "{} {}: {}",
            py_strip(&m["tags"]),
            &m["file"],
            py_strip(&line[end..])
        );
    }
    if let Some(m) = TRAILING_LOCATION.captures(line) {
        return format!("{} ({})", py_strip(&m["head"]), &m["file"]);
    }
    if let Some(m) = EMBEDDED_LINE.captures(line) {
        let end = m.get(0).unwrap().end();
        return format!("{}L {}", &m["indent"], py_strip(&line[end..]));
    }
    line.to_owned()
}
pub fn finding_key(line: &str) -> String {
    let key = finding_key_outer(line);
    let key = STRUCT_VS_CLANG_PROVENANCE.replace(&key, "$head)");
    INNER_LOCATION.replace_all(&key, "$f").into_owned()
}

/// Current lines whose key the baseline does not cover, keeping their real locations.
/// Surplus occurrences of a baselined key are new too: this is a multiset.
pub fn new_findings(cur: &BTreeSet<String>, base: &BTreeSet<String>) -> Vec<String> {
    let mut budget = BTreeMap::<String, usize>::new();
    for line in base {
        *budget.entry(finding_key(line)).or_default() += 1;
    }
    let mut out = Vec::new();
    for line in cur {
        match budget.get_mut(&finding_key(line)) {
            Some(n) if *n > 0 => *n -= 1,
            _ => out.push(line.clone()),
        }
    }
    out
}

/// Baseline lines no current finding uses up: fixed findings still listed as accepted.
/// The mirror of [`new_findings`], on the same multiset, so a baseline that lists a key
/// twice while one occurrence remains reports one stale entry. Informational: a fixed
/// bug must not bounce whoever fixed it, but an unreported stale entry is a free pass
/// for the NEXT finding that happens to share its key.
pub fn stale_findings(cur: &BTreeSet<String>, base: &BTreeSet<String>) -> Vec<String> {
    let mut budget = BTreeMap::<String, usize>::new();
    for line in cur {
        *budget.entry(finding_key(line)).or_default() += 1;
    }
    let mut out = Vec::new();
    for line in base {
        match budget.get_mut(&finding_key(line)) {
            Some(n) if *n > 0 => *n -= 1,
            _ => out.push(line.clone()),
        }
    }
    out
}

/// "; N stale baseline entries ..." for a stage detail, or "" when there are none.
fn stale_note(name: &str, stale: &[String]) -> String {
    match stale.len() {
        0 => String::new(),
        n => format!(
            "{n} stale baseline entr{} (fixed; `vibeos-cli check --update-baseline {name}` drops them)",
            if n == 1 { "y" } else { "ies" }
        ),
    }
}

/// Repo-relative output, so a baseline captured in one worktree matches another.
pub fn rel(text: &str, repo: &Path) -> String {
    let root = repo.to_string_lossy();
    text.replace(&format!("{root}/"), "")
        .replace(root.as_ref(), "")
}

/// A tool's accepted findings. `#` lines are comments: they head a block of rows that is
/// marked apart from the rest (see [`keep_blocks`]).
pub fn baseline(repo: &Path, tool: &str) -> Result<BTreeSet<String>, String> {
    let path = repo.join(BASELINE_DIR).join(format!("{tool}.txt"));
    match fs::read(&path) {
        Ok(bytes) => {
            let text = String::from_utf8(bytes)
                .map_err(|e| format!("{}: not UTF-8: {e}", path.display()))?;
            Ok(splitlines(&text)
                .into_iter()
                .filter(|l| !py_strip(l).is_empty() && !l.starts_with('#'))
                .map(|l| py_rstrip(l).to_owned())
                .collect())
        }
        Err(_) => Ok(BTreeSet::new()),
    }
}

/// The text of a re-captured baseline. A finding listed under a `#` comment in the old text
/// stays under it, so rows marked as owed do not turn into ordinary accepted ones when
/// someone re-blesses the file. Everything else goes first, sorted; a block whose findings
/// are all gone goes with them.
fn keep_blocks(old: &str, cur: &BTreeSet<String>) -> String {
    let mut blocks: Vec<(Vec<&str>, BTreeMap<String, usize>)> = Vec::new();
    let mut in_comment = false;
    for line in splitlines(old) {
        if line.starts_with('#') {
            if !in_comment {
                blocks.push(Default::default());
            }
            blocks.last_mut().unwrap().0.push(py_rstrip(line));
        } else if let (false, Some(block)) = (py_strip(line).is_empty(), blocks.last_mut()) {
            *block.1.entry(finding_key(py_rstrip(line))).or_default() += 1;
        }
        in_comment = line.starts_with('#');
    }
    let mut rows: Vec<Vec<&str>> = vec![Vec::new(); blocks.len() + 1];
    for line in cur {
        let key = finding_key(line);
        let block = blocks.iter_mut().position(|(_, keys)| {
            keys.get_mut(&key)
                .filter(|n| **n > 0)
                .map(|n| *n -= 1)
                .is_some()
        });
        rows[block.map_or(0, |b| b + 1)].push(line);
    }
    let mut out = rows[0].clone();
    for ((comment, _), rows) in blocks.iter().zip(&rows[1..]) {
        if !rows.is_empty() {
            out.extend(comment);
            out.extend(rows);
        }
    }
    out.iter().map(|l| format!("{l}\n")).collect()
}

fn text_of(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}
fn stage(status: &str, exit: Option<i64>, detail: &str, salient: Vec<String>) -> Value {
    let mut s = json!({"status":status,"detail":detail,"salient":salient});
    if let Some(e) = exit {
        s["exit"] = json!(e);
    }
    s
}
fn head(lines: Vec<&str>, n: usize) -> Vec<String> {
    lines.into_iter().take(n).map(String::from).collect()
}

/// One lint stage's verdict. `kind` is "run" (a completed scanner with returncode,
/// stdout, stderr), "nocheck" (nothing to lint) or "missing" (tool unavailable).
/// `new_fail` defaults to `strict`: strict then governs only COVERAGE (a missing tool,
/// a scanner exiting without findings), while new_fail governs NEW findings.
/// `by_exit_code` judges by the tool's own exit status, for ARCH-SPECIFIC binary lints
/// that no single arch-agnostic baseline file can describe.
/// The phrase a rule puts in a finding that refuses to grade a build from another tree.
pub const UNJUDGED_MARK: &str = ": cannot judge: ";

pub fn classify(repo: &Path, item: &Value) -> Result<Value, String> {
    let strict = item["strict"].as_bool().unwrap_or(false);
    let fail_new = item["new_fail"].as_bool().unwrap_or(strict);
    match item["kind"].as_str().unwrap_or("run") {
        "nocheck" => return Ok(stage("skip", None, "no sources to check", vec![])),
        // A missing TOOL is lost coverage, not a pass: the gate fails, a local check warns.
        "missing" => {
            return Ok(stage(
                if strict { "fail" } else { "warn" },
                None,
                "tool unavailable — LINT NOT RUN (no coverage)",
                vec![],
            ))
        }
        "run" => {}
        other => return Err(format!("unknown lint stage kind {other:?}")),
    }
    let name = item["name"].as_str().ok_or("lint stage needs a name")?;
    let rc = item["returncode"]
        .as_i64()
        .ok_or("lint stage needs an integer returncode")?;
    let (stdout, stderr) = (text_of(item, "stdout"), text_of(item, "stderr"));
    let by_exit = item["by_exit_code"].as_bool().unwrap_or(false);
    let from = item["findings_from"].as_str().unwrap_or("stdout");
    if scanner_error(rc, &stdout, &stderr, if by_exit { "both" } else { from }) {
        let shown = if !stderr.is_empty() {
            stderr.clone()
        } else if !stdout.is_empty() {
            stdout.clone()
        } else {
            format!("exit {rc}")
        };
        let shown = rel(&shown, repo);
        let lines = splitlines(&shown);
        let tail = lines[lines.len().saturating_sub(4)..]
            .iter()
            .map(|s| s.to_string())
            .collect();
        // Say WHY in the stage line itself: a run of ~170 identical generic lines buried
        // the one FATAL that named the cause (a missing build-<arch>, a sticky configure).
        let detail = match fatal_cause(&shown) {
            Some(cause) => format!("SCANNER_ERROR: {cause}"),
            None => "SCANNER_ERROR: scanner did not complete; coverage unavailable".into(),
        };
        let mut s = stage("fail", Some(rc), &detail, tail);
        s["classification"] = json!("SCANNER_ERROR");
        return Ok(s);
    }
    if by_exit {
        if rc == 0 {
            return Ok(stage("ok", Some(0), "", vec![]));
        }
        let text = rel(&format!("{stdout}\n{stderr}"), repo);
        let lines = splitlines(&text);
        let mut salient: Vec<String> = lines
            .iter()
            .filter(|l| l.contains("*** BUG") || l.contains("FAIL"))
            .take(3)
            .map(|s| s.to_string())
            .collect();
        if salient.is_empty() {
            salient = head(lines, 3);
        }
        return Ok(stage(
            if fail_new { "fail" } else { "warn" },
            Some(rc),
            &format!("exit {rc}"),
            salient,
        ));
    }
    let text = if from == "stdout" {
        stdout
    } else {
        format!("{stdout}\n{stderr}")
    };
    let text = rel(&text, repo);
    let cur = finding_lines(&text);
    let base = baseline(repo, name)?;
    let new = new_findings(&cur, &base);
    let pending: Vec<_> = text.lines().filter(|l| l.starts_with(NOT_READY)).collect();
    if !pending.is_empty() {
        let mut salient: Vec<_> = pending.iter().take(3).map(|l| l.to_string()).collect();
        let mut detail = format!(
            "not ready: {} build prerequisite(s) missing or stale",
            pending.len()
        );
        if !new.is_empty() {
            detail.push_str(&format!(", {} new findings", new.len()));
            salient.insert(0, new[0].clone());
        }
        // Advisory lints nested in a build warn. Standalone checks (including
        // --only) and gate partitions fail, so no stamp can bless this scan.
        let mut result = stage(
            if fail_new { "fail" } else { "warn" },
            Some(rc),
            &detail,
            salient,
        );
        if fail_new && new.is_empty() {
            result["classification"] = json!("NOT_READY");
        }
        return Ok(result);
    }
    // NEW vs baseline is the gate, not the exit code: most scanners exit nonzero
    // whenever any (possibly baselined) finding exists.
    // A rule that only says it CANNOT JUDGE (the build it reads was not made from this
    // tree) is a verdict about build state, not about the source. A standalone `check`
    // (`unjudged_ok`) runs before any build of the tree, so there it is a named warning;
    // the gate re-runs these rules after its own builds, where it stays fatal (a stage the
    // fresh build lacks IS the regression) unless that build itself failed (below), and so
    // does every other caller.
    let unjudged = UNJUDGED_MARK;
    if !new.is_empty()
        && item["unjudged_ok"].as_bool().unwrap_or(false)
        && new.iter().all(|l| l.contains(unjudged))
    {
        return Ok(stage(
            "warn",
            Some(rc),
            &format!(
                "{} cannot judge: the build it reads is not this tree's; the gate judges it after its builds",
                new.len()
            ),
            new.into_iter().take(3).collect(),
        ));
    }
    // The gate's own build for an arch failed (or, for amd64, its WoW64 stage was never
    // staged): a rule that cannot judge THAT build is reporting the build failure a second
    // time, and the build stage already carries it. smp's gate 20261209-194000-nGtvNY
    // timed out all three builds and then also failed generated_manifests_fresh on
    // "build-amd64 carries nothing under reactos/syswow64", which sent the lane hunting
    // manifest rows. Only a finding naming `build-<arch>` of such an arch is excused.
    let unbuilt: Vec<String> = item["unjudged_arches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str().map(|a| format!("build-{a}")))
        .collect();
    let excused = |l: &String| {
        l.contains(unjudged)
            && unbuilt.iter().any(|b| {
                l.match_indices(b.as_str()).any(|(i, _)| {
                    !l[i + b.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                })
            })
    };
    if !new.is_empty() && new.iter().all(excused) {
        return Ok(stage(
            "warn",
            Some(rc),
            &format!(
                "{} cannot judge: this gate's build of that arch did not complete (the build stage is the failure)",
                new.len()
            ),
            new.into_iter().take(3).collect(),
        ));
    }
    if !new.is_empty() {
        return Ok(stage(
            if fail_new { "fail" } else { "warn" },
            Some(rc),
            &format!("{} new", new.len()),
            new.into_iter().take(3).collect(),
        ));
    }
    let stale = stale_findings(&cur, &base);
    let note = stale_note(name, &stale);
    let shown: Vec<String> = stale.into_iter().take(3).collect();
    if !cur.is_empty() {
        let detail = if note.is_empty() {
            "baselined".to_owned()
        } else {
            format!("baselined; {note}")
        };
        return Ok(stage("ok", Some(rc), &detail, shown));
    }
    if rc != 0 {
        return Ok(stage(
            if strict { "fail" } else { "warn" },
            Some(rc),
            &format!("exit {rc}"),
            head(splitlines(&text), 3),
        ));
    }
    Ok(stage("ok", Some(0), &note, shown))
}

/// Rewrite baselines from completed scans. Refuses the WHOLE update, before writing any
/// file, if any scan did not complete: blessing partial output would silently accept
/// whatever the crash hid. Returns {name: {count, added, removed}} so a caller can show
/// exactly what is being blessed.
pub fn capture(repo: &Path, items: &[Value]) -> Result<Value, String> {
    let mut planned = Vec::new();
    for item in items {
        let name = item["name"].as_str().ok_or("baseline item needs a name")?;
        if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
            return Err(format!("invalid baseline name {name:?}"));
        }
        let rc = item["returncode"]
            .as_i64()
            .ok_or("baseline item needs an integer returncode")?;
        let (stdout, stderr) = (text_of(item, "stdout"), text_of(item, "stderr"));
        let from = item["findings_from"].as_str().unwrap_or("stdout");
        if scanner_error(rc, &stdout, &stderr, from) {
            return Err(format!(
                "SCANNER_ERROR: {name} did not complete; refusing baseline update"
            ));
        }
        let text = if from == "stdout" {
            stdout
        } else {
            format!("{stdout}\n{stderr}")
        };
        if text.lines().any(|l| l.starts_with(NOT_READY)) {
            return Err(format!(
                "NOT_READY: {name} missing build inputs; refusing baseline update"
            ));
        }
        let found = finding_lines(&rel(&text, repo));
        // `baseline` would skip it as a comment, so it stayed new after every update:
        // verify_tables headed its mismatches with "####" (2026-12-27).
        if let Some(l) = found.iter().find(|l| l.starts_with('#')) {
            return Err(format!(
                "UNREADABLE_ROW: {name} reports a finding that starts with '#', which a baseline \
                 reads as a comment; change how the rule words it: {l}"
            ));
        }
        planned.push((name.to_owned(), found));
    }
    let dir = repo.join(BASELINE_DIR);
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out = serde_json::Map::new();
    for (name, cur) in planned {
        let prev = baseline(repo, &name)?;
        let path = dir.join(format!("{name}.txt"));
        let body = keep_blocks(&fs::read_to_string(&path).unwrap_or_default(), &cur);
        fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        out.insert(
            name,
            json!({"count":cur.len(),"added":cur.difference(&prev).count(),"removed":prev.difference(&cur).count()}),
        );
    }
    Ok(Value::Object(out))
}

/// JSON request from the CLI: {"op":"classify"|"capture"|"scanner_error"|"finding_lines",
/// "items":[...]}.
pub fn dispatch(repo: &Path, request: &Value) -> Result<Value, String> {
    let items = request["items"]
        .as_array()
        .ok_or("verdict request needs an items array")?;
    match request["op"].as_str().unwrap_or("") {
        "classify" => Ok(Value::Array(
            items
                .iter()
                .map(|i| classify(repo, i))
                .collect::<Result<_, _>>()?,
        )),
        "capture" => capture(repo, items),
        // Finding lines of each repo-relativized text, sorted: for parity tooling.
        "finding_lines" => Ok(Value::Array(
            items
                .iter()
                .map(|i| json!(finding_lines(&rel(i["text"].as_str().unwrap_or(""), repo))))
                .collect(),
        )),
        "scanner_error" => Ok(Value::Array(
            items
                .iter()
                .map(|i| {
                    json!(scanner_error(
                        i["returncode"].as_i64().unwrap_or(0),
                        i["stdout"].as_str().unwrap_or(""),
                        i["stderr"].as_str().unwrap_or(""),
                        i["findings_from"].as_str().unwrap_or("stdout"),
                    ))
                })
                .collect(),
        )),
        other => Err(format!("unknown verdict op {other:?}")),
    }
}

/// The cause a scanner's FATAL line names, without the `FATAL: vibeos-lint: FATAL: `
/// prefixes each relay layer adds.
pub fn fatal_cause(text: &str) -> Option<String> {
    let line = text.lines().find(|l| l.trim_start().starts_with("FATAL:"))?;
    let mut rest = line.trim();
    loop {
        let before = rest;
        rest = rest.trim_start_matches("FATAL:").trim_start();
        rest = rest.strip_prefix("vibeos-lint:").map_or(rest, str::trim_start);
        if rest == before {
            break;
        }
    }
    let cause: String = rest.chars().take(240).collect();
    (!cause.is_empty()).then_some(cause)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn set(lines: &[&str]) -> BTreeSet<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn stale_entries_are_the_baselined_keys_no_finding_uses_up() {
        let base = set(&["a.rs:1: x", "a.rs:9: x", "b.rs:2: y", "c.rs:3: z"]);
        // one `x` remains (at a drifted line), `y` was fixed, `z` remains
        let cur = set(&["a.rs:5: x", "c.rs:3: z"]);
        assert_eq!(stale_findings(&cur, &base), vec!["a.rs:9: x", "b.rs:2: y"]);
        assert!(stale_findings(&base, &base).is_empty());
        assert_eq!(stale_note("t", &[]), "");
        assert!(stale_note("t", &["a".into()]).starts_with("1 stale baseline entry"));
    }

    #[test]
    fn count_summaries_are_not_findings() {
        let got = finding_lines(
            "TOTAL: 160 issues across 2348 files\n  [C_MACRO] sdk/lib/rust/cc-rust/src/cacheman.rs:38: real finding\nC_MACRO: 94\nBindgen catalog: 12 functions\n      - ARITY: rust 0 params vs C 5\n  exported Rust fns: 412\n  mismatches   : 3\n",
        );
        assert_eq!(
            got,
            set(&[
                "  [C_MACRO] sdk/lib/rust/cc-rust/src/cacheman.rs:38: real finding",
                "      - ARITY: rust 0 params vs C 5"
            ])
        );
    }
    #[test]
    fn line_drift_is_not_new_but_an_extra_occurrence_is() {
        let base = set(&["qemu/lib/common.sh:90:17: SC2034 SLOT_INDEX unused"]);
        assert!(new_findings(
            &set(&["qemu/lib/common.sh:93:17: SC2034 SLOT_INDEX unused"]),
            &base
        )
        .is_empty());
        let two = set(&[
            "qemu/lib/common.sh:93:17: SC2034 SLOT_INDEX unused",
            "qemu/lib/common.sh:120:3: SC2034 SLOT_INDEX unused",
        ]);
        assert_eq!(new_findings(&two, &base).len(), 1);
    }
    #[test]
    fn struct_vs_clang_keys_ignore_which_tu_answered() {
        let on = |tu: &str, sizes: &str| {
            format!("r/a.rs:60: struct-vs-clang d3d-rust X: size_of {sizes} on i386 (C `struct _X` in {tu}, defined in h/x.h)")
        };
        let master = on("dll/d3d/d3d.c", "48 (rust) vs 144 (C)");
        assert_eq!(finding_key(&master), finding_key(&on("dll/u/safe_user_io.c; flags derived from its CMakeLists", "48 (rust) vs 144 (C)")));
        assert_eq!(finding_key(&master), "r/a.rs: struct-vs-clang d3d-rust X: size_of 48 (rust) vs 144 (C) on i386 (C `struct _X`)");
        assert_ne!(finding_key(&master), finding_key(&on("dll/d3d/d3d.c", "48 (rust) vs 152 (C)")));
        assert_ne!(finding_key(&master), finding_key(&master.replace("`struct _X`", "`struct _Y`")));
    }
    #[test]
    fn every_location_shape_drops_only_the_line() {
        assert_eq!(
            finding_key("  [C_MACRO] a/b.rs:177: msg"),
            finding_key("  [C_MACRO] a/b.rs:178: msg")
        );
        assert_ne!(
            finding_key("[C_MACRO] a/b.rs:177: msg"),
            finding_key("[FLEX_ARRAY] a/b.rs:177: msg")
        );
        assert_eq!(
            finding_key("[MEDIUM] NtSetLdtEntries  (x/stubs.rs:210)"),
            "[MEDIUM] NtSetLdtEntries (x/stubs.rs)"
        );
        assert_eq!(
            finding_key("    L 309 F(): x"),
            finding_key("    L1062 F(): x")
        );
        assert_eq!(
            finding_key("a.c:1: Rust has 0 (s/section.rs:252, t/shim.rs:1454)"),
            "a.c: Rust has 0 (s/section.rs, t/shim.rs)"
        );
    }
    #[test]
    fn crashes_outrank_findings_and_baselines() {
        const TRACE: &str = "Traceback (most recent call last):\nFileNotFoundError: x\n";
        assert!(scanner_error(1, "", TRACE, "stdout"));
        assert!(scanner_error(1, "file.rs:1: finding\n", TRACE, "stdout"));
        assert!(scanner_error(-9, "file.rs:1: finding\n", "", "stdout"));
        assert!(scanner_error(1, "", "permission denied", "stdout"));
        assert!(scanner_error(0, "", TRACE, "stdout"));
        assert!(!scanner_error(1, "a.rs:1: bug\n", "", "stdout"));
        assert!(!scanner_error(1, "", "a.rs:1: bug", "both"));
    }
    #[test]
    fn stages_follow_coverage_and_new_finding_policy() {
        let dir = tempdir();
        let repo = dir.as_path();
        fs::create_dir_all(repo.join(BASELINE_DIR)).unwrap();
        fs::write(repo.join(BASELINE_DIR).join("t.txt"), "a.rs:1: bug\n").unwrap();
        let run = |rc: i64, out: &str, strict: bool, new_fail: Option<bool>| {
            let mut i =
                json!({"name":"t","returncode":rc,"stdout":out,"stderr":"","strict":strict});
            if let Some(n) = new_fail {
                i["new_fail"] = json!(n);
            }
            classify(repo, &i).unwrap()
        };
        assert_eq!(run(1, "a.rs:9: bug\n", true, None)["detail"], "baselined");
        assert_eq!(run(1, "b.rs:1: bug\n", false, None)["status"], "warn");
        assert_eq!(run(1, "b.rs:1: bug\n", false, Some(true))["status"], "fail");
        assert_eq!(run(0, "", true, None)["status"], "ok");
        let crash = classify(
            repo,
            &json!({"name":"t","returncode":1,"stdout":"a.rs:1: bug","stderr":"FATAL: x"}),
        )
        .unwrap();
        assert_eq!(crash["classification"], "SCANNER_ERROR");
        assert_eq!(crash["status"], "fail");
        let missing = |strict| {
            classify(repo, &json!({"kind":"missing","strict":strict})).unwrap()["status"].clone()
        };
        assert_eq!(
            (missing(true), missing(false)),
            (json!("fail"), json!("warn"))
        );
        let by_exit = classify(repo, &json!({"name":"t","returncode":1,"stdout":"x\n*** BUG here","stderr":"","by_exit_code":true})).unwrap();
        assert_eq!(by_exit["salient"], json!(["*** BUG here"]));
        let mut absolute = json!({"name":"t","returncode":1,"stdout":format!("{}/a.rs:4: bug\n", repo.display()),"stderr":""});
        absolute["strict"] = json!(true);
        assert_eq!(classify(repo, &absolute).unwrap()["detail"], "baselined");
    }
    #[test]
    fn a_standalone_check_warns_on_cannot_judge_and_every_other_caller_fails() {
        let dir = tempdir();
        let repo = dir.as_path();
        let run = |out: &str, ok: Option<bool>| {
            let mut i = json!({"name":"u","returncode":1,"stdout":out,"stderr":"","strict":true});
            if let Some(ok) = ok {
                i["unjudged_ok"] = json!(ok);
            }
            classify(repo, &i).unwrap()
        };
        let unjudged = "build-arm64: cannot judge: libcrt_shared_cargo.a was built elsewhere\n";
        let w = run(unjudged, Some(true));
        assert_eq!(w["status"], "warn");
        assert!(w["detail"].as_str().unwrap().contains("1 cannot judge"));
        // The gate's post-build pass, and every caller that does not opt in: still fatal.
        assert_eq!(run(unjudged, None)["status"], "fail");
        assert_eq!(run(unjudged, Some(false))["status"], "fail");
        // One real finding beside it fails the stage, opt-in or not.
        let mixed = format!("{unjudged}build-arm64: takeover scalbf missing\n");
        assert_eq!(run(&mixed, Some(true))["status"], "fail");
    }
    #[test]
    fn the_gate_excuses_cannot_judge_only_for_an_arch_whose_build_it_failed() {
        let dir = tempdir();
        let repo = dir.as_path();
        let run = |out: &str, unbuilt: &[&str]| {
            let i = json!({"name":"u","returncode":1,"stdout":out,"stderr":"","strict":true,
                           "unjudged_arches":unbuilt});
            classify(repo, &i).unwrap()
        };
        // smp's gate: amd64's build timed out, and the manifest rule could not judge it.
        let wow = "boot/media/amd64.json: cannot judge: build-amd64 carries nothing under reactos/syswow64\n";
        let w = run(wow, &["amd64"]);
        assert_eq!(w["status"], "warn");
        assert!(w["detail"].as_str().unwrap().contains("did not complete"));
        // The build that IS this tree's and completed: still fatal.
        assert_eq!(run(wow, &["i386"])["status"], "fail");
        assert_eq!(run(wow, &[])["status"], "fail");
        // build-arm64 is not build-arm64ec: the arch must end at a word boundary.
        assert_eq!(run("build-arm64ec: cannot judge: x\n", &["arm64"])["status"], "fail");
        // A real finding beside an excused one fails the stage.
        let mixed = format!("{wow}boot/media/amd64.json: stale row foo.dll\n");
        assert_eq!(run(&mixed, &["amd64"])["status"], "fail");
    }
    #[test]
    fn missing_inputs_block_checks_and_capture_without_becoming_findings() {
        let dir = tempdir();
        let text = "NOT_READY: build-arm64 missing objects of wine";
        let mut item = json!({"name":"verify_ucrtbase_cohab","returncode":0,
                              "stdout":text,"new_fail":true,"unjudged_ok":true});
        let v = classify(&dir, &item).unwrap();
        assert_eq!(v["status"], "fail");
        assert_eq!(v["classification"], "NOT_READY");
        assert!(finding_lines(text).is_empty());
        assert!(capture(&dir, &[item.clone()]).unwrap_err().contains("NOT_READY"));
        item["stdout"] = json!(format!("{text}\nreal mismatch"));
        let v = classify(&dir, &item).unwrap();
        assert_eq!(v["status"], "fail");
        assert_eq!(v["salient"][0], "real mismatch");
        item["new_fail"] = json!(false);
        assert_eq!(classify(&dir, &item).unwrap()["status"], "warn");
    }

    #[test]
    fn capture_refuses_everything_when_one_scan_crashed() {
        let dir = tempdir();
        let repo = dir.as_path();
        let items = [
            json!({"name":"good","returncode":1,"stdout":"a.rs:1: bug\n","stderr":""}),
            json!({"name":"bad","returncode":1,"stdout":"a.rs:1: bug\n","stderr":"Traceback (most recent call last):\n"}),
        ];
        assert!(capture(repo, &items)
            .unwrap_err()
            .contains("refusing baseline"));
        assert!(!repo.join(BASELINE_DIR).join("good.txt").exists());
        let out = capture(repo, &items[..1]).unwrap();
        assert_eq!(out["good"], json!({"count":1,"added":1,"removed":0}));
        assert_eq!(
            fs::read_to_string(repo.join(BASELINE_DIR).join("good.txt")).unwrap(),
            "a.rs:1: bug\n"
        );
    }
    #[test]
    fn a_finding_the_baseline_would_read_as_a_comment_stops_the_update() {
        let dir = tempdir();
        let repo = dir.as_path();
        let item = |name: &str, out: &str| json!({"name":name,"returncode":1,"stdout":out,"stderr":""});
        let good = item("good", "a.rs:1: bug\n");
        let e = capture(repo, &[good.clone(), item("bad", "a.rs:2: bug\n# 1 MISMATCHED TABLE(S)\n")]).unwrap_err();
        assert!(e.starts_with("UNREADABLE_ROW: bad ") && e.ends_with(": # 1 MISMATCHED TABLE(S)"), "{e}");
        assert!(!repo.join(BASELINE_DIR).exists(), "nothing is written");
        // Further along the line it is part of the finding.
        capture(repo, &[good, item("bad", "a.rs:2: #[repr(C)] missing\n")]).unwrap();
        assert_eq!(baseline(repo, "bad").unwrap().len(), 1);
    }

    #[test]
    fn a_marked_block_is_not_stale_and_survives_a_recapture() {
        let dir = tempdir();
        let repo = dir.as_path();
        let file = repo.join(BASELINE_DIR).join("t.txt");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            "a.rs:1: old\nc.rs:3: fixed\n# unmasked 2026-12-19\n# owed\nb.rs:2: owed\n# gone\nd.rs:4: gone\n",
        )
        .unwrap();
        let base = baseline(repo, "t").unwrap();
        assert_eq!(base.len(), 4, "{base:?}");
        let item =
            json!({"name":"t","returncode":1,"stdout":"b.rs:9: owed\na.rs:1: old\nz.rs:5: new\n","stderr":""});
        capture(repo, &[item]).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "a.rs:1: old\nz.rs:5: new\n# unmasked 2026-12-19\n# owed\nb.rs:9: owed\n"
        );
    }
    #[test]
    fn splitlines_matches_python() {
        assert_eq!(
            splitlines("a\r\nb\rc\x0cd\u{2028}e\n"),
            vec!["a", "b", "c", "d", "e"]
        );
        assert_eq!(splitlines("a\n\nb"), vec!["a", "", "b"]);
        assert!(splitlines("").is_empty());
    }
    fn tempdir() -> crate::TestDir {
        let p = std::env::temp_dir().join(format!(
            "vibeos-verdict-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        crate::TestDir(p)
    }
}

/// The baseline identity contract, ported from the Python suite with its incidents.
#[cfg(test)]
mod contract {
    use super::*;
    fn set(lines: &[&str]) -> BTreeSet<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }
    fn keys(text: &str) -> BTreeSet<String> {
        finding_lines(text).iter().map(|l| finding_key(l)).collect()
    }
    #[test]
    fn a_new_file_or_message_is_new() {
        let base = set(&["a.sh:10:1: warning: X unused. [SC2034]"]);
        assert!(!new_findings(&set(&["b.sh:10:1: warning: X unused. [SC2034]"]), &base).is_empty());
        assert!(!new_findings(&set(&["a.sh:10:1: warning: Y unused. [SC2034]"]), &base).is_empty());
    }
    #[test]
    fn lint_kernel_embedded_lines_drift_but_extra_sites_count() {
        let base = set(&["    L 309 RtlpCheckDeviceName(): *NameInvalid = ..."]);
        assert!(new_findings(
            &set(&["    L 313 RtlpCheckDeviceName(): *NameInvalid = ..."]),
            &base
        )
        .is_empty());
        let cur = set(&[
            "    L 313 RtlpCheckDeviceName(): *NameInvalid = ...",
            "    L 480 RtlpCheckDeviceName(): *NameInvalid = ...",
        ]);
        assert_eq!(new_findings(&cur, &base).len(), 1);
        assert!(
            !new_findings(&set(&["    L 313 RtlpOther(): *NameInvalid = ..."]), &base).is_empty()
        );
    }
    #[test]
    fn tagged_locations_drift_and_tags_are_identity() {
        let base = set(&["  [C_MACRO] a/b.rs:177: IoGetCurrentIrpStackLocation: is a C macro"]);
        let cur = set(&["  [C_MACRO] a/b.rs:178: IoGetCurrentIrpStackLocation: is a C macro"]);
        assert!(new_findings(&cur, &base).is_empty());
        let other = set(&["  [FLEX_ARRAY] a/b.rs:177: IoGetCurrentIrpStackLocation: is a C macro"]);
        assert!(!new_findings(&other, &base).is_empty());
        let mut both = cur.clone();
        both.insert("  [C_MACRO] a/b.rs:900: IoGetCurrentIrpStackLocation: is a C macro".into());
        assert_eq!(new_findings(&both, &base).len(), 1);
    }
    #[test]
    fn trailing_parenthesized_locations_drift() {
        let base = set(&["[MEDIUM] NtSetLdtEntries  (sdk/lib/rust/x/stubs.rs:210)"]);
        assert!(new_findings(
            &set(&["[MEDIUM] NtSetLdtEntries  (sdk/lib/rust/x/stubs.rs:255)"]),
            &base
        )
        .is_empty());
        assert!(!new_findings(
            &set(&["[MEDIUM] NtOther  (sdk/lib/rust/x/stubs.rs:210)"]),
            &base
        )
        .is_empty());
        assert!(!new_findings(
            &set(&["[HIGH] NtSetLdtEntries  (sdk/lib/rust/x/stubs.rs:210)"]),
            &base
        )
        .is_empty());
    }
    #[test]
    fn verify_signatures_tallies_never_drift() {
        // Adding ONE #[no_mangle] fn bounced a batch as LINT_FAIL "3 new" (2026-07-31).
        let before = "  C prototypes: 5034 FunctionDecls, 4536 typedefs\n  exported Rust fns: 3359 (deduped twins)\n\n── coverage ──\n  exported fns checked : 3359\n  matched to a C proto : 2238\n  no C proto (internal): 1121\n  signature OK         : 2229\n  mismatches           : 9  (3 shown, 6 LOW-suppressed)\n";
        let after = before.replace("3359", "3360").replace("1121", "1122");
        assert!(new_findings(&keys(&after), &keys(before)).is_empty());
        assert_eq!(keys(before), set(&["── coverage ──"]));
    }
    #[test]
    fn the_tally_filter_keeps_real_signature_findings() {
        let finding = "[HIGH] KiThreadStartup  (sdk/lib/rust/x/thrdini.rs:98)\n    rust: fn KiThreadStartup() -> ()\n    C   : void KiThreadStartup(PKSYSTEM_ROUTINE, PKSTART_ROUTINE, PVOID, BOOLEAN, KTRAP_FRAME)\n      - ARITY: rust 0 params vs C 5\n      - param#2 u32 vs ULONG_PTR(unsigned long long): width 4 vs 8 [MEDIUM]\n";
        let kept = keys(finding);
        assert_eq!(kept.len(), 5, "{kept:?}");
        assert!(!new_findings(&kept, &BTreeSet::new()).is_empty());
    }
    #[test]
    fn locations_inside_the_message_drift() {
        let base = set(&[
            "x/miarm.h:1033: MI_X: C has 3 assert(s), Rust has 0 (r/section.rs:252, r/s.rs:14)",
        ]);
        assert!(new_findings(
            &set(&[
                "x/miarm.h:1033: MI_X: C has 3 assert(s), Rust has 0 (r/section.rs:258, r/s.rs:14)"
            ]),
            &base
        )
        .is_empty());
        assert!(!new_findings(
            &set(&[
                "x/miarm.h:1033: MI_X: C has 3 assert(s), Rust has 0 (r/other.rs:252, r/s.rs:14)"
            ]),
            &base
        )
        .is_empty());
    }
    #[test]
    fn prefixless_findings_compare_verbatim() {
        let base = set(&["MISMATCH: NtFoo stdcall vs cdecl"]);
        assert!(new_findings(&set(&["MISMATCH: NtFoo stdcall vs cdecl"]), &base).is_empty());
        assert!(!new_findings(&set(&["MISMATCH: NtBar stdcall vs cdecl"]), &base).is_empty());
    }
    /// The GUARD over every baseline we ship: perturbing any location's line number must
    /// never change a finding's key. A scanner whose output shape this cannot parse fails
    /// here, where its author is, instead of in a stranger's merge.
    #[test]
    fn every_shipped_baseline_line_is_immune_to_line_drift() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lint-baseline");
        let loc =
            Regex::new(r"(?P<f>[\w./+-]+\.(?:rs|c|h|py|md|txt|cmake|spec|toml|sh)):(?P<n>\d+)")
                .unwrap();
        let mut files: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "txt"))
            .collect();
        files.sort();
        assert!(
            !files.is_empty(),
            "no lint baselines under {}",
            dir.display()
        );
        let mut blind = Vec::new();
        for path in files {
            for line in splitlines(&fs::read_to_string(&path).unwrap()) {
                for m in loc.captures_iter(line) {
                    let n = m.name("n").unwrap();
                    let bumped = (n.as_str().parse::<u64>().unwrap() + 1000).to_string();
                    let drifted = format!("{}{}{}", &line[..n.start()], bumped, &line[n.end()..]);
                    if finding_key(line) != finding_key(&drifted) {
                        blind.push(format!(
                            "{}: {}",
                            path.file_name().unwrap().to_string_lossy(),
                            line.chars().take(110).collect::<String>()
                        ));
                        break;
                    }
                }
            }
        }
        assert!(
            blind.is_empty(),
            "{} baseline finding(s) are not drift-immune:\n  {}",
            blind.len(),
            blind[..blind.len().min(10)].join("\n  ")
        );
    }
    #[test]
    fn a_scanner_error_names_its_fatal_cause() {
        assert_eq!(
            fatal_cause("noise\nFATAL: vibeos-lint: FATAL: /r/build-amd64 not found: run build\n")
                .as_deref(),
            Some("/r/build-amd64 not found: run build")
        );
        assert_eq!(fatal_cause("Traceback (most recent call last):\n  boom\n"), None);
        let repo = Path::new("/r");
        let crash = classify(
            repo,
            &json!({"name":"t","returncode":2,"stdout":"","stderr":"FATAL: vibeos-lint: FATAL: no build-amd64"}),
        )
        .unwrap();
        assert_eq!(crash["detail"], "SCANNER_ERROR: no build-amd64");
    }
}
