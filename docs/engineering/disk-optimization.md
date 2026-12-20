# Disk optimization, September 13, 2026

Follow-on, now ON BY DEFAULT on all three architectures (since 2026-10-16): [immutable build artifacts across lanes](immutable-build-artifacts.md).
That design covers cross-worktree reuse, dependency identity, reader lifetime, retention,
and phased implementation. The storage changes below remain worktree-local.

Direct CMake static-library builds now use four Cargo target directories per
architecture and worktree. 111 declarations were migrated with
`tools/migrate_rust_storage.py`; the outer Cargo link coordinators and their
nested builds retain separate storage. No debug settings changed.

Each static library still has its own `cargo build -p` invocation. Cargo feature
unification follows the packages selected in an invocation, not previous builds
in its output directory ([Cargo features](https://doc.rust-lang.org/cargo/reference/features.html)).
Sharing a directory serializes its Cargo invocations. Four shards preserve some
parallelism; a configure-time ownership check rejects duplicate primary archive
names, preventing competing owners from replacing an unhashed archive before
CMake copies it. No output is linked or shared across worktrees.

`./vibeos-cli build --arch i386 --rust-storage-shards 0` selects the former layout;
`--rust-storage-shards 4` selects the new layout. This setting persists in that
architecture's CMake cache. New configurations default to four. A clean build
removes discovered obsolete targets and rebuilds the selected layout.

## Extent dedup on XFS (since 2026-11-01)

The fleet's home (`/home`, `/tmp`, `/var/tmp`) is on an XFS data disk with `reflink=1`,
mounted at `/data`; the root filesystem is a separate small disk. Duplicate bytes across
lanes are shared at the extent level, never by hardlinks:

- **`vibeos-dedup.timer`** runs `/usr/local/sbin/vibeos-dedup` every 3 hours (at :15, with up
  to 10 minutes' random delay): an incremental `duperemove -dhr` over `/data/home/curi`, with
  the hashfile `/var/lib/duperemove/data.hash` and the lock `/var/lib/duperemove/data.lock`,
  at idle CPU priority, with its reads capped at 60 MB/s by the cgroup (`IOReadBandwidthMax`),
  and it skips itself within an hour of the last pass. **`IOSchedulingClass=idle` does nothing
  on this host**: idle I/O priority needs the BFQ scheduler, and the WSL kernel offers only
  none/mq-deadline/kyber. Before the cap, back-to-back passes (every build started one) held
  the fleet at about 60% iowait; stopping the pass took iowait to 0-1% within a minute
  (2026-11-01). Each run logs one line: `sudo journalctl -u vibeos-dedup`.
  The first two passes, after the wind-down had already deleted every build output, freed
  40 GB and then 18 GB.
- **`vibeos-cli build`** starts that service as its last stage (`dedup`), without waiting:
  a fresh build is the biggest batch of new duplicates, because the shared compiler caches
  make lanes' outputs byte-identical. A pass that is already running makes the start a
  no-op. The stage is skipped on a host without the unit.
- **Copies clone.** On the same XFS, `copy_file_range` (Rust's `fs::copy`, and the artifact
  store's `_clone_or_copy`) and `cp` (Ubuntu 24.04 defaults to `--reflink=auto`) share
  extents instead of writing new blocks.

Why this is safe beside live builds, when hardlinking was not: every file keeps its own
inode, a link count of 1, and its own mtime and ctime (checked: a dedup leaves all of them
unchanged), so cargo and ninja freshness and the `ISOLATION_FAIL` link-count preflight see
nothing. The kernel's FIDEDUPERANGE compares the bytes under the filesystem lock before it
shares a range, so a file written mid-pass just fails the compare, and a later write to a
shared file gets private blocks. The two failures that retired hardlinking were a shared
inode truncated under a sibling's mmap, and shared timestamps; extent sharing has neither.

**Always dedup read-only (`duperemove -A`, as root).** By default duperemove opens every
file read-write, and Linux refuses to exec a binary that something has open for writing
(`ETXTBSY`, "Text file busy"). The first pass kicked by a build broke the next build that
way: arm64 failed exec'ing `vibeos-codegen` (2026-11-01). Measured on this disk: 16
exec failures in 2,000 during a read-write pass, 0 with `-A`, and `-A` still shares the
extents. The kernel allows FIDEDUPERANGE on a read-only descriptor for root, so the
service runs as root with `-A`. Never run a read-write pass by hand beside live lanes.

**Do not copy another lane's build dir by hand**, even as a free reflink copy. The copy
carries the other lane's mtimes, and ninja and cargo judge freshness by mtime, so outputs
built from a different commit can look up to date. The one supported way is
`vibeos-cli build --arch X --seed`: it clones a published read-only snapshot
(`land --direct` publishes it after a gated push; `--publish-seed` does so by hand) and dates every source by comparing
its content with the snapshot's commit. Reflinks are copy-on-write, so a seeded lane cannot
overwrite its neighbour's outputs, as shared build dirs did on ext4.

## Measurement

The same-source i386 comparison in `vibeos-diskopt`:

| Measurement | Private targets | Four shards |
|---|---:|---:|
| Build directory allocated file bytes | 7.45 GiB | 3.62 GiB |
| Ninja build time | 98.79 s | 97.14 s |
| `.rlib` bytes | 2.45 GiB | 0.52 GiB |
| `.rmeta` bytes | 2.43 GiB | 0.51 GiB |

The build-directory reduction is 3.83 GiB (51%). The first build used a newly
configured directory; the second explicitly used `--clean`. Both used shared
compiler caches. The second run had warm binary-scanner caches, so overall CLI
wall time is not a fair compile-time comparison. A subsequent no-change build
completed in 5 seconds. These timings are observations, not a fleet latency SLA.

Baseline: `/tmp/vibeos-cli/20260913-002736-o02ws6ne-build-i386/summary.json`.
Four shards: `/tmp/vibeos-cli/20260913-003247-fpppz0a9-build-i386/summary.json`.
Warm: `/tmp/vibeos-cli/20260913-003550-xfyp8pw1-build-i386/summary.json`.
Allocated-byte reports are in `docs/engineering/disk-optimization-results/`. Reproduce a local
inventory with `./vibeos-cli artifact-store inventory --arch i386` (add `--output FILE`,
outside the surveyed tree, for the per-inode report); this explicitly reads artifact bytes
and should not run on every build.

The handoff's repeated Cargo filenames did **not** imply byte-identical rlibs in
this fresh baseline: 330 rlibs had 326 distinct SHA-256 hashes. Metadata was highly
duplicated (326 files, 85 distinct hashes). Sharing compiler output still removes
the redundant storage. The report counts existing hardlinked inodes once.

Static archives contributed 1.24 GiB, including 0.62 GiB of identical copies.
Those include CMake's copies of final Cargo archives; they remain independent.
Deleting `.rmeta` after a link would force subsequent compilation to regenerate
metadata. This change reuses it instead.

Workspace Cargo outputs are separate: the initial i386 build also materialized
15.74 GiB under `sdk/lib/rust/target`. This change does not claim to reclaim that
working set. Further nested-build grouping needs to protect same-name feature
variants and measure lock contention separately.

## Retention

`./vibeos-cli retention --enable --retain-gib 100 --min-free-gib 150 --idle-hours 24`
installs an hourly user-systemd timer from this checkout. The 150 GiB headroom
was selected by the user. The 100 GiB fleet-output budget prevents unlimited
retention even when the filesystem has ample free space. These are reclamation
targets, not quotas: active/recent outputs can prevent either from being met.
Shared compiler caches and other workloads are outside the deletion scope.

The timer runs at low CPU/I/O priority. It includes idle integration scratch and
the cleanup checkout's own generated outputs, but deletes only the existing
prune allowlist. It requires exclusive fleet maintenance ownership and at least
one hour of idleness (24 by default). Every run checks that all registered lanes
implement the maintenance interlock. Busy fleets skip that hourly opportunity.
The policy and systemd units live outside worktrees. Keep the pinned checkout
available while scheduled retention is enabled.

`./vibeos-cli retention --disable` stops the timer and installs the global
`maintenance-disabled` kill switch. `--enable` from the existing owner can
re-enable it or change budgets after a fresh quiet-fleet compatibility check.
Plain `retention` prints the policy. `disk-status` reports whether its timer is
active. Manual previews support the same policy:

```
./vibeos-cli prune --retain-gib 100 --min-free-gib 150 --idle-hours 24 --include-integration
```

Activation is currently blocked, not silently bypassed. Source inspection found
missing/incompatible maintenance admission in:

- `vibeos-astra-smp39`
- `vibeos-conformance-integration`
- `vibeos-fex/.claude/worktrees/fex-m4`

These lanes must adopt compatible admission or be retired by their owners, and
older/raw clients must drain before activation. No maintenance owner, policy,
timer, cross-worktree deletion, or cache-cap change has been installed here.

## Validation

`20260913-003645-42vryur_-gate-i386+amd64+arm64` completed all three clean
builds, strict source/binary checks, cohab coverage, differential tests, desktop
smokes and networking. All screenshots were inspected. Conformance ratchets
held on all three architectures; ARM64's ExPools count dropped on the first
attempt and recovered on the gate's serial retry
(`20260913-004354-19pdcqmj-conformance-arm64`).

The gate itself was **TOOLING_FAIL**: it caught an overbroad subprocess mock and
a typed-dictionary error in the new retention tests while those tests were still
being edited. Both were corrected; targeted tests and CLI type checking passed.
The final standalone `check-tooling` rerun passed all 54 checks with stable
inputs (log: `/tmp/diskopt-final-tooling.log`).
That local run used an uncommitted working tree and did not mint a push stamp;
the merge queue performs the landing gate on the integrated commit.

The retired `tools/dedup-build-cache.sh` now fails immediately, including with
`--apply --force`. Its former idleness check could not make the hardlinks safe
for later builds. The supported mechanisms are local Cargo storage reuse and
delete-only retention.

`llvm-readobj --sections` confirmed `.debug_info` and `.debug_line` remain in
i386/amd64 `partmgr.sys` and ARM64 `gdi32.dll`. Generated systemd units also
passed `systemd-analyze --user verify`. An actual activation attempt returned
`RETENTION_REFUSED: fleet activity in progress`; no host policy was installed.


## Nested body storage

`reactos-link` now groups nested body builds into four worktree-local shards per
architecture, target specification, compiler pin, and effective Rust flags.
Each body retains a separate Cargo invocation, preserving feature selection.
Outer link coordinators retain their independent target directories.
Explicit `VIBEOS_EMIT_LLVM_IR=1` diagnostic builds retain per-module directories
so `tools/audit-captures.sh` continues to find the exact module it audits.

Use `./vibeos-cli build --arch amd64 --rust-body-shards N` to persist a shard
count in that architecture's CMake cache: `0` selects private targets; `1`–`16`
select sharing. This is separate from `--rust-storage-shards`, which controls
CMake's direct staticlib builds. The old three-body pilot still applies when
body sharing is disabled and its environment switch is explicitly enabled.

A shard lock covers Cargo, reading the resulting dependency closure, and copying
the archive into the consumer's `OUT_DIR`. The linker uses that independent copy,
never the shared primary filename. Feature variants of the same body therefore
cannot replace an archive while another consumer links it. The directory key
includes target JSON **contents**, not just its basename. Exact-byte identity
markers make hash collisions fail loudly. No cross-worktree outputs or hardlinks
are introduced, and existing cold-target discovery includes the new shards.

`./vibeos-cli artifact-store inventory --no-hash` (the workspace target is its default
root) inventories allocated
file bytes, counting each inode once, including consumer snapshots. Omit
`--no-hash` to additionally measure byte-identical artifacts. Repeated Cargo
filenames are not content hashes and must not be reported as identical bytes.
Compare private/shared runs from the same source, including clean and unchanged
build times; retain the CLI artifact directories with the measurements. Old
private architecture outputs are removed by the normal `--clean` discovery;
other architectures and host build outputs remain protected.

Regression coverage includes real Cargo feature variants linked after both
same-name builds, lock exclusion, independent snapshots, collision rejection,
and Ninja propagation of dependency source, manifest, asset, and generated-input
changes.

Measured amd64 comparison, 2026-10-15 (same OS and engine sources):

| Allocated file bytes | Private bodies | Four body shards |
|---|---:|---:|
| Workspace Cargo targets, including retained host outputs and snapshots | 21.612 GiB | 11.766 GiB |
| CMake build directory | 5.276 GiB | 5.207 GiB |
| Unchanged build, binary scans omitted in both | 9 s | 9 s |

The workspace reduction is 9.846 GiB (45.6%). `pe_equiv --code` found identical
loaded sections, addresses, imports, exports, and resources in all ten sampled
PEs: ntoskrnl/ntkrnlmp, hal/halmp, ntdll, kernel32, win32k, beep, null, and condrv.
Debug sections and build IDs are excluded by that checker. This is an amd64
measurement, not a fleet-wide extrapolation or proof that four shards is optimal.

Ninja took 900.89 s for the initial private build and 619.92 s for the shared
clean rebuild. The initial build also provisioned C outputs; compiler caches and
fleet load were not controlled. These are observed times, not an isolated speedup
claim. Both used shared compiler caches. A repeated layout option initially forced
CMake to rerun and caused a 170.16 s relink; the CLI now skips that reconfigure
when the persisted shard counts already match. The 9 s warm figures use that fix.

Raw inventories, CLI summaries, and the ten-PE comparison are retained in
`docs/engineering/disk-optimization-results/20261015-body-storage/`. The cold runs are
`20261015-175513-gkinw5el-build-amd64` (private) and
`20261015-182150-t53sike9-build-amd64` (shared); warm runs are
`20261015-182057-6_sbs_hy-build-amd64` and
`20261015-183303-u2zk1_x9-build-amd64`. Shared-build binary scanning was deferred
to the full gate.

Validation completed in `20261015-191430-26o27ggr-gate-i386+amd64+arm64`:
all three architecture builds, desktop smokes, strict checks, cohab coverage,
136 tooling checks, differential tests, amd64 BIOS boot and 16 network tests
passed. Conformance passed 102/102 on i386 and ARM64 and 105/105 on amd64.
The gate recorded amd64 WoW64 ladder coverage; ARM64's optional FEX ladder
was not staged. Screenshots were inspected. The final verdict is WARN solely
because the uncommitted tree cannot receive a push stamp; nothing was pushed.

The preceding clean builds passed on all three architectures; their summaries
are also retained beside the final gate summary. The first gate parent was
interrupted by a server restart while its clean build children continued. A
subsequent gate was terminated with exit 143 before finalization; its completed
checks are not presented as a complete gate. The final gate reused the clean
outputs and finished normally. These interruptions and admission waits make
full-gate wall time unsuitable as a storage-performance comparison.

## Reducing private build output (retention plan)

*(Absorbed 2026-12-10 from `docs/engineering/disk-optimization.md#reducing-private-build-output-retention-plan`.)*

Owner: bughunt lane. Keep `debug = 1`, frame pointers, translated sources, paid
responses, and ccache/sccache. Never share mutable output across worktrees.

### Storage pilot

`VIBEOS_RUST_STORAGE_PILOT=1 ./vibeos-cli build --arch amd64` opts three main
bodies (beep/null/condrv) into one worktree-local inner Cargo target directory.
Default remains the existing per-module layout. Only the builtin amd64 kernel
target, default features, no extra features/flags, and ordinary non-IR output
qualify. Everything else retains its existing layout.

Each body still has its OWN Cargo invocation and distinct final archive name.
Do not replace this with a multi-package invocation: that changes feature
resolution. Cargo serializes these inner invocations. The outer Cargo target
directory remains separate, avoiding a parent/child target-lock deadlock.
The pilot deliberately trades some parallelism for dependency storage reuse;
measure build time as well as bytes before expanding it.

Initial local measurement, 2026-09-06: the three old amd64 target subdirectories
occupy 274,608,128 allocated bytes total; the pilot directory occupies
101,076,992 bytes (about 63% less). This is a candidate saving, NOT space already
reclaimed: the old directories are retained. Old/new archives have different
hashes; this is not a byte-identity certificate. Boot and symbol/debug validation
are required before promotion. No profile or debug setting changed.

Cold-build discovery now includes nested `*-rustlib/<arch>` directories, not
only the outer workspace target. It preserves other architectures and shared
host build-script outputs. Without this fix, a nominal cold gate could reuse
the very nested artifacts being tested.

### Retirement and fleet retention

`prune --retain-gib N --idle-hours H` plans largest-first reclamation until the
aggregate private-output budget is met, keeping protected trees even when they
alone exceed the budget. Sizes count allocated blocks; activity age includes
descendant mtimes, not only the root directory mtime. Dry-run remains default.
This budget excludes shared compiler caches and run-log/image retention.
Without an explicit idle window, budgeted retention uses 24 hours. A local
dry-run with a 400 GiB budget and 24-hour window found 326.5 GiB retained and
zero eligible outputs: all nine populated trees were recent, active, current,
or the protected integration tree. This snapshot argues for reducing the
active working set, not aggressively evicting caches that will be rebuilt.

Updated CLI artifact consumers hold a shared host `maintenance.lock`; applying
prune requires its exclusive lock. This first implementation requires a quiet
fleet rather than trying to reclaim one idle lane while others build. It keeps
the integration tree protected by default, checks live compiler/QEMU state,
rejects symlinked deletion paths, and rechecks the kill switch before each
directory. It never targets source or paid translations.

Apply is disabled unless `<HOSTLOCK_DIR>/maintenance-owner` contains the exact
absolute path of the one pinned cleanup checkout. A stamp at
`<HOSTLOCK_DIR>/maintenance-disabled` stops subsequent directory deletions.
Both are outside worktrees. **No owner stamp is installed by this change.**

**The pin stays in `/tmp`, deliberately (2026-11-28).** A reboot clearing it disarms
`--apply`, and re-arming after a reboot should be a deliberate act; a durable pin would
leave cleanup armed on a box nobody has looked at since it came back. What was wrong
was the refusal, which said only "pin maintenance-owner". It now names the absent path
and the command, `./vibeos-cli prune --pin-owner`, which checks that every lane's CLI
honours the interlock and refuses to take another checkout's pin (`--unpin-owner`
releases it). Pinning no longer needs a quiet fleet, because nothing is deleted at pin
time and the delete loop rechecks raw builds and QEMUs before every directory.

**Per-worktree locks (2026-11-28).** The quiet-fleet requirement above is lifted for
`prune --only`. Each command also holds its own worktree's lock shared
(`<HOSTLOCK_DIR>/worktrees/<name>-<hash>.lock`), and `--only X --apply` takes X's
exclusively plus the host lock shared. It is a marker (`WORKTREE_LOCKS = 1` in
`maintenance.py`), NOT an `INTERLOCK_PROTOCOL` bump: it adds a lock and removes none,
so lanes without it stay compatible with a full prune and scheduled retention. Hence
no fleet park is needed to roll it out. `--only` reads each target's checked-out CLI,
and for one without the marker it falls back to the host-exclusive path and says so.
The remaining gap is a command that STARTED before its lane merged the marker: it holds
only the host lock, so `--only` on that lane does not see it. The per-directory
raw-activity recheck covers its builds and QEMUs, not a pure reader. Merging lanes
before targeting them closes it.

Rollout prerequisite: update every lane that can start artifact work and drain
older CLI/raw jobs before pinning the owner. Older clients and raw build tools
do not obey the new lock; process scanning cannot close their start/delete
race. The lock is cooperative, not a filesystem quota. A process killed while
its child keeps running also needs the live-process checks. Do not enable
scheduled cleanup until this fleet cutover has happened.

### Validation and remaining rollout

`20260906-175238-gate-i386+amd64+arm64` completed in 39m11s with every check
passing: three cold builds, source and binary checks, tooling, differential
tests, cohab coverage, three desktop smokes, and networking (15 tests).
All three screenshots were inspected. Its overall verdict is WARN solely
because the working tree was dirty: **no push stamp**. The initial warm amd64
pilot build was `20260906-174424-build-amd64` (8m02s); beep.sys retained
`.debug_info`, `.debug_line`, and related debug sections. Final targeted
verification: 445 CLI tests, three Rust storage-policy tests, and tooling
static/type checks passed. No debug profile setting was changed.

The full private working set remains approximately 37 GiB; the three-driver
pilot demonstrates a local grouping saving, not a fleet-wide footprint win.
Its final allocated size is 101,081,088 bytes. The cold gate removed and rebuilt
this worktree's generated targets; no fleet prune was applied and no owner
stamp was installed.

- [x] Gate the pilot on all three architectures; inspect screenshots/debug data.
- [ ] Measure warm rebuild time and a same-source pilot-on/off comparison.
- [ ] Restore validated cache-wrapper propagation into nested stable Cargo
      invocations: `reactos-link::build_rust_crate` currently scrubs
      `RUSTC_WRAPPER` on both the builtin-kernel and user-target paths without
      restoring it. Shared cache configuration therefore does not mean every
      nested invocation uses it. Keep the toolchain scrub, test wrapper routing,
      and measure request/hit deltas with isolated counters before claiming coverage.
- [ ] Account for outer Cargo locking when evaluating concurrency: during the
      pilot cold gate, waiting Cargo processes held an fd to
      `/tmp/vibeos/sdk/lib/rust/target/release/.cargo-lock`. Separate per-arch
      build leases do not imply independent Cargo execution. The CMake path
      invokes Cargo per cell; the existing `cargo_build_many` orchestrator is
      not called by `vibeos-cli build`. Do not claim that the three-driver
      storage grouping fixes this outer scheduling bottleneck.
- [ ] Expand only proven compatible groups; preserve feature/codegen variants.
- [ ] Promote a layout before retiring its former directories. Do not retire
      old outputs while the pilot remains opt-in: ordinary builds still use them.
- [ ] Update all lanes, pin the maintenance owner, choose a fleet budget and
      idle window from working-set measurements, then enable retention.
- [ ] Add targeted obsolete-layout retirement with per-arch validation evidence;
      the existing whole-worktree prune is not a substitute for that proof.
- [ ] Bound successful/failed run artifacts separately, preserving failure evidence.

Follow-on implementation: smoke/raw-boot callers give QemuVM an owned
`bootN/serial.log` path. The summary lists every boot's result and log; the
top-level archive selects the first failure (or first success), never a later
boot's overwritten per-arch file. Other QemuVM callers retain their existing
live-log convention for compatibility and still need migration. Regression
tests cover overlapping streams, repeated boots, and launch failures without
borrowing another boot's evidence.

SMP media copies now write sparse all-zero extents while retaining exact bytes
and independent files. This is neither a hardlink nor a shared backing image;
the source can change after copying without affecting the owned copy. Local
ARM64 source measurement: 293,601,280 logical/allocated bytes, with 145,752,064
bytes in all-zero 1 MiB chunks. Actual savings depend on filesystem support and
the image contents. A real SMP-copy check produced 147,390,464 allocated bytes
(140.6 MiB instead of 280 MiB), equal logical length, and exactly one changed
byte: the intended UP-to-MP selector. Windows staging currently copies these files separately
and is not claimed to preserve sparsity; its normal stop path already removes
the per-run staging directory. Cross-run immutable backing images/overlays and
artifact retention remain follow-ups, not enabled cleanup.

Follow-up verification: 458 CLI tests plus lint/type checks passed. ARM64's
`20260906-193550-smoke-arm64` passed two independent desktop boots in 1m22s;
both full logs retain the required markers, and the top archive exactly matches
boot0. amd64's `20260906-193748-smoke-amd64` passed in 37s and i386's
`20260906-194035-smoke-i386` passed in 34s. Screenshots were
inspected. These are warm-build checks, not a clean-tree gate; amd64 networking
was omitted from this targeted logging test and remains mandatory in the train.

The handoff's cache-eviction explanation remains unverified.
Keep failure evidence and active images protected. Verify sccache request/hit
and eviction behavior before changing its cap (`SCCACHE_CACHE_SIZE`); do not
infer a broken shared cache merely from large private Cargo targets.

Until those checks complete, the pilot and retention machinery are migration
infrastructure, not a claim that the 37 GiB working set has been reclaimed.
