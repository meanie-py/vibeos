//! Boot-media manifests and explicit mastering plans.
use crate::{arch, cell_manifest, local, read, Error, Result};
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    process::Command,
};
pub const CDS: [&str; 3] = ["livecd", "bootcd", "bootcdregtest"];
pub const CAB: &str = "build:reactos.cab";
pub const CAB_INF: &str = "build:boot/bootdata/packages/reactos.inf";
/// A populated two-level destination is a staged set, rather than one module.
pub const STAGE_MIN: usize = 10;
pub const PACKAGES: &str = "{BUILD}/boot/bootdata/packages";
pub fn manifest_path(a: &str, root: &Path) -> PathBuf {
    root.join(format!("boot/media/{a}.json"))
}
pub fn enc(path: &str, a: &str, cells: &BTreeSet<String>) -> Result<String> {
    let base = format!("/tmp/vibeos/build-{a}/");
    if let Some(rel) = path.strip_prefix(&base) {
        return Ok(format!(
            "{}:{rel}",
            if cells.contains(rel) { "cell" } else { "build" }
        ));
    }
    if let Some(rel) = path.strip_prefix("/tmp/vibeos/") {
        return Ok(format!("repo:{rel}"));
    }
    Err(Error::new(format!("media source outside the tree: {path}")))
}
pub fn enc_cmd(cmd: &str, a: &str) -> String {
    cmd.replace(&format!("/tmp/vibeos/build-{a}"), "{BUILD}")
        .replace("/tmp/vibeos", "{REPO}")
}
pub fn command(ninja: &str, cd: &str) -> String {
    let p = format!(
        r"\nbuild boot/CMakeFiles/{} [^\n]*\n  COMMAND = ([^\n]*)\n",
        regex::escape(cd)
    );
    Regex::new(&p)
        .unwrap()
        .captures(ninja)
        .map(|c| c[1].into())
        .unwrap_or_default()
}
pub fn output_command(ninja: &str, out: &str) -> Result<String> {
    let p = format!(
        r"\nbuild {} [^\n]*\n  COMMAND = ([^\n]*)\n",
        regex::escape(out)
    );
    Regex::new(&p)?
        .captures(ninja)
        .map(|c| c[1].into())
        .ok_or_else(|| Error::new(format!("build.ninja: no command makes {out}")))
}
pub fn derive_cab(
    a: &str,
    build: &Path,
    ninja: &str,
    cells: &BTreeSet<String>,
    root: &Path,
) -> Result<Value> {
    let dynfile = local(
        root,
        &build.join("boot/bootdata/packages/reactos.dff.Debug.dyn"),
    )?;
    let pat = Regex::new(r#"^"([^"]+)" (.+)$"#)?;
    let mut files = Vec::new();
    for line in read(&dynfile)?.lines() {
        let c = pat.captures(line).ok_or_else(|| {
            Error::new(format!("{}: unmodelled line {line:?}", dynfile.display()))
        })?;
        files.push(json!([enc(&c[1], a, cells)?, &c[2]]));
    }
    Ok(
        json!({"dff":"repo:boot/bootdata/packages/reactos.dff.in","inf_command":enc_cmd(&output_command(ninja,"boot/bootdata/packages/reactos.inf")?,a),"cab_command":enc_cmd(&output_command(ninja,"reactos.cab")?,a),"files":files}),
    )
}
pub fn derive(a: &str, root: &Path) -> Result<Value> {
    arch(a)?;
    let build = root.join(format!("build-{a}"));
    crate::ninja::require_configured(&local(root, &build)?, root)?;
    let ninja = read(&local(root, &build.join("build.ninja"))?)?;
    let mut cells = BTreeSet::new();
    for cell in cell_manifest::current(a, root)? {
        for o in array(&cell["outputs"], "outputs")? {
            cells.insert(string(&o["out"], "cell output")?.to_owned());
        }
    }
    let mut cds = serde_json::Map::new();
    for cd in CDS {
        let p = build.join(format!("boot/{cd}.Debug.lst"));
        if !p.exists() {
            return Err(Error::new(format!(
                "{} missing: configure with ./vibeos-cli build --arch {a}",
                p.display()
            )));
        }
        let mut entries = Vec::new();
        for line in read(&local(root, &p)?)?.lines() {
            let (dest, src) = match line.rsplit_once('=') {
                Some((d, s)) => (Some(d), s),
                None => (None, line),
            };
            entries.push(json!([dest, enc(src, a, &cells)?]));
        }
        cds.insert(
            cd.into(),
            json!({"entries":entries,"command":enc_cmd(&command(&ninja,cd),a)}),
        );
    }
    let mut out = json!({"config":"Debug","cds":cds});
    if cds_values(&out)?.iter().any(|c| {
        c["entries"].as_array().is_some_and(|e| {
            e.iter()
                .any(|e| e.get(1).and_then(Value::as_str) == Some(CAB))
        })
    }) {
        out["cab"] = derive_cab(a, &build, &ninja, &cells, root)?;
    }
    Ok(out)
}
fn array<'a>(v: &'a Value, field: &str) -> Result<&'a Vec<Value>> {
    v.as_array()
        .ok_or_else(|| Error::new(format!("manifest missing {field} array")))
}
fn string<'a>(v: &'a Value, field: &str) -> Result<&'a str> {
    v.as_str()
        .ok_or_else(|| Error::new(format!("manifest missing {field} string")))
}
fn cds_values(v: &Value) -> Result<Vec<&Value>> {
    Ok(v["cds"]
        .as_object()
        .ok_or_else(|| Error::new("manifest missing cds object"))?
        .values()
        .collect())
}
/// The one winetest the gate builds into every i386 tree (`--winetests user32`, gate_child's
/// build), which amd64's syswow64 then stages: a local stage like kmtests, not a payload.
static GATE_WINETEST: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
    Regex::new(r"(?:^|[:/])modules/rostests/winetests/user32/user32_winetest\.exe$").unwrap()
});
/// Why a derived manifest carries payload rostests (so it cannot become the committed list),
/// or None. `committed` refuses on it; `--check` reports it as "cannot judge".
pub fn payload_rostests(m: &Value, a: &str) -> Result<Option<String>> {
    let p = Regex::new(r"(?:^|/)modules/rostests/([^/]+)/")?;
    let mut hits = BTreeSet::new();
    for spec in cds_values(m)? {
        for entry in array(&spec["entries"], "entries")? {
            let s = string(&entry[1], "source")?;
            let rel = s.split_once(':').map(|x| x.1).unwrap_or("");
            if let Some(c) = p.captures(rel) {
                if !["kmtests", "testdata"].contains(&&c[1]) && !GATE_WINETEST.is_match(rel) {
                    hits.insert(c[1].to_owned());
                }
            }
        }
    }
    if !hits.is_empty() {
        let arch = if a.is_empty() { "<arch>" } else { a };
        let mut msg=format!("build-{arch} carries payload rostests ({}): the committed lists carry kmtests and testdata only, and these options stay on once a payload build sets them. Rebuild without them, then write (a plain build turns ENABLE_ROSTESTS off, --reconcile-sticky the apitests/kmtests a payload build left on): ./vibeos-cli build --arch {arch} --reconcile-sticky && tools/build-infra media-manifest --write --arch {arch}",hits.iter().cloned().collect::<Vec<_>>().join(", "));
        if hits.contains("winetests") {
            msg.push_str(". The winetest A/B control (boot/bootdata/CMakeLists.txt) also stages build-i386's user32_winetest.exe onto i386 livecd and amd64 syswow64 whenever that file exists, so for amd64 also `rm -r build-i386/modules/rostests/winetests` and run the same command for i386 first");
        }
        return Ok(Some(msg));
    }
    Ok(None)
}
pub fn committed(m: &Value, a: &str) -> Result<Value> {
    if let Some(msg) = payload_rostests(m, a)? {
        return Err(Error::new(msg));
    }
    Ok(without_local_stages(m))
}
/// The committed lists describe the DEFAULT image, so entries a configure stages from local
/// state are left out of them (and out of what --check compares):
/// - kmtests/testdata, which ENABLE_ROSTESTS_KMTESTS adds (the integration tree runs with it
///   ON for conformance; the committed lists never carried them), and the gate's
///   user32_winetest (GATE_WINETEST);
/// - repo files under a gitignored `build-*` directory other than build-<arch> (wow64cpu's
///   `if(EXISTS ${REACTOS_SOURCE_DIR}/build-fex-hello/<guest>.exe)` stages whatever FEX
///   guests that checkout happens to have built: 14 such entries were committed in amd64.json);
/// wow64cpu's on-demand extras (doom, sqlite32, lua32: gitignored outputs staged only if
/// present) are `without_ignored_repo_files`' business, which asks git rather than naming
/// directories, so the next on-demand extra is covered too.
/// Excluded entries are counted on stderr, never dropped silently.
pub fn without_local_stages(m: &Value) -> Value {
    let rostest = Regex::new(r"(?:^|[:/])modules/rostests/(?:kmtests|testdata)/").unwrap();
    let local = Regex::new(r"^repo:build-[^/]+/").unwrap();
    let arch_build = Regex::new(r"^repo:build-(?:i386|amd64|arm64)/").unwrap();
    let mut out = m.clone();
    let mut dropped = 0usize;
    if let Some(cds) = out["cds"].as_object_mut() {
        for spec in cds.values_mut() {
            if let Some(entries) = spec["entries"].as_array_mut() {
                entries.retain(|e| {
                    let src = e.get(1).and_then(Value::as_str).unwrap_or("");
                    let keep = !(rostest.is_match(src)
                        || GATE_WINETEST.is_match(src)
                        || (local.is_match(src) && !arch_build.is_match(src)));
                    if !keep {
                        dropped += 1;
                    }
                    keep
                });
            }
        }
    }
    // The cab's file list (reactos.dff) is `[src, dir]`, the source FIRST, unlike the CD
    // lists' `[dest, src]`: missing that left 38 kmtests/testdata files per arch in.
    // (get_mut, not IndexMut: indexing a manifest with no cab would CREATE one.)
    if let Some(files) = out
        .get_mut("cab")
        .and_then(|c| c.get_mut("files"))
        .and_then(Value::as_array_mut)
    {
        files.retain(|e| {
            let src = e.get(0).and_then(Value::as_str).unwrap_or("");
            let keep = !(rostest.is_match(src)
                || GATE_WINETEST.is_match(src)
                || (local.is_match(src) && !arch_build.is_match(src)));
            if !keep {
                dropped += 1;
            }
            keep
        });
    }
    if dropped > 0 {
        eprintln!("media-manifest: left {dropped} locally-staged entries (kmtests/testdata, build-fex-hello and similar) out of the committed lists");
    }
    out
}
/// The other half of `without_local_stages`, which needs the repo: a `repo:` source that git
/// IGNORES is a local build product, not part of the default image, and a configure stages it
/// only because it exists here. wow64cpu's `if(EXISTS ...)` guest list does that for
/// tools/doom/doom-i386.exe, tools/stress/{sqlite,lua}/*32.exe and doom1.wad, so `--check`
/// failed in any tree that had built them and passed in one that had not. Tracked files are
/// never ignored (git check-ignore reports only untracked paths), so nothing real can drop.
/// No-op outside a git checkout's ignore rules, and a hard error if git itself fails.
pub fn without_ignored_repo_files(m: &Value, root: &Path) -> Result<Value> {
    let mut srcs = BTreeSet::new();
    let mut each = |src: &str| {
        // build-* is gitignored as a whole but is NOT local state here: build-<arch> is the
        // wow64 staging, and the other build-* dirs are `without_local_stages`' business.
        if let Some(rel) = src.strip_prefix("repo:") {
            if !rel.starts_with("build-") {
                srcs.insert(rel.to_owned());
            }
        }
    };
    if let Some(cds) = m["cds"].as_object() {
        for spec in cds.values() {
            for e in spec["entries"].as_array().into_iter().flatten() {
                each(e.get(1).and_then(Value::as_str).unwrap_or(""));
            }
        }
    }
    if let Some(files) = m
        .get("cab")
        .and_then(|c| c.get("files"))
        .and_then(Value::as_array)
    {
        for e in files {
            each(e.get(0).and_then(Value::as_str).unwrap_or(""));
        }
    }
    if srcs.is_empty() {
        return Ok(m.clone());
    }
    let mut child = Command::new("git")
        .current_dir(root)
        .args(["check-ignore", "--stdin", "-z"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    {
        use std::io::Write;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error::new("git check-ignore: no stdin"))?;
        for s in &srcs {
            stdin.write_all(s.as_bytes())?;
            stdin.write_all(b"\0")?;
        }
    }
    let out = child.wait_with_output()?;
    // 0: some ignored, 1: none ignored, anything else: git failed, and guessing would make the
    // committed lists depend on which way the guess went.
    if !matches!(out.status.code(), Some(0) | Some(1)) {
        return Err(Error::new(format!(
            "git check-ignore failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    let ignored: BTreeSet<String> = out
        .stdout
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();
    if ignored.is_empty() {
        return Ok(m.clone());
    }
    let gone = |src: &str| {
        src.strip_prefix("repo:")
            .is_some_and(|r| ignored.contains(r))
    };
    let mut out = m.clone();
    let mut dropped = 0usize;
    if let Some(cds) = out["cds"].as_object_mut() {
        for spec in cds.values_mut() {
            if let Some(entries) = spec["entries"].as_array_mut() {
                entries.retain(|e| {
                    let keep = !gone(e.get(1).and_then(Value::as_str).unwrap_or(""));
                    dropped += usize::from(!keep);
                    keep
                });
            }
        }
    }
    if let Some(files) = out
        .get_mut("cab")
        .and_then(|c| c.get_mut("files"))
        .and_then(Value::as_array_mut)
    {
        files.retain(|e| {
            let keep = !gone(e.get(0).and_then(Value::as_str).unwrap_or(""));
            dropped += usize::from(!keep);
            keep
        });
    }
    eprintln!("media-manifest: left {dropped} gitignored repo files (locally built guests) out of the committed lists");
    Ok(out)
}
pub fn render(m: &Value) -> Result<String> {
    let mut out = vec![format!(
        "{{\"config\": {}, \"cds\": {{",
        super::json::dumps(&m["config"], false)
    )];
    let cds = m["cds"]
        .as_object()
        .ok_or_else(|| Error::new("manifest missing cds object"))?;
    let mut list: Vec<_> = cds.iter().collect();
    list.sort_by(|a, b| a.0.cmp(b.0));
    for (i, (cd, spec)) in list.iter().enumerate() {
        out.push(format!(" {}: {{", super::json::dumps(&json!(cd), false)));
        out.push(format!(
            "  \"command\": {},",
            super::json::dumps(&spec["command"], false)
        ));
        out.push("  \"entries\": [".into());
        out.push(
            array(&spec["entries"], "entries")?
                .iter()
                .map(|e| format!("   {}", super::json::dumps(e, false)))
                .collect::<Vec<_>>()
                .join(",\n"),
        );
        out.push("  ]".into());
        out.push(format!(" }}{}", if i + 1 < list.len() { "," } else { "" }));
    }
    if m.get("cab").is_none() {
        out.push("}}".into());
        return Ok(out.join("\n") + "\n");
    }
    out.push("}, \"cab\": {".into());
    let cab = &m["cab"];
    for k in ["dff", "inf_command", "cab_command"] {
        out.push(format!(
            "  {}: {},",
            super::json::dumps(&json!(k), false),
            super::json::dumps(&cab[k], false)
        ));
    }
    out.push("  \"files\": [".into());
    out.push(
        array(&cab["files"], "files")?
            .iter()
            .map(|e| format!("   {}", super::json::dumps(e, false)))
            .collect::<Vec<_>>()
            .join(",\n"),
    );
    out.push("  ]".into());
    out.push("}}".into());
    Ok(out.join("\n") + "\n")
}
pub fn load(a: &str, root: &Path) -> Result<Value> {
    arch(a)?;
    let p = manifest_path(a, root);
    if !p.exists() {
        return Err(Error::new(format!(
            "{} missing: python3 tools/media_manifest.py --write",
            p.display()
        )));
    }
    Ok(serde_json::from_str(&read(&local(root, &p)?)?)?)
}
pub fn current(a: &str, root: &Path) -> Result<Value> {
    if root.join(format!("build-{a}/build.ninja")).exists() {
        derive(a, root)
    } else {
        load(a, root)
    }
}
fn safe_rel(rel: &str) -> Result<&Path> {
    let p = Path::new(rel);
    if p.is_absolute()
        || p.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        return Err(Error::new(format!("unsafe media source path: {rel}")));
    }
    Ok(p)
}
pub fn resolve(src: &str, build: &Path, root: &Path, cells: Option<&Path>) -> Result<PathBuf> {
    let (kind, rel) = src.split_once(':').unwrap_or((src, ""));
    let base = match kind {
        "cell" => cells.unwrap_or(build),
        "build" => build,
        "repo" => root,
        _ => return Err(Error::new(format!("unknown media source {src:?}"))),
    };
    Ok(base.join(safe_rel(rel)?))
}
pub fn write_list(entries: &[Value], locations: &BTreeMap<String, PathBuf>) -> Result<String> {
    let mut lines = Vec::new();
    for e in entries {
        let src = string(&e[1], "source")?;
        let path = locations
            .get(src)
            .ok_or_else(|| Error::new(format!("no resolved source {src}")))?;
        lines.push(if e[0].is_null() {
            path.display().to_string()
        } else {
            format!("{}={}", string(&e[0], "destination")?, path.display())
        });
    }
    Ok(lines.join("\n") + "\n")
}
pub fn cells_source(cells: &Path, a: &str) -> Result<String> {
    let p = cells.join(".cells.json");
    if !p.exists() {
        return Err(Error::new(format!(
            "{} missing: build every cell with cargo_orchestrate.py --arch {a} --manifest",
            p.display()
        )));
    }
    let v: Value = serde_json::from_str(&read(&p)?)?;
    if v["arch"].as_str() != Some(a) {
        return Err(Error::new(format!(
            "{} holds {} cells, not {a}",
            cells.display(),
            v["arch"].as_str().unwrap_or("None")
        )));
    }
    Ok(string(&v["source"], "source")?.to_owned())
}
fn git(root: &Path, args: &[&str], index: Option<&Path>) -> Result<Vec<u8>> {
    let mut c = Command::new("git");
    c.current_dir(root).args(args);
    if let Some(p) = index {
        c.env("GIT_INDEX_FILE", p);
    }
    let out = c.output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(out.stdout)
}
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub fn source_hash(root: &Path) -> Result<String> {
    let raw = git(root, &["rev-parse", "--git-path", "index"], None)?;
    let s = String::from_utf8(raw).map_err(|e| Error::new(e.to_string()))?;
    let path = Path::new(s.trim());
    let index = if path.is_absolute() {
        path.to_owned()
    } else {
        root.join(path)
    };
    let mut suffix = 0u64;
    let dir = loop {
        let p = std::env::temp_dir().join(format!("vibeos-prov-{}-{suffix}", std::process::id()));
        match std::fs::create_dir(&p) {
            Ok(()) => break p,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => suffix += 1,
            Err(e) => return Err(e.into()),
        }
    };
    let guard = Scratch(dir);
    let temp = guard.0.join("index");
    if index.is_file() {
        crate::copy_git_index(&index, &temp)?;
    }
    git(root, &["add", "-A"], Some(&temp))?;
    let data = git(
        root,
        &[
            "ls-files",
            "-s",
            "--",
            ".",
            ":(exclude)docs",
            ":(exclude)*.md",
            ":(exclude).github",
            ":(exclude).claude",
            ":(exclude)tools/lint-baseline",
            ":(exclude)tools/cohab-census.txt",
            ":(exclude)tools/pi4",
            ":(exclude)tools/pi5",
            ":(exclude,glob)tests/**/test_*.py",
            ":(exclude,glob)tools/test_*.py",
            ":(exclude)tests/qemu/vm.py",
        ],
        Some(&temp),
    )?;
    Ok(format!("{:x}", Sha256::digest(data)))
}
pub fn check_tools(cmd: &str) -> Result<()> {
    let r = Regex::new(r"(\S+/host-tools/bin/\w+)")?;
    for c in r.captures_iter(cmd) {
        if !Path::new(&c[1]).exists() {
            return Err(Error::new(format!("{} missing: a cmake-off build's generated SDK makes it (cargo_orchestrate.py --manifest --cmake-off), a cmake build makes it too",&c[1])));
        }
    }
    Ok(())
}
pub fn run(cmd: &str) -> Result<()> {
    check_tools(cmd)?;
    let result = Command::new("bash").arg("-c").arg(cmd).output()?;
    if !result.status.success() {
        return Err(Error::new(format!(
            "media command failed ({}): {cmd}\n{}{}",
            result.status,
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(())
}
fn checked_sources(root: &Path, build: &Path, cells: Option<&Path>, src: &str) -> Result<PathBuf> {
    let p = resolve(src, build, root, cells)?;
    let kind = src.split(':').next().unwrap_or("");
    if kind == "build" || (kind == "cell" && cells.is_none()) || kind == "repo" {
        return local(root, &p);
    }
    if kind == "cell" {
        return local(cells.expect("checked cell root"), &p);
    }
    Ok(p)
}
pub fn recab(
    m: &Value,
    out: &Path,
    build: &Path,
    root: &Path,
    cells: &Path,
) -> Result<BTreeMap<String, PathBuf>> {
    let build = local(root, build)?;
    let build = build.as_path();
    let cab = &m["cab"];
    let dir = out.join("cab");
    let mut rows = Vec::new();
    for e in array(&cab["files"], "cab files")? {
        let src = string(&e[0], "cab source")?;
        let p = checked_sources(root, build, Some(cells), src)?;
        if !p.exists() {
            return Err(Error::new(format!(
                "reactos.cab: source missing: {}",
                p.display()
            )));
        }
        rows.push(format!(
            "\"{}\" {}\n",
            p.display(),
            string(&e[1], "cab flags")?
        ));
    }
    let dff = checked_sources(root, build, Some(cells), string(&cab["dff"], "cab dff")?)?;
    let head = read(&dff)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("reactos.dff"), head + &rows.concat())?;
    for key in ["inf_command", "cab_command"] {
        let cmd = string(&cab[key], key)?
            .replace(PACKAGES, &dir.to_string_lossy())
            .replace(
                "{BUILD}/reactos.inf",
                &dir.join("reactos.inf").to_string_lossy(),
            )
            .replace("cd {BUILD} ", &format!("cd {} ", dir.display()))
            .replace("{BUILD}", &build.to_string_lossy())
            .replace("{REPO}", &root.to_string_lossy());
        run(&cmd)?;
    }
    let made = BTreeMap::from([
        (CAB.into(), dir.join("reactos.cab")),
        (CAB_INF.into(), dir.join("reactos.inf")),
    ]);
    for p in made.values() {
        if !p.exists() {
            return Err(Error::new(format!("cabman made no {}", p.display())));
        }
    }
    Ok(made)
}
pub fn assemble(
    a: &str,
    cd: &str,
    out: &Path,
    cells: Option<&Path>,
    root: &Path,
) -> Result<PathBuf> {
    arch(a)?;
    if !CDS.contains(&cd) {
        return Err(Error::new(format!("unknown CD {cd}")));
    }
    let source = source_hash(root)?;
    if let Some(c) = cells {
        if cells_source(c, a)? != source {
            return Err(Error::new(format!("{} was built from another source tree: rebuild it with cargo_orchestrate.py --arch {a} --manifest",c.display())));
        }
    }
    let m = current(a, root)?;
    let spec = m["cds"]
        .get(cd)
        .ok_or_else(|| Error::new(format!("manifest has no {cd}")))?;
    let build = local(root, &root.join(format!("build-{a}")))?;
    std::fs::create_dir_all(out)?;
    let out = out.canonicalize()?;
    for arch in crate::ARCHES {
        let dir = root.join(format!("build-{arch}"));
        if dir.exists() && out.starts_with(dir.canonicalize()?) {
            return Err(Error::new("media output must be outside the build tree"));
        }
    }
    let entries = array(&spec["entries"], "entries")?;
    let mut where_ = BTreeMap::new();
    for e in entries {
        let src = string(&e[1], "source")?;
        let path = if cells.is_some() && (src == CAB || src == CAB_INF) {
            resolve(src, &build, root, cells)?
        } else {
            checked_sources(root, &build, cells, src)?
        };
        where_.insert(src.to_owned(), path);
    }
    if let Some(c) = cells {
        if where_.contains_key(CAB) {
            where_.extend(recab(&m, &out, &build, root, c)?);
        }
    }
    let missing: Vec<_> = where_.values().filter(|p| !p.exists()).take(3).collect();
    if !missing.is_empty() {
        return Err(Error::new(format!(
            "{cd}: sources missing, first {missing:?}"
        )));
    }
    let lst = out.join(format!("{cd}.lst"));
    std::fs::write(&lst, write_list(entries, &where_)?)?;
    let command = string(&spec["command"], "command")?;
    let image;
    if !command.is_empty() {
        let cfg = string(&m["config"], "config")?;
        image = out.join(format!("{cd}.iso"));
        let cmd = command
            .replace(
                &format!("{{BUILD}}/boot/{cd}.{cfg}.lst"),
                &lst.to_string_lossy(),
            )
            .replace(
                &format!("{{BUILD}}/boot/{cd}.stripped.lst"),
                &out.join(format!("{cd}.stripped.lst")).to_string_lossy(),
            )
            .replace(
                "{BUILD}/boot/stripped ",
                &format!("{} ", out.join("stripped").display()),
            )
            .replace(&format!("{{BUILD}}/{cd}.iso"), &image.to_string_lossy())
            .replace("{BUILD}", &build.to_string_lossy())
            .replace("{REPO}", &root.to_string_lossy());
        if image.exists() {
            std::fs::remove_file(&image)?;
        }
        run(&cmd)?;
    } else if cd == "livecd" && a == "arm64" {
        image = out.join("livecd.img");
        if image.exists() {
            std::fs::remove_file(&image)?;
        }
        let status = Command::new("bash")
            .arg(root.join("qemu/mkramdisk.sh"))
            .arg("--lst")
            .arg(&lst)
            .arg("--out-dir")
            .arg(&out)
            .status()?;
        if !status.success() {
            return Err(Error::new(format!("mkramdisk failed: {status}")));
        }
    } else {
        return Ok(lst);
    }
    if source_hash(root)? != source {
        return Err(Error::new(
            "the source tree changed while the image was mastered",
        ));
    }
    let digest = format!("{:x}", Sha256::digest(std::fs::read(&image)?));
    let stamp = json!({"arch":a,"cd":cd,"image":image.file_name().unwrap_or_default().to_string_lossy(),"sha256":digest,"source":source,"cells":cells.map(|p|p.to_string_lossy().into_owned())});
    let fields = ["arch", "cd", "image", "sha256", "source", "cells"];
    let lines = fields
        .iter()
        .map(|k| {
            format!(
                " {}: {}",
                super::json::dumps(&json!(k), false),
                super::json::dumps(&stamp[*k], false)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    std::fs::write(
        out.join(format!("{cd}.provenance.json")),
        format!("{{\n{lines}\n}}\n"),
    )?;
    Ok(image)
}
/// Whole staged destination directories present in `have` and absent in `want`.
pub fn vanished_dirs(have: &Value, want: &Value) -> Result<Vec<String>> {
    // Counted per directory, and per (directory, build dir it stages from): amd64's
    // reactos/syswow64 holds the amd64 build's own NLS files beside the 518 binaries it stages
    // from build-i386, so a build-amd64 configured without build-i386 (a headers-only check
    // tree) kept the directory, the guard saw nothing missing, and `--check` said "stale" with
    // a --write fix that would have dropped the whole SysWOW64 set.
    fn dirs(manifest: &Value) -> Result<BTreeMap<String, usize>> {
        let mut counts = BTreeMap::new();
        for cd in cds_values(manifest)? {
            let Some(entries) = cd.get("entries") else {
                continue;
            };
            for entry in array(entries, "entries")? {
                let dest = if entry[0].is_null() {
                    ""
                } else {
                    string(&entry[0], "destination")?
                };
                let parts: Vec<_> = dest.split('/').collect();
                if parts.len() > 2 {
                    let dir = parts[..2].join("/");
                    let from = entry[1]
                        .as_str()
                        .and_then(|s| s.strip_prefix("repo:"))
                        .and_then(|s| s.split('/').next())
                        .filter(|b| b.starts_with("build-"));
                    if let Some(b) = from {
                        *counts.entry(format!("{dir} (from {b})")).or_insert(0) += 1;
                    }
                    *counts.entry(dir).or_insert(0) += 1;
                }
            }
        }
        Ok(counts)
    }
    let have = dirs(have)?;
    let want = dirs(want)?;
    let gone: Vec<String> = have
        .into_iter()
        .filter_map(|(dir, n)| (n >= STAGE_MIN && !want.contains_key(&dir)).then_some(dir))
        .collect();
    // A whole directory gone already says its groups are.
    Ok(gone
        .iter()
        .filter(|g| {
            g.split_once(" (from ")
                .is_none_or(|(dir, _)| !gone.iter().any(|d| d == dir))
        })
        .cloned()
        .collect())
}

/// The build dirs a manifest stages binaries from (`repo:build-<x>/...` sources), sorted.
fn source_builds(m: &Value) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for spec in cds_values(m)? {
        for entry in array(&spec["entries"], "entries")? {
            let s = string(&entry[1], "source")?;
            if let Some(rel) = s.strip_prefix("repo:") {
                if let Some(first) = rel.split('/').next().filter(|f| f.starts_with("build-")) {
                    out.insert(first.to_owned());
                }
            }
        }
    }
    Ok(out)
}

/// What this arch's derived list cannot see: another build dir's files, staged here, that are
/// newer than `build-<a>/build.ninja`. A cross-build list (amd64's syswow64 is build-i386's
/// import closure) is computed at CONFIGURE time and baked into build.ninja, so after the
/// other arch rebuilds, build.ninja still answers from the old binaries. On 257 a rebuilt
/// build-i386 (kbdjpn.dll gained the literals naming five kbd DLLs) left build-amd64,
/// configured 12 minutes earlier, deriving the old list.
fn snapshot_older_than(root: &Path, a: &str, m: &Value) -> Result<Vec<String>> {
    let own = format!("build-{a}");
    let Ok(configured) = std::fs::metadata(root.join(&own).join("build.ninja")).and_then(|m| m.modified())
    else {
        return Ok(vec![]);
    };
    let mut newer: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for spec in cds_values(m)? {
        for entry in array(&spec["entries"], "entries")? {
            let s = string(&entry[1], "source")?;
            let Some(rel) = s.strip_prefix("repo:") else { continue };
            let Some(build) = rel.split('/').next().filter(|b| b.starts_with("build-") && *b != own) else {
                continue;
            };
            let fresher = std::fs::metadata(root.join(rel))
                .and_then(|m| m.modified())
                .is_ok_and(|t| t > configured);
            if fresher {
                let e = newer.entry(build.to_owned()).or_insert((0, rel.to_owned()));
                e.0 += 1;
            }
        }
    }
    Ok(newer
        .into_iter()
        .map(|(b, (n, first))| {
            format!("{own} was configured before {b} rebuilt {n} file(s) it stages (e.g. {first}); the list is a configure-time snapshot, so reconfigure {own} (./vibeos-cli build --arch {a})")
        })
        .collect())
}

/// Why a manifest cannot be judged against this build dir, as a `--check` line.
pub type Unjudged = String;

fn plan(
    root: &Path,
    arches: &[String],
    guard_drop: bool,
    unjudged: Option<&mut Vec<Unjudged>>,
) -> Result<BTreeMap<PathBuf, String>> {
    let mut out = BTreeMap::new();
    let mut unjudged = unjudged;
    for a in arches {
        let path = manifest_path(a, root);
        let derived = derive(a, root)?;
        if let Some(list) = unjudged.as_deref_mut() {
            // A payload build's configure adds its test corpus to the image: such a build
            // cannot say what the DEFAULT image's list should be. Before this was an error,
            // and the native lint turned one rule's error into SCANNER_ERROR for every rule.
            if let Some(why) = payload_rostests(&derived, a)? {
                list.push(format!(
                    "{}: cannot judge: {why}",
                    path.strip_prefix(root).unwrap_or(&path).display()
                ));
                continue;
            }
        }
        let want = without_ignored_repo_files(&committed(&derived, a)?, root)?;
        if let Some(list) = unjudged.as_deref_mut() {
            // --check, and the derived list differs: if a build dir it stages binaries FROM
            // predates this tree, the difference may be that build's, not the manifest's, and
            // `--write` would commit the older list. amd64's syswow64 reads build-i386; batch
            // 257 added five kbd DLLs to it while build-i386 was still 256's, and the
            // suggested --write would have deleted the correct lines.
            if path.exists() && std::fs::read(&path).ok() != Some(render(&want)?.into_bytes()) {
                let behind = source_builds(&want)?
                    .into_iter()
                    .filter_map(|b| {
                        crate::provenance::sources_moved_since(root, &root.join(&b))
                            .map(|why| why.map(|why| format!("{b} {why}")))
                            .transpose()
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut behind = behind;
                behind.extend(snapshot_older_than(root, a, &want)?);
                if !behind.is_empty() {
                    list.push(format!(
                        "{}: cannot judge: it differs from what this build derives, but {}; the difference may be the build's, not the manifest's (fix that build first, then re-check; do NOT --write first)",
                        path.strip_prefix(root).unwrap_or(&path).display(),
                        behind.join("; ")
                    ));
                    continue;
                }
            }
            // --check: a build without a stage the committed manifest fills says nothing
            // about the manifest, so comparing would print "stale" plus a --write fix that
            // the guard below refuses. Say what is really wrong.
            if path.exists() {
                let gone = vanished_dirs(&load(a, root)?, &want)?;
                if !gone.is_empty() {
                    list.push(format!(
                        "{}: cannot judge: build-{a} carries nothing under {}, which the committed manifest fills (fix: ./vibeos-cli build --arch {a}; or tools/build-infra media-manifest --write --allow-drop --arch {a} if the stage was removed)",
                        path.strip_prefix(root).unwrap_or(&path).display(),
                        gone.join(", ")
                    ));
                    continue;
                }
            }
        } else if guard_drop && path.exists() {
            let gone = vanished_dirs(&load(a, root)?, &want)?;
            if !gone.is_empty() {
                return Err(Error::new(format!(
                    "{}: build-{a} carries nothing under {}, which the committed manifest fills; a build configured without that stage (amd64's SysWOW64 needs build-i386 first) would write a smaller manifest. Build the stage, or pass --allow-drop if it is removed.",
                    path.strip_prefix(root).unwrap_or(&path).display(), gone.join(", ")
                )));
            }
        }
        out.insert(path, render(&want)?);
    }
    Ok(out)
}

/// Derive comparison bytes. A manifest whose stage the build lacks is not compared: its
/// reason goes to `unjudged` (the --check exit is then 2, never a false "stale").
pub fn check_plan(
    root: &Path,
    arches: &[String],
    unjudged: &mut Vec<Unjudged>,
) -> Result<BTreeMap<PathBuf, String>> {
    plan(root, arches, false, Some(unjudged))
}

/// Native callers, including Cargo-cell refresh, preserve populated staged sets.
pub fn write_plan(root: &Path, arches: &[String]) -> Result<BTreeMap<PathBuf, String>> {
    write_plan_with_options(root, arches, false)
}

/// The explicit CLI override for a deliberately removed stage.
pub fn write_plan_with_options(
    root: &Path,
    arches: &[String],
    allow_drop: bool,
) -> Result<BTreeMap<PathBuf, String>> {
    plan(root, arches, !allow_drop, None)
}

#[cfg(test)]
mod ignored_repo_file_tests {
    use super::without_ignored_repo_files;
    use serde_json::json;
    use std::process::Command;

    #[test]
    fn gitignored_guests_drop_and_tracked_or_build_dir_files_stay() {
        let dir = std::env::temp_dir().join(format!("mm-ignored-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tools/doom")).unwrap();
        std::fs::write(dir.join(".gitignore"), "build-*/\n").unwrap();
        std::fs::write(dir.join("tools/doom/.gitignore"), "doom-*.exe\n").unwrap();
        std::fs::write(dir.join("tools/doom/doom-i386.exe"), "x").unwrap();
        std::fs::write(dir.join("tools/doom/README"), "x").unwrap();
        // fex's two pinned cases (wow64cpu's on-demand extras): doom and sqlite32.
        std::fs::create_dir_all(dir.join("tools/stress/sqlite")).unwrap();
        std::fs::write(dir.join("tools/stress/sqlite/.gitignore"), "sqlite32.exe\n").unwrap();
        std::fs::write(dir.join("tools/stress/sqlite/sqlite32.exe"), "x").unwrap();
        let ok = Command::new("git")
            .arg("init")
            .arg("-q")
            .current_dir(&dir)
            .status()
            .unwrap();
        assert!(ok.success());
        let m = json!({"cds": {"livecd": {"entries": [
            ["reactos/syswow64/doom.exe", "repo:tools/doom/doom-i386.exe"],
            ["reactos/syswow64/sqlite32.exe", "repo:tools/stress/sqlite/sqlite32.exe"],
            ["reactos/syswow64/calc.exe", "repo:build-i386/base/applications/calc/calc.exe"],
            ["reactos/readme", "repo:tools/doom/README"],
            ["reactos/system32/kernel32.dll", "cell:dll/win32/kernel32/kernel32.dll"]
        ]}}, "cab": {"files": [["repo:tools/doom/doom-i386.exe", "1"], ["repo:tools/doom/README", "1"]]}});
        let out = without_ignored_repo_files(&m, &dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let srcs: Vec<_> = out["cds"]["livecd"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e[1].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(
            srcs,
            [
                "repo:build-i386/base/applications/calc/calc.exe",
                "repo:tools/doom/README",
                "cell:dll/win32/kernel32/kernel32.dll"
            ]
        );
        let cab: Vec<_> = out["cab"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e[0].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(cab, ["repo:tools/doom/README"]);
    }
}

#[cfg(test)]
mod local_stage_tests {
    use super::without_local_stages;
    use serde_json::json;

    #[test]
    fn locally_staged_entries_never_reach_the_committed_lists() {
        let m = json!({"config": "Debug", "cds": {"livecd": {"command": [], "entries": [
            ["reactos/system32/kernel32.dll", "cell:dll/win32/kernel32/kernel32.dll"],
            ["reactos/syswow64/calc.exe", "repo:build-i386/base/applications/calc/calc.exe"],
            ["reactos/system32/hello64.exe", "repo:build-fex-hello/hello64.exe"],
            ["reactos/bin/kmtest_drv.sys", "build:modules/rostests/kmtests/kmtest_drv/kmtest_drv.sys"],
            ["reactos/bin/testdata/x", "build:modules/rostests/testdata/x"],
            ["reactos/syswow64/user32_winetest.exe", "repo:build-i386/modules/rostests/winetests/user32/user32_winetest.exe"],
            ["reactos/system32/drivers/etc/hosts", "repo:boot/bootdata/hosts"]
        ]}}});
        let mut m = m;
        m["cab"] = json!({"files": [
            ["build:modules/rostests/kmtests/ntos_cc/cccopyread_drv.sys", "7"],
            ["repo:modules/rostests/testdata/test.ttf", "8"],
            ["repo:build-fex-hello/hello64.exe", "1"],
            ["cell:dll/win32/kernel32/kernel32.dll", "1"]
        ]});
        // The gate's winetest is a local stage, not a payload that refuses the whole list...
        assert_eq!(super::payload_rostests(&m, "amd64").unwrap(), None);
        // ...but any other winetest still is.
        let mut other = m.clone();
        other["cds"]["livecd"]["entries"]
            .as_array_mut()
            .unwrap()
            .push(json!([
                "reactos/bin/msxml3_winetest.exe",
                "build:modules/rostests/winetests/msxml3/msxml3_winetest.exe"
            ]));
        assert!(super::payload_rostests(&other, "amd64").unwrap().is_some());
        let out = without_local_stages(&m);
        let cab: Vec<_> = out["cab"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e[0].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(cab, ["cell:dll/win32/kernel32/kernel32.dll"]);
        let srcs: Vec<_> = out["cds"]["livecd"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e[1].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(
            srcs,
            [
                "cell:dll/win32/kernel32/kernel32.dll",
                // An arch build dir is the wow64 staging, not local state.
                "repo:build-i386/base/applications/calc/calc.exe",
                "repo:boot/bootdata/hosts"
            ]
        );
    }
}

#[cfg(test)]
mod cross_build_tests {
    use super::{snapshot_older_than, source_builds};
    use serde_json::json;

    #[test]
    fn a_foreign_file_rebuilt_after_configure_makes_the_snapshot_unjudgeable() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        for d in ["build-amd64", "build-i386/dll"] {
            std::fs::create_dir_all(r.join(d)).unwrap();
        }
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
        let ninja = std::fs::File::create(r.join("build-amd64/build.ninja")).unwrap();
        ninja.set_modified(old).unwrap();
        std::fs::write(r.join("build-amd64/a.dll"), "").unwrap(); // own build: never counted
        std::fs::write(r.join("build-i386/dll/k.dll"), "").unwrap();
        let m = json!({"cds": {"livecd": {"entries": [
            ["reactos/system32/a.dll", "repo:build-amd64/a.dll"],
            ["reactos/syswow64/k.dll", "repo:build-i386/dll/k.dll"],
        ]}}});
        let why = snapshot_older_than(r, "amd64", &m).unwrap();
        assert_eq!(why.len(), 1, "{why:?}");
        assert!(why[0].contains("build-amd64 was configured before build-i386 rebuilt 1 file(s)"), "{}", why[0]);
        // Configured after the rebuild: the snapshot saw it.
        std::fs::File::options().write(true).open(r.join("build-amd64/build.ninja")).unwrap()
            .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
        assert!(snapshot_older_than(r, "amd64", &m).unwrap().is_empty());
    }

    #[test]
    fn a_manifest_names_every_build_dir_it_stages_from() {
        let m = json!({"cds": {"livecd": {"entries": [
            ["reactos/system32/a.dll", "repo:build-amd64/dll/a.dll"],
            ["reactos/syswow64/b.dll", "repo:build-i386/dll/b.dll"],
            ["reactos/syswow64/doom.exe", "repo:tools/doom/doom-i386.exe"],
            ["reactos/reactos.cab", "build:reactos.cab"],
        ]}}});
        assert_eq!(
            source_builds(&m).unwrap().into_iter().collect::<Vec<_>>(),
            ["build-amd64", "build-i386"]
        );
    }

    #[test]
    fn a_build_dir_without_a_stamp_cannot_vouch_for_its_binaries() {
        let t = tempfile::tempdir().unwrap();
        let why = crate::provenance::sources_moved_since(t.path(), t.path())
            .unwrap()
            .unwrap();
        assert!(why.contains("no build stamp"), "{why}");
    }
}
