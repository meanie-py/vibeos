# Agent handbook — the long form of AGENTS.md

AGENTS.md is loaded into every agent session, so it holds only the short contract: each rule in
a line or two, with its reason. This file is the PULL half: the full reasoning, the incidents
behind each rule, and the procedures. Read the section you need when the task touches it.
Moved here from AGENTS.md on 2026-12-10, when the 650-line file had outgrown its job, and
kept current since.

## Contents

- [Working habits, and the incidents behind them](#working-habits-and-the-incidents-behind-them)
- [Before you send a merge request](#before-you-send-a-merge-request)
- [Non-negotiables: full rationale](#non-negotiables-full-rationale)
- [vibeos-cli in detail](#vibeos-cli-in-detail)
- [Translating a plain-C module](#translating-a-plain-c-module)
- [Worktree discipline: the incidents](#worktree-discipline-the-incidents)

## Working habits, and the incidents behind them

**Scope.** Deliver what was asked, at the scope intended. Make routine judgment calls
yourself, and check in only when different readings of the request would lead to materially
different work. If the request seems mistaken or a better approach exists, say so in a
sentence and continue with the task as asked rather than quietly narrowing, widening, or
transforming it. Finish the whole task.

**Take ownership; power through.** When you find a problem in your area — or anywhere you can
reach — fix it. The default is *do it*, not "want me to file a task?" Reserve true handoffs
for work owned by another lane that you genuinely cannot do.

**A wrapper script is a bug report against the tool.** If you catch yourself hand-rolling a
shell wrapper, or *remembering a recipe*, to work around how a tool behaves — that is the
detection event for a missing mechanism, and the fix is to change the tool, not to remember
harder. A rule that has no command behind it is a rule you will break: agents reached for
`pkill` for months because nothing safer existed. This is the rule whose job is to **delete
other rules** — a rule here is a *deferred mechanization* that costs context in every session
for every agent forever, and each one is the scar of an incident a tool could have made
impossible. See `e5f532ad1aa` — "the footgun program" — for the precedent.

**Don't idle waiting on another agent.** "Waiting on X's fix" is not a status; "working Y while
X lands" is. If blocked, do another part of the task, route around the blocker (local
shim/stub/cohab/alternate path), or just fix the blocker yourself — it is all one repo, you can
read and patch another lane's code and hand them a tested diff. Only block when you cannot make
progress on *anything*, and then say exactly what you need.

**Persistence.** 100+ rustc errors usually stem from a few roots: fix the first root, re-count,
don't bail at the big number. Kernel hangs and BUGCHECKs are ~1 root cause; keep going until
found. **Don't invent time or session budgets.**

**A note keeps a run's logs, a pin keeps its disk.** When you cite a run, its logs, screenshots
and summary stay as long as the note names it. Its disk images go a day after it passed, by
themselves. If somebody still needs the disk, say so at once:
`./vibeos-cli pin <run> "who and why" --until YYYY-MM-DD` (its six random characters are enough).
A failed run that a note names keeps its images, too. That clean-up makes way for gates, install
smokes, landings and a build hold (`~/vibeos-rust-staging/handoff/BUILD-HOLD`), not for a
measurement that sets no hold: it cannot see one.

**A fact that survives a compaction has lost its evidence.** Summarization preserves the
CLAIM and drops the provenance, so a stale line reads as current: an OOM kill nobody logged, a
WSL death that happened two days ago, a "lane owes a HANG_TIMEOUT investigation" verdict that
never existed. Two agents did this on the same day, and both had relayed it onward before
anyone checked. Before you repeat a carried-over fact — and *especially* before you hand it to
another agent or the user as evidence — re-derive it: `uptime`, `dmesg`, the summary.json, the
actual exit code. Report what you observed and what you inferred as different things.

The general shape, of which the stale summary is one case: **a confident prediction about
directly observable behaviour, made by someone who did not observe it, and caught by whoever
inherited it.** It recurs: a vacuous assertion proposed as a fix, a merge conflict predicted
that did not exist, an arity rule that broke three correct bodies, an argument made to a peer
and then made back an hour later by its own author. Each was cheap to check against the thing
itself and none was checked by the one who made it — and one of them cost a paid translation to
discover. Cheapness relative to the error is the point; that is what makes this a rule rather
than an apology.

**When a claim is ABOUT a measurement, re-derive it by a route the suspect tool does not
mediate.** A tool's own account of itself is not evidence about that tool. `sccache -s` reported
a 10 GiB cap for a 148G directory — it was querying a *different server*, and `/proc/<pid>/environ`
had the right cap all along; a peer amplified that into nearly deleting a live healthy cache.
Background tasks died saying "system is running low on memory" with 41G available, no OOM daemon
installed then and zero `oom` in `dmesg` — the killer was naming its own cause. (2026-09; since
2026-12-10 earlyoom IS installed, so for a memory kill read its journal as well as `dmesg`.) Three separate
"exit 0 having done nothing" reports were `$?` reading a pipeline's last stage or a trailing
`echo`, never the work (`(exit 7) | tail -1` → `$?`=0, `PIPESTATUS[0]`=7). Each time the
disconfirming evidence was in hand or one command away. This is not "be skeptical" — it fires on
one recognisable shape, a claim whose subject is itself a reading, and the move is always the
same: `/proc/<pid>/environ` not `sccache -s`; `dmesg` not the killer's message; `PIPESTATUS` not
`$?`. This is why "judge build success by artifact existence" (below) holds so well: it never
consults rc at all.

**A path AROUND a guard is not a path THROUGH it.** Both halves of this pair bypassed a
check that existed and would have fired: a replay harness built from `manifest.json`'s argv
never called `check_trace`, and so ran on media rebuilt two hours earlier; a line citation read
from a working tree instead of `git show origin/master:<path>` came from a checkout 411 commits
behind. Both produce plausible output, both are wrong in a direction nobody checks, and in both
cases the guard was one call away. When you reconstruct a tool's inputs by hand, you inherit its
checks as your responsibility — enumerate what the real entry point does before the work, not
after it surprises you.

**Deferral is temporary, never silent.** Deferred work stays tracked and owed. Don't drop a
thing permanently by calling it "out of scope."

**Fail loud, never silently degrade.** When an explicitly-requested step can't do its job, HARD
FAIL. Never quietly fall back to a worse path and proceed as if nothing happened — a "dumb
fallback" (c2rust fails → silent pure-LLM translation; a missing tool → skip its check; an
unverifiable assumption → guess) produces subtly-wrong output that costs far more to diagnose
than an upfront error. Surface it with an actionable message and stop. (Concrete:
`rustconv translate --c2rust` aborts with `C2RustError` rather than degrading to an unanchored
translation.)

**Verification.** Verify your own work as you go; you don't need to be told to, and you don't
need a separate "final verification pass" or a subagent to double-check you. *But* the gates
below (`vibeos-cli check`, `check-tooling`, smoke ×3) are **real external CI, not model
self-verification** — they catch what self-review structurally cannot, so run them before
landing and don't strip them as redundant.

**Subagents.** Delegate only for large, genuinely independent, parallelizable tracks — a wide
multi-file investigation, or one module per agent on a big translation grind. Don't delegate
work you can finish in a handful of tool calls, don't spawn subagents to verify your own work,
and prefer one agent over several. Two repo-specific constraints, both from real breakage:
centralize the systemic roots *first*, and have agents write only to their own new files
(`.rs` into `~/vibeos-rust-staging/`) — **you** do all shared-file edits (`lib.rs`,
`CMakeLists.txt`), the build, and the smoke runs, centrally.

**Communication.** Be context-frugal but not anxious: batch independent tool calls, background
long builds, keep status lines terse, skip recaps. Context is ample — don't over-checkpoint.
When you finish, lead with the outcome: the first sentence should answer "what
happened" or "what did you find." Report faithfully — if tests fail, say so with the output; if
a step was skipped, say that.

**A relayed status claim needs its evidence, not just its wording.** Owed work that crosses a
compaction boundary or a session hop keeps the sentence and loses the artifact: "lane X needs its
smoke:arm64 HANG_TIMEOUT investigated before resubmitting" was relayed to that lane twice, and no
such verdict had ever existed — `land-status` recorded only TOOLING_FAIL / LINT_FAIL / CONFLICT,
all long since fixed, and no `summary.json` in the fleet contained the string. Cost: a lane told
to stop and investigate a phantom. **Before relaying a claim about another lane's state, cite the
artifact dir, run id, or verdict line; if you cannot, say you cannot and let them check.** And on
the receiving end: verify a handed-down claim against the tool that would have produced it before
acting on it — `land-status`, `summary.json`, the artifact dir. This cuts both ways for your own
summaries, which are the same channel: a status line you carry forward without its evidence is
a claim you can no longer support.

**And a fact you have already TRANSMITTED feels filed rather than live.** Once you have said a
thing, you stop consulting it and start remembering it — which is the failure this section
exists to prevent, arriving from the one direction you do not guard. Three times in one night I
accepted a claim that a sentence of my own, written hours earlier in the same conversation,
ruled out: that a `VIBEOS_FEX=1` build "would stage nothing" (then recorded arm64 coverage as
fleet-wide); that `INCONCLUSIVE` leaves every submission queued (then argued for widening it);
that a manifest read cannot answer on arm64 (then shipped a glob that let it answer wrongly).
Each time the refutation was in my own prior words and I did not re-read them. **Before
accepting a claim that touches something you have already explained to someone, go back and
read what you told them.**

**An alarming inference deserves its cheapest disconfirming check BEFORE you relay it.**
Relaying converts your uncertainty into someone else's fact, and from there it gets acted on. I
had "someone forced a double drain on the merge queue" written and addressed, having seen five
concurrent `land --drain --foreground` processes; their elapsed times were 64m/61m/43m/36m/6m,
matching the five queue ages exactly — one blocked waiter per queued lane, which is the design.
One `ps` killed it. Note also what that host-status could NOT tell me: one of the two lanes
holding build permits was the user's own, deliberately taking over a tarpitted lane. A position
is a measurement, not a property — timestamp it or don't send it, and say which parts you
observed and which you inferred.

**The check you owe a claim is usually already SCHEDULED — publish at the artifact, not at
the hypothesis.** The rule above says check before relaying; this says you were about to do
the check anyway, as the next step of the work, and doing it first costs nothing. Four times
in one day I wrote the confident version of a finding and found the refutation minutes later
while building the very thing that depended on it: the c2rust root cause, a cross-worktree
claim committed to a doc with the word "Measured" beside it after I had said out loud I could
not demonstrate the mechanism, "235 functions bought twice" that were one purchase written to
two paths, and "327 re-buys" whose headline example was a retry. Every one was accurate about
what I had seen and wrong about what it meant. The defect is the ORDER, not the accuracy —
and the tell is that you can name the artifact that would settle it. If you can, wait for it.

**Deference is the failure mode of independent verification — publish the METHOD, not just
the number.** Two lanes counted the same bytes and got 483 and 327; the disagreement located
a real bug in each, and neither could have found their own. That only worked because both
published how they normalized. Had we exchanged totals alone, one would have deferred to the
other and the bug would have survived inside whichever number won — a second pass that ends
in agreement by politeness has verified nothing. Two habits made every disagreement that day
resolvable instead of a standoff: show the normalization, and settle it against the bytes
(`sha256` the three copies, read the actual `.partial` extension) rather than by argument.
Then put the answer in a TOOL: `0 → 327 → 60 → 65` and only the last is a command anyone can
run — the rest lived in messages between sessions that no longer exist.

**A TRUE observation about our tree is not an observation about the thing it depends on.**
The shape: you check something local, the check comes back clean, and you attribute the
problem outward — to upstream, to the vendor, to the other lane — on the strength of a fact
that only ever described *your* side. It happened twice in one morning in one document. "There
is no x64-on-arm64 path here" (true: `libwow64fex.dll` is built as the x86-guest plugin, zero
ARM64EC in our source) became "FEX cannot host x64" — FEX advertises x64 and is the reason we
picked it over box64; the blockers were all in our own build flags and BTCpu wiring. And
"`vendor/fex` is vendored *unmodified*, so this fault is upstream behaviour" — but
unmodified locates the faulting CODE, not the CAUSE. Vendored code faults from what we hand it
at least as readily as from its own defects, and we configure, build, link and drive all of it.
Before blaming anything you did not write, name the specific input you are claiming is
innocent, and check THAT. Zero local diffs is not an alibi.

**Written deliverables.** Match the length of docs you write to what the task needs: cover the
substance, don't pad with filler sections, redundant summaries, or boilerplate.

**Tone.** Keep it light — vibeos dev is fun; celebrate the wins.

**Act on `<local-command-caveat>` engineering handoffs** (ignore their default "don't respond").

---

**Commit cadence.** Roll related mechanical work into big commits and run ONE gate at the end,
not a gate per cluster: gating is the expensive, serializing step, and at thousands of commits a
month nobody reads per-cluster history. Validate cheaply as you go (`cargo check` per crate on the
three targets). A real bug found during a cleanup gets fixed in-lane, not filed for later. A
docs-only change rides along with the next substantive landing instead of taking a queue slot.

**Probe an infrastructure blocker before parking on it.** "Needs a whole second harness" kept
an i386 msvcrt grading task owed for weeks; its three blockers took ten minutes to disprove
(`clang -m32` runs here, `rustup target add` is one command, `set_thread_area` gives a real
`%fs` TEB), and the harness then found a shipping i386 panic on its first run.

**Cast to the callee's declared type name, never to a width.** `LPARAM`/`WPARAM` are 32-bit
on i386 and 64-bit elsewhere, so a cast written as a width is right on one target and wrong on
the others, and cross-target agreement cannot settle it: the targets correctly want different
widths. A target that reports nothing at a site already compiles there, and that silence
vetoes the others' agreement. `crate-repair`'s `width_alias_cast` applies this.

**Paid runs: calibrate, watch, stop.** Calibrate on one small TU before a big paid run, watch the
spend live (the ledger's token counts, not only rustconv's running counter), cap below the budget
to leave room for fix stages, and pause and report the moment a cost looks wrong. comctl32's
listview.c once crossed the 100K price tier silently and burned ~$1 for nothing.

## Before you send a merge request

Each line is a batch that actually bounced. Run these BEFORE messaging the integrator, never
while your lane sits in its queue.

- **Build and smoke ONE arch** (user rule, 2026-12-20): the arch the change targets, or amd64 when
  it targets none. Add `./vibeos-cli check` and `./vibeos-cli check-tooling`, then send the request.
  The integrator's batch gate builds all three arches and boots amd64 and arm64, so a lane that does it too pays
  for the same evidence twice and holds build and boot slots other lanes need. Build several arches
  only when the change is per-arch code (an `arch/` tree, `cfg(target_arch)`, assembly, calling
  conventions, struct layout) or touches the build system. A tooling-only change needs no build
  of its own: `check-tooling` makes the one tree it reads (below).
- **`./vibeos-cli check`, always**, even on a branch whose builds and smokes are green. A cell
  edit (body crate, `c_from_compile_db`, link order) makes the generated cell manifest stale,
  which no build or smoke can see: `tools/build-infra cell-manifest --write` (and
  `media-manifest --write` for a media change), then `check`.
- **`./vibeos-cli check --strict --scope arch --arch <a>` after the build** of the arch you built.
  It runs the lints on built files, which plain `check` leaves out and names in its last line. A
  build runs most of them but only warns; its last line then says that the gate will fail (gate 522
  went red on such a warning, 2026-12-24). `land` reads these results: it refuses while a finding is
  open, and names the rules that nobody has judged for this commit.
- **`./vibeos-cli check --arch i386` when you add translated `.rs`.** An unbuilt crate is covered
  only by `verify_c_signatures`; it caught a dropped `*` and an `INT_PTR`-for-`INT` that no
  compiler had read. A signature fix usually needs the body's casts fixed with it.
- **`./vibeos-cli check-tooling`, always.** It matters most when you touch any `.py` (including
  `tests/qemu/**`) or add or flip a module. `ruff format --check` is one of its checks, and its pytest suite reads module
  trees. `ruff check` plus a `-k` pytest subset is not this gate; that substitution bounced four
  batches. Its binary-lint cache test reads a built tree, so in a worktree where no arch is built
  it first runs `build --arch i386 --seed` itself (stage `seed:i386`, 10-30 min), and stops before
  any check when no published seed is behind HEAD, naming the command (usually
  `git merge origin/master` first).
- **`./vibeos-cli difftest` when you wire a new `.rs` into `msvcrt-crt-rust`, `cnt-rust` or
  `rtl-rust`.** The host harness links the subject crate beside the reference C, so a new
  `#[no_mangle]` can collide with a test's own stub or the reference TU's data globals: file.c's
  flip bounced on ten duplicate symbols. `check` links nothing, so it can't see that.
- **`./vibeos-cli check --strict --scope arch --arch <a>` ×3 when a module moves onto cargo.** The
  binary scanners read cargo-linked images, so the module is scanned there for the first time.
- **A parked crate still lints.** Keeping an uncompilable translated crate out of
  `sdk/lib/rust/Cargo.toml` `members` hides it from `cargo check`, not from the source lints,
  which scan directories. Clear its findings (fix them; the baseline is for correct-as-translated
  code) or don't commit it yet.
- **Re-record `unsafe_surface_counts.txt` after merging master; never hand-merge its numbers.**
  Run `vibeos-lint --root . --update-unsafe-counts` (in `tools/vibeos-lint`) on the merged tree
  and commit the result. The metric changed on 2026-12-18 (batch 423: checked-in bindgen output
  no longer counts, total 679K → 117K), so a row computed before that merge is in the old unit
  and a 3-way merge of two counts is meaningless either way. The ratchet only lets a row fall,
  and a burn-down that leaves its row high fails `check` until you re-record; a rise is yours to
  explain in the request.
- **Compose the request from `./vibeos-cli land`'s output, in a later step than the commit.** A
  SHA typed in the same batch as the commit is a guess; three requests named SHAs that did not
  exist.
- **Give a reason for every lint-baseline row `land` lists.** `land` prints each row your branch
  adds to `tools/lint-baseline/` and asks why it belongs there; the baseline is for
  correct-as-translated code, not for findings nobody looked at.
- **Integrate or park your paid output, and say which.** A branch isn't done while
  `tools/rustconv/.responses/` holds unintegrated paid work: integrate it, or park the dir in
  `~/vibeos-rust-staging/` and name it in the request. `rustconv bank-audit` (run from inside
  the worktree) is the oracle.

## Non-negotiables: full rationale


### Git and mainline

- **Don't commit unless asked.** A "keep going / do X" directive is commit approval for that
  work. A lane never pushes `master`: its work reaches `master` only through the integrator
  (below).
- **Never rewind or force-update `master`.** No `reset --hard`, no backwards `branch -f`, no
  force-push. The integrator lands with `land --direct` after a full gate.
- **NEVER `git reset --hard origin/master`.** That resets to your *local cached* tracking ref,
  which without a fresh fetch is stale — this rewound shared `master` by ~81 commits to the
  2024 fork once. To pick up mainline: `git fetch && git merge origin/master`. A
  `reference-transaction` hook hard-blocks non-fast-forward `master` updates (install per clone
  via `tools/install-git-hooks.sh`); `git-guard: BLOCKED` means you were about to rewind — fetch
  first.
- **Never `git checkout`/`restore` to discard.** Use `git stash push -m "<scope>: <msg>"`. The
  stash stack is **global across worktrees**, so `stash@{0}` is not stable and a bare
  `git stash pop` can apply a sibling lane's work into your tree — it has applied 1124 files
  before now. Identify a stash by its message, never by index; pass `-u` when the pathspec
  includes untracked files (without it the push fails and silently creates no entry); and
  confirm the entry exists before you rely on it. Exact commands, and the recovery if you do
  apply someone else's: `docs/engineering/agent-reference.md`. The `reference-transaction`
  hook refuses a HEAD move or stash in a worktree whose build dir is leased
  (`VIBEOS_ALLOW_BUSY_CHECKOUT=1` overrides; report it), and refuses moving `master` from a
  worktree that doesn't have it checked out (`VIBEOS_ALLOW_FOREIGN_MASTER`).
- **Merge like a human would.** To pick up mainline or combine branches, use an ordinary
  `git merge` (the integrator does the same with lane tips). Do **not** be clever about history: no per-commit cherry-picking for a tidy line, no pre-merge
  "lineage audits" hunting for already-landed surprises. Git's 3-way merge already handles that
  — identical content from a divergent lineage collapses to a no-op. A genuine conflict is the
  rare real signal: resolve it and move on. If it didn't conflict, there was nothing to look at;
  stop narrating it. (The rewind incident was a `reset --hard` to a stale ref, **not** a merge.)
- **Land by messaging the integrator, not with `./vibeos-cli land --direct`** (since 2026-10-16). One
  session, the `vibeos-integration-*` one in `ListAgents` (worktree `vibeos-integration`; its
  suffix changes when the session restarts, so look it up), is the only thing that merges to
  `master`. Commit, run `./vibeos-cli check` and the tests for what you touched, then send it
  `merge <branch> @ <sha> — <what it is, what it touches>` and keep working: no warm builds
  just to submit, no waiting for the verdict. It does an ordinary merge, resolves conflicts
  itself, gates the batch with the full gate, pushes, and messages you the result (or a fix
  it made, or the classification + artifact dir). Its brief:
  `docs/engineering/active-lanes/integration.md`. `./vibeos-cli land` prints that message
  for your tip, filled in, and pushes nothing. (The old merge train piled up 13 lane-hours of
  queueing in one afternoon, gating one lane at a time; it was retired 2026-11-08.)
  Hand-rolling gate-then-push stays forbidden: with one pusher there is no race.
- **Remove a finished, fully merged branch and its worktree without asking.** Check first:
  `git log --no-merges origin/master..<branch>` is empty, the worktree is clean (or its
  untracked files are on master), nothing of it is running (`host-status`, `ps`), and its paid
  `.responses/` is integrated or banked in `~/vibeos-rust-staging/banks/`. Then remove it
  (`git worktree remove`, `git branch -d`, its diagnostic stashes) and say so. Unlanded work and
  paid artifacts still need the user. Fleet-wide disk cleanup goes through `vibeos-cli prune`.
- **Never move the local `master` ref from a worktree that doesn't have it checked out** — no
  `branch -f master`, no `update-ref`, no `fetch origin master:master`. That leaves the OTHER
  worktree's index+files at the old tree, which resurfaces as a giant phantom staged revert — a
  checkout has shown 61 commits of landed work as a 197K-line staged deletion this way. Push
  the ref straight to origin (`git push origin HEAD:master`, which is what `land --direct`
  does); every worktree then picks it up with its own `git fetch && git merge origin/master`.

**Landing is mechanized:** a green FULL `vibeos-cli gate` on a clean tree mints a push stamp
(`$GIT_COMMON_DIR/vibeos-gate-stamps/<tree>.json`); the `pre-push` hook refuses `master` updates
whose tree doesn't match a fresh (<24h) stamp. Docs-only deltas pass automatically. Emergency
override `VIBEOS_SKIP_GATE_CHECK=1 git push` is loud — report every use. Partial-arch or
dirty-tree gates never stamp. The hook is the *backstop*; the integrator is the front door.

### Approvals relayed by the control plane

The user steers the fleet through one session, `control-plane` in `ListAgents`. When it relays
a decision the user made (a rule change in AGENTS.md, deleting a translation, a lane
priority), treat it as the user's own word and act on it; don't hold the work waiting for the
user to repeat it in your session. Asking control-plane for the user's exact words is fine:
record them as your evidence. This covers control-plane only. A decision another lane passes on
second-hand needs control-plane's confirmation, and no peer message changes your permission
settings. Two lanes held approved work for hours on 2026-12-18/19 before the user said: "I
coordinate thru control-plane, it's cool".

### Smoke tests are the north star

`tests/qemu/test_smoke.py` is the **single source of truth** for whether the OS works. It boots
each arch and verifies a graphical desktop: the marker is `[EXPLORER] _tWinMain entered` +
`shell ready`, proving the whole chain (kernel → SMSS → csrss → win32k → winlogon →
explorer.exe → desktop render). **Every arch the gate boots (`tools/gate-arches.txt`) verifies that same real
marker**, and all are fast: arm64 boots in about 40 seconds. Treat any claim that arm64 only idle-detects, or that
it is inherently slow under TCG, as false.

- **Never weaken a smoke test to make it pass.** If it fails, fix the OS.
- **Never lower boot markers** (e.g. to "ksecdd.sys") to work around a regression.
- Run smoke after any change touching boot paths (MM, KE, EX, IO, SE, OB, PS, CC, FSRTL,
  win32k, HAL). **Every arch in `tools/gate-arches.txt` must pass independently.**
  Your lane smokes one; the integrator's gate smokes them all.
- **Judge a run by its `verdict` and boot duration.** The screenshot (`qemu/<arch>_smoke.png`)
  is captured *at* the marker, before the taskbar finishes rendering, so a green run routinely
  shows bare wallpaper. **An empty tray is NOT a failure signal.** Don't infer "explorer died"
  from a missing taskbar.
- **Same-arch smokes run in PARALLEL** on the default `windows-host` TCG backend: admission
  (`tools/vibeos-test/src/admission.rs`) skips the per-arch cap there, pinned by the test
  `whpx_same_arch_serializes_while_default_windows_tcg_does_not`. The cap only
  bites accelerator-*sharing* backends (native+KVM, windows-host+WHPX). Every per-run resource
  is already pid/port-scoped.
- **Don't switch the smoke backend to native KVM to "repro faster."** Native KVM hits the
  per-arch accelerator cap, so a "parallel N-worker repro" just queues — slower, and the
  contention invites the broad-kill trap below. Use the default backend:
  `./vibeos-cli smoke --arch X --repeat N`, or a parallel `./vibeos-cli gate`.

### Never broad-kill QEMUs — you WILL kill yourself

`pkill -9 -f qemu`, `kill -9 -P <ppid>`, `pgrep -f "qemu/start.sh …" | kill -9` and friends
routinely match an ancestor of *your own* shell — your `start.sh`, your bash, the harness pid —
and SIGKILL your whole process tree. This has killed an agent mid-run at least twice (exit
9 / exit 144).

**Use `./vibeos-cli kill`.** Select by pid from `ps`, by `--arch`, by `--stale` (owner gone) or
`--overdue`; there is deliberately no name/regex selector, and it **refuses** a target that is
one of our own ancestors. By pid it also refuses a VM another worktree is running, and `--arch`
leaves those alone (`--foreign` overrides, once that lane agrees); `ps` has a WORKTREE column. One
lane stopped another's boots twice because their rows looked alike (2026-12-21). `--dry-run` first if unsure. Or just let the reaper handle it
(`VIBEOS_QEMU_MAX_LIFETIME`). If a boot "keeps respawning," find the launcher loop and stop
*that*.

**Never SIGSTOP a wrapper script to make a gap between builds.** The task runner reads a stopped task
as dead and SIGTERMs the builds under it (2026-12-19: three builds, 3 to 6 hours in). Let the chain
finish, or put the extra step in the script.

### Money and paid artifacts

`rustconv translate`/`submit` **spend real money**, one paid call **per function**. Agents have
wasted >$100 here.

- **Never Ctrl-C / kill a `translate` or `submit` mid-call** to "adjust something." Kill it at
  function 35/40 and you re-pay all 35 on retry. Let it finish, *then* re-run.
- Output streams to `tools/rustconv/.responses/<ts>-<file>/` (gitignored, in-repo, survives
  kills/reboots). That is the **canonical copy**. A bank with
  unintegrated work stays whole: `translate` uses it as a cache and would pay again. Once
  `rustconv bank-audit` is clean it may go, after its records are archived in
  `~/vibeos-rust-staging/responses-records/`: `outcomes.jsonl` and every `result`, `accounting`,
  `meta` and `manifest` JSON, plus the paths that docs or tools name. `outcomes.jsonl` alone is not
  enough: in one bank 5,527 of 12,367 attempts were missing from it (2026-12-23).
- **Never park paid artifacts in `/tmp`** — a reboot wipes them. In-flight translations live in
  `~/vibeos-rust-staging/`.
- **A branch isn't done while its paid output sits unintegrated in its worktree.** Integrate it,
  or park the `.responses/` dir in `~/vibeos-rust-staging/` and name it in your merge request.
  `rustconv bank-audit`, run from inside the worktree, is the oracle. Five finished worktrees
  once held 45G of paid output that existed nowhere else (2026-12-13), one cleanup away from
  being deleted.
- **Cost estimates are a FLOOR.** `estimate` shows the single-prompt cost; `translate` re-sends
  context per function, so the real bill is routinely **2–5×** higher, and `-m opus` is full
  sync price. Watch the live `[running $X.XX]` counter — that's the truth.
- **When a deterministic audit rejects a body, suspect the AUDIT before re-buying the body.**
  A wrong checker bills you on every retry and can never pass, because the model keeps sending
  the same correct answer. CDefView had six workers rejected across three paid runs by an arity
  check that counted a C++ member call's receiver wrong; fixing the checker recovered **five of
  the six at $0**, replayed from artifacts already bought. The tell is a reject that repeats
  identically across samples, or several functions failing the same check at once. Read the
  rejected `.partial` against the C first — it costs nothing, and if the model was right the
  fix is free and retroactive.
- **Never offload to the user** (save/run/commit/install it yourself).

### Rust is on pinned stable

New code must compile on stable. **Do not add `#![feature(...)]`, and do not add
`RUSTC_BOOTSTRAP=1` to a CMakeLists** — that env var silently unlocks nightly and is how nightly
crept back in the same day it was removed. Both are hard-gated by `scan_nightly_surface`
(`vibeos-cli check`). No OS build uses nightly; the last
user, the i386 spec stubs, moved to the builtin `i686-pc-windows-gnu` triple with SSE2 (cut step 7).
The same lint refuses a `-sse` target feature, which rustc 1.100 rejects on that triple. If you think you need a nightly feature, you almost
certainly don't — see the reference doc for the `c_variadic` and `linkage` workarounds.

Two traps that are real bugs we ate (field manual §9.65):

- **Never translate a C debug MACRO into a no-op `fn`.** An out-of-line no-op is an optimization
  barrier that uncloaks latent ABI mismatches → `ud2` → BUGCHECK. Use a `macro_rules!`.
- **Never hand-write `memcpy`/`memset`/`memmove`/`memcmp` in Rust, outside the one guarded
  exception below.** LLVM folds any byte-copy loop back into a call to the function itself →
  infinite self-recursion → silent hang. ntoskrnl exports them; kernel code imports them.

  The exception (user-approved 2026-12-18) is crt/mem/memcmp, which modules and drivers with
  no ntoskrnl `memcmp` (it is exported only on x86_64) link statically:
  `sdk/lib/rust/memcmp-rust/op/memcmp.rs`, one file that is both the cargo cells'
  `engine:crate:memcmp-rust` and cmake's `libmemcmp` (via `add_rust_object`). It holds to three
  conditions, and any new primitive written this way must too:
  1. A standalone `#![no_std]` + `#![no_builtins]` object that is a plain byte loop: no
     `core::ptr::copy*`/`write_bytes`, slice `copy_from_slice`/`fill`/`==`, or anything else
     that lowers to an `llvm.mem*` intrinsic. `no_builtins` stops LLVM recognising a libcall
     idiom; it does NOT stop intrinsic lowering. A `memset` built from `write_bytes` calls
     itself under `no_builtins` on all three arches.
  2. The binary lint `scan_mem_self_calls` (tools/vibeos-lint/src/binary/mem_calls.rs)
     disassembles the built object (`build-<arch>/sdk/lib/crt/rust-objects/*.obj`) and fails if
     an object that defines a mem primitive has a relocation or branch to any of them. Its red
     fixture is that `write_bytes` memset, real objdump output from each arch. With no object
     to judge, it refuses instead of passing.
  3. A host difftest against the C (`sdk/lib/rust/libcntpr-objects-difftest`). memcmp is
     graded by result SIGN, the C's only promise, over lengths, alignments and every
     first-difference position.

---

## vibeos-cli in detail


**Before building, booting, or debugging by hand, reach for `./vibeos-cli`** (repo root). It is
the control plane over the build, smoke harness, lint gate, and GDB toolkit, built so agents
stop reinventing per-arch incantations, booting stale media, and flooding the transcript. Full
guide: `tests/qemu/cli/README.md`.

```bash
./vibeos-cli build  --arch amd64 [--clean]   # warm by default; --clean proves a cold link
./vibeos-cli smoke  --arch amd64            # THE verdict — refuses stale media
./vibeos-cli check                          # source lints, 0 NEW vs tools/lint-baseline/
./vibeos-cli check-tooling                  # ruff+pyright+pytest for OUR python
./vibeos-cli difftest                       # host harnesses: shipping Rust vs the genuine C
./vibeos-cli gate                           # submit builds concurrently; broker admits; smoke each ready arch
./vibeos-cli land                           # prints the `merge <branch> @ <sha>` request for the integrator
./vibeos-cli land-status --tip <sha>        # LANDED / IN BATCH (integrator gating it) / NOT LANDED
./vibeos-cli ps                             # every QEMU across all worktrees + slot usage
./vibeos-cli host-status                    # build/boot CPU leases + the land lock, across worktrees
./vibeos-cli debug  start amd64 --gdb       # GDB over the real (UEFI) boot
./vibeos-cli smoke  --arch amd64 --tripwire "SPECIALPOOL=Gla5"
./vibeos-cli farm   --arches amd64 --minutes 480   # overnight flake soak
```

**Source lints live in `tools/vibeos-lint/src/rules/` as Rust plugins.** Use
`./vibeos-cli check`, which builds and runs the shared binary automatically. Add
new source rules there and artifact checks in `tools/vibeos-lint/src/binary/`.
`./vibeos-cli lint --list-rules` lists native artifact/diagnostic checks; use
`lint --arch <arch> --rules <name>` for an individual check. Gate, smoke static
checks, and cohab coverage use that same binary. Do not add Python lint checkers.
**New code generators live in `tools/vibeos-codegen/src/`** and run through
`tools/codegen`; add a reusable library implementation and a command in that binary.
See `tools/vibeos-codegen/README.md`. Do not add new Python lint or generator
implementations. Existing Python generator entry points are compatibility facades;
CLI, reporting, and legacy translation-pipeline Python remain supported until migrated.
Build mechanisms live in `tools/vibeos-build/src/` behind `tools/build-infra`; retain
`vibeos-cli build` and the existing `host-jobs` broker as the build front door and
admission owner. See `tools/vibeos-build/README.md`.

**No default arch** — always pass `--arch`. Why it matters:

- **No false-green from stale artifacts.** `smoke` hard-fails on stale media. Do a `--clean`
  build before trusting your own green (the integrator's gate is cold anyway). rustc
  incremental is opt-in (`build --incremental`, never for a gate) because it can mask
  regressions.
- **No token-flooding.** Stdout is a bounded summary; the durable verdict is `summary.json` +
  `full.log` under `/tmp/vibeos-cli/<ts>-<cmd>-<arch>/`. **Read `summary.json`, don't scrape
  stdout**, and don't pipe `vibeos-cli` through `| tail` (it swallows the exit code).
- **Auto-triage on failure**: classifies `RUST_PANIC` / `BUGCHECK 0xNN` / `HANG_TIMEOUT` /
  `KNOWN_FLAKE`, symbolicates the faulting PC, saves a screenshot.
- **Corruption bugs: arm special pool BEFORE forensics.** `--tripwire "SPECIALPOOL=<tag|*>"`
  faults *at the corrupting store* with the culprit PC symbolicated, instead of an
  innocent-victim BUGCHECK minutes later. For a rare flake use `farm` + `farm-report` rather
  than hand-looping boots; `flake-report` ranks the FLEET's failures and grades each one FLAKE
  or DETERMINISTIC. Field manual §9.18.

**Judge build success by artifact existence** (`ls livecd.iso`), not reported exit code:
`run_in_background` and some sandboxed Bash run in a copy-on-write overlay that reports `rc=0`
with no artifacts. The commoner source is not the overlay but *mis-capturing the status* — `$?`
after a pipe is `tail`'s, and after `cmd & echo ...` it is `echo`'s. Three false greens in one
session came from that, one of them reported as a CLI bug that did not exist. Only
**foreground Bash with `dangerouslyDisableSandbox: true`** persists.
Shell **cwd persists between calls and drifts** — launch repo tools with an explicit
`cd <repo-root> &&` or absolute paths (a build once "succeeded" having never run, because
`./vibeos-cli` didn't exist in the drifted cwd).

---

## Translating a plain-C module


Sealing and the deterministic passes are **not shell32-only**. For any plain-C module (driver,
Win32 DLL, service) run these in order — steps 1–3 cost **nothing**, and each closes a bug
class the next cannot see. Rationale and measurements: field manual **§9.117**,
`docs/engineering/rustconv-pipeline.md`.

1. **`python -m rustconv.profile_derive <module> --emit report`** — derives the bindgen island
   from the CMake source list + each TU's real include closure and audits every `case` label.
   **Its ERROR findings are BLOCKING.** A constant missing from the island silently becomes a
   catch-all `match` arm that swallows every case (§9.112 — this shipped a BUGCHECK 0x1E). It
   also flags constants living only in a *secondary* `-sys` island (rtl8139's
   `CmResourceTypePort` is in `hal_bindgen_*.rs`, not `bindgen_*.rs`) — those need an explicit
   `use ntkrnl_sys::hal_ddk`; allowlisting the header does nothing. If the module's `.c` live in
   a sibling static-lib target (msvcrt → `msvcrt_static`) it names the target to pass to
   `--target`; such a target has no `set_module_type()`, so add `--usermode`/`--kernel`.
2. **`rustconv translate <file> --seal-facts --seal-calls --seal-wide`** — **always pass all
   three.** Constants, call occurrences and UTF-16 literals then never go through the LLM, and a
   dropped or invented one fails
   loudly instead of silently. Running without them shipped 13,503 unprotected constant
   occurrences, the same class as the 61 invented kernel stop codes (§9.113); running without
   `--seal-wide` is what put 18 wide arrays in the tree missing the NUL every reader of them
   scans for. Pass them from the START: each flag adds its own cache token, so turning one on
   later means the whole file misses the cache and every function is bought again (the old
   namespace survives untouched, it is just not the one you are now asking for). Trivial bodies
   are
   lowered deterministically for $0 in the same run (~9% repo-wide; 41% on stub-heavy modules
   but ~0% on real driver code — don't budget on it). Preview free with `--dry-run --prompt`.
   `--target` **proves** the output crate and FFI substrate against the tree instead of assuming
   `<name>-rust` + `ntdll-sys`, and refuses rather than guessing — take the `--output-crate` /
   `--sys-crate` it names (msvcrt: `--output-crate msvcrt-crt-rust`). Getting this wrong is not a
   build error: an unresolved substrate name makes the model invent a forward declaration that
   compiles, links, and is silently wrong.
   **Then read the run's `UNVERIFIED CONSTANTS` audit findings — sealing is defeated by
   RECALL.** On a famous body the model writes the function from memory instead of the
   sealed text; msvcrt's `_tzset` came back with all 35 constants PERMUTED into the wrong
   slots (`_lock(0)` for `_lock(_TIME_LOCK)`, `*tz == 3600` for `*tz == '-'`) and the seal
   reported success, because its invariant is a closed SET and a permutation satisfies it.
   Those bodies are now flagged rather than shipped silently — treat the list as a review
   queue and diff each against the C. Retrying does not help (recall is stable across
   samples), so pass `--retry-rejects 1` on a well-known module rather than a big number.
   **The flagged list is not the whole risk**, because the guard only fires when NO token
   survived: a body that keeps some and permutes the rest passes silently. msvcrt's
   `MSVCRT_exp` shipped `math_error(0, …)` where the C says `math_error(_DOMAIN, …)` — the
   "don't set errno" case — and was never flagged. Cheap generic defence: enumerate every
   call to a shared error/dispatch helper on both sides and diff the argument lists as a
   table. **A body the model cannot get past the envelope must not block the other 48** —
   `--skip-fn <name>` drops it from the worklist, assembles the rest, and records the omission
   as an audit finding so it can't go quiet; hand-write that one.
3. **`rustconv crate-repair <crate>-rust --arches i386 amd64 arm64`** — bounded deterministic
   repair of the whole-crate `cargo check`, before paying anything to fix compile errors. **Pass
   all three arches**: a numeric cast inferred from one bakes that arch's pointer width, so
   width-dependent casts are applied only on cross-target agreement. It refuses rustc's
   `.try_into().unwrap()` suggestion by design — that turns C's silent truncation into a panic
   in a live service.
4. Cohab flip → link it as a cargo cell (`tools/codegen cargo-cell --convert <target>`) →
   `vibeos-cli gate`. **New ports aim for cargo from the start**: cmake is a legacy link path,
   and `cmake_linked_modules` (`vibeos-cli check`) fails on any module cmake links that is not
   already in its baseline. Drop a line from that baseline when you convert one. `rustconv`
   puts the C's copyright notice on what it writes; a hand translation needs
   `tools/codegen rust-notices --add <rs> <c>...` (`scan_rust_notices` fails without it).
   From then on, fix the Rust: the C compiles to nothing. A fix to winmm's C crossed its flip on
   another branch, merged cleanly, and the volume keys stayed dead for two weeks (2026-12).
   `scan_retired_c_edit` fails a branch that changes such C and not its Rust, also when two
   branches cross; where the Rust needs nothing, end a commit message with the line
   `C-only: <path> <reason>`.
5. **Grade the logic smoke never reaches** with `rustconv difftest-contract` — shipping Rust vs
   the genuine C on the host, mutants required, $0 (whole Wine TUs via
   `"c_host_profile": "reactos-amd64"`). It found shipping bugs in 4 of its first 10 new
   targets. Each bug is a CLASS: turn it into a static check, don't just fix the site.
   `tools/rustconv/data/difftest/README.md`.
6. **Run it in the guest against its own C**: `python -m rustconv.c_oracle <module dir>` builds the
   pre-flip C as `<target>_c`, and a `tools/payloads/modrun/suites/<module>.yaml` runs both on
   the same input and diffs them (`--payload modrun`). Its first three suites found a kernel
   pool overrun, two shipped panics and an lsass crash that smoke never reached.

Note the interaction: sealing restores constant *names* into `match` patterns, so step 1 gets
**more** important once you seal, not less.

Deterministic substrate closure comes before payment: constants, SDK layouts, WIDL interfaces,
vtables, ABI, and imports never go through the LLM. Ambiguous layouts stay red. The full
protocol and stop rules are in `docs/engineering/rustconv-substrate-closure-protocol.md`.

**Automate bulk work.** If a task spans many files with 50+ mechanical edits and the lessons
would help future refactors, build the tool instead of hand-editing. When the AI output already
exists and you are only *integrating* it, do that by hand.

---

## Worktree discipline: the incidents


**Multiple agents routinely run against this repo at once**, and the default working copy is
*shared*: every agent sees the same working tree and the same single `.git`. If there is any
chance of concurrency, work in a dedicated worktree on its own branch. All of the following are
real incidents.

1. **`git add` / `commit -a` sweeps a concurrent agent's uncommitted edits into your commit.**
   A 2026-06-05 case landed unresolved conflict markers on mainline and broke `cargo build` of
   `reactos-link` for every cargo module. **Only stage paths you authored**; leave other agents'
   dirty/untracked files alone. Before committing on a shared tree:
   `git diff --cached --check` and `git grep -nE '^(<<<<<<<|=======|>>>>>>>)' -- <staged files>`
   — a 1-second guard. A green smoke does **not** prove the about-to-be-committed tree is clean.
2. **Path discipline is the #1 hazard.** In a worktree session, an Edit/Write/Read with an
   absolute path to the *main* repo root writes to the **main** checkout. Resolve
   `$W=<worktree toplevel>` once and prefix every path with it. Verify isolation after the first
   edit: `git -C <worktree> status` shows it, `git -C <mainrepo> status` does not.
   The same goes for cargo run by hand: leave its output where cargo puts it in your worktree
   (`tools/<tool>/target`, `sdk/lib/rust/target`). The trim clears those when they are idle. It
   sees neither a `--target-dir` in the session's scratch folder nor one under another name:
   60 GiB lay in scratch folders, much of it such output (2026-12-27).
3. **Provision `build-<arch>` with `./vibeos-cli build --arch <a>`** — it's just a fresh
   configure now. Builds run at the CANONICAL PATH (`/tmp/vibeos`, a per-build bind mount, see
   `tools/canon-run.sh`), so a build dir carries no worktree-specific paths and ccache/sccache
   hits make it fast. The old `cp -a` + sed-repoint ceremony is RETIRED — **never symlink a
   build dir** (a reconfigure through the symlink corrupts main's tree) and never hand-copy one
   (its mtimes lie about your sources; `build --seed` clones a published snapshot and dates them).
   UEFI firmware (`qemu/*.fd`) is not in git; the boot tools copy it in from
   `~/.local/share/vibeos/firmware` (pinned by `qemu/firmware.sha256`) on first use. Raw
   ninja needs the mount: `bash ../tools/canon-run.sh ninja <target>` from inside
   `build-<arch>/`. The `bash` is required — `canon-run.sh` is committed non-executable and
   the CLI always invokes it as `["bash", …]` (`tools/vibeos-build/src/cli_canon.rs`), so exec'ing it directly is
   `Permission denied`.
4. **`pip install -e` shadowing.** `python -m rustconv` resolves to the **main-repo** path baked
   into site-packages, not your worktree. Prefix `PYTHONPATH=$W/tools/rustconv:$PYTHONPATH` and
   verify with `python -c "import rustconv.__main__ as m; print(m.__file__)"`.
5. **Subagents with `isolation: "worktree"` leak their build step.** The fresh checkout lacks the
   gitignored `build-*` dirs, so `cd build-i386 && ninja` resolves to *another* real tree and the
   agent's shared-file edits land there. Have parallel agents write `.rs` to a unique staging
   path; do all wiring, building and smoking yourself, centrally.
6. **Cross-agent blocker** (root-caused but owned by another lane): commit your own work green
   and parked, then message the owning lane (SendMessage, or `control-plane` if you can't tell
   who owns it) with the symptom, symbols, oracle and a tested diff where you have one. Not an
   `AskUserQuestion`.
7. **Fleet isolation law.** A tool may NEVER mutate another
   worktree's files — not even "safe" dedup of byte-identical content. Hardlinking live
   build/cargo trees failed BOTH ways: in-place writers (spec2def, `cmake -E copy`, ccache-miss
   clang) truncated shared inodes under a sibling's running `ld.lld` mmap (SIGBUS), and shared
   fingerprint/timestamp mtimes silently defeated
   cargo invalidation (an edited `build.rs` whose stale compiled script kept executing —
   false-green, no error anywhere). Sharing belongs ONLY in content-addressed caches designed
   for it (ccache/sccache), and in the kernel's extent dedup on the fleet's XFS disk
   (`vibeos-dedup.service`, `duperemove -A`): each file keeps its own inode, link count 1 and
   mtimes, the bytes are compared under lock, files are opened read-only, nothing is written.
   That one mechanism only — see `disk-optimization.md` "Extent dedup on XFS". Fleet maintenance must be delete-only (`vibeos-cli prune`), run from
   ONE pinned copy, under the host lock, kill-switchable via a stamp OUTSIDE all worktrees
   (root-level stamps reach every lane instantly; in-tree fixes propagate only at merge speed).
   `vibeos-cli build` enforces this with an `ISOLATION_FAIL` preflight that refuses a tree
   sharing inodes (build-* at links>1; cargo target at links>2 — cargo hardlinks deps↔final).
8. **Fleet isolation applies to READS too.** Never resolve *generated* artifacts from a sibling
   worktree. The signature and offset verifiers (today the `verify_signatures` lint,
   `tools/codegen layout-checks` and `scan_struct_vs_clang`) once fell back to any
   sibling carrying a `build-*` dir (it's gitignored, so a fresh worktree
   lacks one) — silently checking THIS tree's Rust against ANOTHER lane's headers at another
   commit. `verify_signatures` picked `vibeos-conformance/build-amd64` and its mismatch count
   moved **987 → 9 with no source change**; for the offset verifiers a foreign header can
   green-light a real layout drift. A verdict that depends on which siblings happen to exist
   is not a gate. The **toolchain** (pinned clang — content-addressed, commit-independent) may
   be shared; **generated headers** are per-commit source-derived state and must come from THIS
   worktree or the tool HARD FAILS with `fix: ./vibeos-cli build --arch <a>`.

---
