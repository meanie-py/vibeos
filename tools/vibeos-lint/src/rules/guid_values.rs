//! A Rust GUID literal whose name the SDK defines with a different value.
//!
//! A translation that cannot see a GUID's declaration writes the GUID itself, from memory.
//! stobject's model did that for shlguid.h's `CGID_ShellServiceObject` and wrote Data1
//! `0x000214D4` for `0x000214D2`: every `IOleCommandTarget::Exec` explorer sent it failed
//! the group check, so the tray thread never started and no volume, power or hotplug icon
//! appeared, with nothing failing loudly. The SDK's `DEFINE_GUID` / `DEFINE_OLEGUID` /
//! `DEFINE_SHLGUID` is the authority; a same-named Rust `GUID { Data1, Data2, Data3, Data4 }`
//! literal must match one of its definitions. Suppress a verified false positive (a module
//! that deliberately shadows an SDK name) with `// nolint: guid-values (reason)` on the line.
//!
//! Two more sources of truth and one more shape, after mlang shipped 13 IIDs as all-zero
//! placeholders (every QueryInterface compared against GUID_NULL and refused) and cdrom a
//! zero `DEVPKEY_Device_SessionId`:
//! - an `.idl` `uuid(...)` on an `interface`/`dispinterface`/`coclass`/`library` defines
//!   `IID_`/`DIID_`/`CLSID_`/`LIBID_<name>` (mlang's interfaces exist nowhere else);
//! - `Data4: [0; 8]` repeat syntax parses (it used to be skipped silently);
//! - an ALL-ZERO GUID literal is a placeholder unless its name says NULL or UNUSED, whether
//!   or not the SDK knows the name, and in any container (a DEVPROPKEY's `fmtid` too).
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub struct GuidValues;
impl Rule for GuidValues {
    fn name(&self) -> &'static str {
        "scan_guid_values"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[SourceSet::tree(
            "guid-headers",
            &["sdk/include"],
            &["h", "idl"],
            &[],
        )];
        SETS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut sdk: BTreeMap<String, BTreeSet<Guid>> = BTreeMap::new();
        for file in corpus.sources("guid-headers") {
            let found = if file.path.extension().is_some_and(|e| e == "idl") {
                idl_guids(&file.text)
            } else {
                sdk_guids(&file.text)
            };
            for (name, g) in found {
                sdk.entry(name).or_default().insert(g);
            }
        }
        let mut findings = Vec::new();
        for file in corpus.rust_files() {
            for (name, line) in zero_placeholders(&file.text) {
                if file.line_text(line).contains("nolint: guid-values") {
                    continue;
                }
                findings.push(format!(
                    "{}:{line}: {name} is an all-zero GUID: a placeholder, not a value. \
                     Nothing compares equal to it but GUID_NULL; take the real value from \
                     the SDK (or name it *_NULL / *UNUSED* if zero is meant)",
                    file.path.display()
                ));
            }
            for (name, g, line) in rust_guids(&file.text) {
                if g == Guid(0, 0, 0, [0; 8]) {
                    continue; // reported above as a placeholder
                }
                let Some(known) = sdk.get(&name) else {
                    continue;
                };
                if known.contains(&g) || file.line_text(line).contains("nolint: guid-values") {
                    continue;
                }
                let want: Vec<String> = known.iter().map(Guid::show).collect();
                findings.push(format!(
                    "{}:{line}: {name} is {} here but the SDK defines it as {}; use the \
                     island's declaration instead of a hand-written literal",
                    file.path.display(),
                    g.show(),
                    want.join(" or ")
                ));
            }
        }
        findings.sort();
        Ok(findings)
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Guid(u32, u16, u16, [u8; 8]);

impl Guid {
    fn show(&self) -> String {
        let d4: Vec<String> = self.3.iter().map(|b| format!("{b:02X}")).collect();
        format!(
            "{{{:08X}-{:04X}-{:04X}-{}}}",
            self.0,
            self.1,
            self.2,
            d4.join("")
        )
    }
}

/// `0x000214D2`, `0x46u8`, `70`, `0x0000_u16` -> the value.
fn number(text: &str) -> Option<u64> {
    let t = text.trim().replace('_', "");
    let t = ["u8", "u16", "u32", "u64", "usize", "i32", "UL", "L", "U"]
        .iter()
        .find_map(|s| t.strip_suffix(s))
        .unwrap_or(&t);
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()
    } else {
        t.parse().ok()
    }
}

fn guid_of(parts: &[&str]) -> Option<Guid> {
    let n: Option<Vec<u64>> = parts.iter().map(|p| number(p)).collect();
    let n = n?;
    if n.len() != 11 {
        return None;
    }
    let mut d4 = [0u8; 8];
    for (i, b) in n[3..].iter().enumerate() {
        d4[i] = u8::try_from(*b).ok()?;
    }
    Some(Guid(
        u32::try_from(n[0]).ok()?,
        u16::try_from(n[1]).ok()?,
        u16::try_from(n[2]).ok()?,
        d4,
    ))
}

static SDK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bDEFINE_(GUID|OLEGUID|SHLGUID)\s*\(\s*(\w+)\s*,([^)]*)\)").unwrap()
});

fn sdk_guids(text: &str) -> Vec<(String, Guid)> {
    let mut out = Vec::new();
    for c in SDK_RE.captures_iter(text) {
        let args: Vec<&str> = c[3].split(',').map(str::trim).collect();
        let g = match &c[1] {
            "GUID" => guid_of(&args),
            // guiddef.h: an OLE GUID is {l, w1, w2, {0xC0,0,0,0,0,0,0,0x46}}; shlguid.h's
            // DEFINE_SHLGUID is the same shape.
            _ if args.len() == 3 => {
                let mut full = args.clone();
                full.extend(["0xC0", "0", "0", "0", "0", "0", "0", "0x46"]);
                guid_of(&full)
            }
            _ => None,
        };
        if let Some(g) = g {
            out.push((c[2].to_string(), g));
        }
    }
    out
}

static IDL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?s)\buuid\(\s*([0-9A-Fa-f]{8})-([0-9A-Fa-f]{4})-([0-9A-Fa-f]{4})-([0-9A-Fa-f]{4})-([0-9A-Fa-f]{12})\s*\)[^\]\[]*\]\s*(interface|dispinterface|coclass|library)\s+(\w+)",
    )
    .unwrap()
});

/// `[object, uuid(275c23e3-3747-11d0-9fea-00aa003f8646)] interface IEnumCodePage` ->
/// `IID_IEnumCodePage`, as MIDL names it.
fn idl_guids(text: &str) -> Vec<(String, Guid)> {
    let mut out = Vec::new();
    for c in IDL_RE.captures_iter(text) {
        let hex = |s: &str| u64::from_str_radix(s, 16).ok();
        let (Some(d1), Some(d2), Some(d3), Some(a), Some(b)) =
            (hex(&c[1]), hex(&c[2]), hex(&c[3]), hex(&c[4]), hex(&c[5]))
        else {
            continue;
        };
        let mut d4 = [0u8; 8];
        d4[0] = (a >> 8) as u8;
        d4[1] = a as u8;
        for i in 0..6 {
            d4[2 + i] = (b >> (8 * (5 - i))) as u8;
        }
        let prefix = match &c[6] {
            "interface" => "IID_",
            "dispinterface" => "DIID_",
            "coclass" => "CLSID_",
            _ => "LIBID_",
        };
        out.push((
            format!("{prefix}{}", &c[7]),
            Guid(d1 as u32, d2 as u16, d3 as u16, d4),
        ));
    }
    out
}

static ZERO_RE: LazyLock<Regex> = LazyLock::new(|| {
    let z = r"0(?:x0+)?(?:_?u(?:8|16|32))?";
    Regex::new(&format!(
        r"(?s)\b(?:const|static)\s+(?:mut\s+)?(\w+)\s*:\s*(?:\w+::)*_?\w*(?:GUID|IID|CLSID|UUID|KEY)\b[^=;]*=[^;]*?Data1\s*:\s*{z}\s*(?:as\s+[\w:]+\s*)?,\s*Data2\s*:\s*{z}\s*(?:as\s+[\w:]+\s*)?,\s*Data3\s*:\s*{z}\s*(?:as\s+[\w:]+\s*)?,\s*Data4\s*:\s*\[\s*(?:{z}\s*;\s*8|(?:{z}\s*,\s*){{7}}{z}\s*,?)\s*\]"
    ))
    .unwrap()
});

/// Every `const`/`static` whose GUID literal (at any depth of its initializer) is all zero,
/// unless the item's name says zero is meant.
fn zero_placeholders(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for c in ZERO_RE.captures_iter(text) {
        let name = &c[1];
        let upper = name.to_ascii_uppercase();
        if upper.contains("NULL") || upper.contains("UNUSED") || upper.contains("NIL") {
            continue;
        }
        let start = c.get(0).unwrap().start();
        // A function-local `static mut` is STORAGE: C's `static GUID guid;` scratch copy
        // (d3dxof's GetType hands out a pointer to it and overwrites it before use). Zero is
        // its initial state, not an IID someone forgot to fill in.
        if c.get(0).unwrap().as_str().contains("mut") && inside_fn(&text[..start]) {
            continue;
        }
        let line = text[..start].matches('\n').count() + 1;
        out.push((name.to_string(), line));
    }
    out
}

/// Whether the end of `before` is inside a `fn` body: some still-open `{` was opened by a
/// header containing `fn`. Strings and comments are skipped so their braces do not count.
fn inside_fn(before: &str) -> bool {
    let b = before.as_bytes();
    let mut stack: Vec<bool> = Vec::new();
    let mut header_start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 2;
                continue;
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' => {
                let header = &before[header_start..i];
                let is_fn = header
                    .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                    .any(|w| w == "fn");
                stack.push(is_fn);
                header_start = i + 1;
            }
            b'}' => {
                stack.pop();
                header_start = i + 1;
            }
            b';' => header_start = i + 1,
            _ => {}
        }
        i += 1;
    }
    stack.iter().any(|&f| f)
}

static RUST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?s)\b(?:const|static)\s+(?:mut\s+)?(\w+)\s*:\s*(?:\w+::)*_?(?:GUID|IID|CLSID)\s*=\s*(?:\w+::)*_?GUID\s*\{\s*Data1\s*:\s*([^,]+),\s*Data2\s*:\s*([^,]+),\s*Data3\s*:\s*([^,]+),\s*Data4\s*:\s*\[([^\]]*)\]",
    )
    .unwrap()
});

fn rust_guids(text: &str) -> Vec<(String, Guid, usize)> {
    let mut out = Vec::new();
    for c in RUST_RE.captures_iter(text) {
        let mut parts = vec![&c[2], &c[3], &c[4]];
        // `[0; 8]` repeat syntax, else the element list
        let d4 = c[5].trim();
        let repeated: Vec<&str>;
        if let Some((v, n)) = d4.split_once(';') {
            let Ok(n) = n.trim().parse::<usize>() else {
                continue;
            };
            repeated = vec![v.trim(); n];
            parts.extend(repeated.iter().copied());
        } else {
            parts.extend(d4.split(',').map(str::trim).filter(|s| !s.is_empty()));
        }
        if let Some(g) = guid_of(&parts) {
            let line = text[..c.get(0).unwrap().start()].matches('\n').count() + 1;
            out.push((c[1].to_string(), g, line));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const RS: &str = "const CGID_ShellServiceObject: GUID = GUID { Data1: 0x000214D4, Data2: \
                      0x0000, Data3: 0x0000, Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, \
                      0x46] };\n";

    #[test]
    fn an_ole_guid_expands_its_tail_and_a_wrong_digit_is_seen() {
        let sdk = sdk_guids("DEFINE_OLEGUID(CGID_ShellServiceObject, 0x000214D2, 0, 0);");
        assert_eq!(sdk.len(), 1);
        let (name, g, line) = rust_guids(RS).remove(0);
        assert_eq!((name.as_str(), line), ("CGID_ShellServiceObject", 1));
        assert_ne!(g, sdk[0].1);
        let fixed = RS.replace("0x000214D4", "0x000214D2");
        assert_eq!(rust_guids(&fixed)[0].1, sdk[0].1);
    }

    #[test]
    fn idl_interfaces_define_their_iids() {
        let idl = "[\n    object,\n    uuid(275c23e3-3747-11d0-9fea-00aa003f8646),\n    \
                   pointer_default(unique)\n]\ninterface IEnumCodePage : IUnknown\n{}\n\
                   [uuid(275c23e2-3747-11d0-9fea-00aa003f8646)] coclass CMultiLanguage {}";
        let g = idl_guids(idl);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].0, "IID_IEnumCodePage");
        assert_eq!(
            g[0].1,
            Guid(
                0x275c23e3,
                0x3747,
                0x11d0,
                [0x9f, 0xea, 0x00, 0xaa, 0x00, 0x3f, 0x86, 0x46]
            )
        );
        assert_eq!(g[1].0, "CLSID_CMultiLanguage");
    }

    #[test]
    fn zero_placeholders_are_found_at_any_depth_unless_named_null() {
        let mlang = "pub static IID_IMLangFontLink: GUID = GUID { Data1: 0, Data2: 0, Data3: \
                     0, Data4: [0; 8] };";
        assert_eq!(
            zero_placeholders(mlang),
            vec![("IID_IMLangFontLink".to_string(), 1)]
        );
        // the repeat form also parses as a value now
        assert_eq!(rust_guids(mlang)[0].1, Guid(0, 0, 0, [0; 8]));
        let cdrom = "const DEVPKEY_Device_SessionId: DEVPROPKEY = DEVPROPKEY { fmtid: \
                     DEVPROPGUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0;8] }, pid: 10 };";
        assert_eq!(zero_placeholders(cdrom).len(), 1);
        let listed = "const X: GUID = GUID { Data1: 0x0, Data2: 0, Data3: 0, Data4: [0, 0, 0, \
                      0, 0, 0, 0, 0] };";
        assert_eq!(zero_placeholders(listed).len(), 1);
        // ...but a non-mut local, or a module-level `static mut`, is still a placeholder
        let local_const = "fn f() { const IID_X: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, \
                           Data4: [0; 8] }; }";
        assert_eq!(zero_placeholders(local_const).len(), 1);
        let module_mut = "mod m { fn g() {} } pub static mut IID_Y: GUID = GUID { Data1: 0, \
                          Data2: 0, Data3: 0, Data4: [0; 8] };";
        assert_eq!(zero_placeholders(module_mut).len(), 1);
        for ok in [
            "pub const EFI_PART_TYPE_UNUSED_GUID: EFI_GUID = EFI_GUID { Data1: 0, Data2: 0, \
             Data3: 0, Data4: [0, 0, 0, 0, 0, 0, 0, 0] };",
            "static GUID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };",
            // a local, not an item
            "let mut id: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };",
            // a struct that merely CONTAINS a GUID_NULL field (DSBUFFERDESC.guid3DAlgorithm)
            "static mut buffer_desc: DSBUFFERDESC = DSBUFFERDESC { dwSize: 36, \
             guid3DAlgorithm: GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] } };",
            "static mut nil_object: UUID = _GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };",
            // d3dxof GetType: C's function-local `static GUID guid;` scratch buffer
            "fn get_type() -> *const GUID {\n    static mut guid: GUID = GUID { Data1: 0, \
             Data2: 0, Data3: 0, Data4: [0; 8] };\n    &raw const guid\n}",
            // IID_IUnknown is zero-led but not zero
            "static IID_IUnknown: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0xc0, \
             0, 0, 0, 0, 0, 0, 0x46] };",
        ] {
            assert!(zero_placeholders(ok).is_empty(), "{ok}");
        }
    }

    #[test]
    fn a_full_guid_and_suffixed_rust_literals_parse() {
        let sdk = sdk_guids(
            "DEFINE_GUID(CLSID_SysTray, 0x35CEC8A3, 0x2BE6, 0x11D2, 0x87, 0x73, 0x92, 0xE2, \
             0x20, 0x52, 0x41, 0x53);",
        );
        let rs = "pub static CLSID_SysTray: GUID = GUID { Data1: 0x35CEC8A3u32, Data2: \
                  0x2BE6, Data3: 0x11D2_u16, Data4: [0x87, 0x73, 0x92, 0xE2, 0x20, 0x52, \
                  0x41, 0x53u8] };";
        assert_eq!(rust_guids(rs)[0].1, sdk[0].1);
    }
}
