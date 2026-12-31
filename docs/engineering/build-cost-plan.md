# Build-cost plan (lint-rs, 2026-12-19)

**Status (2026-12-20):** order items 1-3 landed. Owner: lint-rs. **Next:** re-measure the table below, then decide
on item 4. **Done when** the re-measurement is recorded and amd64 and arm64 have passed the seeding proofs or been declined.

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

## Which steps of a build take the time (2026-12-27)

2,552 `vibeos-cli build` runs that finished between 2026-12-23 and 12-27 21:14, 380 build-hours, from the stages in their `summary.json`:

| Step | All builds | ninja 38 s or less (1,206 builds) | ninja 10 min or more (310 builds) |
|---|---:|---:|---:|
| ninja | 50% | 6% | 79% |
| `build-index`, nearly all of it the lints on built files | 27% | 49% | 12% |
| wow64-closure | 5% | 12% | 1% |
| ninja-prime | 5% | 7% | 4% |
| artifact-check | 2% | 5% | 1% |
| in no stage | 6% | 13% | 2% |

The stage called `build-index` runs `lint:binary:shared` (73 of its 79 hours in 12-24 to 12-27) and then the index itself (0.6 hours). Those
lints compute, they do not wait: 290 jobs on the 27th had 3.7 hours running, 3.3 CPU-hours and 0.5 hours of queue. Their mean per
build was 237 s on the 23rd, 159 s on the 26th and 57 s on the 27th, so measure again before working on them.

Method: `~/vibeos-rust-staging/lint-rs/full-builds/parts.py`.

## More ninja steps per build: measured, not worth it (2026-12-27)

`ninja_jobs` stays 6. Cold amd64 builds, cell cache off, no other builds on the host:

| | 6 steps | 10 steps | 14 steps |
|---|---:|---:|---:|
| One build (12-25) | 1,021 s, 991 s | 741 s | 668 s |
| Two at once (12-25, one commit) | 1,235 s | | 1,135 s |
| Two at once (12-27, 3c891cdad62) | stopped early | | 1,117 s |
| A lane's `check` beside the two (12-27, once each) | 219 s | | 237 s |

A third less for a build alone, but builds are hardly ever alone. Of the ninja time of 2,458 builds since 12-23:

| Beside it ran | Share of ninja time |
|---|---:|
| no build, gate or check-tooling | 4% |
| no other ninja stage | 18% |
| one other | 24% |
| two or more | 58% |

Three builds of 6 steps ask for all 18 CPU slots, so beside two others more steps should gain about nothing (not measured). That makes at most
8% of ninja time, 4% of build time, and checks would wait longer. A build served from the cell cache has 11 to 26 s of ninja and keeps 6 steps
busy for 3 to 10 s of it. Runs that were only queued count as present. Method: `pairs.py`, `steps.py`, `alone.py` and `share.py` in the same folder.

## The half of the slots kept for a landing: left as it is (2026-12-28)

While the integrator's tree has a job, the broker keeps 9 of the 18 slots for it (`VIBEOS_HOST_JOB_LAND_RESERVE`). Second by second over the
gates of batches 540 to 544:

| Phase | Time | Slots the gate held, mean | More than 9 |
|---|---:|---:|---:|
| builds, with or without other work | 934 s | 12.4 | 681 s |
| checks beside boots | 2,232 s | 6.3 | 592 s |
| only boots (they take no slots, and the reserve is off) | 2,194 s | 0 | 0 s |

Six or more slots stood idle beside a queue for 202 of 1,835 s, 186 of them in one gate, whose last job was a Miri test on one slot. Pausing
the reserve while the gate has nothing waiting, holds two slots at most and has started nothing for 60 s would have given back about 30
slot-minutes in one gate of five, and cost those five nothing. Not worth a rule that could make a gate wait (control-plane).

Method: `~/vibeos-rust-staging/lint-rs/reserve/{gates,release}.py`, from `job-metrics*.jsonl`.

## Removing replaced store references: not worth it (2026-12-31)

A lane keeps a complete set of cell-cache references (about 7,400 with three arches) for every time
all cell keys changed, up to three sets. A read-only dry run found 249,313 of the store's 611,437
references replaced (41 %), but only 205 bodies, 1.1 of 51 GiB, are kept by those alone: the lanes
share nearly all bodies. So it frees next to nothing. The rule is also easy to get wrong. Seeding
gives all of a lane's references the same time, so "the newest one" decides nothing, and a first
version called 1,040 references replaced that the cells still list. What does cost time is the
store clean-up, which holds the lock that every build start needs (164 to 193 s); that is next.

## Order

1. **Cell-fanout: landed 2026-12-19** (`607d16244b8`): most-cells rebuilds caused by adding a crate or by a test-only tooling edit stop. How much of the 263.6 summed build-hours that removes is unknown; re-measure.
2. **Seeded build dirs: landed for all three arches** (i386; arm64 and amd64 after their proofs passed 2026-12-21) (`ccac8a629c7`, published by `land` since `1292f2f9396`), below.
3. **Whole-cell cache hits: landed 2026-12-19** (`b2f53cf6b2a`; lanes share hits since `3db2a56d3b5`), without waiting for the re-measurement.
4. Build-script time (34% of a cell): find out what it does. Not started.
5. Slot reclaiming, below. Not needed now.

## Seeded build dirs: `vibeos-cli build --seed`

**Measured on i386, 2026-12-20**, on a busy host. The cold build took 110 minutes in all. A seeded build of the same commit in a brand-new
worktree had a usable build 210 s into the run (119 s cloning and dating sources, 80 s in ninja) and linked 0 cells. The whole run took
762 s, because the binary lints follow and waited for slots.

**Publishing.** `land --direct` publishes i386 right after its push, from the build its gate just made, and after releasing the land lock. It waits
for the push because `--seed` needs a commit every lane can have behind it. A landing that skipped its gate (docs only) keeps the last snapshot. A failure
is a warning: the landing stands, and the last snapshot keeps serving. `build --publish-seed` does the same by hand. `gate` alone never publishes.
Since batch 537 (`cbadcadd20a`), publishing also removes that arch's references that the new snapshot does not hold. Before, references of older
snapshots stayed under the lane's name, and 13 of them made every lane refuse 536's i386 snapshot. The landing's seed line says how many went:
2418 on i386 and 2529 each on amd64 and arm64 at 537's landing (gate `20261227-050138-Yq6EU4`).
On disk a fresh snapshot is reflinked and costs almost nothing (30.28 GiB shared, 0.06 GiB its own, by FIEMAP, 2026-12-20; `du` shows the apparent
size). As the build it was cloned from moves on, the snapshot keeps the old blocks alive, so its real cost grows towards that full size until the
next publish replaces it.
A snapshot holds the build dir, that arch's directories under `sdk/lib/rust/target`, the store identity stamp, the commit and the toolchain,
in `~/.local/share/vibeos/seeds/<arch>`. Lanes clone it, never a live tree. It pins old blocks as the live tree moves on: at worst its
full apparent size, about 15 GiB.

**All three arches.** `cli_seed::LANDED` lists what `land` publishes; an arch goes in once proofs 1, 2 and 4 pass for it.
amd64's first proof 1 failed on 44ecefc1a1a, and the comparison was right: a cold amd64 tree never staged the eleven x86-64 ladder guests,
because they were never owed when absent (`ladder::guests_to_refresh`); the seeded tree had them only because the seed carried
build-amd64's import libraries. Fixed in 481, and the proofs then passed.

**After merging master, build warm.** `--seed` starts a build that is not there, and refuses one that is. Don't delete a build dir to seed again: what
that would save has not been measured, and beside another arch's build it saves little, because no source may then be dated older and
everything the merge touched rebuilds anyway.

**Timestamps.** Copied mtimes can make outputs of another commit look current, which is why `docs/engineering/disk-optimization.md` forbids copying by hand. So:
- Clone with timestamps kept, so `.ninja_log`, `.ninja_deps` and cargo's fingerprints stay consistent.
- A source whose content equals the seed commit's blob gets one fixed old date. "Just before the seed's build started" is not old enough: in an
  incrementally built tree 6,033 of 15,486 outputs were older than the build then running, the oldest by 10 days, and all would look stale.
- Every other file keeps "now": changed since the seed, dirty or untracked. Compare content, not only `git diff` between commits.
- Generated files in the source tree are never given the old date. Of the first 4,000 ignored files outside `.cache`, the cargo targets and the build dirs,
  the i386 graph names `.build-tools/llvm-mingw` (toolchain, covered by the identity) and two Python caches. The rest have not been scanned.

**It refuses**, with the reason, when: the snapshot's commit is not an ancestor of HEAD; the toolchain differs; this arch already has outputs here;
an archive the snapshot needs has left the store; or the filesystem cannot reflink (a full copy would write about 15 GiB). It does not compare CMake
options or storage shards: the build's own configure step does, so seeding with other options only costs a rebuild. That case is untested.

**Proof (i386, 2026-12-20):**
1. Passed. A seeded and a cold build of the same commit: all 2,292 file records are identical, and the 1,724 bytes that differ are all dates or the
   MBR disk id. Files staged straight from source carry a 2001 date.
2. Passed. The same edits built seeded and incrementally: an edited `.rs`, `.c`, `.h`, `.idl` and `.rc`, one deleted file and one added file, with the
   seeded copy's edits dated 2005. Each linked 5 cells, and the ISOs differ only in dates.
3. Partly done. The comparison does report the edits of 2 when run against the cold ISO. An output built from different source and
   dated to look current has not been planted in a real build.
4. Passed. An unchanged rebuild of the seeded tree ran 0 cells.

**Proof (arm64, 2026-12-21, master 3fe75a11451),** media compared file by file, inside the ramdisk image too:
1. Passed. 1,235 entries, 0 differ. Cold 2,534 s and 709 cells; seeded 709 s and 0 cells (the seed itself 56 s).
2. Passed. The edits of the i386 proof, built seeded and incrementally: 3 cells each, 0 entries differ; against the pre-edit media 3 differ
   (`acpi.sys`, `where.exe`, `wscript.exe`), so the comparison sees them.
3. Passed. A `.rc` edit reverted and dated 2001 left `where.exe` differing, and the comparison reported it.
4. Passed. An unchanged rebuild ran 0 cells in 159 s, and the media did not change.

**Proof (amd64, 2026-12-21, master 28b8bbbc755),** both trees seeded with i386 first (amd64's SysWOW64 stages from build-i386):
1. Passed. 3,650 file records, 628 bytes differ, all dates or the disk id. Cold 1,905 s and 708 cells; seeded 287 s and 0 cells (the seed 12 s).
2. Passed. The same edits seeded and incrementally: 3 cells each, the ISOs differ only in dates; against the pre-edit ISO 75 bytes of content differ.
3. Passed. The reverted `.rc` edit dated 2001 left 11 content bytes differing, and the comparison reported them.
4. Passed. An unchanged rebuild ran 0 cells in 422 s, and the ISO differed only in dates. Smoke of the seeded tree: WARN (warm build only).

A new header that shadows another is still missed, as in any incremental build.

The user approved this exception to "never hand-copy a `build-*` dir". Copying one by hand stays forbidden.

## Caching links

Not worth it alone: skipping only the linker saves at most 18% of a cell's running time, probably about 2%. The useful form is to skip the whole cell:
hash its recorded inputs, command line and toolchain before cargo starts, and restore the PE, import library and depfile. That also skips the build
script and cargo, but the edge still queues for a slot unless the check runs outside the broker. It overlaps with seeding, hence third. Landed as `tools/vibeos-test/src/cell_cache.rs` (`b2f53cf6b2a`), which runs in front of the broker.

## Reclaiming idle slots

Lint-kind jobs left 35.7 of 79.1 slot-hours idle in 10.2 hours. After the binary-rule fix the largest left is rustconv's pytest (8.3), which needs its
width (175 s on 8 slots, about 300 s on 4). Lending a long job's idle slots, sampled from `/proc`, would recover that. The unsolved part is the job
waking up after its slots were lent.

**Done for the pytest suites (2026-12-27).** A job that grows (`host-jobs --grow`) kept taking slots it could not use: the suite only added workers
while 40 tests were left, and test_build_invalidation has 56 in all. The suite now decides by the time left against what a worker costs to
start, and tells the broker how many slots it has work for (`VIBEOS_HOST_JOB_USES`); the broker takes no more and hands the rest on at
once. Not covered: slots a job already had when it started. Four slots, one run each:

| Suite | Extra slots free after | Slot seconds | Suite time |
|---|---:|---:|---:|
| test_build_invalidation | 100 s | 682 to 239 | 245 s to 137 s |
| test_build_invalidation | 30 s | 306 to 287 | 99 s to 96 s |
| test_scanner_controls | 30 s | 289 to 256 | 94 s to 89 s |

A grown job's record in job-metrics.jsonl now has `cpu_slot_ms`, the slot time it held. `cpu_weight` is only its width at the end and
`cpu_grown_ms` only its last growth, so their product with the running time overstates it.
