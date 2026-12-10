# Integration lane — the one place lanes land through (worktree `vibeos-integration`)

> **Opened 2026-10-16** (user's call). You are the integrator: the only session that merges
> lanes into `master`. Lanes message you to merge their branch; you merge it like a human
> would, resolve what conflicts, gate, push, and tell them how it went. They keep working
> the whole time.

## Why this exists

The merge train (`vibeos-cli land` → queue → whichever lane found the lock conducts) piled
optimisation on optimisation until it was slower than what it replaced. Measured on
2026-10-16 from `.git/vibeos-queue/`:

- Since 11:00, 20 submissions spent **802 lane-minutes** queued (median 37 min, queue up
  to 6 deep), and 8 of 11 batches were a **single lane**: the train gated one lane at a time.
- Before submitting, a lane paid warm builds ×3 (a receipt rule) plus ~6 min of preflight
  (p90 11), then stopped again for the verdict.
- 10 of 68 submissions in four days bounced on a merge conflict, mostly in files every lane
  appends to (`tools/rustconv/gen_driver_types.sh`, `sdk/lib/rust/Cargo.lock`,
  `sdk/lib/rust/Cargo.toml` members, `tools/cohab-census.txt`). Mechanical, and each bounce
  sent a lane back to rebuild and re-queue.

You replace the conductor, the bounces and the lane-side waiting. The gates themselves
(`vibeos-cli gate`: builds ×3, lints, tooling, difftest, smoke, conformance) stay exactly
as strict.

## Starting up

The merge train this replaced was retired on 2026-11-08: `land` no longer queues anything,
and plain `land` prints a lane's merge request instead of submitting it. One relic stays on
purpose: the train's hold record (`$GIT_COMMON_DIR/vibeos-queue/HOLD.json`, taken by the
first integrator session). A lane still on a commit from before the retirement runs the old
CLI, and that hold is what stops it conducting a train. Do not release it; current code
never reads it. If a lane on an old commit says its `land` "queued", treat that as a merge
request and tell it to merge master.

## RESUME HERE (fleet park, 2026-12-06)

Parked on control-plane's word, relaying the user: weekly plan usage hit 94% (resets 2026-12-07 02:00),
and the fleet pauses until the user resumes it. Batches 276b–283 landed this weekend, all through
`land --direct` from the integration tree. **Master is `553bfc49fc6`.**

**284 is RED, parked unlanded. Don't debug it from this note; re-check it first.**
- Gate: `/tmp/vibeos-cli/20261206-110810-i5CXUS-gate-i386+amd64+arm64` (/tmp may not survive).
- Builds ×3 and every smoke (i386/amd64/arm64/amd64-bios WARN, net OK) and check-tooling passed.
  The only red stage was `difftest` (`difftest/20261206-114459-3D37IF-difftest-host`).
- `msvcrt-difftest` fails to COMPILE (exit 101, E0308 mismatched types ×6+).
- `msvcrt-seh-difftest` fails to COMPILE: const size asserts on `ntdll-sys` types
  (`MOVE_FILE_DATA`, `_BASE_API_MESSAGE`, …) evaluate false on the host target.
- Classification: COMPILE_FAIL in the host msvcrt harnesses.
- Suspect, INFERRED and not verified: CRT's `e45b787b39c`/`68c691a9d48`. crt-shared gained
  `ntdll_sys::seh::page_fault_try` behind its `cpp` feature, and its commit says host harnesses
  don't see that feature. The ntdll-sys layout asserts in the seh harness say one does. CRT
  should run `./vibeos-cli difftest` on their tip; `check` and `check-tooling` don't cover it.
- The assembled 284 tree is saved as branch `park-284-red` (`ecad0c3cb79`), with its three
  resolutions (rerere also has them). Re-assemble 284 = `206c0ed2b2e 2f8742fddfa 101ef6397ca`
  + CRT's fixed tip. The three lint-rs tips can land without CRT if CRT's fix lags.

Since 281, every gate door and `land --direct` run NATIVE (`VIBEOS_LAND_DOOR=python` /
`VIBEOS_BUILD_DOOR=python` are the fallbacks). Soak count toward retiring them
(tooling-rust-plan.md's criterion, 5 batches): 280 python, then 281, 282, 283 (284 red on difftest; not a door failure: it refused to push, correctly) native.

**Queue, in order (each was pre-checked clean against master and every tip ahead of it):**

| Slot | Request | Note |
|---|---|---|
| 284 | lint-rs `codegen-exec-copy @ 206c0ed2b2e`, `facts-gated-remove @ 2f8742fddfa`, `lint-registry-one-file @ 101ef6397ca`; CRT `msvcrt-homebrew @ e45b787b39c` | RED, see above; re-gate after CRT's difftest fix. |
| 285 | lint-rs `host-jobs-weighted @ 79c563eba78` | SOLO: weighted CPU leases change broker admission for every lane. Watch check-tooling wall time (511–653 s band) and `lint cpus=8` rows in host-status. |
| 286 | upstream-sync `upstream-sync-2 @ b30c8a220db` | wine-11.19 amstream/devenum/qcap; amstream/qedit crates built, NOT flipped; `wine/debug.h` (rebuilds every wine TU); `tools/flipped_upstream_drift.py` + `flipped-drift-queue.md`. The drift script is accepted as a REPORTING tool; if it ever gates, it moves to vibeos-lint. |
| 287 | smp-bringup `dx-translate @ d6b11367420` | SOLO: d3d10 + d3d11 flipped on all three arches + rustconv pipeline (c_pod.py, port flip). Re-tipped onto 553bfc49fc6, so no re-tip is pending. Two scan_place_over_nullable lines are justified in its merge commit (COM receivers). |

**Branch tips that exist but whose merge request never reached me** (named by control-plane; shas
read from the refs at park time, none landed). Ask the owner for the `merge` line before slotting:
- `tooling-batch-a @ 96fa6187ee5`: 13 commits ahead of master, worktree vibeos-timing (lint-rs).
- `freeldr-drift @ e116c9ea658`: 2 commits ahead.
- `graviton-version @ b1354ad11b1`: 1 commit ahead, kernel32 file version = reported Windows version.

Not owed separately: msvcrt-homebrew (e45b787b39c, it IS the suspect in red 284), research fsaudit-2
(fb22e16b7cf, in 282), upstream-sync-2's drift queue (it IS slot 286).

**Fixes I made as integrator this weekend:**
- `b91e66438e1`: registered scan_unlocked_list_pop. lint-rs's lint-registry-one-file (284, unlanded)
  makes that automatic: `check` now fails a rule with no scanner-control entry.
- 284's resolutions (saved in `park-284-red`):
  - tooling-rust-plan.md: lint-rs's NATIVE/soak text + master's 16-scenario parity evidence.
  - rustlints.PORTED: deleted, per lint-rs.
  - scan_dead_seh_handlers baseline: rpcrt4's 119 minus CRT's 14 retired entries = 105.

**Open, not mine:**
- smp-bringup holds the usbport MapTransferList unlocked-pop fix (9bcec2014d8) until its A/B farm
  proves it. Its landing drops that scan_unlocked_list_pop baseline line.
- The codegen ENOENT race: the fix is in red 284 (codegen-exec-copy), argued from the mechanism, never reproduced. Watch
  check-tooling for "could not execute process … vibeos-codegen".
- Gate 282's builds took 4056–4335 s against 1485–1693 s in 281, same cold mode. I attributed it to
  host load (9 build dirs active at 07:29), but that was not measured.
- control-plane asked for a lease-free "landing: <stage>" host-status entry (lint-rs); not built yet.
  Until then a running integrator chain is invisible for its first ~25 min.

**My side worktree** `/home/curi/Projects/os-playground/vibeos-arm64fex` is used only for
build-free pre-checks (`git merge-tree`). It has no build dirs.

## A merge request

A lane sends you a peer message along the lines of
`merge native-batch @ 3c125b75a210 — <one line: what it is, what it touches>`.
Acknowledge it in one line. The sha is what you merge: it is in the shared object store,
so `git merge <sha>` works with no fetch from the lane's worktree. If a lane names only a
branch, resolve it with `git rev-parse <branch>` and quote the sha back.

Pre-check it with `tools/test-infra batch check <sha> [--queued <sha>]... [--supersedes
<old>]`: the object exists, a claimed supersede really descends, the stat, the content
check (`vibeos-lint --diff-check`: nightly gates, RUSTC_BOOTSTRAP in CMake or a cargo
config, conflict markers, hand-written mem* bodies, deleted `.rs`, stale vendor patches,
oversized blobs anywhere in the range's history (the pre-commit hook's limits, re-applied
because a hook can be skipped silently),
plus `from_raw_parts` and vendored paths to inspect), and `git merge-tree` conflicts
against origin/master and every queued tip. Its summary.json is what to cite.

## The cycle

Collect every request that has arrived; that is the batch. Batch everything pending:
one gate for N lanes is the point.

```bash
cd /home/curi/Projects/os-playground/vibeos-integration
tools/test-infra batch assemble <sha-1> <sha-2> ...   # fetch, reset `integration` to
                                                      # origin/master, merge in order
# it STOPS on a conflict or on ANY "using previous resolution" (rerere): read the
# hunks file it names, resolve or confirm, `git commit`, then
tools/test-infra batch assemble --continue
./vibeos-cli land --direct --cold --skip-lint
```

`batch assemble` exists because the hand loop slipped: merge output sent to /dev/null
hid a resolution the shared rerere cache replayed, and it had failed a test. When the last
tip is in it re-runs the content check on origin/master..HEAD, requires a clean tree and
prints the stat; each invocation's summary.json (`batch`) records the tips, order, each
merge's outcome (clean / conflict files / rerere-replayed files, and the commit that
resolved it). The rerere cache is shared by every worktree, so a resolution you record
here replays in any other: never test a resolution in a scratch worktree of this repo.

`--continue` reviews the resolution before it moves on: `resolved-<tip>.diff` in the run
dir holds each stopped file's result diffed against both sides, and it REFUSES when a
non-blank line either side added (since the merge base, counted with multiplicity) is
missing from the result, naming the file, side and line. On 259 a roadmap entry's body
was detached from its header and accepted on the absence of markers alone, and rerere
then shared the bad postimage. When dropping lines IS the resolution (both sides added
the same entry), say so: `--continue --accept-drops`, recorded in summary.json. A line
that is present but MOVED passes; only the diff file shows that, so read it.

- **Ordinary merges only.** No cherry-picks, no rebases, no squashing, no "lineage audits".
  Identical content from another lineage collapses on its own; if git did not conflict,
  there is nothing to look at.
- `land --direct` merges master once more, runs the full gate on this exact tree and
  pushes `HEAD:master` under the land lock. `--cold` and `--skip-lint` are sanctioned
  here (and only here): the gate builds from scratch and runs every lint itself, so the
  lane-side receipt and preflight would only repeat it. Say "integrator --cold
  --skip-lint" in the landing report rather than reporting each use.
- **Every batch is the branch `integration`, re-created from fresh `origin/master`.** Lanes
  read it: `land-status --tip <sha>` answers IN BATCH when their sha is merged into
  `integration`, so a batch on another branch name is invisible to them. `switch -C` only on a
  clean tree, after the previous batch landed or was abandoned on purpose: it moves this
  branch, nothing else. Never `reset --hard`, never `checkout`/`restore` to discard, never
  move `master` locally. Dropping a lane from a batch means re-creating `integration` and
  merging the others again.
- **Publish the accepted queue on every change:** `./vibeos-cli land-status --set-queue -`
  with the whole queue as JSON on stdin (format: `tests/qemu/cli/README.md`, land-status).
  Without it, a lane accepted into a later slot reads NOT LANDED and concludes its
  submission was lost (2026-12-08: research and conformance did; conformance resubmitted).
  Mark a lane waiting on someone else `held`. Your `land --direct` push drops landed slots.

## Conflicts are yours to resolve

Resolve them; do not bounce them. You can read both sides and both lanes' intent.

- **Append-only files** (`gen_driver_types.sh` case arms, workspace `members`): take the
  union of both sides' entries.
- **Generated files:** take master's side, then regenerate: `tools/cohab-census.txt` with
  `tools/codegen cohab-census --write`; `sdk/lib/rust/Cargo.lock` with
  `cargo metadata --offline --format-version 1 >/dev/null` from `sdk/lib/rust`; the apiset
  table with `python3 tools/gen_apisets_table.py`.
- **Line endings / whitespace-only:** take either side, normalized to the file's existing
  ending. Note the file so a `.gitattributes` rule can end the class.
- **Real code conflicts:** resolve them the way the two authors would agree on, keeping
  both intents. If you genuinely cannot tell, merge the rest of the batch without that
  lane and message it the conflicting hunks and your best reading.
- Before committing a resolution: `git diff --cached --check` and
  `git grep -nE '^(<<<<<<<|=======|>>>>>>>)' -- <files>`.

## When the gate is red

1. Read `summary.json` at the top of the gate's artifact dir: verdict, classification,
   salient lines.
2. **Infrastructure** (DISK_ADMISSION_FAIL, RUN_INTERRUPTED, a known flake in the roadmap's
   registry): fix or wait and re-gate; nobody is at fault.
3. **A defect:** find the lane. The classification usually names the module; otherwise
   `git log --merges` on the batch branch says which lane touched it. If it is small and
   unambiguous (a lint finding, a stale generated file, a missed rename, a one-line build
   fix), **fix it on the batch branch**, commit it with a message naming the lane, re-gate,
   and tell the lane what you changed. Otherwise start a new batch without that lane, land
   the rest, and message the lane the classification, artifact dir, salient lines and what
   you think is wrong.
4. If you cannot tell which lane broke it, bisect by lanes (half the batch per new branch),
   not by commits.

A lane should rarely bounce. When one does, say why in the message so the lane can fix the
cause, not just the instance.

## Talking to lanes

- `ListAgents` shows the sessions; reply to the address a request came from.
- On landing: `landed <lane> @ <sha> as <master sha>; merge master when convenient`.
  Lanes do not wait for this, so keep it short.
- On a fix you made: what you changed and where, so the lane can merge it back.
- On a bounce: classification, artifact dir, the salient lines and your reading of the
  cause. Never relay a claim you did not check against the artifact (AGENTS.md: a relayed
  status claim needs its evidence).

## Rules that still apply

Everything in `AGENTS.md`. In particular: never revert a Rust translation to C or hide one
from the build to get a gate green; never delete a translated `.rs`; never run a paid
`rustconv translate`; never broad-kill QEMUs (`./vibeos-cli kill`); report every landing to
the user.

## Owed (not yet built)

- **Gate scoped to the change.** Docs-only already skips. A leaf app or DLL off the boot
  path could gate on builds ×3 plus PE checks without kernel smoke and conformance, with a
  full smoke of master every few landings to catch a mis-scoped change. Until it exists,
  every batch takes the full gate.
- **Merge drivers / `.gitattributes`** for the append-only and generated files above, so
  even you never see those conflicts.
- **`land` as submit-to-integrator:** plain `land` prints the filled-in merge request
  (2026-11-08); sending it is still the lane's SendMessage, since the CLI has no channel
  to a session.
- **`vibeos-lint`:** the lint suite is being rewritten in Rust as one binary (worktree
  `vibeos-lint`, `docs/engineering/vibeos-lint-design.md`); the gate's lint stage switches
  to it when it reaches parity.
