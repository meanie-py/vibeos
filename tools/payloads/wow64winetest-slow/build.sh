#!/usr/bin/env bash
# The slow subtests of wow64winetest, from the same test tree: its build.sh names them.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/../wow64winetest/build.sh" "${1:?usage: build.sh <arch>}" slow
