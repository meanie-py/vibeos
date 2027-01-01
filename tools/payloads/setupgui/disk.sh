#!/usr/bin/env bash
# tools/payloads/setupgui/disk.sh <image> — a 3 GB disk with an NTFS and a FAT32 partition, each with a file.
# Setup wants 800 MB or more, and a BIOS could start an active partition instead of the CD.
set -euo pipefail
OUT="$1"; WORK="$(mktemp -d)"; trap 'rm -r "$WORK"' EXIT
head -c 4M /dev/urandom > "$WORK/FILE.BIN"
truncate -s 1024M "$WORK/ntfs"; truncate -s 1024M "$WORK/fat"; truncate -s 3G "$OUT"
mkfs.ntfs -F -Q -q -s 512 -p 2048 "$WORK/ntfs" > /dev/null; ntfscp -q "$WORK/ntfs" "$WORK/FILE.BIN" FILE.BIN
mkfs.fat -F 32 -h 2099200 "$WORK/fat" > /dev/null; mcopy -i "$WORK/fat" "$WORK/FILE.BIN" ::
printf 'label: dos\n2048,2097152,7\n2099200,2097152,c\n' | sfdisk -q "$OUT"
dd if="$WORK/ntfs" of="$OUT" bs=1M seek=1 conv=notrunc,sparse status=none
dd if="$WORK/fat" of="$OUT" bs=1M seek=1025 conv=notrunc,sparse status=none
