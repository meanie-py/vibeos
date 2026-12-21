# VibeOS build fleet optimization plan

**Status** — The first implementation is on master (2026-12-20: `cfa8ebbf7ea`, `e8cac6e7266`, `8f06612c670`, `7b4c594beff`); "Phase 0" lists what it covers. The remaining items are a roadmap.
**Next** — The combined verification and measurements in section 11, then Batch 2
**Done when** — The checklist in section 13 is met. None of its boxes has been ticked yet
**Date** — 2026-12-20
**Owner** — Codex
**Implementation model** — Four parallel tracks, centralized integration, combined validation

## 1. Mission

Increase the number of changes the shared build host can land per hour. Make the cost of building and verifying a change proportional to the work that change actually invalidates.

Ten worktrees sharing nearly identical source trees should share as much deterministic computation as correctness permits. Keep each worktree's mutable checkout, generated products, build directories and verification evidence independent.

### Performance objectives

| Workload | Aspirational target |
|---|---:|
| Unchanged warm development build | <30 s |
| Small Rust implementation change | <90 s |
| Warm three-architecture integration gate | <5 min |
| Unchanged cacheable tooling checks | <30 s |
| Seeded worktree to usable build | <2 min |
| Fleet landing throughput | 2–3× baseline |

Revisit these targets against the post-Claude baseline. Individual improvements can land before the fleet reaches them.

### Non-negotiable properties

- All required checks execute or produce valid, independently justified evidence of reuse.
- All architecture smoke markers and guest coverage remain unchanged.
- Clean builds retain independent rebuild semantics.
- Artifact corruption, incomplete coverage and stale inputs remain visible failures.
- Preserve translated Rust and avoid duplicate paid translation.
- Each worktree owns its mutable build products.
- Shared computation results have immutable, content-based identities.
- New build mechanisms go in Rust under `tools/vibeos-build/src/`. New lint rules go in `tools/vibeos-lint/src/rules/`.

## 2. Evidence and current architecture

### Historical observations

The initial investigation examined 52 successful, clean-tree, three-architecture integration gates between December 16 and December 19, 2026.

| Observation | Result |
|---|---:|
| Median gate wall time | 994 s |
| Median tooling duration | 593 s |
| Median deferred source lint duration | 231 s |
| Median second amd64 build | 64 s |
| Median second amd64 build tail beyond initial builds | 51 s |
| Recorded tooling receipt reuse | 40 / 6,916 checks |
| Successful artifact requests | 98,667 |
| Distinct artifact actions counted within individual builds | 32,728 |
| Artifact preflight restorations | 443,285 |
| Distinct restored actions counted within individual gates | 123,013 |
| Eligible body-store hit rate | 90.8% |

Stages overlap. Their durations cannot be summed to predict savings. Repeated requests can still require distinct consumer bindings. These measurements predate the complete rollout of the current optimization work.

### Evidence and method

Use the gate directories under `/tmp/vibeos-cli/`. Select successful integration gates with all three architectures and a clean tree. Read gate and child summaries and follow the build log paths in each gate's `full.log` to the four build invocations, including the amd64 restage.

- Use the gate's `duration_ms` and named stage durations for medians. For the restage tail, subtract the latest initial build finish from the restage finish using command start offsets and durations.
- Sum the tooling child summaries' reused and total checks. The denominator includes live checks, so this measures overall coverage of reuse.
- Sum successful requests and the lengths of each build's unique action list in `artifact-supervisor/summary.json`. Compute eligible hit rate as hits divided by hits plus misses. The sample contained 89,622 hits and 9,045 misses.
- Compare the total sizes of restored action lists to the sum of their per-gate unions. Keep the boundary between gates intact.
- Use guest boot timing records to distinguish launch-lock wait, staging, guest watch and settle time.

Representative run directories include:

- `20261216-223521-7ifa7P-gate-i386+amd64+arm64`
- `20261219-220327-BYH5lv-gate-i386+amd64+arm64`
- `20261219-221410-ldrlvz-build-amd64` (standalone example)

The handover brief, cost script and saved before snapshot are in `~/vibeos-rust-staging/`. The smp-bringup trial follows this landing.

### Systemic diagnosis

Several layers independently decide freshness, scheduling and validation.

```text
VibeOS CLI
  ├── Gate scheduler
  │     ├── Source and tooling checks
  │     ├── Architecture builds
  │     └── VM tests
  ├── Build supervisor
  │     ├── Artifact preflight
  │     ├── Configuration
  │     ├── Ninja
  │     └── Closure validation
  ├── Ninja
  │     ├── Generated inputs and C compilation
  │     ├── Cargo cells
  │     └── Media packaging
  ├── Cargo cells
  │     ├── Whole-cell cache
  │     ├── Broker
  │     ├── Outer Cargo and build.rs
  │     ├── Artifact supervisor requests
  │     ├── Nested Cargo
  │     └── Linking
  └── Host resource broker
        ├── CPU and memory
        ├── Disk admission
        └── Job priorities
```

The main opportunity is to eliminate duplicate work across these boundaries.

## 3. Execution strategy

### Phase 0 — Handover and reconciliation

**Owner — Lead**

The first branch starts from origin/master with research's cell-cache merged.
The initial pass covers A1–A3, A7, blob verification and recency from A8, B1–B5, B7,
C1–C2, D2 and D4–D5. For D2, the gate keeps warm overlap and defers the entire tooling
suite on incomplete trees. Per-label readiness remains follow-up work. The source
lint pilot covers three file-local rules. External C oracle runs bypass tooling
receipts until they cover the external input tree. Ruff and five audited fixture
suites can reuse receipts across OS Rust edits. The early source checks avoid
build refresh. Disk admission samples available space again on each retry.

#### Sharing across fresh and updated lanes

A compatible seed gives a fresh worktree a private starting graph. A lane that
merged master keeps its own graph. In either case Ninja can skip clean edges.
When it schedules a Cargo cell, the shared cache can supply its outputs.

- Hits verify blobs and the union of current declared dependencies and recorded
  depfile inputs. Restore external watches and the actual output rule. Omit
  producer-private Cargo intermediates and unpinned store blobs.
- Concurrent misses elect one producer per action before CPU admission. Waiters
  recheck their own inputs. Different source versions of the same action may
  queue together, but each version needs a matching entry. A failed build
  releases ownership without publishing. Warm hits bypass the queue.
- The six-lane fixture exercises two input versions and requires exactly two
  builds. This tests correctness and duplicate suppression. Real fleet timing
  still needs comparable cold, seeded and updated worktrees.
- Follow up by counting avoidable post-link, configure and packaging work on
  hits. Compare outputs with clean builds and exercise edits, additions, deletes
  and tool changes before extending reuse beyond validated cells.

The failed research gate (20261219-221337-9dXe35) ran generated-header and
kernel consumers before their inputs existed. The same ordering matters when
reconfiguration changes the UCRT object set. A blocked check must stay out of
the findings baseline and prevent a gate stamp.

| Existing effort | Treatment |
|---|---|
| Cargo cell dependency narrowing | Preserve and extend where needed |
| Whole-cell cache | Audit correctness and integrate with other layers |
| Disk reservation reduction | Preserve |
| Binary-check slot reduction | Preserve |
| Seeded worktree provisioning | Use as an existing capability |
| Fresh-tree tooling ordering | Verify actual landed behavior |
| Existing lint engine improvements | Reuse corpus and syntax machinery |

Avoid redoing changes that landed during this investigation. Source line references below describe the reviewed checkout and may move during handover.

### Parallel ownership

| Track | Owner | Primary responsibility |
|---|---|---|
| A | Codex lead | Artifact lifecycle, cache correctness, integration |
| B | Agent 1 | Lint engine and tooling receipts |
| C | Agent 2 | Build graph, PE publication and media |
| D | Agent 3 | Gate scheduling and VM startup |

The lead owns shared-file integration, module declarations, CMake wiring, builds, smoke runs and landing. Agents supply isolated new implementation modules and test fixtures with proposed shared-file changes. Stage new Rust files in the designated staging directory. Keep the parked research worktrees untouched.

## 4. Track A — Artifact store and cache correctness

**Owner — Codex lead**
**Expected impact — Very high**
**Implementation confidence — High for redundant work elimination**

### A1. Eliminate redundant lease writes

`tools/vibeos-build/src/artifact_store.rs:929–954` reads the supervisor lease, constructs an ordered set, adds requested actions and replaces the lease document even when every action is already pinned.

Replacement serializes the lease, creates and writes a temporary document, synchronizes the file, renames it and synchronizes its parent directory. This occurs under the global garbage-collection lock.

- Detect whether the action set changed. Return after validation when all requested pins already exist.
- Use direct lookup for a single pin in a validated sorted representation where possible.
- Keep forced verification status updates independent.
- Preserve validation of lease identity, ownership and operating-system lock state.

**Acceptance** — Repeated pinning leaves the durable lease unchanged. New pins persist. Concurrent pins cannot lose actions. Closed, corrupt and unauthorized leases still fail. Garbage collection cannot reclaim leased artifacts.

### A2. Eliminate identical reference publication

`artifact_store.rs:1693–1704` verifies the artifact, pins the action and rewrites the durable consumer reference.

Under existing consumer and GC synchronization, read and validate an existing reference. Compare lane, consumer, schema and action identity. Leave identical references untouched and publish changed references atomically. Preserve corruption reporting and validate the reference contents as well as its filename.

### A3. Reduce duplicate artifact validation

An action may pass through preflight restoration, initial lookup, dependency-tree verification and consumer binding. The store already maintains verified blob records and manifest summaries.

- Avoid reading an identical manifest twice within one protected lookup.
- Reuse validated dependency summaries where sufficient. Start with request-scoped state.
- Extend reuse to a session only once mutation, conflict and lifetime semantics are proven.
- Retain configuration audits and input revalidation before binding.
- Keep explicit verification independent of ordinary cache hits.
- Preserve existing metadata checks, timestamp race handling, expiry and conflict detection.

### A4. Reduce global GC lock occupancy

The GC lock protects reference enumeration, artifact tree verification, lease updates, consumer binding and session attachment. Every worktree using the store competes for it.

1. Remove unnecessary writes under the existing lock.
2. Eliminate repeated validation inside individual critical sections.
3. Move expensive read-only work onto protected immutable inputs where possible.
4. Narrow synchronization only after establishing lifetime and lock-order invariants.

Garbage collection must continue to avoid waiting on live artifact producers.

### A5. Share gate artifact preflight

`artifact_runtime.rs:451–478` restores references by repository location. `artifact_store.rs:1760–1778` enumerates the entire lane. The latest successful gate in the sample restored the same 3,919 actions in each of four build invocations.

```text
Gate artifact context
  ├── Validated lane inventory
  ├── Protected immutable artifacts
  ├── Shared manifest summaries
  ├── i386 child supervision
  ├── amd64 child supervision
  ├── arm64 child supervision
  └── amd64 restage supervision
```

Establish a gate-owned inventory snapshot. Retain independent child ownership and verification receipts. Protect the snapshot for its full lifetime. Record new bindings and account for concurrent reference updates before allowing reuse. Release the parent only after children finish or independently secure their references. Preserve standalone builds.

Evaluate architecture-aware reference selection separately. Existing `retire_build_refs` distinguishes architecture-specific Cargo references, but its string matching alone cannot establish general ownership.

### A6. Introduce efficient lane reference lookup

`artifact_store.rs:643–674` reads the flat reference directory to find one lane's subset. Names are digests of lane and consumer.

Introduce a versioned lane index or directory layout. Keep durable references authoritative. Support existing stores during migration, detect incomplete indexes and rebuild from authoritative records when required. Preserve deterministic errors and account for concurrent bind, release and GC operations.

### A7. Protect independent reproducibility verification

`docs/engineering/immutable-build-artifacts.md` requires independent rebuild semantics on clean builds. Native `repro verify` invokes two clean builds in `tools/vibeos-test/src/cli_misc.rs:353–447`. The reviewed cell cache bypasses explicit verification nonces but does not independently identify clean builds. This is a source-review risk requiring a regression test.

- Give clean and verification operations an explicit cache policy.
- Bypass whole-cell restoration during independent rebuilds.
- Preserve body-store forced rebuild behavior.
- Fail if any required comparison output is missing or removal fails.
- Report enabled cache layers and retain evidence of genuine execution for the compared artifacts.
- Distinguish successful byte comparison from proof of independent production.

### A8. Harden the whole-cell cache

In `tools/vibeos-test/src/cell_cache.rs`, lookup checks blob existence. A content-addressed filename alone does not establish that the stored bytes remain correct. Successful lookup touches the entry while pruning sorts blobs by their own modification times.

- Verify restored executable and depfile content identities.
- Report corrupt blobs explicitly and recover through a safe rebuild.
- Reflect successful blob use in eviction recency without unnecessary metadata churn.
- Protect restoration against concurrent pruning.
- Validate toolchain and environment identity coverage, including applicable `SOURCE_DATE_EPOCH` behavior.
- Preserve the restored-output marker that forces Cargo to relink after a later miss.

### A9. Store regression suite

Extend `artifact_store.rs`, `artifact_runtime_tests.rs`, `cell_cache.rs`, and the existing `tools/test_artifact_{store,runtime,ninja}.py` suites.

| Scenario | Expected behavior |
|---|---|
| Already pinned action or unchanged binding | No durable rewrite |
| Changed consumer action | Atomic reference update |
| Inputs change during lookup | Refuse stale result |
| Corrupt immutable blob | Detect and report |
| Conflict marker appears | Refuse cached validation |
| Producer dies | Preserve evidence and recovery semantics |
| Concurrent GC | Live artifacts survive |
| Clean build with populated cell cache | Genuine rebuild |
| Explicit verification | Independent comparison recorded |

## 5. Track B — Lint and tooling execution

**Owner — Agent 1**
**Expected impact — Very high**
**Implementation confidence — High for scoped improvements**

### B1. Introduce dependency-scoped tooling receipts

`tools/vibeos-build/src/tooling_receipts.rs:129–158` fingerprints practically the entire worktree. A kernel edit can invalidate receipts for unrelated Python formatting checks.

Introduce a versioned input-scope model.

| Scope | Inputs |
|---|---|
| Python formatting | Selected source membership, content, configuration, ignore rules |
| Python lint | Sources, configuration, tool identity and applicable environment |
| Python type checking | Source closure, imports, stubs and configuration |
| Generator | Implementation, declared inputs, expected outputs |
| Rust tooling | Relevant crates, transitive dependencies, toolchain and build options |
| Audited test | Declared fixtures, code, helpers and runtime dependencies |
| Global | Existing full-input fallback |
| Live | Always execute |

Begin with Ruff and formatting. Expand to other suites after proving their dependency contracts. Existing `_LIVE` checks remain live.

- Share a sorted source traversal per validation boundary and compute multiple group fingerprints during it.
- Include additions, removals, renames, symlinks and directory membership.
- Exclude volatile values only where their irrelevance is established.
- Isolate old receipts with a new schema.
- Preserve single-producer behavior for identical requests.
- Avoid holding locks while waiting for unrelated build prerequisites.

### B2. Eliminate unnecessary generated-input snapshots

The receipt session hashes generated include trees for all three architectures. Two labels are explicitly listed as generated-input consumers in the reviewed policy, and one is live.

Determine eligible generated-input consumers before opening the session. Avoid generated-tree traversal when no eligible consumer can use the result. Restrict coverage by actual architecture requirements where audited. Retain validation immediately before reuse and publication.

### B3. Stop brokered Cargo jobs competing for the same lock

`tools/vibeos-test/src/tooling.rs:58–87` gives both `rust:vibeos-test` and `rust:vibeos-build` the target directory `.cache/vibeos-build/target`. They are independently scheduled.

Introduce a scheduling constraint keyed by the resolved Cargo target directory. Jobs requiring the same exclusive directory lock should queue before broker admission. Let other ready jobs use available execution capacity. Verify contention through existing command timings or Cargo lock diagnostics.

### B4. Delay unnecessary helper provisioning

Determine which checks actually require execution. Provision each required helper once, before its first consumer and outside individual test timeout budgets. Keep provisioning failures visible. Avoid unnecessary lint and generator builds on reusable checks.

### B5. Introduce file-oriented lint execution

`tools/vibeos-lint/src/lib.rs:1028–1100` initializes shared indexes and then runs rules in parallel over the corpus. Keep the current interface for global analyses and introduce an opt-in file-local interface for proven independent scanners.

```text
Source inventory
  ├── Cross-file indexes
  └── File batches
        ├── Parse once
        ├── Apply compatible local rules
        ├── Extract reusable facts
        └── Publish ordered raw findings
                    ↓
               Global rules
                    ↓
              Baseline grading
```

| Pilot rule | Initial treatment |
|---|---|
| `scan_byte_step_one` | File-local text analysis |
| `scan_loop_invariant_cond` | File-local syntax analysis |
| `scan_octal_literals` | File-local and already early |
| `scan_ob_refcount` | Retain global context |
| `scan_unlocked_static_list` | Retain global context |

Preserve per-rule ordering, filters, deduplication and error handling. Reconstruct displayed paths for the current checkout.

Key successful raw findings by analyzer implementation, rule identity and schema, normalized logical path, source bytes, configuration and auxiliary inputs. Include empty successful results. Always apply the current baseline and strictness after retrieving raw findings. Never cache scanner errors as successful results.

### B6. Cache expensive shared analysis facts

Candidates include C signatures extracted through Clang, C and Rust declaration indexes, compiler-database projections, module inventory, translation-pair relationships, generated constants and layout facts.

Each needs an explicit input closure including generated headers, compiler identity, arguments and architecture. Start with C signature extraction in `tools/vibeos-lint/src/ast_facts.rs`.

### B7. Expand audited early lint coverage

Seven explicitly audited source checks run early in the reviewed checkout. Move proven build-independent scanners forward. A source-only rule can qualify for early execution even if its results depend on multiple files.

- Never traverse mutable build-output directories during early checks.
- Preserve missing-input diagnostics, exact coverage, deterministic ordering and baseline semantics.
- Unknown scanners remain deferred.
- Update both native and compatibility inventories in `cli_check.rs` and `tests/qemu/cli/lints.py`.

### B8. Tooling regression suite

Extend `tools/test_gate_source_partitions.py`, `tools/test_tooling_receipts.py`, `tests/qemu/cli/test_tooling_artifacts.py`, `tests/qemu/cli/test_tooling_isolation.py` and native lint tests.

Compare existing and new executors, cold and cached findings, and different worktree paths. Cover changed baselines, analyzer changes, unrelated edits, changed configuration, added and removed files, mutation during execution, scanner errors and incomplete coverage. Retain forbidden-open audits for early checks.

Use existing `VIBEOS_LINT_TIMINGS` and `VIBEOS_LINT_CACHE_STATS` during combined verification.

## 6. Track C — Build graph and media

**Owner — Agent 2**
**Expected impact — High**
**Implementation confidence — High for output preservation and strip-stage improvements**

### C1. Preserve final PE identity

The cell cache preserves identical Cargo outputs. However, `sdk/cmake/gcc.cmake:1164–1227` copies to the published output and runs post-link transformations. This can replace an unchanged final artifact and trigger downstream work.

```text
Cargo output
    ↓
Private candidate with final basename
    ↓
Existing post-link transformations
    ↓
Compare final bytes
    ├── Identical → retain existing artifact
    └── Changed   → atomic publication
```

Preserve DLL naming, transformation order, same-filesystem publication, permissions, multi-bin behavior and dependency retargeting. A failed post-link step must leave the previous published artifact intact. Confirm Ninja restat with a forced equivalent relink, then change the bytes and confirm propagation.

Comparing before post-link processing would compare different representations of the PE. Compare the final transformed candidate.

### C2. Optimize debug stripping

`tools/vibeos-build/src/media_stage.rs:402–503` repeatedly reads and hashes the source, stripping tool and cached twin for eligible PEs.

- Share initial verified source bytes with PE parsing.
- Reuse the verified twin digest within the operation.
- Resolve and hash the stripping tool once per list-mode operation with identity checks around use.
- Validate tool and source stability before publication.
- Avoid reprocessing identical media sources.
- Preserve manifest integrity, single-file behavior and FEX-compatible paths.

Keep the mutation regression in `tools/test_strip_cd_media.py:178` green. An end-only recheck would be too late if an earlier output had already overwritten a known-good twin.

### C3. Introduce reusable media packaging

`boot/boot_images.cmake:198–226` distinguishes the architectures.

| Architecture | Media behavior |
|---|---|
| i386 | ISO packaging |
| amd64 | ISO packaging |
| arm64 | Dependency-only livecd target and separate ramdisk creation |

**x86 ISO** — Construct a manifest covering the complete ordered source inventory, directories, destination names, payload replacements, boot assets, sort configuration, relevant metadata, packaging tools, command arguments, hybrid processing and output integrity. Reuse the ISO only when both manifest and image remain valid. Preserve raw Ninja behavior and provenance. Update `boot/media/*.json` and exercise the media guard and execution tests when commands change.

**ARM64 ramdisk** — Apply equivalent principles to the ramdisk inventory while preserving firmware, boot inputs, FEX guests, payload placement, directory metadata, image structure and freshness evidence.

### C4. Reduce redundant build graph work

Audit the existing sequence of configuration, Ninja prime, dead-output cleanup, main Ninja, optional targets, Ninja reaffirmation, no-op verification and closure verification.

Consolidate compatible target requests. Avoid repeated expensive media generation. Preserve unchanged generator outputs. Narrow configuration dependencies where effective compilation inputs are unchanged. Retain flag, closure and no-op validation guarantees.

### C5. Separate WoW64 staging from compilation

The gate changes `VIBEOS_WOW64_NO_STAGE` twice for amd64 to avoid reading partially rebuilt i386 outputs. The configure-time decisions in `dll/win32/wow64cpu/CMakeLists.txt:105–321` include guest availability, import closure, optional modules, WinSxS manifests, VDM data and native x64 guests. Running packaging alone against the deferred graph would omit those decisions.

```text
i386 build ────────────┐
                       ├── Runtime guest inventory
amd64 native build ────┘            ↓
                           Closure verification
                                    ↓
                          Final amd64 packaging
```

Implement a runtime guest inventory evaluator under the existing source lease. Preserve transitive imports, required guest failures, optional guest discovery, collisions, guest refresh, provenance, ARM64 FEX and x64 guest behavior. Compare complete old and new destination inventories before enabling the path.

Test clean concurrent i386 rebuilds, missing required guests, added and removed optional guests, changed imports, VDM availability, WoW64 ladder and final amd64 media. The ARM64 FEX media implementation provides an existing example of separating media production from compilation.

## 7. Track D — Gate scheduling and VM launch

**Owner — Agent 3**
**Expected impact — High**
**Implementation confidence — High for independent preparation outside launch locks**

### D1. Preserve existing scheduling improvements

`tools/vibeos-test/src/gate_run.rs:150–199,423–462` already starts concurrent architecture builds and applicable tests as each architecture becomes ready. It tracks difftest and FEX dependencies, runs an early source partition and delays tooling on some fresh worktrees. Extend these mechanisms.

### D2. Introduce explicit tooling readiness

`tools/vibeos-test/src/cli_gate.rs:517–533` checks whether requested build trees use canonical CMake locations. A canonical CMake cache does not guarantee generated headers, compiler databases or required binaries exist. The workaround can also delay every tooling check unnecessarily.

| Readiness | Consumers |
|---|---|
| Source ready | Formatting, auditing, independent source analysis |
| Stable generated headers | Header-dependent checks |
| Stable compile database | Compiler-aware source checks |
| Architecture binaries ready | Binary analysis and relevant tests |
| Guest closure ready | WoW64-dependent media |
| Final media ready | Smoke and guest verification |

Agent 1 defines prerequisites. Agent 3 consumes them in the gate scheduler.

- Submit audited independent checks immediately.
- Delay generated readers until successful production and input validation. Unknown readers wait.
- Avoid holding receipt locks while waiting for build prerequisites.
- Use one tooling inventory and final verdict with per-label evidence. Avoid two full source/runtime scans.
- Detect missing, duplicate, blocked and failed checks. A partial run cannot mint a full stamp.
- Treat partial-architecture gates explicitly. Exercise native and compatibility callbacks.

Initially require successful builds for generated readers unless the producer already guarantees a stable intermediate milestone. Release readers earlier only when subsequent configuration and restaging cannot invalidate those inputs.

### D3. Preserve the FEX source barrier

`gate_child.rs:213–223` documents a race between FEX directory creation and deferred lint traversal. Retain the barrier until readers are proven independent of mutable directories. A validated immutable source snapshot could eventually remove this constraint.

### D4. Shorten QEMU launch serialization

Generic media preparation already occurs before the global handshake. The Windows path in `vm.rs:845–881,1175–1204,1291–1385` still performs executable discovery, argument-specific staging, port selection, command construction, guardian startup, early-exit checking, serial and QMP connection, and diagnostic readiness under the lock.

```text
VM admission
    ↓
Private staging and executable validation
    ↓
Static media preparation
    ↓
Acquire handshake
    ↓
Reserve ports and compose dynamic arguments
    ↓
Launch and confirm ownership
    ↓
Release handshake
    ↓
Existing boot monitoring
```

Move independent staging and executable discovery outside the handshake. Give periodic cleanup its own root-scoped synchronization. Reuse immutable media publication in `publication.rs`. Preserve private writable disks, staging cleanup, guardian lifecycle, checkpoints, diagnostics, retries, port ownership and media identity while waiting.

Windows free-port selection releases its temporary listener. Releasing the handshake at spawn risks collisions. Further narrowing requires positive ownership evidence for all selected ports.

### D5. Improve retry behavior

A guardian may remove staging during cleanup. Every retry must confirm or recreate private staging, revalidate inputs, acquire fresh port assignments, retain prior attempt evidence and clean up after terminal failure.

### D6. Gate and VM test coverage

Extend `tests/qemu/cli/test_cli_units.py`, `test_native_media_cache.py`, `test_native_launch_controls.py`, `test_portlease.py`, and guardian and publication tests.

Use explicit synchronization and event ordering. Cover fresh, canonical-but-incomplete and warm trees, failed builds, partial architecture requests, FEX ordering, missing tooling coverage, concurrent media staging, port contention, retries after cleanup and process death.

## 8. Second-wave architectural work

Start these tracks as agents finish their first assignments. Keep the first high-confidence landing independent of longer experiments.

### E1. Native cell execution

Outer Cargo currently adds process startup, workspace evaluation, build-script execution and target-directory locking around functionality largely present in the Rust link engine.

```text
Native cell executor
  ├── Resolve cell specification
  ├── Resolve body artifacts
  ├── Generate objects
  ├── Construct ordered link plan
  ├── Execute linker
  ├── Post-process PE
  └── Publish dependencies and provenance
```

Keep Cargo responsible for Rust compilation. The existing `reactos-link` emits Cargo directives. These omit rustc-supplied defaults needed to reproduce the effective linker invocation.

Capture one simple single-bin DLL with a supported builtin target, ordinary resources, straightforward imports and no unusual kernel linkage or custom build-std requirement. Run the native executor in shadow mode. Compare final PE bytes, headers, exports, import libraries, ordered linker inputs, generated objects, dependency files, rebuild behavior and failure diagnostics.

Expand eligibility only after parity. Keep multi-bin, kernel and custom targets on the established path until proven.

### E2. Cross-worktree computation coalescing

```text
Consumer A ─┐
Consumer B ─┼── Identical action identity
Consumer C ─┘             ↓
                     One producer
                          ↓
                    Immutable result
                     /    |    \
                    A     B     C
```

Candidates include whole-cell misses, generated headers, Clang facts, audited tooling checks, stripped media and deterministic packaging.

Coalesce before expensive broker admission where possible. Waiting consumers should avoid unnecessary CPU reservations. Each consumer retains its own input validation. Producer failure wakes consumers, abandoned results remain recoverable, and independent verification bypasses ordinary reuse.

The existing store already coalesces body builds. Reuse it.

### E3. Fleet-aware scheduling

Preserve integration priority, lane capacity protection, memory reservations, weighted CPU tickets, aging, backfilling, nested job handling and resource guardians in `tools/host-jobs/src/`.

Investigate critical-path dependencies, jobs that release substantial reservations, estimated service duration, pending identical producers and exclusive resources such as Cargo target directories. Prevent avoidable lock waits before changing broker priority. Confirm that a parent job can always make progress when it needs a child job.

### E4. Incremental source inventory

Consider a reusable worktree-local source snapshot for lint analysis, tooling receipts, build provenance, generator dependency checks and artifact input discovery.

Detect file additions, removals, renames, edits with preserved timestamps, symlink changes, directory membership changes and mutation during observation. Treat content identity as authoritative. Use file metadata for acceleration only under established safeguards. Start with shared snapshots before considering a daemon.

## 9. Integration contracts

The lead defines these interfaces before implementation agents begin.

| Interface | Producer | Consumer |
|---|---|---|
| Cache execution policy | Lead | Cell executor, artifact supervisor, repro |
| Tooling input scopes | Agent 1 | Gate scheduler |
| Tooling readiness requirements | Agent 1 | Agent 3 |
| Architecture readiness events | Agent 3 | Tooling, lint, guest lanes |
| Final artifact publication | Agent 2 | CMake, packaging |
| Runtime WoW64 inventory | Agent 2 | Gate scheduler |
| Verified artifact inventory | Lead | Build supervisors |
| Execution counters | All tracks | Existing run summaries |

The lead controls shared edits to `tools/vibeos-build/src/lib.rs`, `tools/vibeos-test/src/lib.rs`, `tools/vibeos-lint/src/lib.rs`, `tools/vibeos-test/src/gate_run.rs`, CLI schemas, lint registries, CMakeLists files and shared CMake modules.

Agents return integration instructions alongside new implementation files. Each handoff should name the new paths, public entry points, required wiring, test fixtures, expected failure behavior and remaining assumptions.

## 10. Implementation batches

### Batch 1 — High-confidence elimination of redundant work

Implement in parallel and validate together.

| ID | Change | Owner |
|---|---|---|
| A1 | Idempotent lease pinning | Lead |
| A2 | Idempotent consumer binding | Lead |
| A3 | Eliminate repeated protected validation | Lead |
| A7 | Clean and reproducibility semantics | Lead |
| A8 | Cell-cache integrity and eviction correctness | Lead |
| B1 | Scoped formatting receipts | Agent 1 |
| B2 | Conditional generated-input snapshots | Agent 1 |
| B3 | Cargo target-directory scheduling | Agent 1 |
| B4 | Demand-driven helper provisioning | Agent 1 |
| B5 | File-local lint pilot | Agent 1 |
| B7 | Expand audited early checks | Agent 1 |
| C1 | Preserve final PE identity | Agent 2 |
| C2 | Eliminate repeated stripping work | Agent 2 |
| C4 | Safe generator and graph improvements | Agent 2 |
| D2 | Tooling readiness | Agent 3 |
| D4 | Independent Windows launch preparation | Agent 3 |
| D5 | Retry-safe staging | Agent 3 |

### Batch 2 — Structural improvements with equivalence tests

| ID | Change | Owner |
|---|---|---|
| A4 | Reduce GC lock duration | Lead |
| A5 | Shared gate artifact inventory | Lead |
| A6 | Efficient lane reference lookup | Lead |
| B6 | Persistent shared analysis facts | Agent 1 |
| C3 | Incremental media packaging | Agent 2 |
| C5 | Runtime WoW64 staging | Agents 2 and 3 |
| E2 | Deterministic computation coalescing | Available agent |

### Batch 3 — Larger execution model improvements

| ID | Change | Owner |
|---|---|---|
| E1 | Native cell executor | Available agent |
| E3 | Fleet-aware scheduling | Lead |
| E4 | Shared source inventory | Available agent |

Batches describe integration risk. Compatible completed work can go into one substantive landing when its correctness tests pass. Avoid individual performance benchmarking campaigns for each change.

## 11. Validation strategy

### Focused tests during implementation

Use focused regression tests for invalidation, equivalence, determinism, crash recovery, concurrent requests, missing dependencies, cache corruption and resource lifetime. Run them centrally as the tracks converge. Avoid full architecture builds to evaluate individual optimizations.

### Combined verification campaign

Run the required source and tooling checks and a full three-architecture gate using the supported options at handover.

```bash
./vibeos-cli check
./vibeos-cli check-tooling
./vibeos-cli gate
```

Distinguish clean verification from warm-cache behavior. Check actual build artifacts, run verdicts and boot times. Every architecture must reach `[EXPLORER] _tWinMain entered` and `shell ready`. Preserve conformance, guest ladders, storage and network checks as applicable.

Exercise representative workloads using the resulting worktree and disposable mutation fixtures where practical.

| Workload | Required evidence |
|---|---|
| Unchanged build | Minimal executed edges and unchanged outputs |
| Small Rust edit | Appropriate compilation and relinking |
| Unrelated tooling edit | No unrelated OS rebuild |
| Generated-header edit | All dependent actions invalidated |
| Existing artifact hit | Valid output and correct references |
| Fresh-tree tooling | Correct ordering and complete coverage |
| Identical PE relink | Stable published output timestamp |
| Changed PE | Correct downstream propagation |
| Reproducibility verification | Genuine independent production and comparison |

Run additional cold builds only when needed to establish a correctness property that existing evidence or fixtures cannot prove.

### Measurement approach

Make one aggregate comparison against the post-Claude baseline. Match workloads and report competing fleet load.

- Gate wall time, queue delay, CPU time, reserved slot-hours and peak memory.
- Artifact requests, distinct actions, lease and reference rewrites, GC lock wait and hold time.
- Whole-cell hits, misses, bypass reasons, actual compilations and relinks.
- Tooling receipt reuse, executed lint rules and analyzed files.
- Cargo target-directory contention.
- Media publication and reuse.
- QEMU preparation, handshake wait, lock-held time and guest-watch duration.

Use existing run artifacts wherever possible. Avoid expensive measurement on hot paths. Distinguish measured improvements, mechanically eliminated work, estimated savings, remaining bottlenecks, corrected failures and deferred work with a tracked destination.

### Landing

Follow `docs/engineering/agent-handbook.md` and the current handover instructions. Stage only authored paths and run `git diff --cached --check`. Roll related work into a substantive commit. After the commit prints its SHA, use `./vibeos-cli land` to compose the integration request for the designated relay. Do not push to GitHub.

## 12. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Cache masks nondeterminism | Independent rebuild policy and execution evidence |
| Missing dependency produces stale output | Conservative input closure and mutation tests |
| Shared leases permit premature reclamation | Explicit parent/child ownership and GC tests |
| Existing store becomes incompatible | Versioned migration and authoritative reference recovery |
| Lint caching hides findings | Cache raw successful findings and reapply baselines |
| Partial tooling produces green verdict | Exact inventory reconciliation |
| Port allocation race | Retain synchronization through ownership confirmation |
| Staging corrupts a previous result | Private candidates and validated atomic publication |
| Scheduling change starves lanes | Preserve existing admission and aging invariants |
| Native executor diverges from Cargo | Byte-equivalence and dependency-parity requirements |
| Too much implementation lands at once | Separate structural changes that lack equivalence evidence |

## 13. Definition of done

- [ ] Existing landed work is retained and understood.
- [ ] All high-confidence redundant-work improvements are implemented.
- [ ] Independent verification cannot silently consume ordinary cached outputs.
- [ ] Required lint and tooling coverage is preserved.
- [ ] Fresh worktrees schedule checks correctly.
- [ ] Artifact lifecycle tests cover concurrency and failure.
- [ ] All three architecture builds succeed.
- [ ] All three architecture smoke tests reach the required markers.
- [ ] Applicable guest ladders and conformance checks pass.
- [ ] Combined performance results are documented.
- [ ] Remaining structural work is tracked in the appropriate lane plan or roadmap.
- [ ] Related changes are committed and submitted through the integrator.

## 14. Guiding engineering principle

Every expensive operation should have an answer to four questions.

1. What exact inputs determine this result?
2. Has this result already been computed?
3. Can the existing result be safely reused?
4. If another producer is computing it, can we wait without consuming unnecessary resources?

Apply this principle consistently from source analysis through final media publication.
