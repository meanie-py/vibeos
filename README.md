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

The QEMU shots are from `appstorm`, the payload that opens, screenshots and closes 52 stock applications and Control Panel applets on every arch (55 of 55 checks passed on amd64 on 2026-12-08).

---

## Status (December 2026)

**All three architectures boot to a graphical desktop, and the boot path is entirely Rust.**
The kernel and HAL compile zero lines of C. One smoke harness boots i386, amd64 and ARM64 with
two CPUs each and requires the same real marker on every arch: explorer's `_tWinMain` entered
and `shell ready` (no idle-detection proxies, no per-arch shortcuts). ARM64 gets there in about
40 seconds under QEMU.

| Platform | State |
|---|---|
| **QEMU i386, amd64, ARM64** | Desktop on all three, `-smp 2`, gated on every merge. amd64 boots under both UEFI and SeaBIOS, and installs from the boot CD onto a blank disk. |
| **Raspberry Pi 4B** (physical) | Desktop on all four cores; USB keyboard, mouse and mass storage; Ethernet and Wi-Fi at once; SD card writes. Network-booted from the build host in about 100 s. |
| **Raspberry Pi 5** (physical) | Desktop at 1080p over HDMI; USB, SD card, Ethernet through the RP1 southbridge, and Wi-Fi beside it. |
| **Dell OptiPlex 9020** (physical x86) | Desktop; Realtek's own Windows 10 Wi-Fi driver joins a WPA2 network through a from-scratch Rust supplicant. |

### Rust translation

**76% of the core OS is Rust, and 94% of the ReactOS-native part.** What is left is mostly
Wine-derived userland (58% covered), including half of the DirectX stack. The tree holds 5.2M
lines of translated Rust (plus 13M lines of generated bindings, which we don't count).

| Surface | Rust |
|---|---:|
| Kernel (`ntoskrnl.exe`), HAL, `ntdll.dll`, CSR | 100% |
| Boot loader (freeldr), Setup, in-box applications | 100% |
| Control Panel applets, keyboard layouts, OpenGL | 100% |
| win32k: USER / GDI / display drivers | 99–100% |
| Services, AppCompat, system spine | 99% |
| Shell, shell extensions, CTF/IME, print spooler | 97–98% |
| Support libraries | 93% |
| Driver fleet (storage, filesystems, input, USB, network) | 91% |
| Win32 DLLs (mostly Wine) | 63% |
| DirectX (Wine) | 49% |

*Lines of compiled C replaced by Rust, from `tools/codegen port-audit` at `82e6cd2947d`, 2026-12-08.*

The per-module ledger, generated from the build graph and stamped with its commit, is
[`docs/engineering/rust-port-status.md`](docs/engineering/rust-port-status.md).

### Compatibility

vibeos keeps ReactOS's compatibility target and measures it rather than assuming it:

- **Conformance ratchets.** ReactOS's kernel-mode tests (kmtest, 108 of them) run on every merge
  on all three arches; results are baselined per assertion, and a merge that turns a passing
  assertion red is rejected. ReactOS's 67 user-mode apitest suites and Wine's 139 winetest suites
  build and run inside the booted guest as a payload; the user-mode ratchet has started with
  `ntdll_apitest` on amd64.
- **Rust against its own C.** For a translated module, the original C is built alongside as a
  reference and both run the same test in the same guest. setupapi's Wine test suite produces
  byte-identical output from the Rust and the C. On the host, `difftest` grades shipping Rust
  against the genuine C it replaced, with mutants to prove each test can fail.
- **Real Windows binaries.** Google's own Chrome 157 (Chrome for Testing, x64, unmodified) runs
  headless and multi-process with its sandbox switched on, runs the page's JavaScript, and loads
  HTTPS pages off the internet. Doom (doomgeneric, Win32 GDI) runs as a payload; `appstorm`
  opens and closes 52 stock applications and Control Panel applets on every arch; on ARM64,
  stock **x86-64** Windows programs run through [FEX](https://github.com/FEX-Emu/FEX).

## Recent wins

- 🌐 **Google Chrome runs**: the real Chrome 157 binary, multi-process, sandbox on, fetching HTTPS pages through the guest's own Rust network stack. A visible window is the next rung.
- 🦀 **Three quarters of the core OS is Rust** (76%, up from 55% in October), and DirectX went from 0% to 49%.
- 🍓 **Boots on a real Raspberry Pi 4**: all four cores, USB, Ethernet, SD card, about 100 s from power-on to desktop.
- 🍓 **And a Raspberry Pi 5**: 1080p HDMI, USB, SD, Ethernet through RP1 at 360 of 360 pings.
- 📶 **Wi-Fi on both Pis**: a Rust driver for the CYW43455 (an NDIS 6 miniport over SDIO, with WPA2 group rekeys), up beside Ethernet; 9 hours on the Pi 5 with no link loss.
- 📶 **A real x86 PC gets online over Wi-Fi**: Realtek's stock Windows 10 driver plus a from-scratch Rust WPA2 supplicant.
- 🔀 **Stock x86-64 Windows apps run on ARM64** under FEX: 25 of them, as real x86-64 processes.
- 🦀 **The boot path is all Rust**: the kernel and HAL compile zero lines of C.
- ⚙️ **The kernel links with Cargo**: kernel, core binaries, drivers and `win32k.sys` are byte-identical to the CMake build apart from the timestamp.
- 🪟 **user32, comctl32, msvcrt and ucrtbase are Rust**, and the C runtimes link no C at all.
- 📝 **Whole apps translate for pocket change**: Notepad cost about $0.20, then Paint, the Control Panel and C++/ATL shell extensions.
- 🧠 **Multiprocessor boots on all three arches**, and every merge is gated on two-CPU boots.
- 🐛 **A 453-boot soak caught an inherited lock that never locked**: dead code in ReactOS, live once a second CPU exists.
- 🔒 **61 invented crash codes caught**, and constants no longer pass through the model at all.
- 🧪 **The conformance suites gate merges**: 62 apitest suites that had never run (they found a win32k crash immediately) and all 128 winetest suites.
- 🔁 **Upstream ReactOS fixes are used to find bugs**: one sync wave found eleven, two of them crash-class.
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
(20250114, LLVM 19), Rust 1.92 (pinned in `rust-toolchain.toml`, with the
`aarch64-pc-windows-gnullvm`, `x86_64-pc-windows-gnu` and `i686-pc-windows-gnu` targets), and
`qemu-system-{aarch64,x86_64,i386}`. See
[`docs/engineering/agent-reference.md`](docs/engineering/agent-reference.md) for the full setup.

```bash
./vibeos-cli build  --arch arm64      # or amd64 / i386  (--clean for a cold link)
./vibeos-cli smoke  --arch arm64      # the verdict: boots to desktop, refuses stale media
./vibeos-cli smoke  --arch amd64 --payload appstorm   # media built with VIBEOS_PAYLOAD=appstorm
./vibeos-cli gate                     # build and smoke all three arches
```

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
