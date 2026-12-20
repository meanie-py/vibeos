#!/usr/bin/env bash
# Pick an entry in the OptiPlex's SeaBIOS boot menu through the Pico.
#
#   tools/optiplex/bootmenu.sh <entry> [cold|now]
#
#   cold (default)  cycle the plug, then pick <entry> on the boot that follows
#   now             the caller has just started a reboot itself (e.g. Ventoy's
#                   F5 > Power > Reboot, which keeps the Pico powered)
#
# Entries as of 2026-12-18: 1 the DVD, 2 the USB stick, 3 the NVMe (its GRUB's first
# entry netboots VibeOS through iPXE), 4-6 coreboot payloads.
#
# SeaBIOS prints nothing on COM1, so the timing is anchored on coreboot's last serial
# line, "Jumping to boot code". A single keypress, or one long --repeat, misses: the
# board's reset stops the host polling the Pico's keyboard (pico.sh answers
# host_not_polling / usb_reset and drops the rest of the repeat), and SeaBIOS only
# starts polling a moment after the handoff. Short ESC bursts from the handoff for 6 s
# open the menu (it was on screen at handoff+4..7 s); the entry's digit, sent in
# bursts until handoff+9 s, picks it before the menu times out to the first boot
# device. ESCs stopped at +3 s once: the first burst blocks until the host polls the
# Pico (~+3.8 s after a cold cycle), so no ESC was sent while "Press ESC" was up. Extra ESCs while the menu is up are harmless; extra digits reach whatever
# boots next (GRUB's countdown stops: press ENTER on its entry).
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/env.sh"
entry=${1:?usage: bootmenu.sh <entry> [cold|now]}
mode=${2:-cold}
case "$entry" in [1-9]) ;; *) echo "bootmenu: entry must be a digit 1-9" >&2; exit 2 ;; esac

current="$PI4_BENCH/serial-current.json"
[ -f "$current" ] || { echo "bootmenu: no $current (tools/optiplex/serial.sh up)" >&2; exit 1; }
dir=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["directory"])' "$current")
log="$PI4_BENCH/$(basename "${dir//\\//}")/serial.bin"
[ -f "$log" ] || { echo "bootmenu: the serial capture $log is missing (serial.sh up)" >&2; exit 1; }
start=$(stat -c %s "$log")

case "$mode" in
    cold) bash "$HERE/power.sh" cycle 8 >/dev/null ;;
    now) ;;
    *) echo "bootmenu: mode is cold or now" >&2; exit 2 ;;
esac

deadline=$(( $(date +%s) + 60 ))
until tail -c +"$((start + 1))" "$log" | grep -aq "Jumping to boot code"; do
    if [ "$(date +%s)" -ge "$deadline" ]; then
        echo "bootmenu: no coreboot handoff on serial within 60 s" >&2
        exit 1
    fi
    sleep 0.1
done
t0=$(date +%s.%N)
since() { python3 -c "import sys,time; print(time.time() - float(sys.argv[1]))" "$t0"; }
# Each burst's result goes to stderr with its time after the handoff: a burst that lands
# before the host polls the Pico fails (host_not_polling), and only this log says which keys
# reached SeaBIOS while its menu was up.
burst() {
    local out
    out=$(timeout 5 bash "$HERE/pico.sh" key "$@" 2>&1 || true)
    printf 'bootmenu: +%.1fs %s -> %s\n' "$(since)" "$1" "${out//$'\n'/ }" >&2
}

while python3 -c "import sys; sys.exit(float(sys.argv[1]) >= 6)" "$(since)"; do
    burst ESC --hold 30 --repeat 2 --interval 80
done
while python3 -c "import sys; sys.exit(float(sys.argv[1]) >= 9)" "$(since)"; do
    burst "$entry" --hold 30
    sleep 0.3
done
echo "bootmenu: sent ESC then $entry after the handoff; check the screen (tools/optiplex/hdmi.sh)"
