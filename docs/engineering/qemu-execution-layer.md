# QEMU execution layer — as-built

One doc for how the harness launches and reuses QEMU: the host-wide launch/port-handshake lock,
the Windows media cache, durable checkpoints, the measurements behind those choices, the native
test-infrastructure notes and the WHPX status. Commands live in `tests/qemu/cli/README.md`; this
doc keeps design, limits and measurements. (Merged 2026-12-10 from qemu-launch-concurrency,
qemu-media-cache-concurrency, check-result-reuse, qemu-perf-results, qemu-checkpoint-debugging,
qemu-testing-rust-port and windows-host-qemu-whpx-spike.)

## Launch concurrency and the port handshake lock

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#launch-concurrency-and-the-port-handshake-lock`.)*

The harness prepares media before acquiring the host-wide port handshake lock.
This is the default for `QemuVM` consumers: smoke, gate, farm, pytest, and durable
checkpoint capture/restore. The accelerator and boot CPU admission rules remain
in force.

### Ownership and lock boundaries

1. Resolve the accelerator and acquire normal VM/CPU admission.
2. For Windows, briefly acquire the existing launch lock to run due cleanup and
   register the run's PID-owned staging directory. Cleanup protects live Linux
   owners even before their Windows QEMU process exists.
3. Prepare firmware variables, scratch/USB disks, and architecture media. Pin
   read-only media through the existing content cache. Each VM owns writable
   media. This work runs outside the port handshake lock.
4. Acquire the launch lock, choose hostfwd/GDB ports, bind transport listeners,
   spawn QEMU, and complete the serial/QMP handshake. Release the lock before
   waiting for guest boot. Bind-race retries replace ports and transport clients;
   prepared media is reused because these failures precede guest execution.

`ArchConfig.prepare_args()` performs media work; `network_args()` selects the
network ports. The existing `qemu_args()` interface still composes both for
callers outside `QemuVM`. Checkpoint restore prepares and verifies its pinned
media through the same lifecycle, without changing snapshot contents or rollback
checks. Preparation errors call normal teardown to release admission and remove
private staging.

Each `*_launch.json` now records `media_prepare_seconds`, `launch_seconds`,
`handshake_seconds`, and `launch_lock_held_seconds`. Existing
`launch_lock_seconds` means time waiting for the final handshake lock;
`cleanup_lock_seconds` records the earlier registration wait.
`media_prepare_seconds` includes that cleanup wait and `cleanup_seconds`.
`prepare_seconds` retains an aggregate of media preparation and process launch;
these component and aggregate timings must not be added together.

### Validation

Regression tests exercise concurrent preparation with real lock exclusion,
preparation-failure teardown, deferred network-port allocation, checkpoint
preparation before GDB allocation, and cleanup while a live harness is still
preparing media without a QEMU process. Existing hostfwd/GDB retry tests remain
in the tooling suite.

ARM64 checkpoint verification with the new lifecycle proved RAM, disk, all-vCPU
register, and guest InterruptTime rollback. A three-second host pause did not
advance the restored guest clock: 0.47 guest seconds elapsed during 0.611 seconds
of execution. Artifact:
`/tmp/vibeos-cli/20260919-232401-95ptqs7i-checkpoint-verify-saved/summary.json`.
Its 24.615 seconds of media preparation occurred outside the handshake lock;
launch plus handshake held that lock for 2.222 seconds.

An earlier launch of the **same checkpoint bundle** spent 21.198 seconds in
preparation while holding the global lock:
`~/vibeos-checkpoints/arm64-window-final/attempts/run-iejffl32/vm/arm64_launch.json`.
The new launch's 2.222-second lock hold above is the concrete improvement; it
is not a claim that an individual checkpoint restores ten times faster.

All three architectures and networking passed three post-change runs; screenshots
were inspected. Source checks passed at
`20260919-233405-5nuxximx-check-all`. All 57 `check-tooling` checks passed, including
the new regression tests; direct VM-module Ruff and Pyright checks also passed.
The first successful post-change run, including warm build refreshes, is
`20260919-233350-ptp9fsxi-gate-i386+amd64+arm64`.

### Execution trials

Each row ran the three desktop smokes plus networking with
`gate --no-build --no-lint --no-conformance --retries 0`. These are execution
trials, **not full landing gates**. Cold runs used a fresh
`VIBEOS_QEMU_WINDOWS_STAGING` directory; warm runs reused it. The benchmark's
Windows staging directories were removed afterward.

| Launcher | Cache | Wall seconds | Artifact directory under `/tmp/vibeos-cli/` |
|---|---|---:|---|
| Before | Cold | 68.824 | `20260919-232834-97pqmhj1-gate-i386+amd64+arm64` |
| Before | Warm | 76.220 | `20260919-233209-_gbsjr23-gate-i386+amd64+arm64` |
| After | Cold | 85.707 | `20260919-233648-dxmk4n7m-gate-i386+amd64+arm64` |
| After | Warm | 55.105 | `20260919-233913-gxzaz9mk-gate-i386+amd64+arm64` |

**No overall gate speedup is established by these samples.** Other workloads
shared the host: the old warm net launch waited 28.057 seconds for admission;
the new cold ARM64 launch waited 12.547 seconds. The freshness guard required
warm builds when switching harness versions. The UP/MP kernel hashes matched
across versions, but the rebuilt boot images did not; `media-comparison.json`
in the after/cold artifact directory preserves both hashes. These are not a
controlled comparison with identical media and host load.

The new cold desktop launches held the handshake lock for 0.620–1.129 seconds;
networking held it for 2.961 seconds. The cold run still spent 11.935–23.322
seconds preparing media outside the lock. The warm run's desktop lock holds
were 0.639–0.651 seconds, with networking at 3.052 seconds. Independent regression
tests verify that another preparation can actually enter during this phase,
while a second port handshake cannot enter the protected section.

The initial clean-build run
`20260919-231300-6ga54o15-gate-i386+amd64+arm64` verified all three builds but had
an ARM64 launch failure before the refactor was applied: QEMU stderr contained
`WSL ... UtilAcceptVsock:273: accept4 failed 110`, and serial never connected.
It is retained as a failed validation attempt, not a boot-time comparison.

### Remaining work

- Content-cache fill serialization is addressed by the subsequent
  [concurrent media-cache change](#concurrent-windows-media-cache-fills). Publication,
  pinning and pruning still share the original lock for compatibility.
- The separate detached `debug start` implementation in `gdbengine.py` still
  prepares media under the launch lock. Migrating it needs ownership protection
  for its detached staging and a verified bind handshake; it does not use the
  `QemuVM` lifecycle changed here.
- Native record/replay's additional trace transformation still happens during
  command assembly under the lock. It requires its own compatibility checks.
- Fatal-serial handling is another measurable performance task: the old-launcher
  warm trial `20260919-233008-ostze2gd-gate-i386+amd64+arm64` emitted an ARM64
  `BUGCHECK 0x1E` at PC zero, then waited 120 seconds of silence before reporting
  `KNOWN_FLAKE`. Detect terminal failures promptly while retaining the complete
  crash dump; keep these failed runs out of successful-boot timing comparisons.


## Port handshake (formerly check-result-reuse)

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#port-handshake-formerly-check-result-reuse`.)*

QEMU harness launches share a host-wide port handshake lock. It starts before
port selection and ends after QMP initialization succeeds. A failed launch is
stopped before releasing the lock. Guest boot and networking tests run outside
the lock, so parallel VMs remain parallel. Existing bind retries cover unrelated
Windows applications and older launchers that do not participate in the lock.
Both native and Windows builders participate; this also protects the scoped
Windows port-picker override from concurrent threads. Port-lock process tests
run every time check-tooling runs, including when other results are reused.
One launch also rejects duplicate candidate ports before assigning its forwards.

The CLI's standalone networking stage now passes `--skip-clean-build`, matching
the gate: smoke has already validated its media. The raw pytest clean-build
fixture previously rewrote the shared ISO while overlapping launches copied it.
A three-run probe caught two VMs with 44,040,192-byte and 35,586,048-byte ISO
copies against a 234,616,832-byte source; both stopped in the bootloader, while
the third completed all 15 networking tests. Their manifests were
`/tmp/vibeos-qemu-locks/1659809-1660401.json` and
`/tmp/vibeos-qemu-locks/1660217-1660987.json`; the failed probes were stopped by
their exact QEMU IDs after inspecting the copies. Raw pytest retains its explicit
clean-build behavior; CLI networking no longer starts a second writer.
Pytest boots write serial into their own work or artifact directory. Conformance
and networking pass a durable run directory before launching pytest; they never
parse the legacy per-architecture log. Serial draining fails immediately when
QEMU has exited instead of spending the remaining conformance timeout on a dead VM.
Windows staging uses 16 KiB buffered writes to a private temporary file, checks
the source identity and copied size, then atomically publishes it. The previous
`shutil.copy2`/`sendfile` path failed with ENOMEM in the 9p client under gate load;
the kernel reported order-4 allocation failures despite abundant reclaimable
memory. Failed or changing copies leave the previous destination intact.

The checks on built files (`vibeos-lint`, `src/binary.rs`) keep what they read from each file and what they
found in it in one store for the whole host, `~/.cache/vibeos/binary-facts` (`VIBEOS_BINARY_FACTS_DIR` moves it), so
one lane's work serves the others. There are two kinds of records:
- **Extractions**: a tool's output for a file, such as a disassembly. The key is content: the bytes of the tool and of the file, the
  arguments and the environment that can change the output. The path of the worktree is replaced by a placeholder.
- **Findings** (`findings-v2`): what one rule found in one file, before any baseline. Since batch 546 (`6ed689cd5d6`) the
  file's content is part of the key. Before, lanes that built the same module at the same place replaced each other's record; two finished
  builds checked in turn by five rules took 19 s, now about 1 s. A finding counts only if every extraction it was made from
  still has the same key.

Baselines and waivers apply afterwards in every run, so editing one needs no new analysis. Every built file is looked at each time, so new, changed and
deleted modules count at once. Records unused for 7 days go, then the oldest beyond 16 GiB of extractions
(`VIBEOS_BINARY_CACHE_DAYS`, `VIBEOS_BINARY_CACHE_GIB`) and 4 GiB of findings (`VIBEOS_BINARY_FINDINGS_GIB`).
A failed tool, a damaged record and a file that changes meanwhile are errors. `VIBEOS_LINT_FINDINGS_CACHE=0`
recomputes the findings, and `VIBEOS_BINARY_CACHE=0` reads no stored extraction.

`scan_struct_vs_clang`'s Rust-side probe results, and the clang probes it and
`scan_const_vs_clang` run, are shared by every worktree in the lint facts store, `<fleet root>/lint-facts` (beside `sccache`; `VIBEOS_LINT_FACTS_DIR`
moves it). Only derived facts live there, never build state. Keys are content only, never
mtimes: the bytes of the crate and every path dependency, Cargo.lock, cargo configs, the
toolchain (`rustc -vV`, `cargo -V`), the target, the probe's command line and env, the
inherited `CARGO_*`/`RUST*` env and the crate's standalone resolved features (`cargo
tree -p`). Inputs that build scripts declare (`rerun-if-changed`/`-env-changed`) are found
during the run and re-verified on every hit. Misses are checked in groups whose feature
resolutions agree, so cargo's feature unification cannot change a member's result. A
crate checked once anywhere, usually by the integrator's gate, is a hit in every lane with
the same bytes. A clang probe is keyed by the compiler binary's bytes, its command, working
dir and probe text (root-normalised), and re-verified against the content of every file in
its `-MD` list (for a fatal "not found", the include directories' listings). The binary
lint's flipped-TU clang runs (`scan_lost_functions`' `-E`, `scan_sign_compare_minmax`'s
`-Wsign-compare`) are cached the same way under `flipped-clang-v1`, storing stderr and the
rule's reduction of stdout (never the preprocessed text): a warm amd64 run of the two went
from 317 to 9 CPU-s with byte-identical output (2026-12-13). Entries are
zstd-compressed (clang diagnostics shrink ~15x). `VIBEOS_LINT_FACTS_CACHE=0` (or `VIBEOS_BINARY_CACHE=0`) bypasses it.
The daily round after a build (and `vibeos-cli prune --trim`) evicts it least recently used
first down to 2 GiB on disk, and `disk-status --sizes` reports it.

The source rules that judge each Rust file by itself (`vibeos-lint --list-one-file-rules`)
keep their findings there too, keyed by the linter and the file's path and content. A new
rule joins them with `one_rust_file()`; it must read nothing but its file.
`VIBEOS_LINT_FACTS_VERIFY=1` computes everything anyway and fails on a difference or a rule
that reads more. The gate does so once a day in each of its two parts of the source lints,
`source-early` and `source-deferred`, and at once with a new linter: a run leaves a note in
the store (`.verified-*`) for its linter, tree and set of rules, and vouches for nothing else.

`check-tooling` records successful checks under the Git common directory in
`vibeos-tooling-receipts`. A receipt covers the current source contents (including
uncommitted and new source), execution command, environment, Python packages,
compiler/tool identities and declared generated inputs. Source hashes cover the
whole tracked tree conservatively. The rustconv suite additionally fingerprints
this checkout's generated include trees; it never reads a sibling's headers.
Runtime/process controls, live object checks and fixtures with undeclared external
Cargo inputs continue to run. A changed merge gets a different key. Identical
inputs can reuse results across worktrees without sharing mutable build output.
The CLI replaces its own `PYTHONPATH` prefix when nesting commands or switching
worktrees. Without that, `gate` prepended the same path twice and unnecessarily
changed every tooling receipt key; integration also inherited the old lane path.
The live build-invalidation suite distributes its isolated temporary projects
over up to eight pytest-xdist workers (bounded by `lint_jobs()`). Install the
declared `.[qemu]` dependencies to provide xdist; a missing plugin fails the check.

Receipts expire after 24 hours and are published only after checking the inputs
again. Source/runtime changes during execution fail the check; generated headers
changing during a fresh run prevent publication of that suite's receipt. Output
reports how many checks were reused. `VIBEOS_TOOLING_CACHE=0` runs all checks
without reading or publishing receipts. Content verification deliberately avoids
timestamp-only shortcuts: it takes seconds, but removes repeated multi-minute
test executions in gate, submission preflight and integration.


## Concurrent Windows media-cache fills

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#concurrent-windows-media-cache-fills`.)*

Read-only media staging now copies different cache entries concurrently. Warm
hits can pin an existing image while an unrelated image is still copying. This
is the default in `backend.stage_readonly_file`, including smoke, gate, farm,
checkpoint, and the detached debugger's media staging.

### Locking and compatibility

- Hash the actual source on every call, as before.
- Check and pin existing entries under the original global `cache.lock`.
- On a miss, release the global lock, acquire a per-entry Linux flock, and
  recheck. Only one new launcher fills a particular entry at a time.
- Copy into a private directory while holding only the per-entry lock. Retain
  the existing 16 KiB writer and source identity checks.
- Acquire the global lock to atomically publish, pin, touch and prune. If an
  older launcher published first, use its immutable inode; never overwrite it.

The lock order is per-entry → global; no caller waits for a per-entry lock while
holding the global lock. Cleanup takes only the global lock. Linux lock files
remain permanent so a waiter cannot end up locking an unlinked inode.

Temporary directories use `.populate-v2-<linux-pid>-<random>`. Older cleanup only
recognizes `.fill-*` and therefore cannot delete a new fill while it runs outside
the global lock. New cleanup recognizes both formats and preserves a live
population owner even when `min_age=0`. Abandoned fills become eligible under the
normal age policy after their owner exits. A copy error removes its private
files without publishing or pinning a partial image.

### Verification

Tests exercise overlapping cold copies, a warm hit plus cleanup during a blocked
cold copy, same-entry deduplication, an older publisher winning the race, failed
copies, same-size/mtime source mutation, and a real child process dying mid-fill.
The latter also verifies automatic flock release, abandoned-file cleanup and a
successful subsequent fill. Existing writable-isolation and pin-aware retention
tests remain in place.

The controlled helper-level experiment and raw results are retained under
`/tmp/vibeos-media-cache-bench/`: `measure.py`, `baseline_backend.py`,
`candidate_backend.py`, and `summary.json`. It compares the prior committed
backend with the candidate using the same i386 ISO, amd64 ISO and ARM64 boot
image. It checks every output's SHA-256 and hard-link count and verifies that
inputs did not change. Three paired trials alternate implementation order,
using fresh Windows cache directories for cold trials and reusing them for warm
trials. Cold means an empty tool cache; operating-system page caches are not
flushed. A separate trial starts an unrelated cold copy before requesting a warm
hit. All benchmark-owned Windows directories are removed after use.

#### Staging measurements

| Trial | Previous cold batch | Concurrent cold batch |
|---|---:|---:|
| 1 | 46.503s | 24.153s |
| 2 (new implementation first) | 40.994s | 20.784s |
| 3 | 41.399s | 17.823s |
| Median | **41.399s** | **20.784s** |

Warm three-image batch medians were 0.313s before and 0.343s after. These are
helper-level staging measurements on a shared host, not whole-boot or full-gate
speedups. Parent-side monotonic timers measure complete calls; output hashes and
hard-link counts independently prove that the calls staged the requested bytes.

A warm hit requested after an unrelated cold copy began took **16.999s before**
and **0.152s after**. This isolates the head-of-line blocking removed by the
change. All input hashes remained unchanged and all copied output hashes matched;
the benchmark's Windows directories were removed.

#### Integration validation (2026-09-20)

Artifacts under `/tmp/vibeos-cli/`:

- `20260920-011436-jgaagd_x-gate-i386+amd64+arm64`: all three clean
  builds and desktop smokes passed; actual ISO/ARM64 image files verified.
  The gate process later exited 143 without a final summary; this is not a
  completed gate.
- `20260920-012146-hs78pf5g-gate-i386+amd64+arm64`: second desktop smoke
  on each architecture plus networking passed (execution-only gate).
- `20260920-012312-1ycsu90s-gate-i386+amd64+arm64`: third successful
  desktop smoke per arch, networking, conformance, source checks and difftest.
  ARM64 smoke recovered from `KNOWN_FLAKE` (BUGCHECK 0x1E, PC 0); networking
  and ARM64 conformance also required the existing classified-flake retries.
  Its final verdict remains `TOOLING_FAIL`, preserving the failed test result.

That tooling run exposed a replay progress probe resolving every `/proc` fd
through unrelated mounts. It now compares the kernel's symlink target directly,
with a regression check forbidding fd-target resolution. The other failure,
a host-lock announcement test, passed in isolation and in the full rerun.
After the probe fix, all **57 tooling checks passed**, with no cached checks
reused; the focused replay/cache suite also passed **100 tests**. Screenshots
from the first smoke round were inspected. These results establish component
coverage, not a clean-tree landing stamp; the merge queue must run its own gate.


## Execution measurements (2026-09-19)

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#execution-measurements-2026-09-19`.)*

The default remains Windows-host TCG. Read-only media reuse and Windows staging
cleanup are automatic for smoke, gate, farm, and debug launches. No environment
variable or special command is needed to benefit.

Follow-up: [launch concurrency and checkpoint preparation](#launch-concurrency-and-the-port-handshake-lock).

### Changes and measurements

Durations below use monotonic timers; filesystem wall-clock timestamps are not
a substitute on this host.

Read-only media is SHA-256 keyed, atomically populated, and hard-linked into each
run's private staging directory. Every launch hashes its actual input; matching
size/mtime alone cannot reuse stale media. Writable variables and scratch disks
are copied privately. Cache pruning retains 2 GiB plus pinned images. Active run
links survive cache-name removal. The existing source/media freshness checks
still run before a smoke.

An amd64 ISO took **8.596s** to populate the cache and **0.144s /
0.148s** to hash and pin on two subsequent calls (`/tmp/qemu-perf-cache.json`).
Real launch preparation, including other media and process setup:

| Architecture | Cold preparation | Next two preparations | Three desktop results |
|---|---:|---:|---|
| amd64 | 9.177s | 0.346s, 0.332s | pass / pass / pass |
| i386 | 9.486s | 0.336s, 0.334s | pass / pass / pass |
| arm64 | 9.298s | 0.482s, 0.456s | pass / pass / pass |

Artifact directories under `/tmp/vibeos-cli/`:

- `20260919-014923-mrfcuar9-smoke-amd64`
- `20260919-014924-9hs672e5-smoke-i386`
- `20260919-014952-51f5a_n6-smoke-arm64`

Other lanes were booting concurrently. The first amd64 launch additionally waited
12.684s for the host launch lock. These are preparation measurements, not a claim
of a proportional whole-boot speedup. All nine boots retained the explorer and
shell-ready checks and settle window; screenshots were inspected.

The warm-cache concurrent execution workload
`./vibeos-cli gate --no-build --no-lint --no-conformance --retries 0` completed in
**48.521s**, passing all three desktops and the default net suite. Individual
stage walls: i386 35.910s, amd64 38.535s, arm64 46.862s, net 48.485s.
Evidence: `20260919-015153-gdfj_7b9-gate-i386+amd64+arm64/summary.json`.
The same command with `VIBEOS_QEMU_WINDOWS_ACCEL=whpx` took **150 seconds**,
passed the desktops, and failed networking (13/15). Its net VM spent **64.071s**
waiting for the shared amd64 slot before launching. Evidence:
`20260919-015252-f31nrra2-gate-i386+amd64+arm64/summary.json` and
`smoke-net-a1/amd64-uefi-net_launch.json`. Both workloads used the same media,
cache and harness; this comparison includes the accelerator admission policy.

This is an execution benchmark, **not a full landing gate**: builds, source lints,
and kmtest conformance were excluded, and no push stamp was minted.

### Windows cleanup

`./vibeos-cli windows-cleanup` removed **179 abandoned paths** in six seconds.
Independent `du -sh /mnt/c/temp/vibeos-qemu` measured **53G before, 0 after**;
subsequent boots populated the new cache. Evidence:
`20260919-014330-4p7rk_rg-windows-cleanup-all/summary.json`.

Launches sweep at most once per five minutes. Only recognized tool-owned paths
older than one hour qualify; live Linux owners and Windows QEMU command lines
protect their media. The sweep shares the launch lock, refuses deletion when
Windows process inspection fails, leaves unknown files alone, and prunes
abandoned cache fills and unpinned cache entries. `windows-cleanup --dry-run`
provides a reviewable list. Completed runs still remove their own directory.

### WHPX disposition and remaining investigation

WHPX is **not promoted**. With the final cache/socket changes, amd64 desktop took
53.537s, then networking returned **13 passed / 2 failed** in 79.01s:
`20260919-014953-slb4fvi3-smoke-amd64`. Both inbound tests reached their listener
checks but timed out receiving data (`test_tcp_echo_roundtrip`,
`test_tdi_server_listen_accept`). The earlier spike's absent-listener diagnosis
therefore does not describe this run. QEMU stderr includes a WSAEventSelect
invalid-socket warning; that warning alone does not establish the fault's cause.

Before caching, three TCG amd64 desktops took 43.247/35.213/37.926s
(`20260919-012459-x103nk39-smoke-amd64`); WHPX desktops took 61.277/54.212/59.969s
(`20260919-012312-hq9vqnpt-smoke-amd64`, `20260919-012859-sp5beyqm-smoke-amd64`,
`20260919-013230-j7fc_ffs-smoke-amd64`). i386 TCG took
35.361/35.788/34.033s (`20260919-012615-l9q1jng4-smoke-i386`); WHPX's two
successful samples took 49.428/50.277s (`20260919-013107-30w8fqby-smoke-i386`).
These exploratory runs used an experimental copier subsequently rejected below;
load was not isolated. They supply no case for a WHPX speed advantage.

The all-15-setup-errors incident was a Windows QEMU crash, independently confirmed
by Application Event 1000: PID 77420 at 01:24:23, exception `0x40000015`, image
offset `0x61022b`. The minidump remains at
`C:/Users/Lambda/AppData/Local/CrashDumps/qemu-system-x86_64.exe.77420.dmp`.
The corresponding lane artifact is `20260919-012312-hq9vqnpt-smoke-amd64`.
Raw stack scanning found asynchronous QIO task/socket addresses; it is not a
symbolized unwind or a complete root-cause proof.

The harness unnecessarily requested `reconnect-ms=1000` for ready, single-session
listeners. QEMU's [socket client implementation](https://raw.githubusercontent.com/qemu/qemu/54e84cdc7a/chardev/char-socket.c)
selects asynchronous initial connection when reconnect is enabled. The harness
now connects synchronously and fails at launch if the connection cannot be made.
QEMU stderr is retained on disk, avoiding a full undrained pipe, and boot EOF
retains partial serial plus process status. Subsequent success does **not** prove
an intermittent host crash eradicated. Owed before promoting WHPX: identify the
inbound data failure, repeat network soaks without host crashes, then demonstrate
better gate/farm throughput.

Admission now resolves WHPX before acquiring slots; previously the default `tcg`
placeholder bypassed its cap. Net and UEFI variants now share their base-arch
lock. TCG remains parallel across processes. `smoke --repeat N` itself is
sequential; farm has one worker per architecture.

### Rejected experiment and checks

Increasing DrvFS copy writes from 16 KiB to 256 KiB reduced a copy from about
8.5s to 2.1s, but a later i386 launch failed with `ENOMEM`. Kernel diagnostics
independently showed an order-4 allocation failure in `p9_client_write` for a
256 KiB write while over 39 GiB was available. That diagnostic's PID differs
from the failed launcher, so it supports the mechanism without proving that
specific event. The final implementation retains 16 KiB writes and avoids
repeated transfers through caching.

All three architectures completed cold builds earlier in this session; warm
builds refreshed media after harness edits. Final build artifacts were checked
on disk. `./vibeos-cli check` passed
(`20260919-015035-4mmukf3c-check-all`), and all **56 check-tooling checks passed**.
Cache tests cover content changes with identical size/mtime, writable isolation,
warm reuse, pin-aware pruning, live-process protection, and failed inspection.
A subprocess regression writes 128 KiB to stderr and proves the launcher cannot
block on an undrained stderr pipe.

The final execution rerun also passed all four stages in 73.783s, including cold
cache fills after refreshed builds and concurrent fleet activity:
`20260919-015708-ovxdi2rn-gate-i386+amd64+arm64`. Final source check:
`20260919-020155-j6kzux3b-check-all`.

Repeated tooling validation exposed an independent fixture problem in
`tools/test_nested_cargo_deps.py`: the staticlib variant sometimes executed the
previous value (`33` instead of `60`, or `6` instead of `15`). The fixture now
orders edits after prior artifacts, following `test_build_invalidation.py`,
without sleeps or retries. It also has negative controls that omit nested
tracking and require the stale executable to remain stale. All four cases
passed. This fixes the test's timestamp ordering; it does not establish the
cause of any host clock anomaly or change shipping Cargo dependency logic.

After the fixture correction, the complete `check-tooling` rerun passed all
56 checks. The shipping QEMU modules also passed direct Pyright checking.

A separate 35-second probe subsequently observed `CLOCK_REALTIME -
CLOCK_MONOTONIC` drop **1,123.1 ms**, 9.27s into sampling. This confirms a host
wall-clock step independent of Cargo's reporting; its source is not established.
It also explains why filesystem timestamp differences must not replace the
monotonic benchmark durations. Host clock stability remains a separate follow-up.


## Durable checkpoints

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#durable-checkpoints`.)*

`vibeos-cli checkpoint` captures a stopped VM and resumes its saved execution in
fresh QEMU processes. It preserves the kernel image and CPU topology separately:
an MP kernel with one vCPU remains an MP-kernel run. This is general execution
layer tooling, not a special mode for the SMP lane.

### Use

```sh
./vibeos-cli build --arch arm64
./vibeos-cli checkpoint capture --arch arm64 --smp 1 --name before-window \
  --until '[SMSS] _main entered'
./vibeos-cli checkpoint inspect before-window
./vibeos-cli checkpoint verify before-window --pause-seconds 5
./vibeos-cli checkpoint run before-window --repeat 100 \
  --until 'shell ready' --timeout 30
./vibeos-cli checkpoint run before-window --gdb --until 'shell ready' --timeout 600
```

`--until` is a literal serial marker. Capture recognition is asynchronous, not an
instruction breakpoint: choose a marker sufficiently before the window. A run
passes only on **new** output after restoring; buffered serial is drained while
stopped. `--fail-on REGEX` overrides the default BUGCHECK/Rust-panic patterns and
wins if failure and success arrive in the same read. Timeout is a failed attempt,
not a pass. Deadlines and elapsed durations use monotonic time.

The store defaults to `~/vibeos-checkpoints`; `--root` selects another store.
Names cannot overwrite existing checkpoints. A bundle owns its qcow2 snapshots,
boot media, firmware, launch settings, available kernel/HAL binaries and symbol
indexes, capture transcript and provenance. Media and auxiliary files carry
SHA-256 hashes. QEMU executable/version identity is checked; Windows DLLs and
implicit ROM files are checked too. Use the same QEMU installation for restore.

The VM is stopped and saved, then QEMU exits to flush writable images **before**
export. The bundle is published by directory rename after all files are copied.
Restore verifies hashes, stages private writable copies, starts QEMU paused,
loads the snapshot and compares all-vCPU registers and CPU count before resuming.
It does not consult the current worktree's boot images or fall back to a new boot.
Read-only Windows media can use the ordinary content cache; writable images never
share a cache inode. Snapshot-bearing images are copied, never converted (image
conversion would discard the internal snapshots).

Normal admission, launch locking, process ownership, reaper and cleanup remain
those of `QemuVM`. Checkpoint stores inside Windows temporary staging are refused.
Named bundles are not automatically pruned. Windows cleanup only reclaims attempt
staging; the durable bundle remains outside it.

### Attempts, failures and debugger access

`attempts/run-*/` under the bundle holds the actual launch, QEMU stderr and serial.
Numbered attempt directories contain `serial.log` and `result.json`, with restore
and execution durations separately. A failed window additionally preserves CPU
state and a `failure/` checkpoint, naming its parent seed. If QEMU itself dies,
the command fails and reports that a failure snapshot could not be saved; logs
remain. Run `checkpoint inspect` or `checkpoint run --gdb` on a failure bundle's
full path to inspect it in another process.

`--gdb` prints the address and leaves the restored machine stopped. Attach with
a compatible GDB and continue when ready. Its timeout includes debugger time.
Use one attempt per debugger invocation: loading a snapshot with an attached
GDB client crashed Windows ARM64 QEMU during verification (11.0.50, Windows
Application Event 1000 at 2026-09-19 02:50:50, access violation). The CLI refuses
`--gdb --repeat N` for N > 1. Ordinary repeats do not attach GDB. The verifier
uses separate debugger connections around restores, and mutates known data
rather than firmware code or page tables. Debugger/JIT behavior after code
modification remains a separate unproven capability.

`checkpoint verify` deliberately changes guest RAM and scratch-disk bytes in a
private attempt, proves the changes took effect, then checks rollback. It also
checks all-vCPU registers and the guest's `SharedInterruptTime`: the value must
advance while executing, exclude a host pause, and return to its saved value after
restore. It needs a capture late enough for SharedUserData and the timer to exist;
an early firmware checkpoint remains usable but cannot pass that timer proof.
Disk reads use completed QMP backup jobs, not an external reader racing an active
qcow2 cache. HMP `qemu-io` prints its read result outside the QMP reply, so an empty
reply is not a disk-read witness.

### Supported configurations and limits

- Capture: Windows-host TCG on ARM64, amd64 and i386; native ARM64 TCG is wired
  through the same interface but has not yet been exercised in this lane.
- Multiple vCPUs stay multiple vCPUs. No switch to one vCPU or single-thread TCG.
- Networking is explicitly isolated with `-nic user,restrict=on`: local DHCP
  remains, outside connections are blocked. Removing ARM64's NIC changed the
  firmware boot path; leaving a disconnected NIC stalled the guest's network
  initialization. Neither is an acceptable default for checkpoint capture.
- Explicit network backends, USB passthrough, unknown external-state options,
  writable raw disks, backing chains, RR mode and hardware accelerators are
  refused. Restore cannot reconstruct a connection to an external peer.
- Freshness checks apply to capture. Pinned artifact checks apply to restore.
- Exact-PC capture, interactive checkpoint management and explicit retention
  commands remain follow-ups. Do not use Windows scratch cleanup to delete seeds.

### Retry is not deterministic replay

A checkpoint supplies the same starting state, not the same future CPU schedule
or external inputs. Repeated restores from one seed are correlated: preserve
multiple independently booted seeds when investigating a rare failure. Do not
count 500 restores as 500 independent boots. A failure checkpoint preserves the
faulted state, not the instructions that led to it.

The existing `vibeos-cli rr` path remains separate and unchanged. It requires
native TCG and one vCPU; the motivating ARM64 MP-kernel/one-vCPU case meets that
restriction. The playback stalls and debugger limitations documented in
`qemu-record-replay.md` still need resolution before promising deterministic
reproduction. Host NTP adjustments and guest virtual-clock replay are distinct.

### Evidence (2026-09-19)

Each following saved window reached `shell ready` on three restores in a fresh
QEMU process, with all-vCPU register equality checked before every continuation:

| Seed | Restore time | Execution from snapshot |
|---|---:|---:|
| ARM64 MP, 1 vCPU | 0.30–0.66s | 1.08–2.64s |
| ARM64 MP, 2 vCPUs | 0.57–0.72s | 1.20–2.36s |
| amd64 MP, 1 vCPU | 0.21–0.26s | 2.84–3.70s |
| i386 MP, 1 vCPU | 0.30–0.41s | 4.28–5.07s |

These are window timings, not whole-command timings: installation hashing and
initial private staging add startup cost, amortized over repeats. They are not a
measurement of any specific rare bug's reproduction rate.

Durable evidence lives under `~/vibeos-checkpoints/roundtrip-{arm64,amd64,i386}`
and `roundtrip-arm64-mp2-isolated/attempts/`. The one-vCPU ARM64 timer proof in
`roundtrip-arm64/attempts/run-8k681at8/proof.json` measured 0.47 guest seconds
across 0.636 execution seconds after a five-second host pause. i386's
`roundtrip-i386/attempts/run-k228rtju/proof.json` measured 0.50 guest seconds across
0.510 execution seconds after a three-second pause. Both also proved RAM and disk
rollback. A deliberately triggered failure oracle preserved an amd64 failure
bundle in `roundtrip-amd64/attempts/run-u6nvxfo1/0001/failure/`.
The two-vCPU destructive proof is
`roundtrip-arm64-mp2-isolated/attempts/run-hf7ocfle/proof.json`: RAM, disk,
both vCPUs and timer rollback passed; 0.45 guest seconds advanced across 0.608
execution seconds after a five-second host pause.

QEMU references: [VM snapshots](https://www.qemu.org/docs/master/system/images.html#vm-snapshots),
[record/replay](https://www.qemu.org/docs/master/system/replay.html),
[QMP block jobs](https://www.qemu.org/docs/master/interop/qemu-qmp-ref.html).


## Native test-infrastructure mechanisms

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#native-test-infrastructure-mechanisms`.)*

`tools/test-infra` provisions the pinned stable `vibeos-test` binary. The existing
`vibeos-cli` commands and Python test APIs are compatibility entry points;
`tools/qemu_infra_compat.py` owns the typed transport, and
`tools/qemu_infra_runner.py` binds CLI configuration and Run/Stage presentation.

The native modules own these mechanisms:

- `vibeos-build::provenance`: Git/content fingerprints, source/dependency closure,
  copied PE evidence, artifact references, stamps and freshness refusal. Build and
  test consumers use the same implementation.
- `verdict`, `debugcon`, `conformance`, `ladder`, `smoke_checks`: serial decoding,
  crash precedence, symbol resolution, assertion identity and baseline ratchets,
  guest verdicts and requested hardware checks.
- `publication`: verified local byte publication, immutable cache pins and pruning.
  Windows wrappers retain strict Windows-visible path validation.
- `config`, `media`, `backend`, `protocol`, `admission`, `vm`, `lifecycle`: launch
  plans, media preparation, QMP/serial streams, shared admission and VM ownership.
- `smoke`, `smoke_run`, `ladder_watch`, `farm`, `conformance_run`: bounded watches,
  launch retries, repeated boots, payload admission, sweeps and farm workers.

Use the native modules for new testing mechanisms. Python may adapt existing CLI
arguments, configuration and reports; it must not grow a second implementation of
the migrated algorithms. The resource JSONL connection owns its sessions. Metadata
connections are separate so a long VM watch cannot block an unrelated metadata
request. Source changes invalidate a connection rather than mixing implementations
inside a live session.

The VM guardian runs independently of the API process. It holds admission leases
until cleanup is confirmed and identifies Linux processes by their incarnation,
not a name match. Windows cleanup uses the recorded QEMU UID. An explicit debug
handoff transfers ownership. Existing host-jobs and hostlock capacity policies
remain authoritative; the native implementation speaks their existing protocols.
Admission timeout refuses launch. It does not run a VM without a lease.

`record_replay`, `pc_sample`, `replay_sample`, and `diagnostics` own trace
transforms, media/shape/finalization guards, replay decoding, per-vCPU sampling,
symbol attribution, and guest-state fingerprints. VM diagnostic workers execute
`vibeos-test --diagnostic-worker` directly with the existing parent-death and
sidecar-health checks. Each sampler publishes its own result JSON; concurrent
workers share only an append-only diagnostic log. Python modules retain
compatibility DTOs and QMP bindings;
there is no Python fallback. Replay events cross that compatibility API in bounded
pages; native divergence checks stream the trace directly. RAM fingerprints stream
through a FIFO in 1 MiB chunks and preserve Python's BLAKE2b-8/zlib artifact format.

`rr_cli` owns trace lookup, retention, transcript normalization/comparison,
quiescence, and progress monitoring. A quiescence timeout refuses finalization.
`rr_commands` now owns all nine RR command workflows and report presentation,
including record finalisation, replay refusal, serial verification, divergence
coverage and retention. `rrcmd.py` adapts arguments and execution/display I/O;
commands still use the same guarded smoke/conformance entry points.

Native tests run with:

```sh
cargo test --offline --locked --jobs 1 \
  --manifest-path tools/vibeos-test/Cargo.toml \
  --target-dir .cache/vibeos-build/target -- --test-threads=1
```

`vibeos-cli check-tooling` includes this suite alongside the build/codegen native
suites and the existing Python fixture tests. Full validation also requires the
source gate and real desktop smoke on i386, amd64 and arm64. Native unit controls
alone do not establish boot compatibility.

Standalone file transports evaluate caller liveness predicates through explicit
callbacks inside native waits. Required serial-log failures stay visible to every
consuming read before a marker can succeed; the drainer preserves raw evidence
until teardown. Command reports carry an explicit timeout bit, including when a
program itself returns exit code 124.

Payload specifications are parsed by `vibeos-build::payload_spec` for build and
smoke consumers. `vibeos-test::payload` owns launch/idle budgets, verdict-line
completion, silence samples, serial-triggered screenshots, render deltas, input
scripts, retries, VM survival checks and concurrent HTTP body/accounting checks.
`tests/qemu/test_payload.py` supplies VM I/O and pytest outcomes. Rendering uses
native PPM decoding and PNG publication, so missing Pillow cannot skip a gate.
The modrun host grader is native too; unknown providers or graders fail loudly.

Payload media staging, borrowed-output rebuilds, cross-architecture guest build
receipts and complete PE closures live in `vibeos-build`.

`vibeos-test::characterize` owns the apitest characterization loop, worst-result
merging, fault attribution and cumulative same-suite stop guard. Its Python entry
point retains CLI parsing and uses the existing command/report bindings. Each
round supplies its own `VIBEOS_ARTIFACT_DIR`; a missing serial is an error, never
a reason to select the newest unrelated pytest log. Evidence is archived before
quarantine writes, and an archive failure or existing destination fails loudly.
The payload drain, pytest and VM watchdog bounds remain 7200, 7800 and 8400 seconds.
Reproduction runs retain their partial-coverage warning and quarantine opt-out.
Resolved timeouts and failed launches cannot be accused of a later bugcheck merely
because they have no exit marker; only a still-in-flight row is eligible.

Wine `todo_wine`/`todo_wine_if` source attribution lives in
`vibeos-test::wine_failures`; the report entry point only formats native results.
Chrome's host installation provider joins hostapps, vendor drivers and Pi Wi-Fi
under `vibeos-build::payload_providers`, so native payload builds accept its
`binaries_from` entry without executing Python providers.

Physical Pi 4/5 bench controllers, doctor checks, staging and boot verdicts live in
`vibeos-test::bench*`. They consume the maintained arm64 build configuration and
use `vibeos-build::provenance` before staging. Shell scripts retain external device
commands. Python entry points adapt CLI options and reports.

`tools/bench-infra` provisions portable `vibeos-bench` services: raw Pico TCP UART
capture, serial arrival-time reports, read-only HTTP ranges and TFTP transfers.
HTTP and TFTP run as Windows executables because the Pi cannot reach WSL NAT.
`tools/bench-infra --windows-path` builds the Windows LLVM target; install its
pinned standard library with `rustup target add --toolchain 1.100.1
x86_64-pc-windows-gnullvm`. The Linux and Windows caches have separate publication
locks and source receipts. Native bench tests run through `check-tooling`.

Bench leases remain shared with existing device tools, including the conservative
Pi 4/OptiPlex alias. Unreadable or corrupt lease state refuses control; inspect it
and use an explicit force-drop to recover it. Native serial receipts include the
Linux process start ticks, configured host and capture directory so a reused PID
cannot validate another listener. Hardware validation still requires a real lease,
fresh payload, new serial slice and HDMI evidence; host fixtures do not substitute
for a physical boot.
Serial desktop verdicts require both `[EXPLORER] _tWinMain entered` and `shell ready`.
Win32k's earlier `shell ready` line alone is insufficient; panic/bugcheck output
in the same slice takes precedence over success markers.

Service mutations take the bench lease and a per-bench service lock. Windows
launchers publish full process ownership before the controller confirms listening
sockets; Linux interop launch stubs are then reaped independently of the server.
CIM start times are compared at their microsecond precision against opened Windows
process handles. Firewall migration changes only the application filter of the two
existing named Pi 4 rules and verifies that their network scope is unchanged.
`pi4 services recover --pid PID --started TICKS` explicitly recovers an interrupted
native launch after inspecting that exact process; ordinary commands refuse an
unowned matching process. `--allow-stale` remains an explicit bench debugging
override and is recorded in payload manifests; it cannot bypass a broken provenance
oracle or a lease refusal.

When physical gear moves between boards, set `VIBEOS_BENCH_LEASE` to its original
lease name alongside the destination board's plug/Pico configuration. This keeps
both board names contending for one physical resource; it does not change which
board owns the payload or logs. For the Pi 4 gear's existing conservative alias,
that shared lease name is `optiplex`.

Bulk RAM capture uses FIFO readiness polling and a bounded transfer deadline;
interactive QMP requests recover their normal timeout after each transfer.
`rr record` publishes `record-diagnostics.json` separately from trace finalisation.
Requested RAM/PC sampling must produce valid rows, and a worker error fails the
command even if earlier samples exist. A guest bugcheck can still yield a useful,
successful recording when the requested host diagnostics completed. Host sampler
failures propagate as diagnostic errors rather than guest-death classifications.

Smoke refreshes its watch configuration from the launched VM's handles, so
record/replay's extended watchdog budgets reach the outer watch as well as the VM.
A control reproduces the pre-launch/post-launch configuration mismatch.

On `15634cca5810`, a real ARM64 recording reached desktop with 12 RAM fingerprints
and 108 PC samples. Independent Python zlib/BLAKE2b8 decoding verified all 883
unique RAM chunks. Trace: `~/vibeos-rr/native-diag-bulk-20261106-1634-arm64`;
boot evidence: `/tmp/vibeos-cli/20261106-163427-aioj3w4p-smoke-arm64`.
Trace finalisation and recording diagnostics passed; this records evidence about
recording, not a claim that playback reached desktop.

Finite replay comparison workers finish before smoke tears down a desktop VM;
continuous PC workers remain tied to VM lifetime. The VM lifetime watchdog still
bounds comparison completion, and worker failures remain diagnostic errors.
A finished comparison loop is not proof of equivalence: uncertain, skipped,
empty or partially compared fingerprint sets produce an inconclusive verdict and
CLI exit 2. `all_matched` requires every requested fingerprint to match exactly.

The completion/coverage fixes were exercised on `96011f9acf7` with
`rr diverge native-diag-bulk-20261106-1634-arm64`. The replay reached both desktop
markers; raw serial has no bugcheck or Rust panic, and its saved screenshot shows
the desktop. Evidence: `/tmp/vibeos-cli/20261106-165507-rnywt0u4-smoke-arm64`.
Smoke waited 32.677 seconds after desktop settling for the finite checker.
The final verdict has `completed: true`, four exact matches, seven inconclusive
pause-time I/O checkpoints, and one skipped checkpoint (already past its icount).
There are no unprocessed checkpoints or definitive mismatches. CLI exit 2 and
`all_matched: false` correctly leave full equivalence unproven. The prior run's
false-success output is in `.cache/build-infra/diagnostics-rr-bulk-diverge.log`;
its verdict was preserved at
`~/vibeos-rust-staging/diagnostics-20261106/diverge-before-completion-fix.json`.

Follow-up work: arm the first replay checkpoint before it can be passed, and
make pause-time I/O checkpoints comparable without weakening the inconclusive
classification. The RR coordinator has since moved into `rr_commands`. Shared CLI
configuration, argument parsing, subprocess ownership, artifact publication and
summary rendering now live in `vibeos-build::{cli_arguments,cli_artifacts}`.
`vibeos-test::tooling` plans and schedules tooling checks; the build library owns
its locked content receipts. Python supplies interpreter/package discovery facts
and retains Namespace/Run/Stage DTOs for existing callers. Failure-signature policy
is shared through `vibeos-test::cli_report`.

Build/gate composition now lives in Rust: `vibeos-build::cli_build*` owns build
preflight, reconciliation, generated-header barriers, target passes, immutable-store
acceptance and provenance. `vibeos-test::{gate_run,gate_child,gate_stamp}` owns
pipelining, child verdicts, serial lane retries and push stamps. The existing
host-jobs broker remains the admission authority. Python compatibility objects
and adapters hold external lease/context/task handles and pass data; they do not
choose build stages or gate retries. Canonical toolchain provisioning is native.

A gate with `--no-lint` cannot mint a push stamp. Requested conformance/network
lanes fail visibly when their implementation, payload or baseline is unavailable;
they are recorded as ungraded rather than silently omitted. Child consoles,
command output and incomplete-run markers remain durable. Gate child launch failures
retain the OSError compatibility contract; a program returning 127 is a separate outcome.

Host-job process-contract fixtures now own a private process group through an
EOF guard. Unwinding or killing the test owner closes the ownership pipe; the
guard kills only that pinned group before fixture-directory removal. A regression
control panics with a live barrier child and requires its captured output to reach
EOF. A separate before/after probe reproduced the old failure masking: the test
process was already a zombie with exit 101, while inherited output descriptors
kept the outer subprocess waiting. Evidence is in
`~/vibeos-rust-staging/host-jobs-flake-20261106/results.json` and adjacent probe logs.
The process-contract timeout remains 270 seconds. Batch 128's original tooling
log confirms Cargo had already returned 101 when Python timed out on its pipes.
The original was supplied at
`/tmp/claude-1000/-home-curi-Projects-os-playground-vibeos-integration/7678f5f2-0201-4aed-b78e-717263573b59/scratchpad/tool128e.out`;
a durable copy and its SHA-256 receipt are at
`~/vibeos-rust-staging/host-jobs-flake-20261106/batch128-tooling.out` and
`batch128-evidence.json`. Batch 128’s initiating Rust test remains unidentified because
pytest truncated the captured output. Any recurrence still needs that underlying
failure investigated; the fixture guard now lets the actual test failure reach
the caller rather than being masked by a pipe timeout.

The 2026-11-07 cold gate at
`/tmp/vibeos-cli/20261107-035206-lPZuDY-gate-i386+amd64+arm64` exposed a later
process-contract failure without the pipe hang:
`queued_compilers_fill_the_pool_and_report_run_ownership` saw 22 of 24 ownership
records. Its eight-active-worker assertion passed, but it assumed every queued
launcher had registered after a 100 ms sleep. The fixture now waits for all 24
registrations, preserving the eight-active-worker and ownership assertions.
A control holds two launchers before broker entry until the other 22 are visible;
it reproduces the old 22-versus-24 failure and passes with the registration barrier.
All 19 unit and 17 process tests passed in the isolated control crate. The outer
270-second timeout is unchanged. Evidence, the captured failure and SHA-256 receipt
are under `~/vibeos-rust-staging/overnight-cli-20261107/host-jobs-registration/`.
This identifies the later failure; the truncated batch 128 log cannot establish
whether its initiating test was the same one.

That cold gate passed all three cold builds, desktop boots on all three arches
and amd64 BIOS, network, conformance, storage, source/artifact checks and difftests;
only the tooling fixture failed. ARM64 storage recovered on retry. Its first
attempt lost time to a 120-second port-handshake wait, then pytest’s global
300-second timer interrupted the boot RPC before host readback. The raw serial
already contained `[STORTEST] ALL OK` and both desktop markers. Storage now uses
the gate’s existing supervised 900-second process-tree deadline instead of that
competing pytest timer. The VM’s operation deadlines and storage assertions remain
in force. A failed diagnostic snapshot preserves the original boot exception.
The isolated timer control fails with the inner timer, passes with the owned
deadline, and still terminates a hung child at the outer deadline. Results are in
`~/vibeos-rust-staging/overnight-cli-20261107/stortest-deadline/`.


## WHPX bring-up status

*(Absorbed 2026-12-10 from `docs/engineering/qemu-execution-layer.md#whpx-bring-up-status`.)*

**Goal:** boot our x86 guests under `-accel whpx` (Windows Hypervisor Platform — real
hardware virt on the Windows host) instead of TCG, for seconds-not-minutes x86
boot/smoke/gdb cycles. This is the doc that `tests/qemu/backend.py` and
`tests/qemu/cli/config.py` reference. arm64 is out of scope (WHPX is x86-only).

Status: **2026-07-10 — BOTH arches boot to desktop under WHPX in ~1 min**
(i386 52s, amd64 ~1min to `shell ready` + net suite at the pre-existing 13/15).
2026-07-03 got both arches booting (freeldr Rust varargs; `kernel-irqchip` per
arch) but the boot took 5+ minutes: OVMF read the livecd over IDE PIO and every
2-byte port read is a WHPX VM exit. 2026-07-10 attached the boot CD via
**ich9-ahci** under whpx (`rewrite_accel` in backend.py) so OVMF DMAs it — and
then fixed the SIX stacked guest-side blockers the never-before-exercised AHCI
path exposed (2 uniata-rust mistranslations, hal-rust 32-vs-64-byte config
read, hal-rust `KiI8259MaskTable` USHORT-vs-ULONG extern → level-interrupt
livelock, freeldr UEFI PCI description node + InterruptLine/ELCR firmware
completion). Full war story: field manual **§9.46**. Default accel stays `tcg`
until whpx smokes prove reliable across repeats; flip via
`VIBEOS_QEMU_WINDOWS_ACCEL=whpx`.

### How to run it

```bash
VIBEOS_QEMU_WINDOWS_ACCEL=whpx ./vibeos-cli smoke --arch amd64   # or --arch i386
VIBEOS_QEMU_WINDOWS_ACCEL=whpx ./vibeos-cli gdb start amd64      # live instance, serial in staging dir
```

Plumbing (see `tests/qemu/backend.py`): `rewrite_accel` swaps `-accel kvm` →
`-accel whpx,kernel-irqchip=off` (irqchip=off REQUIRED) and drops `-cpu host`
(faults OVMF under whpx). WHPX lives only in `qemu-system-x86_64.exe`, so i386
guests run on the 64-bit emulator. `whpx_available()` probes
`Win32_ComputerSystem.HypervisorPresent` via CIM.

### History — the two original blockers (both root-caused 2026-07-03)

The spike's institutional memory was "i386 hangs at freeldr stack-switch; amd64
BUGCHECKs 0x9 at uniata DMA". Both reproduced; neither is what it looked like.

#### i386 "freeldr stack-switch hang" — FIXED (Rust varargs array-by-value)

`[freeldr] Switching stack...` is merely the **last ConOut message before the TUI
menu takes over the screen** — everything after it is serial-silent by design, so
any later wedge "looks like" a stack-switch hang.

The real wedge: `TuiDrawMenuTimeout` (`sdk/lib/rust/freeldr-rust/src/tuimenu.rs`)
passed `UiTimeText` — a `[CHAR; 260]` static — **by value** into the C-variadic
`RtlStringCbPrintfA("%s %d", ...)`. Rust arrays do NOT decay to pointers like C
arrays: all 260 bytes were copied into the i386 varargs stack area, and `streamout`'s
`%s` read the first 4 bytes ("Seco" of "Seconds until highlighted choice…") as the
string POINTER → `strnlen(0x6f636553, SIZE_MAX)` over unmapped guest-phys.

- Under **TCG** unmapped reads return instantly → the scan terminates fast →
  latent for months (menu just renders garbage nobody looked at).
- Under **WHPX** every probe of unmapped guest-phys is a VM exit (~µs) → the
  4G-iteration scan ≈ 12 hours → "hang". Diagnosed by gdb-attaching to the wedged
  guest (register reads work under WHPX even where soft breakpoints don't) and
  sampling the spinning PC (counter advanced ~100k/s between samples).

Fix: `UiTimeText.as_ptr()` at both call sites (tuimenu.rs:196/205). A crate-wide
scan for the same anti-pattern (array-typed ident passed bare to a variadic) found
no other real instance. **Result: i386 boots to `[EXPLORER] _tWinMain` under WHPX.**

Gotcha class for the field manual: **Rust → C-variadic calls never decay arrays.**
Any `[T; N]` passed to a `...` extern must be `.as_ptr()`d. On amd64 this bug hides:
the Win64 ABI passes >8-byte aggregates by reference, so the callee accidentally
receives a valid pointer.

#### amd64 "BUGCHECK 0x9 at uniata DMA" — FIXED (`kernel-irqchip=on`)

Reproduced deterministically with no gdb attached:
`*** BUGCHECK: 0x00000009 (P1=<pool lock>, P2=0, 0, 0)` right after
`IopInitializeBuiltinDriver: uniata.sys` + scsiport's "DMA is not supported yet"
(the DMA message also appears in green TCG boots — it's noise, not the trigger).

Drill-down (instrumented every 0x9 assert with a site id + CR8 resampling):
the firing site is `KeReleaseSpinLockFromDpcLevel` — the ACQUIRE passed at
DISPATCH+, the RELEASE of the same pool lock (scsiport's
`DeviceExtension->SpinLock`, via the `ScsiPortIoTimer` DPC path) read CR8=0,
persistently (8/8 samples). CR8 collapsed *inside* the critical section, which
does IDE port I/O → VM exits.

**Root cause, proven by an in-guest probe** (one-shot in the first DPC
interrupt: `mov cr8, 12` → `in al, 0x80` (one port-I/O exit) → read CR8 back,
×1000, interrupts disabled):

| irqchip | CR8 writes lost across one port-I/O exit |
|---|---|
| `kernel-irqchip=off` | **1000/1000** (readback = 0) |
| `kernel-irqchip=on`  | **0/1000** |

With `kernel-irqchip=off`, QEMU emulates the APIC in userspace and round-trips
the TPR through a lazy cache (`vcpu->tpr` / `cpu_get_apic_tpr` in qemu
`target/i386/whpx/whpx-all.c`); the guest's CR8 write never reaches that cache,
and the exit path restores the stale value — **guest CR8 is reset to 0 on every
VM exit**. amd64 NT keeps IRQL *in* CR8 (`mov reg, cr8` in
`ntkrnl-sys::ke::KeGetCurrentIrql`), so every raised IRQL silently collapses at
the first exit; the only place that *notices* is the first asserting release —
hence the deterministic "uniata" signature (ScsiPortIoTimer is the first DPC
that asserts inside an exit-heavy critical section). i386 is immune because its
PIC HAL keeps IRQL in memory, which is why i386 boots fine under the same flag.

Fix: `rewrite_accel` now emits a **per-arch `kernel-irqchip`**: `on` for amd64
(Hyper-V's in-kernel APIC — TPR/CR8 handled natively by the hypervisor), `off`
for i386. i386 must stay `off`: its UP kernel drives the legacy 8259 PIC and
keeps IRQL in memory (immune to the CR8 bug), and under `irqchip=on` it wedges
mid-boot (last serial: NETSTACK self-tests) — while under `off` it boots to
explorer. The old "irqchip=off is REQUIRED" lore came from the original spike
against an older QEMU; on QEMU v11.0.0-dev (weilnetz 2026 build) it's per-arch
as above. `VIBEOS_WHPX_IRQCHIP=on|off|split` overrides for experiments. amd64
boots to `shell ready` with this alone — no guest change.

### Other WHPX findings

- **Firmware CD I/O is glacial under WHPX**: OVMF's ATA/ATAPI driver reads the
  livecd via PIO port I/O (port 0x170/0x177 secondary IDE) — every 2-byte read is
  a VM exit. The uefildr file-load phase takes minutes (vs seconds under TCG's
  fast port I/O) and is serial-silent, so the x86 smoke defaults (120s silence
  watchdog / 360s boot timeout) false-abort a healthy whpx boot. `vm.py` now
  scales both when accel resolves to whpx (silence ≥420s, timeout ≥900s).
  Future speedup options: attach the CD via AHCI for the firmware phase (OVMF
  AtaAtapi in AHCI mode does DMA), and/or treat debugcon growth as liveness.
  The kernel phase is FAST once booted (hardware virt).
- **Build-system false-fresh found by this spike** (fixed in
  `reactos-link/src/lib.rs`): cargo-driven modules emitted explicit
  `rerun-if-changed` lines, which disables cargo's default package watching —
  an edit in a transitive path-dep (ntoskrnl-rust behind the kernel-rust
  umbrella) left `vibeos-cli build` printing success while shipping a STALE
  ntoskrnl.exe. reactos-link now watches every workspace crate's `src/`.
- ✅ **FIXED (verified 2026-07-11):** the gdb engine now sets the stub arch correctly for
  an i386 guest under WHPX — `gdbengine.py` emits `set architecture i386:x86-64` when
  `run.arch == "i386" and run.accel == "whpx"` (the guest runs on `qemu-system-x86_64.exe`
  whose gdbstub speaks i386:x86-64), so `vibeos-cli gdb inspect` verbs no longer fail on the
  'g' packet. (Was: manual `gdb-multiarch` + `set architecture i386:x86-64` workaround.)
- gdb attach to the whpx gdbstub works for register/memory reads; each
  attach/resume does a full register writeback from QEMU's (possibly stale) CPU
  state — treat CR8 as suspect after any attach.
- `-no-reboot` + `whpx`: a triple fault would exit QEMU (good for harness verdicts).

### Remaining work — the amd64 net suite under whpx (13/15)

With the savevm degrade in place the net suite runs: **13/15 pass** under whpx.
The two failures are the INBOUND-connection tests (`test_tcp_echo_roundtrip`,
`test_tdi_server_listen_accept` — host connects into the guest via slirp
hostfwd; the outbound TCP/ICMP/DNS tests all pass, so the guest RX path works).
Evidence so far:

- One full-suite run: both failed at `s.recv()` timeout with the VM up and the
  guest's echo listener announced.
- A same-boot serial breadcrumb on a later run: `[NETSTACK] TDI server: LISTEN
  did not complete 0xc00000b5` (STATUS_IO_TIMEOUT) — the guest-side TDI listen
  endpoint itself sometimes fails to come up under whpx.
- ~~Isolated re-runs were blocked by the amd64 service-startup wedge~~ →
  **A/B now CLEAN (verified 2026-07-11), and the answer is: the inbound failure is
  GENUINE, not a wedge/ordering artifact.** With the wedge fixed (§9.13), an isolated
  `-k "test_tcp_echo_roundtrip or test_tdi_server_listen_accept"` run boots the VM fully
  under whpx (388 KB serial, "Boot complete") — but **both guest listeners never announce**:
  `MARK_ECHO_READY` absent ("guest never announced the echo listener") and the kernel TDI
  server never announces listening on `:8888` (`MARK_TDI_SRV_LISTEN` timeout). So the
  guest-side **inbound-listen path itself fails under whpx** (matches the earlier
  `LISTEN did not complete 0xc00000b5` breadcrumb), while the *same* tests pass on the
  default TCG backend — i.e. this is a **whpx-specific inbound-listen bug**, still open.
  Suspect: the netstack listen/accept bridge (TDI_LISTEN pends → smoltcp finishes the
  handshake → completes the pended IRP) behaves differently under whpx's `kernel-irqchip=on`
  amd64 APIC timing. Note: direct `pytest tests/qemu/test_net.py` needs `--timeout 900`
  under whpx (the default 300s kills the session fixture during the slow firmware phase).

### Perf notes (why we still want this)

i386 whpx: firmware+freeldr PIO phase slow (~2-4 min), kernel-to-explorer fast;
total wall ~5 min with most of it in the CD-PIO phase — fixable per above. TCG
i386 smoke is ~2 min total but burns ~4 host cores at 100% for the duration;
whpx's kernel phase uses a fraction of that. Proper numbers once amd64 boots.
