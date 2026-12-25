# Retiring the C from the tree

Status: DRAFT, 2026-12-19. Roadmap: Phase 1 item 9. Measured on master `af42ac4e654`, by reading; nothing was built.
Owner: proposed only, see the end. **Next:** the user reviews upstream-sync's plan (the rest of stage 0 landed 2026-12-19), then
stage 1. **Done when** the last stage below is. No C has been deleted under this plan yet.

This plan covers when a C file may be deleted, in what order, and how we know we are finished. It relies on two others and does not repeat them:

- [`upstream-sync-plan.md`](active-lanes/upstream-sync-plan.md): the C baseline tag, the oracle tool, and porting upstream changes.
- [`bindgen-consolidation-plan.md`](bindgen-consolidation-plan.md): the Rust type crates that replace the headers.

**In short:**

- Translated C can be deleted once a tag holds it and every tool that reads it can read it from the tag.
- The main risk is not a broken build. It is a check that goes quiet because its C is gone.
- So tools change first, then a pilot of three modules, then everything else in waves.
- Headers go last.

## What C is in the tree

11,172 tracked `.c`, `.cpp`, `.cc` and `.cxx` files, sorted by path and by `tools/cohab-registry.json`:

| Group | Files | What happens to it |
|---|---|---|
| In the registry (translated C) | 3,384 | Deleted by this plan |
| Not in the registry, not in any group below | 2,329 | Unknown. Sort first (stage 1) |
| Third-party code in `vendor/` | 2,254 | Stays. Roadmap item 2 |
| Tests in `modules/rostests` | 1,905 | Stays. They test our Rust |
| Generated placeholders, `rust_cohab_stub.c` | 477 | Deleted by changing the link (stage 5) |
| Host tools and test payloads | 349 | Roadmap item 9, "C-era build tools" |
| Optional apps in `modules/rosapps` | 248 | Not built. A decision for the user |
| Keyboard layouts | 135 | Translated; same rules as the registry rows |
| C trampolines for `...` functions | 78 | Stage 5 |
| Tests elsewhere | 13 | Stays |

Three warnings about these numbers:

- **The registry is not proof that a file is unused.** 1,022 of its rows on disk say the file is also compiled somewhere, and 788 name no Rust
  file. It is a work list.
- **The 2,329 are not all translated.** Some were never built here. The largest group is `sdk/lib/crt`, about 600 files. lint-rs's branch
  `twin-oracle-root` (landed, `db51e953554`) adds 205 rows to the registry, which leaves about 2,100. With slightly
  different filters, its owner sorted 1,980 of them by a text search and the i386 build. This is a work list too:

  | Group | Files |
  |---|---|
  | Compiled for i386, so still live | 202 |
  | Commented out in CMake, so probably translated and missing from the registry | 446 |
  | Named in CMake but not compiled for i386: another arch, or a condition | 283 |
  | Never named, but a Rust file has the same name | 448 |
  | Never named, and no Rust file has the same name (430 are in `sdk/lib/crt`) | 601 |

  **The 446 come first.** No file in their directories may be deleted until they have rows. fastfat, cdfs, ks, ide and npfs have the most.
- **A file can be dead in its own module and live in another.** `d3d10` compiles three files from `d3dcompiler_43`. At least 83 C and header
  files also pull in another `.c` file with `#include`.

## When a C file may be deleted

All of these must hold. The deletion tool (below) checks them.

| # | Condition | Evidence |
|---|---|---|
| 1 | No shipped program or driver links it, on any of the three arches | The file is in none of the three arch lists from `tools/codegen port-audit --sources-json`. Not the registry, not a CMake comment |
| 2 | Nothing kept includes it or names it: no `#include`, CMake target, `build.rs` or payload | A search, including across modules |
| 3 | It has a row in `tools/upstream/map.toml` naming the Rust that owns it, or a written reason why none does | The map |
| 4 | The baseline tag contains it, byte for byte | `git diff` against the tag |
| 5 | Every check that read it gives the same result from the oracle root | Same findings and the same number of files compared, before and after |
| 6 | The module's difftest and modrun suites build and pass from the oracle root, where it has them | Run record |

**A module with no suite can still be deleted**, but the map must say so. Deletion loses nothing there: the C stays in the tag, so a suite can be
written later. The list of modules without a suite is a work list for conformance.

`--sources-json` needs all three arches built and current, and it covers C and C++ only. Headers and assembly need a search instead.

Condition 5 counts files as well as findings because a check with nothing to read also reports no findings.

This changes one line of the roadmap. It says to delete a module's C "once its own tests stand alone". With the tag in place, the
C is still available to the tests, so leaving the tree and no longer being needed are separate steps:

1. **Out of the tree:** the conditions above.
2. **Not needed at all:** the module's own tests cover it without a C copy. That can come much later, module by module, and nothing waits for it.

## What reads the C today

upstream-sync's plan has the full inventory. The outcome for each:

| Reader | Outcome |
|---|---|
| `c_oracle.cmake` (the `<target>_c` builds) | Reads the oracle root. Skipped when no root is set |
| difftest crates, 18 | Read the oracle root |
| C-comparison lints, about 42 | Read the oracle root. A missing C file is a finding. Landed (`db51e953554`) |
| Tools that read the objects of `msvcrt_static` and the `ucrtbase` reference libraries | See "The CRT reference C" |
| `port-audit` | No longer reads unused C. Landed (`51cd088dc4e`) |
| `flipped_upstream_drift.py`, `upstream_triage.py`, `wine_pin.py` | Retired. `codegen upstream` replaces them |
| `tools/c_twin.py`, `tools/cnt/farm.py` | Not in upstream-sync's list. `c_twin.py` searches only tracked C files, so after deletion it finds nothing and says nothing. Point both at the root or retire them |
| `lost_fns` and `sign_compare` (binary lints) | They use the `<target>_c` builds. To check: whether they read C any other way |
| `rustconv port`, `resolve`, `profile_derive`, `macro_authority` | Read the oracle root. Used only when a module is ported again |
| Bindings generators | Read headers. See "Headers" |

**The gate must not depend on someone setting a variable.** `vibeos-cli check` builds the oracle root from the tag, caches it, and sets
`VIBEOS_C_ORACLE_ROOT` itself. The cache key includes the tag's commit and the ports applied to it. lint-rs agrees. Nothing builds the root yet.

**The comparison has a blind spot already.** The lints pair C and Rust functions by name. A function renamed in the Rust is not compared, and nothing
reports it. Have the lints print how many C functions found a partner in each module, so condition 5 can compare that number too.

**The CRT reference C.** CMake builds `msvcrt_static` and several `ucrtbase` libraries on purpose, though nothing ships them. Two difftest crates, two
generators and the cohab checks read the built objects, not the source. Dropping `msvcrt_static` once turned master red (2026-10-04). So this C
moves in one change that repoints all of those readers, and it moves last. If that proves too costly, record it as reference C that we keep, next to
`vendor/`, and leave it out of the count.

**When a module stops resembling its C.** Some Rust will be redesigned on purpose, and comparing it with the old C then only produces noise.
Mark it `diverged` on its registry row, with a reason and a date. A module may leave the comparison only that way. The lints that use the row must
honour the mark, and a marked row whose module no longer exists is a finding. Retire by module, not by lint rule: frozen C still catches later
mistakes in the Rust.

## Upstream changes after the C is gone

The design is in upstream-sync's plan: a persistent clone of each upstream, a map from upstream file to Rust file, and a ledger of what was ported
or declined. This plan adds four requirements. upstream-sync agrees with the first and third, and proposed the second and fourth:

1. **The oracle root includes headers from the tag**, both `sdk/include` and private ones. If they came from the live tree, deleting headers
   would break the oracles.
2. **Generated headers are made from the tag's inputs** (`.idl`, `.mc`, `.spec`, `.h.in`). Live inputs would drift away from the tagged C. This
   has no design yet.
3. **Every upstream-derived C file has a map row or a written reason before the tag is made.** A command checks it. After deletion, the map is the
   only link between a C file and its Rust. A row can also say the file is still compiled.
4. **Ported changes are applied to the oracle C by default.** Otherwise the lints report each port as a difference. Conflicts fail loudly, and
   the resolved result is stored so the next run does not hit the same conflict.

The tag must be pushed, and clones that lack it (such as shallow ones) must fail with a clear message.

## Headers

Headers outlive the C, because more than C reads them. Each kind can go at a different time:

| Headers | Still read by | Can go when |
|---|---|---|
| A module's private headers | Its C; its generated Rust types (`gen_driver_types.sh`) | Its C is out **and** its types have moved to a shared crate, or the generator reads the tag |
| `resource.h` and similar | `.rc` files, and Rust constants copied from them | Not planned. They belong to the resources |
| `sdk/include` (1,535 files with the IDL) | Trampolines, GUID files, vendored C, tests, `.rc` files, 187 assembly files, the bindings generators, about 20 lint rules, `vibeos-codegen`, `rustconv` | Last, and only in part |
| Headers inside `vendor/` | The vendored code | With that code |

Four rules follow:

- **Point the bindings generators at the tag before deleting any private header.** Our headers differ from upstream's, so the
  "pinned commit" in the bindgen plan has to mean our baseline tag for anything that came from our tree.
- **`windef.h`, `winuser.h` and the other public headers may never leave entirely.** 181 `.rc` includes use `windef.h` alone, and tests and
  vendored code need them too. Treat what remains as an SDK we ship to C code, not as a source for the Rust.
- **The lint rules that read headers need an answer before stage 6.** Some check our Rust constants against the header. Once the Rust crate is the
  authority, each such rule should read the tag, switch to the layout assertions, or be retired. lint-rs has the list.
- **After stage 7 of the bindgen plan, no Rust definition may come from a live header.** The checked-in crates are the authority.

## The C we wrote ourselves

Neither kind came from upstream, so the tag does not matter for them.

**Placeholders (477 files, 2.1 MB).** A CMake target needs at least one C file. Most also list every export of the DLL, so the linker takes it from
our archive and not from an import library. They are generated, and 248 cargo build scripts name one. To remove them, the link step has to list those
symbols itself, for example with linker arguments built from the `.spec`. Try it on one DLL and compare the export tables. It does not
need Rust 1.100. Most of the 42,541 lines that `port-audit` calls plumbing are these lists.

**Trampolines for `...` functions (78 files).** These are C functions that take variable arguments and pass them to Rust.

- **They don't have to wait for Rust 1.100.** `va_entry!` in `varargs-rust` already defines such functions in Rust on 1.92, with a small
  assembly thunk for each arch. msvcrt uses it, so the remaining files could move now. On
  2026-12-21, 20 of them did (`9c573aa7054`, `2402160b1b7`); 51 are left.
- **What 1.100 changes.** It lets Rust define these functions directly. The thunks and most of `varargs-rust` can then go.
- **Recommendation:** convert only the files that block something, and do the rest once, after the bump. The bump itself waits for the `-sse` flags to go
  (`rust-1.100-bump-plan.md`; `x64-primary-plan.md` cut step 7, owner `research`). The i386 kernel is gone since 2026-12-24 (`cf86ca76914`).

## Stages

| | Work | Done when |
|---|---|---|
| 0 | Land `twin-oracle-root` and `port-audit-coverage` (**done 2026-12-19**: `db51e953554`, `51cd088dc4e`). The user reviews upstream-sync's plan | Both on master |
| 1 | Sort the files with no registry row: translated, never built, or still compiled. Build the map | The map check passes with no unknown files |
| 2 | The user creates the tag. Build `upstream oracle`, then switch every reader to the root | With the C still in the tree, all checks give the same result from the root |
| 3 | Pilot: delete the C of three modules, one at a time | All three are out, and the deliberate break below makes the gate fail |
| 4 | Delete the rest in waves | The count of unused C reaches 0 |
| 5 | Remove the placeholders and trampolines | Their counts reach 0 |
| 6 | Headers, with the bindgen plan's last stage | Every remaining header has a named non-Rust reader |

**Files that were never built and have no Rust** can go in the first wave of stage 4. They need only conditions 1 to 4.

### The pilot

Use three modules, one at a time, each showing something different:

1. A small program with a modrun suite, such as `at`.
2. A module with a difftest crate, such as `sdk/lib/rtl`. This tests the host build against the root.
3. A kernel module with private headers and many lint comparisons, such as `npfs`, after its missing registry rows are added. The headers stay; only
   the `.c` files go.

Then break it on purpose: hide one file from the oracle root and confirm that the gate fails.

### Order of the waves

**Order by what reads the C, not by subsystem.** Modules with the fewest readers go first:

1. Files that were never built.
2. Modules that only the lints read.
3. Modules with a `<target>_c` build.
4. Modules with a difftest crate. `sdk/lib/crt` and msvcrt go last (see "The CRT reference C").

Inside a wave, go by directory, so that one commit removes one module and can be reverted alone. Avoid modules that another lane is porting
upstream changes into. Modules with live C (GUID files, parts of DirectX and the Win32 DLLs) wait until `port-audit` shows 0 for them.

### The deletion tool

`tools/codegen retire-c <module>`, in Rust. It checks the conditions, prints each failure, and lists what would be deleted. `--apply` deletes the
files along with the commented-out CMake lines that name them. It should refuse, with no override option, when a condition fails.

**Freeze the registry first.** It is generated from those CMake comments, so regenerating it after they are gone would drop the rows, and the lints
would stop comparing those files without a word. Once deletion starts, rows are kept by hand or come from the map.

## Done

`port-audit` reports live C and deliberately ignores unused C, so deletion needs a count of its own. It should be a separate command that uses
`port-audit`'s list of linked files, so the two can't disagree, and it should show the C that tools still build on purpose as its own line. Put these numbers on the dashboard, as ratchets
that can only fall:

| Number | Now | Goal |
|---|---|---|
| Live C in core, lines (`port-audit`) | 17,172 at `4764afc837f` | 0 |
| Upstream-derived C files in the tree that no shipped link reads | Not counted yet; at most about 5,800 | 0 |
| Placeholders | 477 | 0 |
| Trampolines | 78 | 0 |
| Headers with no non-Rust reader | Not counted yet | 0 |

**The C is retired when all five are 0**, and every C target that is built but not shipped (49 files, 52,234 lines on 2026-12-18, mostly msvcrt) is
either gone or listed with a reason. What remains is then deliberate: `vendor/`, tests, host tools with their own plan, and the headers those
need.

Deleting files does not shrink the repository's history. It shortens searches, checkouts and the source walks that tools do.

## Risks

- **A check passes because it has nothing to read.** This is the main one. Conditions 5 and 6, the missing-file rule and the pilot's deliberate break all
  exist for it.
- **The registry misses a file.** lint-rs's missing-file rule works from the registry, so it cannot see an unlisted file. About 446 files
  probably are in that state today. Stage 1 comes before any deletion for this reason.
- **Reading the C gets slower for people.** Developers and agents often open the C beside the Rust. After deletion they need
  `git show <tag>:<path>`. Put the command in `AGENTS.md` before the first wave. 1,251 Rust files also carry the original C in a comment; whether to
  keep those is a separate question.
- **Two different C baselines.** Our C has local edits, so upstream's file is not a substitute. Everything must read from our tag.

## For the user to decide

| Question | Recommendation |
|---|---|
| Approve upstream-sync's plan and create the tag | Yes, after stage 1. Everything here waits for it |
| Delete a module's C while its tests still use the tagged copy? | Yes. Waiting for tests that need no C would delay most modules a long time |
| Delete `modules/rosapps`, which is not built? | Keep it out of this plan and decide separately |
| Approve deletion wave by wave, or once? | Approve the pilot, then each wave. The roadmap already says stage by stage |

## Owners (proposed, not assigned)

- Map, tag contents, `upstream oracle`: upstream-sync.
- Oracle root in `vibeos-cli`, lints, the missing registry rows, the `diverged` mark: lint-rs.
- Link evidence, the count of unused C, and moving the CRT reference C: CRT.
- Pilot and `retire-c`: whichever lane is free after stage 2.
