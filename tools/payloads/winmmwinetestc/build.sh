#!/usr/bin/env bash
# tools/payloads/winmmwinetestc/build.sh — the C half of winmm's before/after.
# Usage: tools/payloads/winmmwinetestc/build.sh <arm64|amd64|i386>
#
# Builds winmm_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/winmm`), which
# payload.yaml ships AS system32\winmm.dll: for this boot the C is the only winmm. The
# same-length rename the other *winetestc payloads use (winmm -> winmc) does not work here:
# the audio mappers are single-instance drivers loaded from the shared Drivers32 registry
# key (midimap's MIDIMAP_drvOpen refuses a second open), so with two winmm instances in the
# process whichever opens the mappers second gets none, and the C did. Its "MIDI mapper"
# and wave-mapper subtests then silently re-tested device 0 (midiOutGetDevCaps(MIDI_MAPPER)
# = INVALHANDLE, DRVM_MAPPER_PREFERRED_GET failed: 5), grading nothing.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja winmm_c) >&2 \
  || { echo "[winmmwinetestc] ninja winmm_c failed; fix: ./vibeos-cli build --arch $A --winetests winmm" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/winmm/winmm_c.dll" "$HERE/winmm_c-$A.dll"
