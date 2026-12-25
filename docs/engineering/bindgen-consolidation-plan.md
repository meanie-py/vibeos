# Bindgen consolidation: a few checked-in sys crates instead of 1,700 islands

Status: DRAFT, 2026-12-19, partly decided (see below). Roadmap: Phase 1 item 9, "Type bindings".
Measured on origin/master `af42ac4e654`. Nothing here has been built.
Owner: proposed only, see the end.

## Goal

Every Windows type, constant and function signature has one Rust definition, in a checked-in sys
crate that we own. A module imports it. No module carries a private generated copy. When this is
done, nothing in the normal build or in routine work needs the C headers.

## Where we are

| | |
|---|---|
| Generated files (`types_*`, `bindgen_*`, `island_*` and similar, three arches) | 1,763 files in 581 crates, 790 MB |
| Share that is byte-identical to another file | 112 MB in 397 groups |
| amd64 alone | 588 files, 6.4M lines, 22,659 struct and union names |
| Names that appear with more than one field shape (amd64) | 1,206 |
| of those, a different number of fields | 487 |
| of those, a different `repr` (mostly packed or not) | 375 |
| amd64 generated files that mention `size_of` or `offset_of` at all | 55 of 588 |
| Generator | `tools/rustconv/gen_driver_types.sh`, about 17,900 lines, over 500 module profiles |
| Existing `-sys` crates | 18; `ntdll-sys` has 533 dependents, `ntkrnl-sys` 154, the other five I counted have 7 or fewer |

The shape counts come from a text comparison with common integer aliases folded together. They
overstate real conflicts, because private types can share a name and alias spellings differ. They
are a work list, not a bug list.

Three facts shape the design:

1. **The conflicts are mostly version and packing choices, not noise.** Most profiles build at
   `_WIN32_WINNT=0x502`, others at anything up to `0x0A00`. So `NOTIFYICONDATAW` has 14 fields in
   70 crates and 15 in 14 crates, and `NLSVERSIONINFO` has 3 or 5. A caller passes `cbSize` from
   that struct, so moving a crate to the newer shape changes what it sends at run time.
2. **The shell interfaces depend on include order.** `IShellFolder` is packed in 34 crates and not
   in 30, because `shlobj.h` opens `pshpack1.h` before including `shobjidl.h` (roadmap, known bugs).
   One crate has to pick one answer.
3. **The islands have almost no layout assertions.** `ntkrnl-sys`, `ntdll-sys` and `winlogon-sys`
   have `size_check` files, and only `ntkrnl-sys` has `offset_check`. Adding assertions is a gain
   from this work, not something to preserve.

## Decided (user, 2026-12-18, roadmap item 9)

- Consolidate into a few shared, checked-in sys crates per header family: NT/NDK, Win32 user,
  kernel/DDK, COM/OLE. They are the source of truth. Layout assertions stay.
- Generated files are never hand-edited. Hand-written types live in sibling modules. The generator
  takes a blocklist. There are no edit markers inside generated output.
- Regeneration is deliberate: a tool clones upstream at a pinned commit into a temp directory, runs
  bindgen and shows the diff against the checked-in crate.
- Documented Win32 types may come from `windows-sys` or win32metadata. Kernel internals and the NDK
  stay ours.
- A codemod moves module imports. The headers retire last.

Decided by the user on 2026-12-19, relayed by control-plane:

- `windows-sys` is a cross-check first. Whether it also becomes a source is decided after the pilot.
- No git history rewrite. Deleting the islands will not shrink the repository's history.
- `ntkrnl-sys` still has its i386 files (`bindgen_i386.rs`, `hal_bindgen_i386.rs`, `offset_check_i386.rs`,
  `size_check_i386.rs`, `inline/ke_i386.rs`) after the native i386 kernel was deleted (`cf86ca76914`, 2026-12-24);
  they are listed as left over in `x64-primary-plan.md`, step 6. i386 stays in the user-mode crates.

## Design

### Crates

| Crate | Holds | Starts from |
|---|---|---|
| `nt-sys` | NT base types, NDK, native API | `ntdll-sys` |
| `win32-sys` | documented user-mode Win32: windows.h family, shell, commctrl, winsock, setup | new |
| `com-sys` | interfaces, vtables, IIDs, VARIANT and SAFEARRAY, typelib | today's `com-sys` |
| `ntkrnl-sys` | kernel internals and public DDK | today's `ntkrnl-sys` |

Dependencies run one way: `ntkrnl-sys`, `win32-sys` and `com-sys` re-export `nt-sys` for the base
types, so `UNICODE_STRING` has one identity everywhere. Keep the names `ntdll-sys` and `ntkrnl-sys`
at first; renaming 533 dependents is a separate mechanical commit, or never.

`win32k-sys`, `winsrv-sys` and the driver-framework crates (`kmdf-sys`, `ndis6-sys`, `usb-sys`,
`hid-sys`) stay, and shrink to what is private to their family.

A module's own private structs stay in that module. They become ordinary hand-owned Rust in a
`private_types.rs`, generated once from the C and then owned, with assertions. They are never
regenerated.

### Inside a crate

```
src/gen/<family>_<arch>.rs       generated, never edited
src/gen/layout_<arch>.rs         generated size and offset assertions
src/hand/*.rs                    written by us
gen.toml                         pinned commit, headers, defines, blocklist, post-passes
```

- Anything named in `hand/` is in the blocklist. A check fails if a name is in both.
- `gen.toml` holds a hash of each generated file. `vibeos-cli check` recomputes it, so a hand edit
  fails at once and needs no headers or bindgen to detect.
- One item that is the same on all arches goes in a common file. The amd64 and arm64 files are
  nearly the same size, so most of the third copy should go.

### Versions

Decided: each type has one shape, the newest, under its normal name.

**What happens to code that handles an older version.** In almost every case it needs an older
*size*, not an older struct. Windows works this way: the caller fills in the newest struct and writes
an older size into `cbSize`. The fields of each version are a prefix of the next.

`NOTIFYICONDATAW` on amd64:

| Name | Bytes | Ends before |
|---|---|---|
| `NOTIFYICONDATAW_V2_SIZE` | 952 | `guidItem` |
| `NOTIFYICONDATAW_V3_SIZE` | 968 | `hBalloonIcon` |
| `size_of::<NOTIFYICONDATAW>()` | 976 | nothing, this is the whole struct |

The size constants are field offsets in the newest struct, so they need no second definition.

Today 70 of the 84 amd64 islands that have this struct stop at 968 bytes, because they were generated
for Windows XP. Four real users show the cases:

| Code | Today | After |
|---|---|---|
| `shell32/systray.rs`, `Shell_NotifyIconW` | Receives any version and compares `cbSize` with V1, V2, V3 and full | No change. This is deliberate version handling, done with constants |
| `shell32/user_notification.rs:560` | Newest struct, with `cbSize = NOTIFYICONDATAW_V3_SIZE` | No change. Deliberate, done with a constant |
| `kbswitch.rs:1118` | `cbSize = size_of::<NOTIFYICONDATA>()`, which is 968 only because of how the island was generated | Accidental. Move to the newest struct, so it sends 976. `Shell_NotifyIconW` sets the same flags for both sizes |
| `explorer/syspager.rs:274` | Its own 968-byte copy, embedded in the `WM_COPYDATA` message | Needs a person. Shell32 already sends the 976-byte form, and explorer reads the part both share. Moving it also changes the size of the message explorer sends itself |

**How a mismatch is classified.** The codemod refuses every module whose shape differs from the newest,
and lists where that module uses the type and its size. A person puts each into one of three classes:

| Class | How to recognise it | What to do | Example |
|---|---|---|---|
| Deliberate prefix | Compares or sets `cbSize` with a `_Vn_SIZE` constant | Newest struct plus the constant | shell32 `systray.rs`, `user_notification.rs:560` |
| Accidental | Uses `size_of` only because the island was generated old | Newest struct, after checking that the receiver accepts the larger size | `kbswitch.rs:1118` |
| Whole block | Stores, embeds or copies the old layout as one piece, with a fixed total size | Keep a separately named older struct in `hand/`, with a comment naming who depends on it | To examine: explorer `syspager.rs:274` |

Windows does the third itself. Its SDK has `OPENFILENAME_NT4W`, a separate struct for the older dialog
layout. Our `commdlg.h` has only the size constant, `OPENFILENAME_SIZE_VERSION_400W`.

Explorer looks like a whole block but may not need to stay one. The message is private to shell32 and
explorer, shell32 already sends the newer form, and explorer reads only the part both share. If the
receiver of explorer's own message accepts the larger size, it is accidental.

### Layout authority

Until the C baseline, clang's record layout is the authority: the generator dumps it and writes the
assertions. After the headers retire, the checked-in assertions are the authority and change only in
a reviewed commit.

For the packed shell interfaces, check the Microsoft SDK layout first and record the answer in
`gen.toml`. Do not copy whichever variant is more common.

### windows-sys

Use it as a cross-check first and as a source second. The check compares size, offsets and constant
values for names that exist on both sides, and reports disagreements. Three limits to confirm in the
pilot before relying on it as a source:

- It leaves out COM interface methods, so it cannot replace `com-sys`.
- Its functions are import declarations. Our DLLs *define* many of those names, so only types and
  constants may be taken.
- Its type names differ from ours (`HWND`, `BOOL`, unions), so a direct swap breaks callers.

### The regeneration tool

`tools/codegen bindings regen <crate> [--upstream-rev R]`, in Rust, beside `codegen upstream`, whose
clones it reuses. It works in a temp directory, runs the pinned bindgen and the post-passes, writes
the assertions, and prints the diff. `--write` installs it. It needs no existing `build-<arch>` tree.

That last point is real work. Today's generators read generated headers from
`build-<arch>/sdk/include` (`tools/bindgen-stage.sh`), so the tool has to produce the widl and
version headers itself.

The Python post-passes (bitfields, anonymous members, opaque accessors, unions, ABI projection) move
into the tool one at a time, each proven by identical output.

## Stages

Each stage lands on its own and leaves the tree working.

| | Work | Done when |
|---|---|---|
| 0 | Hash check on generated files. Census tool: names, shapes, users, per arch. A ratchet: no new island, and the island count only falls. | The check is in `vibeos-cli check`; the census replaces the numbers above |
| 1 | Delete byte-identical islands by sharing one copy | Up to 112 MB gone with no type changes |
| 2 | Regeneration tool, proven on `ntkrnl-sys` at the current commit | Output equals the checked-in files, or each difference is explained. Fixes `PCI_COMMON_CONFIG` |
| 3 | Pilot: `com-sys` plus three small shell modules | Codemod works; three arches build; guest behaviour unchanged |
| 4 | `win32-sys`, then user-mode modules in waves, smallest first | Each wave passes the normal gates; island count falls |
| 5 | Driver islands move to `ntkrnl-sys` and the framework crates | Same |
| 6 | Conflicting names, one decision each, recorded in `gen.toml` | No name has two shapes without a reason |
| 7 | Delete `gen_driver_types.sh`. The headers can go when no remaining C needs them | |

Pack and version conflicts are handled when the codemod meets them: it refuses the module and
reports the names. It does not guess.

### What the codemod checks

For each type a module uses, on each arch: is the size, alignment and every field offset in the sys
crate the same as in the island? If yes, it rewrites the import. If no, it stops. The same test
covers constants (value and type) and functions (arity, types, calling convention). This is what
makes the waves safe to run in bulk.

## Risks

- **Build time.** A crate with the whole Win32 surface is slow to compile once, but today the same
  types compile hundreds of times. Measure it in stage 3, and split by Cargo feature only if needed.
- **Type identity.** Two copies of a struct today need casts between modules. Merging removes the
  need, and some casts and transmutes then hide real mismatches. Review those with a lint, not by eye.
- **Calling conventions on i386.** Callback slots lose `stdcall` in the 64-bit files. The i386
  user-mode output stays for WoW64, so `normalize_island_abi.py`'s i386 projection must survive the move.
- **Conflicts with other lanes.** Every wave touches many crates' imports. Run waves between
  integration batches and keep each one small.

## Decided: struct versions

| Date | Decision | Source |
|---|---|---|
| 2026-12-19 | Each normal name has one shape, the newest, and older sizes are constants | user |
| 2026-12-19 | An older struct gets its own name only where the whole old layout is stored or embedded | user |
| 2026-12-19 | The codemod refuses every mismatch. Each refusal is classified as deliberate prefix, accidental, or whole block | user |

## Owners (proposed, not assigned)

- Census, hash check, ratchet: lint-rs.
- Regeneration tool: upstream-sync, since it shares the clones and the cursor.
- Pilot and codemod: whichever lane takes user-mode bindings.
- Layout questions on shell packing: conformance, which found that bug.
