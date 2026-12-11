# shellcheck shell=bash
# Sourced by start.sh / run.sh. Bash mirror of tools/vibeos-test/src/firmware.rs:
# UEFI blobs are not tracked in git; a missing qemu/<name> is copied from the pinned store
# ($VIBEOS_FIRMWARE_DIR, else ~/.local/share/vibeos/firmware) after checking qemu/firmware.sha256.
ensure_firmware() {
    local name=$1 dir; dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    local dest="$dir/$name"
    [ -f "$dest" ] && return 0
    local store="${VIBEOS_FIRMWARE_DIR:-$HOME/.local/share/vibeos/firmware}"
    local src="$store/$name"
    local want; want=$(awk -v n="$name" '$2==n {print $1}' "$dir/firmware.sha256")
    [ -n "$want" ] || { echo "ERROR: $name has no pin in $dir/firmware.sha256" >&2; return 1; }
    [ -f "$src" ] || { echo "ERROR: UEFI firmware $name missing from $dir and from the store ($src)" >&2
                       echo "  fix: put the pinned blob at $src (sha256 $want), or set VIBEOS_FIRMWARE_DIR" >&2; return 1; }
    local got; got=$(sha256sum "$src" | cut -d' ' -f1)
    [ "$got" = "$want" ] || { echo "ERROR: $src has sha256 $got, firmware.sha256 pins $want" >&2; return 1; }
    cp "$src" "$dest.partial-$$" && chmod u+w "$dest.partial-$$" && mv "$dest.partial-$$" "$dest"
}
