//! `upstream`: the pure half of `tools/codegen upstream` (docs/engineering/active-lanes/
//! upstream-sync-plan.md, "THE PLAN FROM HERE"). After the C baseline nothing reads our copy of
//! upstream's C: an upstream change is found in upstream's own history, mapped to the Rust that
//! owns the changed file, ported there, and recorded. This module holds what needs no git:
//! which stream a path belongs to, the Wine <-> ReactOS directory map, the file -> Rust map, and
//! the C function names a diff touches. The git side is `upstream_cli` in the binary.
//!
//! Two streams, never mixed. A directory with a `WINESYNC.txt` entry is Wine-derived and
//! follows Wine, one tag per module; everything else follows ReactOS `master`. A ReactOS commit
//! that only touches a Wine-derived directory is therefore `WineOwned` and skipped: ReactOS's
//! own Wine syncs stop being our source for that code.
use crate::upstream_locate::{is_c_source, Place};

/// The two upstreams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    ReactOs,
    Wine,
}

impl Stream {
    pub fn name(self) -> &'static str {
        match self {
            Stream::ReactOs => "reactos",
            Stream::Wine => "wine",
        }
    }
    pub fn url(self) -> &'static str {
        match self {
            Stream::ReactOs => "https://github.com/reactos/reactos.git",
            Stream::Wine => "https://gitlab.winehq.org/wine/wine.git",
        }
    }
    /// The branch the cursor moves along.
    pub fn branch(self) -> &'static str {
        "master"
    }
    pub fn parse(s: &str) -> Result<Stream, String> {
        match s {
            "reactos" => Ok(Stream::ReactOs),
            "wine" => Ok(Stream::Wine),
            _ => Err(format!("unknown stream {s:?} (reactos | wine)")),
        }
    }
}

/// One `WINESYNC.txt` entry: our directory (or file) and the Wine version its C says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WineSync {
    pub ours: String,
    /// As written (`Wine-10.0`, `WineStaging-3.3`, `wine-10.1-dev`).
    pub synced: String,
}

/// The `<path>  # Synced to <version>` entries of `media/doc/WINESYNC.txt`.
pub fn parse_winesync(text: &str) -> Vec<WineSync> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((path, rest)) = line.split_once('#') else { continue };
        let path = path.trim();
        let Some(ver) = rest.trim().strip_prefix("Synced to ") else { continue };
        if path.is_empty() || path.contains(char::is_whitespace) || !path.contains('/') {
            continue;
        }
        let ver = ver.split_whitespace().next().unwrap_or("").to_string();
        out.push(WineSync { ours: path.trim_end_matches('/').to_string(), synced: ver });
    }
    out
}

/// WINESYNC's `Wine-10.0`, `wine-10.1-dev`, `WineStaging-4.18` -> the release tag `wine-X.Y`.
/// Staging releases are cut from the Wine release of the same number. None when unparseable.
pub fn wine_tag(synced: &str) -> Option<String> {
    let lower = synced.to_ascii_lowercase();
    let rest = lower.strip_prefix("winestaging-").or_else(|| lower.strip_prefix("wine-"))?;
    let mut parts = rest.split(|c: char| !c.is_ascii_digit());
    let major = parts.next().filter(|p| !p.is_empty())?;
    let minor = parts.next().filter(|p| !p.is_empty())?;
    Some(format!("wine-{major}.{minor}"))
}

/// A Wine release tag's version: `wine-11.23` -> (11, 23, 0), `wine-1.9.16` -> (1, 9, 16).
/// None for release candidates and the 2005-era date tags (`wine-20050930`), which are not
/// release cursors.
pub fn release_version(tag: &str) -> Option<(u32, u32, u32)> {
    let rest = tag.strip_prefix("wine-")?;
    let mut parts = rest.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next()?.parse().ok()?;
    let patch: u32 = match parts.next() {
        Some(p) => p.parse().ok()?,
        None => 0,
    };
    (parts.next().is_none() && major < 1000).then_some((major, minor, patch))
}

/// The newest release among `tags`.
pub fn latest_release<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    tags.into_iter().filter_map(|t| release_version(t).map(|v| (v, t))).max().map(|(_, t)| t)
}

/// `directories:` mappings of one `sdk/tools/winesync/*.cfg` (Wine path -> ours).
pub fn parse_winesync_cfg(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_dirs = false;
    for line in text.lines() {
        if !line.starts_with(' ') {
            in_dirs = line.trim_end() == "directories:";
            continue;
        }
        if !in_dirs {
            continue;
        }
        if let Some((w, o)) = line.trim().split_once(':') {
            let (w, o) = (w.trim(), o.trim());
            if !w.is_empty() && !o.is_empty() {
                out.push((w.to_string(), o.to_string()));
            }
        }
    }
    out
}

/// The Wine directories our directory may correspond to, most likely first. The caller keeps
/// the first that exists in the Wine tree (`dll/directx/wine/quartz` -> `dlls/quartz`;
/// `base/applications/cmdutils/wmic` -> `programs/wmic`; `modules/rostests/winetests/msi` ->
/// `dlls/msi/tests`).
pub fn wine_dir_candidates(ours: &str) -> Vec<String> {
    let name = ours.rsplit('/').next().unwrap_or(ours);
    if ours.starts_with("modules/rostests/winetests/") {
        return vec![format!("dlls/{name}/tests"), format!("programs/{name}/tests")];
    }
    if ours.starts_with("base/") {
        return vec![format!("programs/{name}"), format!("dlls/{name}")];
    }
    vec![format!("dlls/{name}"), format!("programs/{name}"), format!("libs/{name}")]
}

/// Wine path prefix <-> our path prefix, for the Wine-derived directories.
#[derive(Clone, Debug, Default)]
pub struct DirMap {
    /// (wine dir, our dir), longest wine dir first so `dlls/msi/tests` wins over `dlls/msi`.
    pairs: Vec<(String, String)>,
}

impl DirMap {
    pub fn new(mut pairs: Vec<(String, String)>) -> DirMap {
        pairs.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.cmp(b)));
        pairs.dedup();
        DirMap { pairs }
    }
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }
    /// A Wine path in our coordinates, when its directory is one we carry.
    pub fn to_ours(&self, wine_path: &str) -> Option<String> {
        self.pairs.iter().find_map(|(w, o)| under(wine_path, w).map(|rest| join(o, rest)))
    }
    /// Whether one of our paths is inside a Wine-derived directory.
    pub fn is_wine_derived(&self, our_path: &str) -> bool {
        self.pairs.iter().any(|(_, o)| under(our_path, o).is_some())
    }
    /// The Wine directories that map to `ours` (a module directory).
    pub fn wine_dirs_of(&self, ours: &str) -> Vec<String> {
        let ours = ours.trim_end_matches('/');
        self.pairs.iter().filter(|(_, o)| o == ours).map(|(w, _)| w.clone()).collect()
    }
}

fn under<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    let rest = path.strip_prefix(dir)?;
    if rest.is_empty() {
        Some("")
    } else {
        rest.strip_prefix('/')
    }
}

fn join(dir: &str, rest: &str) -> String {
    if rest.is_empty() {
        dir.to_string()
    } else {
        format!("{dir}/{rest}")
    }
}

/// The Rust that owns one of our C files (see `upstream_locate`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub crate_name: String,
    pub rust_files: Vec<String>,
}

/// What one changed upstream path means to us.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Class {
    /// Owned by Rust: the change is to be ported into these files.
    Rust { ours: String, owner: Owner },
    /// We still compile (or carry) this file as-is: an ordinary merge/apply.
    Live { ours: String },
    /// Not compiled any more, and we can't say which Rust has it: look before you decide.
    Unlocated {
        ours: String,
        crate_name: Option<String>,
    },
    /// tools/upstream-c-map.toml says why we don't take this file.
    LeftOut { ours: String, why: String },
    /// A header or interface file: its own verdict (bindings are generated from headers).
    Header { ours: String },
    /// A ReactOS change inside a Wine-derived directory: Wine is that code's source.
    WineOwned { ours: String },
    /// No counterpart here: a new upstream file, or a directory we do not carry.
    Unmapped,
}

impl Class {
    pub fn tag(&self) -> &'static str {
        match self {
            Class::Rust { .. } => "rust",
            Class::Live { .. } => "live",
            Class::Unlocated { .. } => "unlocated",
            Class::LeftOut { .. } => "left-out",
            Class::Header { .. } => "header",
            Class::WineOwned { .. } => "wine-owned",
            Class::Unmapped => "unmapped",
        }
    }
}

fn is_header(p: &str) -> bool {
    [".h", ".hpp", ".idl", ".inc", ".inl"].iter().any(|e| p.ends_with(e))
}

/// Classify a changed upstream path. `exists` says whether one of our paths is in our tree,
/// `place` who has the code of one of our C files.
pub fn classify(
    stream: Stream,
    upstream_path: &str,
    dirs: &DirMap,
    place: &dyn Fn(&str) -> Result<Place, String>,
    exists: &dyn Fn(&str) -> bool,
) -> Result<Class, String> {
    let ours = match stream {
        Stream::ReactOs => {
            if dirs.is_wine_derived(upstream_path) {
                return Ok(Class::WineOwned {
                    ours: upstream_path.to_string(),
                });
            }
            upstream_path.to_string()
        }
        Stream::Wine => match dirs.to_ours(upstream_path) {
            Some(o) => o,
            None => return Ok(Class::Unmapped),
        },
    };
    let here = exists(&ours);
    if is_c_source(&ours) {
        return Ok(match place(&ours)? {
            Place::Rust(owner) => Class::Rust { ours, owner },
            Place::LeftOut(why) => Class::LeftOut { ours, why },
            Place::Compiled => Class::Live { ours },
            Place::Unknown(None) if !here => Class::Unmapped,
            Place::Unknown(crate_name) => Class::Unlocated { ours, crate_name },
        });
    }
    Ok(match (here, is_header(&ours)) {
        (true, true) => Class::Header { ours },
        (true, false) => Class::Live { ours },
        _ => Class::Unmapped,
    })
}

/// The C function names a unified diff touches: each hunk header's context
/// (`@@ -3806,13 +3806,31 @@ LRESULT editor_handle_message( ...`), plus function definitions
/// added or removed outright. Order of first appearance, no duplicates.
pub fn touched_functions(diff: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |n: Option<String>| {
        if let Some(n) = n {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    };
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("@@") {
            if let Some((_, ctx)) = rest.split_once("@@") {
                push(function_name(ctx));
            }
        } else if let Some(body) = line.strip_prefix('+').or_else(|| line.strip_prefix('-')) {
            // a definition starts in column 0 and is not a statement or a comment
            if !body.starts_with("++") && !body.starts_with("--") && looks_like_definition(body) {
                push(function_name(body));
            }
        }
    }
    out
}

fn looks_like_definition(line: &str) -> bool {
    let first = line.chars().next();
    first.is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && line.contains('(')
        && !line.trim_end().ends_with(';')
        && !line.starts_with("return")
        && !line.starts_with("if")
        && !line.starts_with("#")
}

/// The identifier before the first `(` of a C declarator, skipping `WINAPI`-style words.
fn function_name(ctx: &str) -> Option<String> {
    let head = &ctx[..ctx.find('(')?];
    let name: String = head
        .trim_end()
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let keywords = ["if", "for", "while", "switch", "return", "sizeof", "defined"];
    (!name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && !keywords.contains(&name.as_str()))
        .then_some(name)
}

/// Line numbers (1-based) of `fn <name>` definitions in a Rust source.
pub fn rust_fn_lines(source: &str, name: &str) -> Vec<usize> {
    let pat = format!("fn {name}");
    source
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            l.find(&pat).is_some_and(|i| {
                let after = l[i + pat.len()..].chars().next();
                !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
                    && !l.trim_start().starts_with("//")
            })
        })
        .map(|(i, _)| i + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs() -> DirMap {
        DirMap::new(vec![
            ("dlls/msi".into(), "dll/win32/msi".into()),
            ("dlls/msi/tests".into(), "modules/rostests/winetests/msi".into()),
            ("programs/wmic".into(), "base/applications/cmdutils/wmic".into()),
        ])
    }

    fn place(c: &str) -> Result<Place, String> {
        let rust = |f: &str| {
            Place::Rust(Owner {
                crate_name: "x-rust".into(),
                rust_files: vec![f.into()],
            })
        };
        Ok(match c {
            "dll/win32/msi/action.c" => rust("sdk/lib/rust/msi-rust/src/msi/action.rs"),
            "ntoskrnl/ex/sysinfo.c" => rust("sdk/lib/rust/ntoskrnl-rust/src/ex/sysinfo.rs"),
            "hal/halarm/x.c" => Place::LeftOut("no such board".into()),
            "drivers/pnp.c" => Place::Compiled,
            "drivers/moved.c" => Place::Unknown(Some("moved-rust".into())),
            _ => Place::Unknown(None),
        })
    }

    #[test]
    fn winesync_entries_and_tags() {
        let t = "intro text # not one\ndll/win32/msi        # Synced to Wine-11.23\n\
                 base/applications/cmdutils/wmic     # Synced to WineStaging-4.0\n\
                 dll/win32/foo # Synced to wine-10.1-dev (partial)\n";
        let e = parse_winesync(t);
        assert_eq!(e.len(), 3);
        assert_eq!(e[2], WineSync { ours: "dll/win32/foo".into(), synced: "wine-10.1-dev".into() });
        assert_eq!(wine_tag("Wine-11.23").as_deref(), Some("wine-11.23"));
        assert_eq!(wine_tag("WineStaging-4.18").as_deref(), Some("wine-4.18"));
        assert_eq!(wine_tag("wine-10.1-dev").as_deref(), Some("wine-10.1"));
        assert_eq!(wine_tag("Wine-1.9.16").as_deref(), Some("wine-1.9"));
        assert_eq!(wine_tag("ReactOS"), None);
    }

    #[test]
    fn release_tags() {
        let tags = ["wine-20050930", "wine-12.0-rc3", "wine-11.23", "wine-11.9", "wine-1.9.16", "wine-0.9"];
        assert_eq!(latest_release(tags), Some("wine-11.23"));
        assert_eq!(release_version("wine-1.9.16"), Some((1, 9, 16)));
        assert_eq!(release_version("wine-12.0-rc3"), None);
    }

    #[test]
    fn winesync_cfg_directories_only() {
        let t = "directories:\n  dlls/msi: dll/win32/msi\n  dlls/msi/tests: modules/rostests/winetests/msi\n\
                 files:\n  include/msi.h: sdk/include/psdk/msi.h\ntags:\n  wine: wine-9.8\n";
        assert_eq!(parse_winesync_cfg(t).len(), 2);
    }

    #[test]
    fn dir_map_prefers_the_longest_and_respects_boundaries() {
        let d = dirs();
        assert_eq!(d.to_ours("dlls/msi/tests/db.c").as_deref(), Some("modules/rostests/winetests/msi/db.c"));
        assert_eq!(d.to_ours("dlls/msi/action.c").as_deref(), Some("dll/win32/msi/action.c"));
        assert_eq!(d.to_ours("dlls/msiexec/x.c"), None);
        assert!(d.is_wine_derived("dll/win32/msi/action.c"));
        assert!(!d.is_wine_derived("dll/win32/msiexec.c"));
        assert_eq!(wine_dir_candidates("base/applications/cmdutils/wmic")[0], "programs/wmic");
        assert_eq!(wine_dir_candidates("modules/rostests/winetests/msi")[0], "dlls/msi/tests");
    }

    #[test]
    fn classification() {
        let d = dirs();
        let exists = |p: &str| p.starts_with("drivers/") || p.ends_with(".h");
        let c = |s, p| classify(s, p, &d, &place, &exists).unwrap().tag();
        assert_eq!(c(Stream::ReactOs, "ntoskrnl/ex/sysinfo.c"), "rust");
        assert_eq!(c(Stream::ReactOs, "dll/win32/msi/action.c"), "wine-owned");
        assert_eq!(c(Stream::ReactOs, "drivers/pnp.c"), "live");
        assert_eq!(c(Stream::ReactOs, "drivers/pnp.inf"), "live");
        // neither compiled nor found is not "live", whether the registry names a crate or not
        assert_eq!(c(Stream::ReactOs, "drivers/moved.c"), "unlocated");
        assert_eq!(c(Stream::ReactOs, "drivers/gone.c"), "unlocated");
        assert_eq!(c(Stream::ReactOs, "hal/halarm/x.c"), "left-out");
        assert_eq!(c(Stream::ReactOs, "sdk/include/ndk/ketypes.h"), "header");
        assert_eq!(c(Stream::ReactOs, "brand/new.c"), "unmapped");
        assert_eq!(c(Stream::Wine, "dlls/msi/action.c"), "rust");
        assert_eq!(c(Stream::Wine, "dlls/riched20/editor.c"), "unmapped");
    }

    #[test]
    fn functions_from_a_diff() {
        let diff = "@@ -3806,13 +3806,31 @@ LRESULT editor_handle_message( ME_TextEditor *editor, UINT msg,\n\
                    -    if (x)\n\
                    @@ -1513,6 +1513,61 @@ static void ME_RTFReadParnumGroup( RTF_Info *info )\n\
                    +static void ME_RTFReadPntextGroup( RTF_Info *info )\n\
                    +    return foo(a);\n\
                    @@ -10,1 +10,1 @@\n";
        assert_eq!(
            touched_functions(diff),
            ["editor_handle_message", "ME_RTFReadParnumGroup", "ME_RTFReadPntextGroup"]
        );
    }

    #[test]
    fn rust_fn_lookup_is_whole_word() {
        let src = "fn ME_Foo() {}\n// fn ME_Foo()\nunsafe extern \"C\" fn ME_Foo2() {}\npub fn ME_Foo(x: i32) {}\n";
        assert_eq!(rust_fn_lines(src, "ME_Foo"), [1, 4]);
    }
}
