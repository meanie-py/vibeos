# The WoW64 guest set: one i386 user-mode build, shared by amd64 and arm64

Status: DRAFT, 2026-12-19. No guest-set file exists yet. Owner: proposed only, see the end. **Next:** stage 1.
**Done when** stage 5 is. The i386 kernel retirement this fed is the `research` lane's; the kernel was deleted on 2026-12-24 (`cf86ca76914`).
The user has answered the open questions. Read from origin/master `af42ac4e654`.
Nothing here has been built or timed for this document; every number is quoted from the doc named
beside it.

## Goal

The i386 user-mode files that WoW64 needs are built once per source state, as one named and checked
set. The amd64 and arm64 media both take that set. No media build reads a sibling `build-i386`
directory, and the set needs no i386 kernel, HAL, drivers or boot media.

## Where we are

| | amd64 | arm64 |
|---|---|---|
| Who stages | `dll/win32/wow64cpu/CMakeLists.txt`, when CMake configures | `qemu/mkramdisk.sh`, with `VIBEOS_FEX=1` |
| Source | `build-i386`, `build-fex-hello` | the same |
| DLL set | import closure of the ladder guests, about 20 applets and every system32 program's twin, plus `LoadLibrary` names | import closure of `testgui.exe` only, plus `cmd.exe` |
| Size | 303 MB unstripped, of which twins added 109 MB (CMake comment, 2026-12-12) | all twins would cost about 250 MB of guest RAM |
| Waits for an i386 build in progress | yes, `hold_source` takes the `build-i386` lock | only in the gate, by task order |
| Checks that i386 is current | in the media-manifest path, `sources_moved_since` | I found no check |

Costs today:

- **Order.** The gate builds amd64 without the guests, waits for i386, then builds amd64 again to
  stage them. That restage took 377 s and 497 s in one benchmark and 83 s after later fixes
  (`build-infra-native.md`). On a cold lane amd64 took 32 minutes against 16 for the other two
  (`immutable-build-artifacts.md`).
- **Staleness.** The staged list is fixed at configure time. Three mechanisms now patch that: a
  snapshot file, a dependency on the nearest existing directory, and a re-check in `vibeos-cli build`.
- **Unneeded work.** A full i386 build includes a kernel, drivers and boot media WoW64 never loads.
- **Two definitions.** amd64 and arm64 stage different sets by different rules.

### Finding: a manual arm64 FEX build can stage from a moving i386 tree

`hold_source` (`tools/vibeos-build/src/cli_build_entry.rs:54`) returns early for every arch but amd64:

```rust
if arch != "amd64" || args["no_wow64_stage"] == true {
    return Ok(json!(true));
}
```

`mkramdisk.sh` copies from `build-i386` directly. So `VIBEOS_FEX=1 vibeos-cli build --arch arm64`
beside an i386 build can copy files while they are being relinked. The gate is safe, because its FEX
media task waits for the arches it needs. This is from reading; I have not reproduced it. The smallest
fix is to take the same lock when `VIBEOS_FEX=1`. Stage 2 below removes the problem.

## Decided

| Date | Decision | Source |
|---|---|---|
| 2026-09-13 | The i386 kernel, HAL and boot path retire. The i386 user-mode DLLs stay. | user, `x64-primary-plan.md` |
| 2026-12-10 | That retirement comes next, ahead of the `unsafe` reduction | user, roadmap §9 |
| 2026-12-12 | No NTVDM: no DOS or 16-bit support | user, `x64-primary-plan.md` |
| 2026-12-19 | Key the set on the validated dependency model, not the whole tree. Add a scheduled from-scratch rebuild that compares results | user, via control-plane |
| 2026-12-19 | Refinement of the row above, not a reversal: the model covers Cargo cells, and Ninja's recorded inputs cover the rest | lint-rs, via control-plane |
| 2026-12-19 | arm64 ships the system32 twins now, at about 250 MB of guest memory. Memory-pressure bugs are worth finding | user, via control-plane |
| 2026-12-19 | A missing guest set fails the build, on amd64 and on arm64 FEX media, with an explicit opt-out | user, via control-plane |
| 2026-10-16 | The artifact store is on by default for all three arches | user, `immutable-build-artifacts.md` |

The assignment for this spec, from control-plane, adds: user-mode-only output, built once per source
state, shared through the artifact store.

## Design

### What the set is

A directory tree plus `guest-set.json`:

```
bin/      i386 PEs, at their syswow64 names
sxs/      the x86 common-controls assemblies and manifests
data/     .nls and other non-PE files a 32-bit process opens through system32
implib/   import libraries the probe guests link against
guests/   the graded probe guests (hello32 ... apc32)
guest-set.json
```

Each entry records its name, SHA-256, size, group, and why it is in the set: root, import, delay
import, forward, `LoadLibrary` name, registry class, twin, or data. Debug symbols are kept beside the
set, so crash addresses still resolve.

**Groups** let one set serve both hosts:

| Group | Holds | amd64 | arm64 RAM disk |
|---|---|---|---|
| `core` | closure of the graded guests, `cmd.exe` and the stock applets | yes | yes |
| `twins` | an i386 copy of every system32 program, and what those import | yes | yes |
| `tests` | Wine suites and stress guests | when asked for | when asked for |

Each group must be closed: nothing in it may import a file outside itself and the groups it depends
on. That keeps today's rule that a partial set is refused. Measure the stripped size of both groups
before turning the twins on for arm64, and raise the guest's memory to match.

### What decides the contents

One rule file, `boot/media/wow64-guests.toml`, lists roots and groups. The existing closure code
(`tools/vibeos-build/src/payload_closure.rs`) computes the rest. Changes it needs:

- **Twins** are found today by comparing `boot/media/amd64.json` with `boot/media/i386.json`. The
  second file goes away with i386 media. Take the program list from `amd64.json` and find each
  program by its CMake target name.
- **Known gaps** from `x64-primary-plan.md` belong here: the `.nls` files, and the COM servers that
  are loaded by CLSID (jscript, vbscript, scrrun, wshom). Derive both, from the media manifest and
  the registry INFs.

### The user-mode-only build

Add `VIBEOS_GUEST_SET=ON`, valid only for `ARCH=i386`, and one target, `wow64-guest-set`.

It skips `ntoskrnl`, `hal`, `drivers`, the i386 boot loader, win32k and the i386 media. It keeps the
host tools, `sdk`, `dll`, `base`, the user half of `win32ss`, and the requested tests. Known work:

- `CMakeLists.txt` adds `boot` first because it defines targets that others use, so that part has to
  be split out.
- `add_cd_file` calls should do nothing in this mode.
- Any user-mode target that links a kernel import library will show up as a configure or link error.
  I have not listed them.

Cells keep the builtin `i686-pc-windows-gnu` triple they moved to on 2026-10-14, so this build needs
no nightly toolchain. Dropping `-sse,-sse2` is a separate change, possible once no kernel code shares
the triple.

### Sharing through the store

The store holds static archives from nested Rust builds today. Final links are listed as later work
there. The guest set is a new artifact class: a file tree with a manifest.

- **Key.** The recorded inputs of the staged files. See "The key" below.
- **Check on the key.** A scheduled job builds the set from scratch and compares every file with the
  stored one for the same key. A difference means that the model missed an input, or that the build is
  not reproducible. Either way the job fails, names the files, and the store stops serving that key.
- **Publish.** Build, compute the closure, verify it, then publish atomically. A partial or failed set
  is never published. Two builds with the same key and different bytes are a conflict and fail, as the
  store already does for archives.
- **Pin.** Media builds hold a lease on the set while they read it.
- **Size.** About 300 MB per key, deduplicated by blob, so an edit that changes few DLLs adds little.
  Debug symbols add more. Set a retention limit before turning it on.

#### The key

lint-rs's dependency model covers Cargo cells only. Ninja's own graph covers everything else: C objects have their headers
recorded, `.rc` files have dependency files, and `.spec`, `.mc`, `.nls` and libraries are explicit inputs. This is lint-rs's finding,
relayed by control-plane; I have not checked it.

The key is a hash of:

| Part | Source |
|---|---|
| Contents of every input of each staged file, direct and indirect, except order-only inputs | the Ninja graph, and `ninja -t deps` for recorded headers |
| Sorted file names, not contents, of every directory on the include path | the compile commands |
| The command line of each build step involved | the Ninja graph |
| The inputs of each Cargo cell | the cell's own record, which is the part lint-rs's model covers |
| The staging rules | `boot/media/wow64-guests.toml`, the closure code (`tools/fex/wow64-closure.py` today) and the INF files it reads |
| The toolchain, the CMake options and the store's schema version | as for other store entries |

**Leave out order-only inputs**, the ones after `||` in a Ninja build step. They set build order and don't affect the result. One of them is
`compile_commands.json`, which changes whenever any compile command in the tree does, the kernel's included. `ninja -t inputs` lists them with the
rest, and lint-rs knows of no option that drops them, so the key has to read the graph itself. Generated headers that a C file really uses
still arrive through `ninja -t deps`. Check that the other kinds of step also record what they use.

**Kernel edits.** lint-rs looked at four files (notepad.exe, ntdll.dll, kernel32.dll and shell32.dll) in one i386 graph. No kernel source is an input
of any of them, so most kernel-only edits keep the set. There is one exception: 25 headers under `sdk/include/reactos/drivers` are ordinary inputs, so editing one
changes the key. Which step brings them in has not been traced.

Two things must be true first:

1. **The IDL dependency fix has landed.** 391 of the 438 build steps that make headers from `.idl` files don't record the `.idl` files they import. A
   change to an imported file would not change the key. This already affects normal builds. The fix landed
   2026-12-19 (`c980809317f`).
2. **Header dependencies exist.** Ninja records them only when it compiles, so a tree that has never been built can't compute the key. It either
   builds the set, or uses a key stored by the tree that built it.

For the second case, store the input list with each set. A new tree takes the set only if both of these match:

- The files on the stored list, and the rest of the key, hash to the same value.
- The tree's own graph has the same inputs and command lines as the stored ones. A configured tree has its graph before it builds anything.
  This catches a source file added to a module, which is not on the stored list.

It must never take a set because the commit matches, since the tree may have local edits.

**New headers that hide old ones.** A new header earlier on the include path is on no recorded list. Hashing the directory listings catches it, at the
cost that adding any header to a shared include directory changes the key. The scheduled comparison stays as the backstop.

### How media use it

A build for amd64, or for arm64 with FEX, fails if it has no guest set. `--no-guest-set` opts out, and
the media stamp and the test report both say so.

`vibeos-cli build --arch amd64` and `--arch arm64` first ask for the set. On a hit they continue at
once. On a miss one process builds it and the others wait for that key. The build then passes the
path to CMake and to `mkramdisk.sh`.

The staged list must be read when the media is made, not when CMake configures. That removes the
snapshot file, the directory dependencies, `--no-wow64-stage` and the gate's second amd64 build.

Each media stamp records the set's key. `smoke` reports a stale set the way it reports stale media.

## Stages

| | Work | Done when |
|---|---|---|
| 1 | Write `guest-set.json` from today's full `build-i386`. amd64 stages from it. | The staged names and hashes equal today's |
| 2 | arm64 stages from it, twins included, and the lock covers both arches | The arm64 FEX ladder passes with the twins; memory use recorded; the finding above is closed |
| 3 | After the IDL dependency fix: publish to the store with the key above. Add the scheduled from-scratch comparison. Read the list when media is made. Fail on a missing set. Drop the gate's restage. | Two worktrees at one commit share a set; an edit to a kernel source file keeps it; the first comparison matches; amd64 builds once per gate |
| 4 | `VIBEOS_GUEST_SET=ON` build | Its set has the same names as stage 1's, and matching hashes or an explained difference |
| 5 | The gate uses the user-mode build, and `smoke:i386` and the full i386 build go | The conditions in `x64-primary-plan.md`: `ladder:amd64`, `wow64-wine:amd64` and `appstorm32:amd64` green for a stretch |

Stages 1 to 3 use the full i386 build, so nothing is built twice while `smoke:i386` still needs it.
Stage 4 can be developed any time but must not become a gate job before stage 5, or the gate builds
i386 twice.

## Checks to add

- Every import in the set resolves inside its group. This exists; run it on the published set.
- No entry is a kernel image: check the PE subsystem, which the closure code already reads.
- The file list on each media equals the group it asked for.
- A test that changes one i386 DLL source and confirms that both media change.

## Other users of `build-i386`

These read it for something other than staging, and each needs an answer before stage 5:

- `tools/rustconv/gen_driver_types.sh` reads generated headers. Spec 1 (bindgen consolidation) has
  the regeneration tool make its own.
- `sdk/lib/rust/msvcrt-difftest/build.rs` and some payloads (`appstorm32`, `sptiprobe`,
  `ucrtwineab`).
- `qemu/run.sh` and `qemu/runtime_symbolicate.py`, which need debug symbols for 32-bit modules.

## Risks

- **Hidden dependencies.** Some user-mode target may need a kernel output. Stage 4 exists to find
  these while the full build still works.
- **Reproducible links.** Sharing needs the same bytes from the same inputs. Builds run at a fixed
  path and timestamps are off, but whole-PE reproducibility across this set should be measured in
  stage 1 before relying on it.
- **arm64 memory.** The twins add about 250 MB to the RAM disk. Expect new failures from low memory. That is
  intended, but record a baseline first so they are not mistaken for FEX bugs.
- **Less i386 coverage.** The native i386 boot is the only whole-system test of the 32-bit code. That
  is why stage 5 waits on the three lanes.

## Open questions

None for the user. The three asked on 2026-12-19 are answered under "Decided".

## Owners (proposed, not assigned)

- Guest set, closure rules, user-mode build, arm64 staging: fex.
- IDL dependency fix, the key, and the scheduled comparison: lint-rs.
- Store artifact class and retention: the artifact store's owner (Codex, per its doc).
- Gate change and `smoke:i386` retirement: control-plane, with the integrator.
