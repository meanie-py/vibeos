//! `tools/codegen upstream fetch|pending|show|own`: the git half of the upstream-sync tool
//! (plan: docs/engineering/active-lanes/upstream-sync-plan.md, "THE PLAN FROM HERE"; the pure
//! logic is `vibeos_codegen::upstream`).
//!
//!     tools/codegen upstream fetch [--stream reactos|wine]
//!     tools/codegen upstream pending --stream reactos [--since REV] [--to REV] [--all] [--json]
//!     tools/codegen upstream pending --stream wine --module dll/win32/riched20 [--since TAG] [--to TAG]
//!     tools/codegen upstream show <commit> [--stream reactos|wine]
//!     tools/codegen upstream own <crate>/src [--since REV] [--base REV]
//!
//! Upstream lives in one blobless bare clone per stream under `$VIBEOS_UPSTREAM_CACHE`
//! (default `~/.cache/vibeos/upstream/{reactos,wine}.git`): outside every worktree, shared by
//! all of them, never pointed at by anything in the repo. Commit and tree history is local;
//! file contents are fetched by git on demand (`show`), so the old per-file GitLab cache is
//! not needed.
//!
//! Cursors come from `tools/upstream/baseline.toml` once the C baseline exists. Before it:
//! ReactOS needs `--since`, and a Wine module falls back to the tag its WINESYNC entry names,
//! which is where its C stands and not necessarily its Rust (said on stderr every time).
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use vibeos_codegen::upstream::{
    classify, latest_release, parse_registry, parse_winesync, parse_winesync_cfg, rust_fn_lines,
    touched_functions, wine_dir_candidates, wine_tag, Class, DirMap, Owner, Stream,
};

pub const NAMES: &[&str] = &["upstream"];

const HELP: &str = "usage:
  tools/codegen upstream fetch [--stream reactos|wine]
  tools/codegen upstream pending --stream reactos [--since REV] [--to REV] [--all] [--json]
  tools/codegen upstream pending --stream wine --module <our dir> [--since TAG] [--to TAG] [--json]
  tools/codegen upstream show <commit> [--stream reactos|wine]
  tools/codegen upstream own sdk/lib/rust/<crate>/src [--since REV] [--base REV]
      our own commits to a module's Rust; with --base <before the sync>, their lines that are gone
";

fn cache_root() -> Result<PathBuf, String> {
    if let Some(d) = std::env::var_os("VIBEOS_UPSTREAM_CACHE") {
        return Ok(PathBuf::from(d));
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set; set VIBEOS_UPSTREAM_CACHE")?;
    Ok(PathBuf::from(home).join(".cache/vibeos/upstream"))
}

fn clone_dir(stream: Stream) -> Result<PathBuf, String> {
    Ok(cache_root()?.join(format!("{}.git", stream.name())))
}

/// The clone, or an actionable error when it was never fetched.
fn existing_clone(stream: Stream) -> Result<PathBuf, String> {
    let d = clone_dir(stream)?;
    if !d.join("HEAD").is_file() {
        return Err(format!(
            "no {} clone at {}: run `tools/codegen upstream fetch --stream {}` first",
            stream.name(),
            d.display(),
            stream.name()
        ));
    }
    Ok(d)
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git -C {} {} failed: {}",
            dir.display(),
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("git output is not UTF-8: {e}"))
}

fn fetch(stream: Stream) -> Result<(), String> {
    let dir = clone_dir(stream)?;
    if !dir.join("HEAD").is_file() {
        let parent = dir.parent().ok_or("cache dir has no parent")?;
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        let tmp = parent.join(format!("{}.git.partial", stream.name()));
        let _ = std::fs::remove_dir_all(&tmp);
        eprintln!("upstream: cloning {} (blobless) into {}", stream.url(), dir.display());
        let st = Command::new("git")
            .args(["clone", "--bare", "--filter=blob:none", "--no-tags", stream.url()])
            .arg(&tmp)
            .status()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !st.success() {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(format!("cloning {} failed ({st})", stream.url()));
        }
        std::fs::rename(&tmp, &dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let branch = format!("+refs/heads/{0}:refs/heads/{0}", stream.branch());
    let mut args = vec!["fetch", "--prune", "origin", branch.as_str()];
    if stream == Stream::Wine {
        // release tags are the Wine cursors
        args.push("+refs/tags/wine-*:refs/tags/wine-*");
    }
    eprintln!("upstream: fetching {}", stream.name());
    git(&dir, &args)?;
    let head = git(&dir, &["log", "-1", "--format=%h %ad %s", "--date=short", stream.branch()])?;
    println!("{}: {} at {}", stream.name(), stream.branch(), head.trim());
    Ok(())
}

/// The repo-side inputs: WINESYNC, the winesync cfgs, the cohab registry, our tracked files.
struct Tree {
    winesync: Vec<(String, String)>,
    cfg_pairs: Vec<(String, String)>,
    registry: BTreeMap<String, Owner>,
    files: HashSet<String>,
}

fn load_tree(root: &Path) -> Result<Tree, String> {
    let read = |p: &str| {
        std::fs::read_to_string(root.join(p)).map_err(|e| format!("{}: {e}", root.join(p).display()))
    };
    let winesync = parse_winesync(&read("media/doc/WINESYNC.txt")?)
        .into_iter()
        .map(|w| (w.ours, w.synced))
        .collect();
    let mut cfg_pairs = Vec::new();
    let cfg_dir = root.join("sdk/tools/winesync");
    if let Ok(rd) = std::fs::read_dir(&cfg_dir) {
        let mut paths: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths.into_iter().filter(|p| p.extension().is_some_and(|e| e == "cfg")) {
            let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            cfg_pairs.extend(parse_winesync_cfg(&t));
        }
    }
    let registry = parse_registry(&read("tools/cohab-registry.json")?)?;
    let files = git(root, &["ls-files"])?.lines().map(String::from).collect();
    Ok(Tree { winesync, cfg_pairs, registry, files })
}

/// The Wine <-> ours directory map. The winesync cfgs are authoritative; every other WINESYNC
/// entry is matched to the first candidate directory that exists in the Wine tree. Without a
/// Wine clone (the ReactOS stream only needs to know which of OUR paths are Wine-derived) the
/// first candidate stands in, unverified.
fn dir_map(tree: &Tree, wine: Option<&Path>) -> Result<(DirMap, Vec<String>), String> {
    let wine_dirs: Option<HashSet<String>> = match wine {
        Some(w) => Some(
            git(w, &["ls-tree", "-r", "-d", "--name-only", "master", "--", "dlls", "programs", "libs"])?
                .lines()
                .map(String::from)
                .collect(),
        ),
        None => None,
    };
    let mut pairs = tree.cfg_pairs.clone();
    let mut unmatched = Vec::new();
    for (ours, _) in &tree.winesync {
        if pairs.iter().any(|(_, o)| o == ours) {
            continue;
        }
        let cands = wine_dir_candidates(ours);
        let hit = match &wine_dirs {
            Some(set) => cands.into_iter().find(|c| set.contains(c)),
            None => cands.into_iter().next(),
        };
        match hit {
            Some(w) => pairs.push((w, ours.clone())),
            None => unmatched.push(ours.clone()),
        }
    }
    Ok((DirMap::new(pairs), unmatched))
}

/// `tools/upstream/baseline.toml`'s cursor for a stream (and module), if the baseline exists.
fn baseline_cursor(root: &Path, stream: Stream, module: Option<&str>) -> Result<Option<String>, String> {
    let p = root.join("tools/upstream/baseline.toml");
    let Ok(text) = std::fs::read_to_string(&p) else { return Ok(None) };
    let v: toml::Value = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let table = match (stream, module) {
        (Stream::ReactOs, _) => v.get("reactos"),
        (Stream::Wine, Some(m)) => v.get("wine").and_then(|w| w.get(m)),
        (Stream::Wine, None) => None,
    };
    Ok(table.and_then(|t| t.get("cursor")).and_then(|c| c.as_str()).map(String::from))
}

struct Change {
    sha: String,
    date: String,
    subject: String,
    paths: Vec<String>,
}

fn changes(dir: &Path, range: &str, paths: &[String]) -> Result<Vec<Change>, String> {
    let mut args = vec!["log", "--no-merges", "--reverse", "--date=short", "--format=%x01%H%x09%ad%x09%s", "--name-only", range];
    if !paths.is_empty() {
        args.push("--");
        args.extend(paths.iter().map(String::as_str));
    }
    let out = git(dir, &args)?;
    let mut v = Vec::new();
    for rec in out.split('\u{1}').filter(|r| !r.trim().is_empty()) {
        let mut lines = rec.lines();
        let head = lines.next().unwrap_or("");
        let mut f = head.splitn(3, '\t');
        let (sha, date, subject) = (f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or(""));
        let paths = lines.filter(|l| !l.is_empty()).map(String::from).collect();
        v.push(Change { sha: sha.into(), date: date.into(), subject: subject.into(), paths });
    }
    Ok(v)
}

fn latest_wine_release(dir: &Path) -> Result<String, String> {
    let tags = git(dir, &["tag", "-l", "wine-*"])?;
    latest_release(tags.lines())
        .map(String::from)
        .ok_or_else(|| "the wine clone has no release tags: run `upstream fetch --stream wine`".into())
}

struct Opts {
    root: PathBuf,
    stream: Option<Stream>,
    module: Option<String>,
    since: Option<String>,
    to: Option<String>,
    all: bool,
    json: bool,
    commit: Option<String>,
}

fn pending(o: &Opts) -> Result<u8, String> {
    let stream = o.stream.ok_or("pending needs --stream reactos|wine")?;
    let tree = load_tree(&o.root)?;
    let dir = existing_clone(stream)?;
    let (range, scope, dirs) = match stream {
        Stream::ReactOs => {
            let since = match (&o.since, baseline_cursor(&o.root, stream, None)?) {
                (Some(s), _) => s.clone(),
                (None, Some(c)) => c,
                (None, None) => return Err(
                    "no ReactOS cursor: there is no tools/upstream/baseline.toml yet, so pass \
                     --since <rev> (the plan's baseline cursor is 539b424a612)"
                        .into(),
                ),
            };
            let to = o.to.clone().unwrap_or_else(|| stream.branch().into());
            let (dirs, _) = dir_map(&tree, None)?;
            (format!("{since}..{to}"), Vec::new(), dirs)
        }
        Stream::Wine => {
            let module = o.module.as_deref().ok_or("pending --stream wine needs --module <our dir>")?;
            let module = module.trim_end_matches('/');
            let (dirs, _) = dir_map(&tree, Some(&dir))?;
            let mut scope = dirs.wine_dirs_of(module);
            // its winetests directory follows the module
            let tests = format!("modules/rostests/winetests/{}", module.rsplit('/').next().unwrap_or(module));
            scope.extend(dirs.wine_dirs_of(&tests));
            if scope.is_empty() {
                return Err(format!("{module} has no Wine directory (not in WINESYNC.txt or sdk/tools/winesync)"));
            }
            let since = match (&o.since, baseline_cursor(&o.root, stream, Some(module))?) {
                (Some(s), _) => s.clone(),
                (None, Some(c)) => c,
                (None, None) => {
                    let synced = tree.winesync.iter().find(|(d, _)| d == module).map(|(_, s)| s.clone());
                    let tag = synced.as_deref().and_then(wine_tag).ok_or_else(|| {
                        format!("{module}: no baseline cursor and no parseable WINESYNC version; pass --since <tag>")
                    })?;
                    eprintln!(
                        "upstream: {module}: no baseline cursor; using WINESYNC's {} ({tag}), which is where its C \
                         stands, not necessarily its Rust (`wine_pin baseline` measures the Rust)",
                        synced.unwrap_or_default()
                    );
                    tag
                }
            };
            let to = match &o.to {
                Some(t) => t.clone(),
                None => latest_wine_release(&dir)?,
            };
            (format!("{since}..{to}"), scope, dirs)
        }
    };
    let exists = |p: &str| tree.files.contains(p);
    let list = changes(&dir, &range, &scope)?;
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut rows = Vec::new();
    let mut shown = 0usize;
    for c in &list {
        let classes: Vec<(String, Class)> = c
            .paths
            .iter()
            .map(|p| (p.clone(), classify(stream, p, &dirs, &tree.registry, &exists)))
            .collect();
        let only_wine = classes.iter().all(|(_, k)| matches!(k, Class::WineOwned { .. }));
        for (_, k) in &classes {
            *counts.entry(k.tag()).or_default() += 1;
        }
        let needs_port = classes.iter().any(|(_, k)| matches!(k, Class::Rust { .. }));
        if only_wine && !o.all {
            continue;
        }
        if !o.all && !needs_port && stream == Stream::ReactOs && classes.iter().all(|(_, k)| matches!(k, Class::Live { .. } | Class::WineOwned { .. })) {
            // a pure merge of live files is listed only with --all
            continue;
        }
        shown += 1;
        rows.push((c, classes));
    }
    if o.json {
        let arr: Vec<serde_json::Value> = rows
            .iter()
            .map(|(c, classes)| {
                serde_json::json!({
                    "sha": c.sha, "date": c.date, "subject": c.subject,
                    "files": classes.iter().map(|(p, k)| {
                        let (ours, rust) = match k {
                            Class::Rust { ours, owner } => (Some(ours.clone()), owner.rust_files.clone()),
                            Class::Live { ours } | Class::Header { ours } | Class::WineOwned { ours } => (Some(ours.clone()), vec![]),
                            Class::Unmapped => (None, vec![]),
                        };
                        serde_json::json!({"upstream": p, "class": k.tag(), "ours": ours, "rust": rust})
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        let doc = serde_json::json!({"stream": stream.name(), "range": range, "commits": list.len(),
                                     "listed": shown, "paths_by_class": counts, "changes": arr});
        println!("{}", serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?);
        return Ok(0);
    }
    for (c, classes) in &rows {
        println!("{} {} {}", &c.sha[..c.sha.len().min(11)], c.date, c.subject);
        for (p, k) in classes {
            match k {
                Class::Rust { ours, owner } => {
                    let via = if ours != p { format!(" ({ours})") } else { String::new() };
                    println!("    rust      {p}{via} -> {}", owner.rust_files.join(", "));
                }
                Class::Live { ours } | Class::Header { ours } | Class::WineOwned { ours } => {
                    let via = if ours != p { format!(" ({ours})") } else { String::new() };
                    println!("    {:<9} {p}{via}", k.tag());
                }
                Class::Unmapped => println!("    unmapped  {p}"),
            }
        }
    }
    let summary: Vec<String> = counts.iter().map(|(k, n)| format!("{k} {n}")).collect();
    println!(
        "{} {range}: {} commits, {shown} listed{}; paths: {}",
        stream.name(),
        list.len(),
        if o.all { "" } else { " (pure live/wine-owned merges hidden; --all lists them)" },
        summary.join(", ")
    );
    Ok(0)
}

fn show(o: &Opts) -> Result<u8, String> {
    let commit = o.commit.as_deref().ok_or("show needs a commit")?;
    let tree = load_tree(&o.root)?;
    let streams: Vec<Stream> = match o.stream {
        Some(s) => vec![s],
        None => vec![Stream::ReactOs, Stream::Wine],
    };
    let mut found = None;
    for s in streams {
        if let Ok(d) = existing_clone(s) {
            if git(&d, &["cat-file", "-e", &format!("{commit}^{{commit}}")]).is_ok() {
                found = Some((s, d));
                break;
            }
        }
    }
    let (stream, dir) = found.ok_or_else(|| format!("{commit} is in no fetched upstream clone (run `upstream fetch`)"))?;
    let (dirs, _) = dir_map(&tree, (stream == Stream::Wine).then_some(dir.as_path()))?;
    let head = git(&dir, &["show", "-s", "--format=%H%n%ad %an%n%n%B", "--date=short", commit])?;
    println!("{} {}", stream.name(), head.trim_end());
    let patch = git(&dir, &["show", "--format=", "--patch", "-M", commit])?;
    let exists = |p: &str| tree.files.contains(p);
    for file_diff in patch.split("\ndiff --git ").map(|s| s.trim_start_matches("diff --git ")) {
        if file_diff.trim().is_empty() {
            continue;
        }
        let header = file_diff.lines().next().unwrap_or("");
        let path = header.rsplit(" b/").next().unwrap_or(header).to_string();
        let class = classify(stream, &path, &dirs, &tree.registry, &exists);
        println!("\n==== {path}  [{}]", class.tag());
        if let Class::Rust { ours, owner } = &class {
            if ours != &path {
                println!("     ours: {ours}");
            }
            println!("     rust: {}", owner.rust_files.join(", "));
            let sources: Vec<(String, String)> = owner
                .rust_files
                .iter()
                .filter_map(|f| std::fs::read_to_string(o.root.join(f)).ok().map(|t| (f.clone(), t)))
                .collect();
            for name in touched_functions(file_diff) {
                let hits: Vec<String> = sources
                    .iter()
                    .flat_map(|(f, t)| {
                        let short = f.rsplit('/').next().unwrap_or(f).to_string();
                        rust_fn_lines(t, &name).into_iter().map(move |l| format!("{short}:{l}"))
                    })
                    .collect();
                let at = if hits.is_empty() { "(no Rust fn: new, renamed or inlined)".to_string() } else { hits.join(", ") };
                println!("     fn {name} -> {at}");
            }
        }
        println!("diff --git {file_diff}");
    }
    Ok(0)
}

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut o = Opts {
        root: vibeos_codegen::checkout(),
        stream: None,
        module: None,
        since: None,
        to: None,
        all: false,
        json: false,
        commit: None,
    };
    let mut sub = None;
    let mut base = None;
    let mut it = args.into_iter().skip_while(|a| a != "upstream").skip(1);
    while let Some(a) = it.next() {
        let mut val = |flag: &str| it.next().ok_or(format!("{flag} needs a value"));
        match a.as_str() {
            "--root" => o.root = val("--root")?.into(),
            "--stream" => o.stream = Some(Stream::parse(&val("--stream")?)?),
            "--module" => o.module = Some(val("--module")?),
            "--since" => o.since = Some(val("--since")?),
            "--base" => base = Some(val("--base")?),
            "--to" => o.to = Some(val("--to")?),
            "--all" => o.all = true,
            "--json" => o.json = true,
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(0);
            }
            s if s.starts_with('-') => return Err(format!("unknown upstream option {s}\n{HELP}")),
            s if sub.is_none() => sub = Some(s.to_string()),
            s if matches!(sub.as_deref(), Some("show" | "own")) && o.commit.is_none() => {
                o.commit = Some(s.to_string())
            }
            s => return Err(format!("unexpected argument {s}\n{HELP}")),
        }
    }
    match sub.as_deref() {
        Some("fetch") => {
            let streams = match o.stream {
                Some(s) => vec![s],
                None => vec![Stream::ReactOs, Stream::Wine],
            };
            for s in streams {
                fetch(s)?;
            }
            Ok(0)
        }
        Some("pending") => pending(&o),
        Some("show") => show(&o),
        Some("own") => {
            let dir = o
                .commit
                .as_deref()
                .ok_or("own needs the module's Rust: sdk/lib/rust/<crate>/src")?;
            vibeos_codegen::upstream_own::run(&o.root, dir, o.since.as_deref(), base.as_deref())
        }
        _ => Err(format!("upstream needs a subcommand\n{HELP}")),
    }
}
