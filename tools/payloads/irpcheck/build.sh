#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
arches="${1:-all}"
if [[ "$arches" == all ]]; then arches="arm64 amd64 i386"; fi
for arch in $arches; do
    case "$arch" in
        arm64) target=aarch64 ;;
        amd64) target=x86_64 ;;
        i386) target=i686 ;;
        *) echo "Unknown architecture $arch" >&2; exit 2 ;;
    esac
    out="$here/irpcheck-$arch.exe"
    "$root/.build-tools/llvm-mingw/bin/$target-w64-mingw32-gcc" -O2 -Wall \
        -o "$out" "$here/irpcheck.c" -lmsvcrt-os -lntdll -lkernel32 \
        -Wl,--subsystem,windows -Wl,-e,mainCRTStartup
    python3 "$here/../pecheck.py" "$out" --tag irpcheck --gui --forbid-dll api-ms-win-crt
done
