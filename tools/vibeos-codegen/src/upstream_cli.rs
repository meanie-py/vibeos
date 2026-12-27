//! `tools/codegen upstream fetch|pending|show|ledger|advance|own`: the git half of the upstream-sync tool
//! (plan: docs/engineering/active-lanes/upstream-sync-plan.md, "THE PLAN FROM HERE"; the pure
//! logic is `vibeos_codegen::upstream`).
//!
//!     tools/codegen upstream fetch [--stream reactos|wine]
//!     tools/codegen upstream pending --stream reactos [--since REV] [--to REV] [--all] [--json]
//!     tools/codegen upstream pending --stream wine --module dll/win32/riched20 [--since TAG] [--to TAG]
//!     tools/codegen upstream show <commit> [--stream reactos|wine]
//!     tools/codegen upstream ledger <commit>... ported|declined|pending [--commit OURS] [--why TEXT]
//!     tools/codegen upstream advance --stream reactos --to REV [--since REV]
//!     tools/codegen upstream own <crate>/src [--since REV] [--base REV]
//!
//! Upstream lives in one blobless bare clone per stream under `$VIBEOS_UPSTREAM_CACHE`
//! (default `~/.cache/vibeos/upstream/{reactos,wine}.git`): outside every worktree, shared by
//! all of them, never pointed at by anything in the repo. Commit and tree history is local;
//! file contents are fetched by git on demand (`show`), so the old per-file GitLab cache is
//! not needed.
//!
//! `pending` leaves out what the ledger has as ported or declined (`--all` shows it), and lists
//! what the ledger has as pending, also behind the cursor.
//!
//! Cursors come from `tools/upstream/baseline.toml` once the C baseline exists. Before it:
//! ReactOS needs `--since`, and a Wine module falls back to the tag its WINESYNC entry names,
//! which is where its C stands and not necessarily its Rust (said on stderr every time).
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use vibeos_codegen::upstream::{
    classify, latest_release, parse_winesync, parse_winesync_cfg, rust_fn_lines, touched_functions,
    wine_dir_candidates, wine_tag, Class, DirMap, Stream,
};
use vibeos_codegen::upstream_ledger::{with_cursor, Entry, Key, Ledger, Status};
use vibeos_codegen::upstream_locate::Locator;

pub const NAMES: &[&str] = &["upstream"];

const HELP: &str = "usage:
  tools/codegen upstream fetch [--stream reactos|wine]
  tools/codegen upstream pending --stream reactos [--since REV] [--to REV] [--all] [--json]
  tools/codegen upstream pending --stream wine --module <our dir> [--since TAG] [--to TAG] [--json]
  tools/codegen upstream show <commit> [--stream reactos|wine]
  tools/codegen upstream ledger <commit>... ported --commit <ours> [--why TEXT] [--module <our dir>]
  tools/codegen upstream ledger <commit>... declined|pending --why TEXT [--module <our dir>]
      records what became of upstream changes in tools/upstream/ledger.toml (--module: Wine)
  tools/codegen upstream advance --stream reactos|wine [--module <our dir>] --to REV [--since REV]
      moves the cursor in tools/upstream/baseline.toml; refuses while a change has no ledger
      entry. --since names the start when there is no cursor yet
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

/// The repo-side inputs: WINESYNC, the winesync cfgs, who has the code of our C files, our tracked files.
struct Tree {
    winesync: Vec<(String, String)>,
    cfg_pairs: Vec<(String, String)>,
    locator: Locator,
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
    let locator = Locator::new(root)?;
    let files = git(root, &["ls-files"])?
        .lines()
        .map(String::from)
        .collect();
    Ok(Tree {
        winesync,
        cfg_pairs,
        locator,
        files,
    })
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
    let p = root.join(BASELINE);
    let text = read_or_empty(&p)?;
    let v: toml::Value = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let table = match (stream, module) {
        (Stream::ReactOs, _) => v.get("reactos"),
        (Stream::Wine, Some(m)) => v.get("wine").and_then(|w| w.get(m)),
        (Stream::Wine, None) => None,
    };
    Ok(table.and_then(|t| t.get("cursor")).and_then(|c| c.as_str()).map(String::from))
}

const LEDGER: &str = "tools/upstream/ledger.toml";
const BASELINE: &str = "tools/upstream/baseline.toml";

/// A file that may not exist yet. Any other failure to read it stops.
fn read_or_empty(p: &Path) -> Result<String, String> {
    match std::fs::read_to_string(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        r => r.map_err(|e| format!("{}: {e}", p.display())),
    }
}

fn load_ledger(root: &Path) -> Result<Ledger, String> {
    let p = root.join(LEDGER);
    Ledger::parse(&read_or_empty(&p)?).map_err(|e| format!("{}: {e}", p.display()))
}

fn store(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    let p = root.join(rel);
    let dir = p.parent().ok_or("no parent directory")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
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

/// The Wine directories of one of our modules, its winetests directory included.
fn module_scope(dirs: &DirMap, module: &str) -> Result<Vec<String>, String> {
    let mut scope = dirs.wine_dirs_of(module);
    let tests = format!(
        "modules/rostests/winetests/{}",
        module.rsplit('/').next().unwrap_or(module)
    );
    scope.extend(dirs.wine_dirs_of(&tests));
    if scope.is_empty() {
        return Err(format!(
            "{module} has no Wine directory (not in WINESYNC.txt or sdk/tools/winesync)"
        ));
    }
    Ok(scope)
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
    more: Vec<String>,
    ours: Option<String>,
    why: Option<String>,
}

fn pending(o: &Opts) -> Result<u8, String> {
    let stream = o.stream.ok_or("pending needs --stream reactos|wine")?;
    let tree = load_tree(&o.root)?;
    let dir = existing_clone(stream)?;
    let ledger = load_ledger(&o.root)?;
    let scope_module = match stream {
        Stream::ReactOs => "",
        Stream::Wine => o.module.as_deref().unwrap_or("").trim_end_matches('/'),
    };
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
            let scope = module_scope(&dirs, module)?;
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
    let place = |c: &str| tree.locator.place(c);
    let list = changes(&dir, &range, &scope)?;
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut rows = Vec::new();
    let mut shown = 0usize;
    let mut settled = 0usize;
    for c in &list {
        let known = ledger.get(&Key::new(stream, scope_module, &c.sha));
        if !o.all && known.is_some_and(|e| e.status != Status::Pending) {
            settled += 1;
            continue;
        }
        let classes: Vec<(String, Class)> = c
            .paths
            .iter()
            .map(|p| Ok((p.clone(), classify(stream, p, &dirs, &place, &exists)?)))
            .collect::<Result<_, String>>()?;
        let only_wine = classes.iter().all(|(_, k)| matches!(k, Class::WineOwned { .. }));
        for (_, k) in &classes {
            *counts.entry(k.tag()).or_default() += 1;
        }
        if only_wine && !o.all {
            continue;
        }
        shown += 1;
        rows.push((c, classes, known));
    }
    // owed from before the cursor
    let owed: Vec<_> = ledger
        .owed(stream, scope_module)
        .into_iter()
        .filter(|(k, _)| list.iter().all(|c| c.sha != k.change))
        .collect();
    if o.json {
        let arr: Vec<serde_json::Value> = rows
            .iter()
            .map(|(c, classes, known)| {
                serde_json::json!({
                    "ledger": known.map(|e| e.status.name()), "sha": c.sha, "date": c.date, "subject": c.subject,
                    "files": classes.iter().map(|(p, k)| {
                        let (ours, rust) = match k {
                            Class::Rust { ours, owner } => (Some(ours.clone()), owner.rust_files.clone()),
                            Class::Live { ours } | Class::Header { ours } | Class::WineOwned { ours }
                            | Class::Unlocated { ours, .. } | Class::LeftOut { ours, .. } => (Some(ours.clone()), vec![]),
                            Class::Unmapped => (None, vec![]),
                        };
                        serde_json::json!({"upstream": p, "class": k.tag(), "ours": ours, "rust": rust})
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        let doc = serde_json::json!({"stream": stream.name(), "range": range, "commits": list.len(),
                                     "listed": shown, "settled": settled,
                                     "owed_before": owed.iter().map(|(k, e)| serde_json::json!({
                                         "sha": k.change, "date": e.date, "subject": e.subject, "why": e.why,
                                     })).collect::<Vec<_>>(),
                                     "paths_by_class": counts, "changes": arr});
        println!("{}", serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?);
        return Ok(0);
    }
    for (k, e) in &owed {
        println!("{} {} {}", short(&k.change), e.date, e.subject);
        println!("    owed      {}", e.why.as_deref().unwrap_or(""));
    }
    for (c, classes, known) in &rows {
        println!("{} {} {}", short(&c.sha), c.date, c.subject);
        if let Some(e) = known {
            let more = e.why.as_deref().or(e.commit.as_deref()).unwrap_or("");
            println!("    ledger    {}: {more}", e.status.name());
        }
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
                Class::Unlocated { ours, crate_name } => {
                    let via = if ours != p {
                        format!(" ({ours})")
                    } else {
                        String::new()
                    };
                    let hint = crate_name
                        .as_ref()
                        .map_or(String::new(), |k| format!(", maybe in {k}"));
                    println!("    unlocated {p}{via} -> no Rust file found{hint}");
                }
                Class::LeftOut { ours: _, why } => println!("    left-out  {p}: {why}"),
                Class::Unmapped => println!("    unmapped  {p}"),
            }
        }
    }
    let summary: Vec<String> = counts.iter().map(|(k, n)| format!("{k} {n}")).collect();
    println!(
        "{} {range}: {} commits, {shown} listed{}, {settled} settled, {} owed from before; paths: {}",
        stream.name(),
        list.len(),
        if o.all { "" } else { " (those with only wine-owned files hidden; --all lists them)" },
        owed.len(),
        summary.join(", ")
    );
    Ok(0)
}

fn short(sha: &str) -> &str {
    sha.get(..11).unwrap_or(sha)
}

/// A commit's full id, if it is on the stream's branch (or `HEAD`, for our own tree).
fn commit_on(dir: &Path, rev: &str, branch: &str) -> Result<String, String> {
    let sha = git(
        dir,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &format!("{rev}^{{commit}}"),
        ],
    )
    .map_err(|_| format!("{rev} is no commit in {}", dir.display()))?
    .trim()
    .to_string();
    git(dir, &["merge-base", "--is-ancestor", &sha, branch])
        .map_err(|_| format!("{rev} is not on {branch} in {}", dir.display()))?;
    Ok(sha)
}

/// The module option as the ledger has it: a Wine module, nothing for ReactOS.
fn module_of(o: &Opts, stream: Stream) -> Result<String, String> {
    match (stream, &o.module) {
        (Stream::ReactOs, None) => Ok(String::new()),
        (Stream::ReactOs, Some(_)) => Err("--module is for the Wine stream".into()),
        (Stream::Wine, Some(m)) => Ok(m.trim_end_matches('/').to_string()),
        (Stream::Wine, None) => {
            Err("a Wine change is recorded per module: pass --module <our dir>".into())
        }
    }
}

fn record(o: &Opts) -> Result<u8, String> {
    let mut words: Vec<&String> = o.commit.iter().chain(&o.more).collect();
    let status = Status::parse(words.pop().ok_or("ledger needs <commit>... <outcome>")?)?;
    if words.is_empty() {
        return Err("ledger needs at least one upstream commit".into());
    }
    let stream = o.stream.unwrap_or(if o.module.is_some() {
        Stream::Wine
    } else {
        Stream::ReactOs
    });
    let module = module_of(o, stream)?;
    let dir = existing_clone(stream)?;
    let scope = match stream {
        Stream::ReactOs => Vec::new(),
        Stream::Wine => module_scope(&dir_map(&load_tree(&o.root)?, Some(&dir))?.0, &module)?,
    };
    let ours = o
        .ours
        .as_deref()
        .map(|c| commit_on(&o.root, c, "HEAD"))
        .transpose()?;
    let mut ledger = load_ledger(&o.root)?;
    for w in &words {
        let sha = commit_on(&dir, w, stream.branch())?;
        let list = changes(&dir, &format!("{sha}^!"), &scope)?;
        let [c] = list.as_slice() else {
            return Err(format!(
                "{w} is a merge or doesn't touch {module}: nothing to record"
            ));
        };
        let entry = Entry {
            status,
            date: c.date.clone(),
            subject: c.subject.clone(),
            commit: ours.clone(),
            why: o.why.clone(),
        };
        ledger.set(Key::new(stream, &module, &c.sha), entry)?;
        println!("{} {}: {}", short(&c.sha), status.name(), c.subject);
    }
    store(&o.root, LEDGER, &ledger.render())?;
    Ok(0)
}

fn advance(o: &Opts) -> Result<u8, String> {
    let stream = o.stream.ok_or("advance needs --stream reactos|wine")?;
    let module = module_of(o, stream)?;
    let to = o.to.as_deref().ok_or("advance needs --to <rev>")?;
    let dir = existing_clone(stream)?;
    let from = match (baseline_cursor(&o.root, stream, Some(&module))?, &o.since) {
        (Some(c), None) => c,
        (None, Some(s)) => s.clone(),
        (Some(c), Some(_)) => {
            return Err(format!(
                "the cursor is {c}; --since is only for a first cursor"
            ))
        }
        (None, None) => {
            return Err(format!(
                "no cursor in {BASELINE} yet: pass --since <rev> to start from"
            ))
        }
    };
    let (from_sha, to_sha) = (
        commit_on(&dir, &from, stream.branch())?,
        commit_on(&dir, to, stream.branch())?,
    );
    git(&dir, &["merge-base", "--is-ancestor", &from_sha, &to_sha])
        .map_err(|_| format!("{to} doesn't follow the cursor {from}"))?;
    let tree = load_tree(&o.root)?;
    let (dirs, _) = dir_map(&tree, (stream == Stream::Wine).then_some(dir.as_path()))?;
    let scope = match stream {
        Stream::ReactOs => Vec::new(),
        Stream::Wine => module_scope(&dirs, &module)?,
    };
    let list = changes(&dir, &format!("{from_sha}..{to_sha}"), &scope)?;
    // what only touches Wine's code is Wine's to report
    let ours: Vec<&str> = list
        .iter()
        .filter(|c| {
            stream == Stream::Wine
                || c.paths.is_empty()
                || !c.paths.iter().all(|p| dirs.is_wine_derived(p))
        })
        .map(|c| c.sha.as_str())
        .collect();
    let open = load_ledger(&o.root)?.unsettled(stream, &module, &ours);
    if !open.is_empty() {
        for c in list.iter().filter(|c| open.contains(&c.sha.as_str())) {
            eprintln!("  {} {} {}", short(&c.sha), c.date, c.subject);
        }
        return Err(format!(
            "{} of {} changes up to {to} have no entry in {LEDGER}; the cursor stays at {from}",
            open.len(),
            ours.len()
        ));
    }
    // a Wine cursor is a release tag, a ReactOS cursor a commit
    let cursor = match stream {
        Stream::ReactOs => to_sha.as_str(),
        Stream::Wine if vibeos_codegen::upstream::release_version(to).is_some() => to,
        Stream::Wine => return Err(format!("{to} is no Wine release tag")),
    };
    let text = read_or_empty(&o.root.join(BASELINE))?;
    store(
        &o.root,
        BASELINE,
        &with_cursor(&text, stream, &module, cursor)?,
    )?;
    println!(
        "{}{}: {from} -> {cursor}, {} changes settled",
        stream.name(),
        if module.is_empty() {
            String::new()
        } else {
            format!(" {module}")
        },
        ours.len()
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
    let place = |c: &str| tree.locator.place(c);
    for file_diff in patch.split("\ndiff --git ").map(|s| s.trim_start_matches("diff --git ")) {
        if file_diff.trim().is_empty() {
            continue;
        }
        let header = file_diff.lines().next().unwrap_or("");
        let path = header.rsplit(" b/").next().unwrap_or(header).to_string();
        let class = classify(stream, &path, &dirs, &place, &exists)?;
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
        more: Vec::new(),
        ours: None,
        why: None,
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
            "--commit" => o.ours = Some(val("--commit")?),
            "--why" => o.why = Some(val("--why")?),
            "--all" => o.all = true,
            "--json" => o.json = true,
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(0);
            }
            s if s.starts_with('-') => return Err(format!("unknown upstream option {s}\n{HELP}")),
            s if sub.is_none() => sub = Some(s.to_string()),
            s if matches!(sub.as_deref(), Some("show" | "own" | "ledger"))
                && o.commit.is_none() =>
            {
                o.commit = Some(s.to_string())
            }
            s if sub.as_deref() == Some("ledger") => o.more.push(s.to_string()),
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
        Some("ledger") => record(&o),
        Some("advance") => advance(&o),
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
