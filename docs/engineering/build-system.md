# Build System — canonical path, shared cache, determinism, cargo-driven link

The durable as-built reference for how vibeos builds. Consolidates four earlier lane docs
(all in `archive/` for the deep detail + war stories): `build-cache-and-determinism-plan`,
`deterministic-builds-plan`, `cargo-drive-cmake-off-roadmap`, `build-tools-self-hosting`,
`cargo-target-model-builtin-vs-buildstd`. Front door for all of this is **`./vibeos-cli
build`** (guide: `tests/qemu/cli/README.md`); the mechanics live in `tools/canon-run.sh`
and `tests/qemu/cli/{build,canon,cachecfg}.py`.


> **Immutable artifact store (ON BY DEFAULT on all three arches since 2026-10-16):** cross-worktree reuse of build bodies by dependency identity — design, interfaces, retention and the `vibeos-cli artifact-store inventory|plan` commands are in `immutable-build-artifacts.md`. Reuse/invalidation measurements and the host-policy/lint-execution notes are in the sections at the end of this doc. Disk retention: `disk-optimization.md`.

## The canonical build path (the keystone)

**Every worktree builds at ONE absolute path: `/tmp/vibeos`.** `vibeos-cli build` (via
`tools/canon-run.sh`) bind-mounts the worktree there inside an unprivileged user+mount
namespace and runs cmake/ninja/cargo inside. Compiler argv, embedded paths, `getcwd()`,
and CMake caches become **worktree-independent by construction** — which is what makes the
shared cache and cross-worktree determinism work at all.

Consequences you'll actually hit:
- **Provisioning a worktree's `build-<arch>` is just a fresh `cmake` configure** (fast on
  cache hits). `vibeos-cli build` auto-provisions a missing dir and auto-migrates a legacy
  real-path one (loud one-time `canonize` rebuild that repopulates the cache). The old
  `cp -a` + sed-repoint ceremony is **retired** — never symlink or hand-copy a build dir.
  `--seed` starts a missing one from a published green build (`disk-optimization.md`).
- **Raw `cd build-<arch> && ninja` no longer works** — the baked paths only exist inside
  the mount. Use `bash ../tools/canon-run.sh ninja <target>` or `vibeos-cli build`. Plain
  `ninja` fails loudly by design.
- Copy the gitignored arm64 boot assets (`qemu/QEMU_EFI.fd efivars.fd`) into a fresh
  worktree for smoke/debug; `boot.img`/`ramdisk.img` are rebuilt by the mkramdisk step.

## Shared compiler cache (mandatory)

**ccache (C/C++) + sccache (Rust) are on by default** (`--no-cache` /
`VIBEOS_BUILD_CACHE=0` to disable) and shared across all worktrees. Because everything
builds at the canonical path, **sccache hits cross-worktree with zero `--remap-path-prefix`
flags** (measured 100% on the same crate from a second worktree). The old det-remap
(`--remap-path-prefix=<root>=/vibeos`) is **removed** — it silently marked every rustc
invocation non-cacheable in sccache (0.8.2: `Non-cacheable reasons: --remap-path-prefix`),
disabling all Rust caching while it was live; canonical paths give the same
path-independence without it. The C `-ffile-prefix-map` stays (its value is now the
canonical path).

Sharp edges (all handled in `canon-run.sh`/`canon.py`):
- **sccache server namespace affinity** — a server resolves paths in the namespace it was
  spawned in, so canon-run stops any live server on entry (race-free under hostlock).
- `.build-tools/llvm-mingw` is a relative symlink that dangles under the mount —
  `canon.ensure_toolchain()` heals it to absolute and provisions it in fresh worktrees.
- Fresh trees exposed generated-header dep rot (RC/cc-rs racing `psdk`/`xdk` winnt.h gen,
  masked for months by copied build dirs) — `build` primes `host-tools asm psdk xdk
  bugcodes errcodes` as a barrier stage before the main ninja.

### Disk sharing is delete-only — hardlink-dedup is BANNED

**Do NOT hardlink-dedup build/cargo trees.** The 2026-07-04 fleet-isolation incident
(AGENTS.md § Worktree Discipline, rule 9) proved it corrupts both ways: in-place writers
(spec2def, `cmake -E copy`, ccache-miss clang) truncate shared inodes under a sibling's
running `ld.lld` mmap (SIGBUS), and shared mtimes silently defeat cargo invalidation
(false-green). Sharing belongs ONLY in content-addressed caches (ccache/sccache).
`vibeos-cli build` enforces this with an **`ISOLATION_FAIL` preflight** (refuses a tree
with shared inodes: build-* at links>1; cargo target at links>2 — cargo hardlinks
deps↔final internally). Fleet disk maintenance is delete-only (`vibeos-cli prune`).
*(The archived build-cache doc still advertises an automated `dedup-build-cache.sh` — that
tool is retired; this section is the current truth.)*

## Determinism / reproducible builds — to be shown again

**Unproven since 2026-12-24.** Until then `build --clean` left most cells' images in place, so
`vibeos-cli repro verify` could compare an image with itself. It now builds twice with no cache and
says NOT PROVEN about a file that either build did not make, but it has not been run that way for a
whole arch yet (roadmap, "Owed work"). Read the results below with that in mind.

Byte-identical kernel artifacts across worktrees on all three arches (gauge:
`vibeos-cli repro`). The rung ladder is effectively complete:
- **Rung 1** (path independence) — landed *as the canonical build path* above.
- **Rung 2a** (PE timestamp, `-Wl,--no-insert-timestamp`) + **2b** (`SOURCE_DATE_EPOCH`,
  derived by `vibeos-cli build`) — implemented, *gate-pending* (not yet enforced).
- **Rung 3** (build.rs/generator date-audit) — clean. **Rung 4** (build-id/debug-GUID) —
  satisfied all 3 arches. **Rung 5** (byte-identity gauge) — built + green ×3.
- Loose ends only: wire 2a/2b into the gate, an optional cross-worktree
  `diffoscope`/`diff-dirs` proof, and the C `trim-paths` add. Tracked in the roadmap
  Check-back ledger.

## Cargo-driven kernel link (cmake-off progress)

`ntoskrnl.exe`/`ntkrnlmp.exe` already link via **cargo with zero cmake-built static
libraries** (`static_libs` is an empty `vec![]`) — the link graduated from cmake
`add_executable` to the `reactos-link` engine (`ntoskrnl/CMakeLists.txt`). "Cmake-off" =
removing cmake as the *orchestrator/producer* too; a quality/hermeticity goal, not a boot
goal (same binaries). What cmake still provides to the cargo build:

| Coupling | Mechanism | Cmake-off blocker? |
|---|---|---|
| `compile_commands.json` | `.c_from_compile_db()` replays clang for the irreducible C floor (~50 files / 10 cells) | **YES — biggest** |
| Generated asm includes | `ks{386,amd64}.inc`/`ksarm64.h` (cmake `native-geninc`) | **YES** |
| Resource `.res` | `gen_ntoskrnl_res.py` needs cmake-built `bugcodes.rc`/`.bin` (windmc) | YES (narrow) |
| ninja orchestration | `add_cargo_module()` sequences the cargo cells | YES |
| bindgen headers | `ntkrnl-sys` FFI | NO — committed |

**Host-tool self-hosting** (needed for cmake-off; legend ✅ self-hosted / 📦 committed
+ drift-guarded / 🔧 in toolchain / 🌐 external): 12 ✅, 4 📦, 3 🔧, 1 🌐 (`windmc`, Homebrew
mingw-w64). `spec2def`/`native-hpp` are self-hosted; `windres`/`widl` ride committed
fallbacks (drift-guarded by the `committed_drift` binary lint (`./vibeos-cli check --strict --arch X`)).

## Cargo target model — builtin triple vs `-Z build-std`

Two ways rustc gets `core`/`alloc`/`compiler_builtins`:
- **Builtin triple** (`x86_64-pc-windows-gnu`, `aarch64-pc-windows-gnullvm`) — rustc links
  the *prebuilt* std that rustup ships for the exact triple. Used for **amd64 + arm64**,
  by BOTH the library crates and (since 2026-07-12) the 42 `*-cargo` link cells. **These
  arches are entirely on pinned STABLE rustc** (`rust-toolchain.toml`).
  i386's user-mode cells (KIND win32dll / win32exe) joined them on `i686-pc-windows-gnu`
  on 2026-10-14.
- **`-Z build-std` + custom `.json`** — rustc compiles std from source for a bespoke
  target. The **only** remaining user is the **i386 spec stubs**
  (`tools/spec-stubs-core/i686-kernel.json`, a no-SSE **softfloat** target — `rustc-abi:
  x86-softfloat` has no builtin triple, so no prebuilt std can exist), on the nightly pinned
  in `.rust-nightly`. The i386 kernel kinds that also used it were deleted with the native i386
  kernel (`cf86ca76914`, 2026-12-24). The stubs move to the builtin triple once i386 user mode
  may assume SSE2 (`x64-primary-plan.md`, cut step 7). `compiler_builtins` supplies what
  LLVM *calls but doesn't define* (softfloat `__addsf3`/`__floatdisf`).

**The policy lives in `gcc.cmake:add_cargo_module`** and is mirrored in three re-runners
that must stay in sync: `tests/qemu/cli/lints.py`, `tools/cargo_orchestrate.py`, and
`sdk/lib/rust/cargo-cell-args.sh` (the dev helper scripts source that last one).

Moving the cells onto the builtin triples means the target spec is rustc's, not ours, so
three things it used to give us are restored/neutralised at build+link time instead:
- **`-C force-frame-pointers=yes`** — the retired json said `frame-pointer: always`; the
  builtin triples default to may-omit (x86_64) / non-leaf (aarch64). Load-bearing: the
  kernel debug toolkit walks the frame chain (`qemu/inspect.sh bt`).
- **`-C link-self-contained=no`** (amd64 only) — x86_64-pc-windows-gnu declares
  `crt-objects-fallback: mingw`, which would prepend the user-mode CRT startup objects
  (crt2.o/dllcrt2.o) to a kernel module. aarch64-pc-windows-gnullvm *rejects* the flag and
  needs no equivalent.
- **Empty CRT stub archives** (`reactos-link`) — both triples name the user-mode CRT in
  `late-link-args` (`-lmsvcrt -lgcc -lkernel32 …`) and rustc offers no way to suppress
  them, so an empty `libmsvcrt.a` etc. on a preceding `-L` shadows every one. This is a
  deliberate HARD WALL: a symbol we fail to provide becomes a LOUD undefined-symbol error
  naming it, instead of being silently satisfied by the user-mode CRT (which would graft
  an msvcrt.dll import onto a kernel driver).
- **`libmemcmp.a` fallback** — dropping build-std loses
  `-Z build-std-features=compiler-builtins-mem`, and the precompiled `core` calls `memcmp`.
  ntoskrnl.exe exports memcpy/memset/memmove on every arch but `memcmp` only on x86_64, so
  reactos-link links `sdk/lib/crt/libmemcmp.a` LAST in the link group — a pure fallback, so
  any cell that already defines memcmp keeps its own.
  **Never hand-write mem\* in Rust to plug this** — it self-recurses; see field manual §9.65.

Trade-offs measured on the 2026-07-12 cutover (amd64): ntoskrnl `.text` **+0.4%** (flat),
most modules **−16…−29%**, but small modules that only *touch* `core` grow sharply (bootvid
+115%, hal +77%) because `x86_64-pc-windows-gnu` sets `function-sections: false`, so
`--gc-sections` cannot strip unused `core` functions and one reference drags in a whole
codegen unit — build-std used to compile `core` with our `codegen-units=256`, giving
fine-grained dead-code elimination for free. Net ISO impact **+0.2%**. arm64 has the mirror
image (`function-sections: true`) and *shrinks*: hal −85%, csrss −80%, ntoskrnl −2.9%.
`-Z function-sections` is nightly-only, so amd64's coarse granularity is not fixable on
stable — accepted.

## spec2def stubs

`spec2def()` (gcc.cmake) writes each module's stubs as `${file}_stubs.rs`, a `#![no_std]`
file that one `rustc --emit=obj` compiles to `${file}_stubs.rs.obj`. There is no cargo
involved, and the bodies are the C emitter's: print the call, raise EXCEPTION_WINE_STUB for a
bare `@ stub`, return 0. Modules still list `${file}_stubs.c` in their sources; a
`cmake_language(DEFER)` at the end of the calling directory swaps it for the object, and gives
a stub-only DLL `LINKER_LANGUAGE C`. A module in another directory naming the `.c` fails at
generate time.
- **amd64/arm64**: pinned stable, builtin triple, prebuilt core.
- **i386**: stable `i686` cannot be used, because it requires sse2 (disabling it warns of a
  future hard error) and the C is `-march=pentium`. The stubs use the pinned nightly and
  `tools/spec-stubs-core/i686-kernel.json` (the pentium json the user-mode cells used
  before they moved to the builtin triple), compiled against a sysroot that
  `tools/spec-stubs-core` builds once per build dir with `-Z build-std`. A float argument is
  printed as its bit pattern there, because the f32→f64 promotion would call
  compiler-builtins' `__extendsfdf2`, which a stub object cannot link.
- `WITH_RELAY` modules keep the C emitter: relay-tracing thunks have no Rust form, and
  `spec2def --with-tracing -s=x.rs` refuses. No module uses `WITH_RELAY` today.
- msvc.cmake's `spec2def()` is untouched.
- Every stub's line names its module, `WARNING: calling stub <dll>!<name>(...)`, which is
  what `tools/stub_hits.py` ranks. `-stub=VALUE` on a typed row (`@ stdcall
  -stub=E_NOTIMPL F(ptr)`) is the non-raising kind: it logs the first call per process and
  returns VALUE (`E_NOTIMPL`, `STATUS_NOT_IMPLEMENTED`, `FALSE`, `NULL` or a number).

## The `--allow-multiple-definition` link flag

The kernel/driver/DLL link still passes `-Wl,--allow-multiple-definition` (lld first-match
wins) — load-bearing for the C↔Rust cohab swap-in phase and for structural runtime dup
symbols (compiler-rt/libgcc + Rust unwind/panic/i128 that each independent staticlib graph
re-emits). **Killing it categorically is a parked lane** (`kill-allow-multiple-def`
branch): a validated `objcopy --redefine-sym` runtime-rename quarantine replaces the flag
for the structural dups, leaving a small genuine-dup tail to fix in source. Resume state +
the flag-off censuses are on that branch; ratchet tool is the `scan_duplicate_symbols` lint rule (`./vibeos-cli check`).

**Per module, it is off where the module is ready (`link_strict(<target>)`, gcc.cmake).**
The flag is a generator expression on the target's `VIBEOS_STRICT_LINK` property, and a
strict module also drops `libclang_rt.builtins`. lld fetches clang_rt for an intrinsic
whenever a Rust member that references it is parsed before the whole-archived
`compiler_builtins` member that defines it, which is a duplicate of a symbol Rust already has.
A module qualifies when it is one Rust graph with no C library: one `core`, one panic runtime,
one `compiler_builtins`. Code that used to come from separate Rust staticlibs goes into that
graph as an rlib. pseh-rust, setjmp-rust and delayimp-rust are split so that is possible:
`*-rt` holds the code, and the `*-rust` facade is the standalone staticlib that adds the panic
runtime. Strict since 2026-10-04: msvcrt, msvcrt20, msvcrt40, crtdll, ucrtbase. Anything the
graph lacks becomes visible: arm64 `__chkstk` (compiler_builtins has none) went to ntdll's
import library until crt-shared-rust grew one. So diff the import table before and after
flipping a module, and use `tools/link_pulls.py --arch A --target T` (lld's own record of
which archive member it loaded, and for which symbol) to see what a link really pulls.

## Build reuse and invalidation plan (2026-09)

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#build-reuse-and-invalidation-plan-2026-09`.)*

Goal: small edits rebuild only affected outputs, without stale-binary false greens.
Keep current clean-build and landing requirements until invalidation is proven.

### First slice: measurement and controls

Implemented: `summary.json.command_timings` records subprocess stage, start offset,
duration, and exit status, including timeout and launch failures. The command journal
has the same fields. Durations include waits inside the subprocess; overlapping
commands must not be summed as wall time. This does not yet measure fleet waits
outside `Run.run`, or separate Cargo lock time from compilation.

Rust cache summaries retain non-cacheable counts/reasons, cache errors, and compilation
counts alongside hit/miss rates. These are server-reported statistics, not proof that
every compiler invocation in the build passed through that server.
Stats reset/collection now use the canonical wrapper, like compilation: previously
they queried the default daemon instead of the worktree-specific daemon. A regression
test checks both calls and their working directories. C/C++ cache counters remain
shared fleet telemetry and can include concurrent work; do not treat them as isolated
per-build counts.

The CLI test suite exercises the shipping CMake source-closure helper with a leaf,
shared dependency, build scripts, and an unrelated crate. This is a source-list control,
not yet an end-to-end incremental-build oracle.

### Next: establish an invalidation oracle

Implemented in `tools/test_build_invalidation.py`, registered in `check-tooling`:
a real offline CMake/Ninja/Cargo fixture compares executed warm and clean outputs.
It tests no-op rebuilds, leaf/shared/unrelated edits, embedded text, build-script
data and script edits, and added/removed shared modules. An invocation journal
asserts that only affected consumers run. Fixture outputs are touched after copying
so their completion timestamps, rather than compiler-output timestamps, drive Ninja.

Two negative controls intentionally omit non-Rust input edges: both produce stale
warm executables that differ from clean executables. This proves the oracle detects
the source-only helper's missing embedded-asset/build-script-data dependencies; it
does NOT certify that helper as a replacement for the broad production edges.

Leaf and shared package-version manifest edits are now covered, with and without
emitted depfiles: only their consumers run, and executed warm/cold outputs agree.
The initial 17 invalidation tests passed; subsequent coverage is recorded below.
Still required before narrowing production dependencies: workspace-inherited
dependency resolution, production generator/replay paths, spec files, and complete
directory-input tracking (native and bindgen controls are described below).
Use Cargo metadata and emitted dependency
information rather than expanding the existing manifest regex. Only then replace
the workspace-wide dependency trigger in `sdk/cmake/gcc.cmake`.

Collect unchanged, leaf-edit, and shared-edit build baselines; include cross-worktree
compiler-cache reuse without sharing generated artifacts. Add explicit fleet-wait and
Cargo-lock attribution plus rebuild reasons. Do not label zero cache requests a miss.

### Follow-through

1. After the invalidation oracle passes, align tool warnings and AGENTS.md around warm
   lane iteration and cold verification in the existing merge queue. Preserve all three
   architecture smokes and exact-tree landing checks.
2. Profile individual source scanners, run proven architecture-independent work once,
   and cache only against complete inputs: source, checker version, configuration, and
   applicable generated headers. Never use sibling generated artifacts.
3. Measure again before considering crate splits. Report queue, compiler, link/package,
   and verification time separately; no speedup claim from cache hit rate alone.

No dependency narrowing, verification removal, or clean-build policy change has been
made in the first slice. Those remain pending work, not implicitly completed steps.

### Initial measurement (2026-09-05)

Warm amd64 run `20260905-010653-build-amd64`, in the bughunt worktree with
the existing kernel fixes and new telemetry: Ninja 4.67s, prime 0.87s, reaffirm
1.33s. Completed checker timings: `scan_ud2` 39.88s, `scan_self_recursive`
27.34s, `verify_match_consts` 109.08s, `scan_extern_arity` 126.94s.
These are individual wall-time samples under fleet load, not a speedup comparison
or the full build duration. Source checks are enabled by default even for ordinary
`build`; distinguish them from compilation when reporting build latency.
This run started before the cache-server reporting fix, so its cache counters
must not be used to judge compiler-cache effectiveness.

The run subsequently completed with WARN in 1122.58s (18m43s), including advisory
source findings. `scan_orphan_modules` alone took 182.46s.

### Scanner fast paths (2026-09-05)

Normalized reachable-file membership is now computed once per crate per orphan
scan, not for every file. This alone measured 178.34s: not a meaningful speedup
over the baseline under uncontrolled fleet load.

The shared module walker now avoids comment/module parsing when raw text cannot
contain the parser's literal module/include tokens. Reachable leaves are still
included in the live set. Generated-include opacity checking similarly avoids
comment parsing only when no `include` substring exists. Comments, strings,
dynamic includes, inline modules, and ambiguous inputs still take the existing
parser path; no new exemptions or persistent result caches were added.

Final whole-workspace orphan scan: 65.44s, versus 182.46s baseline (~2.8x faster).
Captured stdout was compared byte-for-byte with the earlier run and was identical;
both exited 1 with the existing six rootless-file findings. Intermediate module
fast-path-only run: 88.03s, also identical stdout. These are single-run measurements,
not a controlled fleet benchmark or a claim that the entire gate is 2.8x faster.
Dedicated tests protect live-file membership, orphan/stale-banner/phantom findings,
symlink normalization, per-scan membership reuse, and dynamic-include opacity.

### Targeted diagnostics and resolved package graph

`vibeos-cli check --arch amd64 --strict --only TOOL[,TOOL...]` runs selected
source scanners with their normal baseline comparison. It rejects empty/unknown
selections and cannot be combined with baseline rewriting. Its artifact identity
is `check-partial`, coverage is explicitly partial, omitted scanners are recorded,
and even passing selections yield WARN. It does not run the full check's binary,
Cargo-link or committed-drift guards, and does not change the full gate path.

`tools/cargo_depgraph.py --manifest sdk/lib/rust/Cargo.toml --packages
ntoskrnl-cargo kernel-rust` obtains the offline, locked, all-feature/all-target
resolved Cargo graph without writing the lockfile. It includes reachable build,
target-specific and patched local dependencies, rejects missing/ambiguous roots
and incomplete graphs, and reports package manifests. The live kernel example
contains 34 local packages in a graph of 364 packages. No production dependency
edges have been narrowed yet.

Nested build-script Cargo invocations are NOT visible as ordinary Cargo dependencies:
the kernel body must be supplied as a separate root. There is also a SECOND
workspace-wide trigger in `reactos-link::Linker::link` (the loop following
`workspace_root`): it emits `rerun-if-changed` for every workspace crate. Changing
CMake alone will not remove this work. Both layers need complete inputs, including
compiler-emitted `.d` files and explicit non-Rust build-script dependencies.

The host invalidation fixture explicitly orders initial/mutated input mtimes. One
run observed compiled outputs older than initial inputs; the host-clock cause was
not established. Initial inputs are placed in the past and edits newer than prior
fixture artifacts, avoiding sleeps/retries while preserving negative controls for
missing dependency edges. This is a dependency oracle, not a timestamp benchmark.

### Additive production depfiles

`add_cargo_module` now supplements its existing conservative edges with Cargo's
emitted `.d` prerequisites. `tools/retarget_cargo_depfile.py` changes only the rule's
output spelling to CMake's copied PE, preserving the dependency body verbatim.
Unexpected output rules and unsupported output-path spellings fail loudly. CMake
CMP0116 NEW handles modern path transformation; the 3.17 fallback uses Ninja's
build-root-relative output spelling. A mismatched absolute/relative spelling was
caught by the fixture's no-op assertion before production integration.

The fixture proves both embedded-asset and build-script-data changes rebuild the
right executable using emitted dependencies alone, with no manually listed asset
edge. It covers both policy modes and source/build paths containing spaces. This
closes the demonstrated input gap without narrowing any existing production edge.
The full clean gate `20260905-015449-gate-i386+amd64+arm64` passed every build,
strict source/binary check, tooling check, differential test, cohab check, desktop
smoke and network test. Total wall time was 25m11s; desktop boots took 36.71s
(i386), 41.26s (amd64), and 50.87s (arm64). Screenshots were inspected. The overall
WARN reflects the dirty worktree and absence of a push stamp, not a failed stage.
Package-closure narrowing and the reactos-link watcher change remain pending.

The subsequent unchanged amd64 `build --no-check`, run
`20260905-021919-build-amd64`, took 77.69s total but only 1.405s in Ninja, with
zero requests to the correct worktree sccache server. This verifies a no-op for
this snapshot, not all edit scenarios. Binary checks account for most remaining
time. Per-worktree sccache counters can overlap between concurrent architectures.

### Further checker improvements

Comment stripping now scans plain chunks using native regular expressions while
preserving the previous nested-comment, string, escape and unterminated-input
semantics. Tests compare against the previous implementation on 10,000
deterministically generated inputs and large plain chunks. The targeted strict
check `20260905-022227-check-partial-amd64` found zero new findings in
`verify_match_consts`, `scan_extern_arity`, and `scan_orphan_modules`: 189.62s total
versus 256s previously, with the orphan scan taking 22.88s. These are uncontrolled
wall-time samples, not a whole-gate speedup claim.

IRQL scanner controls now build interprocedural summaries from their isolated
fixture workspace instead of repeatedly parsing the entire OS. Cross-file
raise/lower controls and a default-root regression test protect coverage; normal
CLI scanning still summarizes the full OS. All 52 scanner controls passed in
1.40s. No production source checks were removed.

The self-recursion binary checker now fails on disassembler errors, timeouts,
missing tools and empty build inputs instead of reporting clean. Regression tests
cover these failures and successful self-jump detection. These later Python-only
changes passed all 26 tooling checks and a live amd64 binary scan (28 existing
baselined self-jumps, zero new). The subsequent full warm gate
`20260905-023405-gate-i386+amd64+arm64` passed all build, tooling, differential,
strict lint, cohab, desktop and network stages in 20m08s. Screenshots were checked.
Again, the only gate warning was the dirty tree/no push stamp. Warm Ninja times
were 1.52s (amd64), 0.81s (arm64), and 9.67s (i386); strict checks still took
15–16 minutes per architecture. Do not compare this whole-gate duration with the
earlier cold gate as a controlled speedup benchmark.

Implemented next: explicit shared/per-architecture check partitioning:
`source_lint_specs(repo)` currently produces identical commands for each of the
three `check --strict --arch` children (45 scanners, 135 invocations in this
snapshot before partitioning). The gate now runs that complete source suite once after
this worktree's generated inputs are ready, while retaining Cargo-link,
committed-drift, binary and cohab guards for every requested architecture. Both
shared and per-architecture results must pass before stamping. `check --scope
source|arch --strict` exposes these explicitly partial partitions; the arch
partition requires `--arch`, and neither can rewrite baselines or combine with
`--only`. Ordinary unpartitioned `check` still runs its complete previous suite.
Tests cover partition coverage, invalid combinations, failure propagation,
once-only scheduling after all builds, and stamp refusal on either partition's
failure. Full gate `20260905-113218-gate-i386+amd64+arm64` passed every stage;
the sole warning was the dirty tree/no push stamp. The source child recorded
exactly 45 commands in 874s, with per-arch guards taking 80s (amd64), 32s (arm64),
and 86s (i386). All desktop screenshots were checked. Overall time was 26m00s
under integration-build contention: the build matrix finished at 687s. This
proves 90 duplicate source-scanner invocations removed, not an end-to-end latency
speedup against the earlier differently loaded runs.

The continuation also reproduced a CPU-broker fairness bug with real isolated
flocks: total pool capacity was mistaken for availability, allowing a newer
two-permit build to overtake an older waiter while another build held the other
two permits. Admission now follows ticket order; acquiring permits drops the
ticket immediately, preserving concurrent execution. All 30 host-lock/landing-lock
tests passed, including the formerly failing active-holder control. This does
not hot-patch already running processes or sibling worktrees.

An invalidation-fixture run exposed configure metadata dated ahead of Ninja's
generated manifest, causing 100 futile regeneration attempts. Initial generated
CMake metadata now shares the fixture's initial source epoch. Regeneration stays
enabled; no retry or dependency assertion was removed. A test deliberately dates
`CMakeSystem.cmake` one day ahead and verifies normalization and no-op behavior.
The suite now contains 18 invalidation tests. This is fixture clock ordering, not
a change to production build timestamps or proof of the host's clock-step cause.
The final tooling rerun passed all 26 checks with both the timestamp and admission
fixes included. The admission change was exercised by isolated real-flock tests;
already running fleet processes were not changed underneath the gate.

### Expanded invalidation controls

The fixture now covers workspace-inherited package versions, lockfile-only Git
revision changes, and generated Rust built from a watched input directory. Git
dependencies use an isolated local repository and Cargo home; no network or
shared cache mutation is needed. Warm outputs are compared with executed cold
outputs, and invocation journals check affected consumers.

Two demonstrated constraints prevent depfile-only narrowing:

- A Cargo directory watch appears as a directory prerequisite in its emitted
  depfile. Ninja notices additions/removals but not an existing file's content
  edit. The negative control ships stale generated Rust on that edit. Emitting
  both the directory and every input file closes all three cases in the fixture.
  Production directory watches still need an audited input-expansion mechanism;
  this fixture does not change them or certify arbitrary directory trees.
  `reactos-link::Linker::link` currently emits precisely these `src` directory
  watches for workspace crates, so this is relevant to replacing its broad loop,
  not merely a hypothetical fixture limitation.
- Cargo's depfile does not supply the lockfile edge. Changing only the pinned
  Git revision leaves the warm executable stale without an explicit Ninja
  dependency. Adding that edge rebuilds all workspace consumers and matches
  cold output. Production `add_cargo_module` already preserves this edge; do
  not drop it during package-closure narrowing.

Workspace-inherited version edits rebuild all three fixture consumers, with and
without emitted depfiles. This proves inherited package metadata, not inherited
dependency/feature resolution. The generated Rust case uses `OUT_DIR` and
`include!`, not the production bindgen pipeline. No production trigger was
narrowed, no baseline changed, and no boot code changed in this test-only slice.
All 25 invalidation cases passed as part of all 26 `check-tooling` checks. No
OS build or desktop smoke was rerun for these test/documentation-only changes.

#### Native compiler inputs

Twelve additional fixture cases compile and archive real C or preprocessed
assembly, then read the linked native symbol from a Rust executable. They
exercise source-only and included-header-only edits with three input policies:
no outer depfile, source-only build-script watches with a depfile, and explicit
source/header watches with a depfile. Only the affected leaf should run; warm
and cold executed outputs are compared.

The negative controls distinguish both missing layers. Without an outer edge,
Ninja never invokes Cargo. Without a Cargo header watch, even deleting the copied
executable to force that invocation still leaves the native value stale. Explicit
header watches plus the emitted depfile close both layers in this fixture.

This uses fixture-owned host compiler calls, not production `reactos-link` or
cc-rs header discovery. Production native include-closure auditing, actual bindgen
generation, spec-file inputs, and workspace-inherited dependency resolution remain
required before narrowing production triggers. No production code is changed.
All 37 invalidation cases passed within all 26 `check-tooling` checks. OS builds
and desktop smokes were not rerun for this test/documentation-only batch.

#### Production native discovery and real bindgen controls

`reactos-link::native_deps::compile` now obtains a Make depfile from the same
GCC/Clang invocation that compiles a native source, preserving target, language,
defines, and include ordering. `-MD` includes system headers too; `-MMD` would
omit SDK headers passed through `-isystem`. Every discovered file becomes an
explicit Cargo watch. Missing, empty, or unsupported depfiles hard-fail, and an
old depfile is removed before compilation so it cannot mask missing output.
The production C-shim, individual assembly, spec-stub, and assembly-archive
cc-rs paths use this helper. Archive member order and link ordering are retained.

Two host fixtures call this shipping helper through the actual `reactos-link`
dependency. Editing a transitive system header with a space in its name rebuilds
only the C/assembly consumer and matches a cold executable. Parser unit controls
cover escaped spaces/hash/dollar paths, continued lines, and malformed rules.

Four more controls run real bindgen, include its output into Rust, and change only
a nested header's constant and struct layout. With the generator's own depfile,
warm output matches cold output; without it, the generator and final executable
stay stale. Bindgen emits an absolute output target: CMP0116 NEW makes that match
Ninja's target, while OLD requires retargeting with the shipping depfile helper.
Both policies have positive and negative controls. Using OLD with an unretargeted
absolute depfile instead rebuilds on every no-op (the fixture's no-op assertion
caught this).
The host fixture gate therefore requires `bindgen`/libclang and Cargo's cached
cc-rs dependencies in addition to the existing CMake/Ninja/Rust/native toolchain;
missing prerequisites fail the test rather than skipping this coverage.

These are additive safeguards, not a complete graph replacement. Work left at
that stage included:
compiler-command replay and committed-flags C paths, native header generators,
binding regeneration/postprocessing for the committed per-arch islands, spec
inputs, directory membership/shadowed-header changes, and inherited dependency
resolution. In particular, `generate_ks_inc` treated an existing output as
memoized across build-script runs; input discovery alone could not make that
generator fresh. The next slice addresses that shortcut. No broad production
edge is removed.

The first gate's tooling run exposed another fixture setup clock edge: a copied
executable was 430 ms older than its initial source. Setup edits made after the
constructor were incorrectly treated as post-build mutations. Initial setup now
keeps the past epoch until the first compile, which explicitly reconfigures to
consume initial CMake edits. Only edits after a successful build use the strict
newer-than-artifacts epoch. A deterministic forward-clock setup control preserves
the no-op assertion and proves a later genuine edit still rebuilds. Production
timestamps and dependency edges are untouched by this fixture correction.
The corrected tree passed all 26 `check-tooling` checks, including 44 invalidation
cases and the native depfile parser's Rust unit tests. The original gate's tooling
failure remains in its artifact record; the separate rerun verifies the fix.

Clean gate evidence: `/tmp/vibeos-cli/20260905-225220-gate-i386+amd64+arm64/summary.json`.
All three builds, desktop smokes (screenshots inspected), architecture partitions,
the shared source partition, cohab checks, network tests, and difftests passed.
The gate's overall verdict is `FAIL: TOOLING_FAIL` from the initial fixture-clock
failure above, not an OS failure; the corrected tooling rerun passed separately.
No green gate stamp is claimed for this dirty-tree run. The previously queued
tip `2e016c6595fe` landed independently as `41589edd0c53` through the conductor's
green integration gate; this new production/test batch is a separate local change.

#### Compiler replay and invocation-scoped native generation

The compiler-command replay, committed-flags C, geninc compiler, and host-tool
compiler paths now use the same depfile discovery as cc-rs. Command tracing sees
the augmented command. Relative prerequisites are resolved from the compiler's
working directory before Cargo watches them; compile-db entries need not execute
from the build-script directory. Failed compiler commands retain their failure
status rather than being obscured by an absent depfile error.

`generate_ks_inc` now uses `InvocationOutput`: it regenerates on the first request
in each new Linker invocation, then reuses that result in memory. A surviving
file in OUT_DIR no longer bypasses compilation, dependency discovery, or updated
constants. The reuse avoids recompiling once per assembly consumer.

Four C/assembly controls exercise the shipping cc-rs and raw-command paths,
including a different compiler cwd and a transitive system header with spaces.
Two generator controls compile and execute a real C generator whose header sets
the generated Rust constant. The disk-existence negative control stays stale
even when Cargo sees the edit; the invocation cache matches cold output and a
journal proves two requests invoke the generator only once per build script.
These test the shipping cache/discovery mechanism, not the full SDK geninc
layout extraction or a complete cmake-off OS image.

Still owed before dependency narrowing: runtime input discovery in other
generators, complete cmake-off generator validation,
committed bindgen-island regeneration/postprocessing, spec inputs, directory
membership/shadowing, and workspace-inherited dependency resolution. Broad
production watches remain in place.

The first tooling run in this slice failed two older controls (bindgen without
header tracking and directory-only removal tracking). Fixture time ordering now
also covers membership changes and generated outputs: additions/removals stamp
the parent directory, existing-file edits do not, and an executed CMake edge
stamps its output after current fixture inputs. Missing edges never execute that
completion step and remain stale. A deterministic day-ahead input control proves
no-op stability after an executed rebuild; all eight focused clock/bindgen/
directory cases passed, including the negative controls. This changes only the
fixture clock model, not production timestamps, graph edges, or assertions.

Verification: the corrected tree passed all 26 tooling checks, including 49
invalidation cases. The clean gate at
`/tmp/vibeos-cli/20260905-234449-gate-i386+amd64+arm64/summary.json` passed all
three builds, desktop smokes (screenshots inspected), architecture/source
checks, cohab, difftests, and all 15 network tests. Its overall `TOOLING_FAIL`
records the first fixture failures above; the subsequent full tooling rerun
passed separately. No clean green gate stamp or master landing is claimed for
this local batch.

#### Native-hpp runtime template discovery

`native-hpp` now optionally accepts `--depfile <path>` and records files actually
loaded by its recursive template parser, not just its compiled C headers. It
emits a single `vibeos-native` Make rule with escaped paths. Failed generation
removes the partial depfile; output and depfile write/close errors fail the
command. A malformed `$include` missing its closing parenthesis reports an error
instead of dereferencing a null pointer.

The cmake-off `generate_xdk_headers` path uses `native_deps::run_hpp` to remove
stale dependency output, request fresh discovery, and publish Cargo watches
relative to the tool's working directory before installing the temporary header.
The ordinary two-argument hpp interface and CMake's recursive XDK header watches
are unchanged. No production watch narrowing is part of this slice.

Four CMake/Ninja/Cargo controls cover tracked/untracked nested fragments under
CMP0116 OLD and NEW. They require no-op stability, leaf-only invalidation, and
warm/cold equivalence for the tracked path; untracked edits remain stale. The
tracked controls also replace an include and then edit its newly discovered
fragment. A host-tool control compares all six real XDK template outputs byte
for byte with/without discovery, checks special-character escaping, and requires
hard failures for missing/malformed inputs and an unwritable depfile path.
Two more controls force buffered header/depfile write failures through owned
symlinks to `/dev/full`, checking nonzero status and partial-depfile removal.
This is real template generation coverage, not a complete cmake-off image test.

An additional Cargo transport limitation remains owed: its emitted executable
`.d` preserves unescaped `#` and `$` in filenames even when the build script
correctly watches those paths. Ninja then splits the prerequisite and rebuilds
on a no-op (`ninja -d explain` identifies nonexistent partial filenames). The
end-to-end controls use spaces, which Cargo escapes; the hpp protocol separately
tests `#`/`$` escaping. Do not claim arbitrary-filename closure or narrow broad
watches until the Cargo-to-Ninja transport has a lossless mechanism.

The committed-island isolation slice below replaces the kernel/HAL generators'
shared temporary names and live-crate writes. Spec watches
already exist at the `Linker::link` call sites for both exports and import libs;
their outstanding item is a real generation/invalidation control.

Verification: all 26 tooling checks passed, including 56 invalidation cases.
The clean three-arch gate at
`/tmp/vibeos-cli/20260906-105002-gate-i386+amd64+arm64/summary.json` passed all
builds, desktop smokes (screenshots inspected), architecture/source checks,
cohab, difftests, and 15 network tests. Its 35m06s wall time includes fleet
build-queue waits; it is not an isolated build-speed measurement. Overall
`WARN` is solely the dirty-tree/no-push-stamp condition, not a failed check.
This batch is local work, not a master landing.

#### Staged kernel/HAL bindgen regeneration

The kernel and HAL scripts now share `tools/bindgen-stage.sh`. Both are
**stage-only**, including no-argument invocations: outputs go to a new private
`.build-tools/bindgen-runs/` directory, or a caller's new `--output-dir`.
Existing output directories and destinations inside another Git worktree are
rejected. Generated build headers must be present in this worktree and cannot
be symlinked to foreign inputs. The pinned toolchain may still be shared.

Raw bindgen output and header depfiles are retained under `raw/`, postprocessed
islands/helpers under `src/`, and `COMPLETE` is created only after every pass
succeeds. ABI normalization targets only the staged `bindgen` or `hal_bindgen`
stem. It no longer scans unrelated integrated islands. HAL postprocessing now
fails on a missing kernel export spec instead of silently dropping raw-dylib
data-import annotations. No generated Rust is installed by these scripts.

`tools/test_bindgen_generation.py` exercises the shipping scripts, actual
bindgen, postprocessor, and ABI normalizer on small owned header fixtures.
Eleven controls cover concurrent byte-identical runs, private defaults, nested
header/layout changes, shared-helper extraction, callback normalization, HAL
data imports, failed bindgen/normalization/spec lookup, and refused unsafe
inputs/outputs. A host Rust consumer executes the postprocessed amd64 fixture
and observes its changed layout. These are generator controls, not proof of
automatic Ninja invalidation or full regenerated-kernel ABI conformance.

Real production-header regeneration also succeeded for kernel arm64/amd64/i386
and HAL amd64/i386. Repeated normalized outputs were byte-identical. Retained
staging roots for this run are `.build-tools/bindgen-runs/kernel-verified-20260906`
and `.build-tools/bindgen-runs/hal-verified-20260906`. Committed bindings remain
untouched; reviewing/installing staged output and booting it are separate work.
Other crates' generators have not yet been migrated to this staging mechanism.

Verification: all 27 `check-tooling` checks passed, including the eleven new
generator controls. Focused controls and direct shellcheck passed after the
final isolation edits. The CLI shellcheck partition also passed at
`/tmp/vibeos-cli/20260906-114626-check-partial-amd64/summary.json` (explicitly a
partial diagnostic, not a full gate). Staged output differs from integrated
bindings; repeatability does not establish that those differences are safe to
install. No OS images or integrated Rust changed, so this tooling-only slice
did not rerun desktop smokes or claim a new full-gate stamp.


## Build invalidation

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#build-invalidation`.)*

The Cargo link edges now consume compiler-discovered dependencies instead of the
entire Rust workspace. There were three separate causes of excessive work:

- CMake listed every workspace source as an input to all 39 Cargo-linked modules.
- `reactos-link` also watched every crate's source directory. Invoking an
  otherwise unrelated module therefore reran its build script and link work;
  it was not merely a cheap Cargo freshness check.
- Nested builds removed `RUSTC_WRAPPER`, disabling the sccache wrapper configured
  by `vibeos-cli`. The shared compiler-environment cleanup now preserves that
  wrapper while removing the outer compiler/target pins.

A module's `.rc` files record what windres reports (`reactos-link/src/rc_inputs.rs`): the
preprocessor's depfile for the includes, and `--verbose` for the icons, bitmaps and manifests
its statements load, wherever they lie. A report that cannot be read fails the build. The
build's date and commit are in `revision.h`, apart from `buildno.h`, because everything that
includes it is built again after every commit; among the resources only sysdm's do.

`reactos-link/src/cargo_deps.rs` reads each nested staticlib build's emitted `.d`
file and publishes those inputs through `cargo:rerun-if-changed`. This carries
transitive Rust sources, embedded assets, and build-script inputs into the outer
Cargo depfile. Manifests of the contributing packages are included explicitly:
Cargo tracks these internally, but the outer build must know to invoke it first.
Crates emitting both `staticlib` and `rlib` share a dependency file that can name
the `rlib`; both spellings refer to the same compilation's input closure.

CMake retargets the outer depfile to the copied PE output. Its explicit bootstrap
inputs cover the link crate, declared body crates, shared link engine, workspace
configuration, lockfile, and compiler pins. Generated artifacts and CMake target
prerequisites retain their producer dependencies. Native compiler dependency
files continue to cover actual headers and assembly inputs. Missing or malformed
nested dependency data stops the build.

A cold build does not require an old depfile: its missing output runs the build
edge, which produces the complete dependency file for subsequent edits. A new
Rust module is discovered through the edit introducing its module declaration.
An unrelated source edit no longer wakes the edge in either Ninja or Cargo.

The obsolete CMake `rust_kernel` prerequisite was also removed from both kernel
variants. It compiled a separate `kernel-rust` archive that neither Cargo link
consumed. The actual UP and MP builds still build and link their respective Rust
bodies, with their existing features and generated-header prerequisites.

`tools/test_nested_cargo_deps.py` builds and runs real executables through CMake,
Ninja and nested Cargo. It verifies transitive source edits, embedded assets,
build-script data, manifest-only feature changes, an unrelated edit that must not
rerun the link, and paths containing spaces. It exercises both archive-only and
archive-plus-rlib crates. A recording compiler wrapper proves that the nested
dependency compiler retains its wrapper after the shipping environment cleanup.
These tests run under `check-tooling`.

Generated outer Cargo depfiles on all three architectures now show
`ntoskrnl-rust/src/ke/time.rs` feeding only `ntoskrnl` and `ntkrnlmp`, and
`win32k-rust/src/window.rs` feeding only `win32k`. Previously both were explicit
inputs to all 39 Cargo link edges per architecture. The CMake kernel archive
removal and dependency propagation passed the full three-architecture gate at
`/tmp/vibeos-cli/20260912-175050-yx_10_7g-gate-i386+amd64+arm64/summary.json`.

The build-engine changes, including cache-wrapper preservation, passed the full gate:
`/tmp/vibeos-cli/20260912-175728-yyqcu3no-gate-i386+amd64+arm64/summary.json`.
All builds, desktop/network smokes, conformance, source/binary lints, tooling and
differential tests passed; the only warning was the uncommitted tree. The host
link-engine unit tests also passed (5 tests).

The media freshness validator now checks each Cargo-linked PE against that same
compiler-emitted input closure. Its former workspace-wide newest-source check
incorrectly rejected unrelated services after a selective kernel rebuild. Missing
or malformed dependency evidence fails loudly. Directory watches recurse as Cargo
does. Regression tests cover unrelated edits, real source and manifest edits,
escaped paths, directory watches, and missing inputs.

A real amd64 CLI rebuild after touching the kernel and win32k source inputs
relinked exactly ntoskrnl, ntkrnlmp, and win32k; all binary checks and the media
freshness validator passed:
`/tmp/vibeos-cli/20260912-182641-zm1ujdix-build-amd64/summary.json`.
This was a warm dependency-invalidation probe, not a replacement for the clean gate.
An i386 refresh also passed the new validator and binary checks:
`/tmp/vibeos-cli/20260912-182741-277su0zb-build-i386/summary.json`.

### Permit investigation

The delayed work was a detached WoW64 integration gate for `7e7f1275ff1b`,
submitted at 15:57 and landed at 18:21 on 2026-09-12. Its gate artifact is
`/tmp/vibeos-cli/queue-batch-01789249935459649416/20260912-175215-7kjhce67-gate-i386+amd64+arm64`.
The user confirmed that lane runs from cron. Agent pause did not stop it.

Whole-build permits have since been replaced with runnable compiler/linker
admission; see [host job scheduling](#host-job-scheduling). The cron continues
normally, with integration work participating in the shared execution budget
once it updates its checkout.

### CMake option projections for Cargo links

The shared link engine previously emitted a watch on all of `CMakeCache.txt` when
reading `ENABLE_CCACHE`, `_WINKD_` or `GDB`. That put the cache into 366 AMD64 PE
depfiles in the batch-6 rollout tree. Switching `VIBEOS_WOW64_NO_STAGE` during guest
restaging then invalidated those links even though their inputs were unchanged.
The recorded reuse restage logged 368 Cargo-link edges and 886 artifact-store hits,
with no store producer calls (`phase6-warm-run02/build-amd64-restage.artifacts/`).

CMake now generates a separate Boolean input for each option under
`CMakeFiles/reactos-link-config/`, preserving its timestamp when its content is
unchanged. Each link watches only the options it reads. Existing true spellings
and unconfigured pure-Cargo defaults are preserved. A configured build with a
missing or malformed projection fails with a reconfigure diagnostic.

The real CMake/Ninja/Cargo fixture in `tools/test_nested_cargo_deps.py` reproduced
all three consumers rerunning after a media-only option change with the broad
watch. It now proves that unrelated reconfiguration runs none of them, each real
option rebuilds only its reader, and turning options off updates executable
behavior. Identical reconfiguration is also a no-op. Native refusal tests cover
missing, corrupt and unknown inputs.

CMake also rewrites `compile_commands.json` on identical reconfiguration. A real
CMake control recorded the same SHA-256 with a changed mtime. The link graph now
has one `copy_if_different` producer for a stable copy of that database. Ninja
restat leaves its consumers fresh when commands are unchanged. The Rust depfile
retargeter verifies exact byte equality before substituting this declared input
in the copied PE rule. Cargo retains its full original database watch, including
for direct invocations. Other prerequisites and phony rules remain intact.

The native provenance check compares the snapshot against the current database
before accepting a build or boot. A changed database therefore fails verification
until Ninja has propagated it, even if timestamps appear older than the PE.
Missing or unequal snapshot inputs also refuse depfile publication. The real
fixture counts both Ninja edges and Cargo build-script runs, checks executable
behavior after a genuine compile-command change, and confirms that identical
reconfiguration executes no link edge.

**Per-target shards (2026-12-12).** An identical database was only half the problem:
any configure that adds or drops a target changes its bytes. Switching `--winetests msi`
to `wininet` queued 568 edges, nearly all cargo links, and finished 204 of them inside a
7200 s budget (`20261211-200245-j6AYsk`), although no cell's own commands changed. Every
reactos-link lookup is scoped to one cmake object dir (`CMakeFiles/<target>.dir`), so the
`reactos_cargo_compile_db` edge now runs `tools/build-infra ccdb-shards`
(`tools/vibeos-build/src/ccdb_shards.rs`). It writes the whole-database snapshot as before,
plus 4096 hash shards under `CMakeFiles/reactos-link-ccdb/`, each holding every entry that
mentions a target's dir, and touches only the files whose bytes change. Every shard is a
declared BYPRODUCT, so Ninja restats the links after the edge runs. reactos-link
(`src/ccdb_shard.rs`) reads and declares the shard of each target it replays. It falls
back to the whole database where there are no shards, or where they lag it (Cargo run
outside Ninja after a reconfigure). The RPC cells (services, winlogon, lsasrv, samsrv)
also stopped watching `build.ninja` for their widl command. They now watch cmake's own
`<name>_s.c`, which Ninja rewrites exactly when that command changes. With both, the same
amd64 suite switch runs no cargo link: 126 s of Ninja and 458 s in all
(`20261212-043701-z4MPpm`). `tools/test_nested_cargo_deps.py` proves both properties:
an added target relinks no shard reader, and a changed command relinks only the readers
of its target. Placeholder TUs generated at configure use `vibeos_write_if_changed`
(CMakeMacros.cmake). A bare `file(WRITE)` re-stamps the file on every configure, so
its object recompiles and its archive goes out of date for every consumer. The HAL acpi,
generic and legacy stubs and cmlib's did this; urlmon's `proxy_clsid.h` had already been
fixed for the same reason.

**What of the workspace and the tools reaches every cell (2026-12-19).** In the week to this
date 36 of master's 142 merges forced nearly all of the ~707 cells per arch to rebuild. 30 of
them had no cause but one of two rules, both now narrower:

- *`sdk/lib/rust/Cargo.toml` and `Cargo.lock`.* Adding a crate edits both. Cells now depend on
  `build-<arch>/CMakeFiles/rust-workspace-inputs/inputs.json`, written by `tools/build-infra
  workspace-inputs` (`workspace_inputs.rs`) only when a part that can change an output does:
  profiles, resolver, patches, registry crates. The member list is left out, but dropping a
  member whose directory stays still moves it, because cargo would then refuse that crate. Use
  `reactos_rust_workspace_inputs()` (`sdk/cmake/rust-workspace-inputs.cmake`) in a new Rust
  edge, never the two files.
- *The artifact store's identity* (`artifact_api.rs implementation_identity`). It hashes its
  Rust sources as code (`code_identity.rs`): comments and `#[cfg(test)]` items do not count.
  Build-driver code that decides no compile's options or environment belongs in
  `build_reporting.rs` or `stage_supervision.rs`, outside the identity.

The combined fix passed two real three-architecture trials at
`df08aa31d3d37abb46105b4c844513661c09c956`. The steady AMD64 restage logged five
Cargo-link edges versus 368 previously; its main Ninja phase took 19.8 s versus
406.6 s. The full warm suite took 311.41 s versus 1222.79 s. Methods, cache histories,
smoke evidence and timing limitations are in
[the rollout record](build-infra-native.md#warm-invalidation-follow-up).
Five Cargo links remain (`services`, `winlogon`, `urlmon`, `ntoskrnl`, `ntkrnlmp`);
investigating their individual generated inputs is tracked as follow-up work.


### What the whole-cell cache keys on

The cache (`tools/vibeos-test/src/cell_cache.rs`, wired in `sdk/cmake/gcc.cmake`) stores
cargo's `.exe` and depfile. Steps after cargo (pefixup, the forwarder fix, depfile
retargeting) run on a copy after every hit, so their tools are ninja dependencies of the
edge and not cache inputs. Keep it that way: host tools are built with the distro's gcc, and
its package version in `.comment` (plus the build ID) differs between worktrees. With
`pefixup` as an input to every cell, lanes built under different gcc updates never shared.

Known limit: `samsrv` and `lsasrv` run `widl` inside the cell, so it is a real input there.
Those two cells miss between lanes whose host tools came from different gcc packages, until
the older lane rebuilds its host tools.

A hit restores the `.exe` and a depfile without the cargo target dir, because the lane never
built those files. Checks that look further need one of these:

- `rust_ub_deny` reads the bodies' warnings through `<exe>.cell-cache`, where a hit keeps the
  depfile as recorded, with the store blob of each body. The warnings of bodies a cell built
  privately (`out/body-storage/`) come back in `<crate>.cell-objs/private-warnings.jsonl`.
- A check that opens a file in a cell's OUT_DIR needs that cell built: pass `NO_CELL_CACHE` to
  its `add_cargo_module`.
- `verify_cohab_coverage` reads msvcrt's body archive, and `verify_ucrtbase_cohab` and
  `ucrt-burndown` read ucrtbase's with its stub object. Their `RESTORE_BODY_ARCHIVES` makes a
  hit restore it to `<crate>.cell-objs/body/`, and makes every good run or hit write
  `<exe>.body-sources`: the archive's hash and the hash of each source it was built from.
  The checks compare those contents, and fall back to dates only for an archive without a record.
- `scan_dropped_shim_members` reads the cell's C archives. A hit restores them to
  `<crate>.cell-objs` beside the `.exe`; the next real build of the cell deletes that copy.
- `scan_import_shadows` needs the link line and its archives (1.0 to 1.7 GB an arch). A real
  link records an extract instead (`<crate>.cell-objs/link-facts.tsv`, written and read by
  vibeos-build's `link_facts.rs`): each name that an import library offers and a Rust object file
  on the same line defines, and the hash of the image, without which the lint refuses it. It
  holds names and no verdict, so a change to the rule needs no new entries; a change to its
  format does (`VERSION`). A cell restored without one is reported as not judged.

## Host job scheduling

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#host-job-scheduling`.)*

Build commands no longer reserve CPU permits. They hold only their own build
folder's exclusive lock. That lock fails closed and remains active even if legacy
CPU throttling is disabled. Waiting for a duplicate build cannot consume CPU
capacity. Host policy stays pinned for the build's lifetime.

`tools/host-jobs` is a dependency-free Rust runner. CMake native compile/link
rules, Cargo's Rust compiler wrapper, and reactos-link's native compiles pass
through it. Ninja and Cargo coordinators never hold execution slots. A lone
build can use the host's available parallelism; all worktrees share the same job
slots. The outer Cargo pool exposes the visible CPU count rather than reserving
six links per build. Individual Cargo invocations still use one job, avoiding
nested Cargo job multiplication.

The default is one slot per available logical CPU, with a separate link cap of
at most one quarter of that count and one link per 2 GiB of currently available
memory. Rust invocations producing executables or dynamic libraries count as
links. These are process admission limits, not CPU affinity or memory quotas.
`VIBEOS_HOST_JOB_SLOTS` and `VIBEOS_HOST_LINK_SLOTS` override them; an existing
explicit host build policy supplies its aggregate job budget.

Admission prefers interactive work, then integration, then background. After
120 seconds waiting, a job joins the oldest-first top priority. Running jobs
finish; priority applies at the next admission. Link waiters skip CPU admission
when the link limit is full, allowing ordinary compilation to proceed. A shared
futex event wakes waiters without consuming a notification descriptor per job;
a bounded timer covers aging and legacy lock changes.

One elected waiter dispatches a batch of eligible jobs when the queue changes.
It assigns concrete slots; recipients claim their own execution locks, while
other waiters sleep. Granted slots count against capacity before the compiler
starts. This avoids a convoy where every waiter rescans the entire queue under
one lock and the next eligible compiler waits behind those scans. No persistent
broker daemon is required.

Flocks represent ownership, and no command inherits one. Daemons retain inherited
descriptors, and any job can start one: a cargo edge or `cargo build` reaches sccache
through `RUSTC_WRAPPER`, and the server it spawns outlives it (2026-12-18: nine of 18
slots were locked by idle sccache servers). Every job therefore has a short-lived
guardian, which holds close-on-exec descriptors until the command finishes,
even if the original launcher dies. This does not attempt to cancel a detached
merge conductor when an interactive agent pauses.

`vibeos-cli host-status` reports both legacy reservations and runnable jobs, and prints
`LEAKED slot N held by pid P (name), no ticket` for a slot lock no ticket accounts for.
A build that starts stops its own worktree's sccache server if that server is idle, holds
such a slot, and no other job of the worktree is queued or running; other holders are only
reported.
`--json` includes each job's command, state, class, checkout, owner build PID,
artifact directory, submitting launcher PID, and guardian PID.
This makes a detached integration build visible independently of whether its submitting agent is currently active.

### Migration

The old four-permit pool remains for older worktrees and native TCG. New jobs
discount capacity occupied by those legacy holders. This is one-way cooperation:
an old client cannot see new execution slots, so it can cause temporary
oversubscription if it starts after new jobs have been admitted. Updating lanes
removes that mismatch. No sibling worktree, shared policy, or running cron is
modified by installing this implementation.

Correctness locks, host disk admission, source checks, binary checks and smoke
criteria are retained. The job scheduler is not a substitute for those gates.

### Regression evidence

`tools/test_host_jobs.py`, included in check-tooling, runs the Rust process tests
and real CMake/Cargo fixtures. Controls cover global concurrency, priority,
aging, link waiters, changing capacity, legacy occupancy, launcher death,
cache-daemon descriptor isolation, 144 waiters under a 32-descriptor limit,
command failures, paths containing spaces,
and transitive native header invalidation. CLI unit tests verify that build
coordinators take no CPU reservation and still exclude duplicate writers.

The first admitted amd64 build passed binary and freshness checks:
`/tmp/vibeos-cli/20260912-191801-yf9z_c2o-build-amd64/summary.json`.
The overlapping gate's amd64 build waited 34.5 seconds for that same build
folder, with **zero CPU permits held while waiting**:
`/tmp/vibeos-cli/20260912-192001-5safcqv7-build-amd64/summary.json`.

The former strict-check Cargo link PoCs were retired. Their assumption that
ntoskrnl/ntdll/ntdll_vista live off the shipping path is obsolete: all three
are normal `add_cargo_module` targets and are exercised by the real build and
smoke gate. The duplicate probes reused mutable Cargo target directories,
bypassed admission, and could race a concurrent clean build. Source/binary
checks and committed-artifact drift checks remain in strict lint.


## Lint execution

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#lint-execution`.)*

`build --arch X` compiles, checks the resulting binaries, and stamps boot media.
Source analysis runs through `check` or the gate. `build --check` opts into the
advisory source sweep; the old `--no-check` remains accepted. Smoke retains its
artifact freshness checks and desktop markers.

Source scanners and independent tooling suites use the CPUs available to the
process, rather than a fixed eight-worker default. `VIBEOS_LINT_JOBS=N` sets an
explicit budget; invalid values fail. Results remain ordered by registration,
regardless of completion order.

### Incremental source facts

`tools/lint_facts.py` stores pure function results in worktree-local SQLite
databases under `.cache/vibeos-lint/`. Keys cover input contents, scanner source,
declared helper dependencies, the cache implementation, Python, and tree-sitter
versions. The cache never trusts source mtimes. WAL supports overlapping readers
and writers, and serialized values cannot execute Python code. A failed extraction
does not publish an entry; cache errors remain explicit failures.

| Analysis | Reused work | Work repeated each invocation |
| --- | --- | --- |
| Extern declaration drift | Types, declarations, definitions, calls per file | Workspace type resolution and declaration/definition comparison |
| Extern arity | Declarations and definitions per file | Current module reachability and symbol joins |
| Calling conventions | Shared declaration/definition facts for local and import checks | Crate definitions, import libraries, specs, and provider comparison |
| IRQL balance | Call sets, wrapper facts, function findings | Cross-file propagation; findings are keyed by the current summary |
| Type alias contradictions | Alias declarations per file | Current architecture tables and width comparisons |
| Match constants | Constant names and local bindings; module edges | Current dependency closure and glob resolution |
| Octal, reference counts, wide literals, dropped prints | File-local findings | Current source inventory and baseline comparison |
| Invented constants | Rust declarations per file | Current C/header oracle comparison |
| Macro shadowing | Empty function definitions per file | Current crate-level macro relationships |
| Dropped assertions | Function assertion counts per file | Current C/Rust correspondence |
| Mask drift | Lexical regions | Current constant catalog and comparisons |

Other scanners keep their existing execution and cache policies. Generated-header
and binary checks are not treated as pure source facts. This is a full inventory
check, not a git-diff-only scan: added/deleted files and changes to distant
definitions participate in the next comparison.

The expensive AST selectors execute inside tree-sitter instead of visiting every
token in Python. IRQL propagation intersects indexed call sets rather than running
a growing regex alternation over the workspace. Type-width checking constructs
one alias table per architecture rather than copying it per declaration. Module
reachability facts are shared by its consumers; match-constant resolution reuses
source text and resolves each imported module once per invocation.

`VIBEOS_LINT_CACHE=0 ./vibeos-cli check` bypasses the shared fact cache for comparison
with recomputation. Scanners with older private caches retain their own controls.
Baselines are always read afresh. Neither cached findings nor cache hits bypass
the zero-new-findings comparison. Fatal scanner diagnostics override otherwise
baselined partial stdout.

### Build dependencies in the gate

Tooling and the audited source-only partition start alongside builds. Binary
checks and smoke start as each architecture finishes. The differential host tests
wait for the requested x86 builds: their C oracles consume amd64 objects and
headers, and their SEH layout probe consumes i386 headers. They do not need to
wait for ARM64. Remaining generated-input checks run after the build matrix.

CMake no longer scans the whole Rust workspace for every module. Cargo depfiles
carry each module's actual input closure, so concurrent Cargo output cannot race a
workspace glob. A cached configure without `build.ninja` is retried automatically
on the next build.


### Parallel Cargo links

The normal CMake build gives each outer Cargo link its own directory:
`sdk/lib/rust/target/<crate>-<arch>-cargo-link/`. Previously all outer links
shared `target/`, whose Cargo lock serialized Ninja's apparently parallel jobs.
The existing inner Rust library directories and package features are unchanged.
The new directories are included in the architecture-specific clean operation.

Ninja's `vibeos_cargo_links` pool exposes the visible CPU count; these outer
Cargo processes are coordinators. Actual compiler/linker execution shares the
host-wide Rust job scheduler. A single build can use idle capacity, while
competing worktrees share the same execution slots with priority and aging.
Each Cargo invocation uses one job to avoid multiplying nested parallelism.
See [host job scheduling](#host-job-scheduling) for admission, ownership and
legacy-client migration. `VIBEOS_CARGO_LINK_JOBS` remains an explicit outer
coordinator cap at configure time.

The CMake/Cargo test uses two real build scripts with a mutual-start barrier:
sharing one Cargo output lock fails; the shipping directory/pool setup passes.
The ucrtbase binary surface check also invokes `nm` once for its complete object
set rather than spawning one process per object. An unreadable member fails the
complete comparison instead of dropping that member from the evidence.

### Validation in the overhaul worktree

2026-09-12, after merging `origin/master` at `da59236b670`, with 24 visible CPUs:

- Full warm `check --strict`: 17 seconds, zero new findings.
  `/tmp/vibeos-cli/20260912-171919-r7am4lnk-check-all/summary.json`
- Shared-cache-disabled `check --strict`: 79 seconds, zero new findings.
  `/tmp/vibeos-cli/20260912-171652-y744a89x-check-all/summary.json`
- Full warm gate: 244 seconds. Three builds, three desktop smokes, network smoke,
  three conformance lanes, binary/source lints, differential tests and all 46
  tooling checks passed. Dirty-tree warning only; no push stamp.
  `/tmp/vibeos-cli/20260912-171618-rbo7cr9k-gate-i386+amd64+arm64/summary.json`

The handoff reported 180 seconds for the old parallel source sweep. The warm
strict result is about 10 times faster; this is an iteration result, not a claim
that an empty fact cache costs 17 seconds. Build outputs remained worktree-local.
The clean builds also completed, but their cache state differs from the earlier
serialized run, so these results do not assign a numerical build speedup.


## Three-build capacity trial

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#three-build-capacity-trial`.)*

Owner: bughunt. Implemented locally; **not activated**. The old default remains
four CPU permits / two concurrent builds until the shared policy is installed.
The prior scanner/storage lane landed as `6527e86c881d`; this is subsequent work.

### Policy and bounds

`vibeos-cli host-policy` reports the active policy, proposed trial, and rollout
blockers without changing capacity. The trial is six CPU permits, two per build,
six Ninja jobs per build, and one Cargo job per invocation. Three builds can
therefore admit at most 18 simultaneous Ninja jobs on this 24-logical-CPU host.
This bounds compiler-process fanout, not rustc/LLVM internal threads or memory.
Windows-host boot capacity is unchanged. Debug info and cache settings are unchanged.

An optional file `build-policy.ninja-steps` beside the policy (one number, 1 to the slot
count) sets how many steps ninja may start in one build. The job slots
(`max_builds` x `ninja_jobs`) stay the same, so it lets a build use slots that nobody else
holds. Without the file a build starts `ninja_jobs` steps. The value is the user's decision.

The policy lives at `<HOSTLOCK_DIR>/build-policy.json`, outside worktrees.
CPU clients pin it under a shared lock from admission through permit release;
activation/rollback requires the exclusive lock. Invalid policy, conflicting
per-client lease counts, and active-policy admission timeout fail closed.
`BUILD_POLICY_REFUSED` is inconclusive to the (since retired, 2026-11-08) merge train — i.e. never a code regression; the integrator now treats it the same way.

### Coordinated rollout

1. Land this tooling and update every registered worktree before enabling it.
   `host-policy` lists older trees; it does not modify them. Drain old loaded
   CLI parents and raw compiler jobs too: updating files cannot update a running
   Python process. Independent clones/raw launchers must join the same cutover.
2. On upgraded clients, `host-policy --pause` refuses new and queued CPU work;
   current holders finish normally. It does not kill jobs or stop old clients.
   Stop external launch loops for the drain window. No pause was installed by
   implementation/testing of this slice.
3. Once clients and raw artifact jobs are drained, `host-policy --apply` installs
   the trial atomically. It refuses active CPU locks, policy-unaware worktrees,
   live artifact CLI/compiler processes, and a job budget above visible CPUs.
4. `host-policy --resume` allows new CPU work. Confirm `host-status --json` reports
   six permits and inspect each build summary's `build_policy` field.

This is cooperative admission, not an OS quota. The source-capability and
process checks are rollout guards, not protection against someone later checking
out old tooling or starting raw Ninja. Do not claim a safe mixed-version trial.

### Measure, then decide

Compare gate wall time, CPU/directory wait, and build-stage durations against
the previous two-build gate. Sample MemAvailable, swap activity, CPU/memory/I/O
pressure, and desktop boot verdicts throughout a cold three-build interval;
idle-memory snapshots alone cannot establish a safe peak.

Initial stop criteria: sustained MemAvailable below 8 GiB, sustained swap-out
or memory pressure, new OOMs, or materially worse boot/gate latency. Pause new
admissions, let holders drain, then `host-policy --rollback` and `--resume`.
Rollback restores four permits/two builds while retaining conservative job caps.
It does not kill active compilers or promise immediate memory reclamation.

Local verification: all 480 CLI tests (including 11 policy tests), lint/format,
and CLI type checks passed. Real `host-policy --apply`
refused the busy fleet without writing an active policy. No host-wide pause or
capacity change was applied, and no three-build performance result is claimed.

Do not increase to four builds before measuring this trial. Removing permits
held during source analysis and fixing nested cache-wrapper propagation remain
separate latency work; increasing capacity does not resolve those bottlenecks.

### Measured: `cargo_jobs` (2026-09-14, drained fleet)

Prompted by a suggestion to adopt the **GNU make jobserver** so a solo lane could
use the whole box. It is a real protocol and cargo is a client (`jobserver-0.1.34`),
but we should not adopt it, and the thing actually worth fixing is smaller.

**`host-jobs` already solves what a jobserver solves, and fails safer.** It calls
`admit()` *before* `spawn` (`tools/host-jobs/src/main.rs:583`), so a queued job is a
few-MB wrapper, never a 1-2 GB rustc. Its `flock` tokens are released by the kernel on
death; a FIFO jobserver **leaks a token permanently when a client dies**, so with a
reaper that kills builds the pool would silently shrink. Adopting it would mean running
two schedulers against one budget.

**The `cargo_jobs` policy key is dead code.** `sdk/cmake/gcc.cmake:731` bakes a literal
`CARGO_BUILD_JOBS=1` into each cell's `cmake -E env` line — 39 of them in a configured
`build.ninja` — which overrides the value `build.py:_policy_build_env` takes from the
policy. The inner cargos that `reactos-link` spawns from `build.rs` inherit it too.
So **every cargo cell walks its own crate graph one crate at a time**, and raising
`cargo_jobs` in `build-policy.json` changes nothing. Anyone measuring this by editing
the policy gets a null result that looks like "cargo fanout doesn't help" — a false
negative, not a finding. (The validator also hard-rejects `cargo_jobs != 1`.)

This matters because the cargo cells are the **eleven longest targets** in a
10,483-target amd64 graph (ntoskrnl 23.5s, ntkrnlmp 23.6s, win32k 15.6s, ntdll 10.7s …
124.5s across eleven, on a *warm* rebuild). Ninja runs 6 at once, so the Rust half of
the build is at most 6-wide and cannot fill the 18-slot host-jobs budget.

The width is real: `kernel-rust` pulls **33 crates**. Cold builds of it, wiped target
dir, no `RUSTC_WRAPPER`, idle host (24 CPU / 47 GB):

| `CARGO_BUILD_JOBS` | wall | speedup | peak concurrent rustc | peak Σ rustc RSS | min MemAvailable |
|---|---|---|---|---|---|
| 1  | 20.31s | 1.00× | 1  | 0.91 GB | 43.7 GB |
| 4  |  9.41s | 2.16× | 4  | 1.19 GB | 43.5 GB |
| 6  |  8.32s | 2.44× | 6  | 1.19 GB | 43.4 GB |
| 12 |  6.67s | 3.04× | 12 | 1.93 GB | 43.3 GB |

Reproduced across two independent sweeps (±0.4s). The knee is at 4-6.

**The memory premise behind `cargo_jobs = 1` does not hold for this cell.** Twelve
concurrent rustc cost 1.93 GB in aggregate and moved MemAvailable by 0.4 GB. The
`1` buys a *computable* ceiling (`max_builds x ninja_jobs`), not memory safety.

#### Recommendation

Make the knob live and raise it to **4**, keeping `host-jobs` as the single scheduler —
the 18-slot broker still bounds total rustc, so this fills the existing budget rather
than raising it. Do **not** add a jobserver.

Two cautions before anyone acts on the table above:
- It measures **one cell on an idle host**, which is the solo-lane case and an *upper*
  bound. With 6 cells live under `ninja -j6` the host is already ~6-wide and the broker
  will throttle; the fleet-wide win is smaller and concentrated in the **tail**, when
  fewer than 6 cells remain runnable.
- Removing the `gcc.cmake` literal outright would make a raw `ninja` inherit an unset
  `CARGO_BUILD_JOBS` and default to `nproc` (24) — uncapped. The literal must become a
  CMake variable that defaults to 1, not disappear.

This is a capacity change, so it belongs at a drained fleet boundary under the
"Coordinated rollout" steps above. **Not implemented; no policy was changed.**


### Where the policy lives (2026-09-19)

It used to live under `HOSTLOCK_DIR` (`/tmp/vibeos-qemu-locks/host`). A reboot deletes
`/tmp`, so the cap silently stopped existing: `host-policy` reported `"active": null`,
`_ninja_jobs()` fell through to its uncapped branch, and `_max_builds()` returned its
own default of 4 — **4 builds x ~26 ninja jobs on 24 cores**, which is *more* permissive
than the pre-trial default, not less. Nothing announced this. It was found 13 minutes
into an uptime, while deciding whether it was safe to restart the fleet.

The lock tree is the wrong home for it. Everything else there is `flock` state whose
meaning dies with the process holding it, so losing it on reboot is *correct*; capacity
is durable config and a different lifetime entirely. They are now separate:

| | |
|---|---|
| `hostlock.HOSTLOCK_DIR` | ephemeral — flock files, queues, the land lock |
| `hostlock.POLICY_DIR` | durable — `build-policy.json`, the pause flag |

`POLICY_DIR` resolves to the **main worktree** (`buildpolicy.main_worktree()`, which reads
a linked worktree's `.git` file — no subprocess). It must be one file: eight lanes with
eight capacities is not a cap. Override with `VIBEOS_BUILD_POLICY_DIR`.

`build-policy.json` is gitignored; `build-policy.example.json` is tracked. Any
`vibeos-cli` run seeds the former from the latter if it is missing (`buildpolicy.heal()`),
so a fresh clone builds capped with no command to remember. **The example is deliberately
conservative — one build, four Ninja jobs.** Self-heal is a floor, not a restore: a box
that lost its policy unattended should come back slow. `host-policy --apply` is how you
opt into the trial, and that now persists across reboots.

#### Transition shim — delete when no worktree is stale

A lane on older tooling reads `HOSTLOCK_DIR` and nothing else, so no longer writing there
would leave every un-merged lane uncapped — this change causing the exact crash it
prevents. `buildpolicy.mirror()` therefore keeps copying the active policy to the old path.
Old clients only ever *read* it, so a second writer cannot confuse them.

Because of the mirror, an un-merged worktree is no longer a mixed-fleet hazard, so it is
reported as `stale_worktrees` (advisory) rather than refusing the cutover. `blockers`
now means only live work that a capacity change would race. Refusing to install capacity
because a *paused* lane had not merged would pin the host to the conservative seed and
buy nothing. Remove `mirror()` and the shim once `host-policy` reports no stale
worktrees.


## Fleet verification migration

*(Absorbed 2026-12-10 from `docs/engineering/build-system.md#fleet-verification-migration`.)*

Owner: `bughunt` lane (Codex), gate partitioning and admission migration.
Status: gate partitioning and admission shadow/telemetry verified locally,
2026-09-06. Landing status is reported by `vibeos-cli land-status --mine`. This plan does
not relax current AGENTS.md requirements or authorize competing fleet schedulers.

### Evidence and objective

The reference gate took 35m06s. All builds were submitted at time zero; its last
build completed at 1196s. The shared source partition then occupied another
910.5s, about 43% of total wall time. amd64's first recorded build command was
at 755s, while its main Ninja invocation took 127s. Its desktop smoke command
took 47s. Queueing and a serial analysis tail dominate this example; it is not
proof of the bottleneck in every gate or of the fleet's safe memory ceiling.

Reference: `/tmp/vibeos-cli/20260906-105002-gate-i386+amd64+arm64/summary.json`
and child summaries (local temporary evidence).

The objective is fast lane feedback plus full certification of the exact merged
tree, without duplicating full CI in every agent lane. Preserve all required
checks, real three-architecture desktop markers, and worktree isolation.

### First slice: split and hoist audited source checks

`lint:source` is not entirely source-only. `verify_signatures` needs generated
headers, and `marshalgen audit` resolves configured build directories. Moving
the whole suite to time zero would risk stale reads or races with generation.

The initial early set reads Rust source without following generated includes:

| Check | Input contract | Reference duration |
|---|---|---:|
| `scan_extern_decl_drift` | Rust workspace types and `*-rust/src` declarations; excludes `target/` | 127s |
| `scan_octal_literals` | Rust files under `sdk/`; excludes `target/` | 109s |
| `scan_type_alias_contradictions` | Rust workspace aliases; excludes `target/` and `.responses/` | 83s |
| `scan_irql_balance` | Workspace Rust call-graph facts; excludes target output, bindgen files, build scripts | 84s |
| `scan_ob_refcount` | Workspace Rust function bodies; same exclusions as IRQL scanner | 48s |

These five commands run sequentially in one early worker, overlapping builds.
They previously occupied about 7½ minutes. This is potential overlap, not a
promised wall-time saving: contention can change their and the builds' duration.

Landing follow-up (2026-09-06): `scan_invented_constants` is now the sixth early
check after auditing its Rust-source and scoped C/SDK-header reads. Its fixture
requires a real source/header mismatch, then proves changing generated headers
and Cargo output cannot affect it. New inventory entries still default to
deferred; only duplicate names or removal of an explicitly audited entry fail
inventory construction. The five-check measurements below remain historical.
Verification after syncing master: 442 scanner/CLI tests and 56 build-invalidation
tests passed; type checking passed. A strict real-tree check of
`scan_invented_constants` passed its unchanged baseline in 32s (explicitly partial,
not a gate). Full certification remains the merge conductor's job.

The ARM64 `scan_ud2` corpus concern is tracked in the roadmap's live bug registry;
it is not fixed by rescheduling source checks.

#### Concurrent traversal and incomplete checks

The fleet handoff exposed a stronger requirement than source-only inputs:
post-filtering `rglob` results still enters mutable Cargo/build directories and
can crash while a sibling process removes them. All six early scanners now use
`tools/source_walk.py`, pruning excluded directories before traversal. The
invented-constant C-oracle search uses the same mechanism. Missing or unreadable
included source fails loudly rather than silently shrinking coverage.

Regression fixtures audit both directory entry and file reads, require actual
source reads, and compare findings while generated files/directories churn.
A source-I/O failure is tested separately from harmless generated-output churn.
This traversal audit is a prerequisite for adding any scanner to the early set;
source independence alone is insufficient. Newly added scanners still default
to deferred, not an inventory-construction failure.

Scanner tracebacks, signals, and nonzero exits without findings produce
`SCANNER_ERROR`, even if partial output matches the baseline. Baseline updates
also refuse incomplete results. The gate preserves this classification, blocks
certification, and the merge queue treats it as inconclusive rather than blaming
or recursively bisecting lanes as though it were a new source finding. Required
check inventories and baseline rules for completed scans are unchanged.

Handoff reconciliation: Claude's `f9ca41a6a88` identified the C-oracle traversal
fix; this implementation generalizes pruning without swallowing source I/O
errors. The reported `scan_rawdylib_linkname` scanner is not in this checkout;
audit its traversal before promoting it when it arrives. Neither this change
nor early scheduling resolves the separately tracked ARM64 binary-corpus gap.

Local validation: all 31 tooling checks and 465 CLI/traversal tests passed.
`20260906-185617-check-source-early-all` completed all six scanners in 6m52s;
each finding set exactly matched the previous cold gate (11/49/0/9/8/0), not
merely its baseline threshold. Its WARN explicitly means partial coverage,
not a full gate or push stamp. No new OS build/smoke run is claimed for this
tooling-only slice; the conductor must certify the eventual merged tree.

Mechanism:

- `source_partition_specs` partitions the original command inventory without
  changing commands, findings, baselines, or checker semantics.
- An explicit audited early set runs at gate start. Everything else, including
  newly added checks, defaults to the deferred partition after all builds.
- Duplicate names or missing audited checks fail loudly. Tests require the two
  partitions to be disjoint and their union to equal the original inventory.
- Each child verifies its executed check inventory and reports checked/unchecked
  source checks plus omitted verification categories. The parent independently
  requires the expected inventory and successful results from both partitions.
- Standalone `check` and `check --scope source` retain the complete source suite.
  `source-early` and `source-deferred` scopes are explicitly partial diagnostics.
- Fresh-worktree fixtures and concurrent generated-header/target-output writes
  exercise each early scanner unchanged, with audit hooks rejecting generated
  input reads. Event-based gate tests prove overlap and the deferred barrier.

First evaluate this change without changing broker priorities or concurrency.
Rollback is to restore the single post-build source partition, never omit checks.
Do not enable result caching or parallelize all scanners as part of this slice.

Verification: the clean three-architecture gate completed in 23m44s with every
required stage passing: 5 early + 40 deferred source checks (disjoint union 45),
architecture guards, 28 tooling checks, host difftests, cohab checks, three
desktop smokes, and the 15-test network smoke. Screenshots were inspected.
The early partition took 452s and finished before any build began; deferred
checks took 409s after the build matrix. Fleet admission wait confounds a direct
speedup claim. CLI unit tests passed 394 cases; generated-input isolation
fixtures passed all five cases. The gate reports WARN only because the tree was
dirty at invocation, so no push stamp was minted.

Local evidence: `/tmp/vibeos-cli/20260906-130606-gate-i386+amd64+arm64/summary.json`
and its child summaries. These temporary artifacts are not portable certificates.

### Next: predictable admission (written for the merge train, retired 2026-11-08 — admission items are likely moot; disk-retention items survive in `disk-optimization.md`)

Capacity trial: [the capacity trial section below](#three-build-capacity-trial)
defines a coordinated three-build rollout with shared policy, per-build job
caps, and pause/drain/rollback commands. It is not yet enabled; it does not
replace the priority or lease-lifetime work below.

Second slice implements observation only. Queue and direct-land gate children
inherit `VIBEOS_JOB_CLASS=integration`; ordinary invocations default to
`interactive`, with `background` available as an advisory tag. Tags do not grant
priority or authority. Ticket filenames and actual FIFO admission are unchanged.

`host-status --json` includes an `admission_shadow` proposal, and CPU admissions
emit one JSON record per admission into their existing command logs. The candidate gives
integration a 120-second virtual head start: an ordinary waiter older by more
than 120 seconds wins, so a continuous train cannot indefinitely jump it. This
constant is a hypothesis to measure, not an enforced resource policy. Background
currently has the same candidate priority as interactive work.

New tickets record monotonic queue time. Legacy, malformed, or unknown-class
waiters suppress the proposal rather than being guessed into a class. A shared
`<HOSTLOCK_DIR>/admission-shadow.disabled` file disables proposals across updated
lanes; it never releases locks or changes FIFO. Default directory:
`/tmp/vibeos-qemu-locks/host`. No shared switch is created by this slice.

Permit metadata records `wait_seconds`; build summaries additionally report
`admission.cpu_wait_s` and `admission.builddir_wait_s`, plus whether each grant
actually succeeded (existing timeout behavior is not disguised as a grant).
These distinguish pool queueing from CPU capacity held while waiting for a
directory. They do not yet measure every execution/cleanup phase.

Still owed before enforcement: collect mixed-fleet shadow observations, select
host-wide policy/version negotiation, test crash and same-directory contention
across old/new acquisition protocols, and separate build CPU capacity from
analysis without releasing directory protection. This slice intentionally does
not reverse lock acquisition order or release permits early in a mixed fleet.

Second-slice verification: 404 CLI unit tests passed; after correcting two type
issues, 37 focused tests and all nine static tooling checks passed again. The
full tooling invocation passed every test suite and failed only the corrected
type check (27/28 before correction). A real ARM64 warm build exercised the new
summary fields: CPU wait 0.011s, directory wait 0.002s, both grants confirmed.
Its desktop smoke reached the marker in 45s; screenshot inspected. Both carry
the expected warm-build warning. No new full three-architecture gate or push
stamp is claimed for this observation-only slice.

Local artifacts: `/tmp/vibeos-cli/20260906-133914-build-arm64/summary.json` and
`/tmp/vibeos-cli/20260906-134035-smoke-arm64/summary.json`.

Classify jobs as interactive, integration, or background. Measure queue wait,
resource wait, execution, and cleanup separately. Introduce train priority at
admission boundaries with aging, without interrupting active builds. Observe
proposed decisions in shadow mode before enforcement.

Policy must be host-wide rather than varying with each lane's checkout. Use a
host-wide kill switch and finish/drain active jobs when switching accounting.
Coordinate Ninja/Cargo job limits with resource grants, account for memory-heavy
links, and release build grants before unrelated analysis. Measure landing
latency, throughput, memory pressure, starvation, and boot timeouts before
raising concurrency. Windows-host QEMU and WSL still share physical resources.

During first-slice verification, `host-status` showed both build-permit pairs
occupied while their owners' active children were source scanners, with our
build matrix queued. This is direct evidence that admission grants can outlive
compilation. Releasing CPU capacity must still preserve any build-directory
lock needed by header/binary readers, and new jobs must not hold CPU grants
while merely waiting for a busy build directory. Test that interaction before
changing acquisition order.

Implementation entry points: `tests/qemu/cli/hostlock.py` owns FIFO tickets and
the combined `build_lock`; `tests/qemu/cli/build.py` holds that lock around
`_build_locked`, including binary lints and optional advisory source checks.
Extend the existing broker rather than introducing a second scheduler. Include
mixed-version lanes, crashed waiters, aging, and same-directory contention in
admission tests.

### Disk admission and retention (promoted ahead of priority enforcement)

First disk slice: `vibeos-cli disk-status [--sizes]` reports free bytes, live
reservations, and optional sizes for this lane's build/target outputs and shared
compiler caches. CLI build and tooling entry points reserve estimated growth
before expensive work, under one host lock. Defaults are `REQUESTS` in
`tools/vibeos-build/src/diskspace.rs` (a build, a tooling run), and 20 GiB unreserved headroom. Gate/land parents perform
the headroom check but reserve zero additional bytes; child jobs reserve their
own budgets. These initial estimates require measurement and tuning.

One host policy file, `<HOSTLOCK_DIR>/disk/policy.json`, controls all updated
lanes; the first reservation pins the documented defaults there under the host
lock without overwriting existing policy. Read-only status never creates it.
It has exactly these keys:

```json
{"version":1,"min_free_gib":20,"requests_gib":{"build":26,"check-tooling":4,"gate":0,"land":0}}
```

Invalid policy or unreadable live reservations fail closed. Reservations are
per filesystem (repo, cache parent, temporary and artifact roots, deduplicated
by device); flock ownership makes dead CLI processes reclaimable. A build in a new
or `--clean` build dir is charged the whole `build` budget at admission. One in an
existing build dir starts with 8 GiB (`build-warm`, in the code, not the policy file).
Just before its main ninja a dry run counts the planned steps, and the hold becomes
5 GiB plus 20 MiB a step, up to the `build` budget. If the raise does not fit, the build
waits there, before ninja writes, and prints the figures. A landing build's raise goes
before waiting lanes; a waiting lane lets smaller jobs pass for 5 minutes, then its claim
counts. While ninja runs, a build holds only the smaller of its unwritten budget and what
its remaining edges can still write (bytes written include the cargo target dirs).
`disk` in a build's summary.json records `started_as`, `planned_steps`, `reserved_bytes`,
`raise_waited_s` and `written_bytes`. No CPU lease is acquired first. Refusals emit `DISK_ADMISSION_FAIL`
on stdout even when an artifact file cannot be created, and the merge conductor
treats them as infrastructure failures rather than rejecting code.

This is cooperative admission, NOT a physical quota or a guarantee against
ENOSPC: old lanes, raw tool invocations, standalone smoke/difftest, Windows-side
QEMU storage, and unexpected growth remain outside this first slice. Do not
raise parallelism on the assumption that the whole fleet is already covered.
The initial host policy is created once; nothing is auto-deleted.

Still owed for retention: classify disk growth, choose byte budgets and retention
windows for successful/failed runs, protect the integration working set, and
make cleanup targeted and host-locked with active-job exclusion. Start with
rebuildable completed outputs, not paid translations or blanket cache eviction.
Admission prevents more cooperating jobs starting under pressure; it does not
solve accumulation. Extend the accounting to the remaining writers before
claiming fleet-wide disk safety.

The first within-lane storage pilot and retention interlock are tracked in
[`disk-optimization.md` "Reducing private build output"](disk-optimization.md#reducing-private-build-output-retention-plan), including the
required fleet cutover before cleanup may be enabled. Debug information stays on.

Cache audit: compiler caches are shared under the worktree parent, and canonical
build paths make unchanged compiler inputs reusable across lanes. Per-worktree
servers preserve mount-namespace correctness; they do not imply separate disk
caches. Cargo/Ninja outputs and links remain private, as required by isolation.
On 2026-09-06 the shared caches occupied about 5.5 GiB, versus about 37 GiB for
this lane's three build directories plus Cargo target output. This is a point
measurement after manual cleanup, not a historical attribution of the full disk.
Per-build cache-counter resets have been removed: shared counters are now
explicitly cumulative snapshots, not trustworthy per-build hit-rate deltas.
All four observed live sccache processes used the same shared cache directory.

Disk-slice verification: 435 CLI tests passed, including concurrent reservations,
crashed-owner release, malformed-policy refusal, and stdout-only infrastructure
classification and actionable land-preflight errors. All 30 tooling checks
passed; final CLI tests (including 14 disk cases) and static checks were rerun
green after policy bootstrap and error propagation were finalized.
The ARM64 warm build passed with fresh images: 151s CPU wait, 209s Ninja, 407s
total. Its shared sccache snapshot recorded 87 hits, 23 misses, and zero cache
errors, with explicit shared-counter labelling. Reservations were empty after
both real jobs exited. This is not a new full gate or three-architecture smoke.
Local evidence: `/tmp/vibeos-cli/20260906-171615-build-arm64/summary.json`.

### Focused preflight and evidence reuse

A proposed `vibeos-cli preflight` should provide focused development feedback,
broaden conservatively for uncertain dependencies, and never mint a push stamp.
Its pasted output must say what was checked AND what was not checked; record
the same in structured results. Change CLI guidance and AGENTS.md together when
transferring routine full certification to the train. No policy change yet.

After scheduling is stable, coalesce identical requests and cache deterministic
results keyed by inputs, checker, configuration, and toolchain identities.
Timestamps or changed-file lists are not content identities. Existing fixture
clock/invalidation controls in `tools/test_build_invalidation.py` demonstrate
why timestamp ordering needs independent scrutiny; attach the fleet clock-fix
incident's verified commit/evidence before citing that separate incident as fact.

Share only immutable content-addressed artifacts, never live Cargo/build trees
or cross-worktree hardlinks (the SIGBUS and stale-fingerprint incidents in
AGENTS.md). Fine-grained reuse needs proven dependency coverage. Keep clean
integration builds and fresh desktop boots on all three architectures initially.
Periodic-only cold-build assurance would require a separate later decision.

Failed batches can eventually be diagnosed using the failing check/build stage
on subsets, but every resulting tree still needs full certification before push.

### Boundaries

These slices do not change enforced admission policy, skip checks, alter retry
rules, implement preflight, install regenerated bindings, or push a lane. Other
agents should coordinate ownership before editing the broker, queue, or gate.
The temporary coordination note points here; this version travels with the repo.
