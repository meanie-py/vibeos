//! Resource recipes shared by native regeneration and the artifact drift checker.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    OnceLock,
};

pub const NAMES: &[&str] = &["ntdll-res", "ntoskrnl-res", "win32k-res"];
pub const ARCHES: &[&str] = &["i386", "amd64", "arm64"];
/// The UP and the MP kernel: one resource script, a file for each.
const KERNELS: &[&str] = &["ntoskrnl", "ntkrnlmp"];

fn specs() -> &'static Value {
    static SPECS: OnceLock<Value> = OnceLock::new();
    SPECS.get_or_init(|| {
        serde_json::from_str(include_str!("resource_specs.json")).expect("resource manifest")
    })
}
fn arr(value: &Value) -> &[Value] {
    value.as_array().expect("resource array")
}
fn text(value: &Value) -> &str {
    value.as_str().expect("resource string")
}
fn path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
fn define(args: &mut Vec<String>, pairs: &Value) {
    for pair in arr(pairs) {
        args.push(match pair[1].as_str() {
            Some(value) => format!("-D{}={value}", text(&pair[0])),
            None => format!("-D{}", text(&pair[0])),
        });
    }
}

pub struct Job {
    pub stem: String,
    pub output: PathBuf,
    pub argv: Vec<String>,
    pub cwd: PathBuf,
    stage: Option<PathBuf>,
    checkout: PathBuf,
}


pub fn plan(
    root: &Path,
    family: &str,
    module: &str,
    arch: &str,
    work: &Path,
) -> Result<Job, String> {
    if !ARCHES.contains(&arch) {
        return Err(format!("unknown arch: {arch}"));
    }
    let all = specs();
    let cfg = &all[family];
    if cfg.is_null() {
        return Err(format!("unknown resource family: {family}"));
    }
    let acfg = if family == "ntdll" {
        &cfg["ARCHES"][arch]
    } else {
        &all["KERNEL_ARCHES"][arch]
    };
    if acfg.is_null() {
        return Err(format!(
            "{family} has no {arch} build: the kernel is amd64 and arm64 only"
        ));
    }
    let triple = text(&acfg["triple"]);
    let bindir = root.join(".build-tools/llvm-mingw/bin");
    let windres = bindir.join(format!("{triple}-windres"));
    let clang = bindir.join(format!("{triple}-clang"));
    let mut argv = vec![path(&windres), "-O".into(), "coff".into()];
    let mcfg = &cfg["MODULES"][module];
    let mut includes = Vec::new();
    let source;
    let destination;
    let mut stage = None;
    if family == "ntdll" {
        if mcfg.is_null() {
            return Err(format!("unknown ntdll module: {module}"));
        }
        source = root.join(text(&mcfg["rc"]));
        destination = root.join(text(&mcfg["out"]).replace("{arch}", arch));
        for inc in arr(&mcfg["includes"]) {
            let base = if text(&inc[0]) == "bld" {
                root.join(format!("build-{arch}"))
            } else {
                root.to_owned()
            };
            includes.push(base.join(text(&inc[1])));
        }
    } else {
        source = root.join(text(&cfg["RC_SOURCE"]));
        destination = root.join(format!(
            "sdk/lib/rust/{module}-cargo/data/{family}-{arch}.rc.res"
        ));
        let key = if family == "win32k" {
            "WIN32K_INCLUDES"
        } else {
            "KERNEL_INCLUDES"
        };
        includes.extend(arr(&cfg[key]).iter().map(|s| root.join(text(s))));
        if family == "ntoskrnl" {
            includes.push(work.join("mc-stage"));
            stage = Some(root.join(format!("build-{arch}/sdk/include/reactos/mc")));
        } else if family == "win32k" {
            includes.push(root.join(format!("build-{arch}/sdk/include")));
            includes.push(root.join(format!("build-{arch}/sdk/include/reactos")));
        }
    }
    for inc in includes {
        argv.extend(["-I".into(), path(&inc)]);
    }
    argv.extend([
        format!("--preprocessor={}", clang.display()),
        format!("--preprocessor-arg=--target={triple}"),
        "--preprocessor-arg=-E".into(),
        "--preprocessor-arg=-nostdinc".into(),
        "--preprocessor-arg=-xc-header".into(),
    ]);
    if family == "ntdll" {
        define(&mut argv, &cfg["COMMON_DEFINES"]);
    } else {
        argv.extend([
            "-DRC_INVOKED".into(),
            "-D__WIN32__=1".into(),
            "-D__FLAT__=1".into(),
        ]);
    }
    argv.extend(
        arr(&all["LANGUAGES"])
            .iter()
            .map(|s| format!("-DLANGUAGE_{}", text(s))),
    );
    match family {
        "ntdll" => {
            define(&mut argv, &cfg["TAIL_DEFINES"]);
            argv.extend(
                arr(&acfg["defines"])
                    .iter()
                    .map(|s| format!("-D{}", text(s))),
            );
        }
        "ntoskrnl" => {
            define(&mut argv, &cfg["KERNEL_DEFINES_COMMON"]);
            // The MP kernel, the one that boots: ntoskrnl.rc names it by this.
            if module == "ntkrnlmp" {
                argv.push("-DCONFIG_SMP".into());
            }
            define(&mut argv, &acfg["defines"]);
        }
        "win32k" => {
            define(&mut argv, &cfg["WIN32K_DEFINES_COMMON"]);
            define(&mut argv, &acfg["defines"]);
        }
        _ => unreachable!(),
    }
    argv.extend([path(&source), path(&work.join(format!("{module}.rc.res")))]);
    Ok(Job {
        stem: module.into(),
        output: destination,
        argv,
        cwd: root.into(),
        stage,
        checkout: root.into(),
    })
}

static TEMP_ID: AtomicU64 = AtomicU64::new(0);
pub struct TempDir(PathBuf);
impl TempDir {
    pub fn new() -> Result<Self, String> {
        for _ in 0..100 {
            let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir()
                .join(format!("vibeos-codegen-res-{}-{id}", std::process::id()));
            match fs::create_dir(&p) {
                Ok(()) => return Ok(Self(p)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("cannot allocate a resource work directory".into())
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn execute(job: &Job, work: &Path) -> Result<Vec<u8>, String> {
    execute_with_argv(job, job.argv.clone(), work)
}

pub fn execute_with_argv(job: &Job, argv: Vec<String>, work: &Path) -> Result<Vec<u8>, String> {
    let root = fs::canonicalize(&job.checkout).map_err(|e| e.to_string())?;
    for pair in argv.windows(2) {
        if pair[0] != "-I" {
            continue;
        }
        let include = Path::new(&pair[1]);
        if include
            .strip_prefix(&job.checkout)
            .ok()
            .and_then(|r| r.components().next())
            .is_some_and(|c| c.as_os_str().to_string_lossy().starts_with("build-"))
        {
            match fs::canonicalize(include) {
                Ok(resolved) if !resolved.starts_with(&root) => {
                    return Err(format!(
                        "generated include resolves outside checkout: {}",
                        include.display()
                    ))
                }
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
                _ => {}
            }
        }
    }
    if let Some(source) = &job.stage {
        let rc = source.join("bugcodes.rc");
        if !rc.is_file() {
            return Err(format!("missing {}; build this arch first", rc.display()));
        }
        let dest = work.join("mc-stage");
        fs::create_dir(&dest).map_err(|e| e.to_string())?;
        for entry in fs::read_dir(source).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_name().to_string_lossy().starts_with("bugcodes") && entry.path().is_file()
            {
                if !fs::canonicalize(entry.path())
                    .map_err(|e| e.to_string())?
                    .starts_with(&root)
                {
                    return Err("message sidecar resolves outside checkout".into());
                }
                fs::copy(entry.path(), dest.join(entry.file_name())).map_err(|e| e.to_string())?;
            }
        }
    }
    let (program, args) = argv.split_first().ok_or("empty resource command")?;
    let result = Command::new(program)
        .args(args)
        .current_dir(&job.cwd)
        .output()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "resource {} failed ({}): {}",
            job.stem,
            result.status,
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let output = args.last().ok_or("resource command has no output path")?;
    let bytes = fs::read(output)
        .map_err(|e| format!("resource {} produced no readable output: {e}", job.stem))?;
    if bytes.is_empty() {
        return Err(format!("resource {} produced an empty output", job.stem));
    }
    Ok(bytes)
}

pub fn selection(
    root: &Path,
    name: &str,
    arches: &[String],
    modules: &[String],
    work: &Path,
) -> Result<Vec<Job>, String> {
    if arches.is_empty() {
        return Err("resource generation requires --arch explicitly".into());
    }
    for arch in arches {
        if !ARCHES.contains(&arch.as_str()) {
            return Err(format!("unknown arch: {arch}"));
        }
    }
    let mut jobs = Vec::new();
    let family = name
        .strip_suffix("-res")
        .ok_or("unknown resource generator")?;
    match family {
        "ntdll" => {}
        "ntoskrnl" => {
            if let Some(m) = modules.iter().find(|m| !KERNELS.contains(&m.as_str())) {
                return Err(format!("unknown ntoskrnl module: {m}"));
            }
        }
        _ if !modules.is_empty() => {
            return Err("--module is only valid for ntdll-res and ntoskrnl-res".into());
        }
        _ => {}
    }
    let modules = if family == "ntdll" && modules.is_empty() {
        vec!["ntdll".into(), "ntdll_vista".into()]
    } else if family == "ntoskrnl" && modules.is_empty() {
        KERNELS.iter().map(|k| (*k).to_owned()).collect()
    } else if modules.is_empty() {
        vec![family.to_owned()]
    } else {
        modules.to_vec()
    };
    for module in modules {
        for arch in arches {
            jobs.push(plan(root, family, &module, arch, work)?);
        }
    }
    Ok(jobs)
}
