#!/usr/bin/env bash
# Usage: mkdisk.sh <folder> <image>, e.g. mkdisk.sh ~/hosttools /mnt/c/temp/hosttools.img
# <folder> has rust/ (rustc, cargo and rust-std for x86_64-pc-windows-gnullvm in one tree),
# llvm/ (llvm-mingw ucrt-x86_64) and ninja/ninja.exe, unpacked from the projects' releases.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$1" IMG="$2"
MIB=$(( $(du -sm "$SRC" | cut -f1) * 12 / 10 + 200 ))
truncate -s 0 "$IMG"; truncate -s "${MIB}M" "$IMG"
echo "start=2048, type=c" | sfdisk --quiet "$IMG"
mkfs.fat -F 32 -n HOSTTOOLS --offset 2048 "$IMG" $(( (MIB - 1) * 1024 )) > /dev/null
export MTOOLS_SKIP_CHECK=1
mcopy -s -Q -i "$IMG@@1048576" "$SRC"/* ::/
mcopy -Q -i "$IMG@@1048576" "$HERE"/disk/* ::/
FILE="$IMG"; [[ "$IMG" == /mnt/[a-z]/* ]] && FILE="$(cut -c6 <<<"$IMG"):${IMG:6}"
echo "-drive file=$FILE,format=raw,if=none,id=hosttools,snapshot=on -device ide-hd,drive=hosttools"
