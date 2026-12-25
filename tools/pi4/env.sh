# shellcheck shell=bash
# Sourced by the tools/pi4 scripts: which plug and Pico the Pi 4 is wired to. The Pi 5
# and OptiPlex profiles (tools/{pi5,optiplex}/env.sh) export these first and reuse the
# tools/pi4 machinery, so their values win here.
#
# 2026-11-06: the Pi 4's plug (shellyplugusg4-acebe6f18e28), Pico (picousb) and capture
# card moved to the Pi 5. Defaulting to them powered and drove the Pi 5 under a `pi4`
# command: `pi4 status` reported the Pi 5's 7 W as the Pi 4's, and a `pi4 boot` would have
# power-cycled the Pi 5, whose 7 W passes the "not over 20 W, so a Pi" check. Unset, they
# name a host that cannot resolve and power.sh refuses. When the Pi 4 is wired again, set
# PI4_PLUG / PI4_PICO_HOST, or name its gear here.
PI4_NO_BENCH=none.invalid
export PI4_PLUG=${PI4_PLUG:-$PI4_NO_BENCH}
export PI4_PICO_HOST=${PI4_PICO_HOST:-$PI4_NO_BENCH}
