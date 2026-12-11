//! Every Wine-suite before/after pair (`<m>winetest` / `<m>winetestc`) is generated from
//! tools/payloads/winetest-pairs.toml by `tools/codegen winetest-pair --all`. Twenty pairs
//! were hand-copied from one another before that, and the copies drifted silently: winhttp's
//! C half kept passing `--keep-bare` after rename_module_refs.py dropped the flag, so its
//! build.sh stopped at usage and the winhttp oracle could not be built at all. Each finding
//! is a payload file that differs from (or is missing for) its manifest entry.
//! Fix: edit the entry or the generator, then `tools/codegen winetest-pair --all`.
use crate::{Corpus, Rule};
use vibeos_codegen::payload::pair;

pub struct WinetestPairsFresh;

impl Rule for WinetestPairsFresh {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "winetest_pairs_fresh"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let pairs = pair::load(&corpus.root)?;
        Ok(pair::stale(&corpus.root, &pairs)?
            .into_iter()
            .map(|(rel, why)| {
                format!("tools/payloads/{rel}: {why} (tools/codegen winetest-pair --all)")
            })
            .collect())
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}
