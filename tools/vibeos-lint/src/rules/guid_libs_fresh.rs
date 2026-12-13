//! The GUID data crates (sdk/lib/rust/<lib>-rust, and the kernel's guids-rust) are GENERATED
//! from the C `<lib>_c` reference archives by `tools/codegen guid-lib`. Hand-kept GUID tables
//! drifted three ways before this existed: a copy-pasted IID in ctffunc_g.c, two strmiids IIDs
//! holding a property set's and a predecessor interface's values, and a kernel GUID upstream
//! added that the hand port never got. Each finding is a crate whose committed defs.rs is not
//! what the configured build-<arch> archives generate, or an archive that is missing (cannot
//! judge: a finding, not a skip, as in generated_manifests_fresh; the `<lib>` targets depend
//! on their `_c`, so any build that links a consumer has them).
//! A STALE archive (older than its objects, an object older than its recorded headers) is
//! "cannot judge" too, never "stale, regenerate": `check` only reconfigures, and in 347 an
//! archive from the previous master made this report a defs.rs whose regeneration would have
//! deleted 7 IIDs the branch's headers define. Freshness: `vibeos_codegen::guidlib::stale_reason`.
//! Fix: `tools/codegen guid-lib --all --write`, only once every archive is current.
use crate::{Corpus, Rule};

pub struct GuidLibsFresh;

impl Rule for GuidLibsFresh {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "guid_libs_fresh"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let arches: Vec<&str> = ["i386", "amd64", "arm64"]
            .into_iter()
            .filter(|a| corpus.root.join(format!("build-{a}/build.ninja")).is_file())
            .collect();
        if arches.is_empty() {
            return Ok(vec![]);
        }
        Ok(vibeos_codegen::guidlib::drift(&corpus.root, &arches))
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}
