> **ARCHIVED 2026-12-10** — grading complete and landed 2026-12-09 (inside the ieflip lane, a5aac116bce); the doc's own status is LANDED. Nothing owed.

# iecells — winhttp / uxtheme / winmm cohab-flip grading

Lane `iecells` grades the cohab flips of winhttp.dll, uxtheme.dll and winmm.dll
(`sdk/lib/rust/{winhttp,uxtheme,winmm}-rust`, flipped in f34fb7498d7): the Wine winetest suite
of each module run against the shipping Rust and against a C oracle of the same module, and the
`[APITEST:...]` lines diffed per subtest.

**Status: LANDED (2026-12-09)** — the three crates shipped inside ieflip, master a5aac116bce
(batch 309). Their bytes there are identical to the graded tree a5dfddabc83, so the run ids below
are the grade of what shipped (same module bytes, earlier surrounding master).

## Status (2026-12-08 ~15:40, tip after 897ffe1623c): GRADING COMPLETE

Every module × arch has a Rust and a C grade. The grading record (runs.txt, all build/smoke
logs, `apidiff.py`, `chain.sh`) is in `~/vibeos-rust-staging/iecells-grades/`; the run dirs
under `/tmp/vibeos-cli/` will not survive a reboot.

| module | arch | Rust run | C run | verdict |
|---|---|---|---|---|
| winmm | arm64 | hBDBl5 | aPGnUY, TjdAFQ | parity; midi C-only `Wait failed` on both C runs (C-side, deterministic) |
| winmm | i386 | qHJSIb | yFvthe | parity; Rust better: C deadlocks in midi (`:417`), C-only mmio `:610` |
| winmm | amd64 | THfvVc | wqm7KQ | parity (9/9 subtests identical) |
| winhttp | arm64 | JaT7nB | kizL6H | url 245/2 both; winhttp identical to `:430`, then C AVs, Rust survives |
| winhttp | i386 | Qh0qb2 | FORbQ0 | same as arm64 |
| winhttp | amd64 | 6jKMYf | b9ps3E | same as arm64 |
| uxtheme | arm64 | 4O0eth | yzAkwS | parity, 34/0/3 both |
| uxtheme | i386 | Ikvu2Q | psXW43 | parity, 34/0/3 both |
| uxtheme | amd64 | Q1xZPg | IjRTSD | parity, 34/0/3 both |

**winhttp, proven in-guest:** after `WinHttpSendRequest` fails with 12007 (no DNS), the
test calls `WinHttpWriteData` (`winhttp.c:441`). The C oracle dies there with 0xC0000005 on
every arch: C `write_data` passes a NULL netconn to `netconn_send`. The Rust returns FALSE
with 12019 (25b0ed47a82) and runs on to the 120s timeout. Nothing after `:430` can be
graded against a dead C. The Rust's later failures are the network-less environment.

**winmm SEH (ca7ec1d09ed):** DRIVER_FindFromHDrvr and MMDRV_Get now catch a faulting
handle with `page_fault_try`, as the C's `__EXCEPT_PAGE_FAULT` does. This landed AFTER the
grading runs and only changes the fault path. The integrator's gate smokes it.

### Detail (pre-final notes)

winmm arm64, tip 9f70550c997, Rust `20261208-045739-hBDBl5` vs C `20261208-050412-aPGnUY`
(the system32-replacement oracle):

| subtest | Rust tests/fail/skip | C tests/fail/skip |
|---|---|---|
| capture | 9/0/0 | 9/0/0 |
| joystick | 2/0/1 | 2/0/1 |
| mci | 144/81/2 | 144/81/2 |
| mcicda | 111/107/1 | 111/107/1 |
| midi | 411/115/0 | 411/116/0 |
| mixer | 4/0/0 | 4/0/0 |
| mmio | 347/24/0 | 347/24/0 |
| timer | 44/0/0 | 44/0/0 |
| wave | 18/1/2 | 18/1/2 |

- **mci 81/81 is environmental, not a defect.** `mci.c:642`'s MCI_OPEN of waveaudio returns
  MCIERR_DEVICE_NOT_INSTALLED on both sides, because the guest has no wave hardware. winmm never
  writes `parm.open.wDeviceID`, so `test_recordWAVE` copies the test's OWN uninitialised stack
  field (`:643`) and compares `mciGetDeviceIDA("x")` against it (`:646`). The value differs
  between runs (3070921904 vs 79) and is stack noise. 16e0460d886 (HEAP_ZERO_MEMORY in
  MCI_MapMsgAtoW's MCI_OPEN) is a harmless divergence that **fixed nothing**; the merge request
  must say so.
- **midi**: the one extra C failure is `midi.c: Wait failed`, in the MIDI-mapper wait where the
  i386 C deadlocks outright (below). This makes it C-side, so the Rust is better or it is a
  flake. A re-run is owed: `smoke` refused STALE_MEDIA after later source edits.

winmm amd64 (pre-merge, Rust `0J1QMv` vs C `wqm7KQ`): all 9 subtests identical.

winmm i386 (pre-merge, Rust `vk5oCU` vs C `yFvthe`):
- Equal except two places where the Rust is better.
- The C deadlocks in midi at `midi.c:417`, the MIDI mapper, and is killed at 120s. The Rust's
  wait times out and the run continues. The prefix up to `:417` is identical.
- In mmio, the C fails `mmio.c:610` ("[0] Expected 0, got 1245184"): its MMIO_Open leaves a
  local MMIOINFO uninitialised when refmminfo is NULL. The Rust zero-inits it.

winhttp (pre-guard): the Rust on i386 and amd64 AVs in the `winhttp` subtest at
`net.rs:609`. `url` is 245/2 on both Rust and C.

### Skips (each needs the C to be equally unable to run it)
- `winhttp:notification`: the first tests hit test.winehq.org, get 12007 NAME_NOT_RESOLVED, and
  then wait until the 120s kill, so the localhost-server tests are never reached. C
  `OUJHWn` (arm64), Rust `UmB4Ge` (i386), `ceo4eP` (amd64).

### Fixes on this branch
- 16e0460d886: winmm MCI_OPEN zero-init. It is harmless and fixed nothing (see mci above).
- 8ca03410247: `c_oracle` keeps a conditional `list(APPEND ...)` under its `if()`. Without this,
  uxtheme_c's pngsup.cpp link failed.
- 25b0ed47a82: winhttp `write_data` / `read_more_data` take `receive_response`'s NULL-netconn
  guard (the C is unguarded at `request.c:3099` and `:1881`).
- 0b3ac63b869: jscript-rust `mem::zeroed::<f64>()` becomes `0.0`. This broke every i386 cell
  build under `-sse,-sse2`; it was cherry-picked to conformance-ratchet as ed2b09d127d.

### Oracle notes
- winmm and uxtheme are KnownDLLs, so a same-named copy cannot load beside the exe. The uxtheme
  oracle uses the rename pattern (`uxthemc`).
- The winmm rename oracle (`winmc`) is INVALID: midimap is single-instance
  (`MIDIMAP_drvOpen: if (midiOutPorts) return 0`) and its drivers load from the shared
  Drivers32 key, so two winmm instances in one process fight. `winmmwinetestc` instead replaces
  `system32/winmm.dll` with `winmm_c`.
