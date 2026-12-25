//! smoke_markers_pinned: the smoke verdict still requires the whole boot chain.
//!
//! Smoke is the north star only while its markers prove the full chain (kernel, SMSS, csrss,
//! winlogon, explorer, a drawn shell). Lowering a marker turns a regression green, and the
//! markers moved from tests/qemu/test_smoke.py into vibeos-test's config.rs, where a weakening
//! edit reads as a routine Rust change. This rule pins them. If the boot chain genuinely
//! changes, change PINNED here in the same commit and say why in the message.
use crate::{Corpus, Rule};

pub struct SmokeMarkersPinned;

const CONFIG: &str = "tools/vibeos-test/src/config.rs";
const VM: &str = "tools/vibeos-test/src/vm.rs";

/// Every arch's required milestones must include these.
pub const PINNED: &[&str] = &[
    "[SMSS] _main entered",
    "[CSRSS] _main entered",
    "[WINLOGON] WinMain entered",
    "[EXPLORER] _tWinMain entered",
    "shell ready",
];
/// The boot marker the run waits for.
pub const BOOT_MARKER: &str = "[EXPLORER] _tWinMain entered";

/// The string literals of each `vec![...]` inside `required_milestones: ...`, one Vec per arch
/// branch.
pub fn milestone_lists(config: &str) -> Result<Vec<Vec<String>>, String> {
    let start = config.find("required_milestones:").ok_or_else(|| {
        format!("{CONFIG}: no `required_milestones:` field (the smoke config moved?)")
    })?;
    let body = &config[start..];
    let end = body
        .find("},\n    };")
        .or_else(|| body.find("};"))
        .unwrap_or(body.len());
    let body = &body[..end];
    let lists: Vec<Vec<String>> = body
        .split("vec![")
        .skip(1)
        .map(|chunk| {
            // The vec closes on a line that is just `]`; the markers themselves contain `]`.
            let close = chunk.lines().position(|l| l.trim_start().starts_with(']'));
            let chunk: String = chunk
                .lines()
                .take(close.unwrap_or(usize::MAX))
                .collect::<Vec<_>>()
                .join("\n");
            let chunk = chunk.as_str();
            literals(chunk)
        })
        .collect();
    if lists.is_empty() {
        return Err(format!(
            "{CONFIG}: `required_milestones` holds no vec![...] lists"
        ));
    }
    Ok(lists)
}

fn literals(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(a) = rest.find('"') {
        let after = &rest[a + 1..];
        let Some(b) = after.find('"') else { break };
        out.push(after[..b].to_owned());
        rest = &after[b + 1..];
    }
    out
}

pub fn check(config: &str, vm: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (i, list) in milestone_lists(config)?.iter().enumerate() {
        for m in PINNED {
            if !list.iter().any(|l| l == m) {
                out.push(format!(
                    "{CONFIG}: required_milestones list #{} no longer requires {m:?} (smoke must prove the whole boot chain; fix the OS, not the marker)",
                    i + 1
                ));
            }
        }
    }
    let marker_fn = vm
        .find("fn default_marker()")
        .ok_or_else(|| format!("{VM}: no `fn default_marker()` (the smoke config moved?)"))?;
    let body = &vm[marker_fn
        ..vm[marker_fn..]
            .find('}')
            .map_or(vm.len(), |e| marker_fn + e)];
    if literals(body).first().map(String::as_str) != Some(BOOT_MARKER) {
        out.push(format!(
            "{VM}: default_marker() no longer returns {BOOT_MARKER:?}"
        ));
    }
    Ok(out)
}

impl Rule for SmokeMarkersPinned {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "smoke_markers_pinned"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let read =
            |p: &str| std::fs::read_to_string(c.root.join(p)).map_err(|e| format!("{p}: {e}"));
        check(&read(CONFIG)?, &read(VM)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VM_OK: &str =
        "fn default_marker() -> String {\n    \"[EXPLORER] _tWinMain entered\".into()\n}\n";
    fn config(arm_extra: &str, x86: &[&str]) -> String {
        let x86: String = x86
            .iter()
            .map(|m| format!("                \"{m}\".into(),\n"))
            .collect();
        format!(
            "        required_milestones: if arm {{\n            vec![\n                \"[KERNEL] KiSystemStartup entered\".into(),\n{arm_extra}{all}            ]\n        }} else {{\n            vec![\n{x86}            ]\n        }},\n    }};\n",
            all = PINNED.iter().map(|m| format!("                \"{m}\".into(),\n")).collect::<String>()
        )
    }

    #[test]
    fn the_real_config_passes() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
        assert_eq!(
            check(&read(CONFIG), &read(VM)).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_dropped_or_lowered_marker_is_flagged() {
        assert!(check(&config("", PINNED), VM_OK).unwrap().is_empty());
        let lowered: Vec<&str> = PINNED
            .iter()
            .copied()
            .filter(|m| *m != "shell ready")
            .collect();
        let hits = check(&config("", &lowered), VM_OK).unwrap();
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].contains("list #2") && hits[0].contains("shell ready"));
        let vm = VM_OK.replace("[EXPLORER] _tWinMain entered", "ksecdd.sys");
        assert_eq!(check(&config("", PINNED), &vm).unwrap().len(), 1);
    }

    #[test]
    fn a_moved_config_is_an_error_not_a_pass() {
        assert!(check("struct X;", VM_OK).is_err());
        assert!(check(&config("", PINNED), "fn other() {}").is_err());
    }
}
