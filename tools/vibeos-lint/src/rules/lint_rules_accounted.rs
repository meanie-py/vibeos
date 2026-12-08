//! lint_rules_accounted: every registered rule has a scanner control or a written reason.
//!
//! `tools/test_scanner_controls.py` holds the ledger: a `Control(name=...)` that feeds the
//! rule a fixture it must flag and one it must not, or an `UNCOVERED` entry saying why it
//! has none. That test runs only in check-tooling, so a lane could add a rule, pass `check`
//! and its own unit tests, and red the integrator's gate: smp-bringup's
//! scan_unlocked_list_pop did exactly that in batch 282 (2026-12-06), as did
//! wall_clock_test_asserts the same night. This rule makes `check` say it first.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub struct LintRulesAccounted;

const LEDGER: &str = "tools/test_scanner_controls.py";

/// Rule names the ledger accounts for: each `Control(name="x")` and each top-level key of
/// the `UNCOVERED` dict.
pub fn accounted(ledger: &str) -> Result<BTreeSet<String>, String> {
    static CONTROL: OnceLock<Regex> = OnceLock::new();
    static KEY: OnceLock<Regex> = OnceLock::new();
    // Comment lines may sit between `Control(` and `name=`.
    let control = CONTROL
        .get_or_init(|| Regex::new(r#"Control\(\s*(?:#[^\n]*\n\s*)*name="([^"]+)""#).unwrap());
    let key = KEY.get_or_init(|| Regex::new(r#"^    "([^"]+)":"#).unwrap());
    let mut names: BTreeSet<String> = control
        .captures_iter(ledger)
        .map(|c| c[1].to_owned())
        .collect();
    let start = ledger
        .find("\nUNCOVERED: dict[str, str] = {\n")
        .ok_or_else(|| format!("{LEDGER}: no `UNCOVERED: dict[str, str] = {{` block"))?;
    let body = &ledger[start..];
    let body = &body[..body
        .find("\n}\n")
        .ok_or_else(|| format!("{LEDGER}: UNCOVERED never closes"))?];
    names.extend(
        body.lines()
            .filter_map(|l| key.captures(l))
            .map(|c| c[1].to_owned()),
    );
    Ok(names)
}

impl Rule for LintRulesAccounted {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "lint_rules_accounted"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let text =
            std::fs::read_to_string(c.root.join(LEDGER)).map_err(|e| format!("{LEDGER}: {e}"))?;
        let have = accounted(&text)?;
        Ok(super::registry()
            .iter()
            .map(|r| r.name())
            .filter(|n| !have.contains(*n))
            .map(|n| {
                format!(
                    "{LEDGER}: rule `{n}` has neither a Control nor an UNCOVERED reason; add \
                     Control(name=\"{n}\", script=\"tools/vibeos-lint/src/rules/<file>.rs\", \
                     bad={{...}}, good={{...}}) to CONTROLS, or \"{n}\": \"<why not>\" to \
                     UNCOVERED (test_every_lint_is_accounted_for fails at the gate otherwise)"
                )
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::accounted;

    #[test]
    fn controls_and_uncovered_keys_are_read_and_nothing_else() {
        let ledger = "CONTROLS: list[Control] = [\n    Control(\n        name=\"a\",\n        \
                      script=\"x\",\n    ),\n    Control(name=\"b\", script=\"y\"),\n    \
                      Control(\n        # why it exists\n        # second line\n        \
                      name=\"b2\",\n    ),\n]\n\
                      \nUNCOVERED: dict[str, str] = {\n    \"c\": (\n        \"why \"\n        \
                      \"\\\"inner\\\": not a key\"\n    ),\n    \"d\": \"reason\",\n}\n\
                      \nOTHER = {\n    \"e\": 1,\n}\n";
        let got: Vec<String> = accounted(ledger).unwrap().into_iter().collect();
        assert_eq!(got, ["a", "b", "b2", "c", "d"]);
    }

    #[test]
    fn a_ledger_without_uncovered_is_an_error_not_an_empty_set() {
        assert!(accounted("Control(name=\"a\")\n").is_err());
    }
}
