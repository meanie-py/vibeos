# research / win11-flip: behave like Windows 11

Worktree `vibeos-research`. Lane owner: the `research` session. The queues this lane works
from live in the docs below; this file holds only the lane's state.

- [../version-flip-audit.md](../archive/version-flip-audit.md): the NT 5.2 -> 10.0 flip. **Closed
  2026-10-31.** The flip (NT 10.0 build 22631, Win8 handle biasing, kmtest floors re-seeded)
  landed as master `558865d4c44`, gate `20261031-231411-lh1fopt3`.
- [../modern-windows-compat-roadmap.md](../modern-windows-compat-roadmap.md): the API
  surface that is left. Its hostapps bullet holds the "Still owed" list.
- [../winref.md](../winref.md): the Windows 11 reference VM. Every contract on this lane is
  measured there first, and the probe and its Windows output are committed beside the code.

## RESUME HERE (2026-12-08)

**DirectX pile done on the porting axis.** Submitted `merge fsaudit-2 @ acd07341d6b`: the six
DirectMusic siblings (dmband, dmcompos, dmime, dmloader, dmscript, dmstyle) flipped to Rust,
each with a modrun suite green on all three arches (amd64 `20261208-060601-qSAMUO`, i386
`20261208-072918-GTmlUr`, arm64 `20261208-081228-IkYNuT`). The branch also carries the
dmusic MIDI-port grade (`041bbdd89ac`/`64460807dbd`, planned for integrator batch 288).
Owed: confirm both land with `land-status`. Lane spend: about $2.62 on Haiku in total.
- Left alone on purpose (the `logic` case sees them; a fix means changing the suite too):
  dmime tempo SetParam's out-of-order insert, wave Load's `hr = f() != S_OK` parenthesis bug,
  graph InsertTool's partial duplicate check, GetGlobalParam ignoring dwSize, and the seq
  item/array leaks. dmusic `stream_read` treats a partial read as success (C, shared).
- Owed tooling: `logical_not.py` rewrites only `!(E) != 0`; the dmime `!list_empty(..) != 0`
  shape reached the tree and only `scan_bitwise_not_bool` (check) caught it. The resolve
  half is DONE (lint-rs, 2026-12-11): a `#[no_mangle]` body donates an extern only to a module
  that links its crate (`prelude_resolve.linked_libraries` x `crate_libraries`), so dmime's
  `RtlUshortByteSwap` (byteswap) and msxml3's `RtlUlongByteSwap` now stay unresolved for the
  substrate to settle per arch.
- Still owed, low priority: widl --depfile for add_idl_headers/add_typelib; Win8Surface
  writable volume; three open GUI bugs; NxDomain-behind-alias.

## RESUME HERE (2026-12-06, parked for the weekly limit)

**DirectX pile:** branch `fsaudit-2`. dmusic, dplayx and d3drm are Rust on master (276c,
279, 282), all modrun-graded on 3 arches. Spend so far: $1.61 on Haiku.
- **Unsent tip `041bbdd89ac`:** dmusic MIDI-port grading, plus the MIDI port's Release now
  leaves dm's port list (a real C use-after-free). Owed: one green dmusic modrun on 3 arches
  after the probe's CLSID-zeroing fix, then `check` and `check-tooling`, then
  `merge fsaudit-2 @ <sha>` to the integrator. That re-grade was mid-flight at park; its dirs
  are the newest `*-smoke-*` runs for this worktree after 20261206-103635.
- **Next: the six siblings** (dmime, dmstyle, dmloader, dmcompos, dmband, dmscript).
  Untracked scaffolds only, nothing paid. Their workspace members are a local, uncommitted
  Cargo.toml edit. Order: profile_derive, then sealed translate (Haiku, <=$15 per request),
  crate-repair, flip and oracle, modrun.

## RESUME HERE (2026-12-04, evening)

**State:** landed today: named-pipe attributes (250), `IsWow64Process2` and the adns `writev`
fix (256), and batch 260: the dnsapi Rust resolver (adns retired), payload `hive_inf` +
`dbcs932`, and DBCS string sizing in rtl-strings. Submitted: the arm64 `hive_inf` fix +
dnsapi's zeroed TCP buffer (261), and the four cells' stale adns rc includes. Owed after
batch 262 lands: mark the roadmap's "system RNG is not cryptographic" entry FIXED, citing
conformance's 0cf7675ff68.

**Machine type** (kernel32 win8_misc.rs): `IsWow64Process2` (was a `-version=0xA00+` stub)
and `GetProcessInformation(ProcessMachineTypeInfo)` (was ERROR_NOT_SUPPORTED), from
ProcessWow64Information and RtlGetNativeSystemInformation. hostapps `w11mach`, built 64-bit
and 32-bit, is byte-identical to `w11mach.win11.txt` in both, the WoW64 half included
(winref `20261204-064913-EjREeb`; guest `20261204-121805-od4AUe`).

**Named-pipe attributes** (npfs-rust fsctrl.rs `NpGetPipeAttribute`, strucsup.rs `NpCreateCcb`;
kernel32 win7_misc.rs): each pipe instance records its creating process id and session, and
`FSCTL_PIPE_GET_PIPE_ATTRIBUTE` answers "ServerProcessId"/"ServerSessionId" in every state.
`GetNamedPipeServerProcessId` (was ERROR_NOT_SUPPORTED), `GetNamedPipeServerSessionId` and
`GetNamedPipeClientSessionId` (were `-version=0x600+` stubs, which our NT5.2 kernel32 never
exports) are real. hostapps `pipeattr` is byte-identical to `pipeattr.win11.txt` (winref
`20261204-013638-cEKh44`; guest `20261204-035441-xbxRJD`).

**Store:** the fixed costs are done. Registry-crate bodies are blocked on running build
scripts and proc macros in the sandbox (a trust-model decision, immutable-build-artifacts.md
"Still owed"). The user said no to that sandbox for now (2026-12-04), so it stays parked.

**HANDLE_LIST design** (kernel32 proc_create.rs, ps-rust query.rs, ob-rust inherit_list.rs):
kernel32 checks bInheritHandles and stages `[parent, handles...]` on the creating thread
through a private NtSetInformationThread class (`0x56420001`, defined in both crates). ob-rust
references the parent (PROCESS_CREATE_PROCESS), resolves the handles in ITS table, refuses
invalid / non-inheritable / repeated ones with STATUS_INVALID_PARAMETER, and
ObpDuplicateHandleCallback inherits only those when ObInitProcess inherits from that parent.

**Graded against Windows 11** (winref `20261129-192654-onGnqL`): `inhlist` and `ppid` match on
every `same=` (identity) value and every error code (hostapps `20261129-195501-gKGqRe`). Only
`open=` differs, where our and Windows' allocators reuse a value for an unrelated handle.
`uilang.win11.txt` is upstream-sync's (its root cause is in their RESUME HERE).

**adns is retired** (user decision 2026-12-04): dnsapi resolves through `dns-wire` in Rust.
Plan, clean-room record and the remaining owed items (NXDOMAIN/NODATA on a networked winref,
AAAA if ever): [../dns-resolver-plan.md](dns-resolver-plan.md).

**Next, after it:**
0. The amd64 in-page 0x1E (registry): closed as not reproducing. 180/180 overnight without a
   payload, then 8/8 with hostapps, where it was seen (`20261204-065528-pRH1Z8`). Reopen only on
   a new sighting.
1. arm64 ZwAllocateVirtualMemory's thread order: re-measured 2026-12-04, now master's normal
   order, 579 against the 570 floor (roadmap entry). Closed unless the floor is hit.
2. DBCS: DONE. `dbcs932` (ACP/OEMCP 932 through `hive_inf`) PASSes on all three arches
   (amd64 `20261204-170837-dPW8ME`, i386 `20261204-182237-bmyIG4`, arm64
   `20261204-195054-l72KLA`).
3. Then modern-windows-compat-roadmap's "Still owed" list.

**Scratch worktree:** `../vibeos-spbase` (detached, holds nothing unique). Leave it for
control-plane's prune.
