//! Recover Cargo cell manifests from the configured Ninja graph.
// Declared here, not in lib.rs: lib.rs is in the artifact identity, so one more line there
// makes every cargo cell in every worktree miss its cache.
pub mod cargo_unit;
pub mod link_facts;

use crate::{arch, local, read, Error, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
const CANON: &str = "/tmp/vibeos";
pub fn manifest_path(arch: &str, root: &Path) -> PathBuf {
    root.join(format!("sdk/lib/rust/cells/{arch}.jsonl"))
}
pub fn build_rel(path: &str, arch: &str) -> Result<String> {
    path.strip_prefix(&format!("{CANON}/build-{arch}/"))
        .map(str::to_owned)
        .ok_or_else(|| Error::new(format!("cell output outside build-{arch}: {path}")))
}
/// The post-link step that copies a boot loader before it is stripped (gcc.cmake
/// add_cargo_module), and where the copy goes.
pub const KEEP_UNSTRIPPED: &str = "keep_unstripped";
pub fn unstripped(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".unstripped");
    name.into()
}
/// The copy's path if `step` is that step for the candidate `out`.
fn kept<'a>(step: &'a [String], out: &str) -> Option<&'a str> {
    match step {
        [cmake, e, copy, from, to]
            if cmake == "/usr/bin/cmake"
                && e == "-E"
                && copy == "copy_if_different"
                && from == out =>
        {
            Some(to)
        }
        _ => None,
    }
}
pub fn post(cmd: &[String], out: &str, _arch: &str) -> Result<String> {
    if cmd.last().map(String::as_str) != Some(out) {
        return Err(Error::new(format!(
            "post-link step not on its output: {}",
            cmd.join(" ")
        )));
    }
    if cmd.first().is_some_and(|x| x.ends_with("/pefixup")) {
        return Ok(format!(
            "pefixup {}",
            cmd.get(1)
                .ok_or_else(|| Error::new("pefixup missing option"))?
        ));
    }
    if cmd.len() == 3
        && cmd[0] == format!("{CANON}/tools/build-infra")
        && cmd[1] == "fix-lld-forwarding"
    {
        return Ok("fix_lld_forwarding".into());
    }
    if cmd.first().is_some_and(|x| x.ends_with("/llvm-strip")) {
        return Ok(format!(
            "strip {}",
            cmd.get(1..cmd.len().saturating_sub(1))
                .unwrap_or_default()
                .join(" ")
        ));
    }
    Err(Error::new(format!(
        "unmodelled post-link step: {}",
        cmd.join(" ")
    )))
}
pub fn parse_cell(outs: &str, command: &str, arch: &str) -> Result<Value> {
    let steps: Vec<Vec<String>> = command
        .split(" && ")
        .map(|s| {
            shlex::split(s).ok_or_else(|| Error::new("invalid shell quoting in cargo command"))
        })
        .collect::<Result<_>>()?;
    let short = command.chars().take(120).collect::<String>();
    if steps.first().and_then(|x| x.first()).map(String::as_str) != Some("cd") {
        return Err(Error::new(format!("cargo command without its cd: {short}")));
    }
    let run = steps
        .get(1)
        .ok_or_else(|| Error::new("cargo command missing env step"))?;
    if run.len() < 3 || run[..3] != ["/usr/bin/cmake", "-E", "env"] {
        return Err(Error::new(format!(
            "cargo command without its env: {short}"
        )));
    }
    let at = run
        .iter()
        .position(|x| x == "cargo")
        .ok_or_else(|| Error::new("cargo command missing cargo"))?;
    if at < 3 {
        return Err(Error::new("invalid cargo environment"));
    }
    // Right before cargo, the small view it runs in: `<repo>/tools/build-infra small-workspace --`.
    let at = match run.get(at.saturating_sub(3)..at) {
        Some([prog, sub, dashes])
            if at >= 6
                && prog.ends_with("/build-infra")
                && sub == "small-workspace"
                && dashes == "--" =>
        {
            at - 3
        }
        _ => at,
    };
    // The cargo edge's broker ticket (host-jobs.cmake VIBEOS_EDGE_LAUNCHER) sits between
    // the env and cargo: `<repo>/.cache/host-jobs/host-jobs --kind edge --`. Not cell data.
    let env_end = match run.get(at.saturating_sub(4)..at) {
        Some([prog, kind, edge, dashes])
            if at >= 7
                && prog.ends_with("/host-jobs")
                && kind == "--kind"
                && edge == "edge"
                && dashes == "--" =>
        {
            at - 4
        }
        _ => at,
    };
    // The whole-cell cache (vibeos-test cell_cache.rs) sits before the launcher:
    // `<repo>/tools/test-infra cell-cache --spec FILE --`. Not cell data either.
    let env_end = match run.get(env_end.saturating_sub(5)..env_end) {
        Some([prog, sub, spec, _, dashes])
            if env_end >= 8
                && prog.ends_with("/test-infra")
                && sub == "cell-cache"
                && spec == "--spec"
                && dashes == "--" =>
        {
            env_end - 5
        }
        _ => env_end,
    };
    let mut env = BTreeMap::new();
    for arg in &run[3..env_end] {
        let (k, v) = arg
            .split_once('=')
            .ok_or_else(|| Error::new(format!("invalid cargo env {arg}")))?;
        env.insert(k, v);
    }
    let args = &run[at..];
    let opt = |k: &str| -> Result<&str> {
        let i = args
            .iter()
            .position(|a| a == k)
            .ok_or_else(|| Error::new(format!("cargo command missing {k}")))?;
        args.get(i + 1)
            .map(String::as_str)
            .ok_or_else(|| Error::new(format!("cargo command missing value after {k}")))
    };
    let krate = opt("-p")?;
    let target = opt("--target")?.replace(&format!("{CANON}/"), "");
    let target_dir = Path::new(
        env.get("CARGO_TARGET_DIR")
            .ok_or_else(|| Error::new("cargo command missing CARGO_TARGET_DIR"))?,
    )
    .file_name()
    .ok_or_else(|| Error::new("invalid target directory"))?
    .to_string_lossy()
    .into_owned();
    let mut saved = serde_json::Map::new();
    for k in ["RUSTFLAGS", "RUSTUP_TOOLCHAIN", "VIBEOS_PIC_HAL"] {
        if let Some(v) = env.get(k) {
            saved.insert(k.into(), json!(v));
        }
    }
    let bins = if args.iter().any(|v| v == "--bins") {
        json!("all")
    } else {
        let mut bins = Vec::new();
        for (i, x) in args.iter().enumerate() {
            if x == "--bin" {
                bins.push(
                    args.get(i + 1)
                        .ok_or_else(|| Error::new("cargo --bin missing value"))?
                        .clone(),
                );
            }
        }
        json!(bins)
    };
    // Post-link commands operate on the private candidate. The cell manifest
    // names its published destination, independent of staging layout.
    let mut publications = BTreeMap::new();
    for step in &steps[2..] {
        if step.get(1).map(String::as_str) != Some("retarget-depfile") {
            continue;
        }
        if let Some(at) = step.iter().position(|x| x == "--publish-dir") {
            let dir = step.get(at + 1).ok_or("missing publication directory")?;
            for out in &step[at + 2..] {
                let name = Path::new(out).file_name().ok_or("missing publication name")?;
                if publications.insert(Path::new(dir).join(name), out.as_str()).is_some() {
                    return Err("duplicate post-link candidate".into());
                }
            }
            if publications.is_empty() {
                return Err("missing published outputs".into());
            }
        }
    }
    let staged = !publications.is_empty();
    let mut outputs = Vec::new();
    let mut copies = Vec::new();
    let mut i = 2;
    while i < steps.len() {
        let s = &steps[i];
        if s.len() >= 5 && s[..3] == ["/usr/bin/cmake", "-E", "copy"] {
            let src = &s[3];
            let dst = &s[4];
            let mut posts = Vec::new();
            let mut copy = None;
            i += 1;
            while i < steps.len() {
                if let Some(to) = kept(&steps[i], dst) {
                    copy = Some(to);
                    posts.push(KEEP_UNSTRIPPED.to_owned());
                } else if steps[i].last() == Some(dst)
                    && !(steps[i].len() >= 3 && steps[i][..3] == ["/usr/bin/cmake", "-E", "copy"])
                {
                    posts.push(post(&steps[i], dst, arch)?);
                } else {
                    break;
                }
                i += 1;
            }
            let dst = if staged {
                publications.remove(Path::new(dst)).ok_or("unpublished post-link candidate")?
            } else {
                dst.as_str()
            };
            if let Some(copy) = copy {
                if Path::new(copy) != unstripped(Path::new(dst)) {
                    return Err(Error::new(format!(
                        "{krate}: {copy} is not {dst}.unstripped"
                    )));
                }
                copies.push(build_rel(copy, arch)?);
            }
            outputs.push(json!({"bin":Path::new(src).file_stem().unwrap_or_default().to_string_lossy(),"out":build_rel(dst,arch)?,"post":posts}));
        } else {
            i += 1;
        }
    }
    let mut declared: Vec<_> = outs
        .split('|')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    declared.sort();
    let mut actual: Vec<_> = outputs
        .iter()
        .filter_map(|v| v["out"].as_str().map(str::to_owned))
        .chain(copies)
        .collect();
    actual.sort();
    if !publications.is_empty() || declared != actual {
        return Err(Error::new(format!(
            "{krate}: copies do not match the declared outputs"
        )));
    }
    Ok(
        json!({"crate":krate,"target":target,"build_std":args.iter().any(|x|x=="build-std=core,alloc,compiler_builtins"),"env":saved,"target_dir":target_dir,"bins":bins,"outputs":outputs}),
    )
}
pub fn derive(arch_name: &str, root: &Path) -> Result<Vec<Value>> {
    arch(arch_name)?;
    let p = root.join(format!("build-{arch_name}/build.ninja"));
    if !p.exists() {
        return Err(Error::new(format!(
            "{} missing: configure with ./vibeos-cli build --arch {arch_name}",
            p.display()
        )));
    }
    crate::ninja::require_configured(
        &local(root, &root.join(format!("build-{arch_name}")))?,
        root,
    )?;
    let text = read(&local(root, &p)?)?;
    let pattern = Regex::new(
        r"\nbuild ([^\n]*?): CUSTOM_COMMAND[^\n]*\n  COMMAND = ([^\n]*)\n  DESC = Cargo-linking ([^\n]*)",
    )?;
    let mut cells = Vec::new();
    let mut seen = BTreeSet::new();
    let build = local(root, p.parent().unwrap())?;
    for c in pattern.captures_iter(&text) {
        // CMake spills large multi-output recipes (i386 keyboard layouts)
        // into a script. Read its commands as data, never invoke the shell.
        let expanded;
        let mut command = &c[2];
        if command.starts_with("/bin/sh ") {
            let args = shlex::split(command).ok_or("invalid CMake script invocation")?;
            let [_, path, tag] = args.as_slice() else {
                return Err("unexpected CMake script invocation".into());
            };
            if !path.ends_with(".sh") || tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("invalid CMake script path or tag".into());
            }
            let script = read(&local(&build, Path::new(path))?)?;
            let mut lines = script.lines().filter(|line| !line.trim().is_empty());
            if lines.next() != Some("set -e") {
                return Err("unexpected CMake script preamble".into());
            }
            expanded = lines.collect::<Vec<_>>().join(" && ");
            command = &expanded;
        }
        let v = parse_cell(&c[1], command, arch_name)?;
        let name = v["crate"].as_str().unwrap();
        if !seen.insert(name.to_owned()) {
            return Err(Error::new(format!(
                "build-{arch_name}: a crate links twice"
            )));
        }
        cells.push(v);
    }
    cells.sort_by(|a, b| a["crate"].as_str().cmp(&b["crate"].as_str()));
    Ok(cells)
}
/// Every file that a build step running cargo publishes into `build`, relative to it, and
/// what lies beside each: its depfiles and its private staging folder. Read from the
/// configured graph, archives and cells alike, so a new cell needs no list.
pub fn cargo_outputs(build: &Path, root: &Path) -> Result<(BTreeSet<String>, BTreeSet<PathBuf>)> {
    let (mut outs, mut beside) = (BTreeSet::new(), BTreeSet::new());
    let ninja = build.join("build.ninja");
    if !ninja.is_file() {
        return Ok((outs, beside));
    }
    let text = read(&ninja)?;
    let step = Regex::new(r"(?m)^build ([^\n]*?): CUSTOM_COMMAND[^\n]*\n  COMMAND = ([^\n]*)$")?;
    let staging = Regex::new(r"--publish-dir (\S+)")?;
    let own = |p: &str| {
        let p = p.strip_prefix(&format!("{CANON}/")).map_or_else(|| PathBuf::from(p), |r| root.join(r));
        if p.is_absolute() { p } else { build.join(p) }
    };
    for c in step.captures_iter(&text) {
        // CMake spills a long recipe into a script.
        let script = c[2].strip_prefix("/bin/sh ").and_then(|r| r.split(' ').next());
        let command = match script {
            Some(p) => read(&own(p))?,
            None => c[2].to_owned(),
        };
        if !command.contains("CARGO_TARGET_DIR=") {
            continue;
        }
        // The second spelling of each output is ninja's absolute alias of the first.
        for out in c[1].split_whitespace().filter(|o| *o != "|" && !o.starts_with('$')) {
            for side in ["d", "cargo.d"] {
                beside.insert(own(&format!("{out}.{side}")));
            }
            outs.insert(out.to_owned());
        }
        beside.extend(staging.captures_iter(&command).map(|m| own(&m[1])));
    }
    Ok((outs, beside))
}
pub fn render(cells: &[Value]) -> String {
    cells
        .iter()
        .map(|v| format!("{}\n", super::json::dumps(v, true)))
        .collect()
}
pub fn load(arch_name: &str, root: &Path) -> Result<Vec<Value>> {
    arch(arch_name)?;
    let p = manifest_path(arch_name, root);
    if !p.exists() {
        return Err(Error::new(format!(
            "{} missing: python3 tools/cell_manifest.py --write",
            p.display()
        )));
    }
    read(&local(root, &p)?)?
        .lines()
        .filter(|s| !s.trim().is_empty())
        .map(|s| serde_json::from_str(s).map_err(Into::into))
        .collect()
}
pub fn current(arch_name: &str, root: &Path) -> Result<Vec<Value>> {
    if root.join(format!("build-{arch_name}/build.ninja")).exists() {
        derive(arch_name, root)
    } else {
        load(arch_name, root)
    }
}
pub fn drift(committed: &[Value], derived: &[Value]) -> Result<Vec<String>> {
    let to_map = |v: &[Value]| -> Result<BTreeMap<String, Value>> {
        v.iter()
            .map(|x| {
                Ok((
                    x["crate"]
                        .as_str()
                        .ok_or_else(|| Error::new("manifest cell missing crate"))?
                        .into(),
                    x.clone(),
                ))
            })
            .collect()
    };
    let have = to_map(committed)?;
    let want = to_map(derived)?;
    let mut out = Vec::new();
    for k in want.keys().filter(|k| !have.contains_key(*k)) {
        out.push(format!("+ {k}"));
    }
    for k in have.keys().filter(|k| !want.contains_key(*k)) {
        out.push(format!("- {k}"));
    }
    for k in want
        .keys()
        .filter(|k| have.contains_key(*k) && want[*k] != have[*k])
    {
        out.push(format!("~ {k}"));
    }
    Ok(out)
}
pub fn write_plan(root: &Path, arches: &[String]) -> Result<BTreeMap<PathBuf, String>> {
    let mut out = BTreeMap::new();
    for a in arches {
        out.insert(manifest_path(a, root), render(&derive(a, root)?));
    }
    Ok(out)
}
