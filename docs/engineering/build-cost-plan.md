# Build-cost plan (lint-rs, 2026-12-19)

## Where the hours go

660 green full builds, started 2026-12-16 14:19 to 12-19 20:41. **Build-hours are each build's duration added up, not clock time.**
In total 416.4 build-hours ran in 59.4 clock hours, so about 7 builds were running at once on average.

| Build | Runs | Summed build-hours | Median per build |
|---|---:|---:|---:|
| Relinks most cells (600+) | 186 | 263.6 | 43 min |
| First build (1,000+ edges) | 37 | 77.4 | 107 min |
| Some cells (50-599) | 103 | 45.8 | 17 min |
| Few cells (<50) | 334 | 29.6 | 3 min |

**Waiting and CPU are known for only some of these builds**, so neither may be scaled up to the 416.4:

| Measured on | Builds | Build-hours | Result |
|---|---:|---:|---|
| Queue wait, all kinds (the field is new) | 48 | 32.5 | 21.2 h waiting (65%) |
| ... relinks most cells | 15 | 10.6 | 4.6 h waiting (44%) |
| ... first build | 5 | 19.5 | 15.9 h waiting (81%) |
| CPU, all kinds (broker log, from 12-19 09:51) | 74 | 70.0 | 50.0 CPU-hours |
| ... relinks most cells | 38 | 50.8 | 42.2 CPU-hours |
| ... first build | 3 | 10.2 | 4.5 CPU-hours |

Queue wait is the share of a build's own jobs waiting in the broker, added up over its ninja stage. CPU is user + system time of the jobs the
broker ran. It is a lower bound: compiles inside the sccache server and steps outside the broker are missing. The broker's log rotates after about
half a day, so a before/after comparison must be taken the same day. Method: `~/vibeos-rust-staging/build-cost.py --from ... --until ...`.

Inside a cell (504 cells with step timings, mostly i386, from cell-fanout's build under load): 6.5 s running and 64 s queued on average.
Running time: build script 34%, cargo 20%, rustc 16%, artifact store 15%, C compiles 8%, nested cargo 4%, linker 1.8%.
Steps come from process names sampled every 100 ms, so a linker the sampler does not recognise counts as rustc: the link is at most 18%.

## Order

1. **Land cell-fanout** (built, in its final checks): most-cells rebuilds caused by adding a crate or by a test-only tooling edit stop. How much of the 263.6 summed build-hours that removes is unknown; re-measure after it lands.
2. **Seeded build dirs** (next).
3. **Whole-cell cache hits**, only if most-cells rebuilds are still large after 1 and 2.
4. Build-script time (34% of a cell): find out what it does. Not started.
5. Slot reclaiming, below. Not needed now.

## Seeded build dirs: `vibeos-cli build --seed`

**Estimate.** Cloning one arch's build dir and cargo targets took 41 s under load (81,757 files, about 15 GiB apparent, 0.3 GiB less free space
afterwards with other lanes writing). An unchanged i386 build took 4 min. So a new lane with no changes should take about 5 minutes, not 107.
That is a projection: no seeded build has been run. Re-seeding after a merge of master could also replace many of the 43-minute rebuilds.

**Publishing.** A green full gate on a clean tree publishes a read-only snapshot per arch: the build dir, that arch's directories under
`sdk/lib/rust/target`, the store identity stamp, the commit and the toolchain and CMake identity. Lanes clone the snapshot, never a live tree. That keeps
the rule against reading another worktree's outputs and needs no hold on a running build. Keep one per arch. A snapshot pins old blocks
as the live tree moves on: at worst its full apparent size, about 15 GiB for i386.

**Timestamps.** `docs/engineering/disk-optimization.md` forbids seeding because copied mtimes can make outputs of another commit look current. So:
- Clone with timestamps kept, so `.ninja_log`, `.ninja_deps` and cargo's fingerprints stay consistent.
- A source whose content equals the seed commit's blob gets one fixed old date. "Just before the seed's build started" is not old enough: in an
  incrementally built tree 6,033 of 15,486 outputs were older than the build then running, the oldest by 10 days, and all would look stale.
- Every other file keeps "now": changed since the seed, dirty or untracked. Compare content, not only `git diff` between commits.
- Generated files in the source tree are never given the old date. Of the first 4,000 ignored files outside `.cache`, the cargo targets and the build dirs,
  the i386 graph names `.build-tools/llvm-mingw` (toolchain, covered by the identity) and two Python caches. Finish that scan before relying on it.

**Refuse**, with the reason, when: the snapshot's commit is not an ancestor of HEAD; the toolchain, CMake options, storage shards or store schema differ;
the destination exists; or the filesystem cannot reflink (a full copy would write about 15 GiB).

**Proof, before any lane uses it:**
1. A seeded and a cold build of the same commit: `livecd.iso` identical, or every difference explained.
2. The same with a lane's changes on top: an edited `.rs`, `.c`, `.h`, `.idl` and `.rc`, one deleted file and one added file.
3. Red case: an output built from different source, dated to look current, is caught by 1.
4. An unchanged seeded tree runs 0 cells.
A new header that shadows another is still missed, as in any incremental build.

**Needs the user's word first:** `disk-optimization.md`, the handbook and `AGENTS.md` ("never symlink or hand-copy a `build-*` dir") all forbid this today.

## Caching links

Not worth it alone: skipping only the linker saves at most 18% of a cell's running time, probably about 2%. The useful form is to skip the whole cell:
hash its recorded inputs, command line and toolchain before cargo starts, and restore the PE, import library and depfile. That also skips the build
script and cargo, but the edge still queues for a slot unless the check runs outside the broker. It overlaps with seeding, hence third.

## Reclaiming idle slots

Lint-kind jobs left 35.7 of 79.1 slot-hours idle in 10.2 hours. After the binary-rule fix the largest left is rustconv's pytest (8.3), which needs its
width (175 s on 8 slots, about 300 s on 4). Lending a long job's idle slots, sampled from `/proc`, would recover that. The unsolved part is the job
waking up after its slots were lent.
