//! A cold host-jobs cache bootstraps from inside a test binary. ensure_host_jobs rebuilds
//! `.cache/host-jobs` through vibeos-build's cargo worker, which re-executes the CURRENT binary
//! with `--root R cargo-orchestrate-worker rustc ...`; in a `cargo test` binary that is libtest,
//! which refused `--root` ("Unrecognized option: 'root'") and failed every tooling run whose
//! host-jobs sources had changed. The `direct-worker` dev-dependency feature makes test
//! binaries spawn rustc directly (cargo_orchestrate::cargo_worker_command).
use std::fs;

#[test]
fn a_test_binary_bootstraps_a_cold_host_jobs_cache() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("tools/host-jobs/src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("main.rs"), "fn main() {}\n").unwrap();
    // The digest covers the repo's toolchain pin; the bootstrap rustc is whatever is on PATH.
    fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../rust-toolchain.toml"),
        root.path().join("rust-toolchain.toml"),
    )
    .unwrap();
    let built = vibeos_build::cargo_orchestrate::ensure_host_jobs(root.path())
        .unwrap_or_else(|e| panic!("cold host-jobs bootstrap failed: {e}"));
    assert!(built.is_file(), "{} was not built", built.display());
}
