# Integration lane — the one place lanes land through (worktree `vibeos-integration`)

> **Status 2026-12-20:** standing lane, running. Master is past batch 443 (d3843450eac,
> 2026-12-20). The RESUME HERE section is the 2026-12-14 wind-down; its list is marked up below.
>
> **Owner:** the integrator (the session in worktree `vibeos-integration`).
>
> **Next:** the merge requests in the queue, then the lines below still marked owed.
>
> **Done when:** not applicable: this lane stays up while lanes land through it.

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

## RESUME HERE (weekly wind-down 2026-12-14; fleet resumes Fri 2026-12-19 evening)

Today's drain landed batches 357–383, including msxml3 at wine-11.23 + 5 DX flips (375; the
user approved deleting `xmlelem.rs` on 2026-12-13), mshtml + avifil32 (373), the winedlls8/9/10
DLL waves (372, 376), fex's syswow64 twins (378), CRT's no-C win32k (381), rpi's PnP
`IopSetServiceEnumData` fix (382) and lint-rs's re-land (383: foreign enums at zero,
the `unsafe_surface` ratchet, the PIC-HAL and lockdep forwarding fixes). Master was
`064b98848fd` then, with an empty queue.

Owed when the fleet returns (each sits in its lane's doc; listed here so none is lost):
- **upstream-sync, first item, DONE 2026-12-17 (`d3bd7449fdb`: the bank is resolved per call and
  every test gets a private one).** `test_reject_spend_counts` (landed 375) wrote
  `msdmo__dmoreg__*/__rejected__/*.rs` into the REAL `tools/rustconv/.responses` of any tree
  that runs check-tooling. `rustconv/response_cache.py:80` binds `RESPONSES_DIR` at import.
  The partial fix b045b0d9ade (379) stopped the fake run dirs. Fix: resolve the bank dir per
  call, or refuse fake-stamped runs (filed in 318ce17b769, unsent). Until then, after every
  gate quarantine the integration tree's copies:
  `mv tools/rustconv/.responses/msdmo__dmoreg__factseal_v1__callseal_v1__wideseal_v1__diag_v1 ~/vibeos-rust-staging/quarantine-fake-dmoreg-integration-20261214/msdmo__dmoreg__N`
  (verify first that the dir holds only `.source` and `__rejected__/`). Other lanes:
  vibeos-shimgvw's poisoned msdmo bank, plus fake run dirs in vibeos-rustconv-speedrun and
  vibeos-winedlls11 (control-plane was told).
- **fex (still open on master, 2026-12-20):** the syswow64 closure misses in-proc COM servers.
  jscript was staged only through
  a C mshtml TRACE literal; 378's manifest regen (246b8007356) dropped it, and
  vbscript/scrrun/wshom were never staged. So 32-bit cscript/wscript/mshtml scripting is broken
  on amd64. Fix: derive InprocServer32 from the registry INFs.
- **rustconv-speedrun, DONE 2026-12-18 (`52d1528ce3b`):** a `port-audit --write-doc` ledger
  refresh after CRT (381 kept
  master's generated block plus CRT's hand-written win32k row). The bank-audit va_entry fix
  (`a4e4a42785a`) is on master too.
- **lint-rs (no run found, 2026-12-20):** a `--lockdep` smoke is owed for the
  ex-rust forwarding fix (383 landed it
  compile-verified only).
- **conformance:** `macros-rerender --check` across the new crates; the ncrypt payload +
  grade; mshtml/avifil32 c_oracle (no Rust-vs-C grade yet).

Integrator notes from this drain:
- `land --direct` skips its gate only for a stamp minted in this worktree. A lane that
  merged master before sending produces the integrator's exact merge tree, and its own
  (possibly warm, non-default-config) gate stamp used to skip the integrator's cold gate:
  kernel-unicode-pilot landed that way in 389, and 388's gate covered it after the fact.
- `unsafe_surface_counts.txt` admits a new crate at its first count, but a recorded crate
  that grows fails `check`. A lane whose counts predate other landings will bounce. When
  the growth came from earlier landings, not from the lane, refresh those rows in the
  assembly merge (as in 064b98848fd) and list them in the landing note.
- Generated docs that conflict (flipped-drift-queue.md, rust-port-status.md's port_audit
  block): regenerate the queue on the merged tree from BOTH sides' doc copies
  (`flipped_upstream_drift.py --doc <copy>`), union the status/owner columns row by row,
  and check no claim is lost. Keep master's port_audit block and ask rustconv-speedrun to
  refresh it. Carry hand-written rows outside the block over by hand.
- A cross-arch media list (amd64's syswow64) goes stale whenever i386 imports change.
  generated_manifests_fresh then fails the gate; regenerate with
  `tools/build-infra media-manifest --write` in the batch.
- Flakes seen (re-run, don't bounce): the vibeos-lint
  `findings_memo_reruns_on_any_recorded_input_change` ETXTBSY (fixed in 383);
  `test_vendored.py`'s suite-discovery `.cache` race (upstream-sync owes it); a pyright
  sibling-import miss under load (roadmap); `serial_evidence` settle timing; i386 kmtest
  NpfsConnect 679→678.

Recurring integrator fixes, now mechanisms:
- Branches generated before the prelude generator fix carry silent `UNIMPLEMENTED`/`_ONCE`.
  `scan_silent_unimplemented` reds them, and its finding names the fix:
  `.cache/vibeos-lint/vibeos-lint --root . --fix-silent-unimplemented [FILE]...` (landed in
  351; no files = every tracked .rs). The hand script
  `~/vibeos-rust-staging/integrator/fix_silent_unimpl.py` is retired: its fixes are the
  mechanism's test oracle. On a clean master tree it rewrites nothing (2026-12-13).
- `guid_libs_fresh` judges against `build-*`'s `libdx10guid_c.a`, which `check` does not
  rebuild: when a batch adds DEFINE_GUIDs, build `dx10guid_c` in each build dir before
  believing a "stale" verdict, and never run its `--write` fix line on a stale archive (it
  would have deleted 7 IIDs in 347).

Also: `tools/git-hooks/reference-transaction` now refuses HEAD moves in a worktree whose
build dir holds a builddir flock, once control-plane re-runs `tools/install-git-hooks.sh`.

## A merge request

A lane sends you a peer message along the lines of
`merge native-batch @ 3c125b75a210 — <one line: what it is, what it touches>`.
Acknowledge it in one line. The sha is what you merge: it is in the shared object store,
so `git merge --no-ff <sha>` works with no fetch from the lane's worktree. If a lane names only a
branch, resolve it with `git rev-parse <branch>` and quote the sha back.
Always `--no-ff`: a batch's first merge can otherwise fast-forward, and the lane's history becomes
the first-parent line that `freshness.rs` dates sources by. The lane's own merge of master then
passed for a source change, and a green gate failed on `verify_ucrtbase_cohab` (batch 510). `land --direct`
refuses such a batch before it builds anything.

Pre-check it with `tools/test-infra batch check <sha> [--queued <sha>]... [--supersedes
<old>] [--deleted-rs <list>]`: the object exists, a claimed supersede really descends, the stat, the content
check (`vibeos-lint --diff-check`: nightly gates, RUSTC_BOOTSTRAP in CMake or a cargo
config, conflict markers, hand-written mem* bodies, deleted `.rs` without a reason, stale vendor patches,
oversized blobs anywhere in the range's history (the pre-commit hook's limits, re-applied
because a hook can be skipped silently),
plus `from_raw_parts` and vendored paths to inspect), and `git merge-tree` conflicts
against origin/master and every queued tip. Its summary.json is what to cite.

A `.rs` that nothing uses may go without the user (AGENTS.md); the request names it with its
reason. Put each into a list, `<path> <reason>` a line, and give it to `batch check` and `batch
assemble` with `--deleted-rs` (`--continue` remembers it). The `deleted-rs` stage shows them, and
a deleted `.rs` that isn't in the list fails, our tools' and tests' included (only `docs/` is
left out). The stage also shows each moved `.rs`, which needs no reason; one that changed too much
for git to see the move counts as deleted.

When a request says the user approved something simple, trust it: do the cheap content check (is it really a duplicate or orphan?)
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

## A quiet time

While `~/vibeos-rust-staging/handoff/BUILD-HOLD` exists, `tools/{test,build,bench}-infra` and
`tools/codegen` (so `vibeos-cli` too) refuse to compile themselves; copies already built, or in
the shared store, still run. The lane whose slot it is, and a gate that sets the file itself,
run with `VIBEOS_IN_HOLD=1`. The file's first line and
its age are shown to whoever is refused. `kill`, `ps` and `host-status` always get through.
A `vibeos-cli build` looks at it again once it has its build folder and its disk space, and gives
them back until the file is gone. `VIBEOS_JOB_CLASS=integration` isn't held either.

## Recovered cells

A lane that passes only on a retry is green, but its first attempt is kept: `summary.json`'s
`matrix.<lane>.first_attempt` holds the classification, run dir, signature and origin
(`guest` or `host`), and the gate's `recovered` stage lists every such lane as
`<lane>: <signature> [<origin>] (<run_dir>) NEW|known: ...; then green (<run_dir>)`. NEW means the
signature is in neither the flake ledger from before the gate nor the roadmap's "Known bugs &
flakes" (the stage then warns). A program that ended with an exception is known only if one entry
names the code, the module and the function of its first exception; a code or a count alone never
is. A failed check that the roadmap explains can get a `repeat` row in its suite's ratchet: if
nothing else got worse, the gate repeats that lane once. Copy every `recovered` line into the landing report; for a NEW guest one,
file a roadmap entry or message the owning lane with the run dir. Retries are how two OS bugs
hid for days in December 2026 (`first_attempt.rs` has the story).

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
from the build to get a gate green; take a deleted `.rs` only if the request names it and what
replaces it, nothing uses it, and the control plane agrees (the landing text names it too);
never run a paid `rustconv translate`; never broad-kill QEMUs (`./vibeos-cli kill`); report every landing to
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
