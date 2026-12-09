//! `PSUBDEVICE(this)` in a C++ class with several COM interface bases is the address of the
//! ISubdevice SUBOBJECT: each interface base carries its own vptr, at its own offset. cppapp
//! lays those bases out as fields (`__base1: ISubdevice`, or nested through portcls's
//! `CUnknownImpl<IPortTopology, ISubdevice, IPortEvents>` as `__base0.__base1`), and workers
//! spelled every such cast as the PRIMARY interface, `addr_of_mut!((*this_).__base0.__base0)`.
//! portcls shipped it in all eight of its multi-interface classes (26 sites):
//! PcRegisterSubdevice called ISubdevice methods through IPortTopology's vtable, so ac97's
//! topology never registered on amd64, and on i386 the stdcall arity mismatch unbalanced the
//! stack until InstallSubdevice returned to 0 (BUGCHECK 0x1E at EIP 0). Smoke never loads AC97.
//!
//! Per crate, the rule reads the class layouts from the crate's own `pub struct` definitions,
//! so it needs no C++ model. A `this` subobject address is checked when the site itself says
//! which interface it means: the cast it keeps (`as PSERVICESINK`, `as *mut ISubdevice`) or,
//! for an untyped `as PVOID`, the one `IID_<I>` of the QueryInterface branch it answers. An
//! interface reached only through an ancestor (IShellFolder via IShellFolder2) is not a field,
//! so it is left alone rather than guessed. Repair: rustconv's `secondary_base_casts`, which
//! `port integrate` runs. Baseline EMPTY.

use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub struct CppSecondaryBaseCast;

const INPUTS: &[SourceSet] = &[SourceSet::tree(
    "cpp-secondary-base-cast-rust",
    &["sdk/lib/rust"],
    &["rs"],
    &[],
)
.with_inputs()];

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| crate::regexes::cached(pat).unwrap())
}

fn struct_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"(?m)^pub struct (\w+) \{\n((?:[^\n]*\n)*?)\}")
}
fn base_field_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"(?m)^\s*pub (__base\d+): (?:[\w]+::)*(\w+),")
}
fn impl_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"(?m)^impl (\w+) \{\n")
}
fn site_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"addr_of_mut!\(\(\*this_\)\.((?:__base\d+\.)*__base\d+)\)\)?\s*(?:as\s+(?:\*mut\s+(\w+)|(P[A-Z0-9_]+)\b))?",
    )
}
fn if_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"\bif\b")
}
fn iid_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"IID_(\w+)")
}

fn is_iface(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 1 && b[0] == b'I' && b[1].is_ascii_uppercase()
}

/// struct name -> its `__baseK` fields (field, type), per crate.
type Layouts = BTreeMap<String, Vec<(String, String)>>;

/// interface -> field path, through non-interface bases; the first base reaching a name wins.
fn interface_paths(cls: &str, layouts: &Layouts) -> BTreeMap<String, String> {
    fn walk(
        cls: &str,
        prefix: &str,
        layouts: &Layouts,
        seen: &mut BTreeSet<String>,
        out: &mut BTreeMap<String, String>,
    ) {
        let Some(fields) = layouts.get(cls) else {
            return;
        };
        for (field, ty) in fields {
            let path = format!("{prefix}{field}");
            if is_iface(ty) {
                out.entry(ty.clone()).or_insert(path);
            } else if layouts.contains_key(ty) && seen.insert(ty.clone()) {
                walk(ty, &format!("{path}."), layouts, seen, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    let mut seen = BTreeSet::from([cls.to_owned()]);
    walk(cls, "", layouts, &mut seen, &mut out);
    out
}

/// `ISubdevice` or its pointer typedef `PSUBDEVICE` -> the interface it names in `paths`.
fn iface_of<'a>(name: &str, paths: &'a BTreeMap<String, String>) -> Option<&'a str> {
    paths
        .keys()
        .find(|i| name == i.as_str() || name.eq_ignore_ascii_case(&format!("P{}", &i[1..])))
        .map(String::as_str)
}

/// (offset in `block`, written path, interface, expected path) of each wrong site.
fn scan_block(
    block: &str,
    paths: &BTreeMap<String, String>,
) -> Vec<(usize, String, String, String)> {
    let mut out = Vec::new();
    for c in site_re().captures_iter(block) {
        let whole = c.get(0).unwrap();
        let written = &c[1];
        let named = c.get(2).or(c.get(3)).map(|m| m.as_str());
        let named = named.filter(|n| *n != "PVOID" && *n != "c_void");
        let (iface, expect) = match named {
            Some(n) => match iface_of(n, paths) {
                Some(i) => (i.to_owned(), paths[i].clone()),
                None => continue,
            },
            None => {
                let head = &block[..whole.start()];
                let Some(at) = if_re().find_iter(head).last() else {
                    continue;
                };
                let cond = &head[at.start()..];
                let cond = cond.split('{').next().unwrap_or(cond);
                let hits: BTreeSet<(&str, &String)> = iid_re()
                    .captures_iter(cond)
                    .filter_map(|m| {
                        let i = m.get(1).unwrap().as_str();
                        paths.get_key_value(i).map(|(k, v)| (k.as_str(), v))
                    })
                    .collect();
                let distinct: BTreeSet<&String> = hits.iter().map(|(_, v)| *v).collect();
                if distinct.len() != 1 {
                    continue;
                }
                let (i, p) = hits.iter().next().unwrap();
                ((*i).to_owned(), (*p).clone())
            }
        };
        if expect != written {
            out.push((whole.start(), written.to_owned(), iface, expect));
        }
    }
    out
}

fn crate_key(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("sdk/lib/rust/").unwrap_or(path);
    rest.split('/').next()
}

impl Rule for CppSecondaryBaseCast {
    fn name(&self) -> &'static str {
        "scan_cpp_secondary_base_cast"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut by_crate: BTreeMap<String, Vec<(String, &str)>> = BTreeMap::new();
        for file in corpus.sources("cpp-secondary-base-cast-rust") {
            let rel = file.path.to_string_lossy().into_owned();
            if rel.contains("/target/") || rel.contains("/.responses/") {
                continue;
            }
            let Some(key) = crate_key(&rel) else { continue };
            by_crate
                .entry(key.to_owned())
                .or_default()
                .push((rel, &file.text));
        }
        let mut findings = Vec::new();
        for files in by_crate.values() {
            let mut layouts = Layouts::new();
            for (_, text) in files {
                if !text.contains("pub __base") {
                    continue;
                }
                for s in struct_re().captures_iter(text) {
                    let fields: Vec<(String, String)> = base_field_re()
                        .captures_iter(&s[2])
                        .map(|f| (f[1].to_owned(), f[2].to_owned()))
                        .collect();
                    if !fields.is_empty() {
                        layouts.entry(s[1].to_owned()).or_insert(fields);
                    }
                }
            }
            if layouts.is_empty() {
                continue;
            }
            let mut sorted: Vec<_> = files.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            for (rel, text) in sorted {
                if !text.contains("(*this_).__base") {
                    continue;
                }
                let marks: Vec<_> = impl_re().captures_iter(text).collect();
                for (n, m) in marks.iter().enumerate() {
                    let start = m.get(0).unwrap().start();
                    let end = marks
                        .get(n + 1)
                        .map_or(text.len(), |x| x.get(0).unwrap().start());
                    let paths = interface_paths(&m[1], &layouts);
                    if paths.values().collect::<BTreeSet<_>>().len() < 2 {
                        continue;
                    }
                    let block = &text[start..end];
                    for (off, written, iface, expect) in scan_block(block, &paths) {
                        let line = text[..start + off].matches('\n').count() + 1;
                        let src = text.lines().nth(line - 1).unwrap_or("");
                        if src.contains("nolint: cpp-secondary-base-cast") {
                            continue;
                        }
                        findings.push(format!(
                            "{rel}:{line}: `this` as {iface} names {written}, but {} lays \
                             {iface} out at {expect} -- each COM interface base is its own \
                             subobject (fix: rustconv secondary_base_casts)",
                            &m[1]
                        ));
                    }
                }
            }
        }
        Ok(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const CLASSES: &str = "\
pub struct CUnknownImpl_IPortTopology_ISubdevice_IPortEvents {
    pub __base0: IPortTopology,
    pub __base1: ISubdevice,
    pub __base2: IPortEvents,
    pub m_Ref: LONG,
}
pub struct CPortTopology {
    pub __base0: CUnknownImpl_IPortTopology_ISubdevice_IPortEvents,
    pub m_bInitialized: BOOL,
}
";

    fn body(events: &str, subdevice: &str, reg: &str) -> String {
        format!(
            "impl CPortTopology {{
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {{
        if IsEqualGUIDAligned(refiid, &IID_IPortTopology) || IsEqualGUIDAligned(refiid, &IID_IPort) {{
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
        }} else if IsEqualGUIDAligned(refiid, &IID_IPortEvents) {{
            *Output = core::ptr::addr_of_mut!((*this_).__base0.{events}) as PVOID;
        }} else if IsEqualGUIDAligned(refiid, &IID_ISubdevice) {{
            *Output = core::ptr::addr_of_mut!((*this_).__base0.{subdevice}) as PVOID;
        }}
        return 0;
    }}
    pub unsafe fn NewRegistryKey(&mut self) -> NTSTATUS {{
        f((core::ptr::addr_of_mut!((*this_).__base0.{reg}) as *mut ISubdevice).cast())
    }}
}}
"
        )
    }

    fn run(units: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("/repo"),
            vec![
                crate::SourceFile::new(
                    "sdk/lib/rust/portcls-rust/src/portcls/cpp_classes.rs".into(),
                    CLASSES.into(),
                ),
                crate::SourceFile::new(
                    "sdk/lib/rust/portcls-rust/src/portcls/port_topology_cpp_h.rs".into(),
                    units.into(),
                ),
            ],
        );
        CppSecondaryBaseCast.run(&corpus).unwrap()
    }

    #[test]
    fn scanner_control_portcls_primary_subobject_for_secondary_interfaces() {
        let bad = run(&body("__base0", "__base0", "__base0"));
        assert_eq!(bad.len(), 3, "{bad:#?}");
        assert!(bad[0].contains(":6: `this` as IPortEvents names __base0.__base0"));
        assert!(bad[0].contains("at __base0.__base2"));
        assert!(bad[1].contains("as ISubdevice") && bad[1].contains("at __base0.__base1"));
        assert!(bad[2].contains(":13:"));
        assert!(run(&body("__base2", "__base1", "__base1")).is_empty());
    }

    #[test]
    fn single_interface_classes_and_unlisted_ancestors_are_left_alone() {
        // IShellFolder is reached through IShellFolder2: not a field, so not judged.
        let classes = "pub struct CZipFolder {\n    pub __base2: IShellFolder2,\n    pub __base0: atl_rust::com::CComCoClass,\n    pub __base3: IContextMenu,\n}\n";
        let unit = "impl CZipFolder {\n    fn f(&mut self) { g(core::ptr::addr_of_mut!((*this_).__base2) as *mut IShellFolder); }\n}\n";
        let corpus = Corpus::new(
            PathBuf::from("/repo"),
            vec![
                crate::SourceFile::new(
                    "sdk/lib/rust/z-rust/src/z/cpp_classes.rs".into(),
                    classes.into(),
                ),
                crate::SourceFile::new("sdk/lib/rust/z-rust/src/z/f.rs".into(), unit.into()),
            ],
        );
        assert!(CppSecondaryBaseCast.run(&corpus).unwrap().is_empty());
        // ...but naming the wrong FIELD interface is caught.
        let wrong = unit.replace(
            "__base2) as *mut IShellFolder",
            "__base2) as *mut IContextMenu",
        );
        let corpus = Corpus::new(
            PathBuf::from("/repo"),
            vec![
                crate::SourceFile::new(
                    "sdk/lib/rust/z-rust/src/z/cpp_classes.rs".into(),
                    classes.into(),
                ),
                crate::SourceFile::new("sdk/lib/rust/z-rust/src/z/f.rs".into(), wrong.into()),
            ],
        );
        assert_eq!(CppSecondaryBaseCast.run(&corpus).unwrap().len(), 1);
    }
}
