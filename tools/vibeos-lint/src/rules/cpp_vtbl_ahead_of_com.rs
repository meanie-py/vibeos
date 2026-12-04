//! A cppapp class whose Rust-side `__vtbl` sits at offset 0, ahead of a COM interface vptr.
//!
//! cppapp gives a class with C++ virtuals that are not interface slots (a virtual destructor)
//! a table of its own, `__vtbl: *const X__vtbl` (`__delete`/`__drop`/..). In C++ those
//! virtuals extend the PRIMARY base's table, so an object whose first base is a COM interface
//! still starts with that interface's vptr -- and code relies on it: `CComPtr<X>` AddRefs and
//! Releases through slots 1 and 2 of whatever pointer is at offset 0. shlwapi's
//! CBasePropertyBag : IPropertyBag laid `__vtbl` first, so `CComPtr<CMemPropertyBag>` called
//! `__drop` on every fresh bag and then read past the two-entry table (SHPropertyBag apitest:
//! call to 0). The generator now lays `__vtbl` after such bases; this keeps it there.
//!
//! The facts are all in the generated file: a struct's field order, and its `__init_vtables`,
//! which assigns `(*this).<path>.lpVtbl` for each COM interface subobject. Offset 0 holds a
//! COM vptr when such a path runs down first fields from the struct's first base.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct CppVtblAheadOfCom;
const INPUTS: &[SourceSet] =
    &[SourceSet::tree("cpp-vtbl-ahead-of-com", &["sdk/lib/rust"], &["rs"], &[]).with_inputs()];

fn struct_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        crate::regexes::cached(r"(?m)^pub (?:struct|union) (\w+) \{\n((?:    [^\n]*\n)*?)\}")
            .unwrap()
    })
}
fn field_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| crate::regexes::cached(r"^    pub (\w+): ([^,]+),").unwrap())
}
fn init_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        crate::regexes::cached(
            r"(?m)^impl (\w+) \{\n(?:    ///[^\n]*\n)*    pub unsafe fn __init_vtables\(&mut self\) \{\n((?:        [^\n]*\n)*?)    \}",
        )
        .unwrap()
    })
}
fn lpvtbl_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| crate::regexes::cached(r"\(\*this\)\.([\w.]+)\.lpVtbl\s*=").unwrap())
}

fn is_interface_name(ty: &str) -> bool {
    let mut c = ty.chars();
    c.next() == Some('I')
        && c.next().is_some_and(|x| x.is_ascii_uppercase())
        && ty.chars().all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// Every finding for one generated `cpp_classes.rs`, as `(line, message)`.
pub fn scan_code(text: &str) -> Vec<(usize, String)> {
    let mut fields: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for m in struct_re().captures_iter(text) {
        let name = m.get(1).unwrap();
        let list = m
            .get(2)
            .unwrap()
            .as_str()
            .lines()
            .filter_map(|l| field_re().captures(l))
            .map(|c| {
                (
                    c.get(1).unwrap().as_str(),
                    c.get(2).unwrap().as_str().trim(),
                )
            })
            .collect();
        fields.insert(name.as_str(), list);
        at.insert(name.as_str(), text[..name.start()].lines().count());
    }
    let mut com_paths: HashMap<&str, Vec<&str>> = HashMap::new();
    for m in init_re().captures_iter(text) {
        let paths = lpvtbl_re()
            .captures_iter(m.get(2).unwrap().as_str())
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        com_paths.insert(m.get(1).unwrap().as_str(), paths);
    }
    let mut out = Vec::new();
    let mut names: Vec<_> = fields.keys().copied().collect();
    names.sort_by_key(|n| at[n]);
    for name in names {
        let list = &fields[name];
        let (Some(first), Some(second)) = (list.first(), list.get(1)) else {
            continue;
        };
        if first.0 != "__vtbl" || !second.0.starts_with("__base") {
            continue;
        }
        let paths = com_paths.get(name).map_or(&[][..], |p| p.as_slice());
        // Follow first fields down from the first base: offset 0 of each.
        let mut path = second.0.to_string();
        let mut ty = second.1;
        let hit = loop {
            if paths.iter().any(|p| *p == path) {
                break true;
            }
            match fields.get(ty).and_then(|f| f.first()) {
                Some((f, t)) if f.starts_with("__base") => {
                    path = format!("{path}.{f}");
                    ty = t;
                }
                _ => break false,
            }
        };
        if hit {
            out.push((
                at[name],
                format!(
                    "{name}: Rust-side `__vtbl` at offset 0 ahead of the COM vptr at `{path}`; \
                     CComPtr<{name}> would AddRef/Release through it -- regenerate with \
                     `port cppapp` (it lays `__vtbl` after the bases)"
                ),
            ));
        }
        // An interface base the generator did not recognise as COM (msctfime's CicBridge :
        // ITfSysHookSink, declared in C++ in cicero's cictf.h) gets no `lpVtbl` store at all:
        // its vptr is never set, which is the same bug with no path to follow. An `I`-named
        // base type is an interface; a CWindow / CComObjectRootEx base is not.
        else if is_interface_name(second.1) {
            out.push((
                at[name],
                format!(
                    "{name}: Rust-side `__vtbl` at offset 0 ahead of interface base `{}: {}`, \
                     whose vptr is never set -- regenerate with `port cppapp` (it lays out \
                     C++-declared interfaces with their vtable)",
                    second.0, second.1
                ),
            ));
        }
    }
    out
}

impl Rule for CppVtblAheadOfCom {
    fn name(&self) -> &'static str {
        "scan_cpp_vtbl_ahead_of_com"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut files: Vec<_> = corpus
            .sources("cpp-vtbl-ahead-of-com")
            .filter(|f| f.path.file_name().is_some_and(|n| n == "cpp_classes.rs"))
            .filter(|f| !f.path.to_string_lossy().contains("/target/"))
            .collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let mut findings = Vec::new();
        for file in files {
            for (line, msg) in scan_code(&file.text) {
                findings.push(format!("{}:{}: {msg}", file.path.display(), line));
            }
        }
        Ok(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const SHIPPED: &str = "\
#[repr(C)]
pub struct CBasePropertyBag {
    pub __vtbl: *const CBasePropertyBag__vtbl,
    pub __base0: IPropertyBag,
    pub __base1: IPropertyBag2,
    pub m_cRefs: LONG,
}

#[repr(C)]
pub struct CMemPropertyBag {
    pub __base0: CBasePropertyBag,
    pub m_PropMap: CSimpleMap<CStringW, CComVariant, CPropMapEqual>,
}
impl CBasePropertyBag {
    /// Point every vtable this object contains at this class's tables: what a C++
    /// constructor does after its bases are built and before its members are.
    pub unsafe fn __init_vtables(&mut self) {
        let this: *mut Self = self;
        (*this).__vtbl = &CBasePropertyBag__VTBL as *const CBasePropertyBag__vtbl;
        (*this).__base0.lpVtbl = &X as *const IPropertyBagVtbl as *mut IPropertyBagVtbl;
        (*this).__base1.lpVtbl = &Y as *const IPropertyBag2Vtbl as *mut IPropertyBag2Vtbl;
    }
}
";

    #[test]
    fn fires_on_the_shipped_shape() {
        let f = scan_code(SHIPPED);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 2);
        assert!(f[0].1.starts_with(
            "CBasePropertyBag: Rust-side `__vtbl` at offset 0 ahead of the COM vptr at `__base0`"
        ));
    }

    #[test]
    fn fires_through_a_module_base() {
        // ntobjshex's CNtObjectFolder : CCommonFolder<..> : IShellFolder2.
        let text = "\
pub struct CCommon {
    pub __base0: IShellFolder2,
    pub __vtbl: *const CCommon__vtbl,
}
pub struct CNt {
    pub __vtbl: *const CNt__vtbl,
    pub __base0: CCommon,
}
impl CNt {
    pub unsafe fn __init_vtables(&mut self) {
        (*this).__base0.__base0.lpVtbl = &Z as *const IShellFolder2Vtbl as *mut IShellFolder2Vtbl;
    }
}
";
        let f = scan_code(text);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].1.contains("COM vptr at `__base0.__base0`"));
    }

    #[test]
    fn fires_on_an_interface_base_with_no_vptr_store() {
        // msctfime's CicBridge as shipped: ITfSysHookSink had no Vtbl, so nothing set it.
        let text = "\
pub struct CicBridge {
    pub __vtbl: *const CicBridge__vtbl,
    pub __base0: ITfSysHookSink,
    pub m_cRefs: LONG,
}
impl CicBridge {
    pub unsafe fn __init_vtables(&mut self) {
        (*this).__vtbl = &CicBridge__VTBL_own as *const CicBridge__vtbl;
    }
}
";
        let f = scan_code(text);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].1.contains("interface base `__base0: ITfSysHookSink`"));
    }

    #[test]
    fn the_fixed_layout_and_a_window_class_are_clean() {
        let fixed = SHIPPED.replace(
            "    pub __vtbl: *const CBasePropertyBag__vtbl,\n    pub __base0: IPropertyBag,\n",
            "    pub __base0: IPropertyBag,\n    pub __vtbl: *const CBasePropertyBag__vtbl,\n",
        );
        assert!(scan_code(&fixed).is_empty());
        // A CWindow-based dialog with virtuals: C++ gives it its own vptr at offset 0 too.
        let window = "\
pub struct CDlg {
    pub __vtbl: *const CDlg__vtbl,
    pub __base0: CWindow,
}
impl CDlg {
    pub unsafe fn __init_vtables(&mut self) {
        (*this).__vtbl = &CDlg__VTBL as *const CDlg__vtbl;
    }
}
";
        assert!(scan_code(window).is_empty());
    }

    #[test]
    fn run_reads_only_cpp_classes_rs() {
        let corpus = Corpus::new(
            PathBuf::from("/repo"),
            vec![
                crate::SourceFile::new(
                    "sdk/lib/rust/a-rust/src/a/cpp_classes.rs".into(),
                    SHIPPED.into(),
                ),
                crate::SourceFile::new("sdk/lib/rust/a-rust/src/a/other.rs".into(), SHIPPED.into()),
            ],
        );
        let f = CppVtblAheadOfCom.run(&corpus).unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].starts_with("sdk/lib/rust/a-rust/src/a/cpp_classes.rs:2: CBasePropertyBag"));
    }
}
