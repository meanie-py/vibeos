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

## RESUME HERE (2026-11-29)

**State:** everything through 2026-11-22 is landed (`6f395eed157`, `4804d979d88`,
`2ea58ab9976`, `b895e8fddbf`, `09657ac1b49`, `d1233231e29` HANDLE_LIST).

**winref was down from 2026-11-22 to 2026-11-29:** the autologon password expired 42 days
after install, so every run hung at the logon screen. The three "timeouts under load" on
2026-11-22 were this. Fixed in setup/maint and the base reinstalled; see winref.md's table.

**HANDLE_LIST design** (kernel32 proc_create.rs, ps-rust query.rs, ob-rust inherit_list.rs):
kernel32 enforces Windows' ERROR_INVALID_PARAMETER cases and stages the list on the creating
thread through a private NtSetInformationThread class (`0x56420001`, defined in both
crates). ob-rust resolves the list to parent handle-table entries, and ObpDuplicateHandleCallback
inherits only those. The hostapps `inhlist` probe grades it against `inhlist.win11.txt`.

**Next, in order:**
0. `inhlist` now has an identity column (`same=`: the events are named and the child reads
   each handle's object name). Ours, hostapps `20261128-205651-GDYHGp`: under `list {A}` only
   A is same=1; B and C read open but same=0 (the child's own handles). Owed: the Windows
   column from the reinstalled base, then commit `inhlist.win11.txt` and land.
1. `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS` is still accepted and ignored (proc_create.rs
   comment). It needs CreateProcessInternalW to stop assuming NtCurrentProcess as the parent,
   and inherit_list.rs only filters inheritance from the creating process.
2. The amd64 in-page 0x1E (registry): an overnight soak gave 180/180 clean. If it is worth more,
   soak with the hostapps payload, where it was seen.
3. Registry open question: arm64 ZwAllocateVirtualMemory's thread order (benign).
4. Audit leftovers (roadmap fastfat/cdfs entry): the cdfs FsRtlIsLeadDbcsCharacter stand-in and
   SBCS-only RtlOemStringToCountedUnicodeSize, which matter only on DBCS OEM code pages.

**Scratch worktree:** `../vibeos-spbase` (detached, holds nothing unique). Leave it for
control-plane's prune.
