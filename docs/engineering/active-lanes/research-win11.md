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

## RESUME HERE (2026-12-04, early morning)

**State:** landed overnight: the artifact store's fixed costs (`bce54d038e8` batch 245,
`6326616a9f7` batch 247: preflight 30-53 s -> 0.8 s, per-worktree discovery cache, six more
store-eligible bodies). In this branch, submitted: named-pipe attributes, below.

**Named-pipe attributes** (npfs-rust fsctrl.rs `NpGetPipeAttribute`, strucsup.rs `NpCreateCcb`;
kernel32 win7_misc.rs): each pipe instance records its creating process id and session, and
`FSCTL_PIPE_GET_PIPE_ATTRIBUTE` answers "ServerProcessId"/"ServerSessionId" in every state.
`GetNamedPipeServerProcessId` (was ERROR_NOT_SUPPORTED), `GetNamedPipeServerSessionId` and
`GetNamedPipeClientSessionId` (were `-version=0x600+` stubs, which our NT5.2 kernel32 never
exports) are real. hostapps `pipeattr` is byte-identical to `pipeattr.win11.txt` (winref
`20261204-013638-cEKh44`; guest `20261204-035441-xbxRJD`).

**Store:** the fixed costs are done. Registry-crate bodies are blocked on running build
scripts and proc macros in the sandbox (a trust-model decision, immutable-build-artifacts.md
"Still owed"), not on fetching crates offline, so they are parked pending control-plane.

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

**Next, in order:**
0. The amd64 in-page 0x1E (registry): an overnight soak gave 180/180 clean. If it is worth more,
   soak with the hostapps payload, where it was seen.
1. arm64 ZwAllocateVirtualMemory's thread order: re-measured 2026-12-04, now master's normal
   order, 579 against the 570 floor (roadmap entry). Closed unless the floor is hit.
2. The cdfs/fastfat DBCS macro fixes (`40fa51121f5`): the data imports are verified by
   disassembly (roadmap entry); a run-time test needs a way to boot on OEMCP 932, which
   payloads cannot set yet (owed: a payload hive `.inf`).

**Scratch worktree:** `../vibeos-spbase` (detached, holds nothing unique). Leave it for
control-plane's prune.
