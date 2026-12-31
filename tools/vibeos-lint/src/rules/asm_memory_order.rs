//! Inline asm that changes interrupts, IRQL, page tables or descriptor tables, or that is a barrier or a
//! wait, and tells the compiler that it has nothing to do with memory.
//!
//! `options(nomem)` allows the compiler to move loads and stores across the asm, and `readonly` allows it
//! to keep values it has already loaded. For arithmetic that is the point. For `cli` it lets a store that
//! the interrupt handler must not see half done move out of the protected stretch, for `mov cr3` a store
//! into a page table end up behind the load that uses it, and a `dsb` holds back nothing that the compiler
//! has already moved. Nothing fails in the source; it depends on what the optimizer does that day.
//!
//! So these must carry neither `nomem` nor `readonly` nor `pure`:
//! - x86: cli, sti, popf, mov to cr0/cr3/cr4/cr8, lgdt, lidt, lldt, ltr, invlpg, invpcid, (wb)invd,
//!   wrmsr (an x2APIC write sends an interrupt), xsetbv, swapgs, the fences, hlt (memory changes meanwhile)
//! - arm64: msr to daif, ttbr, tcr, mair, sctlr, vbar, cpacr and the GIC's registers, or to one whose name a
//!   macro fills in; tlbi, dc, ic, at; dsb, dmb, isb; wfi, wfe, sev
//!
//! A plain read may keep `nomem`, but reading the interrupt state (daif, cr8, the flags) must not be `pure`:
//! the compiler may then reuse an earlier read, from before the change.
//!
//! Not judged yet: port input and output, which have the same problem with a device's memory.
use crate::{twins, Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct AsmMemoryOrder;

macro_rules! re {
    ($name:ident, $text:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap());
    };
}
re!(ASM, r"\basm!\s*([(\[{])");
re!(OPTIONS, r"\boptions\s*\(([^)]*)\)");
re!(ORDERED, r"(?x)^(?:
    (?:cli|sti|popf[dq]?|hlt|l[gil]dt|ltr|invlpg[ab]?|invpcid|(?:wb(?:no)?)?invd|wrmsr(?:ns)?|xsetbv|swapgs|[mls]fence)\b
  | mov[lq]?\s+ (?: cr[0348]\b | [^,]*,\s*%cr[0348]\b )
  | msr\s+ (?: (?:daif|ttbr|tcr|mair|sctlr|vbar|cpacr|icc_)\w* | s3_\d_c12_\w+ | s3_0_c4_c6_0 | \$ )
  | (?:tlbi|dc|ic|at|dsb|dmb|isb|wfi|wfe|sevl?)\b )");
re!(STATE, r"^(?:pushf[dq]?\b|mrs\s+[^,]+,\s*daif\b|mov[lq]?\s+(?:[^,]+,\s*cr8\b|%cr8\b))");

/// The instructions of an `asm!(..)`, lower case, one each. What a `concat!` takes from a macro is `$`.
fn instructions(inner: &str) -> Vec<String> {
    let b = inner.as_bytes();
    let (mut out, mut i, mut join) = (vec![String::new()], 0, None::<usize>);
    let mut depth = 0usize;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => i = inner[i..].find('\n').map_or(b.len(), |n| i + n),
            b'/' if b.get(i + 1) == Some(&b'*') => i = inner[i..].find("*/").map_or(b.len(), |n| i + n + 1),
            b'"' => {
                let hashes = inner[..i].len() - inner[..i].trim_end_matches('#').len();
                let raw = inner[..i - hashes].ends_with('r');
                let start = i + 1;
                i = start;
                while i < b.len() {
                    if b[i] == b'\\' && !raw {
                        i += 1;
                    } else if b[i] == b'"' && inner[i + 1..].starts_with(&"#".repeat(if raw { hashes } else { 0 })) {
                        break;
                    }
                    i += 1;
                }
                let text = &inner[start..i.min(b.len())];
                out.last_mut().unwrap().push_str(&if raw { text.to_owned() } else { text.replace("\\n", "\n").replace("\\t", " ") });
                if join.is_none() {
                    out.push(String::new());
                }
            }
            b'(' | b'[' | b'{' => {
                if inner[..i].trim_end().ends_with("concat!") {
                    join = Some(depth);
                }
                depth += 1;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if join == Some(depth) {
                    join = None;
                    out.push(String::new());
                }
            }
            b'$' if join.is_some() => out.last_mut().unwrap().push('$'),
            _ => {}
        }
        i += 1;
    }
    out.iter()
        .flat_map(|t| t.split(['\n', ';']))
        .map(|l| l.split("//").next().unwrap_or("").trim().to_lowercase())
        // `2: cli`: the label is not the instruction.
        .map(|l| l.split_once(':').filter(|(a, _)| a.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')).map_or(l.clone(), |(_, r)| r.trim().to_owned()))
        .filter(|l| !l.is_empty())
        .collect()
}

fn findings(path: &str, raw: &str) -> Vec<String> {
    if !raw.contains("asm!") {
        return vec![];
    }
    let blank = twins::blank_rust(raw);
    let mut out = vec![];
    for m in ASM.captures_iter(&blank) {
        let open = m.get(1).unwrap().start();
        let close = match m[1].as_bytes()[0] {
            b'{' => b'}',
            b'[' => b']',
            _ => b')',
        };
        let (mut depth, mut end) = (0usize, blank.len());
        for (i, c) in blank.bytes().enumerate().skip(open) {
            if c == m[1].as_bytes()[0] {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    end = i;
                    break;
                }
            }
        }
        let options: Vec<&str> =
            OPTIONS.captures_iter(&blank[open..end]).flat_map(|o| o.get(1).unwrap().as_str().split(',')).map(str::trim).collect();
        let has = |o: &str| options.contains(&o);
        let Some(claim) = ["nomem", "readonly", "pure"].into_iter().find(|o| has(o)) else { continue };
        let list = instructions(&raw[open + 1..end]);
        let hit = list.iter().find(|i| ORDERED.is_match(i)).map(|i| (i, claim));
        let hit = hit.or_else(|| list.iter().find(|i| has("pure") && STATE.is_match(i)).map(|i| (i, "pure")));
        if let Some((instruction, option)) = hit {
            let line = raw[..m.get(0).unwrap().start()].matches('\n').count() + 1;
            let words = instruction.split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(format!("{path}:{line}: asm-memory-order `{words}` with options({option}): the compiler may move memory accesses across it"));
        }
    }
    out
}

impl Rule for AsmMemoryOrder {
    fn name(&self) -> &'static str {
        "scan_asm_memory_order"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let ours = |p: &str| p.contains("/target/") || p.starts_with("tools/vibeos-lint/");
        Ok(c.rust_files()
            .filter(|f| !ours(&f.path.to_string_lossy()))
            .flat_map(|f| findings(&f.path.display().to_string(), &f.text))
            .collect())
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(code: &str) -> usize {
        findings("a.rs", code).len()
    }
    #[test]
    fn what_orders_memory_must_not_deny_it() {
        for i in [
            "cli", "sti", "push {}; popfq", "mov cr3, {}", "mov cr8, {0}", "MOV CR0, {}", "mov {}, %cr3", "lidt [{}]", "ltr {0:x}", "wrmsr", "hlt",
            "sti; hlt", "sti\\nhlt", "mfence", "2: cli", "msr daifset, #2", "msr daif, {0}", "msr ttbr0_el1, {}", "msr S3_0_C12_C12_1, {}", "tlbi vmalle1is",
            "dsb ish", "isb", "wfi", "wfe", "dc cvau, {}",
        ] {
            assert_eq!(n(&format!("core::arch::asm!(\"{i}\", in(reg) x, options(nomem, nostack));")), 1, "{i}");
            assert_eq!(n(&format!("asm!(\"{i}\", options(nostack, readonly))")), 1, "{i}");
            assert_eq!(n(&format!("asm!(\"{i}\", options(nostack, preserves_flags))")), 0, "{i}");
        }
        assert_eq!(n("asm!(\"nop\",\n \"cli\", // why\n options(nomem))"), 1);
        assert_eq!(n("asm!(r#\"cli\"#, options(nomem))"), 1);
        assert_eq!(n("asm!(\"cli\", options(nostack), options(nomem))"), 1);
    }
    #[test]
    fn a_read_may_deny_it_but_not_be_pure_for_the_interrupt_state() {
        for i in ["mov {}, cr3", "mov {}, cr8", "mrs {}, daif", "mrs {}, ttbr0_el1", "pushfq; pop {}", "rdmsr", "pause", "in al, dx", "mov {}, gs:[0x30]", "msr fpcr, {}"] {
            assert_eq!(n(&format!("asm!(\"{i}\", out(reg) x, options(nomem, nostack));")), 0, "{i}");
        }
        for (i, want) in [("mov {}, cr8", 1), ("mrs {}, daif", 1), ("pushfq; pop {}", 1), ("mov {}, cr3", 0), ("sqrtsd {}, {}", 0)] {
            assert_eq!(n(&format!("asm!(\"{i}\", out(reg) x, options(pure, nomem, nostack));")), want, "{i}");
        }
    }
    #[test]
    fn a_register_from_a_macro_counts_and_text_does_not() {
        let m = |i: &str| format!("macro_rules! w {{ ($reg:literal, $v:expr) => {{ core::arch::asm!(concat!({i}), in(reg) $v as u64, options(nomem)) }}; }}");
        assert_eq!(n(&m("\"msr \", $reg, \", {0}\"")), 1);
        assert_eq!(n(&m("\"mrs {0}, \", $reg")), 0);
        assert_eq!(n("// asm!(\"cli\", options(nomem))\nlet s = \"asm!(cli, options(nomem))\";"), 0);
        assert_eq!(n("asm!(\"nop\", /* \"cli\" */ options(nomem)); asm!(\"cli\"); f(\"sti\");"), 0);
        assert_eq!(findings("a.rs", "\n\nasm!(\"cli\", options(nomem))")[0].split(": ").next(), Some("a.rs:3"));
    }
}
