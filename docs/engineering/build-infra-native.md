# Native build infrastructure — migration plan, rollout evidence and test coverage

Batches 1–6 implemented on `lint-rs`. Cold/warm trials, independent memory readings
and cross-root invalidation controls are recorded in
[the rollout evidence](#rollout-evidence).
Batch 3 adds native configuration audits, input projections, verified snapshots,
historical capture and artifact economics (2026-11-02).
The native commands and compatibility boundaries are documented in
[`tools/vibeos-build/README.md`](../../tools/vibeos-build/README.md). Host capacity
is unchanged; no performance gain is claimed before measurement.

The target is one stable Rust build-infrastructure binary with a reusable library,
provisioned by a `tools/build-infra` launcher. Keep `vibeos-cli build` as the front door
and migrate its build mechanisms behind that interface. Reuse the existing Rust
`tools/host-jobs` broker; do not introduce another admission scheduler. Lint logic stays
in `vibeos-lint`, generation in `vibeos-codegen`, and compiler/linker authority in the
existing tools. Current CLI parsing/reporting and build/gate coordination are now native too;
remaining work is tracked in the [tooling lane plan](active-lanes/tooling-rust-plan.md).

## Inventory and boundaries

The initial perimeter below is 23 Python files / 11,168 lines in this checkout at
`93d5def2dfe`. These are source lines, not independent tools or a work estimate. Re-read
callers and tests after merging current master before implementing each batch.

| Area | Initial files | Destination / boundary |
| --- | --- | --- |
| Dependency and cleanup helpers | `cargo_depgraph.py`, `retarget_cargo_depfile.py`, `ninja_closure_prune.py`, `link_guard.py` | Native graph/depfile/cleanup commands; duplicate-symbol policy lives in the shared low-level library with a native linker adapter |
| Build and SDK manifests | `cell_manifest.py`, `media_manifest.py`, `sdk_recipe.py` | Native parse/validate/emit/replay modules; reuse codegen's CMake and compile-recipe facts where contracts match |
| Cargo cell execution | `cargo_orchestrate.py` | Native execution plans and supervised per-arch execution |
| Immutable artifact store | `artifact_config.py`, `artifact_inputs.py`, `artifact_worker.py`, `artifact_executor.py`, `artifact_store.py`, `artifact_runtime.py` | Shared native descriptor/snapshot/store/executor/runtime modules |
| Store analysis | `artifact_history.py`, `artifact_economics.py` | Native consumers of the same descriptors; keep report formats compatible |
| Media staging | `strip_cd_media.py`, `ramdisk_tree.py` | Native bounded staging/copy plans; leave guest boot and hardware payload tools for their phases |
| Build CLI adapters | `tests/qemu/cli/{build,buildpolicy,cachecfg,buildbench,hostjobs}.py` | Build coordination, argument grammar and reporting are now native; retain DTO/resource adapters and migrate remaining policy through the tooling lane plan |

Related contracts: [build invalidation](build-system.md#build-invalidation),
[immutable artifacts](immutable-build-artifacts.md),
[capacity policy](build-system.md#three-build-capacity-trial), and
[build system](build-system.md). Existing Rust `reactos-link`, pefixup and host-jobs
remain owners of their present responsibilities.

## Delivery order

Each batch must be independently usable and landed through the integrator. Ports keep
existing entry points as thin adapters while callers move. After a caller switches,
its Python implementation stops owning the algorithm; an old revision remains the
parity oracle. Do not maintain two evolving implementations.

1. **Native foundation and dependency helpers.** Define typed requests, plans, errors,
   architecture selection and subprocess results; add the binary/launcher. Port the
   Cargo metadata closure and depfile retargeting first, then Ninja closure pruning
   and the linker adapter. Cover escaped paths, side outputs and malformed input.
   Switch their CMake/build callers only after fixtures and refusal tests pass.
   Cargo metadata and compiler depfiles remain authoritative; no hand-guessed closure.
2. **Manifests and SDK recipes.** Port cell/media discovery and deterministic output,
   then SDK/host-tool recipe capture and replay. Separate inspect/check from write/run.
   Compare all three configured graphs against the frozen Python outputs. Remove the
   two Python reporter calls from native Cargo-cell conversion once their native
   replacements are available, without adding a dependency cycle between the two
   libraries. Factor shared facts into a lower layer if necessary.
3. **Artifact descriptors and snapshots (implemented).** Port config audit, input discovery, verified
   capture, historical capture and economics/report consumers. Compare canonical JSON
   bytes and key derivation under a fixed fixture implementation identity, including
   Unicode escaping, integer handling, environment,
   symlinks, renamed libraries, embedded inputs and mutation during capture. Discovery
   remains a candidate calculation; it never independently authorizes a cache hit.
4. **Artifact store and execution (implemented).** Port atomic publication, sessions/refs, lock and
   lease protocols, recovery/repair and GC; then the isolated executor and supervisor.
   Preserve lock order (consumer -> action -> GC), release permits on failure, and
   retain externally held disk admission. Exercise competing writers, cancellation,
   owner death/PID reuse, corrupt objects and incomplete publication. Use a disposable
   store for mixed-client tests. Deliberately version changed implementation identity;
   budget the resulting cache refill and retain old objects for old clients. Do not
   flush or rewrite the live fleet store to make parity easier.
5. **Cargo orchestration and media staging (implemented).** Port target planning, generated SDK reuse,
   build/post-link/copy ordering, strip/media/ramdisk staging and provenance. Require
   declared outputs to exist and verify hashes/dependencies. Wire the native mechanisms
   under the existing build CLI; preserve refusal of stale media and mutable sibling
   build inputs. Missing tools, failed producers and invalid dependency data stop the
   requested operation instead of falling back to an unchecked build path.
6. **Build policy extraction and rollout (implemented).** Move build-specific job/cache/environment
   planning behind the native API while keeping the CLI's reporting contract. Preserve
   host-jobs protocol, memory limits and lease ownership. Move any policy genuinely
   shared by scheduling clients into the existing broker/library rather than copying
   it into the new binary. Complete cold/warm and cross-lane trials, then retire obsolete
   algorithm implementations and document the remaining CLI adapters.

Batches 1–2 form the first implementation chunk. They close the generator's remaining
Python manifest calls and exercise the new native build interface before touching
shared cache state. Parallelize independent modules only after shared types, path
rules and error semantics are established; integrate shared files and run gates centrally.

## Verification and performance evidence

Preserve and adapt the existing `test_cargo_depgraph`, `test_nested_cargo_deps`,
`test_retarget_cargo_depfile`, `test_ninja_closure_prune`, `test_link_guard`,
`test_build_invalidation`, `test_cell_manifest`, `test_sdk_recipe`,
`test_cargo_orchestrate`, `test_ramdisk_tree` and `test_artifact_*` coverage. Compatibility
adapters must exercise shipping native implementations, with no Python fallback.

Run `vibeos-cli check`, relevant native/adapter tests and `check-tooling` for Python
changes before each handoff. Changes on the actual build/link/media path also need
cold build artifact verification and independent desktop smokes on all three arches;
coordinate the full gate with the integrator. A parser-only batch can land before the
callers switch without requiring an unrelated OS rebuild.

Use the existing `vibeos-cli build-bench` and durable run summaries for the measurement
ladder: no-op warm build, one body-source edit, one transitive/embedded/generated-input
edit, cold lane with warm shared store, and concurrent cold build plus full lint check.
Record the revision, toolchain, cache state, broker policy, outputs, elapsed time,
permit wait and process-tree memory. Independently sample `/proc`/cgroup memory and
host memory/pressure; a tool's own peak report is not sufficient evidence about itself.
Do not compare two warm-up histories as though only the implementation changed.

Accept a batch when behavior/refusals and artifacts match, invalidation tests still
reject stale output, and resource usage has no unexplained regression. Investigate
measured bottlenecks before changing concurrency or cache policy. Faster host parsing
may help; compile/link time will still belong to the toolchain.

## Lint/generator audit behind this plan

Fresh `origin/master` was `8e3fb97cca5` when audited. Compared with our merged baseline
`bbe71c54f57`, the only newly added Python file was a rustconv test. The newest lint,
`scan_minmax_narrowing` (`f5f50c8c7e3`), is a Rust plugin. The existing
`tests/qemu/cli/test_rustlints.py::test_plugin_inventory_matches_gate` requires the
source gate registry to equal the native routing inventory.

Older Python ad-hoc scanners (`scan_arch_cfg`, `scan_probe_then_deref`) still exist (the
layout oracles `verify_offsets*` are native now); they
predate the lint migration and are not evidence of newly added Python gate rules.
Track their eventual consolidation with diagnostics/translation tooling rather than
calling the entire Python estate retired. AGENTS.md and both native tool READMEs now
direct new lint and generator implementations to Rust; existing Python compatibility
entry points do not authorize new Python algorithms.

## Rollout evidence

*(Absorbed 2026-12-10 from `docs/engineering/build-infra-native.md#rollout-evidence`.)*

The capacity policy is unchanged: version 1, six legacy leases, three builds, six Ninja
jobs per build, one Cargo job. No cache was flushed and no host-policy cutover was applied.
The policy file SHA-256 before and after the cold run was
`52aa598ebacd7102400d8e45a5a7deb21195d98561c81f4f1b41ff2e62d5f06f`.

### Cold outputs and media

Revision `86a4fe6aab1fd9b9137af3d434678dbe4ede7a98`, clean tree, 2026-11-02.
Pinned tools: rustc/cargo 1.92.0; LLVM-MinGW clang 19.1.7 (20250114 UCRT package).

```sh
./vibeos-cli build-bench --arches i386 amd64 arm64 --clean \
  --output .cache/build-infra/phase6-cold.json
```

All child verdicts succeeded, including AMD64 guest restaging, early/deferred source
checks and architecture checks. Total wall time was 3218.81 s; child build times were
2201.80 s i386, 2576.02 s amd64 and 2162.82 s arm64. AMD64 restaging added 442.91 s.
This run includes native-tool provisioning and artifact-policy cache refill; it is a
cold-output observation with shared compiler caches, not a controlled speed comparison.

The 200 ms sampler collected 15,268 rows. Its maximum summed child-tree RSS was 16.621 GiB;
minimum host MemAvailable was 27.046 GiB and the kernel OOM-kill delta was zero. A separate
sampler used procps `ps -eo pid,ppid,rss,args` to select worker descendants, converted RSS
from KiB to bytes, and read `/proc/meminfo` directly once per second. It began after the
trial started and collected 2963 rows over 3038.45 s: maximum summed RSS 16.127 GiB and
minimum host availability 27.227 GiB during that overlapping window. Shared pages can be
counted in several processes; samples miss short peaks. Host availability includes other
lanes. `/proc/vmstat` read directly after the run also reported `oom_kill 0` since boot.

Durable local evidence:

- `.cache/build-infra/phase6-cold.json` and `phase6-cold-run01/`
- `.cache/build-infra/phase6-cold-run01/samples.jsonl`
- `.cache/build-infra/phase6-cold-independent.jsonl`

All three desktop smoke markers passed, and screenshots were inspected:

| Architecture | Run | Verdict |
| --- | --- | --- |
| i386 | `/tmp/vibeos-cli/20261102-212310-69szvff8-smoke-i386` | OK, boot reached |
| amd64 | `/tmp/vibeos-cli/20261102-212310-d2utl3t5-smoke-amd64` | WARN: latest build is the required warm restage; boot reached, 16 network tests passed |
| arm64 | `/tmp/vibeos-cli/20261102-212310-lq9w4b6d-smoke-arm64` | OK, boot reached |

### Invalidation and cross-root reuse

`tools/test_artifact_runtime_real.py` runs real isolated compilers against two fresh
synthetic source roots for each architecture. Each ladder performs seven requests:
initial build, unchanged second root, warm first root, direct source edit, dependency
edit, embedded-input edit, then the unchanged second root again. Exactly four producers
and three cache hits are required; edited outputs must differ and the unchanged root
must retain its original archive. All three architecture ladders passed. No paid Rust
translation was edited or regenerated.

The cache/job/environment plans also match 114 frozen Python cases from revision
`781252da0f4d2e8513efa428b594d9d51c486cae`.

### Hardened warm-output trials

Fault injection after the cold checkpoint exposed two edge cases: selecting a cache
executable whose execute bit belonged to another permission class, and a SIGKILLed
worker stranding a grandchild. Both are addressed by caller-permission checks and the
private-session controller/runner boundary. Tests cover raw signal receipts, whole-group
cleanup, stubborn children, untouched detached services and private receipt FD closure.
The cold observations above identify their exact earlier revision; they do not claim to
measure later hardening commits.

Revision `08f120e4c90cad8015a7586b073386a77a323c66`, clean tree throughout,
2026-11-02 local time (2026-11-03 UTC), same pinned tools and unchanged capacity:

```sh
/usr/bin/time -v ./vibeos-cli build-bench --arches i386 amd64 arm64 --repeat 2 \
  --output .cache/build-infra/phase6-warm.json
```

Both repeats passed all builds, AMD64 guest restaging, early/deferred source checks
and architecture checks. The first repeat refilled changed artifact-policy entries;
the second reused the resulting store. Source and policy snapshots matched before and
after, and the live policy file retained the SHA-256 above.

| Measurement | Refill repeat | Reuse repeat |
| --- | ---: | ---: |
| Total wall time | 2699.99 s | 1222.79 s |
| i386 build | 1721.00 s | 106.80 s |
| amd64 build | 2098.44 s | 637.44 s |
| arm64 build | 1719.11 s | 86.59 s |
| AMD64 guest restage | 376.65 s | 496.62 s |
| Sampled maximum summed child-tree RSS | 18.658 GiB | 5.960 GiB |
| Minimum host MemAvailable | 17.467 GiB | 32.554 GiB |
| Kernel OOM-kill delta | 0 | 0 |
| Samples at nominal 200 ms | 12,653 | 5,942 |

The artifact store recorded 314 i386, 341 amd64 and 342 arm64 producer calls during
refill; its AMD64 restage recorded none. The reuse repeat recorded no artifact-store
producer calls: i386 and arm64 made no artifact requests, while each AMD64 build/restage
recorded 886 hits and seven explicitly ineligible requests. Those ineligible requests
retain the existing build path; zero store producers does not prove zero compilation
outside the store. Reuse also includes wrapper, link and staging work. Reducing
that AMD64 churn is a measured follow-up, not a claimed improvement in this migration.
These repeats have different cache histories; their timings are not an old-versus-new
implementation comparison. Other lanes were active; source and tooling gates also ran
alongside the refill repeat.

The independent procps/direct-meminfo sampler covered 3570 rows over 3622.86 s,
starting after the benchmark began: maximum summed tree RSS 18.385 GiB and minimum
host availability 17.557 GiB. The shared-page and sampling caveats above still apply.
GNU time separately reported maximum RSS 5,819,504 KiB; this per-process high-water
measurement is not the simultaneous sum of the descendant tree. Its elapsed time
was 1:05:25, exit zero.

Evidence: `.cache/build-infra/phase6-warm.json`, `phase6-warm-run{01,02}/`,
`phase6-warm-independent.jsonl` and `phase6-warm-time.log`. These runs validate the
hardened build/check path; the desktop smokes above belong to the earlier cold checkpoint.
The integrator still owns the final merged-tree cold gate and three desktop smokes.

Python argument routing, Run/Stage presentation, policy-lock lifetimes and drained fleet
activation remain supported control-plane adapters until the CLI/QEMU phases. No new
scheduler or capacity tuning is part of this migration.

### Warm invalidation follow-up

Revision `df08aa31d3d37abb46105b4c844513661c09c956`, 2026-11-03 local time
(2026-11-04 UTC). The tree stayed clean at that revision throughout both repeats:

```sh
./vibeos-cli build-bench --arches i386 amd64 arm64 --repeat 2 \
  --output .cache/build-infra/phase7-fixed-warm.json
```

Both repeats passed all builds, guest restaging and source/architecture checks.
The first repeat took 1916.14 s and included native-policy cache refill; old store
objects were retained. Neither repeat recorded an OOM kill. Capacity values and
the live policy SHA-256 above were unchanged, and no cache was flushed.

The table compares repeat 2 against the earlier repeat 2 at `08f120e4c90`:

| Observed measurement | Earlier reuse | Current reuse |
| --- | ---: | ---: |
| Complete three-architecture suite | 1222.79 s | 311.41 s |
| AMD64 initial build | 637.44 s | 138.29 s |
| AMD64 guest restage | 496.62 s | 82.95 s |
| Restage main Ninja phase | 406.6 s | 19.8 s |
| Logged Cargo-link edges per AMD64 build/restage | 368 | 5 |
| Artifact requests per AMD64 build/restage | 893 | 35 |
| Store hits per AMD64 build/restage | 886 | 31 |
| Explicitly ineligible requests per AMD64 build/restage | 7 | 4 |
| Store producer calls in reuse repeat | 0 | 0 |

Times come from the benchmark's owned child receipts and each child's `full.log`;
Cargo-link counts come from the logged Ninja progress lines, not its planned-work
denominator, which shrinks when restat prunes unchanged consumers. Store counts
come from supervisor activity receipts. Neither i386 nor arm64 made artifact
requests in either reuse repeat. Ineligible requests retain their existing build
path; zero store producers does not prove zero compilation outside the store.
These are observations on a shared host at different revisions. Other lanes were
active, and gates ran alongside the first repeat; no isolated wall-time speedup is
claimed. The CMake/Ninja/Cargo fixture supplies the controlled invalidation proof:
identical reconfiguration runs no link edge, while Boolean and genuine compile
command changes rebuild readers and update executable behavior.

`check` and all 118 `check-tooling` checks passed on the measured runtime revision.
The 21 focused dependency/context tests, 13 provenance controls and native depfile
snapshot test passed, including refusal to boot changed commands hidden behind an
old snapshot. Evidence is under `.cache/build-infra/phase7-fixed-*`; the earlier
`phase7-warm.json` is an interrupted investigation probe, not a successful trial.

All three subsequent desktop smoke markers passed and screenshots were inspected.
Each summary is WARN solely because these were warm builds:

- i386: `/tmp/vibeos-cli/20261103-200443-i13h8gnx-smoke-i386`, boot reached.
- amd64: `/tmp/vibeos-cli/20261103-200443-7br23k8c-smoke-amd64`, boot reached;
  16 network tests passed in 55.18 s.
- arm64: `/tmp/vibeos-cli/20261103-200443-1brvojlt-smoke-arm64`, boot reached.

The integrator retains the final merged-tree cold gate and three desktop smokes.
The five remaining AMD64 Cargo-link edges are tracked in the
[build invalidation notes](build-system.md#cmake-option-projections-for-cargo-links).


## Native artifact test coverage

*(Absorbed 2026-12-10 from `docs/engineering/build-infra-native.md#native-artifact-test-coverage`.)*

`tools/test_artifact_store.py`: 31 original Python test definitions (34 parametrized
cases) become 28 definitions (31 cases). Three fault-injection-only definitions move
entirely below the native implementation boundary. Three other tests retain public
observable checks and move only their instrumentation below that boundary.

Store native destination: `tools/vibeos-build/src/artifact_store.rs`, `#[cfg(test)] mod tests`.
No production RPC fault-injection flags are added.

| Original Python test | Shipping native coverage / retained facade check |
| --- | --- |
| `test_digest_collision_compares_actual_bytes` | `digest_collisions_compare_bytes_and_cannot_replace_the_first_blob`: private test digest override forces two different byte strings to the same hash; publication refuses the second without replacing the first or creating its index. |
| `test_kill_after_blob_rename_never_exposes_partial_action` | `publication_crash_exposes_no_index_and_gc_recovers_without_waiting`: spawns the native unit-test executable with a private test-only crash worker; exits after blob rename and before index creation; asserts no index, orphan/stage/stale-lease GC. Helper `killed_during_publication` is removed with its Python monkeypatch. |
| `test_disk_full_manifest_publication_exposes_no_action` | `disk_full_during_manifest_write_exposes_no_action`: private action-index write hook returns ENOSPC; no index is visible and orphan blob/stage remain collectable. |
| `test_restore_refs_verifies_shared_action_once` | Exact hash count in `restore_refs_hashes_each_distinct_action_once_and_gc_can_drop_dead_refs`; Python `test_restore_refs_returns_one_verified_handle_per_shared_action` retains shared-handle deduplication and receipt count, then corrupts bytes between calls and requires a new restore to detect them. |
| `test_gc_hashes_only_the_blobs_it_deletes` | Exact zero-kept-blob hash count in `publication_hit_verification_and_gc_keep_bytes_immutable`; Python `test_gc_keeps_protected_blobs_without_certifying_their_content` proves GC leaves a changed protected blob alone while consumer lookup detects corruption. |
| `test_clone_or_copy_copies_and_falls_back_when_the_kernel_refuses` | `copy_range_fallback_restarts_both_files_only_for_allowed_errors` forces EXDEV/EINVAL/ENOSYS/EOPNOTSUPP and checks restart/truncation, then ENOSPC/EIO and checks refusal. Python `test_clone_or_copy_transfers_open_fds_through_the_native_tool` transfers >3 MiB through actual inherited descriptors and verifies bytes and parent FD lifetime. |

All other original Python tests are retained, including multiprocess single-producer,
parallel distinct actions, killed in-flight producer, supervisor attachment, durable
refs, threaded once-per-supervisor verification, corruption/quarantine, missing-blob
repair, live leases and PID reuse, filesystem accounting, GC callbacks, and runtime
scheduled-GC controls.

### Executor controls

`tools/test_artifact_executor.py` keeps public preparation/mutation failures, actual
namespace isolation, provision identity, relocation, normalized graph and three-arch
flag controls. Its former mocked run-success/failure/postcheck cases now execute
`artifact_executor.rs::tests::supervision_success_failure_and_postcheck_controls_preserve_final_evidence`
through a private `RunHost`. Native integrity tests cover the complete prepared-input
mutation matrix. Real signal and abrupt-owner-death tests use owned worker processes,
check inherited admission-lock release and prove an unrelated process survives.

### Supervisor controls

The old Python FakeAPI model is replaced by private `RuntimeHost` implementations in
`artifact_runtime_tests.rs`, using the shipping native store. Controls cover miss/hit,
clean and verification rebuild counts, nondeterminism, request/tool/config/source changes,
worker refusal, binding failures, complete failure receipts, zero-request final audits,
outer failure, expired owners, unsupported requests, explicit ineligibility, protocol
validation, clean-only per-arch retirement, missing-only exact repair, source/tool changes
during repair, shared-reference revalidation, scheduled GC and held-permit broker avoidance.

Additional tests use real config files to reject preflight and post-hit changes, accept
inert edits without changing the action, retain foreign/standalone/current-lease refs,
and preserve a failed request receipt when final tool validation also fails. Public
Python tests retain the environment-change callback, supervisor/receipt contracts and
CLI disk-admission routing. Fault injection is confined to Rust tests.

`test_artifact_runtime_real.py` compiles real isolated bodies from two independent
checkout roots and checks four consumers share one action. `test_artifact_repair.py`
reproduces missing-blob repair through the real worker. `test_artifact_ninja.py` and
`test_artifact_consumer.py` exercise the shipping Rust consumer's direct native command
protocol and CMake/Ninja invalidation, including deliberately insufficient-watch controls.
`test_artifact_inputs.py` checks bounded resource helpers retain inherited permits while
the persistent metadata server releases them. These host controls do not replace the
integrator's cold OS build and desktop smoke gate on all three architectures.
