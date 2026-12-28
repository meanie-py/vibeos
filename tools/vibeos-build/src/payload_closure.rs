//! Compute the complete guest PE dependency closure.
use regex::Regex;
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub type Result<T> = std::result::Result<T, String>;
type Index = BTreeMap<String, PathBuf>;

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
fn module(s: &str) -> String {
    s.rsplit(['/', '\\']).next().unwrap_or(s).to_lowercase()
}
fn is_module(s: &str) -> bool {
    ["dll", "drv", "ocx", "acm", "cpl"].iter().any(|x| {
        s.rsplit_once('.')
            .is_some_and(|(_, e)| e.eq_ignore_ascii_case(x))
    })
}

fn declared_modules_inner(
    root: &Path,
    inf: &str,
    kinds: &[&str],
) -> Result<BTreeMap<String, String>> {
    let path = root.join(inf);
    let data = fs::read(&path).map_err(|e| {
        format!(
            "wow64-closure: catalog INF not found or unreadable: {}: {e}",
            path.display()
        )
    })?;
    let text = String::from_utf8_lossy(&data)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut out = BTreeMap::new();
    for kind in kinds {
        let pattern = match *kind {
            "LibraryPath" | "HelperDllName" | "AutodialDLL" => format!(r#""{}",0x00000000,"([^"]+)""#, kind),
            "Drivers32" => r#"(?m)^HKLM,"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Drivers32","[^"]+",0x00000000,"([^"]+)""#.to_string(),
            // user32's LoadKeyboardLayout opens the file a KLID's "Layout File" names.
            "KeyboardLayouts" => r#"(?m)^HKLM,"SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\[0-9A-Fa-f]+","Layout File",0x00000000,"([^"]+)""#.to_string(),
            "PackedCatalogItem" => r#""PackedCatalogItem",0x00000001,\\\n([0-9A-Fa-f, \\\n]+)"#.to_string(),
            _ => return Err(format!("wow64-closure: unknown INF declaration kind: {kind}")),
        };
        let re = Regex::new(&pattern).map_err(|e| e.to_string())?;
        for cap in re.captures_iter(&text) {
            let val = if *kind == "PackedCatalogItem" {
                let octets = Regex::new(r"\b[0-9A-Fa-f]{2}\b").unwrap();
                let bytes: Vec<u8> = octets
                    .find_iter(&cap[1])
                    .map(|m| u8::from_str_radix(m.as_str(), 16).unwrap())
                    .take_while(|x| *x != 0)
                    .collect();
                bytes.iter().map(|x| char::from(*x)).collect::<String>()
            } else {
                cap[1].to_string()
            };
            if !val.is_empty() {
                out.insert(module(&val), format!("{inf} {kind}"));
            }
        }
    }
    if out.is_empty() {
        return Err(format!("wow64-closure: {inf} declared no {} entry — the INF changed shape and the dynamic edge is no longer derived", kinds.join("/")));
    }
    Ok(out)
}

fn stripped_twins_inner(build: &Path) -> Result<Index> {
    let dir = build.join("boot/stripped");
    let manifest = dir.join("strip-manifest.json");
    if !manifest.is_file() {
        return Ok(Index::new());
    }
    let v: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{}: {e}", manifest.display()))?;
    let keys: Vec<&str> = match &v {
        serde_json::Value::Object(o) => o.keys().map(String::as_str).collect(),
        serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_str()).collect(),
        _ => return Err(format!("invalid strip manifest: {}", manifest.display())),
    };
    let marker = format!(
        "/{}/",
        build.file_name().unwrap_or_default().to_string_lossy()
    );
    let mut out = Index::new();
    for key in keys {
        if let Some((_, rel)) = key.split_once(&marker) {
            let digest = format!("{:x}", Sha1::digest(key.as_bytes()));
            let twin = dir.join(format!(
                "{}-{}",
                &digest[..12],
                key.rsplit('/').next().unwrap_or(key)
            ));
            if twin.is_file() {
                out.insert(rel.to_string(), twin);
            }
        }
    }
    Ok(out)
}

/// Two files under one module name: which one IS the module. A build tree can hold extra
/// copies: browseui_copies/rshell_copies (17fff9f03d6) put browseui.dll beside filebrowser
/// and rshell.dll beside explorer, and nothing depends on that target, so the copies go
/// stale. Taking whichever `read_dir` met first staged the Dec 7 copies onto amd64's
/// syswow64 in a tree whose real DLLs were rebuilt on Dec 9, and the committed manifest
/// flipped with the tree a lane happened to have. The real output sits in the directory
/// named after the module (dll/win32/browseui/browseui.dll, base/shell/rshell/rshell.dll);
/// otherwise the shorter, then lexically smaller, path wins, so the answer never depends on
/// directory order.
fn prefer(p: &Path, have: &Path) -> bool {
    let home = |q: &Path| {
        let stem = q.file_stem().map(|s| s.to_string_lossy().to_lowercase());
        let dir = q
            .parent()
            .and_then(Path::file_name)
            .map(|s| s.to_string_lossy().to_lowercase());
        stem.is_some() && stem == dir
    };
    match (home(p), home(have)) {
        (true, false) => true,
        (false, true) => false,
        _ => (p.components().count(), p) < (have.components().count(), have),
    }
}

fn index_build_inner(build: &Path, no_strip: bool) -> Result<Index> {
    fn walk(dir: &Path, out: &mut Index) -> Result<()> {
        let mut subdirs = Vec::new();
        for ent in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let ent = ent.map_err(|e| e.to_string())?;
            let p = ent.path();
            let n = ent.file_name().to_string_lossy().into_owned();
            if n == "CMakeFiles" || n == "stripped" || n.starts_with("livecd-rw-") {
                continue;
            }
            let ty = ent.file_type().map_err(|e| e.to_string())?;
            if ty.is_dir() {
                subdirs.push(p);
            } else if p.is_file() && is_module(&n) {
                let key = n.to_lowercase();
                let better = out.get(&key).is_none_or(|have| prefer(&p, have));
                if better {
                    out.insert(key, p);
                }
            }
        }
        for subdir in subdirs {
            walk(&subdir, out)?;
        }
        Ok(())
    }
    let mut out = Index::new();
    walk(build, &mut out)?;
    if !no_strip {
        let twins = stripped_twins_inner(build)?;
        for p in out.values_mut() {
            if let Ok(rel) = p.strip_prefix(build) {
                if let Some(t) = twins.get(&rel.to_string_lossy().replace('\\', "/")) {
                    *p = t.clone();
                }
            }
        }
    }
    Ok(out)
}

// Built once: compiling them anew for each of some 850 files took most of the closure's time.
static NAMED_MODULE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[A-Za-z0-9_.-]+\.(?:dll|ocx|drv|acm|cpl)").unwrap());
static WHOLE_MODULE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[A-Za-z0-9_.-]+\.(?:dll|ocx|drv|acm|cpl)$").unwrap());

/// The longest text searched as one: a longer run is cut into pieces of this many characters.
const PIECE: usize = 120;

/// Give `harvest` each piece of printable text in `data`, one character every `STEP` bytes (1 for
/// ASCII, 2 for UTF-16), that holds a module's suffix. A piece without one cannot name a module,
/// and the build's own files carry their debug data, 711 MB in all in amd64: so this
/// goes from suffix to suffix (`WINDOW` bytes: a dot and three letters) and reads only around them.
/// The check took 13 s in every amd64 build, changed or not; now 5 (2026-12-27).
fn pieces_with_suffix<const STEP: usize, const WINDOW: usize>(
    data: &[u8],
    mut harvest: impl FnMut(&str),
) {
    let text = |i: usize| {
        (0x20..=0x7e).contains(&data[i]) && (STEP == 1 || data.get(i + 1) == Some(&0))
    };
    // The dot looked at last and where its run begins; and the end of the last piece handed on.
    let (mut last, mut done) = (None::<(usize, usize)>, 0);
    for (dot, w) in data.windows(WINDOW).enumerate() {
        if w[0] != b'.' {
            continue;
        }
        let suffix = [1, 2, 3].map(|n| w[n * STEP].to_ascii_lowercase());
        let known = [b"dll", b"ocx", b"drv", b"acm", b"cpl"].contains(&&suffix);
        if !known || !(0..4).all(|n| text(dot + n * STEP)) {
            continue;
        }
        let mut start = dot;
        while start >= STEP && text(start - STEP) {
            start -= STEP;
            if let Some((_, run)) = last.filter(|(seen, _)| *seen == start) {
                start = run;
                break;
            }
        }
        last = Some((dot, start));
        let piece = start + (dot - start) / (PIECE * STEP) * (PIECE * STEP);
        // The suffix must lie in one piece, and a piece is searched once for all its suffixes.
        if dot + 3 * STEP >= piece + PIECE * STEP || piece < done {
            continue;
        }
        let end = (dot..piece + PIECE * STEP).step_by(STEP).find(|i| *i >= data.len() || !text(*i));
        done = end.unwrap_or(piece + PIECE * STEP);
        harvest(&data[piece..done].iter().step_by(STEP).map(|b| char::from(*b)).collect::<String>());
    }
}

fn string_referenced_inner(pe: &Path, index: &Index) -> Result<BTreeSet<String>> {
    let data = fs::read(pe).map_err(|e| format!("{}: {e}", pe.display()))?;
    let mut found = BTreeSet::new();
    let mut harvest = |s: &str| {
        for m in NAMED_MODULE.find_iter(s) {
            let t = m.as_str().to_ascii_lowercase();
            for i in 0..t.len() {
                if index.contains_key(&t[i..]) {
                    found.insert(t[i..].to_string());
                    break;
                }
            }
        }
    };
    pieces_with_suffix::<1, 4>(&data, &mut harvest);
    // Of the last letter only the first byte is in the window: `text` looks at the second.
    pieces_with_suffix::<2, 7>(&data, &mut harvest);
    Ok(found)
}

fn u16at(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        d.get(p..p.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn u32at(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        d.get(p..p.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn cstr(d: &[u8], p: usize) -> Option<&str> {
    let s = d.get(p..)?;
    let n = s.iter().position(|b| *b == 0)?;
    std::str::from_utf8(&s[..n]).ok()
}
#[derive(Clone, Copy)]
struct Section {
    va: u32,
    span: u32,
    raw: u32,
    size: u32,
    chars: u32,
}
struct Pe<'a> {
    data: &'a [u8],
    secs: Vec<Section>,
    image: u32,
    dirs: usize,
}
impl<'a> Pe<'a> {
    fn parse(d: &'a [u8]) -> Option<Self> {
        if d.get(..2)? != b"MZ" {
            return None;
        }
        let p = u32at(d, 0x3c)? as usize;
        if d.get(p..p.checked_add(4)?)? != b"PE\0\0" {
            return None;
        }
        let n = u16at(d, p + 6)? as usize;
        let os = u16at(d, p + 20)? as usize;
        let opt = p + 24;
        let image = u32at(d, opt + 56)?;
        let dirs = opt
            + match u16at(d, opt)? {
                0x10b => 96,
                0x20b => 112,
                _ => return None,
            };
        let mut secs = Vec::new();
        for i in 0..n {
            let s = opt.checked_add(os)?.checked_add(i.checked_mul(40)?)?;
            let vs = u32at(d, s + 8)?;
            let va = u32at(d, s + 12)?;
            let size = u32at(d, s + 16)?;
            let raw = u32at(d, s + 20)?;
            let chars = u32at(d, s + 36)?;
            secs.push(Section {
                va,
                span: vs.max(size),
                raw,
                size,
                chars,
            });
        }
        Some(Self {
            data: d,
            secs,
            image,
            dirs,
        })
    }
    /// IMAGE_OPTIONAL_HEADER.Subsystem (1 = native: smss, csrss, autochk, the kernel).
    fn subsystem(&self) -> Option<u16> {
        let p = u32at(self.data, 0x3c)? as usize;
        u16at(self.data, p + 24 + 68)
    }
    fn off(&self, r: u32) -> Option<usize> {
        for s in &self.secs {
            let delta = r.checked_sub(s.va);
            if let Some(d) = delta {
                if d < s.span && d < s.size {
                    return (s.raw as usize)
                        .checked_add(d as usize)
                        .filter(|x| *x < self.data.len());
                }
            }
        }
        None
    }
    fn directory(&self, i: usize) -> Option<(u32, u32)> {
        Some((
            u32at(self.data, self.dirs + i * 8)?,
            u32at(self.data, self.dirs + i * 8 + 4)?,
        ))
    }
    fn imports(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some((r, _)) = self.directory(1) {
            if let Some(mut p) = self.off(r) {
                while let (Some(orig), Some(n), Some(first)) = (
                    u32at(self.data, p),
                    u32at(self.data, p + 12),
                    u32at(self.data, p + 16),
                ) {
                    if orig == 0 && n == 0 && first == 0 {
                        break;
                    }
                    if let Some(s) = self.off(n).and_then(|x| cstr(self.data, x)) {
                        out.push(s.to_lowercase());
                    }
                    p += 20;
                }
            }
        }
        out
    }
    fn forwards(&self) -> Vec<String> {
        let mut out = BTreeSet::new();
        if let Some((r, size)) = self.directory(0) {
            if let Some(p) = self.off(r) {
                if let (Some(n), Some(funcs)) = (u32at(self.data, p + 20), u32at(self.data, p + 28))
                {
                    if let Some(f) = self.off(funcs) {
                        for i in 0..n.min((self.data.len() / 4) as u32) {
                            if let Some(x) = u32at(self.data, f + i as usize * 4) {
                                if x >= r && x.checked_sub(r).is_some_and(|d| d < size) {
                                    if let Some(s) = self.off(x).and_then(|o| cstr(self.data, o)) {
                                        if let Some((dll, _)) = s.split_once('.') {
                                            out.insert(format!("{}.dll", dll.to_lowercase()));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out.into_iter().collect()
    }
    fn delays(&self) -> Vec<String> {
        let mut out = Vec::new();
        for s in &self.secs {
            if s.chars & 0x20000000 != 0 {
                continue;
            }
            let start = s.raw as usize;
            let end = (start.saturating_add(s.size as usize)).min(self.data.len());
            if end.saturating_sub(start) < 32 {
                continue;
            }
            for p in (start..=end - 32).step_by(4) {
                if u32at(self.data, p) != Some(1)
                    || (5..8).any(|i| u32at(self.data, p + i * 4) != Some(0))
                {
                    continue;
                }
                let vals: Vec<u32> = (1..5).filter_map(|i| u32at(self.data, p + i * 4)).collect();
                if vals.len() != 4 || vals.iter().any(|v| *v == 0 || *v >= self.image) {
                    continue;
                }
                if let Some(n) = self.off(vals[0]).and_then(|x| cstr(self.data, x)) {
                    if WHOLE_MODULE.is_match(n) {
                        out.push(n.to_lowercase());
                    }
                }
            }
        }
        out
    }
}

fn delay_imports_of_inner(pe: &Path) -> Result<Vec<String>> {
    let data = fs::read(pe).map_err(|e| format!("{}: {e}", pe.display()))?;
    Ok(Pe::parse(&data).map(|p| p.delays()).unwrap_or_default())
}

pub fn declared_modules(
    root: &Path,
    inf: &str,
    kinds: &[&str],
) -> crate::Result<BTreeMap<String, String>> {
    declared_modules_inner(root, inf, kinds).map_err(crate::Error::new)
}
pub fn stripped_twins(build: &Path) -> crate::Result<BTreeMap<String, PathBuf>> {
    stripped_twins_inner(build).map_err(crate::Error::new)
}
pub fn index_build(build: &Path, no_strip: bool) -> crate::Result<BTreeMap<String, PathBuf>> {
    index_build_inner(build, no_strip).map_err(crate::Error::new)
}
pub fn string_referenced(
    pe: &Path,
    index: &BTreeMap<String, PathBuf>,
) -> crate::Result<BTreeSet<String>> {
    string_referenced_inner(pe, index).map_err(crate::Error::new)
}
pub fn delay_imports_of(pe: &Path) -> crate::Result<Vec<String>> {
    delay_imports_of_inner(pe).map_err(crate::Error::new)
}

struct Walker<'a> {
    root: &'a Path,
    index: Index,
    prestaged: bool,
    literals: bool,
    seen: HashSet<String>,
    dynamic_seen: HashSet<String>,
    missing: BTreeMap<String, BTreeSet<String>>,
    out: Index,
    stack: Vec<PathBuf>,
    dynamic: BTreeMap<String, String>,
}
impl Walker<'_> {
    fn admit(&mut self, n: &str, why: String) {
        if !self.seen.insert(n.to_string()) {
            return;
        }
        if let Some(p) = self.index.get(n) {
            if self.prestaged
                || ![
                    "ntdll.dll",
                    "kernel32.dll",
                    "user32.dll",
                    "gdi32.dll",
                    "ntdll_vista.dll",
                ]
                .contains(&n)
            {
                self.out.insert(n.to_string(), p.clone());
            }
            self.stack.push(p.clone());
        } else if self.out.contains_key(n) {
            // A program staged as a root (a system32 twin): the index holds only modules, but a
            // helper DLL may import its host program's exports (ifmon.dll -> netsh.exe).
        } else {
            self.missing.entry(n.to_string()).or_default().insert(why);
        }
    }
    fn follow(&mut self, n: &str) -> Result<()> {
        if !self.dynamic_seen.insert(n.to_string()) {
            return Ok(());
        }
        // A load declared in CODE, not in an INF: kernel32's DLL_PROCESS_ATTACH loads
        // kernelbase.dll (kernel32-rust client/dllmain.rs), so a guest that has kernel32
        // needs kernelbase staged beside it.
        if n == "kernel32.dll" {
            self.admit(
                "kernelbase.dll",
                "kernel32.dll DllMain (kernel32-rust client/dllmain.rs)".to_string(),
            );
            self.follow("kernelbase.dll")?;
        }
        let spec: Option<(&str, &[&str])> = match n {
            "ws2_32.dll" => Some((
                "media/inf/nettcpip.inf",
                &["LibraryPath", "PackedCatalogItem", "AutodialDLL"],
            )),
            "msafd.dll" => Some(("media/inf/nettcpip.inf", &["HelperDllName"])),
            "winmm.dll" => Some(("boot/bootdata/hivesft.inf", &["Drivers32"])),
            // A layout DLL's name is built at runtime from the registry, so no import or
            // string literal reaches it; without this edge a 32-bit LoadKeyboardLayout
            // found only the layouts something else happened to name (kbdus, kbdjpn's
            // redirect targets) and failed the rest with ERROR_MOD_NOT_FOUND.
            "user32.dll" => Some(("boot/bootdata/hivesys.inf", &["KeyboardLayouts"])),
            _ => None,
        };
        if let Some((inf, kinds)) = spec {
            for (target, decl) in declared_modules_inner(self.root, inf, kinds)? {
                // A KLID whose layout is not built (upstream's hivesys names kbdbukx,
                // which no build list has) fails LoadKeyboardLayout natively too, and
                // nothing binds to it, so it cannot half-bind anything: skip it, by name.
                if kinds == ["KeyboardLayouts"] && !self.index.contains_key(&target) {
                    // Reported through `dynamic`, which the facade prints: this native side's
                    // stderr does not reach the build log.
                    self.dynamic.entry(target.clone()).or_insert_with(|| {
                        format!("{decl}; NOT BUILT, not staged, fails natively too")
                    });
                    continue;
                }
                self.dynamic
                    .entry(target.clone())
                    .or_insert_with(|| decl.clone());
                self.admit(&target, format!("{n} via {decl}"));
                self.follow(&target)?;
            }
        }
        Ok(())
    }
    fn run(
        &mut self,
        roots: &[String],
        build: &Path,
        emit_roots: bool,
        no_strip: bool,
    ) -> Result<()> {
        let twins = if no_strip {
            Index::new()
        } else {
            stripped_twins_inner(build)?
        };
        for r in roots {
            let p = Path::new(r);
            let p = if p.is_absolute() {
                p.to_owned()
            } else {
                build.join(p)
            };
            if !p.exists() {
                return Err(format!("wow64-closure: root not found: {}", p.display()));
            }
            if emit_roots {
                let twin = p
                    .canonicalize()
                    .ok()
                    .zip(build.canonicalize().ok())
                    .and_then(|(p, b)| {
                        p.strip_prefix(b)
                            .ok()
                            .map(|x| x.to_string_lossy().replace('\\', "/"))
                    })
                    .and_then(|r| twins.get(&r).cloned());
                self.out.insert(name(&p), twin.unwrap_or_else(|| p.clone()));
            }
            self.stack.push(p.clone());
            self.follow(&name(&p))?;
            for dep in string_referenced_inner(&p, &self.index)? {
                self.admit(&dep, format!("{} via string literal", name(&p)));
                self.follow(&dep)?;
            }
        }
        while let Some(p) = self.stack.pop() {
            let data = fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let pe = Pe::parse(&data)
                .ok_or_else(|| format!("wow64-closure: invalid PE: {}", p.display()))?;
            let mut deps = pe.imports();
            deps.extend(pe.delays());
            deps.extend(pe.forwards());
            if self.literals {
                deps.extend(string_referenced_inner(&p, &self.index)?);
            }
            for dep in deps {
                self.admit(&dep, name(&p));
                self.follow(&dep)?;
            }
        }
        if !self.missing.is_empty() {
            let mut msg = String::new();
            for (dep, why) in &self.missing {
                msg.push_str(&format!(
                    "wow64-closure: UNRESOLVED import {dep} (wanted by {})\n",
                    why.iter().cloned().collect::<Vec<_>>().join(", ")
                ));
            }
            msg.push_str("wow64-closure: refusing to emit a PARTIAL closure — a half-bound module crashes at first call, not at load. Build the missing module(s) first.");
            return Err(msg);
        }
        Ok(())
    }
}
/// Every top-level system32 file of a committed media manifest (`boot/media/<arch>.json`)
/// that `keep` accepts: lowercased name -> its manifest source (`build:`/`cell:`/`repo:`
/// prefixed).
fn system32_entries(
    root: &Path,
    arch: &str,
    keep: impl Fn(&str) -> bool,
) -> Result<BTreeMap<String, String>> {
    let mut tree = system32_tree(root, arch)?;
    tree.retain(|rel, _| !rel.contains('/') && keep(rel));
    Ok(tree)
}

/// Every file under system32 of a committed media manifest, by its path below system32.
fn system32_tree(root: &Path, arch: &str) -> Result<BTreeMap<String, String>> {
    let path = root.join(format!("boot/media/{arch}.json"));
    let v: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    let entries = v
        .pointer("/cds/livecd/entries")
        .and_then(|x| x.as_array())
        .ok_or_else(|| format!("{}: no cds.livecd.entries", path.display()))?;
    let mut out = BTreeMap::new();
    for e in entries {
        let (Some(dst), Some(src)) = (
            e.get(0).and_then(|x| x.as_str()),
            e.get(1).and_then(|x| x.as_str()),
        ) else {
            continue;
        };
        if let Some(rel) = dst.to_ascii_lowercase().strip_prefix("reactos/system32/") {
            out.insert(rel.to_owned(), src.to_owned());
        }
    }
    Ok(out)
}

/// The in-proc COM servers: `[OleControlDlls]` in media/inf/syssetup.inf, the modules setup
/// registers through DllRegisterServer (`11,,jscript.dll,1`: dirid 11 is system32).
fn registered_com_servers(root: &Path) -> Result<BTreeSet<String>> {
    let inf = "media/inf/syssetup.inf";
    let path = root.join(inf);
    let text = fs::read_to_string(&path).map_err(|e| format!("wow64-closure: {}: {e}", path.display()))?;
    let mut out = BTreeSet::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line.eq_ignore_ascii_case("[OleControlDlls]");
            continue;
        }
        if !inside || line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() >= 3 && fields[0] == "11" && !fields[2].is_empty() {
            out.insert(fields[2].to_ascii_lowercase());
        }
    }
    if out.is_empty() {
        return Err(format!(
            "wow64-closure: {inf} [OleControlDlls] listed no system32 module: the INF changed \
             shape and the COM servers are no longer derived"
        ));
    }
    Ok(out)
}

/// Every Win32 program in i386's system32, as an i386 build path: the SysWOW64 twins.
///
/// A 32-bit process that starts a system program (`cmd /c`, a `.bat`, reg, regsvr32,
/// rundll32, msiexec, xcopy...) names it under system32, and WoW64 redirects that to
/// syswow64, so a program staged only 64-bit is "file not found" to every 32-bit caller
/// (vdmprobe measured it: a `.bat` from a 32-bit process failed with error 2 because cmd.exe
/// had no twin). Windows x64 ships a 32-bit copy of its system32 programs for the same
/// reason. The set is derived from the i386 media manifest rather than named, so a new
/// program gets its twin without anyone remembering to; native images (smss, csrss,
/// autochk, the kernel) run under no subsystem a WoW64 process could start, and are skipped.
///
/// Fails loudly if a program the amd64 media puts in system32 has no i386 counterpart:
/// that program would exist only in system32, unreachable from every 32-bit process.
///
/// The registered in-proc COM servers are twinned the same way. A 32-bit CoCreateInstance
/// loads the server its CLSID names under system32, which the redirect sends to syswow64.
/// No import and no string literal reaches it (mshtml -> jscript, cscript/wscript ->
/// vbscript/scrrun/wshom), so the import walk alone never staged them.
///
/// And every other Win32 module system32 carries (DLLs, drivers' user-mode halves, controls,
/// codecs, applets), less tools/fex/wow64-no-twin.txt: a 32-bit app that imports or
/// LoadLibrary's one by name gets it from syswow64 or not at all. As an import closure of a few
/// roots, syswow64 lacked 194 of amd64's 555 system32 DLLs (wsock32, d3dx9_*, xinput*,
/// shcore, oledlg...), and the native-vs-WoW64 winetest pairing traced every WoW64-only
/// failure to one of them (x64-primary-plan.md, P2 status).
fn system32_twins(root: &Path, build: &Path) -> Result<Vec<PathBuf>> {
    let servers = registered_com_servers(root)?;
    let only64 = sixty_four_bit_only(root)?;
    let twinned = |leaf: &str| {
        !only64.contains_key(leaf)
            && (leaf.ends_with(".exe")
                || leaf.ends_with(".com")
                || servers.contains(leaf)
                || TWINNED_MODULES.iter().any(|s| leaf.ends_with(s)))
    };
    let all64 = system32_entries(root, "amd64", |_| true)?;
    if let Some(stale) = only64.keys().find(|n| !n.ends_with('/') && !all64.contains_key(*n)) {
        return Err(format!(
            "wow64-closure: {ONLY64} names {stale}, which the amd64 media no longer ships in \
             system32: drop its line"
        ));
    }
    let i386 = system32_entries(root, "i386", twinned)?;
    let amd64 = system32_entries(root, "amd64", twinned)?;
    let only64: Vec<&String> = amd64.keys().filter(|n| !i386.contains_key(*n)).collect();
    if !only64.is_empty() {
        return Err(format!(
            "wow64-closure: {} system32 program(s) or registered COM server(s) on the amd64 \
             media have no i386 build, so a 32-bit process could never start or load them \
             (WoW64 redirects system32 to syswow64): {}. Build them for i386 too (an \
             amd64-only tool belongs outside system32).",
            only64.len(),
            only64
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    // A `build --usermode` tree leaves out kernel-mode and boot targets on purpose, and the
    // i386 media lists the kernel under system32 (ntoskrnl.exe, ntkrnlmp.exe). The usermode
    // target records what it dropped; a program missing from the tree is skipped only when
    // that list names it (kernel images are never twins). Anything else missing still fails.
    let dropped: HashSet<String> = fs::read_to_string(build.join("usermode-dropped.txt"))
        .map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for (leaf, src) in &i386 {
        // A module (not a program or registered server) is twinned only where Windows has one:
        // its amd64 counterpart ships in system32.
        let module = !leaf.ends_with(".exe") && !leaf.ends_with(".com") && !servers.contains(leaf.as_str());
        if module && !all64.contains_key(leaf) {
            continue;
        }
        if let Some(("build" | "cell", rel)) = src.split_once(':') {
            if dropped.contains(rel) && !build.join(rel).exists() {
                continue;
            }
        }
        let p = match src.split_once(':') {
            Some(("build" | "cell", rel)) => build.join(rel),
            Some(("repo", rel)) => root.join(rel),
            _ => {
                return Err(format!(
                    "wow64-closure: {leaf}: unknown media source {src:?}"
                ))
            }
        };
        let data = fs::read(&p).map_err(|e| {
            format!(
                "wow64-closure: system32 twin {leaf}: {}: {e} (build i386 first)",
                p.display()
            )
        })?;
        let pe = Pe::parse(&data)
            .ok_or_else(|| format!("wow64-closure: invalid PE: {}", p.display()))?;
        if pe.subsystem() == Some(1) {
            continue;
        }
        out.push(p);
    }
    Ok(out)
}

/// The suffixes of the system32 modules twinned besides programs and COM servers.
/// Type libraries are PEs too, and count: without a 32-bit stdole2.tlb, LoadRegTypeLib fails and
/// a 32-bit caller's IDispatch::Invoke returns DISP_E_UNKNOWNNAME (msxml3 domdoc under WoW64).
const TWINNED_MODULES: &[&str] =
    &[".dll", ".drv", ".ocx", ".acm", ".cpl", ".ax", ".ime", ".tsp", ".tlb", ".scr"];
const ONLY64: &str = "tools/fex/wow64-no-twin.txt";
/// tools/fex/wow64-no-twin.txt: `<name> <why>` per line, a system32 subfolder as `<folder>/`.
/// A line without a reason is an error: the list is the record of each deliberate gap in
/// syswow64.
fn sixty_four_bit_only(root: &Path) -> Result<BTreeMap<String, String>> {
    let p = root.join(ONLY64);
    let text = fs::read_to_string(&p).map_err(|e| format!("wow64-closure: {}: {e}", p.display()))?;
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once(char::is_whitespace) {
            Some((name, why)) if !why.trim().is_empty() => {
                out.insert(name.to_ascii_lowercase(), why.trim().to_owned());
            }
            _ => return Err(format!("wow64-closure: {ONLY64}:{}: `{line}` gives no reason", n + 1)),
        }
    }
    Ok(out)
}

/// The twins that are staged by path rather than found by module name, as syswow64-relative
/// path -> file: everything in a system32 subfolder (`wbem/wmiutils.dll`, which its CLSID names
/// by that path), and the .msc consoles, which are XML.
///
/// A subfolder is twinned unless wow64-no-twin.txt lists it, so a new one is never missed in
/// silence: only system32's top level used to be, and `wbem` had no 32-bit copy at all.
fn placed_twins(root: &Path, build: &Path) -> Result<Index> {
    let listed = sixty_four_bit_only(root)?;
    let amd64 = system32_tree(root, "amd64")?;
    let i386 = system32_tree(root, "i386")?;
    let folder = |rel: &str| rel.rsplit_once('/').map(|(d, _)| format!("{d}/"));
    let folders: HashSet<String> = amd64.keys().filter_map(|rel| folder(rel)).collect();
    if let Some(stale) = listed.keys().find(|n| n.ends_with('/') && !folders.contains(*n)) {
        return Err(format!(
            "wow64-closure: {ONLY64} names {stale}, a system32 subfolder the amd64 media no \
             longer has: drop its line"
        ));
    }
    let mut out = Index::new();
    for rel in amd64.keys() {
        let wanted = match folder(rel) {
            Some(d) => !listed.contains_key(&d),
            None => rel.ends_with(".msc"),
        };
        if !wanted {
            continue;
        }
        let p = match i386.get(rel).and_then(|src| src.split_once(':')) {
            Some(("build" | "cell", src)) => build.join(src),
            Some(("repo", src)) => root.join(src),
            _ => {
                return Err(format!(
                    "wow64-closure: system32/{rel} is on the amd64 media and not on the i386 \
                     media, so a 32-bit process cannot open it. Build it for i386 too, or give \
                     its folder a line in {ONLY64}"
                ))
            }
        };
        if !p.is_file() {
            return Err(format!(
                "wow64-closure: system32 twin {rel}: no {} (build i386 first)",
                p.display()
            ));
        }
        out.insert(rel.clone(), p);
    }
    Ok(out)
}

fn compute(
    root: &Path,
    build: &Path,
    roots: &[String],
    include_prestaged: bool,
    emit_roots: bool,
    no_strip: bool,
    library_literals: bool,
    twins: bool,
) -> Result<(Index, BTreeMap<String, String>)> {
    if !build.is_dir() {
        return Err(format!(
            "wow64-closure: no such build dir: {}",
            build.display()
        ));
    }
    let mut w = Walker {
        root,
        index: index_build_inner(build, no_strip)?,
        prestaged: include_prestaged,
        literals: library_literals,
        seen: HashSet::new(),
        dynamic_seen: HashSet::new(),
        missing: BTreeMap::new(),
        out: Index::new(),
        stack: Vec::new(),
        dynamic: BTreeMap::new(),
    };
    w.run(roots, build, emit_roots, no_strip)?;
    if twins {
        // Staged by name like any other module: these are the programs themselves, so the
        // output must carry them, unlike the guests, which the caller stages itself.
        let progs: Vec<String> = system32_twins(root, build)?
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        w.run(&progs, build, true, no_strip)?;
        let placed = placed_twins(root, build)?;
        // Their imports are staged like any module's; the files themselves go to their own path.
        let pes: Vec<String> = placed
            .values()
            .filter(|p| fs::read(p).is_ok_and(|d| Pe::parse(&d).is_some()))
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        w.run(&pes, build, false, no_strip)?;
        let stripped = if no_strip { Index::new() } else { stripped_twins_inner(build)? };
        for (rel, p) in placed {
            let twin = p
                .strip_prefix(build)
                .ok()
                .and_then(|b| stripped.get(&b.to_string_lossy().into_owned()).cloned());
            w.out.insert(rel, twin.unwrap_or(p));
        }
    }
    Ok((w.out, w.dynamic))
}
pub fn closure(
    root: &Path,
    build: &Path,
    roots: &[String],
    include_prestaged: bool,
    emit_roots: bool,
    no_strip: bool,
    library_literals: bool,
) -> crate::Result<BTreeMap<String, PathBuf>> {
    compute(
        root,
        build,
        roots,
        include_prestaged,
        emit_roots,
        no_strip,
        library_literals,
        false,
    )
    .map(|x| x.0)
    .map_err(crate::Error::new)
}

/// JSON dispatch used by the compatibility facade and command-line frontend.
pub fn dispatch(root: &Path, req: &serde_json::Value) -> crate::Result<serde_json::Value> {
    let op = req.get("op").and_then(|x| x.as_str()).unwrap_or("closure");
    let path = |key: &str| -> crate::Result<PathBuf> {
        let s = req
            .get(key)
            .and_then(|x| x.as_str())
            .ok_or_else(|| crate::Error::new(format!("missing {key}")))?;
        let p = Path::new(s);
        Ok(if p.is_absolute() {
            p.to_owned()
        } else {
            root.join(p)
        })
    };
    let flag = |key: &str| req.get(key).and_then(|v| v.as_bool()).unwrap_or(false);
    let result: Result<serde_json::Value> = (|| match op {
        "declared_modules" => {
            let inf = req
                .get("inf")
                .and_then(|x| x.as_str())
                .ok_or("missing inf")?;
            let kinds = req
                .get("kinds")
                .and_then(|x| x.as_array())
                .ok_or("missing kinds")?
                .iter()
                .map(|x| x.as_str().ok_or_else(|| "invalid kind".to_owned()))
                .collect::<Result<Vec<_>>>()?;
            Ok(serde_json::json!(declared_modules_inner(
                root, inf, &kinds
            )?))
        }
        "find_objdump" => {
            let bundled = root.join(".build-tools/llvm-mingw/bin/llvm-objdump");
            if bundled.exists() {
                Ok(serde_json::json!(bundled))
            } else {
                let paths = std::env::var_os("PATH").unwrap_or_default();
                let mut found = None;
                for program in ["llvm-objdump", "objdump"] {
                    for dir in std::env::split_paths(&paths) {
                        let p = dir.join(program);
                        if p.is_file() {
                            found = Some(p);
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
                Ok(serde_json::json!(found.ok_or(
                    "wow64-closure: no llvm-objdump found (need .build-tools/llvm-mingw)"
                )?))
            }
        }
        "index_build" => Ok(serde_json::json!(index_build_inner(
            &path("build_dir").map_err(|e| e.to_string())?,
            flag("no_strip")
        )?)),
        "stripped_twins" => Ok(serde_json::json!(stripped_twins_inner(
            &path("build_dir").map_err(|e| e.to_string())?
        )?)),
        "delay_imports_of" => Ok(serde_json::json!(delay_imports_of_inner(
            &path("pe").map_err(|e| e.to_string())?
        )?)),
        "forward_targets_of" | "imports_of" => {
            let p = path("pe").map_err(|e| e.to_string())?;
            let data = fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let pe = Pe::parse(&data)
                .ok_or_else(|| format!("wow64-closure: invalid PE: {}", p.display()))?;
            Ok(serde_json::json!(if op == "imports_of" {
                pe.imports()
            } else {
                pe.forwards()
            }))
        }
        "string_referenced" => {
            let pe = path("pe").map_err(|e| e.to_string())?;
            let index: Index =
                serde_json::from_value(req.get("index").cloned().ok_or("missing index")?)
                    .map_err(|e| e.to_string())?;
            Ok(serde_json::json!(string_referenced_inner(&pe, &index)?))
        }
        "closure" => {
            let build = path("build_dir").map_err(|e| e.to_string())?;
            let roots = req
                .get("roots")
                .and_then(|x| x.as_array())
                .ok_or("missing roots")?
                .iter()
                .map(|x| {
                    x.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| "invalid root".to_string())
                })
                .collect::<Result<Vec<_>>>()?;
            let (paths, dynamic) = compute(
                root,
                &build,
                &roots,
                flag("include_prestaged"),
                flag("emit_roots"),
                flag("no_strip"),
                flag("library_literals"),
                flag("system32_twins"),
            )?;
            Ok(serde_json::json!({"paths":paths,"dynamic":dynamic}))
        }
        _ => Err(format!("unknown closure operation: {op}")),
    })();
    result.map_err(crate::Error::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A sectionless i386 PE with the given IMAGE_OPTIONAL_HEADER.Subsystem.
    fn pe_with_subsystem(subsystem: u16) -> Vec<u8> {
        let mut d = vec![0u8; 0x180];
        d[0..2].copy_from_slice(b"MZ");
        d[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d[0x94..0x96].copy_from_slice(&0xe0u16.to_le_bytes());
        d[0x98..0x9a].copy_from_slice(&0x10bu16.to_le_bytes());
        d[0x80 + 24 + 68..0x80 + 24 + 70].copy_from_slice(&subsystem.to_le_bytes());
        d
    }
    fn media(root: &Path, arch: &str, entries: &[(&str, &str)]) {
        let e: Vec<_> = entries
            .iter()
            .map(|(d, s)| serde_json::json!([d, s]))
            .collect();
        fs::create_dir_all(root.join("boot/media")).unwrap();
        fs::write(
            root.join(format!("boot/media/{arch}.json")),
            serde_json::json!({"cds": {"livecd": {"entries": e}}}).to_string(),
        )
        .unwrap();
        let only64 = root.join(ONLY64);
        if !only64.exists() {
            fs::create_dir_all(only64.parent().unwrap()).unwrap();
            fs::write(&only64, "# none\n").unwrap();
        }
        let inf = root.join("media/inf/syssetup.inf");
        if !inf.exists() {
            fs::create_dir_all(inf.parent().unwrap()).unwrap();
            fs::write(&inf, "[OleControlDlls]\n11,,jscript.dll,1\n").unwrap();
        }
    }
    #[test]
    fn registered_com_servers_get_a_syswow64_twin_like_every_dll() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, build) = (tmp.path(), tmp.path().join("build-i386"));
        fs::create_dir_all(root.join("media/inf")).unwrap();
        fs::write(
            root.join("media/inf/syssetup.inf"),
            "[RegistrationPhase2]\n11,,early.dll,1\n[OleControlDlls]\n; jscript is the CLSID mshtml loads\n11,,JScript.dll,1\n11,,wshom.ocx,1\n[TypeLibraries]\n11,,stdole2.tlb\n",
        )
        .unwrap();
        for (dir, leaf) in [("dll/win32/jscript", "jscript.dll"), ("dll/win32/wshom.ocx", "wshom.ocx"), ("dll/win32/plain", "plain.dll")] {
            fs::create_dir_all(build.join(dir)).unwrap();
            fs::write(build.join(dir).join(leaf), pe_with_subsystem(2)).unwrap();
        }
        let both = [
            ("reactos/system32/jscript.dll", "cell:dll/win32/jscript/jscript.dll"),
            ("reactos/system32/wshom.ocx", "cell:dll/win32/wshom.ocx/wshom.ocx"),
            ("reactos/system32/plain.dll", "cell:dll/win32/plain/plain.dll"),
        ];
        media(root, "i386", &both);
        media(root, "amd64", &both);
        let (out, _) = compute(root, &build, &[], false, false, true, false, true).unwrap();
        // The two servers [OleControlDlls] registers, and (since every system32 DLL is
        // twinned) the DLL nothing registers too.
        assert_eq!(
            out.keys().cloned().collect::<Vec<_>>(),
            vec!["jscript.dll".to_string(), "plain.dll".to_string(), "wshom.ocx".to_string()]
        );
        // A registered server only the amd64 media has is refused, like a 64-bit-only program.
        media(root, "amd64", &[both[0], ("reactos/system32/srv64.dll", "cell:s/srv64.dll")]);
        fs::write(
            root.join("media/inf/syssetup.inf"),
            "[OleControlDlls]\n11,,jscript.dll,1\n11,,srv64.dll,1\n",
        )
        .unwrap();
        let err = compute(root, &build, &[], false, false, true, false, true).unwrap_err();
        assert!(err.contains("srv64.dll") && err.contains("COM server"), "{err}");
        // A section that lost every entry is a loud failure, not an empty set.
        fs::write(root.join("media/inf/syssetup.inf"), "[OleControlDlls]\n").unwrap();
        let err = compute(root, &build, &[], false, false, true, false, true).unwrap_err();
        assert!(err.contains("[OleControlDlls]"), "{err}");
    }
    #[test]
    fn system32_subfolders_are_twinned_at_their_own_path_unless_listed() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, build) = (tmp.path(), tmp.path().join("build-i386"));
        let wbem = ("reactos/system32/wbem/wmiutils.dll", "cell:w/wmiutils.dll");
        let msc = ("reactos/system32/services.msc", "repo:services.msc");
        let etc = ("reactos/system32/drivers/etc/hosts", "repo:hosts");
        media(root, "i386", &[wbem, msc, etc]);
        media(root, "amd64", &[wbem, msc, etc]);
        fs::create_dir_all(build.join("w")).unwrap();
        fs::write(build.join("w/wmiutils.dll"), pe_with_subsystem(3)).unwrap();
        fs::write(root.join("services.msc"), "<?xml?>").unwrap();
        fs::write(root.join("hosts"), "").unwrap();
        fs::write(root.join(ONLY64), "drivers/etc/ shared: WoW64 does not redirect it\n").unwrap();
        let got = placed_twins(root, &build).unwrap();
        assert_eq!(got.keys().collect::<Vec<_>>(), ["services.msc", "wbem/wmiutils.dll"]);
        assert_eq!(got["wbem/wmiutils.dll"], build.join("w/wmiutils.dll"));
        // A folder is never dropped in silence: no i386 file and no line is an error.
        media(root, "i386", &[msc, etc]);
        assert!(placed_twins(root, &build).unwrap_err().contains("wbem/wmiutils.dll"));
        // And a line for a folder the media lost is stale.
        media(root, "amd64", &[msc]);
        assert!(placed_twins(root, &build).unwrap_err().contains("drivers/etc/"));
    }
    #[test]
    fn every_win32_system32_dll_is_twinned_except_the_listed_64_bit_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, build) = (tmp.path(), tmp.path().join("build-i386"));
        let i386 = [
            ("reactos/system32/wsock32.dll", "build:dll/win32/wsock32/wsock32.dll"),
            ("reactos/system32/hal.dll", "build:hal/hal.dll"),
            ("reactos/system32/stdole2.tlb", "build:dll/win32/stdole2.tlb/stdole2.tlb"),
        ];
        let amd64 = [i386[0], i386[1], i386[2], ("reactos/system32/wow64.dll", "build:dll/win32/wow64/wow64.dll")];
        media(root, "i386", &i386);
        media(root, "amd64", &amd64);
        fs::create_dir_all(build.join("dll/win32/wsock32")).unwrap();
        fs::write(build.join("dll/win32/wsock32/wsock32.dll"), pe_with_subsystem(3)).unwrap();
        fs::create_dir_all(build.join("hal")).unwrap();
        fs::write(build.join("hal/hal.dll"), pe_with_subsystem(1)).unwrap();
        fs::create_dir_all(build.join("dll/win32/stdole2.tlb")).unwrap();
        fs::write(build.join("dll/win32/stdole2.tlb/stdole2.tlb"), pe_with_subsystem(2)).unwrap();
        // wow64.dll has no i386 build and no line: a 32-bit process could never load it.
        let err = system32_twins(root, &build).unwrap_err();
        assert!(err.contains("wow64.dll"), "{err}");
        // A line needs its reason.
        fs::write(root.join(ONLY64), "wow64.dll\n").unwrap();
        assert!(system32_twins(root, &build).unwrap_err().contains("gives no reason"));
        fs::write(root.join(ONLY64), "# x\nwow64.dll the WoW64 layer\n").unwrap();
        // wsock32 and the type library are twinned; hal is native, so skipped by its subsystem;
        // wow64 is listed.
        let got = system32_twins(root, &build).unwrap();
        assert_eq!(
            got,
            [
                build.join("dll/win32/stdole2.tlb/stdole2.tlb"),
                build.join("dll/win32/wsock32/wsock32.dll")
            ]
        );
        // The kernel is a program by its name, and has no i386 build.
        let kernel = (
            "reactos/system32/ntoskrnl.exe",
            "cell:ntoskrnl/ntoskrnl.exe",
        );
        media(root, "amd64", &[&amd64[..], &[kernel]].concat());
        assert!(system32_twins(root, &build)
            .unwrap_err()
            .contains("ntoskrnl.exe"));
        fs::write(
            root.join(ONLY64),
            "wow64.dll the WoW64 layer\nntoskrnl.exe the kernel\n",
        )
        .unwrap();
        assert_eq!(system32_twins(root, &build).unwrap().len(), 2);
        // A listed name the amd64 media no longer ships is stale.
        fs::write(root.join(ONLY64), "wow64.dll the WoW64 layer\ngone.dll was removed\n").unwrap();
        assert!(system32_twins(root, &build).unwrap_err().contains("gone.dll"));
    }
    #[test]
    fn a_usermode_tree_skips_only_the_kernel_images_it_recorded_dropping() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, build) = (tmp.path(), tmp.path().join("build-i386"));
        let both = [
            ("reactos/system32/cmd.exe", "build:base/shell/cmd/cmd.exe"),
            ("reactos/system32/ntkrnlmp.exe", "cell:ntoskrnl/ntkrnlmp/ntkrnlmp.exe"),
            ("reactos/system32/reg.exe", "build:base/applications/cmdutils/reg/reg.exe"),
        ];
        media(root, "i386", &both);
        media(root, "amd64", &both);
        fs::create_dir_all(build.join("base/shell/cmd")).unwrap();
        fs::write(build.join("base/shell/cmd/cmd.exe"), pe_with_subsystem(3)).unwrap();
        fs::create_dir_all(build.join("base/applications/cmdutils/reg")).unwrap();
        fs::write(build.join("base/applications/cmdutils/reg/reg.exe"), pe_with_subsystem(3)).unwrap();
        // No kernel built, and nothing says why: still an error.
        assert!(system32_twins(root, &build).unwrap_err().contains("ntkrnlmp.exe"));
        // The usermode target recorded dropping it: skipped, and the Win32 programs are twins.
        fs::write(build.join("usermode-dropped.txt"), "ntoskrnl/ntkrnlmp/ntkrnlmp.exe\n").unwrap();
        let got = system32_twins(root, &build).unwrap();
        assert_eq!(got.len(), 2, "{got:?}");
        // A Win32 program missing without being on the list still fails loud.
        fs::remove_file(build.join("base/applications/cmdutils/reg/reg.exe")).unwrap();
        assert!(system32_twins(root, &build).unwrap_err().contains("reg.exe"));
    }
    #[test]
    fn every_win32_system32_program_gets_a_syswow64_twin() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, build) = (tmp.path(), tmp.path().join("build-i386"));
        fs::create_dir_all(build.join("base/shell/cmd")).unwrap();
        fs::create_dir_all(build.join("base/system/smss")).unwrap();
        fs::write(build.join("base/shell/cmd/cmd.exe"), pe_with_subsystem(3)).unwrap();
        fs::write(
            build.join("base/system/smss/smss.exe"),
            pe_with_subsystem(1),
        )
        .unwrap();
        let i386 = [
            ("reactos/system32/cmd.exe", "cell:base/shell/cmd/cmd.exe"),
            (
                "reactos/system32/smss.exe",
                "build:base/system/smss/smss.exe",
            ),
            (
                "reactos/system32/kernel32.dll",
                "cell:dll/win32/kernel32/kernel32.dll",
            ),
            ("reactos/system32/drivers/x.exe", "build:nope/x.exe"),
        ];
        media(root, "i386", &i386);
        media(root, "amd64", &i386[..2]);
        let (out, _) = compute(root, &build, &[], false, false, true, false, true).unwrap();
        // The console program is staged; the native image (smss) has no WoW64 caller.
        assert_eq!(
            out.keys().cloned().collect::<Vec<_>>(),
            vec!["cmd.exe".to_string()]
        );
        assert_eq!(out["cmd.exe"], build.join("base/shell/cmd/cmd.exe"));

        // A program only the amd64 media has could never be started by a 32-bit process.
        media(
            root,
            "amd64",
            &[
                i386[0],
                ("reactos/system32/only64.exe", "cell:o/only64.exe"),
            ],
        );
        let err = compute(root, &build, &[], false, false, true, false, true).unwrap_err();
        assert!(err.contains("only64.exe"), "{err}");
        // Off by default: the payload closures do not stage twins.
        assert!(compute(root, &build, &[], false, false, true, false, false)
            .unwrap()
            .0
            .is_empty());
    }
    #[test]
    fn a_module_is_its_own_output_not_a_copy_beside_another() {
        let tmp = tempfile::tempdir().unwrap();
        for d in [
            "base/shell/filebrowser",
            "dll/win32/browseui",
            "base/shell/explorer",
            "base/shell/rshell",
            "a",
            "b/c",
        ] {
            fs::create_dir_all(tmp.path().join(d)).unwrap();
        }
        for f in [
            "base/shell/filebrowser/browseui.dll",
            "dll/win32/browseui/browseui.dll",
            "base/shell/explorer/rshell.dll",
            "base/shell/rshell/rshell.dll",
            "b/c/x.dll",
            "a/x.dll",
        ] {
            fs::write(tmp.path().join(f), b"MZ").unwrap();
        }
        let idx = index_build_inner(tmp.path(), true).unwrap();
        assert_eq!(
            idx["browseui.dll"],
            tmp.path().join("dll/win32/browseui/browseui.dll")
        );
        assert_eq!(
            idx["rshell.dll"],
            tmp.path().join("base/shell/rshell/rshell.dll")
        );
        // No home directory either way: the shorter path, whatever the walk order.
        assert_eq!(idx["x.dll"], tmp.path().join("a/x.dll"));
    }
    #[test]
    fn inf_catalog_and_drivers_are_derived() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("media/inf")).unwrap();
        fs::write(tmp.path().join("media/inf/a.inf"), "\"LibraryPath\",0x00000000,\"%SystemRoot%\\system32\\mswsock.dll\"\n\"PackedCatalogItem\",0x00000001,\\\n6D,73,61,66,64,2E,64,6C,6C,00,\\\n00,00\n\"HelperDllName\",0x00000000,\"wshtcpip.dll\"\n").unwrap();
        let a = declared_modules_inner(
            tmp.path(),
            "media/inf/a.inf",
            &["LibraryPath", "PackedCatalogItem"],
        )
        .unwrap();
        assert!(a.contains_key("mswsock.dll"));
        assert!(a.contains_key("msafd.dll"));
        assert!(declared_modules_inner(tmp.path(), "missing", &["LibraryPath"]).is_err());
        fs::write(tmp.path().join("drivers.inf"), ";HKLM,\"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Drivers32\",\"wave\",0x00000000,\"bad.dll\"\nHKLM,\"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Drivers32\",\"wave\",0x00000000,\"midimap.dll\"\n").unwrap();
        let d = declared_modules_inner(tmp.path(), "drivers.inf", &["Drivers32"]).unwrap();
        assert_eq!(d.len(), 1);
        assert!(d.contains_key("midimap.dll"));
    }

    #[test]
    fn keyboard_layout_files_are_declared_modules() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("hivesys.inf"),
            "HKLM,\"SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\00000407\",\"Layout File\",0x00000000,\"kbdgr.dll\"\n\
             HKLM,\"SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\00000407\",\"Layout Text\",0x00000000,\"German\"\n\
             ;HKLM,\"SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\0000041C\",\"Layout File\",0x00000000,\"gone.dll\"\n",
        )
        .unwrap();
        let d = declared_modules_inner(tmp.path(), "hivesys.inf", &["KeyboardLayouts"]).unwrap();
        assert_eq!(
            d.keys().cloned().collect::<Vec<_>>(),
            vec!["kbdgr.dll".to_string()]
        );
    }
    #[test]
    fn delay_descriptor_shape_and_literals() {
        let mut d = vec![0u8; 0x300];
        d[0..2].copy_from_slice(b"MZ");
        d[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d[0x86..0x88].copy_from_slice(&1u16.to_le_bytes());
        d[0x94..0x96].copy_from_slice(&0xe0u16.to_le_bytes());
        d[0x98..0x9a].copy_from_slice(&0x10bu16.to_le_bytes());
        d[0xd0..0xd4].copy_from_slice(&0x2000u32.to_le_bytes());
        let sh = 0x178;
        for (o, v) in [
            (8, 0x100u32),
            (12, 0x1000),
            (16, 0x100),
            (20, 0x200),
            (36, 0x40000040),
        ] {
            d[sh + o..sh + o + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (i, v) in [1u32, 0x1040, 0x1080, 0x1090, 0x10a0, 0, 0, 0]
            .iter()
            .enumerate()
        {
            d[0x200 + i * 4..0x204 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        d[0x240..0x24c].copy_from_slice(b"WinInet.dll\0");
        assert_eq!(Pe::parse(&d).unwrap().delays(), vec!["wininet.dll"]);
        d[0x200] = 2;
        assert!(Pe::parse(&d).unwrap().delays().is_empty());
        let t = tempfile::tempdir().unwrap();
        let f = t.path().join("a.exe");
        fs::write(&f, b"Aaclui.dll\0w\0i\0n\0i\0n\0e\0t\0.\0d\0l\0l\0").unwrap();
        let index = Index::from([
            ("aclui.dll".into(), PathBuf::new()),
            ("wininet.dll".into(), PathBuf::new()),
        ]);
        assert_eq!(string_referenced_inner(&f, &index).unwrap().len(), 2);
    }
    #[test]
    fn index_ignores_staging_copies_and_directories() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir_all(t.path().join("dll/foo.dll")).unwrap();
        fs::write(t.path().join("dll/foo.dll/foo.dll"), b"x").unwrap();
        fs::create_dir_all(t.path().join("livecd-rw-x")).unwrap();
        fs::write(t.path().join("livecd-rw-x/bad.dll"), b"x").unwrap();
        let i = index_build_inner(t.path(), true).unwrap();
        assert!(i["foo.dll"].is_file());
        assert!(!i.contains_key("bad.dll"));
    }
    fn put(d: &mut [u8], p: usize, v: u32) {
        d[p..p + 4].copy_from_slice(&v.to_le_bytes());
    }
    // PE32 with one data section. Optional tables live at fixed RVAs within it.
    fn fixture(import: Option<&str>, delay: Option<&str>, forward: Option<&str>) -> Vec<u8> {
        let mut d = vec![0u8; 0x800];
        d[..2].copy_from_slice(b"MZ");
        put(&mut d, 0x3c, 0x80);
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d[0x86..0x88].copy_from_slice(&1u16.to_le_bytes());
        d[0x94..0x96].copy_from_slice(&0xe0u16.to_le_bytes());
        d[0x98..0x9a].copy_from_slice(&0x10bu16.to_le_bytes());
        put(&mut d, 0xd0, 0x2000);
        let sh = 0x178;
        for (o, v) in [
            (8, 0x600),
            (12, 0x1000),
            (16, 0x600),
            (20, 0x200),
            (36, 0x40000040),
        ] {
            put(&mut d, sh + o, v);
        }
        if let Some(n) = import {
            put(&mut d, 0x100, 0x1000);
            put(&mut d, 0x104, 40);
            put(&mut d, 0x200, 0x10a0);
            put(&mut d, 0x20c, 0x1080);
            put(&mut d, 0x210, 0x10b0);
            d[0x280..0x280 + n.len()].copy_from_slice(n.as_bytes());
        }
        if let Some(n) = delay {
            for (i, v) in [1, 0x1140, 0x1180, 0x1190, 0x11a0, 0, 0, 0]
                .iter()
                .enumerate()
            {
                put(&mut d, 0x300 + i * 4, *v);
            }
            d[0x340..0x340 + n.len()].copy_from_slice(n.as_bytes());
        }
        if let Some(n) = forward {
            put(&mut d, 0xf8, 0x1200);
            put(&mut d, 0xfc, 0x100);
            put(&mut d, 0x414, 1);
            put(&mut d, 0x41c, 0x1240);
            put(&mut d, 0x440, 0x1260);
            d[0x460..0x460 + n.len()].copy_from_slice(n.as_bytes());
        }
        d
    }
    #[test]
    fn closure_traverses_static_delay_forwarders_and_fails_missing() {
        let t = tempfile::tempdir().unwrap();
        let b = t.path().join("build-i386");
        fs::create_dir(&b).unwrap();
        fs::write(b.join("app.exe"), fixture(Some("one.dll"), None, None)).unwrap();
        fs::write(
            b.join("one.dll"),
            fixture(None, Some("two.dll"), Some("three.func")),
        )
        .unwrap();
        fs::write(b.join("two.dll"), fixture(None, None, None)).unwrap();
        fs::write(b.join("three.dll"), fixture(None, None, None)).unwrap();
        let roots = vec!["app.exe".into()];
        let result = closure(t.path(), &b, &roots, false, true, true, false).unwrap();
        assert_eq!(
            result.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["app.exe", "one.dll", "three.dll", "two.dll"]
        );
        fs::remove_file(b.join("three.dll")).unwrap();
        let err = closure(t.path(), &b, &roots, false, false, true, false)
            .unwrap_err()
            .to_string();
        assert!(err.contains("UNRESOLVED import three.dll"));
        assert!(err.contains("one.dll"));
    }
    #[test]
    fn closure_follows_dynamic_hops_and_reports_missing_helper() {
        let t = tempfile::tempdir().unwrap();
        let b = t.path().join("build-i386");
        fs::create_dir(&b).unwrap();
        fs::create_dir_all(t.path().join("media/inf")).unwrap();
        fs::write(t.path().join("media/inf/nettcpip.inf"), "\"LibraryPath\",0x00000000,\"msafd.dll\"\n\"HelperDllName\",0x00000000,\"wshtcpip.dll\"\n").unwrap();
        fs::write(b.join("app.exe"), fixture(Some("ws2_32.dll"), None, None)).unwrap();
        for n in ["ws2_32.dll", "msafd.dll", "wshtcpip.dll"] {
            fs::write(b.join(n), fixture(None, None, None)).unwrap();
        }
        let roots = vec!["app.exe".into()];
        let result = closure(t.path(), &b, &roots, false, false, true, false).unwrap();
        assert!(result.contains_key("msafd.dll"));
        assert!(result.contains_key("wshtcpip.dll"));
        fs::remove_file(b.join("wshtcpip.dll")).unwrap();
        let err = closure(t.path(), &b, &roots, false, false, true, false)
            .unwrap_err()
            .to_string();
        assert!(err.contains("UNRESOLVED import wshtcpip.dll"));
        assert!(err.contains("HelperDllName"));
    }
    #[test]
    fn stripped_manifest_matches_each_original_path() {
        let t = tempfile::tempdir().unwrap();
        let b = t.path().join("build-i386");
        let dir = b.join("dll/a");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.dll"), b"fat").unwrap();
        let stripped = b.join("boot/stripped");
        fs::create_dir_all(&stripped).unwrap();
        let key = "/tmp/vibeos/build-i386/dll/a/a.dll";
        fs::write(
            stripped.join("strip-manifest.json"),
            serde_json::to_vec(&serde_json::json!({(key):{}})).unwrap(),
        )
        .unwrap();
        let digest = format!("{:x}", Sha1::digest(key.as_bytes()));
        let twin = stripped.join(format!("{}-a.dll", &digest[..12]));
        fs::write(&twin, b"stripped").unwrap();
        assert_eq!(index_build(&b, false).unwrap()["a.dll"], twin);
        assert_eq!(index_build(&b, true).unwrap()["a.dll"], dir.join("a.dll"));
    }

    /// The search over every run, as it was before `pieces_with_suffix` skipped most of them.
    fn every_run(data: &[u8], index: &Index) -> BTreeSet<String> {
        let token = Regex::new(r"(?i)[A-Za-z0-9_.-]+\.(?:dll|ocx|drv|acm|cpl)").unwrap();
        let mut found = BTreeSet::new();
        for step in [1, 2] {
            let mut i = 0;
            while i + step <= data.len() {
                let start = i;
                let text = |i: usize| {
                    i + step <= data.len()
                        && (0x20..=0x7e).contains(&data[i])
                        && (step == 1 || data[i + 1] == 0)
                };
                while text(i) && i - start < 120 * step {
                    i += step;
                }
                let run: String = data[start..i].iter().step_by(step).map(|b| *b as char).collect();
                for m in token.find_iter(&run) {
                    let t = m.as_str().to_ascii_lowercase();
                    found.extend((0..t.len()).map(|i| &t[i..]).find(|t| index.contains_key(*t)).map(str::to_owned));
                }
                i += usize::from(i == start);
            }
        }
        found
    }

    #[test]
    fn skipping_text_without_a_suffix_finds_the_same_modules() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.dll");
        let names = ["a.dll", "b-1.drv", "c_d.ocx", "e.f.cpl", "g.acm", "dll.dll"];
        let index: Index = names.iter().map(|n| (n.to_string(), PathBuf::from(n))).collect();
        // Pieces that build names, near-names and run ends at every offset, by a fixed sequence.
        let pieces: Vec<Vec<u8>> = ["a.dll", "B-1.DRV", "xc_d.oCx", "e.f.cpl", ".dll", "g.ac", "m", ".", "\0", "\x01", "zz.dl", "l", " "]
            .iter()
            .flat_map(|p| {
                let wide = p.bytes().flat_map(|b| [b, 0]).collect();
                [p.as_bytes().to_vec(), wide]
            })
            .chain([vec![b'q'; 117], vec![0xff]])
            .collect();
        let (mut seed, mut hits) = (1u64, BTreeSet::new());
        for _ in 0..400 {
            let mut data = Vec::new();
            for _ in 0..12 {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                data.extend(&pieces[(seed >> 33) as usize % pieces.len()]);
            }
            fs::write(&file, &data).unwrap();
            let want = every_run(&data, &index);
            assert_eq!(string_referenced_inner(&file, &index).unwrap(), want, "{data:?}");
            hits.extend(want);
        }
        assert!(hits.len() >= 5, "the sequence reaches the modules: {hits:?}");
    }
}
