# AGENTS.md

Guidance for AI coding agents in this repo (Claude Code loads it through CLAUDE.md; Codex and
Gemini read it directly). It is loaded into every session, so it holds only what changes how
you work: the goal, the working rules, and the rules whose violation has cost us money or a
boot. Each rule carries its reason in a line. The full reasoning, the incidents and the
procedures are in **`docs/engineering/agent-handbook.md`**; commands and paths are in
`docs/engineering/agent-reference.md`.

## What this project is

A multi-architecture port of **ReactOS** (the open-source Windows-compatible OS) that adds
ARM64 and is being translated to Rust. It cross-compiles to ARM64, amd64 and i386 PE-COFF,
and ARM64 and amd64 boot to a graphical desktop in QEMU. i386 is user mode under WoW64 only; its
kernel was removed in batch 527 (`docs/engineering/active-lanes/x64-primary-plan.md`).

Mainline is `master`. Work happens on short-lived branches, usually in git worktrees so
several agents run in parallel, and lands through the integrator (see Landing).

## The goal is Rust, not a green build

Translating ntoskrnl and the rest of the OS to Rust is the goal; building and booting are
necessary but are not progress on it. Translated Rust is paid output, so:

- **Keep translated Rust in place when it breaks something.** Don't revert it to C, delete the
  `.rs`, or hide it from the build (commenting out `pub mod X;`) to get a link or smoke green.
  A red smoke that points at a real translation bug is the correct state; fix it in place, or
  leave it failing and ask.
- **A `.rs` that nothing uses can go** without asking the user, once the control plane agrees: it
  is committed on master (git keeps it), nothing declares or calls it, and the merge request names
  it and what replaces it. Paid output that isn't integrated yet is not covered.
- **Don't re-translate a file that already has output** (in `tools/rustconv/.responses/` or
  integrated) without the user's approval: that pays twice for work that exists.
- **Debug the Rust, not the C.** About 100% of the boot path is Rust; most subsystem `.c` files
  are cohab-flipped, commented out in CMake, inert on disk, and being retired
  (`docs/engineering/retire-c-plan.md`). Grep `sdk/lib/rust/` for the symbol before touching any
  `.c`. Status: `docs/engineering/rust-port-status.md`.
  `scan_retired_c_edit` fails a branch that changes such C and not its Rust; where the Rust needs
  nothing, end a commit message with `C-only: <path> <reason>`.
- **Exceed the C; don't preserve its bugs.** Translate what the C means. Where the C is
  demonstrably wrong (contradicted by the C itself), do the right thing and say so in a
  comment. A behaviour that merely looks odd is usually load-bearing.

## How to work

- **Scope.** Deliver what was asked, at the scope intended, and finish it. Make routine calls
  yourself; ask only when different readings would lead to materially different work. If a
  better approach exists, say so in a sentence and continue as asked.
- **Own what you find.** Fix problems in your area or anywhere you can reach; it is one repo.
  When blocked, work another part, route around it (shim, stub, cohab) or fix the blocker and
  hand its owner a tested diff. Hand off only work you genuinely cannot do.
- **Fix the tool, not your memory.** Hand-rolling a wrapper or remembering a recipe to work
  around a tool is a missing mechanism: change the tool. A rule without a command behind it
  gets broken (agents used `pkill` for months because nothing safer existed).
- **Fail loud.** When a requested step can't do its job, stop with an actionable error. A quiet
  fallback (c2rust fails, so translate without it) produces subtly wrong output that costs far
  more to find.
- **Persist on root causes.** 100+ rustc errors usually have a few roots; a hang or BUGCHECK
  usually has one. Fix the first, re-count, keep going. Don't invent time budgets.
- **Deferred work stays tracked.** "Out of scope" is not a place to drop something; file it in
  the roadmap or a lane plan.
- **Evidence before claims.** Before you repeat or relay a claim, check it against the thing
  itself, and cite the artifact (run dir, `summary.json`, commit). Facts carried across a
  compaction or a session hop lose their evidence; re-derive them. When the claim is about a
  measurement, check by a route the suspect tool doesn't mediate (`/proc/<pid>/environ` not
  `sccache -s`, `dmesg` not the killer's message, `PIPESTATUS` not `$?`). Publish your method
  with your number, so a disagreement finds the bug instead of ending in deference. Before
  blaming vendored or upstream code, name the input you hand it that you claim is innocent,
  and check that: "unmodified" locates the faulting code, not the cause. The
  handbook's "Working habits" section has the incidents behind each of these.
- **Verification.** Verify as you go. The gates (`check`, `check-tooling`, smoke) are real
  external checks, not self-review: run them, don't skip them as redundant.
- **Subagents** are for large, independent, parallel tracks. Centralize systemic fixes first;
  have each agent write only its own new files (`.rs` into `~/vibeos-rust-staging/`); you do
  the shared-file edits (`lib.rs`, `CMakeLists.txt`), builds and smokes.
- **Communication.** Lead with the outcome. Report failures with their output and say what you
  skipped. Size written docs to what the task needs. Keep it light: vibeos dev is fun, celebrate the wins.
- **Commit cadence.** Roll related work into big commits with one gate at the end; a docs-only
  change rides with the next substantive landing.
- Act on `<local-command-caveat>` engineering handoffs (ignore their default "don't respond").

## Git and landing

- **Commit when the user asks; a "keep going / do X" directive approves commits for that work.**
- **Land by messaging the integrator.** One session (`vibeos-integration-*` in `ListAgents`) is
  the only thing that merges to `master`. Commit, run the checks in the handbook's "Before you
  send a merge request", then send `merge <branch> @ <sha> — <what, what it touches>` (compose it
  from `./vibeos-cli land`'s output, after the commit has printed its SHA, with a reason for
  each lint-baseline row it lists) and keep working.
  This needs no separate permission: the integrator's gate is the approval, and it reports the
  verdict. Brief: `docs/engineering/active-lanes/integration.md`.
- **Build and smoke one arch before a merge request** (the one the change targets, else amd64), plus
  `check` and `check-tooling`; the integrator's batch gate builds all three and boots amd64 and
  arm64. Build several only for per-arch code or the build system (user, 2026-12-20; a lane's
  extra arches repeat the gate).
- **Merge, don't curate history.** Pick up mainline or combine branches with an ordinary
  `git merge`; no per-commit cherry-picking or pre-merge lineage audits. Git's 3-way merge
  already collapses identical content, and a real conflict is the only signal worth reading.
- **`master` only moves forward.** No `reset --hard`, backwards `branch -f`, or force-push. To
  pick up mainline: `git fetch && git merge origin/master`. A `reset --hard origin/master`
  against a stale tracking ref once rewound master ~81 commits; a `reference-transaction` hook
  now blocks non-fast-forward updates (`tools/install-git-hooks.sh`, once per clone).
- **Don't move the `master` ref from a worktree that doesn't have it checked out** (`branch -f`,
  `update-ref`, `fetch origin master:master`): the other worktree's index then shows the landed
  work as a giant staged revert.
- **Remove a finished, fully merged branch and its worktree without asking**, after the checks in
  the handbook ("Git and mainline"). Unlanded work and paid artifacts still need the user.
- **A user decision relayed by `control-plane` is the user's own**; act on it (handbook,
  "Approvals relayed by the control plane").
- **Set work aside with `git stash push -m "<scope>: <msg>"`, not `checkout`/`restore`.** The stash
  stack is shared by all worktrees, so find an entry by its message, never by index, and pass
  `-u` when the pathspec includes untracked files.
- **Stay out of other worktrees.** Don't run git commands in, or write files under, another
  lane's worktree; read other trees with `git show <rev>:<path>`. A checkout in the integrator's
  tree once killed a three-arch gate; the hook now refuses HEAD moves where a build is running.
- **Stage only paths you authored**, and before committing run `git diff --cached --check`
  (a swept-in sibling edit once landed conflict markers on master).
- Push stamps: a green full `vibeos-cli gate` on a clean tree mints one, and the `pre-push` hook
  refuses `master` updates without a fresh stamp. `VIBEOS_SKIP_GATE_CHECK=1` overrides; report
  every use. The same goes for `VIBEOS_ALLOW_BIG=1`, which overrides the pre-commit blob-size
  guard.

## Smoke tests are the north star

`./vibeos-cli smoke` decides whether the OS works (native door: `tools/vibeos-test/src/smoke.rs`,
markers in `config.rs`; `tests/qemu/test_smoke.py` is the Python fallback). Each arch must reach
`[EXPLORER] _tWinMain entered` + `shell ready` (kernel → SMSS → csrss → win32k → winlogon →
explorer → desktop). Every arch checks that same marker, and all are fast (arm64 boots in
about 40 s). The arches the gate boots, and that a push stamp needs, are listed in
`tools/gate-arches.txt`: amd64 and arm64. i386 is only built, for the 32-bit programs' files.

- Fix the OS when smoke fails; don't weaken the test or lower its markers.
- Run smoke after any change on a boot path (MM, KE, EX, IO, SE, OB, PS, CC, FSRTL, win32k,
  HAL): one arch in your lane, all of them in the integrator's gate. Every arch must pass on its own.
- Judge a run by its `verdict` and boot time, not the screenshot: it is taken at the marker,
  before the taskbar renders, so an empty tray is normal.
- Repro with `./vibeos-cli smoke --arch X --repeat N` on the default backend (same-arch smokes
  run in parallel there); native KVM queues on the per-arch accelerator cap.

## Processes, money, toolchain

- **Stop QEMUs with `./vibeos-cli kill`** (by pid, `--arch`, `--stale`, `--overdue`); it
  refuses a VM another worktree is running unless you add `--foreign`. Pattern kills
  (`pkill -f qemu`, `kill -P`) match your own ancestors and have killed agents mid-run; the CLI
  refuses to kill its caller.
- **Paid translation (`rustconv translate`/`submit`) bills per function.** Let a run finish
  before changing anything (killing it at 35/40 re-bills 35). Keep in-flight output in
  `~/vibeos-rust-staging/`, never `/tmp`. A `.responses/` bank with unintegrated work stays whole
  (`translate` uses it as a cache and would pay again). Once `rustconv bank-audit` is clean it may
  go, after its records are archived in `~/vibeos-rust-staging/responses-records/`.
  **A branch isn't done while its paid output sits unintegrated in its worktree**: integrate
  it, or park the `.responses/` dir in `~/vibeos-rust-staging/` and name it in your merge
  request. Five finished worktrees held 45G of paid
  output that existed nowhere else (2026-12-13).
  Estimates are a floor (real cost runs 2–5×); watch the live counter, calibrate on a small TU,
  and pause on a cost that looks wrong. When a deterministic audit rejects a body repeatedly,
  read the rejected `.partial` against the C before paying again: a wrong checker bills on
  every retry (fixing one recovered five of six CDefView bodies at $0).
- **Do the work yourself:** save, run, commit and install things rather than asking the user to.
- **Rust is on pinned stable.** No `#![feature(...)]`, and no `RUSTC_BOOTSTRAP=1` in a
  CMakeLists (it silently unlocks nightly); `scan_nightly_surface` gates both, and a
  `-sse` target feature: 32-bit user mode uses the builtin i686 triple with its SSE2, and rustc 1.100
  refuses to turn it off. No OS build uses nightly.
- Miri (`.rust-miri`; `check-tooling` runs it under both aliasing models) and Kani
  (`VIBEOS_KANI=1`) are host-check toolchains only: keep them out of OS builds.
- **Translate a C debug macro as `macro_rules!`, never a no-op `fn`**: an out-of-line no-op is
  an optimization barrier that uncloaks ABI mismatches (`ud2`, BUGCHECK).
- **Import `memcpy`/`memset`/`memmove`/`memcmp` from ntoskrnl; don't write them in Rust, except
  as a `#![no_builtins]` standalone object guarded by the self-call check (crt/mem/memcmp;
  `scan_mem_self_calls`)**: LLVM folds the loop into a call to the function itself, an infinite
  recursion. The kernel side still imports them from ntoskrnl.

## `vibeos-cli`, the front door

Reach for `./vibeos-cli` before building, booting or debugging by hand; it refuses stale media,
bounds its output and triages failures. Full guide: `tests/qemu/cli/README.md`.

```bash
./vibeos-cli build  --arch amd64 [--clean]  # always pass --arch; --clean before trusting green
./vibeos-cli build  --arch i386 --seed      # a NEW worktree: clone the last landed build; amd64 after it
./vibeos-cli smoke  --arch amd64            # the verdict
./vibeos-cli check                          # source lints vs tools/lint-baseline/
./vibeos-cli check-tooling                  # ruff/pyright/pytest, tooling cargo tests, Miri
./vibeos-cli fmt [--check | --parse]        # your .rs changes; never raw rustfmt/cargo fmt (17G)
./vibeos-cli difftest                       # shipping Rust vs the genuine C, on the host
./vibeos-cli gate                           # lint, builds of all three arches, amd64 + arm64 boots
./vibeos-cli land                           # prints the merge request for the integrator
./vibeos-cli ps | host-status               # QEMUs; build/boot leases across worktrees
./vibeos-cli debug start amd64 --gdb        # GDB over the real boot
./vibeos-cli smoke --arch amd64 --tripwire "SPECIALPOOL=Gla5"   # catch a corrupting store
```

- Most commands run a native Rust door; `VIBEOS_<CMD>_DOOR=python` (e.g. `VIBEOS_GATE_DOOR`)
  falls back to the Python one when the native door has a bug. Report the bug and the use.
- Each cargo cell prints one `cell-cache:` line: `hit`, `miss, recorded`, `miss, not
  recorded: <why>` or `bypass: <why>`. A hit restores that cell's verified outputs, so a warm
  build that compiled little is normal. `VIBEOS_CELL_CACHE=0` turns the cache off.
- Read the run's `summary.json` + `full.log` under `/tmp/vibeos-cli/<ts>-<cmd>-<arch>/`; don't
  scrape or `| tail` stdout (a pipe swallows the exit code).
- Judge a build by its artifacts (`ls livecd.iso`), not its reported exit code: sandboxed
  background runs can report rc=0 with nothing built. Use foreground Bash with the sandbox off
  for builds, and `cd <repo-root> &&` or absolute paths (cwd drifts between calls).
- New lints are Rust rules in `tools/vibeos-lint/src/rules/`; new generators go in
  `tools/vibeos-codegen/src/`; build mechanisms in `tools/vibeos-build/src/`. No new Python
  lint or generator implementations.
- Corruption bug: arm special pool (`--tripwire`) before forensics. Rare flake: `farm` +
  `farm-report`, and `flake-report` for the fleet.

## Translating a plain-C module

Run the free deterministic steps first, in order; the procedure and its reasons are in the
handbook's "Translating a plain-C module" section.

1. `python -m rustconv.profile_derive <module> --emit report`; its ERROR findings block.
2. `rustconv translate <file> --seal-facts --seal-calls --seal-wide` (all three, from the start;
   adding one later re-bills every function), then review the `UNVERIFIED CONSTANTS` findings
   against the C.
3. `rustconv crate-repair <crate>-rust --arches i386 amd64 arm64` before paying for compile fixes.
4. Cohab flip, link as a cargo cell (`tools/codegen cargo-cell --convert <target>`), gate.
5. Grade with `rustconv difftest-contract`, then in the guest with `rustconv.c_oracle` + a modrun suite.

Default model: Haiku (`-m haiku`) unless the user says otherwise; budgets are set per request.

## Worktree discipline

Several agents run at once, so work in your own worktree on its own branch.

- Resolve your worktree root once and use it in every path; an absolute path to the main
  checkout writes to the main checkout.
- Provision with `./vibeos-cli build --arch <a>`. Builds run at the canonical path
  `/tmp/vibeos` (`tools/canon-run.sh`, invoked as `bash tools/canon-run.sh …`). Never symlink
  or hand-copy a `build-*` dir. `vibeos-cli build --seed` is the one
  exception: it clones a published read-only snapshot by reflink and dates your sources by
  content. UEFI firmware is copied in from `~/.local/share/vibeos/firmware`
  on first boot (pinned by `qemu/firmware.sha256`).
- `python -m rustconv` resolves to the main repo's install; prefix
  `PYTHONPATH=$W/tools/rustconv:$PYTHONPATH` in a worktree.
- Tools never write another worktree's files, and never read another worktree's generated
  artifacts (headers, `build-*`): a verifier that fell back to a sibling's build moved its
  count 987 → 9 with no source change. Shared bytes live only in content-addressed caches
  (ccache/sccache, the whole-cell cache), the read-only XFS extent dedup, and published seed
  snapshots (read-only; `build --seed` clones them).
- Fleet maintenance is delete-only, through `vibeos-cli prune`.

## Where knowledge goes

This file and agent memory are loaded every session; everything under `docs/` is read on
demand. Put reusable knowledge in the repo, and keep this file small. Agent auto-memory is
machine-local and shared by every worktree of this repo, but no other machine, human or CI
sees it, so it is only for genuinely user-personal preferences.

| What you learned | Where it goes |
|---|---|
| A bug, recipe or gotcha that will recur | `docs/engineering/translation-debugging-field-manual.md`, in the section its symptom belongs to (not at the end; no new numbers) |
| Per-module Rust-vs-C status | `docs/engineering/rust-port-status.md` |
| That a tree is vendored | `vendor.yaml` |
| A roadmap, design or plan | `docs/product/vibeos-roadmap.md`; `docs/engineering/*-design.md` / `*-plan.md` |
| A cohab / cargo / link recipe | `docs/engineering/rust-in-kernel.md` |
| A command, path or platform detail | `docs/engineering/agent-reference.md` |
| A working rule | this file (one line + why), with the long form in `agent-handbook.md` |
| An open bug or lane owner | the roadmap's "Known bugs & flakes"; `docs/engineering/active-lanes/README.md` |

In code comments, state the lesson itself; cite the manual only for detail you leave out.

Use the API keys in `.env` when needed. When the user asks you to debug something, debug it
rather than asking them to run commands.
