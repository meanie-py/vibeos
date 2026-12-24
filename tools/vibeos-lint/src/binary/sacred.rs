use crate::binary::{executable, BinaryContext, CheckOutput};
use serde_json::json;
use std::sync::OnceLock;

/// What decides this module's findings (`BinaryContext::memo`).
fn memo_identity() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        crate::binary::rule_identity(&[("binary/sacred.rs", include_bytes!("sacred.rs"))])
    })
}

pub fn assess(text: &str, arch: &str) -> CheckOutput {
    let mut out = String::new();
    let mut failed = false;
    let primitives = if arch == "amd64" {
        vec!["KeAcquireSpinLock", "KeReleaseSpinLock"]
    } else {
        vec![
            "KfRaiseIrql",
            "KfLowerIrql",
            "KeAcquireSpinLock",
            "KeReleaseSpinLock",
        ]
    };
    for p in primitives {
        let n = text.lines().filter(|l| l.contains(p)).count();
        if n == 0 {
            out += &format!("FAIL: {p} — not found in disassembly! LLVM may have eliminated it.\n");
            failed = true
        } else {
            out += &format!("  OK: {p} — {n} references\n")
        }
    }
    if arch == "amd64" {
        let n = text.lines().filter(|l| l.contains("cr8")).count();
        if n == 0 {
            out += "FAIL: No CR8 accesses found — IRQL primitives may be eliminated\n";
            failed = true
        } else {
            out += &format!("  OK: CR8 accesses — {n} references\n")
        }
    }
    out.push('\n');
    out += if failed {
        "WARNING: Some sacred primitives missing from binary!\nCheck --emit=llvm-ir output for the affected functions.\n"
    } else {
        "All sacred primitives verified.\n"
    };
    CheckOutput::new(out, i32::from(failed))
}
fn found(
    ctx: &BinaryContext,
    identity: &str,
    obj: &str,
    pe: &std::path::Path,
) -> Result<serde_json::Value, String> {
    let params = json!({"path": pe, "tool": obj, "arch": ctx.arch});
    ctx.memo("sacred_primitives", identity, &params, || {
        let text = ctx.command(obj, &["-d".into(), pe.to_string_lossy().into()])?;
        let output = assess(&text, &ctx.arch);
        Ok(json!([output.stdout, output.returncode]))
    })
}
pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let pe = ctx.build_dir.join("ntoskrnl/ntoskrnl.exe");
    if !pe.is_file() {
        return Ok(CheckOutput::new(
            format!("ERROR: {} not found. Build first.\n", pe.display()),
            1,
        ));
    }
    let triple = match ctx.arch.as_str() {
        "amd64" => "x86_64",
        "i386" => "i686",
        "arm64" => "aarch64",
        _ => return Err("unknown arch".into()),
    };
    let name = format!("{triple}-w64-mingw32-objdump");
    let candidates = [
        name.clone(),
        "llvm-objdump".into(),
        ctx.root
            .join(".build-tools/llvm-mingw/bin")
            .join(&name)
            .to_string_lossy()
            .into(),
        ctx.objdump(),
    ];
    let obj = candidates
        .into_iter()
        .find(|s| executable(s).is_some())
        .ok_or("no objdump found for sacred primitives")?;
    // Memoized: an unchanged kernel otherwise has its whole disassembly decompressed and
    // searched on every build (0.7 s of a no-change i386 lint, 2026-12-21).
    let found = found(ctx, memo_identity(), &obj, &pe)?;
    let (stdout, returncode): (String, i32) = serde_json::from_value(found)
        .map_err(|e| format!("findings cache for sacred_primitives: {e}"))?;
    let mut output = CheckOutput::new(stdout, returncode).reading(1, vec![]);
    output.stdout = format!(
        "Checking {} ({}) with {obj}...\n\n{}",
        pe.display(),
        ctx.arch,
        output.stdout
    );
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_remembered_failure_is_reported_and_every_input_misses() {
        assert_eq!(assess("cr8\n", "amd64").returncode, 1, "a kernel without its spinlocks");
        let ok = "KeAcquireSpinLock\nKeReleaseSpinLock\ncr8\n";
        crate::binary::tests::assert_memo_misses_on_every_input(ok, "cr8\n", &|c, id, tool, p| {
            found(c, id, tool, p).unwrap()
        });
    }
    #[test]
    fn arch_coverage() {
        let text = "KeAcquireSpinLock\nKeReleaseSpinLock\ncr8\n";
        assert_eq!(assess(text, "amd64").returncode, 0);
        assert_eq!(assess(text, "arm64").returncode, 1);
        assert_eq!(
            assess("KeAcquireSpinLock\nKeReleaseSpinLock", "amd64").returncode,
            1
        );
    }
}
