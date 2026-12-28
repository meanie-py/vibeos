//! Which compile_commands file a `CMakeFiles/<target>.dir` lookup reads and declares.
//!
//! Ninja's `reactos_cargo_compile_db` edge (vibeos-build `ccdb-shards`) splits
//! compile_commands.json into per-target hash shards, each rewritten only when its bytes
//! change. Watching the whole database relinked every cell on any configure that added or
//! dropped a target (a `--winetests` switch queued 568 edges and outran a two-hour budget).
//! A shard holds every entry that mentions the target's dir, so a lookup's answer is the
//! same as from the whole database. Beside the shards, `by-target/<target>.json` holds the
//! target's entries alone. Both are declared: Ninja knows only the shards, and the cell cache
//! keys on the target's own file, which a neighbour in the shard does not change. Standalone (no crate imports) so
//! tools/test_nested_cargo_deps.py can build it into its fixture with `#[path]`.
use std::path::{Path, PathBuf};

/// The file to read for `target`, after declaring it, its shard and the shard count as
/// build-script inputs. A target without entries has no file: if its shard is empty, that
/// shard is declared and read (arm64's libcntpr, all Rust, which 15 drivers look up). The
/// whole database when the shard has others' entries, when the tree was configured before
/// the targets' files, or when the shards lag the database (Cargo run outside Ninja after a
/// reconfigure): correct, only coarser.
pub fn source_for(build_dir: &Path, target: &str) -> PathBuf {
    let db = build_dir.join("compile_commands.json");
    let dir = build_dir.join("CMakeFiles/reactos-link-ccdb");
    let count_path = dir.join("count");
    let count = std::fs::read_to_string(&count_path).ok().and_then(|c| c.trim().parse::<u64>().ok());
    let snapshot = build_dir.join("reactos-link-compile-commands.json");
    let fresh = || matches!((std::fs::read(&db), std::fs::read(&snapshot)), (Ok(a), Ok(b)) if a == b);
    match count {
        Some(n) if n > 0 && fresh() => {
            let own = dir.join(format!("by-target/{target}.json"));
            let shard = dir.join(format!("{}.json", shard_name(target, n)));
            // A shard with entries may not be declared without the target's own file: the cell
            // cache would leave it out if another lookup of the same cell named a target in it.
            // An empty one has no target that could, and changes when it gets its first.
            let read = if own.is_file() {
                own
            } else if std::fs::read(&shard).is_ok_and(|s| s.trim_ascii() == b"[]") {
                shard.clone()
            } else {
                return whole(db);
            };
            println!("cargo:rerun-if-changed={}", count_path.display());
            println!("cargo:rerun-if-changed={}", shard.display());
            println!("cargo:rerun-if-changed={}", read.display());
            read
        }
        _ => whole(db),
    }
}

fn whole(db: PathBuf) -> PathBuf {
    println!("cargo:rerun-if-changed={}", db.display());
    db
}

/// vibeos-build `ccdb_shards::shard_name`: FNV-1a 64 of the target, mod `count`, as hex.
/// Both sides test the same vectors; the two must stay equal.
pub fn shard_name(target: &str, count: u64) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in target.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:03x}", h % count)
}
