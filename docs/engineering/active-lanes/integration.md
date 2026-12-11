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

## RESUME HERE (mini park, 2026-12-10 evening → 2026-12-11 evening)

Parked on control-plane's word, relaying the user (plan limits). Batches 320–335 landed on
12-10 through `land --direct --cold --skip-lint` from the integration tree, each after
`check-tooling` and `check`. **Master is `55b490dced4`** (335: lint-rs noop-check), plus
the docs-only park notes that went in with this one.

Batch order resumes with the queue below. It is published with
`./vibeos-cli land-status --set-queue` (states: gating/queued/held only). Re-check every
tip against master before assembling; nothing here was gated against `55b490dced4`.

| Next | Tips | Notes |
|---|---|---|
| 1 | lint-rs `dispatch-sort @ d545c2654c6` | SOLO (host-jobs). One clock reading + sort_by_cached_key; fixes the "total order" panic. |
| 2 | CRT `msvcrt-homebrew @ f46d49792eb` (the 289 re-tip) | SOLO, boot path. freeldr shrink (amd64 BIOS 0x7d200 < 0x7f000, `freeldr_size` now fails the build), printf shells and strsafe shims to Rust, win32k FORCEINLINE batch, dxdiagn UNIMPLEMENTED forward. Known conflicts: roadmap (union), `scan_const_vs_clang.txt` vs winedlls3 (union rows). First gate where noop-check judges its freeldr rustflags change. |
| 3 | winedlls3 `cd5c8d4e4c3` + conformance `drop-mwq-waiver @ 81a77f8f2e8` + research `fsaudit-2 @ f3dea9c9efd` (wbemprox SMBIOS 2.8) + smp `listpop-waivers @ 817dc748366` + lint-rs `interop-handoff @ fabd25e2a07` | Roadmap conflicts: union. port.py vs winedlls4: union. |
| 4 | winedlls4 `79152ef6c3a` | Its 921dabb1e4d drops the verify_lost_exports SHGetKnownFolderItem row (legit: spec `-stub`). |
| 5 | conformance winedlls6 `138e3389c09` | vs dx: take dx's crypt32 chain.rs; union prelude_resolve.py and its tests. |
| 6 | fex `vfw-followup @ d33a0bc9c6b` | msi action.rs/registry.rs + wininet http.rs vs winedlls4/6: take winedlls4/6's side (fex asked; code identical), keep fex's comments in fusion asmcache.rs and format.rs. vs dx: union profile_derive.py/prelude_resolve.py; if dx changed `_static_lib_symbols`/`module_exports`, take dx's and re-thread `extra`. |
| 7 | upstream-sync `upstream-sync-d3dx9 @ 7bed765383a` (contains dx `0bc7723a7da`) | SOLO, last. scanner.py and test_scanner_lost_defs.py: keep both; extern_decl_drift.rs: take dx's (it derives the mlang line). crypt32 chain.rs vs winedlls4: winedlls4's `== 0` flips plus dx's new OID branch. 18 scan_dropped_prints rows are owed (upstream-sync-plan.md, Owed 3). Expected scan_flex_array_p WARN is a confirmed false positive. |

**Held out, not queued:** smp `usb-starve` (KiIdleSchedule work stealing). Bounced from 334 on
i386 conformance bugchecks: 0x19 P1=3 ×2 (nonpaged small-block free list) and 0x1E from afd,
each attempt in a different test. Gate `20261210-171212-RIVGpb`. smp-bringup re-tips only with a
fix plus an i386 conformance A/B.

Lessons from 12-10 that are mechanised or owed elsewhere: the full-lint memory profile was
pre-fix and stalled admission (fixed by 330's cvc-memory + 331's oversize-stale);
`generated_manifests_fresh` caught a missing `cell-manifest --write` (324); a gate's arm64 build
can die in disk admission after 1800 s (327; re-run once space frees).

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

When a request says the user approved something simple (deleting a verified-duplicate
`.rs`, say), trust it: do the cheap content check (is it really a duplicate or orphan?)
and merge, without asking the user to confirm again. Ask only about big or irreversible
things: force-push, rewinding master, deleting paid artifacts that can't be recovered.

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
