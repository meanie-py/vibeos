# Host setup — dependencies and clock stability (WSL build/test box)

Operational notes for the WSL host: what the box needs and how each missing piece fails, and how
to keep its clock honest. (Merged 2026-12-10 from host-dependencies and host-clock.)

## Host dependencies

*(Absorbed 2026-12-10 from `docs/engineering/host-setup.md#host-dependencies`.)*

Written 2026-09-19, after rebuilding WSL from scratch. **Fourteen external dependencies
were discovered one crash at a time over two days**, because no list existed and nothing
checks for them. This file is the list. It exists so the next rebuild is an afternoon, not
an archaeology dig.

**The failure signature column is the point.** Almost none of these fail by saying the tool
is missing. They fail as a compile error in an unrelated file, a scanner that silently finds
nothing, or a test asserting the wrong number — so the cost is never the install, it is the
hours spent debugging the wrong thing.

### The list

| Need | Probe with | How it fails when absent |
|---|---|---|
| rust toolchain (pinned stable) | `rustc --version` | everything |
| pinned nightly (`.rust-nightly`) | `rustup run $(cat .rust-nightly) rustc -V` | i386 `-Z build-std` cell only |
| **rustfmt**, for BOTH toolchains | `rustfmt --version` | **silent**: bindgen emits an unformatted token stream, `postprocess_bindgen.py`'s regexes match nothing, `bindgen_common.rs` is never written, `test_bindgen_generation` fails on a missing file |
| rust target `i686-unknown-linux-gnu` | `rustup target list --installed` | `msvcrt-seh-difftest`: "can't find crate for `core`" |
| rust targets `i686-pc-windows-gnu`, `x86_64-pc-windows-gnu`, `aarch64-pc-windows-gnullvm` | same | the arch will not build |
| cmake · ninja · ccache · sccache | `--version` | build |
| qemu (Windows-side too) | `qemu-system-x86_64`; Windows build 11.1.0 extracted to `C:\qemu-11.1.0` (`qemu.windows.qemu_dir`), with Windows Firewall ALLOWING inbound for each `qemu-system-*.exe` | smoke |
| bindgen + libclang | `bindgen --version` | `-sys` crate generation |
| bison · flex | `--version` | build |
| **`windmc`** | `x86_64-w64-mingw32-windmc` — **NOT bare `windmc`** | `committed_drift` bugcodes.h check |
| **GNU `windres`** (binutils-mingw-w64, same package as `windmc`) | `x86_64-w64-mingw32-windres --version` must say **GNU windres** — llvm-mingw ships a `windres` of the same name that is llvm-rc in a trench coat, so the name alone proves nothing | `--rostests` only: `user32_winetest` is skipped with a configure WARNING. Its `resource.rc` uses DIALOGEX control creation data, which llvm-rc has never implemented (`expected identifier, got {`, on 18 and 19), and that one file also carries the suite's accelerators/strings/menus |
| mtools · dosfstools · xorriso | `mcopy`, `mkfs.fat`, `xorriso` | media staging |
| shellcheck | `shellcheck -V` | `vibeos-cli check` |
| **`gcc-mingw-w64-i686`** | `i686-w64-mingw32-gcc` | **silent fallback**: `CreateBootSectorTarget` quietly uses clang instead, surfacing as three `unexpected offset operator` errors against a months-old file |
| **ripgrep** | `command -v rg` — **not `rg --version`** | 16 rustconv tests die on `PermissionError: 'rg'`; worse, `substrate_closure`/`cpp_core` treat a bad rg exit as "no matches", so a *broken* one yields a silently EMPTY substrate |
| **c2rust 0.22.1** | `c2rust --version` | every `--c2rust` translate hard-fails (by design — it refuses to degrade). `cargo install c2rust --locked`, needs llvm-18-dev + libclang-18-dev, ~2 min |

**The cargo registry cache must match the committed lock** — `cargo fetch --locked` in every
directory holding a tracked `Cargo.lock` (`sdk/lib/rust`, `tools/host-jobs`). Not a package,
and the worst failure of the fourteen because it disables a guard instead of breaking a
build. The rebuilt box's cache had been filled from a *different* resolve than the lock:
lock pinned `aho-corasick 1.1.4`, cache held 1.0.1 and 1.1.5. So `cargo metadata --offline`
exited 101, and `queue.settle_cargo_locks` — the preflight that exists because a lock-rewrite
once wedged three lanes for an hour each in an unbreakable re-gate loop — **skipped itself on
every conductor batch since the rebuild**. It logs when it skips, which is the only reason
this was noticeable at all; the batches still gated green, so nothing failed and the
protection was simply absent. Probe it the way the preflight does:

    for d in $(git ls-files -- '*Cargo.lock' | xargs -n1 dirname | sort -u); do
        (cd "$d" && cargo metadata --offline --format-version 1 >/dev/null) || echo "STALE: $d"
    done

Also non-obvious, not a package: `/etc/vibeos/disk-backing-mounts` must list the Windows
volume under every DYNAMIC .vhdx the guest writes to (today `/mnt/c`, the root disk's host;
the fixed-size XFS data disk on G: cannot grow and is not listed), or disk admission cannot
see the volume that can actually run out. It is read on every call, so editing it needs no
restart; the `VIBEOS_DISK_BACKING_MOUNTS` variable is only a fallback for a host without it.

### Two traps this audit hit itself

**Probe by the name the build uses, not the bare tool name.** A bare `windmc` probe reports
MISSING on a box where `x86_64-w64-mingw32-windmc` is installed and working. This file nearly
shipped that false claim.

**`rg --version` succeeds when ripgrep is not installed.** Claude Code defines `rg` as a shell
FUNCTION, so an interactive check passes while every `subprocess` call fails. Use
`command -v`. This is the general shape — *a tool's own account of itself is not evidence
about that tool* — and it is why the probe column above is spelled out rather than left to
taste.

### This should be a command

Fourteen dependencies, most failing in disguise, discovered by running things until they
broke. That is the detection event for a missing mechanism: there should be a
`vibeos-cli check-host` that probes this table and names what to install, run as a
`check-tooling` preflight. Until it exists, this file is a rule that someone has to remember
— which AGENTS.md is explicit is a rule that will be broken.


## Host clock stability on WSL

*(Absorbed 2026-12-10 from `docs/engineering/host-setup.md#host-clock-stability-on-wsl`.)*

Use the front door to measure the clock rather than trusting a time service's
"synchronized" flag:

```sh
./vibeos-cli host-clock --seconds 65
./vibeos-cli host-clock --fix-wsl --seconds 65
```

The probe records paired `CLOCK_REALTIME`/monotonic readings in `samples.json` and
reports changes in their offset. A step over 50 ms fails the check. Pairs stalled
more than 2 ms between reads remain in the evidence but are excluded from step
classification. This measures discontinuities, **not accuracy against UTC**.

`--fix-wsl` refuses to change a native host or a WSL instance without active
Hyper-V implicit synchronization. It disables and stops `systemd-timesyncd`,
leaving Hyper-V as the WSL clock authority, then records ten seconds of settling
and the requested observation. The prior service state and actual command result
are retained in `summary.json`. It does not change Windows time configuration.

Ubuntu documents why running a separate NTP clock authority inside modern WSL
can conflict with Hyper-V's forced host samples, and recommends disabling
`systemd-timesyncd` for this setup:
[Ubuntu WSL time synchronization](https://ubuntu.com/wsl/docs/stable/explanation/time-sync/).

### This host, 2026-09-19

Observed before the change:

- WSL kernel `6.18.33.2-microsoft-standard-WSL2`, `timesync_implicit=Y`.
- Linux `systemd-timesyncd` active/enabled, polling every 32 seconds.
- Independent probe observed **-1226.672 ms** and **-1225.949 ms** steps at
  24.635 and 56.812 seconds, before stopping the service.
- Windows Time was stopped/manual, configured for `time.windows.com,0x9`.
  `w32tm /stripchart` measured Windows about **0.707 seconds ahead** of that
  server; this is separate evidence from Linux's NTP status.

At 03:05:53, `systemctl disable --now systemd-timesyncd.service` succeeded;
`journalctl -u systemd-timesyncd` independently records the stop. Hyper-V remained
enabled. After ten seconds of settling, the next 65 seconds contained no steps
over 50 ms; the largest measured step was **0.004789 ms**.

Evidence under `/tmp/vibeos-cli/`:

- `20260919-030453-uy9h2uuh-host-clock-host/samples.json` (the two pre-change steps;
  its final few seconds overlap the service change).
- `20260919-030553-0xupg_q1-host-clock-host/{summary,samples,settling}.json`
  (command, before/after service state and independent post-change measurement).

At 10:44, an approved Windows UAC operation set Windows Time to Automatic and
successfully synchronized its existing `time.windows.com,0x9` source. Windows
Time-Service events 37 and 35 independently confirm valid NTP data and source
selection. Subsequent `w32tm /stripchart` samples were within 4.2–7.1 ms of that
server. The operation log is
`C:/Users/Lambda/AppData/Local/VibeOS/host-clock/windows-time-20260919-uac.json`.

The service initially stopped again despite Automatic startup. At 10:57, an
approved UAC retry applied
[Microsoft's workgroup startup fix](https://learn.microsoft.com/en-us/troubleshoot/windows-client/active-directory/w32time-not-start-on-workgroup):
confirmed this machine is not domain joined, backed up and removed the service
triggers, set Automatic startup, started the service, and synchronized again.
The existing delayed-start setting remains enabled. Independent `sc` queries
after the observation below confirmed Running, Automatic (Delayed), and no
registered service triggers. Startup after reboot has not been tested.

Windows-side evidence under `C:/Users/Lambda/AppData/Local/VibeOS/host-clock/`:

- `windows-time-9520e7452560.json`: successful elevated repair and synchronization
  at 10:57:06 against the unchanged `time.windows.com,0x9` source.
- `trigger-info-9520e7452560.reg`: original service-trigger backup.

Independent `w32tm /stripchart` samples at 10:57:46 and 10:57:51 measured Windows
22.6–22.8 ms ahead of the server; the intervening request timed out.
The post-repair WSL probe passed 65 seconds with a largest measured step of
**0.00528 ms**, while Linux timesyncd remained inactive/disabled and Hyper-V
implicit synchronization remained enabled. Evidence:
`/tmp/vibeos-cli/20260919-105746-cr7e0ymi-host-clock-host/{summary,samples}.json`.

The repair is persistent across normal systemd starts. If intentionally returning
to a Linux-controlled clock, first arrange that Hyper-V no longer forces host
samples; blindly re-enabling Linux NTP recreates this conflict. The prior local
service state was enabled/active.

Guest snapshot clocks are a different layer. Checkpoint verification separately
proves guest InterruptTime rollback and exclusion of host pause time; existing
record/replay clock-event problems are not fixed by this host change.
