//! `small-workspace -- cargo build -p CRATE --manifest-path WS/Cargo.toml ...`: cargo, shown
//! only the part of the Rust workspace that CRATE needs.
//!
//! Cargo loads every member's manifest before it does anything: 1,602 of them, about a second
//! for each cargo a cell starts, where a cell's crate needs a handful. This writes the
//! workspace's Cargo.toml with `members` and the per-package profiles cut to the crate's own
//! dependency closure, and Cargo.lock cut to match, and binds the two over the real files in a
//! mount namespace of the call's own. Every path stays what it was, which is what keeps the
//! crate hashes, symbol names and bytes the same.
//!
//! Nothing is kept between calls, so nothing goes stale, and there is no fallback: a file this
//! does not fully understand is an error, never a quiet full load. The build script leaves the
//! view first thing (reactos-link `small_workspace::leave`), so it, the store client and any
//! cargo it starts read the real files. `VIBEOS_SMALL_WORKSPACE=0` runs cargo untouched.
use crate::{Error, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    ffi::CString,
    fs,
    io::Write,
    os::unix::{ffi::OsStrExt, process::CommandExt},
    path::{Component, Path, PathBuf},
    process::Command,
};

/// Off switch, read by the wrapper only.
pub const SWITCH: &str = "VIBEOS_SMALL_WORKSPACE";
/// Set for cargo while a view is up: the workspace directory it covers, and this program, with
/// which a build script starts a cargo of its own. reactos-link reads both names.
pub const VIEW: &str = "VIBEOS_SMALL_WORKSPACE_VIEW";
pub const TOOL: &str = "VIBEOS_SMALL_WORKSPACE_TOOL";

fn fail(message: impl std::fmt::Display) -> Error {
    Error::new(format!("small workspace: {message}"))
}
fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| fail(format!("read {}: {e}", path.display())))
}
fn parse(path: &Path, text: &str) -> Result<Value> {
    toml::from_str(text).map_err(|e| fail(format!("parse {}: {e}", path.display())))
}
/// `path` without `.` and `..`, by name alone (cargo does the same to a path dependency).
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}
fn keys(value: &Value, allowed: &[&str], what: &str) -> Result<()> {
    let table = value
        .as_object()
        .ok_or_else(|| fail(format!("{what} is not a table")))?;
    match table.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(fail(format!(
            "{what} has `{k}`, which it does not know how to cut"
        ))),
        None => Ok(()),
    }
}

/// The directories of `name`'s closure over path dependencies of every kind: cargo reads and
/// locks a member's dev-, build-, optional and other-target dependencies like any other.
fn closure(
    ws: &Path,
    dirs: &BTreeMap<String, PathBuf>,
    name: &str,
) -> Result<BTreeMap<PathBuf, String>> {
    let start = dirs
        .get(name)
        .ok_or_else(|| fail(format!("{name} is not a member of {}", ws.display())))?;
    let mut found = BTreeMap::new();
    let mut queue = VecDeque::from([start.clone()]);
    while let Some(dir) = queue.pop_front() {
        if found.contains_key(&dir) {
            continue;
        }
        let file = dir.join("Cargo.toml");
        let manifest = parse(&file, &read(&file)?)?;
        let package = manifest["package"]["name"]
            .as_str()
            .ok_or_else(|| fail(format!("{} names no package", file.display())))?;
        found.insert(dir.clone(), package.to_owned());
        let targets = manifest["target"]
            .as_object()
            .into_iter()
            .flat_map(|t| t.values());
        for table in std::iter::once(&manifest).chain(targets) {
            // Dev-dependencies count for members only, and what is outside is no member.
            let kinds = ["dependencies", "build-dependencies", "dev-dependencies"];
            for kind in &kinds[..if dir.starts_with(ws) { 3 } else { 2 }] {
                for (dep, spec) in table[*kind].as_object().into_iter().flatten() {
                    if spec["workspace"] == true {
                        return Err(fail(format!(
                            "{}: `{dep}` is inherited from the workspace",
                            file.display()
                        )));
                    }
                    if let Some(path) = spec["path"].as_str() {
                        queue.push_back(normal(&dir.join(path)));
                    }
                }
            }
        }
    }
    Ok(found)
}

/// The text of a TOML file split before each line that opens a table.
fn tables(text: &str) -> Vec<&str> {
    let mut cuts = vec![0];
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        // A table header is `[name]`; an array element on its own line starts indented.
        if at > 0 && line.starts_with('[') {
            cuts.push(at);
        }
        at += line.len();
    }
    cuts.push(text.len());
    cuts.windows(2)
        .map(|w| &text[w[0]..w[1]])
        .filter(|t| !t.is_empty())
        .collect()
}
fn quoted(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| json!(n).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The manifest with `members` and per-package profiles cut to `packages`. Cut as text, so
/// whatever else it says stays as written, then checked against the same cut made on the values.
fn cut_manifest(
    path: &Path,
    text: &str,
    members: &[&str],
    packages: &BTreeSet<&str>,
) -> Result<String> {
    let mut want = parse(path, text)?;
    keys(&want, &["workspace", "profile"], "the workspace manifest")?;
    keys(&want["workspace"], &["members", "resolver"], "[workspace]")?;
    want["workspace"]["members"] = json!(members);
    let mut out = String::with_capacity(8192);
    for table in tables(text) {
        let header = table.lines().next().unwrap_or("").trim();
        let own = parse(path, table)?;
        let named = own["profile"]
            .as_object()
            .into_iter()
            .flat_map(|p| p.values())
            .filter_map(|p| p["package"].as_object())
            .flat_map(|p| p.keys())
            .next();
        if let Some(package) = named.filter(|_| header.starts_with("[profile.")) {
            if package != "*" && !packages.contains(package.as_str()) {
                continue;
            }
        }
        match header == "[workspace]" {
            true => {
                let open = table
                    .find("members")
                    .and_then(|m| table[m..].find('[').map(|o| m + o));
                let open = open.ok_or_else(|| fail("no members list in [workspace]"))?;
                let close = table[open..]
                    .find(']')
                    .map(|c| open + c)
                    .ok_or_else(|| fail("members list never ends"))?;
                out += &table[..=open];
                out += &quoted(members);
                out += &table[close..];
            }
            false => out += table,
        }
    }
    let profiles = want.get_mut("profile").and_then(Value::as_object_mut);
    for profile in profiles
        .into_iter()
        .flat_map(|p| p.values_mut())
        .filter_map(Value::as_object_mut)
    {
        let Some(overrides) = profile.get_mut("package").and_then(Value::as_object_mut) else {
            continue;
        };
        overrides.retain(|k, _| k == "*" || packages.contains(k.as_str()));
        // With no override left, the text has no `package` table at all.
        if overrides.is_empty() {
            profile.remove("package");
        }
    }
    match parse(path, &out)? == want {
        true => Ok(out),
        false => Err(fail(format!(
            "cutting {} changed more than its members and package profiles",
            path.display()
        ))),
    }
}

/// The lock with only what `roots` (the closure's packages) reach, spelled as cargo would write
/// it, so that `--locked` accepts it.
fn cut_lock(path: &Path, text: &str, roots: &BTreeSet<&str>) -> Result<String> {
    let value = parse(path, text)?;
    keys(&value, &["version", "package"], "the lock file")?;
    if value["version"] != 4 && value["version"] != 3 {
        return Err(fail(format!(
            "{} has version {}",
            path.display(),
            value["version"]
        )));
    }
    let blocks = tables(text);
    let (head, blocks) = blocks
        .split_first()
        .ok_or_else(|| fail("the lock file is empty"))?;
    let packages = value["package"]
        .as_array()
        .ok_or_else(|| fail("the lock file has no packages"))?;
    if blocks.len() != packages.len() {
        return Err(fail("the lock file is not laid out as cargo writes it"));
    }
    let s = |p: &Value, k: &str| p[k].as_str().unwrap_or("").to_owned();
    let ids: Vec<(String, String, String)> = packages
        .iter()
        .map(|p| (s(p, "name"), s(p, "version"), s(p, "source")))
        .collect();
    // `name`, `name version` or `name version (source)`, whatever tells it apart.
    let find = |dep: &str| -> Result<usize> {
        let mut words = dep.splitn(3, ' ');
        let (name, version) = (words.next().unwrap_or(""), words.next());
        let source = words.next().map(|w| w.trim_matches(['(', ')']));
        let mut hits = (0..ids.len()).filter(|&i| {
            ids[i].0 == name
                && version.is_none_or(|v| ids[i].1 == v)
                && source.is_none_or(|s| ids[i].2 == s)
        });
        match (hits.next(), hits.next()) {
            (Some(i), None) => Ok(i),
            (None, _) => Err(fail(format!("the lock file has no `{dep}`"))),
            _ => Err(fail(format!("the lock file has more than one `{dep}`"))),
        }
    };
    let mut kept = BTreeSet::new();
    let mut queue = VecDeque::new();
    for root in roots {
        let mut own = (0..ids.len()).filter(|&i| ids[i].0 == *root && ids[i].2.is_empty());
        match (own.next(), own.next()) {
            (Some(i), None) => queue.push_back(i),
            _ => {
                return Err(fail(format!(
                    "the lock file does not hold exactly one local `{root}`"
                )))
            }
        }
    }
    while let Some(i) = queue.pop_front() {
        if kept.insert(i) {
            for dep in packages[i]["dependencies"].as_array().into_iter().flatten() {
                queue.push_back(find(dep.as_str().unwrap_or(""))?);
            }
        }
    }
    // Several versions of a package may be down to one, and cargo then writes its name alone.
    let spell = |i: usize| {
        let (name, version, source) = &ids[i];
        let alike: Vec<_> = kept.iter().filter(|&&k| ids[k].0 == *name).collect();
        if alike.len() < 2 {
            name.clone()
        } else if alike.iter().filter(|&&&k| ids[k].1 == *version).count() < 2 || source.is_empty()
        {
            format!("{name} {version}")
        } else {
            format!("{name} {version} ({source})")
        }
    };
    let mut out = head.to_string();
    for &i in &kept {
        for line in blocks[i].split_inclusive('\n') {
            let dep = line
                .strip_prefix(" \"")
                .and_then(|l| l.trim_end().strip_suffix("\","));
            match dep {
                Some(dep) => out += &format!(" \"{}\",\n", spell(find(dep)?)),
                None => out += line,
            }
        }
    }
    // Cargo separates packages with one empty line and ends the file without one.
    out.truncate(out.trim_end().len());
    out.push('\n');
    Ok(out)
}

/// The Cargo.toml and Cargo.lock of `ws` as `name` needs them.
pub fn generate(ws: &Path, name: &str) -> Result<(String, String)> {
    let (manifest, lock) = (ws.join("Cargo.toml"), ws.join("Cargo.lock"));
    let text = read(&manifest)?;
    let value = parse(&manifest, &text)?;
    let listed: Vec<&str> = value["workspace"]["members"]
        .as_array()
        .ok_or_else(|| fail(format!("{} has no members list", manifest.display())))?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if let Some(glob) = listed.iter().find(|m| m.contains(['*', '?', '['])) {
        return Err(fail(format!("member `{glob}` is a pattern")));
    }
    // A crate's directory carries its name in all but a few cases; those are found by reading.
    let mut dirs = BTreeMap::new();
    if listed.contains(&name)
        && parse(&manifest, &read(&ws.join(name).join("Cargo.toml"))?)?["package"]["name"] == name
    {
        dirs.insert(name.to_owned(), ws.join(name));
    } else {
        for member in &listed {
            let file = ws.join(member).join("Cargo.toml");
            if let Some(n) = parse(&file, &read(&file)?)?["package"]["name"].as_str() {
                dirs.insert(n.to_owned(), normal(&ws.join(member)));
            }
        }
    }
    let found = closure(ws, &dirs, name)?;
    let members: Vec<&str> = listed
        .iter()
        .copied()
        .filter(|m| found.contains_key(&normal(&ws.join(m))))
        .collect();
    let packages: BTreeSet<&str> = found.values().map(String::as_str).collect();
    if packages.len() != found.len() {
        return Err(fail(format!("two crates that {name} needs share a name")));
    }
    // One below the workspace that the list lacks is a member all the same, here as in the full
    // workspace: cargo adds it.
    Ok((
        cut_manifest(&manifest, &text, &members, &packages)?,
        cut_lock(&lock, &read(&lock)?, &packages)?,
    ))
}

/// The crate and workspace a cargo command line names, and where its options may be added.
fn request(command: &[String]) -> Result<(String, PathBuf, usize)> {
    let end = command
        .iter()
        .position(|a| a == "--")
        .unwrap_or(command.len());
    let own = &command[..end];
    let after = |flag: &str| {
        own.iter()
            .position(|a| a == flag)
            .and_then(|i| own.get(i + 1))
    };
    let verb = own
        .iter()
        .position(|a| ["build", "rustc", "metadata", "tree"].contains(&a.as_str()))
        .ok_or_else(|| fail("the command is not a cargo build"))?;
    if own.iter().filter(|a| *a == "-p").count() != 1
        || own.iter().any(|a| a == "--workspace" || a == "--all")
    {
        return Err(fail("the command must name exactly one package with -p"));
    }
    let name = after("-p").ok_or_else(|| fail("-p names no package"))?;
    let manifest =
        after("--manifest-path").ok_or_else(|| fail("the command has no --manifest-path"))?;
    let manifest = Path::new(manifest);
    if !manifest.is_absolute() || !manifest.ends_with("Cargo.toml") {
        return Err(fail(format!(
            "--manifest-path {} is not an absolute Cargo.toml",
            manifest.display()
        )));
    }
    Ok((
        name.clone(),
        manifest.parent().unwrap_or(Path::new("/")).to_owned(),
        verb + 1,
    ))
}

fn c(path: &Path) -> Result<CString> {
    CString::new(path.as_os_str().as_bytes()).map_err(|_| fail("a path holds a NUL"))
}
/// A mount namespace of this process's own, in which `files` cover the workspace's two.
fn cover(ws: &Path, files: &[(&str, &str)]) -> Result<()> {
    let os = |what: &str| fail(format!("{what}: {}", std::io::Error::last_os_error()));
    if unsafe { libc::unshare(libc::CLONE_NEWNS) } != 0 {
        return Err(os(
            "a mount namespace of its own (a cell runs inside tools/canon-run.sh, which allows it)",
        ));
    }
    let null = std::ptr::null();
    if unsafe {
        libc::mount(
            null,
            c"/".as_ptr(),
            null,
            libc::MS_REC | libc::MS_PRIVATE,
            null.cast(),
        )
    } != 0
    {
        return Err(os("keeping its mounts private"));
    }
    for (name, text) in files {
        // The bind keeps the file alive; its name goes at once, so nothing is left behind.
        let mut file = tempfile::Builder::new()
            .prefix("vibeos-small-workspace-")
            .tempfile()?;
        file.write_all(text.as_bytes())?;
        file.flush()?;
        let (from, to) = (c(file.path())?, c(&ws.join(name))?);
        if unsafe { libc::mount(from.as_ptr(), to.as_ptr(), null, libc::MS_BIND, null.cast()) } != 0
        {
            return Err(os(&format!("covering {}", ws.join(name).display())));
        }
    }
    Ok(())
}

/// Become the cargo command after `--`, in its small view.
pub fn cli(args: &[String]) -> Result<u8> {
    let command =
        match args {
            [first, rest @ ..] if first == "--" && !rest.is_empty() => rest,
            _ => return Err(fail(
                "usage: small-workspace -- cargo build -p CRATE --manifest-path WS/Cargo.toml ...",
            )),
        };
    let mut argv = command.to_vec();
    let mut child = if std::env::var_os(SWITCH).is_some_and(|v| v == "0") {
        Command::new(&argv[0])
    } else {
        if std::env::var_os(VIEW).is_some() {
            return Err(fail(
                "the caller is itself in a small view, which its build script should have left",
            ));
        }
        let (name, ws, at) = request(&argv)?;
        let (manifest, lock) = generate(&ws, &name)?;
        cover(&ws, &[("Cargo.toml", &manifest), ("Cargo.lock", &lock)])?;
        // A lock that does not fit is an error, not something to write anew.
        argv.insert(at, "--locked".into());
        let mut child = Command::new(&argv[0]);
        child.env(VIEW, &ws).env(TOOL, std::env::current_exe()?);
        child
    };
    let error = child.args(&argv[1..]).exec();
    Err(fail(format!("start {}: {error}", argv[0])))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "[workspace]\nresolver = \"2\"\nmembers = [\n    \"app\",\n    \"lib\",\n    \"tool\",\n    \"far\", # kept apart\n    \"dir-of-odd\",\n]\n\n[profile.release]\npanic = \"abort\"\nopt-level = 1\n\n# only lib\n[profile.release.package.lib]\ndebug = 0\n\n[profile.release.package.far]\nopt-level = 3\n\n[profile.release.build-override]\ndebug = 0\n";
    fn put(dir: &Path, name: &str, rest: &str) {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{rest}"
            ),
        )
        .unwrap();
    }
    fn cargo(ws: &Path, args: &[&str]) -> std::process::Output {
        Command::new("cargo")
            .args(args)
            .arg("--offline")
            .arg("--manifest-path")
            .arg(ws.join("Cargo.toml"))
            .output()
            .unwrap()
    }
    /// app -> lib (renamed), lib -> odd for another target only, lib dev-> tool, app build-> ../out.
    fn workspace() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let ws = tmp.path().join("ws");
        put(&ws.join("app"), "app", "[dependencies]\nother = { package = \"lib\", path = \"../lib\" }\n[build-dependencies]\nout = { path = \"../../out\" }\n");
        put(&ws.join("lib"), "lib", "[target.'cfg(windows)'.dependencies]\nodd = { path = \"../dir-of-odd\" }\n[dev-dependencies]\ntool = { path = \"../tool\" }\n");
        put(&ws.join("tool"), "tool", "");
        put(
            &ws.join("far"),
            "far",
            "[dependencies]\nlib = { path = \"../lib\" }\n",
        );
        put(&ws.join("dir-of-odd"), "odd", "");
        put(
            &tmp.path().join("out"),
            "out",
            "[dev-dependencies]\nnowhere = { path = \"../nowhere\" }\n[workspace]\n",
        );
        fs::write(ws.join("Cargo.toml"), ROOT).unwrap();
        let made = cargo(&ws, &["generate-lockfile"]);
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
        (tmp, ws)
    }
    fn error(r: Result<(String, String)>) -> String {
        r.unwrap_err().to_string()
    }

    #[test]
    fn the_view_holds_the_closure_and_cargo_accepts_it_locked() {
        let (_tmp, ws) = workspace();
        let full = fs::read_to_string(ws.join("Cargo.lock")).unwrap();
        for (name, members, absent) in [
            ("app", "[\"app\", \"lib\", \"tool\", \"dir-of-odd\"]", "far"),
            ("tool", "[\"tool\"]", "lib"),
            ("odd", "[\"dir-of-odd\"]", "lib"),
        ] {
            let (manifest, lock) = generate(&ws, name).unwrap();
            assert!(
                manifest.contains(&format!("members = {members}")),
                "{manifest}"
            );
            assert!(
                !manifest.contains(&format!("package.{absent}]")),
                "{manifest}"
            );
            assert!(
                manifest.contains("panic = \"abort\"")
                    && manifest.contains("[profile.release.build-override]")
            );
            assert_eq!(
                manifest.contains("[profile.release.package.lib]"),
                name == "app"
            );
            fs::write(ws.join("Cargo.toml"), &manifest).unwrap();
            fs::write(ws.join("Cargo.lock"), &lock).unwrap();
            let seen = cargo(&ws, &["metadata", "--format-version", "1", "--locked"]);
            assert!(
                seen.status.success(),
                "{name}: {}\n{lock}",
                String::from_utf8_lossy(&seen.stderr)
            );
            fs::write(ws.join("Cargo.toml"), ROOT).unwrap();
            fs::write(ws.join("Cargo.lock"), &full).unwrap();
        }
    }
    #[test]
    fn a_workspace_it_does_not_understand_is_an_error() {
        let (tmp, ws) = workspace();
        let set = |text: String| fs::write(ws.join("Cargo.toml"), text).unwrap();
        assert!(error(generate(&ws, "nobody")).contains("nobody is not a member"));
        set(format!(
            "{ROOT}\n[patch.crates-io]\nlib = {{ path = \"lib\" }}\n"
        ));
        assert!(error(generate(&ws, "app")).contains("`patch`"));
        set(ROOT.replace("resolver", "lints = {}\nresolver"));
        assert!(error(generate(&ws, "app")).contains("`lints`"));
        set(ROOT.replace("\"far\"", "\"f*\""));
        assert!(error(generate(&ws, "app")).contains("is a pattern"));
        set(ROOT.into());
        fs::remove_file(ws.join("dir-of-odd/Cargo.toml")).unwrap();
        assert!(error(generate(&ws, "app")).contains("dir-of-odd/Cargo.toml"));
        put(
            &ws.join("dir-of-odd"),
            "odd",
            "[dependencies]\nx = { workspace = true }\n",
        );
        assert!(error(generate(&ws, "app")).contains("inherited from the workspace"));
        drop(tmp);
    }
    #[test]
    fn a_lock_down_to_one_version_names_it_as_cargo_would() {
        let lock = "# made\nversion = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\ndependencies = [\n \"r 1.0.0\",\n]\n\n[[package]]\nname = \"b\"\nversion = \"0.1.0\"\ndependencies = [\n \"a\",\n \"r 2.0.0\",\n]\n\n[[package]]\nname = \"r\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\nchecksum = \"11\"\n\n[[package]]\nname = \"r\"\nversion = \"2.0.0\"\nsource = \"registry+x\"\nchecksum = \"22\"\n";
        let cut = |roots: &[&str]| {
            cut_lock(
                Path::new("Cargo.lock"),
                lock,
                &roots.iter().copied().collect(),
            )
        };
        let one = cut(&["a"]).unwrap();
        assert!(
            one.contains(" \"r\",\n") && one.contains("checksum = \"11\"") && !one.contains("22"),
            "{one}"
        );
        assert_eq!(
            cut(&["a", "b"]).unwrap(),
            lock,
            "all of it is the file itself"
        );
        assert!(cut(&["r"])
            .unwrap_err()
            .to_string()
            .contains("exactly one local `r`"));
        let short = lock.replace("[[package]]\nname = \"r\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\nchecksum = \"11\"\n\n", "");
        let gone = cut_lock(Path::new("Cargo.lock"), &short, &BTreeSet::from(["a"])).unwrap_err();
        assert!(gone.to_string().contains("no `r 1.0.0`"), "{gone}");
    }
    #[test]
    fn a_command_must_name_one_package_and_its_workspace() {
        let args = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let (name, ws, at) = request(&args(
            "cargo build --release -p app --manifest-path /w/Cargo.toml",
        ))
        .unwrap();
        assert_eq!(
            (name.as_str(), ws.as_path(), at),
            ("app", Path::new("/w"), 2)
        );
        for bad in [
            "cargo build --manifest-path /w/Cargo.toml",
            "cargo build -p a -p b --manifest-path /w/Cargo.toml",
            "cargo build --workspace -p a --manifest-path /w/Cargo.toml",
            "cargo build -p a",
            "cargo build -p a --manifest-path Cargo.toml",
            "cargo clean -p a --manifest-path /w/Cargo.toml",
        ] {
            assert!(request(&args(bad)).is_err(), "{bad}");
        }
    }
    /// The whole of it over this tree: every member's view, as cargo would check it.
    #[test]
    #[ignore = "reads every manifest of the real workspace, about a minute; run by hand"]
    fn every_member_of_the_real_workspace_has_a_view() {
        let ws = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../sdk/lib/rust")
            .canonicalize()
            .unwrap();
        let value = parse(&ws, &read(&ws.join("Cargo.toml")).unwrap()).unwrap();
        for member in value["workspace"]["members"].as_array().unwrap() {
            let dir = ws.join(member.as_str().unwrap());
            let own = parse(&dir, &read(&dir.join("Cargo.toml")).unwrap()).unwrap();
            let name = own["package"]["name"].as_str().unwrap();
            let (manifest, lock) = generate(&ws, name).unwrap_or_else(|e| panic!("{name}: {e}"));
            // For a check by cargo itself: SMALL_WORKSPACE_OUT=DIR leaves each view there.
            if let Some(out) = std::env::var_os("SMALL_WORKSPACE_OUT") {
                let out = Path::new(&out).join(name);
                fs::create_dir_all(&out).unwrap();
                fs::write(out.join("Cargo.toml"), manifest).unwrap();
                fs::write(out.join("Cargo.lock"), lock).unwrap();
            }
        }
    }
}
