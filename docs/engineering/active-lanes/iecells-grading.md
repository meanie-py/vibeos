# iecells — winhttp / uxtheme / winmm cohab-flip grading

Lane `iecells` grades the cohab flips of winhttp.dll, uxtheme.dll and winmm.dll
(`sdk/lib/rust/{winhttp,uxtheme,winmm}-rust`, flipped in f34fb7498d7): the Wine winetest suite
of each module run against the shipping Rust and against a C oracle of the same module, and the
`[APITEST:...]` lines diffed per subtest.

## RESUME HERE (parked 2026-12-08 ~06:30, fleet build hold; tip 0b3ac63b869)

Nothing is running. The grading record (runs.txt, every build/smoke log, the `apidiff.py` and
`chain.sh` helpers) is in `~/vibeos-rust-staging/iecells-grades/`. Run dirs it names are under
`/tmp/vibeos-cli/` and will not survive a reboot; the tables below hold what was read from them.

Resume, once builds are allowed, from the merged tip (contains master 0d654b074dc's
disk-admission fix):

`chain.sh ARCH PAYLOAD...` builds with each payload, then smokes it. It ran as
arm64 ×6 in one queue and i386 ×5 then amd64 ×5 in the other, since amd64 waits on build-i386.
Set `VIBEOS_BUILD_TIMEOUT=10800` under load. Then
`python3 apidiff.py <rust>/payload/*serial.log <c>/payload/*serial.log`.

Owed:
- **winhttp**, Rust and C (`winhttpwinetest` / `winhttpwinetestc`) on all 3 arches. This proves
  25b0ed47a82's NULL-netconn guard in-guest: the `winhttp` subtest must run past
  WinHttpWriteData instead of AV-ing in `netconn_send` (`net.rs:609`), and the C oracle is
  expected to AV there (the defect is C-shared).
- **uxtheme**, Rust and C on all 3 arches. The earlier Rust 34/0/3 results predate the
  TMT_LASTSTRING fix (a94925f73d0).
- **winmm** Rust on i386 and amd64, on the current tip.
- A flake re-run of the arm64 winmm C midi (below).
- `./vibeos-cli check`. Payload builds turn rostests on, which makes
  `generated_manifests_fresh` "cannot judge"; reset each build dir with
  `cmake -DENABLE_ROSTESTS=OFF -DENABLE_ROSTESTS_APITESTS=OFF .` via `canon-run.sh` and rebuild.

### Grades in hand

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
