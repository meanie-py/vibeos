# Chrome sandbox quest

> **Status 2026-12-20:** steps 1-13 are fixed and Run S rendered a page (2026-12-04). Mandatory
> integrity with no-write-up landed since (`f8c5d9240a7`).
>
> **Owner:** graviton-spike (its plan's RESUME HERE, item 1).
>
> **Next:** Run S with `--repeat` and `--tripwire OBDENY=1`, to show it stays green and to catch
> the one-off `CHECK(CreateAlternateDesktop)`.
>
> **Done when:** Run S is green across repeats, then renders a page over the network.

The contract, the mechanism and the oracles are in
[modern-windows-compat-roadmap.md](../modern-windows-compat-roadmap.md), "The sandbox". This
file tracks the walk: each step is the first thing that stopped the sandboxed browser,
how it was found, and what was done.

## How to take the next step

The Chrome payload's **Run S** (`tools/payloads/chrome/commands.txt`) is Run M with the
sandbox on. Every boot of `./vibeos-cli smoke --arch amd64 --payload chrome` runs it and
then `catfile` (Chrome's log) and `dumpinfo` (the Crashpad report). Read, in order:

1. `exit chrome ... chrome_s.log code=` — `0x80000003` is a CHECK or `ImmediateCrash`.
2. The log's last `FATAL`. A sandbox launch failure prints a `ResultCode` number; decode it
   in Chromium's `sandbox/win/src/sandbox_types.h` (explicit `= N` values).
3. No FATAL: `dumpinfo`'s `exception ... addr=chrome.exe+0x...`. Chrome's sandbox lives in
   chrome.exe; disassemble the local copy around that address
   (`x86_64-w64-mingw32-objdump -d --start-address=...`) and read the strings the failing
   branch passes. Code `0x0517a7ed` is Crashpad's dump-without-crashing, not the crash.
4. No dump at all, and children keep respawning: grep the serial log for `[PS] exit:` and
   `[PS] kill:`. The kernel prints every process that exits with a failure status and every
   cross-process kill, with the image and pid. A status in 7006-7014 is the sandbox
   terminating ITSELF (`TerminationCodes` in `sandbox_types.h`); find the
   `movl $0x1b.., %edx` before `TerminateProcess` in chrome.exe to see which check failed.

Probes beside it pin each step down on its own: `acgprobe`, `tokprobe`.

## Steps

1. **ACG** (fixed 2026-11-22). The browser turns on `ProhibitDynamicCode` +
   `AllowThreadOptOut` for itself at start and CHECKs it (`process_mitigations.cc:88`,
   Policy 2). Now enforced in MM with a same-thread opt-out (ps-rust `mitigation.rs`);
   `acgprobe` checks what it must and must not block.
2. **`kernelbase.dll!AppContainerRegisterSid`** (fixed 2026-11-22). An int3 at
   chrome.exe+0xad800: `GetProcAddress(GetModuleHandle(L"kernelbase.dll"),
   "AppContainerRegisterSid")` CHECKed non-null. The export now exists and refuses
   (`HRESULT_FROM_WIN32(ERROR_NOT_SUPPORTED)`: no lowbox tokens), which the caller treats
   as "no AppContainer". kernelbase was not loaded at all, so kernel32 now loads it into
   every Win32 process, by full path from its own directory (a WoW64 process's 64-bit
   kernel32 otherwise found the 32-bit one in syswow64).
3. **Restricted token: handle access** (fixed 2026-11-22). The browser now starts its
   Network Service process; the GPU process (software, even with `--disable-gpu`) failed
   to launch three times with ResultCode 49, `SBOX_ERROR_CANNOT_CREATE_RESTRICTED_TOKEN`.
   `tokprobe`: every `CreateRestrictedToken` shape succeeded, but the new handle could not
   be queried or duplicated. NtFilterToken (and NtDuplicateToken) passed a null
   `OBJECT_HANDLE_INFORMATION` where the C passes a stack struct, so the handle had access
   0. Fixed; lint rule `scan_null_out_param`.
4. **Integrity levels** (fixed 2026-11-28; labels NOT ENFORCED). Still ResultCode 49:
   `tokprobe` showed `TokenIntegrityLevel` query/set and `TokenLogonSid` returning
   ERROR_INVALID_PARAMETER; our TOKEN had no label at all. Now every token carries one as a
   `SE_GROUP_INTEGRITY` entry of its groups (se-rust `integrity.rs`, added by
   `SepCreateToken` when the creator gave none): System for SYSTEM, Untrusted for anonymous,
   High for Administrators (UAC off: no split token), Medium otherwise. Query scans for it;
   set rewrites it in place, raising needs SeTcbPrivilege. `TokenLogonSid` returns the
   `SE_GROUP_LOGON_ID` group, ERROR_NOT_FOUND when there is none (the kernel's SYSTEM token,
   which is what the payload runs as). **No-write-up is enforced since 2026-12-05**
   (se-rust `integrity.rs`, applied around the DACL check in `SepAccessCheckWorker`): a token
   below the object's level is refused a withheld right it asks for, and loses it from a
   MAXIMUM_ALLOWED grant. An unlabelled object is Medium/no-write-up; a token below Medium
   labels what it creates with its own level; `LABEL_SECURITY_INFORMATION` sets/reads just the
   label ACE of the SACL on WRITE_OWNER/READ_CONTROL (kernel, ntmarta and advapi32 all had to
   carry the bit: each dropped it on its own), and raising a label above your own level needs
   SeRelabelPrivilege. `ilprobe` checks every rule. Not modelled: a process's or thread's own
   label (Windows labels them with their token's level; ours read as Medium).
5. **`GetProcessMitigationPolicy(ProcessMitigationOptionsMask)`** (fixed 2026-11-28). With step 4 the GPU process launches; the browser then dies on an int3 at
   chrome.exe+0x7637f, a CHECK that this query succeeds (16 bytes, Win10 shape). It is
   documented (the supported `PROCESS_CREATION_MITIGATION_POLICY_*` bits); kernel32 refused
   it. CreateProcess accepts `PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY` but applies none of
   it, so the mask is empty. `acgprobe` checks it.
6. **Interception thunks** (fixed 2026-11-29). The GPU process failed with ResultCode 40,
   `SBOX_ERROR_CANNOT_SETUP_INTERCEPTION_THUNK`, then 18 (`SBOX_ERROR_CREATE_PROCESS`),
   then `FATAL: GPU process isn't usable` (run 20261128-225140-cHlhAG). The broker patches
   ntdll's Nt* stubs in the suspended child (`service_resolver_64.cc`): it reads 32 bytes,
   requires `4C 8B D1 B8 <id> 0F 05 C3` and overwrites the first 16 with a jump. Ours were
   `mov eax,id; mov r10,rcx` (`49 89 CA`), packed 11 bytes apart. `syscalls.inc` now emits
   Windows' bytes in 32-byte slots (amd64 ntdll and win32u). arm64 has its own expected shape
   (`svc #id; ret; 8 zero bytes`); ours differs, owed when Chrome runs there.
   Getting this far also exposed a kernel pool overrun in token filtering (registry,
   BUGCHECK 0x19, fixed `7a2aade8e5d`).
7. **Strict handle checks** (fixed 2026-11-29). The GPU process now launched and died on
   its own CHECK (`process_mitigations.cc:88`, message recovered from the stack in its
   Crashpad dump): `SetProcessMitigationPolicy` Policy 3 refused. Implemented and enforced:
   flags in `EPROCESS.Spare0[0]`; a user-mode reference to a handle the process does not
   have, and `NtClose` of one, raise STATUS_INVALID_HANDLE. That needed amd64's
   `KeRaiseUserException` (a stub) and ntdll's `KiRaiseUserExceptionDispatcher` (a bare
   `int3`), both now real. `acgprobe` checks the raise.
8. **Unenforced mitigations** (2026-11-29). Next CHECK: Policy 8 (signature,
   MicrosoftSignedOnly), which has no meaning here. Per the roadmap's bring-up rule every
   policy we do not enforce is now ACCEPTED, logged `[PS] ... NOT ENFORCED`, kept as a
   per-process bit and reported off by a query. Enforced: ACG (step 1), strict handles.
9. **winmm `timeGetTime` divide by zero** (fixed 2026-11-29). The browser died on
   STATUS_INTEGER_DIVIDE_BY_ZERO: `timeGetTime` tested the QPC frequency and divided by a
   second read that another thread's `timeEndPeriod` had zeroed. Refcounted periods, one read.
10. **Renderer launch loop: the apphelp PEB write** (fixed 2026-11-29). Run S hung while
    the browser created and killed renderer targets thousands of times (exit code 1, 6000+
    thread exits per run, no log line). A same-image NtTerminateProcess report put the
    killer in chrome.exe's `SpawnTarget` failure exit; the ResultCode, read from the
    broker's r12 at TerminateProcess, was 72, `SBOX_ERROR_DISABLING_APPHELP`: it zeroes the
    suspended child's PEB `pShimData` (+0x2d8) with WriteProcessMemory, whose first step,
    NtProtectVirtualMemory, was refused on the PEB's NoChange VAD. MM now applies the
    secured-VAD rules there, as Windows does. `jobprobe` repeats the broker's job and PEB
    steps. (Both diagnostics are on branch `graviton-diag-kill`.)
11. **Sandboxed children cannot open their alternate desktop** (fixed 2026-12-04). The browser
    launched renderers and the storage service over and over (flags 0x8040c); each died in
    user32 start-up. Pinned with temporary diagnostics (branch `graviton-diag-kill`, run
    20261129-120903-Y8tAEw): user32's `NtUserProcessConnect` returned 0xC0000017 because
    win32k's `IntResolveDesktop` failed with STATUS_ACCESS_DENIED on
    `Service-0x0-3e7$\sbox_alternate_desktop_0xE40`. Chrome's `window.cc` puts a DENY ACE for
    the RESTRICTED SID on that desktop (WRITE_DAC, WRITE_OWNER, DELETE, CREATEMENU,
    CREATEWINDOW, HOOKCONTROL, JOURNAL*, SWITCHDESKTOP), and `IntResolveDesktop` opened the
    window station and desktop asking for EVERY right, as the C does; Windows asks for
    MAXIMUM_ALLOWED. Fixed there. That exposed a second bug: `SepAccessCheckWorker`'s
    MAXIMUM_ALLOWED path for a restricted token accumulated the restricted pass into the
    normal one (the UNION), so the denied rights would have been granted anyway; it now
    intersects them, as Windows does. Run 20261203-235010-yXQTmr: renderers, utility and GPU
    processes get past user32 and run into chrome.dll. `deskprobe` rebuilds Chrome's objects
    and tokens in one exe. Note that everything here runs as SYSTEM, so
    `CreateWindowStation(NULL)` names the SERVICES' station `Service-0x0-3e7$` (it exists,
    so "create" opens it), which never happens on Windows, where the browser has its own
    logon session.
12. **Sandboxed children CHECK `GlobalMemoryStatusEx`; the browser gives up on the GPU process**
    (fixed 2026-12-04, in two halves). Run 20261203-235010-yXQTmr: the browser ended on
    `FATAL: gpu_data_manager_impl_private.cc:385 GPU process isn't usable` after the GPU process
    exited 0x80000003 twice. The GPU CHECK (`chrome.dll+0x182879b`) and the renderer's
    (`+0x404cb3`) are both `CHECK(GlobalMemoryStatusEx(&ms))` (a 0x40-byte MEMORYSTATUSEX,
    `base::SysInfo::AmountOfPhysicalMemory`). Ours queries `NtCurrentProcess()`
    (ProcessQuotaLimits, ProcessVmCounters), and the pseudo-handle grants
    `EPROCESS.GrantedAccess`. `PspCreateThread` zeroed THAT when the new THREAD's access check
    failed (`Process->GrantedAccess = 0` in the C, a typo for `Thread->`), and a lockdown token
    (restricting SID = NULL) fails it by design, so a sandboxed child's first thread took away
    its own process access. Fixed; `deskprobe`'s restricted children now call
    `GlobalMemoryStatusEx` too.
    That fixed children A and B, but not child C, which is Chrome's real shape: a lockdown
    primary token started by `CreateProcessAsUser`, impersonating the initial token. It
    bisected (run 20261204-015358-NhfGin) to the pseudo-handle alone: a duplicate of it and a
    real `OpenProcess` handle both worked, with or without `RevertToSelf`. The
    duplicate looked fine only because `ObpAddImpliedAccess` adds the limited rights back.
    `PspSetPrimaryToken`'s fallback self-access (when the token is denied its own process)
    predates NT6 and lacked `PROCESS_QUERY_LIMITED_INFORMATION`, which every limited
    query class needs; `PspCreateProcess`'s copy had it. One shared
    `PSP_PROCESS_SELF_ACCESS` now (ps-rust `security.rs`). The GPU process and renderers
    then stopped crashing; the utility and renderer CHECKs above were the same failure.
    Beside it, FIXED 2026-12-04 (batch 261, `243e58860c2`): `deskprobe`'s `CreateDesktop`
    in the services' station was refused by the
    object manager (`ObOpenObjectByName` -> 0xC0000022, access 0xE0003, with no win32k parse or
    map failure; run 20261204-002110-C5IUgu), though Chrome's own `CreateAlternateDesktop`
    succeeds in the same boots. Once, in run 20261203-232830-MGcJrX, it did not: the browser
    died at start-up on `CHECK(CreateAlternateDesktop(kAlternateWinstation) == SBOX_ALL_OK)`
    (`chrome.dll+0x3759bbd`). Evidence: `~/vibeos-graviton-artifacts/20261204-chrome-sandbox-runs/`.
13. **Renderers kill themselves with `SBOX_FATAL_CLOSEHANDLES`** (fixed 2026-12-04). With
    step 12 fixed, Run S hung instead: a renderer started every ~8 s and vanished with no dump
    and no log line. The new `[PS] exit:` trace (run 20261204-030027-bdC946) gave status
    0x1b62 = 7010 for each, from no killer. In chrome.exe, `TargetServicesBase::LowerToken`
    (`+0x2a215b`) sends it when `HandleCloserAgent::CloseHandles` returns false. That lists
    the process's own handles with `NtQueryInformationProcess(ProcessHandleTable)` (class 58,
    Windows 8.1), and ReactOS's info-class table ends before 58. Implemented in ps-rust
    `handle_table.rs` (ob-rust exports `ObReferenceProcessHandleTable`, NTAPI in the C).
    **Run S then passed** (run 20261204-040529-Vv1CeP): the sandboxed browser dumped
    `hello.html`'s DOM with its script's output (`js ran: 42`) and exited 0. This is the first
    sandboxed page render.

Running the payload: use the network (no `--no-net`). Without it the sweep can deadlock
after a Chrome hang (registry: "dhcpcsvc ApiCriticalSection deadlock").

Also seen, not yet a blocker: `windows_version.cc: Unsupported version: 42.4.17`.
