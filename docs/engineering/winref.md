# winref: real Windows 11 as the conformance oracle

ReactOS's rostests encode what someone believed Server 2003 did. For the Windows 10/11
surface (`modern-windows-compat-roadmap.md`, Rung 0) the expected result comes from Windows
itself: build a test with our toolchain, run it on a real Windows 11, and grade the vibeos
guest against that. `vibeos-cli winref` (`tests/qemu/cli/winref.py`, guest scripts in
`qemu/winref/`) is the VM; commands are in `tests/qemu/cli/README.md`.

## Shape

- **Host:** the Windows host's QEMU (`C:\Program Files\qemu`), images on `D:\vibeos-winref`.
  No network device: no updates, no account, no drift.
- **Base image:** one unattended install (`autounattend.xml` + first-logon `setup.ps1`):
  test signing on, Windows Update off, autologon as `winref`, and an elevated logon task
  running `C:\winref\boot.ps1`.
- **Run:** a qcow2 overlay of the base boots with the payload directory as a CD. The
  runner copies it to `C:\winref\payload` (tests write beside their own .exe), runs
  `run.cmd` elevated, relays every line to COM1 (`OUT: ...`), prints `WINREF: exit=<n>`,
  powers off. The overlay is discarded. ~1.5 min on WHPX.
  `winref run` uses WHPX unless `--accel tcg` is given; the other commands use TCG, since
  WHPX dies on this host while Windows installs or restarts after a bugcheck.
- **Memory:** 6 GiB unless `--mem` says otherwise. One reference VM runs at a time on the host, and
  it waits until Windows has 10 GiB left to commit besides it, so that the lanes' VMs go on. `VIBEOS_WINREF_LEAVE_GIB=4` asks for
  less on purpose; the log says so.
- **Maintenance:** `winref maint <script.ps1>` boots the base itself with the script as a
  payload; `--keys` types it into Win+R over QMP when the runner itself is broken.
  Snapshot first. `post-install` is the pristine result of the install.
- **Evidence:** `winref logs` reads `C:\Windows\Panther\UnattendGC\setupact.log`, the
  runner task's XML and `C:\winref\` off a stopped disk (7-Zip + `qemu-img dd`; no nbd,
  no admin). Every run keeps a downscaled screenshot timeline in `shots/`.

Reference so far: Windows 11 Pro 26H2, build 26300.9457, from Microsoft's public
multi-edition ISO, unactivated (the generic Pro install key selects the edition).

## What it cost to get here (each is fixed in the tool)

| Symptom | Cause |
|---|---|
| `WHPX: Unexpected VP exit code 4` mid-Setup, after `Ignoring request for interrupt vector 0` (AMD Ryzen 9 7950X3D) | QEMU's WHPX on this host; not the CPU model, USB or irqchip. Install under TCG (~2 h); installed systems run fine on WHPX |
| Setup's account `winref` never became an admin (`0x8007056b`), so FirstLogonCommands never ran | computer name == account name: the group add resolved the MACHINE. Computer is `WINREF-VM` |
| FirstLogonCommands skipped | deprecated `SkipMachineOOBE`/`SkipUserOOBE` (removed) |
| Setup hung forever | `schtasks /create /ru` without `/rp` prompts for a password |
| VM sat at the desktop after setup | `Stop-Computer` from FirstLogonCommands came back as a RESTART; the launcher presses the ACPI power button once the guest prints its finish line |
| Runner never fired | task XML in `System32\Tasks` but unknown to Task Scheduler; setup and maint now verify `Get-ScheduledTask`. Not a battery issue: Windows reports line=Online |
| 20 GB snapshot copy: `ENOMEM` | DrvFS `sendfile`; copies go through Windows `Copy-Item` |
| From 2026-11-22 every run stopped at "Your password has expired and must be changed" and timed out (first blamed on host load) | Windows' default 42-day maximum password age, counted from install. `setup.ps1` and `maint-runner.ps1` now make it never expire. A base already stuck cannot be fixed in place: the change-password form answered over QMP said "Access is denied" (same or new password), `-rtc base=` before the expiry still prompted, and hard-killed boots left NTFS too dirty for an offline SAM edit. **Fixed 2026-11-29, by a reinstall on a quiet host:** a reinstall of the same ISO at load ~25 (5 h under TCG) got through OOBE but the first autologon said "The user name or password is incorrect", and typing the password over QMP logged on into a 0x3B bugcheck (TCG) or straight back to the lock screen (WHPX), so that image was bad, not the accelerator. Its launch argv, OVMF bytes, ISO and unattend were identical to October's; the one difference was user OOBE exiting early (Panther: CloudExperienceHostBroker `Exit [1]`, where October ran events 101-103 and exited `[2]`). The same install at load mean 0.1 (`20261129-180221-tdra9H`) took 84 min, autologon worked and setup.ps1 ran to `done`. Load is the likely cause, not proven. `winref install` now refuses a 5-min load above a third of the CPUs (`--allow-busy` overrides, loudly) and records `host_load_start/max/mean` so the next install can confirm or kill it |

## What the first payload found

kernel32 `sync`/`version` and ntdll `rtl` winetests, built by our toolchain, run green on
Windows 11 only after fixing three things on OUR side, none of them Windows behaviour:

- **59 `sync` failures, error 161:** our build writes `__FILE__` as
  `\modules\rostests\...` (clang + `-ffile-prefix-map` on a Windows target), and object
  names may not contain `\`. The test's MSVC-only guard now covers every ReactOS build.
- **31 `sync` failures in `NtWaitForMultipleObjects`:** the test declared the 4-byte
  `WAIT_TYPE` as `BOOLEAN`; on x64 the kernel read undefined upper bits of r8.
- **14 `version` failures:** the test writes a manifest beside its .exe; the payload CD is
  read-only, so it measured an unmanifested process. The runner now copies payloads.

Each would have failed the same way on vibeos and been filed as an OS bug.

## The reference columns (2026-10-12)

`winref kmtest` and `winref apitest` run the conformance ratchet's own suites on Windows 11:
the guest's binaries from this tree's `build-amd64`, the guest's markers, the guest's parser
(`tools/conformance/parse_*_serial.py`), so a Windows row and a guest row mean the same
thing. Banked with `--write-baseline` under `tools/conformance-baseline/win11-amd64/`, after
two runs agreed. It is a reference, not a floor. `column.txt` sorts every disagreement with
the guest's amd64 floor by what was observed: "Windows clean, guest fails" (look for a guest
bug there first) and "fails on Windows 11 too" (an expectation Windows does not meet, a test
that is timing-sensitive in a VM, or one our toolchain builds differently from its author's).

How each suite gets there:

- **apitest** runs the guest's `apitest-sweep.exe` unchanged. Its lines go to stdout as well
  as DbgPrint (`emit()` in `sweep.c`), because DbgPrint reaches nothing on Windows without
  a kernel debugger. All 64 suites, no quarantine (that list protects the guest). ~5.5 min.
- **kmtest** runs `qemu/winref/kmtest-sweep.ps1`, which prints the guest sweep's markers;
  `kmtest_.exe` now also writes its BEGIN/END/ERROR markers to stdout when it has one.
  The drivers are signed in the VM per run with a throwaway self-signed certificate:
  `testsigning` admits TEST-SIGNED drivers on x64, not unsigned ones. A bugcheck reboots
  Windows and the sweep resumes from `C:\winref\kmtest-progress.txt` (written through to
  disk: the cache dies with the bugcheck), reporting `*** BUGCHECK` from event 1001 against
  the test in flight. If QEMU itself dies, the launcher boots the same overlay again (up to
  10 times); a test the VM is lost under twice without a logged bugcheck is NOT RUN. ~41 min.

A row the harness could not run is NOT RUN, never a result; a run where nothing ran fails.

What the first columns found (Windows 11 26300.9457):

- **Our amd64 headers made every kmtest driver unloadable on Windows.** `xdk/amd64/ke.h`
  declares `KeRaiseIrqlToSynchLevel` as an import, because our UP kernel's SYNCH_LEVEL
  differs from MP's; but Windows x64 has no such export (the WDK inlines it), so
  `kmtest_drv.sys` failed StartService with ERROR_PROC_NOT_FOUND and all 99 rows were
  harness errors. The KeIrql kmtest now resolves it at run time. Any amd64 driver of ours
  that calls it has the same problem on Windows.
- **The apitest column** (two runs, NOT banked): 633 subtests in 64 suites, 443 clean.
  630 rows identical across the runs; three move by count (comctl32 `buttonv6`, ntdll
  `NtQueryInformationProcess`, win32u `NtUserGetThreadState`) and want `assert?` marks
  before a bank, which is the conformance lane's call.
- **C++ tests bring their own `snprintf`.** Windows' msvcrt.dll only has `_snprintf`, and one missing
  import keeps the whole suite from starting. The apitests link their own
  (`modules/rostests/apitests/snprintf.c`), so `atl`, `browseui`, `shell32` and `zipfldr` run there
  since 2026-12-31. `rtl_unittest` still doesn't load (an entry point is missing).
- **A `__try` in an apitest needs native SEH.** With the no-op handlers a test died at the first fault
  it causes on purpose, on Windows and in the guest alike. The two `Handlers` subtests (kernel32 in
  C, shlwapi in C++) cause faults and must carry on; if one of them ends early, look at the compile
  flags in `modules/rostests/apitests/CMakeLists.txt` first.
- **The kmtest column** (two 41-minute runs in parallel, byte-identical tables; banked):
  97 of 99 complete, 59 clean. `ObType` and `RtlRangeList` bugcheck Windows 11 (0x3B, every
  time); the guest runs both. Ten rows are clean on Windows and fail in the guest: MmSection
  14, SeInheritance 14, NpfsFileInfo 19, RtlCaptureContextUM 10, HidPDescription 9,
  FsRtlExpression 8, ExDoubleList 8, ZwMapViewOfSection 6, HalSystemInfo 1, KeDeviceQueue 1.
  Two of those the conformance lane had filed as expected (ExDoubleList "on 64-bit",
  NpfsFileInfo "a checked build"), and Windows x64's free build passes both. Shared with the
  guest, assertion for assertion: RtlStack and RtlStackKM 11 (the lane's owed item 1, filed
  as a stack-walker defect, fails identically on Windows, so it is the test or how our
  toolchain builds it, not our kernel), Example 15 (deliberate), TcpIpConnect 5, ObTypes 2.
  The rest fail only on Windows; KeMutex 517, KeEvent 108, KeApc 92 and ExFastMutex 82
  are probably timing in a VM rather than semantics (not checked).
- WHPX: QEMU dies (`Unexpected VP exit code 4`) while Windows reboots after a bugcheck,
  which is why the relaunch exists.
- **A boot can run the whole payload without a line reaching the host** (2026-12-24, a loaded
  host): neither the console nor QMP had connected, and three finished tests were missing from
  the column. The console now listens for as long as QEMU runs, a boot it never heard from is
  counted as `silent_boots`, and each test's output is saved in `C:\winref\kmtest-results`
  before the test counts as done. A resumed sweep prints it again after a `replay` line, and
  the grader keeps one complete block per test (`one_block_per_test`).

## New tests: graded by Windows first

`winref kmtest --only <Test>...` runs just those tests (and refuses `--write-baseline`: a
subset is not the column). That is the loop for a test written against the new surface:
it must pass on Windows 11 before its result in the guest means anything. The first four
(`ExPool2`, `EtwProvider`, `EtwActivity`, `FeatureConfig`, in
`modules/rostests/kmtests/ntos_ex/ExPool2.c`, for the Rung 0 kernel exports) were wrong
twice before Windows passed them, both times in a way our kernel would have hidden:

- **`ok_eq_hex(Call(...), x)` calls `Call` twice**: `ok_eq_print` passes its value both to
  the comparison and to the format. `EtwUnregister` ran twice on one handle and Windows
  bugchecked (0x139, parameter 3: list-entry corruption); our no-op unregister would have
  passed. Put every call in a variable before an `ok_eq_*`.
- **Documented is not measured.** "Invalid POOL_FLAGS fail the call", but Windows accepts
  `POOL_FLAG_RESERVED2`, and probing the other reserved bits bugchecked it. The test no
  longer touches reserved bits, and `ExAllocatePool2` ignores them as Windows does.
- **Look exports up, never import them** (`MmGetSystemRoutineAddress`): one hard import a
  kernel lacks makes all of `kmtest_drv.sys` unloadable, where a lookup fails one assertion.
  A linked library can bring one in too: from 2026-12-22 `ntoskrnl_vista-rust`'s panic code
  imported `RtlSehRaisePointerFault`, and no test ran on Windows until `kmtest_drv` got a
  definition of its own that looks the kernel's up (`kmtest_drv/pointer_fault.c`). The sign is error 0x7f from `service.c`.

Then in the guest, all four pass with Windows' counts on all three arches.

The rig, hardened by the same runs: the sweep reports a bugcheck's parameters, not just its
code (0x139's first parameter is which check failed), and the base boots with
`recoveryenabled No` / `bootstatuspolicy IgnoreAllFailures` (`setup.ps1`, `maint-runner.ps1`).
Without them, three bugchecks in one run left Windows in Automatic Repair, waiting for a
key press until the run's timeout.

## State on disk (2026-11-29)

`D:\vibeos-winref\` (Windows path; `/mnt/d/vibeos-winref` from WSL):

| Item | What |
|---|---|
| `base.qcow2` + `base-vars.fd` | the live base: installed 2026-11-29 19:25 (`state.json`). setup.ps1 registers the runner task (`known=True`) and makes the password never expire, so no `maint` is needed after an install |
| `snapshots/post-install` | = the current base, as installed |
| `snapshots/post-install-2026-10-11`, `runner-v2..v4` | the October image. Its password has expired, so it cannot log on; kept only because nothing needed the space |
| `logs/<ts>/` | `winref logs` extractions, including the failed 2026-11-29 install's Panther logs |

**Deleted 2026-11-29 (the user approved):** the October live base, replaced by the reinstall,
and the partial `install.qcow2` from the failed load-~25 install.

Unactivated retail Pro (public multi-edition ISO, generic install key): no licence expiry to
plan around, unlike an evaluation image (the ACCOUNT password did expire; see the table above).
A reinstall is `winref install --iso <iso> --force` (84 min under TCG on a quiet host).
Defender exclusions fail on this image (`0x800106ba`, setup.ps1 reports it and carries on).
Last green payload: `winref run` of hostapps `inhlist`, `ppid` and `uilang`, run
`20261129-192654-onGnqL-winref-run-x64` (no keys typed: the runner ran from autologon).

## Owed

- **Banking the columns and wiring them into `conformance`.** The verbs exist and run; the
  conformance lane decides when a column is stable enough to bank (two agreeing runs, as for
  the guest), and whether `vibeos-cli conformance` should print the Windows row beside each
  regression. The winetest sweep (`build --winetest-sweep`) has no Windows column yet.
- **The `win_skip` meter.** Our winetests are a Wine 10.0 sync and already probe the
  Vista-11 APIs at runtime: 1,937 `win_skip` sites skip on vibeos today. Counting skips per
  guest run turns the export gap into a coverage number for free; skips become passes or
  real failures as stubs from `win10_surface.py` get bodies.
- **Generated tests, graded by Windows first.** For gap functions Wine does not cover: a
  model writes a Wine-style test, it must PASS on `winref` (a test Windows fails is a wrong
  test, discarded) and FAIL against a planted mutant, and only then joins the ratchet.
- **Drivers.** The VM runs test-signed drivers (`testsigning` on, Secure Boot off):
  kmtests for the Win10/11 kernel surface (`ExAllocatePool2`, ETW, feature configuration)
  are graded here. virtio-win drivers (`netkvm` NDIS 6, `viostor`/`vioscsi` StorPort,
  `vioinput` KMDF HID, `viogpudo` WDDM) run on the same QEMU devices vibeos uses, so
  Windows-vs-vibeos is a same-driver comparison. Physical hardware (GPU, Wi-Fi) needs real
  Windows on the OptiPlex instead; there is no Windows 11-capable GPU for it yet.
- **Defender exclusions** failed at setup (`0x80010005`). Harmless so far; fix in
  `maint` if Defender ever quarantines a test binary.
- **QMP sometimes does not connect** on a run (20261011-210309); the run still completes
  and is graded from the console. Unexplained.
- **rostests build**: `./vibeos-cli build --arch amd64 --rostests` is green as of
  2026-10-12 (user32_winetest's `monitor.c` compiles alone with Wine's headers first, the
  combase winetest is off with combase itself, menuaccels' table is raw RT_ACCELERATOR data).
  i386 and arm64 were not rebuilt with `--rostests`.
- **apitest's SCM gate** waits 2 min on Windows for `SC_AutoStartComplete`, which Windows 11
  does not create; harmless, but a minute or two per run.
