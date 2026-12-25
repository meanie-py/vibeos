//! scan_mem_self_calls: no object that DEFINES memcmp/memcpy/memset/memmove may call or jump
//! to any of them. Written in Rust (crt/mem/memcmp as a libcntpr standalone object), such a
//! primitive is one LLVM lowering away from calling itself: a body using `write_bytes` or
//! `copy_nonoverlapping` becomes the llvm.memset/memcpy intrinsic, which is emitted as a call
//! to memset/memcpy, i.e. to itself, even under `#![no_builtins]` (all three arches,
//! 2026-12-18). That hangs the CPU in a silent recursion. scan_self_recursive only sees a
//! linked PE whose function STARTS with a jump to itself; this reads the unlinked object, where
//! every call to a primitive is still a relocation against its name.
//!
//! The corpus is every add_rust_object output under sdk/lib/crt (`rust-objects/*.obj`), and
//! `sdk/lib/crt/rust-objects/memcmp.rs.obj` must be among them: if the object the rule exists
//! for is missing from a built tree, the scan refuses instead of passing.
use crate::binary::{BinaryContext, CheckOutput};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PRIMITIVES: &str = r"_?(memcmp|memcpy|memset|memmove)";
const OBJECT_DIR: &str = "sdk/lib/crt/rust-objects";
const REQUIRED: &[&str] = &["memcmp.rs.obj"];

fn re(slot: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    slot.get_or_init(|| Regex::new(pattern).expect("valid scanner regex"))
}

fn bare(sym: &str) -> &str {
    sym.strip_prefix('_').unwrap_or(sym)
}

/// The primitives `disassembly` (llvm-objdump -dr of one object) defines, and each line that
/// reaches one: a relocation against its name, or a branch to its exact start.
pub fn assess(disassembly: &str) -> (Vec<String>, Vec<String>) {
    static LABEL: OnceLock<Regex> = OnceLock::new();
    static RELOC: OnceLock<Regex> = OnceLock::new();
    static BRANCH: OnceLock<Regex> = OnceLock::new();
    let label = re(&LABEL, &format!(r"^[0-9a-f]+ <{PRIMITIVES}>:$"));
    let reloc = re(&RELOC, &format!(r"IMAGE_REL_[A-Z0-9_]+\s+{PRIMITIVES}\s*$"));
    let branch = re(&BRANCH, &format!(r"^\s*[0-9a-f]+:\s.*<{PRIMITIVES}>\s*$"));
    let mut defined: Vec<String> = Vec::new();
    let mut reaches = Vec::new();
    for line in disassembly.lines() {
        let line = line.trim_end();
        if let Some(m) = label.captures(line) {
            defined.push(bare(&m[1]).to_owned());
        } else if reloc.is_match(line) || branch.is_match(line) {
            reaches.push(line.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    defined.sort();
    defined.dedup();
    (defined, reaches)
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let dir = ctx.build_dir.join(OBJECT_DIR);
    if !ctx.build_dir.is_dir() {
        return Ok(CheckOutput {
            coverage: None,
            stdout: String::new(),
            stderr: format!("scan_mem_self_calls: no such build dir: {}\n", ctx.build_dir.display()),
            returncode: 2,
        });
    }
    let mut objects: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map_err(|e| format!("cannot list {}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "obj"))
        .collect();
    objects.sort();
    let missing: Vec<&str> = REQUIRED
        .iter()
        .copied()
        .filter(|r| !objects.iter().any(|o| o.file_name().is_some_and(|n| n == *r)))
        .collect();
    if !missing.is_empty() {
        return Ok(CheckOutput {
            coverage: None,
            stdout: String::new(),
            stderr: format!(
                "scan_mem_self_calls: {} has no {} -- the object this scan guards was not built, \
                 so it cannot be judged. fix: ./vibeos-cli build --arch {}\n",
                dir.display(),
                missing.join(", "),
                ctx.arch
            ),
            returncode: 2,
        });
    }
    let mut out = String::new();
    let mut bad = 0usize;
    for obj in &objects {
        let text = objdump(ctx, obj)?;
        let (defined, reaches) = assess(&text);
        if defined.is_empty() {
            continue;
        }
        let name = obj.file_name().unwrap_or_default().to_string_lossy();
        if reaches.is_empty() {
            out += &format!("  OK: {name} defines {} and calls no mem primitive\n", defined.join(", "));
            continue;
        }
        bad += 1;
        out += &format!(
            "  FAIL: {name} defines {} and reaches a mem primitive (a silent infinite recursion once linked):\n",
            defined.join(", ")
        );
        for r in reaches {
            out += &format!("        {r}\n");
        }
    }
    if bad > 0 {
        out += "\nWrite the primitive as a plain byte loop under #![no_builtins]: no \
                core::ptr::copy*/write_bytes, slice copy/fill/==, or anything else that lowers \
                to an llvm.mem* intrinsic.\n";
    }
    Ok(CheckOutput::new(out, i32::from(bad > 0)).reading(objects.len(), vec![]))
}

fn objdump(ctx: &BinaryContext, obj: &Path) -> Result<String, String> {
    let argv = vec!["-dr".to_owned(), "--no-show-raw-insn".to_owned(), obj.to_string_lossy().into_owned()];
    ctx.command(&ctx.objdump(), &argv)
        .map_err(|e| format!("cannot disassemble {}: {e}", obj.display()))
}

#[cfg(test)]
mod tests {
    use super::assess;

    // llvm-objdump -dr of `memset` written as `core::ptr::write_bytes(d, c as u8, n)` under
    // #![no_builtins]: the intrinsic comes back as a call to memset on every arch.
    const RED_AMD64: &str = "Disassembly of section .text:\n\n0000000000000000 <memset>:\n       0:      \tjmp\t0x5 <memset+0x5>\n\t\t0000000000000001:  IMAGE_REL_AMD64_REL32\tmemset\n";
    const RED_I386: &str = "00000000 <_memset>:\n       0:      \tpushl\t%ebp\n       e:      \tcalll\t0x13 <_memset+0x13>\n\t\t\t0000000f:  IMAGE_REL_I386_REL32\t_memset\n      13:      \taddl\t$0xc, %esp\n";
    const RED_ARM64: &str = "Disassembly of section .text$memset:\n\n0000000000000000 <memset>:\n       0:      \tb\t0x0 <memset>\n\t\t0000000000000000:  IMAGE_REL_ARM64_BRANCH26\tmemset\n";
    // crt/mem/memcmp as the plain byte loop: internal branches only.
    const GREEN_AMD64: &str = "0000000000000000 <memcmp>:\n       0:      \ttestq\t%r8, %r8\n       3:      \tje\t0x27 <memcmp+0x27>\n      1d:      \tjne\t0x2a <memcmp+0x2a>\n      25:      \tjne\t0x10 <memcmp+0x10>\n      29:      \tretq\n";

    #[test]
    fn a_primitive_lowered_back_to_itself_is_caught_on_every_arch() {
        for red in [RED_AMD64, RED_I386, RED_ARM64] {
            let (defined, reaches) = assess(red);
            assert_eq!(defined, ["memset"]);
            assert!(!reaches.is_empty(), "{red}");
        }
    }

    #[test]
    fn the_byte_loop_memcmp_is_clean() {
        let (defined, reaches) = assess(GREEN_AMD64);
        assert_eq!(defined, ["memcmp"]);
        assert!(reaches.is_empty(), "{reaches:?}");
    }

    #[test]
    fn an_object_defining_no_primitive_may_call_them() {
        let text = "00000000 <fill_bytes>:\n       e:      \tcalll\t0x13 <fill_bytes+0x13>\n\t\t\t0000000f:  IMAGE_REL_I386_REL32\t_memset\n";
        let (defined, reaches) = assess(text);
        assert!(defined.is_empty());
        assert_eq!(reaches.len(), 1);
    }
}
