# vibeos

> *An operating system for nobody.*

An AI-vibecoded fork of [ReactOS](https://reactos.org/), the open-source Windows-compatible
operating system, that ports it to ARM64 and rewrites it in Rust. It is still ReactOS at heart:
the same NT architecture, the same Win32 API, the same goal of running Windows drivers and
applications. Only the language underneath, and the list of machines it boots on, have changed.
For fun, for science, and for absolutely no practical purpose.

> [!CAUTION]
> **Do not use this for anything. Ever.**
>
> This is an experimental research toy generated largely by LLMs (Claude, Codex, Gemini, Haiku,
> DeepSeek) running automated translation pipelines against the ReactOS C source. It is held
> together by static analyzers, differential test harnesses, boot smoke tests and `#[no_mangle]`
> incantations. **It is significantly less production-ready than upstream ReactOS, which is
> itself alpha-quality and explicitly warns against use on real hardware with real data.**
>
> If ReactOS says "may corrupt your hard disk," vibeos says "will absolutely brick your VM, eat
> your data, summon undefined behavior, and generate ud2 instructions in functions LLVM has
> decided are unreachable." Run it in a throwaway VM, or on a Raspberry Pi you don't love.

---

## Screenshots

Real hardware first: a **physical Raspberry Pi 5**, captured over HDMI at 1080p (December 2026).

![vibeos on a physical Raspberry Pi 5, captured over HDMI](docs/screenshots/pi5_hdmi_desktop.png)

| DirectX diagnostics on amd64 | The i386 desktop |
|---|---|
| ![ReactX Diagnostic Tool on amd64](docs/screenshots/amd64_dxdiag.png) | ![My Computer on the i386 desktop](docs/screenshots/i386_desktop.png) |

| Doom on ARM64 (doomgeneric, Win32 GDI) | Registry Editor on ARM64 |
|---|---|
| ![Doom running on ARM64](docs/screenshots/arm64_doom.png) | ![Registry Editor on ARM64](docs/screenshots/arm64_regedit.png) |

| Control Panel on ARM64 | Notepad's Save As on ARM64 |
|---|---|
| ![Control Panel on ARM64](docs/screenshots/arm64_control_panel.png) | ![Notepad Save As dialog on ARM64](docs/screenshots/arm64_notepad_save.png) |

The QEMU shots are from `appstorm`, the payload that opens, screenshots and closes 51 stock applications and Control Panel applets on every arch, plus a scripted Notepad save (55 of 55 checks passed on amd64 on 2026-12-08).

---

## Status (December 2026)

**amd64 and ARM64 boot to a graphical desktop, and the core OS is entirely Rust.** The native
i386 boot is retired: 32-bit programs run under WoW64.
No C is compiled into anything a boot image links, apart from the vendored libraries and
varargs shims listed below. One smoke harness boots amd64 and ARM64 with
two CPUs each and requires the same real marker on every arch: explorer's `_tWinMain` entered
and `shell ready` (no idle-detection proxies, no per-arch shortcuts). ARM64 gets there in about
40 seconds under QEMU.

| Platform | State |
|---|---|
| **QEMU amd64, ARM64** | Desktop on both, `-smp 2`, gated on every merge. amd64 boots under both UEFI and SeaBIOS, and installs from the boot CD onto a blank disk. 32-bit programs run under WoW64; the native i386 boot is retired. |
| **Raspberry Pi 4B** (physical) | Desktop on all four cores; USB keyboard, mouse and mass storage; Ethernet and Wi-Fi at once; SD card writes. Network-booted from the build host in about 100 s. |
| **Raspberry Pi 5** (physical) | Desktop at 1080p over HDMI; USB, SD card, Ethernet through the RP1 southbridge, and Wi-Fi beside it. |
| **Dell OptiPlex 9020** (physical x86) | Desktop; Realtek's own Windows 10 Wi-Fi driver joins a WPA2 network through a from-scratch Rust supplicant. |

### Rust translation

**The core OS is 100% Rust**, up from 76% in the last refresh of this page (December 9). The
last C file, conutils' variadic shims, became Rust on December 20 (`e68be63cb28`). The tree
holds 6.5M lines of translated Rust (plus 19M lines of generated bindings, which we don't
count). About half of the C it replaced was Wine's (1.68M of 3.40M lines): DirectX and most of
the Win32 DLLs are Wine code translated function by function, so they are still shaped like the
C rather than like idiomatic Rust.

"Core" is everything a boot CD or live CD image links. What is still C sits outside it:

| Still C | Files | Lines | Why |
|---|---:|---:|---|
| Vendored libraries (FEX, Mesa, FreeType, ACPICA, Mbed TLS, zlib, …) | 1,004 | 1,008,744 | third-party, kept in C as versioned dependencies |
| Varargs shims and cohabitation placeholders | 292 | 46,099 | C-variadic trampolines into Rust, plus empty stand-in files; the trampolines are moving onto Rust `va_entry!` thunks (20 files on December 21) |
| Built but never shipped | 81 | 56,438 | dead static libraries and libraries only tests link: to delete, or keep as reference oracles |
| Tests | 159 | 45,684 | ReactOS apitests and Wine winetests |
| Layout asserts, host tools | 14 | 3,417 | compile-time checks and build-time tools that never ship |

*From `tools/codegen port-audit` at `44ecefc1a1a`, 2026-12-20, over the i386, amd64 and ARM64
build graphs. Rust lines count hand-written `.rs` under `sdk/lib/rust`, at the same commit.*

The per-module ledger, generated from the build graph and stamped with its commit, is
[`docs/engineering/rust-port-status.md`](docs/engineering/rust-port-status.md).

### Compatibility

vibeos keeps ReactOS's compatibility target and measures it rather than assuming it:

- **Conformance ratchets.** ReactOS's kernel-mode tests (kmtest, about 110 per arch) run on every
  merge on all three arches; results are baselined per assertion, and a merge that turns a
  passing assertion red is rejected. ReactOS's user-mode apitest suites (65 built on amd64) and
  Wine's 138 winetest suites build and run inside the booted guest as a payload; the user-mode
  ratchet has started with `ntdll_apitest` on amd64.
- **Rust against its own C.** For a translated module, the original C is built alongside as a
  reference and both run the same test in the same guest. setupapi's Wine test suite produces
  byte-identical output from the Rust and the C. On the host, `difftest` grades shipping Rust
  against the genuine C it replaced, with mutants to prove each test can fail.
- **Real Windows binaries.** Google's own Chrome 157 (Chrome for Testing, x64, unmodified) runs
  multi-process, runs the page's JavaScript, loads HTTPS pages off the internet, and paints a
  page in a normal window; with its sandbox switched on it has rendered a page, and doing that
  over the network is next. Doom (doomgeneric, Win32 GDI) runs as a payload; `appstorm`
  opens and closes 51 stock applications and Control Panel applets on every arch. On amd64,
  32-bit programs run through WoW64 (`appstorm32`: 50 of 55 checks). On ARM64, stock **x86-64**
  Windows programs run through [FEX](https://github.com/FEX-Emu/FEX): the whole x86-64 sweep,
  55 of 55.

## Recent wins

- 🦀 **The core OS is 100% Rust**: 76% on December 9, and the last C file became Rust on December 20 (`e68be63cb28`). What is left is vendored libraries and varargs shims.
- 🌐 **Chrome paints a page in a normal window**: the real Chrome 157 binary, multi-process, fetching HTTPS pages through the guest's own Rust network stack. The sandbox over the network is the next rung.
- 🪟 **32-bit Windows programs on amd64 through WoW64**: every system32 program has a 32-bit twin in SysWOW64, and `appstorm32` passes 50 of 55.
- 🪦 **The native i386 boot is retired**: the gate still builds i386, for WoW64, but no longer boots it. Two lanes that run 32-bit programs on amd64, `appstorm32` and `wow64-wine`, take its place. The native i386 kernel, HAL, boot loader and drivers are deleted too (`cf86ca76914`, 2026-12-24).
- ⚡ **Faster builds**: an unchanged cargo cell is skipped whole (0.1 s instead of 15.6 s, byte-identical output), and a new worktree seeds itself from a published green build (usable in 210 s, against 110 minutes cold).
- 🧠 **Per-CPU reads a migrating thread could misdirect are fixed**, and a lint keeps new ones out.
- 🧹 **The last build-time C generators are gone**: d3dcompiler's shader assembler is hand-ported Rust, so flex and bison retired.
- 🔒 **`unsafe` is ratcheted**: a per-crate count that may only go down.
- 🍓 **Boots on a real Raspberry Pi 4**: all four cores, USB, Ethernet, SD card, about 100 s from power-on to desktop.
- 🍓 **And a Raspberry Pi 5**: 1080p HDMI, USB, SD, Ethernet through RP1 at 360 of 360 pings.
- 📶 **Wi-Fi on both Pis**: a Rust driver for the CYW43455 (an NDIS 6 miniport over SDIO, with WPA2 group rekeys), up beside Ethernet; 9 hours on the Pi 5 with no link loss.
- 📶 **A real x86 PC gets online over Wi-Fi**: Realtek's stock Windows 10 driver plus a from-scratch Rust WPA2 supplicant.
- 🔀 **Stock x86-64 Windows apps run on ARM64** under FEX, as real x86-64 processes: the whole sweep, 55 of 55.
- ⚙️ **The kernel links with Cargo**: kernel, core binaries, drivers and `win32k.sys` are byte-identical to the CMake build apart from the timestamp.
- 📝 **Whole apps translate for pocket change**: Notepad cost about $0.20, then Paint, the Control Panel and C++/ATL shell extensions.
- 🐛 **A 453-boot soak caught an inherited lock that never locked**: dead code in ReactOS, live once a second CPU exists.
- 🔒 **61 invented crash codes caught**, and constants no longer pass through the model at all.
- 💿 **Installs onto a blank disk** from the boot CD, and the installed system boots to the desktop.
- 👹 **Doom runs.** Of course it does.

## How it's built

The C is translated function by function by an LLM pipeline (`tools/rustconv/`), and most of
the engineering is in making that output trustworthy without a human reading every line:

- **Deterministic first, paid last.** Constants, struct layouts, call targets, COM vtables and
  wide-string literals are extracted from the C and *sealed*. They never pass through the model,
  and a body that drops or invents one is rejected. Trivial bodies are lowered for free; a
  bounded repair pass fixes compile errors before anything is re-bought. Translating a typical
  DLL now costs cents (Notepad: about $0.20).
- **Cohabitation.** A translated file's C stays on disk, commented out of the build, while the
  Rust takes over its symbols. Any module can be half-translated and still boot.
- **Static defenses.** Struct layouts and FFI signatures in the Rust are checked against the C
  headers generated by the same commit, and a Rust lint binary (`tools/vibeos-lint`) catches
  LLVM miscompile classes, invented constants and ABI drift before a boot is ever attempted.
- **Runtime tripwires** for the hard bugs: lockdep, waitdep, special pool (fault at the
  corrupting store, not minutes later), and a flake farm that soaks boots into a corpus and
  grades each failure FLAKE or DETERMINISTIC.
- **One front door.** `./vibeos-cli` builds, boots, smokes, gates, debugs (GDB over the real
  UEFI boot), drives the Pi benches, and refuses to boot stale media.

## The hardware bench

Agents boot their changes on real boards with nobody at the desk. Each board has:

- **A Raspberry Pi Pico 2 W running [picousb](https://github.com/meanie-py/picousb)**, plugged
  into one of the board's USB ports and driven over Wi-Fi. It is the board's boot keyboard,
  mouse and absolute pointer (so an agent can click through UEFI setup or the desktop), a USB
  mass-storage disk serving an image the agent picks, and a UART bridge that streams the
  board's serial console back to the build host. It also reports what the board's USB host
  did to it, which is how USB enumeration bugs get diagnosed from the device side.
- **A USB HDMI capture card**, so a run can look at the screen: the desktop verdict is a
  serial marker plus a frame that is not black, and every run keeps a screenshot.
- **A Shelly smart plug** on the LAN for power. `vibeos-cli` power-cycles through the plug's
  local RPC with the plug's own off-then-on timer, so a caller that dies mid-cycle still
  leaves the board powered. The bench doctor reads the plug's power draw and refuses a plug
  drawing more than a Pi can (it once named the wrong machine's plug).

`./vibeos-cli pi4 boot` (or `pi5`) takes a lease so agents in other worktrees don't collide on
a board, checks every service, stages the build (TFTP/HTTP netboot for the Pi 4; over SSH to
the Pi 5's own Linux, then a one-shot `tryboot`), power-cycles, and returns a verdict with the
serial log and the screenshot; `--until TEXT` keeps reading past the desktop for drivers that
work on after it (the Wi-Fi's join). A Dell OptiPlex 9020 has the same rig with a second
Pico. There are two rigs for three boards: as of December 2026 the Pi 4's moved to the Pi 5.
Bench docs: `docs/engineering/pi4-bench.md`, `pi5-bench.md`, `optiplex-bench.md`.

## What this is *not*

- A usable operating system.
- A drop-in replacement for ReactOS. Most of the value here is in the experimental scaffolding
  (translation pipeline, multi-arch toolchain, test harnesses), not the resulting binaries.
- An attempt to compete with, replace, or upstream into ReactOS. We sync from upstream
  regularly, and use each upstream fix as a bug report against our Rust. Branding, donation
  links and project infrastructure from upstream have been stripped because none of it applies
  to this fork.
- Affiliated with or endorsed by ReactOS, the ReactOS Foundation, Microsoft, or anyone else
  with a legal department.

## Building (for the curious)

Builds from Linux or WSL2. Requires [`llvm-mingw`](https://github.com/mstorsjo/llvm-mingw)
(20250114, LLVM 19), Rust 1.100 stable (pinned in `rust-toolchain.toml`, with the
`aarch64-pc-windows-gnullvm`, `x86_64-pc-windows-gnu` and `i686-pc-windows-gnu` targets), and
`qemu-system-{aarch64,x86_64,i386}`. amd64 needs an i386 build first because its media stages
SysWOW64 from it. See
[`docs/engineering/agent-reference.md`](docs/engineering/agent-reference.md) for the full setup.

```bash
./vibeos-cli build  --arch arm64      # or amd64 / i386  (--clean for a cold link)
./vibeos-cli smoke  --arch arm64      # the verdict: boots to desktop, refuses stale media
./vibeos-cli smoke  --arch amd64 --payload appstorm   # media built with VIBEOS_PAYLOAD=appstorm
./vibeos-cli gate                     # build and smoke all three arches
```

**Holidays.** From 20 to 31 December the boot logo wears a red hat. To see it in July, set `BootHoliday`
(REG_DWORD) under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager` to 100, Christmas's number; 0 turns
holiday logos off, and 1 goes by the date.

## Further reading

- [`docs/engineering/rust-port-status.md`](docs/engineering/rust-port-status.md): Rust-vs-C coverage per module (generated)
- [`docs/product/vibeos-roadmap.md`](docs/product/vibeos-roadmap.md): where this is going, and the live known-bugs registry
- [`docs/engineering/translation-debugging-field-manual.md`](docs/engineering/translation-debugging-field-manual.md): every class of translation bug we have eaten, symptom first
- [`docs/engineering/rustconv-pipeline.md`](docs/engineering/rustconv-pipeline.md): the translation pipeline
- [`AGENTS.md`](AGENTS.md): the rules the AI agents working on this repo follow, and the incidents behind each one

## License

The original ReactOS code is licensed under [GNU GPL 2.0](COPYING). All modifications in this
fork inherit that license.

The vibecoded slop is provided as-is, with no warranty of any kind, and in particular no
warranty that the code does what its function names suggest.
