# research / win11-flip: behave like Windows 11

Worktree `vibeos-research`. Lane owner: the `research` session. The queues this lane works
from live in the docs below; this file holds only the lane's state.

- [../version-flip-audit.md](../version-flip-audit.md): the NT 5.2 -> 10.0 flip. **Closed
  2026-10-31.** The flip (NT 10.0 build 22631, Win8 handle biasing, kmtest floors re-seeded)
  landed as master `558865d4c44`, gate `20261031-231411-lh1fopt3`.
- [../modern-windows-compat-roadmap.md](../modern-windows-compat-roadmap.md): the API
  surface that is left. Its hostapps bullet holds the "Still owed" list.
- [../winref.md](../winref.md): the Windows 11 reference VM. Every contract on this lane is
  measured there first, and the probe and its Windows output are committed beside the code.

## RESUME HERE (2026-12-04, midday)

**State:** landed: the artifact store's fixed costs (batches 245, 247), named-pipe attributes
(batch 250). In this branch, submitted: `IsWow64Process2` / `ProcessMachineTypeInfo` and the
adns `writev` fix, below.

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

**Current item: retire adns for a Rust resolver in dnsapi** (user decision 2026-12-04, via
control-plane). Plan, clean-room record and its own RESUME HERE:
[../dns-resolver-plan.md](../dns-resolver-plan.md). The parser, the policy and the difftest
against shipped adns 1.0 are written and green in `~/vibeos-rust-staging/{dns-wire,
dns-wire-difftest,dnsapi-resolver}`; the cutover into dnsapi is next.

**Next, after it:**
0. The amd64 in-page 0x1E (registry): closed as not reproducing. 180/180 overnight without a
   payload, then 8/8 with hostapps, where it was seen (`20261204-065528-pRH1Z8`). Reopen only on
   a new sighting.
1. arm64 ZwAllocateVirtualMemory's thread order: re-measured 2026-12-04, now master's normal
   order, 579 against the 570 floor (roadmap entry). Closed unless the floor is hit.
2. DBCS: payloads can now set registry values (`hive_inf`, agent-reference.md), and
   `dbcs932` boots on ACP/OEMCP 932. Its first run (`20261204-161232-2lahTM`) found that
   the kernel RTL's string conversions are single-byte only, which breaks FAT short names
   on 932. FIXED in rtl-strings the same day; `dbcs932` PASSes on amd64
   (`20261204-170837-dPW8ME`). Owed: i386/arm64 runs of `dbcs932`.
3. Then modern-windows-compat-roadmap's "Still owed" list.

**Scratch worktree:** `../vibeos-spbase` (detached, holds nothing unique). Leave it for
control-plane's prune.
