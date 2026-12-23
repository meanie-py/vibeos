//! A registry key with a non-ASCII name in an INF we ship.
//!
//! mkhive builds the install media's hives on the host and folds case for ASCII only; the kernel
//! then searches those hives by its own case table (media/nls/l_intl.nls). A hive's subkey lists
//! are sorted and hashed by the folded name, so a key with a small letter outside ASCII would be
//! stored in one order and searched in another, and not found. The same goes for an installed
//! system when the table changes (2026-12-23: 543 mappings did, and this rule's premise, that no
//! key we ship is affected, was checked by hand). Value names are not sorted, so they may be
//! anything.
use crate::{Corpus, Rule, SourceSet};
use std::collections::BTreeMap;

pub struct ScanInfRegNames;

const SETS: &[SourceSet] = &[SourceSet::tree(
    "inf-reg-names",
    &["media/inf", "boot/bootdata"],
    &["inf"],
    &[],
)
.with_inputs()];

/// The comma-separated fields of an INF line: quotes group, `""` in them is one quote, and a `;`
/// outside them starts a comment.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                out.last_mut().unwrap().push('"');
            }
            '"' => quoted = !quoted,
            ';' if !quoted => break,
            ',' if !quoted => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out.iter().map(|f| f.trim().to_string()).collect()
}

/// Every value each `[Strings]` or `[Strings.<lang>]` name has, by lowercase name.
fn strings(inf: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut inside = false;
    for line in inf.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line.to_lowercase().starts_with("[strings");
        } else if let (true, Some((name, value))) = (inside, line.split_once('=')) {
            let value = fields(value).swap_remove(0);
            out.entry(name.trim().to_lowercase()).or_default().push(value);
        }
    }
    out
}

/// `key` if it is not ASCII, or a non-ASCII value of a `%name%` in it.
fn non_ascii(key: &str, strings: &BTreeMap<String, Vec<String>>) -> Option<String> {
    if !key.is_ascii() {
        return Some(key.to_string());
    }
    // Odd pieces between percent signs are names; an unknown or empty one (`%%`) is not here.
    key.split('%')
        .skip(1)
        .step_by(2)
        .filter_map(|name| strings.get(&name.to_lowercase()))
        .flatten()
        .find(|value| !value.is_ascii())
        .map(|value| format!("{key}, where a string is {value}"))
}

fn audit(infs: &[(String, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    let (mut keys, mut findings) = (0, 0);
    for (path, text) in infs {
        let strings = strings(text);
        for (i, line) in text.lines().enumerate() {
            let f = fields(line);
            let root = f[0].to_ascii_uppercase();
            if f.len() < 2 || !["HKLM", "HKCR", "HKCU", "HKU", "HKR"].contains(&root.as_str()) {
                continue;
            }
            keys += 1;
            if let Some(name) = non_ascii(&f[1], &strings) {
                findings += 1;
                out.push(format!(
                    "{path}:{}: [NON_ASCII_KEY] registry key `{name}`: the host's mkhive sorts keys by ASCII case only and the kernel by l_intl.nls, so the kernel may not find it. Use an ASCII key name and put the text in a value",
                    i + 1
                ));
            }
        }
    }
    if keys == 0 {
        out.push("media/inf:1: [NO_REFERENCE] no HK lines found: the layout or the parser changed, and this audit would pass vacuously".into());
    }
    out.push(String::new());
    out.push(format!("SUMMARY: infs={}  keys={keys}  findings={findings}", infs.len()));
    out
}

impl Rule for ScanInfRegNames {
    fn name(&self) -> &'static str {
        "scan_inf_reg_names"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SETS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let infs: Vec<(String, &str)> = c
            .sources("inf-reg-names")
            .map(|f| {
                let p = f.path.to_string_lossy().replace('\\', "/");
                let at = ["media/inf/", "boot/bootdata/"].iter().filter_map(|d| p.rfind(d)).max().unwrap_or(0);
                (p[at..].to_string(), f.text.as_str())
            })
            .collect();
        Ok(audit(&infs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(inf: &str) -> Vec<String> {
        audit(&[("media/inf/t.inf".into(), inf)]).into_iter().filter(|l| l.contains('[')).collect()
    }

    #[test]
    fn a_non_ascii_key_is_named_with_its_line() {
        let x = found("[AddReg]\nHKLM,\"SOFTWARE\\Привет\",\"a\",,\"b\"\nhkcu , Köln\n");
        assert_eq!(x.len(), 2, "{x:?}");
        assert!(x[0].starts_with("media/inf/t.inf:2: [NON_ASCII_KEY]") && x[0].contains("Привет"));
        assert!(x[1].starts_with("media/inf/t.inf:3:"));
    }

    #[test]
    fn a_string_in_a_key_counts_in_every_language() {
        let inf = "[A]\nHKLM,\"SOFTWARE\\%Name%\",,,\"x\"\n[Strings]\nName = \"Plain\"\n[Strings.0419]\nNAME = \"Имя\"\n";
        assert_eq!(found(inf).len(), 1);
        assert!(found(&inf.replace("Имя", "Other")).is_empty());
    }

    #[test]
    fn values_data_comments_and_other_lines_may_be_anything() {
        let ok = "[A]\nHKLM,\"SOFTWARE\\X\",\"имя\",,\"данные\" ; Привет\nHKR,,,,\"é\"\n; HKLM,\"Привет\"\nCopyFiles = Привет\nHKLM,\"A,B\"\"C\",\"é\"\n";
        assert!(found(ok).is_empty(), "{:?}", found(ok));
    }

    #[test]
    fn nothing_to_check_is_not_a_pass() {
        assert!(found("[Version]\n")[0].contains("[NO_REFERENCE]"));
    }
}
