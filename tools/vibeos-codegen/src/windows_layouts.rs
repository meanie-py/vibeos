//! `tools/codegen windows-layouts [--check] [--root DIR]`: bring the generated Rust copies of a
//! few public structures in line with their headers under sdk/include, without a bindgen run over
//! every crate. Each structure is known by its exact old and new fields, and any other form of it
//! stops the run before a file is written. A second run changes nothing. `--check` writes nothing
//! and exits 1 if a copy is still in the old form.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

pub const NAMES: &[&str] = &["windows-layouts"];

struct Rule {
    name: &'static str,
    /// Lines of the body before and after, without indentation.
    old: &'static [&'static str],
    new: &'static [&'static str],
}

const PEN: &[&str] = &[
    "pub elpPenStyle: DWORD,",
    "pub elpWidth: DWORD,",
    "pub elpBrushStyle: UINT,",
    "pub elpColor: COLORREF,",
    "pub elpHatch: ULONG_PTR,",
    "pub elpNumEntries: DWORD,",
    "pub elpStyleEntry: [DWORD; 1usize],",
];

/// The rules match whole bodies; `...` stands for the fields that stay.
const RULES: &[Rule] = &[
    Rule {
        name: "tagEMREXTCREATEPEN",
        old: &["pub emr: EMR,", "...", "pub elp: EXTLOGPEN,"],
        new: &["pub emr: EMR,", "...", "pub elp: EXTLOGPEN32,"],
    },
    Rule {
        name: "value_entA",
        old: &[
            "pub ve_valuename: LPSTR,",
            "pub ve_valuelen: DWORD,",
            "pub ve_valueptr: DWORD,",
            "pub ve_type: DWORD,",
        ],
        new: &[
            "pub ve_valuename: LPSTR,",
            "pub ve_valuelen: DWORD,",
            "pub ve_valueptr: DWORD_PTR,",
            "pub ve_type: DWORD,",
        ],
    },
    Rule {
        name: "value_entW",
        old: &[
            "pub ve_valuename: LPWSTR,",
            "pub ve_valuelen: DWORD,",
            "pub ve_valueptr: DWORD,",
            "pub ve_type: DWORD,",
        ],
        new: &[
            "pub ve_valuename: LPWSTR,",
            "pub ve_valuelen: DWORD,",
            "pub ve_valueptr: DWORD_PTR,",
            "pub ve_type: DWORD,",
        ],
    },
    Rule {
        name: "tagCONVINFO",
        old: &[
            "pub cb: DWORD,",
            "pub hUser: DWORD,",
            "...",
            "pub hwndPartner: HWND,",
        ],
        new: &[
            "pub cb: DWORD,",
            "pub hUser: DWORD_PTR,",
            "...",
            "pub hwndPartner: HWND,",
        ],
    },
    Rule {
        name: "tagCONVCONTEXT",
        old: &["pub cb: UINT,", "...", "pub dwSecurity: DWORD,"],
        new: &[
            "pub cb: UINT,",
            "...",
            "pub dwSecurity: DWORD,",
            "pub qos: SECURITY_QUALITY_OF_SERVICE,",
        ],
    },
];

/// Exact lines, the 64-bit size checks among them.
const LINES: &[(&str, &str, &str)] = &[
    (
        "DdeSetUserHandle",
        "pub fn DdeSetUserHandle(arg1: HCONV, arg2: DWORD, arg3: DWORD) -> BOOL;",
        "pub fn DdeSetUserHandle(arg1: HCONV, arg2: DWORD, arg3: DWORD_PTR) -> BOOL;",
    ),
    (
        "size check",
        "size_of::<super::nt::tagEMREXTCREATEPEN>() == 64);",
        "size_of::<super::nt::tagEMREXTCREATEPEN>() == 56);",
    ),
    (
        "size check",
        "size_of::<super::nt::value_entA>() == 24);",
        "size_of::<super::nt::value_entA>() == 32);",
    ),
    (
        "size check",
        "size_of::<super::nt::value_entW>() == 24);",
        "size_of::<super::nt::value_entW>() == 32);",
    ),
];

/// Start of the attributes above `at`, and the end of the item's closing brace line.
fn item(text: &str, at: usize) -> Option<(usize, usize)> {
    let mut start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    while start > 0 {
        let line = text[..start - 1].rfind('\n').map_or(0, |i| i + 1);
        if !text[line..start].trim_start().starts_with("#[") {
            break;
        }
        start = line;
    }
    let end = at + text[at..].find('}')? + 1;
    Some((start, end + text[end..].find('\n')? + 1))
}

/// End of the `pub type` aliases of `name` that follow at `from`.
fn aliases(text: &str, from: usize, name: &str) -> usize {
    let mut end = from;
    for line in text[from..].split_inclusive('\n') {
        let l = line.trim();
        if !(l.starts_with("pub type ") && l.ends_with(&format!("{name};"))) {
            break;
        }
        end += line.len();
    }
    end
}

fn matches(body: &[&str], form: &[&str]) -> bool {
    match form.iter().position(|l| *l == "...") {
        None => body == form,
        Some(i) => {
            body.len() >= form.len()
                && body[..i] == form[..i]
                && body[body.len() - (form.len() - i - 1)..] == form[i + 1..]
        }
    }
}

/// The text with every known structure in its new form, and how many of each were changed.
pub fn rewrite(text: &str) -> Result<(String, BTreeMap<&'static str, usize>), String> {
    let mut out = text.to_string();
    let mut counts = BTreeMap::new();
    for rule in RULES {
        let head = format!("pub struct {} {{\n", rule.name);
        let mut from = 0;
        while let Some(at) = out[from..].find(&head).map(|i| i + from) {
            let (_, end) = item(&out, at).ok_or(rule.name)?;
            let first = at + head.len();
            let last = out[..end - 1].rfind('\n').ok_or(rule.name)? + 1;
            let body: Vec<&str> = out[first..last].lines().map(str::trim).collect();
            from = end;
            if matches(&body, rule.new) {
                continue;
            }
            if !matches(&body, rule.old) {
                return Err(format!("{}: unknown form: {}", rule.name, body.join(" ")));
            }
            let indent = &out[first..first + out[first..].len() - out[first..].trim_start().len()];
            let kept = rule.old.iter().position(|l| *l == "...").map_or(0, |i| i);
            let mut lines: Vec<String> = Vec::new();
            for l in rule.new {
                if *l == "..." {
                    let tail = rule.old.len() - kept - 1;
                    lines.extend(body[kept..body.len() - tail].iter().map(|s| s.to_string()));
                } else {
                    lines.push(l.to_string());
                }
            }
            let new: String = lines.iter().map(|l| format!("{indent}{l}\n")).collect();
            out.replace_range(first..last, &new);
            *counts.entry(rule.name).or_insert(0) += 1;
            from = first + new.len();
        }
    }
    for (name, old, new) in LINES {
        let n = out.matches(old).count();
        if n > 0 {
            out = out.replace(old, new);
            *counts.entry(*name).or_insert(0) += n;
        }
    }
    if let Some(n) = pen32(&mut out)? {
        counts.insert("tagEXTLOGPEN32 added", n);
    }
    if let Some(n) = mcfg(&mut out)? {
        counts.insert("_MCFG_TABLE and _MCFG_ALLOCATION packed", n);
    }
    Ok((out, counts))
}

/// EXTLOGPEN32 behind EXTLOGPEN, where a record uses it.
fn pen32(out: &mut String) -> Result<Option<usize>, String> {
    if !out.contains("pub elp: EXTLOGPEN32,") || out.contains("pub struct tagEXTLOGPEN32 {") {
        return Ok(None);
    }
    let name = "tagEXTLOGPEN";
    let at = out
        .find("pub struct tagEXTLOGPEN {\n")
        .ok_or("tagEXTLOGPEN is missing")?;
    let (start, end) = item(out, at).ok_or(name)?;
    let end = aliases(out, end, name);
    let body: Vec<&str> = out[at..]
        .lines()
        .skip(1)
        .take(PEN.len())
        .map(str::trim)
        .collect();
    if body != PEN {
        return Err(format!("{name}: unknown form: {}", body.join(" ")));
    }
    let mut copy = out[start..end]
        .replace(name, "tagEXTLOGPEN32")
        .replace("elpHatch: ULONG_PTR", "elpHatch: ULONG");
    for alias in ["EXTLOGPEN", "PEXTLOGPEN", "LPEXTLOGPEN", "NPEXTLOGPEN"] {
        copy = copy.replace(
            &format!("pub type {alias} ="),
            &format!("pub type {alias}32 ="),
        );
    }
    out.insert_str(end, &copy);
    Ok(Some(1))
}

/// The two MCFG structures are packed like the other ACPI tables.
fn mcfg(out: &mut String) -> Result<Option<usize>, String> {
    let mut n = 0;
    for name in ["_MCFG_ALLOCATION", "_MCFG_TABLE"] {
        let Some(at) = out.find(&format!("pub struct {name} {{\n")) else {
            continue;
        };
        let (start, _) = item(out, at).ok_or(name)?;
        let attributes = out[start..at].to_string();
        if attributes.contains("#[repr(C, packed)]") {
            continue;
        }
        if !attributes.contains("#[repr(C)]\n") {
            return Err(format!("{name}: unknown attributes: {attributes}"));
        }
        out.replace_range(
            start..at,
            &attributes.replace("#[repr(C)]\n", "#[repr(C, packed)]\n"),
        );
        n += 1;
    }
    Ok((n > 0).then_some(n))
}

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = crate::checkout();
    let mut check = false;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "windows-layouts" => {}
            "--check" => check = true,
            "--root" => root = PathBuf::from(it.next().ok_or("--root requires DIR")?),
            _ => return Err(format!("unexpected argument: {a}")),
        }
    }
    let list = Command::new("git")
        .args(["ls-files", "-z", "sdk/lib/rust/*.rs"])
        .current_dir(&root)
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !list.status.success() {
        return Err(String::from_utf8_lossy(&list.stderr).into_owned());
    }
    let list = String::from_utf8(list.stdout).map_err(|e| e.to_string())?;
    let mut changes = Vec::new();
    let mut total: BTreeMap<&str, usize> = BTreeMap::new();
    let mut read = 0;
    for path in list.split('\0').filter(|p| !p.is_empty()) {
        // A deleted file is still listed until the deletion is staged; other bytes are no bindings.
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        read += 1;
        let (new, counts) = rewrite(&text).map_err(|e| format!("{path}: {e}"))?;
        for (name, n) in counts {
            *total.entry(name).or_insert(0) += n;
        }
        if new != text {
            changes.push((path.to_string(), new));
        }
    }
    if read == 0 {
        return Err("no Rust file under sdk/lib/rust".into());
    }
    for (name, n) in &total {
        println!("{n:5} {name}");
    }
    println!(
        "{} of {read} files {}",
        changes.len(),
        if check {
            "are in the old form"
        } else {
            "changed"
        }
    );
    if check {
        return Ok(u8::from(!changes.is_empty()));
    }
    for (path, new) in changes {
        std::fs::write(root.join(&path), new).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PENS: &str = "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct tagEXTLOGPEN {\n    pub elpPenStyle: DWORD,\n    pub elpWidth: DWORD,\n    pub elpBrushStyle: UINT,\n    pub elpColor: COLORREF,\n    pub elpHatch: ULONG_PTR,\n    pub elpNumEntries: DWORD,\n    pub elpStyleEntry: [DWORD; 1usize],\n}\npub type EXTLOGPEN = tagEXTLOGPEN;\npub type PEXTLOGPEN = *mut tagEXTLOGPEN;\npub type LPEXTLOGPEN = *mut tagEXTLOGPEN;\npub type NPEXTLOGPEN = *mut tagEXTLOGPEN;\n#[repr(C)]\npub struct tagEMREXTCREATEPEN {\n    pub emr: EMR,\n    pub ihPen: DWORD,\n    pub elp: EXTLOGPEN,\n}\n";

    #[test]
    fn a_pen_record_gets_the_32_bit_pen_once() {
        let (new, counts) = rewrite(PENS).unwrap();
        assert!(new.contains("    pub ihPen: DWORD,\n    pub elp: EXTLOGPEN32,\n}\n"));
        assert!(new.contains("#[derive(Copy, Clone)]\n#[repr(C)]\npub struct tagEXTLOGPEN32 {"));
        assert!(new.contains("    pub elpHatch: ULONG,\n"));
        assert!(new.contains(
            "pub type NPEXTLOGPEN32 = *mut tagEXTLOGPEN32;\n#[repr(C)]\npub struct tagEMREXT"
        ));
        assert!(new.starts_with(&PENS[..PENS.find("#[repr(C)]\npub struct tagEMR").unwrap()]));
        assert_eq!(counts.len(), 2);
        let (again, counts) = rewrite(&new).unwrap();
        assert_eq!((again, counts.len()), (new, 0));
    }

    #[test]
    fn a_conversation_context_ends_with_its_quality_of_service() {
        let text = "#[repr(C)]\npub struct tagCONVCONTEXT {\n    pub cb: UINT,\n    pub dwLangID: DWORD,\n    pub dwSecurity: DWORD,\n}\n";
        let (new, _) = rewrite(text).unwrap();
        assert!(new.contains("    pub dwLangID: DWORD,\n    pub dwSecurity: DWORD,\n    pub qos: SECURITY_QUALITY_OF_SERVICE,\n}\n"));
        assert_eq!(rewrite(&new).unwrap().0, new);
    }

    #[test]
    fn mcfg_is_packed() {
        let text = "#[repr(C)]\n#[derive(Debug, Copy, Clone)]\npub struct _MCFG_TABLE {\n    pub Reserved: ULONGLONG,\n}\n";
        let (new, _) = rewrite(text).unwrap();
        assert!(new.starts_with(
            "#[repr(C, packed)]\n#[derive(Debug, Copy, Clone)]\npub struct _MCFG_TABLE"
        ));
        assert_eq!(rewrite(&new).unwrap().0, new);
    }

    #[test]
    fn an_unknown_form_stops_the_run() {
        let text = "#[repr(C)]\npub struct value_entW {\n    pub ve_valuename: LPWSTR,\n    pub ve_valuelen: DWORD,\n    pub ve_type: DWORD,\n}\n";
        assert!(rewrite(text)
            .unwrap_err()
            .contains("value_entW: unknown form"));
    }
}
