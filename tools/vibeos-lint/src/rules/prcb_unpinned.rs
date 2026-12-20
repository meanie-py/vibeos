//! A `KeGetCurrentPrcb()` with no stated reason the thread cannot migrate before it uses the
//! pointer. Below DISPATCH_LEVEL with interrupts on, a thread can be preempted between fetching
//! the PRCB and touching a field, and then reads or writes the CPU it LEFT (Windows does these
//! reads in one gs-relative load). `KeIsExecutingDpc` read another CPU's `DpcRoutineActive` that
//! way and KeStackAttachProcess bugchecked 0x5 (amd64 -smp 2). Pinned code takes the PRCB from
//! an accessor that proves or checks the pin: `cpu::pinned_prcb()`, `IrqlGuard::prcb()`,
//! `RunToken<Dispatch|Interrupt>::prcb()` or `RunToken::with_current_cpu`. The raw call needs
//! `// PRCB: stale-ok <why>` or `// PRCB: boot <why>` on its line or within the three above. A
//! comment claiming "pinned" is rejected: nothing checks it, and the next translation copies it.
//!
//! The second shape is a raw PCR fetch (`gs:[0x18]`, `fs:[0x1C]`, `mrs x, tpidr_el1`) outside
//! ntkrnl-sys: a private copy of the accessor, which the name match above cannot see. iomgr had one,
//! and a migrated thread added to another process's I/O counters through it. The arm64 ones are
//! tagged PCR_FETCH_ARM64: arm64 does not preempt kernel code, so they are latent, and their baseline
//! rows are the list to clear before it does.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;
pub struct PrcbUnpinned;
const WINDOW: usize = 3;
static SOURCES: &[SourceSet] = &[SourceSet::tree(
    "kernel-asm",
    &["ntoskrnl", "hal"],
    &["S"],
    &[],
)];
static REASON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"// PRCB: (stale-ok|boot)\b\W*\w").unwrap());
fn has_reason(lines: &[&str], i: usize) -> bool {
    lines[i.saturating_sub(WINDOW)..=i]
        .iter()
        .any(|l| REASON.is_match(l))
}
/// (line, is_arm64) for each raw PCR fetch. `msr tpidr_el1` installs the PCR and is not one.
fn scan_fetch(text: &str) -> Vec<(usize, bool)> {
    static X86: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(gs:\[?0x(18|20)|fs:\[?0x(1c|20))\b").unwrap());
    static ARM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bmrs\s[^,]*,\s*tpidr_el1\b").unwrap());
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for (i, line) in lines.iter().enumerate() {
        let code = line.split_once("//").map_or(*line, |x| x.0);
        if code.trim_start().starts_with(['*', ';']) || code.trim_start().starts_with("/*") {
            continue;
        }
        let arm = ARM.is_match(code);
        if (arm || X86.is_match(code)) && !has_reason(&lines, i) {
            out.push((i + 1, arm));
        }
    }
    out
}
fn scan_text(text: &str) -> Vec<usize> {
    static CALL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bKeGetCurrentPrcb\s*\(\s*\)").unwrap());
    static DECL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bfn\s+KeGetCurrentPrcb\b").unwrap());
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for (i, line) in lines.iter().enumerate() {
        let code = line.split_once("//").map_or(*line, |x| x.0);
        if !CALL.is_match(code) || DECL.is_match(code) {
            continue;
        }
        if !has_reason(&lines, i) {
            out.push(i + 1);
        }
    }
    out
}
impl Rule for PrcbUnpinned {
    fn name(&self) -> &'static str {
        "scan_prcb_unpinned"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SOURCES
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files().chain(c.sources("kernel-asm")) {
            let p = f.path.to_string_lossy();
            if !p.contains("/target/") && !p.contains("ntkrnl-sys/src/inline/") {
                for (n, arm) in scan_fetch(&f.text) {
                    let (tag, why) = if arm {
                        ("PCR_FETCH_ARM64", "latent until arm64 preempts kernel code")
                    } else {
                        ("PCR_FETCH", "a private copy of the PCR accessor")
                    };
                    out.push(format!("{}:{}: [{tag}] raw PCR fetch, {why} -- use KeGetCurrentThread / cpu::pinned_prcb, or one segment-relative load of the field", f.path.display(), n));
                }
            }
            // The accessors live here; everything else goes through them.
            if p.contains("/target/") || p.ends_with("ntkrnl-sys/src/cpu.rs") {
                continue;
            }
            for n in scan_text(&f.text) {
                out.push(format!("{}:{}: [PRCB_UNPINNED] raw KeGetCurrentPrcb() -- use cpu::pinned_prcb() if already pinned, or raise (IrqlGuard::raise_to_dpc) and take guard.prcb(); `// PRCB: stale-ok <why>` / `// PRCB: boot <why>` only where that is true", f.path.display(), n));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bare_read_fires() {
        assert_eq!(
            scan_text("fn f() -> u8 {\n    (*KeGetCurrentPrcb()).DpcRoutineActive\n}\n"),
            vec![2]
        );
    }
    #[test]
    fn stale_or_boot_reason_passes() {
        assert!(
            scan_text("// PRCB: boot, AP not scheduling yet\nlet p = KeGetCurrentPrcb();\n")
                .is_empty()
        );
        assert!(
            scan_text("let p = KeGetCurrentPrcb(); // PRCB: stale-ok, statistic only\n").is_empty()
        );
    }
    #[test]
    fn pinned_claim_or_empty_reason_fires() {
        assert_eq!(
            scan_text("let p = KeGetCurrentPrcb(); // PRCB: dispatcher lock held\n"),
            vec![1]
        );
        assert_eq!(
            scan_text("let p = KeGetCurrentPrcb(); // PRCB: stale-ok\n"),
            vec![1]
        );
    }
    #[test]
    fn reason_too_far_fires() {
        assert_eq!(
            scan_text("// PRCB: boot x\n\n\n\nlet p = KeGetCurrentPrcb();\n"),
            vec![5]
        );
    }
    #[test]
    fn accessors_pass() {
        assert!(scan_text("let p = pinned_prcb();\nlet q = guard.prcb();\n").is_empty());
    }
    #[test]
    fn declarations_and_comments_skip() {
        assert!(
            scan_text("fn KeGetCurrentPrcb() -> PKPRCB;\n// was (*KeGetCurrentPrcb()).X\n")
                .is_empty()
        );
    }
    #[test]
    fn raw_fetches_fire() {
        assert_eq!(
            scan_fetch("asm!(\"mov {}, gs:[0x18]\");\n\"mov eax, fs:[0x1C]\",\n"),
            vec![(1, false), (2, false)]
        );
        assert_eq!(scan_fetch("    mrs x20, tpidr_el1\n"), vec![(1, true)]);
        assert_eq!(
            scan_fetch("asm!(\"mrs {}, tpidr_el1\", out(reg) p)\n"),
            vec![(1, true)]
        );
    }
    #[test]
    fn field_loads_installs_and_comments_skip() {
        assert!(
            scan_fetch("\"mov {}, gs:[0x188]\"\nmov eax, fs:[0x124]\nmsr tpidr_el1, x0\n")
                .is_empty()
        );
        assert!(scan_fetch(
            " * mrs x2, tpidr_el1\n// gs:[0x18]\nmrs x1, tpidr_el1 // PRCB: boot, one CPU\n"
        )
        .is_empty());
    }
}
