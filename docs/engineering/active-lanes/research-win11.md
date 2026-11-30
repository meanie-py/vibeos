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

## RESUME HERE (2026-11-29, evening)

**State:** everything is landed or in this branch's last merge. Landed this weekend:
`3a084207574` (PARENT_PROCESS, ppid probe, never-expiring winref password), `5f0d58e21d3`
(`winref install` refuses a busy host), `1cb50e1c7e8` (cdfs/fastfat DBCS macros). NOT yet
landed: PARENT_PROCESS combined with HANDLE_LIST plus the three Windows columns (fsaudit-2
`edaf6eb1256` and this docs commit), sent to the integrator after the fleet parked at batch
239, so it is held as next weekend's first batch unless control-plane said otherwise. First
thing next session: `./vibeos-cli land-status --tip <fsaudit-2 tip>`, and resend if NOT LANDED.

**winref is up again** (down 2026-11-22..29: the autologon password expired). The base was
reinstalled on a quiet host; a reinstall at load ~25 came out broken. winref.md has the record.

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
1. Registry open question: arm64 ZwAllocateVirtualMemory's thread order (benign).
2. The cdfs/fastfat DBCS macro fixes (`1cb50e1c7e8`) are untested on a DBCS code page.

**Scratch worktree:** `../vibeos-spbase` (detached, holds nothing unique). Leave it for
control-plane's prune.
