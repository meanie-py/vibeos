#!/usr/bin/env bash
# Stage this tree's amd64 livecd for the OptiPlex's network boot.
#
# The 9020 boots GRUB -> iPXE -> `sanboot http://<host>/vibeos-amd64.iso`
# (docs/engineering/optiplex-bench.md). iPXE's SAN disk is an INT 13h device,
# which freeldr can read and the kernel cannot see, so the plain livecd loads
# its kernel and then has no boot volume. This builds a RAM-disk image instead:
# the livecd's loader plus the whole livecd.iso, with a freeldr.ini whose
# default entry reads `livecd\livecd.iso` into memory and hands it to the kernel
# as a CD (/RDPATH ... /RDEXPORTASCD, as hybridcd.ini does).
#
# `stage` also writes the iPXE script the board chains (optiplex.ipxe).
#
# Keep sector 0 of the image blank (no isohybrid MBR): iPXE's SAN drive takes
# BIOS drive 80h, and isoboot.bin reads 80h's MBR; finding a signature there it
# offers "Press any key to boot from the ReactOS medium" and, unanswered, boots
# that disk instead. (memdisk's CD emulation leaves the NVMe at 80h, so it hits
# exactly that; see optiplex-bench.md.)
#
#   tools/optiplex/netboot.sh [stage]   build it and copy it to the payload dir
#   tools/optiplex/netboot.sh build     build it only (prints the path)
#   tools/optiplex/netboot.sh stage-setup | build-setup
#       the same for unattended setup (daily-driver plan D2): bootcdregtest.iso as the RAM-disk
#       CD, its unattend.inf given `DestinationDiskBus = usb`. Setup then lists only USB disks
#       and installs onto the single one, so the board's NVMe (BIOS 80h, NT disk 0, its
#       GRUB/iPXE chain) is never in its list; with no USB disk, or several, it stops.
#       Rehearse the exact image first: VIBEOS_INSTALL_CD=<path> ./vibeos-cli install-smoke
#       --arch amd64-bios --target usb --input xhci --decoy nvme.
#
# OPTIPLEX_TRIPWIRE=<cfg> arms the kernel's tripwire for that image, as smoke
# --tripwire does in QEMU, with commas between tokens: SPECIALPOOL=*,QUIET.
# OPTIPLEX_BOOT_OPTIONS adds kernel options, e.g. "/ONECPU": late-boot debug prints
# from several CPUs interleave byte by byte on COM1, and one CPU keeps the log readable.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/env.sh"
ROOT=$(cd "$HERE/../.." && pwd)
LIVECD=${OPTIPLEX_LIVECD:-$ROOT/build-amd64/livecd.iso}
OUT=${OPTIPLEX_NETBOOT_ISO:-$ROOT/build-amd64/optiplex-netboot.iso}
BOOTCD=${OPTIPLEX_BOOTCD:-$ROOT/build-amd64/bootcdregtest.iso}
SETUP_OUT=${OPTIPLEX_SETUP_ISO:-$ROOT/build-amd64/optiplex-setup.iso}

# Wrap a CD image as the RAM disk the loader reads: the loader taken from $1, the image
# itself at /$3, the freeldr.ini $2; writes $4.
wrap() {
    local cd=$1 ini=$2 inner=$3 out=$4 work
    work=$(mktemp -d "${TMPDIR:-/tmp}/optiplex-netboot.XXXXXX")
    xorriso -osirrox on -indev "$cd" -extract /loader "$work/loader" >/dev/null 2>&1
    chmod -R u+w "$work/loader"
    rm -f "$out"
    xorriso -outdev "$out" -volid VIBEOS_NETBOOT \
        -map "$work/loader" /loader \
        -map "$ini" /freeldr.ini \
        -map "$cd" "/$inner" \
        -boot_image any bin_path=/loader/isoboot.bin \
        -boot_image any emul_type=no_emulation \
        -boot_image any load_size=2048 \
        >/dev/null 2>&1
    rm -rf "${work:?}"
    [ -s "$out" ] || { echo "netboot: xorriso wrote no $out" >&2; exit 1; }
}

build_setup() {
    [ -f "$BOOTCD" ] || { echo "netboot: no $BOOTCD (cd build-amd64 && ninja bootcdregtest)" >&2; exit 1; }
    local work
    work=$(mktemp -d "${TMPDIR:-/tmp}/optiplex-setup.XXXXXX")
    trap 'rm -rf "$work"' RETURN
    xorriso -osirrox on -indev "$BOOTCD" -extract /reactos/unattend.inf "$work/unattend.inf" >/dev/null 2>&1
    chmod u+w "$work/unattend.inf"
    grep -q '^\[Unattend\]' "$work/unattend.inf" ||
        { echo "netboot: $BOOTCD's unattend.inf has no [Unattend] section" >&2; exit 1; }
    # Never stage a setup that could pick its disk by number on this board. Exactly one
    # `DestinationDiskBus = usb`: drop any the CD already carries (a duplicate, or another bus).
    sed -i -e '/^DestinationDiskBus *=/d' \
        -e 's/^\[Unattend\]\r\?$/[Unattend]\r\nDestinationDiskBus = usb\r/' "$work/unattend.inf"
    [ "$(grep -c '^DestinationDiskBus' "$work/unattend.inf")" = 1 ] &&
        grep -q '^DestinationDiskBus = usb' "$work/unattend.inf" ||
        { echo "netboot: could not set exactly one DestinationDiskBus = usb in unattend.inf" >&2; exit 1; }
    xorriso -indev "$BOOTCD" -outdev "$work/bootcd.iso" -boot_image any replay \
        -map "$work/unattend.inf" /reactos/unattend.inf >/dev/null 2>&1
    [ -s "$work/bootcd.iso" ] || { echo "netboot: remastering $BOOTCD failed" >&2; exit 1; }
    local extra=""
    [ -n "${OPTIPLEX_BOOT_OPTIONS:-}" ] && extra=" $OPTIPLEX_BOOT_OPTIONS"
    cat > "$work/freeldr.ini" <<EOF
[FREELOADER]
DefaultOS=Setup_RamDisk
TimeOut=0
Debug=DEBUGPORT=COM1 BAUDRATE=115200

[Display]
TitleText=VibeOS netboot setup (RAM disk)
MinimalUI=Yes

[Operating Systems]
Setup_RamDisk="Unattended setup onto the one USB disk (Debug)"

[Setup_RamDisk]
BootType=ReactOSSetup
SystemPath=ramdisk(0)
Options=/DEBUG /DEBUGPORT=COM1 /BAUDRATE=115200 /SOS /NOGUIBOOT /SIFOPTIONSOVERRIDE /RDPATH=bootcd\\bootcd.iso /RDEXPORTASCD$extra
EOF
    wrap "$work/bootcd.iso" "$work/freeldr.ini" bootcd/bootcd.iso "$SETUP_OUT"
    echo "$SETUP_OUT"
}

build() {
    [ -f "$LIVECD" ] || { echo "netboot: no $LIVECD (./vibeos-cli build --arch amd64)" >&2; exit 1; }
    local work
    work=$(mktemp -d "${TMPDIR:-/tmp}/optiplex-netboot.XXXXXX")
    trap 'rm -rf "$work"' RETURN
    # Same kernel/HAL pair and debug port as the livecd's default entry (LiveCD_SMP).
    local tripwire=""
    [ -n "${OPTIPLEX_TRIPWIRE:-}" ] && tripwire=" /TRIPWIRE=$OPTIPLEX_TRIPWIRE"
    [ -n "${OPTIPLEX_BOOT_OPTIONS:-}" ] && tripwire="$tripwire $OPTIPLEX_BOOT_OPTIONS"
    cat > "$work/freeldr.ini" <<EOF
[FREELOADER]
DefaultOS=LiveCD_RamDisk_SMP
TimeOut=0
Debug=DEBUGPORT=COM1 BAUDRATE=115200

[Display]
TitleText=VibeOS netboot (RAM disk)
MinimalUI=Yes

[Operating Systems]
LiveCD_RamDisk_SMP="LiveCD in RAM, SMP kernel (Debug)"

[LiveCD_RamDisk_SMP]
BootType=Windows2003
SystemPath=ramdisk(0)\reactos
Options=/KERNEL=ntkrnlmp.exe /HAL=halmp.dll /DEBUG /DEBUGPORT=COM1 /BAUDRATE=115200 /SOS /FASTDETECT /MININT /RDPATH=livecd\\livecd.iso /RDEXPORTASCD$tripwire
EOF
    wrap "$LIVECD" "$work/freeldr.ini" livecd/livecd.iso "$OUT"
    echo "$OUT"
}

# Copy one file into the payload dir, check it arrived intact, print its sha256.
put() {
    local src=$1 dest="$OPTIPLEX_PAYLOAD/$2" want got
    # dd in 16 KB blocks: under host memory pressure drvfs fails a large
    # write with ENOMEM (`cp` of the 400 MB image; dd at 4M, 256K and 64K,
    # 2026-10-10), and the PowerShell Copy-Item tried before dies whenever WSL
    # interop's vsock times out. Written beside the target and renamed, so the
    # HTTP server never serves a half-copied image.
    dd if="$src" of="$dest.part" bs=16K status=none ||
        { echo "netboot: copying $2 to the payload dir failed" >&2; exit 1; }
    mv -f "$dest.part" "$dest"
    want=$(sha256sum "$src" | cut -d' ' -f1)
    # Reading it back can hit the same transient ENOMEM; that is not a mismatch.
    for _ in 1 2 3; do
        got=$(sha256sum "$dest" 2>/dev/null | cut -d' ' -f1) && [ -n "$got" ] && break
        sleep 2
    done
    [ "$want" = "$got" ] || { echo "netboot: staged $2 differs ($got vs $want)" >&2; exit 1; }
    echo "$want"
}

case "${1:-stage}" in
    build)
        build
        ;;
    build-setup)
        build_setup
        ;;
    stage|stage-setup)
        if [ "$1" = stage-setup ]; then iso=$(build_setup); else iso=$(build); fi
        script=$(mktemp "${TMPDIR:-/tmp}/optiplex-ipxe.XXXXXX")
        # Relative URLs resolve against the script's own, so the host is named
        # only in the board's embedded chain script. That script re-chains this
        # one on failure, and images a failed attempt fetched stay registered:
        # free them first so a retry repeats the same attempt, and hold the
        # error on screen for a minute.
        printf '%s\n' '#!ipxe' \
            'imgfree' \
            'echo [ipxe] optiplex.ipxe: sanboot the VibeOS ISO' \
            'sanboot vibeos-amd64.iso || goto failed' \
            ':failed' \
            'echo [ipxe] optiplex.ipxe failed: ${errno}' \
            'imgfree' \
            'sleep 60' \
            'exit 1' > "$script"
        put "$script" optiplex.ipxe >/dev/null
        rm -f "$script"
        sum=$(put "$iso" vibeos-amd64.iso)
        # The board chains optiplex.ipxe from the bench HTTP server (Windows side; it does
        # not survive a host reboot). With it down, iPXE only prints "Connection timed out"
        # on HDMI and retries forever, which reads as a hung board. Start it (idempotent)
        # and prove it serves what was just staged.
        # `|| true`: under set -e a failing CLI would end the script inside the assignment,
        # silently; the check below reports it with the CLI's own output.
        # The server is the Pi 4 bench's (env.sh's optiplex board is not a services board), so
        # ask for it with the Pi 4 defaults, as a plain `vibeos-cli pi4 services http` would.
        svc=$(env -u PI4_BENCH VIBEOS_BENCH_BOARD=pi4 "$ROOT/vibeos-cli" pi4 services http 2>&1 || true)
        http=$(printf '%s\n' "$svc" | sed -n 's/^http server on \([0-9.:]*\) .*/\1/p')
        [ -n "$http" ] || { printf 'netboot: could not start the bench HTTP server (vibeos-cli pi4 services http):\n%s\n' "$svc" >&2; exit 1; }
        code=$(curl -s -o /dev/null -m 5 -w '%{http_code}' "http://$http/optiplex.ipxe" || true)
        [ "$code" = 200 ] || { echo "netboot: http://$http/optiplex.ipxe answered '$code', not 200" >&2; exit 1; }
        echo "staged $(du -h "$iso" | cut -f1) RAM-disk image as $OPTIPLEX_PAYLOAD/vibeos-amd64.iso ($sum), with optiplex.ipxe, served at http://$http/"
        ;;
    *)
        echo "usage: $0 [stage|build|stage-setup|build-setup]" >&2
        exit 2
        ;;
esac
