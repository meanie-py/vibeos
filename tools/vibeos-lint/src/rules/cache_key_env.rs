//! scan_cache_key_env: no Rust may read host-jobs' per-request marker at compile time.
//!
//! host-jobs exports `VIBEOS_HOST_MEMORY_REQUEST=<token>` to every cached compile so it
//! can find that request's rustc under the sccache SERVER (cache_memory.rs). The token is
//! unique per request. sccache leaves arbitrary environment out of its rust cache key,
//! proven 2026-12-10 (id A miss, id B hit, a hashed RUSTFLAGS control missed). But
//! a variable rustc reports as an env-dep IS hashed: one `env!`/`option_env!` of it, or a
//! build script's `rerun-if-env-changed`, would make every request a cache miss, and
//! the fleet's whole sccache cache would go cold. Nothing reads it today; this keeps it that way.
use crate::{Corpus, Rule, SourceSet};
pub struct CacheKeyEnv;
static INPUTS: &[SourceSet] = &[SourceSet::tree("cache_key_env", &["sdk/lib/rust", "tools"], &["rs"], &[])
    .with_pruning(&["target", ".git", ".cache", ".build-tools", "build-*", ".responses"])
    .with_inputs()];
/// The markers whose value differs per request. Spelled in pieces so this file's own text
/// is not a finding.
const MARKERS: &[&str] = &[concat!("VIBEOS_HOST_", "MEMORY_REQUEST")];

pub fn findings(path: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for marker in MARKERS {
        let m = regex::escape(marker);
        let read = crate::regexes::cached(&format!(
            r#"\b(?:option_)?env!\s*\(\s*"{m}"|rerun-if-env-changed\s*=\s*{m}\b"#
        ))
        .unwrap();
        for (i, line) in text.lines().enumerate() {
            if read.is_match(line) {
                out.push(format!(
                    "{path}:{}: [CACHE_KEY_ENV] {} — reads {marker}, which differs per request: \
                     sccache would hash it and every compile would miss",
                    i + 1,
                    line.trim()
                ));
            }
        }
    }
    out
}

impl Rule for CacheKeyEnv {
    fn name(&self) -> &'static str {
        "scan_cache_key_env"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        Ok(c.sources("cache_key_env")
            .flat_map(|f| findings(&f.path.display().to_string(), &f.text))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::findings;
    const M: &str = concat!("VIBEOS_HOST_", "MEMORY_REQUEST");

    #[test]
    fn compile_time_reads_of_the_request_marker_are_flagged() {
        for bad in [
            format!(r#"const T: &str = env!("{M}");"#),
            format!(r#"let t = option_env!( "{M}" );"#),
            format!(r#"println!("cargo:rerun-if-env-changed={M}");"#),
        ] {
            assert_eq!(findings("x.rs", &bad).len(), 1, "{bad}");
        }
    }

    #[test]
    fn runtime_reads_and_other_names_are_not() {
        for good in [
            format!(r#"std::env::var("{M}")"#),
            format!(r#"cmd.env("{M}", &token);"#),
            format!(r#"env!("{M}_OTHER")"#),
            r#"env!("CARGO_PKG_NAME")"#.to_string(),
        ] {
            assert!(findings("x.rs", &good).is_empty(), "{good}");
        }
    }
}
