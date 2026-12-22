//! An exported function with an empty body and no reason given.
//!
//! Nothing fails to build or link when a C function is translated to `{}`: its callers just get
//! nothing done. MmFreeDriverInitialization, MiFindInitializationCode, EngCreateWnd and the
//! kernel resource section's write protection all sat empty that way, found only by comparing
//! every empty Rust body with its C (2026-12). Where empty is right (the C is empty too, or the
//! hardware isn't there), say why with `EMPTY-BY-DESIGN: <reason>` in a comment above the
//! function or inside it.
//!
//! Only exported functions, and only bodies that do nothing at all: a private helper has its
//! callers beside it, and a body returning a constant is usually an honest answer.
use crate::{lexical::strip_noise, Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct EmptyExport;

fn scan(text: &str) -> Vec<(usize, String)> {
    static DEF: LazyLock<Regex> = LazyLock::new(|| {
        // Group 2 is the body: empty, or arguments discarded with `let _ = x;` or `let _ = (x, y);`.
        // `let _ = f(x);` is a call, so it is a body; `opaque_ptr(x)` is only a cast.
        Regex::new(r"\bfn\s+(\w+)\s*\([^{};]*\)\s*(?:->\s*\(\)\s*)?\{((?:let\s+_\w*\s*=\s*(?:&?\w+|(?:opaque_ptr(?:_const)?)?\([\w\s,&]*\))\s*;|\s)*)\}")
            .unwrap()
    });
    static REASON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"//.*\bEMPTY-BY-DESIGN:\s*\w").unwrap());
    let code = strip_noise(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for m in DEF.captures_iter(&code) {
        let (name, body) = (m.get(1).unwrap(), m.get(2).unwrap());
        // The unwinder's hook, which panic=abort crates define empty and never call.
        if name.as_str() == "rust_eh_personality" {
            continue;
        }
        let row = code[..name.start()].matches('\n').count();
        let end = code[..body.end()].matches('\n').count();
        let above = lines[..row]
            .iter()
            .rev()
            .take_while(|l| {
                let l = l.trim_start();
                l.starts_with("#[") || l.starts_with("//")
            })
            .count();
        let item = &lines[row - above..=end];
        let exported = item.iter().any(|l| {
            let l = l.trim_start();
            l.starts_with("#[") && (l.contains("no_mangle") || l.contains("export_name"))
        });
        if exported && !item.iter().any(|l| REASON.is_match(l)) {
            out.push((row + 1, name.as_str().to_string()));
        }
    }
    out
}

impl Rule for EmptyExport {
    fn name(&self) -> &'static str {
        "scan_empty_export"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        static HARNESS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(-difftest|-test|-tests|-harness|-fuzz|-loom)/|/tests/|/target/|^tools/")
                .unwrap()
        });
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if HARNESS.is_match(&p)
                || !(f.text.contains("no_mangle") || f.text.contains("export_name"))
            {
                continue;
            }
            for (line, name) in scan(&f.text) {
                out.push(format!(
                    "{p}:{line}: {name} is exported with an empty body, so its callers silently get nothing -- translate it, or give the reason in a comment: `EMPTY-BY-DESIGN: <reason>`"
                ));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_exports_without_a_reason_are_flagged() {
        for t in [
            "#[no_mangle]\npub unsafe extern \"system\" fn MmFree(e: P) {\n}\n",
            "#[unsafe(no_mangle)]\nfn MmFree(e: P) { let _ = e; }",
            "#[no_mangle]\nfn MmFree(e: P, n: u32) {\n    let _ = (e, n);\n}",
            "#[no_mangle]\nfn MmFree(_e: P) { let _e = opaque_ptr(_e); }",
            "#[export_name = \"MmFree\"]\nfn MmFree(e: P) {}",
            // A comment that gives no reason is not one.
            "/// Frees it.\n#[no_mangle]\nfn MmFree(\n    e: P,\n) -> () {\n    // TODO\n}",
            "// EMPTY-BY-DESIGN:\n#[no_mangle]\nfn MmFree() {}",
        ] {
            let got = scan(t);
            assert_eq!(got.len(), 1, "{t}");
            assert_eq!(got[0].1, "MmFree");
        }
    }

    #[test]
    fn reasons_private_functions_and_real_bodies_pass() {
        for t in [
            "// EMPTY-BY-DESIGN: the C is empty too\n#[no_mangle]\nfn MmFree() {}",
            "#[no_mangle]\nfn MmFree() {\n    // EMPTY-BY-DESIGN: no such hardware on arm64\n}",
            "fn mm_free() {}",
            "#[no_mangle]\nfn MmFree(e: P) { free(e) }",
            "#[no_mangle]\nfn MmSize() -> u32 { 0 }",
            "#[no_mangle]\nfn MmFree(e: P) { let _ = free(e); }",
            "#[no_mangle]\nfn MmFree() { let _status = free(table, null_mut()); }",
            "#[no_mangle]\nfn rust_eh_personality() {}",
            "extern \"C\" { fn MmFree(); }",
            // The attribute belongs to the function above.
            "#[no_mangle]\nfn a() { b() }\nfn b() {}",
        ] {
            assert!(scan(t).is_empty(), "{t}");
        }
    }
}
