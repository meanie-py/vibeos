//! A function named like a kernel lock primitive that takes or releases nothing.
//!
//! hal pcibus.rs defined its own empty `KeAcquireSpinLockAtDpcLevel` ("UP, so raising IRQL is
//! enough"). It shadowed the real one, so halmp.dll never took HalpPCIConfigLock and two CPUs could
//! interleave one PCI config access. Nothing failed to build or link. The uniprocessor twin of a
//! cfg-split primitive passes (`not(feature = "smp")`, `feature = "minihal"`), and so do test models.
use crate::{lexical::strip_noise, Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct EmptyLockPrimitive;

fn scan(text: &str) -> Vec<(usize, String)> {
    static DEF: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\bfn\s+((?:Ke|Kef|Kf|Kx|Ki|Ex|Exf|Exp|Io|Mi|FsRtl)\w*(?:Acquire|Release)\w*(?:Lock|Mutex|Resource)\w*)\s*\([^)]*\)\s*(?:->\s*[^{;]+?)?\s*\{").unwrap()
    });
    // What an empty body may still hold: discarded arguments, a fence, a constant or the IRQL.
    static EMPTY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:let\s+_\w*\s*=[^;]*;|[\w:]*compiler_fence\([^;]*\);|\s)*(?:return\s+)?(?:KeGetCurrentIrql\(\)|\d+(?:u8|i32|u32)?|TRUE|true|\w*::?\s*default\(\)|\(\))?;?$").unwrap()
    });
    static UP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"not\(\s*feature\s*=\s*"smp"\s*\)|cfg\(\s*feature\s*=\s*"minihal"\s*\)"#).unwrap()
    });
    let code = strip_noise(text);
    let mut out = vec![];
    for m in DEF.captures_iter(&code) {
        let (all, name) = (m.get(0).unwrap(), m.get(1).unwrap());
        let (mut depth, mut end) = (1usize, all.end());
        for b in code.as_bytes()[all.end()..].iter() {
            match b {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            end += 1;
        }
        let Some(body) = code.get(all.end()..end) else { continue };
        if !EMPTY.is_match(body.trim()) {
            continue;
        }
        // Attributes sit directly above, so read the original text (cfg strings are blanked in code).
        let row = code[..name.start()].matches('\n').count();
        let lines: Vec<&str> = text.lines().collect();
        let attrs: Vec<&str> = lines[..row]
            .iter()
            .rev()
            .take_while(|l| l.trim_start().starts_with("#[") || l.trim_start().starts_with("//"))
            .copied()
            .collect();
        if !attrs.iter().any(|l| l.trim_start().starts_with("#[") && UP.is_match(l)) {
            out.push((row + 1, name.as_str().to_string()));
        }
    }
    out
}

impl Rule for EmptyLockPrimitive {
    fn name(&self) -> &'static str {
        "scan_empty_lock_primitive"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/") || p.starts_with("tools/") || p.contains("kernel-safety-loom/") {
                continue;
            }
            if !(f.text.contains("Acquire") || f.text.contains("Release")) {
                continue;
            }
            for (line, name) in scan(&f.text) {
                out.push(format!(
                    "{}:{line}: {name} has an empty body, so callers hold no lock on SMP -- call the real primitive, or cfg-split it and gate the empty one on not(feature = \"smp\")",
                    f.path.display()
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_fence_only_bodies_are_flagged() {
        for body in ["", "// no-op", "let _ = l;", "KeGetCurrentIrql()", "compiler_fence(Ordering::SeqCst);", "0"] {
            let t = format!("unsafe fn KeAcquireSpinLockAtDpcLevel(l: *mut usize) -> u8 {{\n{body}\n}}\n");
            assert_eq!(scan(&t), vec![(1, "KeAcquireSpinLockAtDpcLevel".into())], "{body}");
        }
        assert_eq!(scan("#[inline(always)]\nfn KeReleaseSpinLock(l: P, i: KIRQL) {}").len(), 1);
    }

    #[test]
    fn real_bodies_declarations_and_uniprocessor_twins_pass() {
        for t in [
            "fn KeAcquireSpinLock(l: P) { KxAcquireSpinLock(l) }",
            "fn KeReleaseSpinLock(l: P, i: KIRQL) { if i < 2 { KfLowerIrql(i); } }",
            "extern \"C\" { fn KeAcquireSpinLock(l: P); }",
            "#[cfg(not(feature = \"smp\"))]\n#[inline]\nfn KiAcquirePrcbLock(p: P) {}",
            "#[cfg(feature = \"minihal\")]\n#[unsafe(no_mangle)]\nfn KefAcquireSpinLockAtDpcLevel(p: P) {}",
            "// fn KeAcquireSpinLock(l: P) {}",
            "fn HalAcquireDisplayOwnership(r: P) {}",
        ] {
            assert!(scan(t).is_empty(), "{t}");
        }
    }
}
