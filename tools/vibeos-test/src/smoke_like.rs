//! `smoke --like <run dir>`: boot the way an earlier smoke booted.
//!
//! Reproducing a failed boot used to mean remembering which knobs its launcher set. A gate's
//! smoke lanes boot `--no-net --smp 2`; a plain `smoke --repeat 6` of a gate's SMP-only 0x19
//! booted uniprocessor, went 6/6 green and was nearly read as a flake (gate JlgoQD). Every
//! smoke now records its boot knobs and the identity of the media it booted
//! (`invocation` in summary.json); `--like` reads them back, applies each one the command
//! line left unset, prints every knob it took and every one that differs, and refuses when
//! the media is not the media that run booted. The staleness guard runs as usual after it.
//!
//! A run older than the record still carries its realized QEMU argv
//! (`boot*/<arch>_launch.json`): `-smp`, an NVMe controller and `-m` are read from there,
//! and the media must be no newer than that launch.
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use vibeos_build::{Error, Result};

/// The options that change what the guest sees. Not here: how the run is driven or
/// reported (`repeat`, `until`, `attach_on_fail`, `allow_stale`, `timing`), and `arch`,
/// which must match rather than be taken.
pub const KNOBS: &[&str] = &[
    "smp",
    "ahci",
    "isa_ide",
    "gic",
    "smmu",
    "cpu",
    "headless",
    "boot_nvme",
    "xhci",
    "nvme",
    "nvme_bridge",
    "nvme_segment",
    "no_net",
    "payload",
    "vm_memory",
    "tripwire",
    "fail_on",
    "require_probe",
    "doom",
    "ladder",
    "media",
];

/// An option the command line left at its default.
fn unset(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => !b,
        Some(Value::String(s)) => s.is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Number(n)) => n.as_i64() == Some(0),
        _ => false,
    }
}

fn show(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "on".into(),
        other => other.to_string(),
    }
}

/// The knobs of `options` that are set, for the record.
pub fn record(options: &Value) -> Value {
    let mut out = Map::new();
    for k in KNOBS {
        if !unset(options.get(*k)) {
            out.insert((*k).into(), options[*k].clone());
        }
    }
    Value::Object(out)
}

/// The media a boot of `arch` reads: `--media`/VIBEOS_BOOT_MEDIA, else the tree's own.
pub fn media_path(
    root: &Path,
    arch: &str,
    env: &std::collections::BTreeMap<String, String>,
) -> PathBuf {
    if let Some(m) = env.get("VIBEOS_BOOT_MEDIA").filter(|m| !m.is_empty()) {
        return PathBuf::from(m);
    }
    if arch.starts_with("arm64") {
        if let Ok(dir) = vibeos_build::arm64_media::dir_from(
            env.get(vibeos_build::arm64_media::ENV).map(String::as_str),
        ) {
            return root.join(vibeos_build::arm64_media::boot_rel(&dir));
        }
    }
    root.join(format!(
        "build-{}/livecd.iso",
        arch.split('-').next().unwrap_or(arch)
    ))
}

/// `{path, size, mtime_ns}`, or null when the media is absent.
pub fn identity(path: &Path) -> Value {
    match fs::metadata(path) {
        Ok(m) => json!({
            "path": path,
            "size": m.len(),
            "mtime_ns": m.modified().ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as u64),
        }),
        Err(_) => Value::Null,
    }
}

/// The smoke run under `dir`: `dir` itself, or the single smoke run a gate lane folder holds.
fn find_run(dir: &Path) -> std::result::Result<PathBuf, String> {
    let is_smoke = |p: &Path| {
        fs::read(p.join("summary.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .is_some_and(|s| s["command"] == "smoke")
    };
    if is_smoke(dir) {
        return Ok(dir.to_owned());
    }
    let mut found = Vec::new();
    let mut stack = vec![(dir.to_owned(), 0)];
    while let Some((d, depth)) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if is_smoke(&p) {
                    found.push(p);
                } else if depth < 1 {
                    stack.push((p, depth + 1));
                }
            }
        }
    }
    found.sort();
    match found.len() {
        1 => Ok(found.pop().unwrap()),
        0 => Err(format!(
            "no smoke run (summary.json with command smoke) in {}",
            dir.display()
        )),
        _ => Err(format!(
            "{} holds {} smoke runs; name one: {}",
            dir.display(),
            found.len(),
            found
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// The first boot's launch record of a run.
fn launch(run: &Path) -> Option<(Value, PathBuf)> {
    let mut boots: Vec<_> = fs::read_dir(run)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("boot"))
        })
        .collect();
    boots.sort();
    for b in boots {
        for e in fs::read_dir(&b).into_iter().flatten().flatten() {
            let p = e.path();
            if p.to_string_lossy().ends_with("_launch.json") {
                let v = serde_json::from_slice(&fs::read(&p).ok()?).ok()?;
                return Some((v, p));
            }
        }
    }
    None
}

/// What a run that predates the record says about itself, from its realized QEMU argv.
fn derived(summary: &Value, launch: &Value) -> Value {
    let argv: Vec<&str> = launch["argv"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let after = |flag: &str| {
        argv.iter()
            .position(|a| *a == flag)
            .and_then(|i| argv.get(i + 1))
            .copied()
    };
    let mut out = Map::new();
    if let Some(n) = after("-smp")
        .and_then(|v| v.split(',').next()?.parse::<i64>().ok())
        .filter(|n| *n > 1)
    {
        out.insert("smp".into(), json!(n));
    }
    if argv.iter().any(|a| a.starts_with("nvme,")) {
        out.insert("nvme".into(), json!(true));
    }
    if let Some(m) = after("-m") {
        out.insert("vm_memory".into(), json!(m));
    }
    if let Some(p) = summary["payload"].as_str().filter(|p| !p.is_empty()) {
        out.insert("payload".into(), json!(p));
    }
    Value::Object(out)
}

pub struct Liked {
    /// The options to boot with.
    pub options: Value,
    /// One line per knob taken, overridden or unknown, for the stage's salient lines.
    pub lines: Vec<String>,
    pub run: PathBuf,
    /// The image to boot (VIBEOS_BOOT_MEDIA) when that run booted another than the build's.
    pub boot_media: Option<PathBuf>,
}

/// Resolve `--like`. `Err((classification, detail, salient))` refuses the boot.
pub fn resolve(
    root: &Path,
    options: &Value,
    env: &std::collections::BTreeMap<String, String>,
) -> Result<std::result::Result<Liked, (String, String, Vec<String>)>> {
    let refuse = |class: &str, detail: String, salient: Vec<String>| {
        Ok(Err((class.into(), detail, salient)))
    };
    let given = PathBuf::from(options["like"].as_str().unwrap_or(""));
    let given = if given.is_absolute() {
        given
    } else {
        root.join(given)
    };
    let run = match find_run(&given) {
        Ok(r) => r,
        Err(e) => return refuse("BAD_ARGS", e, vec![]),
    };
    let summary: Value =
        serde_json::from_slice(&fs::read(run.join("summary.json")).map_err(Error::from)?)?;
    let arch = options["arch"].as_str().unwrap_or("");
    let theirs = summary["arch"].as_str().unwrap_or("");
    if arch != theirs {
        return refuse(
            "BAD_ARGS",
            format!("--arch {arch}, but that run booted {theirs}"),
            vec![format!("re-run with --arch {theirs}")],
        );
    }
    let launched = launch(&run);
    let (knobs, recorded_media) = match summary.get("invocation") {
        Some(inv) => (inv["args"].clone(), Some(inv["media"].clone())),
        None => match &launched {
            Some((l, _)) => (derived(&summary, l), None),
            None => {
                return refuse(
                    "BAD_ARGS",
                    format!(
                        "{} recorded no invocation and never launched a VM",
                        run.display()
                    ),
                    vec!["it was refused before boot; there is nothing to reproduce".into()],
                )
            }
        },
    };
    let mut lines = Vec::new();
    if summary.get("invocation").is_none() {
        lines.push(
            "that run predates the invocation record: smp, nvme, memory and payload come from \
             its QEMU argv, and any tripwire or other knob it set is UNKNOWN"
                .into(),
        );
    }
    let mut merged = options.clone();
    for k in KNOBS {
        let want = knobs.get(*k).cloned().unwrap_or(Value::Null);
        let have = options.get(*k);
        match (unset(have), unset(Some(&want))) {
            (true, false) => {
                lines.push(format!(
                    "--{} {} (from that run)",
                    k.replace('_', "-"),
                    show(&want)
                ));
                merged[*k] = want;
            }
            (false, _) if have != Some(&want) => lines.push(format!(
                "--{} {} DIFFERS: that run had {}",
                k.replace('_', "-"),
                show(have.unwrap()),
                if unset(Some(&want)) {
                    "it unset".into()
                } else {
                    show(&want)
                }
            )),
            _ => {}
        }
    }
    // A run may have booted something else than the build's livecd.iso: `--media`, or the image
    // the gate masters for a payload lane. Boot that again when it is this tree's own.
    let mut media = media_path(root, arch, env);
    let mut boot_media = None;
    if let Some(m) = merged["media"].as_str().filter(|m| !m.is_empty()) {
        let m = root.join(m);
        media = fs::canonicalize(&m).unwrap_or(m);
    } else if env.get("VIBEOS_BOOT_MEDIA").is_none_or(|m| m.is_empty()) {
        let theirs = recorded_media
            .as_ref()
            .and_then(|m| m["path"].as_str())
            .map(PathBuf::from);
        if let Some(theirs) = theirs.filter(|t| *t != media && t.starts_with(root) && t.is_file()) {
            media = theirs.clone();
            boot_media = Some(theirs);
        }
    }
    let now = identity(&media);
    match recorded_media {
        Some(then) if !then.is_null() => {
            let same = then["path"] == now["path"]
                && then["size"] == now["size"]
                && then["mtime_ns"] == now["mtime_ns"];
            if !same {
                return refuse(
                    "MEDIA_MISMATCH",
                    format!("{} is not the media that run booted", media.display()),
                    vec![format!("that run: {then}"), format!("now: {now}"),
                         "the media was rebuilt or replaced since; a repro on it tests a different build".into()],
                );
            }
            lines.push(format!(
                "media: {} unchanged since that run",
                media.display()
            ));
        }
        _ => {
            let launched_at = launched
                .as_ref()
                .and_then(|(_, p)| fs::metadata(p).ok()?.modified().ok());
            let built_at = fs::metadata(&media).ok().and_then(|m| m.modified().ok());
            match (launched_at, built_at) {
                (Some(l), Some(b)) if b <= l => lines.push(format!(
                    "media: {} predates that run's launch (no identity was recorded)",
                    media.display()
                )),
                (_, None) => {
                    return refuse(
                        "MEDIA_MISMATCH",
                        format!("{} does not exist", media.display()),
                        vec![],
                    )
                }
                _ => {
                    return refuse(
                        "MEDIA_MISMATCH",
                        format!("{} is newer than that run's launch", media.display()),
                        vec![
                            "the media was rebuilt since; a repro on it tests a different build"
                                .into(),
                        ],
                    )
                }
            }
        }
    }
    Ok(Ok(Liked {
        options: merged,
        lines,
        run,
        boot_media,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn dir(tag: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("smoke-like-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn write(p: &Path, v: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, v).unwrap();
    }

    #[test]
    fn a_recorded_run_lends_its_knobs_and_an_explicit_flag_still_wins() {
        let d = dir("rec");
        let root = &d.0;
        write(&root.join("build-amd64/livecd.iso"), "media");
        let media = identity(&root.join("build-amd64/livecd.iso"));
        let run = root.join("gate/smoke-amd64-bios-a1/20261204-095240-Qf9ow4-smoke-amd64-bios");
        write(
            &run.join("summary.json"),
            &json!({"command":"smoke","arch":"amd64-bios",
            "invocation":{"args":{"smp":2,"no_net":true,"tripwire":"SPECIALPOOL=*"},"media":media}})
            .to_string(),
        );
        let opts =
            json!({"arch":"amd64-bios","like":root.join("gate/smoke-amd64-bios-a1"),"smp":4});
        let liked = resolve(root, &opts, &BTreeMap::new()).unwrap().unwrap();
        assert_eq!(liked.options["no_net"], true);
        assert_eq!(liked.options["tripwire"], "SPECIALPOOL=*");
        assert_eq!(liked.options["smp"], 4, "the command line wins");
        assert!(
            liked
                .lines
                .iter()
                .any(|l| l == "--smp 4 DIFFERS: that run had 2"),
            "{:?}",
            liked.lines
        );
        // Rebuilt media refuses.
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(&root.join("build-amd64/livecd.iso"), "media2");
        let (class, _, _) = resolve(root, &opts, &BTreeMap::new())
            .unwrap()
            .err()
            .unwrap();
        assert_eq!(class, "MEDIA_MISMATCH");
        // A different arch refuses.
        let wrong = json!({"arch":"amd64","like":run});
        assert_eq!(
            resolve(root, &wrong, &BTreeMap::new())
                .unwrap()
                .err()
                .unwrap()
                .0,
            "BAD_ARGS"
        );
    }

    #[test]
    fn a_payload_lane_boots_the_image_that_run_booted() {
        let d = dir("lane");
        let root = &d.0;
        write(&root.join("build-amd64/livecd.iso"), "stock");
        let lane = root.join("build-amd64/media-pay/livecd.iso");
        write(&lane, "payload");
        let run = root.join("gate/r");
        let record = |media: Value| {
            write(
                &run.join("summary.json"),
                &json!({"command":"smoke","arch":"amd64",
                "invocation":{"args":{"payload":"pay"},"media":media}})
                .to_string(),
            )
        };
        record(identity(&lane));
        let opts = json!({"arch":"amd64","like":run});
        let env = BTreeMap::new();
        let liked = resolve(root, &opts, &env).unwrap().unwrap();
        assert_eq!(liked.boot_media.as_ref(), Some(&lane));
        // The environment names another image: that one is compared, and it is not the run's.
        let named = BTreeMap::from([(
            "VIBEOS_BOOT_MEDIA".to_string(),
            root.join("build-amd64/livecd.iso").display().to_string(),
        )]);
        let class = |r: Result<std::result::Result<Liked, (String, String, Vec<String>)>>| {
            r.unwrap().err().unwrap().0
        };
        assert_eq!(class(resolve(root, &opts, &named)), "MEDIA_MISMATCH");
        // Mastered again since.
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(&lane, "payload2");
        assert_eq!(class(resolve(root, &opts, &env)), "MEDIA_MISMATCH");
        // Another worktree's image is never booted from here.
        let other = dir("lane-other");
        write(&other.0.join("livecd.iso"), "theirs");
        record(identity(&other.0.join("livecd.iso")));
        assert_eq!(class(resolve(root, &opts, &env)), "MEDIA_MISMATCH");
    }

    #[test]
    fn an_old_run_is_read_from_its_qemu_argv() {
        let d = dir("old");
        let root = &d.0;
        write(&root.join("build-amd64/livecd.iso"), "media");
        std::thread::sleep(std::time::Duration::from_millis(20));
        let run = root.join("r");
        write(
            &run.join("summary.json"),
            &json!({"command":"smoke","arch":"amd64-bios"}).to_string(),
        );
        write(
            &run.join("boot0/amd64-bios_launch.json"),
            &json!({"argv":["qemu","-device","nvme,serial=X,drive=nvme0","-smp","2","-m","512M"]})
                .to_string(),
        );
        let liked = resolve(
            root,
            &json!({"arch":"amd64-bios","like":run}),
            &BTreeMap::new(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(liked.options["smp"], 2);
        assert_eq!(liked.options["nvme"], true);
        assert_eq!(liked.options["vm_memory"], "512M");
        assert!(liked.lines[0].contains("UNKNOWN"));
        assert!(
            liked.lines.iter().any(|l| l.contains("predates")),
            "{:?}",
            liked.lines
        );
    }

    #[test]
    fn a_folder_of_several_runs_must_name_one() {
        let d = dir("many");
        for r in ["a", "b"] {
            write(
                &d.0.join(r).join("summary.json"),
                r#"{"command":"smoke","arch":"i386"}"#,
            );
        }
        let e = resolve(&d.0, &json!({"arch":"i386","like":d.0}), &BTreeMap::new())
            .unwrap()
            .err()
            .unwrap();
        assert!(e.1.contains("holds 2 smoke runs"), "{e:?}");
    }
}
