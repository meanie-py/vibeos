# Lane: upstream-sync — ReactOS as a bug oracle

**Worktree** `/home/curi/Projects/os-playground/vibeos-upstream-sync` · **branch** `upstream-sync`
· written 2026-09-20 by the control plane · **owner: the user**

We forked ReactOS at `5213cf717cf` (2026-02-11). They have moved 1,263 commits since. This
lane makes their work reachable without treating it as a patch queue we owe.

> **STATUS 2026-09-20, late. PHASE 3 IS DONE — the merge is IN.** 1,269 upstream commits
> merged (`28a26f3b664`), 302 conflicts resolved, and the tree BUILDS on i386, amd64 and
> arm64 (`842b5458588`). 3,769 files, +464,486 / −163,249.
>
> Read these three in this order:
>
> | doc | what it is |
> |---|---|
> | `upstream-sync-merge-decisions.md` | **every decision the merge made**, what was declined and why, the three silent hazard classes, the nine build-failure shapes, and the nine things still owed |
> | `upstream-sync-phase4-review-queue.md` | **the payoff**: 194 flipped TUs whose dead C the merge refreshed, top 40 ranked with what upstream actually did |
> | this file | strategy and the phase table below |
>
> Phases 0, 1 and 3 are DONE; 2 was retired (measured, not guessed). **Phase 4 is now the
> whole lane** and it is no longer archaeology: every one of those 194 files is an ordinary
> `git diff` against Rust sitting beside it.
>
> The numbers below were measured on the morning of 2026-09-20 and the merge has since
> consumed them. They are kept because the *method* still applies to the next sync — in
> particular "partition by disk existence first", which turned a 302-file wall into 129
> policy lookups, 65 version comparisons and ~110 files needing a human.

**The framing that matters, and the one thing not to lose:** upstream is not a source of
patches for us to apply. It is an **oracle that tells us where the bugs are.** When they fix
`ntoskrnl/ex/sysinfo.c`, that is evidence our `sysinfo.rs` — translated from the *pre-fix* C —
contains that bug, faithfully reproduced. We did not merely diverge from their code; **we
froze their bugs in Rust at the fork point.** Every upstream fix touching a file we translated
is a lead.

---

> **Note for upstream / the next sync (2026-12-14, crashpad-nopool):** ReactOS's
> `ntoskrnl/io/pnpmgr/devaction.c` `IopSetServiceEnumData` calls
> `RtlDuplicateUnicodeString(RTL_DUPLICATE_UNICODE_STRING_ALLOCATE_NULL_STRING, ...)`. That flag
> alone is rejected by their own `sdk/lib/rtl/unicode.c` (and by Windows) with
> STATUS_INVALID_PARAMETER, so no devnode gets its ServiceName and no service its `Enum` key;
> boot drivers loaded after their device was enumerated then miss it. Fixed on our side in
> devaction.rs (NULL_TERMINATE | ALLOCATE_NULL_STRING). Worth reporting upstream; on a sync,
> keep our fix if their C still has it.

## RESUME HERE (2026-12-18; branch `upstream-sync-msxml3`, worktree `vibeos-d3dx9`)

- **Landed:**
  - 426: the WOW64 CLI diagnostic.
  - 427 (master `a01cce83c67`): rpcrt4 at wine-11.19, the size_fits bounds guards, and
    wine_pin's moved-name fix.
- **Next merge request (this batch):**
  - rpcrt4:
    - Wrapping-length end-to-end test (`43819710601`).
    - Fragment-reassembly sum overflow fix (`5a510b71546`). This came from the untrusted-length
      audit control-plane asked for; the guard list went to control-plane.
  - rustconv `port resolve` (`db28abb65df`): root exports and oldnames aliases.
  - msi, upstream Wine 10.0 -> 11.23 for every file except custom.c and dialog.c:
    - Security fixes (`02b1b710b63`).
    - Small fixes (`3a4c04fb7b4`).
    - patch/registry (`7a5e0db821b`).
    - table/msi (`ba2ff2056bb`).
    - action (`f6187667b09`).
    - assembly/files, with process-wide fusion caches held in atomics (`717679d2825`).
    - package (`e3ceafa5100`).
    - Lint follow-up (`39cda94e411`).
  - Not taken, deliberately:
    - 8cd69810 (caches sysdir in globals; no behaviour change).
    - 7242e15e (fixes only 8cd69810's bug).
  - Diff lists for each commit:
    `/tmp/claude-1000/s/609209636234/scratchpad/msi-commits/` (scratch; regenerate from the GitLab
    commits API with `path=dlls/msi/<file>` since 2025-01-20 if it is gone).
- **msi DONE**: custom.c (`cd281156aac`) and dialog.c (`2c7938807d3`) followed; see the Tier-5 entry.
- **sxs DONE** at wine-11.23 (Rust + oracle C); ddraw confirmed current. See the Tier-5 entries. Next: wmic, shlwapi, pdh, xcopy, ntdsapi, riched20.
- **Tooling:** `vibeos-cli land` lists added lint-baseline rows (`9d700f1394f`), the integrator's ask from batch 433.
- **Owed, port resolve:**
  - The assert! forwarder breaks `const` asserts in suminfo.rs (E0015).
  - The consensus copy of RegisterTypeLib names `com_sys::ITypeLib` (E0433).
  - Until these are fixed, hand-add prelude constants (`// hand:` lines).
- **Still owed** (unchanged): see the list below.

## RESUME HERE (2026-12-14, PARKED until Fri 12-19 evening; branch `upstream-sync-msxml3`, worktree `vibeos-d3dx9`)

- **Landed:**
  - 375 (`ee29de9b4d3`, master `3a69ccf7b4a`): msxml3 at wine-11.23, the 5 DX flips, the
    user-approved `xmlelem.rs` deletion.
  - 377 (`3ee1619f4e3`, master `5623e79847e`, gate `20261214-015709-VF0sKo` all PASS, so the
    restored hive rows boot on all three arches): bootdata rows that 28a26f3b664 dropped (.msc
    association, NetSh ifmon, CodePage 20932, livecd EnableHexNumpad; skip reasons in the commit;
    CRT keeps the DropHandler rows), the rapps `!flags & SECURE` precedence fix,
    `restore_arm_prints` (30 d3dx9 prints), c_polarity reading only the compiled `__REACTOS__` arm.
- **Sent at park time: `b045b0d9ade`** (check-tooling OK `20261214-022921-cnMZaB`, check WARN 0 new
  `20261214-022354-Oock7t`): the `.responses` leak fix (7a62f7801c9) and the scan_guid_values
  function-local `static mut` class fix (59371ff9de2). FIRST STEP on resume:
  `./vibeos-cli land-status --tip b045b0d9ade`, then send this doc commit.
- **Incident, 2026-12-13/14:** `test_reject_spend_counts` (fake backend) wrote into the REAL
  `.responses`: only the env var was set, and six modules bind `RUSTCONV_RESPONSES_DIR` at
  import. Its fake body overwrote the paid msdmo cache entry for `impl_from_IEnumDMO`.
  - Mine is repaired: real body restored, poisoned manifest entry removed, fakes (10 runs,
    30 attempts, 2 rejects) and a pre-repair backup in
    `~/vibeos-rust-staging/quarantine-fake-dmoreg-20261214/`.
  - Elsewhere: fake run dirs in integration (the integrator quarantines its own),
    rustconv-speedrun, winedlls11 and shimgvw. shimgvw also has a poisoned
    `msdmo__dmoreg__*` with no real body behind it. Those lanes clean their own trees.
  - Staging copies (conformance, iedlls, fleet9, smp) were scanned: clean.
- **The leak fix is PARTIAL (landed 379, master `431c1ade8bb`).** After it, the integration
  gate's tooling stage still rewrote `msdmo__dmoreg__*/__rejected__/{array_reserve,GUIDToString,
  string_to_guid}.rs` and `.source` in the integration tree's REAL `.responses` (quarantined:
  `~/vibeos-rust-staging/quarantine-fake-dmoreg-integration-20261214/`). It does not reproduce in
  `vibeos-d3dx9`. Prime suspect: `response_cache.RESPONSES_DIR` (line 80), a SECOND name resolved
  at import that the test does not repoint; the cache namespace and `__rejected__` paths go
  through it. This is why the structural fix below beats repointing names one at a time:
  resolve the bank dir per call, or have the sink and cache refuse a fake-stamped run.
- **~~Owed, FIRST on Friday~~ DONE (2026-12-17):** the bank dir is resolved PER CALL (`config.responses_dir()`, `response_cache.responses_dir()`, `outcome_ledger.ledger_path()`); there is no importable constant left to go stale, so an import of the old name fails loudly. `tools/rustconv/tests/conftest.py` gives EVERY rustconv test a private tmp bank (autouse). The rest of this bullet was the original ask: The fake backend
  stamps its runs (model "fake"); the response cache refuses to serve or store a stamped body;
  bank-audit flags one. A future leak then cannot be served as bought.
- **Owed: test race.** `tools/test_gen_suites.py:377` makes a TemporaryDirectory under
  `REPO/.cache`. A concurrent `tools/codegen vendored` inventory walk then fails on the vanished
  dir (`test_vendored`, flaked once at b045b0d9ade, passes 61/61 alone). Fix: the inventory
  skips or tolerates vanished `.cache` entries, or the test uses tmp_path.
- **Still owed:**
  - 11 d3dx9 dropped-print rows: `goto` arms, count mismatches, refusals.
  - 36 `?` drift rows.
  - crate-repair glob-mask guard.
  - `port resolve` slowness.
  - difftest/modrun suites for the five DX modules.
- **Worktree `vibeos-upstream-sync`** (branch `upstream-sync-2`, fully merged): removed at park.

## RESUME HERE (2026-12-13; branch `upstream-sync-msxml3`, worktree `vibeos-d3dx9`)

- **SENT to the integrator: `upstream-sync-msxml3 @ 05d3ad0e28e`** (merged with master through
  364). The integrator held it for two AGENTS.md approvals, then UNHELD it: **the user approved
  deleting translated `xmlelem.rs` on 2026-12-13 (relayed by control-plane)** -- 51236f6208e;
  upstream 11.23 rewrote xmlelem.c into xmldoc.c, every 11.23 xmldoc.c function is in
  xmldoc.rs, and the old file is archived in `~/vibeos-rust-staging/port/msxml3/removed-upstream-11.23/`.
  The msxml3 re-buy rests on the 2026-12-08 re-intake approval below. Queued SOLO behind
  conformance's combined slot.
- **DirectX C++ residue for cppapp: none live.** bdaplgin (9 .cpp, 2.5K lines), ksproxy (17,
  12.1K), msdvbnp (10, 2.9K) and msvidctl (6, 1.4K) are all `#add_subdirectory` -- disabled in
  trunk, never built. Porting one first means enabling it in the build. check WARN rc=0; smoke ×3 green: i386 `20261213-111648-iSkyKT`, amd64
  `20261213-111649-W3NKa1`, arm64 `20261213-095343-uC1Equ`. FIRST STEP on resume:
  `./vibeos-cli land-status --tip 05d3ad0e28e`.
- **In it:** msxml3 at wine-11.23 (two saxreader heap overflows, a node.c infinite loop and an
  xpath do-while `continue` fixed over the translation); the DX batch msdmo, ddrawex,
  d3dx10_43, d3dx11_43, d3dcompiler_43 flipped ($0.34 + $0.0013 macros, Haiku); 42 Wine
  debug-macro sites restored from Rust format strings to the C's printf. The compile-time
  guard against that class is shared with conformance's iedlls (364): one `const _` item,
  `__fmt_is_rust_style`.
- **Spend:** the DX/msxml3 line is about $5.04 of $60.
- **Tooling done:** port flip template detection (the module must call the function), no
  duplicate stub on re-flip, a template's `${CMAKE_CURRENT_BINARY_DIR}` sources map to each
  INSTANCE's build dir; translate prints the invocation total; verify_c_signatures parses
  fn-pointer params; match_arm_break takes a nolint; cmp_polarity catches `!(cmp == 0)`;
  profile_derive inherits ancestor `set()` vars (`${VKD3D_INCLUDE_DIRS}`).
- **Owed:**
  1. ~~`port derive` should refuse a module behind a false `add_subdirectory` guard~~ DONE:
     derive names the guard and refuses (`--allow-unbuilt` overrides). The d3d12 scaffold
     stays parked in `~/vibeos-rust-staging/port/d3d12/scaffold-unbuilt`.
  2. ~~translate's "Total spent" leaves out audit-reject spend~~ DONE (63af6bf92b6): rejects
     now count toward the running total and `--cost-cap`.
  3. ~~cmp_polarity: bitwise `!cmp(` form; 43-site review queue~~ DONE (2026-12-13). The
     bitwise form needs no repair: `if !wcscmp(..)` on an i32 does not compile and
     `!wcscmp(..) != 0` is logical_not's; the one live `!wcsncmp(` (iomgr) is a local bool
     helper, correct. The queue, read against today's C: 2 real bugs, both fixed --
     setuplib dropped NTFS from IsSupportedActivePartition (35dd3fc07eb), and rapps had NO
     certificate pinning (af730424724, below). The rest were correct inversions, stale, or
     two scanner false-positive classes: `/* */` comments counted as calls (fixed,
     c54b8c13baa) and the C read through its `#ifndef __REACTOS__` (Wine) arm (mpr,
     regedit) -- fixed too: c_polarity now reads only the arm this tree compiles.
  3a. ~~C++ apps missing from the drift queue~~ DONE (2026-12-13, 3cbb5a3f202):
     `tools/flipped_upstream_drift.py` now takes the `.rs` a flip comment names (cppapp's
     `*_cpp_h.rs`). That surfaced rapps' pinning (ported, af730424724) and netshell's
     CompareIDs fix (ported, 266b626ed1c); mmc_new's 12 feature commits predate its Rust.
     OWED: 36 rows still `?` -- mostly sdk/lib/rtl `.c` (a different mapping gap) plus
     shell32's CMenuBand.cpp (menuband-rust crate) and recyclebin_generic.cpp (split over
     several `.rs`); those dated by cmake can hide drift the same way.
  4. Mid-body dropped prints (18 d3dx9 rows, below); scan_guid_values class fix; the
     crate-repair glob-mask guard; resolve slowness.
  5. difftest/modrun suites for the five DX modules.
  6. ~~`vendor-patches/freetype.patch` no longer applies~~ It does: pristine 2.14.3 + the
     patch == every vendored file, byte for byte. The line was a stale `vendor_patch_fresh`
     baseline entry from the day the lint was born; the baseline is now empty.

## RESUME HERE (2026-12-10 night, PARKED until 12-11 evening; branch `upstream-sync-msxml3`, worktree `vibeos-d3dx9`)

- **d3dx9 + the DX tip LANDED 2026-12-11** in batch 347, master `4bc3e4c4fbe` (gate `20261211-045702-TC0E5e`, OK on 3 arches). FIRST STEP on resume: `git fetch && git merge origin/master` into `upstream-sync-msxml3`.
  - The integrator resolved 11 conflicts and added 3 commits. Owed from that: `scan_guid_values` flagged d3dxof GetType's C `static GUID guid` scratch buffer (waived in 3ca14b48336). Class fix: a function-local `static mut` buffer is storage, not a placeholder, so teach the rule that and drop the waiver.
- **msxml3 at wine-11.23: in progress on `upstream-sync-msxml3`.** The WIP commit is on top of 7bed765383a.
  - Done:
    - C synced with `wine_pin sync --merge` (all 19 merges clean vs wine-10.0).
    - New TUs entity.c, notation.c, xpath.c and xmlregexp.c, plus saxreader_extensions.idl.
    - Deleted what upstream deleted: xmlelem.c and the xslpattern grammar (xpath.c replaces it).
  - **Wine's libxml2/libxslt extension vendored:** `_private2`/`_pad` slots in tree.h, xpath.c's xmlNs initializer, and `userData` in xsltInternals.h. Recorded in vendor-patches/libxml2.patch and libxslt.patch, and in vendor.yaml. 11.23's node.c and selection.c do not compile without it. That was the real cause of node.c's c2rust "TagTypeUnknown" panic.
  - asptlb.idl taken from Wine: it adds IRequest and fixes IRequestDictionary, which had IResponse's uuid. uuid-rust regenerated.
  - `VT_INT` added to the msxml3 prelude.
  - **Paid translate FINISHED after park: $0.7827** (Haiku; pass 1 $0.7705, thinking-on rejects $0.0122). The DX/msxml3 line is now about $4.69 of $60. 26 of 31 TUs returned rc=2 (audit findings or rejects): read each `translate-<tu>-thinking-on.log` before integrating. Run details:
    - Haiku, `--escalate --cost-cap 15`, about 1593 functions (712 changed, 686 new, 195 node.c).
    - Log: `~/vibeos-rust-staging/msxml3-buy.log`. The output banks in `.responses`.
    - Its spend gets added to the DX/msxml3 line (was $3.91 of $60).
  - **Next:**
    1. Read the buy log: spend, then rejects.
    2. `port integrate msxml3`, then `wine_pin residue dll/win32/msxml3 --rust sdk/lib/rust/msxml3-rust/src --base wine-10.0`.
    3. Archive the Rust of removed functions to `~/vibeos-rust-staging/port/msxml3/removed-upstream-11.23/`. This includes xmlelem.rs: xmldoc.c absorbed it.
    4. Run `port macros/resolve/check` until cargo check is clean on 3 arches, then build and smoke x3.
  - The tree at this WIP commit does NOT build msxml3: the islands carry the new libxml2 layout and the bodies are still 10.0. Do not submit it.
- **Tooling fixed tonight:**
  - The bank_import pre-buy guard counted staging logs (`msxml3-*.log`) as a sibling bank.
  - c_oracle now drops sources an upstream sync deleted (drop_deleted).
  - d3dx9 check fixes: see 7bed765383a.
- **Then:** d3dx10_43 (template flip; watch the dxguid GUID trap).

## RESUME HERE (2026-12-10; branch `upstream-sync-d3dx9`, worktree `vibeos-d3dx9`)

- **d3dx9_36 is FLIPPED at wine-11.23.** All 20 cells (`d3dx9_24`..`d3dx9_43`) link one `d3dx9_36-rust` body. Per-cell behaviour comes from `__d3dx9_sdk_version` in `sdk_version.c`: D3DXCheckVersion, shader compile flags, the vkd3d path, and the effect vtable (`ID3DXEffectVtbl_v24` for versions below 26).
  - `sdk_version.c` also defines the version-gated IIDs. dxguid's mingw values differ (field manual: "A flipped `<initguid.h>` TU's GUIDs resolve to dxguid's DIFFERENT values"), so the cells link `body` before `engine:dxguid`.
  - Built on all three arches. Smoke x3 green on each: amd64 `20261210-143130-AtiaEl`, i386 `20261210-143130-SX1KxH`, arm64 `20261210-144521-2xCZDd`.
  - It sits on top of the DX tip `0bc7723a7da`, still queued at the integrator. If that tip bounces, fix it here: the dxsync worktree's build outputs were pruned 2026-12-10.
- **Spend:** d3dx9 about $1.55 (Haiku). The DX/msxml3 line stands at about $3.91 of $60.
- **Tooling done on this lane:**
  - `port flip` handles template cells (one body, N cells).
  - `integrate` restores LEADING prints the model dropped: 400 restored.
  - `win32macros`' `__wine_dprintf` promotes varargs the way C does: f32 becomes f64, narrow ints become c_int.
- **Owed:**
  1. msxml3 at 11.23: adds xpath/xmlregexp/entity/notation, drops xmlelem. About $1.10.
  2. d3dx10_43. The template flip supports it now; watch for the same dxguid GUID trap.
  3. ~~Mid-body dropped prints~~ PARTLY DONE (2026-12-13): `restore_arm_prints` (crate_integrate,
     runs after `restore_leading_prints`) puts back a C error arm's print,
     `if (...) { FIXME(...); return E; }`, when the C and Rust return E the same number of times.
     30 d3dx9 prints restored, 7 of the 18 baselined functions clear. OWED: the other 11 are
     `goto` arms, count mismatches, or prints the guards refuse (shadow-renamed names, pointer
     arithmetic); hand-port them or teach the matcher `break 'label`.
  4. ~~host-jobs panic during amstream spec2def~~ ("comparison function does not correctly implement a total order"). Root-caused by lint-rs: the dispatch sort read the clock on every comparison, so a ticket crossing its 120 s aging boundary mid-sort broke the order. The fix is `dispatch-sort @ d545c2654c6`; rerun the build until it lands.

## RESUME HERE (2026-12-09; branch `upstream-sync-dx`, worktree `vibeos-dxsync`)

- **Landing:** `upstream-sync-dx @ 73b8de1dff2` was sent to merge-integrator on 2026-12-09. It is the DirectX re-intake at wine-11.23: C sync, vkd3d 2.2, and the Rust for d3d8, d3d9, d3d10, d3d11, dxgi, ddraw and d3dwine, with origin/master 12b77dac953 merged in. Check it with `./vibeos-cli land-status --tip 73b8de1dff2`.
  - Verified on that tip: all seven crates cargo-check clean on i386, amd64 and arm64; `check` WARN (/tmp/vibeos-cli/20261209-192517-RFW9S7-check-all); `check-tooling` OK.
  - NOT run here: an image build and smoke. The integrator's gate is the first link of the 11.23 code (new: d3dcompiler `linker.c` in all 13 cells; wined3d decoder/texture_gl/texture_vk flipped).
  - The older `upstream-sync-2 @ 4d813f10aaa` (batch 286) is still queued separately at the integrator.
- **DX spend: $2.3557 total, Haiku only** ($2.35 for the buys, $0.0044 for d3dwine macros, $0.0013 for an accidental d3d11 re-buy of three hand ports). Everything else was hand-ported or replayed from the bank for $0.
- **Banks:** every DX Rust file is banked at its 11.23 state, whole-module where the file carries hand fixes (d3dwine 32, dxgi 8, d3d11 device.rs, ddraw.rs). Functions 11.23 deleted are archived under `~/vibeos-rust-staging/port/<stem>/removed-upstream-11.23/`.
- **After a sync, run** `python3 tools/wine_pin.py residue <module> --rust <crate>/src --base <pre-sync rev>`. It lists the Rust functions the C dropped and the dispatch tables whose order changed; wined3d's CS op table was the case it was built for. It reports 0/0 on all seven modules now.
- **Next:**
  1. Watch the integrator's verdict. A smoke or link failure on the DX tip is this lane's to fix.
  2. d3dx9_36 from `park/d3dx9-11.19-c` (moved to 11.23 with the stack; the prerequisites are in the 12-08 section below), then msxml3, then bump the Wine pin to 11.23 as one step.
- **Owed (tooling):**
  - `port resolve d3dwine` takes about 2h (pass 1 alone over 30 min, Python CPU-bound). It needs a profile; py-spy was refused here (ptrace).
  - `scan_dropped_prints` flagged d3d11's commented-out prints but missed dxgi's 65 of the same shape. Bought bodies comment prints out (`// FIXME("...")`): integrate should restore them or refuse, not leave it to the lint.
  - Bank keying by (stem, C pin), already noted in `rustconv-pipeline.md`.

## RESUME HERE (2026-12-08; branch `upstream-sync-2`; superseded by 12-09 for the DX lane)

- **Landing:**
  - Batch 286's tip is `upstream-sync-2 @ 4d813f10aaa` (crypt32, propsys and comdlg32 at wine-11.19, C and Rust, master 156235aab8d merged in, on top of everything before it). The integrator gates it SOLO at the tail. Still owed: merge master once conformance's winedlls3 lands (tests/test_c_oracle.py conflict). Check it with `./vibeos-cli land-status --tip 4d813f10aaa`; a vibeos-cli older than master 14235887d44 wrongly prints NOT LANDED for an accepted tip.
  - **Owed before it lands:** merge master once cpp-cluster `b387992cfca` lands (a semantic conflict in `tools/rustconv/rustconv/port.py`; run `test_port.py` afterwards) and once conformance `7d027dcd762` lands (`tests/test_c_oracle.py`). Neither had landed at 16:30.
- **Grading in flight:** `/tmp/claude-1000/s/609209636234/grade-dq.sh` (logs `dq-*.log`) runs Wine's devenum, amstream and qedit suites on the Rust (amd64, `--payload dshowwinetest`). Read the smoke `summary.json`. If devenum fails tests, rerun the same payload on the pre-flip C (`git stash` the flip, or check out `4399152efb2`'s CMake in a scratch worktree) and diff the `[APITEST:...]` lines.
- **Tier 5 method:** measure each Rust DLL from the Wine tag its RUST follows with `python3 tools/wine_pin.py baseline <module> --rust <crate>/src --c-was <tag>`, not old-C -> pin (the method is in `wine-upstream-intake-plan.md`, Phase 3). Record the verdict in `flipped-drift-queue.md`'s status column.
  - Done: ole32, oleaut32, mlang (hand ports beat buying for all three); devenum and qcap (fresh buys at 11.19, now flipped); crypt32 (Haiku drafts as references, hand-ported; three upstream msg.c bugs fixed rather than copied); comdlg32 (C by `wine_pin sync --merge`; Rust: printdlg 10 + filedlg 8 bought with Haiku and spliced, colordlg/filedlgbrowser hand-ported, filedlg.rs kept on heap_* end to end because its pointers cross functions); propsys (hand port, $0; Wine's full propkey.h adopted, PKEYs the Rust needs defined locally since our generated libuuid holds 16-byte GUIDs only).
  - Review every bought body against the C. Haiku's crypt32 `get_cng_sign_alg` came back with every strcmp inverted.
  - The bought oleaut32 bodies stay in `~/vibeos-rust-staging/oleaut32-tier5/` as references.
- **Tier 5 spend:** ole32 $0.0743, oleaut32 $0.0558, mlang $0, qcap $0.2892, devenum $0.1165, crypt32 $0.1325, propsys $0, comdlg32 $0.11.
- **Next:**
  1. The rest of Tier 5 at wine-11.19. `python3 tools/wine_pin.py sweep` prints the worklist: every flipped Wine DLL not at the pin, measured from its Rust. Rerun 2026-12-08 16:30, after the baseline-floor fix (the earlier run undercounted):
     - Real ports, in order: ~~msi 33 + 60~~ (done), dmusic 27 (rustconv-speedrun's), ~~ddraw 27~~ (current), ~~sxs 20~~ (done), ~~rpcrt4 16~~ (done), ~~wmic 9~~ (done), shlwapi 9 + 19, ~~pdh 8~~ (done), ~~xcopy 5~~ (done), ~~ntdsapi 3~~ (done), riched20 3 + 7.
     - **sxs DONE 2026-12-18**, Rust and oracle C both at wine-11.23. All six upstream commits since our Wine-10.0 sync ported by hand ($0): manifest-name `language` (d3456332, de4e0205), XML escaping of display names (88119343), policies installed as ordinary manifests (1a185df4), and the new `SxspGenerateManifestPathOnAssemblyIdentity` export with Windows' truncated name parts (c6578664, bf491dcf). The escape/unescape and name-building helpers are safe slice code, checked on the host against every display-name and manifest-name vector in Wine 11.23's `dlls/sxs/tests/name.c` (hash suffix excluded, as in Wine's own test). The Rust goes further than Wine in three places: GetDisplayName escapes straight into the caller's buffer (no six heap copies to fail), UninstallAssembly fails E_OUTOFMEMORY instead of passing a NULL path on, and the new export checks `size`/`buffer`. The oracle C is the 11.23 files plus our one ReactOS `<wchar.h>` include; WINESYNC says 11.23.
     - **ntdsapi, pdh, xcopy DONE 2026-12-18**, Rust at wine-11.23 ($0, hand ports; the upstream commits are listed in each commit message):
       - ntdsapi: DsMakeSpnA implemented over DsMakeSpnW; the referrer is appended only when the service name is an IP address. Oracle C synced to 11.23.
       - pdh: PdhEnumObjectsA/W and PdhGetRawCounterArrayA/W exported as stubs; PdhCloseQuery refuses an unreadable handle. PdhGetFormattedCounterArray was already in the Rust (the baseline's "disagree"). Oracle C synced to 11.23 plus the PSDK item structs.
       - xcopy: Wine 11.23's command-line parser (switches split at '/', concatenated switches, quotes stripped only from paths, the /EXCLUDE: bounds fix) and copy-to-self handling (new STRING_NOCOPYTOSELF, English in all 19 language files). An error now stops the walk without leaking the find handle. The C stays at WineStaging-3.17 (heavily ReactOS-modified), so xcopy's C oracle shows sync drift.
       - `wine_pin baseline --c-was` now takes WINESYNC's spellings (WineStaging-4.0); it crashed on them.
     - **wmic DONE 2026-12-18**, Rust and oracle C at wine-11.23. The Rust had been the WineStaging-4.0 program (`wine_pin baseline` placed it at 9.0-9.5 by function names alone; the bodies were the old single-property `find_prop` design), so this was a front-end port of all 13 upstream commits: interactive mode, property lists across arguments, `/value`, `/?`, non-system properties only, VT_I4 shown unsigned, and the baseboard/csproduct/qfe/systemenclosure aliases. Wine now writes through the CRT; the Rust keeps Win32 I/O and reproduces it (console UTF-16; a redirected stdout file gets a BOM then UTF-16; pipes get the ANSI code page; CRLF off the console). wmic.exe now imports shell32 (CommandLineToArgvW), as Wine's does. Beyond Wine: the property list is sized for its added commas (Wine's overran by one per argument), `/value` no longer sticks for the rest of an interactive session, `wmic bios` no longer compares argv[argc], and a NULL BSTR array element prints as "".
     - **ddraw is current at wine-11.23; the "27" was stale.** The DirectX re-intake at 11.23 (`73b8de1dff2`) covered it, and `wine_pin baseline` shows 0 changed. Its one "disagree", surface.c `is_render_target`, is a pin-window false positive: at 11.19 it was a helper function, at 11.23 a parameter, and both the Rust and our C match 11.23.
     - **msi DONE 2026-12-18**, Rust at wine-11.23. Every upstream msi commit from 2025-01-20 (our C: Wine-10.0) through 11.23 was read against the Rust, then ported or ruled out. Ported in `02b1b710b63` `3a4c04fb7b4` `7a5e0db821b` `ba2ff2056bb` `f6187667b09` `717679d2825` `e3ceafa5100` `cd281156aac` `2c7938807d3`, plus the lint follow-up `39cda94e411`. Not taken: 8cd69810 (caches sysdir in globals, no behaviour change) and 7242e15e (fixes only that). Where Wine's own fix was incomplete, the Rust goes further:
       - st_find_free_entry left a dangling pointer.
       - MsiDecomposeDescriptorW looked up by the caller's optional szProduct, and wrote outputs before failing.
       - The combobox `text` use-after-free is ported in its fixed form.
       - The fusion caches are atomics: Wine's plain globals race.
       - The REG_MULTI_SZ descriptor was missing its second NUL.
       - The machine-type attribute list was a fixed 1024-byte list with unchecked results.

       `wine_pin baseline dll/win32/msi --rust sdk/lib/rust/msi-rust/src --c-was wine-10.0` (pin 11.19): every file is MATCH up to 11.19 or INDISTINGUISHABLE. Every function it lists as changed after 10.0 is one of the ports above.
     - **rpcrt4 DONE 2026-12-18** (1c6b4e911f2 + the validate_size commit). Ported: marshal-side buffer checks dropped (Wine 2df4819d, matches Windows); NdrRangeUnmarshall CHAR/UCHAR arms un-swapped (8023acff); unmarshal guards compare addresses (967ad7b0). The old `Buffer.add(size) < Buffer` guard let a wrapping size through in release builds, so that one was a real bounds bypass; a host test in rpcrt4-ndr-difftest proves it fails with the old guard. ndr_stubless `client_do_args` and the rest of ndr_marshall are equivalent restructures. The `cstub.c` OLDER_THAN_C was a false positive in `wine_pin baseline`: delegating_* moved to thunks.c at 9.8 and were counted as evidence of age. baseline now treats a function that moved between the module's files as a move. The files names can't place (ndr_clientserver, ndr_es, rpc_assoc, rpc_message, rpc_server, rpc_transport, rpcrt4_main) were checked by hand: every 9.3-9.8 body change is already in the Rust (InitializeCriticalSectionEx FORCE_DEBUG_INFO + Spare[0], fUnused2, I_RpcGetBuffer WARN, ndr_es FALSE). rpcrt4's Rust is at wine-11.19.
     - **comdlg32 `itemdlg.c` is NOT owed at 0x502.** The whole file is `#if (DLL_EXPORT_VERSION >= 0x600)`, we build 0x502, so `itemdlg.rs` is only its type preamble and the "22 changed" are compiled out on both sides. Raising the export version makes it a full 4.8k-line translation, not a forward port.
     - **Between a C sync and its Rust port, C-vs-Rust oracles show SYNC DRIFT, not Rust bugs.** The `<module>_c` oracle builds from the synced C, the shipping DLL is still the older Rust: don't chase a modrun/difftest diff in that window (comdlg32 was in it from 306063417e3 to its port).
     - **d3d11: 347 changed + 51, real.** Its C (and the Rust translated from it in b619f803169) is the wine-10.0 directx reimport `4513c2d95a3`. The drift follows wined3d's API, and wined3d is untranslated C, also at 10.0. So it needs a wined3d/dxgi/d3d* reimport together, which is control-plane's call. It is not in this queue.
     - **msxml3: 1233 changed, 223 removed.** Wine replaced its XML stack, so this is a re-intake decision, not a drift port. Ask before spending on it.
     - Check-lists only (names can't place them): wordpad 47, dinput 24, wbemprox 22, d3d10 10, activeds 10, plus a handful of 1-4.
     - 19 DLLs are already current.
     - No upstream C (spec-only in Wine 11): twain_32, usp10.
     - inetcpl and winmine are not Wine modules here. wined3d DOES have a crate: `d3dwine-rust` (it builds as d3dwine.dll), cohab-flipped over 29 files.
     **DirectX + msxml3 re-intake (user-approved 2026-12-08, via control-plane).** d3dx9_36 now rides it:
     - Wine 11 d3dx9 imports `vkd3d_D3DCompile2VKD3D` from wined3d (which bundles vkd3d), so its C cannot link before wined3d moves. The 11.19 C sync is done and PARKED on branch `park/d3dx9-11.19-c` (stash commit 019ed4c059a; includes d3dx_helpers.c/bcdec.h/stb_dxt.h, the 21 cells' source lists, and the D3DX SDK header fixes). Keep `txc_*dxtn.c` on disk: dxtn.dll builds from them.
     - Priced at $0 (calibrated on the printdlg/filedlg Haiku buys, ~$1.6 per M C chars, a FLOOR): DirectX Rust ~$2.08 at 11.19 / $2.32 at 11.23, msxml3 ~$1.05 / $1.10. 11.23 drags nothing outside the stack (public IDLs unchanged; wine/wined3d.h, wine/vulkan.h and vkd3d 2.2 move with it). Recommended 11.23, awaiting control-plane: pin -> 11.23, vkd3d bump alone (smoke x3 + D3D), C sync + `_c` oracles, then buys wined3d / d3d11+d3d10 / ddraw+d3d8+d3d9, dxgi after research's fsaudit-2 @ 2ea689bf08b lands, d3dx9_36, msxml3.
     Then d3dx9_36 (ownership confirmed by control-plane 2026-12-08). Before translating it:
     - Merge dx-d2d1 @ d5eb89aed09, or wait for d2d1 to land. It carries three rustconv fixes a d3dx crate needs: widl struct-return wrappers, widl overload slots, and crate-repair `.as_ref()` inside `offset_of!`.
     - On i386, LLVM folds `(float)sqrt(x)` into `_sqrtf`, which our ucrtbase does not export, and d3dx9 math will hit it. Ask smp-bringup how d2d1 handled it.
  2. Then bump the Wine pin to the latest tag (wine-11.23 as of 2026-12-08) as ONE step, and let `wine_pin baseline` count the delta. control-plane asked for this; don't move the pin mid-Tier-5.
  3. ReactOS upstream 9425bc51790 `[SNDVOL32]` horizontal scrollbar in low-res (#9313, 481+/22-). sndvol32 is Rust-flipped (sndvol32-rust), so this is a drift port, not a plain merge. Take it in the next ReactOS sync.
- **Owed:**
  - A VarDecDiv/VarAnd `difftest-contract`.
  - ole32 ring stg_prop still uses enumx enumerators.
  - The com-sys PROPVARIANT bindgen is stale (no `cac`).
  - The usbdex rework, NTUSER keyboard, ARM64 headers and NT5 `*_ALL_ACCESS` (table below).
  - After lint-rs's `widl-to-rust-native` lands, regenerate size/offset checks with `tools/codegen layout-checks`, not the retired `verify_sizes.py`/`verify_offsets.py`.

## Earlier RESUME HERE (2026-12-07 night; superseded)

- **Landing:** `upstream-sync-2 @ ac35fbdce79` replaced 8b5b16f0781 in integrator batch 286, which the integrator is gating SOLO. It is the amstream/qedit flip plus the ole32/oleaut32 Tier-5 integration. Later commits have NOT been sent yet: 8ec855f25ad (wine_pin baseline), 2398d48780a (mlang C sync), bf459ae60d2 (mlang port + scan_guid_values zero/IDL GUIDs + usbaudio/cdrom GUID fixes). Check `./vibeos-cli land-status --tip ac35fbdce79`.
- **Tier 5 method (changed tonight):** measure each Rust DLL from the Wine tag its RUST follows with `python3 tools/wine_pin.py baseline <module> --rust <crate>/src --c-was <tag>`, not old-C -> pin (the method is in `wine-upstream-intake-plan.md`, Phase 3). Record the verdict in `flipped-drift-queue.md`'s status column.
  - Done: ole32, oleaut32 and mlang.
  - Hand-porting beat buying for all three. The bought oleaut32 bodies are written against accessors the crates don't use; they stay in `~/vibeos-rust-staging/oleaut32-tier5/` as references.
- **Tier 5 spend:** ole32 $0.0743, oleaut32 $0.0558, mlang $0 (hand port), qcap $0.2886, devenum $0.1165.
- **Next:**
  1. qcap/devenum: their bodies are bought and their crates are untracked WIP in this tree. Fix the 6 `verify_match_consts` DEVICE_* catch-alls and the qcap avimux `.expect()`s, then integrate, flip, gate and send.
  2. The rest of Tier 5 via `wine_pin baseline`, then d3dx9_36.
- **Owed:**
  - A VarDecDiv/VarAnd `difftest-contract`.
  - ole32 ring stg_prop still uses enumx enumerators.
  - The com-sys PROPVARIANT bindgen is stale (no `cac`).
  - The usbdex rework, NTUSER keyboard, ARM64 headers and NT5 `*_ALL_ACCESS` (table below).

## Earlier RESUME HERE (2026-12-06, parked for the weekly usage limit; superseded)

- **Landing:** `upstream-sync-2 @ b30c8a220db` is in the integrator's batch 286: the wine-11.19 syncs of amstream, devenum and qcap; the amstream-rust and qedit-rust crates (built, NOT flipped); the `wine/debug.h` debugstr_fourcc guard; and `tools/flipped_upstream_drift.py` with `flipped-drift-queue.md`, which control-plane is fanning out to lanes. Check `./vibeos-cli land-status --tip b30c8a220db`.
- **In flight at park:** `/tmp/claude-1000/s/609209636234/grade-ds3.sh`, logs `ds3-*.log` beside it. It builds amd64 with rostests, runs the amstream and qedit winetests on the C (`--payload dshowwinetest`), applies the flip stash, runs them again on the Rust, then sets rostests OFF, builds all 3 arches and smokes all 3.
- **The flip is NOT committed:** it is stash `d8555db27e9a` ("amstream+qedit flip v2 (body first)"), and the script applies it, so the tree may be flipped right now.
  - Next: compare the C and Rust winetest counts from the two smoke `summary.json`s.
  - If the Rust is at least as good, commit the flip plus `tools/codegen cargo-cell --clib-recipes`, which clears `clib_recipes_fresh`, and send it to the integrator.
- **Grading run finished at 12:08 on 2026-12-06:**
  - Every rc was 0. The test executables built and the payload built and booted, for both the C (`/tmp/vibeos-cli/20261206-094051-6AxUeZ-smoke-amd64`) and the Rust (`.../20261206-105836-02fnip-smoke-amd64`).
  - With the flip applied, all 3 arches built and all 3 smokes booted (WARN means a warm build only).
  - The per-suite test counts are NOT yet read: `grep 'tests executed'` matched nothing in full.log. Look in the run dir for the payload's own log first.
  - The tree is left FLIPPED and uncommitted (the same content as stash d8555db27e9a).
- **Next after that:** buy qcap and devenum with Haiku, $5 cap each, at their synced C. Then wine_pin d3dx9_36 to 11.19 and buy it.

## Earlier RESUME HERE (2026-12-04, overnight; branch `upstream-sync-2`)

**The 2026-12 sync.** Merge `f10c6e53844` takes upstream `80dec44f649..539b424a612`
(2026-10-31..12-02, 163 commits, 66 conflicts; every resolution is in its commit message),
plus `2ea06c370f3` (wiring: USB3 cells, 36 layouts, usbd hubsup, usbdex stdcall, three
inherited upstream fixes) and the gate fixes after it (arm64 `_fltused`, input/calc
islands, enum constants). The next sync starts from `539b424a612`. Drift measured
2026-12-03: 163 commits in 33 days (~4.9/day), 66 conflict files (~2/day), the same rate as
11-29. Also on the branch: `e020e21b213`, the locale.c:7064 fix (thread UI-language list
carries the neutral parent). VERIFIED 2026-12-04: the hostapps payload on amd64
(`/tmp/vibeos-cli/20261204-025121-r29OVp-smoke-amd64`) prints uilang's 40 lines identical to
tools/payloads/hostapps/uilang.win11.txt.

**Evening 2026-12-04:** the keyboard row below is DONE (batches 257 and 261). The lane moves
to the DirectX translation push from upstream Wine (`wine-upstream-intake-plan.md`): dinput,
then quartz + strmbase, then d3dx9_36. Still owed here: the usbdex rework, the NTUSER keyboard
series, the ARM64 header candidates, and the 18 NT5 `*_ALL_ACCESS` sites (roadmap).

**Owed from this sync** (all on disk as oracle C unless noted):

| item | upstream | what it needs |
|---|---|---|
| ~~jpnkor.c + the new kbdlayout loader~~ DONE 2026-12-04: win32k `kbdimage.rs` + kbdlayout.rs (`1e54e0f3914`), user32 loader, wow64 thunk, jpnkor.rs + regenerated kbdjpn/kbdkor at ordinals 1/2/3/5/6 (`2c821a1b53c`); landed in batch 257. Graded by `kbdimage-difftest` / `kbdimage32-difftest` (genuine C vs Rust under `vibeos-cli difftest`). Guest-checked by hostapps `kbdload` / `kbdload32`, which match Windows 11 except JPN's LayerDriver line. That check found and fixed the VkKeyScanEx shift-bit / dead-key-row C bug (`9e1f12542e3`, batch 257), then WOW64 LoadKeyboardLayout (`e7809115acc`) and kbdal's missing dead-key table (`43c8cfe745e`), both in batch 261 | 3d4a8069433, 4f43d356c42 | done |
| usbdex rework (941 lines: UCX-mode handles, capabilities, composite registration) | 065abb35f5e | usbdex-rust still has the pre-USB3 bodies (now stdcall). usbhub3 links against them; nothing loads usbhub3 at runtime yet |
| USB3 stack as a runtime path (usbxhci KMDF/UCX, ucx01000, usbhub3, ~96K lines C++) | 065abb35f5e | ucx01000/usbhub3 build as C cargo cells over upstream's full lists; usbxhci stays the Rust USBPORT miniport. Declined in hivesys: USB#ROOT_HUB30/USB20_HUB/USB30_HUB -> usbhub3 (would take USB 2 hubs from usbhub) and the CC_0C0330 MSISupported row |
| ARM64 header bring-up (~20 [NDK:ARM64]/[XDK:ARM64]/[NTOS:KE] commits) | 3eb825b9d6f, 951201ee843, 09e85ef9b68, 6ac6b2b3153, f724f45f3ea, ... | Declined wholesale (ours boots; theirs duplicates KSWITCH_FRAME/KSTART_FRAME, moves KINTERRUPT to the 64-bit layout and aligns CONTEXT to 16). Compare each against ours: CONTEXT DECLSPEC_ALIGN(16) and KNONVOLATILE_CONTEXT_POINTERS_ARM64 match real Windows and are candidates to take with an ntkrnl-sys regen + verify_sizes |
| NTUSER keyboard series | a5c7888770f, 6021ec94065, 01041b9e116, c019f2e5653, 43b734bc350, e67f8b0d72d | win32k-rust's RawInputThreadMain is the OLD single-device RIT (opens KeyboardClass0/PointerClass0, ZwReadFile's them); upstream moved to a device-list RIT (gpInputDeviceInfo, gDeviceListChangedEvent, ProcessDeviceChanges) BEFORE this sync and the series builds on it. Transferable now: a5c7888770f typematic (SET_TYPEMATIC on open and on SPI_SETKEYBOARDSPEED/DELAY) and e67f8b0d72d firmware LED state. Needs the device-list rework first: 43b734bc350, c019f2e5653, 01041b9e116/6021ec94065. Do NOT copy a5c7888770f's units: it sends the SPI indices (speed 0-31, delay 0-3) as cps/ms, so the clamped delay is always the device minimum; convert (Delay = 250*(i+1) ms, Rate = 2 + i*28/31 cps). Keep the AT-101/12-F-key defaults e67f8b0d72d drops when the firmware lists no keyboard (arm64) |
| ~~storport Win8-Win11 features (storport.h +8K lines)~~ DONE `e036cea1952` ($0.1446 Haiku; 54 fns + srbex.c spliced into the shipping files, `_v` twins hand-ported; legacy hand banks now refused when a newer purchase exists) | 0375a3de742 | stortest is the integrator batch-251 gate's lane |
| Smaller leads | ad25814a68b CRT musl math (CRT lane); a1e0efe72e7 ucrtbase stubs | check each against its Rust port |

**Done in this sync (no longer leads):** Phase 4 batch `1d6743ccd19` (wshtcpip SO_KEEPALIVE, HALX86 RTC, edit caret, shellord, ldrinit, ksecdd arm64, e1000/rtl8139 names, pnpmgr ContainerID, rapps silent dialog, user32 EnableMouseInPointer/IsMouseInPointerEnabled/GetAutoRotationState); the HID series (`ba678be3865`, `046d9967678`, `dce23d40d47`, `fc912496211`) and HidP_SetUsages (`0c11c85005c`, a stub upstream); LogonUser network logon with the msv1_0 cleartext path it needs (`7644cd1bcaf`; upstream's C NULL-derefs PlainPwd in lsass); shell32 CExtractIcon::Extract + CShellItemArray::GetAttributes (`04ec9a78b2d`); ndis config (`8b9bffa174b`). Already ours or moot: SetCoalescableTimer, DhcpNotifyConfigChangeEx, LsarLookupSids, comctl32 ARCH, cmd /close (dead), 447673979ce mouse metrics (fixed 1/1/2), uxtheme region and videoprt sizes (still C, merged), bootvid blit (refactor). PspCreateThread zeroed Process->GrantedAccess
(ps-rust, c64fd88dea8); DnsHostnameToComputerNameA/W (kernel32-rust, 286ca37937e);
regedit REG_MULTI_SZ NUL overrun (regedit-rust, f7dca66c307); usbd hubsup.c (usbd-rust
hubsup.rs). Already ours before upstream: LsapDeregisterLogonProcess RemoveHeadList
(26db3e7f740; lsasrv-rust since the arm64 modrun crash).

**libtirpc 0.2.1 -> 1.3.8 (queued) is PARKED on a question to control-plane (2026-12-04).** It has had no
in-tree consumer since `be5f5abf300` deleted the ms-nfs41-client stack (nfsd, nfs41_np, the nfs minirdr),
and libtirpc was that stack's RPC library. The options are retire / re-port / leave; I recommended retiring it.

**Then:** Phase 4 review of the refreshed dead C (upstream-sync-phase4-review-queue.md; add
per-file progress marks).

## Earlier RESUME HERE (2026-11-28, parked 2026-11-29; superseded)

**Where it stands.** kernel32:locale on i386 is **1 failure** (66 on 2026-11-22), run
`/tmp/vibeos-cli/20261128-210847-jKLLtD-smoke-i386` (tmp). Every sort-key line is gone.
The Win10 sort path is now `sdk/lib/rust/nlssort-rust`, a step-for-step port of Wine's
kernelbase get_sortkey/compare_string (dll/win32/kernelbase/wine/locale.c) over our
media/nls/sortdefault.nls; kernel32's ntsort.rs keeps only the XP-table fallback. Its host
tests read test_unicode_sorting's 263 pairs straight out of the Wine test source and check
both the sort keys and CompareString (all pass; breaking the Extension-A rule fails 27), in
difftest/the gate. Lesson for next time: the tree carried the reference implementation all
along (kernelbase/wine), and the 2026-11-22 re-derivation from the XP layout missed four
script-member rules (3 kana extra weights, 4 Jamo, 5 ideographs as FD FF AW DW, 13 digits).

**How to grade.** `VIBEOS_PAYLOAD=k32winetest ./vibeos-cli build --arch i386 --winetests kernel32`
then `./vibeos-cli smoke --arch i386 --payload k32winetest`; result in
`<run>/payload/i386-uefi_serial.log`. Sort changes: `cargo test -p nlssort-rust` first
(seconds, no boot).

**Owed, next first.**
- **1. The periodic upstream sync, then Phase 4 review: overdue, nothing since 10-31.** The
  owner kept this lane for it (2026-11-29). Measured 2026-11-29: upstream/master
  `462307282ba` is **161 commits** past the last sync base `80dec44f649` (2026-10-31), ~5.6
  a day; a trial merge (`git merge-tree --write-tree --name-only origin/master
  upstream/master`, no worktree touched) **conflicts in 65 files**, ~2 a day on average over
  the 29 days (the old "~37/day" was one September day mid-way through a 1,263-commit gap;
  don't reuse it). Method: the 2026-10-31 "Earlier RESUME HERE" below, and
  upstream-sync-merge-decisions.md (partition by disk existence first). After it lands, the
  merge's refreshed dead C is the new Phase 4 queue; the standing queue
  (upstream-sync-phase4-review-queue.md, 194 TUs + the 63 B1 deleted files) has no per-file
  progress marks, so add them as you review.
- locale.c:7064: ROOT-CAUSED by the Windows trace (winref
  20261129-192654-onGnqL-winref-run-x64; research commits it as
  tools/payloads/hostapps/uilang.win11.txt). Windows 11's THREAD list has two entries, the
  locale and its neutral parent: `en-US|en||` (names, 10 units; flags 0 is the name form)
  and `0409|0009||` (IDs, 11). The USER list is only `en-US||` (7) / `0409||` (6). A short
  buffer always gets the full required size back. So the test's flags-0 short call returns
  10 == size_id - 1 and passes; ours has no neutral entry (7 vs size_id 6) and fails. Fix:
  GetThreadPreferredUILanguages (kernel32-vista-rust vista.rs, write_ui_language_list) adds
  the neutral parent after each language when building the thread list (fallback merged),
  not the user list. About an hour; uilang.exe on our amd64 hostapps payload should then
  match the .win11.txt line for line.
- IsValidNLSVersion is implemented (Wine's) but exported only at -version=0xA00+, so the
  5.2 payload skips it (and GetNLSVersionEx's half of test_GetNLSVersion); grade it at a
  0x600+ build. GetNLSVersion(Ex) now reports sortdefault.nls's NLSVERSION 0x00060305 and
  the real sort GUIDs (fr ...0003, ja ...0046, unlisted names the default ...0001).
- NormalizeString / IsNormalizedString: DONE, normaliz.dll (all versions) and kernel32
  (-version=0x600+) both run unorm_rust::win32, Wine's length contract (estimate
  srclen*3 / *18, past 64 max(64, srclen + srclen/8); short buffer -> -needed). Host-tested
  against test_NormalizeString's overflow and estimate cases; the guest test is 0x600-only.
  RtlNormalizeString / RtlIsNormalizedString: DONE in ntdll-rust rtl/normalize.rs (user
  mode only, so ntoskrnl does not carry the tables), linked into both ntdll.dll (native
  rows at 0x600+) and ntdll_vista.dll (which ntdll forwards to below 0x600), as
  rtl/ntuserpfn.rs; includes form 13 (IDNA: B.1/B.2 map + NFKC, no checks). Exporting it
  woke test_IdnToNameprepUnicode's 19 RtlNormalizeString(13) checks; all pass. The 0x600
  rows are checked only by spec2def's output (RtlNormalizeString@20, RtlIsNormalizedString@16).
- The CompareString half of test_unicode_sorting is compiled only at 0x600; nlssort's host
  test covers it meanwhile.

**The source table.** `tools/codegen sortdefault` fetches it to `~/.cache/vibeos-nls/`
(outside the repo; sha256-pinned). The committed media/nls/sortdefault.nls is pinned too
(`OUTPUT_SHA256`), so `tools/codegen sortdefault --check` verifies offline.

**Other owed (unchanged):** test_csparentdc's last 10; edit's IME rework; the amd64 magenta
icon block, the arm64 MM concurrent-commit fault and the i386 cdrom 0x1E one-off
(roadmap registry).

## Earlier RESUME HERE (2026-11-22, Sunday wind-down; superseded)

**Where it stopped.** kernel32:locale on i386 is **66 failures** (281 on 2026-11-21), run
`/tmp/vibeos-cli/20261122-164010-sLlDPO-smoke-i386` (tmp; the next migration wipes it, so
re-run a baseline first). Every commit is landed or queued: verify with
`git merge-base --is-ancestor <sha> origin/master` for `aaf45ec3114` + `817941ff18a`
(sortdefault steps 1-2, integrator batch 204 as `9eb9da8bcfc`) and the step-3 commit
after them. If one bounced, read the integrator's verdict and fix forward.

**How to grade.** `VIBEOS_PAYLOAD=k32winetest ./vibeos-cli build --arch i386 --winetests kernel32`
then `./vibeos-cli smoke --arch i386 --payload k32winetest`; result in
`<run>/payload/i386-uefi_serial.log`. A/B by `locale.c:<line>` counts (`uniq -c` + `join`).
The payload's build.sh regenerates its suite list after a master merge.

**Owed, next first.** All 66 but 2 are test_unicode_sorting's sort keys (locale.c:3892, 64).
Design and progress: the next section. Steps 1-2 done (92 -> 69); step 3 so far: weightless
units inside a mark run (72-74 fixed, 69 -> 66). The MULTIPLEWEIGHTS 3-byte primary is
implemented per the table but changed nothing measurable; the ~25 CJK entries (en-US and
ja-JP: 35-40, 203-225, 241-243) still fail, so ideographs need something else. Check what
SM/AW/DW the table gives each pair before guessing. Then: kana/halfwidth (~16, 122-159),
JAMOSORT (Hangul, 1143/1152/1196 and d1xx), SORT_DIGITSASNUMBERS (259/260), the N'Ko and
symbol singles. Also left: test_GetNLSVersion could report real sort GUIDs (fr is
00000003-..., the test's guid_fr) now that sortdefault.nls has them; NormalizeString /
IsNormalizedString / RtlNormalizeString unwired (unorm-rust has what they need); the
remaining 2 non-sort lines are 2469 (key length) and 7064 (todo_wine size).

**The source table.** `tools/codegen sortdefault` fetches it to `~/.cache/vibeos-nls/`
(outside the repo; sha256-pinned). The committed media/nls/sortdefault.nls is pinned too
(`OUTPUT_SHA256`), so `tools/codegen sortdefault --check` verifies offline. Regenerating to
a different file needs the pin updated in the same commit.

**Other owed (unchanged):** test_csparentdc's last 10; edit's IME rework; the amd64 magenta
icon block, the arm64 MM concurrent-commit fault and the i386 cdrom 0x1E one-off
(roadmap registry).

## Earlier RESUME HERE (2026-11-08, fleet wind-down; superseded, kept for its history)


**Where it stopped.** Working down the owed list in the USER32/kernel32 rows of the table below.
Everything is committed; the last commit (GetCurrencyFormatW) was sent to merge-integrator at
park. Before resuming, check each landed: `git merge-base --is-ancestor <sha> origin/master` for
`4c3f548046e` (win32k: msg SetParent bugcheck), `0bab223ab44` (locale runs to the end),
`443c329c1b9` (calendar enum / SetLocaleInfoW), `8f8872fe71c` (NLS casing), `99de3a9d6c8`
(GetNumberFormatW + cdrom roadmap entry) and the GetCurrencyFormatW commit after it. For any
that bounced, read merge-integrator's verdict and its artifact dir, and fix forward.

**How to grade kernel32:locale.** It is not on the winlogon sweep (user32 only). Use the
payload: `VIBEOS_PAYLOAD=k32winetest ./vibeos-cli build --arch i386 --winetests kernel32`, then
`./vibeos-cli smoke --arch i386 --payload k32winetest`. The result is in
`<run>/payload/i386-uefi_serial.log` (`locale: N tests executed (... F failures)`). A/B by
`locale.c:<line>` counts against the last run, `/tmp/vibeos-cli/20261108-154504-yoXPba-smoke-i386`
(281 failures), which the next migration wipes, so re-run a baseline first.

**Owed, next step first.**
- kernel32:locale **66** (2026-11-22, `/tmp/vibeos-cli/20261122-164010-sLlDPO-smoke-i386`):
  every small cluster is done; what is left is two projects, largest first:
  1. **Sort keys, 90 + 1**: locale.c:3892 checks LCMAP_SORTKEY only. (CORRECTION: the
     CompareString half of test_unicode_sorting is compiled only at DLL_EXPORT_VERSION >=
     0x600, so it never runs in this 0x502 build; 612ed202d2d's message and an earlier
     line here said it passed, which nobody measured.) Sort keys from ntsort's XP-era
     weights took **145 -> 90 (2026-11-22, `ntsort::nt_sort_key`)**, with the short-buffer
     fill (2790-2801) and 3913. The 90 left are Windows-10 weights XP's sortkey.nls does
     not have, triaged from `/tmp/vibeos-cli/20261122-120532-ngDttQ-smoke-i386`: CJK
     ideograph order (~25, tests 35-40, 203-225, 241-243), kana/halfwidth (~20,
     122-159), scripts and symbols newer than the table (Tai Tham, N'Ko 07f4/07f5,
     Ethiopic, Yi a0xx, dingbats 27xx), and Windows 10's handling of combining marks
     (26/27, 72/74, 230-239, 253-255). That is the Windows-10-era table plus Wine's newer
     compare; design first. Building the CompareString half at 0x600 would show how many
     of the same pairs ntsort's compare gets right. **Blocked on the owner**: the tree has only XP's
     sortkey.nls/sorttbls.nls (media/nls); Wine builds its sortdefault.nls from Microsoft's
     published "Windows Sorting Weight Table" files, so this needs that data downloaded
     and committed, which is the owner's call (asked 2026-11-22, same question as item 2's
     Unicode data).
  2. **Unicode normalization**: DONE as a library (2026-11-22). UCD 15.0.0 vendored
     (vendor/unicode-ucd, owner-approved), `tools/codegen unorm` -> `unorm-rust`
     (NFC/NFD/NFKC/NFKD over UTF-16, no alloc), cross-checked against Python's
     unicodedata 15.0.0 on 1,136,856 strings x 4 forms with 0 mismatches.
     FoldString(MAP_COMPOSITE/PRECOMPOSED/FOLDCZONE) uses it (4065/4066 fixed), and IDN
     nameprep does too: **DONE (5767, 5864/5869)**, all normalization failures cleared.
     Still unwired (no test of ours drives them): NormalizeString / IsNormalizedString
     (kernel32 -stub 0x600+, normaliz-rust stubs) and RtlNormalizeString; unorm-rust has
     what they need.
  SetThreadUILanguage is **DONE** (2026-11-22, 167 -> 165): a TLS slot in kernel32-rust
  (client/thread.rs), GetThreadUILanguage moved beside it and exported by kernel32 at every
  version, kernel32_vista.spec forwarding there. The NLSVersion,
  LocaleNameToLCID, ResolveLocaleName and GetStringTypeW groups are DONE. After a master
  merge the build regenerates the payload's suite list itself
  (tools/payloads/k32winetest/build.sh, keeping the list's --only restriction).
- `LCMAP_SORTKEY` still uses the old Wine table; Hungarian double compression, CJK, kana/Jamo.
- test_csparentdc's last 10; edit's IME rework; the amd64 magenta icon block, the arm64 MM
  concurrent-commit fault and the i386 cdrom 0x1E one-off (roadmap registry).

## Design: Windows-10 sort weights for ntsort (2026-11-22, before any code)

**Why.** kernel32:locale's last big group (90 at locale.c:3892) is sort keys for characters
and rules XP's sortkey.nls/sorttbls.nls do not have: CJK ideograph order, kana/halfwidth,
scripts newer than XP, Windows 10's combining-mark weights. ntsort.rs already implements
the NT weight model (SM/AW/DW/CW, nonspace marks adding DW, expansions, per-locale
compressions and exceptions, reverse diacritics), so the job is Windows-10 DATA plus the
few rules the data needs, not a new algorithm.

**Source and licence** (owner-approved 2026-11-22 via control-plane, Wine's route):
Microsoft's "Windows 10 Sorting Weight Table.txt",
`https://download.microsoft.com/download/C/F/7/CF713A5E-9FBC-4FD6-9246-275F65C0E498/Windows%2010%20Sorting%20Weight%20Table.txt`,
21,156,033 bytes, Last-Modified 2025-02-14, sha256
`81fcfa1e5ed3e3a94d329959ff7d97d522ddf9d653d2c4d6ddcccc5cd4df663f`. No open licence, so the
raw file is **never committed**: fetched at generation time into `~/.cache/vibeos-nls/`
(outside every worktree), checksum-pinned in the generator, and only our generated output
is committed, with the URL, checksum and "generated; raw not redistributed" in its header
and in vendor.yaml.

**What the file holds** (UTF-8 with BOM, CRLF): `SORTKEY` DEFAULT, 60,536 BMP code points
as `0xXXXX SM AW DW CW`, then `SORTTABLES`: NLSVERSION; 131 SORTGUIDs, which 453
LOCALENAMEs map onto; shared EXPANSION and COMPATIBILITY; per-GUID COMPRESSION (TWO..EIGHT
code points), EXCEPTION, DOUBLECOMPRESSION (Hungarian), REVERSEDIACRITICS,
MULTIPLEWEIGHTS, INVERSECASING, JAMOSORT. The header documents the key layout (UW 01 DW 01
CW 01 01 00) and the rules: SM 1 nonspace marks add DW; East Asian "3-byte weights" when
192 <= SM <= 239 (DW folds into the primary); CW bits (0x01 full width, 0x10 upper).

**Generator: `tools/codegen sortdefault`** (tools/vibeos-codegen/src/sortdefault.rs). Fetch
if not cached; refuse on a failed fetch or checksum mismatch, with no silent fallback to the
XP tables. Parse every section; refuse unknown section names, so a format change fails loudly.
Emit `media/nls/sortdefault.nls` in OUR documented binary layout (version word, BMP key
array, GUID table with locale-name index, per-GUID slices, shared expansion table): a
runtime file like sortkey.nls, loaded by mapping, so kernel32 does not grow by megabytes.
**Not in `--all`**: `tools/codegen sortdefault --check` verifies the committed file
against a fresh generation when the cache is present (exit 0/1). Without the cache and no
network it prints `UNVERIFIED: <url> not cached and not fetchable` and exits 3, never 0,
so offline check-tooling is not made red by a network dependency. Fixtures are a few
hand-written lines in each section shape.

**Runtime (ntsort.rs).** Prefer sortdefault.nls when present, else today's XP tables
(the existing fallback chain, logged once). Locale to sort GUID by LOCALENAME
(LCIDToLocaleName, already linked from kernel32-vista-rust). New rules, each behind the
data that needs it: 3-byte weights (SM 192..239); COMPRESSION up to 8 code points (today
2-3); DOUBLECOMPRESSION (owed item (c), Hungarian); MULTIPLEWEIGHTS; INVERSECASING; JAMOSORT
(Korean Jamo). Supplementary code points: the DEFAULT table is BMP-only, so a surrogate
pair keeps today's handling unless the file says otherwise; check before deciding.

**Progress.** (1) DONE `aaf45ec3114`: sortdefault.nls, 3,803,508 bytes (owner OK'd the
size), deterministic, tamper -> exit 3, MAX_OUTPUT_BYTES 4.5 MB. Expansion keys are
synthesized as SM 2 + 16-bit index (the source lists expansion code points only under
EXPANSION; 728 of 730 are absent from DEFAULT), compatibility keys copy their target's.
(2) DONE: ntsort prefers sortdefault.nls (XP tables as logged fallback); locale -> GUID by
name with parent fallback, exceptions/compressions binary-searched, compressions up to 8.
**92 -> 69** (3892: 90 -> 67), no other line moved. Win10 keeps XP's SM assignments except
digits (12 -> 13); SM_FIRST_LETTER-based accent stripping was unaffected in the A/B.
(3, in progress at the wind-down) Weightless units inside a mark run no longer end it:
**69 -> 66** (tests 72-74). MULTIPLEWEIGHTS 3-byte primaries implemented, no measured
change (CJK entries still fail; see RESUME HERE).
(4, 2026-11-28) DONE: replaced the re-derived walker with nlssort-rust, a port of Wine's
kernelbase algorithm (the rules above plus kana extra weights, Jamo composition,
Extension-A ideographs and SORT_DIGITSASNUMBERS). **66 -> 2**; LCMapStringA's sort key now
goes through the W path (2469), **-> 1**.

**Order and measure.** (1) generator + fixtures + cached-run determinism (two runs
byte-identical); (2) ntsort reads the new layout with the XP rules only: locale.c:3892 A/B
must not rise; (3) the new rules one at a time, each A/B'd on 3892 plus the full locale
count; (4) build the CompareString half of test_unicode_sorting at 0x600 as a second
measure (it never ran here). Stop and report if any step raises a line that was passing.

## Earlier RESUME HERE (2026-10-31: the 2026-10-31 sync, 127 commits to upstream `80dec44f649`; superseded, kept for its history)

Merge `cd5f05edbc1` (upstream c25e4fd7dec..80dec44f649, 2026-10-15..10-31; 63 conflicts, each
resolution in the commit message) plus follow-up `7b315dd0e56`, on branch `upstream-sync-2`.
The next sync starts from `80dec44f649`. LANDED 2026-11-01 as master `f702ef72441` (batch 65, after the
batch-60 bounce fix). Of the upstream commits after it, two are already handled: 006cf40b7e3 (LSASRV
LsarLookupSids) is hand-ported into lsasrv-rust, and dca105d7490 (BOOTVID:PC98) is a pruned tree.
The git merge of them will still come through as dead C, plus a pc98 tree to keep deleted.

**Status at park (2026-11-01):** submitted to merge-integrator as `upstream-sync-2 @ 1acc6748417`
(queued as its own batch 60, merging master `558865d4c44` onto it, which `merge-tree` shows as 0 conflicts).
It has NOT been smoked locally; the integrator's cold gate is its first boot. Before
resuming, check that it landed (`git merge-base --is-ancestor 1acc6748417 origin/master`) or read
the integrator's classification and artifact dir, and fix forward.

**BOUNCED 2026-11-01, LINT_FAIL; FIXED 2026-11-01 after the migration** (ntkrnl-sys regenerated; the
ndk EXTENDED_DEVOBJ_EXTENSION gained the InterruptCount upstream gave only the public type, so
both are 60/112 bytes). The original note follows. Integrator batch 60
(merged onto master `aa597d19355`, tag `integration-batch60-red`; gate
`/tmp/vibeos-cli/20261101-000723-fkugq9ie-gate-i386+amd64+arm64`, which the migration wipes).
Everything else was green: build, smoke x3 + net + bios, conformance x3, stortest x3. The one
failing row is layout `size_check` DRIFT ("C headers vs committed asserts") on all 3 arches,
because two kernel layouts changed in the headers and ntkrnl-sys was not regenerated:
- `xdk/iotypes.h` `_DEVOBJ_EXTENSION` (upstream 167c0e97ce5) went from the 3-field public stub
  to the full layout. i386 8→60, 64-bit 16→112.
- `ndk/iotypes.h` `_EXTENDED_DRIVER_EXTENSION` (6eaa9a97e7a, KSE) gained
  KseCallbacks/DvCallbacks/VerifierContext. i386 28→40, 64-bit 56→80.

Repro: `tools/codegen layout-checks --output-dir X` (it replaced verify_sizes.py), then diff
`X/size_check_<arch>.rs` against the committed file (those 4 lines are the only diff). Fix:
1. Audit FIRST where iomgr-rust allocates and lays out the device object plus its
   DEVOBJ_EXTENSION, and the driver object plus its extension.
2. Ask whether any C still in the image now reads past what the Rust allocates.
3. Then either port the fields (DEVOBJ_EXTENSION's are real NT layout; KSE's belong with the
   KSE port item) or keep our layout and `#if` the new fields out, giving the reason.
4. Then run generate_bindings.sh and `tools/codegen layout-checks` (it replaced verify_sizes.py
   and tools/verify_offsets.py), and resubmit.

**Two silent hazards fired, and both arrived as clean merges.** (a) Spec stubs turned into
real exports with no implementation: nine RtlFls*/NtUserPfn lines in `ntdll.spec`, plus
wlanapi's WlanGetNetworkBssList. A link break waiting. Sweep every merged `.spec` for a `-stub`
or `@ stub` that lost the word. (b) A file added into a pruned tree
(`drivers/filesystems/ntfs/lockctrl.c`). Also: a renumbered `resource.h` in a Rust-flipped
module, where the `.rc` compiles against the new header and the island keeps the old numbers
(diskpart, `scan_shadowed_c_define` caught it). Regenerate the island, then `port check`.

Upstream independently landed two fixes we had already made: KiTryThreadLock's inverted fast
path (1b5f5ac0801; ours since 2026-07-13) and diskpart's sizeof(PPARTENTRY) overrun
(b44f5ceb7e4).

**Owed from this sync** (all on disk as oracle C, none built):

| item | upstream | what it needs |
|---|---|---|
| ~~Vista users folder (`C:\Users`, ProgramData, Public)~~ **DONE 2026-11-01** (`7246a5a8d03`) | f0a83320d79 | userenv-rust setup/profile/environment hand-ported together with the hive/livecd/boot_images half (and our own hivesys USERPROFILE/HOMEPATH, livecd_start.cmd). It also fixed a live master regression: the merge took upstream's userenv .rc without its string table, so InitializeProfiles failed on LoadStringW(IDS_PROFILEPATH) on every install. Upstream's table says Music for My Pictures and "Appdata"; corrected here. |
| Kernel Shim Engine (`ntoskrnl/kse/`, ~1.6K lines) — **DONE 2026-11-07** | 6eaa9a97e7a, 1a577262b50, dd91acb1f95, 804d4036c26 | ntoskrnl-rust `src/kse/`: kse/driverscope/ignorepooltag/versionlie translated with rustconv (Haiku, sealed, ~$0.06); ksedb hand-ported with its own bounds-checked SDB reader instead of apphelp `sdbread_km`. Hand-written: `KseRegisterShimEx` (a per-arch `global_asm!` trampoline passes `_ReturnAddress` to the body, which the caller-module check needs), the four DriverScope pool shims (print a NULL caller under KSEP_DEBUG_POOL: no _ReturnAddress on stable) and two call-through wrappers the model kept damaging. Translation defects fixed: every NTAPI hook came back `extern "C"` (cdecl on i386, so a hooked dispatch/completion routine would corrupt the stack); the `MmProbeAndLockPages` SEH was dropped (now `MmTryProbeAndLockPages`); hook tables transmuted fn pointers to integers in a static. Wired as upstream: KseInitialize(0/1) in IoInitSystem, KseDriverLoadImage in the builtin-driver path and MmLoadSystemImage, KseShimDriverIoCallbacks in IoCreateDriver. `RtlFindExportedRoutineByName` became the real NTAPI symbol. Verified x3: drvmain.sdb loads (v2.1), all three shims register, desktop. KSE exports stay `-version=0xA00+` stubs like upstream. |
| ~~RtlFls* (`sdk/lib/rtl/fls.c`)~~ **DONE 2026-11-05** | bf45318bc5b | Hand-ported ($0) to ntdll-rust `rtl/fls.rs` (user-mode only, so ntdll, not the shared rtl), with a real `try_finally` for RtlFlsFree's callback guard. Spec rows un-stubbed at upstream's 0x600+/0xA00+ tiers, so the 0x502 build carries but does not export them; kernel32 does not route (upstream routes only at >=0x600). kernel32-rust's `PEB.FlsCallback` now uses the same `FLS_CALLBACK_INFO` pair layout: upstream's Vista kernel32 keeps a single-pointer BaseRundownFls beside a pair-layout RtlFlsFree. Upstream's RtlFlsGetValue returns ERROR_INVALID_PARAMETER (a success NTSTATUS) with no FLS data; ours returns STATUS_INVALID_PARAMETER. |
| ~~RtlInitializeNtUserPfn / RtlRetrieveNtUserPfn (`ntuserpfn.c`, `ntuserdisp.s`)~~ **DONE 2026-11-05** | 479662b3f0c | ntdll-rust `rtl/ntuserpfn.rs`, the dispatch stubs as `global_asm!` on all three arches (upstream's arm64 is a TODO that leaves NtDllUserStubs undefined). Exported by ntdll_vista.spec, and by ntdll.spec at 0x600+. No caller yet: user32 does not register. |
| PCIX as a full PnP bus driver (~3.7K lines) | 443d9c1de54 | pcix-rust; `pci.h`'s RoutingToken vs our IrqRoute fields is the layout seam |
| USER32 Wine-11.11 controls (button/combo/edit/listbox/static/mdi/DDE, ~4K lines) — **edit DONE 2026-11-06** | 39fee16a692 | user32-rust, hand-ported per control against Wine's own suite. **edit**: counted ReplaceSel and the single-line paste cut, EM_SETRECT validation, CJK margins (`GetCharWidthInfo`/ABC), EM_SETPASSWORDCHAR on multi-line, EM_SET/GETIMESTATUS, ANSI DBCS lead bytes, capture rework (drag timer gone), zero-height guards; user32:edit 21 -> 4 failures of 263152 (the remaining four: one from the stub below, three pre-existing). Upstream's EDIT_EM_PosFromChar lost an `else` (CORE-15780 line discards the measured x): NOT followed, commented. **listbox DONE 2026-11-07**: LBS_NODATA storage (one byte per item, or none for single-select), real `LB_SETCOUNT`, Wine's binary-search `FindStringPos` and wrap-around locale `FindString`, `LB_SETSEL` anchor/caret, `SetSelection` order, multi-column wheel, accessibility events; user32:listbox 287 -> 239 failures, 0 new (A/B on the same sweep; the drop in executed checks is per-item WM_MEASUREITEM callbacks LBS_NODATA no longer fires). What remains is the two rows below, DlgDirList's test-file creation (`listbox.c:1500`, cwd), and the horizontal-extent scrollbar checks (2151-2167), all identical in the baseline. Upstream now counts SM_CYHSCROLL twice in LISTBOX_UpdateSize (its own rect add plus Wine's); ported as is, commented. **static/combo/button/icontitle/mdi/DDE/LoadString DONE 2026-11-07** (A/B on the amd64 WoW64 sweep): static 35 -> 0 (etched lines as WS_EX_STATICEDGE, one WM_CTLCOLORSTATIC per paint, ordinal titles; plus win32k NtUserDefSetText now clears on NULL, which ReactOS's C never did), combo 23 -> 21 (item_height, CBF_NORESIZE) -> **0 (2026-11-08)**: CB_GETDROPPEDCONTROLRECT spans field + list, CB_GETITEMHEIGHT(-1) returns the set height, first focus sends EM_SETSEL(0, INT_MAX), and the dropped list shows whole items (all checks Wine marks todo_wine), resource 2 -> 0, dde 24 -> 21 (DdeCreateDataHandle cbOff, plus a translation bug in ddeserver map_W_to_A that dropped the converted command's NUL), MDI (Window-menu refresh, WS_MAXIMIZEBOX, LR_SHARED, and a bounded MDI_GetChildByID: the C loops on nActiveChildren and walks off ci->child), icontitle split A/W. user32 has no button suite (Wine's is in comctl32). spy.c's message-name table is NOT ported: trace output only. user32:win crashed at the same point before and after (10 tests, then 0xc0000005): **fixed 2026-11-07**, the suite called `InternalGetWindowIcon` through a NULL pointer (the spec only had a version-gated stub, so GetProcAddress gave NULL); now implemented Wine's way in defwnd.rs and exported. It now runs to the end and showed 2628+ failures the crash hid (log capped at 256 KB, so an undercount). `test_AWR_flags` (2016 of them) **fixed**: AdjustWindowRectEx is now Wine's `adjust_window_rect` over SPI non-client metrics (the C dropped a minimized window's resize border), and AdjustWindowRectExForDpi uses the metrics for its DPI instead of ignoring it. Now 1039, uncapped. **1039 -> 495 -> 230 (2026-11-07)**: DefWindowProc(WM_NCCALCSIZE) no longer ORs in `WVR_VALIDRECTS` (Windows returns only the class redraw bits; ~350 checks), GetClientRect no longer fakes SM_CX/CYMINIMIZED for an iconic window (Windows: empty), ArrangeIconicWindows is Wine's (MINIMIZEDMETRICS corner/direction/gaps, move only, returns the count), CreateWindow corrects top-level styles and hides WS_EX_LAYERED only after the WH_CBT hook, and a message-only window ignores HWND_(NO)TOPMOST; WM_WINDOWPOSCHANGED now carries parent-client coordinates, not screen (81); co_WinPosMinMaximize returns (x, y, cx, cy) from every branch (minimize and restore-to-maximized returned a rect, so minimizing to -32000 asked for a -31834 x -31976 size; 46). a minimized window keeps its (empty) client rect across SWP_NOSIZE moves instead of reseeding it from the window rect (48); the default maximized frame in co_WinPosGetMinMaxInfo is Wine's adjust_window_rect, the same formula user32's AdjustWindowRectEx uses (MDI child 2px short, 38); NtUserLockWindowUpdate is Wine's single-slot lock instead of a FALSE stub; CreateWindowEx(WS_EX_MDICHILD) with a non-MDIClient parent fails as on Windows. Now 230. **230 -> 197 (2026-11-07)**: WM_SETICON generates ICON_SMALL2 (a SM_CXSMICON copy of the big icon in the SysICS prop, flagged WNDS2_SMALLICONFROMWMQUERYDRAG so WM_GETICON(ICON_SMALL) hides it), and CopyImage now resizes in-memory icons (it ignored the size, so class hIconSm generation kept the source size; test_icons fully passes, 14); the WM_NCCALCSIZE client rect is kept as returned, larger or inverted, with ReactOS's FixClientRect clamp gone (3175/3187 plus 1089, 7); BeginPaint of a CS_PARENTDC child whose update region covers its client keeps the parent clip (12). **197 -> 178 (2026-11-08)**: the DC brush updates tested literals the translation invented in place of the C's DIRTY_* bits (DC_vPrepareDCsForBlit re-realized the text brush on DIRTY_BACKGROUND, which overwrote the color SetPixel lends it, so SetPixel painted black; fillshap and DIRTY_DEFAULT had the same problem, 12); LockWindowUpdate now clips the locked window's DCs and GetPixel returns CLR_INVALID outside the clip (7). **Owed**: a vibeos-lint rule for that class (a `ulDirty_`/flag-word mask written as raw hex where the C names DIRTY_*/DC_* constants; verify_constants cannot see literals); test_csparentdc's last 10, of which 6 are the Win8+ 166-wide main-window variant (we report NT 10, so the test picks those expectations) and 4 are a partial update, where Windows keeps the parent's region unclipped to the child (Wine todo too). **Still owed**: edit's IME rework (ReactOS composition-window paths; nothing in the suite grades it); user32:msg crashes with 0xC0150010 (STATUS_SXS_INVALID_DEACTIVATION) after 370 failures and overruns the 256 KB log cap around msg.c:5752, so everything after test_messages (button/static/listbox/combobox sequences, paint, interthread) is ungraded (seen identically with and without the combo change, 2026-11-08). The combo `scan_dropped_null_guard` baseline line is this item. Grading note: on amd64 the winlogon winetest sweep runs the SysWOW64 (i386) `user32_winetest`, so it grades build-i386's user32.dll; rebuild i386 first. |
| `NtGdiGetCharWidthInfo` (gdi32 `GetCharWidthInfo`) — **DONE 2026-11-06** | — | win32k-rust `freetype.rs`, Wine 11.11 semantics (hhea min side bearings scaled by ppem/em; 0/0 for bitmap fonts). user32:edit 4 -> 3 (`edit.c:1727` passes). |
| kernel32 collation ignores diacritics — **DONE 2026-11-07** | — | CompareString now sorts the NT way from the shipped `sortkey.nls` + `sorttbls.nls` (nothing read them before): `string/ntsort.rs`. Old Wine's table gave `í` the weights of `i` (it expected a decomposition ReactOS commented out), and CompareStringW/A dropped the LCID, so no tailoring existed. Now: diacritic level (nonspace marks fold into the previous unit), expansions (ß, Æ), per-locale compressions (cs ch, da aa, hr dž) and exceptions (sv Ä/Ö/Ø after Z), French reverse diacritics, word-sort punctuation last. Only the diacritic level reads ahead: Windows stops at the first differing unit and Wine's locale test guard-pages it. user32:listbox native i386 16 -> 8 (left: 3 todo_wine, file/DlgDirList, h-extent). kernel32:locale A/B: CompareStringA/W/Ex failures 27 -> 0; `LINGUISTIC_IGNOREDIACRITIC` accepted. (a) LCMapString NORM_IGNORENONSPACE now strips accents **DONE 2026-11-07** (`ntsort::nonspace`: the base letter is the one with the same SM/AW/CW and diacritic weight 2; kernel32:locale 132 -> 128, exactly 2840/2860, nothing new). **Owed**: (b) LCMapString(LCMAP_SORTKEY) still uses the old Wine table; (c) Hungarian double compression, CJK ideograph files, kana/Jamo specials; (d) kernel32:locale crashed after line 3131 **DONE 2026-11-08**: it now runs to the end for the first time (2,301,592 checks, 1309 failures, i386 k32winetest payload). Three stops, in order: RtlLcidToLocaleName ignored AllocateDestinationString and wrote through the caller's 0xCC Buffer (inherited from the C); ntdll exported no Rtl{System,User,Thread}PreferredUILanguages at 0x502 and the test calls them unchecked (now in ntdll_vista, forwarded as RtlLcidToLocaleName is); kernel32's NLS_EnumCalendarInfo was an abandoned translation with an exitless loop, so EnumCalendarInfo hung (rewritten from the C; new lint `scan_abandoned_translation` for the model's give-up narration). **1309 -> 432 (2026-11-08)**, nothing new: EnumCalendarInfo hands callbacks the string even for CAL_RETURN_NUMBER (Wine strips it) and walks LOCALE_IOPTIONALCALENDAR as the single number it is (the C read past it, ERROR_BADDB), skipping "0" and the primary; SetLocaleInfoW accepts exactly Windows' settable types and fails the rest with ERROR_INVALID_FLAGS, and can set sShortTime. **432 -> 342**: LCMapString cases through l_intl.nls (ntdll Rtl{Up,Down}caseUnicodeChar) instead of the CRT, with Windows' U+0130/U+0131 and Turkic (tr, az) rules under LCMAP_LINGUISTIC_CASING; test_SpecialCasing 90 -> 0. **342 -> 291**: GetNumberFormatW is Wine's get_number_format/format_number (multi-level and zero-repeat groupings, leading zeros dropped, defaults read fresh instead of from the NLS_GetFormats cache SetLocaleInfo never invalidated). **291 -> 281**: GetCurrencyFormatW is Wine's get_currency_format on the same format_number. **281 -> 213 (2026-11-21)**, nothing new: GetNLSVersion/Ex and IsNLSDefinedString were stubs that said TRUE and wrote nothing (now Wine's; sort GUID is GUID_NULL as on Win7, since our collation is not sortdefault.nls); neutral names resolve as Windows does when neutral names are not allowed (es -> 0x0c0a, ga -> 0x083c, zh-Hans -> 0x0804, sr -> 0x241a, which the C's table lacked), and LCIDToLocaleName maps LOCALE_NEUTRAL/the custom defaults to the user locale and a neutral LCID to its default; ResolveLocaleName resolves neutrals ("en" -> "en-US"); GetLocaleInfoEx keeps its neutral special cases under LOCALE_NOUSEROVERRIDE; IsValidLocaleName(NULL) is FALSE; Thai/Mongolian marks are C1_ALPHA (Wine's make_unicode list, applied in kernel32's get_char_typeW because the CRT shares the table). **213 -> 203**: LCMapStringW honours its LCID (the C ignored it: a bad LCID mapped, a Turkic one got no Turkic casing); LCMapStringEx rejects an unknown name for locale-dependent maps only (casing, sortkey; kana/width succeed under any name, as on Windows); LCMAP_HALFWIDTH counts both units of a two-unit mapping, so a short buffer is ERROR_INSUFFICIENT_BUFFER instead of a truncated count and a one-past-the-end write. **203 -> 195**: Get{System,Thread,User}PreferredUILanguages treat only a NULL buffer as a size query (a real buffer with size 0 is ERROR_INSUFFICIENT_BUFFER); ConvertDefaultLocale resolves neutral "ga" to ga-IE (SUBLANG_DEFAULT is gd-GB) and, as on Win7+, leaves a neutral LCID with a non-default sort unchanged; GetGeoInfo(GEO_NATION) is 0 for a region. **195 -> 187**: EnumSystemLocalesA/W honour dwFlags (LCID_ALTERNATE_SORTS alone lists only Windows' alternate-sort LCIDs, with INSTALLED/SUPPORTED both) and stop when the callback returns FALSE. **187 -> 186**: hivesys.inf no longer lists my-MM (0x0455) and bn-BD (0x0845) under Nls\Locale; kernel32 carries no data for either, so they enumerated as invalid locales. **186 -> 184**: GetCalendarInfoA no longer refuses Unicode-only locales (dv-MV): their ANSI code page is 0 = CP_ACP, as on Windows. GetDateFormatA/GetTimeFormatA/GetNumberFormatA/GetCurrencyFormatA still carry the same refusal (lcformat.rs NLS_IsUnicodeOnlyLcid callers): check each against its own test before removing. **184 -> 167**: GetDateFormatA/GetTimeFormatA format fully in UTF-16 and return the ANSI byte count from the conversion (DBCS strings are longer than their UTF-16; the C returned the WCHAR count); IntGetCodePageEntry restores the caller's last error after loading a code page (its CreateFileW fallback cleared it to 0, so the first conversion in 1251/932 reset a successful call's error). **167 -> 165 (2026-11-22)**: SetThreadUILanguage sets a per-thread UI language (TLS slot in kernel32-rust; the NT 5.2 TEB has no field for it) and GetThreadUILanguage reads it; GetThreadUILanguage now lives in kernel32 at every export version and kernel32_vista forwards to it, so setter and getter share state (calling into kernel32-vista-rust's object instead pulled its duplicate CompareStringOrdinal into kernel32.dll, which link_guard refuses). **165 -> 97**: LCMapString(LCMAP_SORTKEY) builds NT sort keys from ntsort.rs's weights (primary SM/AW, 01, diacritic trimmed and reversed for French, 01, case trimmed, 01, 01, word-sort punctuation, 00), so a key compares byte-wise exactly as CompareString orders; a short buffer gets the sections that fit, cut after a separator. Old Wine table only if sortkey.nls cannot be loaded. **97 -> 95**: FoldStringW's MAP_PRECOMPOSED/MAP_COMPOSITE/MAP_FOLDCZONE are NFC/NFD/NFKC/NFKD via unorm-rust (the C left the first two as FIXMEs); FoldStringA converts plainly and passes the flags through, as current Wine (its old MB_COMPOSITE + forced MAP_FOLDCZONE workaround made every A call NFKC once FOLDCZONE meant NFKC: 75 regressions in the first run). **95 -> 92**: IDN nameprep is RFC 3491 (B.1/B.2 map from Wine's StringPrep tables, NFKC via unorm-rust, then A.1 unassigned / C.* prohibited / section 6 bidi checks); kernel32 compiles normaliz-rust's generated nameprep/mod.rs by #[path] in place of its one-element placeholder symbols. IdnToUnicode rejects unassigned code points unless IDN_ALLOW_UNASSIGNED. **Owed**: see RESUME HERE (2026-11-08) above. |
| user32:edit's three pre-existing failures — **DONE 2026-11-07, 0 failures of 263171 native i386 AND WoW64** | — | All three were the WoW64 seam or the test, not edit.c: (1) user32's menu code read win32k's 64-bit MENU/ITEM through the 32-bit layout (`wow64.rs` `normalize_menu`, Menu64/Item64 layout-guarded), so TrackPopupMenu in any 32-bit process got garbage (edit.c:2743/2764); (2) NtUserGetMenuBarInfo passed the 32-bit MENUBARINFO straight through: marshalgen refused its bitfields, now folds a same-bits storage unit into one scalar (`Record::marshal_fields`) and generates it; (3) `Wow64Manual_NtUserGetClassInfo` had `if (!W32)` translated inverted, so every WoW64 GetClassInfo failed (test_initialization's ReactOS crash guard was hiding exactly this; removed). Plus edit WM_SIZE returns 1 like Windows, and `--winetests user32` no longer double-defines user32_winetest.exe. |
| user32 `DlgDirSelectEx` clobbers last error — **DONE 2026-11-07** | — | Not user32: win32k `NtUserBuildHwndList` ran `SetLastNtError(Status)` on every exit (so does the ReactOS C), writing ERROR_SUCCESS into the caller on success. It sits under `GetDlgItem`/`WIN_ListChildren`, so every GetDlgItem cleared the last error. Found by probing GetLastError between calls in the guest. Now set on failure only. user32:listbox native i386 849 → 16 failures (10 are the collation row above, 3 are todo_wine). |
| Boot-partition polling (`PollBootPartitionTimeout`, now in the hive at 30 s) | 2b15735e98c | iomgr-rust IopMarkBootPartition. HAZARD: arm64 and MININT boot with no boot device on purpose, and a straight port stalls them 30 s; gate the loop on those first |
| diskpart volume rework (status column, sort, select by letter, CD/DVD size) | ac1ab9e3043, e386343489c, b6f74c0360a | diskpart-rust partlist/UpdateVolumeInfo; the Status column is empty until then. Upstream's PrintVolume default arm assigns nVolumeType for nVolumeStatus |
| shell32-rust shellpath to Wine-11.16 (Vista CSIDL/KNOWNFOLDER defaults), with SHGetKnownFolderItem | fe98aaf5443 | Until it lands, shell32's built-in defaults are XP names, so livecd.inf names EVERY shell folder under HKCU/HKLM `User Shell Folders` (the key shellpath reads). An install is covered because userenv's setup writes them all. The `verify_lost_exports` baseline line is this item. |
| KBDCLASS/MOUCLASS port-device IRP support (14 commits) | 7f754b4e420..2349cb9a3bc | kbdclass-rust / mouclass-rust semantic review |

## Previous sync (2026-10-17: the 2026-10-15 sync LANDED, `7509c4dc796`; follow-ups done)

The 2026-10-15 upstream merge (64 commits to upstream c25e4fd7dec) is on master with its hand
ports, island regen, Haiku translations (pnpprop, cacheinfo $0.10; storport re-ported $0.25)
and conformance re-baselines. Branch `upstream-sync-2` in worktree `vibeos-upstream-sync`
carries the follow-ups: the interface DeviceProperty exports (ntoskrnl, upstream 3cc9aa99292;
ntoskrnl_vista's copies removed, and its `IoDeviceProperty` kmtest in the sweep lists) and
shell32's RegenerateUserEnvironment (c25e4fd7dec), and (2026-10-17) mmc_new's views
(c0f01460800, 857f521a704) plus `CActionWnd.cpp` (88da81d9b8b), re-bought with the owner's
approval ($0.34 Haiku) and flipped. Nothing from the 2026-10-15 sync is owed, tooling
included: a goto-carrying macro (CHK_HR) is now expanded in a fresh TU's C by `port translate`
and never ported as a `macro_rules!` (owner chose not to re-buy mmc_new's 14 hand-banked
bodies; the first real test is the next fresh module that uses one). (`port replay` now refuses a
hand bank whose C changed since it was captured; banks from before 2026-10-17 carry no C
hash until re-captured -- mmc_new's are stamped.)

## Measured, 2026-09-20 (re-derive before trusting — these will drift)

```
fork point            5213cf717cf   2026-02-11  [BOOT][ENVIRON] Remove Environ (#8667)
upstream since fork   1,266 commits            through 2026-09-20
ours since fork       5,389 commits            we are moving ~4x their rate
```

**The conflict set has a half-life: 244 -> 281 in one day (~37/day).** Re-measure before
quoting, and prefer compressing the phases over spreading them across a week — spread out,
you pay the resolution cost twice.

Upstream touched **4,519 files**, which split three ways:

| | files | what it means for us |
|---|---|---|
| Still C/C++ here | ~3,370 | directly mergeable |
| We have translated (HIGH confidence) | **195** | merge the dead C, then review the Rust |
| Not in our tree at all | **956** | see `upstream-sync-absent-files.md` for the 4 buckets |

**Dry-run full merge** (`git merge-tree --write-tree --name-only HEAD upstream/master`,
read-only, touches nothing). 281 conflicts, and the shape is NOT what this plan first
assumed — partition by **disk existence first**:

```
281 conflicts
  126  modify/delete        <- settled by POLICY from the absent-file buckets, not by
                               reading diffs. The single largest block, and it is not
                               merge work at all.
   70  build files          <- the careful set; 8 carry comment-outs (see LANDMINE)
   38  3rdparty/vendored    <- mostly take-theirs per vendor.yaml
   21  live C               <- ours is living code; real per-hunk judgement
   19  headers/IDL/spec
    2  flipped dead C       <- theirs is the fresher oracle
    5  rostests + other
```

**Genuine hand-written work is ~110 files, 8 of them dangerous.** That is a session, not a
week. Note what this does to the reframe below: merging the dead C touches only **2** of the
281 conflicts. The reframe is still right, but its value is entirely in the edits that merge
CLEANLY into flipped files — it is not what makes the conflict set affordable. What makes it
affordable is that 126 conflicts are policy and 38 are vendored.

Two caveats on these numbers, both of which bit me while producing them:

- **The 668 is RESOLVED and was wrong: the real figure is 195.** The stem match collapsed
  `shlwapi/utils.cpp` onto any `utils.rs`. `tools/cohab-registry.json` now holds 1,091 flipped
  TUs (832 HIGH / 255 MEDIUM / 4 LOW confidence), and 195 upstream-changed files hit a
  HIGH-confidence entry. Regenerate with `tools/gen_cohab_registry.py`. Do not quote 668.
  The same error class recurs easily — a later conflict partition called 15 files "flipped"
  when 10 of them were not on disk at all. Check existence before classifying.
- `git merge-tree` prints conflicted paths, a blank line, **then informational chatter**. Parse
  up to the blank line. Reading past it reports 795 conflicts instead of 244 — I published
  795 before catching it.

---

## The reframe: merge the dead C too, everywhere

A cohab-flipped `.c` is **still on disk and commented out in CMake** — e.g. `ntos.cmake:216`
reads `#${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c`, and `reply.c`, `utils.cpp`, `sysinfo.c`
are all present. Nothing compiles them.

So merging upstream's change into a flipped `.c` **cannot break the build**, and it buys the
thing that makes this whole burndown affordable: **the C becomes a live oracle again.** Review
stops being archaeology and becomes an ordinary diff against text already in our tree:

```bash
git diff <watermark> HEAD -- ntoskrnl/lpc/reply.c     # what upstream changed
# ...then read sdk/lib/rust/lpc-rust/src/reply.rs against it
```

That is why this is not "merge the C parts and hand-port the Rust parts". It is **merge
everything, then review the Rust against the refreshed C.**

**Conflict resolution is a JUDGEMENT, not a default.** The owner's instruction: for each
conflict the agent reads the upstream diff *and* our corresponding Rust, and writes the patch.
Do not blanket-resolve "ours" because we are 5,308 ahead, and do not blanket-resolve "theirs"
in flipped files because the C is dead. Both are shortcuts that discard the reason the
conflict exists. Note the asymmetry though, because it changes what a correct resolution looks
like: in a file we **compile**, ours is the living code; in a file we have **flipped**, ours is
stale dead text and theirs is the fresher oracle.

---

## THE LANDMINE — read this before merging anything

**Measured properly, the landmine is smaller than this plan first said — and it is in a
different place.** Of the 70 conflicting build files, only **8** contain a commented-out
source, i.e. only 8 can re-enable dead C by a bad resolution:

```
boot/freeldr/freeldr/CMakeLists.txt   dll/win32/kernel32/CMakeLists.txt
boot/freeldr/freeldr/rosload.cmake    dll/win32/shell32/CMakeLists.txt
dll/3rdparty/libtiff/CMakeLists.txt   dll/win32/syssetup/CMakeLists.txt
dll/cpl/sysdm/CMakeLists.txt          ntoskrnl/ntos.cmake
```

Recipes for all 8: `upstream-sync-build-conflicts.md` (one is ASK-OWNER — `rosload.cmake`).

**But the exposure is 80 files, not 8, and that is the real argument for the gate.** Upstream
touched **400** build files; **197** of ours carry a comment-out; the intersection is **80**.
A conflict is not required — a CLEAN three-way auto-merge can drop or revive a comment line
with no marker and no resolution, so nobody reviews it. Review scales to 8. Only a census
scales to 80.

A merge that resolves one of those wrongly **re-enables a commented-out `.c`**. That is a
partial cohab flip — the exact failure that froze the guest on 2026-09-19, where 58 live C++
symbols were silently captured, the taskbar hung inside `OnCreate`, `ProcessStartupItems` never
ran, and the conformance sweep launched **0 of 91** tests. **Smoke passed on all three arches
while the guest was dead**, because the freeze is after the `[WIN32K] shell ready` marker.

Arriving via a merge it would be worse: git is the author, nobody reviewed it as a flip, and
there is no diagnostic.

**DONE — `tools/cohab_census.py` (native since 2026-12-08: `tools/codegen cohab-census --write`; the lint is `cohab_census`), wired into `vibeos-cli check`** (`1e222cecc52`). 2,067
entries in `tools/cohab-census.txt`. It is a **differ, not a classifier**: the pattern
deliberately also matches prose naming a source file, because stable prose is stable in the
snapshot, so a false positive costs one baseline line while a false negative costs a frozen
guest. Line numbers are not part of the key — a merge shifts every line. After a DELIBERATE
flip, re-run `--write` in the same commit, so the snapshot always records a decision someone
made on purpose. `tools/test_cohab_census.py` asserts it FIRES on the 2026-09-19 shape,
because a gate nobody has watched trip is not a gate.

Related, from the shell32 lane the same night: a stale `ORPHAN-BY-DESIGN:` banner switches
**four** checks off — `scan_extern_arity`, `scan_cc_mismatch`, `scan_silent_failures` and
`verify_lost_exports` all skip a file on sight of the token. If a merge wires a module, that
banner must come off in the same commit or four scanners go quiet on live code.

---

## Provenance: a per-FILE watermark

The unit is the file, not the commit, because the question worth answering is *"is our Rust
reconciled with the current C?"* — and that is per-file.

```json
"ntoskrnl/lpc/reply.c": {
  "upstream": "<sha>",
  "rust": "sdk/lib/rust/lpc-rust/src/reply.rs",
  "reviewed": "2026-09-20"
}
```

One structure, three jobs:

- **Burndown** — count of translated files whose watermark ≠ upstream HEAD. One number, it
  goes to zero, and a scanner can gate it.
- **Review queue** — `git log <watermark>..upstream/master -- <file.c>`, exact and
  re-derivable by anyone, never a typed table. (A typed table is a claim whose age the next
  reader cannot see; `recyclebin-rust`'s Cargo.toml note said "PARKED at 25 errors" and it was
  at 204.)
- **Provenance** — the watermark, plus an `Upstream-Commit: <sha>` trailer on every backport
  commit so `git log --grep` finds them forever.

The big merge sets **every** watermark at once. That is most of why it is worth doing as one
merge rather than a trickle.

---

## Phases

| # | what | why in this order |
|---|---|---|
| **0** | Real cohab registry — **DONE** | `tools/cohab-registry.json`, 1,091 TUs, regenerate with `tools/gen_cohab_registry.py`. Killed the 668. |
| **1** | Comment-out census gate — **DONE** | `tools/cohab_census.py` in `vibeos-cli check`. Nothing else was safe without it. |
| **~~2~~** | ~~Merge `modules/rostests` alone~~ — **RETIRED** | Measured, and it is not the low-risk pipeline proof it looked like. It contributes **1** content conflict, so it proves almost nothing, while upstream's **+172,839 / −45,575 lines** across 461 files there make it a large merge in its own right. And our side is not incidental: 20 commits over 41 files, including the kmtest `-fasync-exceptions` fix and the i386 native-SEH validation — kmtest is our conformance oracle, so a `checkout upstream -- modules/rostests` would silently discard the harness fixes that make the sweep trustworthy. Doing it separately also pays the ~37/day conflict drift twice. Folded into 3. |
| **3** | Full merge — **DONE** (`28a26f3b664` + `842b5458588`) | 302 conflicts, not 281: the drift was real. Partitioned by disk existence — 129 modify/delete by policy, 65 vendored by MEASURED VERSION (which split both ways), 73 build files, 30 sources. Then twenty rounds to make it build. Full record in `upstream-sync-merge-decisions.md`. |
| **4** | Burn down the review queue: refreshed C diff vs our Rust — **LIVE, this is the lane now** | 194 files, listed and ranked in `upstream-sync-phase4-review-queue.md`. Headline: upstream IMPLEMENTED job objects (`ps/job.c` +2198/−536) — which is why `PspCloseJob` was missing from `ps-rust` entirely — and built a whole AHCI/SATA stack we have zero coverage of. The B1 set (63 files we DELETED) still cannot be reached by any merge and remains hand-review only. |
| **5** | `vibeos-cli upstream-sync` — fetch, merge, report the new queue | The owner's ruling: this stays an ONGOING AGENT LANE, not deterministic automation. Don't overinvest in tooling for it. |

**Phase 4 does not depend on phase 3, and the most valuable part of it cannot.** The 63 B1
files are C we *deleted*, not flipped. A merge refreshes dead C we don't compile; it can
never reach code we removed. Those fixes arrive only by someone reading the upstream diff
against our Rust. That is where the first confirmed bug came from
(`4d7ef310adf`), and it is the highest-value output of this lane — above the merge itself.

---

## Rules that apply with extra force here

- **`git merge` only. NEVER `reset --hard`, never force-update `master`.** A `reset --hard` to
  a stale `origin/master` once rewound mainline by ~81 commits to the 2024 fork. A
  `reference-transaction` hook blocks non-fast-forward `master` updates.
- **Never delete a translated `.rs`, never revert Rust to C, never hide a translation from the
  build** to make a merge resolve cleanly. A broken Rust translation, integrated and failing,
  is the correct state. These outrank the smoke-test imperative.
- **`./vibeos-cli land`** — the merge queue. Do not hand-roll gate-then-push. A docs-only batch
  now skips the gate entirely (`tools/docs_only.py`), so documentation lands in seconds.
- **Never broad-kill QEMUs** (`pkill -f qemu` kills your own process tree). Use
  `./vibeos-cli kill`.
- **Path discipline**: resolve `$W=/home/curi/Projects/os-playground/vibeos-upstream-sync` once
  and prefix every path. An absolute path to the main checkout writes to the main checkout.
- **First thing you will hit in this fresh worktree:** `vibeos-cli check` reports
  `verify_signatures SCANNER_ERROR — scanner did not complete`. That is correct, not broken.
  It needs generated headers from **this** worktree and refuses to borrow a sibling's, because
  a verdict that depends on which siblings happen to exist is not a gate (it once moved a
  mismatch count 987 -> 9 with no source change). Fix: `./vibeos-cli build --arch i386`. The
  `land` preflight classifies it as SCANNER_ERROR and warns rather than blocking, so it will
  not wedge a landing.
- The 810 not-in-our-tree files are `modify/delete` conflicts and **each needs a reason, not a
  default**. Keep them out of any automated pass.

## Open questions — ANSWERED by the owner, 2026-09-20

1. **The absent files (956, not 810)** — "we did delete some code, we should eyeball them and
   see if they move." Done: 606 new upstream / 63 deleted-because-translated (**the eyeball
   list**) / 247 deliberate prunes / 40 renames. Full bucketing in
   `upstream-sync-absent-files.md`. One trap found: two `libwine` files look like deletes but
   are a MOVE (`c474d932eb7` → `sdk/lib/libwine/`), so a blanket "stay deleted" would orphan
   upstream's future changes to them.
2. **How much do we want?** — "prefer to KEEP THINGS INCLUDED unless it was deleted; if the
   code was already translated to Rust then figure out what the change was and port to Rust."
   So bucket A is a near-automatic accept, and B1 routes to Rust review rather than to a merge.
3. **Unattended weekly sync?** — "unattended doesn't mean blindly merging, we will always need
   an AI agent to do the work in the sync, so it would be an ongoing lane. we shouldn't
   overinvest in deterministic tooling." Phase 5 is therefore a lane, not a cron job, and the
   deterministic surface stays deliberately thin — the census gate is the one piece that has
   to be mechanical, because it guards a failure smoke cannot see.

**Still needing the owner:** `boot/freeldr/freeldr/rosload.cmake` is marked ASK-OWNER in
`upstream-sync-build-conflicts.md` (upstream adds `ntoskrnl/ke/config.c` to `ROSLOAD_SOURCE`,
and `ntldr/advopts.c` is new code extracted from two already-flipped files).
